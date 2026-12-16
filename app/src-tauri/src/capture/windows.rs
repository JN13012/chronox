//! Windows capture through Win32 APIs.

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::RemoteDesktop::{
    WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, WTSFreeMemory, WTSINFOEXW,
    WTSQuerySessionInformationW, WTSSessionInfoEx,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
};
use windows::core::PWSTR;

use super::browser::{AddressBarReader, is_browser};
use super::input::InputClock;
use crate::privacy::sanitize_title;
use crate::segmenter::{Context, Observation, State, Unavailable};

/// `WTSINFOEX_LEVEL1_W::SessionFlags` value for a locked session (Windows 8+).
const WTS_SESSIONSTATE_LOCK: i32 = 0;
const WTS_SESSIONSTATE_UNLOCK: i32 = 1;

/// (window, title, address) of the last address-bar read.
type AddressRead = (isize, Option<String>, Option<String>);

/// Spec §11: a reading slower than this is rejected as doubtful.
const SLOW_READ_US: u64 = 100_000;

/// Seconds between two reads of the microphone/camera state.
const CALL_CHECK_EVERY: u32 = 2;

thread_local! {
    static CALL_CACHE: std::cell::Cell<(u32, bool)> = const { std::cell::Cell::new((0, false)) };
    static INPUT: std::cell::RefCell<InputClock> = std::cell::RefCell::new(InputClock::new());
    /// Address bar reader, created on first use (`None` inside: unavailable).
    static READER: std::cell::OnceCell<Option<AddressBarReader>> = const { std::cell::OnceCell::new() };
    /// Last address read, for the same window and title.
    static LAST_ADDRESS: std::cell::RefCell<Option<AddressRead>> = const { std::cell::RefCell::new(None) };
}

pub fn observe(idle_threshold_ms: u64) -> Observation {
    let mono_us = unbiased_time_us();
    let utc_ms = chrono::Utc::now().timestamp_millis();
    let idle = idle_ms();
    let mut browser_window = None;
    let state = if super::power::suspended() {
        State::Unavailable(Unavailable::Suspended)
    } else if super::power::display_off() {
        State::Unavailable(Unavailable::DisplayOff)
    } else {
        match session_locked() {
            Some(true) => State::Unavailable(Unavailable::Locked),
            None => State::Unavailable(Unavailable::SessionUnknown),
            Some(false) => {
                let (hwnd, exe, title) = foreground();
                if is_browser(&exe) {
                    browser_window = hwnd.map(|h| (h, title.clone()));
                }
                let call = call_in_progress();
                State::Present(Context {
                    exe,
                    title,
                    active: call || idle < idle_threshold_ms,
                    call,
                    private: false,
                    ..Default::default()
                })
            }
        }
    };
    // A stalled reading (system under heavy load) is doubtful: excluded.
    let state = if unbiased_time_us().saturating_sub(mono_us) > SLOW_READ_US {
        State::Unavailable(Unavailable::Uncertain)
    } else {
        state
    };
    // Read after the slow-read check: the first read of a browser can take
    // ~100 ms. Only when the window or its title changed.
    let address = match (&state, browser_window) {
        (State::Present(_), Some((hwnd, title))) => browser_address(hwnd, title),
        _ => None,
    };
    Observation {
        mono_us,
        utc_ms,
        idle_us: idle.saturating_mul(1000),
        state,
        address,
    }
}

fn call_in_progress() -> bool {
    CALL_CACHE.with(|cache| {
        let (age, value) = cache.get();
        if age > 0 && age < CALL_CHECK_EVERY {
            cache.set((age + 1, value));
            return value;
        }
        let value = super::devices::call_in_progress();
        cache.set((1, value));
        value
    })
}

/// Awake time (sleep excluded) in microseconds.
fn unbiased_time_us() -> u64 {
    let mut t100ns = 0u64;
    // SAFETY: plain out-parameter call.
    let _ = unsafe { QueryUnbiasedInterruptTime(&mut t100ns) };
    t100ns / 10
}

/// `Some(true)` locked, `Some(false)` unlocked, `None` unreadable.
fn session_locked() -> Option<bool> {
    let mut buffer = PWSTR::null();
    let mut bytes = 0u32;
    // SAFETY: the API allocates `buffer`, freed below with WTSFreeMemory.
    unsafe {
        WTSQuerySessionInformationW(
            Some(WTS_CURRENT_SERVER_HANDLE),
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut buffer,
            &mut bytes,
        )
        .ok()?;
        if buffer.is_null() {
            return None;
        }
        let result = if (bytes as usize) >= std::mem::size_of::<WTSINFOEXW>() {
            let info = &*(buffer.0 as *const WTSINFOEXW);
            if info.Level == 1 {
                match info.Data.WTSInfoExLevel1.SessionFlags {
                    WTS_SESSIONSTATE_LOCK => Some(true),
                    WTS_SESSIONSTATE_UNLOCK => Some(false),
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };
        WTSFreeMemory(buffer.0 as _);
        result
    }
}

/// Milliseconds since the last keyboard or mouse input in this session,
/// through the quarantine of `InputClock`.
fn idle_ms() -> u64 {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: plain out-parameter calls.
    let (ok, uptime_ms) = unsafe { (GetLastInputInfo(&mut info).as_bool(), GetTickCount64()) };
    if !ok {
        // Unreadable: count as idle rather than invent activity.
        return u64::MAX;
    }
    INPUT.with(|c| c.borrow_mut().read(uptime_ms, info.dwTime).0)
}

/// Foreground window, its executable file name and sanitized title.
fn foreground() -> (Option<HWND>, String, Option<String>) {
    // SAFETY: Win32 calls on a window handle that may vanish at any time;
    // every failure yields an empty value.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return (None, String::new(), None);
        }
        (Some(hwnd), exe_name(hwnd), window_title(hwnd))
    }
}

/// Address bar of a browser window, read again only when the window or its
/// title changed. Kept in memory only.
fn browser_address(hwnd: HWND, title: Option<String>) -> Option<String> {
    let key = hwnd.0 as isize;
    if let Some((h, t, address)) = LAST_ADDRESS.with(|c| c.borrow().clone())
        && h == key
        && t == title
    {
        return address;
    }
    let address = READER.with(|r| {
        r.get_or_init(|| {
            // SAFETY: initializes COM for this (capture) thread once.
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            AddressBarReader::new().ok()
        })
        .as_ref()
        .and_then(|reader| reader.address(hwnd))
    });
    LAST_ADDRESS.with(|c| *c.borrow_mut() = Some((key, title, address.clone())));
    address
}

unsafe fn window_title(hwnd: HWND) -> Option<String> {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return None;
    }
    let mut buf = vec![0u16; len as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if copied <= 0 {
        return None;
    }
    sanitize_title(&String::from_utf16_lossy(&buf[..copied as usize]))
}

pub(super) unsafe fn exe_name(hwnd: HWND) -> String {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 {
        return String::new();
    }
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return String::new();
    };
    let mut buf = [0u16; 1024];
    let mut size = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut size)
    };
    let _ = unsafe { CloseHandle(process) };
    if ok.is_err() {
        return String::new();
    }
    let path = String::from_utf16_lossy(&buf[..size as usize]);
    // Keep the file name only: the full path is not needed.
    path.rsplit(['\\', '/']).next().unwrap_or_default().to_string()
}
