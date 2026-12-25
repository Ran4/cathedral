//! The evening in the guest room of the Hungry Ox.
//!
//! The streets do not lead in until they are baked anew. Here the floor of the room is laid open
//! by hand, without the tables, which the bake keeps clear of the places in `ox_room`.
use super::*;
use cathedral_sim::{
    WALK_Y,
    round::ox_room::{LANE, SEATS, STANDING, Seat, Spot},
};

/// The first corner of the house, the way along its front, and the way in.
const HOUSE: [[f64; 2]; 3] = [
    [-248.68213, -351.67517],
    [0.9961947, -0.08715574],
    [0.08715574, 0.9961947],
];

fn opened() -> Arc<NavData> {
    let world = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/world");
    let json = std::fs::read_to_string(world.join("navigation.json")).unwrap();
    let mut bits = std::fs::read(world.join("navigation.bin")).unwrap();
    let grid = assets().nav.grid();
    let [corner, along, into] = HOUSE;
    for row in 0..grid.h {
        for col in 0..grid.w {
            let (x, z) = grid.centre(row, col);
            let from = [x - corner[0], z - corner[1]];
            let own = [along, into].map(|way| from[0] * way[0] + from[1] * way[1]);
            // From behind the passage out through the bays to the lane.
            if (9.0..19.4).contains(&own[0]) && (18.5..28.6).contains(&own[1]) {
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

#[test]
fn the_people_of_the_ox_go_in_and_sit_down_once_the_streets_lead_there() {
    // As the streets are, nobody has a place there.
    let mut shut = City::new(Office::Lamplight, FAR_CORNER);
    shut.step_seconds = WALK_STEP;
    for _ in 0..40 {
        shut.step(Vec::new());
    }
    if !assets().nav.is_walkable(SEATS[0].at.x, SEATS[0].at.z) {
        assert!(sitters(&shut).is_empty());
    }

    let nav = opened();
    let setup = || EngineConfig {
        nav: Some(Arc::clone(&nav)),
        ..config(Office::Lamplight)
    };
    let mut a = City::build(setup(), &assets().seed, FAR_CORNER);
    a.step_seconds = WALK_STEP;
    let at_work = |city: &City| {
        let there = |(who, spot): &&(&str, Spot)| city.position_of(who).distance(spot.at) < 0.12;
        STANDING.iter().filter(there).count()
    };
    let mut most = (0, 0);
    a.step_until(2200, "a full room at the Ox", none, |city, _| {
        most = most.max((sitters(city).len(), at_work(city)));
        sitters(city).len() >= 14 && at_work(city) >= 8
    });
    let seated = sitters(&a);
    println!(
        "{} sit and {} stand by {:.0} s",
        seated.len(),
        at_work(&a),
        a.now
    );
    let mut seats: Vec<[f64; 2]> = Vec::new();
    for (id, spot) in &seated {
        let who = &a.engine.world().characters[id];
        assert!(who.position_m().distance(spot.at) < 0.12, "{id}");
        assert!((who.facing_yaw() - spot.yaw()).cos() > 0.999, "{id}");
        let seat = spot.seat.unwrap().at;
        assert!(!seats.contains(&[seat.x, seat.z]), "two on one seat");
        seats.push([seat.x, seat.z]);
    }
    // Somebody came for the evening, and is not of the house.
    let of_the_house = |id: &ActorId| {
        let work = a.engine.world().characters[id].lore();
        let work = work.and_then(|lore| lore.occupation_id.as_deref());
        matches!(work, Some("entertainer" | "sex_worker"))
    };
    let guests = seated.iter().filter(|(id, _)| !of_the_house(id)).count();
    assert!(guests > 0, "{seated:?}");

    // They sit there after a load too, and go home when the watch comes.
    let saved = serde_json::from_slice(&a.capture()).unwrap();
    let c = City::restore_under(saved, a.spatial_seq, setup()).expect("restores");
    assert_eq!(sitters(&c), seated);
    a.step_until(2200, "an empty room", none, |city, _| {
        sitters(city).is_empty()
    });
}
