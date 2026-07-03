//! Tests for the time engine and the local time field.

use chronocore::prelude::*;

#[test]
fn forward_time_advances_positively() {
    let engine = TimeEngine::default();
    assert!(engine.effective_delta(0.1) > 0.0);
}

#[test]
fn reverse_flips_the_arrow() {
    let mut engine = TimeEngine::default();
    engine.reverse();
    assert_eq!(engine.direction, TimeDirection::Backward);
    assert!(engine.effective_delta(0.1) < 0.0);
}

#[test]
fn freeze_stops_time_entirely() {
    let mut engine = TimeEngine::default();
    engine.freeze();
    assert_eq!(engine.effective_delta(1.0), 0.0);
    engine.unfreeze();
    assert!(engine.effective_delta(1.0) > 0.0);
}

#[test]
fn speed_is_clamped_to_sane_band() {
    let mut engine = TimeEngine::default();
    engine.set_speed(-3.0);
    assert_eq!(engine.speed, 0.0);
    engine.set_speed(999.0);
    assert_eq!(engine.speed, 8.0);
}

#[test]
fn loop_wraps_after_its_duration() {
    let mut engine = TimeEngine::default();
    engine.enable_loop(1.0);

    // 0.9s in: no wrap yet.
    engine.update(0.9);
    assert!(!engine.loop_wrapped());
    assert!(engine.loop_progress() > 0.5);

    // Crossing 1.0s: exactly one wrap.
    engine.update(0.2);
    assert!(engine.loop_wrapped());
}

#[test]
fn field_reverses_inside_a_reverse_fracture() {
    let engine = TimeEngine::default();
    let zones: Vec<TimeZone> = vec![];
    let fractures = vec![TimeFracture::new(
        FractureType::Reverse,
        Vec2::ZERO,
        5.0,
        1.0,
    )];
    let mut rng = Rng::new(1);

    // Inside the fracture, local time runs backward.
    let inside = sample_time(Vec2::ZERO, &engine, &zones, &fractures, &mut rng);
    assert_eq!(inside.direction, TimeDirection::Backward);

    // Far outside, time is normal forward.
    let outside = sample_time(Vec2::new(50.0, 0.0), &engine, &zones, &fractures, &mut rng);
    assert_eq!(outside.direction, TimeDirection::Forward);
}

#[test]
fn freeze_fracture_zeroes_local_rate() {
    let engine = TimeEngine::default();
    let fractures = vec![TimeFracture::new(
        FractureType::Freeze,
        Vec2::ZERO,
        4.0,
        1.0,
    )];
    let mut rng = Rng::new(7);
    let local = sample_time(Vec2::ZERO, &engine, &[], &fractures, &mut rng);
    assert!(local.frozen);
    assert_eq!(local.rate, 0.0);
}

#[test]
fn deterministic_rng_is_reproducible() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    for _ in 0..1000 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
}
