//! Read-only projection of the two night routines for the street renderer.
//! No new presence, path, clock or saved state. A household still hears a
//! caller from the exact position at which the round left each member.

use super::*;
use residents::ResidentPhase;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeRest {
    /// Settled within the same doorstep radius the ladder uses.
    AtDoor,
    /// The reserved outdoor proxy. The index selects the baked home path.
    Frontage { patch: usize },
    /// A pause within an existing rest. Never admits a new arrival.
    Continuing,
}

impl Round {
    pub fn home_rest(&self, world: &World, id: &ActorId) -> Option<HomeRest> {
        let person = self.people.get(id)?;
        let home = person.home?;
        let time = world.current_time?;
        let actor = world.characters.get(id)?;
        let nav = world.nav.as_deref()?;
        let resident = self.residents.people.get(id);
        if let Some(resident) = resident {
            if !matches!(
                resident.phase,
                ResidentPhase::Resting | ResidentPhase::Interrupted
            ) {
                return None;
            }
        } else {
            if person.phase == Phase::Travelling && person.travel_for_intent {
                return None;
            }
            if person.under_curfew(time) {
                // In particular, Gile sleeps in his Bellfoot lodging.
                if hangman::lodging(id, person, time).is_some() {
                    return None;
                }
            } else {
                // The *current* leg includes weekday edits, drinking at the
                // Ox and rerolled evenings. Grigor's noon break is at home too.
                let leg = round_leg(person, time)?;
                if !leg.is_home || leg.doing != Arrival::Sleep || leg.at != home {
                    return None;
                }
            }
        }
        if !world.is_present(id)
            || actor.state.leaving_city
            || actor.state.intent.is_some()
            || !matches!(person.phase, Phase::Idle | Phase::Travelling)
            || person.food.is_some()
            || self.market_errands.contains_key(id)
            || self.weather_shelter_intents.contains_key(id)
            || self.lamp_targets.contains_key(id)
            || world.custody.holds(id)
            || world.custody.is_escorting(id)
            || crate::orders::lead_point(world, id).is_some()
            || things::examining(world, id)
            || things::errand_live(world, id, time.game_days()).is_some()
            || world.places.home_of(id)?.point != home
        {
            return None;
        }
        let position = actor.position_m();
        if let Some(r) = resident {
            let patch = nav.resident_places().patches.get(r.patch)?;
            let door = nav.door(patch.home_building.as_deref()?)?;
            let spot = patch.spots.get(r.spot?)?;
            if actor.is_walking()
                || !spot.contains(position)
                || self.residents.reservations.owner(&spot.id) != Some(id)
                || nav.node_point(door.node) != home
            {
                return None;
            }
            return match r.phase {
                ResidentPhase::Resting
                    if actor.state.resident.as_ref()?.resting_at_household_frontage =>
                {
                    Some(HomeRest::Frontage { patch: r.patch })
                }
                // Answering from the same held spot interrupts the routine.
                ResidentPhase::Interrupted if r.retiring && residents::retiring(id, time) => {
                    Some(HomeRest::Continuing)
                }
                _ => None,
            };
        }
        if !actor.is_walking()
            && (person.phase == Phase::Idle || person.travel_target == Some(home))
            && at_post(nav, position, home, HOME_ARRIVE_RADIUS_M)
        {
            return Some(HomeRest::AtDoor);
        }
        // A sleep leg still runs the idle wander rung until curfew. A
        // wander and its recall are not an errand out into the street.
        (person.motion_cause == motion::MotionCause::Wander
            || (person.motion_cause == motion::MotionCause::Domestic
                && person.travel_target == Some(home)))
        .then_some(HomeRest::Continuing)
    }
}
