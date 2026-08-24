use crate::domain::{ClipboardEntry, PinnedEntry, RemovedEntry};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("failed to create storage directory: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Database { path: PathBuf }

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        Ok(Self { path })
    }

    pub fn initialize(&self) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute_batch("PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS clipboard_entries (id INTEGER PRIMARY KEY AUTOINCREMENT, content TEXT NOT NULL, content_hash TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS idx_clipboard_created_at ON clipboard_entries(created_at);
            CREATE INDEX IF NOT EXISTS idx_clipboard_hash ON clipboard_entries(content_hash);
            CREATE TABLE IF NOT EXISTS pinned_entries (id INTEGER PRIMARY KEY AUTOINCREMENT, content TEXT NOT NULL, content_hash TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, source TEXT NOT NULL, sort_order INTEGER NOT NULL);
            CREATE INDEX IF NOT EXISTS idx_pinned_order ON pinned_entries(sort_order, id);
            CREATE TABLE IF NOT EXISTS removed_entries (id INTEGER PRIMARY KEY AUTOINCREMENT, content TEXT NOT NULL, content_hash TEXT NOT NULL, pinned_at TEXT NOT NULL, removed_at TEXT NOT NULL, source TEXT NOT NULL, reason TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS auto_rules (id INTEGER PRIMARY KEY AUTOINCREMENT, enabled INTEGER NOT NULL, period TEXT NOT NULL, method TEXT NOT NULL, threshold INTEGER, top_n INTEGER);
            CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            INSERT OR IGNORE INTO settings(key, value) VALUES ('history_retention_days', '30'), ('selection_mode', 'checkbox'), ('monitoring_enabled', 'true'), ('main_hotkey', 'CommandOrControl+Shift+V'), ('pinned_hotkey', 'CommandOrControl+Shift+B');")?;
        Ok(())
    }

    pub fn insert_history(&self, content: &str, hash: &str, created_at: &str) -> Result<i64, StorageError> {
        let connection = self.connection()?;
        connection.execute("INSERT INTO clipboard_entries(content, content_hash, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)", params![content, hash, created_at])?;
        Ok(connection.last_insert_rowid())
    }

    pub fn list_history(&self, date: &str, query: &str) -> Result<Vec<ClipboardEntry>, StorageError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, content, content_hash, created_at, updated_at FROM clipboard_entries WHERE created_at LIKE ?1 AND content LIKE ?2 ORDER BY created_at DESC, id DESC")?;
        let rows = statement.query_map(params![format!("{date}%"), format!("%{query}%")], |row| Ok(ClipboardEntry { id: row.get(0)?, content: row.get(1)?, content_hash: row.get(2)?, created_at: row.get(3)?, updated_at: row.get(4)? }))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn history_count(&self, hash: &str, since: &str) -> Result<i64, StorageError> {
        let connection = self.connection()?;
        Ok(connection.query_row("SELECT COUNT(*) FROM clipboard_entries WHERE content_hash = ?1 AND created_at >= ?2", params![hash, since], |row| row.get(0))?)
    }

    pub fn top_hashes(&self, since: &str, limit: i64) -> Result<Vec<String>, StorageError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT content_hash FROM clipboard_entries WHERE created_at >= ?1 GROUP BY content_hash ORDER BY COUNT(*) DESC, content_hash ASC LIMIT ?2")?;
        let rows = statement.query_map(params![since, limit], |row| row.get(0))?;
        Ok(rows.collect::<Result<Vec<String>, _>>()?)
    }

    pub fn list_rules(&self) -> Result<Vec<crate::domain::AutoRule>, StorageError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, enabled, period, method, threshold, top_n FROM auto_rules ORDER BY id ASC")?;
        let rows = statement.query_map([], |row| {
            let period = match row.get::<_, String>(2)?.as_str() { "weekly" => crate::domain::RulePeriod::Weekly, "monthly" => crate::domain::RulePeriod::Monthly, _ => crate::domain::RulePeriod::Daily };
            let method = match row.get::<_, String>(3)?.as_str() { "top_n" => crate::domain::RuleMethod::TopN, _ => crate::domain::RuleMethod::Threshold };
            Ok(crate::domain::AutoRule { id: row.get(0)?, enabled: row.get::<_, i64>(1)? != 0, period, method, threshold: row.get(4)?, top_n: row.get(5)? })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn save_rules(&self, rules: &[crate::domain::AutoRule]) -> Result<(), StorageError> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM auto_rules", [])?;
        for rule in rules {
            let period = match rule.period { crate::domain::RulePeriod::Daily => "daily", crate::domain::RulePeriod::Weekly => "weekly", crate::domain::RulePeriod::Monthly => "monthly" };
            let method = match rule.method { crate::domain::RuleMethod::Threshold => "threshold", crate::domain::RuleMethod::TopN => "top_n" };
            transaction.execute("INSERT INTO auto_rules(enabled, period, method, threshold, top_n) VALUES (?1, ?2, ?3, ?4, ?5)", params![rule.enabled as i64, period, method, rule.threshold, rule.top_n])?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn is_hash_pinned(&self, hash: &str) -> Result<bool, StorageError> {
        let connection = self.connection()?;
        Ok(connection.query_row("SELECT EXISTS(SELECT 1 FROM pinned_entries WHERE content_hash = ?1)", params![hash], |row| row.get::<_, i64>(0))? != 0)
    }

    pub fn insert_pinned(&self, content: &str, hash: &str, created_at: &str, source: &str) -> Result<i64, StorageError> {
        let connection = self.connection()?;
        let order: i64 = connection.query_row("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM pinned_entries", [], |row| row.get(0))?;
        connection.execute("INSERT INTO pinned_entries(content, content_hash, created_at, updated_at, source, sort_order) VALUES (?1, ?2, ?3, ?3, ?4, ?5)", params![content, hash, created_at, source, order])?;
        Ok(connection.last_insert_rowid())
    }

    pub fn update_pinned(&self, id: i64, content: &str, hash: &str, updated_at: &str) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute("UPDATE pinned_entries SET content = ?1, content_hash = ?2, updated_at = ?3 WHERE id = ?4", params![content, hash, updated_at, id])?;
        Ok(())
    }

    pub fn update_pinned_sort_orders(&self, orders: &[(i64, i64)]) -> Result<(), StorageError> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        for (id, order) in orders { transaction.execute("UPDATE pinned_entries SET sort_order = ?1 WHERE id = ?2", params![order, id])?; }
        transaction.commit()?;
        Ok(())
    }

    pub fn delete_history(&self, id: i64) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute("DELETE FROM clipboard_entries WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_history_before(&self, cutoff: &str) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute("DELETE FROM clipboard_entries WHERE created_at < ?1", params![cutoff])?;
        Ok(())
    }

    pub fn list_pinned(&self, query: &str) -> Result<Vec<PinnedEntry>, StorageError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, content, content_hash, created_at, updated_at, source, sort_order FROM pinned_entries WHERE content LIKE ?1 ORDER BY sort_order ASC, id DESC")?;
        let rows = statement.query_map(params![format!("%{query}%")], |row| Ok(PinnedEntry { id: row.get(0)?, content: row.get(1)?, content_hash: row.get(2)?, created_at: row.get(3)?, updated_at: row.get(4)?, source: row.get(5)?, sort_order: row.get(6)? }))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn move_pinned_to_removed(&self, id: i64, reason: &str) -> Result<(), StorageError> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        let item = transaction.query_row("SELECT content, content_hash, created_at, source FROM pinned_entries WHERE id = ?1", params![id], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, String>(3)?)))?;
        transaction.execute("INSERT INTO removed_entries(content, content_hash, pinned_at, removed_at, source, reason) VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?4, ?5)", params![item.0, item.1, item.2, item.3, reason])?;
        transaction.execute("DELETE FROM pinned_entries WHERE id = ?1", params![id])?;
        transaction.commit()?;
        Ok(())
    }

    pub fn list_removed(&self, query: &str) -> Result<Vec<RemovedEntry>, StorageError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, content, content_hash, pinned_at, removed_at, source, reason FROM removed_entries WHERE content LIKE ?1 ORDER BY removed_at DESC, id DESC")?;
        let rows = statement.query_map(params![format!("%{query}%")], |row| Ok(RemovedEntry { id: row.get(0)?, content: row.get(1)?, content_hash: row.get(2)?, pinned_at: row.get(3)?, removed_at: row.get(4)?, source: row.get(5)?, reason: row.get(6)? }))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn restore_removed(&self, id: i64) -> Result<(), StorageError> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        let item = transaction.query_row("SELECT content, content_hash, pinned_at, source FROM removed_entries WHERE id = ?1", params![id], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, String>(3)?)))?;
        let order: i64 = transaction.query_row("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM pinned_entries", [], |row| row.get(0))?;
        transaction.execute("INSERT INTO pinned_entries(content, content_hash, created_at, updated_at, source, sort_order) VALUES (?1, ?2, ?3, ?3, ?4, ?5)", params![item.0, item.1, item.2, item.3, order])?;
        transaction.execute("DELETE FROM removed_entries WHERE id = ?1", params![id])?;
        transaction.commit()?;
        Ok(())
    }

    pub fn delete_removed(&self, id: i64) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute("DELETE FROM removed_entries WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_removed(&self) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute("DELETE FROM removed_entries", [])?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let connection = self.connection()?;
        Ok(connection.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |row| row.get(0)).optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        let connection = self.connection()?;
        connection.execute("INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value", params![key, value])?;
        Ok(())
    }

    fn connection(&self) -> Result<Connection, StorageError> { Ok(Connection::open(&self.path)?) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    fn temp_database_path() -> std::path::PathBuf { let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(); std::env::temp_dir().join(format!("happy-clipboard-test-{suffix}.db")) }

    #[test]
    fn initializes_new_schema_and_lists_filtered_history() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        db.insert_history("alpha", "hash-a", "2026-08-01T10:00:00Z").unwrap(); db.insert_history("beta", "hash-b", "2026-08-01T11:00:00Z").unwrap();
        let entries = db.list_history("2026-08-01", "alp").unwrap(); assert_eq!(entries.len(), 1); assert_eq!(entries[0].content, "alpha");
        drop(db); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn restores_removed_entry_into_pinned_entries() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        let pinned_id = db.insert_pinned("alpha", "hash-a", "2026-08-01T10:00:00Z", "manual").unwrap(); db.move_pinned_to_removed(pinned_id, "manual delete").unwrap();
        let removed = db.list_removed("").unwrap(); assert_eq!(removed.len(), 1); db.restore_removed(removed[0].id).unwrap();
        assert_eq!(db.list_pinned("").unwrap().len(), 1); assert!(db.list_removed("").unwrap().is_empty());
        drop(db); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn counts_history_and_returns_top_hashes() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        db.insert_history("a", "hash-a", "2026-08-01T10:00:00Z").unwrap();
        db.insert_history("b", "hash-a", "2026-08-01T11:00:00Z").unwrap();
        db.insert_history("c", "hash-b", "2026-08-01T12:00:00Z").unwrap();
        assert_eq!(db.history_count("hash-a", "2026-08-01T00:00:00Z").unwrap(), 2);
        assert_eq!(db.top_hashes("2026-08-01T00:00:00Z", 1).unwrap(), vec!["hash-a"]);
        drop(db); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn updates_pinned_content_and_sort_order() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        let first = db.insert_pinned("first", "hash-1", "2026-08-01T10:00:00Z", "manual").unwrap();
        let second = db.insert_pinned("second", "hash-2", "2026-08-01T11:00:00Z", "manual").unwrap();
        db.update_pinned(first, "edited", "hash-e", "2026-08-01T12:00:00Z").unwrap();
        db.update_pinned_sort_orders(&[(second, 0), (first, 1)]).unwrap();
        let items = db.list_pinned("").unwrap(); assert_eq!(items[0].id, second); assert_eq!(items[1].content, "edited");
        drop(db); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn permanently_deletes_removed_entry_and_clears_recycle_bin() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        let first = db.insert_pinned("first", "hash-1", "2026-08-01T10:00:00Z", "manual").unwrap();
        let second = db.insert_pinned("second", "hash-2", "2026-08-01T11:00:00Z", "manual").unwrap();
        db.move_pinned_to_removed(first, "manual delete").unwrap();
        db.move_pinned_to_removed(second, "manual delete").unwrap();
        let removed = db.list_removed("").unwrap(); assert_eq!(removed.len(), 2);
        db.delete_removed(removed[0].id).unwrap(); assert_eq!(db.list_removed("").unwrap().len(), 1);
        db.clear_removed().unwrap(); assert!(db.list_removed("").unwrap().is_empty());
        drop(db); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn removes_history_older_than_cutoff() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        db.insert_history("old", "hash-old", "2026-07-01T10:00:00Z").unwrap();
        db.insert_history("new", "hash-new", "2026-08-01T10:00:00Z").unwrap();
        db.delete_history_before("2026-08-01T00:00:00Z").unwrap();
        let entries = db.list_history("2026-08-01", "").unwrap(); assert_eq!(entries.len(), 1); assert_eq!(entries[0].content, "new");
        drop(db); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn persists_settings() {
        let path = temp_database_path(); let db = Database::open(&path).unwrap(); db.initialize().unwrap();
        assert_eq!(db.get_setting("monitoring_enabled").unwrap().as_deref(), Some("true"));
        db.set_setting("monitoring_enabled", "false").unwrap();
        assert_eq!(db.get_setting("monitoring_enabled").unwrap().as_deref(), Some("false"));
        drop(db); let _ = std::fs::remove_file(path);
    }
}
