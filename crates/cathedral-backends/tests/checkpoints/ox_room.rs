//! The evening in the guest room of the Hungry Ox.
//!
//! The streets do not lead in until they are baked anew. Here the floor of the room is laid open
//! by hand, without the tables, which the bake keeps clear of the places in `ox_room`.
use super::*;
use cathedral_sim::{
    HUNGER_MAX, WALK_Y,
    round::ox_room::{FREE, HOUSE, LANE, SEATS, SITTING, STANDING, Seat, Spot},
};

/// More than there are seats for.
const GUESTS: usize = 10;
/// Those of the house who sit there and have no bed anywhere.
const BEDLESS: [&str; 5] = ["p00ak", "p00al", "p00am", "p00an", "p00ao"];

/// How far a place is along the front of the house, and into it.
fn own(x: f64, z: f64) -> [f64; 2] {
    let [corner, along, into] = HOUSE;
    let from = [x - corner[0], z - corner[1]];
    [along, into].map(|way| from[0] * way[0] + from[1] * way[1])
}

fn opened() -> Arc<NavData> {
    let world = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/world");
    let json = std::fs::read_to_string(world.join("navigation.json")).unwrap();
    let mut bits = std::fs::read(world.join("navigation.bin")).unwrap();
    let grid = assets().nav.grid();
    for row in 0..grid.h {
        for col in 0..grid.w {
            let (x, z) = grid.centre(row, col);
            let [along, into] = own(x, z);
            // From behind the passage out through the bays to the lane.
            if (9.0..19.4).contains(&along) && (18.5..28.6).contains(&into) {
                let bit = row * grid.w + col;
                bits[bit / 8] |= 0x80 >> (bit % 8);
            }
        }
    }
    let nav = NavData::from_parts(&json, &bits).unwrap();
    Arc::new(nav.with_rooms(ROOMS_JSON).unwrap())
}

fn sitters(city: &City) -> Vec<(ActorId, Spot)> {
    city.engine.round().ox_sitters(city.engine.world())
}

#[test]
fn the_places_in_the_ox_are_apart_and_before_their_seats() {
    for nav in [&assets().nav, &NavData::terraced().unwrap().into()] {
        let ox = nav.place("The Hungry Ox").unwrap();
        assert_eq!(nav.node_point(ox.node), LANE);
    }
    let spots = SEATS.iter().chain(STANDING.iter().map(|(_, spot)| spot));
    let spots: Vec<&Spot> = spots.collect();
    for (k, spot) in spots.iter().enumerate() {
        for other in &spots[..k] {
            assert!(
                spot.at.distance(other.at) > 0.7,
                "{:?} {:?}",
                spot.at,
                other.at
            );
        }
        assert_eq!(spot.at.y, WALK_Y);
        // The hearth of the house feeds those who work here within nine metres.
        assert!(spot.at.distance(LANE) < 9.0, "{:?}", spot.at);
        if let Some(Seat { at, high, .. }) = spot.seat {
            assert!(at.distance(spot.at) < 1.1 && (0.4..0.5).contains(&high));
        }
    }
}

/// Lamplight, dry, with those of the house and some guests in the lane outside, who have eaten.
/// The guest who is first by the ids has a good way to go yet, and comes last. With the city are
/// all of these people, that guest at the end.
fn gathered(nav: &Arc<NavData>) -> (City, Vec<ActorId>) {
    let setup = || EngineConfig {
        nav: Some(Arc::clone(nav)),
        ..config(Office::Lamplight)
    };
    let mut a = City::build(setup(), &assets().seed, FAR_CORNER);
    a.step(Vec::new());
    let people = round_entry(&a, "/people").unwrap();
    let world = a.engine.world_mut();
    // Whoever the lot of the evening could send here, and has no other errand.
    let guests = world.characters.iter().filter(|(id, who)| {
        let person = &people[id.as_str()];
        let trades = |leg: &Value| leg["doing"] == "trade";
        who.lore()
            .is_some_and(|lore| lore.significance == Significance::Ambient)
            && person["curfew_exempt"] == false
            && !person["home"].is_null()
            && person["source"].is_null()
            && person["food"].is_null()
            && !person["legs"].as_array().unwrap().iter().any(trades)
            && world.is_present(id)
            && !world.custody.holds(id)
    });
    let mut guests: Vec<ActorId> = guests.map(|(id, _)| id.clone()).take(GUESTS).collect();
    assert_eq!(guests.len(), GUESTS);
    guests.rotate_left(1);
    let sitting = SITTING.iter().map(|(who, _)| *who);
    let house = sitting.chain(STANDING.iter().map(|(who, _)| *who));
    let all: Vec<ActorId> = house
        .map(ActorId::from_raw)
        .chain(guests.iter().cloned())
        .collect();

    let step = |k: i32| f64::from(k) * 0.5;
    let around = (-12..=12).flat_map(|i| (-12..=12).map(move |k| [step(i), step(k)]));
    let around = around.map(|[x, z]| LANE + Vec3::new(x, 0.0, z));
    let mut lane: Vec<Vec3> = around
        .filter(|at| assets().nav.segment_walkable_exact(LANE, *at))
        .collect();
    lane.sort_by(|a, b| a.distance(LANE).total_cmp(&b.distance(LANE)));
    assert!(lane.len() >= all.len(), "{}", lane.len());
    for (id, at) in all.iter().zip(lane) {
        let state = &mut world.characters.get_mut(id).unwrap().state;
        (state.position_m, state.movement) = (at, None);
        state.needs.hunger = HUNGER_MAX;
    }
    let streets = &assets().nav;
    let corners = (0..streets.baked_node_count()).map(|node| streets.node_point(node));
    let far = |at: &Vec3| {
        let way = streets.connected_route(*at, LANE, 0.0);
        way.is_some_and(|way| (80.0..100.0).contains(&way.length_m))
    };
    let mut corners = corners.filter(|at| at.distance(LANE) < 100.0);
    let last = world.characters.get_mut(&guests[GUESTS - 1]).unwrap();
    last.state.position_m = corners.find(far).unwrap();

    let mut saved: Value = serde_json::from_slice(&a.capture()).unwrap();
    let people = &mut saved["state"]["round"]["people"];
    let legs = people["p00aj"]["legs"].as_array().unwrap();
    let mut evening = legs
        .iter()
        .find(|leg| leg["from"] == "lamplight")
        .unwrap()
        .clone();
    assert_eq!(evening["at"], serde_json::to_value(LANE).unwrap());
    evening["doing"] = "idle".into();
    for id in &all {
        let person = &mut people[id.as_str()];
        person["phase"] = "Idle".into();
        person["travel_target"] = Value::Null;
        if guests.contains(id) {
            person["legs"] = vec![evening.clone()].into();
        }
    }
    let saved = serde_json::from_value(saved).unwrap();
    let mut city = City::restore_under(saved, a.spatial_seq, setup()).expect("restores");
    city.step_seconds = WALK_STEP;
    city.step(vec![weather(WeatherKind::Clear)]);
    (city, all)
}

fn weather(kind: WeatherKind) -> EngineCommand {
    EngineCommand::SetWeatherOverride {
        kind,
        intensity: Some(0.8),
    }
}

/// How many of the house sit, and how many guests.
fn count(city: &City) -> [usize; 2] {
    let seated = sitters(city);
    let of_the_house = |id: &ActorId| SITTING.iter().any(|(who, _)| *who == id.as_str());
    let house = seated.iter().filter(|(id, _)| of_the_house(id)).count();
    [house, seated.len() - house]
}

#[test]
fn nobody_goes_into_the_ox_before_the_streets_lead_there() {
    let nav = &assets().nav;
    if nav.is_walkable(SEATS[0].at.x, SEATS[0].at.z) {
        return;
    }
    let (mut city, people) = gathered(nav);
    for _ in 0..400 {
        city.step(Vec::new());
    }
    assert_eq!(count(&city), [0; 2]);
    // They are where they have always been, and not on the way to a seat behind a wall.
    for id in &people {
        let off = city.position_of(id.as_str()).distance(LANE);
        assert!(off < 8.0, "{id} is {off:.1} m off");
    }
}

#[test]
fn the_ox_fills_in_the_evening_and_empties_at_night() {
    let nav = opened();
    let (mut a, people) = gathered(&nav);
    let full = [SITTING.len(), FREE.len()];
    let mut at_work = BTreeSet::new();
    a.step_until(700, "a full room", none, |city, _| {
        let there = |(who, spot): &&(&str, Spot)| city.position_of(who).distance(spot.at) < 0.12;
        at_work.extend(STANDING.iter().filter(there).map(|(who, _)| *who));
        count(city) == full && at_work.len() == STANDING.len()
    });
    println!("full after {:.0} s", a.now);
    let seated = sitters(&a);
    let mut seats: Vec<[f64; 2]> = Vec::new();
    for (id, spot) in &seated {
        let who = &a.engine.world().characters[id];
        assert!(who.position_m().distance(spot.at) < 0.12, "{id}");
        assert!((who.facing_yaw() - spot.yaw()).cos() > 0.999, "{id}");
        let seat = spot.seat.unwrap().at;
        assert!(!seats.contains(&[seat.x, seat.z]), "two on one seat");
        seats.push([seat.x, seat.z]);
    }

    // They sit there after a load too.
    let saved = serde_json::from_slice(&a.capture()).unwrap();
    let setup = EngineConfig {
        nav: Some(Arc::clone(&nav)),
        ..config(Office::Lamplight)
    };
    let c = City::restore_under(saved, a.spatial_seq, setup).expect("restores");
    assert_eq!(sitters(&c), seated);

    // Whoever comes too late puts nobody out, and stays in the lane.
    let last = people.last().unwrap();
    assert!(seated.iter().all(|(id, _)| id != last));
    a.step_until(400, "the last guest at the Ox", none, |city, _| {
        assert_eq!(sitters(city), seated, "at {:.0} s", city.now);
        city.position_of(last.as_str()).distance(LANE) < 7.0
    });
    for _ in 0..50 {
        a.step(Vec::new());
    }
    let at = a.position_of(last.as_str());
    assert!(own(at.x, at.z)[1] > 27.55, "{at:?} is in the room");
    // The rain puts nobody out either. The house is a roof over them.
    a.step(vec![weather(WeatherKind::Rain)]);
    for _ in 0..100 {
        a.step(Vec::new());
        assert_eq!(sitters(&a), seated, "at {:.0} s", a.now);
    }

    // The guests go home at the curfew, and most of the house in the small hours.
    let house = SITTING.len();
    a.step_until(200, "the guests gone", sixty_times, |city, _| {
        count(city) == [house, 0]
    });
    a.step_until(200, "only those without a bed", none, |city, _| {
        let left = sitters(city);
        left.iter().map(|(id, _)| id.as_str()).eq(BEDLESS)
    });
}
