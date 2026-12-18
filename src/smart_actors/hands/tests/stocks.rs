use super::*;
use crate::{
    city::pillory::{DEPTH, SEAM, WRIST, impact_point},
    smart_actors::model::{position_from_sim, vec3_from_sim},
};
use cathedral_sim::{
    custody::pillory::{ATTENDANT, AUBIN, FACING, FEET},
    round::hangman::GILE,
};

#[test]
fn pillory_rigs_fit_the_stock_and_borrow_one_ladle_then_restore_the_hands() {
    // Use the two shipped builds and their actual body proportions.
    // These are render inputs. The checkpoint test gets them here on foot.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&path.join("assets"), &path.join("lore"))
            .unwrap();
    let town = cathedral_sim::build_world(&seed, Default::default());
    let snapshot =
        WorldSnapshot::from(&town.public_snapshot(&cathedral_sim::ActorId::from_raw("player")));
    let mut aubin = actor(AUBIN, &["bread"]);
    let mut gile = actor(GILE, &["sticks", "fruit"]);
    for who in [&mut aubin, &mut gile] {
        who.appearance = snapshot
            .actors
            .iter()
            .find(|a| a.id == who.id)
            .unwrap()
            .appearance
            .clone();
    }
    aubin.position_m = position_from_sim(FEET + cathedral_sim::Vec3::Z * 0.044);
    aubin.facing_yaw = FACING as f32;
    gile.position_m = position_from_sim(ATTENDANT);
    let delta = FEET + cathedral_sim::Vec3::X * 0.45 - ATTENDANT;
    gile.facing_yaw = (-delta.x).atan2(-delta.z) as f32;
    let mirror = mirror_with(
        vec![aubin, gile],
        vec![
            item("bread", "loaf", "loaf"),
            item("sticks", "firewood", "firewood"),
            item("fruit", "apple", "apple"),
        ],
        vec![OfferSnapshot {
            item_id: ItemId("fruit".into()),
            giver_id: ActorId(GILE.into()),
            target_id: Some(ActorId("player".into())),
            created_seq: 5,
        }],
    );
    let mut app = prop_app(mirror);
    app.add_systems(Update, pillory::pose.after(body::animate_body_pose))
        .insert_resource(pillory::Duty {
            day: Some(2),
            serving: true,
            sounds: true,
        });
    let world = app.world_mut();
    let mut people = world.query::<(Entity, &ActorId, &BodyRig, &pillory::Kit)>();
    let mut held = world.query::<&HeldProp>();
    let mut pails = world.query::<&DrawnPail>();
    let mut pots = world.query::<&LadlePot>();
    let mut camera =
        world.query_filtered::<&mut Transform, With<crate::controller::PlayerCamera>>();
    camera.single_mut(world).unwrap().translation = impact_point() + Vec3::X * 2.8;
    let at = vec3_from_sim(FEET);
    let mut props = Vec::new();
    for _ in 0..6 {
        app.update();
        let world = app.world();
        assert_eq!(people.iter(world).count(), 2);
        let offer = held.single(world).unwrap();
        assert!(
            offer.actor.0 == GILE && offer.item_id.0 == "fruit" && offer.side == BodySide::Right
        );
        let global = |e| *world.get::<GlobalTransform>(e).unwrap();
        for (root, id, rig, &pillory::Kit(prop)) in people.iter(world) {
            let parent = world.get::<ChildOf>(prop).unwrap().parent();
            let key = if id.0 == AUBIN {
                assert_eq!(parent, root);
                for (fore, palm, side) in [
                    (rig.left_forearm, rig.left_hand, -1.0),
                    (rig.right_forearm, rig.right_hand, 1.0),
                ] {
                    let through = global(fore).transform_point(Vec3::NEG_Y * 0.195);
                    let goal = vec3(at.x + DEPTH, SEAM, at.z + side * WRIST);
                    assert!(through.distance(goal) < 0.002, "{through:?} {goal:?}");
                    assert!(global(palm).translation().x > goal.x + 0.072);
                }
                let face = global(rig.head).transform_point(vec3(0.0, 0.119, -0.082));
                assert!(face.x > at.x + DEPTH + 0.09 && (face.y - SEAM).abs() < 0.125);
                assert!((impact_point().z - face.z - 0.253).abs() < 0.002);
                let eye = global(prop).translation();
                assert!(eye.x > at.x + DEPTH + 0.06 && (eye.y - 0.889).abs() < 0.002);
                assert!((eye.z - at.z).abs() < 0.002);
                "liars_stone"
            } else {
                assert_eq!(parent, rig.left_hand);
                let palm = global(rig.left_hand).transform_point(Vec3::Y * PROP_IN_HAND_Y);
                assert!(global(prop).translation().distance(palm) < 1e-4);
                let up = global(prop).affine().transform_vector3(Vec3::Y);
                assert!(up.normalize().dot(Vec3::Y) > 0.992);
                let bowl = global(prop).transform_point(vec3(0.0, 0.038, -0.541));
                assert!(
                    (1.0..1.26).contains(&bowl.y) && bowl.x > at.x + DEPTH + 0.2,
                    "{bowl:?}"
                );
                assert!(bowl.distance(at) < 1.18, "{bowl:?}");
                "water_ladle"
            };
            assert_eq!(
                world.get::<Mesh3d>(prop).unwrap().0,
                world.resource::<ItemPropAssets>().models[key]
            );
            if !props.contains(&prop) {
                props.push(prop);
            }
        }
    }
    assert_eq!(props.len(), 2);
    // Even a conflicting projection cannot double a borrowed left hand.
    app.insert_resource(Pails(
        [cathedral_sim::ActorId::from_raw(GILE)]
            .into_iter()
            .collect(),
    ));
    app.update();
    assert_eq!(people.single(app.world()).unwrap().1.0, AUBIN);
    assert_eq!(pails.iter(app.world()).count(), 1);
    app.world_mut().resource_mut::<Pails>().0.clear();
    app.insert_resource(pillory::Duty::default())
        .insert_resource(HangmanAle(true));
    app.update();
    assert!(pails.iter(app.world()).next().is_none());
    assert_eq!(pots.iter(app.world()).count(), 1);
    assert!(people.iter(app.world()).next().is_none());
    assert!(
        props
            .into_iter()
            .all(|e| app.world().get_entity(e).is_err())
    );
    app.world_mut().resource_mut::<HangmanAle>().0 = false;
    for _ in 0..6 {
        app.update();
    }
    assert_eq!(held.iter(app.world()).count(), 3);
    let world = app.world_mut();
    let mut bodies = world.query::<(&ActorId, &BodyRig)>();
    let (_, rig) = bodies.iter(world).find(|(id, _)| id.0 == AUBIN).unwrap();
    assert!(
        world
            .get::<GlobalTransform>(rig.head)
            .unwrap()
            .translation()
            .y
            > 1.40
    );
}
