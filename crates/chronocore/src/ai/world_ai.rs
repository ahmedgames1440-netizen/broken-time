//! The Director — an AI that reshapes the world to answer the player.
//!
//! It reads the [`PlayerBehaviorModel`], maintains a rising **pressure** meter
//! (think Left-4-Dead's AI Director), and emits [`Directive`]s: high-level
//! intents like "spawn a broken zone at the player's favourite corner". The
//! world executes directives; the Director never mutates entities itself, which
//! keeps it pure and testable.

use crate::ai::player_model::{PlayerBehaviorModel, PlayerStyle};
use crate::ai::rule_creator::{RuleBook, RuleCreator, TimeLaw};
use crate::fractures::FractureType;
use crate::math::{Rng, Vec2};
use crate::zones::TimeZoneType;

/// A concrete instruction the world should carry out.
#[derive(Clone, Debug, PartialEq)]
pub enum Directive {
    SpawnZone {
        kind: TimeZoneType,
        position: Vec2,
        radius: f32,
    },
    SpawnFracture {
        kind: FractureType,
        position: Vec2,
        radius: f32,
        intensity: f32,
    },
    /// A short bilingual note for the on-screen Director log.
    Announce(String),
}

/// The Director itself.
#[derive(Clone, Debug)]
pub struct WorldAI {
    /// Rising tension. Grows over time and with player success, and is spent
    /// when the Director acts.
    pub pressure: f32,
    /// Seconds between Director "decisions" (it doesn't think every frame).
    pub decision_interval: f32,
    timer: f32,
    rng: Rng,
    creator: RuleCreator,
    last_style: Option<PlayerStyle>,
}

impl WorldAI {
    pub fn new(seed: u64) -> Self {
        Self {
            pressure: 0.0,
            decision_interval: 4.0,
            timer: 0.0,
            rng: Rng::new(seed ^ 0xD1B5_4A32),
            creator: RuleCreator::new(seed ^ 0x1234_5678),
            last_style: None,
        }
    }

    /// Feed the Director. Call every frame; it only *acts* on its own cadence.
    /// Pushes any resulting directives into `out` and any newly-invented law
    /// into `book`, announcing it.
    pub fn think(
        &mut self,
        model: &PlayerBehaviorModel,
        book: &mut RuleBook,
        real_dt: f32,
        out: &mut Vec<Directive>,
    ) {
        // Tension always creeps upward; the player's job is to release it.
        self.pressure = (self.pressure + 0.03 * real_dt).min(1.0);

        self.timer += real_dt;
        if self.timer < self.decision_interval {
            return;
        }
        self.timer = 0.0;

        let style = model.style();
        let spot = model.favourite_spot();

        // React to a *change* of style with a callout — the world "notices".
        if self.last_style != Some(style) {
            self.last_style = Some(style);
            out.push(Directive::Announce(format!(
                "🤖 المدير: رصدتُ أسلوباً {} — سأعيد تشكيل الزمن.",
                style.name_ar()
            )));
        }

        // Choose a counter-play for the detected style.
        match style {
            PlayerStyle::Aggressive => {
                // Slow their fights down and let time drag on them.
                out.push(Directive::SpawnZone {
                    kind: TimeZoneType::Broken,
                    position: spot,
                    radius: 6.0,
                });
            }
            PlayerStyle::Stealth => {
                // Flicker the shadows they hide in.
                out.push(Directive::SpawnZone {
                    kind: TimeZoneType::Chaotic,
                    position: spot,
                    radius: 5.0,
                });
                out.push(Directive::SpawnFracture {
                    kind: FractureType::Loop,
                    position: spot,
                    radius: 4.0,
                    intensity: 0.8,
                });
            }
            PlayerStyle::Temporal => {
                // Turn their beloved time powers into a minefield.
                let kind = if self.pressure > 0.6 {
                    FractureType::Chaos
                } else {
                    FractureType::Reverse
                };
                out.push(Directive::SpawnFracture {
                    kind,
                    position: self.jitter(spot, 3.0),
                    radius: 4.5,
                    intensity: 0.9,
                });
            }
            PlayerStyle::Balanced => {
                out.push(Directive::SpawnZone {
                    kind: TimeZoneType::Stable,
                    position: spot,
                    radius: 5.0,
                });
            }
        }

        // Occasionally invent a whole new time-law, harsher under pressure.
        if let Some(law) = self.creator.maybe_create(style, self.pressure, book) {
            out.push(Directive::Announce(format!(
                "⚖️ قانون زمني جديد اكتُشف — {}",
                law.description
            )));
            // Inventing a law releases a little tension.
            self.pressure = (self.pressure - 0.25).max(0.0);
        }
    }

    /// Release pressure when the player takes damage / dies / loses ground, so
    /// the Director eases off after it lands a hit.
    pub fn relieve(&mut self, amount: f32) {
        self.pressure = (self.pressure - amount).max(0.0);
    }

    /// Add pressure when the player is doing well (killing, surviving).
    pub fn escalate(&mut self, amount: f32) {
        self.pressure = (self.pressure + amount).min(1.0);
    }

    fn jitter(&mut self, p: Vec2, r: f32) -> Vec2 {
        Vec2::new(p.x + self.rng.range(-r, r), p.y + self.rng.range(-r, r))
    }
}

/// Re-export for callers that want to react to freshly created laws directly.
pub type NewLaw = TimeLaw;
