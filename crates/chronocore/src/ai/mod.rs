//! The game's brain: it watches the player, forms an opinion, and reshapes the
//! world in response.
//!
//! * [`player_model`] — passively profiles *how* the player plays.
//! * [`world_ai`] — the Director: turns that profile into concrete actions
//!   (spawn a zone here, crack time there).
//! * [`rule_creator`] — the emergent-law system: the world can invent brand-new
//!   time rules the designer never hard-coded.

pub mod player_model;
pub mod rule_creator;
pub mod world_ai;
