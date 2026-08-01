use serde::Serialize;

pub const CLIPBOARD_UPDATED: &str = "clipboard-updated";
pub const PINNED_UPDATED: &str = "pinned-updated";
pub const MONITORING_STATE_CHANGED: &str = "monitoring-state-changed";

#[derive(Debug, Clone, Serialize)]
pub struct MonitoringState { pub enabled: bool }
