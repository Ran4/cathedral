//! An opt-in ground plan refines a social shelter without changing its
//! polygon, route node, capacity or saved slot numbers. Path tests run when
//! choosing or issuing a walk, not while waiting for the rain to finish.

use super::*;
use crate::{
    AVOID_PERSONAL_RADIUS_M,
    weather::{WaitingGround, WaitingLeg},
};

fn point([x, z]: [f64; 2]) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

fn clear(ground: &WaitingGround, nav: &NavData, a: Vec3, b: Vec3) -> bool {
    (ground.clear)(a, b, nav.grid().agent_radius_m) && nav.segment_walkable_exact(a, b)
}

fn via(ground: &WaitingGround, nav: &NavData, a: Vec3, b: Vec3) -> Option<Vec3> {
    ground
        .aisle_xz
        .iter()
        .copied()
        .map(point)
        .filter(|&p| clear(ground, nav, a, p) && clear(ground, nav, p, b))
        .min_by(|p, q| (p.distance(a) + p.distance(b)).total_cmp(&(q.distance(a) + q.distance(b))))
}

// Leave a little room for the last step. Check the centre and the
// shoulders of the actual body too, including when restoring an old walk.
pub(super) fn standing(ground: &WaitingGround, p: Vec3, settled: bool) -> bool {
    (ground.covered)(p) && (ground.standing_room)(p, if settled { 0.35 } else { 0.45 })
}

/// Check the way back as well. A valid public door can be reached with at
/// most one turn, even when the nearest street node lies across a wall.
pub(super) fn usable(ground: &WaitingGround, nav: &NavData, target: Vec3) -> bool {
    standing(ground, target, false)
        && nav.is_walkable(target.x, target.z)
        && (ground.clear)(target, target, nav.grid().agent_radius_m)
        && ground.entry_nodes.iter().any(|&n| {
            if n >= nav.node_count() {
                return false;
            }
            let start = nav.node_point(n);
            clear(ground, nav, start, target) || via(ground, nav, start, target).is_some()
        })
}

/// Refine the connector to the waiting row and keep the street route.
/// Retain the prop sweep for all approaches, including older return legs.
pub(super) fn guide(
    ground: &WaitingGround,
    nav: &NavData,
    from: Vec3,
    path: &mut Vec<Vec3>,
    leg: WaitingLeg,
) -> bool {
    if let Some(lead) = ground.lead
        && !lead(nav, from, path, leg)
    {
        return false;
    }
    let mut a = from;
    let mut i = 0;
    while i < path.len() {
        let b = path[i];
        if !planar_close(a, b) && !(ground.clear)(a, b, nav.grid().agent_radius_m) {
            let Some(turn) = via(ground, nav, a, b) else {
                return false;
            };
            path.insert(i, turn);
            i += 1;
        }
        i += 1;
        a = b;
    }
    true
}

pub(super) fn departure(world: &World, from: Vec3) -> Option<&'static WaitingGround> {
    world
        .shelters
        .shelters()
        .iter()
        .enumerate()
        .find_map(|(i, s)| {
            world
                .shelters
                .waiting_ground(i)
                .filter(|_| s.contains(from))
        })
}

pub(super) struct Space {
    present_or_bound: usize,
    positions: Vec<Vec3>,
}

impl Space {
    pub(super) fn at(
        round: &Round,
        residents: &residents::Residents,
        world: &World,
        index: usize,
        actor: &ActorId,
    ) -> Self {
        let shelter = &world.shelters.shelters()[index];
        let ground = world.shelters.waiting_ground(index).expect("refined floor");
        let mut positions = Vec::new();
        let mut occupants = BTreeSet::new();
        for (who, c) in &world.characters {
            if who == actor || !world.is_present(who) {
                continue;
            }
            let at = c.position_m();
            if shelter.contains(at) && (ground.covered)(at) {
                occupants.insert(who);
            }
            positions.push(at);
        }
        for (who, i) in round
            .weather_shelter_intents
            .iter()
            .map(|(who, i)| (who, *i))
            .chain(residents::weather_claims(residents))
        {
            if who != actor && i.shelter == index && world.is_present(who) {
                occupants.insert(who);
                positions.push(i.target);
            }
        }
        Self {
            present_or_bound: occupants.len(),
            positions,
        }
    }

    pub(super) fn accepts(&self, capacity: usize, p: Vec3) -> bool {
        self.present_or_bound < capacity
            && self
                .positions
                .iter()
                .all(|other| other.distance_squared(p) >= AVOID_PERSONAL_RADIUS_M.powi(2))
    }
}

/// Old saves can contain a valid destination reached through an old prop.
/// Inspect the next leg once it enters the passage. Look for an aisle only
/// if the sweep actually fails, keeping the goal and its original deadline.
pub(super) fn check_walk(
    ground: &WaitingGround,
    nav: &NavData,
    walker: &mut crate::Character,
) -> bool {
    let a = walker.position_m();
    let Some(walk) = walker.state.movement.as_mut() else {
        return true;
    };
    if let Some(lead) = ground.lead
        && !lead(nav, a, &mut walk.path, WaitingLeg::Resuming)
    {
        return false;
    }
    let Some(&next) = walk.path.first() else {
        return true;
    };
    planar_close(a, next)
        || (ground.clear)(a, next, nav.grid().agent_radius_m)
        || guide(ground, nav, a, &mut walk.path, WaitingLeg::Arriving)
}

pub(super) fn candidate(
    round: &Round,
    world: &World,
    nav: &NavData,
    id: &ActorId,
    index: usize,
) -> Option<Vec3> {
    let s = &world.shelters.shelters()[index];
    let ground = world.shelters.waiting_ground(index)?;
    let free = Space::at(round, &round.residents, world, index, id);
    if free.present_or_bound >= s.capacity {
        return None;
    }
    let accept = |p: Vec3| s.contains(p) && free.accepts(s.capacity, p) && usable(ground, nav, p);
    // Keep the existing actor-specific order. The last two fallbacks
    // (centre and node) undergo the very same checks as each angular try.
    spread_if(nav, s, id, index, accept).or_else(|| {
        nav.resident_places()
            .shelter_spots
            .iter()
            .filter(|spot| spot.shelter == s.id)
            .filter(|spot| round.residents.reservations.owner(&spot.spot.id).is_none())
            .map(|spot| spot.spot.position())
            .chain(ground.alternate_xz.iter().copied().map(point))
            .find(|&p| accept(p))
    })
}

fn priority(world: &World, id: &ActorId, intent: WeatherShelterIntent) -> bool {
    world.characters.get(id).is_some_and(|c| {
        !c.is_walking()
            && c.position_m().distance(intent.target) <= crate::nav::residents::SPOT_ARRIVAL_M
    })
}

/// Reconsider a stale claim during rain only. In particular a saved dry
/// interval must finish its old release timer without dispatching anyone.
pub(super) fn review(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    now: f64,
    held: &BTreeSet<ActorId>,
) {
    let rain = world
        .current_weather
        .unwrap_or(WeatherSample::CLEAR)
        .precipitation;
    if rain <= 0. || round.weather_shelter_intents.is_empty() {
        return;
    }
    let mut claims: Vec<_> = round
        .weather_shelter_intents
        .iter()
        .filter_map(|(id, &w)| {
            let ground = world.shelters.waiting_ground(w.shelter)?;
            let person = round.people.get(id)?;
            let owns_walk = person.phase == Phase::Travelling
                && person.travel_target == Some(w.target)
                && !person.travel_for_intent
                && person.motion_cause == motion::MotionCause::Weather;
            let protected = rain + f64::EPSILON < w.release_threshold
                || held.contains(id)
                || world.custody.holds(id)
                || world.custody.is_escorting(id)
                || (!owns_walk
                    && (person.phase != Phase::Idle || world.characters[id].is_walking()));
            Some((
                (!protected, !priority(world, id, w)),
                id,
                w,
                ground,
                owns_walk,
            ))
        })
        .collect();
    if claims.is_empty() {
        return;
    }
    // An arrived holder has first choice. Stable actor order breaks a tie
    // between two old overlapping reservations, without nudging a bystander.
    claims.sort_by_key(|row| row.0);
    let mut kept: Vec<Vec3> = residents::weather_claims(&round.residents)
        .filter(|(_, r)| world.shelters.waiting_ground(r.shelter).is_some())
        .map(|(_, r)| r.target)
        .collect();
    let mut retry = Vec::new();
    for ((can_change, incoming), id, intent, ground, owns_walk) in claims {
        let p = intent.target;
        let at = world.characters[id].position_m();
        let safe = |q, settled| {
            standing(ground, q, settled)
                && (ground.clear)(q, q, nav.grid().agent_radius_m)
                && kept
                    .iter()
                    .all(|other| other.distance_squared(q) >= AVOID_PERSONAL_RADIUS_M.powi(2))
        };
        if !can_change
            || (safe(p, false)
                && (incoming || safe(at, true))
                && (!owns_walk || check_walk(ground, nav, world.characters.get_mut(id).unwrap())))
        {
            kept.push(p);
            if !incoming && !planar_close(at, p) {
                kept.push(at);
            }
        } else {
            retry.push((id.clone(), intent, owns_walk));
        }
    }
    for (id, old, ours) in retry {
        let replacement = candidate(round, world, nav, &id, old.shelter);
        if let Some(target) = replacement {
            round
                .weather_shelter_intents
                .insert(id.clone(), WeatherShelterIntent { target, ..old });
        } else {
            round.weather_shelter_intents.remove(&id);
        }
        let person = round.people.get_mut(&id).unwrap();
        if ours {
            world.characters.get_mut(&id).unwrap().state.movement = None;
            person.phase = Phase::Idle;
            person.travel_target = None;
        }
        person.next_decision = person.next_decision.min(now);
    }
}
