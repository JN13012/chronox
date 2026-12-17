//! Per-day summaries for the history and rhythm screens.
//!
//! Worked time is what the evening review attributes to projects (keywords,
//! choices, time added by hand), never raw activity. Imported v0 days have no
//! project: their measured activity is reported apart, as `v0_us`.

use serde::Serialize;

use crate::review::Review;
use crate::storage::StoredSegment;
use crate::timeline::clipped_duration_us;

/// Longest range one call may summarize, in days.
pub const MAX_DAYS: i64 = 400;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectUs {
    pub project_id: i64,
    pub us: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayRhythm {
    pub day: String,
    pub validated: bool,
    /// Attributed to projects, time added by hand included.
    pub worked_us: u64,
    /// Live active time not attributed yet (v0 history excluded).
    pub unassigned_us: u64,
    /// Measured activity of imported v0 history, without project.
    pub v0_us: u64,
    pub projects: Vec<ProjectUs>,
}

/// Summary of one day's review. `segments` are the day's stored segments.
pub fn summarize(review: &Review, segments: &[StoredSegment]) -> DayRhythm {
    let (from, to) = (review.day_start_utc_ms, review.day_end_utc_ms);
    let v0_us: u64 = segments
        .iter()
        .filter(|s| s.source.is_some() && s.active && s.activity_measured() && !s.private)
        .map(|s| clipped_duration_us(s, from, to))
        .sum();
    let projects: Vec<ProjectUs> = review
        .totals
        .iter()
        .filter(|t| t.total_us > 0)
        .map(|t| ProjectUs { project_id: t.project.id, us: t.total_us })
        .collect();
    DayRhythm {
        day: review.day.clone(),
        validated: review.validated_utc_ms.is_some(),
        worked_us: projects.iter().map(|p| p.us).sum(),
        // v0 activity is unrecognized time too: keep it out of "to classify".
        unassigned_us: review.unassigned_us.saturating_sub(v0_us),
        v0_us,
        projects,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{Project, ProjectTotal};

    const MIN: u64 = 60_000_000;

    fn project(id: i64) -> Project {
        Project { id, name: format!("P{id}"), color: "#000".into(), keywords: vec![], folders: vec![], sites: vec![] }
    }

    fn review(totals: &[(i64, u64)], unassigned_us: u64, validated: bool) -> Review {
        Review {
            day: "2026-12-16".into(),
            day_start_utc_ms: 0,
            day_end_utc_ms: 86_400_000,
            validated_utc_ms: validated.then_some(1),
            active_us: 0,
            private_us: 0,
            unassigned_us,
            pause_us: 0,
            remaining: 0,
            manual_us: 0,
            items: vec![],
            bands: vec![],
            totals: totals
                .iter()
                .map(|&(id, us)| ProjectTotal { project: project(id), recognized_us: 0, total_us: us })
                .collect(),
            manual: vec![],
        }
    }

    fn seg(start: i64, end: i64, active: bool, source: Option<&str>) -> StoredSegment {
        StoredSegment {
            id: 1,
            start_utc_ms: start,
            end_utc_ms: end,
            duration_us: (end - start) as u64 * 1000,
            exe: "Historique v0".into(),
            title: None,
            active,
            call: false,
            private: false,
            domain: None,
            site_project_id: None,
            title_project_id: None,
            source: source.map(String::from),
        }
    }

    #[test]
    fn worked_time_is_the_sum_of_project_totals() {
        let r = review(&[(1, 90 * MIN), (2, 30 * MIN), (3, 0)], 10 * MIN, true);
        let d = summarize(&r, &[]);
        assert!(d.validated);
        assert_eq!(d.worked_us, 120 * MIN);
        assert_eq!(d.projects.len(), 2, "projects without time are left out");
        assert_eq!(d.unassigned_us, 10 * MIN);
        assert_eq!(d.v0_us, 0);
    }

    #[test]
    fn v0_activity_is_reported_apart_and_not_to_classify() {
        // 60 min measured v0 activity, 30 min v0 without measure, 20 min live.
        let segments = [
            seg(0, 3_600_000, true, Some("v0")),
            seg(3_600_000, 5_400_000, false, Some("v0-unmeasured")),
            seg(5_400_000, 6_600_000, true, None),
        ];
        let r = review(&[], 80 * MIN, false);
        let d = summarize(&r, &segments);
        assert!(!d.validated);
        assert_eq!(d.worked_us, 0, "v0 has no project, so no worked time");
        assert_eq!(d.v0_us, 60 * MIN);
        assert_eq!(d.unassigned_us, 20 * MIN);
    }
}
