//! Draft of the evening daily report (roadmap step 5): the day's time sheet,
//! the user's own commits per project and call time, ready to edit and copy.

use chrono::{Datelike, NaiveDate};

/// Commits listed per project before "… and N more".
const MAX_COMMITS: usize = 8;

const WEEKDAYS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
const MONTHS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre",
];

pub fn day_title(day: NaiveDate) -> String {
    format!(
        "{} {} {}",
        WEEKDAYS[day.weekday().num_days_from_monday() as usize],
        day.day(),
        MONTHS[day.month0() as usize]
    )
}

/// "4 h 05", "45 min"; under a minute counts as "0 min".
pub fn format_duration(us: u64) -> String {
    let minutes = us / 60_000_000;
    if minutes >= 60 {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

pub struct ProjectLine {
    pub name: String,
    pub total_us: u64,
    pub commits: Vec<String>,
}

pub struct ReportInput {
    pub day: NaiveDate,
    /// Projects with time, most time first.
    pub projects: Vec<ProjectLine>,
    pub call_us: u64,
    pub unassigned_us: u64,
}

pub fn draft(input: &ReportInput) -> String {
    let mut out = format!("Daily du {}\n\nFait :\n", day_title(input.day));
    if input.projects.is_empty() {
        out.push_str("• (aucun temps attribué)\n");
    }
    for p in &input.projects {
        out.push_str(&format!("• {} ({})\n", p.name, format_duration(p.total_us)));
        for c in p.commits.iter().take(MAX_COMMITS) {
            out.push_str(&format!("  - {c}\n"));
        }
        if p.commits.len() > MAX_COMMITS {
            out.push_str(&format!("  - … et {} autres commits\n", p.commits.len() - MAX_COMMITS));
        }
    }
    let mut extra = Vec::new();
    if input.call_us >= 60_000_000 {
        extra.push(format!("Appels et visios : {}", format_duration(input.call_us)));
    }
    if input.unassigned_us >= 60_000_000 {
        extra.push(format!("Non attribué : {}", format_duration(input.unassigned_us)));
    }
    if !extra.is_empty() {
        out.push('\n');
        out.push_str(&extra.join("\n"));
        out.push('\n');
    }
    out.push_str("\nDemain :\n\nBlocages :\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000_000;

    #[test]
    fn durations_and_dates_are_french() {
        assert_eq!(format_duration(250 * MIN), "4 h 10");
        assert_eq!(format_duration(45 * MIN + 59_000_000), "45 min");
        assert_eq!(format_duration(0), "0 min");
        assert_eq!(day_title(NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()), "mercredi 16 décembre");
    }

    #[test]
    fn draft_lists_projects_commits_and_extras() {
        let commits: Vec<String> = (1..=10).map(|i| format!("feat: change {i}")).collect();
        let text = draft(&ReportInput {
            day: NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
            projects: vec![
                ProjectLine { name: "Chronox".into(), total_us: 250 * MIN, commits },
                ProjectLine { name: "Alpha".into(), total_us: 85 * MIN, commits: vec![] },
            ],
            call_us: 45 * MIN,
            unassigned_us: 30_000_000,
        });
        assert!(text.starts_with("Daily du mercredi 16 décembre\n\nFait :\n• Chronox (4 h 10)\n  - feat: change 1\n"));
        assert!(text.contains("  - feat: change 8\n  - … et 2 autres commits\n• Alpha (1 h 25)\n"));
        assert!(text.contains("Appels et visios : 45 min"));
        assert!(!text.contains("Non attribué"), "under a minute is left out");
        assert!(text.ends_with("Demain :\n\nBlocages :\n"));
    }

    #[test]
    fn empty_day_says_so() {
        let text = draft(&ReportInput {
            day: NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
            projects: vec![],
            call_us: 0,
            unassigned_us: 0,
        });
        assert!(text.contains("• (aucun temps attribué)"));
    }
}
