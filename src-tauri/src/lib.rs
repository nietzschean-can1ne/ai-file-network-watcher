mod commands;
mod db;
mod watcher;
mod config;
mod attribution;
mod network;
#[cfg(test)]
mod tests;

use tauri::{
    Manager,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_log::{Target, TargetKind, RotationStrategy};
use std::sync::Mutex;
use log::{error, info, warn};
use db::Database;
use watcher::WatcherState;

pub struct AppState {
    pub db: Mutex<Database>,
    pub watcher: Mutex<WatcherState>,
}

pub fn run() {
    // Install a panic hook that logs the panic before the process dies.
    // This runs before Tauri initializes so it catches setup panics too.
    std::panic::set_hook(Box::new(|info| {
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .unwrap_or("unknown panic payload");
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        // log:: may not be initialized yet — also write to stderr so it's
        // visible in the terminal and in Windows Event Log.
        eprintln!("PANIC at {}: {}", location, msg);
        log::error!("PANIC at {}: {}", location, msg);
    }));

    tauri::Builder::default()
        // ── Logging — writes to file AND stdout ──────────────────────────────
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    // Rotating file log in %APPDATA%\com.aifilenetworkwatcher.app\logs\
                    Target::new(TargetKind::LogDir { file_name: Some("ai-file-network-watcher".into()) }),
                    // Stdout for `npm run tauri dev` terminal output
                    Target::new(TargetKind::Stdout),
                    // Windows: also write to OutputDebugString (DebugView / WER)
                    Target::new(TargetKind::Webview),
                ])
                .rotation_strategy(RotationStrategy::KeepAll)
                .level(log::LevelFilter::Debug)
                .build(),
        )
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            info!("AI File and Network Watcher starting up");

            // Log platform info for debugging
            info!("Platform: {}", std::env::consts::OS);
            info!("App data dir: {:?}", app.path().app_data_dir());
            info!("Log dir: {:?}", app.path().app_log_dir());

            // Initialize database
            let db = match Database::new(app.handle()) {
                Ok(d) => { info!("Database initialized"); d }
                Err(e) => {
                    error!("Failed to initialize database: {}", e);
                    return Err(e.into());
                }
            };

            let watcher_state = WatcherState::new();

            app.manage(AppState {
                db: Mutex::new(db),
                watcher: Mutex::new(watcher_state),
            });

            // Start file watcher
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                info!("Starting file watcher");
                if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    tauri::async_runtime::block_on(watcher::start_watching(handle))
                })) {
                    error!("File watcher panicked: {:?}", e);
                }
            });

            // Start network monitor
            let net_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                info!("Starting network monitor");
                network::start_network_monitor(net_handle).await;
            });

            // Build tray icon
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("AI File and Network Watcher")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        info!("Quit requested via tray menu");
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            info!("Setup complete");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_events,
            commands::get_events_by_tool,
            commands::get_stats,
            commands::get_watch_paths,
            commands::add_watch_path,
            commands::remove_watch_path,
            commands::clear_events,
            commands::get_tools,
            commands::get_network_events,
            commands::get_network_events_by_provider,
            commands::get_network_stats,
            commands::clear_network_events,
            commands::get_providers,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                info!("Window close requested — hiding to tray");
                window.hide().unwrap();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
