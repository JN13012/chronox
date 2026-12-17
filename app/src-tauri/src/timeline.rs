//! Day view: segments of one local calendar day and their totals.

use chrono::{Local, NaiveDate, TimeZone};
use serde::Serialize;

use crate::storage::StoredSegment;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub day: String,
    pub day_start_utc_ms: i64,
    pub day_end_utc_ms: i64,
    pub segments: Vec<StoredSegment>,
    /// Session time measured within the day, microseconds.
    pub session_us: u64,
    /// Active time measured within the day, microseconds.
    pub active_us: u64,
    /// Session time without activity measure (imported v0), microseconds.
    pub unmeasured_us: u64,
}

/// UTC bounds `[start, end)` of a local calendar day (23 or 25 h on DST days).
pub fn local_day_bounds(day: NaiveDate) -> Option<(i64, i64)> {
    let start = Local.from_local_datetime(&day.and_hms_opt(0, 0, 0)?).earliest()?;
    let next = day.succ_opt()?;
    let end = Local.from_local_datetime(&next.and_hms_opt(0, 0, 0)?).earliest()?;
    Some((start.timestamp_millis(), end.timestamp_millis()))
}

/// Part of a segment's measured duration that falls within `[from, to)`.
/// Segments crossing a bound are split pro rata of their dated span; the
/// total always comes from measured durations.
pub fn clipped_duration_us(seg: &StoredSegment, from: i64, to: i64) -> u64 {
    let span = seg.end_utc_ms - seg.start_utc_ms;
    if span <= 0 {
        return if seg.start_utc_ms >= from && seg.start_utc_ms < to { seg.duration_us } else { 0 };
    }
    let overlap = seg.end_utc_ms.min(to) - seg.start_utc_ms.max(from);
    if overlap <= 0 {
        return 0;
    }
    if overlap >= span {
        return seg.duration_us;
    }
    (seg.duration_us as u128 * overlap as u128 / span as u128) as u64
}

pub fn build_day_view(day: NaiveDate, from: i64, to: i64, segments: Vec<StoredSegment>) -> DayView {
    let mut session_us = 0;
    let mut active_us = 0;
    let mut unmeasured_us = 0;
    for seg in &segments {
        let d = clipped_duration_us(seg, from, to);
        session_us += d;
        if seg.active {
            active_us += d;
        }
        if !seg.activity_measured() {
            unmeasured_us += d;
        }
    }
    DayView {
        day: day.format("%Y-%m-%d").to_string(),
        day_start_utc_ms: from,
        day_end_utc_ms: to,
        segments,
        session_us,
        active_us,
        unmeasured_us,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(start: i64, end: i64, duration_us: u64, active: bool) -> StoredSegment {
        StoredSegment {
            id: 1,
            start_utc_ms: start,
            end_utc_ms: end,
            duration_us,
            exe: "Code.exe".into(),
            title: None,
            active,
            call: false,
            private: false,
            domain: None,
            site_project_id: None,
            title_project_id: None,
            source: None,
        }
    }

    #[test]
    fn segment_inside_day_counts_fully() {
        assert_eq!(clipped_duration_us(&seg(100, 200, 100_000, true), 0, 1000), 100_000);
    }

    #[test]
    fn segment_across_midnight_is_split() {
        let s = seg(900, 1100, 200_000, true);
        assert_eq!(clipped_duration_us(&s, 0, 1000), 100_000);
        assert_eq!(clipped_duration_us(&s, 1000, 2000), 100_000);
    }

    #[test]
    fn totals_separate_session_and_active() {
        let view = build_day_view(
            NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(),
            0,
            10_000,
            vec![seg(0, 1000, 1_000_000, true), seg(1000, 3000, 2_000_000, false)],
        );
        assert_eq!(view.session_us, 3_000_000);
        assert_eq!(view.active_us, 1_000_000);
    }

    #[test]
    fn day_bounds_are_ordered_and_about_one_day() {
        let (a, b) = local_day_bounds(NaiveDate::from_ymd_opt(2026, 3, 29).unwrap()).unwrap();
        let hours = (b - a) / 3_600_000;
        assert!((23..=25).contains(&hours));
    }
}
