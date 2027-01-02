//! Tests of those who drink on their feet, and of whoever brings it. Those who sit are in
//! `seated/tests/drinkers.rs`.

use std::{path::Path, time::Duration};

use bevy::{asset::AssetPlugin, math::Affine3A, time::TimeUpdateStrategy};
use cathedral_sim::{
    self as sim,
    evening::drinks::{Drink, View},
};

use super::*;
use crate::{
    evening::mug,
    smart_actors::{actors, model::WorldSnapshot},
};

const TICK_MS: u64 = 25;
/// Tobin, and the two who wait on the tables.
const WHO: [&str; 3] = ["bt4hb", "p001e", "p001g"];

pub(in crate::smart_actors::body) fn pot(left: u8, at: Option<usize>, sips: u32, toasts: u32) -> Pot {
    Pot { drink: Drink::Ale, left, at, sips, toasts }
}

struct Lane {
    app: App,
    camera: Entity,
}

impl Lane {
    fn open() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let [assets, lore] = ["assets", "lore"].map(|part| root.join(part));
        let seed = cathedral_backends::world_data::load_world_seed(&assets, &lore).unwrap();
        let town = sim::build_world(&seed, default());
        let player = sim::ActorId::from_raw("player");
        let mut scene = WorldSnapshot::from(&town.public_snapshot(&player));
        scene.actors.retain(|a| a.id.0 == "player" || WHO.contains(&a.id.0.as_str()));
        let held = |item: &_| scene.actors.iter().any(|a| a.holds.contains(item));
        scene.items.retain(|item| held(&item.id));
        scene.offers.clear();
        scene.road_carts.clear();
        scene.marks.clear();
        let mut mirror = WorldMirror::default();
        mirror.replace_snapshot(scene).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(TICK_MS)))
            .insert_resource(mirror)
            .init_resource::<MovementInbox>()
            .init_resource::<ReflexState>()
            .init_resource::<PlayerEvening>()
            .add_message::<WorldLoaded>()
            .configure_sets(PostUpdate, SmartActorSet::Present.before(TransformSystems::Propagate))
            .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
            .add_systems(
                Update,
                (actors::reconcile_actor_views, hands::reconcile_hand_props, animate_body_pose).chain(),
            );
        mug::build(&mut app);
        install(&mut app);
        app.update();
        let camera = app.world_mut().spawn((PlayerCamera, Transform::default())).id();
        let mut lane = Self { app, camera };
        for (nth, who) in WHO.into_iter().enumerate() {
            let root = lane.root(who);
            let at = Transform::from_xyz(200.0 * nth as f32, 0.91, 0.0)
                .with_rotation(Quat::from_rotation_y(0.7));
            lane.app.world_mut().entity_mut(root).insert(at);
        }
        lane
    }

    fn root(&mut self, who: &str) -> Entity {
        let world = self.app.world_mut();
        let mut people = world.query_filtered::<(Entity, &ActorId), With<ActorView>>();
        people.iter(world).find(|(_, id)| id.0 == who).unwrap().0
    }

    fn look_at(&mut self, root: Entity, far: f32) {
        let stands = *self.app.world().get::<Transform>(root).unwrap();
        let eye = Transform::from_translation(stands.transform_point(vec3(0.0, 0.7, -far)));
        self.app.world_mut().entity_mut(self.camera).insert(eye);
    }

    fn says(&mut self, view: View) {
        self.app.world_mut().resource_mut::<PlayerEvening>().view.drinks = view;
    }

    fn has(&mut self, who: &str, pot: Option<Pot>) {
        let pots = pot.map(|pot| (sim::ActorId::from_raw(who), pot)).into_iter().collect();
        self.says(View { pots, ..default() });
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 1_000.0 / TICK_MS as f32).round() as usize {
            self.app.update();
        }
    }

    fn get<C: Component>(&self, of: Entity) -> Option<&C> {
        self.app.world().get::<C>(of)
    }

    fn global(&self, part: Entity) -> Affine3A {
        self.get::<GlobalTransform>(part).unwrap().affine()
    }

    fn named(&mut self, name: &str) -> Vec<Entity> {
        let world = self.app.world_mut();
        let mut all = world.query::<(Entity, &Name)>();
        all.iter(world).filter(|(_, this)| this.as_str() == name).map(|(thing, _)| thing).collect()
    }

    fn is_seen(&self, thing: Entity) -> bool {
        self.get::<Visibility>(thing) == Some(&Visibility::Inherited)
    }
}

#[test]
fn whoever_stands_has_the_pot_in_the_hand_and_lifts_it_to_the_lips() {
    let mut lane = Lane::open();
    for who in WHO {
        let root = lane.root(who);
        lane.look_at(root, 3.0);
        lane.run(0.5);
        lane.has(who, Some(pot(6, None, 0, 0)));
        lane.run(0.5);
        let (mut drank, mut out) = (false, false);
        for (left, sips, toasts) in [(5, 1, 0), (4, 2, 1)] {
            lane.has(who, Some(pot(left, None, sips, toasts)));
            for _ in 0..200 {
                lane.run(0.025);
                let drinker = lane.get::<Drinker>(root).unwrap();
                let (thing, pull) = (drinker.pot, drinker.pull);
                assert!(lane.is_seen(thing), "{who}");
                let rig = lane.get::<BodyRig>(root).unwrap();
                let (palm, head) = (rig.right_palm, rig.head);
                let there = lane.global(thing);
                let hand = lane.global(palm).transform_point3(at_work::SHAFT);
                let off = hand.distance(there.transform_point3(GRIP));
                assert!(off < 0.012, "{who}: the hand is {off} m off at {pull:?}");
                let wrist = lane.get::<Transform>(palm).unwrap().rotation;
                let bent = (wrist * Vec3::NEG_Y).angle_between(Vec3::NEG_Y);
                assert!(bent < 1.25, "{who}: the wrist is bent {bent} at {pull:?}");
                if pull.up >= 1.0 {
                    let lips = lane.global(head).transform_point3(LIPS);
                    let edge = Quat::from_rotation_y(0.25) * Vec3::new(0.0, HIGH, MOUTH_M);
                    let off = there.transform_point3(edge).distance(lips);
                    assert!(off < 0.01, "{who}: the rim is {off} m from the lips");
                    drank |= pull.tip >= 1.0;
                }
                out |= pull.out >= 1.0;
            }
        }
        assert!(drank && out, "{who}: {drank} {out}");
        // It is taken from them, and the hand is open and theirs again.
        lane.has(who, None);
        lane.run(0.6);
        assert!(lane.get::<Drinker>(root).is_none());
        assert!(lane.named("A pot of the Hungry Ox").is_empty());
        let palm = lane.get::<BodyRig>(root).unwrap().right_palm;
        let assets = lane.app.world().resource::<BodyAssets>();
        assert!(lane.get::<Mesh3d>(palm).unwrap().0 != assets.shut_hands[1], "{who}");
    }
}

#[test]
fn nobody_far_off_drinks_and_the_pot_sinks_all_the_same() {
    let mut lane = Lane::open();
    let who = WHO[0];
    let root = lane.root(who);
    lane.look_at(root, 300.0);
    lane.has(who, Some(pot(6, None, 0, 0)));
    lane.run(0.5);
    let full = lane.get::<Mesh3d>(lane.get::<Drinker>(root).unwrap().pot).unwrap().0.clone();
    lane.has(who, Some(pot(1, None, 2, 0)));
    lane.run(8.0);
    let drinker = lane.get::<Drinker>(root).unwrap();
    assert!(!lane.is_seen(drinker.pot) && !drinker.pull.is_on());
    let now = lane.get::<Mesh3d>(drinker.pot).unwrap().0.clone();
    assert!(full != now);
}

#[test]
fn a_round_comes_on_a_board_in_both_hands() {
    let mut lane = Lane::open();
    for who in &WHO[1..] {
        let root = lane.root(who);
        lane.look_at(root, 3.0);
        lane.run(0.5);
        let world = lane.app.world_mut();
        let mut props = world.query::<(Entity, &HeldProp)>();
        let own: Vec<Entity> = props
            .iter(world)
            .filter(|(_, prop)| prop.actor.0 == *who && prop.side == BodySide::Left)
            .map(|(thing, _)| thing)
            .collect();
        let brings = Some((sim::ActorId::from_raw(*who), 5));
        lane.says(View { brings, ..default() });
        lane.run(1.0);
        let [board] = lane.named("A board with pots")[..] else {
            panic!("{who}: no board, or several");
        };
        assert!(lane.is_seen(board));
        assert!(own.iter().all(|thing| !lane.is_seen(*thing)));
        for _ in 0..40 {
            lane.run(0.05);
            let rig = lane.get::<BodyRig>(root).unwrap();
            let there = lane.global(board);
            for (side, palm) in [(-1.0, rig.left_palm), (1.0, rig.right_palm)] {
                let hand = lane.global(palm).transform_point3(at_work::SHAFT);
                let edge = there.transform_point3(Vec3::new(side * BY_THE_EDGE_M, 0.004, 0.02));
                let off = hand.distance(edge);
                assert!(off < 0.012, "{who}: the hand is {off} m from the edge");
            }
            let up = there.transform_vector3(Vec3::Y).normalize();
            assert!(up.y > 0.999, "{who}: the board leans {up}");
        }
        lane.says(View::default());
        lane.run(1.0);
        assert!(lane.named("A board with pots").is_empty());
        assert!(own.iter().all(|thing| lane.is_seen(*thing)));
        assert!(lane.get::<Bearer>(root).is_none());
    }
}
