use super::*;
use crate::smart_actors::{
    actors,
    hands::{self, HeldProp},
    model::{MotionSample, WorldSnapshot},
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim::round::spare_shadow::MOTHERS;
use std::{path::Path, time::Duration};

fn child_space(child: Transform, at: Vec3) -> Vec3 {
    child.rotation.inverse() * (at - child.translation)
}

#[test]
fn spare_shadow_both_palms_follow_the_wrap_through_a_continuous_reach() {
    let mut previous = [Vec3::ZERO; 2];
    let mut previous_rotation = [Quat::IDENTITY; 2];
    let mut high = 0.0;
    for frame in 0..=120 {
        let u = frame as f32 / 120.0;
        let child = bundle(u);
        let head = child.transform_point(Vec3::Y * 0.17);
        if frame == 0 {
            assert!(head.x < -0.15 && head.y > child.translation.y);
            assert!((child.rotation * Vec3::NEG_Z).y > 0.8);
        }
        assert!(head.y > high);
        high = head.y;
        for (i, sign) in [-1.0, 1.0].into_iter().enumerate() {
            let [upper, fore, hand] = supporting_arm(child, u, sign);
            let shoulder = Vec3::new(SHOULDER_X * sign, SHOULDER_Y, 0.0);
            let elbow = shoulder + upper * Vec3::Y * ELBOW_Y;
            let wrist = elbow + (upper * fore) * Vec3::Y * WRIST_Y;
            let palm = wrist + (upper * fore * hand) * PALM_CENTRE;
            let p = child_space(child, palm);
            assert!((p.y + sign * (0.127 - 0.079 * u)).abs() < 0.001);
            // The palm centre stands one hand thickness outside the wrap.
            assert!((0.095..=0.124).contains(&p.xz().length()), "{frame} {p:?}");
            assert!(p.z >= -0.001 && sign * p.x >= -0.001);
            assert!(wrist.z < -0.08 && sign * elbow.x > 0.10);
            if frame > 0 {
                assert!(previous[i].distance(palm) < 0.012);
                assert!(previous_rotation[i].dot(upper * fore * hand).abs() > 0.998);
            }
            previous[i] = palm;
            previous_rotation[i] = upper * fore * hand;
            if frame == 120 {
                assert!(wrist.distance(shoulder) > 0.48);
                assert!(palm.z < -0.44 && palm.y > SHOULDER_Y + 0.20);
            }
        }
    }
    assert!(high > NECK_JOINT_Y + HEAD_CENTER_ABOVE_NECK + HEAD_HALF_HEIGHT);
    let toward_glass = Vec3::new(0.0, 20.0, -46.8).normalize();
    assert!((bundle(1.0).rotation * Vec3::NEG_Z).dot(toward_glass) > 0.99);
}

/// Real presentation snapshots and props. Only the motion input is
/// controlled here. The full walking test lives with engine checkpoints.
fn puppets() -> App {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let city = cathedral_sim::build_world(&seed, default());
    let mut snapshot =
        WorldSnapshot::from(&city.public_snapshot(&cathedral_sim::ActorId::from_raw("player")));
    snapshot
        .actors
        .retain(|a| a.id.0 == "player" || a.id.0 == "p0036" || MOTHERS.contains(&a.id.0.as_str()));
    snapshot
        .items
        .retain(|item| snapshot.actors.iter().any(|a| a.holds.contains(&item.id)));
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(snapshot).unwrap();
    let mut inbox = MovementInbox::default();
    for actor in mirror.actors() {
        inbox.0.insert(
            actor.id.clone(),
            MotionSample {
                position: actor.position_m.into(),
                ..default()
            },
        );
    }
    let at = inbox.0[&ActorId("p0048".into())].position + Vec3::Z * 2.0;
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
        .init_resource::<ReflexState>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            PostUpdate,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                animate_body_pose,
            )
                .chain()
                .after(TransformSystems::Propagate),
        );
    install(&mut app);
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_translation(at)));
    app.update();
    app.update();
    app
}

fn has_wood(app: &mut App, item: &str) -> bool {
    let world = app.world_mut();
    world
        .query::<&HeldProp>()
        .iter(world)
        .any(|p| p.item_id.0 == item && p.visual_key == "firewood")
}

#[test]
fn spare_shadow_real_rigs_wear_linen_only_at_prayer_and_return_the_firewood() {
    let mut app = puppets();
    assert!(has_wood(&mut app, "fw016"));
    let actor_count = app.world().resource::<WorldMirror>().actors().count();
    for lift in [Some(0.0), Some(0.5), Some(1.0), Some(0.0), None] {
        for (id, sample) in &mut app.world_mut().resource_mut::<MovementInbox>().0 {
            if mother_index(&id.0).is_some() {
                sample.swaddle_lift = lift;
                sample.seq += 1;
            }
        }
        app.update();
        app.update();
        // Another wood carrier keeps her shoulder load throughout.
        assert!(has_wood(&mut app, "fw017"));
        assert_eq!(has_wood(&mut app, "fw016"), lift.is_none());
        let world = app.world_mut();
        let mut women = world.query::<(&ActorId, &BodyRig, &Cradle)>();
        assert_eq!(women.iter(world).count(), 4);
        let mut portraits = HashSet::new();
        for (id, rig, kit) in women.iter(world) {
            assert_eq!(kit.stole.is_some(), id.0 == "p004e");
            portraits.insert(
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(rig.head)
                    .unwrap()
                    .0
                    .id(),
            );
            for part in [kit.child, kit.gown, kit.wimple]
                .into_iter()
                .chain(kit.stole)
            {
                assert_eq!(
                    *world.get::<Visibility>(part).unwrap() == Visibility::Hidden,
                    lift.is_none()
                );
                assert!(world.get::<VisibilityRange>(part).is_some());
            }
            for garment in std::iter::once(kit.work_skirt).chain(rig.headgear) {
                assert_eq!(
                    *world.get::<Visibility>(garment).unwrap() == Visibility::Hidden,
                    lift.is_some()
                );
            }
            if let Some(u) = lift {
                let child = *world.get::<Transform>(kit.child).unwrap();
                assert_eq!(child, bundle(u));
                let global = |e| world.get::<GlobalTransform>(e).unwrap().affine();
                for palm in kit.palms {
                    let p = global(kit.child)
                        .inverse()
                        .transform_point3(global(palm).transform_point3(PALM_CENTRE));
                    assert!((0.095..0.124).contains(&p.xz().length()), "{} {p:?}", id.0);
                }
            } else {
                for palm in kit.palms {
                    assert_eq!(
                        world.get::<Transform>(palm).unwrap().rotation,
                        Quat::IDENTITY
                    );
                }
            }
        }
        assert_eq!(portraits.len(), 4);
        let mirror = world.resource::<WorldMirror>();
        assert_eq!(mirror.actors().count(), actor_count);
        assert!(
            mirror
                .actor(&ActorId("p0048".into()))
                .unwrap()
                .holds
                .iter()
                .any(|i| i.0 == "fw016")
        );
    }
}
