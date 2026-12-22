//! Exercise the real bell, ladder, lane and movement tick. Neither the street
//! nor the peel points are supplied by the test.
use super::*;
use crate::ground::{City, Ground};
use bevy::asset::AssetPlugin;
use cathedral_sim::MOVEMENT_TICK_SECONDS as DT;
use route::HOUSES;
use std::{collections::HashSet, path::Path, sync::OnceLock};

fn navigation() -> &'static NavData {
    static CITY: OnceLock<NavData> = OnceLock::new();
    CITY.get_or_init(|| {
        NavData::from_parts(
            include_str!("../../../assets/world/navigation.json"),
            include_bytes!("../../../assets/world/navigation.bin"),
        )
        .unwrap()
        .with_rooms(sim::rooms::ROOMS_JSON)
        .unwrap()
    })
}

fn post(name: &str) -> Point {
    let nav = navigation();
    nav.node_point(nav.place(name).unwrap().node)
}

const HOUSEHOLDS: [&str; COUNT] = [
    "hewsk", "p000a", "fr9ck", "e7mil", "fc9rn", "bnrse", "bnawr", "p004j", "p002q",
];

// Measure backwards along the uncompressed actor samples, independently
// of the renderer's trail. A shortcut across open paving also fails here.
fn check_file(steps: &[Point], drive: &Drive) {
    let mut previous = *steps.last().unwrap();
    for (slot, pig) in drive.pigs.iter().rev().enumerate() {
        let mut behind = route::GAP * (slot + 1) as f64;
        let expected = steps
            .windows(2)
            .rev()
            .find_map(|edge| {
                let length = edge[0].distance(edge[1]);
                if length > 0. && behind <= length {
                    return Some(edge[1].lerp(edge[0], behind / length));
                }
                behind -= length;
                None
            })
            .unwrap();
        assert!(
            pig.at.distance(expected) < 0.025,
            "slot {slot} cut a corner"
        );
        let gap = pig.at.distance(previous);
        assert!((1.0..route::GAP + 0.001).contains(&gap), "gap {gap:.3} m");
        previous = pig.at;
    }
}

/// Like the city renderer, put the door leaf halfway along the baked edge.
/// Check the individual against the occupant as well as the actual panel.
fn check_doors(world: &sim::World, drive: &Drive) {
    let nav = navigation();
    let plan: serde_json::Value =
        serde_json::from_str(include_str!("../../../lore/places/ombreval_buildings.json")).unwrap();
    let mut stands = HashSet::new();
    for (i, pig) in drive.pigs.iter().enumerate() {
        let building = HOUSES[i].building;
        let door = nav.door(building).unwrap();
        assert!(stands.insert(door.node));
        let resident = sim::ActorId::from_raw(HOUSEHOLDS[i]);
        let home = world.places.home_of(&resident).unwrap().point;
        assert_eq!(nav.node_point(door.node), home, "{building}");
        assert_eq!(pig.at, home);
        assert!(matches!(pig.way, Way::Home(_)) && pig.walk == 0.);
        let house = plan["buildings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["id"] == building)
            .unwrap();
        assert_eq!(house["use"], "residential");
        let polygon: Vec<[f64; 2]> = serde_json::from_value(house["polygon"].clone()).unwrap();
        let vertex = |i: usize| {
            let [x, z] = polygon[i % polygon.len()];
            Point::new(x, WALK_Y, z)
        };
        let a = vertex(door.edge);
        let b = vertex(door.edge + 1);
        assert!(a.distance(b) >= 3.2);
        let to_leaf = (a + b) * 0.5 - pig.at;
        assert!((0.65..1.1).contains(&to_leaf.length()), "{building}");
        assert!(pig.forward.dot(to_leaf.normalize()) > 0.96, "{building}");
    }
}

#[test]
fn petronel_walks_from_weigh_ward_to_the_gate_and_reaches_chain_well_alone() {
    let nav = navigation();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let player = sim::ActorId::from_raw("player");
    let id = sim::ActorId::from_raw(PETRONEL);
    let defaults: crate::config::AppConfig =
        ron::from_str(include_str!("../../../default_config.ron")).unwrap();
    let settings = defaults.smart_actors.clock;
    let clock = sim::WorldClock::new(
        settings.seconds_per_day,
        Office::from_config_name(&settings.start_office).unwrap(),
        settings.start_day,
        settings.night_brightness,
    );
    let weather = sim::WeatherTimeline::new(sim::WeatherConfig {
        enabled: defaults.weather.enabled,
        seed: defaults.weather.seed,
        mode: sim::WeatherMode::from_config_name(&defaults.weather.mode).unwrap(),
        frequency: defaults.weather.frequency,
    });
    let shelters = std::sync::Arc::new(
        sim::ShelterMap::from_json_str(include_str!("../../../assets/world/shelters.json"))
            .unwrap(),
    );
    let city = std::sync::Arc::new(nav.clone());
    let start_day = |cast: &sim::WorldSeed| {
        let mut world = sim::build_world(cast, sim::WorldConfig::default());
        world.nav = Some(city.clone());
        world.shelters = shelters.clone();
        world.current_weather = Some(weather.sample(clock.game_days(0.)));
        let start = world.characters[&id].position_m();
        assert!(start.distance(Point::new(-155.6106, WALK_Y, 62.7061)) < 0.001);
        let mut round = sim::Round::new();
        round.seed(&mut world, nav, 0., &clock);
        assert_eq!(world.characters[&id].position_m(), start);
        assert!(world.places.home_of(&id).is_none());
        (world, round)
    };

    // Let the full town pick its nine keepers first. Without Gile Dask
    // the reduced cast puts Petronel on the Chain Well curb at seeding
    // and replaces her entire round. Also capture the actual first walk
    // before thinning the cast for the continuous day below.
    let gate = post("The River Gate");
    let (posts, morning_path) = {
        let (mut town, mut day) = start_day(&seed);
        let posts = day.sources().to_vec();
        assert_eq!(posts.len(), 9);
        assert!(
            posts
                .iter()
                .all(|s| s.keeper.is_some() && s.keeper.as_ref() != Some(&id))
        );
        let mut tick = 0_u32;
        loop {
            let now = f64::from(tick) * DT;
            assert!(now < 10., "no morning walk in the full town");
            let before = town.characters[&id].position_m();
            if tick.is_multiple_of(4) {
                town.current_weather = Some(weather.sample(clock.game_days(now)));
                sim::round::tick(
                    &mut day,
                    &mut town,
                    nav,
                    &clock,
                    now,
                    &player,
                    &Default::default(),
                );
            }
            if let Some(walk) = &town.characters[&id].state.movement {
                assert_eq!(round_destination(&town, &day), Some(gate));
                break (posts, walk.path.clone());
            }
            town.step_movement(DT, nav, Some(before));
            tick += 1;
        }
    };
    seed.characters.retain(|c| {
        matches!(c.id.as_str(), "player" | PETRONEL | "p007z")
            || HOUSEHOLDS.contains(&c.id.as_str())
            || posts.iter().any(|s| s.keeper.as_ref() == Some(&c.id))
    });
    seed.items
        .retain(|item| seed.characters.iter().any(|c| c.holds.contains(&item.id)));
    let (mut world, mut round) = start_day(&seed);
    assert_eq!(round.sources(), posts.as_slice());
    let other = sim::ActorId::from_raw("p007z");
    assert_eq!(
        round.leads_of(&other, clock.at(0.))[0].label,
        "The Harne Gate"
    );
    let mut procession = Procession::default();
    let mut slow_host = Procession::default();
    let mut joined = [false; COUNT];
    let mut left = 0;
    let mut arrived = [false; COUNT];
    let mut side = [0.; COUNT];
    let mut detour = false;
    let mut bend = false;
    let mut full_file = false;
    let mut steps = Vec::new();
    let mut last = [gate; COUNT];
    let mut slow_last = [gate; COUNT];
    let mut tick = 0_u32;
    for (office, target) in [
        (Office::Dayspring, "The River Gate"),
        (Office::Lamplight, "Chain Well"),
    ] {
        for day in [0, 2] {
            let leads = round.leads_of(&id, sim::WorldTime::at_office(day, office));
            assert_eq!(leads[0].label, target);
            assert_eq!(leads.len(), 2);
        }
        // Continue through the intervening hours at her post. No re-seed,
        // teleport, time jump or forced fair weather between the bells.
        let bell = (office.start_fraction() - Office::Dayspring.start_fraction())
            * clock.seconds_per_day();
        let mut distance = 0.;
        let mut reached = false;
        loop {
            let now = f64::from(tick) * DT;
            if office == Office::Dayspring && clock.at(now).office == Office::Lamplight {
                assert!(reached && world.characters[&id].position_m().distance(gate) < 0.2);
                break;
            }
            let before = world.characters[&id].position_m();
            if tick.is_multiple_of(4) {
                world.current_weather = Some(weather.sample(clock.game_days(now)));
                sim::round::tick(
                    &mut round,
                    &mut world,
                    nav,
                    &clock,
                    now,
                    &player,
                    &Default::default(),
                );
            }
            if office == Office::Dayspring
                && distance == 0.
                && let Some(walk) = &world.characters[&id].state.movement
            {
                assert_eq!(
                    walk.path, morning_path,
                    "the reduced cast changed the morning walk"
                );
            }
            world.step_movement(DT, nav, Some(before));
            tick += 1;
            let actor = &world.characters[&id];
            let p = actor.position_m();
            assert!(nav.segment_walkable_exact(before, p) && p.distance(before) < 0.2);
            distance += before.distance(p);
            if reached {
                assert_eq!(before, p, "wandered away from the gate at {now:.1}s");
                continue;
            }
            assert!(now - bell < 450., "{target} timed out at {p:?}");
            if office == Office::Lamplight {
                let goal = round_destination(&world, &round);
                let body = p.as_vec3().as_dvec3();
                let foot = Point::new(body.x, WALK_Y, body.z);
                // A slow renderer may see four real movement ticks in one
                // frame, including a corner between two of the samples.
                if tick.is_multiple_of(4) {
                    slow_host.observe(nav, clock.at(now).day, foot, goal, (4. * DT) as f32);
                    if let Some(drive) = &slow_host.drive {
                        for (i, pig) in drive.pigs.iter().enumerate() {
                            assert!(
                                nav.segment_walkable_exact(slow_last[i], pig.at),
                                "{} clipped a corner at {now:.1}s",
                                HOUSES[i].building
                            );
                            slow_last[i] = pig.at;
                        }
                    }
                }
                procession.observe(nav, clock.at(now).day, foot, goal, DT as f32);
                if let Some(drive) = &procession.drive {
                    if left == 0 {
                        steps.push(foot);
                    }
                    if drive.pigs.iter().all(|pig| matches!(pig.way, Way::InFile)) {
                        full_file = true;
                        bend |= drive.pigs[0].forward.x > 0.9 && drive.pigs[8].forward.z > 0.9;
                        check_file(&steps, drive);
                    }
                    for (i, pig) in drive.pigs.iter().enumerate() {
                        let b = HOUSES[i].building;
                        let step = last[i].distance(pig.at);
                        assert!(
                            step < 0.2 && nav.segment_walkable_exact(last[i], pig.at),
                            "{b} crossed {step:.3} m from {:?} to {:?}",
                            last[i],
                            pig.at
                        );
                        last[i] = pig.at;
                        if i < left {
                            side[i] += step;
                        }
                        match pig.way {
                            Way::AtGate => assert!(!joined[i]),
                            Way::InFile => joined[i] = true,
                            Way::Trotting(_) if i >= left => {
                                assert!(full_file && joined[i] && left == i);
                                left += 1;
                                let door = nav.node_point(nav.door(b).unwrap().node);
                                detour |= !nav.segment_walkable_exact(pig.at, door);
                                println!(
                                    "{b} left the file at {:.1}s near {:?}",
                                    now - bell,
                                    pig.at
                                );
                            }
                            Way::Home(_) if !arrived[i] => {
                                assert!(i < left && side[i] > 1. && side[i] <= 30.);
                                arrived[i] = true;
                                let (h, m) = clock.at(now).hour_minute();
                                println!("{b} home {h:02}:{m:02} after {:.2} m", side[i]);
                            }
                            Way::Home(_) => assert_eq!(step, 0.),
                            _ => {}
                        }
                    }
                }
            }
            if !actor.is_walking() && p.distance(post(target)) < 0.2 {
                println!(
                    "{target} reached in {:.1}s after {distance:.1} m",
                    now - bell
                );
                assert!(distance > 480., "{target} in only {distance:.1} m");
                if office == Office::Lamplight {
                    break;
                }
                reached = true;
            }
        }
    }
    assert!(full_file && bend && detour);
    assert_eq!(left, COUNT);
    assert_eq!(arrived, [true; COUNT]);
    check_doors(&world, procession.drive.as_ref().unwrap());
    check_doors(&world, slow_host.drive.as_ref().unwrap());
}

#[test]
fn short_frames_halts_and_a_world_change_do_not_replay_the_drive() {
    let nav = navigation();
    let gate = post("The River Gate");
    let well = post("Chain Well");
    let mut evening = WorldClockState {
        present: true,
        office: Office::Lamplight,
        ..default()
    };
    let mut file = Procession::default();
    assert!(file.evening(&evening, false));
    file.observe(nav, 0, gate, Some(post("The Harne Gate")), 0.1);
    file.observe(nav, 0, well, Some(well), 0.1);
    assert!(file.drive.is_none());

    file.observe(nav, 0, gate, Some(well), 0.1);
    let mut at = gate;
    for j in 1..=156 {
        // Do not sample exactly at a floating-point boundary between slots.
        at = gate + Point::X * (j as f64 * 0.1 + 0.03);
        file.observe(nav, 0, at, Some(well), 0.05);
        let visible = file
            .drive
            .as_ref()
            .unwrap()
            .pigs
            .iter()
            .filter(|pig| matches!(pig.way, Way::InFile))
            .count();
        assert_eq!(visible, (at.distance(gate) / route::GAP).floor() as usize);
    }
    let before = file
        .drive
        .as_ref()
        .unwrap()
        .pigs
        .each_ref()
        .map(|p| (p.at, p.phase));
    for _ in 0..15 {
        file.observe(nav, 0, at, None, 0.05);
    }
    for (pig, (p, phase)) in file.drive.as_ref().unwrap().pigs.iter().zip(before) {
        assert_eq!((pig.at, pig.phase, pig.walk), (p, phase, 0.));
    }

    let mut app = App::new();
    app.add_plugins(TransformPlugin)
        .init_resource::<Time>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(file)
        .add_systems(Startup, model::setup)
        .add_systems(Update, show_pigs);
    app.update();
    let mut roots = app
        .world_mut()
        .query::<(&PigView, &Transform, Has<AtDoor>)>();
    let mut parts = app
        .world_mut()
        .query_filtered::<&GlobalTransform, With<Mesh3d>>();
    assert_eq!(roots.iter(app.world()).count(), COUNT);
    assert_eq!(parts.iter(app.world()).count(), COUNT * 15);
    assert!(parts.iter(app.world()).all(|t| t.translation().is_finite()));
    for (pig, transform, home) in roots.iter(app.world()) {
        assert_eq!(transform.translation.xz(), before[pig.0].0.as_vec3().xz());
        assert!(!home);
    }
    // A long frame still has to take the corner. Stop the file once
    // the tail has turned off and let that pig finish its own journey.
    let bend = Point::new(-335.875, WALK_Y, -93.625);
    let mut p = at;
    for end in [bend, bend + Point::Z * 17.] {
        let from = p;
        for i in 1..=40 {
            p = from.lerp(end, i as f64 / 40.);
            app.world_mut()
                .resource_mut::<Procession>()
                .observe(nav, 0, p, Some(well), 0.2);
        }
    }
    let mut file = app.world_mut().resource_mut::<Procession>();
    assert!(matches!(
        file.drive.as_ref().unwrap().pigs[0].way,
        Way::Trotting(_)
    ));
    for _ in 0..60 {
        file.observe(nav, 0, p, None, 0.2);
    }
    app.update();
    app.update();
    let settled: Vec<_> = roots
        .iter(app.world())
        .filter(|(_, _, home)| *home)
        .collect();
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0].0.0, 0);
    assert_eq!(
        settled[0].1.translation.xz(),
        nav.node_point(nav.door(HOUSES[0].building).unwrap().node)
            .as_vec3()
            .xz()
    );

    assert!(
        !app.world_mut()
            .resource_mut::<Procession>()
            .evening(&evening, true)
    );
    app.update();
    assert_eq!(roots.iter(app.world()).count(), 0);
    assert_eq!(parts.iter(app.world()).count(), 0);
    let mut file = app.world_mut().resource_mut::<Procession>();
    file.observe(nav, 0, gate, Some(well), 0.1);
    assert!(file.drive.is_some());
    file.observe(nav, 0, well, None, 0.1);
    file.observe(nav, 0, gate, Some(well), 0.1);
    assert!(
        file.drive.is_none(),
        "a jump reissued the same evening's pigs"
    );
    file.observe(nav, 1, gate, Some(well), 0.1);
    assert!(file.drive.is_some());
    evening.office = Office::Snuffing;
    assert!(!file.evening(&evening, false));
    assert!(file.drive.is_none());
}

/// Two pigs, one at the River Gate and one on the slope by the doctor's, with the others
/// still behind the wall. In the level city they stand where they always have.
#[test]
fn the_file_is_drawn_on_the_street_of_its_city() {
    for city in [City::Level, City::Terraces] {
        let ground = Ground::of(city);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(ground.clone())
            .add_systems(Startup, model::setup)
            .add_systems(Update, show_pigs);
        let mut drive = Drive::new(post("The River Gate"));
        for (pig, place) in drive
            .pigs
            .iter_mut()
            .zip(["The River Gate", "Doctor Ferrant's house"])
        {
            pig.at = post(place);
            pig.way = Way::InFile;
        }
        let wanted: Vec<Vec3> = drive.pigs[..2].iter().map(|pig| pig.at.as_vec3()).collect();
        app.insert_resource(Procession {
            day: Some(2),
            drive: Some(drive),
        });
        app.update();
        app.update();
        let world = app.world_mut();
        let mut found: Vec<Transform> = world
            .query_filtered::<&Transform, With<PigView>>()
            .iter(world)
            .copied()
            .collect();
        assert_eq!(found.len(), 2);
        found.sort_by(|a, b| a.translation.x.total_cmp(&b.translation.x));
        let mut slopes = Vec::new();
        for (root, &at) in found.iter().zip(&wanted) {
            let street = ground.y(at.xz());
            assert_eq!(root.translation, Vec3::new(at.x, street - 0.035, at.z));
            let nose = root.forward();
            slopes.push(nose.y / nose.xz().length());
            assert!(city == City::Level || street > 0.5, "{at}: {street}");
        }
        let doctor = ground.rise(wanted[1].xz(), Vec2::X, 0.4 * 0.89);
        match city {
            City::Level => assert_eq!(slopes, [0., 0.]),
            City::Terraces => assert!(doctor.abs() > 0.05 && (slopes[1] - doctor).abs() < 1e-4),
        }
    }
}

/// Petronel has another way through the terraced city. Every pig gets home from it along
/// the streets. If they looked for the alleys of the level city, most would follow her to
/// the well.
#[test]
fn every_pig_finds_home_in_the_terraced_city() {
    let nav = NavData::terraced()
        .unwrap()
        .with_rooms(sim::rooms::ROOMS_JSON)
        .unwrap();
    let [gate, well] =
        ["The River Gate", "Chain Well"].map(|name| nav.node_point(nav.place(name).unwrap().node));
    let way = nav.connected_route(gate, well, 0.3).unwrap().points;
    let file = Drive::towards(&nav, gate, well).unwrap();
    let homes: HashSet<&str> = (0..COUNT).map(|i| file.home(i)).collect();
    assert_eq!(homes.len(), COUNT);

    let mut settled = Vec::new();
    for (own, mut drive) in [(true, file), (false, Drive::new(gate))] {
        let mut at = gate;
        let mut corners = way[1..].iter();
        let mut next = corners.next();
        let mut last = [gate; COUNT];
        // She walks 2.1 m a second, and then stands by the well for two minutes.
        let mut waited = 0.;
        while waited < 120. {
            match next {
                Some(&corner) => {
                    let to = corner - at;
                    let step = (2.1 * DT).min(to.length());
                    at += to.normalize_or(Point::ZERO) * step;
                    if at.distance(corner) < 1e-6 {
                        at = corner;
                        next = corners.next();
                    }
                }
                None => waited += DT,
            }
            drive
                .advance(&nav, at, DT as f32)
                .unwrap_or_else(|| panic!("the file broke up near {at:?}"));
            for (i, pig) in drive.pigs.iter().enumerate() {
                let home = drive.home(i);
                assert!(
                    pig.at.distance(last[i]) < 0.2,
                    "{home} jumped to {:?}",
                    pig.at
                );
                assert!(
                    nav.segment_walkable_exact(last[i], pig.at),
                    "{home}: {:?}",
                    pig.at
                );
                last[i] = pig.at;
                if !own || !matches!(pig.way, Way::Trotting(_)) {
                    continue;
                }
                // Nobody runs through her, or through another pig.
                assert!(pig.at.distance(at) > 0.9, "{home} meets her at {at:?}");
                let others = drive.pigs.iter().enumerate().filter(|&(j, _)| j != i);
                for (j, other) in others {
                    let clear = matches!(other.way, Way::AtGate | Way::Home(_))
                        || pig.at.distance(other.at) > 0.8;
                    assert!(clear, "{home} meets {} at {at:?}", drive.home(j));
                }
            }
        }
        for (i, pig) in drive.pigs.iter().enumerate() {
            if matches!(pig.way, Way::Home(_)) {
                assert_eq!(
                    pig.at,
                    nav.node_point(nav.door(drive.home(i)).unwrap().node)
                );
            }
        }
        let home = |pig: &&route::Pig| matches!(pig.way, Way::Home(_));
        settled.push(drive.pigs.iter().filter(home).count());
    }
    println!(
        "KAJ_PIGS home={} by the old alleys={}",
        settled[0], settled[1]
    );
    assert_eq!(settled[0], COUNT);
    assert!(settled[1] < 5, "{settled:?}");
}
