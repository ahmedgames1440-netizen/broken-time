//! Enemies that live and die by the local flow of time.
//!
//! Each enemy reads the time field at *its own position*, so two enemies a few
//! meters apart can move at different speeds, age at different rates, or one can
//! be frozen while the other charges. When time runs backward around an enemy it
//! literally gets younger; push it past birth and it un-exists.

use crate::field::LocalTime;
use crate::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyState {
    Alive,
    /// Held motionless by frozen local time (still a threat when it thaws).
    Frozen,
    /// Aged to death — or un-born by reverse time.
    Dead,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub position: Vec2,
    pub velocity: Vec2,
    pub age: f32,
    /// Dies of old age at/after this age (in game-seconds of accumulated life).
    pub lifespan: f32,
    pub base_speed: f32,
    pub state: EnemyState,
}

impl Enemy {
    pub fn new(position: Vec2, base_speed: f32) -> Self {
        Self {
            position,
            velocity: Vec2::ZERO,
            age: 0.0,
            lifespan: 60.0,
            base_speed,
            state: EnemyState::Alive,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.state != EnemyState::Dead
    }

    /// Advance one enemy by its *local* time. `toward` is the current chase
    /// target (usually the player). Returns nothing; mutates in place.
    pub fn step(&mut self, local: LocalTime, real_dt: f32, toward: Vec2) {
        if self.state == EnemyState::Dead {
            return;
        }

        // Frozen local time parks the enemy but keeps it in the world.
        if local.frozen {
            self.state = EnemyState::Frozen;
            return;
        }
        self.state = EnemyState::Alive;

        let dt = local.delta(real_dt); // signed game-seconds

        // Aging follows the arrow of time. Reverse time rewinds an enemy's life.
        self.age += dt;
        if self.age <= 0.0 {
            // Rewound past birth — the enemy is undone.
            self.state = EnemyState::Dead;
            return;
        }
        if self.age >= self.lifespan {
            // Aged to dust (Haste fractures love doing this).
            self.state = EnemyState::Dead;
            return;
        }

        // Movement scales with the *magnitude* of local time; direction of
        // motion is set by AI (chase), not by the arrow of time.
        let dir = (toward - self.position).normalized();
        self.position = self.position + dir * (self.base_speed * dt.abs());
    }
}
