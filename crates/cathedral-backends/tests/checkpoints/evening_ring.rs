//! The ring dance in the dance hall of the Hungry Ox (`features/vardshuskvallen.md`, part 6), with the
//! shipped cast, in both cities.
use super::{
    evening::{before_the_bell, time, until},
    *,
};
use cathedral_sim::{
    evening::{
        self, Chance, EveningAct, Key, Part,
        ring::{self, Act, Hands, View, dances},
        rooms::{DANCE_PLATFORM, DANCE_STANDS},
    },
    music::Company,
    round::players,
};

/// Beside the floor where they dance, and nobody's seat.
const BY_THE_WALL: usize = 2;

fn view(city: &City) -> View {
    ring::view(city.engine.world(), &ActorId::from_raw(PLAYER))
}

fn chances(city: &City) -> Vec<Chance> {
    ring::chances(city.engine.world(), &ActorId::from_raw(PLAYER))
}

/// Whether a key does this now.
fn may(city: &City, act: Act) -> bool {
    chances(city).iter().any(|chance| chance.act == Some(EveningAct::Ring(act)))
}

fn the_ring(city: &City) -> Hands {
    view(city).ring.expect("they have each other by the hand")
}

/// Poll by poll until `done` holds, for no longer than that many seconds. Says what was in the log.
fn wait(city: &mut City, seconds: f64, what: &str, mut done: impl FnMut(&City) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    for _ in 0..(seconds / city.step_seconds).ceil() as usize {
        if done(city) {
            return lines;
        }
        for message in city.step(Vec::new()) {
            if let EngineMessage::Diagnostic(line) = message
                && (line.starts_with("[evening]") || line.starts_with("[music] Ox"))
            {
                lines.push(line);
            }
        }
    }
    panic!("no {what} in {seconds} s, at {:?}: {lines:#?}", evening::hours(time(city)));
}

fn dances_now(city: &City) -> bool {
    view(city).ring.is_some_and(|hands| hands.dance.is_some())
}

/// So many seconds after the first note it is.
fn into(city: &City, hands: &Hands) -> f64 {
    city.now - hands.dance.expect("they dance").1
}

/// An evening in which they have just begun their first dance, with the player at `at`.
fn first_dance(at: Vec3) -> City {
    let mut city = before_the_bell(at);
    until(&mut city, 1.9);
    wait(&mut city, 400.0, "dance", dances_now);
    city.step_seconds = STEP;
    city
}

/// The four go to the platform, some of the guests to the floor, and everybody goes round by the notes.
/// Then all of them go back to where they were, and there is music in the public room again.
#[test]
fn they_dance_by_the_notes_and_go_back() {
    let mut city = first_dance(FAR_CORNER);
    let hands = the_ring(&city);
    println!("RING: {} dance to {:?}", hands.people.len(), hands.dance);
    assert!((4..=8).contains(&hands.people.len()), "{:?}", hands.people);
    // One of them may still be at supper.
    let all = players::PLATFORM.iter().zip(DANCE_PLATFORM);
    let far = all.map(|(place, spot)| (place.who, city.position_of(place.who).distance(spot.at)));
    let far: Vec<(&str, f64)> = far.collect();
    let up: Vec<&str> = far.iter().filter(|(_, far)| *far < 0.05).map(|(who, _)| *who).collect();
    assert!(up.len() >= 3 && up.contains(&players::FIDDLER), "{far:?}");
    for (who, _) in &hands.people {
        assert!(evening::ale::is_grown(city.engine.world(), who), "{who} is a child");
        assert!(Company::of(who).is_none(), "{who} plays");
    }
    // Two figures of it: nobody is anywhere but where the steps have them, a hand's reach apart.
    let mut before: BTreeMap<ActorId, Vec3> = BTreeMap::new();
    let mut gone = 0.0;
    for step in 0..(18.0 / STEP) as usize {
        city.step(Vec::new());
        let hands = the_ring(&city);
        let (turned, out) = hands.at(city.now);
        let at = |who: &ActorId| city.position_of(who.as_str());
        for (k, (who, own)) in hands.people.iter().enumerate() {
            let (sin, cos) = (turned + own).sin_cos();
            let wanted = hands.middle + Vec3::new(out * cos, 0.0, out * sin);
            let far = at(who).distance(wanted);
            // They come from the stand they went to, and share out the floor in the first seconds.
            if step > 60 {
                assert!(far < 0.06, "{who} is {far:.2} m from their place");
            }
            let (next, _) = &hands.people[(k + 1) % hands.people.len()];
            let apart = at(who).distance(at(next));
            assert!((0.5..1.75).contains(&apart), "{who} and {next} are {apart:.2} m apart");
            let person = &city.engine.world().characters[who];
            let yaw = person.state.facing_yaw;
            let looks = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            assert!(looks.dot(hands.middle - at(who)) > 0.0, "{who} looks away");
            if let Some(was) = before.insert(who.clone(), at(who)) {
                let step = was.distance(at(who));
                assert!(step < 2.4 * STEP, "{who} jumps {step:.2} m");
                gone += step / hands.people.len() as f64;
            }
        }
    }
    println!("RING: each of them has gone {gone:.1} m in 18 s");
    assert!(gone > 2.0, "{gone:.1}");
    city.step_seconds = WALK_STEP;
    let people = the_ring(&city).people;
    let said = wait(&mut city, 300.0, "end", |city| {
        city.engine.world().evening.sent_by(Part::Ring).next().is_none()
    });
    let begun = said.iter().filter(|line| line.contains("for the ring")).count();
    assert_eq!(begun, 1, "one more dance: {said:#?}");
    wait(&mut city, 60.0, "music in the public room", |city| {
        city.engine.world().music.stage(Company::Ox).playing().is_some()
    });
    for place in players::PLACES.iter().filter(|place| Company::Ox.members().contains(&place.who)) {
        let far = city.position_of(place.who).distance(place.at);
        assert!(far < 2.5 || !up.contains(&place.who), "{} is {far:.1} m from their place", place.who);
    }
    for (who, _) in &people {
        assert!(!players::in_the_dance_hall(city.position_of(who.as_str())) || sits(&city, who), "{who}");
    }
}

fn sits(city: &City, who: &ActorId) -> bool {
    let world = city.engine.world();
    world.evening.place(who).is_some_and(|spot| spot.seat.is_some()) && evening::is_there(world, who)
}

/// The player stands at the edge of the floor, somebody holds out a hand, and the player takes it, stamps
/// with the others and at the wrong time, and lets go.
#[test]
fn somebody_asks_the_player_to_dance() {
    let by_the_wall = evening::seats::seat(46 + BY_THE_WALL).at;
    let mut city = before_the_bell(by_the_wall);
    until(&mut city, 1.9);
    city.step_seconds = STEP;
    wait(&mut city, 400.0, "hand held out", |city| view(city).asks.is_some());
    let asker = view(&city).asks.unwrap();
    wait(&mut city, 30.0, "hand in reach", |city| {
        may(city, Act::Take)
    });
    let chance = chances(&city).into_iter().find(|chance| chance.key == Key::E).unwrap();
    println!("RING: {asker} asks, and E: {}", chance.line);
    let brief = evening::briefing(city.engine.world(), &asker).expect("they know that they ask");
    println!("RING: {asker}: {brief}");
    let said = city.press(EveningAct::Ring(Act::Take), by_the_wall);
    assert!(succeeded(&said, "evening"), "{said:?}");

    // The game takes the player to the ring as soon as the line says so.
    let middle = {
        let sum = DANCE_STANDS.iter().fold(Vec3::ZERO, |sum, spot| sum + spot.at);
        sum / DANCE_STANDS.len() as f64
    };
    let mut at = by_the_wall;
    for _ in 0..(40.0 / STEP) as usize {
        if view(&city).player.is_some() {
            break;
        }
        if may(&city, Act::Join) {
            let said = city.press(EveningAct::Ring(Act::Join), at);
            assert!(succeeded(&said, "evening"), "{said:?}");
        } else {
            let left = middle - at;
            if left.length() > 1.9 {
                at += left.normalize() * 1.4 * STEP;
            }
            let command = city.stand_at(at);
            city.step(vec![command]);
        }
    }
    wait(&mut city, 60.0, "dance with the player in it", |city| {
        dances_now(city) && view(city).player.is_some()
    });
    let asked = the_ring(&city).people.iter().any(|(who, _)| *who == asker);
    assert!(asked, "{asker} dances too: {:?}", the_ring(&city).people);

    // With the others, as the game does it: the player is where the ring has them.
    let along = |city: &City| {
        let (hands, nth) = (the_ring(city), view(city).player.unwrap());
        let (turned, out) = hands.at(city.now);
        let (sin, cos) = (turned + hands.people[nth].1).sin_cos();
        hands.middle + Vec3::new(out * cos, 0.0, out * sin)
    };
    let dance = dances::of(the_ring(&city).dance.unwrap().0).unwrap();
    let from = into(&city, &the_ring(&city)) + 3.0;
    let stamps: Vec<f64> = dance.stamps().iter().copied().filter(|at| *at > from).collect();
    for at in &stamps[..4] {
        while into(&city, &the_ring(&city)) < at - STEP {
            let command = city.stand_at(along(&city));
            city.step(vec![command]);
        }
        let place = along(&city);
        let said = city.press(EveningAct::Ring(Act::Stamp), place);
        assert!(succeeded(&said, "evening"), "{said:?}");
    }
    let seen = view(&city);
    assert_eq!((seen.hits, seen.laughs), (4, 0));

    // In the middle of a bar nobody else stamps.
    let wrong = stamps[3] + 1.0;
    assert!(stamps.iter().all(|at| (at - wrong).abs() > 0.3), "{stamps:?}");
    while into(&city, &the_ring(&city)) < wrong - STEP {
        let command = city.stand_at(along(&city));
        city.step(vec![command]);
    }
    let place = along(&city);
    city.press(EveningAct::Ring(Act::Stamp), place);
    let seen = view(&city);
    assert_eq!((seen.hits, seen.laughs), (4, 1));

    // It goes on after a load, step for step.
    let mut again = City::restored(&city.capture(), city.spatial_seq).expect("restores");
    again.step_seconds = STEP;
    for _ in 0..60 {
        for city in [&mut city, &mut again] {
            let command = city.stand_at(along(city));
            city.step(vec![command]);
        }
        assert!(view(&city) == view(&again));
        for (who, _) in the_ring(&city).people {
            assert_eq!(city.position_of(who.as_str()), again.position_of(who.as_str()), "{who}");
        }
    }
    let place = along(&city);
    let said = city.press(EveningAct::Ring(Act::LetGo), place);
    assert!(succeeded(&said, "evening"), "{said:?}");
    assert_eq!(view(&city).player, None);
    assert!(dances_now(&city), "the others go on");
}

on_level_ground![they_dance_by_the_notes_and_go_back, somebody_asks_the_player_to_dance];
