use super::*;
use crate::smart_actors::{
    hands::{HeldProp, tests::prop_app},
    model::{ActorId, MotionSample, MovementInbox, WorldMirror, WorldSnapshot, item_id_from_sim},
};
use cathedral_sim::round::pie_basket::{ASHE, Corner, IDONEA};

const OSANNE: &str = "p0048";

fn hands(city: &cathedral_sim::World) -> WorldSnapshot {
    let mut snapshot =
        WorldSnapshot::from(&city.public_snapshot(&cathedral_sim::ActorId::from_raw("player")));
    snapshot
        .actors
        .retain(|a| ["player", IDONEA, ASHE, OSANNE].contains(&a.id.0.as_str()));
    snapshot
        .items
        .retain(|it| snapshot.actors.iter().any(|a| a.holds.contains(&it.id)));
    snapshot
}

// Isolate the actual bodies and their opening hands for the pose system.
// The full town and the decision to walk are in the checkpoint test.
fn bodies() -> (App, Entity, cathedral_sim::World) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&path.join("assets"), &path.join("lore"))
            .unwrap();
    let city = cathedral_sim::build_world(&seed, default());
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(hands(&city)).unwrap();
    let mut app = prop_app(mirror);
    app.add_systems(Update, draw_cloth.after(body::animate_body_pose));
    let world = app.world_mut();
    let (root, at) = world
        .query::<(Entity, &ActorId, &Transform)>()
        .iter(world)
        .find_map(|(e, id, t)| (id.0 == IDONEA).then_some((e, t.translation)))
        .unwrap();
    world
        .query_filtered::<&mut Transform, With<crate::controller::PlayerCamera>>()
        .single_mut(world)
        .unwrap()
        .translation = at + vec3(0., 0.6, 2.);
    app.insert_resource(Trade(Some(Basket {
        corner: Corner::NorthRow,
        stage: Stage::Selling,
    })));
    for _ in 0..10 {
        app.update();
    }
    (app, root, city)
}

fn inspect(world: &World, root: Entity) -> (Entity, f32, Vec3) {
    let rig = world.get::<BodyRig>(root).unwrap();
    let kit = world.get::<Kit>(root).unwrap();
    let global = |e| *world.get::<GlobalTransform>(e).unwrap();
    let load = global(kit.willow).affine().inverse();
    let hand = |e| load.transform_point3(global(e).transform_point(Vec3::Y * PROP_IN_HAND_Y));
    assert!(hand(rig.left_hand).length() < 0.001);
    let up = load.transform_vector3(global(rig.torso).affine().transform_vector3(Vec3::Y));
    assert!(up.normalize().dot(Vec3::Y) > 0.999, "{up:?}");
    let meshes = world.resource::<ItemPropAssets>();
    let fabric = &world.get::<Mesh3d>(kit.cloth).unwrap().0;
    let covered = fabric == meshes.pie_cloth.last().unwrap();
    assert_eq!(
        *world.get::<Visibility>(kit.pastry).unwrap() == Visibility::Hidden,
        covered
    );
    if kit.draw == 0. {
        assert_eq!(fabric, &meshes.pie_cloth[0]);
    } else if kit.draw == 1. {
        assert!(covered);
    }
    (kit.willow, kit.draw, hand(rig.right_hand))
}

fn check_display(world: &World, root: Entity) {
    use bevy::mesh::VertexAttributeValues;
    let kit = world.get::<Kit>(root).unwrap();
    let assets = world.resource::<Assets<Mesh>>();
    let linen = &world.resource::<ItemPropAssets>().pie_cloth;
    let points = |handle: &Handle<Mesh>| {
        let mesh = assets.get(handle).unwrap();
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing vertices")
        };
        p.iter().copied().map(Vec3::from_array).collect::<Vec<_>>()
    };
    let pies = points(&world.get::<Mesh3d>(kit.pastry).unwrap().0);
    let open = points(&linen[0]);
    let closed = points(linen.last().unwrap());
    // Sample all six lids above the rim. Each must have fabric over it
    // only when drawn, and the hem must hang outside the front wall.
    for x in [-0.134, 0., 0.134] {
        for z in [-0.066, 0.066] {
            let near = |p: &Vec3| (p.x - x).hypot(p.z - z) < 0.027;
            assert!(pies.iter().any(|p| near(p) && p.y > -0.14));
            assert!(!open.iter().any(|p| near(p)));
            assert!(closed.iter().any(|p| near(p) && p.y > -0.13));
        }
    }
    assert!(closed.iter().any(|p| p.z < -0.20 && p.y < -0.30));
}

#[test]
fn six_pies_under_one_moving_hem_stay_in_the_hand_through_walk_and_turn() {
    let (mut app, root, _) = bodies();
    check_display(app.world(), root);
    let (bow, open, _) = inspect(app.world(), root);
    assert_eq!(open, 0.);
    let world = app.world_mut();
    assert_eq!(world.query::<&Kit>().iter(world).count(), 1);
    let mut last = 0.;
    for stage in [
        Stage::Covering,
        Stage::Walking,
        Stage::LookingBack,
        Stage::Selling,
    ] {
        let corner = if stage == Stage::Covering {
            Corner::NorthRow
        } else {
            Corner::Mouth
        };
        app.world_mut().resource_mut::<Trade>().0 = Some(Basket { stage, corner });
        let mut reached = false;
        for n in 1..=16 {
            let mut inbox = app.world_mut().resource_mut::<MovementInbox>();
            let sample = inbox
                .0
                .entry(ActorId(IDONEA.into()))
                .or_insert_with(MotionSample::default);
            sample.seq += 1;
            sample.speed = if stage == Stage::Walking { 2.1 } else { 0. };
            sample.gait_phase += sample.speed * 0.075 * 0.67;
            if stage == Stage::LookingBack {
                sample.facing_yaw += 0.15;
            }
            app.update();
            let (same, draw, hand) = inspect(app.world(), root);
            assert_eq!(same, bow, "{stage:?} tick {n}");
            match stage {
                Stage::Covering => assert!(draw >= last),
                Stage::Selling => assert!(draw <= last),
                _ => assert_eq!(draw, 1.),
            }
            if (0.36..0.64).contains(&draw) {
                assert!(
                    (hand.x - 0.135).abs() < 0.01 && (-0.12..-0.06).contains(&hand.y),
                    "{hand:?}"
                );
                reached = true;
            }
            last = draw;
        }
        assert_eq!(reached, matches!(stage, Stage::Covering | Stage::Selling));
        assert_eq!(last, if stage == Stage::Selling { 0. } else { 1. });
    }
    app.world_mut().resource_mut::<Trade>().0 = None;
    app.update();
    assert!(app.world().get::<Kit>(root).is_none());
    assert!(app.world().get::<Mesh3d>(bow).is_none());
}

#[test]
fn a_real_load_displaces_the_basket_and_offers_and_custody_keep_the_right_arm() {
    let (mut app, root, mut city) = bodies();
    let old = inspect(app.world(), root).0;
    let id = ActorId(IDONEA.into());
    // Transfer the real stick from Osanne. Every published state has
    // exactly one owner, including before the load and after acceptance.
    let [osanne, seller, player] = [OSANNE, IDONEA, "player"].map(cathedral_sim::ActorId::from_raw);
    let stick = cathedral_sim::ItemId::from_raw("fw016");
    let wood = item_id_from_sim(&stick);
    city.transfer_item_quantity(&osanne, &seller, &stick, 1, "load")
        .unwrap();
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .replace_snapshot(hands(&city))
        .unwrap();
    app.update();
    let world = app.world_mut();
    assert!(world.get::<Kit>(root).is_none() && world.get::<Mesh3d>(old).is_none());
    let mut props = world.query::<&HeldProp>();
    assert!(
        props
            .iter(world)
            .any(|p| p.actor == id && p.side == BodySide::Left && p.item_id == wood)
    );

    city.offers.insert(
        stick.clone(),
        cathedral_sim::Offer {
            giver_id: seller.clone(),
            target_id: Some(player.clone()),
            item_id: stick.clone(),
            quantity: 1,
            created_seq: 1,
        },
    );
    world
        .resource_mut::<WorldMirror>()
        .replace_snapshot(hands(&city))
        .unwrap();
    app.update();
    let world = app.world_mut();
    assert!(world.get::<Kit>(root).is_some());
    assert!(
        props
            .iter(world)
            .any(|p| p.actor == id && p.side == BodySide::Right && p.item_id == wood)
    );
    assert!(!world.get::<BodyPoseState>(root).unwrap().can_draw_linen());

    let received = city
        .transfer_offered_item(&seller, &player, &stick, 1, "accept")
        .unwrap();
    city.offers.remove(&stick);
    assert!(city.characters[&player].holds().contains(&received));
    assert!(!city.characters[&seller].holds().contains(&stick));
    world
        .resource_mut::<WorldMirror>()
        .replace_snapshot(hands(&city))
        .unwrap();
    for _ in 0..10 {
        app.update();
    }
    let grip = Some(vec3(140., 1.4, 302.));
    let world = app.world_mut();
    assert!(world.get::<BodyPoseState>(root).unwrap().can_draw_linen());
    world.get_mut::<BodyPoseState>(root).unwrap().set_grip(grip);
    world.resource_mut::<Trade>().0.as_mut().unwrap().stage = Stage::Covering;
    for _ in 0..7 {
        app.update();
    }
    let pose = app.world().get::<BodyPoseState>(root).unwrap();
    assert_eq!(pose.grip(), grip);
    assert!(!pose.can_draw_linen());
    let (_, draw, hand) = inspect(app.world(), root);
    assert!(
        (0.3..0.7).contains(&draw) && hand.length() > 0.25,
        "{hand:?}"
    );
}
