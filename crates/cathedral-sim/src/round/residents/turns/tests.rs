use super::*;

/// A day in the city that climbs with these of a thousand more people, or with all of them.
fn people(nav: &NavData, only: Option<&BTreeSet<ActorId>>) -> (World, Round, WorldClock) {
    let mut world = World::new();
    let crowd = crate::crowd::generate_ambient(nav, 1000, 0, &[], &[]).unwrap();
    for sheet in crowd.sheets {
        if only.is_none_or(|only| only.contains(&sheet.id)) {
            world.add_character(Character::from_sheet(sheet));
        }
    }
    let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.0);
    let mut round = Round::new();
    round.seed(&mut world, nav, 0.0, &clock);
    (world, round, clock)
}

#[test]
fn every_company_has_neighbours_who_can_stand_in() {
    let level = NavData::from_parts(
        include_str!("../../../../../../assets/world/navigation.json"),
        include_bytes!("../../../../../../assets/world/navigation.bin"),
    );
    for nav in [level.unwrap(), NavData::terraced().unwrap()] {
        let (_, round, _) = people(&nav, None);
        let patches = &nav.resident_places().patches;
        let companies = patches.iter().filter(|patch| patch.is_company()).count();
        let residents = &round.residents;
        assert_eq!(residents.neighbours.len(), companies);
        for (company, known) in &residents.neighbours {
            let name = &patches[*company].id;
            assert!(known.len() >= 3, "{name}: {}", known.len());
            for who in known {
                assert!(!patches[residents.people[who].patch].is_company(), "{name}");
            }
        }
    }
}

/// What became of a company from seven in the morning to eleven at night.
#[derive(Default)]
struct Day {
    off: BTreeSet<ActorId>,
    stood_in: BTreeSet<ActorId>,
    /// Of the looks between eight and five, how many saw a full company.
    full: usize,
    looks: usize,
    /// The longest that one of them stood in the street without a place, in seconds.
    lost: f64,
}

/// The day of a company of three and its neighbours. `turns`: whether they change places.
/// `stop`: whether the first who goes off is stopped on the way.
fn day(nav: &NavData, turns: bool, stop: bool) -> Day {
    const LOOK_S: f64 = 0.2;
    let patches = &nav.resident_places().patches;
    let (_, round, _) = people(nav, None);
    let residents = &round.residents;
    let mut companies = residents.neighbours.iter();
    let of_three = companies.find(|(company, _)| patches[**company].spots.len() == 3);
    let (&company, known) = of_three.unwrap();
    let members: BTreeSet<ActorId> = residents
        .people
        .iter()
        .filter(|(_, r)| r.patch == company)
        .map(|(id, _)| id.clone())
        .collect();
    assert_eq!(members.len(), 3);
    let all: BTreeSet<ActorId> = members.iter().chain(known).cloned().collect();
    let (mut world, mut round, clock) = people(nav, Some(&all));
    assert_eq!(round.residents.people.len(), all.len());
    if !turns {
        round.keep_residents_home();
    }

    let mut seen = Day::default();
    let mut stopped = !stop;
    let mut lost: BTreeMap<ActorId, f64> = BTreeMap::new();
    for step in 1..=48_000 {
        let now = step as f64 * 0.05;
        world.step_movement(0.05, nav, None);
        if step % 4 != 0 {
            continue;
        }
        let held = BTreeSet::new();
        super::super::tick(
            &mut round,
            &mut world,
            nav,
            &clock,
            now,
            &held,
            &mut Vec::new(),
        );
        let hour = 7.0 + now / 150.0;
        let residents = &round.residents;
        let there: Vec<ActorId> = patches[company]
            .spots
            .iter()
            .filter_map(|spot| {
                let who = residents.reservations.owner(&spot.id)?;
                spot.contains(world.characters[who].position_m())
                    .then(|| who.clone())
            })
            .collect();
        // Only one is off at a time.
        assert!(there.len() >= 2, "{hour:.2}: {there:?}");
        if (8.0..17.0).contains(&hour) {
            seen.looks += 1;
            seen.full += usize::from(there.len() == 3);
        }
        let strangers = there.iter().filter(|who| !members.contains(*who));
        seen.stood_in.extend(strangers.cloned());
        for id in &members {
            let r = &residents.people[id];
            if r.visit.is_some() {
                seen.off.insert(id.clone());
            }
            let claims = residents.reservations.claims(id);
            let placed = claims.is_some_and(|claims| claims.occupied.is_some());
            let alone = lost.entry(id.clone()).or_default();
            *alone = match placed || world.characters[id].is_walking() {
                true => 0.0,
                false => *alone + LOOK_S,
            };
            seen.lost = seen.lost.max(*alone);
        }
        if (17.8..18.0).contains(&hour) {
            assert!(there.iter().all(|who| members.contains(who)), "{hour:.2}");
            assert_eq!(there.len(), 3, "{hour:.2}");
        }
        let off = members.iter().find(|id| {
            let there = there.contains(*id);
            !there && residents.people[*id].visit.is_some() && world.characters[*id].is_walking()
        });
        // The neighbour is on the way, and there is no going back.
        let taken = patches[company].spots.iter().any(|spot| {
            let owner = residents.reservations.owner(&spot.id);
            owner.is_some_and(|who| !members.contains(who))
        });
        if !stopped
            && taken
            && let Some(id) = off.cloned()
        {
            interrupt(&mut round, &mut world, &id);
            stopped = true;
        }
    }
    assert!(stopped);
    // At night they are at home, and the game lets them in at the door.
    for id in &members {
        let status = world.characters[id].state.resident.as_ref().unwrap();
        assert!(status.resting_at_household_frontage, "{id}: {status:?}");
    }
    seen
}

#[test]
fn a_neighbour_stands_in_for_whoever_goes_off() {
    let nav = NavData::terraced().unwrap();
    let seen = day(&nav, true, false);
    println!(
        "TURNS off={} stood_in={} full={}/{}",
        seen.off.len(),
        seen.stood_in.len(),
        seen.full,
        seen.looks
    );
    assert_eq!(seen.off.len(), 3, "each of them once a day");
    assert!(!seen.stood_in.is_empty());
    assert!(seen.full * 2 > seen.looks, "{} {}", seen.full, seen.looks);
    assert_eq!(seen.lost, 0.0);
    // Control: as it was in build 52.
    let still = day(&nav, false, false);
    assert!(still.off.is_empty() && still.stood_in.is_empty());
    assert_eq!(still.full, still.looks);
}

/// Somebody talks to them on the way, while the neighbour already stands in their place.
#[test]
fn whoever_is_stopped_on_the_way_waits_at_a_house_and_comes_back() {
    let seen = day(&NavData::terraced().unwrap(), true, true);
    assert!(seen.lost > 0.0, "nobody was stopped");
    assert!(seen.lost < DWELL_MAX_SECONDS + 10.0, "{}", seen.lost);
}

/// The booths in the middle and the south of the Cut stood open with nobody before them. Seen from
/// the street there, somebody is nearer than thirty metres in at least two of three looks between
/// ten and eleven. The places come with the bake (`BOOTHS` in `scripts/bake_resident_groups.py`).
#[test]
fn people_stand_by_the_booths_of_the_cut() {
    /// Where the two pictures are taken from. Both look along the street towards the Shambles.
    const EYES: [[f64; 2]; 2] = [[-212.9, 97.1], [-212.9, 150.0]];
    const NEAR_M: f64 = 30.0;
    /// Half of what a picture of 16 to 9 shows from side to side.
    const HALF_VIEW: f64 = 51.0;
    /// In the city that climbs those farther out than this are in a lane of their own, below the
    /// street and behind its rail.
    const LANE_X: f64 = -219.0;
    let level = NavData::from_parts(
        include_str!("../../../../../../assets/world/navigation.json"),
        include_bytes!("../../../../../../assets/world/navigation.bin"),
    );
    let cities = [level.unwrap(), NavData::terraced().unwrap()];
    std::thread::scope(|scope| {
        for nav in &cities {
            scope.spawn(move || {
                let name = if nav.is_terraced() {
                    "terraces"
                } else {
                    "level"
                };
                let booths = nav.resident_places().patches.iter();
                let booths = booths.filter(|patch| patch.id.starts_with("rg_cut_"));
                let places: usize = booths.map(|patch| patch.spots.len()).sum();
                let (mut world, mut round, clock) = people(nav, None);
                let (mut looks, mut met, mut seen) = (0, [0; 2], [0; 2]);
                for step in 1..=12_000 {
                    let now = step as f64 * 0.05;
                    world.step_movement(0.05, nav, None);
                    if step % 4 == 0 {
                        let (held, mut told) = (BTreeSet::new(), Vec::new());
                        super::super::tick(
                            &mut round, &mut world, nav, &clock, now, &held, &mut told,
                        );
                    }
                    // Ten o'clock, and then once a second.
                    if now < 450.0 || step % 20 != 0 {
                        continue;
                    }
                    looks += 1;
                    for (eye, [x, z]) in EYES.into_iter().enumerate() {
                        let there = world.characters.values().filter(|who| {
                            let at = who.position_m();
                            let (side, on) = (at.x - x, at.z - z);
                            at.x > LANE_X
                                && on > 0.0
                                && side.hypot(on) < NEAR_M
                                && side.atan2(on).to_degrees().abs() < HALF_VIEW
                        });
                        let there = there.count();
                        met[eye] += usize::from(there > 0);
                        seen[eye] += there;
                    }
                }
                let mean = seen.map(|seen| seen as f64 / looks as f64);
                println!("BOOTHS {name} places={places} looks={looks} met={met:?} mean={mean:.1?}");
                assert_eq!(
                    places, 10,
                    "{name}: the streets are not baked with the booths yet"
                );
                assert!(
                    met.iter().all(|met| met * 3 >= looks * 2),
                    "{name}: {met:?}"
                );
            });
        }
    });
}
