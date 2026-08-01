// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

mod domain;
mod storage;
mod services;
mod error;
mod events;
mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let database_path = std::env::temp_dir().join("HappyClipboard").join("happyclipboard.db");
    let database = storage::Database::open(database_path).expect("database path must be available");
    database.initialize().expect("database schema must initialize");
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(commands::AppState { database: std::sync::Mutex::new(database) })
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::list_history,
            commands::list_pinned,
            commands::list_removed,
            commands::create_pinned,
            commands::copy_text,
            commands::delete_pinned,
            commands::restore_removed,
            commands::get_setting,
            commands::set_setting,
            commands::set_monitoring
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
