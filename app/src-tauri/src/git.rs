//! Local reading of the user's own Git commits in declared project folders,
//! for the daily report. Runs `git`; nothing is sent anywhere.

use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub author_utc_ms: i64,
    pub subject: String,
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| format!("git introuvable : {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Root of the repository holding `folder`, if any.
pub fn repo_root(folder: &Path) -> Option<String> {
    git(folder, &["rev-parse", "--show-toplevel"]).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Parses `git log --format=%at%x09%s` output, keeping commits in `[from, to)`.
pub fn parse_log(output: &str, from_utc_ms: i64, to_utc_ms: i64) -> Vec<Commit> {
    let mut commits: Vec<Commit> = output
        .lines()
        .filter_map(|line| {
            let (time, subject) = line.split_once('\t')?;
            let ms = time.trim().parse::<i64>().ok()? * 1000;
            let subject = subject.trim();
            (ms >= from_utc_ms && ms < to_utc_ms && !subject.is_empty())
                .then(|| Commit { author_utc_ms: ms, subject: subject.to_string() })
        })
        .collect();
    commits.sort_by_key(|c| c.author_utc_ms);
    commits
}

/// The user's own commits (repository `user.email`) in `[from, to)`, oldest
/// first, merges left out.
pub fn own_commits(repo: &Path, from_utc_ms: i64, to_utc_ms: i64) -> Result<Vec<Commit>, String> {
    let email = git(repo, &["config", "user.email"])?.trim().to_string();
    if email.is_empty() {
        return Err("adresse Git (user.email) non configurée".into());
    }
    let since = chrono::DateTime::from_timestamp(from_utc_ms / 1000 - 86_400, 0)
        .map(|d| format!("--since={}", d.to_rfc3339()))
        .ok_or("date invalide")?;
    let author = format!("--author={email}");
    let out = git(repo, &["log", "--all", "--no-merges", &since, &author, "--format=%at%x09%s"])?;
    let mut commits = parse_log(&out, from_utc_ms, to_utc_ms);
    commits.dedup_by(|a, b| a.subject == b.subject && a.author_utc_ms == b.author_utc_ms);
    Ok(commits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_lines_are_parsed_and_bounded() {
        let out = "200\tfeat: b\n100\tfeat: a\n50\told\nbad line\n300\t\n";
        let commits = parse_log(out, 100_000, 250_000);
        let subjects: Vec<&str> = commits.iter().map(|c| c.subject.as_str()).collect();
        assert_eq!(subjects, vec!["feat: a", "feat: b"]);
    }

    #[test]
    fn a_real_repository_is_read() {
        let dir = std::env::temp_dir().join(format!("chronox-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        if git(&dir, &["init", "-q"]).is_err() {
            return; // git not installed: nothing to check here
        }
        git(&dir, &["config", "user.email", "me@example.test"]).unwrap();
        git(&dir, &["config", "user.name", "Me"]).unwrap();
        std::fs::write(dir.join("a.txt"), "a").unwrap();
        git(&dir, &["add", "."]).unwrap();
        git(&dir, &["commit", "-q", "-m", "feat: first"]).unwrap();
        git(&dir, &["-c", "user.email=other@example.test", "commit", "-q", "--allow-empty", "-m", "theirs"]).unwrap();
        let now = chrono::Utc::now().timestamp_millis();
        let commits = own_commits(&dir, now - 3_600_000, now + 60_000).unwrap();
        assert_eq!(commits.iter().map(|c| c.subject.as_str()).collect::<Vec<_>>(), vec!["feat: first"]);
        assert!(repo_root(&dir.join(".git").join("..")).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
