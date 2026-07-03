//! Tests for the player model, the Director, and emergent time-laws.

use chronocore::prelude::*;

#[test]
fn model_detects_aggressive_style() {
    let mut model = PlayerBehaviorModel::new(25.0);
    for _ in 0..10 {
        model.record_aggressive();
    }
    // A tiny observe tick keeps the decay math alive without erasing the signal.
    model.observe(Vec2::ZERO, 0.016);
    assert_eq!(model.style(), PlayerStyle::Aggressive);
}

#[test]
fn model_detects_temporal_style() {
    let mut model = PlayerBehaviorModel::new(25.0);
    for _ in 0..10 {
        model.record_time_ability();
    }
    model.observe(Vec2::ZERO, 0.016);
    assert_eq!(model.style(), PlayerStyle::Temporal);
}

#[test]
fn fresh_model_is_balanced() {
    let model = PlayerBehaviorModel::new(25.0);
    assert_eq!(model.style(), PlayerStyle::Balanced);
}

#[test]
fn heatmap_tracks_favourite_spot() {
    let mut model = PlayerBehaviorModel::new(20.0);
    // Camp hard in one corner.
    for _ in 0..200 {
        model.observe(Vec2::new(15.0, 15.0), 0.05);
    }
    let spot = model.favourite_spot();
    assert!(
        spot.x > 0.0 && spot.y > 0.0,
        "favourite spot should be the camped corner: {spot:?}"
    );
}

#[test]
fn director_reacts_to_aggression_with_directives() {
    let mut model = PlayerBehaviorModel::new(25.0);
    for _ in 0..12 {
        model.record_aggressive();
    }
    model.observe(Vec2::new(8.0, 8.0), 0.1);

    let mut director = WorldAI::new(1234);
    let mut book = RuleBook::new();
    let mut out = Vec::new();

    // Push the Director past its decision interval.
    director.think(&model, &mut book, 10.0, &mut out);

    assert!(
        !out.is_empty(),
        "director should emit at least one directive"
    );
    let spawned_zone = out.iter().any(|d| matches!(d, Directive::SpawnZone { .. }));
    assert!(spawned_zone, "aggressive players should get a counter-zone");
}

#[test]
fn rule_creator_invents_unique_laws() {
    let mut creator = RuleCreator::new(99);
    let mut book = RuleBook::new();

    // With max pressure it should eventually invent something.
    let mut invented = 0;
    for _ in 0..50 {
        if creator
            .maybe_create(PlayerStyle::Temporal, 1.0, &mut book)
            .is_some()
        {
            invented += 1;
        }
    }
    assert!(invented > 0, "high pressure should invent at least one law");

    // No duplicate (condition, consequence) pairs sneak into the book.
    for i in 0..book.laws.len() {
        for j in (i + 1)..book.laws.len() {
            let a = &book.laws[i];
            let b = &book.laws[j];
            assert!(
                !(a.condition == b.condition && a.consequence == b.consequence),
                "rulebook must not contain duplicate laws"
            );
        }
    }
}

#[test]
fn zero_pressure_creates_no_laws() {
    let mut creator = RuleCreator::new(5);
    let mut book = RuleBook::new();
    for _ in 0..100 {
        assert!(creator
            .maybe_create(PlayerStyle::Aggressive, 0.0, &mut book)
            .is_none());
    }
    assert!(book.laws.is_empty());
}
