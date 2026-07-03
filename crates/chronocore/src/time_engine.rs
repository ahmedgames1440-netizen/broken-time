//! The global time engine — the heartbeat of *Broken Time*.
//!
//! Everything in the world reads the *effective* passage of time from here. The
//! engine never touches entities directly; it only answers one question:
//! **"given `dt` real seconds, how much game-time passed, and in which
//! direction?"** Zones and fractures then bend that answer locally
//! (see [`crate::field`]).
//!
//! Time is measured in plain `f32` seconds throughout the core — no
//! `std::time::Duration` — so the whole simulation speaks one unit and stays
//! trivially deterministic and snapshot-friendly.

/// Which way the arrow of time points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeDirection {
    Forward,
    Backward,
}

impl TimeDirection {
    /// `+1.0` forward, `-1.0` backward — handy as a multiplier.
    pub fn sign(self) -> f32 {
        match self {
            TimeDirection::Forward => 1.0,
            TimeDirection::Backward => -1.0,
        }
    }

    pub fn flipped(self) -> Self {
        match self {
            TimeDirection::Forward => TimeDirection::Backward,
            TimeDirection::Backward => TimeDirection::Forward,
        }
    }
}

/// Global state of time. This is a plain data resource — cloneable and
/// serialisable-friendly — so it can be snapshotted for rewind.
#[derive(Clone, Debug)]
pub struct TimeEngine {
    /// Multiplier on the passage of time. `1.0` = real time, `0.5` = slow-mo.
    pub speed: f32,
    pub direction: TimeDirection,
    pub frozen: bool,

    /// Short deterministic loop ("groundhog" bubble) support.
    pub loop_enabled: bool,
    /// Loop length, in seconds.
    pub loop_duration: f32,
    /// Elapsed seconds within the current loop.
    pub loop_timer: f32,

    /// Fires exactly on the frame a loop wraps, so systems can react.
    loop_just_wrapped: bool,
}

impl Default for TimeEngine {
    fn default() -> Self {
        Self {
            speed: 1.0,
            direction: TimeDirection::Forward,
            frozen: false,
            loop_enabled: false,
            loop_duration: 5.0,
            loop_timer: 0.0,
            loop_just_wrapped: false,
        }
    }
}

impl TimeEngine {
    pub fn set_speed(&mut self, value: f32) {
        // Clamp to a sane band: fully stopped up to 8x. Negative speeds are
        // expressed through `direction`, never here.
        self.speed = value.clamp(0.0, 8.0);
    }

    pub fn reverse(&mut self) {
        self.direction = self.direction.flipped();
    }

    pub fn set_direction(&mut self, dir: TimeDirection) {
        self.direction = dir;
    }

    pub fn freeze(&mut self) {
        self.frozen = true;
    }

    pub fn unfreeze(&mut self) {
        self.frozen = false;
    }

    pub fn toggle_freeze(&mut self) {
        self.frozen = !self.frozen;
    }

    pub fn enable_loop(&mut self, duration_secs: f32) {
        self.loop_enabled = true;
        self.loop_duration = duration_secs.max(0.1);
        self.loop_timer = 0.0;
    }

    pub fn disable_loop(&mut self) {
        self.loop_enabled = false;
        self.loop_timer = 0.0;
    }

    /// Did a loop wrap on the most recent [`update`](Self::update)?
    pub fn loop_wrapped(&self) -> bool {
        self.loop_just_wrapped
    }

    /// The signed, speed-scaled seconds that gameplay should advance by.
    ///
    /// Returns `0.0` while frozen. Backward time yields a negative value, which
    /// is exactly what movement/aging integrators want.
    pub fn effective_delta(&self, real_dt: f32) -> f32 {
        if self.frozen {
            return 0.0;
        }
        real_dt * self.speed * self.direction.sign()
    }

    /// Advance internal timers (loops). Call once per frame *before* reading
    /// [`effective_delta`](Self::effective_delta).
    pub fn update(&mut self, real_dt: f32) {
        self.loop_just_wrapped = false;
        if self.frozen || !self.loop_enabled {
            return;
        }
        self.loop_timer += real_dt;
        if self.loop_timer >= self.loop_duration {
            self.loop_timer -= self.loop_duration;
            self.loop_just_wrapped = true;
        }
    }

    /// `0.0..=1.0` progress through the current loop — nice for HUD rings.
    pub fn loop_progress(&self) -> f32 {
        if !self.loop_enabled || self.loop_duration <= 0.0 {
            return 0.0;
        }
        (self.loop_timer / self.loop_duration).clamp(0.0, 1.0)
    }
}
