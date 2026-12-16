//! Privacy filters applied before anything is stored.
//!
//! Full URLs are never recorded: any URL found in a window title is reduced
//! to its host. Excluded applications, excluded title words and private
//! mode are decided here,
//! before the segmenter: their time is kept, their context never stored.

use chrono::{DateTime, Days, Local};
use serde::Serialize;

use crate::segmenter::{Context, State};
use crate::storage::{self, Storage};
use crate::timeline;

const EXCLUDED_APPS_KEY: &str = "excluded_apps";
const PAUSED_UNTIL_KEY: &str = "paused_until_utc_ms";
const EXCLUDED_TITLES_KEY: &str = "excluded_titles";
/// Shortest excluded title word: shorter ones would hide too much.
pub const MIN_TITLE_WORD_CHARS: usize = 3;

/// The user's privacy choices, as stored and shown to the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivacySettings {
    /// Normalized executable names: lower case, ".exe" optional.
    pub excluded_apps: Vec<String>,
    /// Lower-case words or phrases: a title containing one is private.
    pub excluded_titles: Vec<String>,
    /// Private mode until this UTC time; past values mean no pause.
    pub paused_until_utc_ms: Option<i64>,
}

/// Normalizes a user-entered application name; `None` if nothing is left.
pub fn normalize_app(name: &str) -> Option<String> {
    let name = name.trim().rsplit(['\\', '/']).next().unwrap_or("").trim();
    (!name.is_empty()).then(|| name.to_lowercase())
}

impl PrivacySettings {
    pub fn load(db: &Storage) -> storage::Result<Self> {
        let excluded_apps = db
            .setting(EXCLUDED_APPS_KEY)?
            .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok())
            .unwrap_or_default();
        let excluded_titles = db
            .setting(EXCLUDED_TITLES_KEY)?
            .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok())
            .unwrap_or_default();
        let paused_until_utc_ms = db.setting(PAUSED_UNTIL_KEY)?.and_then(|v| v.parse().ok());
        Ok(Self { excluded_apps, excluded_titles, paused_until_utc_ms })
    }

    pub fn save(&self, db: &Storage) -> storage::Result<()> {
        let apps = serde_json::to_string(&self.excluded_apps).unwrap_or_else(|_| "[]".into());
        db.set_setting(EXCLUDED_APPS_KEY, Some(&apps))?;
        let titles = serde_json::to_string(&self.excluded_titles).unwrap_or_else(|_| "[]".into());
        db.set_setting(EXCLUDED_TITLES_KEY, Some(&titles))?;
        let until = self.paused_until_utc_ms.map(|t| t.to_string());
        db.set_setting(PAUSED_UNTIL_KEY, until.as_deref())
    }

    /// Replaces the exclusion list: normalized, sorted, without duplicates.
    pub fn set_excluded_apps(&mut self, apps: &[String]) {
        let mut list: Vec<String> = apps.iter().filter_map(|a| normalize_app(a)).collect();
        list.sort();
        list.dedup();
        self.excluded_apps = list;
    }

    /// Replaces the excluded title words: trimmed, lower case, at least
    /// `MIN_TITLE_WORD_CHARS` characters, sorted, without duplicates.
    pub fn set_excluded_titles(&mut self, words: &[String]) {
        let mut list: Vec<String> = words
            .iter()
            .map(|w| w.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase())
            .filter(|w| w.chars().count() >= MIN_TITLE_WORD_CHARS)
            .collect();
        list.sort();
        list.dedup();
        self.excluded_titles = list;
    }

    /// Whether the title contains an excluded word, ignoring case.
    pub fn is_title_excluded(&self, title: Option<&str>) -> bool {
        let Some(title) = title else { return false };
        let title = title.to_lowercase();
        self.excluded_titles.iter().any(|w| title.contains(w.as_str()))
    }

    pub fn is_paused(&self, now_utc_ms: i64) -> bool {
        self.paused_until_utc_ms.is_some_and(|until| now_utc_ms < until)
    }

    /// Case-insensitive; "chrome" also matches "chrome.exe".
    pub fn is_excluded(&self, exe: &str) -> bool {
        let exe = exe.to_lowercase();
        let base = exe.strip_suffix(".exe").unwrap_or(&exe);
        !exe.is_empty()
            && self
                .excluded_apps
                .iter()
                .any(|e| *e == exe || e == base || e.strip_suffix(".exe") == Some(base))
    }

    /// Replaces the context of a private moment: activity kept, application
    /// and title dropped.
    pub fn apply(&self, state: State, now_utc_ms: i64) -> State {
        match state {
            State::Present(ctx)
                if self.is_paused(now_utc_ms)
                    || self.is_excluded(&ctx.exe)
                    || self.is_title_excluded(ctx.title.as_deref()) =>
            {
                State::Present(Context {
                    exe: String::new(),
                    title: None,
                    active: ctx.active,
                    call: ctx.call,
                    private: true,
                    domain: None,
                    site_project: None,
                })
            }
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseChoice {
    Minutes(i64),
    /// Until the start of the next local day.
    Tomorrow,
}

impl PauseChoice {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "15m" => Some(Self::Minutes(15)),
            "1h" => Some(Self::Minutes(60)),
            "tomorrow" => Some(Self::Tomorrow),
            _ => None,
        }
    }

    pub fn until_utc_ms(self, now: DateTime<Local>) -> i64 {
        match self {
            Self::Minutes(m) => now.timestamp_millis() + m * 60_000,
            Self::Tomorrow => now
                .date_naive()
                .checked_add_days(Days::new(1))
                .and_then(timeline::local_day_bounds)
                .map(|(start, _)| start)
                .unwrap_or(now.timestamp_millis() + 24 * 3_600_000),
        }
    }
}

/// Longest title kept, in characters.
pub const MAX_TITLE_CHARS: usize = 300;

/// Returns the title to store, or `None` when nothing meaningful is left.
pub fn sanitize_title(raw: &str) -> Option<String> {
    let reduced: Vec<String> = raw.split_whitespace().map(reduce_url).collect();
    let joined = reduced.join(" ");
    let trimmed: String = joined.chars().take(MAX_TITLE_CHARS).collect();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

/// Replaces a word that looks like a URL with its host.
fn reduce_url(word: &str) -> String {
    let lower = word.to_ascii_lowercase();
    let rest = ["https://", "http://", "ftp://", "file://"]
        .iter()
        .find_map(|scheme| lower.starts_with(scheme).then(|| &word[scheme.len()..]))
        .or_else(|| lower.starts_with("www.").then_some(word));
    match rest {
        Some(rest) => {
            let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
            let host = &rest[..host_end];
            // Drop any user:password@ part.
            let host = host.rsplit('@').next().unwrap_or(host);
            host.to_string()
        }
        None => word.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segmenter::Unavailable;

    fn present(exe: &str) -> State {
        State::Present(Context {
            exe: exe.into(),
            title: Some("secret".into()),
            active: true,
            call: false,
            private: false,
            ..Default::default()
        })
    }

    #[test]
    fn excluded_app_keeps_time_but_drops_context() {
        let mut p = PrivacySettings::default();
        p.set_excluded_apps(&["  KeePass ".into(), "C:\\Apps\\Bank.exe".into(), "".into()]);
        assert_eq!(p.excluded_apps, vec!["bank.exe", "keepass"]);
        assert!(p.is_excluded("KeePass.exe"));
        assert!(p.is_excluded("bank.exe"));
        assert!(p.is_excluded("BANK"));
        assert!(!p.is_excluded("Code.exe"));
        assert!(!p.is_excluded(""));
        match p.apply(present("KeePass.exe"), 0) {
            State::Present(c) => {
                assert!(c.private && c.active && c.exe.is_empty() && c.title.is_none());
            }
            s => panic!("{s:?}"),
        }
        assert_eq!(p.apply(present("Code.exe"), 0), present("Code.exe"));
    }

    #[test]
    fn pause_applies_until_its_end_only() {
        let p = PrivacySettings { paused_until_utc_ms: Some(1_000), ..Default::default() };
        assert!(matches!(p.apply(present("Code.exe"), 999), State::Present(Context { private: true, .. })));
        assert_eq!(p.apply(present("Code.exe"), 1_000), present("Code.exe"));
        let locked = State::Unavailable(Unavailable::Locked);
        assert_eq!(p.apply(locked.clone(), 0), locked);
    }

    #[test]
    fn pause_choices() {
        use chrono::TimeZone;
        let now = Local.with_ymd_and_hms(2026, 12, 15, 20, 0, 0).unwrap();
        assert_eq!(PauseChoice::parse("15m").unwrap().until_utc_ms(now), now.timestamp_millis() + 900_000);
        let tomorrow = Local.with_ymd_and_hms(2026, 12, 16, 0, 0, 0).unwrap();
        assert_eq!(PauseChoice::Tomorrow.until_utc_ms(now), tomorrow.timestamp_millis());
        assert_eq!(PauseChoice::parse("forever"), None);
    }

    #[test]
    fn settings_round_trip() {
        let db = Storage::open_in_memory().unwrap();
        assert_eq!(PrivacySettings::load(&db).unwrap(), PrivacySettings::default());
        let mut p = PrivacySettings { paused_until_utc_ms: Some(42), ..Default::default() };
        p.set_excluded_apps(&["Bank.exe".into()]);
        p.set_excluded_titles(&["Banque".into()]);
        p.save(&db).unwrap();
        assert_eq!(PrivacySettings::load(&db).unwrap(), p);
        p.paused_until_utc_ms = None;
        p.save(&db).unwrap();
        assert_eq!(PrivacySettings::load(&db).unwrap(), p);
    }

    #[test]
    fn excluded_title_word_makes_the_moment_private() {
        let mut p = PrivacySettings::default();
        p.set_excluded_titles(&["  Ma   Banque ".into(), "rh".into(), "médecin".into(), "MÉDECIN".into()]);
        assert_eq!(p.excluded_titles, vec!["ma banque", "médecin"]);
        let titled = |t: &str| {
            State::Present(Context { exe: "chrome.exe".into(), title: Some(t.into()), active: true, call: false, private: false, ..Default::default() })
        };
        assert!(matches!(p.apply(titled("Compte - MA BANQUE - Chrome"), 0), State::Present(Context { private: true, .. })));
        assert!(matches!(p.apply(titled("RDV Médecin"), 0), State::Present(Context { private: true, .. })));
        assert_eq!(p.apply(titled("Inbox"), 0), titled("Inbox"));
        assert!(!p.is_title_excluded(None));
    }

    #[test]
    fn plain_title_is_kept() {
        assert_eq!(
            sanitize_title("main.rs - Chronox - Visual Studio Code").as_deref(),
            Some("main.rs - Chronox - Visual Studio Code")
        );
    }

    #[test]
    fn url_is_reduced_to_host() {
        assert_eq!(
            sanitize_title("https://example.com/private/path?token=abc - Browser").as_deref(),
            Some("example.com - Browser")
        );
        assert_eq!(
            sanitize_title("HTTP://user:pw@intra.local:8080/x").as_deref(),
            Some("intra.local:8080")
        );
        assert_eq!(sanitize_title("www.site.org/page#frag").as_deref(), Some("www.site.org"));
    }

    #[test]
    fn empty_title_is_none() {
        assert_eq!(sanitize_title("   "), None);
        assert_eq!(sanitize_title(""), None);
    }

    #[test]
    fn long_title_is_truncated_on_char_boundary() {
        let long = "é".repeat(MAX_TITLE_CHARS + 50);
        assert_eq!(sanitize_title(&long).unwrap().chars().count(), MAX_TITLE_CHARS);
    }
}
