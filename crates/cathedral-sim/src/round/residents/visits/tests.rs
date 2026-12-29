use super::*;

fn cities() -> [(&'static str, NavData); 2] {
    let level = NavData::from_parts(
        include_str!("../../../../../../assets/world/navigation.json"),
        include_bytes!("../../../../../../assets/world/navigation.bin"),
    );
    [
        ("level", level.unwrap()),
        ("terraces", NavData::terraced().unwrap()),
    ]
}

/// The city with a thousand more people.
fn crowded(nav: &NavData) -> (World, Round) {
    let mut world = World::new();
    let crowd = crate::crowd::generate_ambient(nav, 1000, 0, &[], &[]).unwrap();
    for sheet in crowd.sheets {
        world.add_character(Character::from_sheet(sheet));
    }
    let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.0);
    let mut round = Round::new();
    round.seed(&mut world, nav, 0.0, &clock);
    (world, round)
}

fn at(hour: f64, weekday: Weekday) -> WorldTime {
    WorldTime {
        day: 2,
        fraction: hour / 24.0,
        office: Office::Dayspring,
        weekday,
    }
}

/// Everybody who goes comes over one of the streets, and few are asked.
#[test]
fn those_who_go_come_over_the_quiet_streets() {
    for (name, nav) in cities() {
        let (_, round) = crowded(&nav);
        let patches = &nav.resident_places().patches;
        let middles = STREETS.map(|(street, _)| on_the_street(&nav, street).unwrap());
        let mut over = [0; STREETS.len()];
        let callers = &round.residents.callers;
        for (id, doors) in callers {
            let home = patches[round.residents.people[id].patch].graph_node;
            assert_eq!(doors.len(), DOORS, "{name}: {id}");
            for door in doors {
                let route = nav.route_nodes(home, patches[*door].graph_node).unwrap();
                assert!(route.length_m < 265.0, "{name}: {id} {}", route.length_m);
                for (over, middle) in over.iter_mut().zip(middles) {
                    *over += usize::from(route.nodes.contains(&middle));
                }
            }
        }
        println!("VISITS {name} callers={} over={over:?}", callers.len());
        // In the city on level ground the great stair and the way to the Ilvane are cut off, and
        // nobody has the shortest way along the Cut.
        let [least, wanted] = if nav.is_terraced() { [85, 7] } else { [20, 3] };
        assert!(
            (least..=CALLERS).contains(&callers.len()),
            "{name}: {}",
            callers.len()
        );
        let used = over.iter().filter(|ways| **ways >= 8).count();
        assert!(used >= wanted, "{name}: {over:?}");
    }
}

#[test]
fn somebody_goes_to_a_door_stands_there_and_comes_home() {
    let [_, (_, nav)] = cities();
    let (mut world, mut round) = crowded(&nav);
    let mut people = std::mem::take(&mut round.residents);
    let id = people.callers.keys().next().unwrap().clone();
    // Nobody else has anything to do here.
    people.people.retain(|other, _| *other == id);
    people.order.retain(|other| *other == id);
    let mut r = people.people.remove(&id).unwrap();
    let mut go = |r: &mut Resident, time: WorldTime| {
        leave(&mut round, &mut world, &nav, &mut people, &id, r, time)
    };
    // They go in one of the first few of their turns, but not at noon or on Bellday.
    let mut went = false;
    for epoch in 0..40 {
        r.epoch = epoch;
        assert!(!go(&mut r, at(12.0, Weekday::Highmarket)));
        assert!(!go(&mut r, at(10.0, Weekday::Bellday)));
        went = go(&mut r, at(10.0, Weekday::Highmarket));
        if went {
            break;
        }
    }
    assert!(went);
    let visit = r.visit.unwrap();
    let door = &nav.resident_places().patches[visit.patch].spots[visit.spot];
    assert_eq!(people.reservations.owner(&door.id), Some(&id));
    people.people.insert(id.clone(), r);
    round.residents = people;

    let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.0);
    let (mut stood, mut home) = (0.0, false);
    for step in 1..=8_000 {
        let now = step as f64 * 0.05;
        world.step_movement(0.05, &nav, None);
        let held = BTreeSet::new();
        super::super::tick(
            &mut round,
            &mut world,
            &nav,
            &clock,
            now,
            &held,
            &mut Vec::new(),
        );
        let r = &round.residents.people[&id];
        let here = world.characters[&id].position_m();
        if r.visit.is_some_and(|visit| visit.until.is_some()) {
            assert!(door.contains(here), "{here:?}");
            stood += 0.05;
        }
        home = r.visit.is_none() && r.spot.is_some();
        if home {
            break;
        }
    }
    assert!((STAY[0] - 0.2..=STAY[1] + 0.2).contains(&stood), "{stood}");
    let r = &round.residents.people[&id];
    let own = &nav.resident_places().patches[r.patch].spots;
    let here = world.characters[&id].position_m();
    assert!(
        home && own.iter().any(|spot| spot.contains(here)),
        "{here:?}"
    );
    // The place at the door is free again.
    assert_eq!(round.residents.reservations.owner(&door.id), None);
}
