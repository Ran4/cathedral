//! Seven of the guests in a ring, on their own rigs. The test plays the engine.

use super::*;
use crate::{
    evening::PlayerEvening,
    smart_actors::{
        actors, hands,
        model::WorldSnapshot,
    },
};
use bevy::{asset::AssetPlugin, math::{Affine3A, DVec3}, time::TimeUpdateStrategy};
use cathedral_sim::{
    self as sim,
    evening::ring::{self, dances},
    music::Tune,
};
use std::{path::Path, time::Duration};

const TICK_MS: u64 = 20;
const WHO: [&str; 7] = ["fw7ub", "gw4ld", "p0008", "p000q", "p009g", "g4ewt", "g8rnn"];
const MIDDLE: DVec3 = DVec3::new(-242.0, 1.03, -329.0);

struct Floor {
    app: App,
    camera: Entity,
    roots: Vec<Entity>,
    hands: Hands,
}

impl Floor {
    fn open(tune: Tune) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let [assets, lore] = ["assets", "lore"].map(|part| root.join(part));
        let seed = cathedral_backends::world_data::load_world_seed(&assets, &lore).unwrap();
        let town = sim::build_world(&seed, default());
        let mut scene = WorldSnapshot::from(&town.public_snapshot(&sim::ActorId::from_raw("player")));
        scene
            .actors
            .retain(|actor| actor.id.0 == "player" || WHO.contains(&&*actor.id.0));
        for actor in &mut scene.actors {
            actor.holds.clear();
        }
        scene.items.clear();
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
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(TICK_MS)))
            .insert_resource(mirror)
            .init_resource::<MovementInbox>()
            .init_resource::<ReflexState>()
            .init_resource::<PlayerEvening>()
            .init_resource::<NowPlaying>()
            .init_resource::<Dancers>()
            .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
            .add_systems(
                Update,
                (
                    actors::reconcile_actor_views,
                    hands::reconcile_hand_props,
                    follow,
                    animate_body_pose,
                )
                    .chain(),
            );
        let eye = Transform::from_translation(MIDDLE.as_vec3() + vec3(0.0, 0.7, 4.0));
        let camera = app.world_mut().spawn((PlayerCamera, eye)).id();
        app.update();
        let world = app.world_mut();
        let mut people = world.query_filtered::<(Entity, &ActorId), With<ActorView>>();
        let root = |who: &&str| people.iter(world).find(|(_, id)| id.0 == *who).unwrap().0;
        let roots = WHO.iter().map(root).collect();
        let places = WHO.iter().enumerate();
        let places = places.map(|(k, who)| {
            let angle = std::f64::consts::TAU * k as f64 / WHO.len() as f64;
            (sim::ActorId::from_raw(*who), angle)
        });
        let hands = Hands {
            middle: MIDDLE,
            radius: 1.38,
            turn: 0.3,
            per_m: 1.0 / 1.38,
            deep: 0.97,
            // Two seconds to take each other by the hand.
            dance: Some((tune, 2.0)),
            cut: None,
            people: places.collect(),
        };
        let mut floor = Self {
            app,
            camera,
            roots,
            hands,
        };
        floor.in_the_ring(true);
        floor
    }

    fn in_the_ring(&mut self, dances: bool) {
        let ring = dances.then(|| self.hands.clone());
        let mut evening = self.app.world_mut().resource_mut::<PlayerEvening>();
        evening.view.ring = ring::View { ring, ..default() };
    }

    fn now(&self) -> f64 {
        self.app.world().resource::<Time>().elapsed_secs_f64()
    }

    /// One more frame, with everybody where the engine will have them in it.
    fn frame(&mut self) {
        let now = self.now() + TICK_MS as f64 / 1_000.0;
        let (turned, out) = self.hands.at(now);
        for (root, (_, own)) in self.roots.iter().zip(&self.hands.people) {
            let (sin, cos) = (turned + own).sin_cos();
            let at = MIDDLE + DVec3::new(out * cos, 0.0, out * sin);
            let looks = Quat::from_rotation_y(cos.atan2(sin) as f32);
            let stands = Transform::from_translation(at.as_vec3()).with_rotation(looks);
            self.app.world_mut().entity_mut(*root).insert(stands);
        }
        self.app.update();
    }

    /// Where something that hangs on a joint of this one is, in the city.
    fn point(&self, nth: usize, joint: impl Fn(&BodyRig) -> Entity, local: Vec3) -> Vec3 {
        let world = self.app.world();
        let joint = joint(world.get::<BodyRig>(self.roots[nth]).unwrap());
        world.get::<GlobalTransform>(joint).unwrap().transform_point(local)
    }

    /// The middle of a palm, and which way it looks.
    fn palm(&self, nth: usize, k: usize) -> (Vec3, Vec3) {
        let joint = move |rig: &BodyRig| [rig.left_palm, rig.right_palm][k];
        let [at, before] = [-0.029, -0.129].map(|z| self.point(nth, joint, vec3(0.0, -0.100, z)));
        (at, (before - at).normalize())
    }

    /// The sole under the ankle and under the ball of the foot.
    fn sole(&self, nth: usize, k: usize) -> [Vec3; 2] {
        let joint = move |rig: &BodyRig| rig.feet[k];
        [0.0, -0.10].map(|z| self.point(nth, joint, vec3(0.0, -FOOT_HEIGHT, z)))
    }
}

/// Through two figures of each dance a shoe that is down stands still and flat on the boards, the
/// hands of those beside each other meet, palm to palm, and no joint jumps.
#[test]
fn shoes_stand_still_and_hands_meet() {
    for tune in dances::TUNES {
        let mut floor = Floor::open(tune);
        let dance = dances::of(tune).unwrap();
        let ground = MIDDLE.y as f32 + GROUND_Y;
        let mut stood = [[None; 2]; WHO.len()];
        let (mut most, mut apart, mut high) = ([0.0_f32, -1.0], 0.0_f32, 0.0_f32);
        for _ in 0..(14_000 / TICK_MS) {
            floor.frame();
            let now = floor.now();
            if now < 1.6 {
                continue;
            }
            let t = now - 2.0;
            let feet = [dances::Foot::Left, dances::Foot::Right];
            let down = feet.map(|foot| {
                let moves = |step: &dances::Landing| step.from - 0.02 < t && t < step.at + 0.02;
                !dance.landings(foot).iter().any(moves)
            });
            for nth in 0..WHO.len() {
                for k in 0..2 {
                    let sole = floor.sole(nth, k);
                    let who = WHO[nth];
                    for at in sole {
                        let up = at.y - ground;
                        assert!(up > -0.006, "{tune:?}: {who} has a foot {up} under the floor at {t}");
                        high = high.max(up);
                    }
                    if !down[k] {
                        stood[nth][k] = None;
                        continue;
                    }
                    for at in sole {
                        assert!((at.y - ground).abs() < 0.008, "{tune:?}: {who} floats {} at {t}", at.y - ground);
                    }
                    let was = *stood[nth][k].get_or_insert(sole[0]);
                    most[0] = most[0].max(was.distance(sole[0]));
                }
                let (left, looks) = floor.palm(nth, 0);
                let (right, other) = floor.palm((nth + 1) % WHO.len(), 1);
                apart = apart.max(left.distance(right));
                most[1] = most[1].max(looks.dot(other));
                // They hang between the two of them, or are up in the middle.
                let hangs = left.y - ground;
                assert!((0.85..1.9).contains(&hangs), "{tune:?}: hands at {hangs} m");
            }
        }
        println!(
            "{tune:?}: a shoe slides {:.3} m, hands are {apart:.3} m apart, palms {:.2}, feet go up {high:.3}",
            most[0], most[1]
        );
        assert!(most[0] < 0.012, "{tune:?}: a shoe slides {} m", most[0]);
        assert!(apart < 0.05, "{tune:?}: hands {apart} m apart");
        assert!(most[1] < -0.6, "{tune:?}: palms look the same way, {}", most[1]);
        assert!(high > 0.04, "{tune:?}: nobody lifts a foot");
    }
}

/// Whoever lets go has their hands and feet to themselves again, and so has whoever goes out of sight.
#[test]
fn nothing_is_left_of_it() {
    let mut floor = Floor::open(Tune::TheButchersOx);
    for far in [false, true] {
        floor.in_the_ring(true);
        for _ in 0..200 {
            floor.frame();
        }
        let holds = |floor: &Floor, nth: usize| {
            let world = floor.app.world();
            world.get::<BodyPoseState>(floor.roots[nth]).unwrap().ring.active()
        };
        assert!((0..WHO.len()).all(|nth| holds(&floor, nth)));
        let closed = |floor: &Floor, nth: usize| {
            let world = floor.app.world();
            let assets = world.resource::<BodyAssets>();
            let rig = world.get::<BodyRig>(floor.roots[nth]).unwrap();
            let shape = |palm: Entity| world.get::<Mesh3d>(palm).unwrap().0.clone();
            [rig.left_palm, rig.right_palm].map(shape) == assets.closed_hands
        };
        assert!((0..WHO.len()).all(|nth| closed(&floor, nth)));
        if far {
            let away = Transform::from_xyz(900.0, 1.6, 0.0);
            let camera = floor.camera;
            floor.app.world_mut().entity_mut(camera).insert(away);
        } else {
            floor.in_the_ring(false);
        }
        for _ in 0..60 {
            floor.app.update();
        }
        // Near by, some put their own hands together as they stand there.
        let open = (0..WHO.len()).filter(|nth| !closed(&floor, *nth)).count();
        assert!(open >= if far { WHO.len() } else { 2 }, "{open} have opened their hands");
        for nth in 0..WHO.len() {
            assert!(!holds(&floor, nth), "{}", WHO[nth]);
            let world = floor.app.world();
            let rig = world.get::<BodyRig>(floor.roots[nth]).unwrap();
            let turned = |joint: Entity| world.get::<Transform>(joint).unwrap().rotation;
            assert!(turned(rig.left_palm).is_near_identity() || !far, "{}", WHO[nth]);
        }
    }
}

/// The ring for `scripts/figures/look.py scene`, at these seconds of its dance, as seen from the middle
/// of the floor at the height of the hips:
/// `FIGURES_OUT=/tmp/w FIGURES_OF=ox FIGURES_AT=3,4.5 … -- --ignored pictures_of_the_ring`.
#[test]
#[ignore = "writes files to look at, and proves nothing"]
fn pictures_of_the_ring() {
    let out = std::path::PathBuf::from(std::env::var("FIGURES_OUT").unwrap());
    let of = std::env::var("FIGURES_OF").unwrap_or_default();
    let at = std::env::var("FIGURES_AT").unwrap_or("3".into());
    let tune = Tune::named(&of).unwrap_or(Tune::TheButchersOx);
    let mut floor = Floor::open(tune);
    for (nth, at) in at.split(',').enumerate() {
        let at: f64 = at.parse().unwrap();
        while floor.now() < at + 2.0 {
            floor.frame();
        }
        let file = std::fs::File::create(out.join(format!("ring_{nth:03}.figures"))).unwrap();
        let mut file = std::io::BufWriter::new(file);
        let here = Affine3A::from_translation(-MIDDLE.as_vec3());
        for root in &floor.roots {
            figures::sketch::draw(floor.app.world(), *root, here, &mut file);
        }
    }
}
