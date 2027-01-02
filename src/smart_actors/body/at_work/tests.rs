//! The people of the workshops and the halls on their own rigs, each at their own place.

use super::*;
use crate::smart_actors::{
    actors, hands,
    model::{ItemId, ItemSnapshot, WorldSnapshot},
    music::Score,
};
use bevy::{asset::AssetPlugin, ecs::system::RunSystemOnce, time::TimeUpdateStrategy};
use cathedral_sim::{
    self as sim,
    music::{Company, Tune},
    round::{at_work::PLACES, ox_staff, players},
};
use std::{path::Path, sync::Arc, time::Duration};

const TICK_MS: u64 = 50;
/// He is given a knife of his own.
const VELL: &str = "p004j";

/// Everybody who has a movement, as the story made them, and a camera.
struct Workshop {
    app: App,
    camera: Entity,
}

fn places() -> impl Iterator<Item = &'static Place> {
    let all = PLACES.iter().chain(players::PLACES.iter());
    let all = all.chain(ox_staff::PLACES.iter());
    all.filter(|place| is_known(place.craft))
}

/// The same with who is at each. At the long board of the Hungry Ox it is whoever plays, tall or short.
fn everybody() -> impl Iterator<Item = (&'static str, &'static Place)> {
    let works = places().map(|place| (place.who, place));
    works.chain(["e1skl", "p0069", "p006h", "p004j"].map(|who| (who, &THE_LONG_BOARD)))
}

/// What is played at this place, from so long ago.
fn a_tune_for(place: &Place, now: f64, ago: f64) -> Option<Piece> {
    let company = Company::of(&sim::ActorId::from_raw(place.who))?;
    let score = Arc::new(Score::new(Tune::TheDryRace, company));
    Some(Piece {
        tune: Tune::TheDryRace,
        began: now - ago,
        since: now - ago,
        cut: None,
        score,
    })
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
        let knife = ItemId("a knife of his own".into());
        let vell = scene.actors.iter_mut().find(|a| a.id.0 == VELL).unwrap();
        vell.holds = vec![knife.clone()];
        scene.items.push(ItemSnapshot {
            id: knife,
            kind: "knife".into(),
            name: "knife".into(),
            display_plural: "knives".into(),
            visual_key: "knife".into(),
            quantity: 1,
            metadata: default(),
        });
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
            .init_asset::<figures::ClothesMaterial>()
            .init_asset::<SkinnedMeshInverseBindposes>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                TICK_MS,
            )))
            .insert_resource(mirror)
            .init_resource::<MovementInbox>()
            .init_resource::<ReflexState>()
            .init_resource::<AtWork>()
            .init_resource::<Blow>()
            .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
            .add_systems(
                Update,
                (
                    actors::reconcile_actor_views,
                    hands::reconcile_hand_props,
                    fists::shut,
                    animate_body_pose,
                    tell_of_blows,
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
        self.with(place.who, place)
    }

    /// The same with somebody else there.
    fn with(&mut self, who: &str, place: &'static Place) -> Entity {
        let world = self.app.world_mut();
        world.resource_mut::<AtWork>().0 = HashSet::from([ActorId(who.into())]);
        let mut people = world.query_filtered::<(Entity, &ActorId), With<ActorView>>();
        let (root, _) = people
            .iter(world)
            .find(|(_, id)| id.0 == who)
            .unwrap();
        let at = place.at.as_vec3();
        let turned = Quat::from_rotation_y(place.yaw() as f32);
        let stands = Transform::from_translation(at).with_rotation(turned);
        world.entity_mut(root).insert(stands);
        let behind = Transform::from_translation(at + turned * vec3(0.0, 0.7, 3.0));
        world.entity_mut(self.camera).insert(behind);
        let place_them = move |mut commands: Commands, assets: Res<ItemPropAssets>| {
            let worker = Worker::at(place, City::Level, true);
            worker.begin(&mut commands, &assets, root, &stands, &[]);
        };
        world.run_system_once(place_them).unwrap();
        let now = world.resource::<Time>().elapsed_secs_f64();
        world.get_mut::<Worker>(root).unwrap().piece = a_tune_for(place, now, 2.0);
        self.run(1.0);
        root
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 1_000.0 / TICK_MS as f32) as usize {
            self.app.update();
        }
    }

    fn worker(&self, root: Entity) -> &Worker {
        self.app.world().get::<Worker>(root).unwrap()
    }

    fn set_busy(&mut self, root: Entity, busy: bool) {
        let world = self.app.world_mut();
        world.get_mut::<Worker>(root).unwrap().busy = busy;
    }

    /// Sends them home again.
    fn close(&mut self, root: Entity) {
        self.set_busy(root, false);
        self.app.world_mut().get_mut::<Worker>(root).unwrap().stays = false;
        self.run(1.0);
        assert!(!self.worker(root).active());
        let world = self.app.world_mut();
        let worker = world.entity_mut(root).take::<Worker>().unwrap();
        for tool in worker.tools.into_iter().flatten() {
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

    /// Whether this hand is one of these.
    fn is(&self, palm: Entity, these: impl Fn(&BodyAssets) -> [Handle<Mesh>; 2]) -> bool {
        let world = self.app.world();
        let mesh = &world.get::<Mesh3d>(palm).unwrap().0;
        these(world.resource::<BodyAssets>()).contains(mesh)
    }

    fn hand_is_shut(&self, palm: Entity) -> bool {
        self.is(palm, |assets| assets.shut_hands.clone())
    }

    /// Every corner of a hand, as it is drawn.
    fn corners(&self, palm: Entity) -> Vec<Vec3> {
        let world = self.app.world();
        let mesh = &world.get::<Mesh3d>(palm).unwrap().0;
        let mesh = world.resource::<Assets<Mesh>>().get(mesh).unwrap();
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let hand = self.global(palm);
        let here = |p: &[f32; 3]| hand.transform_point3(Vec3::from_array(*p));
        points.as_float3().unwrap().iter().map(here).collect()
    }

    /// How far over `at` a hand is, where it comes nearest. `up` is the way out of what it lies on.
    fn over(&self, palm: Entity, at: Vec3, up: Vec3) -> f32 {
        let points = self.corners(palm).into_iter();
        points.map(|p| (p - at).dot(up)).fold(f32::MAX, f32::min)
    }

    fn hand_is_flat(&self, palm: Entity) -> bool {
        self.is(palm, |assets| assets.flat_hands.clone())
    }

    fn hand_pinches(&self, palm: Entity) -> bool {
        self.is(palm, |assets| assets.itching.pinching().map(Clone::clone))
    }
}

/// Whoever it is and whatever they do, the hands are on it: shut round the tool, or with the
/// fingertips on the glass and the cloth. No wrist is bent further than one goes, and no thumb is
/// turned round to where none can be.
#[test]
fn every_hand_is_at_the_work_whoever_it_belongs_to() {
    let mut shop = Workshop::open();
    for (who, place) in everybody() {
        let root = shop.with(who, place);
        // The first seconds the back goes down as far as this one needs.
        shop.run(2.5);
        let work = Work::of(place, City::Level).unwrap();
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
            let now = worker.moment(work, state.last_eval, state.seed);
            let stands = world.get::<Transform>(root).unwrap();
            let frame = frame_of(place, stands.translation.y).compute_affine();
            for (tool, now) in worker.tools.into_iter().zip(now.tools) {
                let Some(tool) = tool else {
                    continue;
                };
                let (is, wanted) = (shop.global(tool), frame * now.compute_affine());
                for at in [Vec3::ZERO, Vec3::Y * 0.2] {
                    let off = is
                        .transform_point3(at)
                        .distance(wanted.transform_point3(at));
                    assert!(off < 2e-3, "{who}: the tool is {off} m off");
                }
            }
            let sides = [
                (rig.left_palm, rig.left_forearm, rig.left_upper_arm),
                (rig.right_palm, rig.right_forearm, rig.right_upper_arm),
            ];
            for (k, (palm, forearm, upper_arm)) in sides.into_iter().enumerate() {
                let hand = shop.global(palm);
                let off = match now.hands[k] {
                    Hold::Tool { which, along, .. } => {
                        assert!(shop.hand_is_shut(palm), "{who}");
                        let tool = shop.global(worker.tools[which].unwrap()).inverse();
                        let at = tool.transform_point3(hand.transform_point3(SHAFT));
                        at.distance(Vec3::Y * along)
                    }
                    Hold::Pen { which, along } => {
                        assert!(shop.hand_pinches(palm), "{who}");
                        let tool = shop.global(worker.tools[which].unwrap()).inverse();
                        let nip = NIP * vec3([-1.0, 1.0][k], 1.0, 1.0);
                        let at = tool.transform_point3(hand.transform_point3(nip));
                        at.distance(Vec3::Y * along)
                    }
                    Hold::Under { which, at, .. } => {
                        assert!(shop.hand_is_flat(palm), "{who}");
                        let tool = shop.global(worker.tools[which].unwrap()).inverse();
                        // It touches the glass from below and does not come through.
                        let points = shop.corners(palm).into_iter();
                        let points = points.map(|p| tool.transform_point3(p).z);
                        let high = points.fold(f32::MIN, f32::max);
                        assert!((-0.006..0.0025).contains(&high), "{who}: {high}");
                        tool.transform_point3(hand.transform_point3(PALM))
                            .distance(at)
                    }
                    Hold::Flat { at, up, .. } => {
                        assert!(shop.hand_is_flat(palm), "{who}");
                        let at = frame.transform_point3(at);
                        // What counts is the hand that is drawn. It is on it and not in it.
                        let up = frame.transform_vector3(up).normalize();
                        let over = shop.over(palm, at, up);
                        assert!(over.abs() < 0.008, "{who}: hand {k} is {over} m over it");
                        hand.transform_point3(FINGERTIPS).distance(at)
                    }
                };
                assert!(off < 0.015, "{who}: hand {k} is {off} m from its work");
                let down = |part: Affine3A| part.transform_vector3(Vec3::NEG_Y).normalize();
                let (fore, upper) = (down(shop.global(forearm)), down(shop.global(upper_arm)));
                let bent = down(hand).angle_between(fore);
                assert!(bent < 1.0, "{who}: wrist {k} is bent {bent}");
                // Along the forearm the thumb is on the side of the upper arm, or a quarter of a
                // turn from there.
                let side = if k == 0 { -1.0 } else { 1.0 };
                let thumb = hand.transform_vector3(Vec3::X * side);
                let turned = thumb
                    .reject_from(fore)
                    .angle_between((-upper).reject_from(fore));
                // Who fingers a neck from below turns that hand as far as it goes.
                let most = match place.craft {
                    Craft::Fiddle if k == 0 => 2.8,
                    _ => 1.9,
                };
                assert!(turned < most, "{who}: thumb {k} is turned {turned}");
                let at = hand.translation;
                if let Some(before) = before[k].replace(at) {
                    moved[k] += at.distance(before);
                }
            }
        }
        // It is work and no picture of it, but for whoever leans on a spade, or looks at where the coin is to go.
        let rests = matches!(place.craft, Craft::Lean | Craft::Shove);
        assert!(rests || moved[1] > 0.25, "{who} moves {moved:?}");
        shop.close(root);
    }
}

/// Nobody works on stiff legs. The hips go with the work over feet that stay flat where they are, also
/// when they stop to look at it, and no shoe and no knee is in the table.
#[test]
fn they_stand_to_their_work_on_soft_knees() {
    let mut shop = Workshop::open();
    for (who, place) in everybody() {
        let root = shop.with(who, place);
        shop.run(2.5);
        let craft = place.craft;
        let rig = shop.app.world().get::<BodyRig>(root).unwrap();
        let (legs, feet) = (
            [
                (rig.left_thigh, rig.left_shin),
                (rig.right_thigh, rig.right_shin),
            ],
            rig.feet,
        );
        let high = shop.global(root).translation.y;
        let frame = frame_of(place, high).compute_affine().inverse();
        let stood = feet.map(|foot| shop.global(foot));
        let mut softest = [0.0_f32; 2];
        for _ in 0..56 {
            shop.run(0.25);
            for (k, (thigh, shin)) in legs.into_iter().enumerate() {
                let foot = shop.global(feet[k]);
                let slid = foot.translation.distance(stood[k].translation);
                assert!(slid < 2e-3, "{who} {craft:?}: foot {k} slides {slid} m");
                let tilt = foot.transform_vector3(Vec3::Y).angle_between(Vec3::Y);
                assert!(
                    tilt < 0.01,
                    "{who} {craft:?}: foot {k} is {tilt} off the floor"
                );
                let (thigh, shin) = (shop.global(thigh), shop.global(shin));
                let down = |part: Affine3A| part.transform_vector3(Vec3::NEG_Y);
                let bent = down(thigh).angle_between(down(shin));
                softest[k] = softest[k].max(bent);
                assert!(bent < 1.5, "{who} {craft:?}: knee {k} is bent {bent}");
                let bench = place.bench.filter(|_| craft != Craft::Dig);
                if let Some(bench) = bench {
                    let toe = frame.transform_point3(foot.transform_point3(Vec3::Z * -0.168));
                    let knee = frame.transform_point3(shin.translation.into());
                    let over = (-toe.z).max(-knee.z + 0.06) - bench.edge as f32;
                    assert!(
                        over < 0.01,
                        "{who} {craft:?}: leg {k} is {over} m in the table"
                    );
                }
            }
        }
        let [a, b] = softest;
        assert!(a.max(b) > 0.25, "{who} {craft:?}: {softest:?}");
        shop.close(root);
    }
}

/// The hand is on the coin from when it is drawn back until it is let go, and goes on after it then. Nothing of it
/// jumps, and the coin is where the board has it (`src/evening/shove.rs`).
#[test]
fn whoever_shoves_keeps_their_hand_on_the_coin() {
    let mut shop = Workshop::open();
    for (who, place) in everybody().filter(|(_, place)| place.craft == Craft::Shove) {
        let root = shop.with(who, place);
        shop.run(2.5);
        let high = shop.global(root).translation.y;
        let frame = frame_of(place, high).compute_affine();
        let palm = shop.app.world().get::<BodyRig>(root).unwrap().left_palm;
        let work = Work::of(place, City::Level).unwrap();
        let mut last: Option<Vec3> = None;
        for step in 0..=60 {
            // Back in a second, and off in three ticks.
            let back = match step {
                0..40 => shoves::DRAWN_M * step as f32 / 40.0,
                40..46 => shoves::DRAWN_M * (1.0 - (step - 40) as f32 / 3.0),
                _ => -shoves::DRAWN_M,
            };
            let lifted = if step > 43 { 0.035 } else { 0.0 };
            let world = shop.app.world_mut();
            let now = Shoving { back, lifted, looks: 0.0 };
            world.get_mut::<Worker>(root).unwrap().shoves = now;
            shop.run(0.05);
            let tip = Vec3::from(shop.global(palm).transform_point3(FINGERTIPS));
            let coin = shove::board::in_the_city([shove::board::START_X + f64::from(back), 0.0]);
            let coin = coin.as_vec3().with_y(frame.translation.y + GROUND_Y + place.bench.unwrap().high as f32);
            let off = (tip - Vec3::Y * (lifted + 0.003)).distance(coin);
            assert!(off < 0.02, "{who}: the hand is {off} m from the coin at {back}");
            let over = shop.over(palm, coin, Vec3::Y);
            assert!(over > -0.008, "{who}: {over} m in the wood");
            if let Some(last) = last.replace(tip) {
                assert!(tip.distance(last) < 0.06, "{who} jumps {} m", tip.distance(last));
            }
        }
        assert!(work.ahead > 0.0);
        shop.close(root);
    }
}

/// Writes one of each craft down for `scripts/figures/look.py scene`, at this many seconds into it:
/// `FIGURES_OUT=/tmp/w FIGURES_AT=3 … -- --ignored pictures_of_the_work`. `FIGURES_OF=Fiddle` writes
/// only that one, and `FIGURES_REST=1` whoever plays between two tunes.
#[test]
#[ignore = "writes files to look at, and proves nothing"]
fn pictures_of_the_work() {
    let out = std::path::PathBuf::from(std::env::var("FIGURES_OUT").unwrap());
    let seconds = std::env::var("FIGURES_AT").map_or(3.0, |at| at.parse().unwrap());
    let only = std::env::var("FIGURES_OF").unwrap_or_default();
    let mut shop = Workshop::open();
    let mut done = Vec::new();
    for (who, place) in everybody() {
        if done.contains(&place.craft) || !format!("{:?}", place.craft).contains(&only) {
            continue;
        }
        done.push(place.craft);
        let root = shop.with(who, place);
        if std::env::var_os("FIGURES_REST").is_some() {
            shop.set_busy(root, false);
        }
        shop.run(seconds);
        // As seen from where they stand, looking to -z.
        let stands = *shop.app.world().get::<Transform>(root).unwrap();
        let file = out.join(format!("{:?}.figures", place.craft));
        let mut file = std::io::BufWriter::new(std::fs::File::create(file).unwrap());
        let world = shop.app.world();
        let worker = world.get::<Worker>(root).unwrap();
        for part in std::iter::once(root).chain(worker.tools.into_iter().flatten()) {
            figures::sketch::draw(world, part, stands.compute_affine().inverse(), &mut file);
        }
        shop.close(root);
    }
}

/// Spoken to, they let it be at once, with their hands their own again, and the tool is left where
/// it lies. Nothing jumps on the way there or back, and nobody throws an iron.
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
        let stand = |shop: &Workshop, part| *shop.app.world().get::<Transform>(part).unwrap();
        let turns = |shop: &Workshop| joints.map(|joint| stand(shop, joint).rotation);
        let hands = |shop: &Workshop| palms.map(|palm| stand(shop, palm).rotation);
        let tool = shop.worker(root).tools[0];
        let long = if craft == Craft::Fire { 0.98 } else { 0.24 };
        let ends = |shop: &Workshop| {
            let tool = tool.map(|tool| stand(shop, tool));
            tool.map(|tool| [0.0, long].map(|along| tool.transform_point(Vec3::Y * along)))
        };
        for busy in [false, true, false] {
            // In between they have time to put their hands in their belt.
            shop.set_busy(root, busy);
            let mut before = (turns(&shop), hands(&shop), ends(&shop));
            for _ in 0..50 {
                shop.app.update();
                let now = (turns(&shop), hands(&shop), ends(&shop));
                for (a, b) in before.0.iter().zip(&now.0) {
                    let turned = a.angle_between(*b);
                    assert!(turned < 0.95, "{craft:?} {busy}: an arm jumps {turned}");
                }
                for (a, b) in before.1.iter().zip(&now.1) {
                    let turned = a.angle_between(*b);
                    assert!(turned < 1.6, "{craft:?} {busy}: a hand jumps {turned}");
                }
                for (a, b) in before.2.iter().flatten().zip(now.2.iter().flatten()) {
                    let far = a.distance(*b);
                    assert!(far < 0.13, "{craft:?} {busy}: the tool flies {far} m");
                }
                before = now;
            }
            let worker = shop.worker(root);
            assert_eq!(worker.reach, if busy { 1.0 } else { 0.0 });
            let shut = palms.iter().any(|&palm| shop.hand_is_shut(palm));
            assert_eq!(shut, busy && worker.tools[0].is_some(), "{craft:?}");
        }
        let world = shop.app.world();
        let worker = world.get::<Worker>(root).unwrap();
        if let Some(tool) = worker.tools[0] {
            let stands = world.get::<Transform>(root).unwrap();
            let [lies, _] = laid(craft, Work::of(place, City::Level).unwrap());
            let wanted = frame_of(place, stands.translation.y) * lies;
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
        for palm in palms {
            assert!(!shop.hand_is_shut(palm));
            assert!(!shop.hand_is_flat(palm));
            assert_eq!(stand(&shop, palm).rotation, Quat::IDENTITY);
        }
        shop.close(root);
    }
}

/// Whoever is called away from the work turns at once, and has their arms with them. They are not
/// drawn through the body towards what they had their hands on.
#[test]
fn whoever_turns_away_takes_their_arms_along() {
    let mut shop = Workshop::open();
    for craft in [Craft::Fire, Craft::Shears, Craft::Cloth] {
        let place = places().find(|place| place.craft == craft).unwrap();
        let root = shop.at(place);
        shop.run(3.0);
        let rig = shop.app.world().get::<BodyRig>(root).unwrap();
        let arms = [
            rig.left_upper_arm,
            rig.right_upper_arm,
            rig.left_forearm,
            rig.right_forearm,
        ];
        let turns = |shop: &Workshop| {
            arms.map(|arm| shop.app.world().get::<Transform>(arm).unwrap().rotation)
        };
        let mut before = turns(&shop);
        let mut stands = shop.app.world_mut().get_mut::<Transform>(root).unwrap();
        stands.rotate_y(2.4);
        shop.set_busy(root, false);
        for _ in 0..12 {
            shop.app.update();
            let now = turns(&shop);
            for (a, b) in before.iter().zip(&now) {
                let turned = a.angle_between(*b);
                assert!(turned < 0.95, "{craft:?}: an arm jumps {turned}");
            }
            before = now;
        }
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

/// When the day is done they have their own things back while the hands still let go of the iron,
/// and a knife is in the fist and not on an open hand.
#[test]
fn their_own_knife_is_in_the_fist_again() {
    let mut shop = Workshop::open();
    let place = places().find(|place| place.who == VELL).unwrap();
    let root = shop.at(place);
    shop.run(2.0);
    let palm = shop.app.world().get::<BodyRig>(root).unwrap().left_palm;
    let in_the_fist = |shop: &Workshop| shop.is(palm, |a| [a.left_fist.clone(), default()]);
    assert!(shop.hand_is_shut(palm) && !in_the_fist(&shop));
    shop.app.world_mut().resource_mut::<AtWork>().0.clear();
    shop.close(root);
    assert!(in_the_fist(&shop));
}

/// Whoever digs, leans on a spade, strikes or paints keeps hold of it when the player speaks to them.
/// They turn round and stand there with it, and the spade stands on the ground before them.
#[test]
fn they_turn_round_with_the_tools_in_their_hands() {
    let mut shop = Workshop::open();
    for craft in [Craft::Dig, Craft::Lean, Craft::Anvil, Craft::Paint] {
        let place = places().find(|place| place.craft == craft).unwrap();
        let root = shop.at(place);
        let rig = shop.app.world().get::<BodyRig>(root).unwrap();
        let palms = [rig.left_palm, rig.right_palm];
        let feet = rig.feet;
        let arms = [
            rig.left_upper_arm,
            rig.right_upper_arm,
            rig.left_forearm,
            rig.right_forearm,
        ];
        let turns = |shop: &Workshop| {
            arms.map(|arm| shop.app.world().get::<Transform>(arm).unwrap().rotation)
        };
        let have_it = |shop: &Workshop| match craft {
            Craft::Paint => shop.hand_is_flat(palms[0]) && shop.hand_pinches(palms[1]),
            _ => palms.iter().all(|&palm| shop.hand_is_shut(palm)),
        };
        let ground = place.at.as_vec3().y + GROUND_Y;
        // Wherever they are in it when they are spoken to.
        for wait in [1.3, 2.1, 1.7, 2.9] {
            shop.set_busy(root, true);
            for _ in 0..(wait * 20.0) as usize {
                shop.app.update();
                for foot in feet {
                    let sole = shop
                        .global(foot)
                        .transform_point3(Vec3::NEG_Y * FOOT_HEIGHT);
                    assert!((sole.y - ground).abs() < 0.012, "{craft:?}: {sole}");
                }
            }
            let mut stands = shop.app.world_mut().get_mut::<Transform>(root).unwrap();
            stands.rotate_y(1.1);
            shop.set_busy(root, false);
            let mut before = turns(&shop);
            for _ in 0..30 {
                shop.app.update();
                assert!(shop.worker(root).reach == 1.0, "{craft:?} lets go");
                assert!(have_it(&shop), "{craft:?}");
                let now = turns(&shop);
                for (a, b) in before.iter().zip(&now) {
                    let turned = a.angle_between(*b);
                    assert!(turned < 0.95, "{craft:?}: an arm jumps {turned}");
                }
                before = now;
            }
            if matches!(craft, Craft::Dig | Craft::Lean) {
                let spade = shop.global(shop.worker(root).tools[0].unwrap());
                let body = shop.global(root).inverse();
                let tip = body.transform_point3(spade.transform_point3(Vec3::ZERO));
                assert!((tip.y - GROUND_Y + 0.04).abs() < 0.01, "{craft:?}: {tip}");
                assert!((-0.5..-0.4).contains(&tip.z), "{craft:?}: {tip}");
            }
            let mut stands = shop.app.world_mut().get_mut::<Transform>(root).unwrap();
            stands.rotate_y(-1.1);
        }
        shop.close(root);
    }
}

/// The hammer comes down on the iron and the iron lies on the anvil. The earth comes up with the
/// spade and ends on the heap.
#[test]
fn a_blow_lands_and_a_clod_flies_to_the_heap() {
    let place = places().find(|place| place.craft == Craft::Anvil).unwrap();
    let work = Work::of(place, City::Level).unwrap();
    let strikes = moment(Craft::Anvil, work, 0.76 * BLOW_S + 2.0 * BLOW_S);
    let [hammer, iron] = strikes.tools;
    let face = hammer.transform_point(Vec3::NEG_Z * 0.064);
    let face = face.min(hammer.transform_point(Vec3::Z * 0.064));
    let over = face.y - work.up;
    assert!(
        (0.015..0.04).contains(&over),
        "{face} is {over} over the anvil"
    );
    assert!((iron.translation.y - work.up).abs() < 0.03);
    // Its middle is over the middle of the iron, close to the end.
    let way = (iron.rotation * Vec3::Y).xz().normalize();
    let from_the_end = hammer.translation.xz() - iron.translation.xz();
    assert!(from_the_end.perp_dot(way).abs() < 0.015, "{from_the_end}");
    assert!((0.0..0.08).contains(&from_the_end.dot(way)));

    let clod = |t| dig(t).tools[1];
    assert_eq!(clod(0.3).scale, Vec3::ZERO);
    for t in [1.5, 2.5, 3.2] {
        let [spade, clod] = dig(t).tools;
        let at = seen_from(&spade, clod).translation;
        assert!(
            clod.scale == Vec3::ONE && (0.02..0.05).contains(&at.z),
            "{at}"
        );
    }
    // Whoever is spoken to with earth on the blade does not put it in their belt.
    let [spade, on_the_blade] = dig(2.5).towards(leaning(2.5), 0.5, 0.16).tools;
    let at = seen_from(&spade, on_the_blade).translation;
    assert!(at.distance(vec3(0.0, 0.13, 0.035)) < 1e-3, "{at}");
    assert!((on_the_blade.scale - Vec3::splat(0.5)).length() < 1e-3);
    let lands = clod(4.2).translation;
    assert!(lands.z < -1.8 && lands.y > GROUND_Y + 0.3, "{lands}");
    assert_eq!(clod(5.0).scale, Vec3::ZERO);
}

/// While he looks at the iron the hammer hangs beside him, lower than the anvil. It is on its way
/// there before the iron comes up, and nothing goes through anything.
#[test]
fn the_hammer_sinks_aside_while_he_looks() {
    let place = places().find(|place| place.craft == Craft::Anvil).unwrap();
    let work = Work::of(place, City::Level).unwrap();
    for i in 0..=30 {
        let v = 5.0 + i as f32 * 0.1;
        let [hammer, iron] = moment(Craft::Anvil, work, v).tools;
        let head = hammer.translation;
        let along = (head - iron.translation).dot(iron.rotation * Vec3::Y);
        let nearest = iron.transform_point(Vec3::Y * along.max(0.0));
        assert!(head.distance(nearest) > 0.06, "{v}: {head}");
        if (5.7..7.1).contains(&v) {
            assert!(head.x > 0.15 && head.y < work.up - 0.05, "{v}: {head}");
        }
        if (6.0..6.9).contains(&v) {
            assert!(iron.translation.y > work.up + 0.17, "{v}");
        }
    }
}

/// Whose table is bare there has a cloth of their own on it, as wide as the hands go. It hangs down
/// clear of the edge.
#[test]
fn nobody_strokes_bare_wood() {
    let bare: Vec<_> = places().filter(|p| brings_cloth(p.who)).collect();
    assert_eq!(bare.len(), 2);
    for place in bare {
        let work = Work::of(place, City::Level).unwrap();
        let [cloth, _] = laid(place.craft, work);
        let edge = -cloth.translation.z - 0.155;
        assert!(edge < place.bench.unwrap().edge as f32 - 0.03, "{edge}");
        for i in 0..182 {
            let now = moment(place.craft, work, i as f32 * 0.1);
            assert_eq!(now.tools[0], cloth);
            for hand in now.hands {
                let Hold::Flat { at, .. } = hand else {
                    panic!("{} has something in their hands", place.who)
                };
                let on = at - cloth.translation;
                assert!(on.x.abs() < 0.25 && (-0.13..0.11).contains(&on.z), "{on}");
                assert!((CLOTH_M..CLOTH_M + 0.031).contains(&on.y), "{on}");
            }
        }
    }
}

/// Two works on one spot are never for the same hour, or nobody could tell which it is.
#[test]
fn nobody_has_two_works_at_once() {
    for (i, a) in PLACES.iter().enumerate() {
        for b in &PLACES[i + 1..] {
            let same = a.who == b.who && a.at == b.at;
            let both = a.hours().iter().any(|hour| b.hours().contains(hour));
            assert!(!(same && both), "{} {:?} {:?}", a.who, a.craft, b.craft);
        }
    }
}

/// Each blow is told of once, where the anvil is, and none while he only stands there.
#[test]
fn every_blow_is_told_of() {
    let mut shop = Workshop::open();
    let place = places().find(|place| place.craft == Craft::Anvil).unwrap();
    let root = shop.at(place);
    shop.run(2.0);
    let told = |shop: &mut Workshop, seconds: usize| {
        let mut times = HashSet::new();
        let before = shop.app.world().resource::<Blow>().0;
        for _ in 0..seconds * 20 {
            shop.app.update();
            let now = shop.app.world().resource::<Blow>().0;
            if now != before
                && let Some((at, when)) = now
            {
                assert!(at.distance(place.at.as_vec3()) < 1.2, "{at}");
                times.insert(when.to_bits());
            }
        }
        times.len()
    };
    // Three rounds of eight seconds, at a pace of his own.
    let blows = told(&mut shop, 24);
    assert!((11..=18).contains(&blows), "{blows}");
    shop.set_busy(root, false);
    shop.run(1.0);
    assert_eq!(told(&mut shop, 10), 0);
    shop.close(root);
}

/// An iron lies on the hearth without anybody to hold it, and nobody walks into it.
#[test]
fn a_tool_that_is_left_lies_on_something() {
    let left = places().filter(|place| !keeps_hold(place.craft));
    for place in left.filter(|place| tools(place)[0].is_some() && !brings_cloth(place.who)) {
        let bench = place.bench.unwrap();
        let work = Work::of(place, City::Level).unwrap();
        let [lies, _] = laid(place.craft, work);
        let long = [0.24, 0.98][usize::from(place.craft == Craft::Fire)];
        let ends = [0.0, long].map(|along| lies.transform_point(Vec3::Y * along));
        if place.craft == Craft::Stir {
            // It stands in what it stirs, and leans on the edge of that.
            let way = ends[1] - ends[0];
            let at = ends[0] + way * ((-bench.edge as f32 - ends[0].z) / way.z);
            assert!(at.y > work.up - 0.01, "{}: {at}", place.who);
            assert!(ends[0].y < work.up, "{}: {}", place.who, ends[0]);
            continue;
        }
        // Its weight is on the hearth or the table.
        let middle = (ends[0] + ends[1]) * 0.5;
        assert!(-middle.z > bench.edge as f32, "{}: {middle}", place.who);
        for at in ends {
            let over = at.y - work.up;
            assert!((0.005..0.04).contains(&over), "{}: {over}", place.who);
            assert!(at.xz().length() > 0.40, "{}: {at}", place.who);
        }
    }
}
