//! A long evening at the Hungry Ox (`features/vardshuskvallen.md`), with the shipped cast, in both
//! cities.
use super::*;
use cathedral_sim::{
    evening::{
        self, EveningAct, Key,
        rooms::{DANCE_PLATFORM, DANCE_STANDS, GAMES_STANDS},
        seats::{self, Act, COUNT, Room, number, place_of, seat},
    },
    round::ox_room::{LANE, Spot},
};

/// Those of the house whom the evening has in the new rooms.
const OF_THE_HOUSE: [&str; 3] = ["p009f", "p009m", "p009n"];

/// Those whom the evening has in the house, and has come to where they are to be.
pub(super) fn there(city: &City) -> Vec<(ActorId, Spot)> {
    let world = city.engine.world();
    let all = world.evening.places();
    all.filter(|(who, _)| evening::is_there(world, who))
        .map(|(who, spot)| (who.clone(), spot))
        .collect()
}

/// What the sim last knew of the clock.
pub(super) fn time(city: &City) -> cathedral_sim::WorldTime {
    city.engine.world().current_time.expect("a clock")
}

fn sitters(city: &City) -> Vec<(ActorId, Spot)> {
    city.engine.round().ox_sitters(city.engine.world())
}

/// The evening of a working day, a little before the Lamplight bell.
pub(super) fn before_the_bell(player_at: Vec3) -> City {
    let clock = WorldClock::new(3_600.0, Office::Lamplight, 1, 0.1);
    let mut city = City::build(
        EngineConfig {
            clock,
            ..config(Office::Lamplight)
        },
        &assets().seed,
        player_at,
    );
    city.step_seconds = WALK_STEP;
    city.step(vec![super::ox_room::weather(WeatherKind::Clear)]);
    city
}

/// Let it run until so many hours of the evening have gone.
pub(super) fn until(city: &mut City, hour: f64) {
    while evening::hours(time(city)).is_some_and(|now| now < hour) {
        city.step(Vec::new());
    }
}

impl City {
    pub(super) fn press(&mut self, act: EveningAct, at: Vec3) -> Vec<EngineMessage> {
        self.spatial_seq += 1;
        let command = EngineCommand::PlayerEvening {
            request_id: "evening".into(),
            act,
            position_m: at,
            spatial_seq: self.spatial_seq,
        };
        self.step(vec![command])
    }
}

/// Every seat is its own, belongs to one table at most, and can be walked to from the lane, and so can
/// the board and the floor for those who dance. In the new rooms each is a node of `rooms.json`.
#[test]
fn every_seat_of_the_evening_can_be_walked_to() {
    for k in 0..COUNT {
        assert_eq!(number(seat(k)), Some(k));
        let tables = seats::PLACES.iter();
        let tables = tables.filter(|table| (table.first..table.end).contains(&k));
        assert!(tables.count() <= 1, "{k}");
    }
    let tables = seats::PLACES
        .iter()
        .flat_map(|table| table.first..table.end);
    let floor = GAMES_STANDS
        .iter()
        .chain(&DANCE_STANDS)
        .chain(&DANCE_PLATFORM);
    let spots: Vec<Spot> = tables.map(seat).chain(floor.copied()).collect();
    for (k, spot) in spots.iter().enumerate() {
        // Ede Rook gets down from the high chair beside the table for dice.
        for other in &spots[..k] {
            assert!(
                spot.at.distance(other.at) > 0.35,
                "{:?} {:?}",
                spot.at,
                other.at
            );
        }
        if let Some(seat) = spot.seat {
            assert!(seat.at.distance(spot.at) < 1.2, "{:?}", spot.at);
        }
    }
    for nav in super::ox_room::cities() {
        for spot in &spots {
            let (end, long) = if nav.on_layer(spot.at).is_some() {
                let way = nav.route_between(LANE, spot.at).expect("a way");
                let way = nav.offset_route(&way, 0.0);
                let long = way.windows(2).map(|step| step[0].distance(step[1])).sum();
                (*way.last().unwrap(), long)
            } else {
                let way = nav.connected_route(LANE, spot.at, 0.0).expect("a way");
                (*way.points.last().unwrap(), way.length_m)
            };
            assert!(
                end.distance(spot.at) < 0.011,
                "{:?} ends at {end:?}",
                spot.at
            );
            assert!(long < 60.0, "{long:.1} m to {:?}", spot.at);
        }
    }
}

/// From Lamplight to after the Watch: they come, some go home before the streets are shut, four to
/// six sit on until two, and then nobody is kept any longer.
#[test]
fn some_of_the_guests_sit_on_until_two() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 2.3);
    let full = there(&city);
    let names: BTreeSet<&str> = full.iter().map(|(who, _)| who.as_str()).collect();
    println!("EVENING: {} there at 20:18: {names:?}", full.len());
    assert!(full.len() >= 9, "{names:?}");
    let world = city.engine.world();
    for (who, _) in world.evening.guests.all() {
        // Tib and Ansel Mott are there every evening, and sit by the dancing floor.
        let of_the_house = OF_THE_HOUSE.contains(&who.as_str());
        let grown = evening::ale::is_grown(world, who);
        assert!(grown || of_the_house, "{who} is a child");
    }
    // Everybody has a seat of their own, and the game is told to draw them on it.
    let seated = sitters(&city);
    for (who, spot) in &full {
        assert!(seated.contains(&(who.clone(), *spot)), "{who}");
        assert_eq!(
            full.iter().filter(|(_, other)| other == spot).count(),
            1,
            "{who}"
        );
    }
    for (k, (who, _)) in seated.iter().enumerate() {
        assert!(
            !seated[..k].iter().any(|(other, _)| other == who),
            "{who} twice"
        );
    }
    // After that Bertran comes in to shut the house (`evening_closing.rs`).
    for hour in [4.0, 7.15] {
        until(&mut city, hour);
        let late = there(&city);
        let guests = late
            .iter()
            .filter(|(who, _)| !OF_THE_HOUSE.contains(&who.as_str()));
        let guests: Vec<&str> = guests.map(|(who, _)| who.as_str()).collect();
        println!(
            "EVENING: {} sit there at {hour} hours: {guests:?}",
            guests.len()
        );
        assert!((4..=6).contains(&guests.len()), "{guests:?}");
        assert!(
            guests.contains(&"g4ewt") && guests.contains(&"g8rnn"),
            "{guests:?}"
        );
        // They know that they are to stay, and nobody else in the city has a word of it.
        let world = city.engine.world();
        for who in world.characters.keys() {
            let knows = evening::briefing(world, who).is_some();
            assert_eq!(knows, guests.contains(&who.as_str()), "{who}");
            assert!(knows || evening::offers(world, who).is_empty(), "{who}");
        }
        // Those of the house have eaten by then, and sit in the new rooms.
        for who in OF_THE_HOUSE {
            assert!(late.iter().any(|(id, _)| id.as_str() == who), "{who}");
        }
        for who in &guests {
            let needs = city.engine.world().characters[&ActorId::from_raw(*who)].needs();
            assert!(
                needs.thirst > 0.35,
                "{who} sits there and thirsts: {needs:?}"
            );
        }
    }
    until(&mut city, 8.0);
    city.step(Vec::new());
    assert_eq!(city.engine.world().evening.places().count(), 0);
    assert_eq!(evening::hours(time(&city)), None);
    // An hour later they are home.
    for _ in 0..(150.0 / WALK_STEP) as usize {
        city.step(Vec::new());
    }
    for who in ["g4ewt", "g8rnn"] {
        let far = city.position_of(who).distance(LANE);
        assert!(far > 40.0, "{who} is {far:.0} m from the Ox at three");
    }
}

/// The player sits down at the long table of their own hand, company comes, and stays while the player
/// does.
#[test]
fn whoever_sits_down_gets_company() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 2.0);
    let world = city.engine.world();
    let free = (0..9).find(|&k| seats::taken_by(world, k).is_none());
    let free = free.expect("there is room at the long table");
    let spot = seat(free);
    // Before the seat the line says so.
    let command = city.stand_at(spot.at);
    city.step_seconds = STEP;
    let said = city.step(vec![command]);
    let act = EveningAct::Seats(Act::Sit(free));
    let told = said.iter().find_map(|message| match message {
        EngineMessage::Evening(view) => view
            .chances
            .iter()
            .find(|chance| chance.key == Key::E)
            .cloned(),
        _ => None,
    });
    let told = told.expect("the key is named");
    println!("EVENING: E: {}", told.line);
    assert_eq!(told.act, Some(act), "{told:?}");
    let said = city.press(act, spot.at);
    assert!(succeeded(&said, "evening"), "{said:?}");
    let sits = said.iter().any(|message| {
        matches!(message, EngineMessage::Evening(view) if view.seats.player == Some((free, spot)))
    });
    assert!(sits, "{said:?}");
    let before = seats::company(city.engine.world()).len();
    for _ in 0..(90.0 / STEP) as usize {
        city.step(Vec::new());
    }
    let world = city.engine.world();
    let company: Vec<ActorId> = seats::company(world).into_iter().cloned().collect();
    println!("EVENING: {before} at the table before, and now {company:?}");
    assert!(company.len() >= 2, "{company:?}");
    let table = place_of(free).unwrap();
    assert_eq!(table.room, Room::Taproom);
    for who in &company {
        let brief = evening::briefing(world, who);
        let brief = brief.expect("they know with whom they sit");
        println!("EVENING: {who}: {brief}");
        assert!(brief.contains("with you sit"), "{brief}");
    }
    // Long after the streets are shut they are still there.
    city.step_seconds = WALK_STEP;
    until(&mut city, 5.0);
    let still = seats::company(city.engine.world());
    let gone: Vec<_> = company.iter().filter(|who| !still.contains(who)).collect();
    assert!(gone.is_empty(), "{gone:?} have gone home");
    let said = city.press(EveningAct::Seats(Act::Rise), spot.at);
    assert!(succeeded(&said, "evening"), "{said:?}");
    assert!(seats::company(city.engine.world()).is_empty());
}

/// Somebody comes over wherever the player sits down. The slow run of it has every table in the three
/// rooms, and the everyday one a few.
#[test]
fn company_comes_to_every_table() {
    let tables = seats::PLACES.iter().filter(|table| !table.name.is_empty());
    for table in tables.step_by(if LEVEL.get() { 1 } else { 5 }) {
        let mut city = before_the_bell(FAR_CORNER);
        until(&mut city, 2.0);
        let world = city.engine.world();
        let free = (table.first..table.end).find(|&k| seats::taken_by(world, k).is_none());
        let Some(free) = free else {
            println!("EVENING: no seat {}", table.name);
            continue;
        };
        let spot = seat(free);
        let said = city.press(EveningAct::Seats(Act::Sit(free)), spot.at);
        assert!(succeeded(&said, "evening"), "{}: {said:?}", table.name);
        // Those of the house can have a long way in, and the others leave their seats to them.
        let wanted = (table.end - table.first - 1).min(2);
        let sit = |city: &City| {
            let world = city.engine.world();
            let company = seats::company(world).into_iter();
            company
                .filter(|who| !world.characters[*who].is_walking())
                .count()
        };
        let since = city.now;
        while sit(&city) < wanted {
            let waited = city.now - since;
            assert!(
                waited < 240.0,
                "{}: {:?}",
                table.name,
                seats::company(city.engine.world())
            );
            city.step(Vec::new());
        }
        println!(
            "EVENING: {wanted} sit {} after {:.0} s",
            table.name,
            city.now - since
        );
    }
}

/// An evening goes on where it was after a save, and a save from before there were any has none of it.
#[test]
fn an_evening_is_the_same_after_a_save() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 2.0);
    let saved = city.capture();
    let again = City::restored(&saved, city.spatial_seq).expect("restores");
    assert!(again.engine.world().evening == city.engine.world().evening);
    let mut old: Value = serde_json::from_slice(&saved).unwrap();
    let world = old["state"]["world"].as_object_mut().unwrap();
    assert!(world.remove("evening").is_some());
    let old = serde_json::from_value(old).unwrap();
    let mut old = City::from_checkpoint(old, city.spatial_seq).expect("an old save loads");
    assert_eq!(old.engine.world().evening.places().count(), 0);
    old.step(Vec::new());
}

on_level_ground![
    some_of_the_guests_sit_on_until_two,
    whoever_sits_down_gets_company,
    company_comes_to_every_table,
];

/// For a person to read: what an evening asks of the model when the player sits there and is silent,
/// against the same hours on the Wickmarket. Here every answer is there in the next poll, so a real
/// one is asked less often.
#[test]
#[ignore = "prints what an evening costs"]
fn measure_what_an_evening_asks_of_the_model() {
    let market = assets().nav.place("The Wickmarket").unwrap().node;
    let market = assets().nav.node_point(market);
    for (name, at) in [("the long table", None), ("the Wickmarket", Some(market))] {
        let mut city = before_the_bell(FAR_CORNER);
        until(&mut city, 2.0);
        let free = (0..9).find(|&k| seats::taken_by(city.engine.world(), k).is_none());
        let free = free.expect("there is room at the long table");
        let command = city.stand_at(at.unwrap_or(seat(free).at));
        city.step(vec![command]);
        if at.is_none() {
            let act = EveningAct::Seats(Act::Sit(free));
            city.press(act, seat(free).at);
        }
        for hour in [3.0, 5.0, 8.0] {
            let (asked, since) = (city.cognition.prompts().len(), city.now);
            until(&mut city, hour);
            let all = city.cognition.prompts();
            let new = &all[asked..];
            let chars: usize = new.iter().map(String::len).sum();
            println!(
                "COST: {name} until {hour}: {} calls in {:.1} minutes, {} characters each",
                new.len(),
                (city.now - since) / 60.0,
                chars / new.len().max(1),
            );
        }
    }
}
