use std::path::Path;
use rusqlite::{Connection, params};
use serde_json;
use crate::metrics::Report;

/// A stored baseline snapshot (includes full JSON payload).
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Unique identifier for this snapshot.
    pub id: String,
    /// Human-readable label.
    pub label: String,
    /// ISO 8601 timestamp.
    pub created_at: String,
    /// The serialized report JSON.
    pub report_json: String,
}

/// A lightweight snapshot summary (no JSON payload).
#[derive(Debug, Clone)]
pub struct SnapshotInfo {
    /// Unique identifier for this snapshot.
    pub id: String,
    /// Human-readable label.
    pub label: String,
    /// ISO 8601 timestamp.
    pub created_at: String,
}

/// Storage backend for historical metrics.
pub struct Storage {
    conn: Connection,
}

impl Storage {
    /// Open (or create) the SQLite database at `path`.
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.init_schema()?;
        Ok(storage)
    }

    /// Open an in-memory database (for testing).
    pub fn open_memory() -> Result<Self, rusqlite::Error> {
        let conn = Connection::open_in_memory()?;
        let storage = Self { conn };
        storage.init_schema()?;
        Ok(storage)
    }

    /// Initialize the database schema.
    fn init_schema(&self) -> Result<(), rusqlite::Error> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS snapshots (
                id TEXT PRIMARY KEY,
                label TEXT NOT NULL,
                created_at TEXT NOT NULL,
                report_json TEXT NOT NULL
            );"
        )?;
        Ok(())
    }

    /// Save a report snapshot with the given ID and label.
    pub fn save_snapshot(
        &self,
        id: &str,
        label: &str,
        report: &Report,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string(report)?;
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR REPLACE INTO snapshots (id, label, created_at, report_json) VALUES (?1, ?2, ?3, ?4)",
            params![id, label, now, json],
        )?;
        Ok(())
    }

    /// Load a snapshot by ID.
    pub fn load_snapshot(&self, id: &str) -> Result<Option<Snapshot>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, label, created_at, report_json FROM snapshots WHERE id = ?1"
        )?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Snapshot {
                id: row.get(0)?,
                label: row.get(1)?,
                created_at: row.get(2)?,
                report_json: row.get(3)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// List snapshot summaries (id, label, created_at) without loading JSON payloads.
    /// Results are ordered oldest-to-newest by `created_at`.
    pub fn list_snapshots(&self) -> Result<Vec<SnapshotInfo>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, label, created_at FROM snapshots ORDER BY created_at ASC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SnapshotInfo {
                id: row.get(0)?,
                label: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    /// Load all reports ordered oldest→newest as (epoch_days_f64, report) pairs for trend analysis.
    pub fn load_trend_data(&self) -> Result<Vec<(f64, Report)>, Box<dyn std::error::Error>> {
        let mut stmt = self.conn.prepare(
            "SELECT created_at, report_json FROM snapshots ORDER BY created_at ASC"
        )?;
        let rows = stmt.query_map([], |row| {
            let ts: String = row.get(0)?;
            let json: String = row.get(1)?;
            Ok((ts, json))
        })?;

        let mut result = Vec::new();
        for row in rows {
            let (ts, json) = row?;
            let report: Report = serde_json::from_str(&json)?;
            let x = parse_epoch_days(&ts);
            result.push((x, report));
        }
        Ok(result)
    }
}

/// Parse an RFC 3339 timestamp string into days since Unix epoch (as f64).
fn parse_epoch_days(ts: &str) -> f64 {
    use chrono::DateTime;
    DateTime::parse_from_rfc3339(ts)
        .map(|dt| dt.timestamp() as f64 / 86400.0)
        .unwrap_or(0.0)
}

/// Return the default database file path.
/// Uses `XDG_DATA_HOME` (Linux) or `APPDATA` (Windows) when set;
/// otherwise falls back to `$HOME/.rust-stats-generator` to preserve
/// the original hidden-directory convention on Unix.
pub fn default_db_path() -> std::path::PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        return std::path::PathBuf::from(xdg).join("rust-stats-generator").join("metrics.db");
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return std::path::PathBuf::from(appdata).join("rust-stats-generator").join("metrics.db");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".rust-stats-generator").join("metrics.db")
}
