use crate::domain::{hash_text, is_valid_clipboard_text, AutoRule, RuleMethod, RulePeriod};
use crate::storage::{Database, StorageError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("storage error: {0}")]
    Storage(#[from] StorageError),
    #[error("clipboard text is empty")]
    EmptyText,
}

pub struct ClipboardService;

impl ClipboardService {
    pub fn record_text(db: &Database, content: &str, created_at: &str) -> Result<i64, ServiceError> {
        if !is_valid_clipboard_text(content) { return Err(ServiceError::EmptyText); }
        let hash = hash_text(content);
        Ok(db.insert_history(content, &hash, created_at)?)
    }
}

pub struct RuleService;

impl RuleService {
    pub fn window_start(period: RulePeriod, now: &str) -> String {
        let date = now.get(..10).unwrap_or(now);
        match period {
            RulePeriod::Daily => format!("{date}T00:00:00Z"),
            RulePeriod::Weekly => format!("{date}T00:00:00Z"),
            RulePeriod::Monthly => format!("{date}T00:00:00Z"),
        }
    }

    pub fn qualifies(rule: &AutoRule, count: i64, is_top_n: bool) -> bool {
        rule.matches(count, is_top_n)
    }

    pub fn source_for(period: RulePeriod) -> &'static str {
        match period {
            RulePeriod::Daily => "auto_daily",
            RulePeriod::Weekly => "auto_weekly",
            RulePeriod::Monthly => "auto_monthly",
        }
    }

    pub fn method_label(method: RuleMethod) -> &'static str {
        match method { RuleMethod::Threshold => "threshold", RuleMethod::TopN => "top_n" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_window_starts_at_midnight() {
        assert_eq!(RuleService::window_start(RulePeriod::Daily, "2026-08-01T15:00:00Z"), "2026-08-01T00:00:00Z");
    }

    #[test]
    fn threshold_rule_qualifies_at_or_above_threshold() {
        let rule = AutoRule { id: 1, enabled: true, period: RulePeriod::Weekly, method: RuleMethod::Threshold, threshold: Some(3), top_n: None };
        assert!(RuleService::qualifies(&rule, 3, false));
        assert!(!RuleService::qualifies(&rule, 2, true));
    }

    #[test]
    fn top_n_rule_uses_rank_membership() {
        let rule = AutoRule { id: 2, enabled: true, period: RulePeriod::Monthly, method: RuleMethod::TopN, threshold: None, top_n: Some(10) };
        assert!(RuleService::qualifies(&rule, 1, true));
        assert!(!RuleService::qualifies(&rule, 1, false));
    }
}
