//! Tunable simulation constants.
//!
//! Kept as a plain `Copy` struct with sane defaults so the core stays
//! dependency-free. The Bevy front-end can deserialize the matching
//! `config/*.toml` files into this shape via serde on its side.

#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Half the width of the (square) playfield, in world units.
    pub world_half_extent: f32,
    /// Seconds of rewind history to keep.
    pub rewind_history_secs: f32,
    /// How often (real seconds) a rewind snapshot is taken.
    pub rewind_sample_interval: f32,
    /// Contact distance at which an enemy damages the player.
    pub enemy_contact_radius: f32,
    /// Damage per game-second an enemy deals in contact.
    pub enemy_dps: f32,
    /// Radius around the player a Reverse Kill clears.
    pub reverse_kill_radius: f32,
    /// Deterministic master seed for the whole run.
    pub seed: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            world_half_extent: 25.0,
            rewind_history_secs: 4.0,
            rewind_sample_interval: 1.0 / 30.0,
            enemy_contact_radius: 1.2,
            enemy_dps: 18.0,
            reverse_kill_radius: 5.0,
            seed: 0xB40E_11E5_0C10_0C1E,
        }
    }
}
