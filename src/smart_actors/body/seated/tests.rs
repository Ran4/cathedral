use super::*;
use crate::smart_actors::{
    actors,
    bridge::BridgeCommand,
    local_engine::{self, SaveSettings},
    model::{MotionSample, Position, WorldSnapshot, position_from_sim},
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use sim::{evening::seats as evening, round::seated::WORKERS};
use std::time::Duration;

mod drinkers;
mod rising;

/// No reduced seed. Crop only the renderer's copy, after opening the case,
/// assigning jobs and creating the actual hands, clothing and document.
fn models_at_work() -> (App, Entity, WorldSnapshot) {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.weather.mode = "clear".into();
    let (handle, _events, _guard, mut engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: std::env::temp_dir().join(format!("seated-models-{}", std::process::id())),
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
    let world = engine.world().unwrap();
    let round = engine.round().unwrap();
    assert_eq!((world.characters.len(), round.enrolled()), (520, 514));
    assert_eq!(
        round
            .sources()
            .iter()
            .map(|s| s.keeper.as_ref().unwrap().as_str())
            .collect::<Vec<_>>(),
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
        ]
    );
    let mut snapshot =
        WorldSnapshot::from(&world.public_snapshot(&sim::ActorId::from_raw("player")));
    // This is a joint/geometry fixture only. The checkpoint tests separately
    // walk all eight here under their own power and provide the drive slots.
    snapshot.actors.retain_mut(|actor| {
        let Some(job) = Work::of(&actor.id.0) else {
            return matches!(actor.id.0.as_str(), "player" | "bt4hb" | "p009m");
        };
        let at = if job == Work::Letter {
            world.places.named("the writer's station").unwrap().point
        } else {
            job.pitch()
        };
        actor.position_m = position_from_sim(at);
        actor.facing_yaw = job.yaw(at) as f32;
        true
    });
    snapshot
        .items
        .retain(|item| snapshot.actors.iter().any(|a| a.holds.contains(&item.id)));
    snapshot.road_carts.clear();
    snapshot.marks.clear();
    snapshot.offers.clear();
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(snapshot.clone()).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .add_message::<WorldLoaded>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(mirror)
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .add_systems(
            Startup,
            (
                setup_body_assets,
                hands::setup_item_prop_assets,
                models::setup,
            ),
        )
        .add_systems(
            Update,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                prepare,
                animate_body_pose,
            )
                .chain(),
        );
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0., 1.6, 32.)))
        .id();
    app.update();
    let w = app.world_mut();
    let mut seats = w.query::<(&Transform, &mut Seat)>();
    assert_eq!(seats.iter(w).count(), 8);
    for (root, mut seat) in seats.iter_mut(w) {
        seat.at = Some(root.translation);
    }
    (app, camera, snapshot)
}

fn actor(app: &mut App, job: Work) -> Entity {
    let w = app.world_mut();
    w.query::<(Entity, &Seat)>()
        .iter(w)
        .find(|(_, seat)| seat.job == Some(job))
        .unwrap()
        .0
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

fn point(w: &World, frame: Entity, part: Entity, local: Vec3) -> Vec3 {
    let at = |e| w.get::<GlobalTransform>(e).unwrap();
    at(frame)
        .affine()
        .inverse()
        .transform_point3(at(part).transform_point(local))
}

fn show(app: &mut App, camera: Entity, root: Entity, distance: f32) {
    let at = app.world().get::<Transform>(root).unwrap().translation;
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation = at + Vec3::Z * distance;
    frames(app, 4);
}

fn on_stool(w: &World, root: Entity, job: Work) -> Vec3 {
    let rig = w.get::<BodyRig>(root).unwrap();
    let seat = w.get::<Seat>(root).unwrap();
    let kit = seat.kit.as_ref().unwrap();
    assert_eq!(seat.progress, 1., "{job:?}");
    assert!(!w.get::<BodyPoseState>(root).unwrap().idle_arms.active());
    for part in [kit.stool, kit.lap, kit.tool] {
        assert_eq!(w.get::<Visibility>(part), Some(&Visibility::Inherited));
    }
    let seat_top = point(w, root, kit.stool, Vec3::Y * HEIGHT);
    let hips = point(w, root, rig.pelvis, Vec3::Y * PELVIS_CROTCH_Y);
    // Include the actual marble runner and tracing floor under the timber.
    let floor = match job {
        Work::Stone => 0.105,
        Work::Needlework | Work::Wax => 0.05,
        _ => 0.,
    };
    let feet = w.get::<GlobalTransform>(kit.stool).unwrap().translation();
    assert!((feet.y - floor).abs() < 0.001, "{job:?} stool {feet:?}");
    assert!((seat_top.y - GROUND_Y - 0.45).abs() < 0.001);
    assert!(
        seat_top.distance(hips) < 0.02,
        "{job:?} {hips:?} vs {seat_top:?}"
    );
    let target = w.get::<ActorTarget>(root).unwrap();
    assert!((target.center.y + target.half_extents.y - (0.93 - DROP)).abs() < 0.001);
    let children = w.get::<Children>(root).unwrap();
    for (anchor, y) in [
        (
            children
                .iter()
                .find(|&e| w.get::<NameAnchor>(e).is_some())
                .unwrap(),
            NAME_ANCHOR_Y,
        ),
        (
            children
                .iter()
                .find(|&e| w.get::<SpeechAnchor>(e).is_some())
                .unwrap(),
            SPEECH_ANCHOR_Y,
        ),
    ] {
        assert!((point(w, root, anchor, Vec3::ZERO).y - y + DROP).abs() < 0.001);
    }
    for (i, foot) in seat.feet.into_iter().enumerate() {
        let sole = point(w, root, foot, Vec3::NEG_Y * FOOT_HEIGHT);
        let rise = if job == Work::Wax && i == 1 { PROP } else { 0. };
        assert!(
            (sole.y - GROUND_Y - rise).abs() < 0.002,
            "{job:?} sole {sole:?}"
        );
        let toe = point(w, root, foot, vec3(0., -FOOT_HEIGHT, -0.15));
        assert!((toe.y - sole.y).abs() < 0.002, "tipped toe {job:?}");
    }
    let shin = w.get::<Transform>(rig.right_shin).unwrap();
    if job == Work::Stone {
        assert!(shin.rotation.angle_between(Quat::IDENTITY) < 0.16);
        let left = point(w, root, seat.feet[0], Vec3::ZERO);
        let right = point(w, root, seat.feet[1], Vec3::ZERO);
        assert!(left.z - right.z > 0.24);
    } else if job == Work::Oakum {
        let knee = point(w, root, rig.right_shin, Vec3::ZERO);
        // #7 puts the peg tip directly in the shin's local frame.
        let peg = point(w, root, rig.right_shin, Vec3::Y * (ANKLE_Y - FOOT_HEIGHT));
        assert!((peg.y - GROUND_Y).abs() < 0.002);
        assert!(knee.xz().distance(peg.xz()) < 0.001);
    } else if matches!(job, Work::Oven | Work::Badges) {
        let left = point(w, root, seat.feet[0], Vec3::ZERO);
        let right = point(w, root, seat.feet[1], Vec3::ZERO);
        assert!(right.z - left.z > 0.045, "{job:?} left leg needs room");
    }
    let grip = Vec3::Y * hands::PROP_IN_HAND_Y;
    let left = point(
        w,
        kit.lap,
        rig.left_hand,
        if seat.writing() { Vec3::ZERO } else { grip },
    );
    let right = point(w, kit.lap, rig.right_hand, grip);
    assert!(
        left.distance(seat.stroke.left) < 0.003,
        "{job:?} left {left:?}"
    );
    assert!(
        right.distance(seat.stroke.right) < 0.003,
        "{job:?} right {right:?}"
    );
    let tool = point(w, kit.lap, kit.tool, Vec3::ZERO);
    assert!(tool.distance(seat.stroke.tool) < 0.001);
    tool
}

#[test]
fn the_actual_eight_rigs_support_their_weight_and_work_then_release_their_joints() {
    let (mut app, camera, mut snapshot) = models_at_work();
    frames(&mut app, 23);
    for job in WORKERS {
        let root = actor(&mut app, job);
        show(&mut app, camera, root, 3.);
        let first = on_stool(app.world(), root, job);
        let w = app.world();
        let stool = w.get::<Seat>(root).unwrap().kit.as_ref().unwrap().stool;
        let mesh = w
            .resource::<Assets<Mesh>>()
            .get(&w.get::<Mesh3d>(stool).unwrap().0)
            .unwrap();
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let (bottom, top) = vertices.iter().fold((f32::MAX, f32::MIN), |(min, max), v| {
            (min.min(v[1]), max.max(v[1]))
        });
        assert!(
            bottom.abs() < 0.006 && (top - HEIGHT).abs() < 0.006,
            "{job:?}"
        );
        let mut travel = 0f32;
        for _ in 0..16 {
            app.update();
            travel = travel.max(first.distance(on_stool(app.world(), root, job)));
        }
        assert!(travel > 0.014, "{job:?} has a static tool");
        if job == Work::Letter {
            let w = app.world_mut();
            let papers = w
                .query::<(Entity, &HeldProp)>()
                .iter(w)
                .filter(|(_, p)| p.actor.0 == job.who())
                .collect::<Vec<_>>();
            assert_eq!(papers.len(), 1);
            let (paper, prop) = papers[0];
            assert_eq!(
                (prop.side, prop.visual_key.as_str()),
                (BodySide::Left, "letter")
            );
            let seat = w.get::<Seat>(root).unwrap();
            assert!(seat.writing());
            let lap = seat.kit.as_ref().unwrap().lap;
            let at = point(w, lap, paper, Vec3::ZERO);
            assert!(
                at.x < -0.1 && (0.006..0.022).contains(&at.y),
                "counterfoil {at:?}"
            );
            let back = point(w, lap, paper, Vec3::Z * 0.145);
            assert!((at.y - back.y).abs() < 0.006);
            // Same snapshot boundary as the real loan in checkpoints.
            // Neither lending nor accepting back may clone the letter.
            let item = prop.item_id.clone();
            let writer = snapshot
                .actors
                .iter()
                .position(|a| a.id.0 == job.who())
                .unwrap();
            let player = snapshot
                .actors
                .iter()
                .position(|a| a.id == snapshot.player_id)
                .unwrap();
            for (from, to) in [(writer, player), (player, writer)] {
                snapshot.actors[from].holds.retain(|i| *i != item);
                snapshot.actors[to].holds.push(item.clone());
                snapshot.world_revision += 1;
                app.world_mut()
                    .resource_mut::<WorldMirror>()
                    .replace_snapshot(snapshot.clone())
                    .unwrap();
                frames(&mut app, 34);
                let w = app.world_mut();
                let copies = w
                    .query::<&HeldProp>()
                    .iter(w)
                    .filter(|p| p.item_id == item)
                    .count();
                assert_eq!(copies, usize::from(to == writer));
                assert_eq!(w.get::<Seat>(root).unwrap().writing(), to == writer);
                on_stool(w, root, job);
            }
        }
    }

    let ewart = actor(&mut app, Work::Stone);
    show(&mut app, camera, ewart, 61.);
    assert_eq!(
        app.world().get::<BodyPoseState>(ewart).unwrap().tier,
        PoseTier::B
    );
    show(&mut app, camera, ewart, 135.);
    on_stool(app.world(), ewart, Work::Stone);
    show(&mut app, camera, ewart, 3.);
    let w = app.world_mut();
    for mut seat in w.query::<&mut Seat>().iter_mut(w) {
        seat.at = None;
    }
    frames(&mut app, 4);
    let weight = app.world().get::<Seat>(ewart).unwrap().weight();
    assert!(weight > 0.1 && weight < 0.95, "rise is not a cut");
    frames(&mut app, 30);
    for job in WORKERS {
        let root = actor(&mut app, job);
        let w = app.world();
        let seat = w.get::<Seat>(root).unwrap();
        let kit = seat.kit.as_ref().unwrap();
        let rig = w.get::<BodyRig>(root).unwrap();
        assert!(!seat.active());
        for part in [kit.stool, kit.tool, kit.lap] {
            assert_eq!(w.get::<Visibility>(part), Some(&Visibility::Hidden));
        }
        let form = w.get::<figures::BodyForm>(rig.body).unwrap();
        assert!(matches!(
            form.tailoring,
            figures::Tailoring::Seated | figures::Tailoring::Peg
        ));
        for part in [seat.feet[0], seat.feet[1], rig.left_hand] {
            assert_eq!(w.get::<Transform>(part).unwrap().rotation, Quat::IDENTITY);
        }
        assert!(point(w, root, rig.pelvis, Vec3::ZERO).y > -0.03);
        assert_eq!(*w.get::<ActorTarget>(root).unwrap(), ActorTarget::default());
    }
    assert!(
        app.world()
            .get::<BodyPoseState>(ewart)
            .unwrap()
            .idle_arms
            .active(),
        "the empty standing hands go back to #4"
    );
    let id = ActorId(Work::Stone.who().into());
    for seq in 1..=9 {
        app.world_mut().resource_mut::<MovementInbox>().0.insert(
            id.clone(),
            MotionSample {
                speed: 1.5,
                gait_phase: seq as f32 * 0.10,
                seq,
                ..default()
            },
        );
        app.update();
    }
    let state = app.world().get::<BodyPoseState>(ewart).unwrap();
    assert_eq!(state.walk_blend, 1.);
    assert!(!app.world().get::<Seat>(ewart).unwrap().active());
    app.world_mut().resource_mut::<MovementInbox>().0.clear();
    let at = app.world().get::<Transform>(ewart).unwrap().translation;
    app.world_mut().get_mut::<Seat>(ewart).unwrap().at = Some(at);
    frames(&mut app, 35);
    on_stool(app.world(), ewart, Work::Stone);
    app.world_mut()
        .get_mut::<BodyPoseState>(ewart)
        .unwrap()
        .set_grip(Some(at + Vec3::X));
    frames(&mut app, 15);
    assert!(!app.world().get::<Seat>(ewart).unwrap().active());
    assert_eq!(
        app.world().get::<BodyPoseState>(ewart).unwrap().offer_blend,
        1.
    );
}

/// However they like to sit, there is a place for most hands beside the bowls, and the others lie in
/// the lap.
#[test]
fn nobody_at_a_table_has_a_hand_in_a_bowl() {
    use cathedral_sim::round::ox_room::SEATS;
    let mut seat = Seat::guest([Entity::PLACEHOLDER; 2]);
    let (mut all, mut in_the_lap) = (0, 0);
    for spot in SEATS.iter().filter(|spot| spot.seat.unwrap().table) {
        seat.take(spot);
        for stature in [1.0, 0.75] {
            seat.measure(stature);
            for way in 0..4 {
                seat.lay_the_hands(way);
                all += 2;
                in_the_lap += seat.laid.iter().filter(|at| at.is_none()).count();
                for (side, at) in [-1., 1.].into_iter().zip(seat.laid) {
                    assert!(at.is_none_or(|at| seat.room(side, at) > 0.));
                }
                if let [Some(left), Some(right)] = seat.laid {
                    assert!(left.distance(right) >= 0.09, "{left} {right}");
                }
            }
        }
    }
    // One in eight is there by choice.
    assert!(all == 336 && in_the_lap < 90, "{in_the_lap} of {all}");
}

/// Tobin on every seat of the Hungry Ox in turn, standing where the round would have a guest,
/// and Tib Mott, who is nine and carries a blanket.
#[test]
fn a_guest_is_drawn_on_the_seat_that_they_stand_by() {
    use cathedral_sim::round::ox_room::SEATS;
    let (mut app, camera, _) = models_at_work();
    for (who, stature) in [("bt4hb", 1.0), ("p009m", 0.75)] {
        let w = app.world_mut();
        let mut people = w.query_filtered::<(Entity, &ActorId), With<ActorView>>();
        let guest = people.iter(w).find(|(_, id)| id.0 == who).unwrap().0;
        show(&mut app, camera, guest, 3.);
        let state = app.world().get::<BodyPoseState>(guest).unwrap();
        assert_eq!(state.rest.pelvis.scale.y, stature);
        assert_eq!(state.carry_target, stature < 1.);
        let hips = |w: &World| {
            let pelvis = w.get::<BodyRig>(guest).unwrap().pelvis;
            point(w, guest, pelvis, Vec3::Y * PELVIS_CROTCH_Y)
        };
        let standing = hips(app.world());
        // The hand that carries, as the hips see it, and which way is up for what is in it.
        let hand = |w: &World| {
            let rig = w.get::<BodyRig>(guest).unwrap();
            point(w, rig.pelvis, rig.left_hand, Vec3::ZERO)
        };
        let mut props = app.world_mut().query::<(Entity, &HeldProp)>();
        let mut props = props.iter(app.world());
        let blanket = props.find(|(_, prop)| prop.actor.0 == who);
        let blanket = blanket.map(|(prop, _)| prop);
        assert_eq!(blanket.is_some(), stature < 1.);
        let up = |w: &World| {
            let tip = |prop| point(w, guest, prop, Vec3::Y) - point(w, guest, prop, Vec3::ZERO);
            blanket.map(|prop| tip(prop).normalize())
        };
        let level = up(app.world());
        // Nothing jumps on the way down or up.
        let follow = |app: &mut App| {
            for _ in 0..24 {
                let before = hand(app.world());
                app.update();
                let moved = hand(app.world()).distance(before);
                assert!(blanket.is_none() || moved < 0.1, "{moved}");
            }
        };
        // Ede Rook sits high up, with the feet on the rung of the chair.
        let more = [evening::EDE_ROOKS, evening::DANCE].map(evening::seat);
        for spot in SEATS.iter().chain(&more) {
            let w = app.world_mut();
            let feet = w.get::<BodyRig>(guest).unwrap().feet;
            let mut seat = Seat::guest(feet);
            seat.take(spot);
            // What the round gives is a place in the city. From there it is this way to the seat.
            let wanted = spot.seat.unwrap();
            let there = seat.at.unwrap() + Quat::from_rotation_y(spot.yaw() as f32) * seat.to;
            assert!(there.xz().distance(wanted.at.as_vec3().xz()) < 0.001);
            let to = seat.to;
            seat.at = Some(w.get::<Transform>(guest).unwrap().translation);
            w.entity_mut(guest).insert(seat);
            follow(&mut app);

            let w = app.world();
            let seat = w.get::<Seat>(guest).unwrap();
            assert!(seat.progress == 1. && seat.kit.is_none());
            assert!(
                up(w)
                    .zip(level)
                    .is_none_or(|(now, was)| now.dot(was) > 0.99)
            );
            let (on, high) = (hips(w), GROUND_Y + wanted.high as f32);
            assert!((on.y - high).abs() < 0.02, "{on:?} on a seat at {high}");
            assert!(on.xz().distance(to.xz()) < 0.02, "{on:?}, not {to:?}");
            for foot in seat.feet {
                let sole = point(w, guest, foot, Vec3::NEG_Y * FOOT_HEIGHT);
                let rung = (wanted.high as f32 - HIGHEST_BENCH).max(0.);
                // A child would just reach the rung.
                let near = if rung > 0. { 0.02 } else { 0.002 };
                assert!((sole.y - GROUND_Y - rung).abs() < near, "{sole:?}");
            }
            // A free hand on the table lies palm down, and what is carried is just over it. Tib is
            // small, and her arms go up to it.
            let rig = w.get::<BodyRig>(guest).unwrap();
            let seat = w.get::<Seat>(guest).unwrap();
            // Along the forearm, for what is put by still turns the anchor of the hand.
            let along = |fore, grip: f32| point(w, guest, fore, Vec3::Y * (HAND_ANCHOR_Y + grip));
            let back = |palm| {
                let palm = w.get::<GlobalTransform>(palm).unwrap();
                (palm.rotation() * Vec3::Z).y
            };
            let hands = [
                (rig.left_forearm, rig.left_palm, seat.stroke.left),
                (rig.right_forearm, rig.right_palm, seat.stroke.right),
            ];
            // A blanket is put by for a table, and lies on the arm by the fire.
            assert_eq!(seat.aside, wanted.table && blanket.is_some());
            if let Some(prop) = blanket {
                let hidden = *w.get::<Visibility>(prop).unwrap() == Visibility::Hidden;
                assert_eq!(hidden, seat.aside);
            }
            for (i, (fore, palm, at)) in hands.into_iter().enumerate() {
                let loaded = i == 0 && seat.carries && !seat.aside;
                assert!(loaded || back(palm) > 0.7, "palm {i}: {}", back(palm));
                if wanted.table && at.y > 0.1 {
                    let grip = if loaded { 0. } else { hands::PROP_IN_HAND_Y };
                    let high = along(fore, grip).y - GROUND_Y;
                    assert!((high - TABLE - 0.049).abs() < 0.015, "hand {i} at {high}");
                    // From the wrist to the fingertips, where they would be in the city.
                    for grip in [0., -0.05, -0.10, -0.14] {
                        let turn = Quat::from_rotation_y(spot.yaw() as f32);
                        let at = (spot.at.as_vec3() + turn * along(fore, grip)).xz();
                        for [x, z, wide] in ware::WARE {
                            let past = at.distance(vec2(x, z)) - wide;
                            assert!(past > 0.025, "hand {i} {past} m from the thing at {x} {z}");
                        }
                    }
                }
            }
            // The front of the coat goes over the thighs with the belt where it was.
            let skirt = w.get::<Transform>(rig.skirt).unwrap();
            let belt = Vec3::Y * figures::BELT_Y;
            assert!(skirt.transform_point(belt).distance(belt) < 0.001);
            assert!((skirt.rotation * Vec3::NEG_Y).z < -0.4);
            // One points at them where they are seen.
            let target = w.get::<ActorTarget>(guest).unwrap();
            assert!(target.center.xz().distance(to.xz()) < 0.001);

            app.world_mut().get_mut::<Seat>(guest).unwrap().at = None;
            follow(&mut app);
            let w = app.world();
            let seat = w.get::<Seat>(guest).unwrap();
            assert!(!seat.active() && !seat.changed);
            assert!(hips(w).distance(standing) < 0.05, "{:?}", hips(w));
            let rig = w.get::<BodyRig>(guest).unwrap();
            for part in [seat.feet[0], seat.feet[1], rig.skirt] {
                assert_eq!(w.get::<Transform>(part).unwrap().rotation, Quat::IDENTITY);
            }
            // By now Tobin holds his cuffs again. Tib has her blanket back on her arm.
            if let Some(prop) = blanket {
                let palm = w.get::<Transform>(rig.left_palm).unwrap();
                assert_eq!(palm.rotation, Quat::IDENTITY);
                assert_eq!(w.get::<Visibility>(prop), Some(&Visibility::Inherited));
            }
        }
    }
}
