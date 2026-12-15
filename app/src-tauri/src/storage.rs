//! Local SQLite storage of context segments.

use std::path::Path;

use rusqlite::{Connection, params};
use serde::Serialize;

use crate::segmenter::Segment;
#[cfg(test)]
use crate::segmenter::Context;

pub const SCHEMA_VERSION: i32 = 3;

#[derive(Debug)]
pub enum StorageError {
    Sqlite(rusqlite::Error),
    /// The database was written by a newer Chronox: refused, never altered.
    UnknownSchema(i32),
    /// Integrity check failed: reported, never repaired silently.
    Corrupt(String),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(e) => write!(f, "SQLite error: {e}"),
            Self::UnknownSchema(v) => write!(f, "unknown database schema version {v}"),
            Self::Corrupt(msg) => write!(f, "database integrity check failed: {msg}"),
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sqlite(e)
    }
}

pub type Result<T> = std::result::Result<T, StorageError>;

/// A stored segment, as returned to the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredSegment {
    pub id: i64,
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub duration_us: u64,
    pub exe: String,
    pub title: Option<String>,
    pub active: bool,
    pub call: bool,
    pub private: bool,
}

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        let check: String = conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(StorageError::Corrupt(check));
        }
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;

        let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if !(0..=SCHEMA_VERSION).contains(&version) {
            return Err(StorageError::UnknownSchema(version));
        }
        // Each migration runs in its own transaction, in order.
        if version < 1 {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                    "CREATE TABLE segments (
                         id INTEGER PRIMARY KEY,
                         start_utc_ms INTEGER NOT NULL,
                         end_utc_ms INTEGER NOT NULL,
                         duration_us INTEGER NOT NULL CHECK (duration_us >= 0),
                         exe TEXT NOT NULL,
                         title TEXT,
                         active INTEGER NOT NULL CHECK (active IN (0, 1)),
                         CHECK (end_utc_ms >= start_utc_ms)
                     );
                     CREATE INDEX segments_by_start ON segments (start_utc_ms);
                     CREATE INDEX segments_by_end ON segments (end_utc_ms);
                     PRAGMA user_version = 1;",
            )?;
            tx.commit()?;
        }
        if version < 2 {
            // Decision 002: presence through a call (microphone or camera).
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "ALTER TABLE segments ADD COLUMN call INTEGER NOT NULL DEFAULT 0 CHECK (call IN (0, 1));
                 PRAGMA user_version = 2;",
            )?;
            tx.commit()?;
        }
        if version < 3 {
            // Exclusions and private mode: private time without context, and
            // the user's settings.
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "ALTER TABLE segments ADD COLUMN private INTEGER NOT NULL DEFAULT 0 CHECK (private IN (0, 1));
                 CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 PRAGMA user_version = 3;",
            )?;
            tx.commit()?;
        }
        Ok(Self { conn })
    }

    pub fn insert(&self, seg: &Segment) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO segments (start_utc_ms, end_utc_ms, duration_us, exe, title, active, call, private)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                seg.start_utc_ms,
                seg.end_utc_ms,
                seg.duration_us as i64,
                seg.context.exe,
                seg.context.title,
                seg.context.active,
                seg.context.call,
                seg.context.private,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Checkpoint: updates the end and duration of a segment. Idempotent, so a
    /// failed write can be retried without creating duplicates.
    /// Also rewrites the start: the idle rule can move a segment's bounds.
    pub fn update_end(&self, id: i64, seg: &Segment) -> Result<()> {
        self.conn.execute(
            "UPDATE segments SET start_utc_ms = ?2, end_utc_ms = ?3, duration_us = ?4 WHERE id = ?1",
            params![id, seg.start_utc_ms, seg.end_utc_ms, seg.duration_us as i64],
        )?;
        Ok(())
    }

    /// Segments overlapping `[from_utc_ms, to_utc_ms)`, oldest first.
    pub fn segments_between(&self, from_utc_ms: i64, to_utc_ms: i64) -> Result<Vec<StoredSegment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_utc_ms, end_utc_ms, duration_us, exe, title, active, call, private
             FROM segments
             WHERE start_utc_ms < ?2 AND end_utc_ms >= ?1
             ORDER BY start_utc_ms, id",
        )?;
        let rows = stmt.query_map(params![from_utc_ms, to_utc_ms], |r| {
            Ok(StoredSegment {
                id: r.get(0)?,
                start_utc_ms: r.get(1)?,
                end_utc_ms: r.get(2)?,
                duration_us: r.get::<_, i64>(3)? as u64,
                exe: r.get(4)?,
                title: r.get(5)?,
                active: r.get(6)?,
                call: r.get(7)?,
                private: r.get(8)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare_cached("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get(0)?),
            None => None,
        })
    }

    /// Stores a setting; `None` removes it.
    pub fn set_setting(&self, key: &str, value: Option<&str>) -> Result<()> {
        match value {
            Some(v) => self.conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                params![key, v],
            )?,
            None => self.conn.execute("DELETE FROM settings WHERE key = ?1", params![key])?,
        };
        Ok(())
    }

    #[cfg(test)]
    fn count(&self) -> i64 {
        self.conn
            .query_row("SELECT COUNT(*) FROM segments", [], |r| r.get(0))
            .unwrap()
    }
}

#[cfg(test)]
impl StoredSegment {
    pub fn context(&self) -> Context {
        Context {
            exe: self.exe.clone(),
            title: self.title.clone(),
            active: self.active,
            call: self.call,
            private: self.private,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(start: i64, end: i64, active: bool) -> Segment {
        Segment {
            start_utc_ms: start,
            end_utc_ms: end,
            duration_us: ((end - start) * 1000) as u64,
            context: Context {
                exe: "Code.exe".into(),
                title: Some("main.rs".into()),
                active,
                call: false,
                private: false,
            },
        }
    }

    #[test]
    fn checkpoint_updates_in_place() {
        let db = Storage::open_in_memory().unwrap();
        let mut s = seg(1_000, 2_000, true);
        let id = db.insert(&s).unwrap();
        s.end_utc_ms = 61_000;
        s.duration_us = 60_000_000;
        db.update_end(id, &s).unwrap();
        db.update_end(id, &s).unwrap(); // retried write: no duplicate
        assert_eq!(db.count(), 1);
        let rows = db.segments_between(0, 100_000).unwrap();
        assert_eq!(rows[0].end_utc_ms, 61_000);
        assert_eq!(rows[0].duration_us, 60_000_000);
        assert_eq!(rows[0].context(), s.context);
    }

    #[test]
    fn settings_are_stored_replaced_and_removed() {
        let db = Storage::open_in_memory().unwrap();
        assert_eq!(db.setting("excluded_apps").unwrap(), None);
        db.set_setting("excluded_apps", Some("[\"a.exe\"]")).unwrap();
        db.set_setting("excluded_apps", Some("[]")).unwrap();
        assert_eq!(db.setting("excluded_apps").unwrap().as_deref(), Some("[]"));
        db.set_setting("excluded_apps", None).unwrap();
        assert_eq!(db.setting("excluded_apps").unwrap(), None);
    }

    #[test]
    fn query_returns_overlapping_segments_only() {
        let db = Storage::open_in_memory().unwrap();
        db.insert(&seg(0, 50, true)).unwrap();
        db.insert(&seg(90, 120, false)).unwrap(); // crosses the lower bound
        db.insert(&seg(150, 180, true)).unwrap();
        db.insert(&seg(200, 260, true)).unwrap(); // starts at the upper bound
        let rows = db.segments_between(100, 200).unwrap();
        let starts: Vec<i64> = rows.iter().map(|r| r.start_utc_ms).collect();
        assert_eq!(starts, vec![90, 150]);
    }

    #[test]
    fn reopening_keeps_data_and_rejects_newer_schema() {
        let dir = std::env::temp_dir().join(format!("chronox-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.db");
        let _ = std::fs::remove_file(&path);
        {
            let db = Storage::open(&path).unwrap();
            db.insert(&seg(0, 10, true)).unwrap();
        }
        {
            let db = Storage::open(&path).unwrap();
            assert_eq!(db.count(), 1);
            db.conn.pragma_update(None, "user_version", 99).unwrap();
        }
        assert!(matches!(Storage::open(&path), Err(StorageError::UnknownSchema(99))));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn version_1_database_is_migrated_keeping_rows() {
        let dir = std::env::temp_dir().join(format!("chronox-mig-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v1.db");
        let _ = std::fs::remove_file(&path);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE segments (
                     id INTEGER PRIMARY KEY, start_utc_ms INTEGER NOT NULL,
                     end_utc_ms INTEGER NOT NULL, duration_us INTEGER NOT NULL,
                     exe TEXT NOT NULL, title TEXT, active INTEGER NOT NULL);
                 INSERT INTO segments VALUES (1, 0, 10, 10000, 'Code.exe', NULL, 1);
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        }
        let db = Storage::open(&path).unwrap();
        let rows = db.segments_between(0, 100).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].call);
        assert!(!rows[0].private);
        db.set_setting("k", Some("v")).unwrap();
        let version: i32 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
