use super::*;
use crate::city::{plan, tally};
use cathedral_sim::{
    NavData,
    terrain::{Stair, stairs},
};

/// So much of the street before a flight and behind it belongs to whoever walks there.
const ROOM_M: f64 = 6.;

/// All but the two that have given way to the Tally Bridge, where people walk now.
fn in_the_level_city() -> Vec<Fixture> {
    let mut stalls = plan::load().fixtures;
    stalls.retain(|fixture| fixture.kind == "stall");
    stalls.retain(|fixture| !tally::STANDS.contains(&fixture.id.as_str()));
    stalls
}

fn on_the_terraces() -> Vec<Fixture> {
    let mut stalls = in_the_level_city();
    arrange(&mut stalls);
    stalls
}

/// The corners, the sides and the middle of what stops a body at a stall.
fn footprint(stall: &Fixture) -> impl Iterator<Item = [f64; 2]> {
    let [x, z] = stall.position.map(f64::from);
    let [long, wide] = stall.size.map(|size| f64::from(size) * 0.5);
    let (sin, cos) = f64::from(stall.angle_deg).to_radians().sin_cos();
    let half = [
        cos.abs() * long + sin.abs() * wide,
        sin.abs() * long + cos.abs() * wide,
    ];
    let shares = [-1., 0., 1.];
    let across = shares.into_iter().flat_map(move |i| shares.map(|j| [i, j]));
    across.map(move |[i, j]| [x + i * half[0], z + j * half[1]])
}

/// The stalls that stand straight before the foot of a flight or behind its head.
fn before_a_stair(stalls: &[Fixture]) -> Vec<&str> {
    let before = |stair: &Stair, p: [f64; 2]| {
        let [along, side] = stair.local(p);
        let within = |[left, right]: [f64; 2]| left < side && side < right;
        let past = along - stair.length();
        let foot = -ROOM_M < along && along < 0. && within(stair.sides[0]);
        foot || 0. < past && past < ROOM_M && within(stair.sides[1])
    };
    let in_the_way = |stall: &&Fixture| {
        let mut flights = stairs().iter().filter(|stair| stair.steps > 0);
        flights.any(|stair| footprint(stall).any(|p| before(stair, p)))
    };
    let found = stalls.iter().filter(in_the_way);
    found.map(|stall| stall.id.as_str()).collect()
}

#[test]
fn no_stall_stands_before_a_stair_of_the_terraced_city() {
    // Control: where the level city has it, one does.
    assert_eq!(before_a_stair(&in_the_level_city()), ["wick_fixture_07"]);
    assert!(before_a_stair(&on_the_terraces()).is_empty());
}

/// The street graph is made by a script that has the places from here.
#[test]
fn nobody_walks_through_a_stall_of_the_terraced_city() {
    let nav = NavData::terraced().unwrap();
    for (before, stall) in in_the_level_city().iter().zip(&on_the_terraces()) {
        let open = |[x, z]: [f64; 2]| nav.is_walkable(x, z);
        assert!(!footprint(stall).any(open), "{} is open", stall.id);
        if before.position != stall.position {
            let [x, z] = before.position.map(f64::from);
            assert!(open([x, z]), "{} is still shut where it was", stall.id);
        }
    }
}
