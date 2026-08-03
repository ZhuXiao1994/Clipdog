use crate::commands::AppState;
use crate::events::{CLIPBOARD_UPDATED, PINNED_UPDATED};
use crate::services::{ClipboardService, RuleService};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub(crate) mod tray_behavior;

pub fn normalize_text(content: &str) -> String { content.replace("\r\n", "\n").replace('\r', "\n") }

#[allow(dead_code)]
pub fn parse_hotkey(value: &str) -> Option<(bool, bool, bool, String)> {
    let mut ctrl = false; let mut shift = false; let mut alt = false; let mut key = None;
    for part in value.split('+').map(str::trim).filter(|part| !part.is_empty()) {
        match part.to_ascii_lowercase().as_str() { "ctrl" => ctrl = true, "shift" => shift = true, "alt" => alt = true, _ if part.len() == 1 && part.chars().all(|c| c.is_ascii_alphanumeric()) => key = Some(part.to_ascii_uppercase()), _ => return None }
    }
    key.map(|key| (ctrl, shift, alt, key))
}

pub fn start_clipboard_monitor(app: AppHandle, state: Arc<Mutex<crate::storage::Database>>, monitoring: Arc<AtomicBool>) {
    thread::spawn(move || {
        let Ok(mut clipboard) = arboard::Clipboard::new() else { return; };
        if let Ok(database) = state.lock() {
            let now = now_string();
            let retention_days = database.get_setting("history_retention_days").ok().flatten().and_then(|value| value.parse::<i64>().ok()).filter(|days| *days > 0).unwrap_or(30);
            let _ = database.delete_history_before(&retention_cutoff(&now, retention_days));
        }
        let mut last_text = String::new();
        loop {
            if monitoring.load(Ordering::Relaxed) {
                if let Ok(text) = clipboard.get_text() {
                    let text = normalize_text(&text);
                    if !text.is_empty() && text != last_text {
                        last_text = text.clone();
                        if let Ok(database) = state.lock() {
                            let now = now_string();
                            if ClipboardService::record_text(&database, &text, &now).is_ok() {
                                let retention_days = database.get_setting("history_retention_days").ok().flatten().and_then(|value| value.parse::<i64>().ok()).filter(|days| *days > 0).unwrap_or(30);
                                let _ = database.delete_history_before(&retention_cutoff(&now, retention_days));
                                let _ = RuleService::apply(&database, &text, &crate::domain::hash_text(&text), &now);
                                let _ = app.emit(CLIPBOARD_UPDATED, ());
                                let _ = app.emit(PINNED_UPDATED, ());
                            }
                        }
                    }
                }
            }
            thread::sleep(Duration::from_millis(500));
        }
    });
}

fn now_string() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn retention_cutoff(now: &str, days: i64) -> String {
    chrono::DateTime::parse_from_rfc3339(now).map(|value| (value - chrono::Duration::days(days)).to_rfc3339()).unwrap_or_else(|_| now.to_string())
}

pub fn start_from_state(app: AppHandle, state: &AppState) { start_clipboard_monitor(app, state.database.clone(), state.monitoring.clone()); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_clipboard_text_without_changing_content() { assert_eq!(normalize_text(" hello\r\n"), " hello\n"); }
    #[test]
    fn parses_supported_hotkey_parts() { assert_eq!(parse_hotkey("Ctrl+Shift+V"), Some((true, true, false, "V".to_string()))); assert_eq!(parse_hotkey("invalid"), None); }
    #[test]
    fn calculates_history_retention_cutoff() { assert_eq!(retention_cutoff("2026-08-01T10:00:00+00:00", 30), "2026-07-02T10:00:00+00:00"); }
}
