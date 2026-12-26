use super::*;
use crate::smart_actors::{
    actors,
    model::{ActorControl, ActorSnapshot, ItemId, ItemSnapshot, Position, WorldSnapshot},
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use std::time::Duration;

const WHO: &str = "carrier";

/// Somebody who carries this, or nothing.
fn scene(revision: u64, key: Option<&str>) -> WorldSnapshot {
    let person = |id: &str, control| ActorSnapshot {
        resident: None,
        id: ActorId(id.into()),
        name_for_player: id.into(),
        control,
        position_m: Position::new(0.0, 0.91, 0.0).unwrap(),
        facing_yaw: 0.0,
        appearance: Default::default(),
        holds: vec![],
        active_gesture: None,
        statuses: Vec::new(),
        pockets: Vec::new(),
    };
    let mut carrier = person(WHO, ActorControl::Llm);
    let item = key.map(|key| ItemSnapshot {
        id: ItemId("thing".into()),
        // The hammer has the picture of any other thing, and its kind tells.
        kind: key.into(),
        name: key.into(),
        display_plural: key.into(),
        visual_key: if key == "tool" { "generic" } else { key }.into(),
        quantity: 1,
        metadata: Default::default(),
    });
    carrier
        .holds
        .extend(item.iter().map(|item| item.id.clone()));
    WorldSnapshot {
        world_revision: revision,
        player_id: ActorId("player".into()),
        actors: vec![person("player", ActorControl::Player), carrier],
        items: item.into_iter().collect(),
        offers: vec![],
        road_carts: vec![],
        marks: Vec::new(),
        doors: Vec::new(),
    }
}

/// The hand is shut round the handle of a knife and of a hammer, with the blade up, and open under a
/// loaf and when there is nothing in it.
#[test]
fn a_handle_is_held_in_a_shut_hand_with_the_thumb_up() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_resource::<WorldMirror>()
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            Update,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                shut,
                animate_body_pose,
            )
                .chain(),
        );
    let eye = Transform::from_xyz(0.0, 1.6, 3.0);
    app.world_mut().spawn((PlayerCamera, eye));
    let things = [
        Some("knife"),
        Some("loaf"),
        Some("tool"),
        None,
        Some("knife"),
    ];
    for (revision, key) in (1..).zip(things) {
        let mut mirror = app.world_mut().resource_mut::<WorldMirror>();
        mirror.replace_snapshot(scene(revision, key)).unwrap();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let mut rigs = world.query::<(&ActorId, &BodyRig)>();
        let (_, rig) = rigs.iter(world).find(|(id, _)| id.0 == WHO).unwrap();
        let palm = rig.left_palm;
        let mut props = world.query::<(Entity, &HeldProp)>();
        let prop = props.iter(world).next();
        assert_eq!(
            prop.map(|(_, prop)| prop.visual_key.as_str()),
            key,
            "in hand"
        );
        let mesh = &world.get::<Mesh3d>(palm).unwrap().0;
        let shut = key.is_some_and(hands::has_a_shaft);
        assert_eq!(*mesh == world.resource::<BodyAssets>().left_fist, shut);
        let Some((prop, _)) = prop.filter(|_| shut) else {
            continue;
        };
        let place = |part| world.get::<GlobalTransform>(part).unwrap();
        // The middle of the handle, and a point towards the blade or the head.
        let handle = [0.0, -0.10].map(|x| vec3(x, OVER_THE_PALM_M, 0.0));
        let [middle, end] = handle.map(|at| place(prop).transform_point(at));
        let grip = place(palm).transform_point(turned() * at_work::SHAFT);
        assert!(middle.distance(grip) < 2e-3, "{middle} {grip}");
        assert!(
            end.y > middle.y + 0.08,
            "{key:?} points down: {middle} {end}"
        );
    }
}
