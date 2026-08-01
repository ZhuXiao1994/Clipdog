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
        let parsed = chrono::DateTime::parse_from_rfc3339(now).map(|value| value.with_timezone(&chrono::Utc));
        match (period, parsed) {
            (RulePeriod::Daily, Ok(value)) => format!("{}T00:00:00Z", value.date_naive()),
            (RulePeriod::Weekly, Ok(value)) => (value - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            (RulePeriod::Monthly, Ok(value)) => (value - chrono::Duration::days(30)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            (_, Err(_)) => now.to_string(),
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

    pub fn apply(db: &Database, content: &str, hash: &str, now: &str) -> Result<bool, StorageError> {
        if db.is_hash_pinned(hash)? { return Ok(false); }
        let rules = db.list_rules()?;
        for rule in rules {
            if !rule.enabled { continue; }
            let since = Self::window_start(rule.period, now);
            let count = db.history_count(hash, &since)?;
            let is_top_n = rule.top_n.map(|limit| db.top_hashes(&since, limit).map(|hashes| hashes.iter().any(|item| item == hash))).transpose()?.unwrap_or(false);
            if Self::qualifies(&rule, count, is_top_n) {
                db.insert_pinned(content, hash, now, Self::source_for(rule.period))?;
                return Ok(true);
            }
        }
        Ok(false)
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
    fn weekly_and_monthly_windows_use_calendar_offsets() {
        assert_eq!(RuleService::window_start(RulePeriod::Weekly, "2026-08-01T15:00:00Z"), "2026-07-25T15:00:00Z");
        assert_eq!(RuleService::window_start(RulePeriod::Monthly, "2026-08-01T15:00:00Z"), "2026-07-02T15:00:00Z");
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

    #[test]
    fn applying_qualifying_rule_creates_an_auto_pinned_item() {
        let path = std::env::temp_dir().join(format!("happy-rule-{}.db", std::process::id()));
        let db = crate::storage::Database::open(&path).unwrap(); db.initialize().unwrap();
        let rule = AutoRule { id: 0, enabled: true, period: RulePeriod::Daily, method: RuleMethod::Threshold, threshold: Some(2), top_n: None };
        db.save_rules(&[rule]).unwrap();
        db.insert_history("same", "same-hash", "2026-08-01T09:00:00Z").unwrap();
        db.insert_history("same", "same-hash", "2026-08-01T10:00:00Z").unwrap();
        assert!(RuleService::apply(&db, "same", "same-hash", "2026-08-01T11:00:00Z").unwrap());
        assert_eq!(db.list_pinned("").unwrap()[0].source, "auto_daily");
        drop(db); let _ = std::fs::remove_file(path);
    }
}
