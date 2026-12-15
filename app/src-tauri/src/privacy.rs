//! Privacy filters applied before anything is stored.
//!
//! Full URLs are never recorded: any URL found in a window title is reduced
//! to its host.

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
