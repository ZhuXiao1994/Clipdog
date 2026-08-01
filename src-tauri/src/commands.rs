use crate::error::AppError;
use crate::events::{MonitoringState, MONITORING_STATE_CHANGED};
use crate::storage::Database;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

pub struct AppState { pub database: std::sync::Arc<std::sync::Mutex<Database>>, pub monitoring: std::sync::Arc<std::sync::atomic::AtomicBool> }

#[tauri::command]
pub fn list_history(state: State<'_, AppState>, date: String, query: String) -> Result<impl Serialize, AppError> {
    Ok(state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.list_history(&date, &query)?)
}

#[tauri::command]
pub fn list_pinned(state: State<'_, AppState>, query: String) -> Result<impl Serialize, AppError> {
    Ok(state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.list_pinned(&query)?)
}

#[tauri::command]
pub fn list_removed(state: State<'_, AppState>, query: String) -> Result<impl Serialize, AppError> {
    Ok(state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.list_removed(&query)?)
}

#[tauri::command]
pub fn list_rules(state: State<'_, AppState>) -> Result<impl Serialize, AppError> {
    Ok(state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.list_rules()?)
}

#[tauri::command]
pub fn save_rules(state: State<'_, AppState>, rules: Vec<crate::domain::AutoRule>) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.save_rules(&rules)?;
    Ok(())
}

#[tauri::command]
pub fn create_pinned(state: State<'_, AppState>, content: String, created_at: String) -> Result<i64, AppError> {
    let db = state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?;
    if content.trim().is_empty() { return Err(crate::services::ServiceError::EmptyText.into()); }
    Ok(db.insert_pinned(&content, &crate::domain::hash_text(&content), &created_at, "manual")?)
}

#[tauri::command]
pub fn copy_text(content: String) -> Result<(), AppError> {
    let mut clipboard = arboard::Clipboard::new().map_err(|error| AppError { code: "clipboard_error".into(), message: error.to_string() })?;
    clipboard.set_text(content).map_err(|error| AppError { code: "clipboard_error".into(), message: error.to_string() })?;
    Ok(())
}

#[tauri::command]
pub fn get_setting(state: State<'_, AppState>, key: String) -> Result<Option<String>, AppError> {
    Ok(state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.get_setting(&key)?)
}

#[tauri::command]
pub fn set_setting(state: State<'_, AppState>, key: String, value: String) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.set_setting(&key, &value)?;
    Ok(())
}

#[tauri::command]
pub fn delete_pinned(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.move_pinned_to_removed(id, "manual delete")?;
    Ok(())
}

#[tauri::command]
pub fn update_pinned(state: State<'_, AppState>, id: i64, content: String, updated_at: String) -> Result<(), AppError> {
    if content.trim().is_empty() { return Err(crate::services::ServiceError::EmptyText.into()); }
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.update_pinned(id, &content, &crate::domain::hash_text(&content), &updated_at)?;
    Ok(())
}

#[tauri::command]
pub fn delete_history(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.delete_history(id)?;
    Ok(())
}

#[tauri::command]
pub fn reorder_pinned(state: State<'_, AppState>, orders: Vec<(i64, i64)>) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.update_pinned_sort_orders(&orders)?;
    Ok(())
}

#[tauri::command]
pub fn restore_removed(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.restore_removed(id)?;
    Ok(())
}

#[tauri::command]
pub fn delete_removed(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.delete_removed(id)?;
    Ok(())
}

#[tauri::command]
pub fn clear_removed(state: State<'_, AppState>) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.clear_removed()?;
    Ok(())
}

#[tauri::command]
pub fn set_monitoring(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<MonitoringState, AppError> {
    state.monitoring.store(enabled, std::sync::atomic::Ordering::Relaxed);
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.set_setting("monitoring_enabled", if enabled { "true" } else { "false" })?;
    app.emit(MONITORING_STATE_CHANGED, MonitoringState { enabled }).map_err(|error| AppError { code: "event_error".into(), message: error.to_string() })?;
    Ok(MonitoringState { enabled })
}
