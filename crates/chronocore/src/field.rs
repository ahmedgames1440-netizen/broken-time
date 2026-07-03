//! The time *field* — resolves the local flow of time at any point in space.
//!
//! This is the unifying idea that ties the whole engine together. Instead of
//! each system asking "am I in a zone? a fracture? what's the global speed?",
//! it asks the field one question:
//!
//! > *"At this position, how fast and in which direction is time moving?"*
//!
//! The field blends three layers by weight:
//!   1. the **global** [`TimeEngine`] (baseline),
//!   2. any **zones** the point sits in (terrain),
//!   3. any **fractures** overlapping the point (events, strongest wins).
//!
//! Fractures dominate zones which dominate the global baseline — a crack in
//! time is louder than the district it sits in.

use crate::fractures::{FractureType, TimeFracture};
use crate::math::{Rng, Vec2};
use crate::time_engine::{TimeDirection, TimeEngine};
use crate::zones::TimeZone;

/// The resolved flow of time at a single point.
#[derive(Clone, Copy, Debug)]
pub struct LocalTime {
    /// Signed multiplier: negative means time runs backward here.
    pub rate: f32,
    /// Convenience view of `rate`'s sign.
    pub direction: TimeDirection,
    /// True if the strongest influence pins time to a stop.
    pub frozen: bool,
    /// True if a Loop fracture governs this point.
    pub looping: bool,
}

impl LocalTime {
    /// Signed game-seconds elapsed here for `real_dt` real seconds.
    pub fn delta(&self, real_dt: f32) -> f32 {
        self.rate * real_dt
    }
}

/// Compute the local flow of time at `point`.
///
/// `rng` is threaded through so Chaos-type influences stay deterministic with
/// the rest of the simulation.
pub fn sample(
    point: Vec2,
    engine: &TimeEngine,
    zones: &[TimeZone],
    fractures: &[TimeFracture],
    rng: &mut Rng,
) -> LocalTime {
    // Layer 1: global baseline.
    let mut speed = if engine.frozen { 0.0 } else { engine.speed };
    let mut direction = engine.direction;
    let mut frozen = engine.frozen;
    let mut looping = engine.loop_enabled;

    // Layer 2: zones blend toward their target speed by membership weight.
    for zone in zones {
        let w = zone.influence_at(point);
        if w > 0.0 {
            let target = zone.target_speed(rng);
            speed = lerp(speed, target, w);
        }
    }

    // Layer 3: fractures — the strongest overlapping fracture takes command,
    // because a crack in time is not a thing you "average out".
    let mut best_weight = 0.0f32;
    let mut best: Option<&TimeFracture> = None;
    for fr in fractures {
        let w = fr.influence_at(point);
        if w > best_weight {
            best_weight = w;
            best = Some(fr);
        }
    }

    if let Some(fr) = best {
        let target = fr.target_speed(rng);
        speed = lerp(speed, target, best_weight);
        match fr.kind {
            FractureType::Reverse => direction = TimeDirection::Backward,
            FractureType::Freeze => {
                frozen = true;
                speed = 0.0;
            }
            FractureType::Loop => looping = true,
            _ => {}
        }
    }

    let rate = if frozen {
        0.0
    } else {
        speed * direction.sign()
    };

    LocalTime {
        rate,
        direction,
        frozen: frozen || speed.abs() <= f32::EPSILON,
        looping,
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}
