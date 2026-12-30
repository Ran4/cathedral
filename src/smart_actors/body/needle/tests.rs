use super::*;
use crate::smart_actors::{
    actors,
    bridge::{BridgeCommand, BridgeEvent},
    hands::{self, HeldProp},
    local_engine::{self, SaveSettings},
    model::{self, MotionSample, Position, WorldSnapshot},
    saving::WorldLoaded,
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use std::{path::Path, time::Duration};

// Stand between Jonet and Renn's lanes, as in the private drive.
const EYE: Vec3 = Vec3::new(-113.45, 1.56, 162.56);

fn facing(p: Vec2, dir: Vec2) -> Transform {
    Transform::from_xyz(p.x, 0.91, p.y).with_rotation(Quat::from_rotation_y((-dir.x).atan2(-dir.y)))
}

#[test]
fn both_approaches_and_the_two_side_streets_use_the_baked_lanes() {
    let nav = sim::nav::NavData::from_parts(
        include_str!("../../../../assets/world/navigation.json"),
        include_bytes!("../../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let mid = nav.place("The Needle").unwrap().node;
    assert_eq!(nav.node_point(mid).as_vec3().xz(), PINCH);
    // Both branches on the Tallage side run along the same paving.
    // Burnt Court and the lane towards Cinder Row cross it instead.
    // The nodes along a street have other numbers after every bake.
    let [burnt_court, cinder_row] = [[-120.04, 164.62], [-111.25, 155.0]].map(|[x, z]| {
        let far = |node: usize| {
            nav.node_point(node)
                .distance(sim::Vec3::new(x, sim::WALK_Y, z))
        };
        (0..nav.node_count())
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .unwrap()
    });
    for (a, b, through) in [
        (67, 311, true),
        (67, 70, true),
        (burnt_court, cinder_row, false),
    ] {
        let mut passage = Passage::default();
        for (start, end) in [(a, b), (b, a)] {
            let route = nav.route_nodes(start, end).unwrap();
            assert!(route.nodes.contains(&mid));
            let lane = sim::LANE_KEEP_RIGHT_FRACTION;
            let span = sim::LANE_JITTER_FRACTION;
            for lane in [0.0, lane - span, lane, lane + span] {
                let path = nav.offset_route(&route, lane);
                assert!(path.len() > 2);
                let mut lifts = 0;
                let mut held = 0;
                let mut now = 0.0;
                for segment in path.windows(2) {
                    let from = segment[0].as_vec3().xz();
                    let delta = segment[1].as_vec3().xz() - from;
                    let step = (sim::WALK_SPEED_MPS * MOVEMENT_TICK_SECONDS) as f32;
                    let steps = (delta.length() / step).ceil() as usize;
                    for i in 0..steps {
                        let at = from + delta.normalize() * (step * i as f32);
                        let was_up = passage.raised();
                        let weight = passage.step(&facing(at, delta), true, now);
                        lifts += usize::from(!was_up && passage.raised());
                        held += usize::from(weight == 1.0);
                        now += MOVEMENT_TICK_SECONDS;
                    }
                }
                assert_eq!(lifts, usize::from(through), "{start} → {end}, lane {lane}");
                assert_eq!(held >= 8, through, "{start} → {end}, lane {lane}");
                assert!(!passage.raised());
            }
        }
    }
}

// Only trim *rendering* work. The simulation always runs the entire town.
fn puppets(town: &sim::World, names: &[&str], dt: Duration) -> App {
    let mut scene = WorldSnapshot::from(&town.public_snapshot(&sim::ActorId::from_raw("player")));
    scene
        .actors
        .retain(|a| a.id.0 == "player" || names.contains(&a.id.0.as_str()));
    scene
        .items
        .retain(|i| scene.actors.iter().any(|a| a.holds.contains(&i.id)));
    scene.road_carts.clear();
    scene.offers.clear();
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(scene).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(dt))
        .insert_resource(mirror)
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .add_message::<WorldLoaded>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            Update,
            (
                actors::reconcile_actor_views,
                actors::drive_npc_bodies,
                hands::reconcile_hand_props,
                animate_body_pose,
            )
                .chain(),
        );
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_translation(EYE)));
    app.update();
    app
}

fn actor(app: &mut App, name: &str) -> Entity {
    let w = app.world_mut();
    w.query_filtered::<(Entity, &ActorId), With<ActorView>>()
        .iter(w)
        .find(|(_, id)| id.0 == name)
        .unwrap()
        .0
}

fn plain_hand(app: &App, root: Entity) {
    let w = app.world();
    let rig = w.get::<BodyRig>(root).unwrap();
    assert_eq!(
        w.get::<Mesh3d>(rig.left_palm).unwrap().0,
        w.resource::<BodyAssets>().left_hand_mesh
    );
    assert_eq!(
        w.get::<Transform>(rig.left_palm).unwrap().rotation,
        Quat::IDENTITY
    );
}

// The palm looks down the hand's -Z, and it is the palm that goes to the face.
// Invert the propagated head, including the step's roll, build and bow.
// The two eye centres on the face texture are at about u = 0.37 and 0.63.
fn contact(app: &App, root: Entity, mason: bool) {
    let w = app.world();
    let rig = w.get::<BodyRig>(root).unwrap();
    let head = w.get::<GlobalTransform>(rig.head).unwrap();
    let hand = w.get::<GlobalTransform>(rig.left_palm).unwrap();
    let mesh = &w.get::<Mesh3d>(rig.left_palm).unwrap().0;
    let assets = w.resource::<BodyAssets>();
    assert!(head.forward().y < -0.25);
    if mason {
        assert_eq!(mesh, &assets.left_hand_mesh);
        for x in [-0.030, 0.030] {
            let eye = head.transform_point(Vec3::new(x, 0.124, -0.085));
            let p = hand.affine().inverse().transform_point3(eye);
            assert!(
                p.x.abs() < 0.02 && (-0.12..-0.045).contains(&p.y) && (-0.05..-0.02).contains(&p.z),
                "{p:?}"
            );
        }
    } else {
        assert_eq!(mesh, &assets.two_fingers_mesh);
        for x in [-0.029, -0.007] {
            let pad = hand.transform_point(Vec3::new(x, -0.139, -0.009));
            let p = head.affine().inverse().transform_point3(pad);
            assert!(
                p.distance(Vec3::new(-0.030, 0.124, -0.085)) < 0.020,
                "{p:?}"
            );
            assert!(
                p.x < -0.014 && p.z < -0.080,
                "leave the right eye clear: {p:?}"
            );
        }
    }
}

#[test]
fn full_opening_walks_bow_in_both_directions_and_release_their_hands() {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.weather.mode = "clear".into();
    config.smart_actors.knowledge.case_packs.push(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/smart_actors/body/needle/posts.json"
        )
        .into(),
    );
    let (handle, events, _guard, mut engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: std::env::temp_dir().join(format!("needle-{}", std::process::id())),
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
    let town = engine.world().unwrap();
    let opening = town.current_time.unwrap();
    assert_eq!((opening.day, opening.office), (2, sim::Office::Dayspring));
    let keepers: HashSet<_> = engine
        .round()
        .unwrap()
        .sources()
        .iter()
        .map(|s| s.keeper.as_ref().unwrap().as_str())
        .collect();
    assert_eq!(keepers.len(), 9);
    let masons: HashSet<_> = town
        .characters
        .values()
        .filter(|a| a.lore().and_then(|l| l.occupation_id.as_deref()) == Some("mason"))
        .map(|a| a.id().as_str())
        .collect();
    assert_eq!(masons, HashSet::from(MASONS));
    // Dunstan goes to the Tallage on his regular round. Jonet and Renn
    // have test posts on the other side. Nobody is teleported or steered.
    let ids = ["bndhk", "p006m", "brn5o"];
    assert!(ids.iter().all(|id| !keepers.contains(id)));
    let dt = Duration::from_millis(200);
    let mut app = puppets(town, &ids, dt);
    let roots = ids.map(|id| actor(&mut app, id));
    let mut covered = [false; 3];
    let mut released = [false; 3];
    for tick in 1..=600 {
        let now = tick as f64 * dt.as_secs_f64();
        if tick == 175 {
            // Same on-stage separation steering as the camera in the drive.
            handle
                .try_send(BridgeCommand::SpatialUpdate {
                    position_m: Position::new(EYE.x, 0.91, EYE.z).unwrap(),
                    spatial_seq: 1,
                    facing_yaw: 40.3_f32.to_radians(),
                })
                .unwrap();
        }
        engine.pump(now);
        while let Some(event) = events.try_recv() {
            if let BridgeEvent::Message(msg) = event
                && let sim::EngineMessage::Movement { moved } = *msg
            {
                let mut inbox = app.world_mut().resource_mut::<MovementInbox>();
                for m in moved.iter().filter(|m| ids.contains(&m.actor_id.as_str())) {
                    let entry = inbox
                        .0
                        .entry(model::actor_id_from_sim(&m.actor_id))
                        .or_default();
                    *entry = MotionSample {
                        position: model::vec3_from_sim(m.position_m),
                        facing_yaw: m.facing_yaw as f32,
                        speed: m.speed,
                        gait_phase: m.gait_phase,
                        swaddle_lift: m.swaddle_lift,
                        seq: entry.seq + 1,
                    };
                }
            }
        }
        app.update();
        for (i, root) in roots.into_iter().enumerate() {
            let w = app.world();
            let body = w.get::<Transform>(root).unwrap();
            let state = w.get::<BodyPoseState>(root).unwrap();
            let rig = w.get::<BodyRig>(root).unwrap();
            let direction = if i == 0 { -1.0 } else { 1.0 };
            let along = (body.translation.xz() - PINCH).dot(ALONG) * direction;
            let head = w.get::<Transform>(rig.head).unwrap();
            if state.needle.raised() {
                assert!(!released[i] && state.gesture.is_none());
                assert!(body.forward().xz().dot(ALONG) * direction > 0.92);
                if along.abs() < 0.45 {
                    contact(&app, root, i == 2);
                    covered[i] = true;
                    eprintln!(
                        "Needle {} at {now:.2}s, root {:?}, forward {:?}",
                        ids[i],
                        body.translation,
                        body.forward()
                    );
                }
            } else if covered[i] && !released[i] && along > 1.25 {
                plain_hand(&app, root);
                assert_eq!(head.rotation, state.rest.head.rotation);
                let ease = state.resting_pose();
                assert_eq!(
                    w.get::<Transform>(rig.left_forearm).unwrap().rotation,
                    ease.left_forearm.over(&state.rest.left_forearm).rotation
                );
                released[i] = true;
            }
        }
        if released.iter().all(|v| *v) {
            return;
        }
    }
    panic!("Needle crossings {ids:?}, eye contact {covered:?}, released {released:?}");
}

#[test]
fn idle_turning_leaving_and_waiting_do_not_repeat_the_ward() {
    let mut visit = Passage::default();
    let mut tick = |along: f32, direction: f32, free: bool| {
        visit.step(&facing(PINCH + ALONG * along, ALONG * direction), free, 1.)
    };
    for at in [-14., -2., -1.6, -0.5, 0.] {
        assert_eq!(tick(at, 1., false), 0.);
    }
    // A walker already there when the avatar comes into view.
    for at in [0., 0.4, 1.2, 2.5] {
        assert_eq!(tick(at, 1., true), 0.);
    }
    assert_eq!(tick(1.7, -1., true), 0.);
    assert_eq!(tick(0.35, -1., true), 1.);
    assert_eq!(tick(0.30, -1., false), 0.);
    for at in [0.2, 1.5, 0.3, -0.1] {
        assert_eq!(tick(at, -1., true), 0.);
    }
    assert_eq!(tick(-2.2, -1., true), 0.);
    assert_eq!(tick(-1.7, 1., true), 0.);
    assert_eq!(tick(-0.2, 1., true), 1.);
    assert_eq!(tick(0., -1., true), 0.);
    assert_eq!(tick(0., 1., true), 0.);
    let mut above = facing(PINCH - ALONG * 1.6, ALONG);
    above.translation.y += 3.;
    assert_eq!(visit.step(&above, true, 2.), 0.);
    above.translation += Vec3::new(ALONG.x, 0., ALONG.y) * 1.5;
    assert_eq!(visit.step(&above, true, 2.5), 0.);

    // Even if the stream slows to a shuffle, the salute expires and
    // cannot fire again in this passage.
    let near = |p: f32| facing(PINCH + ALONG * p, ALONG);
    visit.step(&near(-1.6), true, 4.);
    assert_eq!(visit.step(&near(-0.5), true, 5.), 1.);
    assert!(visit.step(&near(-0.2), true, 6.18) < 0.5);
    assert_eq!(visit.step(&near(-0.1), true, 6.31), 0.);
    assert_eq!(visit.step(&near(0.), true, 6.5), 0.);
}

#[test]
fn only_two_separate_fingers_extend_over_the_lid() {
    let mesh = two_fingers();
    let Some(VertexAttributeValues::Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no hand vertices");
    };
    let mut tips = [0.0_f32; 2];
    for &[x, y, _] in vertices {
        if y < -0.13 {
            // No mitten joining the two extended fingers, no third tip.
            let finger = usize::from(x > -0.018);
            assert!((x - [-0.029, -0.007][finger]).abs() < 0.0105);
            tips[finger] = tips[finger].max(-y);
        }
    }
    assert!(tips[0] > 0.16 && tips[1] > tips[0]);
}

#[test]
fn both_reaches_follow_the_bow_without_changing_the_stride_or_lantern_arm() {
    for stature in [0.5, 0.68, 0.9, 1.] {
        for build in [Build::Female, Build::Male] {
            let rest = rest_pose(&build_scales(build), stature);
            for mason in [false, true] {
                let mut walk = PoseDeltas::default();
                apply_locomotion(&mut walk, 1., 0.24, 0.5, default(), 0.4, 23);
                lanterns::clear_hem(&mut walk);
                let mut pose = walk;
                let palm = cover(&mut pose, &rest, mason, 1.);
                assert_eq!(pose.right_upper_arm, walk.right_upper_arm);
                assert_eq!(pose.right_forearm, walk.right_forearm);
                assert_eq!(pose.torso, walk.torso);
                assert_eq!(pose.left_thigh, walk.left_thigh);
                assert_eq!(pose.right_thigh, walk.right_thigh);
                assert_eq!(pose.left_shin, walk.left_shin);
                assert_eq!(pose.right_shin, walk.right_shin);
                let upper = rest.left_upper_arm.rotation * pose.left_upper_arm.rotation;
                let fore = upper * (rest.left_forearm.rotation * pose.left_forearm.rotation);
                let elbow = LEFT_SHOULDER + upper * rest.left_forearm.translation;
                let wrist = elbow + fore * Vec3::Y * WRIST_Y;
                assert!(elbow.x < -0.10 && elbow.z < -0.12, "{elbow:?}");
                let (pad, x) = if mason {
                    (Vec3::new(0., -0.083, 0.), 0.)
                } else {
                    (Vec3::new(-0.018, -0.139, 0.), -0.03)
                };
                let contact = wrist + fore * palm * pad;
                let head = rest.head.translation + neck_gives(&rest, pose.head.rotation);
                let on_face = (pose.head.rotation.inverse() * (contact - head)) / rest.head.scale;
                assert!((on_face.x - x).abs() < 0.002 && (on_face.y - 0.124).abs() < 0.002);
            }
        }
    }
}

#[test]
fn a_real_load_stays_put_and_interruption_stale_motion_and_lod_restore_the_wrist() {
    // Renderer fixture. No simulation route. Walk the same short metre
    // through the interpolator, with and without a shoulder load.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let town = sim::build_world(&seed, default());
    let ids = ["p0036", "p006m", "bndhk", "brn5o", "p006p", "p006n"];
    let mut app = puppets(&town, &ids, Duration::from_millis(50));
    let [wood, nod, stopped, distant, offer, dance] = ids.map(|id| actor(&mut app, id));
    let load = |app: &mut App| {
        let w = app.world_mut();
        let (e, _, parent) = w
            .query::<(Entity, &HeldProp, &ChildOf)>()
            .iter(w)
            .find(|(_, p, _)| p.item_id.0 == "fw017")
            .unwrap();
        assert_eq!(parent.parent(), w.get::<BodyRig>(wood).unwrap().torso);
        e
    };
    let prop = load(&mut app);
    let sample = |app: &mut App, seq: u64| {
        let at = facing(PINCH + ALONG * (-2.5 + seq as f32 * 0.105), ALONG);
        for id in ids {
            app.world_mut().resource_mut::<MovementInbox>().0.insert(
                ActorId(id.into()),
                MotionSample {
                    position: at.translation,
                    facing_yaw: at.rotation.to_euler(EulerRot::YXZ).0,
                    speed: sim::WALK_SPEED_MPS as f32,
                    gait_phase: seq as f32 * 0.1,
                    seq,
                    ..default()
                },
            );
        }
        app.update();
    };
    app.world_mut()
        .get_mut::<BodyPoseState>(offer)
        .unwrap()
        .set_grip(Some(Vec3::ZERO));
    app.world_mut()
        .get_mut::<BodyPoseState>(dance)
        .unwrap()
        .set_dance(true);
    for seq in 1..=22 {
        sample(&mut app, seq);
    }
    for root in [wood, offer, dance] {
        plain_hand(&app, root);
        assert!(
            !app.world()
                .get::<BodyPoseState>(root)
                .unwrap()
                .needle
                .raised()
        );
    }
    assert_eq!(load(&mut app), prop);
    let rig = app.world().get::<BodyRig>(wood).unwrap();
    let global = |e| app.world().get::<GlobalTransform>(e).unwrap();
    let grip = global(prop)
        .affine()
        .inverse()
        .transform_point3(global(rig.left_hand).transform_point(Vec3::Y * hands::PROP_IN_HAND_Y));
    assert!((grip.xy().length() - 0.074).abs() < 0.022 && (grip.z + 0.31).abs() < 0.04);
    contact(&app, nod, false);
    contact(&app, stopped, false);
    contact(&app, distant, true);
    let now = app.world().resource::<Time>().elapsed_secs_f64();
    app.world_mut()
        .get_mut::<BodyPoseState>(nod)
        .unwrap()
        .start_gesture(OneShotGesture::Nod, None, now);
    sample(&mut app, 23);
    plain_hand(&app, nod);
    assert_eq!(
        app.world()
            .get::<BodyPoseState>(nod)
            .unwrap()
            .gesture
            .unwrap()
            .kind,
        OneShotGesture::Nod
    );
    app.world_mut()
        .get_mut::<Transform>(distant)
        .unwrap()
        .translation = Vec3::ZERO;
    app.world_mut()
        .resource_mut::<MovementInbox>()
        .0
        .remove(&ActorId("brn5o".into()));
    app.update();
    plain_hand(&app, distant);
    assert_eq!(
        app.world().get::<BodyPoseState>(distant).unwrap().tier,
        PoseTier::C
    );
    for _ in 0..8 {
        app.update();
    }
    plain_hand(&app, stopped);
    assert!(
        !app.world()
            .get::<BodyPoseState>(stopped)
            .unwrap()
            .needle
            .raised()
    );
}
