//! OS-specific observation of the session, the foreground window and input.
//!
//! Only reads: executable name, window title, lock state and the time of the
//! last input. Never keys, clicks, mouse positions, content or screenshots.

#[cfg(windows)]
#[allow(dead_code)] // wired into the capture once measured (spec §4.3)
mod browser;
#[cfg(windows)]
mod devices;
#[cfg_attr(not(windows), allow(dead_code))]
mod input;
#[cfg(windows)]
mod power;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::observe;

/// Starts OS notifications (power, display). Call once, before sampling.
pub fn start() {
    #[cfg(windows)]
    power::start();
}

#[cfg(not(windows))]
pub fn observe(_idle_threshold_ms: u64) -> crate::segmenter::Observation {
    use crate::segmenter::{Observation, State, Unavailable};
    // macOS comes later: report the state as unknown, never guess.
    Observation {
        mono_us: 0,
        utc_ms: chrono::Utc::now().timestamp_millis(),
        idle_us: 0,
        state: State::Unavailable(Unavailable::SessionUnknown),
    }
}

/// Default idle threshold (spec §4): 5 minutes.
pub const DEFAULT_IDLE_THRESHOLD_MS: u64 = 5 * 60 * 1000;
