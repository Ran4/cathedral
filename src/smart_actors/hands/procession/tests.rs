use super::*;
use crate::{
    controller::{CollisionWorld, PlayerCamera},
    scene::CathedralPlugin,
    smart_actors::{
        actors, hands,
        model::{
            ItemId, MotionSample, MovementInbox, WorldMirror, WorldSnapshot, position_from_sim,
            vec3_from_sim,
        },
        targeting::sighting,
    },
};
use bevy::{
    asset::{AssetApp, AssetPlugin},
    light::atmosphere::ScatteringMedium,
    time::TimeUpdateStrategy,
    transform::TransformPlugin,
};
use cathedral_sim::{
    GestureKind,
    round::procession::{PILGRIM, WAIT, WATCH, doors},
    things::Sighting,
};
use std::{path::Path, time::Duration};

/// Render-side inputs only. The checkpoint test walks the full town
/// to these posts. Here we can isolate a stride or a single head shake.
fn puppets() -> App {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let city = cathedral_sim::build_world(&seed, default());
    let mut snapshot =
        WorldSnapshot::from(&city.public_snapshot(&cathedral_sim::ActorId::from_raw("player")));
    snapshot.actors.retain(|a| {
        ["player", PROVOST, PILGRIM].contains(&a.id.0.as_str())
            || BEARERS.contains(&a.id.0.as_str())
    });
    let mut inbox = MovementInbox::default();
    for actor in &mut snapshot.actors {
        let at = match actor.id.0.as_str() {
            PROVOST => WATCH,
            PILGRIM => WAIT,
            "player" => continue,
            who => doors(BEARERS.iter().position(|&b| b == who).unwrap()),
        };
        if actor.id.0 == BEARERS[0] {
            // An everyday carry must return on the *same* snapshot.
            actor.holds.insert(0, ItemId("fw016".into()));
        }
        actor.position_m = position_from_sim(at);
        inbox.0.insert(
            actor.id.clone(),
            MotionSample {
                position: vec3_from_sim(at),
                ..default()
            },
        );
    }
    snapshot
        .items
        .retain(|item| snapshot.actors.iter().any(|a| a.holds.contains(&item.id)));
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(snapshot).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(mirror)
        .insert_resource(inbox)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<body::ReflexState>()
        .init_resource::<GripHolds>()
        .init_resource::<Practice>()
        .add_message::<body::PresentGesture>()
        .add_systems(
            Startup,
            (body::setup_body_assets, hands::setup_item_prop_assets),
        )
        .add_systems(
            Update,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                body::drive_gesture_pose,
                body::animate_body_pose,
                pose,
            )
                .chain(),
        );
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(7.5, 1.6, 88.5)));
    app.update();
    app.update();
    app
}

fn wood(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query::<&hands::HeldProp>()
        .iter(world)
        .any(|p| p.item_id.0 == "fw016")
}

#[test]
fn procession_four_upright_brooms_two_grips_each_and_crakes_free_hand() {
    let mut app = puppets();
    assert!(wood(&mut app));
    app.world_mut().resource_mut::<Practice>().0 = Some(ProcessionPose {
        attempt: 4,
        dismissing: false,
    });
    for n in 1..=16 {
        for (id, sample) in &mut app.world_mut().resource_mut::<MovementInbox>().0 {
            if BEARERS.contains(&id.0.as_str()) {
                sample.seq += 1;
                sample.speed = 1.4;
                sample.gait_phase = n as f32 * 0.38;
            }
        }
        app.update();
        assert!(!wood(&mut app));
        let world = app.world_mut();
        let mut people = world.query::<(&ActorId, &BodyRig, &Kit)>();
        let global = |e| *world.get::<GlobalTransform>(e).unwrap();
        let mut brooms = 0;
        for (id, rig, kit) in people.iter(world) {
            let prop = global(kit.prop);
            let palm = |anchor| {
                prop.affine()
                    .inverse()
                    .transform_point3(global(anchor).transform_point(Vec3::Y * PROP_IN_HAND_Y))
            };
            if id.0 == PROVOST {
                assert!(palm(rig.left_hand).length() < 0.002);
                assert!((prop.transform_point(-Vec3::Y * 1.01).y).abs() < 0.06);
                assert!(kit.bandage.is_some());
                continue;
            }
            assert!(BEARERS.contains(&id.0.as_str()));
            let mesh = &world.get::<Mesh3d>(kit.prop).unwrap().0;
            assert_eq!(
                mesh,
                &world.resource::<ItemPropAssets>().models["rehearsal_broom"]
            );
            let (low, high) = (palm(rig.left_hand), palm(rig.right_hand));
            assert!(low.xz().length() < 0.025 && high.xz().length() < 0.025);
            assert!(high.y - low.y > 0.13);
            let tip = prop.transform_point(Vec3::Y * 1.25);
            let brush = prop.transform_point(-Vec3::Y * 0.72);
            assert!(brush.y > 0.1 && (tip - brush).normalize().y > 0.96);
            assert!(tip.y > global(rig.head).translation().y + 0.35);
            brooms += 1;
        }
        assert_eq!(brooms, 4);
    }
    app.world_mut().resource_mut::<Practice>().0 = Some(ProcessionPose {
        attempt: 4,
        dismissing: true,
    });
    app.world_mut().write_message(body::PresentGesture {
        actor_id: ActorId(PROVOST.into()),
        kind: GestureKind::ShakeHead,
        target_id: None,
    });
    let mut shake = Vec::new();
    let mut sent_back = false;
    for _ in 0..18 {
        app.update();
        let world = app.world_mut();
        let mut people = world.query::<(&ActorId, &BodyRig, &Kit)>();
        let (_, rig, kit) = people
            .iter(world)
            .find(|(id, _, _)| id.0 == PROVOST)
            .unwrap();
        let joint = |entity| world.get::<Transform>(entity).unwrap().rotation;
        shake.push((joint(rig.head) * Vec3::NEG_Z).x);
        assert!((joint(rig.right_thigh) * Vec3::NEG_Y).z < -0.3);
        if kit.reach == 1.0 {
            let global = |e| *world.get::<GlobalTransform>(e).unwrap();
            let hand = global(rig.torso)
                .affine()
                .inverse()
                .transform_point3(global(rig.right_hand).translation());
            assert!(hand.x > 0.45 && hand.z < -0.30);
            sent_back = true;
        }
    }
    assert!(sent_back);
    assert!(
        shake.iter().any(|&a| a > 0.25) && shake.iter().any(|&a| a < -0.25),
        "{shake:?}"
    );
    app.world_mut().resource_mut::<Practice>().0 = None;
    app.update();
    app.update();
    assert!(wood(&mut app));
    let world = app.world_mut();
    assert_eq!(world.query::<&Kit>().iter(world).count(), 0);
    let mut people = world.query::<(&ActorId, &BodyRig)>();
    let (_, crake) = people.iter(world).find(|(id, _)| id.0 == PROVOST).unwrap();
    let thigh = world.get::<Transform>(crake.right_thigh).unwrap().rotation;
    assert!((thigh * Vec3::NEG_Y).z.abs() < 0.12);
}

#[test]
fn procession_can_be_seen_through_the_built_west_doors() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<ScatteringMedium>()
        .init_resource::<CollisionWorld>()
        .add_plugins(CathedralPlugin);
    app.update();
    let masonry = app.world().resource::<CollisionWorld>();
    let eye = |p| vec3_from_sim(p) + Vec3::Y * 0.66;
    let inside = vec3(-2.9, 1.6, 78.0);
    let crake = eye(WATCH);
    let leader = eye(doors(0));
    for i in 0..4 {
        let target = eye(doors(i));
        for (from, forward) in [(inside, vec3(0.40, 0.0, 1.0)), (crake, leader - crake)] {
            assert_eq!(
                sighting(from, forward, target, masonry, &[], false),
                Sighting::Seen
            );
            // The city ray excludes actors. Check the nearer shoulders too.
            for j in 0..i {
                let ray = (target - from).normalize();
                let other = eye(doors(j)) - from;
                assert!((other - ray * ray.dot(other)).length() > 0.30);
            }
        }
    }
    assert_eq!(
        sighting(inside, Vec3::Z, crake, masonry, &[], false),
        Sighting::Seen
    );
    // Same view through the stone beside the doors must fail.
    let wall = vec3(7.0, 1.6, 78.0);
    assert_eq!(
        sighting(wall, Vec3::Z, wall + Vec3::Z * 7.0, masonry, &[], false),
        Sighting::Walled
    );
}
