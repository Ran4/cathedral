//! A working day in the houses that stand open: the workshops of Cinder Row, the halls of the
//! Draper's Reach and the churchyard of Saint Maren's.
use super::ox_room::{cities, weather};
use super::*;
use cathedral_sim::{
    HUNGER_MAX, THIRST_MAX,
    engine::DEFAULT_NIGHT_BRIGHTNESS,
    round::{
        at_work::{PLACES, Place},
        ox_staff,
    },
};

/// Who has a place at an hour of an ordinary day.
fn called(office: Office) -> BTreeSet<ActorId> {
    let places = PLACES.iter();
    let now = places.filter(|place| place.hours().contains(&office));
    now.map(|place| ActorId::from_raw(place.who)).collect()
}

fn at_work(city: &City) -> Vec<(ActorId, &'static Place)> {
    city.engine.round().at_work(city.engine.world())
}

fn ids(all: &[(ActorId, &'static Place)]) -> Vec<ActorId> {
    all.iter().map(|(id, _)| id.clone()).collect()
}

/// Until everybody who is called to a place at `office` has stood on it. Some have an errand
/// first, or go for water.
fn until_all_have_come(city: &mut City, office: Office) {
    let mut missing = called(office);
    let from = city.now;
    city.step_until(1500, "everybody at work", none, |city, _| {
        assert_eq!(city.engine.world().current_time.unwrap().office, office);
        for (id, place) in at_work(city) {
            assert!(place.hours().contains(&office), "{id}");
            missing.remove(&id);
        }
        // Shown when the test fails, which is at the last of these polls.
        if city.now - from > 440.0 {
            println!("still missing at {office:?}: {missing:?}");
        }
        missing.is_empty()
    });
    println!("all at work at {office:?} after {:.0} s", city.now - from);
}

/// Nobody is hungry or thirsty.
fn feed(city: &mut City) {
    for actor in city.engine.world_mut().characters.values_mut() {
        actor.state.needs.hunger = HUNGER_MAX;
        actor.state.needs.thirst = THIRST_MAX;
    }
}

#[test]
fn the_open_houses_are_worked_in_and_empty_in_the_evening() {
    for nav in cities() {
        a_day_at_work(&nav);
    }
}

fn a_day_at_work(nav: &Arc<NavData>) {
    let setup = || EngineConfig {
        nav: Some(Arc::clone(nav)),
        // An ordinary day, and not a Bellday.
        clock: WorldClock::new(3_600.0, Office::Dayspring, 1, DEFAULT_NIGHT_BRIGHTNESS),
        ..config(Office::Dayspring)
    };
    let mut city = City::build(setup(), &assets().seed, FAR_CORNER);
    city.step_seconds = WALK_STEP;
    // They are in the street before the house already.
    let world = city.engine.world_mut();
    for place in PLACES.iter() {
        let post = nav.node_point(nav.place(place.post()).unwrap().node);
        world
            .characters
            .get_mut(place.who)
            .unwrap()
            .state
            .position_m = post;
    }
    feed(&mut city);
    city.step(vec![weather(WeatherKind::Clear)]);
    until_all_have_come(&mut city, Office::Dayspring);

    // Each looks at their work, a second after they came.
    let came = ids(&at_work(&city));
    assert!(came.len() > 15, "{}", came.len());
    for _ in 0..5 {
        city.step(Vec::new());
    }
    let there = at_work(&city);
    for (id, place) in there.iter().filter(|(id, _)| came.contains(id)) {
        let who = &city.engine.world().characters[id];
        assert!(who.position_m().distance(place.at) <= 0.12, "{id}");
        assert!((who.facing_yaw() - place.yaw()).cos() > 0.999, "{id}");
    }

    // They stand there after a load too.
    let saved = serde_json::from_slice(&city.capture()).unwrap();
    let loaded = City::restore_under(saved, city.spatial_seq, setup()).expect("restores");
    assert_eq!(ids(&at_work(&loaded)), ids(&there));

    // At this hour those who pass Saint Maren's on their way to work fill the porch in the first
    // seconds of rain, and whoever finds no room stays where they are. By nine they are past.
    let fed = |city: &mut City, _: usize| {
        feed(city);
        Vec::new()
    };
    city.step_until(700, "nine o'clock", fed, |city, _| city.now >= 300.0);

    // The rain sends the gravedigger under a roof, and nobody out of a shop or a hall.
    let there = at_work(&city);
    let dry = there.iter().filter(|(_, place)| place.is_dry());
    let dry: Vec<ActorId> = dry.map(|(id, _)| id.clone()).collect();
    let digger = ActorId::from_raw("a8ewf");
    assert!(dry.len() > 10 && ids(&there).contains(&digger));
    feed(&mut city);
    city.step(vec![weather(WeatherKind::Downpour)]);
    for _ in 0..60 {
        city.step(Vec::new());
    }
    let wet = ids(&at_work(&city));
    for id in &dry {
        assert!(wet.contains(id), "{id} has left for the rain");
    }
    let world = city.engine.world();
    let roof = city.engine.round().weather_shelter(world, &digger);
    assert!(roof.is_some() && !wet.contains(&digger), "{roof:?}");

    // From noon some have another place: Rohese Skell measures at the ell, and Noll Fitch is
    // among the graves by the apse.
    city.step(vec![weather(WeatherKind::Clear)]);
    let office = |city: &City| city.engine.world().current_time.unwrap().office;
    city.step_until(200, "noon", sixty_times, |city, _| {
        office(city) == Office::HighWick
    });
    city.step(vec![EngineCommand::CycleTimeScale]);
    feed(&mut city);
    until_all_have_come(&mut city, Office::HighWick);

    // Nobody works there in the evening, but those behind the room of the Hungry Ox.
    city.step_until(200, "the evening", sixty_times, |city, _| {
        office(city) == Office::Lamplight
    });
    let late = ids(&at_work(&city));
    let of_the_ox = |who: &ActorId| {
        ox_staff::PLACES
            .iter()
            .any(|place| place.who == who.as_str())
    };
    assert!(late.iter().all(of_the_ox), "{late:?}");
}
