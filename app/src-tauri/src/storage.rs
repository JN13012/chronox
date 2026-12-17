//! Local SQLite storage of context segments.

use std::path::Path;

use rusqlite::{Connection, params};
use serde::Serialize;

use crate::review::{Assignment, ItemKind, ManualEntry, Project, Target};
use crate::segmenter::Segment;
#[cfg(test)]
use crate::segmenter::Context;

pub const SCHEMA_VERSION: i32 = 10;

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

fn keywords_json(keywords: &[String]) -> String {
    serde_json::to_string(keywords).unwrap_or_else(|_| "[]".into())
}

impl StorageError {
    /// A uniqueness rule refused the write (e.g. a project name taken).
    pub fn is_unique_violation(&self) -> bool {
        matches!(
            self,
            Self::Sqlite(rusqlite::Error::SqliteFailure(e, _))
                if e.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
        )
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
    /// Host of the browser page, never the URL.
    pub domain: Option<String>,
    /// Project whose declared site matched at capture time.
    pub site_project_id: Option<i64>,
    /// Project the title made recognizable, frozen when the title was deleted.
    pub title_project_id: Option<i64>,
    /// `None` for live capture; `v0`, `v0-unmeasured` or `v0-legacy` for
    /// imported history (docs/spec/V0_IMPORT.md).
    pub source: Option<String>,
}

impl StoredSegment {
    /// Whether activity was measured during this time (always, except in
    /// part of the imported v0 history).
    pub fn activity_measured(&self) -> bool {
        !matches!(self.source.as_deref(), Some("v0-unmeasured" | "v0-legacy"))
    }
}

/// Imported time without context, written as is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSegment {
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub duration_us: u64,
    pub exe: String,
    pub active: bool,
    pub source: String,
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
        if version < 4 {
            // Evening review: projects, the user's choices and validated days.
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "CREATE TABLE projects (
                     id INTEGER PRIMARY KEY,
                     name TEXT NOT NULL UNIQUE COLLATE NOCASE,
                     color TEXT NOT NULL,
                     keywords TEXT NOT NULL DEFAULT '[]',
                     created_utc_ms INTEGER NOT NULL
                 );
                 CREATE TABLE assignments (
                     id INTEGER PRIMARY KEY,
                     day TEXT NOT NULL,
                     kind TEXT NOT NULL CHECK (kind IN ('active', 'absence')),
                     start_utc_ms INTEGER NOT NULL,
                     end_utc_ms INTEGER NOT NULL,
                     project_id INTEGER REFERENCES projects (id),
                     main_exe TEXT,
                     assigned_utc_ms INTEGER NOT NULL,
                     CHECK (end_utc_ms >= start_utc_ms),
                     CHECK (kind = 'absence' OR project_id IS NOT NULL)
                 );
                 CREATE INDEX assignments_by_day ON assignments (day);
                 CREATE TABLE day_reviews (
                     day TEXT PRIMARY KEY,
                     validated_utc_ms INTEGER NOT NULL
                 );
                 PRAGMA user_version = 4;",
            )?;
            tx.commit()?;
        }
        if version < 5 {
            // Time added by hand, away from the computer.
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "CREATE TABLE manual_entries (
                     id INTEGER PRIMARY KEY,
                     day TEXT NOT NULL,
                     start_utc_ms INTEGER NOT NULL,
                     end_utc_ms INTEGER NOT NULL,
                     project_id INTEGER NOT NULL REFERENCES projects (id),
                     created_utc_ms INTEGER NOT NULL,
                     CHECK (end_utc_ms > start_utc_ms)
                 );
                 CREATE INDEX manual_entries_by_day ON manual_entries (day);
                 PRAGMA user_version = 5;",
            )?;
            tx.commit()?;
        }
        if version < 6 {
            // Folders and sites declared once per project (decision 003).
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "ALTER TABLE projects ADD COLUMN folders TEXT NOT NULL DEFAULT '[]';
                 ALTER TABLE projects ADD COLUMN sites TEXT NOT NULL DEFAULT '[]';
                 PRAGMA user_version = 6;",
            )?;
            tx.commit()?;
        }
        if version < 7 {
            // Minutes when a file changed in a project's declared folders.
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "CREATE TABLE folder_activity (
                     project_id INTEGER NOT NULL REFERENCES projects (id),
                     minute_utc_ms INTEGER NOT NULL,
                     PRIMARY KEY (project_id, minute_utc_ms)
                 ) WITHOUT ROWID;
                 CREATE INDEX folder_activity_by_minute ON folder_activity (minute_utc_ms);
                 PRAGMA user_version = 7;",
            )?;
            tx.commit()?;
        }
        if version < 8 {
            // Browser domain and matched site; project frozen when the title
            // is deleted (30 days after validation, decision 003).
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "ALTER TABLE segments ADD COLUMN domain TEXT;
                 ALTER TABLE segments ADD COLUMN site_project_id INTEGER;
                 ALTER TABLE segments ADD COLUMN title_project_id INTEGER;
                 PRAGMA user_version = 8;",
            )?;
            tx.commit()?;
        }
        if version < 9 {
            // Daily report text as edited by the user.
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "CREATE TABLE daily_reports (
                     day TEXT PRIMARY KEY,
                     text TEXT NOT NULL,
                     updated_utc_ms INTEGER NOT NULL
                 );
                 PRAGMA user_version = 9;",
            )?;
            tx.commit()?;
        }
        if version < 10 {
            // Origin of a segment: live capture, or imported v0 history.
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "ALTER TABLE segments ADD COLUMN source TEXT;
                 PRAGMA user_version = 10;",
            )?;
            tx.commit()?;
        }
        Ok(Self { conn })
    }

    pub fn insert(&self, seg: &Segment) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO segments (start_utc_ms, end_utc_ms, duration_us, exe, title, active, call, private, domain, site_project_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                seg.start_utc_ms,
                seg.end_utc_ms,
                seg.duration_us as i64,
                seg.context.exe,
                seg.context.title,
                seg.context.active,
                seg.context.call,
                seg.context.private,
                seg.context.domain,
                seg.context.site_project,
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
            "SELECT id, start_utc_ms, end_utc_ms, duration_us, exe, title, active, call, private,
                    domain, site_project_id, title_project_id, source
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
                domain: r.get(9)?,
                site_project_id: r.get(10)?,
                title_project_id: r.get(11)?,
                source: r.get(12)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Start of the oldest segment captured live (not imported).
    pub fn first_live_segment_ms(&self) -> Result<Option<i64>> {
        Ok(self.conn.query_row("SELECT MIN(start_utc_ms) FROM segments WHERE source IS NULL", [], |r| r.get(0))?)
    }

    /// Replaces all imported segments: all of them, or none.
    pub fn replace_imported(&self, segments: &[NewSegment]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM segments WHERE source IS NOT NULL", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO segments (start_utc_ms, end_utc_ms, duration_us, exe, active, source)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for s in segments {
                stmt.execute(params![s.start_utc_ms, s.end_utc_ms, s.duration_us as i64, s.exe, s.active, s.source])?;
            }
        }
        tx.commit()?;
        Ok(())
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

    pub fn projects(&self) -> Result<Vec<Project>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, color, keywords, folders, sites FROM projects ORDER BY name COLLATE NOCASE")?;
        let list = |s: String| serde_json::from_str::<Vec<String>>(&s).unwrap_or_default();
        let rows = stmt.query_map([], |r| {
            Ok(Project {
                id: r.get(0)?,
                name: r.get(1)?,
                color: r.get(2)?,
                keywords: list(r.get(3)?),
                folders: list(r.get(4)?),
                sites: list(r.get(5)?),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create_project(&self, name: &str, color: &str, keywords: &[String], now_utc_ms: i64) -> Result<Project> {
        self.conn.execute(
            "INSERT INTO projects (name, color, keywords, created_utc_ms) VALUES (?1, ?2, ?3, ?4)",
            params![name, color, keywords_json(keywords), now_utc_ms],
        )?;
        Ok(Project {
            id: self.conn.last_insert_rowid(),
            name: name.to_string(),
            color: color.to_string(),
            keywords: keywords.to_vec(),
            ..Default::default()
        })
    }

    /// Creates several projects at once: all of them, or none.
    pub fn create_projects(&self, list: &[Project], now_utc_ms: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        for p in list {
            tx.execute(
                "INSERT INTO projects (name, color, keywords, folders, sites, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    p.name,
                    p.color,
                    keywords_json(&p.keywords),
                    keywords_json(&p.folders),
                    keywords_json(&p.sites),
                    now_utc_ms
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn rename_project(&self, id: i64, name: &str, keywords: &[String]) -> Result<()> {
        self.conn.execute(
            "UPDATE projects SET name = ?2, keywords = ?3 WHERE id = ?1",
            params![id, name, keywords_json(keywords)],
        )?;
        Ok(())
    }

    /// Replaces the keywords, folders and sites of a project.
    pub fn set_project_details(&self, id: i64, keywords: &[String], folders: &[String], sites: &[String]) -> Result<()> {
        self.conn.execute(
            "UPDATE projects SET keywords = ?2, folders = ?3, sites = ?4 WHERE id = ?1",
            params![id, keywords_json(keywords), keywords_json(folders), keywords_json(sites)],
        )?;
        Ok(())
    }

    pub fn assignments_for_day(&self, day: &str) -> Result<Vec<Assignment>> {
        let mut stmt = self.conn.prepare(
            "SELECT kind, start_utc_ms, end_utc_ms, project_id FROM assignments WHERE day = ?1 ORDER BY start_utc_ms",
        )?;
        let rows = stmt.query_map(params![day], |r| {
            let kind: String = r.get(0)?;
            let project: Option<i64> = r.get(3)?;
            Ok(Assignment {
                kind: ItemKind::parse(&kind).unwrap_or(ItemKind::Active),
                start_utc_ms: r.get(1)?,
                end_utc_ms: r.get(2)?,
                target: project.map_or(Target::Pause, |id| Target::Project { id }),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Stores the user's choice for one item, replacing earlier choices that
    /// overlap it.
    pub fn assign(&self, day: &str, a: &Assignment, main_exe: Option<&str>, now_utc_ms: i64) -> Result<()> {
        let project = match a.target {
            Target::Project { id } => Some(id),
            Target::Pause => None,
        };
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM assignments
             WHERE day = ?1 AND kind = ?2 AND start_utc_ms < ?4 AND end_utc_ms > ?3",
            params![day, a.kind.as_str(), a.start_utc_ms, a.end_utc_ms],
        )?;
        tx.execute(
            "INSERT INTO assignments (day, kind, start_utc_ms, end_utc_ms, project_id, main_exe, assigned_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![day, a.kind.as_str(), a.start_utc_ms, a.end_utc_ms, project, main_exe, now_utc_ms],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// (main application, project) of active choices made on days in `[from_day, to_day]`.
    pub fn assignment_history(&self, from_day: &str, to_day: &str) -> Result<Vec<(String, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT main_exe, project_id FROM assignments
             WHERE kind = 'active' AND main_exe IS NOT NULL AND project_id IS NOT NULL
               AND day >= ?1 AND day <= ?2
             ORDER BY assigned_utc_ms",
        )?;
        let rows = stmt.query_map(params![from_day, to_day], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Notes activity minutes; already known minutes are ignored.
    pub fn add_folder_activity(&self, minutes: &[(i64, i64)]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT OR IGNORE INTO folder_activity (project_id, minute_utc_ms) VALUES (?1, ?2)",
            )?;
            for (project, minute) in minutes {
                stmt.execute(params![project, minute])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// (project, minute) pairs with activity in `[from, to)`.
    pub fn folder_activity_between(&self, from_utc_ms: i64, to_utc_ms: i64) -> Result<Vec<(i64, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT project_id, minute_utc_ms FROM folder_activity
             WHERE minute_utc_ms >= ?1 AND minute_utc_ms < ?2 ORDER BY minute_utc_ms",
        )?;
        let rows = stmt.query_map(params![from_utc_ms, to_utc_ms], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn manual_entries(&self, day: &str) -> Result<Vec<ManualEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, start_utc_ms, end_utc_ms, project_id FROM manual_entries
             WHERE day = ?1 ORDER BY start_utc_ms",
        )?;
        let rows = stmt.query_map(params![day], |r| {
            Ok(ManualEntry {
                id: r.get(0)?,
                start_utc_ms: r.get(1)?,
                end_utc_ms: r.get(2)?,
                project_id: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_manual_entry(&self, day: &str, start: i64, end: i64, project_id: i64, now_utc_ms: i64) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO manual_entries (day, start_utc_ms, end_utc_ms, project_id, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![day, start, end, project_id, now_utc_ms],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_manual_entry(&self, day: &str, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM manual_entries WHERE day = ?1 AND id = ?2", params![day, id])?;
        Ok(())
    }

    /// Validated days strictly before `day`, oldest first.
    pub fn validated_days_before(&self, day: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT day FROM day_reviews WHERE day < ?1 ORDER BY day")?;
        let rows = stmt.query_map(params![day], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Deletes segment titles, keeping the project each one made
    /// recognizable: (segment id, project).
    pub fn freeze_titles(&self, frozen: &[(i64, Option<i64>)]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare_cached("UPDATE segments SET title = NULL, title_project_id = ?2 WHERE id = ?1")?;
            for (id, project) in frozen {
                stmt.execute(params![id, project])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn daily_report(&self, day: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare_cached("SELECT text FROM daily_reports WHERE day = ?1")?;
        let mut rows = stmt.query(params![day])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get(0)?),
            None => None,
        })
    }

    /// Stores the edited report; `None` goes back to the generated draft.
    pub fn set_daily_report(&self, day: &str, text: Option<&str>, now_utc_ms: i64) -> Result<()> {
        match text {
            Some(t) => self.conn.execute(
                "INSERT INTO daily_reports (day, text, updated_utc_ms) VALUES (?1, ?2, ?3)
                 ON CONFLICT (day) DO UPDATE SET text = excluded.text, updated_utc_ms = excluded.updated_utc_ms",
                params![day, t, now_utc_ms],
            )?,
            None => self.conn.execute("DELETE FROM daily_reports WHERE day = ?1", params![day])?,
        };
        Ok(())
    }

    /// Validated days, most recent first.
    pub fn validated_days(&self, limit: usize) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT day FROM day_reviews ORDER BY day DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn day_validated(&self, day: &str) -> Result<Option<i64>> {
        let mut stmt = self.conn.prepare_cached("SELECT validated_utc_ms FROM day_reviews WHERE day = ?1")?;
        let mut rows = stmt.query(params![day])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get(0)?),
            None => None,
        })
    }

    /// Marks a day validated at `at_utc_ms`; `None` reopens it.
    pub fn set_day_validated(&self, day: &str, at_utc_ms: Option<i64>) -> Result<()> {
        match at_utc_ms {
            Some(at) => self.conn.execute(
                "INSERT INTO day_reviews (day, validated_utc_ms) VALUES (?1, ?2)
                 ON CONFLICT (day) DO UPDATE SET validated_utc_ms = excluded.validated_utc_ms",
                params![day, at],
            )?,
            None => self.conn.execute("DELETE FROM day_reviews WHERE day = ?1", params![day])?,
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
            domain: self.domain.clone(),
            site_project: self.site_project_id,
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
                ..Default::default()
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
    fn projects_and_choices_are_stored() {
        let db = Storage::open_in_memory().unwrap();
        let p = db.create_project("Chronox", "#000", &["chronox".into()], 1).unwrap();
        let dup = db.create_project("chronox", "#111", &[], 2).unwrap_err();
        assert!(dup.is_unique_violation());
        db.set_project_details(p.id, &["chronox".into(), "chx".into()], &["C:\\dev\\chronox".into()], &["github.com/x/chronox".into()])
            .unwrap();
        let stored = &db.projects().unwrap()[0];
        assert_eq!(stored.keywords, vec!["chronox", "chx"]);
        assert_eq!(stored.folders, vec!["C:\\dev\\chronox"]);
        assert_eq!(stored.sites, vec!["github.com/x/chronox"]);

        let a = |s, e, target| Assignment { kind: ItemKind::Active, start_utc_ms: s, end_utc_ms: e, target };
        db.assign("2026-12-16", &a(0, 100, Target::Project { id: p.id }), Some("chrome.exe"), 1).unwrap();
        // A new choice over the same range replaces the old one.
        db.assign("2026-12-16", &a(50, 150, Target::Project { id: p.id }), Some("chrome.exe"), 2).unwrap();
        let stored = db.assignments_for_day("2026-12-16").unwrap();
        assert_eq!(stored, vec![a(50, 150, Target::Project { id: p.id })]);
        let pause = Assignment { kind: ItemKind::Absence, start_utc_ms: 0, end_utc_ms: 10, target: Target::Pause };
        db.assign("2026-12-16", &pause, None, 3).unwrap();
        assert_eq!(db.assignments_for_day("2026-12-16").unwrap().len(), 2);
        assert_eq!(db.assignment_history("2026-12-02", "2026-12-16").unwrap(), vec![("chrome.exe".to_string(), p.id)]);
        assert!(db.assignment_history("2026-12-17", "2026-12-31").unwrap().is_empty());

        assert_eq!(db.day_validated("2026-12-16").unwrap(), None);
        db.set_day_validated("2026-12-16", Some(42)).unwrap();
        assert_eq!(db.day_validated("2026-12-16").unwrap(), Some(42));
        db.set_day_validated("2026-12-16", None).unwrap();
        assert_eq!(db.day_validated("2026-12-16").unwrap(), None);
        db.set_daily_report("2026-12-16", Some("v1"), 1).unwrap();
        db.set_daily_report("2026-12-16", Some("v2"), 2).unwrap();
        assert_eq!(db.daily_report("2026-12-16").unwrap().as_deref(), Some("v2"));
        db.set_daily_report("2026-12-16", None, 3).unwrap();
        assert_eq!(db.daily_report("2026-12-16").unwrap(), None);
        db.set_day_validated("2026-12-14", Some(1)).unwrap();
        db.set_day_validated("2026-12-15", Some(1)).unwrap();
        assert_eq!(db.validated_days(1).unwrap(), vec!["2026-12-15"]);

        let id = db.add_manual_entry("2026-12-16", 10, 20, p.id, 4).unwrap();
        assert_eq!(db.manual_entries("2026-12-16").unwrap()[0].id, id);
        db.delete_manual_entry("2026-12-15", id).unwrap(); // other day: kept
        assert_eq!(db.manual_entries("2026-12-16").unwrap().len(), 1);
        db.delete_manual_entry("2026-12-16", id).unwrap();
        assert!(db.manual_entries("2026-12-16").unwrap().is_empty());

        let seg_id = db.insert(&seg(0, 10, true)).unwrap();
        db.freeze_titles(&[(seg_id, Some(p.id))]).unwrap();
        let frozen = &db.segments_between(0, 100).unwrap()[0];
        assert_eq!((frozen.title.as_deref(), frozen.title_project_id), (None, Some(p.id)));
        assert_eq!(db.validated_days_before("2026-12-15").unwrap(), vec!["2026-12-14"]);

        db.add_folder_activity(&[(p.id, 60_000), (p.id, 120_000)]).unwrap();
        db.add_folder_activity(&[(p.id, 60_000)]).unwrap();
        assert_eq!(db.folder_activity_between(0, 120_000).unwrap(), vec![(p.id, 60_000)]);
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
