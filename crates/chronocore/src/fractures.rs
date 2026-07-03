//! Time fractures — localized "cracks" where the flow of time misbehaves.
//!
//! A fracture is a circle in the world with a type, an intensity and a *finite
//! lifetime*. Unlike zones (which are stable terrain), fractures are volatile:
//! the AI Director spawns them to harass the player, and they decay on their
//! own. Their combined influence at any point is resolved in [`crate::field`].

use crate::math::{Rng, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FractureType {
    /// Time runs backward inside the radius.
    Reverse,
    /// Time is frozen inside the radius.
    Freeze,
    /// A short groundhog loop.
    Loop,
    /// Speed jitters randomly (deterministically, via the sim RNG).
    Chaos,
    /// **New idea:** heavy slow-mo bubble — great for dodging.
    Slow,
    /// **New idea:** a runaway accelerator — enemies age fast and can die of
    /// old age if left inside.
    Haste,
}

impl FractureType {
    pub fn name_ar(self) -> &'static str {
        match self {
            FractureType::Reverse => "عكس",
            FractureType::Freeze => "تجميد",
            FractureType::Loop => "حلقة",
            FractureType::Chaos => "فوضى",
            FractureType::Slow => "إبطاء",
            FractureType::Haste => "تسارع",
        }
    }
}

/// A single fracture instance living in the world.
#[derive(Clone, Debug)]
pub struct TimeFracture {
    pub kind: FractureType,
    pub position: Vec2,
    pub radius: f32,
    /// `0.0..=1.0` — how strongly it bends time at its center.
    pub intensity: f32,
    /// Seconds of life remaining. `None` = permanent (rare, story-driven).
    pub ttl: Option<f32>,
    /// Age in seconds, used for pulsing visuals and Chaos jitter.
    pub age: f32,
}

impl TimeFracture {
    pub fn new(kind: FractureType, position: Vec2, radius: f32, intensity: f32) -> Self {
        Self {
            kind,
            position,
            radius,
            intensity: intensity.clamp(0.0, 1.0),
            ttl: Some(default_ttl(kind)),
            age: 0.0,
        }
    }

    pub fn permanent(mut self) -> Self {
        self.ttl = None;
        self
    }

    pub fn is_alive(&self) -> bool {
        match self.ttl {
            Some(t) => t > 0.0,
            None => true,
        }
    }

    /// Falloff weight of this fracture at `point`, `0.0` outside the radius and
    /// `intensity` at the center (smooth quadratic edge).
    pub fn influence_at(&self, point: Vec2) -> f32 {
        let d = self.position.distance(point);
        if d >= self.radius {
            return 0.0;
        }
        let t = 1.0 - (d / self.radius);
        self.intensity * t * t
    }

    /// The local speed multiplier this fracture wants to impose at full weight.
    /// Combined with weight and other sources in [`crate::field`].
    pub fn target_speed(&self, rng: &mut Rng) -> f32 {
        match self.kind {
            FractureType::Reverse => 1.0,
            FractureType::Freeze => 0.0,
            FractureType::Loop => 1.0,
            FractureType::Chaos => rng.range(0.0, 4.0),
            FractureType::Slow => 0.25,
            FractureType::Haste => 3.0,
        }
    }

    /// Advance lifetime. Returns `false` once the fracture should be removed.
    pub fn tick(&mut self, real_dt: f32) -> bool {
        self.age += real_dt;
        if let Some(ttl) = &mut self.ttl {
            *ttl -= real_dt;
            if *ttl <= 0.0 {
                return false;
            }
        }
        true
    }
}

fn default_ttl(kind: FractureType) -> f32 {
    match kind {
        FractureType::Chaos => 6.0,
        FractureType::Freeze => 3.0,
        FractureType::Reverse => 4.0,
        FractureType::Loop => 8.0,
        FractureType::Slow => 5.0,
        FractureType::Haste => 5.0,
    }
}
