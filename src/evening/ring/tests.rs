use std::time::Duration;

use bevy::{ecs::system::RunSystemOnce, math::DVec3, time::TimeUpdateStrategy};
use cathedral_sim::{ActorId, evening::ring, music::Tune};

use super::*;
use crate::evening::is_up;

const FRAME: f64 = 1.0 / 60.0;
const MIDDLE: DVec3 = DVec3::new(-242.0, 1.03, -329.0);

/// Six of them and the player, who is the third.
fn ring_of_seven(dance: Option<(Tune, f64)>) -> Hands {
    let people = (0..7).map(|k| (ActorId::from_raw(format!("p{k}")), TAU * f64::from(k) / 7.0));
    Hands {
        middle: MIDDLE,
        radius: 1.38,
        turn: 0.4,
        per_m: 1.0 / 1.38,
        deep: 0.97,
        dance,
        cut: None,
        people: people.collect(),
    }
}

/// Somebody who stands by the ring and looks along it. The engine is played by the test.
fn by_the_ring() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(FRAME)))
        .init_resource::<PlayerEvening>()
        .init_resource::<NowPlaying>()
        .init_resource::<Along>()
        .add_message::<Press>()
        .add_systems(Update, go_along);
    let at = (MIDDLE + DVec3::new(0.6, 0.0, 2.9)).as_vec3();
    app.world_mut().spawn((
        PlayerController::default(),
        Transform::from_translation(at),
        PhysicalPosition {
            previous: at,
            current: at,
        },
    ));
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0.0, EYE_OFFSET, 0.0)));
    app.update();
    app
}

fn says(app: &mut App, hands: Option<Hands>, player: Option<usize>) {
    let mut evening = app.world_mut().resource_mut::<PlayerEvening>();
    evening.view.ring = ring::View {
        ring: hands,
        player,
        ..default()
    };
}

/// Where the body and the eyes are, and which way they look.
fn stands(app: &mut App) -> (Vec3, Vec3, f32) {
    let world = app.world_mut();
    let mut bodies = world.query::<(&Transform, &PhysicalPosition, &PlayerController)>();
    let (body, physical, controller) = bodies.single(world).unwrap();
    assert!(physical.current.xz().distance(body.translation.xz()) < 1e-4);
    let (body, yaw) = (*body, controller.yaw());
    let mut cameras = world.query_filtered::<&Transform, With<PlayerCamera>>();
    let eye = cameras.single(world).unwrap();
    // They never tilt.
    assert!((body.rotation * eye.rotation * Vec3::X).y.abs() < 1e-4);
    (body.translation, body.transform_point(eye.translation), yaw)
}

/// How far the face is from the middle of the floor, in radians.
fn off_the_middle(at: Vec3, yaw: f32) -> f32 {
    let way = (MIDDLE.as_vec3() - at).xz().normalize();
    let looks = (Quat::from_rotation_y(yaw) * Vec3::NEG_Z).xz();
    looks.angle_to(way).abs()
}

/// Through a whole dance to each tune the player is where the ring has them, the eyes go with it
/// without a jump, and the face follows so slowly that nobody feels sick.
#[test]
fn the_player_goes_round_with_the_ring() {
    for tune in cathedral_sim::evening::ring::dances::TUNES {
        let mut app = by_the_ring();
        says(&mut app, Some(ring_of_seven(None)), Some(2));
        assert!(!app.world_mut().run_system_once(is_up).unwrap());
        let (_, mut eye, mut yaw) = stands(&mut app);
        let mut fastest = [0.0_f32; 2];
        let mut began = 0.0;
        for frame in 0..(90.0 / FRAME) as usize {
            if frame == (4.0 / FRAME) as usize {
                began = app.world().resource::<Time>().elapsed_secs_f64();
                says(&mut app, Some(ring_of_seven(Some((tune, began)))), Some(2));
            }
            app.update();
            let now = app.world().resource::<Time>().elapsed_secs_f64();
            let (body, sees, looks) = stands(&mut app);
            let moved = eye.distance(sees) / FRAME as f32;
            let turned = turn(yaw, looks).abs() / FRAME as f32;
            assert!(moved < 3.0, "{tune:?}: the eyes go {moved} m/s at {now}");
            (eye, yaw) = (sees, looks);
            if frame < (3.0 / FRAME) as usize {
                continue;
            }
            fastest = [fastest[0].max(moved), fastest[1].max(turned)];
            let hands = ring_of_seven((began > 0.0).then_some((tune, began)));
            let (angle, out) = place_in(&hands, 2, now);
            let wanted = MIDDLE + DVec3::new(angle.cos() * out, 0.0, angle.sin() * out);
            let far = body.as_dvec3().distance(wanted);
            assert!(far < 0.03, "{tune:?}: {far} m from the place at {now}");
            let off = off_the_middle(body, looks);
            assert!(off < 0.6, "{tune:?}: the face is {off} rad off at {now}");
        }
        println!("{tune:?}: the eyes go {:.2} m/s and turn {:.2} rad/s", fastest[0], fastest[1]);
        assert!(fastest[1] < 0.51, "{tune:?}: {} rad/s", fastest[1]);
    }
}

/// Somebody lets go and the others close up: nobody is thrown to another place.
#[test]
fn the_ring_closes_up_softly() {
    let mut app = by_the_ring();
    let dance = Some((Tune::TheButchersOx, 0.0));
    says(&mut app, Some(ring_of_seven(dance)), Some(2));
    for _ in 0..240 {
        app.update();
    }
    let mut six = ring_of_seven(dance);
    six.people.remove(0);
    for (k, (_, angle)) in six.people.iter_mut().enumerate() {
        *angle = 0.5 + TAU * k as f64 / 6.0;
    }
    six.radius = 1.2;
    says(&mut app, Some(six.clone()), Some(1));
    let (mut was, ..) = stands(&mut app);
    for _ in 0..180 {
        app.update();
        let (now, ..) = stands(&mut app);
        let speed = was.distance(now) / FRAME as f32;
        assert!(speed < 3.0, "{speed} m/s");
        was = now;
    }
    let now = app.world().resource::<Time>().elapsed_secs_f64();
    let (angle, out) = place_in(&six, 1, now);
    let wanted = MIDDLE + DVec3::new(angle.cos() * out, 0.0, angle.sin() * out);
    assert!(was.as_dvec3().distance(wanted) < 0.05);
}

/// A stamp is felt in the knees, and whoever lets go stands a step behind the others, on their feet and
/// looking the same way.
#[test]
fn a_stamp_and_a_step_back() {
    let mut app = by_the_ring();
    says(&mut app, Some(ring_of_seven(None)), Some(2));
    for _ in 0..240 {
        app.update();
    }
    let high = stands(&mut app).1.y;
    app.world_mut().write_message(Press(EveningAct::Ring(Act::Stamp)));
    let mut low = high;
    for _ in 0..30 {
        app.update();
        low = low.min(stands(&mut app).1.y);
    }
    assert!((high - low - STAMP_M).abs() < 0.004, "{}", high - low);
    assert!((stands(&mut app).1.y - high).abs() < 1e-4);

    let (body, _, yaw) = stands(&mut app);
    says(&mut app, Some(ring_of_seven(None)), None);
    assert!(app.world_mut().run_system_once(is_up).unwrap());
    for _ in 0..90 {
        app.update();
    }
    let (after, eye, looks) = stands(&mut app);
    let back = (after - body).xz().length();
    assert!((back - BACK_M).abs() < 0.01, "{back}");
    let middle = MIDDLE.as_vec3();
    assert!(after.xz().distance(middle.xz()) > body.xz().distance(middle.xz()) + 0.75);
    assert_eq!(looks, yaw);
    assert!((eye.y - after.y - EYE_OFFSET).abs() < 1e-5);
}
