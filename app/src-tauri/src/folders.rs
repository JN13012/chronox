//! Activity of the folders declared for a project (spec ENRICHED_CAPTURE §4.2).
//!
//! A watcher per folder notes, per minute and per project, that at least one
//! file changed. File names are compared in memory to skip build and tool
//! folders, then dropped: no name, path or content is ever stored.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// (project id, minute start in UTC milliseconds).
pub type Minute = (i64, i64);
type Sink = Arc<Mutex<HashSet<Minute>>>;

/// Folders whose changes say nothing about the user's work.
const IGNORED_DIRS: [&str; 13] = [
    ".git", "node_modules", "target", "dist", "build", ".vs", ".idea", "__pycache__", ".next", "obj", ".cache", ".venv",
    "venv",
];

/// Whether a changed path (relative to the watched folder) is ignored.
pub fn is_ignored(relative: &str) -> bool {
    relative
        .split(['\\', '/'])
        .any(|part| IGNORED_DIRS.iter().any(|d| part.eq_ignore_ascii_case(d)))
}

pub fn minute_of(utc_ms: i64) -> i64 {
    utc_ms - utc_ms.rem_euclid(60_000)
}

/// Asks a watcher thread to stop; it does within about a second.
struct Watch {
    stop: Arc<AtomicBool>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

#[derive(Default)]
pub struct FolderWatcher {
    sink: Sink,
    watches: HashMap<(i64, String), Watch>,
}

impl FolderWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    /// Watches exactly these (project, folder) pairs.
    pub fn sync(&mut self, wanted: &[(i64, String)]) {
        let wanted: HashSet<(i64, String)> = wanted.iter().cloned().collect();
        self.watches.retain(|key, _| wanted.contains(key));
        for key in wanted {
            if self.watches.contains_key(&key) {
                continue;
            }
            let stop = Arc::new(AtomicBool::new(false));
            spawn(key.0, key.1.clone(), self.sink.clone(), stop.clone());
            self.watches.insert(key, Watch { stop });
        }
    }

    /// Minutes with activity noted since the last call.
    pub fn drain(&self) -> Vec<Minute> {
        let mut sink = self.sink.lock().unwrap();
        let mut out: Vec<Minute> = sink.drain().collect();
        out.sort();
        out
    }

    #[cfg(test)]
    fn note(&self, minute: Minute) {
        self.sink.lock().unwrap().insert(minute);
    }
}

#[cfg(not(windows))]
fn spawn(_project: i64, _folder: String, _sink: Sink, _stop: Arc<AtomicBool>) {}

#[cfg(windows)]
fn spawn(project: i64, folder: String, sink: Sink, stop: Arc<AtomicBool>) {
    let name = format!("chronox-folder-{project}");
    let _ = std::thread::Builder::new().name(name).spawn(move || {
        // SAFETY: Win32 calls on handles owned by this thread.
        if let Err(e) = unsafe { windows_watch::run(project, &folder, &sink, &stop) } {
            eprintln!("chronox: folder watch stopped for project {project}: {e}");
        }
    });
}

#[cfg(windows)]
mod windows_watch {
    use std::sync::atomic::{AtomicBool, Ordering};

    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE_DIR_NAME,
        FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE, FILE_SHARE_DELETE,
        FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadDirectoryChangesW,
    };
    use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResultEx, OVERLAPPED};
    use windows::Win32::System::Threading::CreateEventW;
    use windows::core::{HRESULT, PCWSTR};

    use super::{Sink, is_ignored, minute_of};

    const WAIT_TIMEOUT: u32 = 258;
    const BUFFER_WORDS: usize = 16 * 1024;

    struct Owned(HANDLE);

    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: the handle is owned and closed once.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    pub unsafe fn run(project: i64, folder: &str, sink: &Sink, stop: &AtomicBool) -> windows::core::Result<()> {
        let wide: Vec<u16> = folder.encode_utf16().chain(Some(0)).collect();
        let dir = Owned(unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                FILE_LIST_DIRECTORY.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                None,
            )?
        });
        let event = Owned(unsafe { CreateEventW(None, true, false, PCWSTR::null())? });
        let mut buffer = vec![0u32; BUFFER_WORDS];
        let filter = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_LAST_WRITE
            | FILE_NOTIFY_CHANGE_SIZE;
        while !stop.load(Ordering::SeqCst) {
            let mut ov = OVERLAPPED { hEvent: event.0, ..Default::default() };
            unsafe {
                ReadDirectoryChangesW(
                    dir.0,
                    buffer.as_mut_ptr().cast(),
                    (buffer.len() * 4) as u32,
                    true,
                    filter,
                    None,
                    Some(&mut ov),
                    None,
                )?;
            }
            loop {
                let mut bytes = 0u32;
                match unsafe { GetOverlappedResultEx(dir.0, &ov, &mut bytes, 1000, false) } {
                    Ok(()) => {
                        // SAFETY: the system wrote `bytes` bytes into the buffer.
                        let data = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), bytes as usize) };
                        if relevant_change(data) {
                            let now = chrono::Utc::now().timestamp_millis();
                            sink.lock().unwrap().insert((project, minute_of(now)));
                        }
                        break;
                    }
                    Err(e) if e.code() == HRESULT::from_win32(WAIT_TIMEOUT) => {
                        if stop.load(Ordering::SeqCst) {
                            unsafe {
                                let _ = CancelIoEx(dir.0, Some(&ov));
                                let _ = GetOverlappedResultEx(dir.0, &ov, &mut bytes, u32::MAX, false);
                            }
                            return Ok(());
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(())
    }

    /// Whether a `FILE_NOTIFY_INFORMATION` list holds a change outside the
    /// ignored folders. An overflow (no data) is not counted.
    fn relevant_change(data: &[u8]) -> bool {
        let u32_at = |i: usize| u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
        let mut offset = 0;
        while offset + 12 <= data.len() {
            let next = u32_at(offset);
            let len = u32_at(offset + 8);
            let (start, end) = (offset + 12, offset + 12 + len);
            if end > data.len() {
                return false;
            }
            let name: Vec<u16> = data[start..end]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u16::from_le_bytes(*b))
                .collect();
            if !is_ignored(&String::from_utf16_lossy(&name)) {
                return true;
            }
            if next == 0 {
                return false;
            }
            offset += next;
        }
        false
    }

    #[cfg(test)]
    mod tests {
        use super::relevant_change;

        fn entry(name: &str, last: bool) -> Vec<u8> {
            let utf16: Vec<u8> = name.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
            let mut size = 12 + utf16.len();
            size += (4 - size % 4) % 4;
            let mut v = Vec::new();
            v.extend_from_slice(&(if last { 0 } else { size as u32 }).to_le_bytes());
            v.extend_from_slice(&3u32.to_le_bytes());
            v.extend_from_slice(&(utf16.len() as u32).to_le_bytes());
            v.extend_from_slice(&utf16);
            v.resize(size, 0);
            v
        }

        #[test]
        fn notifications_are_filtered_in_memory() {
            let mut data = entry(".git\\index", false);
            data.extend(entry("target\\debug\\x.o", true));
            assert!(!relevant_change(&data));
            let mut data = entry(".git\\index", false);
            data.extend(entry("src\\main.rs", true));
            assert!(relevant_change(&data));
            assert!(!relevant_change(&[]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_and_tool_folders_are_ignored() {
        assert!(is_ignored(".git\\objects\\ab"));
        assert!(is_ignored("app/node_modules/x/index.js"));
        assert!(is_ignored("src-tauri\\Target\\release\\x.exe"));
        assert!(!is_ignored("src\\review.rs"));
        assert!(!is_ignored("docs/target-audience.md"));
    }

    #[test]
    fn minutes_round_down() {
        assert_eq!(minute_of(125_000), 120_000);
        assert_eq!(minute_of(-1), -60_000);
    }

    #[test]
    fn sync_keeps_drains_and_stops() {
        let mut w = FolderWatcher::new();
        let missing = std::env::temp_dir().join("chronox-no-such-folder").display().to_string();
        w.sync(&[(1, missing.clone())]);
        assert_eq!(w.watches.len(), 1);
        w.note((1, 60_000));
        w.note((1, 60_000));
        assert_eq!(w.drain(), vec![(1, 60_000)]);
        assert!(w.drain().is_empty());
        w.sync(&[]);
        assert!(w.watches.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn a_real_change_is_noted() {
        let dir = std::env::temp_dir().join(format!("chronox-watch-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        let mut w = FolderWatcher::new();
        w.sync(&[(7, dir.display().to_string())]);
        std::thread::sleep(std::time::Duration::from_millis(300));
        std::fs::write(dir.join(".git").join("HEAD"), "x").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(w.drain().is_empty(), "changes under .git are ignored");
        std::fs::write(dir.join("notes.md"), "x").unwrap();
        let mut seen = Vec::new();
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            seen = w.drain();
            if !seen.is_empty() {
                break;
            }
        }
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].0, 7);
        w.sync(&[]);
        std::thread::sleep(std::time::Duration::from_millis(1200));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
