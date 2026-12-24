//! The committed market calendar, simulated road parties and rendered teams.

use std::path::PathBuf;

use bevy::prelude::*;
use cathedral_sim::{
    ActorId as SimActorId, CartLoadKind, NavData, Office, PartyId, PartyPhase, Round, WorldClock,
    WorldConfig, build_world,
};
use road_carts::{CartPart, Joint, RoadCartView};

// These are the production host modules. The game is currently a binary crate,
// so the integration target supplies only the small parent modules their
// `super`/`crate` imports require.
/// What a wagon asks of the ground, which the game keeps in `src/ground.rs`.
mod ground {
    use bevy::{ecs::system::SystemParam, prelude::*};
    use cathedral_sim::terrain::Terrain;

    /// None for the level city.
    #[derive(Resource, Clone, Copy, Default)]
    pub struct Ground(pub Option<Terrain>);

    impl Ground {
        pub fn y(&self, plan: Vec2) -> f32 {
            let height = |land: Terrain| land.sample(plan.to_array().map(f64::from)).unwrap()[0];
            self.0.map_or(0., |land| height(land) as f32)
        }
    }

    #[derive(SystemParam)]
    pub struct Land<'w>(Res<'w, Ground>);

    impl Land<'_> {
        pub fn y(&self, plan: Vec2) -> f32 {
            self.0.y(plan)
        }
    }
}

mod actors {
    use bevy::prelude::*;

    #[derive(Component, Debug)]
    pub struct ActorView;
}

#[path = "../src/smart_actors/animals.rs"]
#[allow(dead_code)]
mod animals;
#[path = "../src/smart_actors/dogs/geometry.rs"]
#[allow(dead_code)]
pub(crate) mod geometry;
#[path = "../src/smart_actors/model.rs"]
#[allow(dead_code)]
mod model;
mod dogs {
    pub(super) use super::geometry;
}
#[path = "../src/smart_actors/road_carts.rs"]
mod road_carts;

mod smart_actors {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(default)]
    pub struct ClockSettings {
        pub seconds_per_day: f64,
        pub start_office: String,
        pub start_day: i64,
        pub night_brightness: f64,
        pub ring_the_offices: bool,
    }

    impl Default for ClockSettings {
        fn default() -> Self {
            Self {
                seconds_per_day: 3_600.0,
                start_office: "dayspring".into(),
                start_day: 0,
                night_brightness: 0.05,
                ring_the_offices: true,
            }
        }
    }

    #[derive(Debug, Clone, Deserialize, Serialize)]
    #[serde(default)]
    pub struct SmartActorsConfig {
        pub tts_backend: String,
        pub stt_backend: String,
        pub pause_microphone_during_npc_voice: bool,
        pub stt_streaming: bool,
        pub stt_trailing_silence_ms: u32,
        pub clock: ClockSettings,
        pub extra_ambient_npcs: u32,
    }

    impl Default for SmartActorsConfig {
        fn default() -> Self {
            Self {
                tts_backend: "local".into(),
                stt_backend: "cloud".into(),
                pause_microphone_during_npc_voice: true,
                stt_streaming: true,
                stt_trailing_silence_ms: 400,
                clock: ClockSettings::default(),
                extra_ambient_npcs: 0,
            }
        }
    }
}

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn committed_default_brede_snapshot() -> model::WorldSnapshot {
    // Load the full city once. Each Bevy harness owns its projection.
    static BREDE: std::sync::OnceLock<model::WorldSnapshot> = std::sync::OnceLock::new();
    BREDE.get_or_init(load_brede_snapshot).clone()
}

fn load_brede_snapshot() -> model::WorldSnapshot {
    let root = repo_root();
    let loaded = config::load_config_from_paths(
        root.join("tests/fixtures/m5-no-local-config.ron"),
        root.join("default_config.ron"),
    );
    let settings = &loaded.smart_actors.clock;
    assert_eq!(settings.start_day, 2);
    assert_eq!(settings.start_office, "dayspring");

    let office = Office::from_config_name(&settings.start_office)
        .expect("the committed start office is valid");
    let clock = WorldClock::new(
        settings.seconds_per_day,
        office,
        settings.start_day,
        settings.night_brightness,
    );
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .expect("the shipped seed and lore load");
    let mut world = build_world(&seed, WorldConfig::default());
    let nav = NavData::from_parts(
        include_str!("../assets/world/navigation.json"),
        include_bytes!("../assets/world/navigation.bin"),
    )
    .expect("the committed navigation loads");
    let mut round = Round::new();
    let diagnostics = round.seed(&mut world, &nav, 0.0, &clock);
    assert!(
        diagnostics.iter().all(|line| !line.contains("road party")),
        "road party diagnostics: {diagnostics:?}"
    );

    let brede = PartyId::from_raw("brede_wool_gate");
    assert_eq!(round.party_state(&brede).unwrap().phase, PartyPhase::InCity);
    assert_eq!(round.party_state(&brede).unwrap().trip_number, 1);
    let carts = round.road_carts(&world);
    assert_eq!(carts.len(), 1);
    assert_eq!(carts[0].party_id, brede);
    assert_eq!(carts[0].leader_id, SimActorId::from_raw("rbrde"));
    assert_eq!(
        carts[0].load,
        vec![CartLoadKind::GrainSacks, CartLoadKind::WoolBales]
    );

    let mut snapshot = world.public_snapshot(&SimActorId::from_raw("player"));
    snapshot.road_carts = carts;
    model::WorldSnapshot::from(&snapshot)
}

fn cargo_counts(world: &mut World) -> (usize, usize, usize) {
    let mut query = world.query::<&road_carts::RoadCartCargo>();
    let mut grain = 0;
    let mut wool = 0;
    let mut cloth = 0;
    for cargo in query.iter(world) {
        match cargo.0 {
            CartLoadKind::GrainSacks => grain += 1,
            CartLoadKind::WoolBales => wool += 1,
            CartLoadKind::ClothBolts => cloth += 1,
        }
    }
    (grain, wool, cloth)
}

fn cart_app(snapshot: &model::WorldSnapshot, pose: Transform) -> (App, Entity) {
    cart_app_on(ground::Ground::default(), snapshot, pose)
}

fn cart_app_on(
    land: ground::Ground,
    snapshot: &model::WorldSnapshot,
    pose: Transform,
) -> (App, Entity) {
    let mut mirror = model::WorldMirror::default();
    mirror.replace_snapshot(snapshot.clone()).unwrap();
    let mut app = App::new();
    app.add_plugins(TransformPlugin)
        .init_resource::<Time>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .insert_resource(mirror)
        .insert_resource(land)
        .add_systems(Startup, road_carts::setup_road_cart_assets)
        .add_systems(Update, road_carts::reconcile_road_carts);
    let leader = app
        .world_mut()
        .spawn((
            snapshot.road_carts[0].leader_id.clone(),
            actors::ActorView,
            pose,
        ))
        .id();
    app.update();
    (app, leader)
}

fn step(app: &mut App, leader: Entity, pose: Transform, seconds: f64) {
    app.world_mut().entity_mut(leader).insert(pose);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f64(seconds));
    app.update();
}

fn cart(world: &mut World) -> (Entity, Transform) {
    let mut carts = world.query_filtered::<(Entity, &Transform), With<RoadCartView>>();
    let (id, bed) = carts.single(world).unwrap();
    (id, *bed)
}

fn part(world: &mut World, joint: Joint) -> (Entity, Transform) {
    let mut parts = world.query::<(Entity, &CartPart, &Transform)>();
    let mut matches = parts.iter(world).filter(|(_, part, _)| part.joint == joint);
    let (entity, _, pose) = matches.next().unwrap();
    assert!(matches.next().is_none(), "duplicate {joint:?}");
    (entity, *pose)
}

fn world_point(app: &App, entity: Entity) -> Vec3 {
    app.world()
        .get::<GlobalTransform>(entity)
        .unwrap()
        .translation()
}

#[test]
fn committed_default_enters_brede_and_cart_projection_tracks_load_pose_and_departure() {
    let mut snapshot = committed_default_brede_snapshot();
    let start = Transform::from_xyz(10., cathedral_sim::WALK_Y as f32, 20.);
    let (mut app, leader) = cart_app(&snapshot, start);
    let (root, bed) = cart(app.world_mut());
    assert_eq!(
        app.world().get::<RoadCartView>(root).unwrap().party_id,
        "brede_wool_gate"
    );
    assert!(bed.translation.distance(Vec3::new(10., 0., 25.55)) < 0.001);
    assert_eq!(cargo_counts(app.world_mut()), (2, 1, 0));

    let mut moved = start;
    moved.translation.z -= 0.52;
    step(&mut app, leader, moved, 0.25);
    let wheel = part(app.world_mut(), Joint::Wheel(0, 0));
    let horse = part(app.world_mut(), Joint::Body).0;
    assert!(wheel.1.rotation.angle_between(Quat::from_rotation_x(-1.)) < 0.002);
    let travelled = cart(app.world_mut());
    // Changing the goods and looking around must leave all four wheels
    // parked and keep the original rig, including its roll and trail.
    snapshot.world_revision += 1;
    snapshot.road_carts[0].load.push(CartLoadKind::ClothBolts);
    app.world_mut()
        .resource_mut::<model::WorldMirror>()
        .replace_snapshot(snapshot.clone())
        .unwrap();
    moved.rotation = Quat::from_rotation_y(1.7);
    step(&mut app, leader, moved, 0.4);
    assert_eq!(cart(app.world_mut()), travelled);
    assert_eq!(part(app.world_mut(), Joint::Wheel(0, 0)), wheel);
    assert_eq!(part(app.world_mut(), Joint::Body).0, horse);
    assert_eq!(cargo_counts(app.world_mut()), (2, 1, 1));
    for leg in 0..4 {
        assert_eq!(
            part(app.world_mut(), Joint::Leg(leg, 2)).1.translation.y,
            0.
        );
    }
    let jaw = part(app.world_mut(), Joint::Jaw).1;
    step(&mut app, leader, moved, 0.23);
    assert_ne!(part(app.world_mut(), Joint::Jaw).1, jaw);
    assert_eq!(cart(app.world_mut()), travelled);

    let jump = Transform::from_xyz(30., cathedral_sim::WALK_Y as f32, -8.);
    step(&mut app, leader, jump, 0.05);
    assert!(
        cart(app.world_mut())
            .1
            .translation
            .distance(Vec3::new(30., 0., -2.45))
            < 0.001
    );
    assert_eq!(
        part(app.world_mut(), Joint::Wheel(1, 1)).1.rotation,
        Quat::IDENTITY
    );
    snapshot.world_revision += 1;
    snapshot.road_carts.clear();
    app.world_mut()
        .resource_mut::<model::WorldMirror>()
        .replace_snapshot(snapshot)
        .unwrap();
    app.update();
    let world = app.world_mut();
    assert!(world.query::<&RoadCartView>().iter(world).next().is_none());
    assert!(world.query::<&CartPart>().iter(world).next().is_none());
    assert_eq!(cargo_counts(world), (0, 0, 0));
}

/// After a load the merchant stands and looks about him, and his wagon stands where he came
/// from: eight metres to the north, and then five to the east.
#[test]
fn a_cart_that_is_first_seen_on_its_way_stands_on_the_walk() {
    let mut snapshot = committed_default_brede_snapshot();
    let point = |x, z| model::Position::new(x, cathedral_sim::WALK_Y as f32, z).unwrap();
    snapshot.road_carts[0].walk = vec![point(5., 0.), point(0., 0.), point(0., 8.)];
    let looks = |x: f32| {
        Transform::from_xyz(x, cathedral_sim::WALK_Y as f32, 0.)
            .with_rotation(Quat::from_rotation_y(2.3))
    };
    let (mut app, _) = cart_app(&snapshot, looks(5.));
    let bed = cart(app.world_mut()).1;
    let shafts = part(app.world_mut(), Joint::Shafts).1;
    // The middle between the points 4.55 and 6.55 metres behind him, and 0.92 and 3.32.
    assert!(bed.translation.distance(Vec3::new(0.225, 0., 0.775)) < 0.001);
    let horse = bed.mul_transform(shafts);
    assert!(horse.translation.distance(Vec3::new(2.88, 0., 0.)) < 0.001);
    assert!((horse.rotation * Vec3::NEG_Z).distance(Vec3::X) < 0.001);

    // Somebody else's walk is not followed. The cart is straight behind him.
    let (mut app, _) = cart_app(&snapshot, looks(40.));
    let bed = cart(app.world_mut()).1.translation;
    let behind = looks(40.) * Vec3::new(0., -(cathedral_sim::WALK_Y as f32), 5.55);
    assert!(bed.distance(behind) < 0.001, "{bed}");
}

#[test]
fn road_cart_bends_last_and_both_ends_of_the_drawbar_stay_pinned() {
    let snapshot = committed_default_brede_snapshot();
    let mut lead = Transform::from_xyz(0., cathedral_sim::WALK_Y as f32, 0.);
    let (mut app, leader) = cart_app(&snapshot, lead);
    // Eight metres north, then a right turn. The loaded cart must still
    // be on the northbound approach as the horse takes the new street.
    for i in 1..=140 {
        if i <= 80 {
            lead.translation.z -= 0.1;
        } else {
            lead.translation.x += 0.1;
            lead.rotation = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        }
        step(&mut app, leader, lead, 0.05);
        let bed = cart(app.world_mut()).1;
        let shafts = part(app.world_mut(), Joint::Shafts).1;
        let bar = part(app.world_mut(), Joint::Drawbar).1;
        let end = shafts.transform_point(Vec3::new(0., 0.76, 1.34));
        assert!(bar.transform_point(Vec3::NEG_Z * 0.5).distance(end) < 0.001);
        assert!(
            bar.transform_point(Vec3::Z * 0.5)
                .distance(Vec3::new(0., 0.68, -1.34))
                < 0.001
        );
        if i == 115 {
            let horse = bed.mul_transform(shafts);
            assert!(horse.translation.x > 1.3);
            assert!(bed.translation.x.abs() < 0.01);
            assert!((bed.rotation * Vec3::NEG_Z).dot(Vec3::NEG_Z) > 0.99);
        }
        if i == 134 {
            let left = part(app.world_mut(), Joint::Wheel(0, 0)).1;
            let right = part(app.world_mut(), Joint::Wheel(1, 0)).1;
            assert!(left.rotation.angle_between(right.rotation) > 0.1);
        }
    }
}

#[test]
fn road_cart_walk_plants_each_hoof_in_world_space_on_its_own_beat() {
    let snapshot = committed_default_brede_snapshot();
    let mut lead = Transform::from_xyz(0., cathedral_sim::WALK_Y as f32, 0.);
    let (mut app, leader) = cart_app(&snapshot, lead);
    let feet: [Entity; 4] = std::array::from_fn(|i| part(app.world_mut(), Joint::Leg(i, 2)).0);
    let mut previous = feet.map(|e| world_point(&app, e));
    let mut strikes = Vec::new();
    // Sample more often than trail knots are laid. Ignore the first
    // half metre as the horse moves off from its square stand.
    for i in 1..=160 {
        lead.translation.z -= 0.025;
        step(&mut app, leader, lead, 1. / 84.);
        let current = feet.map(|e| world_point(&app, e));
        if i > 20 {
            for leg in 0..4 {
                if current[leg].y < 1e-8 {
                    if previous[leg].y < 1e-8 {
                        assert!(
                            current[leg].distance(previous[leg]) < 0.0001,
                            "leg {leg} slid"
                        );
                    } else {
                        strikes.push(leg);
                    }
                }
            }
        }
        previous = current;
    }
    // Left hind, left fore, right hind, right fore, at quarter strides.
    assert!(strikes.len() >= 8);
    for pair in strikes.windows(2) {
        assert_eq!(pair[1], [3, 2, 0, 1][pair[0]], "strikes {strikes:?}");
    }
}

fn check_loft_lane(nav: &NavData, post: cathedral_sim::Vec3, bed: Transform) -> Result<(), String> {
    // Follow the unchanged pedestrian graph from the west entrance to
    // the yard, checking the *segments*, not just its widely spaced nodes.
    let entrance = cathedral_sim::Vec3::new(233.875, cathedral_sim::WALK_Y, 245.125);
    let pass = nav
        .route_between(entrance, post)
        .ok_or("no pedestrian route")?;
    if pass.length_m <= 15. {
        return Err("pedestrian approach too short".into());
    }
    for edge in pass.points.windows(2) {
        let samples = (edge[0].distance(edge[1]) * 8.).ceil().max(1.) as usize;
        for i in 0..=samples {
            let p = edge[0].lerp(edge[1], i as f64 / samples as f64).as_vec3();
            let local = bed.rotation.inverse() * (p - bed.translation);
            // Clearance for a 35 cm walker outside tyres, shafts and head.
            if (-2.0..2.0).contains(&local.z) && local.x.abs() <= 1.6 {
                return Err(format!("pedestrian through wagon at {p:?}"));
            } else if (-5.35..=-2.0).contains(&local.z) && local.x.abs() <= 1. {
                return Err(format!("pedestrian through horse at {p:?}"));
            }
        }
    }
    Ok(())
}

/// Real road sheets, rounds, nav and 20 Hz movement. Leave the unrelated
/// citizens out so following the entire run remains a small offline test.
/// Four slices per host frame also exercises sampling at low frame rates.
#[test]
fn road_cart_market_runs_reach_their_stands_with_wheels_on_the_road() {
    follow_the_market_runs(None);
}

/// The same days in the city that climbs, on its own runs. The sim is as level there;
/// the merchant is drawn on the ground, and the team has to stand on it.
#[test]
fn road_cart_market_runs_climb_the_terraces_with_wheels_on_the_road() {
    use cathedral_sim::terrain::{Profile, Terrain};
    follow_the_market_runs(Some(Terrain::new(Profile::City).unwrap()));
}

fn follow_the_market_runs(city: Option<cathedral_sim::terrain::Terrain>) {
    use cathedral_sim::{MOVEMENT_TICK_SECONDS as DT, WALK_Y};
    let land = ground::Ground(city);
    let street = |at: Vec3| Vec3::Y * land.y(at.xz());
    // A stiff wagon has four wheels on a street that is not quite a plane.
    let (wheel_m, hoof_m) = city.map_or((0.001, 0.001), |_| (0.06, 0.08));
    let root = repo_root();
    let mut seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    seed.characters.retain(|c| {
        matches!(
            c.id.as_str(),
            "player" | "rbrde" | "cbred" | "dbred" | "rlant" | "clant"
        )
    });
    seed.items
        .retain(|item| seed.characters.iter().any(|c| c.holds.contains(&item.id)));
    let nav = if city.is_some() {
        NavData::terraced()
    } else {
        NavData::from_parts(
            include_str!("../assets/world/navigation.json"),
            include_bytes!("../assets/world/navigation.bin"),
        )
    };
    let nav = nav
        .unwrap()
        .with_rooms(include_str!("../assets/world/rooms.json"))
        .unwrap();
    // The way over the forecourt is 70 m longer than the one through the plain.
    let longer = if city.is_some() { 25. } else { 0. };
    let player = SimActorId::from_raw("player");
    // Keep the first example of each fault per leg and finish the route.
    // A bad turn on day 1 must not hide the rest of the return or day 5.
    let mut failures = Vec::new();
    let mut arrivals = 0;
    for (day, party, merchant, carter, dest, limit) in [
        (2, "brede_wool_gate", "rbrde", "cbred", "Seven Lofts", 185.),
        (
            1,
            "lantern_stone_gate",
            "rlant",
            "clant",
            "Seven Lofts",
            120.,
        ),
        (
            5,
            "lantern_stone_gate",
            "rlant",
            "clant",
            "The Tallage",
            320. + longer,
        ),
    ] {
        let clock = WorldClock::new(3600., Office::Dayspring, day, 0.05);
        let mut sim = build_world(&seed, WorldConfig::default());
        let mut round = Round::new();
        round.seed(&mut sim, &nav, 0., &clock);
        let mut snapshot = sim.public_snapshot(&player);
        snapshot.road_carts = round.road_carts(&sim);
        assert_eq!(snapshot.road_carts.len(), 1);
        assert_eq!(snapshot.road_carts[0].party_id.as_str(), party);
        let id = SimActorId::from_raw(merchant);
        let driver = SimActorId::from_raw(carter);
        let mut crew = vec![id.clone(), driver.clone()];
        if day == 2 {
            crew.push(SimActorId::from_raw("dbred"));
        }
        let party_id = PartyId::from_raw(party);
        let at = |sim: &cathedral_sim::World| {
            let actor = &sim.characters[&id];
            let level = actor.position_m().as_vec3();
            Transform::from_translation(level + street(level))
                .with_rotation(Quat::from_rotation_y(actor.facing_yaw() as f32))
        };
        let gate = at(&sim);
        let (mut app, leader) = cart_app_on(land, &model::WorldSnapshot::from(&snapshot), gate);
        let bed_id = cart(app.world_mut()).0;
        let shafts = part(app.world_mut(), Joint::Shafts).0;
        let wheels: [Entity; 4] =
            std::array::from_fn(|i| part(app.world_mut(), Joint::Wheel(i / 2, i % 2)).0);
        let hooves: [Entity; 4] =
            std::array::from_fn(|i| part(app.world_mut(), Joint::Leg(i, 2)).0);
        let exit = if day == 2 {
            "The Wool Gate"
        } else {
            "The Stone Gate"
        };
        let mut legs = vec![(Office::Dayspring, dest, limit)];
        if day != 5 {
            legs.push((Office::Waning, "The Draper's Reach", 155.));
        }
        let home = if day == 5 { 320. + longer } else { 190. };
        legs.push((Office::Lamplight, exit, home));

        // Skip the hours of standing between bells. Keep the same world,
        // people and hitch all the way back to the gate.
        for (office, dest, allowance) in legs {
            let mut faults = std::collections::BTreeMap::new();
            let post = nav.node_point(nav.place(dest).unwrap().node);
            let start = (office.start_fraction() - Office::Dayspring.start_fraction())
                * clock.seconds_per_day();
            let mut time = start;
            let mut turns = 0;
            let mut beside = 0;
            let mut underway = 0;
            let mut min_hitch = f32::INFINITY;
            let mut max_hitch = 0_f32;
            let mut lifted = [false; 4];
            let (mut lowest, mut highest) = (0_f32, 0_f32);
            let mut last = cart(app.world_mut()).1;
            let mut rejoined = false;
            loop {
                cathedral_sim::round::tick(
                    &mut round,
                    &mut sim,
                    &nav,
                    &clock,
                    time,
                    &player,
                    &Default::default(),
                );
                let at_gate =
                    round.party_state(&party_id).unwrap().phase == PartyPhase::DeparturePending;
                // Do not skip ahead to Waning while a carter still has the
                // previous leg's waypoints. Everyone settles at the stand.
                if crew.iter().all(|member| {
                    let actor = &sim.characters[member];
                    actor.position_m().distance(post) <= 6.0 && !actor.is_walking()
                }) && (office != Office::Lamplight || at_gate)
                {
                    arrivals += 1;
                    break;
                }
                if time >= start + allowance {
                    faults.insert(
                        "arrival",
                        format!("timed out at {:?} after {allowance}s", at(&sim)),
                    );
                    break;
                }
                for _ in 0..4 {
                    let centre = sim.characters[&id].position_m();
                    sim.step_movement(DT, &nav, Some(centre));
                    time += DT;
                }
                let lead = at(&sim);
                step(&mut app, leader, lead, DT * 4.);
                let bed = *app.world().get::<Transform>(bed_id).unwrap();
                let horse = app.world().get::<GlobalTransform>(shafts).unwrap();
                let d = horse.translation().distance(bed.translation);
                let elapsed = time - start;
                min_hitch = min_hitch.min(d);
                max_hitch = max_hitch.max(d);
                if !(2.55..3.65).contains(&d) {
                    faults.entry("hitch").or_insert_with(|| {
                        format!("distance {d} at {elapsed:.1}s, bed {:?}", bed.translation)
                    });
                }
                if bed.rotation.angle_between(last.rotation) > 0.025 {
                    turns += 1;
                }
                last = bed;
                let cheek = horse.transform_point(Vec3::new(0., WALK_Y as f32, -1.15));
                let beside_it = sim.characters[&driver].position_m().as_vec3();
                if (beside_it + street(beside_it)).distance(cheek) < 2.0 {
                    beside += 1;
                    rejoined |= (4.0..=8.0).contains(&elapsed);
                }
                underway += 1;
                // The Wool Gate's open throat extends beyond the city's
                // walk bitset. Start checking when the rear axle is inside.
                if day != 2
                    || office != Office::Dayspring
                    || lead.translation.distance(gate.translation) > 8.
                {
                    for wheel in wheels {
                        let hub = world_point(&app, wheel);
                        if !nav.is_walkable(hub.x as f64, hub.z as f64) {
                            faults.entry("road").or_insert_with(|| {
                                format!("hub off road at {hub:?} after {elapsed:.1}s")
                            });
                        }
                        let off = (hub - street(hub)).y - 0.52;
                        lowest = lowest.min(off);
                        highest = highest.max(off);
                        if off.abs() >= wheel_m {
                            faults.entry("axle").or_insert_with(|| {
                                format!("hub {off:.3} off at {hub:?} after {elapsed:.1}s")
                            });
                        }
                    }
                }
                let mut planted = 0;
                for (leg, seen) in lifted.iter_mut().enumerate() {
                    let hoof = world_point(&app, hooves[leg]);
                    // Over the plane that the horse stands on, and that over the street.
                    let height = if city.is_some() {
                        horse.affine().inverse().transform_point3(hoof).y
                    } else {
                        hoof.y
                    };
                    let sole = (hoof - street(hoof)).y - height;
                    if sole.abs() >= hoof_m {
                        faults.entry("sole").or_insert_with(|| {
                            format!("leg {leg} stands {sole:.3} off after {elapsed:.1}s")
                        });
                    }
                    if !(-0.001..0.16).contains(&height) {
                        faults.entry("hoof").or_insert_with(|| {
                            format!("leg {leg} at {height} after {elapsed:.1}s")
                        });
                    }
                    *seen |= height > 0.08;
                    planted += usize::from(height < 0.001);
                }
                if planted < 2 {
                    faults
                        .entry("support")
                        .or_insert_with(|| format!("{planted} planted at {elapsed:.1}s"));
                }
            }
            if turns <= 4 || !lifted.into_iter().all(|foot| foot) {
                faults.insert("walk", format!("{turns} turns, feet lifted {lifted:?}"));
            }
            if !rejoined || beside * 4 <= underway * 3 {
                faults.insert("carter", format!("{carter} near the cheek on {beside}/{underway} frames, beside at 4–8s: {rejoined}"));
            }
            let lead = at(&sim);
            step(&mut app, leader, lead, 0.5);
            let rest = wheels.map(|wheel| *app.world().get::<Transform>(wheel).unwrap());
            let jaw = part(app.world_mut(), Joint::Jaw);
            step(&mut app, leader, lead, 0.2);
            if cart(app.world_mut()).1 != last
                || wheels.map(|wheel| *app.world().get::<Transform>(wheel).unwrap()) != rest
                || part(app.world_mut(), Joint::Jaw) == jaw
                || hooves.iter().any(|&hoof| {
                    let hoof = world_point(&app, hoof);
                    (hoof - street(hoof)).y.abs() >= hoof_m
                })
            {
                faults.insert(
                    "halt",
                    "expected still bed, wheels, planted feet and chewing".into(),
                );
            }
            if dest == "Seven Lofts"
                && let Err(problem) = check_loft_lane(
                    &nav,
                    post,
                    last.with_translation(last.translation - street(last.translation)),
                )
            {
                faults.insert("lane", problem);
            }
            if !round
                .road_carts(&sim)
                .iter()
                .any(|cart| cart.leader_id == id)
            {
                faults.insert("cart", "missing at halt".into());
            }
            sim.assert_invariants();
            let (hour, minute) = clock.at(time).hour_minute();
            println!(
                "Day {day} {hour:02}:{minute:02} {party} to {dest} in {:.1}s, bed {:?}, hitch {min_hitch:.3}..{max_hitch:.3} m, hubs {lowest:.3}..{highest:.3} m off, driver beside {beside}/{underway}, rejoined {rejoined}",
                time - start,
                last.translation
            );
            if office == Office::Lamplight {
                cathedral_sim::round::tick(
                    &mut round,
                    &mut sim,
                    &nav,
                    &clock,
                    time + DT,
                    &player,
                    &Default::default(),
                );
                if round.party_state(&party_id).unwrap().phase != PartyPhase::BeyondTheWalls
                    || !round.road_carts(&sim).is_empty()
                    || crew.iter().any(|member| sim.is_present(member))
                {
                    faults.insert("departure", "team did not leave through the gate".into());
                }
                sim.assert_invariants();
            }
            for (check, detail) in faults {
                failures.push(format!("day {day} {party} to {dest}, {check}: {detail}"));
            }
        }
    }
    assert!(
        arrivals == 8 && failures.is_empty(),
        "{arrivals}/8 arrivals\n{}",
        failures.join("\n")
    );
}
