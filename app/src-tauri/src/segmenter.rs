//! Turns one-per-second observations into context segments.
//!
//! Pure logic, no OS or database access, so it can be tested exhaustively.
//! Rules (docs/spec/MEASUREMENT_RULES.md):
//! - durations come from the monotonic awake clock, UTC only dates segments;
//! - lock, sleep, missed samples and clock jumps stop the measurement: the
//!   open segment is closed at its last observation and nothing is estimated;
//! - a new segment starts when the application, the title or the active flag
//!   changes;
//! - the idle threshold decides, it does not measure: when input stops long
//!   enough, active time ends at the last input and the part of the threshold
//!   already counted becomes inactive (decision 002).

/// Largest gap between two samples still treated as continuous capture.
pub const MAX_SAMPLE_GAP_US: u64 = 3_000_000;
/// Divergence between the UTC and monotonic deltas of two samples above
/// which the time is doubtful (sleep or large clock change): not counted.
pub const MAX_CLOCK_DIVERGENCE_US: i64 = 2_000_000;
/// Smaller divergence (spec §11: 50 ms) opens a new clock epoch: the time is
/// counted, the segment is split and earlier dates are never rewritten.
pub const EPOCH_DIVERGENCE_US: i64 = 50_000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Context {
    /// Executable file name (no path), empty when no window is in front.
    pub exe: String,
    /// Sanitized window title, `None` when title capture is off or empty.
    pub title: Option<String>,
    /// Keyboard/mouse input within the idle threshold, or a call in progress.
    pub active: bool,
    /// Microphone or camera in use (video call): present without input.
    pub call: bool,
    /// Excluded application or private mode: time is kept, the application
    /// and title are not (`exe` empty, `title` None).
    pub private: bool,
    /// Host of the page shown by a browser, never the URL.
    pub domain: Option<String>,
    /// Project whose declared site matched the address at capture time.
    pub site_project: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    Locked,
    /// Screen off: modern standby or display timeout.
    DisplayOff,
    /// System suspend announced by Windows.
    Suspended,
    /// The session state could not be read: an error, never a guess.
    SessionUnknown,
    /// A reading was too slow to trust (spec §5): the doubtful portion is
    /// excluded.
    Uncertain,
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
    /// Time since the last keyboard/mouse input, microseconds.
    pub idle_us: u64,
    pub state: State,
    /// Browser address bar, in memory only: reduced to a domain and a
    /// matched site, then dropped before anything is stored.
    pub address: Option<String>,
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
                // Lock, screen off, suspend or unreadable session: stop at
                // the last observation.
                self.close_into(&mut changes);
                return changes;
            }
        };

        // Idle time already counted as active, moved to the new segment.
        let mut moved_us = 0;
        match (delta_us, self.current.as_mut()) {
            (Some((delta, true)), Some(seg)) => {
                // New clock epoch: the interval is dated from the previous
                // sample by the monotonic clock, then a new segment starts.
                seg.duration_us += delta;
                seg.end_utc_ms += (delta / 1000) as i64;
                self.close_into(&mut changes);
            }
            (Some((delta, false)), Some(seg)) => {
                // The elapsed interval belongs to the context seen at its start.
                seg.duration_us += delta;
                seg.end_utc_ms = obs.utc_ms;
                if seg.context != *ctx {
                    let input_stopped = seg.context.active && !seg.context.call && !ctx.active;
                    if input_stopped {
                        // Active time ends at the last input. Only the open
                        // segment is trimmed: earlier segments of the idle
                        // window (rare: no input means no window change)
                        // keep their time.
                        moved_us = obs.idle_us.min(seg.duration_us);
                        seg.duration_us -= moved_us;
                        seg.end_utc_ms = (obs.utc_ms - (moved_us / 1000) as i64).max(seg.start_utc_ms);
                    }
                    self.close_into(&mut changes);
                }
            }
            (None, Some(_)) => self.close_into(&mut changes),
            (_, None) => {}
        }

        if self.current.is_none() {
            let start = obs.utc_ms - (moved_us / 1000) as i64;
            let seg = Segment {
                start_utc_ms: start,
                end_utc_ms: obs.utc_ms,
                duration_us: moved_us,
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

    /// Monotonic delta since the previous sample and whether a new clock
    /// epoch starts, or `None` when the capture was interrupted (first sample,
    /// missed samples, sleep, large clock change).
    fn continuous_delta(&self, obs: &Observation) -> Option<(u64, bool)> {
        let (prev_mono, prev_utc) = self.last?;
        let mono_delta = obs.mono_us.checked_sub(prev_mono)?;
        if mono_delta == 0 || mono_delta > MAX_SAMPLE_GAP_US {
            return None;
        }
        let utc_delta_us = (obs.utc_ms - prev_utc).saturating_mul(1000);
        let divergence = (utc_delta_us - mono_delta as i64).abs();
        if divergence > MAX_CLOCK_DIVERGENCE_US {
            return None;
        }
        Some((mono_delta, divergence > EPOCH_DIVERGENCE_US))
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
            call: false,
            private: false,
            ..Default::default()
        })
    }

    fn obs(sec: u64, state: State) -> Observation {
        Observation {
            mono_us: 10 * S + sec * S,
            utc_ms: T0_MS + (sec * 1000) as i64,
            idle_us: 0,
            state,
            address: None,
        }
    }

    fn obs_idle(sec: u64, idle_sec: u64, state: State) -> Observation {
        Observation {
            idle_us: idle_sec * S,
            ..obs(sec, state)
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
    fn idle_threshold_is_moved_out_of_active_time() {
        // Input stops at 100 s; the 300 s threshold is reached at 400 s.
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 399, ctx("Code.exe", "a.rs", true));
        let changes = seg.observe(&obs_idle(400, 300, ctx("Code.exe", "a.rs", false)));
        let done = closed(&changes);
        assert_eq!(done[0].duration_us, 100 * S, "active ends at the last input");
        assert_eq!(done[0].end_utc_ms - done[0].start_utc_ms, 100_000);
        let idle = seg.current().unwrap();
        assert!(!idle.context.active);
        assert_eq!(idle.duration_us, 300 * S);
        assert_eq!(idle.start_utc_ms, done[0].end_utc_ms, "no gap, no overlap");
        run(&mut seg, 401, 410, ctx("Code.exe", "a.rs", false));
        assert_eq!(seg.current().unwrap().duration_us, 310 * S);
    }

    #[test]
    fn idle_trim_never_exceeds_the_open_segment() {
        // The window changed by itself during the idle window.
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 380, ctx("Code.exe", "a.rs", true));
        run(&mut seg, 381, 399, ctx("Code.exe", "b.rs", true));
        let changes = seg.observe(&obs_idle(400, 300, ctx("Code.exe", "b.rs", false)));
        let done = closed(&changes);
        assert_eq!(done[0].duration_us, 0);
        assert_eq!(seg.current().unwrap().duration_us, 19 * S);
    }

    #[test]
    fn call_time_is_not_trimmed() {
        let mut seg = Segmenter::new();
        let call = State::Present(Context {
            exe: "Teams.exe".into(),
            title: None,
            active: true,
            call: true,
            private: false,
            ..Default::default()
        });
        run(&mut seg, 0, 1800, call);
        let changes = seg.observe(&obs_idle(1801, 1700, ctx("Teams.exe", "", false)));
        assert_eq!(closed(&changes)[0].duration_us, 1801 * S);
        assert_eq!(seg.current().unwrap().duration_us, 0);
    }

    #[test]
    fn display_off_and_suspend_stop_immediately() {
        for reason in [Unavailable::DisplayOff, Unavailable::Suspended] {
            let mut seg = Segmenter::new();
            run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", false));
            let changes = run(&mut seg, 11, 20, State::Unavailable(reason));
            assert_eq!(closed(&changes)[0].duration_us, 10 * S);
            assert!(seg.current().is_none());
        }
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

    // v0 "correction": a clock correction keeps the measured time, splits the
    // segment and never dates a segment backwards.
    #[test]
    fn small_clock_correction_opens_a_new_epoch() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        let mut back = obs(11, ctx("Code.exe", "a.rs", true));
        back.utc_ms -= 1_500; // NTP sets the clock 1.5 s back
        let changes = seg.observe(&back);
        let done = closed(&changes);
        assert_eq!(done[0].duration_us, 11 * S, "time kept");
        assert_eq!(done[0].end_utc_ms, T0_MS + 11_000, "dated by the monotonic clock");
        let cur = seg.current().unwrap();
        assert_eq!(cur.start_utc_ms, back.utc_ms);
        assert_eq!(cur.duration_us, 0);
        let mut next = obs(12, ctx("Code.exe", "a.rs", true));
        next.utc_ms -= 1_500;
        seg.observe(&next);
        assert_eq!(seg.current().unwrap().duration_us, S);
    }

    #[test]
    fn timer_jitter_does_not_split() {
        let mut seg = Segmenter::new();
        for s in 0..=100u64 {
            let mut o = obs(s, ctx("Code.exe", "a.rs", true));
            o.utc_ms += if s % 2 == 0 { 16 } else { -16 };
            seg.observe(&o);
        }
        assert_eq!(seg.current().unwrap().duration_us, 100 * S);
    }

    // v0 deterministic long sequence: whatever happens, measured time never
    // exceeds elapsed awake time and no segment runs backwards in time.
    #[test]
    fn long_random_sequence_keeps_invariants() {
        let mut seg = Segmenter::new();
        let mut rng: u32 = 314_159;
        let (mut mono, mut utc) = (10 * S, T0_MS);
        let mut segments: Vec<Segment> = Vec::new();
        let first_mono = mono;
        for i in 0..20_000 {
            rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let step = match rng % 50 {
                0 => 10 * S,          // missed samples
                1 => S / 2,           // early sample
                _ => S,
            };
            mono += step;
            utc += (step / 1000) as i64;
            match (rng >> 8) % 97 {
                0 => utc += 3_600_000,  // large clock jump
                1 => utc -= 700,        // small correction backwards
                2 => utc += 80,         // small correction forwards
                _ => {}
            }
            let state = match (rng >> 16) % 40 {
                0 => State::Unavailable(Unavailable::Locked),
                1 => State::Unavailable(Unavailable::Uncertain),
                2..=9 => ctx("Code.exe", "b.rs", true),
                10..=14 => ctx("chrome.exe", "x", false),
                _ => ctx("Code.exe", "a.rs", true),
            };
            let idle = if i % 7 == 0 { 400 * S } else { 0 };
            let o = Observation { mono_us: mono, utc_ms: utc, idle_us: idle, state, address: None };
            for c in seg.observe(&o) {
                if let Change::Closed(s) = c {
                    segments.push(s);
                }
            }
        }
        segments.extend(seg.stop());
        let total: u64 = segments.iter().map(|s| s.duration_us).sum();
        assert!(total <= mono - first_mono);
        for s in &segments {
            assert!(s.end_utc_ms >= s.start_utc_ms, "{s:?}");
            assert!(s.duration_us as i64 <= (s.end_utc_ms - s.start_utc_ms) * 1000 + 2_000_000);
        }
    }

    #[test]
    fn uncertain_reading_is_excluded() {
        let mut seg = Segmenter::new();
        run(&mut seg, 0, 10, ctx("Code.exe", "a.rs", true));
        seg.observe(&obs(11, State::Unavailable(Unavailable::Uncertain)));
        run(&mut seg, 12, 15, ctx("Code.exe", "a.rs", true));
        assert_eq!(seg.current().unwrap().duration_us, 3 * S);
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
