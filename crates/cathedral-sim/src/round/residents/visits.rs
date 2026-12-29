//! A few of the residents go on an errand between the bells: over one of the streets where nobody
//! came by, to a door on the other side of it, where they stand a while, and home again. They
//! borrow a free place there, so nobody stands in anybody
//! (`features/arenden_mellan_klockorna.md`).
use super::*;
use std::ops::RangeInclusive;

/// So many of them go, though never more than one in ten, and so many are out at a time.
const CALLERS: usize = 80;
const OUT: usize = 20;
/// The middles of the ways where few came by: the great stair, the Gradine, Fabric Way, and from
/// there past the Ilvane anchorhold to the back of the cathedral.
const STREETS: [[f64; 2]; 9] = [
    [0.1, 165.0],
    [26.0, 128.0],
    [80.0, 85.0],
    [123.0, 70.0],
    [176.0, 80.0],
    [195.0, 18.0],
    [158.0, -14.0],
    [129.5, -120.5],
    [90.0, -142.0],
];
/// How far they live from there, and how far they go on from there, over the streets.
const FROM_M: RangeInclusive<f64> = 10.0..=130.0;
const BEYOND_M: RangeInclusive<f64> = 10.0..=80.0;
/// A way that is this much shorter does not go over the street.
const ROUND_M: f64 = 4.0;
/// So many doors each of them knows.
const DOORS: usize = 4;
/// They set out between these hours. The longest errand takes an hour and three quarters, so
/// nobody is out when the evening comes.
const HOURS: [[f64; 2]; 2] = [[9.0, 10.5], [13.0, 16.0]];
/// Seconds that they stand at the door.
const STAY: [f64; 2] = [20.0, 60.0];

/// Where one is going, or stands.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct Visit {
    patch: usize,
    spot: usize,
    /// Since they came: when they go home.
    until: Option<f64>,
}

impl Visit {
    /// It is evening, as it soon is when the clock runs fast: they stand there no longer.
    pub(super) fn end(&mut self, now: f64) {
        self.until = self.until.map(|until| until.min(now));
    }
}

/// How far it is over the streets to every node within `far` metres of `from`.
fn around(nav: &NavData, from: usize, far: f64) -> BTreeMap<usize, f64> {
    let mut found = BTreeMap::new();
    // Millimetres, so that they can be sorted.
    let mut next = BTreeSet::from([(0_u64, from)]);
    while let Some((way, node)) = next.pop_first() {
        if found.contains_key(&node) {
            continue;
        }
        found.insert(node, way as f64 / 1000.0);
        for link in &nav.adjacency()[node] {
            let step = nav.node_point(node).distance(nav.node_point(link.to));
            let way = way + (step * 1000.0) as u64;
            if way as f64 <= far * 1000.0 && !found.contains_key(&link.to) {
                next.insert((way, link.to));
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
    let mut callers: BTreeMap<ActorId, Vec<usize>> = BTreeMap::new();
    for (nth, street) in STREETS.into_iter().enumerate() {
        let Some(middle) = on_the_street(nav, street) else {
            continue;
        };
        let streets = around(nav, middle, *FROM_M.end());
        let far = |patch: usize, reach: RangeInclusive<f64>| {
            let far = *streets.get(&patches[patch].graph_node)?;
            reach.contains(&far).then_some(far)
        };
        // Those who stand together stay together, and there is never room for one more.
        let doors: Vec<(usize, f64)> = (0..patches.len())
            .filter(|&patch| !patches[patch].is_company())
            .filter_map(|patch| Some((patch, far(patch, BEYOND_M)?)))
            .collect();
        let mut near: Vec<(&ActorId, usize, f64)> = people
            .iter()
            .filter(|(id, r)| !patches[r.patch].is_company() && !callers.contains_key(*id))
            .filter_map(|(id, r)| Some((id, r.patch, far(r.patch, FROM_M)?)))
            .collect();
        let lot = |id: &ActorId| hash01("resident_caller", id, 0);
        near.sort_by(|a, b| lot(a.0).total_cmp(&lot(b.0)));
        // What one street has too few for the next ones get, but none gets more than twice its own.
        let fair = most.div_ceil(STREETS.len());
        let share = (most * (nth + 1) / STREETS.len()).min(callers.len() + 2 * fair);
        for (id, home, here) in near {
            if callers.len() >= share {
                break;
            }
            let ways = around(nav, patches[home].graph_node, here + *BEYOND_M.end());
            let over: Vec<usize> = doors
                .iter()
                .filter(|(door, there)| {
                    let way = ways.get(&patches[*door].graph_node);
                    way.is_some_and(|way| *way >= here + there - ROUND_M)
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
    if !HOURS.iter().any(|[from, to]| (*from..*to).contains(&hour))
        || time.weekday == Weekday::Bellday
        || hash01("resident_errand", id, r.epoch) >= 0.5
        || people.people.values().filter(|r| r.visit.is_some()).count() >= OUT
        || weather_shelter_threshold(&world.characters[id], id, world.current_weather).is_some()
    {
        return false;
    }
    let turn = r.epoch as usize;
    let patch = known[turn % known.len()];
    let spots = &nav.resident_places().patches[patch].spots;
    let free = (0..spots.len())
        .map(|n| (turn + n) % spots.len())
        .find(|&spot| {
            people.reservations.is_available(&spots[spot].id)
                && clear_destination(world, id, &spots[spot])
        });
    let Some(spot) = free else {
        return false;
    };
    let from = world.characters[id].position_m();
    let to = spots[spot].position();
    let Some(route) = nav.connected_route(from, to, lane_fraction(id)) else {
        return false;
    };
    if !people.reservations.reserve_destination(id, &spots[spot].id) {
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
            let place = &nav.resident_places().patches[visit.patch].spots[visit.spot];
            people.turning.insert(id.clone(), place.facing_yaw);
            let stay = STAY[0] + hash01("resident_stay", id, r.epoch) * (STAY[1] - STAY[0]);
            r.visit = Some(Visit {
                until: Some(now + stay),
                ..visit
            });
            return true;
        }
        Some(until) if now < until => return true,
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
