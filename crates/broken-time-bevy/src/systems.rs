//! Per-frame systems: read input → step the sim → mirror it into sprites.

use bevy::prelude::*;
use chronocore::prelude::*;

use crate::plugin::{
    EnemySprite, FractureSprite, PlayerSprite, Sim, WORLD_TO_PX,
};
use crate::startup::world_to_screen;

/// Read the keyboard, build a [`PlayerInput`], and advance the world one frame.
pub fn gather_input_and_step(
    mut sim: ResMut<Sim>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let mut dir = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        dir.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        dir.x += 1.0;
    }

    let mut abilities = Vec::new();
    if keys.just_pressed(KeyCode::Space) {
        abilities.push(AbilityKind::FreezeTime);
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        abilities.push(AbilityKind::ReverseKill);
    }
    if keys.just_pressed(KeyCode::KeyE) {
        abilities.push(AbilityKind::LoopTrap);
    }
    if keys.just_pressed(KeyCode::ShiftLeft) {
        abilities.push(AbilityKind::Bullet);
    }
    if keys.just_pressed(KeyCode::KeyF) {
        abilities.push(AbilityKind::AgeShift);
    }

    let input = PlayerInput {
        move_dir: dir,
        abilities,
        rewind_held: keys.pressed(KeyCode::KeyR),
    };

    sim.0.step(time.delta_seconds().min(1.0 / 20.0), &input);
}

pub fn sync_player(sim: Res<Sim>, mut q: Query<&mut Transform, With<PlayerSprite>>) {
    if let Ok(mut t) = q.get_single_mut() {
        t.translation = world_to_screen(sim.0.player.position, 5.0);
    }
}

/// Ensure exactly one sprite exists per live enemy, positioned correctly.
pub fn sync_enemies(
    mut commands: Commands,
    sim: Res<Sim>,
    mut q: Query<(Entity, &EnemySprite, &mut Transform)>,
) {
    let mut seen = vec![false; sim.0.enemies.len()];

    for (entity, marker, mut t) in q.iter_mut() {
        match sim.0.enemies.get(marker.0) {
            Some(enemy) if enemy.is_alive() => {
                seen[marker.0] = true;
                t.translation = world_to_screen(enemy.position, 4.0);
            }
            _ => commands.entity(entity).despawn(),
        }
    }

    // Spawn sprites for enemies that don't have one yet.
    for (i, enemy) in sim.0.enemies.iter().enumerate() {
        if i < seen.len() && !seen[i] && enemy.is_alive() {
            commands.spawn((
                SpriteBundle {
                    sprite: Sprite {
                        color: Color::srgb(1.0, 0.35, 0.35),
                        custom_size: Some(bevy::math::Vec2::splat(0.9 * WORLD_TO_PX)),
                        ..default()
                    },
                    transform: Transform::from_translation(world_to_screen(enemy.position, 4.0)),
                    ..default()
                },
                EnemySprite(i),
            ));
        }
    }
}

/// Redraw fracture rings each frame (cheap: despawn + respawn).
pub fn sync_fractures(
    mut commands: Commands,
    sim: Res<Sim>,
    q: Query<Entity, With<FractureSprite>>,
) {
    for e in q.iter() {
        commands.entity(e).despawn();
    }
    for fr in &sim.0.fractures {
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: fracture_color(fr.kind),
                    custom_size: Some(bevy::math::Vec2::splat(fr.radius * 2.0 * WORLD_TO_PX)),
                    ..default()
                },
                transform: Transform::from_translation(world_to_screen(fr.position, -5.0)),
                ..default()
            },
            FractureSprite,
        ));
    }
}

/// Keep pressure up: trickle in new enemies over time.
pub fn spawn_waves(mut sim: ResMut<Sim>, time: Res<Time>, mut acc: Local<f32>) {
    *acc += time.delta_seconds();
    if *acc >= 3.0 && sim.0.enemies.len() < 24 {
        *acc = 0.0;
        let e = sim.0.config.world_half_extent;
        let a = sim.0.elapsed; // deterministic-ish angle
        let pos = Vec2::new(e * a.cos(), e * a.sin());
        sim.0.spawn_enemy(pos);
    }
}

fn fracture_color(kind: FractureType) -> Color {
    match kind {
        FractureType::Reverse => Color::srgba(0.6, 0.4, 1.0, 0.30),
        FractureType::Freeze => Color::srgba(0.5, 0.85, 1.0, 0.30),
        FractureType::Loop => Color::srgba(0.4, 1.0, 0.7, 0.30),
        FractureType::Chaos => Color::srgba(1.0, 0.3, 0.5, 0.30),
        FractureType::Slow => Color::srgba(0.7, 0.7, 1.0, 0.30),
        FractureType::Haste => Color::srgba(1.0, 0.7, 0.2, 0.30),
    }
}
