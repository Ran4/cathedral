//! The days of the authored cast on the streets of the terraced city, and what has to hold
//! in both cities at once. The other tests of the round are in `tests.rs`.

use super::{
    tests::{
        at_office, base_world, beat, clock_on, leg, person, player, test_weather, warm,
        weather_person,
    },
    *,
};
use crate::{
    character::TravelIntent,
    nav::{LANTHORN, off_plane, terraces},
};

/// The sheets of the authored cast. The road parties start outside the gates and have a
/// road of their own.
fn sheets() -> Vec<serde_json::Value> {
    let rounds: RoundsDoc = serde_json::from_str(ROUNDS_JSON).expect("rounds.json parses");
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
    let on_the_road = |sheet: &serde_json::Value| {
        let members = rounds.road_parties.iter().flat_map(|party| &party.members);
        members.into_iter().any(|id| sheet["id"] == id.as_str())
    };
    sheets.retain(|sheet| sheet["id"] != "player" && !on_the_road(sheet));
    sheets
}

/// Everybody's home, or else where they start the day, and then every stop of
/// their round.
fn days(nav: &NavData) -> Vec<(ActorId, Vec<Vec3>)> {
    let rounds: RoundsDoc = serde_json::from_str(ROUNDS_JSON).expect("rounds.json parses");
    let homes: HomesDoc = serde_json::from_str(HOMES_JSON).expect("homes.json parses");
    let resolver = PlaceResolver::new(nav);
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
    let people: Vec<_> = sheets().into_iter().filter_map(day).collect();
    assert!(people.len() > 450, "{}", people.len());
    people
}

/// No walk may be longer than the same walk in the level city by more than this. The
/// longest detour is 151 m, for `p0097`: a step of three metres in the ground, at
/// (61–66; 191–199), keeps them from the street that they take there. It was 122 m until the
/// streets of the level city were linked where they meet; their own way is as long as before.
const LONGER_M: f64 = 155.0;
/// The ways under the roofs of the cloth halls, from gable to gable: `WAYS` in
/// `scripts/bake_navigation.py`. In the level city, whose streets end two metres from one
/// another there, they save up to half a kilometre. That says nothing about the walls and the
/// stairs of the other, so there the walk is compared with the way past the halls.
const HALLS: [[[f64; 2]; 2]; 4] = [
    [[24.6, 259.1], [44.5, 245.7]],
    [[79.5, 236.4], [100.7, 218.0]],
    [[137.5, 205.0], [158.4, 188.0]],
    [[161.8, 185.5], [180.8, 172.6]],
];

fn in_a_hall(at: Vec3) -> bool {
    in_a_hall_within(at, 1.0)
}

fn in_a_hall_within(at: Vec3, off_m: f64) -> bool {
    HALLS.iter().any(|ends| {
        let [from, to] = ends.map(|[x, z]| Vec3::new(x, at.y, z));
        let way = to - from;
        let share = (at - from).dot(way) / way.dot(way);
        at.distance(from + way * share.clamp(0.0, 1.0)) < off_m
    })
}

// Slow: its #[test] is in `mod slow` at the end of this file.
fn everybody_walks_to_every_stop_of_the_day_in_the_terraced_city() {
    let rooms = |nav: NavData| nav.with_rooms(crate::rooms::ROOMS_JSON).unwrap();
    let [city, level] = [NavData::terraced().unwrap(), NavData::level()].map(rooms);
    let (mut walks, mut metres, mut before, mut longest, mut step) = (0, 0.0, 0.0, 0.0, 0.0);
    let mut stuck = BTreeSet::new();
    let under: Vec<_> = (0..level.node_count())
        .filter(|&node| in_a_hall(level.node_point(node)))
        .collect();
    let mut spared: f64 = 0.0;
    let mut whose = String::new();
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
            let ends = [there, to].map(|at| level.nearest_node(at.x, at.z).expect("a street"));
            let halls = path.iter().any(|&at| in_a_hall(at));
            let mut same = 0.0;
            for next in path {
                same += there.distance(next);
                there = next;
            }
            metres += walked;
            before += same;
            let past = |[start, goal]: [usize; 2]| level.route_nodes_avoiding(start, goal, &under);
            if halls && let Some(past) = past(ends) {
                spared = spared.max(walked - same);
                same = past.length_m;
            }
            if walked - same > longest {
                longest = walked - same;
                whose = format!("{id} from {from:?} to {:?}", pair[1]);
            }
        }
    }
    eprintln!(
        "CITY_WALKS walks={walks} km={:.1} level_km={:.1} longest_detour={longest:.0} \
         through_halls={spared:.0} step={step:.3}",
        metres / 1000.0,
        before / 1000.0,
    );
    assert!(step <= terraces::tests::STEP_M, "{step}");
    assert!(longest <= LONGER_M, "{longest} for {whose}");
    // Control: a walk that is compared with a way through a hall is too long.
    assert!(spared > LONGER_M, "{spared}");
    assert!(metres <= before, "{metres} {before}");
    assert!(stuck.is_empty(), "{stuck:?}");
}

/// Six masons who know one another and work at the same place all morning, for five minutes.
/// `see` gets the number of every half second and where they stand who do not walk.
fn six_masons(
    nav: &NavData,
    work: &str,
    starts: impl Iterator<Item = Vec3>,
    leash_m: f64,
    mut see: impl FnMut(i32, &[Vec3]),
) {
    let clock = clock_on(Office::Dayspring, 1);
    let ids: Vec<_> = (0..6)
        .map(|n| ActorId::from_raw(format!("mson{n}")))
        .collect();
    let mut world = base_world();
    for (id, at) in ids.iter().zip(starts) {
        let worker = person(id.as_str(), at, Some("mason"), Significance::Ambient);
        world.add_character(worker);
    }
    let mut round = Round::new();
    round.seed(&mut world, nav, 0.0, &clock);
    for id in &ids {
        let worker = round.people.get_mut(id).unwrap();
        let at = nav.node_point(nav.place(work).unwrap().node);
        let work = leg(Office::Kindling, work, None);
        worker.legs = vec![RoundLeg { at, ..work }];
        worker.leash_m = leash_m;
        worker.source = None;
        let known = ids.iter().cloned().collect();
        world.characters.get_mut(id).unwrap().state.knows = known;
    }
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
        see(step, &stand);
    }
}

/// All used to come to the street node in the middle of the square, and nobody left it while
/// a friend was there. Those who are pinned to their post still stand on it.
#[test]
fn nobody_stands_in_anybody_on_a_square() {
    let half_seconds_together = |nav: &NavData, leash_m: f64| {
        let square = nav.node_point(nav.place("Coswald's Yard").unwrap().node);
        let nodes = (0..nav.baked_node_count()).map(|node| nav.node_point(node));
        let starts = nodes.filter(|at| (20.0..60.0).contains(&at.distance(square)));
        let mut together = 0;
        six_masons(nav, "Coswald's Yard", starts, leash_m, |step, stand| {
            for (k, a) in stand.iter().enumerate().filter(|_| step > 300) {
                together += stand[..k].iter().filter(|b| a.distance(**b) < 0.4).count();
            }
        });
        together
    };
    for (city, nav) in [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ] {
        let leashes = [DEFAULT_ROUND_LEASH_M, 0.0];
        let [free, pinned] = leashes.map(|leash_m| half_seconds_together(&nav, leash_m));
        eprintln!("CITY_TOGETHER {city} free={free} pinned={pinned}");
        assert!(free <= 60 && pinned >= 1500, "{city} {free} {pinned}");
    }
}

/// The whole cast and their rounds, on the morning of a market day.
fn the_cast(nav: &NavData) -> (World, Round) {
    let shelters = include_str!("../../../../assets/world/shelters.json");
    let shelters = crate::ShelterMap::from_json_str(shelters).expect("shelters.json parses");
    let mut world = base_world();
    world.shelters = std::sync::Arc::new(shelters);
    for sheet in sheets() {
        let [x, z] = ["x", "z"].map(|axis| sheet["spawn_location"][axis].as_f64());
        let (Some(id), Some(x), Some(z)) = (sheet["id"].as_str(), x, z) else {
            continue;
        };
        let trade = sheet["occupation_id"].as_str();
        let at = Vec3::new(x, WALK_Y, z);
        world.add_character(person(id, at, trade, Significance::Ambient));
    }
    let mut round = Round::new();
    round.seed(&mut world, nav, 0.0, &clock_on(Office::Dayspring, 2));
    (world, round)
}

/// Where the whole cast would stand that morning: at their posts, as they used to, and on the
/// places of their own.
#[test]
fn the_cast_stand_apart_at_their_posts() {
    for (city, nav) in [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ] {
        let (world, round) = the_cast(&nav);

        let mut stand = [Vec::new(), Vec::new()];
        let mut without = 0;
        for (id, person) in &round.people {
            let leg = active_leg(&person.legs, Office::Dayspring, Weekday::of_day(2));
            let Some(leg) = leg.filter(|leg| !leg.is_home && person.leash_m > 0.0) else {
                continue;
            };
            let place = round.own_place(&world, &nav, id, leg.at);
            without += usize::from(place.is_none());
            stand[0].push(leg.at);
            stand[1].push(place.unwrap_or(leg.at));
        }
        let together = |stand: &Vec<Vec3>| {
            let pairs = stand.iter().enumerate();
            let near = |(k, a): (usize, &Vec3)| {
                stand[..k].iter().filter(|b| a.distance(**b) < 0.4).count()
            };
            pairs.map(near).sum::<usize>()
        };
        let [before, now] = stand.each_ref().map(together);
        eprintln!(
            "CITY_PLACES {city} people={} without={without} before={before} now={now}",
            stand[0].len()
        );
        // Those without are the keepers of the stalls and the visitors below.
        assert!(before >= 5000 && now <= 60 && without <= 40, "{city}");

        // At any hour of any day nobody's place is in somebody else's.
        let mine = |id: &ActorId| {
            let mine = round.own_places.get(id).into_iter().flatten();
            mine.map(|[_, place]| *place).collect::<Vec<_>>()
        };
        let mut nearest = f64::INFINITY;
        for (k, id) in round.people.keys().enumerate() {
            for other in round.people.keys().take(k) {
                for (a, b) in mine(id)
                    .iter()
                    .flat_map(|a| mine(other).into_iter().map(move |b| (a, b)))
                {
                    nearest = nearest.min(a.distance(b));
                }
            }
        }
        let places: usize = round.own_places.values().map(Vec::len).sum();
        println!("CITY_OWN_PLACES {city} places={places} nearest={nearest:.2}");
        assert!(places > 550 && nearest >= 0.6, "{city}: {places} {nearest}");

        // The game draws these eight on places reckoned from the street node.
        let lanthorn = nav.node_point(nav.place("The Lanthorn").unwrap().node);
        for id in standing::LANTHORN_VISITORS.map(ActorId::from_raw) {
            let legs = &round.people[&id].legs;
            assert!(legs.iter().any(|leg| leg.at == lanthorn), "{id}");
            assert_eq!(round.own_place(&world, &nav, &id, lanthorn), None, "{id}");
        }
    }
}

/// The wagons drive through whoever stands in their way. Nobody has their place there or
/// wanders to it, the watch at the gates included, and nobody is without a place for it.
/// Whoever sells at a counter still stands near enough to it.
#[test]
fn nobody_has_their_place_in_the_way_of_the_wagons() {
    for (city, nav) in [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ] {
        let (world, round) = the_cast(&nav);
        let clear = |at: Vec3| cart_road::leaves_room(&nav, at);
        let (mut places, mut in_the_way, mut sellers) = (0, 0, 0);
        let mut faults = Vec::new();
        for (id, person) in &round.people {
            let posts = person.legs.iter().filter(|leg| !leg.is_home);
            for leg in posts.filter(|leg| round.stands_apart(&nav, id, leg.at)) {
                if person.leash_m <= 0.0 {
                    continue;
                }
                // The posts themselves lie there, so there is something to find.
                in_the_way += usize::from(!clear(leg.at));
                if !clear(leg.at) && round.is_free(&world, &nav, id, leg.at) {
                    faults.push(format!("{id} may wander to {}", leg.label));
                }
                let place = round.own_place(&world, &nav, id, leg.at);
                let Some(place) = place.filter(|place| clear(*place)) else {
                    faults.push(format!("{id} at {}: {place:?}", leg.label));
                    continue;
                };
                places += 1;
                let mut counters = round.counters.values();
                let sold = counters.find(|c| c.seller == *id && c.site == leg.label);
                if let Some(counter) = sold {
                    sellers += 1;
                    if place.distance(counter.pitch) > counter.radius_m {
                        faults.push(format!("{id} is too far from {}", counter.id));
                    }
                }
            }
        }
        println!("CITY_WAGONS {city} places={places} posts={in_the_way} sellers={sellers}");
        assert!(faults.is_empty(), "{city}: {faults:#?}");
        assert!(
            places > 900 && in_the_way > 50 && sellers >= 3,
            "{city}: {places} {in_the_way} {sellers}"
        );
    }
}

/// A save from before that rule can have somebody in the way of the wagons, and so can the
/// first morning. They are at their post, so no bell calls them away from there. They leave
/// when they stretch their legs, within a minute or two, and do not come back to it.
#[test]
fn whoever_stands_in_the_way_of_the_wagons_soon_leaves_it() {
    for (city, nav) in [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ] {
        let work = "The Draper's Reach";
        let post = nav.node_point(nav.place(work).unwrap().node);
        let starts = std::iter::repeat(post);
        let mut last = 0;
        six_masons(&nav, work, starts, DEFAULT_ROUND_LEASH_M, |step, stand| {
            if !stand.iter().all(|at| cart_road::leaves_room(&nav, *at)) {
                last = step;
            }
        });
        println!(
            "CITY_OUT_OF_THE_WAY {city} seconds={:.1}",
            f64::from(last) * 0.5
        );
        assert!((1..=300).contains(&last), "{city}: {last}");
    }
}

/// So far is `p` from the walk between `a` and `b`.
fn off_the_walk(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let along = b - a;
    let part = (p - a).dot(along) / along.length_squared();
    p.distance(a + along * part.clamp(0.0, 1.0))
}

/// Everybody has a place in the nave of the Lanthorn, by the order of the whole cast. The
/// aisle between them is two metres wide, nobody stands in a pier or by the leaves of the
/// doors, and the way there leads through nobody and ends with a step towards the altar. The
/// two who sit nearer to it pass the four mothers on the runner by its edge.
#[test]
fn everybody_has_a_place_in_the_nave_and_a_way_to_it() {
    let sheets = sheets();
    let ids = sheets.iter().map(|sheet| sheet["id"].as_str());
    let mut ids: Vec<_> = ids
        .map(|id| ActorId::from_raw(id.expect("an id")))
        .collect();
    ids.sort();
    assert!(ids.len() > 500, "{}", ids.len());
    let ranked = ids.iter().enumerate();
    let places: Vec<Vec3> = ranked
        .map(|(rank, id)| standing::in_the_nave(id, rank).expect("room for everybody"))
        .collect();
    assert_eq!(standing::in_the_nave(&ids[0], 520), None);
    for (k, at) in places.iter().enumerate() {
        assert!((1.34..11.3).contains(&at.x.abs()), "{at:?}");
        assert!((35.0..71.0).contains(&at.z), "{at:?}");
        let mut before = places[..k].iter();
        assert!(before.all(|other| at.distance(*other) >= 0.8), "{at:?}");
    }
    for nav in [NavData::level(), NavData::terraced().unwrap()] {
        let doors = nav.place("The Great Rose and eye").unwrap().node;
        for seat in [-2.875, 2.875] {
            let (_, way) = nav.nave_way(Vec3::new(seat, WALK_Y, 29.625)).unwrap();
            for mother in [-2.22, -0.74, 0.74, 2.22].map(|x| Vec3::new(x, WALK_Y, 32.25)) {
                let mut walks = way.points.windows(2);
                assert!(walks.all(|walk| off_the_walk(mother, walk[0], walk[1]) >= 0.9));
            }
        }
        for at in &places {
            let (node, way) = nav.nave_way(*at).expect("a way out");
            assert_eq!(node, doors);
            assert!(way.points.last().unwrap().x.abs() <= 3.0);
            let [spot, gap] = [way.points[0], way.points[1]];
            assert!(spot.x == gap.x && gap.z - spot.z > 0.5, "{at:?}");
            for walk in way.points.windows(2) {
                let mut others = places.iter().filter(|other| *other != at);
                assert!(
                    others.all(|other| off_the_walk(*other, walk[0], walk[1]) >= 0.4),
                    "{at:?} {walk:?}"
                );
            }
        }
    }
}

/// A Bellday as a save from before the nave was open left it, with the congregation in the
/// corner outside. They come in and face the altar. At noon they go out by the whole width
/// of the doors, first the row that is nearest them, and it takes about a minute, whether the
/// round or hunger calls them. One of the eight who are drawn at the corner stays there.
#[test]
fn the_congregation_comes_in_from_the_corner_and_leaves_a_row_at_a_time() {
    let clock = clock_on(Office::Dayspring, 0);
    let ids: Vec<_> = (0..200)
        .map(|n| ActorId::from_raw(format!("flock{n:03}")))
        .collect();
    let visitor = ActorId::from_raw("c5tbo");
    let has_a_home = |id: &ActorId| id.as_str().ends_with(['1', '3', '5', '7', '9']);
    for (city, nav) in [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ] {
        let corner = Vec3::new(-48.0, WALK_Y, -1.0);
        assert!(nav.is_walkable(corner.x, corner.z));
        let mut world = base_world();
        world.nav = Some(std::sync::Arc::new(nav.clone()));
        for id in ids.iter().chain([&visitor]) {
            let one = person(id.as_str(), corner, Some("mason"), Significance::Ambient);
            world.add_character(one);
        }
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        let [gradine, home] = ["The Gradine", "Maren's Green"]
            .map(|name| nav.node_point(nav.place(name).unwrap().node));
        for (id, one) in &mut round.people {
            let prayer = leg(Office::Dayspring, "The Lanthorn", None);
            let dinner = leg(Office::HighWick, "The Gradine", None);
            one.legs = vec![
                RoundLeg {
                    at: LANTHORN,
                    doing: Arrival::Pray,
                    ..prayer
                },
                RoundLeg {
                    at: gradine,
                    ..dinner
                },
            ];
            one.source = None;
            one.home = has_a_home(id).then_some(home);
        }
        let half_a_second = |round: &mut Round, world: &mut World, now: f64| {
            for (id, one) in &mut world.characters {
                one.state.needs = Default::default();
                // By noon whoever has a hearth goes to it.
                if now > 700.0 && has_a_home(id) {
                    one.state.needs.hunger = 0.5 * HUNGER_FAMISHED;
                }
            }
            beat(round, world, &nav, &clock, now, 0.5);
        };
        for step in 1..=440 {
            half_a_second(&mut round, &mut world, f64::from(step) * 0.5);
        }
        let place = |round: &Round, id: &ActorId| round.nave_place(id).unwrap();
        for id in &ids {
            let one = &world.characters[id];
            let off = one.position_m().distance(place(&round, id));
            assert!(off <= standing::AT_PLACE_M, "{city} {id}: {off}");
            let yaw = one.facing_yaw();
            assert!(
                yaw.sin().abs() < 0.1 && yaw.cos() > 0.9,
                "{city} {id}: {yaw}"
            );
        }
        let outside = world.characters[&visitor].position_m();
        assert!(nav.nave_door(outside).is_none(), "{outside:?}");
        let morning = round.census(&world, &clock, 220.0);
        assert!(morning.by_place["The Lanthorn"] >= ids.len(), "{city}");
        // The law looks for them where they are.
        let lead = &round.leads_of(&ids[7], clock.at(220.0))[0];
        assert_eq!(lead.at, place(&round, &ids[7]));
        assert_eq!(lead.label, "The Lanthorn");

        // An hour of the game takes two and a half minutes, so the bell rings at 750 s.
        let mut out: BTreeMap<ActorId, (f64, f64)> = BTreeMap::new();
        let mut before_the_doors = BTreeMap::new();
        for step in 1..=220 {
            let after = f64::from(step) * 0.5;
            half_a_second(&mut round, &mut world, 750.0 + after);
            for id in &ids {
                let at = world.characters[id].position_m();
                if at.z > 80.5 {
                    out.entry(id.clone()).or_insert((after, at.x));
                }
                if at.z > 83.5 {
                    before_the_doors.entry(id.clone()).or_insert(at.x);
                }
            }
        }
        assert_eq!(out.len(), ids.len(), "{city}");
        let row = |ids: &[ActorId]| -> Vec<f64> { ids.iter().map(|id| out[id].0).collect() };
        let [altar, doors] = [row(&ids[..20]), row(&ids[180..])];
        let latest = |row: &[f64]| row.iter().copied().fold(0.0, f64::max);
        let first = altar.iter().copied().fold(f64::INFINITY, f64::min);
        eprintln!(
            "CITY_CONGREGATION {city} doors={:.0} altar={first:.0}..{:.0}",
            latest(&doors),
            latest(&altar)
        );
        assert!(latest(&doors) < first && first > 60.0, "{city}");
        assert!(latest(&altar) <= 110.0, "{city}");
        // Abreast in the doors, and still outside them.
        assert!(out.values().any(|(_, x)| *x < -1.5) && out.values().any(|(_, x)| *x > 1.5));
        let abreast = before_the_doors.values().map(|x| (*x * 2.0).round() as i64);
        assert!(abreast.collect::<BTreeSet<_>>().len() >= 5, "{city}");
    }
}

/// Whoever says that they are off to the Lanthorn ends in the nave too, even from so near
/// the corner that the way round the church is many times longer than the way there.
#[test]
fn an_errand_to_the_lanthorn_ends_in_its_nave() {
    use crate::character::IntentTarget;
    let clock = clock_on(Office::Dayspring, 1);
    let id = ActorId::from_raw("flock");
    for nav in [NavData::level(), NavData::terraced().unwrap()] {
        let mut nodes = (0..nav.baked_node_count()).map(|node| nav.node_point(node));
        let start = nodes.find(|at| (30.0..60.0).contains(&at.distance(LANTHORN)));
        let mut world = base_world();
        world.nav = Some(std::sync::Arc::new(nav.clone()));
        let one = person(
            id.as_str(),
            start.unwrap(),
            Some("mason"),
            Significance::Ambient,
        );
        world.add_character(one);
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        world.characters.get_mut(&id).unwrap().state.intent = Some(TravelIntent {
            target: IntentTarget::Place {
                place_id: crate::ids::PlaceId::from_raw("lanthorn"),
                name: "The Lanthorn".into(),
                point: LANTHORN,
            },
            budget_seconds: crate::GO_TO_MIN_BUDGET_SECONDS,
            deadline: None,
        });
        let mut now = 0.0;
        while world.characters[&id].state.intent.is_some() {
            world.characters.get_mut(&id).unwrap().state.needs = Default::default();
            now += 0.5;
            beat(&mut round, &mut world, &nav, &clock, now, 0.5);
        }
        let one = &world.characters[&id];
        let told = one.inbox().iter();
        let arrived = told.filter(|line| line.as_str() == "You have arrived at The Lanthorn.");
        assert_eq!(arrived.count(), 1, "{:?}", one.inbox());
        let inside = round.nave_place(&id).unwrap();
        assert!(one.position_m().distance(inside) <= crate::PLACE_ARRIVE_RADIUS_M);
    }
}

/// The keeper of the Stone House and its two guards, at the hour when all three are there.
/// Each has a side of the room, near enough to keep who is held, and none stands where a
/// prisoner does.
#[test]
fn the_watch_leave_the_middle_of_a_station_to_whoever_is_kept() {
    use crate::custody::{STATION_ARRIVE_RADIUS_M, STATION_PLACE_NAMES, cell_standings};
    let clock = clock_on(Office::HighWick, 1);
    let ids = ["p009w", "p009y", "p00a2"].map(ActorId::from_raw);
    for nav in [NavData::level(), NavData::terraced().unwrap()] {
        let mut world = base_world();
        world.nav = Some(std::sync::Arc::new(nav.clone()));
        // At a gate with leaves that is not the place itself, which lies in them.
        let places = PlaceRegistry::from_embedded(&nav).expect("places.json loads");
        let middle = |name: &str| places.named(name).expect(name).point;
        let clear = |guard: Vec3, name: &str| {
            let middle = middle(name);
            assert!(guard.distance(middle) <= STATION_ARRIVE_RADIUS_M, "{name}");
            for kept in cell_standings(&world, middle, 12) {
                assert!(guard.distance(kept) >= 0.7, "{name}: {guard:?} {kept:?}");
            }
        };
        for name in STATION_PLACE_NAMES {
            let guards = crate::custody::guard_standings(&nav, middle(name));
            let guards: Vec<_> = guards.take(3).collect();
            assert_eq!(guards.len(), 3, "{name}");
            for (k, guard) in guards.iter().enumerate() {
                clear(*guard, name);
                assert!(
                    guards[..k]
                        .iter()
                        .all(|other| guard.distance(*other) >= 1.0)
                );
            }
        }

        let start = middle("Bellstand watch-bell tower");
        for id in &ids {
            let guard = person(
                id.as_str(),
                start,
                Some("bailiff_and_gaoler"),
                Significance::Minor,
            );
            world.add_character(guard);
        }
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        for step in 1..=400 {
            for id in &ids {
                world.characters.get_mut(id).unwrap().state.needs = Default::default();
            }
            let now = f64::from(step) * 0.5;
            beat(&mut round, &mut world, &nav, &clock, now, 0.5);
        }
        let at = ids.each_ref().map(|id| world.characters[id].position_m());
        let clear = |guard: Vec3| {
            let middle = middle("The Stone House");
            let kept = cell_standings(&world, middle, 12);
            guard.distance(middle) <= STATION_ARRIVE_RADIUS_M
                && kept.iter().all(|kept| guard.distance(*kept) >= 0.7)
        };
        assert!(at.into_iter().all(clear), "{at:?}");
        for [a, b] in [[at[0], at[1]], [at[1], at[2]], [at[0], at[2]]] {
            assert!(a.distance(b) >= 1.0, "{at:?}");
        }
    }
}

/// The leaves of the Stone Gate and the River Gate are shut from the Snuffing, and swing in over the passage. Nobody
/// has a place there or outside them, or wanders to it: not the watch, whom all the rain finds under the vault, nor
/// whoever is held there. Those who keep the gates are at their post within.
#[test]
fn nobody_has_their_place_in_the_leaves_of_a_gate() {
    use crate::{custody, gate_leaves};
    for (city, nav) in [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ] {
        let (mut world, round) = the_cast(&nav);
        world.nav = Some(std::sync::Arc::new(nav.clone()));
        let mut keepers = BTreeSet::new();
        let mut faults = Vec::new();
        for (id, person) in &round.people {
            for leg in &person.legs {
                let gate = gate_leaves::LEAVES
                    .iter()
                    .find(|gate| gate.place == leg.label);
                let pinned = person.leash_m <= 0.0;
                if let Some(gate) = gate.filter(|_| !pinned) {
                    keepers.insert(id.as_str());
                    assert_eq!(leg.at, gate.post, "{id}");
                }
                // Petronel has her swine there by day, and the leaves wait for them in the evening.
                let evening = leg.from.gates_are_shut();
                if pinned && !evening && gate.is_some() {
                    assert_eq!(id.as_str(), "p007x");
                    continue;
                }
                let place = round.stand_at(&world, &nav, id, leg.at).unwrap_or(leg.at);
                if !gate_leaves::leave_room(place) {
                    faults.push(format!("{id} at {}: {place:?}", leg.label));
                }
                if gate.is_some() && !world.shelters.waiting_cover(place) {
                    faults.push(format!("{id} at {} has no roof: {place:?}", leg.label));
                }
            }
            let mine = round.own_places.get(id).into_iter().flatten();
            for [post, place] in mine {
                if !gate_leaves::leave_room(*place) {
                    faults.push(format!("{id} has {place:?} at {post:?}"));
                }
            }
        }
        assert!(faults.is_empty(), "{city}: {faults:#?}");
        assert_eq!(
            keepers,
            BTreeSet::from(["p00a7", "p00ad", "p00ae", "p00ag"]),
            "{city}"
        );

        let guard = ActorId::from_raw("p00ae");
        for gate in &gate_leaves::LEAVES {
            // The street node itself lies in them, so there is something to find.
            let node = nav.node_point(nav.place(gate.place).unwrap().node);
            assert!(!gate_leaves::leave_room(node) && gate_leaves::leave_room(gate.post));
            assert!(!round.is_free(&world, &nav, &guard, node));
            assert!(
                world.shelters.waiting_cover(gate.post),
                "{city} {}",
                gate.place
            );
            // Whoever is held there, and whoever walks there, is within.
            let station = custody::station_named(&world.places, gate.place).expect("a station");
            assert_eq!(station.point, gate.post);
            let kept = custody::cell_standings(&world, station.point, custody::CUSTODY_MAX_ARRESTS);
            assert_eq!(
                kept.len(),
                custody::CUSTODY_MAX_ARRESTS,
                "{city} {}",
                gate.place
            );
            assert!(kept.into_iter().all(gate_leaves::leave_room));
            // The way there from the street is open.
            let way = route_path_to_point(&nav, &guard, nav.node_point(464), gate.post);
            let end = way.expect("a way").last().copied();
            assert!(
                end.is_some_and(|end| end.distance(gate.post) < 0.01),
                "{city}"
            );
        }
        // The wagons and the swine still go by the place itself.
        assert!(gate_leaves::is_post(gate_leaves::LEAVES[0].post));
    }
}

/// Under the vaults of those two gates the leaves come at the Snuffing. Whoever waits there for the rain to end
/// leaves at the bell, and nobody comes before Dayspring. The two gates with a grate keep theirs all night.
#[test]
fn the_vaults_with_leaves_shelter_nobody_at_night() {
    let nav = NavData::level();
    let shelters = include_str!("../../../../assets/world/shelters.json");
    let shelters = crate::ShelterMap::from_json_str(shelters).unwrap();
    let mut world = base_world();
    world.shelters = std::sync::Arc::new(shelters);
    world.current_weather = Some(test_weather(WeatherKind::Downpour, 0.88));
    for (gate, all_night) in [
        ("stone_gate_vault", false),
        ("river_gate_vault", false),
        ("wool_gate_vault", true),
        ("harne_gate_vault", true),
    ] {
        let mut roofs = world.shelters.shelters().iter();
        let shelter = roofs.position(|roof| roof.id == gate).unwrap();
        let roof = &world.shelters.shelters()[shelter];
        for office in Office::ALL {
            let open = all_night || !office.gates_are_shut();
            assert_eq!(roof.is_open(office), open, "{gate} {office:?}");
        }
        let target = nav.node_point(roof.route_node);
        let id = ActorId::from_raw("waits");
        world.add_character(person("waits", target, Some("baker"), Significance::Minor));
        let mut round = Round::default();
        round.people.insert(id.clone(), weather_person(target));
        let claim = WeatherShelterIntent {
            shelter,
            target,
            release_threshold: 0.22,
            below_since_days: None,
            release_after_days: 1.0,
        };
        round.weather_shelter_intents.insert(id.clone(), claim);
        for (office, stays) in [(Office::Lamplight, true), (Office::Snuffing, all_night)] {
            world.current_time = Some(at_office(office, Weekday::Second));
            update_weather_shelter_intents(&mut round, &mut world, 0.0, 0.0);
            let there = round.weather_shelter_intents.contains_key(&id);
            assert_eq!(there, stays, "{gate} {office:?}");
        }
        world.characters.remove(&id);
    }
}

/// The wharves outside the River Gate can be walked to while it is open. At night there is no way, and a walk that
/// is late for the leaves ends there.
#[test]
fn nobody_sets_out_through_leaves_that_are_shut() {
    let nav = NavData::level();
    let id = ActorId::from_raw("walks");
    let mut world = base_world();
    world.nav = Some(std::sync::Arc::new(nav.clone()));
    world.places = PlaceRegistry::from_embedded(&nav).unwrap();
    let from = nav.node_point(29);
    world.add_character(person("walks", from, Some("baker"), Significance::Minor));
    let [wharves, gate] = ["Outer Serle wharves", "The River Gate"].map(|name| {
        let place = world.places.named(name).unwrap();
        (place.id.clone(), place.point)
    });
    assert!(crate::gate_leaves::shutting_out(wharves.1).is_some());
    let known = &mut world.characters.get_mut(&id).unwrap().state.places_known;
    known.extend([wharves.0.clone(), gate.0.clone()]);
    let go = |world: &mut World, office, place: &PlaceId| {
        world.current_time = Some(at_office(office, Weekday::Second));
        let args = serde_json::json!({ "place_id": place.as_str() });
        crate::apply_action(world, &id, "go_to", &args)
    };
    for office in [Office::Snuffing, Office::Watch, Office::Kindling] {
        let refused = go(&mut world, office, &wharves.0).unwrap_err();
        assert_eq!(refused.code, crate::ActionErrorCode::NoRoute);
        assert!(
            refused.message.contains("shut until Dayspring"),
            "{refused}"
        );
        go(&mut world, office, &gate.0).expect("the gate itself is within");
    }
    go(&mut world, Office::Lamplight, &wharves.0).expect("by day it is open");
    let mut round = Round::new();
    round.people.insert(id.clone(), weather_person(from));
    let mut nudges = Vec::new();
    tick_intents(
        &mut round,
        &mut world,
        &nav,
        0.0,
        &BTreeSet::new(),
        &mut nudges,
    );
    assert!(world.characters[&id].state.intent.is_some());
    world.current_time = Some(at_office(Office::Snuffing, Weekday::Second));
    tick_intents(
        &mut round,
        &mut world,
        &nav,
        1.0,
        &BTreeSet::new(),
        &mut nudges,
    );
    assert!(world.characters[&id].state.intent.is_none());
    let mut heard = world.characters[&id].state.inbox.iter();
    assert!(heard.any(|line| line.contains("shut for the night")));
}

/// The keeper of the Stone House is not sent after anybody while she is due there, also when she has
/// not come there yet (`orders::pursue`).
#[test]
fn whoever_is_on_the_way_to_a_cell_is_due_there() {
    let nav = NavData::level();
    let [keeper, kept] = ["p009w", "kept0"].map(ActorId::from_raw);
    let mut world = base_world();
    world.nav = Some(std::sync::Arc::new(nav.clone()));
    let start = nav.node_point(nav.place("The Wickmarket").unwrap().node);
    for (id, job) in [(&keeper, "bailiff_and_gaoler"), (&kept, "mason")] {
        world.add_character(person(id.as_str(), start, Some(job), Significance::Minor));
    }
    let mut round = Round::new();
    round.seed(&mut world, &nav, 0.0, &clock_on(Office::Dayspring, 1));
    let due = |world: &World, id: &ActorId, office| {
        round.is_due_at_a_cell(world, id, at_office(office, Weekday::Second))
    };
    // Nobody is kept there yet.
    assert!(!due(&world, &keeper, Office::Dayspring));
    let station = crate::custody::stone_house(&world.places).unwrap();
    let guard = keeper.clone();
    world.custody.seize(kept.clone(), guard, None, station, 0.0);
    assert!(
        !due(&world, &keeper, Office::Dayspring),
        "only on the way there"
    );
    assert!(world.custody.commit(&kept, 0.0).is_some());
    assert!(
        !crate::custody::keeps_a_post(&world, &keeper),
        "she is at the Wickmarket"
    );
    assert!(due(&world, &keeper, Office::Dayspring));
    // Control: somebody whose work is elsewhere.
    assert!(!due(&world, &kept, Office::Dayspring));
}

/// Bellfoot Passage has an arch to the square and a gate to the yard, by X and Z, and the streets
/// lead through both.
const OPENINGS: [[f64; 4]; 2] = [
    [34.45, -169.1, 35.15, -164.9],
    [39.95, -171.26, 40.65, -167.86],
];

/// Gile goes home under the stair of the watch, by streets that are open, and sleeps clear of both
/// openings, of the walls and of whoever waits there for the rain to end.
#[test]
fn gile_sleeps_beside_the_way_through_bellfoot_passage() {
    let gile = ActorId::from_raw(hangman::GILE);
    let bed = hangman::BED;
    let off = |at: Vec3| {
        let from = |[x0, z0, x1, z1]: [f64; 4]| {
            Vec3::new(at.x.clamp(x0, x1), at.y, at.z.clamp(z0, z1)).distance(at)
        };
        OPENINGS.map(from).into_iter().fold(f64::INFINITY, f64::min)
    };
    for nav in [NavData::level(), NavData::terraced().unwrap()] {
        assert!(hangman::local_walk(&gile, bed));
        // From the square at Lamplight, and from the node where an old save has him asleep.
        let node = nav.node_point(nav.place("Bellfoot Passage").unwrap().node);
        for from in [Vec3::new(26.375, WALK_Y, -177.375), node] {
            let path = route_path_to_point(&nav, &gile, from, bed).expect("a way to bed");
            assert!(planar_close(*path.last().unwrap(), bed), "{path:?}");
            let mut at = from;
            for next in path {
                assert!(nav.segment_walkable_exact(at, next), "{at:?} {next:?}");
                at = next;
            }
        }
        // The curfew sends whoever is not at home there.
        assert!(node.distance(bed) > HOME_ARRIVE_RADIUS_M);
        assert!(node.distance(bed) < ROUND_ARRIVE_RADIUS_M);
        assert!(off(bed) > 2.0, "{}", off(bed));
        for slot in &nav.resident_places().shelter_spots {
            assert!(slot.spot.position().distance(bed) > 0.7);
        }
        // Control: the node itself, where he used to sleep.
        assert!(off(node) < 0.8);

        // Somebody talks to him two metres from it, where another would be at home. He still goes
        // to bed.
        let clock = clock_on(Office::Snuffing, 2);
        let mut world = base_world();
        let start = Vec3::new(37.4, WALK_Y, -166.2);
        assert!(start.distance(bed) < HOME_ARRIVE_RADIUS_M);
        world.add_character(person(hangman::GILE, start, None, Significance::Minor));
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        world.characters.get_mut(&gile).unwrap().state.position_m = start;
        for step in 1..=120 {
            world.characters.get_mut(&gile).unwrap().state.needs = Default::default();
            let now = f64::from(step) * 0.5;
            beat(&mut round, &mut world, &nav, &clock, now, 0.5);
        }
        let at = world.characters[&gile].position_m();
        assert!(at.distance(bed) <= hangman::AT_BED, "{at:?}");
    }
}

/// Both cities, with the doors and the rooms that the game has.
fn cities_with_rooms() -> [(&'static str, NavData); 2] {
    let cities = [
        ("level", NavData::level()),
        ("terraced", NavData::terraced().unwrap()),
    ];
    cities.map(|(city, nav)| (city, nav.with_rooms(crate::rooms::ROOMS_JSON).unwrap()))
}

/// The post of a place of work: the street node that the round goes to.
fn street_before(nav: &NavData, place: &at_work::Place) -> Vec3 {
    nav.node_point(nav.place(place.post()).unwrap().node)
}

/// Those who work in the houses that stand open go on from the street, each to a place of their
/// own, and the law knows it.
#[test]
fn whoever_works_in_an_open_house_has_room_there() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        let mut longest: f64 = 0.0;
        for place in &at_work::PLACES {
            let id = ActorId::from_raw(place.who);
            let post = street_before(&nav, place);
            let way = nav.connected_route(post, place.at, 0.0);
            let way = way.unwrap_or_else(|| panic!("{city} {id}: no way to {:?}", place.at));
            longest = longest.max(way.length_m);
            assert!(cart_road::leaves_room(&nav, place.at), "{city} {id}");
            // Nobody stands in the way through a cloth hall.
            assert!(!in_a_hall_within(place.at, 0.5), "{city} {id}");
            for &office in place.hours() {
                let time = at_office(office, Weekday::Second);
                let leg = round_leg(&round.people[&id], time).unwrap();
                let called = (leg.label.as_str(), leg.at);
                assert_eq!(called, (place.post(), post), "{city} {id} {office:?}");
                world.current_time = Some(time);
                let own = round.own_place(&world, &nav, &id, post);
                assert_eq!(own, Some(place.at), "{city} {id} {office:?}");
                let lead = &round.leads_of(&id, time)[0];
                assert_eq!((lead.label.as_str(), lead.at), (place.post(), place.at));

                let others = at_work::PLACES
                    .iter()
                    .filter(|other| other.who != place.who);
                for other in others.filter(|other| other.hours().contains(&office)) {
                    let apart = other.at.distance(place.at);
                    assert!(apart > 0.7, "{city} {id} and {}: {apart:.2}", other.who);
                }
            }
            // Control: at night there is no work.
            let night = round.work_place(&id, post, Office::Watch, Weekday::Second);
            assert!(night.is_none(), "{city} {id}");
        }
        println!("CITY_AT_WORK {city} longest={longest:.0}");
        assert!((60.0..130.0).contains(&longest), "{city}: {longest:.0}");

        // Ewart Skell is the only one at the Reach on a Bellday, and the halls are shut then.
        let skell = ActorId::from_raw("e1skl");
        let reach = nav.node_point(nav.place("The Draper's Reach").unwrap().node);
        let on = |day| round.work_place(&skell, reach, Office::Dayspring, day);
        assert!(on(Weekday::Bellday).is_none() && on(Weekday::Second).is_some());
    }
}

/// Whoever comes to buy stands behind the last one, and the line shuts neither the street nor the
/// way of the wagons.
#[test]
fn there_is_a_line_at_every_stall() {
    for (city, nav) in cities_with_rooms() {
        let (_, round) = the_cast(&nav);
        let streets: Vec<[Vec3; 2]> = (0..nav.node_count())
            .flat_map(|node| {
                nav.adjacency()[node]
                    .iter()
                    .map(move |edge| [node, edge.to])
            })
            // One end is only a mark on the map where it leads nowhere.
            .filter(|ends| {
                ends[0] < ends[1] && ends.iter().all(|end| nav.adjacency()[*end].len() > 1)
            })
            .map(|ends| ends.map(|node| nav.node_point(node)))
            .collect();
        let off_the_street = |p: Vec3| {
            let off = |[a, b]: &[Vec3; 2]| {
                let way = *b - *a;
                let part = (p - *a).dot(way) / way.length_squared().max(1e-9);
                p.distance(*a + way * part.clamp(0.0, 1.0))
            };
            streets.iter().map(off).fold(f64::INFINITY, f64::min)
        };
        let lines: Vec<(&str, Vec<Vec3>)> = round
            .stalls
            .iter()
            .filter(|stall| !stall.is_bread_board())
            .map(|stall| {
                let line = stand_table::line(&stall.name).expect("a line");
                assert!(
                    stall.bread_line.is_some(),
                    "{city}: {} is shut in",
                    stall.name
                );
                (stall.name.as_str(), line.places.clone())
            })
            .collect();
        assert_eq!(lines.len(), 12);
        for (stall, line) in &lines {
            assert!(line.len() >= 9, "{city} {stall}: {}", line.len());
            for (k, place) in line.iter().enumerate() {
                let behind = line[..k].iter().map(|other| other.distance(*place));
                let nearest = behind.fold(f64::INFINITY, f64::min);
                assert!(
                    nearest >= stand_table::APART_M - 1e-9,
                    "{city} {stall} {k}: {nearest}"
                );
                assert!(cart_road::leaves_room(&nav, *place), "{city} {stall} {k}");
                // The children at their game and the hangman at his ale have places there.
                let marks = one_shadow::STALLS.iter();
                let near = marks.map(|mark| mark.distance(*place));
                let near = near.fold(f64::INFINITY, f64::min);
                assert!(
                    near >= 0.6 && hangman::leaves_room(*place),
                    "{city} {stall} {k}: {near}"
                );
                // The board itself can lie on the street node.
                let off = off_the_street(*place);
                assert!(
                    k < 3 || off >= 0.8,
                    "{city} {stall} {k}: {off:.2} m from the street"
                );
                let others = lines.iter().filter(|(other, _)| other != stall);
                let mut others = others.flat_map(|(_, line)| line);
                assert!(
                    others.all(|other| other.distance(*place) > 1.0),
                    "{city} {stall} {k}"
                );
            }
        }
        // Control: the pot at the Bellstand is in the middle of the street.
        let pot = round
            .stalls
            .iter()
            .find(|stall| stall.name == "The Bell and Ladle pot");
        assert!(off_the_street(pot.unwrap().pitch) < 0.1, "{city}");
    }
}

/// Nobody else chooses to stand in the mouth of a workshop two metres deep.
#[test]
fn nobody_else_stands_at_a_bench() {
    for (city, nav) in cities_with_rooms() {
        let (world, round) = the_cast(&nav);
        let anybody = ActorId::from_raw("p002x");
        let mut near = 0;
        for place in &at_work::PLACES {
            assert!(!round.is_free(&world, &nav, &anybody, place.at), "{city}");
            for (id, person) in &round.people {
                for leg in person.legs.iter().filter(|leg| !leg.is_home) {
                    if leg.at.distance(place.at) > 40.0 {
                        continue;
                    }
                    // It is no hour yet, so nobody is sent to a bench.
                    assert!(world.current_time.is_none());
                    let Some(own) = round.own_place(&world, &nav, id, leg.at) else {
                        continue;
                    };
                    near += 1;
                    let off = own.distance(place.at);
                    assert!(off >= 1.5, "{city} {id} is {off:.2} m from {}", place.who);
                }
            }
        }
        assert!(near > 100, "{city}: {near}");
    }
}

/// Some of the houses are nearer to a market than their street is, and some are farther off. The
/// bread is baked for those who came by before, so they look for it from the street.
#[test]
fn the_open_houses_bring_the_stalls_no_other_buyers() {
    for (city, nav) in cities_with_rooms() {
        let (_, round) = the_cast(&nav);
        let seen = |from: Vec3| -> Vec<usize> {
            let stalls = round.stalls.iter().enumerate();
            let near = stalls.filter(|(_, s)| s.pitch.distance(from) <= STALL_SEEK_RADIUS_M);
            near.map(|(stall, _)| stall).collect()
        };
        let mut differ = 0;
        for place in &at_work::PLACES {
            let id = ActorId::from_raw(place.who);
            let post = street_before(&nav, place);
            assert_eq!(round.looks_from(&id, place.at), post, "{city} {id}");
            differ += usize::from(seen(place.at) != seen(post));
            // Elsewhere they look from where they are.
            let far = place.at + Vec3::new(300.0, 0.0, 0.0);
            assert_eq!(round.looks_from(&id, far), far, "{city} {id}");
        }
        // Control: from their places they would see others.
        assert!(differ >= 5, "{city}: {differ}");
    }
}

/// The bell that sends Ewart Skell from the ell to his customers ends a talk, though his post
/// stays the same. A talk that began after it goes on, for then he owed the walk already.
#[test]
fn a_bell_that_changes_the_place_and_not_the_post_ends_a_talk() {
    let clock = clock_on(Office::Dayspring, 1);
    // An hour of the game takes 150 s.
    let noon = 750.0;
    let mut places = at_work::PLACES.iter();
    let ell = places.find(|place| place.who == "e1skl").unwrap();
    let id = ActorId::from_raw(ell.who);
    let hold = warm(&id);
    for (city, nav) in cities_with_rooms() {
        let post = street_before(&nav, ell);
        assert!(post.distance(ell.at) > ROUND_ARRIVE_RADIUS_M);
        let talk = |round: &mut Round, world: &mut World, now: f64| {
            // Nobody goes for food or water.
            world.characters.get_mut(&id).unwrap().state.needs = Default::default();
            tick(round, world, &nav, &clock, now, &player(), &hold);
        };
        for (began, owed, leaves) in [(noon - 9.0, ell.at, true), (noon + 1.0, post, false)] {
            let mut world = base_world();
            let draper = person(ell.who, ell.at, Some("draper"), Significance::Minor);
            world.add_character(draper);
            let mut round = Round::new();
            round.seed(&mut world, &nav, began - 1.0, &clock);
            world.characters.get_mut(&id).unwrap().state.position_m = ell.at;

            talk(&mut round, &mut world, began);
            assert_eq!(round.owed_at_hold[&id].leg, Some(owed), "{city} {began}");
            // Whoever is held decides anew every few seconds.
            for step in 0..60 {
                talk(&mut round, &mut world, noon + 2.0 + f64::from(step) * 0.5);
            }
            let skell = &world.characters[&id];
            let pressed = skell.inbox().iter().any(|line| line == DUTY_PRESSURE);
            assert_eq!(pressed, leaves, "{city} {began}");
            assert_eq!(skell.is_walking(), leaves, "{city} {began}");
        }
    }
}

/// The post of the round is the same all day, and the point that is owed goes by the hour.
#[test]
fn the_point_that_the_round_asks_for_goes_by_the_hour() {
    for (city, nav) in cities_with_rooms() {
        let (_, round) = the_cast(&nav);
        let due = |who: &str, at: Vec3, office| {
            let time = at_office(office, Weekday::Second);
            round.due_point(&ActorId::from_raw(who), at, time)
        };
        for who in ["e1skl", "e2rhs"] {
            let mut places = at_work::PLACES.iter();
            let morning = places.find(|place| place.who == who).unwrap();
            let post = street_before(&nav, morning);
            let [early, late, noon] = [Office::Kindling, Office::Dayspring, Office::HighWick]
                .map(|office| due(who, post, office));
            assert_eq!([early, late], [morning.at; 2], "{city} {who}");
            assert_ne!(noon, morning.at, "{city} {who}");
            // Home is home at every bell.
            let home = round.people[who].home.unwrap();
            let homes = [Office::HighWick, Office::Lamplight].map(|office| due(who, home, office));
            assert_eq!(homes, [home; 2], "{city} {who}");
        }
        // From noon Skell is at the post itself.
        let post = nav.node_point(nav.place("The Draper's Reach").unwrap().node);
        assert_eq!(due("e1skl", post, Office::HighWick), post, "{city}");
    }
}

/// A shop is a roof. Whoever works under one stays there in the rain, and goes on if they are
/// not there yet. The gravedigger has none and leaves, for a roof that is near enough to the
/// street and not to the grave.
#[test]
fn the_rain_drives_nobody_out_of_an_open_house() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        world.current_weather = Some(test_weather(WeatherKind::Downpour, 0.88));
        for place in &at_work::PLACES {
            let id = ActorId::from_raw(place.who);
            let post = street_before(&nav, place);
            let time = at_office(place.hours()[0], Weekday::Second);
            let mut sees = |at: Vec3| {
                let state = &mut world.characters.get_mut(&id).unwrap().state;
                (state.position_m, state.needs) = (at, Default::default());
                decide(&round, &world, &nav, &id, 0, time).0
            };
            let [there, on_the_way] = [place.at, post].map(&mut sees);
            // They are told so too, or they would say that they are out in it.
            assert_eq!(world.is_sheltered(place.at), place.is_dry(), "{city} {id}");
            if place.is_dry() {
                assert!(matches!(there, Decision::Stay), "{city} {id}: {there:?}");
                let goes = matches!(on_the_way, Decision::Travel(at) if at == post);
                assert!(goes, "{city} {id}: {on_the_way:?}");
            } else if place.who == "a8ewf" {
                let leaves = matches!(there, Decision::SeekShelter(_));
                assert!(leaves, "{city} {id}: {there:?}");
            }
        }
    }
}

/// The census counts them at their posts, though some are eighty metres from the street node.
#[test]
fn whoever_works_in_an_open_house_is_counted_at_their_post() {
    let clock = clock_on(Office::Dayspring, 1);
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        let morning = || {
            let places = at_work::PLACES.iter();
            places.filter(|place| place.hours().contains(&Office::Dayspring))
        };
        let mut expected: BTreeMap<&str, usize> = BTreeMap::new();
        let mut far = 0;
        // Everybody else is out of the way.
        for actor in world.characters.values_mut() {
            actor.state.position_m = Vec3::new(-360.0, WALK_Y, -470.0);
        }
        for place in morning() {
            let who = world.characters.get_mut(place.who).unwrap();
            who.state.position_m = place.at;
            *expected.entry(place.post()).or_default() += 1;
            let off = street_before(&nav, place).distance(place.at);
            far += usize::from(off > CENSUS_POST_RADIUS_M);
        }
        let census = round.census(&world, &clock, 0.0);
        for (post, heads) in expected {
            assert_eq!(census.by_place.get(post), Some(&heads), "{city} {post}");
        }
        // Without their places most of them would be loose in the street.
        assert!(far > 10, "{city}: {far}");
    }
}

/// They look at the fire or the table, and at the player who talks with them.
#[test]
fn whoever_works_in_an_open_house_looks_at_their_work() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        world.current_time = Some(at_office(Office::Dayspring, Weekday::Second));
        for place in &at_work::PLACES {
            if place.hours().contains(&Office::Dayspring) {
                let who = world.characters.get_mut(place.who).unwrap();
                who.state.position_m = place.at;
            }
        }
        let vell = ActorId::from_raw("p004j");
        let mut turned = |talk: Option<Vec3>| -> BTreeMap<ActorId, f64> {
            let mut moved = BTreeSet::new();
            for _ in 0..40 {
                let talk = talk.map(|at| (vell.clone(), at));
                round.face_work(&mut world, talk, 0.05, &mut moved);
            }
            let there = round.at_work(&world).into_iter();
            there
                .map(|(id, place)| {
                    let yaw = world.characters[&id].facing_yaw();
                    let off = (yaw - place.yaw()).cos().clamp(-1.0, 1.0).acos();
                    (id, off)
                })
                .collect()
        };
        let work = turned(None);
        assert!(work.len() > 20, "{city}: {}", work.len());
        assert!(work.values().all(|off| *off < 0.01), "{city}: {work:?}");

        // The player is in the street behind Ansel Vell, who had his back to it.
        let street = Vec3::new(-88.0, WALK_Y, 157.0);
        let mut talk = turned(Some(street));
        assert!(talk.remove(&vell).unwrap() > 2.5, "{city}");
        assert!(talk.values().all(|off| *off < 0.01), "{city}: {talk:?}");
    }
}

/// What each of them does lies where the hands of the one who has it can be.
#[test]
fn the_work_lies_within_reach_of_whoever_has_it() {
    use at_work::Craft::*;
    for place in &at_work::PLACES {
        let who = place.who;
        // His father lets no apprentice near a fire, and she has a weak left arm.
        assert!(who != "c5tbo" || place.craft == Glass);
        assert!(who != "p002l" || place.craft == Linen);
        let (far, high) = match place.craft {
            Idle | Paint => {
                assert!(place.bench.is_none(), "{who}");
                continue;
            }
            // The iron is a metre long, and the hammer has a handle.
            Fire | Anvil => (0.95, 0.75..0.90),
            Glass | Shears | Cloth | Linen => (0.60, 0.80..1.20),
            // The blade is on the ground.
            Dig | Lean => (0.90, -0.01..0.01),
        };
        let bench = place.bench.unwrap();
        assert!((0.3..=far).contains(&bench.ahead), "{who}: {bench:?}");
        assert!(high.contains(&bench.high), "{who}: {bench:?}");
        assert!(
            place.craft == Lean || bench.edge < bench.ahead,
            "{who}: {bench:?}"
        );
    }
}

/// Nobody works with their back to it, as whoever talks with the player has, or out in the rain.
/// Those who wait or read are never busy.
#[test]
fn whoever_turns_from_the_work_lets_it_be() {
    let places = at_work::PLACES.iter();
    let morning = places.filter(|place| place.hours().contains(&Office::Dayspring));
    let morning: Vec<&at_work::Place> = morning.collect();
    let names = |kind: fn(&at_work::Place) -> bool| -> BTreeSet<&str> {
        let these = morning.iter().filter(|place| kind(place));
        these.map(|place| place.who).collect()
    };
    let all = names(|place| place.craft != at_work::Craft::Idle);
    let dry = names(|place| place.craft != at_work::Craft::Idle && place.is_dry());
    assert!(dry.len() > 15 && all.len() > dry.len() && morning.len() > all.len());
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        world.current_time = Some(at_office(Office::Dayspring, Weekday::Second));
        for place in &morning {
            let state = &mut world.characters.get_mut(place.who).unwrap().state;
            (state.position_m, state.facing_yaw) = (place.at, place.yaw());
        }
        let busy = |world: &World| -> BTreeSet<&str> {
            let these = round.busy(world, None).into_iter();
            these.map(|(_, place)| place.who).collect()
        };
        assert_eq!(busy(&world), all, "{city}");
        // The player may stand on the other side of the table.
        let vell = ActorId::from_raw("p004j");
        let talks = round.busy(&world, Some(&vell));
        assert!(talks.len() == all.len() - 1 && talks.iter().all(|(id, _)| *id != vell));

        let turn = |world: &mut World, by: f64| {
            let vell = world.characters.get_mut("p004j").unwrap();
            vell.state.facing_yaw += by;
        };
        turn(&mut world, 2.0);
        let mut others = all.clone();
        assert!(others.remove("p004j"));
        assert_eq!(busy(&world), others, "{city}");
        turn(&mut world, -2.0);

        world.current_weather = Some(test_weather(WeatherKind::Downpour, 0.88));
        assert_eq!(busy(&world), dry, "{city}");
    }
}

/// A garment worker fetches water for the hall, and carries it to the table there and not to the
/// street before it.
#[test]
fn water_for_a_cloth_hall_is_carried_into_it() {
    let nav = NavData::level();
    let clock = clock_on(Office::Dayspring, 1);
    let place = at_work::PLACES.iter().find(|place| place.who == "p0069");
    let place = place.unwrap();
    let ford = nav.place("Ford Well").unwrap().node;
    let curb = nav.node_point(ford);
    let mut world = base_world();
    world.add_character(person("keeper", curb, Some("mason"), Significance::Ambient));
    let mere = ActorId::from_raw(place.who);
    let near = nav.node_point(nav.adjacency()[ford][0].to);
    let trade = Some("garment_worker");
    world.add_character(person(place.who, near, trade, Significance::Ambient));
    let mut round = Round::new();
    round.seed(&mut world, &nav, 0.0, &clock);
    assert!(round.people[&mere].source.is_some() && !round.people[&mere].is_household);

    let mut end = None;
    world.characters.get_mut(&mere).unwrap().state.needs.thirst = 0.0;
    for step in 1..=3000 {
        beat(
            &mut round,
            &mut world,
            &nav,
            &clock,
            f64::from(step) * 0.2,
            0.2,
        );
        if round.people[&mere].phase == Phase::Returning {
            let walk = world.characters[&mere].state.movement.as_ref();
            end = walk.and_then(|walk| walk.path.last().copied());
            break;
        }
    }
    let end = end.expect("she drew water and set off with it");
    let off = end.distance(place.at);
    assert!(off < 0.1, "the water goes to {end:?}, {off:.1} m off");
    // Control: the street node is another place.
    assert!(end.distance(street_before(&nav, place)) > ROUND_ARRIVE_RADIUS_M);
}

/// So many hours into a day, as the clock of the city has them.
fn at_hour(hour: f64, weekday: Weekday) -> WorldTime {
    let begun = |office: &&Office| office.start_fraction() * 24.0 <= hour;
    let offices = [
        Office::Kindling,
        Office::Dayspring,
        Office::HighWick,
        Office::Waning,
    ];
    let office = *offices.iter().rev().find(begun).unwrap();
    WorldTime {
        fraction: hour / 24.0,
        ..at_office(office, weekday)
    }
}

/// Between the bells some are out, from one stop to the next. All of these are open ground, and
/// there is time to walk to each.
#[test]
fn there_is_time_to_walk_from_one_stop_to_the_next() {
    for (city, nav) in cities_with_rooms() {
        let mut closest = f64::INFINITY;
        for (_, stops) in outings::ways(nav.is_terraced()) {
            let before = stops.last().into_iter().chain(stops);
            for ((from, _), (to, minutes)) in before.zip(stops) {
                assert!(nav.segment_walkable_exact(to.at, to.at), "{city} {to:?}");
                let way = nav.connected_route(from.at, to.at, 0.0);
                let way = way.unwrap_or_else(|| panic!("{city}: no way {from:?} {to:?}"));
                // An hour of the clock takes 150 s.
                let walk = way.length_m / WALK_SPEED_MPS / 150.0 * 60.0;
                closest = closest.min(minutes - walk);
                assert!(
                    walk + 1.0 < *minutes,
                    "{city}: {walk:.0} of {minutes} minutes from {from:?} to {to:?}"
                );
            }
        }
        println!("CITY_OUTINGS {city} closest={closest:.1}");
    }
}

/// Those who meet at a stop do not stand in each other, nor in the way of the wagons.
#[test]
fn everybody_who_goes_out_has_a_place_at_every_stop() {
    for (city, nav) in cities_with_rooms() {
        let (world, round) = the_cast(&nav);
        for (who, stops) in outings::ways(nav.is_terraced()) {
            for (stop, _) in stops {
                let place = |who: &&str| {
                    let id = ActorId::from_raw(*who);
                    let mut legs = round.people[&id].legs.iter();
                    assert!(legs.all(|leg| leg.at != stop.at), "{id} is at home there");
                    let place = round.own_place(&world, &nav, &id, stop.at);
                    place.unwrap_or_else(|| panic!("{city}: {id} has no place at {stop:?}"))
                };
                let places: Vec<Vec3> = who.iter().map(place).collect();
                let near = places.iter().enumerate().flat_map(|(k, a)| {
                    let others = places[..k].iter();
                    others.filter(move |b| a.distance(**b) < 0.4)
                });
                assert!(near.count() <= 1, "{city} {stop:?} {places:?}");
            }
        }
    }
}

/// Nobody who goes out sells, keeps a well or has a place at a bench, and all of them are where
/// the table says on every day but Bellday.
#[test]
fn whoever_goes_out_has_nothing_else_to_see_to() {
    let (_, round) = the_cast(&NavData::level());
    let out: Vec<_> = outings::everybody().collect();
    let who: BTreeSet<&str> = out.iter().map(|(who, _)| *who).collect();
    assert_eq!((out.len(), who.len()), (30, 30));
    for (who, post) in out {
        let is = |id: &ActorId| id.as_str() == who;
        assert!(
            !round
                .stalls
                .iter()
                .any(|s| s.vendor.as_ref().is_some_and(is))
        );
        assert!(
            !round
                .sources
                .iter()
                .any(|s| s.keeper.as_ref().is_some_and(is))
        );
        assert!(!round.counters.values().any(|counter| is(&counter.seller)));
        assert!(at_work::PLACES.iter().all(|place| place.who != who));
        // Whoever draws water would turn back for it every hour.
        assert!(round.people[who].source.is_none(), "{who}");
        for weekday in Weekday::ALL {
            let leg = round_leg(&round.people[who], at_office(Office::Dayspring, weekday));
            let there = leg.is_some_and(|leg| leg.label == post);
            assert!(there || weekday == Weekday::Bellday, "{who} {weekday:?}");
        }
    }
}

/// They are out from half past eight until noon and from one until three, and not on a Bellday.
/// Meanwhile they look for food where they did from their post.
#[test]
fn some_are_out_between_the_bells_and_nobody_at_noon() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        let who: Vec<&str> = outings::everybody().map(|(who, _)| who).collect();
        for actor in world.characters.values_mut() {
            actor.state.needs = Default::default();
        }
        let out = |world: &World, hour, weekday| {
            let time = at_hour(hour, weekday);
            let bound = who.iter().filter(|who| {
                let id = ActorId::from_raw(**who);
                let decision = decide(&round, world, &nav, &id, 0, time).0;
                matches!(decision, Decision::Travel(at) if outings::is_stop(&id, at))
            });
            bound.count()
        };
        // On level ground it is too far for two of them, and three with a home keep their post at
        // noon.
        let all = if nav.is_terraced() { 30 } else { 28 };
        for (hour, many) in [(8.4, 0), (11.0, all), (12.5, 0), (14.0, all - 3), (15.5, 0)] {
            assert_eq!(out(&world, hour, Weekday::Second), many, "{city} {hour}");
        }
        assert_eq!(out(&world, 11.0, Weekday::Bellday), 0, "{city}");

        // One of them has come to the works, and stays there for a while.
        let id = ActorId::from_raw("p0002");
        let day = Weekday::Second;
        let time = at_hour(9.0, day);
        let stop = round.outing(&world, &nav, &id, time).unwrap();
        let place = round.own_place(&world, &nav, &id, stop).unwrap();
        assert!(place.distance(stop) <= 5.0, "{city}");
        world.characters.get_mut(&id).unwrap().state.position_m = place;
        let decision = decide(&round, &world, &nav, &id, 0, time).0;
        assert!(matches!(decision, Decision::Stay), "{city} {decision:?}");
        let yard = nav.node_point(nav.place("Coswald's Yard").unwrap().node);
        assert_eq!(round.food_from(&nav, &id, place, time), yard, "{city}");
        // There is nothing at home for this one, who is at the post at noon as well.
        assert_eq!(round.food_from(&nav, &id, place, at_hour(12.6, day)), yard);
        assert_eq!(round.food_from(&nav, &id, place, at_hour(14.0, day)), yard);
        // Whoever has not come yet does not walk through the whole city for a loaf.
        let far = Vec3::new(-300.0, WALK_Y, -150.0);
        assert_eq!(round.food_from(&nav, &id, far, time), far, "{city}");
    }
}

/// Whoever goes home at noon eats before they go out again, and is no new buyer at any stall.
#[test]
fn nobody_goes_out_again_without_their_dinner() {
    let id = ActorId::from_raw("p000d");
    for (city, nav) in cities_with_rooms() {
        let (mut world, mut round) = the_cast(&nav);
        let home = round.people[&id].home.unwrap();
        let street = Vec3::new(120.0, WALK_Y, 70.0);
        let again = at_hour(14.0, Weekday::Second);
        let mut goes = |at: Vec3, hunger: f64| {
            let state = &mut world.characters.get_mut(&id).unwrap().state;
            state.position_m = at;
            state.needs.hunger = hunger;
            round.outing(&world, &nav, &id, again).is_some()
        };
        assert!(!goes(street, 60.0), "{city}: hungry in the street");
        assert!(!goes(home, 200.0), "{city}: still at dinner");
        assert!(goes(home, HUNGER_MAX), "{city}: full");
        assert!(goes(street, 200.0), "{city}: out again");
        assert_eq!(round.food_from(&nav, &id, street, again), home, "{city}");
        let noon = at_hour(12.6, Weekday::Second);
        assert_eq!(round.food_from(&nav, &id, street, noon), street, "{city}");

        // Nobody turns round on the way to their dinner, nor leaves a dry house for the rain.
        let mut waits = |at: Vec3, hunger: f64, rain: f64| {
            let state = &mut world.characters.get_mut(&id).unwrap().state;
            state.position_m = at;
            state.needs.hunger = hunger;
            world.current_weather = Some(test_weather(WeatherKind::Rain, rain));
            round.outing(&world, &nav, &id, again).is_none()
        };
        assert!(!waits(home, HUNGER_MAX, 0.0), "{city}: a dry day");
        assert!(waits(home, HUNGER_MAX, 0.8), "{city}: rain");
        assert!(!waits(street, 200.0, 0.8), "{city}: already out");
        let person = round.people.get_mut(&id).unwrap();
        person.motion_cause = motion::MotionCause::Domestic;
        person.travel_target = Some(home);
        assert!(round.outing(&world, &nav, &id, again).is_none(), "{city}");
        assert_eq!(round.food_from(&nav, &id, street, again), street);
    }
}

/// Whoever brings something to the works takes it up when they walk off from the yard, keeps it
/// when they stop on the way, and has put it down when they are there.
#[test]
fn a_load_goes_from_the_yard_to_the_works() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, mut round) = the_cast(&nav);
        let yard = nav.node_point(nav.place("Coswald's Yard").unwrap().node);
        let works = Vec3::new(76.125, WALK_Y, 55.125);
        let street = Vec3::new(120.0, WALK_Y, 70.0);
        world.nav = Some(std::sync::Arc::new(nav));
        let id = ActorId::from_raw("p0002");
        let mut bears = |hour, place: Vec3, bound: Option<Vec3>| {
            world.current_time = Some(at_hour(hour, Weekday::Second));
            world.characters.get_mut(&id).unwrap().state.position_m = place;
            let person = round.people.get_mut(&id).unwrap();
            person.phase = bound.map_or(Phase::Idle, |_| Phase::Travelling);
            person.travel_target = bound;
            round.bear_loads(&world);
            round.loads().get(&id).copied()
        };
        let there = Some(works);
        let yoke = Some(outings::Load::Yoke);
        assert_eq!(bears(8.6, street, there), None, "{city}: from elsewhere");
        assert_eq!(bears(8.6, yard, None), None, "{city}: before they go");
        assert_eq!(bears(8.6, yard, Some(street)), None, "{city}: another walk");
        assert_eq!(bears(8.6, yard, there), yoke, "{city}: they go");
        assert_eq!(bears(8.8, street, None), yoke, "{city}: a talk");
        assert_eq!(bears(9.5, street, there), yoke, "{city}: they are late");
        assert_eq!(bears(9.6, works, there), None, "{city}: they are there");
        assert_eq!(bears(9.7, street, there), None, "{city}: back from a meal");
        assert_eq!(bears(12.1, yard, there), None, "{city}: noon");

        // A save has the walk and not the load: whoever is late goes on after it too.
        let nav = world.nav.clone().unwrap();
        world.characters.get_mut(&id).unwrap().state.position_m = street;
        round.people.get_mut(&id).unwrap().travel_target = there;
        round.loads.clear();
        let late = round.outing(&world, &nav, &id, at_hour(9.5, Weekday::Second));
        assert_eq!(late, there, "{city}: after a save");
        round.people.get_mut(&id).unwrap().travel_target = None;

        // No bell finds anybody on the way with a load.
        for (who, _) in outings::everybody() {
            let id = ActorId::from_raw(who);
            world.characters.get_mut(&id).unwrap().state.needs = Default::default();
            let stop = |minute: i32| {
                let time = at_hour(f64::from(minute) / 60.0, Weekday::Second);
                round.outing(&world, &nav, &id, time)
            };
            for minute in 8 * 60..15 * 60 {
                let rings = stop(minute) == Some(works) && stop(minute + 1).is_none();
                assert!(!rings, "{city}: {who} after minute {minute}");
            }
        }
    }
}

/// The next stop can wait until whoever talks with them has done.
#[test]
fn a_talk_keeps_whoever_is_out() {
    let clock = clock_on(Office::Dayspring, 1);
    let second = |hour: f64| (hour - 7.0) * 150.0;
    let id = ActorId::from_raw("p0002");
    let hold = warm(&id);
    for (city, nav) in cities_with_rooms() {
        let mut world = base_world();
        let start = Vec3::new(197.125, WALK_Y, 75.125);
        let trade = Some("general_labourer");
        world.add_character(person("p0002", start, trade, Significance::Minor));
        let mut round = Round::new();
        round.seed(&mut world, &nav, second(9.5), &clock);
        let stop = |hour| round.outing(&world, &nav, &id, clock.at(second(hour)));
        let (first, next) = (stop(9.6).unwrap(), stop(10.1).unwrap());
        assert_ne!(first, next, "{city}: the talk goes on past the next stop");
        let place = round.own_place(&world, &nav, &id, first).unwrap();
        world.characters.get_mut(&id).unwrap().state.position_m = place;
        for step in 0..170 {
            // Nobody goes for food or water.
            world.characters.get_mut(&id).unwrap().state.needs = Default::default();
            let now = second(9.6) + f64::from(step) * 0.5;
            tick(&mut round, &mut world, &nav, &clock, now, &player(), &hold);
        }
        let one = &world.characters[&id];
        assert!(!one.is_walking(), "{city}");
        assert!(!one.inbox().iter().any(|line| line == DUTY_PRESSURE));
    }
}

/// The law takes whoever it seizes to the station nearest as the crow flies, and people draw from
/// the well nearest to them in the same way. In the city that climbs that is the nearest to walk to
/// as well, or as good as: a wall seldom lies between. In the level city the way is thirty metres
/// longer than it need be, for there some streets end short of one another.
#[test]
fn the_nearest_station_and_well_are_not_behind_a_wall() {
    let nav = NavData::terraced().unwrap();
    let (world, round) = the_cast(&nav);
    let ways = |to: Vec3| nav.distances_from(nav.nearest_node(to.x, to.z).unwrap());
    // The mean of the ways to those chosen and to the nearest, the longest, and how many
    // are more than sixty metres longer than they need be.
    let sum_up = |name: &str, walks: Vec<[f64; 2]>| {
        let mean = |k: usize| walks.iter().map(|walk| walk[k]).sum::<f64>() / walks.len() as f64;
        let longest = walks.iter().map(|walk| walk[0]).fold(0.0, f64::max);
        let round_about = walks.iter().filter(|[own, best]| own - best > 60.0).count();
        let found = (
            mean(0) - mean(1),
            longest,
            round_about as f64 / walks.len() as f64,
        );
        println!("CITY_NEAREST {name} n={} {found:.3?}", walks.len());
        found
    };

    let stations = crate::custody::STATION_PLACE_NAMES.iter();
    let stations = stations.filter(|name| **name != crate::custody::STONE_HOUSE_PLACE_NAME);
    let stations: Vec<_> = stations
        .map(|name| {
            let station = crate::custody::station_named(&world.places, name).unwrap();
            (ways(station.point), station.point)
        })
        .collect();
    let walks = (0..nav.baked_node_count()).step_by(7).map(|node| {
        let chosen = crate::custody::nearest_station(&world.places, nav.node_point(node)).unwrap();
        let own = stations.iter().find(|(_, at)| *at == chosen.point).unwrap();
        let all = stations.iter().map(|(ways, _)| ways[node].unwrap());
        [own.0[node].unwrap(), all.fold(f64::INFINITY, f64::min)]
    });
    let (more, longest, round_about) = sum_up("station", walks.collect());
    assert!(more < 6.0 && longest < 550.0 && round_about < 0.02);

    let wells: Vec<_> = round
        .sources
        .iter()
        .map(|well| ways(well.draw_point))
        .collect();
    assert!(round.sources.iter().all(|well| well.keeper.is_some()));
    let walks = round.people.iter().filter_map(|(id, person)| {
        let from = person.home.unwrap_or(world.characters[id].position_m());
        let node = nav.nearest_node(from.x, from.z)?;
        let all = wells.iter().map(|ways| ways[node].unwrap());
        Some([
            wells[person.source?][node]?,
            all.fold(f64::INFINITY, f64::min),
        ])
    });
    let (more, longest, round_about) = sum_up("well", walks.collect());
    assert!(more < 15.0 && longest < 550.0 && round_about == 0.0);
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
