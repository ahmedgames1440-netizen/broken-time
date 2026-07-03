//! End-to-end tests of the whole `SimWorld`: stepping, combat, abilities,
//! rewind and — crucially — determinism.

use chronocore::prelude::*;

fn forward_input() -> PlayerInput {
    PlayerInput {
        move_dir: Vec2::new(1.0, 0.0),
        ..Default::default()
    }
}

#[test]
fn world_steps_without_panicking() {
    let mut world = SimWorld::new(Config::default());
    world.spawn_enemy(Vec2::new(10.0, 0.0));
    let input = forward_input();
    for _ in 0..600 {
        world.step(1.0 / 60.0, &input);
    }
    assert!(world.elapsed > 9.0 && world.elapsed < 11.0);
}

#[test]
fn player_moves_when_commanded() {
    let mut world = SimWorld::new(Config::default());
    let start = world.player.position;
    let input = forward_input();
    for _ in 0..60 {
        world.step(1.0 / 60.0, &input);
    }
    assert!(
        world.player.position.x > start.x,
        "player should have moved right"
    );
}

#[test]
fn player_stays_inside_the_arena() {
    let mut world = SimWorld::new(Config::default());
    let input = forward_input();
    for _ in 0..100_000 {
        world.step(1.0 / 60.0, &input);
    }
    let e = world.config.world_half_extent;
    assert!(world.player.position.x <= e + 0.001);
}

#[test]
fn abilities_cost_energy_and_go_on_cooldown() {
    let mut world = SimWorld::new(Config::default());
    let before = world.player.energy;

    let input = PlayerInput {
        abilities: vec![AbilityKind::FreezeTime],
        ..Default::default()
    };
    world.step(1.0 / 60.0, &input);

    assert!(world.player.energy < before, "ability should cost energy");
    let ab = world.ability_ref(AbilityKind::FreezeTime).unwrap();
    assert!(
        !ab.is_ready(),
        "ability should be on cooldown right after use"
    );
}

#[test]
fn reverse_kill_clears_nearby_enemies() {
    let mut world = SimWorld::new(Config::default());
    world.player.position = Vec2::ZERO;
    world.spawn_enemy(Vec2::new(1.0, 0.0)); // within reverse-kill radius
    world.spawn_enemy(Vec2::new(1.0, 1.0));

    let input = PlayerInput {
        abilities: vec![AbilityKind::ReverseKill],
        ..Default::default()
    };
    world.step(1.0 / 60.0, &input);

    assert_eq!(
        world.enemies.len(),
        0,
        "nearby enemies should be removed from time"
    );
    assert!(world.kills >= 2);
}

#[test]
fn insufficient_energy_blocks_ability() {
    let mut world = SimWorld::new(Config::default());
    world.player.energy = 1.0; // too little for anything

    let input = PlayerInput {
        abilities: vec![AbilityKind::ReverseKill],
        ..Default::default()
    };
    world.step(1.0 / 60.0, &input);

    // Ability never fired, so it's still ready.
    assert!(world
        .ability_ref(AbilityKind::ReverseKill)
        .unwrap()
        .is_ready());
}

#[test]
fn rewind_restores_an_earlier_position() {
    let mut world = SimWorld::new(Config::default());
    let start = world.player.position;

    // Move right for a bit, building rewind history.
    let go = forward_input();
    for _ in 0..120 {
        world.step(1.0 / 60.0, &go);
    }
    let advanced = world.player.position;
    assert!(advanced.x > start.x);

    // Now hold rewind and watch the player travel back toward the start.
    world.player.energy = world.player.max_energy;
    let rewind = PlayerInput {
        rewind_held: true,
        ..Default::default()
    };
    for _ in 0..120 {
        world.step(1.0 / 60.0, &rewind);
    }
    assert!(
        world.player.position.x < advanced.x,
        "rewind should walk the player's position backward"
    );
}

#[test]
fn simulation_is_deterministic() {
    // Two worlds, identical seed and identical inputs, must agree exactly.
    let run = || {
        let mut w = SimWorld::new(Config::default());
        w.spawn_enemy(Vec2::new(12.0, 3.0));
        w.spawn_enemy(Vec2::new(-9.0, -6.0));
        let mut inputs = Vec::new();
        // A scripted, slightly varied input sequence.
        for i in 0..500 {
            let mut abilities = Vec::new();
            if i % 90 == 0 {
                abilities.push(AbilityKind::FreezeTime);
            }
            if i % 130 == 0 {
                abilities.push(AbilityKind::LoopTrap);
            }
            inputs.push(PlayerInput {
                move_dir: Vec2::new((i as f32 * 0.1).cos(), (i as f32 * 0.1).sin()),
                abilities,
                rewind_held: false,
            });
        }
        for input in &inputs {
            w.step(1.0 / 60.0, input);
        }
        (
            w.player.position,
            w.player.health,
            w.enemies.len(),
            w.kills,
            w.fractures.len(),
        )
    };

    assert_eq!(
        run(),
        run(),
        "identical seed + inputs must produce identical worlds"
    );
}

#[test]
fn player_can_die_and_report_game_over() {
    let mut world = SimWorld::new(Config::default());
    world.player.health = 0.0;
    assert!(world.is_game_over());
}
