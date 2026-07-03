//! The player's time powers.
//!
//! Abilities are described as *data* ([`Ability`] + [`AbilityKind`]) rather than
//! free functions, so the UI, AI and tests can all reason about them: what they
//! cost, whether they're ready, what they do. The world applies their effect in
//! [`crate::world`].

use crate::time_engine::TimeEngine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityKind {
    /// Snap the arrow of time backward for a beat — finish a fight before it
    /// started.
    ReverseKill,
    /// Trap a region in a short groundhog loop.
    LoopTrap,
    /// Freeze the whole world.
    FreezeTime,
    /// Shift the player's apparent age (young = fast/fragile, old = slow/tough).
    AgeShift,
    /// **New:** rewind recent history from the [`crate::rewind`] buffer.
    Rewind,
    /// **New:** heavy personal slow-mo bubble while everything else crawls.
    Bullet,
}

impl AbilityKind {
    pub fn name_ar(self) -> &'static str {
        match self {
            AbilityKind::ReverseKill => "قتل عكسي",
            AbilityKind::LoopTrap => "فخ الحلقة",
            AbilityKind::FreezeTime => "تجميد الزمن",
            AbilityKind::AgeShift => "إزاحة العمر",
            AbilityKind::Rewind => "استرجاع",
            AbilityKind::Bullet => "زمن الرصاصة",
        }
    }

    /// Chrono-energy cost.
    pub fn cost(self) -> f32 {
        match self {
            AbilityKind::ReverseKill => 35.0,
            AbilityKind::LoopTrap => 25.0,
            AbilityKind::FreezeTime => 20.0,
            AbilityKind::AgeShift => 15.0,
            AbilityKind::Rewind => 40.0,
            AbilityKind::Bullet => 18.0,
        }
    }

    /// Cooldown in real seconds after use.
    pub fn cooldown(self) -> f32 {
        match self {
            AbilityKind::ReverseKill => 3.0,
            AbilityKind::LoopTrap => 4.0,
            AbilityKind::FreezeTime => 2.5,
            AbilityKind::AgeShift => 1.5,
            AbilityKind::Rewind => 6.0,
            AbilityKind::Bullet => 2.0,
        }
    }
}

/// A concrete ability slot with its own cooldown timer.
#[derive(Clone, Debug)]
pub struct Ability {
    pub kind: AbilityKind,
    /// Seconds until usable again; `0.0` = ready.
    pub cooldown_left: f32,
}

impl Ability {
    pub fn new(kind: AbilityKind) -> Self {
        Self {
            kind,
            cooldown_left: 0.0,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.cooldown_left <= 0.0
    }

    pub fn tick(&mut self, real_dt: f32) {
        self.cooldown_left = (self.cooldown_left - real_dt).max(0.0);
    }

    pub fn trigger_cooldown(&mut self) {
        self.cooldown_left = self.kind.cooldown();
    }
}

/// Apply the *engine-level* half of an ability (the world-level half — spending
/// energy, spawning loop traps, kicking off a rewind — lives in
/// [`crate::world`]). Kept here so pure engine effects are unit-testable.
pub fn apply_to_engine(kind: AbilityKind, engine: &mut TimeEngine) {
    match kind {
        AbilityKind::ReverseKill => engine.reverse(),
        AbilityKind::LoopTrap => engine.enable_loop(2.0),
        AbilityKind::FreezeTime => engine.toggle_freeze(),
        AbilityKind::Bullet => engine.set_speed(0.15),
        // AgeShift and Rewind don't touch the global engine directly.
        AbilityKind::AgeShift | AbilityKind::Rewind => {}
    }
}
