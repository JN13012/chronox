//! Local SQLite storage of context segments.

use std::path::Path;

use rusqlite::{Connection, params};
use serde::Serialize;

use crate::segmenter::Segment;
#[cfg(test)]
use crate::segmenter::Context;

pub const SCHEMA_VERSION: i32 = 1;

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
        match version {
            0 => {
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
            SCHEMA_VERSION => {}
            other => return Err(StorageError::UnknownSchema(other)),
        }
        Ok(Self { conn })
    }

    pub fn insert(&self, seg: &Segment) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO segments (start_utc_ms, end_utc_ms, duration_us, exe, title, active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                seg.start_utc_ms,
                seg.end_utc_ms,
                seg.duration_us as i64,
                seg.context.exe,
                seg.context.title,
                seg.context.active,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Checkpoint: updates the end and duration of a segment. Idempotent, so a
    /// failed write can be retried without creating duplicates.
    pub fn update_end(&self, id: i64, seg: &Segment) -> Result<()> {
        self.conn.execute(
            "UPDATE segments SET end_utc_ms = ?2, duration_us = ?3 WHERE id = ?1",
            params![id, seg.end_utc_ms, seg.duration_us as i64],
        )?;
        Ok(())
    }

    /// Segments overlapping `[from_utc_ms, to_utc_ms)`, oldest first.
    pub fn segments_between(&self, from_utc_ms: i64, to_utc_ms: i64) -> Result<Vec<StoredSegment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_utc_ms, end_utc_ms, duration_us, exe, title, active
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
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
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
}
