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

/// Host of an address-bar value (`github.com/x`, `https://www.a.org/p?q`),
/// lower case, without `www.`. `None` for anything that is not a web page
/// (search text, `chrome://`, `file://`, empty).
pub fn host_of(value: &str) -> Option<String> {
    let v = value.trim();
    if v.is_empty() || v.contains(char::is_whitespace) {
        return None;
    }
    let lower = v.to_lowercase();
    let rest = match lower.split_once("://") {
        Some(("http" | "https", rest)) => rest,
        Some(_) => return None,
        None => lower.as_str(),
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.strip_prefix("www.").unwrap_or(host);
    let name = host.split(':').next().unwrap_or("");
    let valid = (name.contains('.') || name == "localhost")
        && !name.starts_with('.')
        && !name.ends_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    valid.then(|| host.to_string())
}

/// Project whose declared site matches an address: same host, and the
/// site's path as a prefix. The longest site wins.
pub fn match_site(sites: &[(i64, String)], address: &str) -> Option<i64> {
    let addr = normalize_site(address)?;
    sites
        .iter()
        .filter(|(_, site)| addr == *site || addr.starts_with(&format!("{site}/")))
        .max_by_key(|(_, site)| site.len())
        .map(|(id, _)| *id)
}

/// Whether a host-only site covers a domain (subdomains included).
pub fn site_covers_domain(site: &str, domain: &str) -> bool {
    !site.contains('/') && (domain == site || domain.ends_with(&format!(".{site}")))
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

/// A project read from pasted text, before creation.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProject {
    pub name: String,
    pub folders: Vec<String>,
    pub sites: Vec<String>,
}

fn looks_like_path(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/'))
        || s.starts_with("\\\\")
        || s.starts_with('/')
}

fn last_part(s: &str) -> &str {
    s.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(s)
}

/// Reads pasted projects, one per line. A line is a name, a folder path, a
/// site, or a name followed by folders and sites separated by tabs, `;` or
/// `|` (as pasted from a spreadsheet). A name is taken from the folder or the
/// site when the line has none. Same names are merged.
pub fn parse_pasted(text: &str) -> Vec<NewProject> {
    let mut out: Vec<NewProject> = Vec::new();
    for line in text.lines() {
        let mut line = line.trim();
        for bullet in ["- ", "* ", "• "] {
            line = line.strip_prefix(bullet).unwrap_or(line).trim();
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut draft = NewProject::default();
        for (i, part) in line.split(['\t', ';', '|']).map(|p| p.trim().trim_matches('"').trim()).enumerate() {
            if part.is_empty() {
                continue;
            }
            if looks_like_path(part) {
                draft.folders.push(part.to_string());
            } else if let Some(site) = normalize_site(part).filter(|_| !part.contains(' ')) {
                draft.sites.push(site);
            } else if i == 0 {
                draft.name = part.split_whitespace().collect::<Vec<_>>().join(" ");
            }
        }
        if draft.name.is_empty() {
            draft.name = match (draft.folders.first(), draft.sites.first()) {
                (Some(f), _) => last_part(f).to_string(),
                (None, Some(s)) => last_part(s).to_string(),
                (None, None) => continue,
            };
        }
        match out.iter_mut().find(|p| p.name.eq_ignore_ascii_case(&draft.name)) {
            Some(p) => {
                p.folders.extend(draft.folders);
                p.sites.extend(draft.sites);
            }
            None => out.push(draft),
        }
    }
    for p in &mut out {
        p.folders = dedup_ci(std::mem::take(&mut p.folders));
        p.sites = dedup_ci(std::mem::take(&mut p.sites));
    }
    out
}

/// Visible subfolders of a folder, sorted, without build or tool folders.
pub fn subfolders(parent: &str) -> std::io::Result<Vec<String>> {
    let mut out: Vec<String> = std::fs::read_dir(parent)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            (!name.starts_with('.') && !crate::folders::is_ignored(&name)).then(|| e.path().display().to_string())
        })
        .collect();
    out.sort_by_key(|p| p.to_lowercase());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_lines_give_names_folders_and_sites() {
        let text = "Chronox\n\
                    - C:\\Users\\moi\\WorkShop\\Site client\\\n\
                    https://github.com/equipe/api-paie\n\
                    Refonte\tD:\\dev\\refonte;figma.com/file/abc\n\
                    # commentaire\n\
                    \n\
                    chronox | C:\\dev\\chronox\n\
                    Version 2.1 du site";
        let got = parse_pasted(text);
        let names: Vec<&str> = got.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Chronox", "Site client", "api-paie", "Refonte", "Version 2.1 du site"]);
        assert_eq!(got[0].folders, vec!["C:\\dev\\chronox"]);
        assert_eq!(got[1].folders, vec!["C:\\Users\\moi\\WorkShop\\Site client\\"]);
        assert_eq!(got[2].sites, vec!["github.com/equipe/api-paie"]);
        assert_eq!(got[3].folders, vec!["D:\\dev\\refonte"]);
        assert_eq!(got[3].sites, vec!["figma.com/file/abc"]);
        assert!(got[4].sites.is_empty());
    }

    #[test]
    fn subfolders_skip_hidden_and_build_folders() {
        let root = std::env::temp_dir().join(format!("chronox-sub-{}", std::process::id()));
        for d in ["beta", "Alpha", ".git", "node_modules"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("file.txt"), "x").unwrap();
        let got = subfolders(&root.display().to_string()).unwrap();
        let names: Vec<&str> = got.iter().map(|p| last_part(p)).collect();
        assert_eq!(names, vec!["Alpha", "beta"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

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
    fn hosts_are_extracted_and_urls_dropped() {
        assert_eq!(host_of("github.com/JN13012/chronox/pull/3").as_deref(), Some("github.com"));
        assert_eq!(host_of("https://www.Example.org/a?b#c").as_deref(), Some("example.org"));
        assert_eq!(host_of("http://user:pw@intra.local:8080/x").as_deref(), Some("intra.local:8080"));
        assert_eq!(host_of("localhost:1420").as_deref(), Some("localhost:1420"));
        assert_eq!(host_of("chrome://settings"), None);
        assert_eq!(host_of("file:///C:/x.pdf"), None);
        assert_eq!(host_of("rust borrow checker"), None);
        assert_eq!(host_of(""), None);
    }

    #[test]
    fn sites_match_host_and_path_prefix() {
        let sites = vec![(1, "github.com".to_string()), (2, "github.com/jn13012/chronox".to_string())];
        assert_eq!(match_site(&sites, "github.com/JN13012/chronox/pull/3"), Some(2));
        assert_eq!(match_site(&sites, "https://github.com/JN13012/chronoxide"), Some(1));
        assert_eq!(match_site(&sites, "gitlab.com/x"), None);
        assert!(site_covers_domain("figma.com", "www2.figma.com"));
        assert!(!site_covers_domain("figma.com", "notfigma.com"));
        assert!(!site_covers_domain("github.com/x", "github.com"));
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
