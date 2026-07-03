//! The player: a chrono-agent powered by a pool of *chrono-energy*.
//!
//! Time powers are not free. Each ability drains energy that slowly refills, so
//! the player must budget freezes and rewinds instead of spamming them. This is
//! one of the design additions on top of the original kernel — it turns "press
//! button to win" into a resource game.

use crate::math::Vec2;

#[derive(Clone, Debug)]
pub struct Player {
    pub position: Vec2,
    pub velocity: Vec2,
    pub speed: f32,
    pub health: f32,

    /// Chrono-energy: the fuel for every time power. `0.0..=max_energy`.
    pub energy: f32,
    pub max_energy: f32,
    /// Energy regained per real second.
    pub energy_regen: f32,

    /// Perceived age — Age Shift moves this and tweaks stats.
    pub apparent_age: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            speed: 6.0,
            health: 100.0,
            energy: 100.0,
            max_energy: 100.0,
            energy_regen: 12.0,
            apparent_age: 25.0,
        }
    }
}

impl Player {
    pub fn is_alive(&self) -> bool {
        self.health > 0.0
    }

    /// Try to spend `cost` energy. Returns `false` (and spends nothing) if the
    /// player can't afford it — callers use this to gate abilities.
    pub fn try_spend(&mut self, cost: f32) -> bool {
        if self.energy + f32::EPSILON >= cost {
            self.energy -= cost;
            true
        } else {
            false
        }
    }

    /// Passive regeneration. Note: the player regenerates in *real* time, not
    /// game-time, so freezing the world doesn't freeze your own recovery.
    pub fn regen(&mut self, real_dt: f32) {
        self.energy = (self.energy + self.energy_regen * real_dt).min(self.max_energy);
    }

    pub fn energy_fraction(&self) -> f32 {
        if self.max_energy <= 0.0 {
            0.0
        } else {
            (self.energy / self.max_energy).clamp(0.0, 1.0)
        }
    }
}
