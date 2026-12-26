//! The people of the workshops and the halls on their own rigs, each at their own place.

use super::*;
use crate::smart_actors::{actors, hands, model::WorldSnapshot};
use bevy::{asset::AssetPlugin, ecs::system::RunSystemOnce, time::TimeUpdateStrategy};
use cathedral_sim::{self as sim, round::at_work::PLACES};
use std::{path::Path, time::Duration};

const TICK_MS: u64 = 50;

/// Everybody who has a movement, as the story made them, and a camera.
struct Workshop {
    app: App,
    camera: Entity,
}

fn places() -> impl Iterator<Item = &'static Place> {
    PLACES.iter().filter(|place| is_known(place.craft))
}

impl Workshop {
    fn open() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let [assets, lore] = ["assets", "lore"].map(|part| root.join(part));
        let seed = cathedral_backends::world_data::load_world_seed(&assets, &lore).unwrap();
        let town = sim::build_world(&seed, default());
        let player = sim::ActorId::from_raw("player");
        let mut scene = WorldSnapshot::from(&town.public_snapshot(&player));
        let works = |id: &str| places().any(|place| place.who == id);
        scene
            .actors
            .retain(|a| a.id.0 == "player" || works(&a.id.0));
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
            .init_resource::<AtWork>()
            .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
            .add_systems(
                Update,
                (
                    actors::reconcile_actor_views,
                    hands::reconcile_hand_props,
                    animate_body_pose,
                )
                    .chain(),
            );
        let camera = app.world_mut().spawn((PlayerCamera, Transform::default()));
        let camera = camera.id();
        app.update();
        Self { app, camera }
    }

    /// Stands whoever has this place there, with the player three metres behind them.
    fn at(&mut self, place: &'static Place) -> Entity {
        let world = self.app.world_mut();
        world.resource_mut::<AtWork>().0 = HashSet::from([ActorId(place.who.into())]);
        let mut people = world.query_filtered::<(Entity, &ActorId), With<ActorView>>();
        let (root, _) = people
            .iter(world)
            .find(|(_, id)| id.0 == place.who)
            .unwrap();
        let at = place.at.as_vec3();
        let turned = Quat::from_rotation_y(place.yaw() as f32);
        let stands = Transform::from_translation(at).with_rotation(turned);
        world.entity_mut(root).insert(stands);
        let behind = Transform::from_translation(at + turned * vec3(0.0, 0.7, 3.0));
        world.entity_mut(self.camera).insert(behind);
        let place_them = move |mut commands: Commands, assets: Res<ItemPropAssets>| {
            begin(&mut commands, &assets, root, &stands, place, true);
        };
        world.run_system_once(place_them).unwrap();
        self.run(1.0);
        root
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 1_000.0 / TICK_MS as f32) as usize {
            self.app.update();
        }
    }

    fn set_busy(&mut self, root: Entity, busy: bool) {
        let world = self.app.world_mut();
        world.get_mut::<Worker>(root).unwrap().busy = busy;
    }

    /// Sends them home again.
    fn close(&mut self, root: Entity) {
        self.set_busy(root, false);
        self.run(0.4);
        let world = self.app.world_mut();
        if let Some(tool) = world.entity_mut(root).take::<Worker>().unwrap().tool {
            world.despawn(tool);
        }
        let away = Transform::from_xyz(0.0, 0.91, 5_000.0);
        world.entity_mut(root).insert(away);
        self.run(0.2);
    }

    fn global(&self, part: Entity) -> Affine3A {
        let place = self.app.world().get::<GlobalTransform>(part).unwrap();
        place.affine()
    }

    fn hand_is_shut(&self, palm: Entity) -> bool {
        let world = self.app.world();
        let shut = &world.resource::<BodyAssets>().shut_hands;
        shut.contains(&world.get::<Mesh3d>(palm).unwrap().0)
    }
}

/// Whoever it is and whatever they do, the hands are on it: shut round the tool, or with the
/// fingertips on the glass and the cloth. No wrist is bent further than one goes.
#[test]
fn every_hand_is_at_the_work_whoever_it_belongs_to() {
    let mut shop = Workshop::open();
    for place in places() {
        let root = shop.at(place);
        // The first seconds the back goes down as far as this one needs.
        shop.run(1.5);
        let who = place.who;
        let work = Work::of(place.bench.unwrap());
        let mut moved = [0.0_f32; 2];
        let mut before = [None; 2];
        for _ in 0..52 {
            shop.run(0.25);
            let world = shop.app.world();
            let rig = world.get::<BodyRig>(root).unwrap();
            let (state, worker) = (
                world.get::<BodyPoseState>(root).unwrap(),
                world.get::<Worker>(root).unwrap(),
            );
            assert!(worker.reach == 1.0 && !state.idle_arms.active(), "{who}");
            let now = moment(place.craft, work, clock(state.last_eval, state.seed));
            let stands = world.get::<Transform>(root).unwrap();
            let frame = frame_of(place, stands).compute_affine();
            if let Some(tool) = worker.tool {
                let (is, wanted) = (shop.global(tool), frame * now.tool.compute_affine());
                for at in [Vec3::ZERO, Vec3::Y * 0.2] {
                    let off = is
                        .transform_point3(at)
                        .distance(wanted.transform_point3(at));
                    assert!(off < 2e-3, "{who}: the tool is {off} m off");
                }
            }
            let sides = [
                (rig.left_palm, rig.left_forearm),
                (rig.right_palm, rig.right_forearm),
            ];
            for (k, (palm, forearm)) in sides.into_iter().enumerate() {
                let hand = shop.global(palm);
                let off = match now.hands[k] {
                    Hold::Tool { along, .. } => {
                        assert!(shop.hand_is_shut(palm), "{who}");
                        let tool = shop.global(worker.tool.unwrap()).inverse();
                        let at = tool.transform_point3(hand.transform_point3(SHAFT));
                        at.distance(Vec3::Y * along)
                    }
                    Hold::Flat { at, .. } => {
                        assert!(!shop.hand_is_shut(palm), "{who}");
                        let side = if k == 0 { -1.0 } else { 1.0 };
                        let tips = Quat::from_rotation_y(-side * ROLL_RAD) * FINGERTIPS;
                        hand.transform_point3(tips)
                            .distance(frame.transform_point3(at))
                    }
                };
                assert!(off < 0.015, "{who}: hand {k} is {off} m from its work");
                let down = |part: Affine3A| part.transform_vector3(Vec3::NEG_Y).normalize();
                let bent = down(hand).angle_between(down(shop.global(forearm)));
                assert!(bent < 0.95, "{who}: wrist {k} is bent {bent}");
                let at = hand.translation;
                if let Some(before) = before[k].replace(at) {
                    moved[k] += at.distance(before);
                }
            }
        }
        // It is work and no picture of it.
        assert!(moved[1] > 0.25, "{who} moves {moved:?}");
        shop.close(root);
    }
}

/// Spoken to, they let it be at once, with their hands their own again, and the tool is left where
/// it lies. Nothing jumps on the way there or back.
#[test]
fn whoever_is_spoken_to_lets_the_work_be() {
    let mut shop = Workshop::open();
    for craft in [Craft::Fire, Craft::Glass, Craft::Shears, Craft::Cloth] {
        let place = places().find(|place| place.craft == craft).unwrap();
        let root = shop.at(place);
        shop.run(4.0);
        let rig = shop.app.world().get::<BodyRig>(root).unwrap();
        let joints = [
            rig.left_upper_arm,
            rig.right_upper_arm,
            rig.left_forearm,
            rig.right_forearm,
            rig.torso,
        ];
        let palms = [rig.left_palm, rig.right_palm];
        let turns = |shop: &Workshop| {
            joints.map(|joint| shop.app.world().get::<Transform>(joint).unwrap().rotation)
        };
        for busy in [false, true, false] {
            shop.set_busy(root, busy);
            let mut before = turns(&shop);
            for _ in 0..24 {
                shop.app.update();
                let now = turns(&shop);
                for (a, b) in before.iter().zip(&now) {
                    // The hands are let go in a fifth of a second, which is four of these.
                    assert!(a.angle_between(*b) < 0.95, "{craft:?} {busy}");
                }
                before = now;
            }
            let worker = shop.app.world().get::<Worker>(root).unwrap();
            assert_eq!(worker.reach, if busy { 1.0 } else { 0.0 });
            let shut = palms.iter().any(|&palm| shop.hand_is_shut(palm));
            assert_eq!(shut, busy && worker.tool.is_some(), "{craft:?}");
        }
        let world = shop.app.world();
        let worker = world.get::<Worker>(root).unwrap();
        if let Some(tool) = worker.tool {
            let stands = world.get::<Transform>(root).unwrap();
            let lies = laid(craft, Work::of(place.bench.unwrap()));
            let wanted = frame_of(place, stands) * lies;
            let is = world.get::<Transform>(tool).unwrap();
            assert!(is.translation.distance(wanted.translation) < 1e-4);
        }
        // From far off nobody sees what the hands do, and nothing is left of it.
        shop.set_busy(root, true);
        shop.run(2.0);
        let far = Transform::from_xyz(0.0, 1.6, 900.0);
        shop.app.world_mut().entity_mut(shop.camera).insert(far);
        shop.run(0.2);
        assert!(!shop.app.world().get::<Worker>(root).unwrap().active());
        assert!(palms.iter().all(|&palm| !shop.hand_is_shut(palm)));
        shop.close(root);
    }
}

/// What they carry is put away while they work, and theirs again afterwards. Ewart Bram has wood
/// on his shoulder.
#[test]
fn what_they_carry_is_out_of_the_way() {
    let mut shop = Workshop::open();
    let bram = places().find(|place| place.who == "p007t").unwrap();
    let carried = |shop: &mut Workshop| {
        let world = shop.app.world_mut();
        let mut props = world.query::<&hands::HeldProp>();
        props
            .iter(world)
            .filter(|prop| prop.actor.0 == bram.who)
            .count()
    };
    assert_eq!(carried(&mut shop), 1);
    let root = shop.at(bram);
    assert_eq!(carried(&mut shop), 0);
    shop.app.world_mut().resource_mut::<AtWork>().0.clear();
    shop.close(root);
    assert_eq!(carried(&mut shop), 1);
}

/// An iron lies on the hearth without anybody to hold it, and nobody walks into it.
#[test]
fn a_tool_that_is_left_lies_on_something() {
    for place in places().filter(|place| tool(place.craft).is_some()) {
        let bench = place.bench.unwrap();
        let lies = laid(place.craft, Work::of(bench));
        let long = [0.24, 0.98][usize::from(place.craft == Craft::Fire)];
        let ends = [0.0, long].map(|along| lies.transform_point(Vec3::Y * along));
        // Its weight is on the hearth or the table.
        let middle = (ends[0] + ends[1]) * 0.5;
        assert!(-middle.z > bench.edge as f32, "{}: {middle}", place.who);
        for at in ends {
            let over = at.y - Work::of(bench).up;
            assert!((0.005..0.04).contains(&over), "{}: {over}", place.who);
            assert!(at.xz().length() > 0.40, "{}: {at}", place.who);
        }
    }
}
