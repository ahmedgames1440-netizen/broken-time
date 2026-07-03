//! The Bevy plugin that wires chronocore into the ECS.

use bevy::prelude::*;
use chronocore::prelude::*;

use crate::{startup, systems};

/// Bevy resource wrapper around the headless simulation.
#[derive(Resource)]
pub struct Sim(pub SimWorld);

/// Scale factor between chronocore world-units and screen pixels.
pub const WORLD_TO_PX: f32 = 14.0;

/// Marker + link components so we can sync ECS entities to sim entities by index.
#[derive(Component)]
pub struct PlayerSprite;

#[derive(Component)]
pub struct EnemySprite(pub usize);

#[derive(Component)]
pub struct ZoneSprite(pub usize);

#[derive(Component)]
pub struct FractureSprite;

pub struct BrokenTimePlugin;

impl Plugin for BrokenTimePlugin {
    fn build(&self, app: &mut App) {
        let mut world = SimWorld::new(Config::default());
        // A few starter enemies around the arena edge.
        world.spawn_enemy(Vec2::new(18.0, 4.0));
        world.spawn_enemy(Vec2::new(-16.0, -8.0));
        world.spawn_enemy(Vec2::new(6.0, -18.0));

        app.insert_resource(Sim(world))
            .add_systems(Startup, startup::setup)
            .add_systems(
                Update,
                (
                    systems::gather_input_and_step,
                    systems::sync_player,
                    systems::sync_enemies,
                    systems::sync_fractures,
                    systems::spawn_waves,
                )
                    .chain(),
            );
    }
}
