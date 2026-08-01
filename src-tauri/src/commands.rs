use crate::error::AppError;
use crate::events::{MonitoringState, MONITORING_STATE_CHANGED};
use crate::services::ClipboardService;
use crate::storage::Database;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

pub struct AppState { pub database: std::sync::Mutex<Database> }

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
pub fn create_pinned(state: State<'_, AppState>, content: String, created_at: String) -> Result<i64, AppError> {
    let db = state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?;
    ClipboardService::record_text(&db, &content, &created_at)?;
    Ok(db.insert_pinned(&content, &crate::domain::hash_text(&content), &created_at, "manual")?)
}

#[tauri::command]
pub fn delete_pinned(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.move_pinned_to_removed(id, "manual delete")?;
    Ok(())
}

#[tauri::command]
pub fn restore_removed(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.database.lock().map_err(|_| AppError { code: "state_error".into(), message: "database lock poisoned".into() })?.restore_removed(id)?;
    Ok(())
}

#[tauri::command]
pub fn set_monitoring(app: AppHandle, enabled: bool) -> Result<MonitoringState, AppError> {
    app.emit(MONITORING_STATE_CHANGED, MonitoringState { enabled }).map_err(|error| AppError { code: "event_error".into(), message: error.to_string() })?;
    Ok(MonitoringState { enabled })
}
