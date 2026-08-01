use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RulePeriod { Daily, Weekly, Monthly }

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleMethod { Threshold, TopN }

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct AutoRule {
    pub id: i64,
    pub enabled: bool,
    pub period: RulePeriod,
    pub method: RuleMethod,
    pub threshold: Option<i64>,
    pub top_n: Option<i64>,
}

impl AutoRule {
    pub fn matches(&self, count: i64, is_top_n: bool) -> bool {
        if !self.enabled { return false; }
        match self.method {
            RuleMethod::Threshold => count >= self.threshold.unwrap_or(1),
            RuleMethod::TopN => is_top_n,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct ClipboardEntry {
    pub id: i64,
    pub content: String,
    pub content_hash: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct PinnedEntry {
    pub id: i64,
    pub content: String,
    pub content_hash: String,
    pub created_at: String,
    pub updated_at: String,
    pub source: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct RemovedEntry {
    pub id: i64,
    pub content: String,
    pub content_hash: String,
    pub pinned_at: String,
    pub removed_at: String,
    pub source: String,
    pub reason: String,
}

pub fn hash_text(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    digest[..8].iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn is_valid_clipboard_text(content: &str) -> bool { !content.trim().is_empty() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_text_stably_as_lowercase_hex() { assert_eq!(hash_text("hello"), "2cf24dba5fb0a30e"); }

    #[test]
    fn whitespace_only_content_is_rejected() {
        assert!(!is_valid_clipboard_text(" \n\t"));
        assert!(is_valid_clipboard_text("hello"));
    }

    #[test]
    fn rule_value_matches_its_selected_method() {
        let threshold = AutoRule { id: 1, enabled: true, period: RulePeriod::Daily, method: RuleMethod::Threshold, threshold: Some(3), top_n: None };
        assert!(threshold.matches(3, false));
        assert!(!threshold.matches(2, true));
    }
}
