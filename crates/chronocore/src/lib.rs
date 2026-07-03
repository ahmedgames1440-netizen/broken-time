//! # chronocore — the brain of *Broken Time* (الزمن المكسور)
//!
//! A **deterministic, engine-agnostic** simulation of a world where time is a
//! material you can bend. No Bevy, no GPU, no global state, no external RNG — so
//! the entire game logic compiles in seconds and runs headless inside
//! `cargo test`. Renderers (a Bevy client, a browser demo) sit *on top* of this
//! and merely draw what the core computes.
//!
//! ## The mental model
//!
//! ```text
//!            ┌──────────────┐
//!  input ──▶ │  SimWorld    │ ──▶ snapshot (render / rewind)
//!            └──────┬───────┘
//!                   │ per-entity
//!            ┌──────▼───────┐   "how fast is time HERE?"
//!            │  TimeField   │ = global engine ⊕ zones ⊕ fractures
//!            └──────────────┘
//! ```
//!
//! * [`time_engine`] — the global arrow, speed, freeze and loops.
//! * [`zones`] / [`fractures`] — stable terrain and volatile cracks in time.
//! * [`field`] — blends all of the above into the *local* flow at a point.
//! * [`enemies`] / [`player`] / [`abilities`] — actors that read that flow.
//! * [`rewind`] — a ring buffer of snapshots for true, cinematic rewind.
//! * [`ai`] — a Director that profiles the player and rewrites the world, and a
//!   [`ai::rule_creator`] that invents brand-new time-laws at runtime.
//! * [`world`] — [`world::SimWorld`], the one object that runs it all.
//!
//! ## Quick start
//!
//! ```
//! use chronocore::prelude::*;
//!
//! let mut world = SimWorld::new(Config::default());
//! world.spawn_enemy(Vec2::new(10.0, 0.0));
//!
//! let input = PlayerInput { move_dir: Vec2::new(1.0, 0.0), ..Default::default() };
//! for _ in 0..60 {
//!     world.step(1.0 / 60.0, &input); // one headless second
//! }
//! assert!(world.elapsed > 0.0);
//! ```

pub mod abilities;
pub mod ai;
pub mod config;
pub mod enemies;
pub mod field;
pub mod fractures;
pub mod math;
pub mod player;
pub mod rewind;
pub mod time_engine;
pub mod world;
pub mod zones;

/// Everything you usually want in scope at once.
pub mod prelude {
    pub use crate::abilities::{Ability, AbilityKind};
    pub use crate::ai::player_model::{PlayerBehaviorModel, PlayerStyle};
    pub use crate::ai::rule_creator::{Condition, Consequence, RuleBook, RuleCreator, TimeLaw};
    pub use crate::ai::world_ai::{Directive, WorldAI};
    pub use crate::config::Config;
    pub use crate::enemies::{Enemy, EnemyState};
    pub use crate::field::{sample as sample_time, LocalTime};
    pub use crate::fractures::{FractureType, TimeFracture};
    pub use crate::math::{Rng, Vec2};
    pub use crate::player::Player;
    pub use crate::rewind::RewindBuffer;
    pub use crate::time_engine::{TimeDirection, TimeEngine};
    pub use crate::world::{PlayerInput, SimWorld, Snapshot};
    pub use crate::zones::{TimeZone, TimeZoneType};
}
