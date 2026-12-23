//! The days of the authored cast on the streets of the terraced city.

use super::*;
use crate::nav::{off_plane, terraces};

/// Everybody's home, or else where they start the day, and then every stop of
/// their round. The road parties start outside the gates and have a road of their own.
fn days(nav: &NavData) -> Vec<(ActorId, Vec<Vec3>)> {
    let rounds: RoundsDoc = serde_json::from_str(ROUNDS_JSON).expect("rounds.json parses");
    let homes: HomesDoc = serde_json::from_str(HOMES_JSON).expect("homes.json parses");
    let resolver = PlaceResolver::new(nav);
    let mut sheets = Vec::new();
    let mut folders =
        vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lore/characters")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).expect("the folder is readable") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|kind| kind == "json") {
                let text = std::fs::read_to_string(&path).expect("the sheet is readable");
                let sheet: serde_json::Value = serde_json::from_str(&text).expect("a sheet");
                sheets.push(sheet);
            }
        }
    }
    let day = |sheet: serde_json::Value| {
        let id = ActorId::from_raw(sheet["id"].as_str().expect("an id"));
        let home = homes.homes.get(id.as_str()).map(|home| home.point);
        let home = home.map(|[x, z]| Vec3::new(x, WALK_Y, z));
        let [x, z] = ["x", "z"].map(|axis| sheet["spawn_location"][axis].as_f64());
        let start = Vec3::new(x?, WALK_Y, z?);
        // As an imported body is set down before the first frame.
        let start = nav.initial_surface_position(start, 40.0, &[]);
        let start = start.expect("open ground near every start");
        let (legs, ..) = build_legs(
            &rounds,
            &resolver,
            &BTreeMap::new(),
            &id,
            sheet["occupation_id"].as_str(),
            home,
            home.unwrap_or(start),
        );
        let mut stops = vec![start];
        stops.extend(home);
        stops.extend(legs.iter().map(|leg| leg.at));
        stops.push(home.unwrap_or(start));
        stops.dedup_by(|b, a| a.distance(*b) < 1.0);
        Some((id, stops))
    };
    let on_the_road = |sheet: &serde_json::Value| {
        let members = rounds.road_parties.iter().flat_map(|party| &party.members);
        members.into_iter().any(|id| sheet["id"] == id.as_str())
    };
    let people: Vec<_> = sheets
        .into_iter()
        .filter(|sheet| sheet["id"] != "player" && !on_the_road(sheet))
        .filter_map(day)
        .collect();
    assert!(people.len() > 450, "{}", people.len());
    people
}

/// No walk may be longer than the same walk in the level city by more than this. The
/// longest detour is 122 m.
const LONGER_M: f64 = 150.0;

// Slow: its #[test] is in `mod slow` at the end of this file.
fn everybody_walks_to_every_stop_of_the_day_in_the_terraced_city() {
    let rooms = |nav: NavData| nav.with_rooms(crate::rooms::ROOMS_JSON).unwrap();
    let [city, level] = [NavData::terraced().unwrap(), nav()].map(rooms);
    let (mut walks, mut metres, mut before, mut longest, mut step) = (0, 0.0, 0.0, 0.0, 0.0);
    let mut stuck = BTreeSet::new();
    for (id, stops) in days(&city) {
        // A stall of the level city can stand where somebody starts in this one.
        let start = level.initial_surface_position(stops[0], 40.0, &[]);
        let start = start.expect("open ground near every start");
        let in_the_level_city = |stop: Vec3| if stop == stops[0] { start } else { stop };
        for pair in stops.windows(2) {
            let [from, to] = [pair[0], pair[1]];
            let path = route_path(&city, &id, from, to);
            let path = path.unwrap_or_else(|| panic!("{id} has no way from {from:?} to {to:?}"));
            let mut at = from;
            let mut walked = 0.0;
            for next in path {
                walked += at.distance(next);
                if !off_plane(at) && !off_plane(next) {
                    assert!(
                        city.segment_walkable_exact(at, next),
                        "{id} {at:?} {next:?}"
                    );
                    assert!(!city.wall_between(at, next), "{id} {at:?} {next:?}");
                    let pieces = (at.distance(next) / 0.25).ceil().max(1.0);
                    let height = |piece: f64| {
                        let there = at + (next - at) * (piece / pieces);
                        terraces::footing([there.x, there.z]).expect("inside the city")
                    };
                    for piece in 0..pieces as usize {
                        let rise = (height(piece as f64 + 1.0) - height(piece as f64)).abs();
                        step = f64::max(step, rise);
                    }
                }
                at = next;
            }
            walks += 1;
            let [mut there, to] = [from, to].map(in_the_level_city);
            let Some(path) = route_path(&level, &id, there, to) else {
                stuck.insert(id.as_str().to_owned());
                continue;
            };
            let mut same = 0.0;
            for next in path {
                same += there.distance(next);
                there = next;
            }
            longest = f64::max(longest, walked - same);
            metres += walked;
            before += same;
        }
    }
    eprintln!(
        "CITY_WALKS walks={walks} km={:.1} level_km={:.1} longest_detour={longest:.0} step={step:.3}",
        metres / 1000.0,
        before / 1000.0,
    );
    assert!(step <= terraces::tests::STEP_M, "{step}");
    assert!(longest <= LONGER_M, "{longest}");
    assert!(metres <= before, "{metres} {before}");
    // One of the cast starts in a yard that the level graph does not reach.
    stuck.remove("p0011");
    assert!(stuck.is_empty(), "{stuck:?}");
}

/// Six who know one another work at the same square. All of them used to come to the street
/// node in its middle, and nobody left it while a friend was there. The watch still do.
#[test]
fn nobody_stands_in_anybody_on_a_square() {
    let clock = clock_on(Office::Dayspring, 1);
    let ids: Vec<_> = (0..6)
        .map(|n| ActorId::from_raw(format!("mson{n}")))
        .collect();
    let half_seconds_together = |nav: &NavData, trade: &str| {
        let square = nav.node_point(nav.place("Coswald's Yard").unwrap().node);
        let nodes = (0..nav.baked_node_count()).map(|node| nav.node_point(node));
        let starts = nodes.filter(|at| (20.0..60.0).contains(&at.distance(square)));
        let mut world = base_world();
        for (id, at) in ids.iter().zip(starts) {
            let worker = person(id.as_str(), at, Some(trade), Significance::Ambient);
            world.add_character(worker);
        }
        let mut round = Round::new();
        round.seed(&mut world, nav, 0.0, &clock);
        for id in &ids {
            let worker = round.people.get_mut(id).unwrap();
            let work = leg(Office::Kindling, "Coswald's Yard", None);
            worker.legs = vec![RoundLeg { at: square, ..work }];
            worker.leash_m = DEFAULT_ROUND_LEASH_M;
            worker.source = None;
            let known = ids.iter().cloned().collect();
            world.characters.get_mut(id).unwrap().state.knows = known;
        }

        let mut together = 0;
        for step in 1..=600 {
            for id in &ids {
                // Nobody goes for food or water.
                world.characters.get_mut(id).unwrap().state.needs = Default::default();
            }
            let now = f64::from(step) * 0.5;
            beat(&mut round, &mut world, nav, &clock, now, 0.5);
            let workers = ids.iter().map(|id| &world.characters[id]);
            let stand = workers.filter(|worker| !worker.is_walking());
            let stand: Vec<Vec3> = stand.map(|worker| worker.position_m()).collect();
            for (k, a) in stand.iter().enumerate().filter(|_| step > 300) {
                together += stand[..k].iter().filter(|b| a.distance(**b) < 0.4).count();
            }
        }
        together
    };
    for (city, nav) in [("level", nav()), ("terraced", NavData::terraced().unwrap())] {
        let trades = ["mason", "militia_and_soldier"];
        let [masons, watch] = trades.map(|trade| half_seconds_together(&nav, trade));
        eprintln!("CITY_TOGETHER {city} masons={masons} watch={watch}");
        assert!(masons <= 60 && watch >= 1500, "{city} {masons} {watch}");
    }
}

/// It takes 23 s without the build cap. The everyday `cargo test --workspace` skips it, and
/// the acceptance gate runs it as `cargo test --workspace -- --ignored slow::`.
mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn everybody_walks_to_every_stop_of_the_day_in_the_terraced_city() {
        super::everybody_walks_to_every_stop_of_the_day_in_the_terraced_city()
    }
}
