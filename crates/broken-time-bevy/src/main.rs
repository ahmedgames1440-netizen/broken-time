//! Broken Time — Bevy front-end entry point.
//!
//! This binary is a **thin renderer** over [`chronocore`]. All game truth lives
//! in `chronocore::world::SimWorld`; Bevy only feeds it input, ticks it once per
//! frame, and draws the resulting snapshot. That separation is why the game
//! logic is testable without a GPU (see the `chronocore` crate's tests).
//!
//! Run with:
//! ```bash
//! cargo run -p broken-time-bevy --release
//! ```

mod plugin;
mod startup;
mod systems;

use bevy::prelude::*;
use plugin::BrokenTimePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "الزمن المكسور — Broken Time".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.03, 0.04, 0.08)))
        .add_plugins(BrokenTimePlugin)
        .run();
}
