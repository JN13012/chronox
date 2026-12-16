//! Normalization of what the user declares for a project: keywords, folders
//! and sites (decision 003: declared once, checked, never listed).

use std::path::Path;

fn dedup_ci(mut list: Vec<String>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    list.retain(|v| {
        let key = v.to_lowercase();
        let new = !seen.contains(&key);
        seen.push(key);
        new
    });
    list
}

pub fn normalize_keywords(keywords: &[String]) -> Vec<String> {
    dedup_ci(
        keywords
            .iter()
            .map(|k| k.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|k| !k.is_empty())
            .collect(),
    )
}

/// A site as `host[/path-prefix]`, lower case, without scheme, `www.`,
/// query, fragment or trailing slash. `None` if it has no dotted host.
pub fn normalize_site(raw: &str) -> Option<String> {
    let mut s = raw.trim().to_lowercase();
    for scheme in ["https://", "http://"] {
        if let Some(rest) = s.strip_prefix(scheme) {
            s = rest.to_string();
        }
    }
    if let Some(rest) = s.strip_prefix("www.") {
        s = rest.to_string();
    }
    let end = s.find(['?', '#']).unwrap_or(s.len());
    s.truncate(end);
    let s = s.trim_end_matches('/').to_string();
    let host = s.split('/').next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let valid = host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'));
    valid.then_some(s)
}

pub fn normalize_sites(sites: &[String]) -> Vec<String> {
    dedup_ci(sites.iter().filter_map(|s| normalize_site(s)).collect())
}

/// An absolute folder path without quotes or trailing separator.
/// `None` if it is not absolute.
pub fn normalize_folder(raw: &str) -> Option<String> {
    let s = raw.trim().trim_matches('"').trim();
    let mut s = s.to_string();
    while s.len() > 3 && (s.ends_with('\\') || s.ends_with('/')) {
        s.pop();
    }
    let absolute = Path::new(&s).is_absolute() || s.starts_with('/');
    (absolute && !s.is_empty()).then_some(s)
}

/// Normalized folders that exist; the others are returned apart.
pub fn normalize_folders(folders: &[String]) -> (Vec<String>, Vec<String>) {
    let mut ok = Vec::new();
    let mut rejected = Vec::new();
    for f in folders.iter().filter(|f| !f.trim().is_empty()) {
        match normalize_folder(f) {
            Some(n) if Path::new(&n).is_dir() => ok.push(n),
            _ => rejected.push(f.trim().to_string()),
        }
    }
    (dedup_ci(ok), rejected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_are_reduced_to_host_and_path_prefix() {
        assert_eq!(normalize_site("https://www.GitHub.com/JN13012/chronox/").as_deref(), Some("github.com/jn13012/chronox"));
        assert_eq!(normalize_site("figma.com?x=1#y").as_deref(), Some("figma.com"));
        assert_eq!(normalize_site("intra.local:8080/app").as_deref(), Some("intra.local:8080/app"));
        assert_eq!(normalize_site("localhost"), None);
        assert_eq!(normalize_site("not a site"), None);
        assert_eq!(normalize_sites(&["a.com".into(), "A.com/".into(), "".into()]), vec!["a.com"]);
    }

    #[test]
    fn keywords_are_trimmed_and_deduplicated() {
        assert_eq!(normalize_keywords(&[" Chronox ".into(), "chronox".into(), "  ".into(), "client  beta".into()]), vec![
            "Chronox",
            "client beta"
        ]);
    }

    #[test]
    fn folders_must_be_absolute_and_exist() {
        assert_eq!(normalize_folder("relative\\path"), None);
        let dir = std::env::temp_dir();
        let shown = format!("\"{}\\\"", dir.display());
        let (ok, rejected) = normalize_folders(&[shown, "C:\\does\\not\\exist-chronox".into(), "x".into()]);
        assert_eq!(ok.len(), 1);
        assert!(Path::new(&ok[0]).is_dir());
        assert!(!ok[0].ends_with('\\'));
        assert_eq!(rejected.len(), 2);
    }
}
