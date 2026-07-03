//! Time zones — the stable "terrain" of time across the map.
//!
//! Where fractures are volatile events, zones are persistent regions painted
//! onto the world: a calm district, a broken district that loops, a chaotic
//! district that flickers. The player learns to read them and use them.

use crate::math::{Rng, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeZoneType {
    /// Normal flow — a safe haven.
    Stable,
    /// Time drags and stutters into short loops.
    Broken,
    /// Time flickers unpredictably.
    Chaotic,
}

impl TimeZoneType {
    pub fn name_ar(self) -> &'static str {
        match self {
            TimeZoneType::Stable => "مستقرة",
            TimeZoneType::Broken => "مكسورة",
            TimeZoneType::Chaotic => "فوضوية",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TimeZone {
    pub kind: TimeZoneType,
    pub position: Vec2,
    pub radius: f32,
}

impl TimeZone {
    pub fn new(kind: TimeZoneType, position: Vec2, radius: f32) -> Self {
        Self {
            kind,
            position,
            radius,
        }
    }

    /// Membership weight at `point`: `1.0` at the center, fading to `0.0` at the
    /// rim. Lets zones overlap and blend instead of snapping.
    pub fn influence_at(&self, point: Vec2) -> f32 {
        let d = self.position.distance(point);
        if d >= self.radius {
            0.0
        } else {
            1.0 - (d / self.radius)
        }
    }

    /// The local time multiplier this zone imposes at full weight.
    pub fn target_speed(&self, rng: &mut Rng) -> f32 {
        match self.kind {
            TimeZoneType::Stable => 1.0,
            TimeZoneType::Broken => 0.5,
            TimeZoneType::Chaotic => rng.range(0.0, 4.0),
        }
    }
}
