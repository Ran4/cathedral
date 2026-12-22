//! The raised margin of the Cut is no collider. Only `CutMarginProfile` carries
//! a body there, so the game's own fixed step walks up a kerb break and back
//! among all the solids of the city.
use crate::{
    city::{CUT_STEP_M, built_collision_world, cut_margin_profile, plan},
    controller::{ControllerInput, ControllerPlugin, PhysicalPosition, PlayerController},
    smart_actors::custody::PlayerCustodyState,
};
use bevy::{math::Vec3Swizzles, prelude::*};
use std::time::Duration;

/// Partly up the slope, on to the flags, and along them past the end of the kerb.
const BREAK: [Vec2; 4] = [
    Vec2::new(-218.875, 153.875),
    Vec2::new(-220.575, 153.975),
    Vec2::new(-220.575, 154.8125),
    Vec2::new(-219.625, 155.875),
];

// One uninterrupted controller for the round trip. No manipulation of body,
// clock rate, contacts, floor or velocity during the walk.
#[test]
fn a_kerb_break_carries_the_body_on_to_the_flags_and_back() {
    let profile = cut_margin_profile(&plan::load());
    let lifts = BREAK.map(|p| profile.ground_lift(p.x, p.y));
    assert!(lifts[0] > 0.05 && lifts[0] < 0.1, "{lifts:?}");
    assert!(
        lifts[1..].iter().all(|y| (y - CUT_STEP_M).abs() < 0.001),
        "{lifts:?}"
    );
    let floor = |p: Vec2| 0.91 + profile.ground_lift(p.x, p.y);
    let start = Vec3::new(BREAK[0].x, floor(BREAK[0]), BREAK[0].y);

    let mut app = App::new();
    app.insert_resource(built_collision_world())
        .insert_resource(cut_margin_profile(&plan::load()))
        .init_resource::<PlayerCustodyState>()
        .add_plugins(ControllerPlugin);
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_secs_f64(1. / 120.));
    let id = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            PhysicalPosition {
                current: start,
                previous: start,
            },
        ))
        .id();
    for &target in BREAK.iter().chain(BREAK.iter().rev().skip(1)) {
        let mut arrived = false;
        for _ in 0..2000 {
            let pos = app.world().get::<PhysicalPosition>(id).unwrap().current;
            let player = app.world().get::<PlayerController>(id).unwrap();
            assert!(pos.is_finite() && !player.flying);
            let delta = target - pos.xz();
            let speed = player.horizontal_speed();
            if delta.length() < 0.008 && speed < 0.015 && player.is_grounded() {
                let ground = floor(pos.xz());
                assert!((pos.y - ground).abs() < 0.006, "{pos:?} expected {ground}");
                arrived = true;
                break;
            }
            let wish = if delta.length() <= speed / 8. + 0.002 {
                Vec2::ZERO
            } else {
                delta.normalize_or_zero() * (delta.length() * 1.5).min(1.)
            };
            let local = Quat::from_rotation_y(-player.yaw()) * Vec3::new(wish.x, 0., wish.y);
            let world = app.world_mut();
            world.resource_mut::<ControllerInput>().movement = Vec2::new(local.x, -local.z);
            world.run_schedule(FixedUpdate);
        }
        assert!(arrived, "never came to {target:?}");
    }
}
