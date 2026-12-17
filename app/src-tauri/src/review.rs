//! Evening review: turns one day of segments into items to classify,
//! suggestions and per-project totals (docs/spec/EVENING_REVIEW.md).
//!
//! Window titles are only compared with project keywords, in memory; they
//! never leave this module.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::storage::StoredSegment;
use crate::timeline::clipped_duration_us;

const MINUTE_MS: i64 = 60_000;
const MINUTE_US: u64 = 60_000_000;
/// Shortest absence listed for classification.
pub const ABSENCE_MIN_MS: i64 = 10 * MINUTE_MS;
/// A break of this length, or this much recognized or private time, cuts a range.
const CUT_GAP_MS: i64 = 5 * MINUTE_MS;
const CUT_OTHER_US: u64 = 5 * MINUTE_US;
/// Ranges shorter than this join the nearest range within reach.
const TINY_US: u64 = 2 * MINUTE_US;
const MERGE_REACH_MS: i64 = 30 * MINUTE_MS;
/// Recognized time this close to a range informs its suggestion.
const NEIGHBOR_MS: i64 = 15 * MINUTE_MS;
/// Learned rule: the main application classified this many times, always on
/// the same project (history window chosen by the caller: 14 days).
const RULE_MIN_COUNT: usize = 3;
const MIN_KEYWORD_CHARS: usize = 3;
/// Folder activity: minutes with changes needed to suggest a project.
const FOLDER_MIN_MINUTES: u64 = 2;

pub const PROJECT_COLORS: [&str; 8] = [
    // Bright enough on the dark theme; amber is kept for "to classify".
    "#A78BFA", "#22D3EE", "#F472B6", "#34D399", "#60A5FA", "#E879F9", "#A3E635", "#FB923C",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub keywords: Vec<String>,
    /// Declared folders (absolute paths), for folder activity.
    pub folders: Vec<String>,
    /// Declared sites: a host, optionally followed by a path prefix.
    pub sites: Vec<String>,
}

impl Project {
    /// Keyword found in the title, compared without case. Longest match wins
    /// across projects (see `recognize`).
    fn matching_keyword_len(&self, title_lower: &str) -> Option<usize> {
        self.keywords
            .iter()
            .map(|k| k.trim().to_lowercase())
            .filter(|k| k.chars().count() >= MIN_KEYWORD_CHARS && title_lower.contains(k.as_str()))
            .map(|k| k.len())
            .max()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    Active,
    Absence,
}

impl ItemKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Absence => "absence",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "active" => Some(Self::Active),
            "absence" => Some(Self::Absence),
            _ => None,
        }
    }
}

/// Where an item goes. A pause only applies to an absence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Target {
    Project { id: i64 },
    Pause,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub kind: ItemKind,
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub target: Target,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub target: Target,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewItem {
    pub kind: ItemKind,
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub duration_us: u64,
    /// Short hint: main applications, or the kind of absence. Never a title.
    pub hint: String,
    /// Application holding at least half of an active range, if any.
    pub main_exe: Option<String>,
    pub suggestion: Option<Suggestion>,
    pub assigned: Option<Target>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BandKind {
    /// Recognized or assigned to a project.
    Project,
    /// Active, not yet assigned.
    Todo,
    Absence,
    Pause,
    Private,
    /// Time added by hand (away from the computer), in its project's colour.
    Manual,
}

/// Time the user added by hand for a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualEntry {
    pub id: i64,
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub project_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Band {
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub kind: BandKind,
    pub project_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectTotal {
    pub project: Project,
    /// Recognized by keywords, without the user's choices.
    pub recognized_us: u64,
    pub total_us: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub day: String,
    pub day_start_utc_ms: i64,
    pub day_end_utc_ms: i64,
    pub validated_utc_ms: Option<i64>,
    /// Active time, private time excluded.
    pub active_us: u64,
    pub private_us: u64,
    pub unassigned_us: u64,
    pub pause_us: u64,
    pub remaining: usize,
    pub manual_us: u64,
    pub items: Vec<ReviewItem>,
    pub bands: Vec<Band>,
    pub totals: Vec<ProjectTotal>,
    pub manual: Vec<ManualEntry>,
}

pub struct ReviewInput<'a> {
    pub day: String,
    pub from: i64,
    pub to: i64,
    pub segments: &'a [StoredSegment],
    pub projects: &'a [Project],
    pub assignments: &'a [Assignment],
    pub manual: &'a [ManualEntry],
    /// (project, minute start) when files changed in its declared folders.
    pub folder_minutes: &'a [(i64, i64)],
    /// (main application, project) of past active assignments.
    pub history: &'a [(String, i64)],
    pub validated_utc_ms: Option<i64>,
    /// Local hour (0-23) of a UTC instant, for the lunch-break rule.
    pub local_hour: &'a dyn Fn(i64) -> u32,
}

#[derive(Debug, Clone, PartialEq)]
enum PieceKind {
    Recognized(i64),
    Unrecognized { exe: String, call: bool, domain: Option<String> },
    Private,
    Inactive,
}

#[derive(Debug, Clone)]
struct Piece {
    start: i64,
    end: i64,
    us: u64,
    kind: PieceKind,
}

#[derive(Debug, Clone)]
struct Draft {
    start: i64,
    end: i64,
    us: u64,
    call_us: u64,
    exes: HashMap<String, u64>,
    domains: HashMap<String, u64>,
}

impl Draft {
    fn absorb(&mut self, other: Draft) {
        self.start = self.start.min(other.start);
        self.end = self.end.max(other.end);
        self.us += other.us;
        self.call_us += other.call_us;
        for (exe, us) in other.exes {
            *self.exes.entry(exe).or_default() += us;
        }
        for (domain, us) in other.domains {
            *self.domains.entry(domain).or_default() += us;
        }
    }

    /// Applications by decreasing time.
    fn ranked_exes(&self) -> Vec<(&str, u64)> {
        let mut v: Vec<(&str, u64)> = self.exes.iter().map(|(e, us)| (e.as_str(), *us)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        v
    }
}

/// Project of a stored segment: keyword in its title, else the project its
/// deleted title made recognizable, else its matched site, else a host-only
/// site covering its domain.
pub fn recognize_segment(projects: &[Project], seg: &StoredSegment) -> Option<i64> {
    let known = |id: i64| projects.iter().any(|p| p.id == id).then_some(id);
    recognize(projects, seg.title.as_deref())
        .or_else(|| seg.title_project_id.and_then(known))
        .or_else(|| seg.site_project_id.and_then(known))
        .or_else(|| {
            let domain = seg.domain.as_deref()?;
            projects
                .iter()
                .find(|p| p.sites.iter().any(|s| crate::projects::site_covers_domain(s, domain)))
                .map(|p| p.id)
        })
}

/// Project whose keyword appears in the title; the longest keyword wins.
pub fn recognize(projects: &[Project], title: Option<&str>) -> Option<i64> {
    let title = title?.to_lowercase();
    projects
        .iter()
        .filter_map(|p| p.matching_keyword_len(&title).map(|len| (len, p.id)))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|(_, id)| id)
}

pub fn app_label(exe: &str) -> String {
    if exe.is_empty() {
        return "Aucune fenêtre".into();
    }
    let cut = exe.len().saturating_sub(4);
    match exe.get(cut..) {
        Some(ext) if cut > 0 && ext.eq_ignore_ascii_case(".exe") => exe[..cut].to_string(),
        _ => exe.to_string(),
    }
}

fn pieces(input: &ReviewInput) -> Vec<Piece> {
    let mut out: Vec<Piece> = input
        .segments
        .iter()
        .filter_map(|seg| {
            let start = seg.start_utc_ms.max(input.from);
            let end = seg.end_utc_ms.min(input.to);
            let us = clipped_duration_us(seg, input.from, input.to);
            if us == 0 && end <= start {
                return None;
            }
            let kind = if seg.private {
                PieceKind::Private
            } else if !seg.active {
                PieceKind::Inactive
            } else if let Some(id) = recognize_segment(input.projects, seg) {
                PieceKind::Recognized(id)
            } else {
                PieceKind::Unrecognized { exe: seg.exe.clone(), call: seg.call, domain: seg.domain.clone() }
            };
            Some(Piece { start, end: end.max(start), us, kind })
        })
        .collect();
    out.sort_by_key(|p| (p.start, p.end));
    out
}

/// Ranges of unrecognized active time (spec: "Plage").
fn active_drafts(pieces: &[Piece]) -> Vec<Draft> {
    let mut drafts: Vec<Draft> = Vec::new();
    let mut cur: Option<Draft> = None;
    let mut other_us: u64 = 0;
    for p in pieces {
        match &p.kind {
            PieceKind::Unrecognized { exe, call, domain } => {
                if let Some(d) = cur.take() {
                    if p.start - d.end >= CUT_GAP_MS || other_us >= CUT_OTHER_US {
                        drafts.push(d);
                    } else {
                        cur = Some(d);
                    }
                }
                let d = cur.get_or_insert_with(|| Draft {
                    start: p.start,
                    end: p.end,
                    us: 0,
                    call_us: 0,
                    exes: HashMap::new(),
                    domains: HashMap::new(),
                });
                d.end = d.end.max(p.end);
                d.us += p.us;
                if *call {
                    d.call_us += p.us;
                }
                *d.exes.entry(exe.clone()).or_default() += p.us;
                if let Some(domain) = domain {
                    *d.domains.entry(domain.clone()).or_default() += p.us;
                }
                other_us = 0;
            }
            PieceKind::Recognized(_) | PieceKind::Private => other_us += p.us,
            PieceKind::Inactive => {}
        }
    }
    drafts.extend(cur);

    // Tiny ranges join the nearest range within reach.
    loop {
        let mut merged = false;
        for i in 0..drafts.len() {
            if drafts[i].us >= TINY_US {
                continue;
            }
            let before = (i > 0).then(|| drafts[i].start - drafts[i - 1].end);
            let after = (i + 1 < drafts.len()).then(|| drafts[i + 1].start - drafts[i].end);
            let target = match (before, after) {
                (Some(b), Some(a)) if a < b => Some((i + 1, a)),
                (Some(b), _) => Some((i - 1, b)),
                (None, Some(a)) => Some((i + 1, a)),
                (None, None) => None,
            };
            if let Some((j, dist)) = target
                && dist <= MERGE_REACH_MS
            {
                let tiny = drafts.remove(i);
                let j = if j > i { j - 1 } else { j };
                drafts[j].absorb(tiny);
                merged = true;
                break;
            }
        }
        if !merged {
            break;
        }
    }
    drafts
}

/// `[start, end)` minus the given ranges, in order.
fn subtract(start: i64, end: i64, holes: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut sorted: Vec<(i64, i64)> = holes.iter().copied().filter(|(s, e)| *e > start && *s < end).collect();
    sorted.sort();
    let mut out = Vec::new();
    let mut cur = start;
    for (s, e) in sorted {
        if s > cur {
            out.push((cur, s));
        }
        cur = cur.max(e);
    }
    if cur < end {
        out.push((cur, end));
    }
    out
}

/// Breaks of at least `ABSENCE_MIN_MS` between two moments of presence, less
/// the time added by hand.
fn absence_ranges(pieces: &[Piece], manual: &[ManualEntry]) -> Vec<(i64, i64, i64)> {
    let holes: Vec<(i64, i64)> = manual.iter().map(|m| (m.start_utc_ms, m.end_utc_ms)).collect();
    let mut breaks = Vec::new();
    let mut last_end: Option<i64> = None;
    for p in pieces.iter().filter(|p| p.kind != PieceKind::Inactive) {
        if let Some(end) = last_end
            && p.start - end >= ABSENCE_MIN_MS
        {
            breaks.push((end, p.start));
        }
        last_end = Some(last_end.map_or(p.end, |e| e.max(p.end)));
    }
    breaks
        .into_iter()
        .flat_map(|(s, e)| subtract(s, e, &holes))
        .filter(|(s, e)| e - s >= ABSENCE_MIN_MS)
        .map(|(s, e)| {
            // Idle time at the screen, as opposed to nothing measured.
            let idle_ms: i64 = pieces
                .iter()
                .filter(|q| q.kind == PieceKind::Inactive)
                .map(|q| q.end.min(e) - q.start.max(s))
                .filter(|ms| *ms > 0)
                .sum();
            (s, e, idle_ms)
        })
        .collect()
}

/// Whether `[start, end)` overlaps measured presence (active or private time).
pub fn overlaps_presence(segments: &[StoredSegment], start: i64, end: i64) -> bool {
    segments
        .iter()
        .filter(|s| s.active || s.private)
        .any(|s| s.start_utc_ms < end && s.end_utc_ms > start)
}

fn find_assignment(assignments: &[Assignment], kind: ItemKind, start: i64, end: i64) -> Option<Target> {
    let span = end - start;
    assignments
        .iter()
        .filter(|a| a.kind == kind)
        .filter_map(|a| {
            let overlap = a.end_utc_ms.min(end) - a.start_utc_ms.max(start);
            let needed = span.min(a.end_utc_ms - a.start_utc_ms);
            (overlap > 0 && overlap * 2 >= needed).then_some((overlap, a.target))
        })
        .max_by_key(|(overlap, _)| *overlap)
        .map(|(_, t)| t)
}

fn project_name(projects: &[Project], id: i64) -> &str {
    projects.iter().find(|p| p.id == id).map_or("?", |p| p.name.as_str())
}

fn suggest_active(input: &ReviewInput, pieces: &[Piece], d: &Draft, main_exe: Option<&str>) -> Option<Suggestion> {
    // 1. Recognized time just before, during or after the range.
    let mut near: HashMap<i64, u64> = HashMap::new();
    for p in pieces {
        if let PieceKind::Recognized(id) = p.kind
            && p.end >= d.start - NEIGHBOR_MS
            && p.start <= d.end + NEIGHBOR_MS
        {
            *near.entry(id).or_default() += p.us;
        }
    }
    let total: u64 = near.values().sum();
    if let Some((&id, &us)) = near.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        && total >= MINUTE_US
        && us * 3 >= total * 2
    {
        return Some(Suggestion {
            target: Target::Project { id },
            reason: format!("temps reconnu {} autour de cette plage", project_name(input.projects, id)),
        });
    }
    // 2. Files changed in a project's declared folders during the range.
    let mut active_minutes: HashMap<i64, u64> = HashMap::new();
    for (project, minute) in input.folder_minutes {
        if *minute + MINUTE_MS > d.start && *minute < d.end {
            *active_minutes.entry(*project).or_default() += 1;
        }
    }
    let total: u64 = active_minutes.values().sum();
    if let Some((&id, &n)) = active_minutes.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        && n >= FOLDER_MIN_MINUTES
        && n * 3 >= total * 2
        && input.projects.iter().any(|p| p.id == id)
    {
        return Some(Suggestion {
            target: Target::Project { id },
            reason: format!("fichiers du projet {} modifiés pendant cette plage", project_name(input.projects, id)),
        });
    }
    // 3. Learned rule on the main application.
    let exe = main_exe?;
    let past: Vec<i64> = input
        .history
        .iter()
        .filter(|(e, _)| e.eq_ignore_ascii_case(exe))
        .map(|(_, id)| *id)
        .collect();
    let first = *past.first()?;
    if past.len() >= RULE_MIN_COUNT
        && past.iter().all(|id| *id == first)
        && input.projects.iter().any(|p| p.id == first)
    {
        return Some(Suggestion {
            target: Target::Project { id: first },
            reason: format!("{} est toujours classé {}", app_label(exe), project_name(input.projects, first)),
        });
    }
    None
}

fn active_hint(d: &Draft) -> String {
    let ranked = d.ranked_exes();
    let mut hint = match ranked.as_slice() {
        [] => String::new(),
        [(a, _)] => app_label(a),
        [(a, ua), (b, ub), ..] => {
            if *ua * 5 >= d.us * 4 || *ub * 10 < d.us {
                format!("Surtout {}", app_label(a))
            } else {
                format!("{}, {}", app_label(a), app_label(b))
            }
        }
    };
    // The main site, when one holds half of the range: grouped, never a list.
    if let Some((domain, us)) = d.domains.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        && us * 2 >= d.us
    {
        hint.push_str(" · ");
        hint.push_str(domain);
    }
    if d.call_us * 10 >= d.us * 3 {
        hint.push_str(" · appel");
    }
    hint
}

pub fn build_review(input: &ReviewInput) -> Review {
    let pieces = pieces(input);
    let mut items: Vec<ReviewItem> = Vec::new();

    for d in active_drafts(&pieces) {
        let ranked = d.ranked_exes();
        let main_exe = ranked
            .first()
            .filter(|(_, us)| us * 2 >= d.us)
            .map(|(e, _)| e.to_string());
        let assigned = find_assignment(input.assignments, ItemKind::Active, d.start, d.end)
            .filter(|t| matches!(t, Target::Project { .. }));
        items.push(ReviewItem {
            kind: ItemKind::Active,
            start_utc_ms: d.start,
            end_utc_ms: d.end,
            duration_us: d.us,
            hint: active_hint(&d),
            suggestion: suggest_active(input, &pieces, &d, main_exe.as_deref()),
            main_exe,
            assigned,
        });
    }

    for (start, end, idle_ms) in absence_ranges(&pieces, input.manual) {
        let span = end - start;
        let hint = if idle_ms * 2 >= span {
            "Inactif devant l'écran"
        } else {
            "Écran verrouillé, éteint ou en veille"
        };
        let midday = (11..14).contains(&(input.local_hour)(start + span / 2));
        let suggestion = (span >= 45 * MINUTE_MS && midday).then(|| Suggestion {
            target: Target::Pause,
            reason: "longue absence en milieu de journée".into(),
        });
        items.push(ReviewItem {
            kind: ItemKind::Absence,
            start_utc_ms: start,
            end_utc_ms: end,
            duration_us: span as u64 * 1000,
            hint: hint.into(),
            main_exe: None,
            suggestion,
            assigned: find_assignment(input.assignments, ItemKind::Absence, start, end),
        });
    }
    items.sort_by_key(|i| (i.start_utc_ms, i.kind == ItemKind::Absence));

    // Totals.
    let mut recognized: HashMap<i64, u64> = HashMap::new();
    let mut assigned: HashMap<i64, u64> = HashMap::new();
    let (mut active_us, mut private_us) = (0u64, 0u64);
    for p in &pieces {
        match p.kind {
            PieceKind::Recognized(id) => {
                active_us += p.us;
                *recognized.entry(id).or_default() += p.us;
            }
            PieceKind::Unrecognized { .. } => active_us += p.us,
            PieceKind::Private => private_us += p.us,
            PieceKind::Inactive => {}
        }
    }
    let (mut unassigned_us, mut pause_us, mut remaining) = (0u64, 0u64, 0usize);
    for item in &items {
        match item.assigned {
            Some(Target::Project { id }) => *assigned.entry(id).or_default() += item.duration_us,
            Some(Target::Pause) => pause_us += item.duration_us,
            None => {
                remaining += 1;
                if item.kind == ItemKind::Active {
                    unassigned_us += item.duration_us;
                }
            }
        }
    }
    let mut manual_us = 0u64;
    for m in input.manual {
        let us = (m.end_utc_ms - m.start_utc_ms).max(0) as u64 * 1000;
        manual_us += us;
        *assigned.entry(m.project_id).or_default() += us;
    }
    let mut totals: Vec<ProjectTotal> = input
        .projects
        .iter()
        .map(|p| {
            let r = recognized.get(&p.id).copied().unwrap_or(0);
            ProjectTotal {
                project: p.clone(),
                recognized_us: r,
                total_us: r + assigned.get(&p.id).copied().unwrap_or(0),
            }
        })
        .collect();
    totals.sort_by(|a, b| b.total_us.cmp(&a.total_us).then(a.project.name.cmp(&b.project.name)));

    Review {
        day: input.day.clone(),
        day_start_utc_ms: input.from,
        day_end_utc_ms: input.to,
        validated_utc_ms: input.validated_utc_ms,
        active_us,
        private_us,
        unassigned_us,
        pause_us,
        remaining,
        manual_us,
        bands: bands(&pieces, &items, input.manual),
        items,
        totals,
        manual: input.manual.to_vec(),
    }
}

fn bands(pieces: &[Piece], items: &[ReviewItem], manual: &[ManualEntry]) -> Vec<Band> {
    let item_target = |kind: ItemKind, t: i64| {
        items
            .iter()
            .find(|i| i.kind == kind && i.start_utc_ms <= t && t <= i.end_utc_ms)
            .and_then(|i| i.assigned)
    };
    let mut out: Vec<Band> = Vec::new();
    for p in pieces {
        let (kind, project_id) = match p.kind {
            PieceKind::Recognized(id) => (BandKind::Project, Some(id)),
            PieceKind::Unrecognized { .. } => match item_target(ItemKind::Active, p.start) {
                Some(Target::Project { id }) => (BandKind::Project, Some(id)),
                _ => (BandKind::Todo, None),
            },
            PieceKind::Private => (BandKind::Private, None),
            PieceKind::Inactive => continue,
        };
        out.push(Band { start_utc_ms: p.start, end_utc_ms: p.end, kind, project_id });
    }
    for i in items.iter().filter(|i| i.kind == ItemKind::Absence) {
        let (kind, project_id) = match i.assigned {
            Some(Target::Project { id }) => (BandKind::Project, Some(id)),
            Some(Target::Pause) => (BandKind::Pause, None),
            None => (BandKind::Absence, None),
        };
        out.push(Band { start_utc_ms: i.start_utc_ms, end_utc_ms: i.end_utc_ms, kind, project_id });
    }
    for m in manual {
        out.push(Band {
            start_utc_ms: m.start_utc_ms,
            end_utc_ms: m.end_utc_ms,
            kind: BandKind::Manual,
            project_id: Some(m.project_id),
        });
    }
    out.sort_by_key(|b| b.start_utc_ms);
    // Merge touching bands of the same kind (gaps up to one minute).
    let mut merged: Vec<Band> = Vec::with_capacity(out.len());
    for b in out {
        if let Some(last) = merged.last_mut()
            && last.kind == b.kind
            && last.project_id == b.project_id
            && b.start_utc_ms - last.end_utc_ms <= MINUTE_MS
        {
            last.end_utc_ms = last.end_utc_ms.max(b.end_utc_ms);
            continue;
        }
        merged.push(b);
    }
    merged
}

/// Active time of one application and the part recognized by keywords.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceStat {
    pub exe: String,
    pub active_us: u64,
    pub recognized_us: u64,
}

/// Adds one day's active time per application (private time left out).
pub fn add_source_stats(
    stats: &mut HashMap<String, (u64, u64)>,
    segments: &[StoredSegment],
    projects: &[Project],
    from: i64,
    to: i64,
) {
    for seg in segments.iter().filter(|s| s.active && !s.private) {
        let us = clipped_duration_us(seg, from, to);
        let entry = stats.entry(seg.exe.to_lowercase()).or_default();
        entry.0 += us;
        if recognize_segment(projects, seg).is_some() {
            entry.1 += us;
        }
    }
}

/// Applications by decreasing unrecognized time.
pub fn source_stats(stats: HashMap<String, (u64, u64)>) -> Vec<SourceStat> {
    let mut v: Vec<SourceStat> = stats
        .into_iter()
        .map(|(exe, (active_us, recognized_us))| SourceStat { exe, active_us, recognized_us })
        .collect();
    v.sort_by(|a, b| {
        (b.active_us - b.recognized_us)
            .cmp(&(a.active_us - a.recognized_us))
            .then(a.exe.cmp(&b.exe))
    });
    v
}

/// Suggestions for every item still unassigned: the "accept" action.
pub fn pending_suggestions(review: &Review) -> Vec<(&ReviewItem, Target)> {
    review
        .items
        .iter()
        .filter(|i| i.assigned.is_none())
        .filter_map(|i| i.suggestion.as_ref().map(|s| (i, s.target)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: i64 = MINUTE_MS;

    fn seg(start_min: i64, end_min: i64, exe: &str, title: &str, active: bool) -> StoredSegment {
        StoredSegment {
            id: start_min,
            start_utc_ms: start_min * M,
            end_utc_ms: end_min * M,
            duration_us: ((end_min - start_min) * M * 1000) as u64,
            exe: exe.into(),
            title: Some(title.into()),
            active,
            call: false,
            private: false,
            domain: None,
            site_project_id: None,
            title_project_id: None,
            source: None,
        }
    }

    fn projects() -> Vec<Project> {
        vec![
            Project { id: 1, name: "Chronox".into(), color: "#000".into(), keywords: vec!["chronox".into()], ..Default::default() },
            Project { id: 2, name: "Alpha".into(), color: "#111".into(), keywords: vec!["alpha".into(), "alpha-site".into()], ..Default::default() },
        ]
    }

    fn noon(_: i64) -> u32 {
        12
    }

    fn review(segments: &[StoredSegment], assignments: &[Assignment], history: &[(String, i64)]) -> Review {
        let projects = projects();
        build_review(&ReviewInput {
            day: "2026-12-16".into(),
            from: 0,
            to: 24 * 60 * M,
            segments,
            projects: &projects,
            assignments,
            manual: &[],
            folder_minutes: &[],
            history,
            validated_utc_ms: None,
            local_hour: &noon,
        })
    }

    fn mins(us: u64) -> u64 {
        us / MINUTE_US
    }

    #[test]
    fn keywords_match_without_case_and_longest_wins() {
        let p = projects();
        assert_eq!(recognize(&p, Some("Pull request · CHRONOX")), Some(1));
        assert_eq!(recognize(&p, Some("alpha-site chronox")), Some(2));
        assert_eq!(recognize(&p, Some("Boîte de réception")), None);
        assert_eq!(recognize(&p, None), None);
        let short = vec![Project { id: 3, name: "X".into(), color: "#000".into(), keywords: vec!["ab".into()], ..Default::default() }];
        assert_eq!(recognize(&short, Some("about")), None);
    }

    #[test]
    fn recognized_time_is_attributed_and_the_rest_grouped() {
        let segs = [
            seg(0, 30, "Code.exe", "main.rs - chronox", true),
            seg(30, 50, "chrome.exe", "Inbox", true),
            seg(50, 52, "claude.exe", "Claude", true), // short break inside: same range
            seg(53, 70, "chrome.exe", "Docs", true),
        ];
        let r = review(&segs, &[], &[]);
        assert_eq!(mins(r.active_us), 69);
        assert_eq!(r.items.len(), 1);
        let item = &r.items[0];
        assert_eq!(item.kind, ItemKind::Active);
        assert_eq!(mins(item.duration_us), 39);
        assert_eq!(item.main_exe.as_deref(), Some("chrome.exe"));
        assert_eq!(item.hint, "Surtout chrome");
        assert_eq!(r.totals[0].project.id, 1);
        assert_eq!(mins(r.totals[0].total_us), 30);
        assert_eq!(mins(r.unassigned_us), 39);
        // Chronox before, nothing else around: suggested.
        assert_eq!(item.suggestion.as_ref().unwrap().target, Target::Project { id: 1 });
    }

    #[test]
    fn long_recognized_run_or_break_cuts_ranges() {
        let segs = [
            seg(0, 20, "chrome.exe", "Inbox", true),
            seg(20, 40, "Code.exe", "chronox", true), // 20 min recognized: cut
            seg(40, 60, "chrome.exe", "Inbox", true),
            seg(66, 80, "chrome.exe", "Inbox", true), // 6 min gap: cut
        ];
        let r = review(&segs, &[], &[]);
        let starts: Vec<i64> = r.items.iter().filter(|i| i.kind == ItemKind::Active).map(|i| i.start_utc_ms / M).collect();
        assert_eq!(starts, vec![0, 40, 66]);
    }

    #[test]
    fn tiny_ranges_join_their_nearest_neighbour() {
        let segs = [
            seg(0, 20, "chrome.exe", "Inbox", true),
            seg(20, 40, "Code.exe", "chronox", true),
            seg(40, 41, "chrome.exe", "Inbox", true), // 1 min, alone
            seg(41, 60, "Code.exe", "chronox", true),
            seg(60, 90, "chrome.exe", "Inbox", true),
        ];
        let r = review(&segs, &[], &[]);
        let items: Vec<(i64, i64)> = r.items.iter().map(|i| (i.start_utc_ms / M, i.end_utc_ms / M)).collect();
        assert_eq!(items, vec![(0, 20), (40, 90)]);
    }

    #[test]
    fn absences_are_listed_with_their_kind_and_lunch_suggestion() {
        let segs = [
            seg(0, 30, "chrome.exe", "Inbox", true),
            seg(30, 45, "chrome.exe", "Inbox", false), // idle at the screen
            seg(45, 60, "chrome.exe", "Inbox", true),
            seg(120, 130, "chrome.exe", "Inbox", true), // 60 min with nothing measured
            seg(135, 140, "chrome.exe", "Inbox", true), // 5 min: not an absence
        ];
        let r = review(&segs, &[], &[]);
        let abs: Vec<&ReviewItem> = r.items.iter().filter(|i| i.kind == ItemKind::Absence).collect();
        assert_eq!(abs.len(), 2);
        assert_eq!(abs[0].hint, "Inactif devant l'écran");
        assert_eq!(abs[0].suggestion, None);
        assert_eq!(mins(abs[1].duration_us), 60);
        assert_eq!(abs[1].hint, "Écran verrouillé, éteint ou en veille");
        assert_eq!(abs[1].suggestion.as_ref().unwrap().target, Target::Pause);
    }

    #[test]
    fn assignments_follow_a_range_that_grew() {
        let segs = [seg(0, 60, "chrome.exe", "Inbox", true)];
        let stored = Assignment { kind: ItemKind::Active, start_utc_ms: 0, end_utc_ms: 20 * M, target: Target::Project { id: 2 } };
        let r = review(&segs, std::slice::from_ref(&stored), &[]);
        assert_eq!(r.items[0].assigned, Some(Target::Project { id: 2 }));
        assert_eq!(mins(r.totals[0].total_us), 60);
        assert_eq!(r.unassigned_us, 0);
        assert_eq!(r.remaining, 0);
        assert!(r.bands.iter().all(|b| b.kind == BandKind::Project && b.project_id == Some(2)));
    }

    #[test]
    fn absence_assigned_to_a_project_counts_in_it_but_not_as_active() {
        let segs = [seg(0, 30, "Code.exe", "chronox", true), seg(60, 90, "Code.exe", "chronox", true)];
        let a = Assignment { kind: ItemKind::Absence, start_utc_ms: 30 * M, end_utc_ms: 60 * M, target: Target::Project { id: 1 } };
        let r = review(&segs, &[a], &[]);
        assert_eq!(mins(r.active_us), 60);
        assert_eq!(mins(r.totals[0].total_us), 90);
        assert_eq!(mins(r.totals[0].recognized_us), 60);
    }

    #[test]
    fn learned_rule_needs_three_consistent_choices() {
        let segs = [seg(0, 30, "EXCEL.EXE", "Budget.xlsx", true)];
        let h = |n: usize, other: bool| {
            let mut v = vec![("excel.exe".to_string(), 2); n];
            if other {
                v.push(("EXCEL.EXE".into(), 1));
            }
            v
        };
        assert_eq!(review(&segs, &[], &h(2, false)).items[0].suggestion, None);
        let s = review(&segs, &[], &h(3, false)).items[0].suggestion.clone().unwrap();
        assert_eq!(s.target, Target::Project { id: 2 });
        assert_eq!(s.reason, "EXCEL est toujours classé Alpha");
        assert_eq!(review(&segs, &[], &h(3, true)).items[0].suggestion, None);
    }

    #[test]
    fn private_time_is_counted_apart_and_never_listed() {
        let mut p = seg(0, 20, "", "", true);
        p.private = true;
        p.title = None;
        let r = review(&[p, seg(20, 40, "Code.exe", "chronox", true)], &[], &[]);
        assert_eq!(mins(r.private_us), 20);
        assert_eq!(mins(r.active_us), 20);
        assert!(r.items.is_empty());
        assert_eq!(r.bands[0].kind, BandKind::Private);
    }

    fn review_with_manual(segments: &[StoredSegment], manual: &[ManualEntry]) -> Review {
        let projects = projects();
        build_review(&ReviewInput {
            day: "2026-12-16".into(),
            from: 0,
            to: 24 * 60 * M,
            segments,
            projects: &projects,
            assignments: &[],
            manual,
            folder_minutes: &[],
            history: &[],
            validated_utc_ms: None,
            local_hour: &noon,
        })
    }

    #[test]
    fn manual_time_counts_and_covers_part_of_an_absence() {
        let segs = [seg(0, 30, "Code.exe", "chronox", true), seg(120, 150, "Code.exe", "chronox", true)];
        // 30 → 120 is a 90 min absence; 35 → 70 was spent on Alpha away from the PC.
        let m = ManualEntry { id: 1, start_utc_ms: 35 * M, end_utc_ms: 70 * M, project_id: 2 };
        let r = review_with_manual(&segs, std::slice::from_ref(&m));
        let abs: Vec<(i64, i64)> = r.items.iter().map(|i| (i.start_utc_ms / M, i.end_utc_ms / M)).collect();
        assert_eq!(abs, vec![(70, 120)]); // 30 → 35 is under 10 min: dropped
        assert_eq!(mins(r.manual_us), 35);
        assert_eq!(mins(r.active_us), 60);
        let alpha = r.totals.iter().find(|t| t.project.id == 2).unwrap();
        assert_eq!(mins(alpha.total_us), 35);
        assert!(r.bands.iter().any(|b| b.kind == BandKind::Manual && b.project_id == Some(2)));
    }

    #[test]
    fn folder_activity_suggests_before_learned_rules() {
        let projects = projects();
        let segs = [seg(0, 30, "claude.exe", "Claude", true)];
        let history = vec![("claude.exe".to_string(), 1); 3];
        let build = |minutes: &[(i64, i64)]| {
            build_review(&ReviewInput {
                day: "2026-12-16".into(),
                from: 0,
                to: 24 * 60 * M,
                segments: &segs,
                projects: &projects,
                assignments: &[],
                manual: &[],
                folder_minutes: minutes,
                history: &history,
                validated_utc_ms: None,
                local_hour: &noon,
            })
            .items[0]
                .suggestion
                .clone()
                .unwrap()
        };
        // One minute only: not enough, the learned rule applies.
        assert_eq!(build(&[(2, 5 * M)]).target, Target::Project { id: 1 });
        // Alpha's files changed for 3 minutes of the range.
        let s = build(&[(2, 5 * M), (2, 6 * M), (2, 20 * M), (1, 40 * M)]);
        assert_eq!(s.target, Target::Project { id: 2 });
        assert_eq!(s.reason, "fichiers du projet Alpha modifiés pendant cette plage");
    }

    #[test]
    fn domains_sites_and_frozen_titles_are_recognized() {
        let mut p = projects();
        p[1].sites = vec!["figma.com".into()];
        let mut frozen = seg(0, 10, "Code.exe", "", true);
        frozen.title = None;
        frozen.title_project_id = Some(1);
        let mut site = seg(10, 20, "chrome.exe", "PR", true);
        site.site_project_id = Some(1);
        let mut domain = seg(20, 30, "chrome.exe", "Design", true);
        domain.domain = Some("www.figma.com".into());
        let mut gone = seg(30, 40, "chrome.exe", "x", true);
        gone.title_project_id = Some(99); // deleted project: ignored
        assert_eq!(recognize_segment(&p, &frozen), Some(1));
        assert_eq!(recognize_segment(&p, &site), Some(1));
        assert_eq!(recognize_segment(&p, &domain), Some(2));
        assert_eq!(recognize_segment(&p, &gone), None);
    }

    #[test]
    fn main_site_appears_in_the_hint() {
        let mut a = seg(0, 20, "chrome.exe", "Inbox", true);
        a.domain = Some("mail.google.com".into());
        let b = seg(20, 25, "Code.exe", "notes", true);
        let r = review(&[a, b], &[], &[]);
        assert_eq!(r.items[0].hint, "Surtout chrome · mail.google.com");
    }

    #[test]
    fn presence_overlap_is_detected() {
        let segs = [seg(0, 30, "Code.exe", "x", true), seg(30, 60, "Code.exe", "x", false)];
        assert!(overlaps_presence(&segs, 20 * M, 40 * M));
        assert!(!overlaps_presence(&segs, 30 * M, 60 * M));
    }

    #[test]
    fn source_stats_rank_unrecognized_time_first() {
        let p = projects();
        let mut stats = HashMap::new();
        let segs = [
            seg(0, 30, "chrome.exe", "chronox - GitHub", true),
            seg(30, 40, "chrome.exe", "Inbox", true),
            seg(40, 100, "claude.exe", "Claude", true),
            seg(100, 110, "claude.exe", "Claude", false),
        ];
        add_source_stats(&mut stats, &segs, &p, 0, 24 * 60 * M);
        let v = source_stats(stats);
        assert_eq!(v[0].exe, "claude.exe");
        assert_eq!((mins(v[0].active_us), mins(v[0].recognized_us)), (60, 0));
        assert_eq!((mins(v[1].active_us), mins(v[1].recognized_us)), (40, 30));
    }

    #[test]
    fn pending_suggestions_skip_assigned_items() {
        let segs = [seg(0, 30, "Code.exe", "chronox", true), seg(30, 60, "chrome.exe", "Inbox", true)];
        let r = review(&segs, &[], &[]);
        assert_eq!(pending_suggestions(&r).len(), 1);
        let a = Assignment { kind: ItemKind::Active, start_utc_ms: 30 * M, end_utc_ms: 60 * M, target: Target::Project { id: 2 } };
        let r = review(&segs, &[a], &[]);
        assert!(pending_suggestions(&r).is_empty());
    }
}
