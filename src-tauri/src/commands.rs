use crate::{
    attribution,
    db::{EventStats, FileEvent, NetworkEvent, NetworkStats, WatchPath},
    network,
    watcher, AppState,
};
use tauri::State;

#[tauri::command]
pub fn get_events(
    state: State<'_, AppState>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<FileEvent>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_events(limit.unwrap_or(100), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_events_by_tool(
    state: State<'_, AppState>,
    tool: String,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<FileEvent>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_events_by_tool(&tool, limit.unwrap_or(100), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> Result<EventStats, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_stats().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_watch_paths(state: State<'_, AppState>) -> Result<Vec<WatchPath>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_watch_paths().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_watch_path(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    label: Option<String>,
) -> Result<(), String> {
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.add_watch_path(&path, label.as_deref())
            .map_err(|e| e.to_string())?;
    }

    // Start watching the new path immediately
    let path_buf = std::path::PathBuf::from(&path);
    watcher::watch_path(app, path_buf).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn remove_watch_path(
    state: State<'_, AppState>,
    path: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.remove_watch_path(&path).map_err(|e| e.to_string())
    // Note: watcher cleanup happens on restart; notify watchers don't support
    // easy mid-run removal without a full watcher manager, which is v2 scope.
}

#[tauri::command]
pub fn clear_events(state: State<'_, AppState>) -> Result<i64, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.clear_events().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_tools(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    // Merge tools seen in DB with all known tools from attribution
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut db_tools = db.get_tools().map_err(|e| e.to_string())?;
    let known: Vec<String> = attribution::all_tools()
        .into_iter()
        .map(|s| s.to_string())
        .collect();
    for t in known {
        if !db_tools.contains(&t) {
            db_tools.push(t);
        }
    }
    db_tools.sort();
    Ok(db_tools)
}

// ── Network commands ──────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_network_events(
    state: State<'_, AppState>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<NetworkEvent>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_network_events(limit.unwrap_or(200), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_network_events_by_provider(
    state: State<'_, AppState>,
    provider: String,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<NetworkEvent>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_network_events_by_provider(&provider, limit.unwrap_or(200), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_network_stats(state: State<'_, AppState>) -> Result<NetworkStats, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_network_stats().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_network_events(state: State<'_, AppState>) -> Result<i64, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.clear_network_events().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_providers() -> Vec<serde_json::Value> {
    network::all_providers()
        .into_iter()
        .map(|(name, color)| serde_json::json!({ "name": name, "color": color }))
        .collect()
}
