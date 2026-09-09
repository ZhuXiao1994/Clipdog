// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod domain;
mod storage;
mod services;
mod error;
mod events;
mod commands;
mod platform;
mod i18n;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--startup-tray".into()])))
        .setup(|app| {
            use tauri::{Emitter, Manager, menu::{MenuBuilder, MenuItemBuilder}, tray::{MouseButton, TrayIconBuilder, TrayIconEvent}, WindowEvent};
            let database_path = app.path().app_data_dir()?.join("happyclipboard.db");
            let database = storage::Database::open(database_path).map_err(|error| error.to_string())?;
            database.initialize().map_err(|error| error.to_string())?;
            let monitoring_enabled = database.get_setting("monitoring_enabled").ok().flatten().map(|value| value != "false").unwrap_or(true);
            let language = database.get_setting("language").ok().flatten().unwrap_or_else(|| "zh".into());
            let tray = crate::i18n::tray_text(&language);
            let state = commands::AppState { database: std::sync::Arc::new(std::sync::Mutex::new(database)), monitoring: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(monitoring_enabled)) };
            app.manage(state);
            let state = app.state::<commands::AppState>();
            platform::start_from_state(app.handle().clone(), &state);
            let show = MenuItemBuilder::with_id("show", tray.show).build(app)?;
            let quick = MenuItemBuilder::with_id("quick", tray.quick).build(app)?;
            let quit = MenuItemBuilder::with_id("quit", tray.quit).build(app)?;
            let menu = MenuBuilder::new(app).items(&[&show, &quick, &quit]).build()?;
            let app_handle = app.handle().clone();
            TrayIconBuilder::new().icon(tauri::include_image!("icons/32x32.png")).tooltip(tray.tooltip).menu(&menu).show_menu_on_left_click(false).on_tray_icon_event(move |_tray, event| {
                if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = event {
                    if platform::tray_behavior::should_show_main_window(MouseButton::Left, true) {
                        if let Some(window) = app_handle.get_webview_window("main") { let _ = window.show(); let _ = window.set_focus(); }
                    }
                }
            }).on_menu_event(|app, event| {
                match event.id().as_ref() {
                    "show" => { if let Some(window) = app.get_webview_window("main") { let _ = window.show(); let _ = window.set_focus(); } }
                    "quick" => { let _ = app.emit(crate::events::OPEN_QUICK, ()); }
                    "quit" => app.exit(0),
                    _ => {}
                }
            }).build(app)?;
            if let Some(window) = app.get_webview_window("main") {
                let window_for_event = window.clone();
                window.on_window_event(move |event| { if let WindowEvent::CloseRequested { api, .. } = event { api.prevent_close(); let _ = window_for_event.hide(); } });
                if std::env::args().any(|argument| argument == "--startup-tray") { let _ = window.hide(); }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_history,
            commands::list_pinned,
            commands::list_removed,
            commands::list_rules,
            commands::save_rules,
            commands::create_pinned,
            commands::copy_text,
            commands::delete_pinned,
            commands::update_pinned,
            commands::delete_history,
            commands::reorder_pinned,
            commands::restore_removed,
            commands::delete_removed,
            commands::clear_removed,
            commands::get_setting,
            commands::set_setting,
            commands::set_monitoring
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
