use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::{config::AppConfig, controller::EYE_OFFSET};

const FRAME: f32 = 1.0 / 30.0;

/// A camera where it is for somebody who stands and looks a little down. In every `Update` what
/// other systems see of it is written down.
#[derive(Resource, Default)]
struct Seen(Vec<Transform>);

fn app(sway_is_on: bool) -> App {
    let mut config = AppConfig::default();
    config.evening.sway = sway_is_on;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME,
        )))
        .insert_resource(PersistedConfig(config))
        .init_resource::<PlayerEvening>()
        .init_resource::<Seen>()
        .add_systems(
            Update,
            |camera: Single<&Transform, With<PlayerCamera>>, mut seen: ResMut<Seen>| {
                seen.0.push(**camera);
            },
        );
    build(&mut app);
    app.world_mut().spawn((PlayerCamera, before()));
    app
}

fn before() -> Transform {
    Transform::from_xyz(0.0, EYE_OFFSET, 0.0).with_rotation(Quat::from_rotation_x(-0.2))
}

fn drink(app: &mut App, ale: f64) {
    app.world_mut()
        .resource_mut::<PlayerEvening>()
        .view
        .ale
        .player = ale;
}

/// How far it is from one way to look to another, in degrees. `angle_between` goes by the cosine, which says
/// nothing of less than a twentieth of a degree.
fn between(a: Quat, b: Quat) -> f32 {
    let turn = a.inverse() * b;
    (2.0 * turn.xyz().length().atan2(turn.w.abs())).to_degrees()
}

/// The picture of each frame for so many seconds, as it is drawn: how far off it is turned, in
/// degrees, how far the eyes are moved, and how much it turns from one frame to the next.
fn watch(app: &mut App, seconds: f32) -> Vec<(f32, f32, f32)> {
    let mut last: Option<Quat> = None;
    (0..(seconds / FRAME) as usize)
        .map(|_| {
            app.update();
            let mut camera = app
                .world_mut()
                .query_filtered::<&GlobalTransform, With<PlayerCamera>>();
            let (_, turn, at) = camera
                .single(app.world())
                .unwrap()
                .to_scale_rotation_translation();
            let step = last.replace(turn).map_or(0.0, |last| between(last, turn));
            (
                between(before().rotation, turn),
                at.distance(before().translation),
                step,
            )
        })
        .collect()
}

fn most(seen: &[(f32, f32, f32)]) -> (f32, f32, f32) {
    seen.iter().fold((0.0, 0.0, 0.0), |most, now| {
        (most.0.max(now.0), most.1.max(now.1), most.2.max(now.2))
    })
}

/// Nothing moves, as far as the numbers of a picture go.
fn is_still(app: &mut App, seconds: f32) -> bool {
    let (turned, aside, step) = most(&watch(app, seconds));
    turned.max(step) < 1e-4 && aside == 0.0
}

#[test]
fn the_picture_is_still_until_the_ale_is_felt_and_then_sways_softly() {
    let mut app = app(true);
    for sober in [0.0, 0.1, 0.18, 0.2] {
        drink(&mut app, sober);
        assert!(is_still(&mut app, 5.0), "{sober}");
    }
    let mut last = 0.0;
    for (ale, least, at_most) in [(0.3, 0.15, 0.8), (0.5, 0.6, 1.7), (0.9, 1.6, 3.2)] {
        drink(&mut app, ale);
        watch(&mut app, 20.0);
        let (turned, aside, step) = most(&watch(&mut app, 60.0));
        println!(
            "SWAY: {ale}: {turned:.2} degrees, {:.1} cm, {step:.3} a frame",
            aside * 100.0
        );
        assert!(
            (least..at_most).contains(&turned),
            "{ale}: {turned} degrees"
        );
        assert!(turned > last, "{ale}: {turned} is no more than before");
        assert!(aside < 0.06, "{ale}: {aside} m");
        // Two degrees in a second is as fast as it ever goes.
        assert!(step < 2.5 * FRAME, "{ale}: {step} degrees in a frame");
        last = turned;
    }
    // It goes off again, and then the camera is where it was to the last bit.
    drink(&mut app, 0.0);
    watch(&mut app, 40.0);
    assert!(is_still(&mut app, 5.0));
}

/// Nobody else ever sees the camera out of its place, so that nothing of it is saved or added up.
#[test]
fn the_eyes_are_back_in_their_place_for_everybody_else() {
    let mut app = app(true);
    drink(&mut app, 0.8);
    assert!(most(&watch(&mut app, 30.0)).0 > 1.0);
    let seen = &app.world().resource::<Seen>().0;
    assert!(seen.len() > 800);
    assert!(seen.iter().all(|camera| *camera == before()));
}

#[test]
fn it_can_be_turned_off_in_the_middle_of_it() {
    let mut app = app(true);
    drink(&mut app, 0.8);
    watch(&mut app, 20.0);
    app.world_mut()
        .resource_mut::<PersistedConfig>()
        .0
        .evening
        .sway = false;
    assert!(is_still(&mut app, 2.0));
    // Turned on again it comes back over some seconds, and not at once.
    app.world_mut()
        .resource_mut::<PersistedConfig>()
        .0
        .evening
        .sway = true;
    assert!(most(&watch(&mut app, 0.1)).0 < 0.3);
    assert!(most(&watch(&mut app, 30.0)).0 > 1.0);
}

/// A step of the ale is nothing that one sees as a step: every frame is near the last.
#[test]
fn a_pot_more_gives_no_jump() {
    let mut app = app(true);
    for pot in 1..=6 {
        drink(&mut app, 0.16 * f64::from(pot));
        let (_, _, step) = most(&watch(&mut app, 8.0));
        assert!(step < 2.5 * FRAME, "pot {pot}: {step}");
    }
}
