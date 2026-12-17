//! Import of the Chronox v0 history (docs/spec/V0_IMPORT.md).
//!
//! The v0 database is opened read-only. Its session spans become segments
//! without context, labelled `Historique v0`; activity is only taken where
//! v0 measured it, never deduced from a session. Durations are kept to the
//! microsecond and each segment lies within one local day.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Local, NaiveDate, TimeZone};
use rusqlite::{Connection, OpenFlags};

use crate::storage::{NewSegment, Storage};
use crate::timeline::{clipped_duration_us, local_day_bounds};

/// Application name shown for imported time.
pub const V0_EXE: &str = "Historique v0";
/// Session and activity measured by v0.
pub const SOURCE_V0: &str = "v0";
/// v0 session time when activity was not measured.
pub const SOURCE_UNMEASURED: &str = "v0-unmeasured";
/// v1 session intervals, before the monotonic engine: no activity.
pub const SOURCE_LEGACY: &str = "v0-legacy";

const V0_SCHEMA: i32 = 3;

/// A v0 span: dates in UTC microseconds, duration from the monotonic clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub run: i64,
    pub epoch: i64,
    pub utc_start: i64,
    pub mono_start: i64,
    pub mono_end: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coverage {
    pub run: i64,
    pub epoch: i64,
    pub utc_start: i64,
    pub utc_end: i64,
}

#[derive(Debug, Default)]
pub struct V0Data {
    pub measured: Vec<Span>,
    pub activity: Vec<Span>,
    pub coverage: Vec<Coverage>,
    /// `session_intervals`: start and real end, UTC microseconds.
    pub legacy: Vec<(i64, i64)>,
}

impl V0Data {
    /// Session time recorded by v0, microseconds.
    pub fn total_us(&self) -> i64 {
        self.measured.iter().map(|m| m.mono_end - m.mono_start).sum::<i64>()
            + self.legacy.iter().map(|(s, e)| e - s).sum::<i64>()
    }
}

/// Reads a v0 database without writing to it.
pub fn read(path: &Path) -> Result<V0Data, String> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)
        .map_err(|e| format!("base v0 illisible : {e}"))?;
    let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    if version != V0_SCHEMA {
        return Err(format!("base v0 de version {version}, version {V0_SCHEMA} attendue"));
    }
    let spans = |table: &str| -> rusqlite::Result<Vec<Span>> {
        let mut stmt = conn.prepare(&format!(
            "SELECT run_id, epoch, utc_start, mono_start, mono_end FROM {table} ORDER BY run_id, seq"
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok(Span { run: r.get(0)?, epoch: r.get(1)?, utc_start: r.get(2)?, mono_start: r.get(3)?, mono_end: r.get(4)? })
        })?;
        rows.collect()
    };
    let read_all = || -> rusqlite::Result<V0Data> {
        let mut stmt = conn.prepare("SELECT run_id, epoch, utc_start, utc_end FROM activity_coverage ORDER BY run_id, seq")?;
        let coverage = stmt
            .query_map([], |r| Ok(Coverage { run: r.get(0)?, epoch: r.get(1)?, utc_start: r.get(2)?, utc_end: r.get(3)? }))?
            .collect::<rusqlite::Result<_>>()?;
        let mut stmt = conn.prepare(
            "SELECT started_at_us, COALESCE(ended_at_us, checkpoint_at_us) FROM session_intervals ORDER BY started_at_us",
        )?;
        let legacy = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        Ok(V0Data { measured: spans("measured_spans")?, activity: spans("activity_spans")?, coverage, legacy })
    };
    read_all().map_err(|e| format!("lecture de la base v0 : {e}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Active,
    Inactive,
    Unmeasured,
    Legacy,
}

/// Imported time, UTC microseconds `[start, end)`; its length is its duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub start: i64,
    pub end: i64,
    pub kind: Kind,
}

/// Cuts each session span into active, inactive (activity measured, none
/// seen) and unmeasured time, then adds the legacy intervals.
pub fn pieces(data: &V0Data) -> Vec<Piece> {
    let mut out = Vec::new();
    for m in &data.measured {
        // Within one run and epoch, UTC = monotonic + offset.
        let offset = m.utc_start - m.mono_start;
        let clip = |a: i64, b: i64| (a.max(m.mono_start), b.min(m.mono_end));
        let active: Vec<(i64, i64)> = data
            .activity
            .iter()
            .filter(|a| a.run == m.run && a.epoch == m.epoch)
            .map(|a| clip(a.mono_start, a.mono_end))
            .filter(|(a, b)| a < b)
            .collect();
        let covered: Vec<(i64, i64)> = data
            .coverage
            .iter()
            .filter(|c| c.run == m.run && c.epoch == m.epoch)
            .map(|c| clip(c.utc_start - offset, c.utc_end - offset))
            .filter(|(a, b)| a < b)
            .collect();
        let mut cuts: Vec<i64> = vec![m.mono_start, m.mono_end];
        cuts.extend(active.iter().chain(covered.iter()).flat_map(|&(a, b)| [a, b]));
        cuts.sort_unstable();
        cuts.dedup();
        let inside = |set: &[(i64, i64)], a: i64, b: i64| set.iter().any(|&(s, e)| s <= a && b <= e);
        for w in cuts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let kind = if inside(&active, a, b) {
                Kind::Active
            } else if inside(&covered, a, b) {
                Kind::Inactive
            } else {
                Kind::Unmeasured
            };
            match out.last_mut() {
                Some(Piece { end, kind: k, .. }) if *end == a + offset && *k == kind => *end = b + offset,
                _ => out.push(Piece { start: a + offset, end: b + offset, kind }),
            }
        }
    }
    out.extend(data.legacy.iter().filter(|(s, e)| e > s).map(|&(start, end)| Piece { start, end, kind: Kind::Legacy }));
    out
}

fn local_day_of(utc_us: i64) -> NaiveDate {
    Local.timestamp_micros(utc_us).single().map(|d| d.date_naive()).unwrap_or_default()
}

/// Splits a piece at each local midnight it crosses.
pub fn split_days(p: Piece) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut start = p.start;
    while start < p.end {
        let next = local_day_bounds(local_day_of(start)).map(|(_, end_ms)| end_ms * 1000).unwrap_or(p.end);
        let end = if next > start { next.min(p.end) } else { p.end };
        out.push(Piece { start, end, kind: p.kind });
        start = end;
    }
    out
}

pub fn to_segments(pieces: &[Piece]) -> Vec<NewSegment> {
    pieces
        .iter()
        .flat_map(|&p| split_days(p))
        .filter(|p| p.end > p.start)
        .map(|p| NewSegment {
            start_utc_ms: p.start.div_euclid(1000),
            end_utc_ms: (p.end + 999).div_euclid(1000),
            duration_us: (p.end - p.start) as u64,
            exe: V0_EXE.into(),
            active: p.kind == Kind::Active,
            source: match p.kind {
                Kind::Active | Kind::Inactive => SOURCE_V0,
                Kind::Unmeasured => SOURCE_UNMEASURED,
                Kind::Legacy => SOURCE_LEGACY,
            }
            .into(),
        })
        .collect()
}

/// Session time per local day, microseconds, as the app reads it.
pub fn day_totals(storage: &Storage, from: NaiveDate, to: NaiveDate) -> Result<BTreeMap<NaiveDate, u64>, String> {
    let mut totals = BTreeMap::new();
    let mut day = from;
    while day <= to {
        let (a, b) = local_day_bounds(day).ok_or("jour invalide")?;
        let us: u64 = storage
            .segments_between(a, b)
            .map_err(|e| e.to_string())?
            .iter()
            .filter(|s| s.source.is_some())
            .map(|s| clipped_duration_us(s, a, b))
            .sum();
        if us > 0 {
            totals.insert(day, us);
        }
        day = day.succ_opt().ok_or("jour invalide")?;
    }
    Ok(totals)
}

#[derive(Debug)]
pub struct Outcome {
    pub segments: usize,
    pub source_us: i64,
    pub first_day: NaiveDate,
    pub last_day: NaiveDate,
}

/// Replaces the imported history with the content of a v0 database:
/// running it again gives the same result. Refused if the history would
/// overlap time captured by the new Chronox.
pub fn import(v0: &Path, storage: &Storage) -> Result<Outcome, String> {
    let data = read(v0)?;
    let segments = to_segments(&pieces(&data));
    let (Some(first), Some(last)) = (
        segments.iter().map(|s| s.start_utc_ms).min(),
        segments.iter().map(|s| s.end_utc_ms).max(),
    ) else {
        return Err("la base v0 ne contient aucune durée".into());
    };
    if let Some(live) = storage.first_live_segment_ms().map_err(|e| e.to_string())?
        && live < last
    {
        return Err("l'historique v0 chevauche du temps déjà capturé par le nouveau Chronox : import refusé".into());
    }
    storage.replace_imported(&segments).map_err(|e| e.to_string())?;
    Ok(Outcome {
        segments: segments.len(),
        source_us: data.total_us(),
        first_day: local_day_of(first * 1000),
        last_day: local_day_of(last * 1000 - 1),
    })
}

/// `import-v0 <v0.db> <chronox.db>`: imports and prints the totals.
pub fn cli(args: &[String]) -> i32 {
    let [v0, target] = args else {
        eprintln!("usage : import-v0 <base v0> <base Chronox>  (travailler sur des copies)");
        return 2;
    };
    let run = || -> Result<(), String> {
        let storage = Storage::open(Path::new(target)).map_err(|e| e.to_string())?;
        let outcome = import(Path::new(v0), &storage)?;
        let totals = day_totals(&storage, outcome.first_day, outcome.last_day)?;
        let imported: u64 = totals.values().sum();
        println!("segments importés : {}", outcome.segments);
        println!("total v0 : {} us", outcome.source_us);
        println!("total importé : {imported} us");
        let mut months: BTreeMap<String, u64> = BTreeMap::new();
        for (day, us) in &totals {
            *months.entry(day.format("%Y-%m").to_string()).or_default() += us;
        }
        for (month, us) in &months {
            println!("mois {month} : {us} us");
        }
        for (day, us) in &totals {
            println!("jour {day} : {us} us");
        }
        if imported as i64 != outcome.source_us {
            return Err("les totaux diffèrent".into());
        }
        Ok(())
    };
    match run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("échec : {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: i64 = 1_000_000;

    fn span(run: i64, epoch: i64, utc_start: i64, mono_start: i64, len: i64) -> Span {
        Span { run, epoch, utc_start, mono_start, mono_end: mono_start + len }
    }

    fn local_us(y: i32, m: u32, d: u32, h: u32, min: u32) -> i64 {
        Local.with_ymd_and_hms(y, m, d, h, min, 0).earliest().unwrap().timestamp_micros()
    }

    #[test]
    fn activity_is_kept_only_where_measured() {
        let t0 = local_us(2026, 11, 20, 9, 0);
        let data = V0Data {
            measured: vec![span(1, 0, t0, 0, 600 * S)],
            activity: vec![span(1, 0, t0 + 100 * S, 100 * S, 200 * S)],
            coverage: vec![Coverage { run: 1, epoch: 0, utc_start: t0 + 50 * S, utc_end: t0 + 400 * S }],
            legacy: vec![],
        };
        let got = pieces(&data);
        let kinds: Vec<(i64, i64, Kind)> = got.iter().map(|p| ((p.start - t0) / S, (p.end - t0) / S, p.kind)).collect();
        assert_eq!(kinds, vec![
            (0, 50, Kind::Unmeasured),
            (50, 100, Kind::Inactive),
            (100, 300, Kind::Active),
            (300, 400, Kind::Inactive),
            (400, 600, Kind::Unmeasured),
        ]);
    }

    #[test]
    fn other_runs_and_epochs_do_not_mix() {
        let t0 = local_us(2026, 11, 20, 9, 0);
        let data = V0Data {
            measured: vec![span(1, 0, t0, 0, 100 * S), span(1, 1, t0 - 2 * S, 100 * S, 100 * S)],
            activity: vec![span(1, 1, t0 - 2 * S, 100 * S, 100 * S), span(2, 0, t0, 0, 100 * S)],
            coverage: vec![],
            legacy: vec![(t0 - 3600 * S, t0 - 1800 * S)],
        };
        let got = pieces(&data);
        assert_eq!(got.iter().map(|p| p.kind).collect::<Vec<_>>(), vec![Kind::Unmeasured, Kind::Active, Kind::Legacy]);
        // Dates of two epochs may overlap; durations add up exactly.
        assert_eq!(got.iter().map(|p| p.end - p.start).sum::<i64>(), data.total_us());
    }

    #[test]
    fn pieces_are_split_at_local_midnight_keeping_microseconds() {
        let start = local_us(2026, 11, 20, 23, 0) + 123;
        let end = local_us(2026, 11, 21, 1, 0) + 456;
        let parts = split_days(Piece { start, end, kind: Kind::Active });
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].end, local_us(2026, 11, 21, 0, 0));
        assert_eq!(parts.iter().map(|p| p.end - p.start).sum::<i64>(), end - start);
    }

    #[test]
    fn dst_change_day_keeps_its_total() {
        // 25 October 2026: clocks go back in Europe; 25 h day there.
        let start = local_us(2026, 10, 24, 22, 0);
        let end = local_us(2026, 10, 26, 2, 0);
        let parts = split_days(Piece { start, end, kind: Kind::Legacy });
        assert_eq!(parts.len(), 3);
        assert_eq!(parts.iter().map(|p| p.end - p.start).sum::<i64>(), end - start);
        for p in &parts {
            assert_eq!(local_day_of(p.start), local_day_of(p.end - 1));
        }
    }

    fn v0_file(dir: &Path) -> std::path::PathBuf {
        let path = dir.join("v0.db");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(
            "CREATE TABLE session_intervals (id INTEGER PRIMARY KEY, started_at_us INTEGER NOT NULL,
                 checkpoint_at_us INTEGER NOT NULL, ended_at_us INTEGER);
             CREATE TABLE measured_spans (run_id INTEGER, seq INTEGER, epoch INTEGER, session INTEGER,
                 utc_start INTEGER, utc_end INTEGER, mono_start INTEGER, mono_end INTEGER, duration_us INTEGER, active INTEGER);
             CREATE TABLE activity_spans (run_id INTEGER, seq INTEGER, epoch INTEGER, session INTEGER,
                 utc_start INTEGER, utc_end INTEGER, mono_start INTEGER, mono_end INTEGER, duration_us INTEGER, active INTEGER,
                 detection_enabled INTEGER, threshold_minutes INTEGER);
             CREATE TABLE activity_coverage (run_id INTEGER, seq INTEGER, epoch INTEGER, utc_start INTEGER, utc_end INTEGER);
             PRAGMA user_version = 3;",
        )
        .unwrap();
        let t0 = local_us(2026, 11, 20, 23, 30);
        let legacy = local_us(2026, 10, 30, 10, 0);
        c.execute("INSERT INTO session_intervals VALUES (1, ?1, ?2, NULL)", [legacy, legacy + 3600 * S + 7]).unwrap();
        c.execute(
            "INSERT INTO measured_spans VALUES (1, 1, 0, 1, ?1, ?2, 0, ?3, ?3, 0)",
            [t0, t0 + 3600 * S + 11, 3600 * S + 11],
        )
        .unwrap();
        c.execute(
            "INSERT INTO activity_spans VALUES (1, 1, 0, 1, ?1, ?2, 0, ?3, ?3, 0, 1, 10)",
            [t0, t0 + 600 * S, 600 * S],
        )
        .unwrap();
        c.execute("INSERT INTO activity_coverage VALUES (1, 1, 0, ?1, ?2)", [t0, t0 + 1800 * S]).unwrap();
        path
    }

    #[test]
    fn import_matches_v0_totals_and_can_run_twice() {
        let dir = std::env::temp_dir().join(format!("chronox-v0-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let v0 = v0_file(&dir);
        let before = std::fs::read(&v0).unwrap();
        let storage = Storage::open_in_memory().unwrap();
        let first = import(&v0, &storage).unwrap();
        let again = import(&v0, &storage).unwrap();
        assert_eq!(first.segments, again.segments);
        let totals = day_totals(&storage, first.first_day, first.last_day).unwrap();
        assert_eq!(totals.values().sum::<u64>() as i64, first.source_us);
        assert_eq!(totals.len(), 3, "30 Oct, 20 and 21 Nov");
        let (a, b) = local_day_bounds(NaiveDate::from_ymd_opt(2026, 11, 20).unwrap()).unwrap();
        let day: Vec<_> = storage.segments_between(a, b).unwrap();
        assert!(day.iter().all(|s| s.exe == V0_EXE && s.title.is_none()));
        assert_eq!(day.iter().filter(|s| s.active).map(|s| clipped_duration_us(s, a, b)).sum::<u64>(), 600 * S as u64);
        assert_eq!(std::fs::read(&v0).unwrap(), before, "source never written");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn import_is_refused_over_live_capture() {
        let dir = std::env::temp_dir().join(format!("chronox-v0-live-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let v0 = v0_file(&dir);
        let storage = Storage::open_in_memory().unwrap();
        let at = local_us(2026, 11, 1, 9, 0) / 1000;
        storage
            .insert(&crate::segmenter::Segment {
                start_utc_ms: at,
                end_utc_ms: at + 1000,
                duration_us: 1_000_000,
                context: Default::default(),
            })
            .unwrap();
        assert!(import(&v0, &storage).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
