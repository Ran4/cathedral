use super::*;
use crate::{
    city::plan,
    controller::PlayerCamera,
    smart_actors::model::{
        ActorControl, ActorId, ActorSnapshot, MovementInbox, Position, WorldMirror, WorldSnapshot,
    },
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim::{
    WorldClock,
    rooms::{ROOMS_JSON, Rooms},
};

fn yard() -> Crane {
    let plan = plan::load();
    let fixture = plan
        .fixtures
        .iter()
        .find(|f| f.id == "coswald_crane")
        .unwrap();
    let [x, z] = fixture.position;
    Crane::new(Vec3::new(x, 0.0, z), fixture.angle_deg.to_radians())
}

fn morning_plus(minutes: f64) -> WorldClockState {
    let time = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05).at(minutes * 2.5);
    WorldClockState {
        present: true,
        day: time.day,
        fraction: time.fraction,
        office: time.office,
        weekday: time.weekday,
        ..default()
    }
}

#[test]
fn last_step_faces_along_the_planks_and_clears_the_axle() {
    let crane = yard();
    let rooms = Rooms::parse(ROOMS_JSON).unwrap();
    let at = |id: &str| {
        rooms
            .nodes
            .iter()
            .find(|n| n.id == id)
            .unwrap()
            .at
            .as_vec3()
    };
    let post = at("the treadwheel in Coswald's Yard");
    let step = at("treadwheel_step");
    let axle = crane.frame.transform_point(AXLE);
    assert!(post.distance(crane.frame.transform_point(POST)) < 0.001);
    let tangent = (post - step).with_y(0.0).normalize();
    assert!(tangent.dot(crane.frame.rotation * Vec3::X) > 0.999);
    for root in [step, post] {
        let sole = root - Vec3::Y * cathedral_sim::WALK_Y as f32;
        assert!((sole.distance(axle) - TREAD_RADIUS).abs() < 0.005);
        assert!(root.xz().distance(axle.xz()) > 0.32);
    }
}

#[test]
fn a_shift_keeps_its_load_on_the_line_and_takes_the_noon_break() {
    let mut crane = yard();
    let mut strokes = 0;
    let mut previous = 0.0_f32;
    for quarter in 0..=4 * 660 {
        let minute = f64::from(quarter) * 0.25;
        let tread = crane.advance(&morning_plus(minute), true);
        let line = Part::Line.pose(&crane);
        let block = Part::Load.pose(&crane);
        let knot = block.transform_point(Vec3::Y * SLING_TOP);
        assert!(line.transform_point(Vec3::NEG_Y).distance(knot) < 0.0001);
        assert!((crane.angle() - previous).abs() <= LIFT_ANGLE / 48.0 + 1e-5);
        assert!((tread.phase * 4.0 * TREAD_ANGLE - crane.angle()).abs() < 1e-5);
        if minute <= 12.0 {
            strokes += usize::from(crane.groan.is_some());
            if let Some(at) = crane.groan {
                assert_eq!(at, crane.frame.transform_point(AXLE));
            }
        }
        if (300.0..480.0).contains(&minute) {
            assert!(!tread.moving);
            assert_eq!(crane.angle(), LIFT_ANGLE);
            assert!(crane.groan.is_none());
        }
        match quarter {
            0 | 108 | 2640 => assert!((block.translation.y - STONE_LOW).abs() < 1e-5),
            48 | 52 | 1920 => {
                assert!((block.translation.y - STONE_LOW - LIFT_ANGLE * DRUM_RADIUS).abs() < 1e-5)
            }
            24 | 1944 => assert!((tread.phase - STRIDES * 0.5).abs() < 1e-4),
            1204 => assert!(crane.twist.abs() > 0.1),
            _ => {}
        }
        previous = crane.angle();
    }
    assert_eq!(strokes, 5);
}

#[test]
fn an_empty_wheel_waits_under_load_and_never_chases_missed_turns() {
    let mut crane = yard();
    crane.advance(&morning_plus(0.0), false);
    crane.advance(&morning_plus(5.0), false);
    assert_eq!(crane.angle(), 0.0);
    let walking = crane.advance(&morning_plus(6.0), true);
    assert!((crane.angle() - LIFT_ANGLE / 12.0).abs() < 0.001);
    assert!(walking.moving);
    let between_polls = crane.advance(&morning_plus(6.0), true);
    assert!(between_polls.moving);
    assert_eq!(between_polls.phase, walking.phase);
    assert_eq!(crane.groan, None);
    let held = Part::Load.pose(&crane);
    let paused = crane.advance(&morning_plus(11.0), false);
    assert!(!paused.moving);
    assert_eq!(Part::Load.pose(&crane).translation, held.translation);
    assert_ne!(Part::Load.pose(&crane).rotation, held.rotation);
    assert_eq!(crane.groan, None);
    crane.advance(
        &WorldClockState {
            weekday: Weekday::Bellday,
            ..morning_plus(11.5)
        },
        true,
    );
    assert_eq!(crane.angle(), 0.0);
    assert_eq!(crane.groan, None);
}

#[test]
fn the_real_puppet_walks_without_a_movement_sample_and_stops_on_dismount() {
    let crane = yard();
    let post = crane.frame.transform_point(POST);
    let actor = |name: &str, control| ActorSnapshot {
        id: ActorId(name.into()),
        name_for_player: name.into(),
        control,
        position_m: Position::new(post.x, post.y, post.z).unwrap(),
        facing_yaw: -std::f32::consts::FRAC_PI_2 - 0.2,
        appearance: default(),
        resident: None,
        holds: vec![],
        active_gesture: None,
        statuses: vec![],
        pockets: vec![],
    };
    let mut mirror = WorldMirror::default();
    mirror
        .replace_snapshot(WorldSnapshot {
            world_revision: 1,
            player_id: ActorId("player".into()),
            actors: vec![
                actor("b0nll", ActorControl::Llm),
                actor("b6clm", ActorControl::Llm),
                actor("player", ActorControl::Player),
            ],
            items: vec![],
            offers: vec![],
            road_carts: vec![],
            marks: vec![],
            doors: vec![],
        })
        .unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(250),
        ))
        .insert_resource(mirror)
        .insert_resource(crane)
        .init_resource::<MovementInbox>()
        .init_resource::<body::ReflexState>()
        .add_systems(Startup, body::setup_body_assets)
        .add_systems(Update, actors::reconcile_actor_views)
        .add_systems(PostUpdate, body::animate_body_pose);
    install(&mut app);
    app.world_mut().spawn((
        PlayerCamera,
        GlobalTransform::from_translation(post + Vec3::Z * 4.0),
    ));
    let wheel = app
        .world_mut()
        .spawn((Part::Wheel, Transform::default()))
        .id();
    let tick = |app: &mut App, minutes: f64| {
        app.insert_resource(morning_plus(minutes));
        app.update();
    };
    tick(&mut app, 0.0);
    let world = app.world_mut();
    let find = |world: &mut World, name: &str| {
        world
            .query::<(Entity, &ActorId, &body::BodyRig)>()
            .iter(world)
            .find_map(|(e, id, rig)| (id.0 == name).then_some((e, rig.left_thigh, rig.right_thigh)))
            .unwrap()
    };
    let (root, left, right) = find(world, "b0nll");
    let (_, bystander, _) = find(world, "b6clm");
    let read = |app: &App, e| *app.world().get::<Transform>(e).unwrap();
    let start = read(&app, root);
    let witness = read(&app, bystander);
    tick(&mut app, 0.15);
    let stride = read(&app, left).rotation;
    let turn = read(&app, wheel);
    tick(&mut app, 0.45);
    assert!(stride.angle_between(read(&app, left).rotation) > 0.45);
    assert!(stride.angle_between(read(&app, right).rotation) < 0.08);
    assert_ne!(turn, read(&app, wheel));
    assert_eq!(read(&app, root), start);
    assert_eq!(read(&app, bystander), witness);
    let stopped = read(&app, wheel);
    app.world_mut()
        .get_mut::<Transform>(root)
        .unwrap()
        .translation = post + Vec3::X;
    tick(&mut app, 1.0);
    assert_eq!(read(&app, wheel), stopped);
    assert_eq!(read(&app, left).rotation, witness.rotation);
}
