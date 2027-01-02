use super::*;

fn who(id: &str) -> ActorId {
    ActorId::from_raw(id)
}

/// Whoever is asked up to dance gets up from a table, and sits down at it again after that.
#[test]
fn the_later_part_has_somebody_first_and_gives_them_back() {
    let mut world = World::default();
    let (ann, bob) = (who("ann"), who("bob"));
    let [chair, floor] = [seats::seat(0), rooms::DANCE_STANDS[0]];
    send(&mut world, Part::Ring, &ann, floor);
    send(&mut world, Part::Guests, &ann, chair);
    send(&mut world, Part::Guests, &bob, seats::seat(1));
    assert_eq!(world.evening.place(&ann), Some(floor));
    assert_eq!(world.evening.place_by(Part::Guests, &ann), Some(chair));
    assert_eq!(world.evening.places().count(), 2);
    assert_eq!(world.evening.sent_by(Part::Ring).count(), 1);
    // The seat is still theirs while they dance, and nobody else gets it.
    assert_eq!(seats::taken_by(&world, 0), Some(&ann));
    let_go(&mut world, Part::Ring, &ann);
    assert_eq!(world.evening.place(&ann), Some(chair));
    let_go(&mut world, Part::Guests, &ann);
    let_go(&mut world, Part::Guests, &ann);
    assert_eq!(world.evening.place(&ann), None);
    assert_eq!(seats::taken_by(&world, 0), None);
    assert_eq!(world.evening.places().count(), 1);
}

/// Nine to eleven guests come, two to four of them sit on until two with the two from the lane, and
/// over the nights everybody has been there.
#[test]
fn chance_picks_the_guests_of_each_evening() {
    let mut been = BTreeSet::new();
    for night in 0..60 {
        let plan = guests::plan(night);
        assert_eq!(plan, guests::plan(night));
        let guests: Vec<_> = plan.values().filter(|guest| guest.seat.is_none()).collect();
        let late = guests.iter().filter(|guest| guest.goes >= 8.0).count();
        assert!((4..=6).contains(&late), "{late} on night {night}");
        assert!(
            (11..=13).contains(&guests.len()),
            "{} on night {night}",
            guests.len()
        );
        for guest in guests {
            assert!(
                guest.comes >= 0.0 && guest.goes > guest.comes + 0.7,
                "{guest:?}"
            );
            // Whoever does not stay late is home when the gates are shut.
            assert!(guest.goes >= 8.0 || guest.goes < 3.0, "{guest:?}");
        }
        been.extend(plan.into_keys());
    }
    assert_eq!(been.len(), 16 + 2 + 3);
}

/// The evening is from 18 to 02, and after midnight it is still the one of the day before.
#[test]
fn the_evening_is_from_lamplight_to_the_watch() {
    let clock = crate::clock::WorldClock::new(3_600.0, Office::Lamplight, 3, 0.0);
    let after = |hours: f64| clock.at(hours * 150.0 + 0.01);
    for (gone, is) in [
        (0.0, true),
        (2.9, true),
        (7.9, true),
        (8.1, false),
        (23.0, false),
    ] {
        let time = after(gone);
        assert_eq!(is_on(time), is, "{gone}");
        assert_eq!(hours(time).is_some(), is);
        if let Some(hour) = hours(time) {
            assert!((hour - gone).abs() < 0.01, "{hour}, not {gone}");
            assert_eq!(night(time), 3);
        }
    }
    assert_eq!(night(after(24.5)), 4);
}
