//! Scene setup: camera, arena backdrop, zone visuals and the player sprite.

use bevy::prelude::*;
use chronocore::prelude::*;

use crate::plugin::{PlayerSprite, Sim, ZoneSprite, WORLD_TO_PX};

pub fn setup(mut commands: Commands, sim: Res<Sim>) {
    commands.spawn(Camera2dBundle::default());

    // Draw the seeded zones once at startup (they don't move).
    for (i, zone) in sim.0.zones.iter().enumerate() {
        let color = zone_color(zone.kind);
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color,
                    custom_size: Some(bevy::math::Vec2::splat(zone.radius * 2.0 * WORLD_TO_PX)),
                    ..default()
                },
                transform: Transform::from_translation(world_to_screen(zone.position, -10.0)),
                ..default()
            },
            ZoneSprite(i),
        ));
    }

    // The player.
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.4, 0.9, 1.0),
                custom_size: Some(bevy::math::Vec2::splat(1.1 * WORLD_TO_PX)),
                ..default()
            },
            transform: Transform::from_translation(world_to_screen(sim.0.player.position, 5.0)),
            ..default()
        },
        PlayerSprite,
    ));
}

fn zone_color(kind: TimeZoneType) -> Color {
    match kind {
        TimeZoneType::Stable => Color::srgba(0.20, 0.70, 0.45, 0.18),
        TimeZoneType::Broken => Color::srgba(0.85, 0.55, 0.15, 0.18),
        TimeZoneType::Chaotic => Color::srgba(0.85, 0.20, 0.55, 0.18),
    }
}

/// Convert a chronocore world position to a Bevy screen translation.
pub fn world_to_screen(p: Vec2, z: f32) -> Vec3 {
    Vec3::new(p.x * WORLD_TO_PX, p.y * WORLD_TO_PX, z)
}
