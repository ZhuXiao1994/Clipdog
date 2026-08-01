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
mod platform;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            use tauri::Manager;
            let database_path = app.path().app_data_dir()?.join("happyclipboard.db");
            let database = storage::Database::open(database_path).map_err(|error| error.to_string())?;
            database.initialize().map_err(|error| error.to_string())?;
            let state = commands::AppState { database: std::sync::Arc::new(std::sync::Mutex::new(database)), monitoring: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)) };
            app.manage(state);
            let state = app.state::<commands::AppState>();
            platform::start_from_state(app.handle().clone(), &state);
            Ok(())
        })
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
