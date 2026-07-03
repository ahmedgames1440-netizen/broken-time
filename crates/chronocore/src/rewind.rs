//! True rewind via a ring buffer of world snapshots.
//!
//! Reversing the *arrow* of time (in [`crate::time_engine`]) changes how things
//! age and move going forward. But real rewind — the cinematic "un-happen the
//! last three seconds" — needs recorded history. We keep a fixed-size ring of
//! lightweight snapshots and can restore any of them.
//!
//! Because the whole core is deterministic, a restored snapshot re-simulates
//! identically to what the player originally experienced. That determinism is
//! the reason the core has no external RNG or floating global state.

use std::collections::VecDeque;

/// A ring buffer that remembers the last `capacity` snapshots of type `T`.
///
/// `T` is typically a cheap `Clone` snapshot of the world (see
/// [`crate::world::Snapshot`]). Old frames fall off the back automatically.
#[derive(Clone, Debug)]
pub struct RewindBuffer<T> {
    frames: VecDeque<T>,
    capacity: usize,
    /// Real seconds between recorded frames (we don't store every tick).
    sample_interval: f32,
    accumulator: f32,
}

impl<T: Clone> RewindBuffer<T> {
    /// `history_secs` of memory sampled every `sample_interval` seconds.
    pub fn new(history_secs: f32, sample_interval: f32) -> Self {
        let interval = sample_interval.max(1.0 / 240.0);
        let capacity = ((history_secs / interval).ceil() as usize).max(1);
        Self {
            frames: VecDeque::with_capacity(capacity),
            capacity,
            sample_interval: interval,
            accumulator: 0.0,
        }
    }

    /// Feed the current world state. Only actually stores a frame once
    /// `sample_interval` of real time has accrued, keeping memory bounded.
    pub fn record(&mut self, real_dt: f32, snapshot: impl FnOnce() -> T) {
        self.accumulator += real_dt;
        if self.accumulator < self.sample_interval {
            return;
        }
        self.accumulator = 0.0;
        if self.frames.len() == self.capacity {
            self.frames.pop_front();
        }
        self.frames.push_back(snapshot());
    }

    /// Pop the most recent frame — one "step" of rewind. Returns `None` when
    /// history is exhausted (you can't rewind before the beginning of time).
    pub fn rewind_one(&mut self) -> Option<T> {
        self.frames.pop_back()
    }

    /// Peek the oldest frame we still remember (the rewind horizon).
    pub fn oldest(&self) -> Option<&T> {
        self.frames.front()
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Seconds of history currently buffered.
    pub fn buffered_secs(&self) -> f32 {
        self.frames.len() as f32 * self.sample_interval
    }

    pub fn clear(&mut self) {
        self.frames.clear();
        self.accumulator = 0.0;
    }
}
