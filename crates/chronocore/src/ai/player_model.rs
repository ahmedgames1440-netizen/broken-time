//! A lightweight, online model of the player's style.
//!
//! No neural nets — just honest bookkeeping that updates every action. It tracks
//! *what* the player does (aggressive vs. stealth vs. time-magic) and *where*
//! they like to be (a coarse spatial heatmap), then summarizes it into a
//! [`PlayerStyle`] the Director can act on.

use crate::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerStyle {
    Aggressive,
    Stealth,
    /// Leans hard on time powers.
    Temporal,
    Balanced,
}

impl PlayerStyle {
    pub fn name_ar(self) -> &'static str {
        match self {
            PlayerStyle::Aggressive => "هجومي",
            PlayerStyle::Stealth => "متخفٍّ",
            PlayerStyle::Temporal => "زمنيّ",
            PlayerStyle::Balanced => "متوازن",
        }
    }
}

/// Coarse 4x4 heatmap of where the player spends time, in world units.
const HEATMAP_DIM: usize = 4;

#[derive(Clone, Debug)]
pub struct PlayerBehaviorModel {
    pub aggressive_actions: u32,
    pub stealth_actions: u32,
    pub time_abilities_used: u32,

    /// Exponentially-decayed "recent aggression", so the model reacts to a
    /// change of tactics instead of being anchored to the whole session.
    pub recent_aggression: f32,
    pub recent_stealth: f32,
    pub recent_temporal: f32,

    heatmap: [[f32; HEATMAP_DIM]; HEATMAP_DIM],
    world_half_extent: f32,
}

impl PlayerBehaviorModel {
    pub fn new(world_half_extent: f32) -> Self {
        Self {
            aggressive_actions: 0,
            stealth_actions: 0,
            time_abilities_used: 0,
            recent_aggression: 0.0,
            recent_stealth: 0.0,
            recent_temporal: 0.0,
            heatmap: [[0.0; HEATMAP_DIM]; HEATMAP_DIM],
            world_half_extent: world_half_extent.max(1.0),
        }
    }

    pub fn record_aggressive(&mut self) {
        self.aggressive_actions += 1;
        self.recent_aggression += 1.0;
    }

    pub fn record_stealth(&mut self) {
        self.stealth_actions += 1;
        self.recent_stealth += 1.0;
    }

    pub fn record_time_ability(&mut self) {
        self.time_abilities_used += 1;
        self.recent_temporal += 1.0;
    }

    /// Call every frame with the player position to keep the heatmap and the
    /// decaying recent-style counters fresh.
    pub fn observe(&mut self, player_pos: Vec2, real_dt: f32) {
        // Decay recent counters with a ~5s half-life.
        let decay = 0.5f32.powf(real_dt / 5.0);
        self.recent_aggression *= decay;
        self.recent_stealth *= decay;
        self.recent_temporal *= decay;

        let (gx, gy) = self.cell_of(player_pos);
        self.heatmap[gy][gx] += real_dt;
    }

    /// The player's overall style from the decayed recent signal.
    pub fn style(&self) -> PlayerStyle {
        let a = self.recent_aggression;
        let s = self.recent_stealth;
        let t = self.recent_temporal;
        let max = a.max(s).max(t);

        // If nothing dominates by a clear margin, call it balanced.
        if max < 0.5 || (a - s).abs() + (a - t).abs() + (s - t).abs() < 0.75 {
            return PlayerStyle::Balanced;
        }
        if a >= s && a >= t {
            PlayerStyle::Aggressive
        } else if s >= a && s >= t {
            PlayerStyle::Stealth
        } else {
            PlayerStyle::Temporal
        }
    }

    /// The world position of the player's current favourite haunt — where the
    /// Director likes to drop counter-fractures.
    pub fn favourite_spot(&self) -> Vec2 {
        let mut best = (0usize, 0usize);
        let mut best_val = -1.0;
        for (y, row) in self.heatmap.iter().enumerate() {
            for (x, &v) in row.iter().enumerate() {
                if v > best_val {
                    best_val = v;
                    best = (x, y);
                }
            }
        }
        self.cell_center(best.0, best.1)
    }

    fn cell_of(&self, pos: Vec2) -> (usize, usize) {
        let norm = |v: f32| {
            let t = (v + self.world_half_extent) / (2.0 * self.world_half_extent);
            ((t.clamp(0.0, 0.999)) * HEATMAP_DIM as f32) as usize
        };
        (norm(pos.x), norm(pos.y))
    }

    fn cell_center(&self, gx: usize, gy: usize) -> Vec2 {
        let cell = (2.0 * self.world_half_extent) / HEATMAP_DIM as f32;
        Vec2::new(
            -self.world_half_extent + cell * (gx as f32 + 0.5),
            -self.world_half_extent + cell * (gy as f32 + 0.5),
        )
    }
}
