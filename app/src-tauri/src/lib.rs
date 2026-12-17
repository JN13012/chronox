//! Chronox desktop application: capture core, tray icon and window.
//!
//! The capture runs in its own thread, independently of the window. Closing
//! the window destroys it (and its WebView); the tray icon keeps the app alive.

mod autostart;
mod capture;
mod folders;
mod git;
mod privacy;
mod projects;
mod recorder;
mod report;
mod review;
mod rhythm;
mod segmenter;
mod storage;
mod timeline;
mod v0import;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate, TimeZone, Timelike};
use serde::Serialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder};

use privacy::{PauseChoice, PrivacySettings};
use recorder::Recorder;
use review::{Assignment, ItemKind, Project, Review, SourceStat, Target};
use segmenter::{State, Unavailable};
use storage::Storage;
use timeline::DayView;

const MAIN_WINDOW: &str = "main";
const SAMPLE_PERIOD: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct LiveStatus {
    /// "starting", "present", "locked", "displayOff", "suspended", "unknown"
    /// or "uncertain".
    state: String,
    exe: Option<String>,
    active: Option<bool>,
    call: Option<bool>,
    /// Excluded application or private mode: no application shown.
    private: Option<bool>,
    /// Private mode end, when a pause is running.
    paused_until_utc_ms: Option<i64>,
    last_sample_utc_ms: Option<i64>,
    storage_error: Option<String>,
    db_path: String,
}

struct Core {
    recorder: Mutex<Recorder>,
    status: Mutex<LiveStatus>,
    /// Lock order: privacy before recorder, never the other way round.
    privacy: Mutex<PrivacySettings>,
    /// Watches project folders; never locked together with the recorder.
    folders: Mutex<folders::FolderWatcher>,
    /// Declared sites (project, site), matched against browser addresses.
    sites: Mutex<Vec<(i64, String)>>,
    stopping: AtomicBool,
}

#[tauri::command]
fn get_status(core: tauri::State<'_, Arc<Core>>) -> LiveStatus {
    core.status.lock().unwrap().clone()
}

#[tauri::command]
fn get_day(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<DayView, String> {
    let date = NaiveDate::parse_from_str(&day, "%Y-%m-%d").map_err(|e| e.to_string())?;
    let (from, to) = timeline::local_day_bounds(date).ok_or("invalid local day")?;
    let rec = core.recorder.lock().unwrap();
    let segments = rec
        .storage()
        .segments_between(from, to)
        .map_err(|e| e.to_string())?;
    Ok(timeline::build_day_view(date, from, to, segments))
}

#[tauri::command]
fn get_privacy(core: tauri::State<'_, Arc<Core>>) -> PrivacySettings {
    core.privacy.lock().unwrap().clone()
}

/// Updates the privacy settings and stores them before they apply.
fn update_privacy(
    core: &Core,
    change: impl FnOnce(&mut PrivacySettings),
) -> Result<PrivacySettings, String> {
    let mut privacy = core.privacy.lock().unwrap();
    let mut next = privacy.clone();
    change(&mut next);
    next.save(core.recorder.lock().unwrap().storage())
        .map_err(|e| e.to_string())?;
    *privacy = next.clone();
    Ok(next)
}

#[tauri::command]
fn set_excluded_apps(
    apps: Vec<String>,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<PrivacySettings, String> {
    update_privacy(&core, |p| p.set_excluded_apps(&apps))
}

#[tauri::command]
fn set_excluded_titles(
    words: Vec<String>,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<PrivacySettings, String> {
    update_privacy(&core, |p| p.set_excluded_titles(&words))
}

/// `choice`: "15m", "1h" or "tomorrow".
#[tauri::command]
fn pause_capture(
    choice: String,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<PrivacySettings, String> {
    let choice = PauseChoice::parse(&choice).ok_or("unknown pause duration")?;
    pause(&core, Some(choice))
}

#[tauri::command]
fn resume_capture(core: tauri::State<'_, Arc<Core>>) -> Result<PrivacySettings, String> {
    pause(&core, None)
}

fn pause(core: &Core, choice: Option<PauseChoice>) -> Result<PrivacySettings, String> {
    let until = choice.map(|c| c.until_utc_ms(Local::now()));
    update_privacy(core, |p| p.paused_until_utc_ms = until)
}

/// Days of past choices that feed the learned rules.
const RULE_HISTORY_DAYS: u64 = 14;

fn parse_day(day: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(|e| e.to_string())
}

fn load_review(storage: &Storage, day: &str) -> Result<Review, String> {
    let date = parse_day(day)?;
    let (from, to) = timeline::local_day_bounds(date).ok_or("invalid local day")?;
    let segments = storage.segments_between(from, to).map_err(|e| e.to_string())?;
    let manual = storage.manual_entries(day).map_err(|e| e.to_string())?;
    review_of(storage, day, date, (from, to), &segments, manual)
}

fn review_of(
    storage: &Storage,
    day: &str,
    date: NaiveDate,
    (from, to): (i64, i64),
    segments: &[storage::StoredSegment],
    manual: Vec<review::ManualEntry>,
) -> Result<Review, String> {
    let err = |e: storage::StorageError| e.to_string();
    let projects = storage.projects().map_err(err)?;
    let assignments = storage.assignments_for_day(day).map_err(err)?;
    let since = date
        .checked_sub_days(chrono::Days::new(RULE_HISTORY_DAYS))
        .unwrap_or(date)
        .format("%Y-%m-%d")
        .to_string();
    let history = storage.assignment_history(&since, day).map_err(err)?;
    let validated_utc_ms = storage.day_validated(day).map_err(err)?;
    let folder_minutes = storage.folder_activity_between(from, to).map_err(err)?;
    let local_hour = |ms: i64| Local.timestamp_millis_opt(ms).single().map_or(0, |d| d.hour());
    Ok(review::build_review(&review::ReviewInput {
        day: day.to_string(),
        from,
        to,
        segments,
        projects: &projects,
        assignments: &assignments,
        manual: &manual,
        folder_minutes: &folder_minutes,
        history: &history,
        validated_utc_ms,
        local_hour: &local_hour,
    }))
}

fn with_storage<T>(core: &Core, f: impl FnOnce(&Storage) -> Result<T, String>) -> Result<T, String> {
    let rec = core.recorder.lock().unwrap();
    f(rec.storage())
}

#[tauri::command]
fn get_review(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<Review, String> {
    with_storage(&core, |s| load_review(s, &day))
}

/// One summary per day of `[from, to]` (local days) that has any capture or
/// time added by hand; empty days are left out.
#[tauri::command]
fn get_rhythm(from: String, to: String, core: tauri::State<'_, Arc<Core>>) -> Result<Vec<rhythm::DayRhythm>, String> {
    let (first, last) = (parse_day(&from)?, parse_day(&to)?);
    if last < first || (last - first).num_days() >= rhythm::MAX_DAYS {
        return Err(format!("période invalide : {from} – {to}"));
    }
    with_storage(&core, |s| {
        let mut out = Vec::new();
        for date in first.iter_days().take_while(|d| *d <= last) {
            let day = date.format("%Y-%m-%d").to_string();
            let bounds = timeline::local_day_bounds(date).ok_or("invalid local day")?;
            let segments = s.segments_between(bounds.0, bounds.1).map_err(|e| e.to_string())?;
            let manual = s.manual_entries(&day).map_err(|e| e.to_string())?;
            if segments.is_empty() && manual.is_empty() {
                continue;
            }
            let review = review_of(s, &day, date, bounds, &segments, manual)?;
            out.push(rhythm::summarize(&review, &segments));
        }
        Ok(out)
    })
}

fn store_choice(storage: &Storage, day: &str, item: &review::ReviewItem, target: Target) -> Result<(), String> {
    if item.kind == ItemKind::Active && target == Target::Pause {
        return Err("une plage active ne peut pas être une pause".into());
    }
    let choice = Assignment {
        kind: item.kind,
        start_utc_ms: item.start_utc_ms,
        end_utc_ms: item.end_utc_ms,
        target,
    };
    storage
        .assign(day, &choice, item.main_exe.as_deref(), Local::now().timestamp_millis())
        .map_err(|e| e.to_string())
}

/// Assigns the item of `kind` starting at `start_utc_ms` (as last shown).
#[tauri::command]
fn assign_item(
    day: String,
    kind: ItemKind,
    start_utc_ms: i64,
    target: Target,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<Review, String> {
    with_storage(&core, |s| {
        let review = load_review(s, &day)?;
        let item = review
            .items
            .iter()
            .find(|i| i.kind == kind && i.start_utc_ms == start_utc_ms)
            .ok_or("cet élément a changé : la journée a été rechargée")?;
        store_choice(s, &day, item, target)?;
        load_review(s, &day)
    })
}

#[tauri::command]
fn accept_suggestions(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<Review, String> {
    with_storage(&core, |s| {
        let review = load_review(s, &day)?;
        for (item, target) in review::pending_suggestions(&review) {
            store_choice(s, &day, item, target)?;
        }
        load_review(s, &day)
    })
}

#[tauri::command]
fn create_project(name: String, core: tauri::State<'_, Arc<Core>>) -> Result<Project, String> {
    let name = check_project_name(&name)?;
    with_storage(&core, |s| {
        let count = s.projects().map_err(|e| e.to_string())?.len();
        let color = review::PROJECT_COLORS[count % review::PROJECT_COLORS.len()];
        // The name is the first keyword: titles that mention it are recognized.
        let keywords = vec![name.clone()];
        s.create_project(&name, color, &keywords, Local::now().timestamp_millis())
            .map_err(|e| {
                if e.is_unique_violation() {
                    format!("un projet « {name} » existe déjà")
                } else {
                    e.to_string()
                }
            })
    })
}

/// Replaces what identifies a project. Folders must exist; sites are
/// reduced to a host and an optional path prefix.
#[tauri::command]
fn set_project_details(
    id: i64,
    keywords: Vec<String>,
    folders: Vec<String>,
    sites: Vec<String>,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<Vec<Project>, String> {
    let keywords = projects::normalize_keywords(&keywords);
    let (folders, missing) = projects::normalize_folders(&folders);
    if !missing.is_empty() {
        return Err(format!("dossier introuvable : {}", missing.join(", ")));
    }
    let bad_sites: Vec<&String> = sites
        .iter()
        .filter(|s| !s.trim().is_empty() && projects::normalize_site(s).is_none())
        .collect();
    if !bad_sites.is_empty() {
        return Err(format!(
            "site non reconnu (attendu : domaine, ex. github.com/equipe/projet) : {}",
            bad_sites.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    let sites = projects::normalize_sites(&sites);
    let list = with_storage(&core, |s| {
        s.set_project_details(id, &keywords, &folders, &sites).map_err(|e| e.to_string())?;
        s.projects().map_err(|e| e.to_string())
    })?;
    watch_folders(&core, &list);
    Ok(list)
}

const PROJECT_NAME_MAX: usize = 60;

fn check_project_name(name: &str) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > PROJECT_NAME_MAX {
        return Err(format!("le nom du projet doit faire de 1 à {PROJECT_NAME_MAX} caractères"));
    }
    Ok(name)
}

#[tauri::command]
fn list_projects(core: tauri::State<'_, Arc<Core>>) -> Result<Vec<Project>, String> {
    with_storage(&core, |s| s.projects().map_err(|e| e.to_string()))
}

/// A pasted project as it would be created, with what prevents it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PastedProject {
    #[serde(flatten)]
    draft: projects::NewProject,
    /// Why it cannot be created as is; `None` when it can.
    problem: Option<String>,
}

#[tauri::command]
fn preview_projects(text: String, core: tauri::State<'_, Arc<Core>>) -> Result<Vec<PastedProject>, String> {
    let existing = with_storage(&core, |s| s.projects().map_err(|e| e.to_string()))?;
    Ok(projects::parse_pasted(&text)
        .into_iter()
        .map(|draft| {
            let (_, missing) = projects::normalize_folders(&draft.folders);
            let problem = if let Err(e) = check_project_name(&draft.name) {
                Some(e)
            } else if existing.iter().any(|p| p.name.eq_ignore_ascii_case(&draft.name)) {
                Some("existe déjà".into())
            } else if !missing.is_empty() {
                Some(format!("dossier introuvable : {}", missing.join(", ")))
            } else {
                None
            };
            PastedProject { draft, problem }
        })
        .collect())
}

/// Creates the pasted projects in one go. Each name is its first keyword.
#[tauri::command]
fn create_projects(list: Vec<projects::NewProject>, core: tauri::State<'_, Arc<Core>>) -> Result<Vec<Project>, String> {
    let all = with_storage(&core, |s| {
        let existing = s.projects().map_err(|e| e.to_string())?;
        let mut new: Vec<Project> = Vec::new();
        for draft in &list {
            let name = check_project_name(&draft.name)?;
            if existing.iter().chain(new.iter()).any(|p| p.name.eq_ignore_ascii_case(&name)) {
                return Err(format!("un projet « {name} » existe déjà"));
            }
            let (folders, missing) = projects::normalize_folders(&draft.folders);
            if !missing.is_empty() {
                return Err(format!("dossier introuvable : {}", missing.join(", ")));
            }
            let color = review::PROJECT_COLORS[(existing.len() + new.len()) % review::PROJECT_COLORS.len()];
            new.push(Project {
                id: 0,
                keywords: vec![name.clone()],
                name,
                color: color.into(),
                folders,
                sites: projects::normalize_sites(&draft.sites),
            });
        }
        s.create_projects(&new, Local::now().timestamp_millis()).map_err(|e| e.to_string())?;
        s.projects().map_err(|e| e.to_string())
    })?;
    watch_folders(&core, &all);
    Ok(all)
}

/// Renames a project; the old name, if it was a keyword, becomes the new one.
#[tauri::command]
fn rename_project(id: i64, name: String, core: tauri::State<'_, Arc<Core>>) -> Result<Vec<Project>, String> {
    let name = check_project_name(&name)?;
    with_storage(&core, |s| {
        let list = s.projects().map_err(|e| e.to_string())?;
        let p = list.iter().find(|p| p.id == id).ok_or("projet introuvable")?;
        let keywords: Vec<String> = p
            .keywords
            .iter()
            .map(|k| if k.eq_ignore_ascii_case(&p.name) { name.clone() } else { k.clone() })
            .collect();
        s.rename_project(id, &name, &projects::normalize_keywords(&keywords)).map_err(|e| {
            if e.is_unique_violation() { format!("un projet « {name} » existe déjà") } else { e.to_string() }
        })?;
        s.projects().map_err(|e| e.to_string())
    })
}

/// Subfolders of a folder, to declare one project per folder.
#[tauri::command]
fn list_subfolders(path: String) -> Result<Vec<String>, String> {
    let folder = projects::normalize_folder(&path).ok_or("chemin absolu attendu, ex. C:\\Users\\moi\\projets")?;
    projects::subfolders(&folder).map_err(|e| format!("dossier illisible : {e}"))
}

/// Command-line import of the v0 history, for the `import-v0` tool.
pub fn import_v0_cli(args: &[String]) -> i32 {
    v0import::cli(args)
}

/// Watches the folders of these projects, and only those, and matches
/// browser addresses against their sites.
fn watch_folders(core: &Core, projects: &[Project]) {
    let wanted: Vec<(i64, String)> = projects
        .iter()
        .flat_map(|p| p.folders.iter().map(move |f| (p.id, f.clone())))
        .collect();
    core.folders.lock().unwrap().sync(&wanted);
    *core.sites.lock().unwrap() = projects
        .iter()
        .flat_map(|p| p.sites.iter().map(move |s| (p.id, s.clone())))
        .collect();
}

/// Days after validation before window titles are deleted (decision 003).
const TITLE_RETENTION_DAYS: u64 = 30;

/// Deletes the titles of days validated more than 30 days ago, keeping the
/// project each title made recognizable so the time sheet does not change.
fn purge_old_titles(storage: &Storage, today: NaiveDate) -> Result<usize, String> {
    let err = |e: storage::StorageError| e.to_string();
    let cutoff = today
        .checked_sub_days(chrono::Days::new(TITLE_RETENTION_DAYS))
        .ok_or("invalid date")?
        .format("%Y-%m-%d")
        .to_string();
    let projects = storage.projects().map_err(err)?;
    let mut count = 0;
    for day in storage.validated_days_before(&cutoff).map_err(err)? {
        let (from, to) = timeline::local_day_bounds(parse_day(&day)?).ok_or("invalid local day")?;
        let frozen: Vec<(i64, Option<i64>)> = storage
            .segments_between(from, to)
            .map_err(err)?
            .iter()
            .filter(|s| s.title.is_some())
            .map(|s| (s.id, review::recognize_segment(&projects, s)))
            .collect();
        count += frozen.len();
        storage.freeze_titles(&frozen).map_err(err)?;
    }
    Ok(count)
}

/// Seconds between two purges of old titles.
const PURGE_EVERY: u32 = 3600;

/// Seconds between two writes of folder activity.
const FOLDER_FLUSH_EVERY: u32 = 60;

/// Stores the folder activity noted since the last call, unless a pause of
/// private mode is running (nothing about that time is kept).
fn flush_folder_activity(core: &Core, privacy: &PrivacySettings, now_utc_ms: i64) {
    let minutes = core.folders.lock().unwrap().drain();
    if minutes.is_empty() || privacy.is_paused(now_utc_ms) {
        return;
    }
    let rec = core.recorder.lock().unwrap();
    if let Err(e) = rec.storage().add_folder_activity(&minutes) {
        eprintln!("chronox: cannot store folder activity: {e}");
    }
}

/// Adds time spent away from the computer. Refused over measured presence
/// or over time already added by hand.
#[tauri::command]
fn add_manual_entry(
    day: String,
    start_utc_ms: i64,
    end_utc_ms: i64,
    project_id: i64,
    core: tauri::State<'_, Arc<Core>>,
) -> Result<Review, String> {
    let date = parse_day(&day)?;
    let (from, to) = timeline::local_day_bounds(date).ok_or("invalid local day")?;
    if start_utc_ms >= end_utc_ms {
        return Err("la fin doit être après le début".into());
    }
    if start_utc_ms < from || end_utc_ms > to {
        return Err("le temps ajouté doit rester dans la journée".into());
    }
    with_storage(&core, |s| {
        let err = |e: storage::StorageError| e.to_string();
        if !s.projects().map_err(err)?.iter().any(|p| p.id == project_id) {
            return Err("projet inconnu".into());
        }
        let segments = s.segments_between(start_utc_ms, end_utc_ms).map_err(err)?;
        if review::overlaps_presence(&segments, start_utc_ms, end_utc_ms) {
            return Err("ce créneau chevauche du temps mesuré : classe-le dans la liste".into());
        }
        let taken = s
            .manual_entries(&day)
            .map_err(err)?
            .iter()
            .any(|m| m.start_utc_ms < end_utc_ms && m.end_utc_ms > start_utc_ms);
        if taken {
            return Err("ce créneau chevauche du temps déjà ajouté".into());
        }
        s.add_manual_entry(&day, start_utc_ms, end_utc_ms, project_id, Local::now().timestamp_millis())
            .map_err(err)?;
        load_review(s, &day)
    })
}

#[tauri::command]
fn delete_manual_entry(day: String, id: i64, core: tauri::State<'_, Arc<Core>>) -> Result<Review, String> {
    with_storage(&core, |s| {
        s.delete_manual_entry(&day, id).map_err(|e| e.to_string())?;
        load_review(s, &day)
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DailyReport {
    /// Generated from the day's data.
    draft: String,
    /// The user's edited text, if saved.
    saved: Option<String>,
    /// What could not be read (a folder outside Git, git missing…).
    notes: Vec<String>,
}

#[tauri::command]
fn get_daily_report(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<DailyReport, String> {
    let date = parse_day(&day)?;
    // Read what is stored, then run git without holding the database.
    let (review, projects, call_us, saved) = with_storage(&core, |s| {
        let err = |e: storage::StorageError| e.to_string();
        let review = load_review(s, &day)?;
        let projects = s.projects().map_err(err)?;
        let call_us: u64 = s
            .segments_between(review.day_start_utc_ms, review.day_end_utc_ms)
            .map_err(err)?
            .iter()
            .filter(|seg| seg.call && !seg.private)
            .map(|seg| timeline::clipped_duration_us(seg, review.day_start_utc_ms, review.day_end_utc_ms))
            .sum();
        Ok((review, projects, call_us, s.daily_report(&day).map_err(err)?))
    })?;

    let mut notes = Vec::new();
    let mut seen_repos: Vec<String> = Vec::new();
    let mut lines: Vec<report::ProjectLine> = Vec::new();
    for total in review.totals.iter().filter(|t| t.total_us >= 60_000_000) {
        let mut commits: Vec<git::Commit> = Vec::new();
        let folders = projects.iter().find(|p| p.id == total.project.id).map(|p| p.folders.clone()).unwrap_or_default();
        for folder in folders {
            let Some(root) = git::repo_root(std::path::Path::new(&folder)) else {
                notes.push(format!("{} : dossier hors dépôt Git ou git absent", total.project.name));
                continue;
            };
            if seen_repos.contains(&root) {
                continue;
            }
            seen_repos.push(root.clone());
            match git::own_commits(std::path::Path::new(&root), review.day_start_utc_ms, review.day_end_utc_ms) {
                Ok(c) => commits.extend(c),
                Err(e) => notes.push(format!("{} : {e}", total.project.name)),
            }
        }
        commits.sort_by_key(|c| c.author_utc_ms);
        lines.push(report::ProjectLine {
            name: total.project.name.clone(),
            total_us: total.total_us,
            commits: commits.into_iter().map(|c| c.subject).collect(),
        });
    }
    let draft = report::draft(&report::ReportInput {
        day: date,
        projects: lines,
        call_us,
        unassigned_us: review.unassigned_us,
    });
    Ok(DailyReport { draft, saved, notes })
}

/// Saves the edited report; an empty text goes back to the generated draft.
#[tauri::command]
fn save_daily_report(day: String, text: String, core: tauri::State<'_, Arc<Core>>) -> Result<(), String> {
    parse_day(&day)?;
    let text = text.trim_end();
    with_storage(&core, |s| {
        s.set_daily_report(&day, (!text.is_empty()).then_some(text), Local::now().timestamp_millis())
            .map_err(|e| e.to_string())
    })
}

/// Validated days used to measure what keywords leave unrecognized.
const SOURCE_STATS_DAYS: usize = 7;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceReport {
    days: Vec<String>,
    sources: Vec<SourceStat>,
}

#[tauri::command]
fn get_source_stats(core: tauri::State<'_, Arc<Core>>) -> Result<SourceReport, String> {
    with_storage(&core, |s| {
        let err = |e: storage::StorageError| e.to_string();
        let days = s.validated_days(SOURCE_STATS_DAYS).map_err(err)?;
        let projects = s.projects().map_err(err)?;
        let mut stats = std::collections::HashMap::new();
        for day in &days {
            let (from, to) = timeline::local_day_bounds(parse_day(day)?).ok_or("invalid local day")?;
            let segments = s.segments_between(from, to).map_err(err)?;
            review::add_source_stats(&mut stats, &segments, &projects, from, to);
        }
        Ok(SourceReport { days, sources: review::source_stats(stats) })
    })
}

#[tauri::command]
fn validate_day(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<Review, String> {
    parse_day(&day)?;
    with_storage(&core, |s| {
        s.set_day_validated(&day, Some(Local::now().timestamp_millis()))
            .map_err(|e| e.to_string())?;
        load_review(s, &day)
    })
}

#[tauri::command]
fn reopen_day(day: String, core: tauri::State<'_, Arc<Core>>) -> Result<Review, String> {
    with_storage(&core, |s| {
        s.set_day_validated(&day, None).map_err(|e| e.to_string())?;
        load_review(s, &day)
    })
}

/// Whether Chronox starts with the user's session. Off until the user turns it on.
#[tauri::command]
fn get_autostart() -> Result<bool, String> {
    autostart::is_enabled()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    if enabled {
        autostart::enable()?;
    } else {
        autostart::disable()?;
    }
    autostart::is_enabled()
}

fn spawn_capture(core: Arc<Core>) {
    std::thread::Builder::new()
        .name("chronox-capture".into())
        .spawn(move || {
            let mut next = Instant::now();
            let mut ticks: u32 = 0;
            loop {
                ticks = ticks.wrapping_add(1);
                if ticks % PURGE_EVERY == 1 {
                    let rec = core.recorder.lock().unwrap();
                    if let Err(e) = purge_old_titles(rec.storage(), Local::now().date_naive()) {
                        eprintln!("chronox: cannot delete old titles: {e}");
                    }
                }
                if ticks.is_multiple_of(FOLDER_FLUSH_EVERY) {
                    let privacy = core.privacy.lock().unwrap().clone();
                    flush_folder_activity(&core, &privacy, chrono::Utc::now().timestamp_millis());
                }
                {
                    let privacy = core.privacy.lock().unwrap().clone();
                    let mut rec = core.recorder.lock().unwrap();
                    if core.stopping.load(Ordering::SeqCst) {
                        return;
                    }
                    let mut obs = capture::observe(capture::DEFAULT_IDLE_THRESHOLD_MS);
                    // The address is reduced to a domain and a matched site,
                    // then dropped: the URL is never stored.
                    if let Some(address) = obs.address.take()
                        && let State::Present(ctx) = &mut obs.state
                    {
                        ctx.domain = projects::host_of(&address);
                        ctx.site_project = projects::match_site(&core.sites.lock().unwrap(), &address);
                    }
                    // Exclusions apply before anything reaches the segmenter.
                    obs.state = privacy.apply(obs.state, obs.utc_ms);
                    rec.observe(&obs);
                    let mut status = core.status.lock().unwrap();
                    status.last_sample_utc_ms = Some(obs.utc_ms);
                    status.storage_error = rec.last_error().map(str::to_string);
                    status.paused_until_utc_ms = privacy
                        .paused_until_utc_ms
                        .filter(|_| privacy.is_paused(obs.utc_ms));
                    match obs.state {
                        State::Present(ctx) => {
                            status.state = "present".into();
                            status.exe = (!ctx.private).then_some(ctx.exe);
                            status.active = Some(ctx.active);
                            status.call = Some(ctx.call);
                            status.private = Some(ctx.private);
                        }
                        State::Unavailable(reason) => {
                            status.state = match reason {
                                Unavailable::Locked => "locked",
                                Unavailable::DisplayOff => "displayOff",
                                Unavailable::Suspended => "suspended",
                                Unavailable::SessionUnknown => "unknown",
                                Unavailable::Uncertain => "uncertain",
                            }
                            .into();
                            status.exe = None;
                            status.active = None;
                            status.call = None;
                            status.private = None;
                        }
                    }
                }
                // Fixed schedule; after a stall (sleep), restart from now.
                next += SAMPLE_PERIOD;
                let now = Instant::now();
                if next > now {
                    std::thread::sleep(next - now);
                } else {
                    next = now;
                }
            }
        })
        .expect("failed to start the capture thread");
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN_WINDOW)
        .cloned();
    if let Some(config) = config {
        match WebviewWindowBuilder::from_config(app, &config).and_then(|b| b.build()) {
            Ok(window) => {
                let _ = window.set_focus();
            }
            Err(e) => eprintln!("chronox: cannot open window: {e}"),
        }
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Ouvrir Chronox", true, None::<&str>)?;
    let private_menu = Submenu::with_items(
        app,
        "Mode privé",
        true,
        &[
            &MenuItem::with_id(app, "pause:15m", "Pause 15 min", true, None::<&str>)?,
            &MenuItem::with_id(app, "pause:1h", "Pause 1 h", true, None::<&str>)?,
            &MenuItem::with_id(app, "pause:tomorrow", "Pause jusqu'à demain", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "resume", "Reprendre la capture", true, None::<&str>)?,
        ],
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quitter Chronox", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&open, &private_menu, &PredefinedMenuItem::separator(app)?, &quit],
    )?;
    let mut tray = TrayIconBuilder::with_id("chronox")
        .tooltip("Chronox")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            id => {
                let choice = match id {
                    "resume" => None,
                    _ => match id.strip_prefix("pause:").and_then(PauseChoice::parse) {
                        Some(c) => Some(c),
                        None => return,
                    },
                };
                if let Some(core) = app.try_state::<Arc<Core>>()
                    && let Err(e) = pause(&core, choice)
                {
                    eprintln!("chronox: cannot change private mode: {e}");
                }
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("chronox.db");
            let storage = Storage::open(&db_path)
                .map_err(|e| format!("cannot open {}: {e}", db_path.display()))?;
            let privacy = PrivacySettings::load(&storage)
                .map_err(|e| format!("cannot read settings: {e}"))?;
            let project_list = storage
                .projects()
                .map_err(|e| format!("cannot read projects: {e}"))?;
            let core = Arc::new(Core {
                folders: Mutex::new(folders::FolderWatcher::new()),
                sites: Mutex::new(Vec::new()),
                privacy: Mutex::new(privacy),
                recorder: Mutex::new(Recorder::new(storage)),
                status: Mutex::new(LiveStatus {
                    state: "starting".into(),
                    db_path: db_path.display().to_string(),
                    ..Default::default()
                }),
                stopping: AtomicBool::new(false),
            });
            watch_folders(&core, &project_list);
            app.manage(core.clone());
            capture::start();
            spawn_capture(core);
            build_tray(app.handle())?;
            // Former Run entry → logon task; off stays off.
            std::thread::spawn(autostart::migrate_run_entry);
            if !std::env::args().any(|a| a == autostart::AUTOSTART_ARG) {
                show_main_window(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            get_day,
            get_autostart,
            set_autostart,
            get_privacy,
            set_excluded_apps,
            set_excluded_titles,
            pause_capture,
            resume_capture,
            get_review,
            get_rhythm,
            assign_item,
            accept_suggestions,
            create_project,
            set_project_details,
            validate_day,
            reopen_day,
            add_manual_entry,
            delete_manual_entry,
            get_source_stats,
            get_daily_report,
            save_daily_report,
            list_projects,
            preview_projects,
            create_projects,
            rename_project,
            list_subfolders
        ])
        .build(tauri::generate_context!())
        .expect("error while building the Chronox application");

    app.run(|app, event| match event {
        // Closing the last window must not stop the capture: only "Quitter"
        // (explicit exit code) ends the application.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => {
            if let Some(core) = app.try_state::<Arc<Core>>() {
                core.stopping.store(true, Ordering::SeqCst);
                let privacy = core.privacy.lock().unwrap().clone();
                flush_folder_activity(&core, &privacy, chrono::Utc::now().timestamp_millis());
                core.recorder.lock().unwrap().stop();
            }
        }
        _ => {}
    });
}

#[cfg(test)]
mod purge_tests {
    use super::*;
    use crate::segmenter::{Context, Segment};

    #[test]
    fn titles_of_old_validated_days_are_deleted_and_projects_kept() {
        let db = Storage::open_in_memory().unwrap();
        let p = db.create_project("Chronox", "#000", &["chronox".into()], 0).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        let (from, _) = timeline::local_day_bounds(day).unwrap();
        let seg = |title: &str| Segment {
            start_utc_ms: from + 3_600_000,
            end_utc_ms: from + 3_660_000,
            duration_us: 60_000_000,
            context: Context { exe: "Code.exe".into(), title: Some(title.into()), active: true, ..Default::default() },
        };
        db.insert(&seg("main.rs - chronox")).unwrap();
        db.insert(&seg("Inbox")).unwrap();
        db.set_day_validated("2026-11-01", Some(1)).unwrap();

        // 30 days later: kept.
        assert_eq!(purge_old_titles(&db, NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()).unwrap(), 0);
        // 31 days later: deleted, the recognized project frozen.
        assert_eq!(purge_old_titles(&db, NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()).unwrap(), 2);
        let rows = db.segments_between(from, from + 86_400_000).unwrap();
        assert!(rows.iter().all(|r| r.title.is_none()));
        assert_eq!(rows.iter().map(|r| r.title_project_id).collect::<Vec<_>>(), vec![Some(p.id), None]);
        // Nothing left to do.
        assert_eq!(purge_old_titles(&db, NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()).unwrap(), 0);
    }
}
