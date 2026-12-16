//! Time of the last keyboard/mouse input, read defensively (spec §11).
//!
//! Windows gives the last input as a 32-bit tick count (`LASTINPUTINFO`),
//! which wraps every 49.7 days and can regress (`SendInput`). The value is
//! extended to 64 bits against the 64-bit uptime; an unchanged value means no
//! new input, even after a wrap; a regressive or future value is rejected and
//! quarantined until a different, valid value arrives. Rejected values never
//! reset the inactivity deadline.

const WRAP: u64 = 1 << 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// A new input was accepted.
    Fresh,
    /// No new input since the previous reading.
    Unchanged,
    /// Regressive or future value: ignored, flagged as doubtful.
    Rejected,
}

#[derive(Debug, Default)]
pub struct InputClock {
    last_raw: Option<u32>,
    /// Accepted last input, milliseconds of uptime.
    accepted_ms: Option<u64>,
    quarantined: bool,
}

impl InputClock {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the last different value was rejected.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn quarantined(&self) -> bool {
        self.quarantined
    }

    /// `uptime_ms`: 64-bit tick count; `raw`: 32-bit last input tick.
    /// Returns the idle time in milliseconds (`u64::MAX` until a valid value
    /// was seen: never invent activity) and what the reading was.
    pub fn read(&mut self, uptime_ms: u64, raw: u32) -> (u64, Reading) {
        let reading = if self.last_raw == Some(raw) {
            Reading::Unchanged
        } else {
            self.last_raw = Some(raw);
            match extend(uptime_ms, raw) {
                Some(t) if self.accepted_ms.is_none_or(|a| t >= a) => {
                    self.accepted_ms = Some(t);
                    self.quarantined = false;
                    Reading::Fresh
                }
                _ => {
                    self.quarantined = true;
                    Reading::Rejected
                }
            }
        };
        let idle = self
            .accepted_ms
            .map_or(u64::MAX, |a| uptime_ms.saturating_sub(a));
        (idle, reading)
    }
}

/// The most recent 64-bit instant not after `uptime_ms` whose low 32 bits
/// are `raw`; `None` when there is none (value from before boot).
fn extend(uptime_ms: u64, raw: u32) -> Option<u64> {
    let candidate = (uptime_ms & !(WRAP - 1)) | raw as u64;
    if candidate <= uptime_ms {
        Some(candidate)
    } else {
        candidate.checked_sub(WRAP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_grows_until_new_input() {
        let mut c = InputClock::new();
        assert_eq!(c.read(10_000, 10_000), (0, Reading::Fresh));
        assert_eq!(c.read(15_000, 10_000), (5_000, Reading::Unchanged));
        assert_eq!(c.read(16_000, 15_500), (500, Reading::Fresh));
    }

    #[test]
    fn nothing_accepted_means_idle_not_active() {
        let mut c = InputClock::new();
        // A first value in the future is rejected: no activity is invented.
        assert_eq!(c.read(10_000, 11_000), (u64::MAX, Reading::Rejected));
    }

    // v0: "A newly received but regressive DWORD cannot reset the inactivity deadline."
    #[test]
    fn regression_is_quarantined() {
        let mut c = InputClock::new();
        c.read(10_000, 10_000);
        assert_eq!(c.read(20_000, 9_000), (10_000, Reading::Rejected));
        assert!(c.quarantined());
        // Repeating the bad value keeps the deadline from the accepted input.
        assert_eq!(c.read(400_000, 9_000), (390_000, Reading::Unchanged));
        assert!(c.quarantined());
        // A different, valid value ends the quarantine.
        assert_eq!(c.read(401_000, 400_500), (500, Reading::Fresh));
        assert!(!c.quarantined());
    }

    // v0: a future value is rejected until a valid one arrives.
    #[test]
    fn future_value_is_rejected_until_valid() {
        let mut c = InputClock::new();
        c.read(0, 0);
        assert_eq!(c.read(10_000, 11_000).1, Reading::Rejected);
        assert_eq!(c.read(310_000, 11_000), (310_000, Reading::Unchanged));
        assert_eq!(c.read(311_000, 311_000), (0, Reading::Fresh));
    }

    // v0: wrapped DWORD, unchanged across the 2^32 ms boundary.
    #[test]
    fn unchanged_value_survives_the_wrap() {
        let mut c = InputClock::new();
        let w = WRAP;
        assert_eq!(c.read(w - 1_000, (w - 1_000) as u32), (0, Reading::Fresh));
        assert_eq!(c.read(w + 1_000, (w - 1_000) as u32), (2_000, Reading::Unchanged));
        assert_eq!(c.read(w + 300_000, (w - 1_000) as u32), (301_000, Reading::Unchanged));
        // First input after the wrap: low bits restart near zero.
        assert_eq!(c.read(w + 300_500, 300_400), (100, Reading::Fresh));
    }

    #[test]
    fn value_before_boot_is_rejected() {
        let mut c = InputClock::new();
        assert_eq!(c.read(1_000, 5_000).1, Reading::Rejected);
    }
}
