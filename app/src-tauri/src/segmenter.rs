//! Turns one-per-second observations into context segments.
//!
//! Pure logic, no OS or database access, so it can be tested exhaustively.
//! Rules (docs/spec/MEASUREMENT_RULES.md):
//! - durations come from the monotonic awake clock, UTC only dates segments;
//! - lock, sleep, missed samples and clock jumps stop the measurement: the
//!   open segment is closed at its last observation and nothing is estimated;
//! - a new segment starts when the application, the title or the active flag
//!   changes.

/// Largest gap between two samples still treated as continuous capture.
pub const MAX_SAMPLE_GAP_US: u64 = 3_000_000;
/// Allowed divergence between the UTC and monotonic deltas of two samples.
/// Above it, the machine slept or the system time changed.
pub const MAX_CLOCK_DIVERGENCE_US: i64 = 2_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    /// Executable file name (no path), empty when no window is in front.
    pub exe: String,
    /// Sanitized window title, `None` when title capture is off or empty.
    pub title: Option<String>,
    /// Keyboard/mouse input within the idle threshold.
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    Locked,
    /// The session state could not be read: an error, never a guess.
    SessionUnknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Present(Context),
    Unavailable(Unavailable),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    /// Monotonic awake clock (does not count sleep), microseconds.
    pub mono_us: u64,
    /// Wall clock, UTC milliseconds since the Unix epoch.
    pub utc_ms: i64,
    pub state: State,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    /// Measured duration from the monotonic clock.
    pub duration_us: u64,
    pub context: Context,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Closed(Segment),
    Opened(Segment),
}

#[derive(Debug, Default)]
pub struct Segmenter {
    current: Option<Segment>,
    last: Option<(u64, i64)>,
}

impl Segmenter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current(&self) -> Option<&Segment> {
        self.current.as_ref()
    }

    /// Feeds one observation and returns the segments closed then opened.
    pub fn observe(&mut self, obs: &Observation) -> Vec<Change> {
        let mut changes = Vec::new();
        let delta_us = self.continuous_delta(obs);
        self.last = Some((obs.mono_us, obs.utc_ms));

        let ctx = match &obs.state {
            State::Present(ctx) => ctx,
            State::Unavailable(_) => {
                // Lock or unreadable session: stop at the last observation.
                self.close_into(&mut changes);
                return changes;
            }
        };

        match (delta_us, self.current.as_mut()) {
            (Some(delta), Some(seg)) => {
                // The elapsed interval belongs to the context seen at its start.
                seg.duration_us += delta;
                seg.end_utc_ms = obs.utc_ms;
                if seg.context != *ctx {
                    self.close_into(&mut changes);
                }
            }
            (None, Some(_)) => self.close_into(&mut changes),
            (_, None) => {}
        }

        if self.current.is_none() {
            let seg = Segment {
                start_utc_ms: obs.utc_ms,
                end_utc_ms: obs.utc_ms,
                duration_us: 0,
                context: ctx.clone(),
            };
            changes.push(Change::Opened(seg.clone()));
            self.current = Some(seg);
        }
        changes
    }

    /// Closes the open segment, e.g. when the application quits.
    pub fn stop(&mut self) -> Option<Segment> {
        self.last = None;
        self.current.take()
    }

    /// Monotonic delta since the previous sample, or `None` when the capture
    /// was interrupted (first sample, missed samples, sleep, clock change).
    fn continuous_delta(&self, obs: &Observation) -> Option<u64> {
        let (prev_mono, prev_utc) = self.last?;
        let mono_delta = obs.mono_us.checked_sub(prev_mono)?;
        if mono_delta == 0 || mono_delta > MAX_SAMPLE_GAP_US {
            return None;
        }
        let utc_delta_us = (obs.utc_ms - prev_utc).saturating_mul(1000);
        if (utc_delta_us - mono_delta as i64).abs() > MAX_CLOCK_DIVERGENCE_US {
            return None;
        }
        Some(mono_delta)
    }

    fn close_into(&mut self, changes: &mut Vec<Change>) {
        if let Some(seg) = self.current.take() {
            changes.push(Change::Closed(seg));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000_000;
    const T0_MS: i64 = 1_765_800_000_000;

    fn ctx(exe: &str, title: &str, active: bool) -> State {
        State::Present(Context {
            exe: exe.into(),
            title: Some(title.into()),
            active,
        })
    }

    fn obs(sec: u64, state: State) -> Observation {
        Observation {
            mono_us: 10 * S + sec * S,
            utc_ms: T0_MS + (sec * 1000) as i64,
            state,
        }
    }

    fn run(seg: &mut Segmenter, from: u64, to: u64, state: State) -> Vec<Change> {
        (from..=to).flat_map(|s| seg.observe(&obs(s, state.clone()))).collect()
    }

    fn closed(changes: &[Change]) -> Vec<Segment> {
        changes
            .iter()
            .filter_map(|c| match c {
                Change::Closed(s) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn same_context_extends_one_segment() {
        let mut seg = Segmenter::new();
        let changes = run(&mut seg, 0, 60, ctx("Code.exe", "main.rs", true));
        assert_eq!(changes.len(), 1);
        let cur = seg.current().unwrap();
        assert_eq!(cur.duration_us, 60 * S);
        assert_eq!(cur.end_utc_ms - cur.start_utc_ms, 60_000);
    }

    #[test]
    fn title_change_splits_without_losing_time() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        let changes = run(&mut seg, 11, 20, ctx("Code.exe", "b.rs", true));
        let done = closed(&changes);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].duration_us, 11 * S);
        assert_eq!(seg.current().unwrap().duration_us, 9 * S);
        // No double counting: 20 s observed in total.
        assert_eq!(done[0].duration_us + seg.current().unwrap().duration_us, 20 * S);
    }

    #[test]
    fn idle_switch_starts_inactive_segment() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 5, ctx("Code.exe", "a.rs", true));
        let changes = run(&mut seg, 6, 8, ctx("Code.exe", "a.rs", false));
        assert_eq!(closed(&changes).len(), 1);
        assert!(!seg.current().unwrap().context.active);
    }

    #[test]
    fn lock_closes_without_counting_the_locked_second() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        let changes = run(&mut seg, 11, 300, State::Unavailable(Unavailable::Locked));
        let done = closed(&changes);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].duration_us, 10 * S);
        assert!(seg.current().is_none());

        let changes = run(&mut seg, 301, 305, ctx("Code.exe", "a.rs", true));
        assert!(matches!(changes[0], Change::Opened(_)));
        assert_eq!(seg.current().unwrap().duration_us, 4 * S);
    }

    #[test]
    fn missed_samples_break_the_segment() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        // Ten seconds without any sample (process frozen): not counted.
        let changes = seg.observe(&obs(20, ctx("Code.exe", "a.rs", true)));
        assert_eq!(closed(&changes)[0].duration_us, 10 * S);
        assert_eq!(seg.current().unwrap().duration_us, 0);
    }

    #[test]
    fn sleep_detected_from_wall_clock_jump() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        // Awake clock advanced 1 s, wall clock 2 hours: the machine slept.
        let mut after = obs(11, ctx("Code.exe", "a.rs", true));
        after.utc_ms += 2 * 3600 * 1000;
        let changes = seg.observe(&after);
        assert_eq!(closed(&changes)[0].duration_us, 10 * S);
        assert_eq!(seg.current().unwrap().duration_us, 0);
    }

    #[test]
    fn monotonic_regression_is_not_counted() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        let changes = seg.observe(&obs(5, ctx("Code.exe", "a.rs", true)));
        assert_eq!(closed(&changes)[0].duration_us, 10 * S);
    }

    #[test]
    fn unknown_session_state_stops_measurement() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 3, ctx("Code.exe", "a.rs", true));
        run(&mut seg, 4, 9, State::Unavailable(Unavailable::SessionUnknown));
        assert!(seg.current().is_none());
    }

    #[test]
    fn stop_returns_open_segment() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 3, ctx("Code.exe", "a.rs", true));
        assert_eq!(seg.stop().unwrap().duration_us, 3 * S);
        assert!(seg.current().is_none());
    }
}
