use super::*;
use crate::smart_actors::{
    WorldClockState, actors,
    hands::{self, HeldProp, PROP_IN_HAND_Y},
    model::{ItemId, MotionSample, OfferSnapshot, Position, WorldSnapshot},
    saving::WorldLoaded,
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use std::{path::Path, sync::OnceLock, time::Duration};

const CAST: [(&str, Limp); 11] = [
    ("c6pkl", Limp::Roll),
    ("p002d", Limp::StraightRight),
    ("eatan", Limp::Stick),
    ("a2gpk", Limp::HipHitch),
    ("b5ewk", Limp::Sweep),
    ("danqn", Limp::Drag),
    ("fe2tn", Limp::Guarded),
    ("hewsk", Limp::LockedRight),
    ("g6cbb", Limp::Peg),
    ("p002k", Limp::TurnedIn),
    ("p0021", Limp::ShortStep),
];

fn cast() -> &'static WorldSnapshot {
    static TOWN: OnceLock<WorldSnapshot> = OnceLock::new();
    TOWN.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let seed = cathedral_backends::world_data::load_world_seed(
            &root.join("assets"),
            &root.join("lore"),
        )
        .unwrap();
        let town = cathedral_sim::build_world(&seed, default());
        WorldSnapshot::from(&town.public_snapshot(&cathedral_sim::ActorId::from_raw("player")))
    })
}

#[test]
fn only_the_eleven_reach_the_mirror_with_a_distinct_walk_and_their_own_age() {
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(cast().clone()).unwrap();
    assert_eq!(
        mirror
            .actors()
            .filter(|a| a.appearance.limp.is_some())
            .count(),
        CAST.len()
    );
    for (id, walk) in CAST {
        let look = &mirror.actor(&ActorId(id.into())).unwrap().appearance;
        assert_eq!(look.limp, Some(walk));
        assert_eq!(look.stature(), 1.);
        let age = match id {
            "p002d" | "p002k" | "p0021" => FaceAge::YoungAdult,
            "a2gpk" => FaceAge::Adult,
            "danqn" => FaceAge::MiddleAged,
            _ => FaceAge::Older,
        };
        assert_eq!(look.face_age, age);
        if id == "c6pkl" {
            assert_eq!(face_index(look), 19);
        }
        // The sim spends less time on the sore side over an equal distance.
        let stride = 0.67 * f64::from(walk.stride_m());
        let left = walk.pace(0.25 * stride);
        let right = walk.pace(0.75 * stride);
        assert!(left.max(right) < cathedral_sim::WALK_SPEED_MPS);
        match id {
            "c6pkl" => assert!((left - right).abs() < 1e-5),
            "eatan" | "a2gpk" | "danqn" | "p002k" | "p0021" => assert!(left > right),
            _ => assert!(right > left),
        }
    }
    for age in [2, 12, 16, 25, 50, 64, 78] {
        let generated = AppearanceSnapshot::resident(
            &cathedral_sim::ActorId::from_raw("x0001"),
            "f",
            age,
            true,
        );
        assert_eq!(generated.limp, None);
        assert!(
            serde_json::to_value(generated)
                .unwrap()
                .get("limp")
                .is_none()
        );
    }
}

// Renderer only. Align the actual bodies for measurements, without
// installing any routes. The checkpoint test exercises the full city.
fn scene(ids: &[&str]) -> WorldSnapshot {
    let mut scene = cast().clone();
    scene.actors = ids
        .iter()
        .copied()
        .chain(["player"])
        .enumerate()
        .map(|(i, id)| {
            let mut actor = cast().actors.iter().find(|a| a.id.0 == id).unwrap().clone();
            actor.position_m = Position::new(1.4 * i as f32, 0.91, 0.).unwrap();
            actor.facing_yaw = 0.;
            actor
        })
        .collect();
    scene
        .items
        .retain(|i| scene.actors.iter().any(|a| a.holds.contains(&i.id)));
    scene
}

fn bodies(scene: &WorldSnapshot) -> App {
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(scene.clone()).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(mirror)
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .init_resource::<WorldClockState>()
        .add_message::<WorldLoaded>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            PostUpdate,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                actors::drive_npc_bodies,
                animate_body_pose,
            )
                .chain()
                .before(TransformSystems::Propagate),
        );
    lanterns::install(&mut app);
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0., 1.6, 3.)));
    app.update();
    app.update();
    app
}

fn root(app: &mut App, id: &str) -> Entity {
    let w = app.world_mut();
    w.query_filtered::<(Entity, &ActorId), With<ActorView>>()
        .iter(w)
        .find(|(_, a)| a.0 == id)
        .unwrap()
        .0
}

fn state(app: &App, e: Entity) -> &BodyPoseState {
    app.world().get::<BodyPoseState>(e).unwrap()
}

fn point(app: &App, e: Entity, local: Vec3) -> Vec3 {
    app.world()
        .get::<GlobalTransform>(e)
        .unwrap()
        .transform_point(local)
}

fn joint(app: &App, e: Entity) -> Quat {
    app.world().get::<Transform>(e).unwrap().rotation
}

// Feed the hot channel 20 samples per stride. Both history sweeps
// show the preceding sample at the instant a new one arrives.
fn sample(app: &mut App, scene: &WorldSnapshot, frame: u64) {
    for actor in scene.actors.iter().filter(|a| a.id != scene.player_id) {
        let stride = actor.appearance.limp.map_or(1. / 0.67, Limp::stride_m);
        let distance = frame as f32 * stride / 20.;
        let mut position = Vec3::from(actor.position_m);
        position.z -= distance;
        app.world_mut().resource_mut::<MovementInbox>().0.insert(
            actor.id.clone(),
            MotionSample {
                position,
                speed: stride,
                gait_phase: distance * 0.67,
                seq: frame,
                ..default()
            },
        );
    }
    app.update();
}

#[test]
fn the_eleven_plant_real_soles_or_a_peg_and_only_nett_keeps_the_right_knee_locked() {
    let scene = scene(&CAST.map(|(id, _)| id));
    let mut app = bodies(&scene);
    let actors = CAST.map(|(id, _)| root(&mut app, id));
    let mut knees = [[0.0_f32; 2]; 11];
    let mut sweep = [0.0_f32; 11];
    let mut roll = [0.0_f32; 2];
    for frame in 0..=60 {
        sample(&mut app, &scene, frame);
        if frame <= 20 {
            continue;
        }
        let p = ((frame - 1) % 20) as f32 / 20.;
        for (i, &e) in actors.iter().enumerate() {
            let (id, gait) = CAST[i];
            let rig = app.world().get::<BodyRig>(e).unwrap();
            let walk = state(&app, e).limp.as_ref().unwrap();
            let origin = point(&app, e, Vec3::ZERO);
            assert_eq!(state(&app, e).walk_blend, 1.);
            assert!((origin.z + (frame - 1) as f32 * gait.stride_m() / 20.).abs() < 0.001);
            for (side, shin) in [rig.left_shin, rig.right_shin].into_iter().enumerate() {
                let foot = walk.feet[side];
                let stance = (p + 0.5 * side as f32).fract() < 0.54;
                let peg = gait == Limp::Peg && side == 1;
                for z in [0.058, -0.168] {
                    // heel and toe of foot_mesh
                    let sole = if peg {
                        point(&app, shin, Vec3::Y * (ANKLE_Y - FOOT_HEIGHT))
                    } else {
                        point(&app, foot, Vec3::new(0., -FOOT_HEIGHT, z))
                    };
                    assert!(sole.y >= -0.001 && sole.y < 0.14, "{id} {p} {sole:?}");
                    if stance {
                        assert!(sole.y.abs() < 0.001, "unplanted {id} {side} {p} {sole:?}");
                    }
                    if side == 1 {
                        sweep[i] = sweep[i].max(sole.x - origin.x);
                    }
                }
                let angle = joint(&app, shin).angle_between(Quat::IDENTITY);
                knees[i][side] = knees[i][side].max(angle);
                if gait == Limp::TurnedIn && side == 0 {
                    let toe = point(&app, foot, Vec3::NEG_Z) - point(&app, foot, Vec3::ZERO);
                    assert!(toe.x > 0.36);
                }
            }
            if gait == Limp::Roll {
                let x = point(&app, rig.head, Vec3::ZERO).x - origin.x;
                roll[0] = roll[0].min(x);
                roll[1] = roll[1].max(x);
            }
            if p == 0.25 && matches!(gait, Limp::Stick | Limp::HipHitch) {
                let left = point(&app, rig.left_thigh, Vec3::ZERO);
                let right = point(&app, rig.right_thigh, Vec3::ZERO);
                assert!(right.y - left.y > 0.025, "{id} did not drop his left hip");
            }
            if gait == Limp::Peg {
                let ahead =
                    point(&app, rig.pelvis, Vec3::NEG_Z) - point(&app, rig.pelvis, Vec3::ZERO);
                assert!(ahead.x < -0.39, "Cobb did not sidle");
            }
        }
    }
    assert!(roll[0] < -0.15 && roll[1] > 0.15, "{roll:?}");
    assert!(
        knees[0].into_iter().all(|k| k < 0.26),
        "Petronel {:?}",
        knees[0]
    );
    assert!(
        knees[1][1] < 0.01 && knees[1][0] > 0.65 && sweep[1] > 0.29,
        "Nett {:?}, {} m",
        knees[1],
        sweep[1]
    );
    assert!(
        knees[3].into_iter().all(|k| k > 0.50),
        "Pike {:?}",
        knees[3]
    );
    assert!(knees[4][1] < knees[6][1] && sweep[4] > sweep[6] + 0.07);
    assert!(knees[5][0] < knees[5][1] && knees[7][1] < knees[7][0]);
    assert!(knees[9][0] > knees[10][0]);
    let cobb = app.world().get::<BodyRig>(actors[8]).unwrap();
    let mesh = |e| app.world().get::<Mesh3d>(e).map(|m| &m.0);
    let wood = &app.world().resource::<BodyAssets>().wood;
    assert_eq!(mesh(cobb.right_shin), Some(&wood.peg));
    // His body is cut without the shin and the boot that the peg replaces.
    let form = app.world().get::<figures::BodyForm>(cobb.body).unwrap();
    assert_eq!(form.tailoring, figures::Tailoring::Peg);
    let worn = figures::worn(app.world(), actors[8]);
    let has = |piece| worn.iter().any(|&(p, _)| p == piece);
    assert!(has(figures::Piece::LeftLeg) && !has(figures::Piece::RightShin));
}

#[test]
fn gile_pins_the_tip_with_the_left_sole_then_lifts_both_without_losing_his_grip() {
    let scene = scene(&["eatan"]);
    let mut app = bodies(&scene);
    let e = root(&mut app, "eatan");
    let walk = state(&app, e).limp.as_ref().unwrap();
    let cane = walk.cane.as_ref().unwrap().entity;
    let shoe = walk.feet[0];
    let hand = app.world().get::<BodyRig>(e).unwrap().right_hand;
    let mut plant = None;
    let mut contacts = 0;
    let mut lifts = 0;
    for frame in 0..=60 {
        if frame == 41 {
            // Stoop and sway over the same contact points on the second pass.
            use cathedral_sim::StatusKind;
            app.world_mut()
                .get_mut::<BodyPoseState>(e)
                .unwrap()
                .set_carriage(&[
                    (StatusKind::Urgency, 0.65),
                    (StatusKind::Weariness, 0.42),
                    (StatusKind::Drunkenness, 0.35),
                ]);
        }
        sample(&mut app, &scene, frame);
        if frame <= 20 {
            continue;
        }
        assert_eq!(
            app.world().get::<Visibility>(cane),
            Some(&Visibility::Inherited)
        );
        let tip = point(&app, cane, Vec3::ZERO);
        let sole = point(&app, shoe, Vec3::NEG_Y * FOOT_HEIGHT);
        let handle = point(&app, cane, Vec3::Y * stick::LENGTH);
        let palm = point(&app, hand, Vec3::Y * PROP_IN_HAND_Y);
        assert!(
            palm.distance(handle) < 0.001,
            "lost grip at {frame} {palm:?} {handle:?}"
        );
        assert!((handle.distance(tip) - stick::LENGTH).abs() < 0.001);
        assert!(tip.x > sole.x + 0.38, "crossed legs with the stick");
        let p = (frame - 1) % 20;
        if p <= 10 {
            assert!(tip.y.abs() < 0.001 && sole.y.abs() < 0.001);
            let (last_tip, last_sole) = *plant.get_or_insert((tip, sole));
            assert!(tip.distance(last_tip) < 0.001 && sole.distance(last_sole) < 0.001);
            contacts += 1;
        } else {
            plant = None;
            if (14..=17).contains(&p) {
                assert!(tip.y > 0.045 && sole.y > 0.022);
                lifts += 1;
            }
        }
    }
    assert_eq!((contacts, lifts), (22, 8));
}

#[test]
fn one_object_per_hand_through_an_offer_gesture_and_stop_in_the_dark() {
    let mut scene = scene(&["eatan", "p000p"]);
    // Move the real knife between the two hands in the renderer snapshot.
    let knife = ItemId("kn001".into());
    scene.actors[1].holds.retain(|i| i != &knife);
    scene.actors[0].holds.push(knife.clone());
    let mut app = bodies(&scene);
    let gile = root(&mut app, "eatan");
    let other = root(&mut app, "p000p");
    let cane = state(&app, gile)
        .limp
        .as_ref()
        .unwrap()
        .cane
        .as_ref()
        .unwrap()
        .entity;
    app.insert_resource(WorldClockState {
        present: true,
        brightness: 0.05,
        ..default()
    });
    let visible = |app: &App| *app.world().get::<Visibility>(cane).unwrap() != Visibility::Hidden;
    let mut check = app.world_mut().query::<(&HeldProp, &ChildOf)>();
    let mut knife_hand = |app: &App, side| {
        let w = app.world();
        let (prop, parent) = check.single(w).unwrap();
        let rig = w.get::<BodyRig>(gile).unwrap();
        assert_eq!(prop.item_id.0, "kn001");
        assert_eq!(prop.side, side);
        assert_eq!(
            parent.parent(),
            if side == BodySide::Left {
                rig.left_hand
            } else {
                rig.right_hand
            }
        );
    };
    for frame in 0..10 {
        sample(&mut app, &scene, frame);
    }
    assert!(visible(&app));
    knife_hand(&app, BodySide::Left);
    let right = |e| app.world().get::<BodyRig>(e).unwrap().right_hand;
    let lamps = |app: &App, parent| {
        app.world().get::<Children>(parent).is_some_and(|kids| {
            kids.iter().any(|e| {
                app.world()
                    .get::<Name>(e)
                    .is_some_and(|n| n.as_str() == "Horn lantern")
            })
        })
    };
    assert!(!lamps(&app, right(gile)) && lamps(&app, right(other)));
    scene.offers.push(OfferSnapshot {
        giver_id: scene.actors[0].id.clone(),
        target_id: Some(scene.actors[1].id.clone()),
        item_id: knife,
        created_seq: 1,
    });
    scene.world_revision += 1;
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .replace_snapshot(scene.clone())
        .unwrap();
    sample(&mut app, &scene, 10);
    assert!(!visible(&app));
    knife_hand(&app, BodySide::Right);
    scene.offers.clear();
    scene.world_revision += 1;
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .replace_snapshot(scene.clone())
        .unwrap();
    for frame in 11..18 {
        sample(&mut app, &scene, frame);
    }
    assert!(visible(&app));
    knife_hand(&app, BodySide::Left);
    let t = app.world().resource::<Time>().elapsed_secs_f64();
    app.world_mut()
        .get_mut::<BodyPoseState>(gile)
        .unwrap()
        .start_gesture(OneShotGesture::Wave, None, t);
    for frame in 18..25 {
        sample(&mut app, &scene, frame);
    }
    assert!(!visible(&app));
    let rig = app.world().get::<BodyRig>(gile).unwrap();
    assert!(
        point(&app, rig.right_forearm, Vec3::ZERO).y
            > point(&app, rig.right_upper_arm, Vec3::ZERO).y
    );
    for frame in 25..52 {
        sample(&mut app, &scene, frame);
    }
    assert!(visible(&app));
    for _ in 0..14 {
        app.update();
    } // no new hot samples after arrival
    assert!(!visible(&app));
    assert_eq!(state(&app, gile).walk_blend, 0.);
    for e in state(&app, gile).limp.as_ref().unwrap().feet {
        assert_eq!(joint(&app, e), Quat::IDENTITY);
    }
}

#[test]
fn ordinary_stride_standing_arms_and_distant_rest_survive_the_transition() {
    let scene = scene(&["p002e", "fe2tn", "eatan", "c6pkl"]);
    let mut app = bodies(&scene);
    let plain = root(&mut app, "p002e");
    let weigher = root(&mut app, "fe2tn");
    let gile = root(&mut app, "eatan");
    let midwife = root(&mut app, "c6pkl");
    for frame in 0..28 {
        sample(&mut app, &scene, frame);
        if frame < 8 {
            continue;
        }
        let s = state(&app, plain);
        assert!(s.limp.is_none());
        let rig = app.world().get::<BodyRig>(plain).unwrap();
        let mut ordinary = PoseDeltas::at_ease(&s.rest, s.seed);
        apply_locomotion(
            &mut ordinary,
            1.,
            s.history.unwrap().prev_phase,
            0.,
            Carriage::default(),
            s.last_eval,
            s.seed,
        );
        for (e, rest, expected) in [
            (rig.pelvis, s.rest.pelvis, ordinary.pelvis),
            (rig.torso, s.rest.torso, ordinary.torso),
            (rig.left_thigh, s.rest.left_thigh, ordinary.left_thigh),
            (rig.right_thigh, s.rest.right_thigh, ordinary.right_thigh),
            (rig.left_shin, s.rest.left_shin, ordinary.left_shin),
            (rig.right_shin, s.rest.right_shin, ordinary.right_shin),
            (
                rig.left_upper_arm,
                s.rest.left_upper_arm,
                ordinary.left_upper_arm,
            ),
            (
                rig.right_upper_arm,
                s.rest.right_upper_arm,
                ordinary.right_upper_arm,
            ),
        ] {
            let actual = app.world().get::<Transform>(e).unwrap();
            assert_eq!(actual.rotation, rest.rotation * expected.rotation);
            assert_eq!(actual.translation, rest.translation + expected.translation);
        }
    }
    let cane = state(&app, gile)
        .limp
        .as_ref()
        .unwrap()
        .cane
        .as_ref()
        .unwrap()
        .entity;
    let camera = app
        .world_mut()
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(app.world())
        .unwrap();
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation
        .z = 54.;
    for frame in 28..35 {
        sample(&mut app, &scene, frame);
    }
    assert_eq!(state(&app, midwife).tier, PoseTier::B);
    assert!(state(&app, midwife).limp.as_ref().unwrap().active);
    assert_eq!(
        app.world().get::<Visibility>(cane),
        Some(&Visibility::Inherited)
    );
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation
        .z = 160.;
    for frame in 35..38 {
        sample(&mut app, &scene, frame);
    }
    for e in [midwife, weigher, gile] {
        let state = state(&app, e);
        assert_eq!(state.tier, PoseTier::C);
        let walk = state.limp.as_ref().unwrap();
        assert!(!walk.active);
        for foot in walk.feet {
            assert_eq!(joint(&app, foot), Quat::IDENTITY);
        }
    }
    assert_eq!(
        app.world().get::<Visibility>(cane),
        Some(&Visibility::Hidden)
    );
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation
        .z = 3.;
    for _ in 0..40 {
        app.update();
    }
    let steady = state(&app, weigher);
    assert_eq!(steady.walk_blend, 0.);
    assert!(steady.idle_arms.active());
    let rig = app.world().get::<BodyRig>(weigher).unwrap();
    assert_eq!(
        joint(&app, rig.right_thigh),
        steady.rest.right_thigh.rotation
    );
    assert_eq!(joint(&app, rig.right_shin), steady.rest.right_shin.rotation);
    assert_ne!(
        joint(&app, rig.right_forearm),
        steady.rest.right_forearm.rotation
    );
    assert_eq!(
        app.world().get::<Visibility>(cane),
        Some(&Visibility::Hidden)
    );
}
