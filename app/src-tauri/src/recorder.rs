//! Connects the segmenter to the database with periodic checkpoints.

use crate::segmenter::{Change, Observation, Segmenter};
use crate::storage::Storage;

/// Longest time an open segment goes without being written (spec §7: 60 s).
pub const CHECKPOINT_INTERVAL_US: u64 = 30_000_000;

pub struct Recorder {
    storage: Storage,
    segmenter: Segmenter,
    /// Database id of the open segment, once inserted.
    current_id: Option<i64>,
    last_checkpoint_mono: u64,
    last_error: Option<String>,
}

impl Recorder {
    pub fn new(storage: Storage) -> Self {
        Self {
            storage,
            segmenter: Segmenter::new(),
            current_id: None,
            last_checkpoint_mono: 0,
            last_error: None,
        }
    }

    pub fn storage(&self) -> &Storage {
        &self.storage
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn observe(&mut self, obs: &Observation) {
        let mut result = Ok(());
        for change in self.segmenter.observe(obs) {
            let r = match change {
                Change::Closed(seg) => match self.current_id.take() {
                    Some(id) => self.storage.update_end(id, &seg),
                    // Never stored (earlier write failures): store it whole.
                    None => self.storage.insert(&seg).map(|_| ()),
                },
                Change::Opened(seg) => {
                    self.last_checkpoint_mono = obs.mono_us;
                    self.storage.insert(&seg).map(|id| self.current_id = Some(id))
                }
            };
            result = result.and(r);
        }

        if let Some(seg) = self.segmenter.current() {
            let due = obs.mono_us.saturating_sub(self.last_checkpoint_mono) >= CHECKPOINT_INTERVAL_US;
            let r = match self.current_id {
                // Retry a failed insert on every tick until it succeeds.
                None => self.storage.insert(seg).map(|id| self.current_id = Some(id)),
                Some(id) if due => self.storage.update_end(id, seg),
                Some(_) => Ok(()),
            };
            if due && r.is_ok() {
                self.last_checkpoint_mono = obs.mono_us;
            }
            result = result.and(r);
        }
        self.last_error = result.err().map(|e| e.to_string());
    }

    /// Writes and closes the open segment (application exit).
    pub fn stop(&mut self) {
        if let Some(seg) = self.segmenter.stop() {
            let r = match self.current_id.take() {
                Some(id) => self.storage.update_end(id, &seg),
                None => self.storage.insert(&seg).map(|_| ()),
            };
            self.last_error = r.err().map(|e| e.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segmenter::{Context, State, Unavailable};

    const S: u64 = 1_000_000;

    fn obs(sec: u64, state: State) -> Observation {
        Observation {
            mono_us: sec * S,
            utc_ms: 1_000_000 + (sec * 1000) as i64,
            idle_us: 0,
            state,
            address: None,
        }
    }

    fn code(title: &str) -> State {
        State::Present(Context {
            exe: "Code.exe".into(),
            title: Some(title.into()),
            active: true,
            call: false,
            private: false,
            ..Default::default()
        })
    }

    fn stored(rec: &Recorder) -> Vec<crate::storage::StoredSegment> {
        rec.storage().segments_between(0, i64::MAX).unwrap()
    }

    #[test]
    fn open_segment_is_checkpointed_at_most_every_interval() {
        let mut rec = Recorder::new(Storage::open_in_memory().unwrap());
        for s in 1..=29 {
            rec.observe(&obs(s, code("a")));
        }
        assert_eq!(stored(&rec)[0].duration_us, 0, "no write before the interval");
        for s in 30..=45 {
            rec.observe(&obs(s, code("a")));
        }
        let rows = stored(&rec);
        assert_eq!(rows.len(), 1, "checkpoint updates, never adds rows");
        assert_eq!(rows[0].duration_us, 30 * S);
    }

    #[test]
    fn crash_loses_at_most_one_interval() {
        let mut rec = Recorder::new(Storage::open_in_memory().unwrap());
        for s in 1..=100 {
            rec.observe(&obs(s, code("a")));
        }
        // Dropped without stop(): the stored end is the last checkpoint.
        let rows = stored(&rec);
        assert!(100 * S - rows[0].duration_us < CHECKPOINT_INTERVAL_US);
    }

    #[test]
    fn lock_and_change_write_closed_segments_fully() {
        let mut rec = Recorder::new(Storage::open_in_memory().unwrap());
        for s in 1..=10 {
            rec.observe(&obs(s, code("a")));
        }
        for s in 11..=20 {
            rec.observe(&obs(s, code("b")));
        }
        rec.observe(&obs(21, State::Unavailable(Unavailable::Locked)));
        let rows = stored(&rec);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].duration_us, 10 * S);
        assert_eq!(rows[1].duration_us, 9 * S);
        assert!(rec.last_error().is_none());
    }

    #[test]
    fn stop_writes_the_open_segment() {
        let mut rec = Recorder::new(Storage::open_in_memory().unwrap());
        for s in 1..=12 {
            rec.observe(&obs(s, code("a")));
        }
        rec.stop();
        assert_eq!(stored(&rec)[0].duration_us, 11 * S);
    }
}
