use super::*;
use crate::{
    city::treadwheel::Tread,
    smart_actors::{
        actors, body,
        hands::{self, GripHolds, HandoverFeedback, HandoverFlight, HeldProp},
        model::{
            ActorId, ItemId, MotionSample, MovementInbox, OfferSnapshot, Position, WorldMirror,
            WorldSnapshot,
        },
        saving::WorldLoaded,
    },
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim::{Office, WorldClock};
use std::{path::Path, sync::OnceLock, time::Duration};

fn clock(day: i64, hour: f64) -> WorldClockState {
    let source = WorldClock::new(86400.0, Office::HighWick, day, 0.05);
    let now = (hour - 12.0) * 3600.0;
    let at = source.at(now);
    WorldClockState {
        present: true,
        day: at.day,
        fraction: at.fraction,
        office: at.office,
        weekday: at.weekday,
        brightness: source.brightness(now),
        ..default()
    }
}

// Renderer fixture. Keep the shipped appearances, inventory and player.
// Place the chosen rigs beside one another and feed the movement channel
// directly. No round is seeded and no routes are assigned in these tests.
fn scene(ids: &[&str]) -> WorldSnapshot {
    static TOWN: OnceLock<WorldSnapshot> = OnceLock::new();
    let town = TOWN.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let seed = cathedral_backends::world_data::load_world_seed(
            &root.join("assets"),
            &root.join("lore"),
        )
        .unwrap();
        let world = cathedral_sim::build_world(&seed, default());
        WorldSnapshot::from(&world.public_snapshot(&cathedral_sim::ActorId::from_raw("player")))
    });
    let mut actors = Vec::new();
    for (i, id) in ids.iter().copied().chain(["player"]).enumerate() {
        let mut actor = town.actors.iter().find(|a| a.id.0 == id).unwrap().clone();
        actor.position_m = Position::new(i as f32 * 1.4, 0.91, 0.0).unwrap();
        actor.facing_yaw = 0.0;
        actors.push(actor);
    }
    let items = town
        .items
        .iter()
        .filter(|item| actors.iter().any(|a| a.holds.contains(&item.id)))
        .cloned()
        .collect();
    WorldSnapshot {
        world_revision: 1,
        player_id: town.player_id.clone(),
        actors,
        items,
        offers: vec![],
        road_carts: vec![],
        marks: vec![],
        doors: vec![],
    }
}

fn puppets(scene: &WorldSnapshot) -> App {
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(scene.clone()).unwrap();
    let mut inbox = MovementInbox::default();
    for actor in mirror.actors().filter(|a| a.id != scene.player_id) {
        inbox.0.insert(
            actor.id.clone(),
            MotionSample {
                position: actor.position_m.into(),
                ..default()
            },
        );
    }
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(mirror)
        .insert_resource(inbox)
        .insert_resource(clock(2, 21.5))
        .init_resource::<body::ReflexState>()
        .init_resource::<GripHolds>()
        .add_message::<WorldLoaded>()
        .add_message::<HandoverFeedback>()
        .add_message::<body::PresentGesture>()
        .add_systems(
            Startup,
            (body::setup_body_assets, hands::setup_item_prop_assets),
        )
        .add_systems(
            PostUpdate,
            (
                actors::reconcile_actor_views,
                hands::apply_handover_feedback,
                hands::reconcile_hand_props,
                body::drive_gesture_pose,
                actors::drive_npc_bodies,
                hands::hold_the_seized,
                hands::animate_handover_flights,
                body::animate_body_pose,
            )
                .chain()
                .after(TransformSystems::Propagate),
        );
    install(&mut app);
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0.0, 1.6, 3.0)));
    app.update();
    app.update();
    app
}

fn walk(app: &mut App, frames: usize) {
    for _ in 0..frames {
        for sample in app
            .world_mut()
            .resource_mut::<MovementInbox>()
            .0
            .values_mut()
        {
            sample.seq += 1;
            sample.speed = 1.4;
            sample.gait_phase += 1.0 / 16.0;
            sample.position.z -= sample.speed * 0.05;
        }
        app.update();
    }
}

fn actor(app: &mut App, name: &str) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<(Entity, &ActorId), With<ActorView>>()
        .iter(world)
        .find(|(_, id)| id.0 == name)
        .unwrap()
        .0
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

#[test]
fn late_lamplight_both_moons_a_stale_last_step_and_dawn() {
    let mut app = puppets(&scene(&["p002t"]));
    assert_eq!(count::<Lantern>(&mut app), 0);
    app.insert_resource(WorldClockState {
        brightness: 0.05,
        ..default()
    });
    walk(&mut app, 8);
    assert_eq!(count::<Lantern>(&mut app), 0);
    for day in [2, 16] {
        for (hour, expected) in [(20.0, 0), (20.5, 1), (21.5, 1), (26.0, 1), (29.5, 0)] {
            app.insert_resource(clock(day, hour));
            walk(&mut app, 2);
            assert_eq!(count::<Lantern>(&mut app), expected);
            assert_eq!(count::<PointLight>(&mut app), expected);
        }
    }
    app.insert_resource(clock(16, 22.0));
    walk(&mut app, 2);
    let root = actor(&mut app, "p002t");
    let lamp = app.world().get::<Lantern>(root).unwrap().frame;
    app.update();
    assert_eq!(app.world().get::<Lantern>(root).unwrap().frame, lamp);
    for _ in 0..10 {
        app.update();
    }
    assert!(app.world().get::<Mesh3d>(lamp).is_none());
    assert_eq!(count::<PointLight>(&mut app), 0);
    assert_eq!(count::<Pool>(&mut app), 0);
}

/// Whoever goes between the tables of the Hungry Ox has no lantern to hang through them.
#[test]
fn nobody_needs_a_lantern_within_the_hungry_ox() {
    for (z, lanterns) in [(-331.4, 0), (-322.4, 1)] {
        let arms = [12.0, 21.5].map(|hour| {
            let mut town = scene(&["p002t"]);
            town.actors[0].position_m = Position::new(-231.0, 0.91, z).unwrap();
            let mut app = puppets(&town);
            app.insert_resource(clock(2, hour));
            let world = app.world_mut();
            let mut camera = world.query_filtered::<&mut Transform, With<PlayerCamera>>();
            camera.single_mut(world).unwrap().translation = vec3(-231.0, 1.6, z + 3.0);
            walk(&mut app, 8);
            let wanted = if hour > 20.0 { lanterns } else { 0 };
            assert_eq!(count::<Lantern>(&mut app), wanted, "at {z}, {hour}");
            assert_eq!(count::<PointLight>(&mut app), wanted);
            let who = actor(&mut app, "p002t");
            let arm = app.world().get::<BodyRig>(who).unwrap().right_upper_arm;
            app.world().get::<Transform>(arm).unwrap().rotation
        });
        // Where there is none, the arm swings as it does by day.
        let apart = arms[0].angle_between(arms[1]);
        assert_eq!(apart > 0.1, lanterns == 1, "{apart} at {z}");
    }
}

#[test]
fn street_and_crowd_walkers_extinguish_on_arrival_and_out_of_range() {
    let mut app = puppets(&scene(&["p002t"]));
    let camera = app
        .world_mut()
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(app.world())
        .unwrap();
    for z in [3.0, 60.0] {
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .z = z;
        walk(&mut app, 8);
        assert_eq!(count::<PointLight>(&mut app), 1);
        // A real terminal sample reports zero speed and resets phase.
        for sample in app
            .world_mut()
            .resource_mut::<MovementInbox>()
            .0
            .values_mut()
        {
            sample.seq += 1;
            sample.speed = 0.0;
            sample.gait_phase = 0.0;
        }
        app.update();
        app.update(); // Tier B samples every other frame.
        assert_eq!(count::<Lantern>(&mut app), 0);
        assert_eq!(count::<PointLight>(&mut app), 0);
        walk(&mut app, 6);
        assert_eq!(count::<Lantern>(&mut app), 1);
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .z = 160.0;
        walk(&mut app, 2);
        assert_eq!(count::<Lantern>(&mut app), 0);
        assert_eq!(count::<PointLight>(&mut app), 0);
    }
}

#[test]
fn the_ring_stays_in_the_palm_and_the_wick_swings_clear_of_a_robe_and_a_childs_knee() {
    let mut app = puppets(&scene(&["p004e", "p00ar"]));
    let robe = actor(&mut app, "p004e");
    let child = actor(&mut app, "p00ar");
    walk(&mut app, 8);
    let mut extremes = [(f32::INFINITY, f32::NEG_INFINITY); 2];
    for _ in 0..16 {
        walk(&mut app, 1);
        let world = app.world();
        let global = |e| world.get::<GlobalTransform>(e).unwrap();
        for (i, (root, size)) in [(robe, 1.0_f32), (child, 0.5)].into_iter().enumerate() {
            let rig = world.get::<BodyRig>(root).unwrap();
            let lamp = world.get::<Lantern>(root).unwrap();
            assert_eq!(
                world.get::<ChildOf>(lamp.frame).unwrap().parent(),
                rig.right_hand
            );
            let palm = global(rig.right_hand).transform_point(Vec3::Y * PROP_IN_HAND_Y);
            assert!(global(lamp.frame).translation().distance(palm) < 1e-5);
            let wick = global(lamp.frame).transform_point(WICK);
            assert!(global(lamp.spill).translation().distance(wick) < 1e-5);
            assert!((0.42..0.73).contains(&(wick.y / size)), "{wick:?}");
            let at = global(rig.pelvis).affine().inverse().transform_point3(wick);
            // Clear of the cloth beside it, on whichever side of the stride.
            let cloth = body::figures::worn(world, root)
                .into_iter()
                .filter(|(piece, _)| *piece == body::figures::Piece::Skirt)
                .map(|(_, p)| global(rig.pelvis).affine().inverse().transform_point3(p))
                .filter(|p| (p.y - at.y).abs() < 0.12 && (p.z - at.z).abs() < 0.10)
                .map(|p| p.x)
                .fold(0.0, f32::max);
            assert!(at.x > cloth + 0.055, "wick at {at:?}, cloth at {cloth}");
            extremes[i].0 = extremes[i].0.min(at.z);
            extremes[i].1 = extremes[i].1.max(at.z);
            let light = world.get::<PointLight>(lamp.spill).unwrap();
            assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);
            assert_eq!(light.range, 2.3 * size);
            assert_eq!(light.intensity, 125_000.0 * size * size);
        }
    }
    for (back, front) in extremes {
        assert!(front - back > 0.30);
    }
}

#[test]
fn the_six_nearest_light_the_stone_and_the_other_pools_follow_their_owners() {
    let ids = [
        "p002t", "p000q", "p004e", "p009f", "p0036", "p005s", "p008r", "p00ar",
    ];
    let mut street = scene(&ids);
    // The projected root includes the 25 cm rise on the Cut.
    street.actors[6].position_m = Position::new(8.4, 1.16, 0.0).unwrap();
    let mut app = puppets(&street);
    let roots = ids.map(|id| actor(&mut app, id));
    let meshes = app.world().resource::<Assets<Mesh>>().len();
    walk(&mut app, 8);
    let first = roots.map(|e| app.world().get::<Lantern>(e).unwrap().frame);
    for reverse in [false, true] {
        let world = app.world_mut();
        world
            .query_filtered::<&mut Transform, With<PlayerCamera>>()
            .single_mut(world)
            .unwrap()
            .translation
            .x = if reverse { 10.0 } else { 0.0 };
        walk(&mut app, 3);
        assert_eq!(count::<Lantern>(&mut app), 8);
        assert_eq!(count::<PointLight>(&mut app), 6);
        assert_eq!(count::<Pool>(&mut app), 2);
        let world = app.world();
        let global = |e| world.get::<GlobalTransform>(e).unwrap();
        for (i, root) in roots.into_iter().enumerate() {
            let lamp = world.get::<Lantern>(root).unwrap();
            assert_eq!(lamp.near, if reverse { i >= 2 } else { i < 6 });
            assert_eq!(lamp.frame, first[i]);
            assert_eq!(
                world.get::<Mesh3d>(lamp.frame).unwrap().0,
                world.resource::<LanternAssets>().frame
            );
            if !lamp.near {
                let glow = global(lamp.spill);
                let wick = global(lamp.frame).transform_point(WICK);
                assert!(glow.translation().xz().distance(wick.xz()) < 1e-4);
                assert!((glow.translation().y - global(root).translation().y + 0.866).abs() < 1e-4);
                assert!(glow.up().as_vec3().distance(Vec3::Y) < 1e-5);
                assert!(world.get::<NotShadowCaster>(lamp.spill).is_some());
            }
        }
    }
    let world = app.world_mut();
    let assets = world.resource::<LanternAssets>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    assert!(materials.get(&assets.horn).unwrap().emissive.red > 1.0);
    let glow = materials.get(&assets.glow).unwrap();
    assert!(glow.unlit && glow.alpha_mode == AlphaMode::Add);
    assert_eq!(world.resource::<Assets<Mesh>>().len(), meshes);
    world.despawn(roots[0]);
    world.despawn(roots[7]);
    assert_eq!(count::<Pool>(&mut app), 1);
    assert_eq!(count::<PointLight>(&mut app), 5);
    walk(&mut app, 2);
    assert_eq!(count::<PointLight>(&mut app), 6);
    assert_eq!(count::<Pool>(&mut app), 0);
}

/// On a street that climbs, the light of the farther ones lies along it to its edges.
#[test]
fn a_pool_lies_along_the_street_that_climbs() {
    let ids = [
        "p002t", "p000q", "p004e", "p009f", "p0036", "p005s", "p008r", "p00ar",
    ];
    let mut app = puppets(&scene(&ids));
    app.insert_resource(Ground::on(|at| 0.1 * at.x - 0.06 * at.y));
    walk(&mut app, 8);
    let world = app.world_mut();
    let mut pools = world.query_filtered::<(&GlobalTransform, &ChildOf), With<Pool>>();
    let mut seen = 0;
    for (pool, owner) in pools.iter(world) {
        seen += 1;
        let feet = world.get::<GlobalTransform>(owner.0).unwrap().translation();
        for edge in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let way = pool.transform_point(edge * 1.3) - feet;
            let over = way.y - 0.1 * way.x + 0.06 * way.z - GROUND_Y;
            assert!((over - 0.044).abs() < 0.001, "{over} at {way}");
        }
    }
    assert_eq!(seen, 2);
}

#[test]
fn the_shoulder_load_stays_and_the_offer_grip_and_wave_take_the_right_hand() {
    let mut street = scene(&["p0036", "p002t"]);
    let mut app = puppets(&street);
    let osanne = actor(&mut app, "p0036");
    let holder = street.actors[0].id.clone();
    let other = street.actors[1].id.clone();
    let rig = app.world().get::<BodyRig>(osanne).unwrap();
    let (shoulder, right) = (rig.torso, rig.right_hand);
    let mut goods = app.world_mut().query::<(&HeldProp, &ChildOf)>();
    let mut check = |app: &App, parent, lit| {
        let world = app.world();
        let (load, anchor) = goods.single(world).unwrap();
        assert_eq!(load.visual_key, "firewood");
        assert_eq!(anchor.parent(), parent);
        assert_eq!(world.get::<Lantern>(osanne).is_some(), lit);
    };
    walk(&mut app, 8);
    check(&app, shoulder, true);
    street.offers.push(OfferSnapshot {
        giver_id: holder.clone(),
        target_id: Some(other.clone()),
        item_id: ItemId("fw017".into()),
        created_seq: 1,
    });
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .replace_snapshot(street.clone())
        .unwrap();
    walk(&mut app, 1);
    check(&app, right, false);
    walk(&mut app, 5);
    street.offers.clear();
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .replace_snapshot(street)
        .unwrap();
    walk(&mut app, 1);
    check(&app, shoulder, false); // The arm is still retracting.
    walk(&mut app, 5);
    check(&app, shoulder, true);

    app.world_mut().write_message(HandoverFeedback::TookHold {
        holder: holder.clone(),
        prisoner: other,
    });
    walk(&mut app, 6);
    check(&app, shoulder, false);
    assert!(
        app.world()
            .get::<BodyPoseState>(osanne)
            .unwrap()
            .grip()
            .is_some()
    );
    app.world_mut().write_message(HandoverFeedback::HandOff {
        holder: holder.clone(),
    });
    walk(&mut app, 6);
    check(&app, shoulder, true);
    app.world_mut().write_message(body::PresentGesture {
        actor_id: holder,
        kind: cathedral_sim::GestureKind::Wave,
        target_id: None,
    });
    walk(&mut app, 4);
    check(&app, shoulder, false);
    walk(&mut app, 30);
    check(&app, shoulder, true);
}

#[test]
fn a_sale_reserves_the_reach_and_only_the_loaves_are_goods() {
    let mut street = scene(&["davqn", "p002t"]);
    let mut app = puppets(&street);
    let vendor = actor(&mut app, "davqn");
    let buyer = actor(&mut app, "p002t");
    walk(&mut app, 8);
    assert_eq!(count::<Lantern>(&mut app), 2);
    assert_eq!(count::<HeldProp>(&mut app), 1);
    let stack = street
        .items
        .iter_mut()
        .find(|item| item.id.0 == "lf005")
        .unwrap();
    assert_eq!(stack.kind, "loaf");
    assert_eq!(stack.quantity, 20);
    stack.quantity -= 1;
    let mut sold = stack.clone();
    sold.quantity = 1;
    sold.id = ItemId("sold".into());
    street.actors[1].holds.push(sold.id.clone());
    app.world_mut().write_message(HandoverFeedback::StallSale {
        vendor: street.actors[0].id.clone(),
        buyer: street.actors[1].id.clone(),
        item: sold.id.clone(),
    });
    street.items.push(sold);
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .replace_snapshot(street)
        .unwrap();
    walk(&mut app, 2);
    assert_eq!(count::<HandoverFlight>(&mut app), 1);
    assert_eq!(count::<HeldProp>(&mut app), 1);
    assert!(app.world().get::<Lantern>(vendor).is_none());
    assert!(app.world().get::<Lantern>(buyer).is_some());
    walk(&mut app, 7);
    assert_eq!(count::<HandoverFlight>(&mut app), 0);
    assert_eq!(count::<HeldProp>(&mut app), 2);
    assert!(app.world().get::<Lantern>(vendor).is_none());
    walk(&mut app, 16);
    assert_eq!(count::<Lantern>(&mut app), 2);
    let world = app.world_mut();
    for (loaf, anchor) in world.query::<(&HeldProp, &ChildOf)>().iter(world) {
        assert_eq!(loaf.visual_key, "loaf");
        let root = if loaf.item_id.0 == "sold" {
            buyer
        } else {
            vendor
        };
        assert_eq!(
            anchor.parent(),
            world.get::<BodyRig>(root).unwrap().left_hand
        );
    }
}

#[test]
fn nolls_tread_is_not_a_street_stride() {
    let mut app = puppets(&scene(&["b0nll"]));
    let noll = actor(&mut app, "b0nll");
    for i in 0..10 {
        app.world_mut().get_mut::<Wheelman>(noll).unwrap().tread = Some(Tread {
            phase: i as f32 * 0.07,
            moving: true,
        });
        app.update();
    }
    assert!(app.world().get::<BodyPoseState>(noll).unwrap().walk_blend > 0.99);
    assert_eq!(count::<Lantern>(&mut app), 0);
    app.world_mut().get_mut::<Wheelman>(noll).unwrap().tread = None;
    app.update();
    assert_eq!(count::<Lantern>(&mut app), 0);
    walk(&mut app, 8);
    assert_eq!(count::<Lantern>(&mut app), 1);
}

/// Puppet and lighting test only. The full town checkpoint test owns the
/// walk to these places, the actual occupancies and the two departures.
#[test]
fn hungry_ox_two_pots_and_two_heads_follow_the_walking_player_then_release() {
    use crate::{controller::PlayerController, soundscape::SoundscapePlugin};
    use cathedral_sim::round::hungry_ox::{OUTWARD_YAW, REGULARS};

    let mut street = scene(&["g4ewt", "g8rnn", "p002t"]);
    let bystander = Vec3::new(-242.2, 0.91, -354.4);
    for (a, at) in
        street
            .actors
            .iter_mut()
            .zip([REGULARS[0].1.as_vec3(), REGULARS[1].1.as_vec3(), bystander])
    {
        a.position_m = Position::try_from(at).unwrap();
    }
    let mut app = puppets(&street);
    app.add_plugins(SoundscapePlugin)
        .insert_resource(hands::OxDrinkers([true; 2]))
        .insert_resource(clock(2, 19.0));
    for sample in app
        .world_mut()
        .resource_mut::<MovementInbox>()
        .0
        .values_mut()
    {
        sample.facing_yaw = OUTWARD_YAW as f32;
        sample.seq += 1;
    }
    let roots = ["g4ewt", "g8rnn", "p002t"].map(|id| actor(&mut app, id));
    let joints = roots.map(|e| {
        let rig = app.world().get::<BodyRig>(e).unwrap();
        (rig.head, rig.left_hand)
    });
    let camera = app
        .world_mut()
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(app.world())
        .unwrap();
    let player = app
        .world_mut()
        .spawn((PlayerController::default(), Transform::default()))
        .id();
    let step = |app: &mut App, feet: Vec3, frames: usize| {
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = feet;
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation = feet + Vec3::Y * crate::controller::EYE_OFFSET;
        for _ in 0..frames {
            app.update();
        }
    };
    let facing = |app: &App, i: usize| {
        app.world()
            .get::<GlobalTransform>(joints[i].0)
            .unwrap()
            .forward()
            .x
    };
    let blend = |app: &App, i: usize| {
        app.world()
            .get::<BodyPoseState>(roots[i])
            .unwrap()
            .gaze_blend
    };
    let lane = Vec3::new(-243.4, 0.91, -354.5);
    let at = Vec3::new(-238.93, 0.91, -355.12);
    step(&mut app, lane, 12);
    assert_eq!(count::<PointLight>(&mut app), 1);
    assert_eq!(count::<hands::LadlePot>(&mut app), 2);
    let mut pots = app
        .world_mut()
        .query::<(&Name, &ChildOf, &GlobalTransform)>();
    for i in 0..2 {
        let wrist = joints[i].1;
        let (_, _, pot) = pots
            .iter(app.world())
            .find(|(n, parent, _)| n.as_str() == "Hungry Ox ale" && parent.parent() == wrist)
            .unwrap();
        let palm = app
            .world()
            .get::<GlobalTransform>(wrist)
            .unwrap()
            .transform_point(Vec3::Y * PROP_IN_HAND_Y);
        assert!(palm.distance(pot.translation()) < 0.001 && pot.up().y > 0.96);
        assert_eq!(blend(&app, i), 0.0);
    }
    step(&mut app, at, 5);
    assert!(blend(&app, 0) > 0.3 && blend(&app, 1) == 0.0);
    step(&mut app, at, 16);
    let straight = [facing(&app, 0), facing(&app, 1)];
    assert!(
        straight[0] > 0.38 && straight[1] < -0.5,
        "heads {straight:?}"
    );
    assert_eq!(blend(&app, 2), 0.0);
    step(&mut app, at + Vec3::X * 0.85, 13);
    for (i, x) in straight.into_iter().enumerate() {
        assert!(facing(&app, i) > x + 0.10);
    }
    // A real conversation overrides the glance before the room recovers.
    let now = app.world().resource::<Time>().elapsed_secs_f64();
    app.world_mut()
        .resource_mut::<body::ReflexState>()
        .note_speech(
            street.actors[0].id.clone(),
            Some(street.actors[2].id.clone()),
            "A pot.",
            now,
        );
    step(&mut app, at, 10);
    assert!(facing(&app, 0) < -0.45);
    app.world_mut()
        .resource_mut::<body::ReflexState>()
        .talkers
        .clear();
    step(&mut app, at, 29);
    // The usual unrelated side glance can occur in an idle pose.
    // There must be no residual directed gaze, even on a second pass.
    assert_eq!([blend(&app, 0), blend(&app, 1)], [0.0; 2]);
    step(&mut app, lane, 2);
    step(&mut app, at, 16);
    assert_eq!([blend(&app, 0), blend(&app, 1)], [0.0; 2]);
    app.insert_resource(hands::OxDrinkers([false; 2]));
    app.update();
    assert_eq!(count::<hands::LadlePot>(&mut app), 0);
    assert_eq!(count::<PointLight>(&mut app), 0);
}
