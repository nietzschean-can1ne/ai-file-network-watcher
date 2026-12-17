use crate::{attribution, config, db::FileEvent, AppState};
use anyhow::Result;
use chrono::Utc;
use log::{debug, error, info, warn};
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

/// Maximum file events processed per second across all watchers.
/// Events beyond this are dropped with a warning. Prevents the DB
/// and frontend from being overwhelmed by high-volume directories.
const MAX_EVENTS_PER_SEC: u32 = 50;

/// Minimum file size change to log for modify events on large files.
/// Avoids logging every intermediate write to multi-MB files.
const MIN_INTERESTING_BYTES: u64 = 0; // log everything for now

pub struct WatcherState {
    pub watchers: HashMap<PathBuf, RecommendedWatcher>,
}

impl WatcherState {
    pub fn new() -> Self {
        Self { watchers: HashMap::new() }
    }
}

pub async fn start_watching(app: AppHandle) {
    let state = app.state::<AppState>();

    // Seed watch paths from defaults if DB has none
    {
        let db = state.db.lock().unwrap();
        let existing = db.get_watch_paths().unwrap_or_default();
        if existing.is_empty() {
            let defaults = config::default_watch_paths();
            info!("Seeding {} default watch paths", defaults.len());
            for (path, label) in &defaults {
                let path_str = path.to_str().unwrap_or("");
                if let Err(e) = db.add_watch_path(path_str, Some(label)) {
                    warn!("Could not add default path {:?}: {}", path, e);
                }
            }
        }
    }

    // Load all enabled paths and start watchers
    let paths_to_watch: Vec<PathBuf> = {
        let db = state.db.lock().unwrap();
        db.get_watch_paths()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.enabled)
            .map(|p| PathBuf::from(p.path))
            .collect()
    };

    info!("Starting watchers for {} paths", paths_to_watch.len());
    for path in paths_to_watch {
        if let Err(e) = watch_path(app.clone(), path.clone()) {
            error!("Failed to watch {:?}: {}", path, e);
        }
    }
}

pub fn watch_path(app: AppHandle, path: PathBuf) -> Result<()> {
    if !path.exists() {
        warn!("Watch path does not exist, skipping: {:?}", path);
        return Ok(());
    }

    let (tx, rx) = mpsc::channel();

    // Use notify's recommended watcher with a 500ms debounce.
    // poll_interval only applies if the platform falls back to polling.
    let mut watcher = RecommendedWatcher::new(
        tx,
        Config::default()
            .with_poll_interval(Duration::from_secs(2))
            .with_compare_contents(false),
    )?;

    watcher.watch(&path, RecursiveMode::Recursive)?;
    info!("Watching: {:?}", path);

    let app_clone = app.clone();
    let path_clone = path.clone();

    std::thread::spawn(move || {
        // Rate limiter state
        let mut events_this_second: u32 = 0;
        let mut window_start = Instant::now();
        let mut dropped_count: u32 = 0;

        for result in &rx {
            match result {
                Ok(event) => {
                    // Rate limit: reset counter every second
                    if window_start.elapsed() >= Duration::from_secs(1) {
                        if dropped_count > 0 {
                            warn!(
                                "Rate limit: dropped {} events in last second from {:?}",
                                dropped_count, path_clone
                            );
                            dropped_count = 0;
                        }
                        events_this_second = 0;
                        window_start = Instant::now();
                    }

                    if events_this_second >= MAX_EVENTS_PER_SEC {
                        dropped_count += 1;
                        continue;
                    }

                    events_this_second += 1;
                    handle_notify_event(&app_clone, event);
                }
                Err(e) => {
                    error!("Watch error on {:?}: {}", path_clone, e);
                    // Don't break — transient errors (e.g. permission denied on
                    // a subdirectory) shouldn't kill the entire watcher.
                }
            }
        }
        info!("Watcher thread exiting for {:?}", path_clone);
    });

    // Store the watcher to prevent it being dropped
    let state = app.state::<AppState>();
    if let Ok(mut watcher_state) = state.watcher.lock() {
        watcher_state.watchers.insert(path, watcher);
    }

    Ok(())
}

fn handle_notify_event(app: &AppHandle, event: notify::Event) {
    let event_type = match event.kind {
        EventKind::Create(_) => "create",
        EventKind::Modify(_) => "modify",
        EventKind::Remove(_) => "delete",
        EventKind::Access(_) => return, // skip pure reads — too noisy
        EventKind::Other     => "other",
        _ => return,
    };

    for path in &event.paths {
        // Skip common noise: editor swap files, macOS metadata, etc.
        if is_noise_path(path) {
            debug!("Skipping noise path: {:?}", path);
            continue;
        }

        let tool = attribution::attribute_path(path)
            .unwrap_or("Unknown")
            .to_string();

        let size_bytes = if event_type != "delete" {
            std::fs::metadata(path).ok().map(|m| m.len() as i64)
        } else {
            None
        };

        let file_event = FileEvent {
            id: Uuid::new_v4().to_string(),
            path: path.to_string_lossy().to_string(),
            tool: tool.clone(),
            event_type: event_type.to_string(),
            timestamp: Utc::now(),
            size_bytes,
        };

        debug!("Event: {} {:?} ({})", event_type, path, tool);

        // Write to DB — use try_lock to avoid blocking the watcher thread
        // if the DB lock is held by a command handler
        let state = app.state::<AppState>();
        match state.db.try_lock() {
            Ok(db) => {
                if let Err(e) = db.insert_event(&file_event) {
                    error!("DB insert error: {}", e);
                }
            }
            Err(_) => {
                // Lock contention — retry once after a short yield
                std::thread::sleep(Duration::from_millis(5));
                if let Ok(db) = state.db.try_lock() {
                    let _ = db.insert_event(&file_event);
                } else {
                    warn!("DB lock contention, dropping event for {:?}", path);
                }
            }
        }

        // Emit to frontend — non-blocking, fails silently if no listeners
        let _ = app.emit("file-event", &file_event);
    }
}

/// Returns true for paths that generate high noise with no signal value.
fn is_noise_path(path: &std::path::Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();

    // Editor temp/swap files
    if name.ends_with(".swp") || name.ends_with(".swx") || name.ends_with("~") {
        return true;
    }
    // macOS metadata
    if name.starts_with("._") || name == ".DS_Store" {
        return true;
    }
    // Windows thumbs/index
    if name.eq_ignore_ascii_case("Thumbs.db") || name.eq_ignore_ascii_case("desktop.ini") {
        return true;
    }
    // Lock files
    if name.ends_with(".lock") {
        return true;
    }
    // Node.js / Python cache
    if name == "__pycache__" || name == ".pytest_cache" {
        return true;
    }

    false
}
