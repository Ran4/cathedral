use super::*;
use crate::{
    controller::{CollisionWorld, PlayerCamera},
    smart_actors::{
        WorldClockState, actors,
        body::{self, BodyAssets, BodyRig},
        bridge::BridgeCommand,
        local_engine::{self, SaveSettings},
        model::{MotionSample, MovementInbox, Position, WorldMirror, WorldSnapshot},
        saving::WorldLoaded,
        sound::PlaySoundEffect,
        speech::PresentSpeech,
    },
    weather::{SmoothedWeather, WorldWeatherState},
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use std::{path::Path, sync::OnceLock, time::Duration};

/// Everybody else goes to a place of their own at the Lanthorn. The places of these eight
/// are reckoned from its street node, so the sim has to send them there.
#[test]
fn the_sim_knows_the_same_eight_visitors() {
    let mut drawn: Vec<&str> = PAIRS.iter().flatten().map(|(id, ..)| *id).collect();
    let mut sent = sim::round::standing::LANTHORN_VISITORS.to_vec();
    drawn.sort_unstable();
    sent.sort_unstable();
    assert_eq!(drawn, sent);
}

fn stand(x: f32, z: f32, degrees: f32) -> Transform {
    Transform::from_xyz(x, 0.91, z).with_rotation(Quat::from_rotation_y(degrees.to_radians()))
}

fn presentation() -> App {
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
    app.add_systems(
        Update,
        (
            actors::drive_npc_bodies,
            body::track_reflex_signals,
            body::animate_body_pose,
        )
            .chain(),
    );
    app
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
    let mut app = presentation();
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
        let ease = state.resting_pose();
        for (joint, delta, rest) in [
            (
                rig.left_upper_arm,
                ease.left_upper_arm,
                state.rest.left_upper_arm,
            ),
            (
                rig.right_upper_arm,
                ease.right_upper_arm,
                state.rest.right_upper_arm,
            ),
            (
                rig.left_forearm,
                ease.left_forearm,
                state.rest.left_forearm,
            ),
            (
                rig.right_forearm,
                ease.right_forearm,
                state.rest.right_forearm,
            ),
        ] {
            assert_eq!(get(joint), delta.over(&rest));
        }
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
        let [a, b] = pair.map(|(id, ..)| &world.characters[&sim::ActorId::from_raw(id)]);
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
fn only_the_eight_visitors_clear_the_lanthorn_corner() {
    let node = Vec3::new(LANTHORN.x, sim::WALK_Y as f32, LANTHORN.y);
    for who in ["e3cob", "p004e", "player"] {
        assert_eq!(clear_lanthorn(&ActorId(who.into()), node), node);
    }
    for (who, spot, _) in PAIRS.into_iter().flatten() {
        let id = ActorId(who.into());
        assert!(clear_lanthorn(&id, node).xz().distance(spot) < 1e-5);
        for clear in [
            Vec3::new(-46., node.y, -4.5),
            Vec3::new(-42., node.y, -4.5),
            Vec3::new(-46., node.y, -9.),
            node - Vec3::X * 6.,
            node + Vec3::Y,
        ] {
            assert_eq!(clear_lanthorn(&id, clear), clear);
        }
    }
}

const STREET: Vec3 = Vec3::new(-50., 1.65, -2.);

// Keep the full Bellday engine intact. Pose its eight *views* at the
// shared node with the incoming bearing seen in the departure checkpoint.
fn lanthorn(city: &sim::World, warin: Vec3) -> (App, [[Entity; 2]; 4]) {
    let nav = city.nav.as_ref().unwrap();
    let goal = nav
        .node_point(nav.place("The Lanthorn").unwrap().node)
        .as_vec3();
    assert_eq!(goal.xz(), LANTHORN);
    let mut snapshot =
        WorldSnapshot::from(&city.public_snapshot(&sim::ActorId::from_raw("player")));
    snapshot
        .actors
        .retain(|a| a.id.0 == "player" || member(&a.id).is_some());
    snapshot
        .items
        .retain(|item| snapshot.actors.iter().any(|a| a.holds.contains(&item.id)));
    for actor in &mut snapshot.actors {
        if member(&actor.id).is_some() {
            actor.position_m =
                Position::try_from(if actor.id.0 == "e4bln" { warin } else { goal }).unwrap();
            actor.facing_yaw = -75_f32.to_radians();
        }
    }
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(snapshot).unwrap();
    let mut app = presentation();
    app.insert_resource(mirror)
        .init_asset::<bevy::light::atmosphere::ScatteringMedium>()
        .init_resource::<CollisionWorld>()
        .add_plugins(crate::scene::CathedralPlugin)
        .add_systems(Startup, body::setup_body_assets)
        .add_systems(
            Update,
            actors::reconcile_actor_views.before(actors::drive_npc_bodies),
        );
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_translation(STREET)));
    advance(&mut app, 16);
    let world = app.world_mut();
    let mut roots = world.query_filtered::<(Entity, &ActorId), With<actors::ActorView>>();
    let pairs = PAIRS
        .map(|pair| pair.map(|(who, ..)| roots.iter(world).find(|(_, id)| id.0 == who).unwrap().0));
    (app, pairs)
}

fn facing_away_within_reach(app: &App, [a, b]: [Entity; 2]) {
    for (me, other) in [(a, b), (b, a)] {
        let away = (at(app, me) - at(app, other)).with_y(0.).normalize();
        let root = app.world().get::<Transform>(me).unwrap();
        let look = face(app, me);
        let angle = |v: Vec3| v.with_y(0.).angle_between(away).to_degrees();
        let best = (angle(*root.forward()) - 70.).max(0.);
        assert!(
            (angle(look) - best).abs() < 4. && (0.15..0.34).contains(&look.y),
            "{me:?} should look within {best} degrees of {away:?}, got {look:?}"
        );
    }
}

#[test]
fn all_eight_stands_clear_the_masonry_and_keep_both_anchors() {
    let engine = bellday();
    let city = engine.world().unwrap();
    let nav = city.nav.as_ref().unwrap();
    let node = nav
        .node_point(nav.place("The Lanthorn").unwrap().node)
        .as_vec3();
    let (mut app, pairs) = lanthorn(city, node);
    let walls = app.world().resource::<CollisionWorld>();
    assert!(walls.contains_point(node));
    let mut occupied = Vec::new();
    for pair in pairs {
        facing_away_within_reach(&app, pair);
        for root in pair {
            let world = app.world();
            let id = world.get::<ActorId>(root).unwrap();
            let source = world.resource::<WorldMirror>().actor(id).unwrap();
            assert_eq!(Vec3::from(source.position_m), node);
            assert_eq!(
                world.get::<Transform>(root).unwrap().rotation,
                Quat::from_rotation_y(source.facing_yaw)
            );
            assert_eq!(
                world.get::<Name>(root).unwrap().as_str(),
                format!("Smart actor: {}", source.name_for_player)
            );
            let p = at(&app, root);
            assert_eq!(p.y, node.y);
            assert!(p.distance(node) < 4. && nav.is_walkable(p.x as f64, p.z as f64));
            for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                assert!(
                    !walls.contains_point(p + dir * 0.35),
                    "{id:?} against stone"
                );
            }
            let head = world.get::<BodyRig>(root).unwrap().head;
            let sight = world.get::<GlobalTransform>(head).unwrap().translation() - STREET;
            assert!(
                walls
                    .nearest_ray_hit(STREET, sight, sight.length())
                    .is_none()
            );
            assert!(
                occupied.iter().all(|&(_, other)| p.distance(other) > 0.8),
                "{id:?} at {p:?}"
            );
            occupied.push((root, p));
        }
    }
    // Cold refresh of an arrived walker must not apply the offset twice.
    app.world_mut().resource_mut::<WorldMirror>().set_changed();
    app.update();
    let world = app.world_mut();
    let mut anchors = world.query_filtered::<(&ChildOf, &GlobalTransform),
        Or<(With<actors::NameAnchor>, With<actors::SpeechAnchor>)>>();
    for (root, p) in occupied {
        assert_eq!(world.get::<Transform>(root).unwrap().translation, p);
        let mut count = 0;
        for (parent, anchor) in anchors.iter(world) {
            if parent.parent() == root {
                assert_eq!(anchor.translation().xz(), p.xz());
                count += 1;
            }
        }
        assert_eq!(count, 2);
    }
}

/// The node of the streets nearest to where Warin has three edges left on the way from the well. It
/// has another number after every bake.
fn on_the_way_from_the_well(nav: &sim::NavData) -> usize {
    let place = sim::Vec3::new(-54.446, sim::WALK_Y, -3.946);
    let far = |node: usize| nav.node_point(node).distance(place);
    (0..nav.node_count())
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))
        .unwrap()
}

#[test]
fn the_last_steps_in_and_out_keep_moving_and_both_heads_release() {
    let engine = bellday();
    let city = engine.world().unwrap();
    let nav = city.nav.as_ref().unwrap();
    let node = nav.place("The Lanthorn").unwrap().node;
    // The last three edges and lane fraction from Warin's return from
    // the well. Sample this pavement in both directions at 20 Hz.
    let route = |a, b| nav.offset_route(&nav.route_nodes(a, b).unwrap(), 0.143454316);
    let well = on_the_way_from_the_well(nav);
    let incoming = route(well, node);
    let outgoing = route(node, well);
    let (mut app, pairs) = lanthorn(city, incoming[0].as_vec3());
    // Render twice per movement tick to catch a snap between samples.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        25,
    )));
    let [warin, rohese] = pairs[0];
    ordinary(&app, warin);
    ordinary(&app, rohese);
    let id = ActorId("e4bln".into());
    let mut seq = 0;
    let mut last = at(&app, warin);
    let stride = sim::WALK_SPEED_MPS * sim::MOVEMENT_TICK_SECONDS;
    for (path, sign) in [(incoming, 1.), (outgoing, -1.)] {
        let mut previous = path[0].as_vec3();
        let mut gait_phase = 0.;
        for leg in path.windows(2) {
            let dir = leg[1] - leg[0];
            let steps = (dir.length() / stride).ceil() as usize;
            for step in 1..=steps {
                let raw = leg[0].move_towards(leg[1], step as f64 * stride).as_vec3();
                let distance = raw.distance(previous);
                gait_phase += distance * 0.67;
                seq += 1;
                app.world_mut().resource_mut::<MovementInbox>().0.insert(
                    id.clone(),
                    MotionSample {
                        position: raw,
                        facing_yaw: (-dir.x).atan2(-dir.z) as f32,
                        speed: distance / sim::MOVEMENT_TICK_SECONDS as f32,
                        gait_phase,
                        seq,
                        ..default()
                    },
                );
                app.update();
                // At the start of this tick we see the preceding sample.
                let p = at(&app, warin);
                assert!(p.distance(clear_lanthorn(&id, previous)) < 1e-4);
                assert!(
                    p.distance(last) < 0.17 && (p.x - last.x) * sign >= -1e-5,
                    "jump or reversal from {last:?} to {p:?} at {raw:?}"
                );
                assert!(nav.segment_walkable_exact(last.as_dvec3(), p.as_dvec3()));
                assert!(
                    !app.world()
                        .resource::<CollisionWorld>()
                        .contains_point(p - Vec3::Z * 0.35)
                );
                for other in pairs.into_iter().flatten().filter(|&e| e != warin) {
                    assert!(p.distance(at(&app, other)) > 0.8);
                }
                assert_eq!(app.world().resource::<MovementInbox>().0[&id].position, raw);
                app.update();
                let halfway = p.lerp(clear_lanthorn(&id, raw), 0.5);
                assert!(at(&app, warin).distance(halfway) < 1e-4);
                last = p;
                previous = raw;
            }
        }
        advance(&mut app, 32);
        assert!(last.distance(at(&app, warin)) < 0.17);
        last = at(&app, warin);
        if sign > 0. {
            assert!((1.9..2.2).contains(&last.distance(at(&app, rohese))));
            // A restore at this same destination must not snap him back
            // into the wall or begin a new sweep from inside it.
            app.world_mut().write_message(WorldLoaded);
            app.update();
            assert_eq!(at(&app, warin), last);
            facing_away_within_reach(&app, [warin, rohese]);
        } else {
            assert_eq!(last, previous);
            assert!(last.distance(at(&app, rohese)) > RANGE_M);
            ordinary(&app, warin);
            ordinary(&app, rohese);
        }
    }
}

#[test]
fn every_visitor_can_pass_the_seven_occupied_stands() {
    let engine = bellday();
    let city = engine.world().unwrap();
    let nav = city.nav.as_ref().unwrap();
    let node = nav.place("The Lanthorn").unwrap().node;
    let route = nav.route_nodes(node, on_the_way_from_the_well(nav));
    let lane = nav.offset_route(&route.unwrap(), 0.);
    let (app, pairs) = lanthorn(city, lane[0].as_vec3());
    let walls = app.world().resource::<CollisionWorld>();
    let legs = &lane[..3];
    let mut walk = Vec::new();
    for leg in legs.windows(2) {
        let stride = sim::WALK_SPEED_MPS * sim::MOVEMENT_TICK_SECONDS;
        let n = (leg[0].distance(leg[1]) / stride).ceil() as usize;
        for i in 1..=n {
            walk.push(leg[0].move_towards(leg[1], i as f64 * stride).as_vec3());
        }
    }

    for actor in pairs.into_iter().flatten() {
        let id = app.world().get::<ActorId>(actor).unwrap();
        let start = at(&app, actor);
        let mut previous = start;
        // Approach as well as departure. Check inside each interpolation
        // interval, including the turns and the handoff to the actual lane.
        for &raw in walk.iter().chain(walk.iter().rev()) {
            let p = clear_lanthorn(id, raw);
            assert!(previous.distance(p) < 0.17, "{id:?} jumped at {raw:?}");
            assert!(nav.segment_walkable_exact(previous.as_dvec3(), p.as_dvec3()));
            if raw.distance(lane[0].as_vec3()) >= LAST_STEPS {
                assert_eq!(p, raw);
            }
            for q in [previous.lerp(p, 0.5), p] {
                assert_eq!(q.y, start.y);
                for direction in [Vec3::X, Vec3::NEG_Z] {
                    assert!(
                        !walls.contains_point(q + direction * 0.35),
                        "{id:?} at {q:?}"
                    );
                }
                for other in pairs.into_iter().flatten().filter(|&e| e != actor) {
                    let there = at(&app, other);
                    assert!(
                        q.distance(there) > 0.60,
                        "{id:?} at {q:?} through {there:?}"
                    );
                }
            }
            previous = p;
        }
        assert!(start.distance(previous) < 0.17);
    }
}

#[test]
fn staggered_steps_keep_the_four_pairs_apart_on_the_way_in_and_out() {
    let engine = bellday();
    let city = engine.world().unwrap();
    let nav = city.nav.as_ref().unwrap();
    let node = nav
        .node_point(nav.place("The Lanthorn").unwrap().node)
        .as_vec3();
    let p = |x, z| Vec3::new(x, node.y, z);
    // Engine samples (XZ) in PAIRS order from the unmodified full-city
    // Bellday trace, ambient-066-075-20261218-01. At 12:00:16 Hobbe was
    // 1.95 m along the edge, both Pikes 0.45 m and Limeburn still at the
    // corner. The first column counts elapsed 20 Hz ticks.
    #[rustfmt::skip]
    let samples = [
        (0, [p(-50.8052, -5.3304), node, node, node, node, node, node, node]),
        (33, [
            p(-54.0577, -4.3214), node, p(-44.8099, -6.5093), p(-44.8099, -6.5093),
            node, node, p(-46.2595, -6.1238), node,
        ]),
        (44, [
            p(-58.2735, -3.1872), node, p(-49.8991, -4.9815), p(-50.1579, -5.6547),
            p(-46.5453, -6.0534), node, p(-51.4676, -4.7418), p(-47.7748, -5.7177),
        ]),
        (28, [
            p(-61.0341, -2.3652), p(-45.8464, -6.2167), p(-52.3240, -5.1499), p(-53.0025, -5.3148),
            p(-49.6981, -5.6472), p(-46.9635, -5.6502), p(-54.0772, -3.9955), p(-50.5908, -5.7032),
        ]),
        (30, [
            p(-63.9134, -1.7337), p(-47.9269, -5.7850), p(-54.6704, -4.6608), p(-55.8199, -4.4846),
            p(-52.3813, -4.2955), p(-50.1280, -5.7413), p(-56.7307, -3.1002), p(-53.3539, -4.8458),
        ]),
        (46, [
            p(-68.0330, -0.2367), p(-51.7070, -5.2740), p(-58.7602, -3.6994), p(-60.0984, -2.9089),
            p(-56.6881, -3.0981), p(-54.2570, -5.4877), p(-60.9830, -2.1474), p(-57.2670, -3.8721),
        ]),
    ];
    // Exercise the real renderer between observations, without running a
    // second simulation on a reduced cast. Interpolate the missing ticks,
    // starting each first step at the briskest speed the crowd permits.
    let stride = ((sim::WALK_SPEED_MPS + sim::AVOID_PUSH_MPS) * sim::MOVEMENT_TICK_SECONDS) as f32;
    let mut ticks = vec![samples[0].1];
    for window in samples.windows(2) {
        let [(_, start), (count, end)] = [window[0], window[1]];
        for tick in 1..=count {
            ticks.push(std::array::from_fn(|i| {
                let t = if start[i] == node && end[i] != node {
                    (1. - (count - tick) as f32 * stride / start[i].distance(end[i])).max(0.)
                } else {
                    tick as f32 / count as f32
                };
                start[i].lerp(end[i], t)
            }));
        }
    }

    let (mut app, pairs) = lanthorn(city, ticks[0][0]);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        25,
    )));
    let roots: [_; 8] = std::array::from_fn(|i| pairs[i / 2][i % 2]);
    let ids = roots.map(|e| app.world().get::<ActorId>(e).unwrap().clone());
    let mut last = ticks[0];
    let mut previous_raw = last;
    let mut previous = roots.map(|e| at(&app, e));
    for (seq, raw) in ticks.iter().chain(ticks.iter().rev()).enumerate() {
        for (i, id) in ids.iter().enumerate() {
            let delta = raw[i] - last[i];
            if delta == Vec3::ZERO {
                continue;
            }
            app.world_mut().resource_mut::<MovementInbox>().0.insert(
                id.clone(),
                MotionSample {
                    position: raw[i],
                    facing_yaw: (-delta.x).atan2(-delta.z),
                    speed: delta.length() / sim::MOVEMENT_TICK_SECONDS as f32,
                    seq: seq as u64 + 1,
                    ..default()
                },
            );
        }
        for t in [0., 0.5] {
            app.update();
            let shown = roots.map(|e| at(&app, e));
            let source = std::array::from_fn(|i| last[i].lerp(raw[i], t));
            check_crossings(seq, previous, shown, previous_raw, source);
            for i in 0..8 {
                let from = clear_lanthorn(&ids[i], last[i]);
                let to = clear_lanthorn(&ids[i], raw[i]);
                let path = from.lerp(to, t);
                if path == source[i] || source[i] == node {
                    assert!(shown[i].distance(path) < 1e-4);
                }
                assert!(shown[i].distance(path) < 0.901);
                assert!(
                    shown[i].distance(previous[i]) < 0.13,
                    "{} jumped at {seq}",
                    ids[i].0
                );
                assert!((shown[i].y - node.y).abs() < 1e-5);
            }
            assert!(
                shown[6].distance(shown[7]) > 0.80,
                "Hobbe and Limeburn at {seq}"
            );
            previous = shown;
            previous_raw = source;
        }
        last = *raw;
    }
}

// Elapsed microseconds from the first observation, then new X,Z engine
// samples in metres (0.1 mm resolution). A dash is no new sequence.
fn recorded_steps(data: &str, count: usize) -> Vec<(u64, [Vec3; 8])> {
    let mut lines = data.lines();
    let names = PAIRS.into_iter().flatten().map(|(who, ..)| who);
    assert!(
        lines
            .next()
            .unwrap()
            .split_whitespace()
            .eq(std::iter::once("us").chain(names))
    );
    let mut raw = [Vec3::NAN; 8];
    let mut frames = Vec::new();
    for row in lines {
        let mut columns = row.split_whitespace();
        let us = columns.next().unwrap().parse().unwrap();
        for p in &mut raw {
            let input = columns.next().unwrap();
            if input != "-" {
                let (x, z) = input.split_once(',').unwrap();
                *p = Vec3::new(x.parse().unwrap(), sim::WALK_Y as f32, z.parse().unwrap());
            }
            assert!(p.is_finite());
        }
        assert!(columns.next().is_none());
        frames.push((us, raw));
    }
    assert_eq!(frames.len(), count);
    frames
}

fn departure() -> Vec<(u64, [Vec3; 8])> {
    // All frames from "approach" in ambient-075-exit-20261218-01.
    recorded_steps(include_str!("departure.tsv"), 299)
}

fn passage() -> Vec<(u64, [Vec3; 8])> {
    // Frames 166..262 from "approach" in ambient-067-068-072-075-20261218-01.
    // Hobbe starts first this time. The recording spans 12:00:02–12:02:44,
    // including the last walker back on the unmodified street.
    recorded_steps(include_str!("passage.tsv"), 96)
}

fn corner() -> Vec<(u64, [Vec3; 8])> {
    // Frames 152..252 from "approach" in ambient-075-passage-20261218-01.
    // Gile and Hobbe leave together, then Dunstan Pike, then Limeburn.
    recorded_steps(include_str!("corner.tsv"), 100)
}

// Look along each chord as well as at the two ends. When a pair is
// already close in the engine, compare at exactly the same instant.
fn check_crossings(step: usize, old: [Vec3; 8], new: [Vec3; 8], from: [Vec3; 8], to: [Vec3; 8]) {
    for i in 0..8 {
        for j in 0..i {
            let a = old[i] - old[j];
            let b = new[i] - new[j];
            let delta = b - a;
            let closest = (-a.dot(delta) / delta.length_squared().max(1e-10)).clamp(0., 1.);
            for t in [closest, 1.] {
                let gap = a.lerp(b, t).length();
                let raw = (from[i] - from[j]).lerp(to[i] - to[j], t).length();
                let clearance = if (i, j) == (7, 6) { 0.80 } else { 0.60 };
                assert!(
                    gap >= clearance || gap + 0.001 >= raw,
                    "{} / {} frame {step}+{t:.2}: {raw:.3} m became {gap:.3} m",
                    PAIRS[i / 2][i % 2].0,
                    PAIRS[j / 2][j % 2].0
                );
            }
        }
    }
}

fn replay_walk(
    records: &[(u64, [Vec3; 8])],
    mut observe: impl FnMut(usize, [Vec3; 8], [Vec3; 8], [Vec3; 8]),
) {
    // Use real, uneven delivery intervals through the production mover.
    // The full city and the recorded motions supply the actors and route.
    let engine = bellday();
    let mut latest = records[0].1;
    let (mut app, pairs) = lanthorn(engine.world().unwrap(), latest[0]);
    let roots: [_; 8] = std::array::from_fn(|i| pairs[i / 2][i % 2]);
    let ids = roots.map(|e| app.world().get::<ActorId>(e).unwrap().clone());
    let mut last = roots.map(|e| at(&app, e));
    let mut before = latest;
    let mut source = latest;
    let mut started = [0; 8];
    for (k, &(us, points)) in records.iter().enumerate().skip(1) {
        let dt = us - records[k - 1].0;
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
            dt,
        )));
        for i in 0..8 {
            let delta = points[i] - latest[i];
            if delta != Vec3::ZERO {
                started[i] = us;
                before[i] = latest[i];
                app.world_mut().resource_mut::<MovementInbox>().0.insert(
                    ids[i].clone(),
                    MotionSample {
                        position: points[i],
                        facing_yaw: (-delta.x).atan2(-delta.z),
                        speed: sim::WALK_SPEED_MPS as f32,
                        seq: k as u64,
                        ..default()
                    },
                );
            }
        }
        latest = points;
        app.update();
        let shown = roots.map(|e| at(&app, e));
        let phase = |i: usize| {
            ((us - started[i]) as f64 * 1e-6 / sim::MOVEMENT_TICK_SECONDS).min(1.) as f32
        };
        let raw = std::array::from_fn(|i| before[i].lerp(latest[i], phase(i)));
        let path: [_; 8] = std::array::from_fn(|i| {
            clear_lanthorn(&ids[i], before[i]).lerp(clear_lanthorn(&ids[i], latest[i]), phase(i))
        });
        for i in 0..8 {
            let stride = records[k.saturating_sub(3)..=k]
                .windows(2)
                .map(|w| w[0].1[i].distance(w[1].1[i]))
                .fold(0., f32::max);
            assert!(
                shown[i].distance(last[i]) < 1.8 * stride + 0.08,
                "{} jumped at {k}",
                ids[i].0
            );
            assert!(shown[i].distance(path[i]) < 0.901);
            if raw[i] == path[i] || raw[i].xz() == LANTHORN {
                assert!(shown[i].distance(path[i]) < 1e-4);
            }
        }
        check_crossings(k, last, shown, source, raw);
        assert!(
            shown[6].distance(shown[7]) > 0.80,
            "Hobbe and Limeburn at {k}"
        );
        observe(k, raw, path, shown);
        last = shown;
        source = raw;
    }
    advance(&mut app, 16);
    for (i, e) in roots.into_iter().enumerate() {
        assert_eq!(at(&app, e), latest[i]);
    }
    for e in pairs[0] {
        assert_eq!(pose(&app, e).gaze_blend, 0.);
    }
}

#[test]
fn recorded_departure_keeps_the_aisle_open_when_hobbe_and_pike_start_together() {
    let mut caught = [false; 2];
    replay_walk(&departure(), |_, raw, path, shown| {
        // Both failure modes must actually occur in the input, including
        // the one whose two engine positions also coincide.
        if path[3].distance(path[7]) < 0.10 && raw[3].distance(raw[7]) > 1. {
            assert!(shown[3].distance(shown[7]) > 0.60);
            caught[0] = true;
        }
        if path[2].distance(path[6]) < 0.01
            && raw[2].distance(raw[6]) < 0.01
            && raw[2].xz().distance(LANTHORN) < 3.3
        {
            assert!(shown[2].distance(shown[6]) > 0.60);
            caught[1] = true;
        }
    });
    assert_eq!(caught, [true; 2]);
}

#[test]
fn recorded_street_return_keeps_pike_clear_of_limeburn_after_hobbe_leaves() {
    let mut caught = false;
    replay_walk(&passage(), |k, raw, path, shown| {
        // At 12:00:59 Pike is back in his real lane. Limeburn is still
        // turning the corner. The previous chord also used to compress
        // Pike and Hobbe (checked against the simultaneous walk above).
        if k == 30 {
            assert_eq!(path[2], raw[2]);
            assert!(path[7].distance(raw[7]) > 1.);
            assert!((raw[2].distance(raw[7]) - 1.296).abs() < 0.001);
            assert!((raw[2].distance(raw[6]) - 0.489).abs() < 0.001);
            assert!(shown[2].distance(shown[7]) >= 0.60);
            caught = true;
        }
    });
    assert!(caught);
}

#[test]
fn recorded_corner_keeps_pike_limeburn_and_crake_in_stride() {
    let records = corner();
    let mut previous = records[0].1;
    let mut last = previous;
    let mut caught = [false; 2];
    // Each of these intervals spans two ordinary 20 Hz ticks, even
    // with the full crowd push. Check the step as well as the gap.
    let two_steps =
        (2. * (sim::WALK_SPEED_MPS + sim::AVOID_PUSH_MPS) * sim::MOVEMENT_TICK_SECONDS) as f32;
    replay_walk(&records, |k, raw, _, shown| {
        if k == 31 || k == 56 {
            let (case, i, j, start, end) = if k == 31 {
                (0, 2, 7, 1.147, 1.043)
            } else {
                (1, 4, 5, 1.098, 0.913)
            };
            assert_eq!(records[k].0 - records[k - 1].0, 100_000);
            assert!((previous[i].distance(previous[j]) - start).abs() < 0.001);
            assert!((raw[i].distance(raw[j]) - end).abs() < 0.001);
            assert!(last[i].distance(last[j]) >= 0.65);
            assert!(shown[i].distance(shown[j]) >= 0.65);
            for walker in [i, j] {
                assert!(raw[walker].distance(previous[walker]) > 0.10);
                let step = shown[walker].distance(last[walker]);
                assert!(step < two_steps, "visitor {walker} moved {step} m at {k}");
            }
            caught[case] = true;
        }
        previous = raw;
        last = shown;
    });
    assert_eq!(caught, [true; 2]);
}

#[test]
fn earlier_and_later_starts_clear_all_eight_visitors_in_both_directions() {
    check_timings(&departure());
    check_timings(&passage());
    check_timings(&corner());
}

fn check_timings(records: &[(u64, [Vec3; 8])]) {
    let ids: [_; 8] = std::array::from_fn(|i| ActorId(PAIRS[i / 2][i % 2].0.into()));
    // Shift the recorded starts independently by a few rendered frames.
    // The same footfalls now also exercise an overtake in the other order.
    for shift in [
        [0; 8],
        [0, 2, 2, -2, -1, 2, -2, 1],
        [0, -2, -2, 1, 2, -2, 2, -1],
        [0, 0, 1, 3, -2, 1, -1, -3],
        [0, 0, -1, -3, 2, -1, 1, 3],
        // Gile passes Limeburn as the latter turns in towards the wall.
        [0, 0, 1, 3, 0, 0, -1, 1],
        // The seven orders that reduced clearance when independently
        // shifting each visitor by up to three recorded frames. Include
        // both directions even when only one had lost space.
        [3, -2, 0, 2, 2, 2, -3, 3],
        [1, 2, 3, -2, -3, 0, 0, 3],
        [-1, 2, 0, 2, -2, 3, -3, 0],
        [3, 1, 2, 0, -1, 0, -2, -1],
        [3, -1, -3, 2, -1, -3, 3, -1],
        [-3, -3, -3, -1, -1, -2, -3, -3],
        [-3, 0, 3, 3, -2, 3, -1, -2],
    ] {
        for reverse in [false, true] {
            let mut visitors = Visitors::default();
            let frame = |k: usize| -> [Vec3; 8] {
                let end = records.len() as isize - 1;
                let tick = if reverse {
                    end - k as isize
                } else {
                    k as isize
                };
                std::array::from_fn(|i| records[(tick + shift[i]).clamp(0, end) as usize].1[i])
            };
            let mut from = frame(0);
            let mut previous = from;
            let mut old = std::array::from_fn(|i| clear_lanthorn(&ids[i], from[i]));
            for k in 0..records.len() {
                let to = frame(k);
                for t in [0.25, 0.5, 0.75, 1.] {
                    visitors.begin(0., false);
                    let mut shown: [_; 8] = std::array::from_fn(|i| {
                        visitors.walking(
                            Entity::from_raw_u32(i as u32).unwrap(),
                            &ids[i],
                            from[i],
                            to[i],
                            t,
                        )
                    });
                    for (entity, p) in visitors.make_room() {
                        let i = entity.index_u32() as usize;
                        shown[i].x = p.x;
                        shown[i].z = p.y;
                    }
                    let raw = std::array::from_fn(|i| from[i].lerp(to[i], t));
                    check_crossings(k, old, shown, previous, raw);
                    for i in 0..8 {
                        assert!(
                            shown[i].distance(old[i]) < 0.20,
                            "{} jumped at {k} with {shift:?}, reverse={reverse}",
                            ids[i].0
                        );
                        if from[i].xz().distance(LANTHORN) > LAST_STEPS
                            && to[i].xz().distance(LANTHORN) > LAST_STEPS
                        {
                            assert_eq!(shown[i], raw[i]);
                        }
                    }
                    previous = raw;
                    old = shown;
                }
                from = to;
            }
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
