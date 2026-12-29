//! Those who stand together by the street ([`ResidentPatch::is_company`]) have no free place among
//! them, so none of them ever took a step, and the same people stood there from morning to
//! evening. Now one of them goes off now and then to a neighbour's house, and that neighbour comes
//! and stands in for them until they change back.
//!
//! [`ResidentPatch::is_company`]: crate::nav::residents::ResidentPatch::is_company
use super::{
    visits::{around, free_spot, is_wet, set_out},
    *,
};
use std::ops::RangeInclusive;

/// They change places between these hours, so that all are back before the evening.
const HOURS: std::ops::Range<f64> = 7.5..14.5;
/// How readily they do, each time they have stood a while. Only one of a company is off at a time.
const OFTEN: f64 = 0.35;
/// How far off the neighbours live, over the streets, and how many of them each company knows.
const NEAR_M: RangeInclusive<f64> = 15.0..=160.0;
const NEIGHBOURS: usize = 6;
/// So long a neighbour waits for the place to be free, in seconds. It takes the other two steps.
const CALLED_S: f64 = 20.0;

/// The neighbours of each company, who can stand in for one of them.
pub(super) fn neighbours(
    nav: &NavData,
    people: &BTreeMap<ActorId, Resident>,
) -> BTreeMap<usize, Vec<ActorId>> {
    let patches = &nav.resident_places().patches;
    let companies: BTreeSet<usize> = people
        .values()
        .map(|r| r.patch)
        .filter(|&patch| patches[patch].is_company())
        .collect();
    let known = |company: usize| {
        let streets = around(nav, patches[company].graph_node, *NEAR_M.end());
        let lot = |id: &ActorId| hash01("resident_neighbour", id, company as u64);
        let mut near: Vec<&ActorId> = people
            .iter()
            .filter(|(_, r)| {
                let patch = &patches[r.patch];
                !patch.is_company() && NEAR_M.contains(&streets[patch.graph_node])
            })
            .map(|(id, _)| id)
            .collect();
        near.sort_by(|a, b| lot(a).total_cmp(&lot(b)));
        near.truncate(NEIGHBOURS);
        near.into_iter().cloned().collect()
    };
    companies
        .into_iter()
        .map(|company| (company, known(company)))
        .collect()
}

/// One of a company goes off to the house of a neighbour, and calls them to stand in.
#[allow(clippy::too_many_arguments)]
pub(super) fn change_places(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    people: &mut Residents,
    id: &ActorId,
    r: &mut Resident,
    time: WorldTime,
    now: f64,
    held: &BTreeSet<ActorId>,
) -> bool {
    let Some(known) = people.neighbours.get(&r.patch) else {
        return false;
    };
    let others = || people.people.values();
    if !HOURS.contains(&(time.fraction * 24.0))
        || hash01("resident_turn", id, r.epoch) >= OFTEN
        // All the others are at their places.
        || others().any(|other| {
            other.patch == r.patch && (other.visit.is_some() || other.spot.is_none())
        })
        || others().any(|other| other.called.is_some_and(|(patch, _)| patch == r.patch))
        || is_wet(world, id)
    {
        return false;
    }
    let ready = |who: &ActorId| {
        let other = people.people.get(who)?;
        let actor = world.characters.get(who)?;
        let idle = other.phase == ResidentPhase::Lingering
            && other.spot.is_some()
            && other.called.is_none()
            && !held.contains(who)
            && !retiring(who, time)
            && world.is_present(who)
            && !actor.is_walking()
            && actor.state.intent.is_none()
            && !world.custody.holds(who)
            && !world.custody.is_escorting(who);
        // Beside their own place, which is free only when they have gone.
        let turn = r.epoch as usize;
        let spot = idle.then(|| free_spot(world, nav, people, id, other.patch, turn))??;
        Some((who.clone(), (other.patch, spot)))
    };
    let first = r.epoch as usize;
    let Some((neighbour, place)) = (0..known.len())
        .map(|n| &known[(first + n) % known.len()])
        .find_map(ready)
    else {
        return false;
    };
    if !set_out(round, world, nav, people, id, r, place) {
        return false;
    }
    let neighbour = people.people.get_mut(&neighbour).unwrap();
    neighbour.called = Some((r.patch, now + CALLED_S));
    true
}

/// Whoever was called goes there as soon as the place is free.
pub(super) fn answer(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    people: &mut Residents,
    id: &ActorId,
    r: &mut Resident,
    now: f64,
) -> bool {
    let Some((company, until)) = r.called else {
        return false;
    };
    if now >= until || r.retiring || is_wet(world, id) {
        r.called = None;
        return false;
    }
    let Some(spot) = free_spot(world, nav, people, id, company, 0) else {
        return false;
    };
    r.called = None;
    set_out(round, world, nav, people, id, r, (company, spot))
}

/// One of a company was stopped on the way, and somebody still stands in for them. They wait at
/// the house of a neighbour, and not in the middle of the street.
pub(super) fn wait_near(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    people: &mut Residents,
    id: &ActorId,
    r: &mut Resident,
) -> bool {
    let claims = people.reservations.claims(id);
    if claims.is_some_and(|claims| claims.occupied.is_some()) {
        // They have a place there already.
        return false;
    }
    let known = people.neighbours.get(&r.patch).into_iter().flatten();
    let place = known
        .filter_map(|who| people.people.get(who))
        .find_map(|r| {
            let spot = free_spot(world, nav, people, id, r.patch, 0)?;
            Some((r.patch, spot))
        });
    place.is_some_and(|place| set_out(round, world, nav, people, id, r, place))
}

#[cfg(test)]
mod tests;
