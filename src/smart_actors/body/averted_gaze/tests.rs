use super::*;
use crate::{
    controller::{CollisionWorld, PlayerCamera},
    smart_actors::{
        WorldClockState, actors,
        body::{self, BodyAssets, BodyRig},
        bridge::BridgeCommand,
        local_engine::{self, SaveSettings},
        model::{MotionSample, MovementInbox, Position},
        saving::WorldLoaded,
        sound::PlaySoundEffect,
        speech::PresentSpeech,
    },
    weather::{SmoothedWeather, WorldWeatherState},
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use std::{path::Path, sync::OnceLock, time::Duration};

fn stand(x: f32, z: f32, degrees: f32) -> Transform {
    Transform::from_xyz(x, 0.91, z).with_rotation(Quat::from_rotation_y(degrees.to_radians()))
}

// Pose fixture only. Take the rigs from the shipped seed. No reduced cast
// ever runs a round or hands out a well keeper's job.
fn scene<const N: usize>(poses: [(&str, Transform); N]) -> (App, [Entity; N]) {
    static SEED: OnceLock<sim::WorldSeed> = OnceLock::new();
    let seed = SEED.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap()
    });
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .add_message::<PresentSpeech>()
        .add_message::<PlaySoundEffect>()
        .add_message::<WorldLoaded>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
    let camera = poses[0].1.translation + Vec3::new(0., 0.65, 4.);
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_translation(camera)));
    let cast = poses.map(|(who, pose)| {
        let sheet = seed.character(&sim::ActorId::from_raw(who)).unwrap();
        let id = ActorId(sheet.id.as_str().into());
        let root = app
            .world_mut()
            .spawn((actors::ActorView, id.clone(), pose))
            .id();
        (root, id, sheet.appearance.clone())
    });
    let roots = std::array::from_fn(|i| cast[i].0);
    app.add_systems(
        Startup,
        (
            body::setup_body_assets,
            move |mut commands: Commands, assets: Res<BodyAssets>| {
                for (root, id, look) in &cast {
                    let rig = body::spawn_body(
                        &mut commands,
                        *root,
                        &assets,
                        id,
                        look,
                        &body::crowd_fade(),
                    );
                    commands.entity(*root).insert(rig);
                }
            },
        )
            .chain(),
    )
    .add_systems(
        Update,
        (
            actors::drive_npc_bodies,
            body::track_reflex_signals,
            body::animate_body_pose,
        )
            .chain(),
    );
    (app, roots)
}

fn advance(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

fn pose(app: &App, root: Entity) -> &BodyPoseState {
    app.world().get::<BodyPoseState>(root).unwrap()
}

fn at(app: &App, root: Entity) -> Vec3 {
    app.world().get::<Transform>(root).unwrap().translation
}

// Measure the propagated mesh joint, including the hips, torso and build.
fn face(app: &App, root: Entity) -> Vec3 {
    let head = app.world().get::<BodyRig>(root).unwrap().head;
    *app.world().get::<GlobalTransform>(head).unwrap().forward()
}

fn turned(app: &App, [a, b]: [Entity; 2]) {
    for (me, other) in [(a, b), (b, a)] {
        let away = (at(app, me) - at(app, other)).with_y(0.0).normalize();
        let look = face(app, me);
        assert!(
            look.dot(away) > 0.84 && (0.15..0.34).contains(&look.y),
            "{me:?} should look along {away:?}, chin up, got {look:?}"
        );
    }
}

fn ordinary(app: &App, root: Entity) {
    let state = pose(app, root);
    let rig = app.world().get::<BodyRig>(root).unwrap();
    let mut idle = body::PoseDeltas::default();
    body::apply_idle(&mut idle, 1., state.last_eval, state.seed, state.carriage);
    assert_eq!(state.gaze_blend, 0.);
    assert_eq!(
        app.world().get::<Transform>(rig.head).unwrap().rotation,
        state.rest.head.rotation * idle.head.rotation
    );
}

#[test]
fn four_pairs_turn_outward_in_a_crowd_and_release_both_heads_at_six_metres() {
    let poses = [
        ("e4bln", stand(-1., 0., 0.)),
        ("e2rhs", stand(1., 0., 0.)),
        ("amt4p", stand(2., -1., 90.)),
        ("a2gpk", stand(2., 1., 90.)),
        ("c5tbo", stand(1., 2., 180.)),
        ("c7kbd", stand(-1., 2., 180.)),
        ("bd7hb", stand(-2., 1., -90.)),
        ("b0nll", stand(-2., -1., -90.)),
        ("e3cob", stand(0., 1., 0.)),
    ];
    let (mut app, roots) = scene(poses);
    advance(&mut app, 16);
    for &pair in roots[..8].as_chunks::<2>().0 {
        turned(&app, pair);
    }
    ordinary(&app, roots[8]); // Cobb stands closer than his parents do.
    for (root, (_, original)) in roots.into_iter().zip(poses) {
        let get = |e| *app.world().get::<Transform>(e).unwrap();
        let rig = app.world().get::<BodyRig>(root).unwrap();
        let state = pose(&app, root);
        assert_eq!(get(root), original);
        assert_eq!(get(rig.left_upper_arm), state.rest.left_upper_arm);
        assert_eq!(get(rig.right_upper_arm), state.rest.right_upper_arm);
        assert_eq!(get(rig.left_forearm), state.rest.left_forearm);
        assert_eq!(get(rig.right_forearm), state.rest.right_forearm);
    }
    for separation in [5.999, 6., 6.001] {
        for &[a, b] in roots[..8].as_chunks::<2>().0 {
            let other = at(&app, a) + Vec3::X * separation;
            app.world_mut().get_mut::<Transform>(b).unwrap().translation = other;
        }
        advance(&mut app, 8);
        for &root in &roots[..8] {
            if separation < 6. {
                assert_eq!(pose(&app, root).gaze_blend, 1.);
            } else {
                ordinary(&app, root);
            }
        }
    }
}

#[test]
fn a_head_on_pass_uses_the_neck_limit_and_releases_a_missing_partner() {
    let (mut app, [a, b]) = scene([
        ("e4bln", stand(0., 1., 0.)),
        ("e2rhs", stand(0., -1., 180.)),
    ]);
    advance(&mut app, 16);
    for dx in [-0.01, 0.01, -0.02] {
        app.world_mut()
            .get_mut::<Transform>(b)
            .unwrap()
            .translation
            .x = dx;
        advance(&mut app, 4);
        for root in [a, b] {
            let look = face(&app, root);
            let ahead = app.world().get::<Transform>(root).unwrap().forward();
            let yaw = ahead.dot(look.with_y(0.).normalize()).acos().to_degrees();
            assert!((68.0..72.0).contains(&yaw) && look.y > 0.15, "{look:?}");
        }
        assert!(face(&app, a).x < -0.85 && face(&app, b).x > 0.85);
    }
    // Same bearing is undefined when stacked. The cutoff itself is 3D.
    for offset in [Vec3::ZERO, Vec3::Y, Vec3::new(5., 4., 0.)] {
        let position = at(&app, a) + offset;
        app.world_mut().get_mut::<Transform>(b).unwrap().translation = position;
        advance(&mut app, 8);
        ordinary(&app, a);
        ordinary(&app, b);
    }
    // Both can now look exactly away. A fixed side glance, even one that
    // picked the right sides above, would miss both bearings by 25 degrees.
    *app.world_mut().get_mut::<Transform>(b).unwrap() = stand(2., 3., 180.);
    advance(&mut app, 16);
    turned(&app, [a, b]);
    for (me, other) in [(a, b), (b, a)] {
        let away = (at(&app, me) - at(&app, other)).normalize();
        assert!(face(&app, me).with_y(0.).normalize().dot(away) > 0.995);
    }
    // At the edge of the pose budget, the nearer head still has a
    // partner. Observing the farther root must not promote it to Tier A.
    let world = app.world_mut();
    world
        .query_filtered::<&mut Transform, With<PlayerCamera>>()
        .single_mut(world)
        .unwrap()
        .translation = Vec3::new(1. - body::TIER_A_DISTANCE_M, 1.56, 1.);
    advance(&mut app, 8);
    assert_eq!(pose(&app, a).gaze_blend, 1.);
    assert_eq!(pose(&app, b).gaze_blend, 0.);
    app.world_mut().despawn(b);
    advance(&mut app, 8);
    ordinary(&app, a);
}

#[test]
fn walkers_use_the_interpolated_roots_and_follow_a_change_of_sides() {
    // Two 20 Hz motion streams walking past each other at 1.4 m/s.
    let (mut app, [a, b]) = scene([
        ("amt4p", stand(-1.75, -0.4, -90.)),
        ("a2gpk", stand(1.75, 0.4, 90.)),
    ]);
    for seq in 1..=68 {
        let x = -1.75 + 0.07 * seq as f32;
        for (id, sign) in [("amt4p", 1.), ("a2gpk", -1.)] {
            app.world_mut().resource_mut::<MovementInbox>().0.insert(
                ActorId(id.into()),
                MotionSample {
                    position: Vec3::new(x * sign, 0.91, -0.4 * sign),
                    facing_yaw: -sign * std::f32::consts::FRAC_PI_2,
                    speed: 1.4,
                    gait_phase: seq as f32 * 0.06,
                    seq,
                    ..default()
                },
            );
        }
        app.update();
        if seq == 18 {
            assert!(pose(&app, a).walk_blend > 0.9 && pose(&app, b).walk_blend > 0.9);
            assert!(at(&app, a).x < at(&app, b).x);
            assert!(face(&app, a).z < -0.85 && face(&app, b).z > 0.85);
            assert!(face(&app, a).y > 0.15 && face(&app, b).y > 0.15);
        }
        if seq == 55 {
            assert!(at(&app, a).x > at(&app, b).x);
            turned(&app, [a, b]);
        }
    }
    // The last samples are 6.07 m apart, the visible bodies still 5.93 m.
    assert!(at(&app, a).distance(at(&app, b)) < 6.);
    assert_eq!(pose(&app, a).gaze_blend, 1.);
    assert_eq!(pose(&app, b).gaze_blend, 1.);
    advance(&mut app, 16);
    assert!(at(&app, a).distance(at(&app, b)) > 6.);
    ordinary(&app, a);
    ordinary(&app, b);
}

#[test]
fn either_voice_frees_both_heads_until_the_last_line_ends() {
    let (mut app, [a, b, cobb]) = scene([
        ("e4bln", stand(-1., 0., 0.)),
        ("e2rhs", stand(1., 0., 0.)),
        ("e3cob", stand(0., -3., 0.)),
    ]);
    let say = |app: &mut App, seq, actor, target: Option<Entity>| {
        let id = |e| app.world().get::<ActorId>(e).unwrap().clone();
        let line = PresentSpeech {
            event_seq: seq,
            event_id: format!("line-{seq}"),
            speaker_id: id(actor),
            speaker_label: id(actor).0,
            target_id: target.map(id),
            text: "Good day.".into(),
            speaker_position: at(app, actor),
            recipient_count: 2,
            expect_audio: false,
        };
        app.world_mut().write_message(line);
    };
    advance(&mut app, 16);
    say(&mut app, 1, cobb, None);
    advance(&mut app, 22);
    turned(&app, [a, b]);
    advance(&mut app, 48);
    say(&mut app, 2, a, Some(b));
    advance(&mut app, 16);
    assert!(face(&app, a).x > 0.85 && face(&app, b).x < -0.85);
    assert_eq!(pose(&app, a).talk_blend, 1.);
    say(&mut app, 3, b, None);
    // His line has expired. She still speaks, with no named addressee.
    advance(&mut app, 54);
    assert_eq!(pose(&app, a).talk_blend, 0.);
    assert_eq!(pose(&app, b).talk_blend, 1.);
    assert!(face(&app, a).x > 0.85);
    assert_eq!(pose(&app, b).gaze_blend, 0.);
    advance(&mut app, 24);
    turned(&app, [a, b]);
    say(&mut app, 4, b, Some(cobb));
    advance(&mut app, 16);
    assert!(face(&app, b).dot((at(&app, cobb) - at(&app, b)).normalize()) > 0.96);
    assert!(face(&app, a).x > 0.85);
    advance(&mut app, 60);
    turned(&app, [a, b]);
}

#[test]
fn on_separation_the_normal_offer_and_sound_targets_return() {
    let (mut app, [a, b]) = scene([("c5tbo", stand(-1., 0., 0.)), ("c7kbd", stand(1., 0., 0.))]);
    advance(&mut app, 16);
    let world = app.world_mut();
    world
        .get_mut::<BodyPoseState>(a)
        .unwrap()
        .set_hand_activity(None, Some(Vec3::new(4., 1., -2.)));
    world.write_message(PlaySoundEffect {
        sound_id: "coin_clink".into(),
        position: Vec3::new(0., 1.51, -2.),
        audible_distance: 12.,
    });
    advance(&mut app, 12);
    turned(&app, [a, b]);
    assert_eq!(pose(&app, a).offer_blend, 1.);
    *app.world_mut().get_mut::<Transform>(b).unwrap() = stand(5., 0., 0.);
    advance(&mut app, 16);
    assert!(face(&app, a).x > 0.85 && face(&app, b).x < -0.85);
}

// Use the game's own opening, with all keepers and the shipped case, for
// the identity, round and weather checks. No player slot is opened or saved.
fn bellday() -> local_engine::LocalEngine {
    let mut defaults: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    defaults.smart_actors.fake_backend = true;
    defaults.smart_actors.tts_backend = "off".into();
    defaults.smart_actors.clock.start_day = 0;
    defaults.weather.mode = "clear".into();
    let (handle, _events, _guard, mut engine) = local_engine::spawn(
        &defaults.smart_actors,
        &defaults.weather,
        &SaveSettings {
            dir: std::env::temp_dir().join(format!("averted-gaze-{}", std::process::id())),
            boot_slot: None,
        },
    );
    handle
        .try_send(BridgeCommand::Hello {
            position_m: Position::new(0., 0.91, 95.).unwrap(),
            spatial_seq: 0,
        })
        .unwrap();
    engine.pump(0.);
    engine
}

#[test]
fn the_eight_named_people_have_their_own_bellday_legs_in_the_full_city() {
    let engine = bellday();
    let world = engine.world().unwrap();
    let round = engine.round().unwrap();
    let time = world.current_time.unwrap();
    assert_eq!(
        (time.weekday, time.office),
        (sim::Weekday::Bellday, sim::Office::Dayspring)
    );
    let keepers: std::collections::BTreeSet<_> = round
        .sources()
        .iter()
        .map(|well| well.keeper.clone().unwrap())
        .collect();
    assert_eq!(keepers.len(), 9);
    let names = [
        ["Warin Bluehand", "Rohese Skell"],
        ["Dunstan Pike", "Gile Pike"],
        ["Tobin Crake", "Rohese Sparr"],
        ["Dunstan Hobbe", "Noll Limeburn"],
    ];
    for (pair, names) in PAIRS.into_iter().zip(names) {
        let [a, b] = pair.map(|id| &world.characters[&sim::ActorId::from_raw(id)]);
        assert_eq!([a.name(), b.name()], names);
        assert!(a.knows().contains(b.id()) && b.knows().contains(a.id()));
        for actor in [a, b] {
            assert!(world.is_present(actor.id()));
            assert!(!keepers.contains(actor.id()));
            assert_eq!(round.leads_of(actor.id(), time)[0].label, "The Lanthorn");
        }
    }
}

#[test]
fn meeting_interrupts_the_real_weather_glance_without_a_late_replay() {
    // Change only the renderer positions. The full opening supplies the
    // settled actors and the Wickmarket boundary to the weather system.
    let (mut app, [a, b]) = scene([
        ("e4bln", stand(-13.125, 249.875, 0.)),
        ("e2rhs", stand(-6.125, 249.875, 0.)),
    ]);
    app.insert_non_send(bellday())
        .init_resource::<CollisionWorld>()
        .insert_resource(WorldClockState {
            present: true,
            ..default()
        })
        .insert_resource(WorldWeatherState {
            present: true,
            ..default()
        })
        .init_resource::<SmoothedWeather>();
    body::hammer_weather::install(&mut app);
    advance(&mut app, 3);
    let world = app.world_mut();
    world.resource_mut::<WorldClockState>().fraction += 1. / 1440.;
    let mut sky = world.resource_mut::<SmoothedWeather>();
    sky.cloud_cover = 0.8;
    sky.wind = Vec2::Y;
    advance(&mut app, 20);
    assert!(
        face(&app, a).y > 0.35,
        "a distant partner leaves the sky free"
    );
    app.world_mut()
        .get_mut::<Transform>(b)
        .unwrap()
        .translation
        .x = -11.125;
    advance(&mut app, 16);
    turned(&app, [a, b]);
    advance(&mut app, 26);
    turned(&app, [a, b]);
    app.world_mut()
        .get_mut::<Transform>(b)
        .unwrap()
        .translation
        .x = -6.125;
    advance(&mut app, 9);
    ordinary(&app, a);
    ordinary(&app, b);
}
