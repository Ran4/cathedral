//! A few of the residents go on an errand between the bells: over one of the streets where nobody
//! came by, to a door on the other side of it, where they stand a while, and home again. They
//! borrow a free place there, so nobody stands in anybody
//! (`features/implemented/arenden_mellan_klockorna.md`).
use super::*;
use std::{cmp::Reverse, collections::BinaryHeap, ops::RangeInclusive};

/// So many of them go, though never more than one in ten, and so many are out at a time.
const CALLERS: usize = 100;
const OUT: usize = 48;
/// The middles of the ways that were still empty in build 52, and how many go over each: the great
/// stair, its foot, the alley from the Gradine to Fabric Way, the way to the Ilvane anchorhold, and
/// from there to the Bellstand. Then those that were in build 53: the Cut north of the Tally Bridge,
/// and its end by the ropewalk. Fabric Way itself and the Gradine have their companies. Last the
/// lane inside the Wool Gate, between the wall and the pack saddles.
const STREETS: [([f64; 2], usize); 8] = [
    ([0.1, 157.0], 22),
    ([-8.4, 205.9], 8),
    ([62.9, 127.4], 12),
    ([149.0, -23.0], 24),
    ([80.1, -146.6], 8),
    ([-216.4, 115.6], 8),
    ([-215.6, 171.1], 12),
    ([20.9, 334.4], 6),
];
/// How far they live from there, and how far they go on from there, over the streets.
const FROM_M: RangeInclusive<f64> = 10.0..=160.0;
const BEYOND_M: RangeInclusive<f64> = 10.0..=100.0;
/// A way that is this much shorter does not go over the street.
const ROUND_M: f64 = 4.0;
/// So many doors each of them knows.
const DOORS: usize = 4;
/// They set out between these hours. The longest errand takes two hours and a quarter, so nobody
/// is out when the evening comes.
const HOURS: [[f64; 2]; 2] = [[8.0, 11.5], [12.5, 15.5]];
/// How readily they do.
const OFTEN: f64 = 0.7;
/// Seconds that they stand at the door.
const STAY: [f64; 2] = [20.0, 60.0];
/// And whoever stands in for one of a company ([`turns`]): an hour to a little over two.
const STAND_IN: [f64; 2] = [150.0, 330.0];
/// Nobody stands at another's place after this hour.
pub(super) const HOME_BY: f64 = 17.0;
/// How soon they look again when there is no room at home, in seconds.
pub(super) const LOOK_AGAIN_S: f64 = 5.0;
/// They walk as fast as ever when the clock runs fast, and would come home in the middle of the
/// night. So nobody sets out unless a day takes at least so many seconds.
pub(super) const LONG_DAY_S: f64 = 3_000.0;

/// Where one is going, or stands.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct Visit {
    patch: usize,
    spot: usize,
    /// Since they came: when they go home.
    until: Option<f64>,
}

impl Visit {
    /// It rains, or it is evening, as it soon is when the clock runs fast: they stand there no
    /// longer.
    pub(super) fn end(&mut self, now: f64) {
        self.until = self.until.map(|until| until.min(now));
    }
}

/// How far it is over the streets to every node within `far` metres of `from`, and infinitely far
/// to all the others.
pub(super) fn around(nav: &NavData, from: usize, far: f64) -> Vec<f64> {
    let mut found = vec![f64::INFINITY; nav.node_count()];
    // Millimetres, so that they can be sorted.
    let mut next = BinaryHeap::from([Reverse((0_u64, from))]);
    while let Some(Reverse((way, node))) = next.pop() {
        if found[node].is_finite() {
            continue;
        }
        found[node] = way as f64 / 1000.0;
        for link in &nav.adjacency()[node] {
            let way = way + (link.cost * 1000.0) as u64;
            if way as f64 <= far * 1000.0 && found[link.to].is_infinite() {
                next.push(Reverse((way, link.to)));
            }
        }
    }
    found
}

/// The node of a street nearest to this place, and not the end of a path to a door.
fn on_the_street(nav: &NavData, [x, z]: [f64; 2]) -> Option<usize> {
    let far = |node: usize| nav.node_point(node).distance(Vec3::new(x, WALK_Y, z));
    (0..nav.node_count())
        .filter(|&node| nav.adjacency()[node].len() > 1)
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))
}

/// Which patches have a place more than residents. Nobody goes to any other, and so there is always
/// room at home for whoever comes back: two who stood at each other's could wait for good. A
/// company has never room.
pub(super) fn has_room(nav: &NavData, people: &BTreeMap<ActorId, Resident>) -> Vec<bool> {
    let patches = &nav.resident_places().patches;
    let mut left: Vec<usize> = patches.iter().map(|patch| patch.spots.len()).collect();
    for r in people.values() {
        left[r.patch] = left[r.patch].saturating_sub(1);
    }
    let room = patches.iter().zip(left);
    room.map(|(patch, left)| left > 0 && !patch.is_company())
        .collect()
}

/// Who goes, and to which patches. The shortest way from their home to each of those doors leads
/// over the middle of one of the streets.
pub(super) fn callers(
    nav: &NavData,
    people: &BTreeMap<ActorId, Resident>,
) -> BTreeMap<ActorId, Vec<usize>> {
    let patches = &nav.resident_places().patches;
    let most = CALLERS.min(people.len() / 10);
    if most == 0 {
        return BTreeMap::new();
    }
    let room = has_room(nav, people);
    let mut callers: BTreeMap<ActorId, Vec<usize>> = BTreeMap::new();
    let mut asked = 0;
    for (street, share) in STREETS {
        // What one street has too few for the next ones get, but none gets more than twice its own.
        asked += share;
        let share = (asked * most / CALLERS).min(callers.len() + 2 * share);
        let Some(middle) = on_the_street(nav, street) else {
            continue;
        };
        let streets = around(nav, middle, *FROM_M.end());
        let far = |patch: usize, reach: RangeInclusive<f64>| {
            let far = streets[patches[patch].graph_node];
            reach.contains(&far).then_some(far)
        };
        let doors: Vec<(usize, f64)> = (0..patches.len())
            .filter(|&patch| room[patch])
            .filter_map(|patch| Some((patch, far(patch, BEYOND_M)?)))
            .collect();
        let mut near: Vec<(&ActorId, usize, f64)> = people
            .iter()
            .filter(|(id, r)| !patches[r.patch].is_company() && !callers.contains_key(*id))
            .filter_map(|(id, r)| Some((id, r.patch, far(r.patch, FROM_M)?)))
            .collect();
        let lot = |id: &ActorId| hash01("resident_caller", id, 0);
        near.sort_by(|a, b| lot(a.0).total_cmp(&lot(b.0)));
        for (id, home, here) in near {
            if callers.len() >= share {
                break;
            }
            let ways = around(nav, patches[home].graph_node, here + *BEYOND_M.end());
            let over: Vec<usize> = doors
                .iter()
                .filter(|(door, there)| {
                    let way = ways[patches[*door].graph_node];
                    way.is_finite() && way >= here + there - ROUND_M
                })
                .map(|(door, _)| *door)
                .collect();
            if over.is_empty() {
                continue;
            }
            let first = (hash01("resident_door", id, 0) * over.len() as f64) as usize;
            let known = (0..DOORS).map(|n| over[(first + n * over.len() / DOORS) % over.len()]);
            callers.insert(id.clone(), known.collect());
        }
    }
    callers
}

/// The first free place of `patch`, from the `turn`th on.
pub(super) fn free_spot(
    world: &World,
    nav: &NavData,
    people: &Residents,
    id: &ActorId,
    patch: usize,
    turn: usize,
) -> Option<usize> {
    let spots = &nav.resident_places().patches[patch].spots;
    (0..spots.len())
        .map(|n| (turn + n) % spots.len())
        .find(|&spot| {
            people.reservations.is_available(&spots[spot].id)
                && clear_destination(world, id, &spots[spot])
        })
}

/// Sets out, if it is the hour for it, it does not rain, and a place at the door is free.
pub(super) fn leave(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    people: &mut Residents,
    id: &ActorId,
    r: &mut Resident,
    time: WorldTime,
) -> bool {
    let Some(known) = people.callers.get(id) else {
        return false;
    };
    let hour = time.fraction * 24.0;
    let patches = &nav.resident_places().patches;
    let errand = |other: &Resident| {
        let visit = other.visit.map(|visit| [visit.patch, other.patch]);
        visit.is_some_and(|ends| ends.iter().all(|&patch| !patches[patch].is_company()))
    };
    if !HOURS.iter().any(|[from, to]| (*from..*to).contains(&hour))
        || time.weekday == Weekday::Bellday
        || hash01("resident_errand", id, r.epoch) >= OFTEN
        || people.people.values().filter(|other| errand(other)).count() >= OUT
        || is_wet(world, id)
    {
        return false;
    }
    let turn = r.epoch as usize;
    let patch = known[turn % known.len()];
    let Some(spot) = free_spot(world, nav, people, id, patch, turn) else {
        return false;
    };
    set_out(round, world, nav, people, id, r, (patch, spot))
}

/// Whether they would rather be under a roof.
pub(super) fn is_wet(world: &World, id: &ActorId) -> bool {
    weather_shelter_threshold(&world.characters[id], id, world.current_weather).is_some()
}

/// Goes to a free place of another patch.
pub(super) fn set_out(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    people: &mut Residents,
    id: &ActorId,
    r: &mut Resident,
    (patch, spot): (usize, usize),
) -> bool {
    let place = &nav.resident_places().patches[patch].spots[spot];
    let from = world.characters[id].position_m();
    let to = place.position();
    let Some(route) = nav.connected_route(from, to, lane_fraction(id)) else {
        return false;
    };
    if !people.reservations.reserve_destination(id, &place.id) {
        return false;
    }
    let actor = world.characters.get_mut(id).unwrap();
    let gait = actor.state.movement.as_ref().map_or(0.0, |m| m.gait_phase);
    actor.state.movement = Some(route.into_movement(gait));
    let person = round.people.get_mut(id).unwrap();
    person.phase = Phase::Travelling;
    person.travel_target = Some(to);
    person.travel_for_intent = false;
    person.motion_cause = motion::MotionCause::Domestic;
    r.visit = Some(Visit {
        patch,
        spot,
        until: None,
    });
    r.phase = ResidentPhase::Visiting;
    true
}

/// The rest of the errand: the walk there, the while at the door, and the walk home. False when
/// they are not on one, or could not go home yet.
pub(super) fn go_on(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    people: &mut Residents,
    id: &ActorId,
    r: &mut Resident,
    now: f64,
) -> bool {
    let Some(visit) = r.visit else {
        return false;
    };
    if world.characters[id].is_walking() {
        return true;
    }
    let here = world.characters[id].position_m();
    match visit.until {
        None if people.reservations.settle(id, here) => {
            stop_owned(round, world, people, id, r);
            let patch = &nav.resident_places().patches[visit.patch];
            let place = &patch.spots[visit.spot];
            people.turning.insert(id.clone(), place.facing_yaw);
            let [least, most] = if patch.is_company() { STAND_IN } else { STAY };
            let stay = least + hash01("resident_stay", id, r.epoch) * (most - least);
            r.visit = Some(Visit {
                until: Some(now + stay),
                ..visit
            });
            return true;
        }
        Some(until) if now < until => return true,
        // Somebody stands at home in their place, and they stay where they are until it is free.
        Some(_) if free_spot(world, nav, people, id, r.patch, 0).is_none() => {
            r.visit = Some(Visit {
                until: Some(now + LOOK_AGAIN_S),
                ..visit
            });
            return true;
        }
        _ => {}
    }
    stop_owned(round, world, people, id, r);
    r.spot = None;
    settle(r, id, now);
    let (first, own) = (
        r.preferred_spot,
        nav.resident_places().patches[r.patch].spots.len(),
    );
    (0..own)
        .map(|n| (first + n) % own)
        .any(|spot| start_move(round, world, nav, people, id, r, spot, false))
}

#[cfg(test)]
mod tests;
