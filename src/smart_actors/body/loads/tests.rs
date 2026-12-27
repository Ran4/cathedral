//! The people who bring something to the works, each on their own rig and in their own clothes.

use super::*;
use crate::{
    ground::City,
    smart_actors::{
        actors,
        hands::HeldProp,
        model::{MotionSample, WorldSnapshot},
    },
};
use bevy::{asset::AssetPlugin, math::Affine3A, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use std::{path::Path, time::Duration};

const TICK_MS: u64 = 50;
/// As the round has them (`outings.rs`).
const WHO: [(&str, Load); 7] = [
    ("p0002", Load::Yoke),
    ("b1sbb", Load::Sack),
    ("p000d", Load::Plank),
    ("p000i", Load::Yoke),
    ("p000f", Load::Plank),
    ("p007g", Load::Sack),
    ("b3glc", Load::Plank),
];
/// He has a blanket of his own over his arm.
const ANSEL: &str = "p000d";

struct Yard {
    app: App,
    camera: Entity,
}

impl Yard {
    fn open() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let [assets, lore] = ["assets", "lore"].map(|part| root.join(part));
        let seed = cathedral_backends::world_data::load_world_seed(&assets, &lore).unwrap();
        let town = sim::build_world(&seed, default());
        let player = sim::ActorId::from_raw("player");
        let mut scene = WorldSnapshot::from(&town.public_snapshot(&player));
        let comes = |id: &str| WHO.iter().any(|(who, _)| *who == id);
        scene
            .actors
            .retain(|a| a.id.0 == "player" || comes(&a.id.0));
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
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                TICK_MS,
            )))
            .insert_resource(mirror)
            .init_resource::<MovementInbox>()
            .init_resource::<ReflexState>()
            .init_resource::<Bound>()
            .init_resource::<Borne>()
            .add_message::<WorldLoaded>()
            .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
            .add_systems(
                Update,
                (
                    actors::reconcile_actor_views,
                    take_up_and_put_down,
                    hands::reconcile_hand_props,
                    fists::shut,
                    animate_body_pose,
                    hold,
                    sink,
                )
                    .chain(),
            );
        let camera = app.world_mut().spawn((PlayerCamera, Transform::default()));
        let camera = camera.id();
        app.update();
        let mut yard = Self { app, camera };
        // Each in a corner of their own, out of sight of the others.
        for (nth, (who, _)) in WHO.into_iter().enumerate() {
            let root = yard.root(who);
            let at = Transform::from_xyz(200.0 * nth as f32, 0.91, 0.0)
                .with_rotation(Quat::from_rotation_y(0.7));
            yard.app.world_mut().entity_mut(root).insert(at);
        }
        yard
    }

    fn root(&mut self, who: &str) -> Entity {
        let world = self.app.world_mut();
        let mut people = world.query_filtered::<(Entity, &ActorId), With<ActorView>>();
        let mut people = people.iter(world);
        people.find(|(_, id)| id.0 == who).unwrap().0
    }

    fn look_from(&mut self, at: Vec3) {
        let camera = Transform::from_translation(at);
        let world = self.app.world_mut();
        world.entity_mut(self.camera).insert(camera);
    }

    /// How many of these there are, on somebody or on the ground.
    fn things(&mut self, model: &str) -> usize {
        let world = self.app.world_mut();
        let mesh = world.resource::<ItemPropAssets>().model(model);
        let mut all = world.query::<&Mesh3d>();
        all.iter(world).filter(|this| this.0 == mesh).count()
    }

    /// The player three metres before them.
    fn look_at(&mut self, root: Entity) {
        let stands = *self.app.world().get::<Transform>(root).unwrap();
        self.look_from(stands.transform_point(vec3(0.0, 0.7, -3.0)));
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 1_000.0 / TICK_MS as f32).round() as usize {
            for sample in self
                .app
                .world_mut()
                .resource_mut::<MovementInbox>()
                .0
                .values_mut()
            {
                sample.seq += 1;
                sample.gait_phase += sample.speed * 0.036;
            }
            self.app.update();
        }
    }

    /// They have come there, and nobody says so: the last that was heard of them is a step.
    fn arrive(&mut self) {
        for _ in 0..44 {
            self.app.update();
        }
    }

    fn walk(&mut self, who: &str, speed: f32) {
        let mut inbox = self.app.world_mut().resource_mut::<MovementInbox>();
        let sample = inbox.0.entry(ActorId(who.into())).or_insert(MotionSample {
            facing_yaw: 0.7,
            ..default()
        });
        sample.speed = speed;
    }

    fn bind(&mut self, who: &str, load: Option<Load>) {
        let mut bound = self.app.world_mut().resource_mut::<Bound>();
        bound.0.remove(&ActorId(who.into()));
        bound.0.extend(load.map(|load| (ActorId(who.into()), load)));
    }

    fn get<C: Component>(&self, of: Entity) -> Option<&C> {
        self.app.world().get::<C>(of)
    }

    fn global(&self, part: Entity) -> Affine3A {
        self.get::<GlobalTransform>(part).unwrap().affine()
    }

    fn points(&self, thing: Entity) -> Vec<Vec3> {
        let mesh = &self.get::<Mesh3d>(thing).unwrap().0;
        let mesh = self.app.world().resource::<Assets<Mesh>>().get(mesh);
        let points = mesh.unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let there = self.global(thing);
        let points = points.as_float3().unwrap().iter();
        points
            .map(|p| there.transform_point3(Vec3::from_array(*p)))
            .collect()
    }

    fn shut(&self, palms: [Entity; 2]) -> [bool; 2] {
        let assets = self.app.world().resource::<BodyAssets>();
        std::array::from_fn(|k| self.get::<Mesh3d>(palms[k]).unwrap().0 == assets.shut_hands[k])
    }

    fn laid(&mut self) -> Vec<(Entity, Transform)> {
        let world = self.app.world_mut();
        let mut laid = world.query::<(Entity, &Laid)>();
        laid.iter(world)
            .map(|(thing, laid)| (thing, laid.to))
            .collect()
    }

    fn has_their_own(&mut self, who: &str) -> bool {
        let world = self.app.world_mut();
        let mut props = world.query::<&HeldProp>();
        props.iter(world).any(|prop| prop.actor.0 == who)
    }
}

/// Each hand is shut round what it is to hold, on whoever it is, on the way and when they stand. No
/// wrist is bent further than one goes.
#[test]
fn the_hands_are_on_what_is_borne_whoever_bears_it() {
    let mut yard = Yard::open();
    for (who, load) in WHO {
        let root = yard.root(who);
        yard.look_at(root);
        yard.walk(who, 1.2);
        yard.bind(who, Some(load));
        yard.run(1.5);
        for speed in [1.2, 0.0] {
            yard.walk(who, speed);
            for _ in 0..12 {
                yard.run(0.15);
                let thing = yard.get::<Burden>(root).unwrap().thing.unwrap();
                assert_eq!(*yard.get::<Transform>(thing).unwrap(), sits(load), "{who}");
                let rig = yard.get::<BodyRig>(root).unwrap();
                let chest = yard.global(rig.torso);
                let palms = [rig.left_palm, rig.right_palm];
                let shut = yard.shut(palms);
                for (k, palm) in palms.into_iter().enumerate() {
                    let grip = grips(load)[k];
                    assert_eq!(shut[k], grip.is_some(), "{who}: hand {k}");
                    let Some((at, ..)) = grip else {
                        continue;
                    };
                    let hand = yard.global(palm).transform_point3(at_work::SHAFT);
                    let off = hand.distance(chest.transform_point3(at));
                    assert!(off < 3e-3, "{who}: hand {k} is {off} m off");
                    let wrist = yard.get::<Transform>(palm).unwrap().rotation;
                    let bent = (wrist * Vec3::NEG_Y).angle_between(Vec3::NEG_Y);
                    assert!(bent < 1.0, "{who}: wrist {k} is bent {bent}");
                }
                let feet = yard.get::<Transform>(root).unwrap().translation.y + GROUND_Y;
                let low = yard.points(thing).into_iter().map(|p| p.y);
                let low = low.fold(f32::MAX, f32::min) - feet;
                assert!(low > 0.12, "{who}: {load:?} is {low} m over the ground");
            }
        }
    }
}

/// They go on with it to their own place, and let it down there. Then they have what is their own
/// again. What they bring next lies on it, and nobody sees either go.
#[test]
fn a_load_is_put_down_and_ones_own_taken_up_again() {
    let mut yard = Yard::open();
    let root = yard.root(ANSEL);
    yard.look_at(root);
    yard.walk(ANSEL, 1.2);
    yard.run(0.5);
    assert!(yard.has_their_own(ANSEL));
    let mut lies = Vec::new();
    for round in 1..=2 {
        yard.bind(ANSEL, Some(Load::Plank));
        yard.run(1.5);
        assert!(!yard.has_their_own(ANSEL));
        // The round has them there, but they walk still.
        yard.bind(ANSEL, None);
        yard.run(1.0);
        assert!(yard.get::<Burden>(root).unwrap().thing.is_some());
        if round == 1 {
            yard.walk(ANSEL, 0.0);
            yard.run(2.2);
        } else {
            yard.arrive();
        }
        assert!(yard.get::<Burden>(root).is_none());
        assert!(yard.has_their_own(ANSEL));
        let rig = yard.get::<BodyRig>(root).unwrap();
        let palms = [rig.left_palm, rig.right_palm];
        assert_eq!(yard.shut(palms), [false; 2]);
        for palm in palms {
            let hand = yard.get::<Transform>(palm).unwrap().rotation;
            assert!(hand.angle_between(Quat::IDENTITY) < 1e-2, "{hand}");
        }
        let laid = yard.laid();
        // The one that was on the shoulder is gone.
        assert_eq!((laid.len(), yard.things("load_planks")), (round, round));
        let mut low = f32::MAX;
        for (thing, to) in laid {
            assert_eq!(*yard.get::<Transform>(thing).unwrap(), to);
            let points = yard.points(thing).into_iter();
            low = points.map(|p| p.y).fold(low, f32::min);
            lies.push(to.translation.y);
        }
        // Their feet are on the ground, and so is this.
        assert!(low.abs() < 0.01, "{low}");
        yard.walk(ANSEL, 1.2);
    }
    lies.sort_by(f32::total_cmp);
    assert!(
        lies[2] - lies[0] > 0.05,
        "one plank is in the other: {lies:?}"
    );
    yard.look_from(Vec3::new(0.0, 1.6, 900.0));
    yard.run(0.2);
    assert_eq!(yard.things("load_planks"), 0);
}

/// Whoever comes late has turned round before they stood, and does not bear it home again.
#[test]
fn nobody_bears_a_load_away_from_the_works() {
    let mut yard = Yard::open();
    let root = yard.root(ANSEL);
    yard.look_at(root);
    yard.walk(ANSEL, 2.1);
    yard.bind(ANSEL, Some(Load::Plank));
    yard.run(1.5);
    yard.bind(ANSEL, None);
    yard.run(5.0);
    assert!(yard.laid().is_empty());
    yard.run(4.0);
    assert!(yard.get::<Burden>(root).is_none());
    assert_eq!(yard.laid().len(), 1);
}

/// Whoever is far off lets it go without a trace, and so does everybody when another game is loaded.
#[test]
fn nothing_is_left_of_a_load_that_nobody_sees_put_down() {
    let mut yard = Yard::open();
    let root = yard.root(ANSEL);
    for far in [true, false] {
        yard.look_at(root);
        yard.walk(ANSEL, 1.2);
        yard.bind(ANSEL, Some(Load::Plank));
        yard.run(1.5);
        assert_eq!(yard.things("load_planks"), 1);
        if far {
            yard.look_from(Vec3::new(0.0, 1.6, 900.0));
            yard.bind(ANSEL, None);
        } else {
            yard.app.world_mut().write_message(WorldLoaded);
        }
        for _ in 0..20 {
            yard.run(0.05);
            assert!(yard.laid().is_empty(), "far off: {far}");
        }
        assert!(yard.get::<Burden>(root).is_none());
        assert_eq!(yard.things("load_planks"), 0);
    }
}

/// The pails are put down from where they hang and not from beside there. A place where somebody
/// stands is left to them, and all of it lies on the slope of the street at the works, whichever way
/// one stands there.
#[test]
fn what_is_put_down_goes_from_where_it_was_to_the_slope_of_the_street() {
    let mut meshes = Assets::<Mesh>::default();
    let models = hands::models::build(&mut meshes);
    let points = |model: &str| -> Vec<Vec3> {
        let points = meshes.get(&models[model]).unwrap();
        let points = points.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap().iter();
        points.map(|p| Vec3::from_array(*p)).collect()
    };
    let parts = pieces(Load::Yoke);
    let pails = &parts[0];
    let yoke = points("load_yoke");
    for (at, hung) in points("load_pails").iter().zip(&yoke) {
        let off = pails.worn.transform_point(*at).distance(*hung);
        assert!(off < 1e-4, "a pail jumps {off} m");
    }

    let land = Ground::of(City::Terraces);
    let at = vec2(76.125, 55.125);
    for load in [Load::Plank, Load::Sack, Load::Yoke] {
        for eighth in 0..8 {
            let stands = Transform::from_xyz(at.x, land.y(at) - GROUND_Y, at.y)
                .with_rotation(Quat::from_rotation_y(eighth as f32 * TAU / 8.0));
            let alone = place_for(load, &stands, &land, &[stands.translation]);
            let there = [stands.translation, alone.translation + Vec3::Y * 0.9];
            let beside = place_for(load, &stands, &land, &there);
            assert!(alone.translation.distance(beside.translation) > 0.3);
            for place in [alone, beside] {
                let mut low = f32::MAX;
                for piece in pieces(load) {
                    let lies = place * piece.lies;
                    for p in points(piece.model) {
                        let p = lies.transform_point(p);
                        low = low.min(p.y - land.y(p.xz()));
                    }
                }
                assert!(low.abs() < 0.06, "{load:?} is {low} m over the ground");
            }
        }
    }
}
