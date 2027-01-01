//! What has to hold in the streets of either city, wherever its walls and stairs are. As the rest
//! of `tests.rs` they are run in both.

use super::*;

/// From forty places all over the city to the station that the law picks there: the officer finds
/// the way, and whoever they have taken comes along behind them, over every stair and round every
/// corner of a wall, and through none.
#[test]
fn the_law_brings_whoever_it_seizes_to_a_station() {
    let nav = nav();
    let [officer, taken] = ["offcr", "taken"].map(ActorId::from_raw);
    let mut stations = BTreeSet::new();
    let (mut longest, mut behind) = (0.0_f64, 0.0_f64);
    let every = nav.baked_node_count() / 40;
    for node in (0..nav.baked_node_count()).step_by(every) {
        let from = nav.node_point(node);
        let mut world = base_world();
        for (id, trade) in [
            (&officer, "bailiff_and_gaoler"),
            (&taken, "domestic_servant"),
        ] {
            world.add_character(person(id.as_str(), from, Some(trade), Significance::Minor));
        }
        world.nav = Some(std::sync::Arc::new(nav.clone()));
        let clock = clock_at(Office::Dayspring);
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        for id in [&officer, &taken] {
            world.characters.get_mut(id).unwrap().state.position_m = from;
        }

        // As the verb `seize` leaves them.
        let station = crate::custody::nearest_station(&world.places, from).expect("a station");
        stations.insert(station.name.clone());
        let intent = TravelIntent {
            target: IntentTarget::Place {
                place_id: station.place_id.clone(),
                name: station.name.clone(),
                point: station.point,
            },
            budget_seconds: 900.0,
            deadline: Some(900.0),
        };
        world.custody.seize(
            taken.clone(),
            officer.clone(),
            Some(1),
            station.clone(),
            0.0,
        );
        world.characters.get_mut(&officer).unwrap().state.intent = Some(intent);

        let (mut now, mut walked) = (0.0, 0.0);
        while !world.custody.is_confined(&taken) {
            let before = [&officer, &taken].map(|id| world.characters[id].position_m());
            now += 0.1;
            world.step_movement(0.1, &nav, None);
            crate::custody::follow_escorts(&mut world, now);
            tick_collect(&mut round, &mut world, &nav, &clock, now);
            let after = [&officer, &taken].map(|id| world.characters[id].position_m());
            for (a, b) in before.into_iter().zip(after) {
                assert!(
                    !nav.wall_between(a, b),
                    "{a:?} to {b:?} for {}",
                    station.name
                );
            }
            let [walks, led] = after;
            walked += before[0].distance(walks);
            behind = behind.max(walks.distance(led));
            assert!(!nav.wall_between(walks, led), "{walks:?} and {led:?}");
            assert!(
                now < 500.0,
                "no way from {from:?} to {} at {walks:?}",
                station.name
            );
        }
        longest = longest.max(walked);
    }
    println!(
        "STREETS_LAW {} stations, longest {longest:.0} m, {behind:.1} m behind at most",
        stations.len()
    );
    assert!(stations.len() >= 6, "{stations:?}");
    // Who is led and falls behind by twenty metres goes free.
    assert!(behind < 5.0, "{behind}");
}
