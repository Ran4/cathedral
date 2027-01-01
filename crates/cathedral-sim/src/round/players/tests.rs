use super::*;
use crate::{
    round::{
        at_work::taken,
        city_tests::{cities_with_rooms, the_cast},
        tests::{at_office, beat, clock_on, test_weather},
    },
    weather::WeatherKind,
};

fn of(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

fn street_before(nav: &NavData, place: &Place) -> Vec3 {
    nav.node_point(nav.place(place.post()).unwrap().node)
}

/// All who play have room for it, with a way there from the street, clear of the wagons, the
/// stalls and everybody else, and the law knows where they are.
#[test]
fn whoever_plays_has_room_there() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        for place in &PLACES {
            let (id, post) = (of(place.who), street_before(&nav, place));
            let way = nav.connected_route(post, place.at, 0.0);
            let way = way.unwrap_or_else(|| panic!("{city} {id}: no way to {:?}", place.at));
            assert!(way.length_m < 40.0, "{city} {id}: {:.0}", way.length_m);
            assert!(taken(place.at), "{city} {id}");
            assert_eq!(ox_room::inside(place.at), place.is_dry(), "{city} {id}");
            if !place.is_dry() {
                assert!(round.is_clear(&world, &nav, place.at), "{city} {id}");
                assert!(hangman::leaves_room(place.at), "{city} {id}");
            }
            for &office in place.hours() {
                let time = at_office(office, Weekday::Second);
                world.current_time = Some(time);
                let leg = round_leg(&round.people[&id], time).unwrap();
                assert_eq!((leg.label.as_str(), leg.at), (place.post(), post), "{city} {id}");
                let own = round.own_place(&world, &nav, &id, post);
                assert_eq!(own, Some(place.at), "{city} {id} {office:?}");
                let lead = &round.leads_of(&id, time)[0];
                assert_eq!((lead.label.as_str(), lead.at), (place.post(), place.at));

                for (other, person) in &round.people {
                    let Some(leg) = round_leg(person, time).filter(|_| *other != id) else {
                        continue;
                    };
                    if leg.at.distance(place.at) > 60.0 {
                        continue;
                    }
                    let stands = round.own_place(&world, &nav, other, leg.at).unwrap_or(leg.at);
                    let apart = stands.distance(place.at);
                    assert!(apart > 0.7, "{city} {office:?} {id} and {other}: {apart:.2}");
                }
            }
        }
    }
}

/// By day the four have their seats in the room as before, and nobody plays after the Watch rings.
#[test]
fn they_play_only_in_their_hours() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, round) = the_cast(&nav);
        world.current_time = Some(at_office(Office::Waning, Weekday::Second));
        for (who, seat) in [(GITTERN, 1), (FIDDLER, 3), (PIPER, 6)] {
            let own = round.own_place(&world, &nav, &of(who), ox_room::LANE);
            assert_eq!(own, Some(ox_room::SEATS[seat].at), "{city} {who}");
        }
        for place in &PLACES {
            let id = of(place.who);
            let person = &round.people[&id];
            // Some have no bed anywhere, and nowhere to go then.
            let night = round_leg(person, at_office(Office::Watch, Weekday::Second));
            assert!(night.is_none_or(|leg| leg.is_home), "{city} {id}");
        }
        // The boy is seven.
        let evening = at_office(Office::Lamplight, Weekday::Second);
        assert!(round_leg(&round.people[&of(DANCER)], evening).unwrap().is_home, "{city}");
    }
}

/// They walk there when the bell rings, and turn to the room.
#[test]
fn they_come_when_the_bell_rings_and_look_at_the_room() {
    for (city, nav) in cities_with_rooms() {
        let (mut world, mut round) = the_cast(&nav);
        let keep = |id: &ActorId| PLACES.iter().any(|place| of(place.who) == *id);
        world.characters.retain(|id, _| keep(id));
        world.roster.retain(keep);
        round.people.retain(|id, _| keep(id));
        let clock = clock_on(Office::Lamplight, 2);
        for place in PLACES.iter().filter(|place| place.hours() == EVENING) {
            let post = street_before(&nav, place);
            world.characters.get_mut(place.who).unwrap().state.position_m = post;
        }
        let mut there = Vec::new();
        let mut moved = BTreeSet::new();
        for step in 0..1200 {
            let now = f64::from(step) * 0.25;
            world.current_time = Some(clock.at(now));
            beat(&mut round, &mut world, &nav, &clock, now, 0.25);
            round.face_work(&mut world, None, 0.25, &mut moved);
            there = round.players_ready(&world, None);
            if there.len() == 5 {
                println!("CITY_PLAYERS {city} after {now} s");
                break;
            }
        }
        assert_eq!(there.len(), 5, "{city}: {there:?}");
        // Whoever talks with the player does not play, and in the rain nobody does outside.
        let less = round.players_ready(&world, Some(&of(FIDDLER)));
        assert!(less.len() == 4 && less.iter().all(|(id, _)| id.as_str() != FIDDLER));
        world.current_weather = Some(test_weather(WeatherKind::Downpour, 0.88));
        let dry = round.players_ready(&world, None);
        assert!(dry.len() == 4 && dry.iter().all(|(id, _)| id.as_str() != WHEEL), "{city}");
    }
}

/// On the market some of the maids come over by turns, look at him, and go back to their own places.
/// Each of them has room there, and never more than three stand there at once.
#[test]
fn a_few_at_a_time_come_to_listen() {
    const STEPS: u32 = 6400;
    for (city, nav) in cities_with_rooms() {
        let (mut world, mut round) = the_cast(&nav);
        let post = nav.node_point(nav.place("The Wickmarket").unwrap().node);
        for (who, [x, z]) in &LISTENERS {
            let (id, at) = (of(who), Vec3::new(*x, WALK_Y, *z));
            assert!(round.is_clear(&world, &nav, at) && hangman::leaves_room(at), "{city} {id}");
            assert!(nav.segment_walkable_exact(at, at), "{city} {id}");
            let mut others: Vec<Vec3> = PLACES.iter().map(|place| place.at).collect();
            for (other, person) in &round.people {
                let posts = person.legs.iter().filter(|leg| leg.at.distance(at) < 60.0);
                others.extend(posts.filter_map(|leg| round.own_place(&world, &nav, other, leg.at)));
            }
            let near = others.iter().map(|other| other.distance(at)).fold(f64::MAX, f64::min);
            assert!(near > 1.0, "{city} {id}: somebody is {near:.2} m off");
        }

        let keep = |id: &ActorId| {
            id.as_str() == WHEEL || LISTENERS.iter().any(|(who, _)| *who == id.as_str())
        };
        world.characters.retain(|id, _| keep(id));
        world.roster.retain(keep);
        round.people.retain(|id, _| keep(id));
        for actor in world.characters.values_mut() {
            actor.state.position_m = post;
        }
        let clock = clock_on(Office::Dayspring, 2);
        let (mut moved, mut came) = (BTreeSet::new(), BTreeMap::new());
        let (mut most, mut together) = (0, 0);
        // All day, for they have water to fetch and carry home too.
        for step in 0..STEPS {
            let now = f64::from(step) * 0.25;
            world.current_time = Some(clock.at(now));
            beat(&mut round, &mut world, &nav, &clock, now, 0.25);
            round.face_work(&mut world, None, 0.25, &mut moved);
            crate::music::tick(&mut world, &round, now, None, false);
            let here = round.listeners(&world);
            most = most.max(here.len());
            together += u32::try_from(here.len()).unwrap();
            for (id, at) in here {
                let wheel = world.characters[WHEEL].position_m() - at;
                let yaw = world.characters[&id].facing_yaw();
                let looks = (Vec3::new(-yaw.sin(), 0.0, -yaw.cos()).dot(wheel)) / wheel.length();
                let seen = came.entry(id).or_insert(-1.0_f64);
                *seen = seen.max(looks);
            }
        }
        println!("CITY_LISTENERS {city}: {most} at most, {:.1} on average", f64::from(together) / f64::from(STEPS));
        assert_eq!(came.len(), LISTENERS.len(), "{city}: {came:?}");
        assert!(came.values().all(|looks| *looks > 0.99), "{city}: {came:?}");
        assert!(most <= 3, "{city}: {most}");
    }
}
