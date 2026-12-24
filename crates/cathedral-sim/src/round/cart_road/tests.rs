//! Every run of the wagons, bend by bend, on the streets of both cities.

use super::*;
use crate::terrain::{Profile, Terrain};

const BREDE: &str = "brede_wool_gate";
const LANTERN: &str = "lantern_stone_gate";

/// Every run by its party, from one place to another on a day.
const TRIPS: [(&str, &str, &str, Weekday); 8] = {
    use Weekday::{Highmarket, Lowmarket, Second};
    [
        (BREDE, "The Wool Gate", "Seven Lofts", Highmarket),
        (BREDE, "Seven Lofts", "The Draper's Reach", Highmarket),
        (BREDE, "The Draper's Reach", "The Wool Gate", Highmarket),
        (LANTERN, "The Stone Gate", "Seven Lofts", Second),
        (LANTERN, "Seven Lofts", "The Draper's Reach", Second),
        (LANTERN, "The Draper's Reach", "The Stone Gate", Second),
        (LANTERN, "The Stone Gate", "The Tallage", Lowmarket),
        (LANTERN, "The Tallage", "The Stone Gate", Lowmarket),
    ]
};

fn place(nav: &NavData, name: &str) -> Vec3 {
    nav.node_point(nav.place(name).unwrap().node)
}

/// The whole run of one member of the team.
fn run(nav: &NavData, runs: &Runs, trip: usize, member: &str) -> Option<Vec<Vec3>> {
    let (party, _, to, day) = TRIPS[trip];
    let gate = if party == BREDE {
        "The Wool Gate"
    } else {
        "The Stone Gate"
    };
    let member = ActorId::from_raw(member);
    let [gate, to] = [gate, to].map(|name| place(nav, name));
    wagon_run(nav, runs, party, gate, &member, to, day)
}

/// The way of one member of the team, as the round would lay it.
fn way(nav: &NavData, runs: &Runs, trip: usize, member: &str) -> Option<Vec<Vec3>> {
    // Its merchant stops at the near side of the stall there.
    let from = match TRIPS[trip].1 {
        "The Tallage" => Vec3::new(-214.0, WALK_Y, 69.5),
        name => place(nav, name),
    };
    let mut way = rejoin(nav, run(nav, runs, trip, member)?, from)?;
    way.insert(0, from);
    Some(way)
}

fn crew(trip: usize) -> &'static [&'static str] {
    if TRIPS[trip].0 == BREDE {
        &["rbrde", "cbred", "dbred"]
    } else {
        &["rlant", "clant"]
    }
}

/// No run is refused, for the merchant or for those who walk beside the horse. A
/// refused one would send the wagon down the footways, and there it meets steps.
#[test]
fn every_run_is_open_to_the_whole_team_in_both_cities() {
    let level = crate::round::tests::nav();
    let climbs = NavData::terraced().unwrap();
    let mut refused = Vec::new();
    for (name, nav, runs) in [("level", &level, &LEVEL), ("terraced", &climbs, &TERRACED)] {
        for trip in 0..TRIPS.len() {
            for member in crew(trip) {
                if way(nav, runs, trip, member).is_none() {
                    refused.push(format!("{name}: {member} on {:?}", TRIPS[trip]));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{refused:#?}");

    // The runs of the plain lead through walls there, and the check has to see it.
    let shut = |trip| way(&climbs, &LEVEL, trip, crew(trip)[0]).is_none();
    let shut: Vec<_> = (0..TRIPS.len()).filter(|&trip| shut(trip)).collect();
    assert_eq!(shut, [2, 5, 6, 7]);
}

/// Nobody may stand where a wagon comes, on any of its runs, and a step beside it they may.
/// It is tried round every stop, and in Tenterhook Lane, which both wagons pass on their way.
#[test]
fn the_room_that_is_kept_for_the_wagons_follows_their_runs() {
    let level = crate::round::tests::nav();
    let climbs = NavData::terraced().unwrap();
    for (name, nav, runs) in [("level", &level, &LEVEL), ("terraced", &climbs, &TERRACED)] {
        let lead = |trip| run(nav, runs, trip, crew(trip)[0]).expect("a run");
        let ways: Vec<_> = (0..TRIPS.len()).map(lead).collect();
        for at in ways.iter().flatten() {
            assert!(!leaves_room(nav, *at), "{name}: {at:?}");
        }
        let mut seen = [0, 0];
        let stops = TRIPS.map(|(_, from, ..)| from);
        for stop in stops.into_iter().chain(["Tenterhook Lane"]) {
            for step in 0..33 * 33 {
                let [x, z] = [step % 33, step / 33].map(|k| f64::from(k) * 0.5 - 8.0);
                let p = place(nav, stop) + Vec3::new(x, 0.0, z);
                let off = ways
                    .iter()
                    .map(|way| nearest(way, p).unwrap().1.distance(p));
                let off = off.fold(f64::INFINITY, f64::min);
                let clear = off > ROOM_M;
                assert_eq!(
                    leaves_room(nav, p),
                    clear,
                    "{name}, {stop}: {off} m at {p:?}"
                );
                seen[usize::from(clear)] += 1;
            }
        }
        println!("CART_ROOM {name} shut={} open={}", seen[0], seen[1]);
        assert!(seen.iter().all(|points| *points > 1000), "{name}: {seen:?}");
    }
}

/// No pair of axles climbs more than one in seven, and the wagon leans by less than
/// that. It is measured as it stands: over the two metres between the axles, and over
/// the track. Its wheels are where a walker could be, so they are clear of the walls.
#[test]
fn the_wagon_climbs_gently_and_clear_of_the_walls() {
    let nav = NavData::terraced().unwrap();
    let ground = Terrain::new(Profile::City).unwrap();
    let height = |p: Vec3| ground.sample([p.x, p.z]).unwrap()[0];
    let mut faults = Vec::new();
    for (trip, &(_, from, to, _)) in TRIPS.iter().enumerate() {
        let way = way(&nav, &TERRACED, trip, crew(trip)[0]).expect("an open run");
        // A point for every half metre.
        let dots = way.windows(2).flat_map(|leg| {
            let count = (leg[0].distance(leg[1]) * 2.0) as usize;
            let along = (leg[1] - leg[0]).normalize_or_zero() / 2.0;
            (0..=count).map(move |i| leg[0] + along * i as f64)
        });
        let dots: Vec<_> = dots.collect();
        let [mut climb, mut lean] = [(0.0, Vec3::ZERO); 2];
        for wagon in dots.windows(5) {
            let (aft, at, fore) = (wagon[0], wagon[2], wagon[4]);
            let side = (fore - aft).normalize_or_zero().cross(Vec3::Y) * 1.1;
            let wheels = [at + side, at - side];
            let rise = (height(fore) - height(aft)).abs() / 2.0;
            let tilt = (height(wheels[0]) - height(wheels[1])).abs() / 2.2;
            climb = if rise > climb.0 { (rise, at) } else { climb };
            lean = if tilt > lean.0 { (tilt, at) } else { lean };
            // The gates' own arches are not on the walked streets.
            let inside = [dots[0], dots[dots.len() - 1]].map(|end| at.distance(end) > 8.0);
            if inside == [true; 2] && wheels.iter().any(|w| !nav.is_walkable(w.x, w.z)) {
                faults.push(format!("{from} to {to}: a wheel off the street by {at:.1}"));
            }
        }
        println!("LIV_CART {from} to {to}: climb {climb:.3?}, lean {lean:.3?}");
        for (what, (share, at), most) in [("climbs", climb, 0.135), ("leans", lean, 0.11)] {
            if share > most {
                let place = format!("{from} to {to} {what} {share:.3} at {at:.1}");
                faults.push(format!("{place}, over {most}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Steps are known by the ground under them, and no street of the wagons is taken
/// for a flight.
#[test]
fn a_flight_of_steps_is_told_from_a_street() {
    let nav = NavData::terraced().unwrap();
    for trip in 0..TRIPS.len() {
        let way = way(&nav, &TERRACED, trip, crew(trip)[0]).expect("an open run");
        assert!(!takes_steps(way[0], &way[1..]), "{:?}", TRIPS[trip]);
    }
    // West Approach climbs 8 m in 22 between the Wickmarket and the Gradine.
    let [foot, top] = [180.0, 156.0].map(|z| Vec3::new(0.0, WALK_Y, z));
    assert!(takes_steps(foot, &[top]) && takes_steps(top, &[foot]));
}

/// Home from where the footways to the gate go up steps: from behind the stall at the
/// Tallage, where the merchant can stop after an errand, and from the Bellstand, where even
/// the run home begins up a flight.
#[test]
fn the_wagon_comes_home_without_steps() {
    let nav = NavData::terraced().unwrap();
    let place = |name| nav.node_point(nav.place(name).unwrap().node);
    let behind = Vec3::new(-214.6, WALK_Y, 57.7);
    for (trip, from, by_its_run) in [(7, behind, true), (2, place("The Bellstand"), false)] {
        let (party, _, gate, day) = TRIPS[trip];
        let (gate, leader) = (place(gate), ActorId::from_raw(crew(trip)[0]));
        let run_to = |to| wagon_run(&nav, &TERRACED, party, gate, &leader, to, day);
        let footway = route_path_to_point(&nav, &leader, from, gate).unwrap();
        assert!(takes_steps(from, &footway));
        let run = run_to(gate).unwrap();
        assert!(rejoin(&nav, run.clone(), from).is_none());
        assert_eq!(round_by(&nav, &run, &leader, from).is_some(), by_its_run);

        let way = detour(&nav, run_to, gate, &leader, from, gate).expect("a way round");
        assert!(!takes_steps(from, &way));
        assert_eq!(way.last(), Some(&gate));
    }
}
