//! At Lamplight the Bell and Ladle's customers leave Gile room.
//! The two places are his. Everyone else keeps their own post.
use super::*;
use crate::custody::pillory;
use std::f64::consts::TAU;

pub const GILE: &str = "hgiha";
const SQUARE: &str = "The Bellstand";
const RADIUS: f64 = 3.0;
// Outside the west edge of the hearth-room. The counter, including
// the place where customers queue, is over five metres from both.
const PLACES: [Vec3; 2] = [
    Vec3::new(26.375, WALK_Y, -177.375),
    Vec3::new(26.375, WALK_Y, -179.875),
];

/// His bed, on the straw under the stair of the watch, against the low wall by the mouth of the porch
/// (`scripts/bellstand/porch.py`). The street node of Bellfoot Passage lies before the arch to the
/// square, where everybody goes through.
pub const BED: Vec3 = Vec3::new(39.2, WALK_Y, -165.4);
/// Three metres from it, where anybody else would be at home, he can stand in the way.
pub(super) const AT_BED: f64 = 0.5;

fn evening(leg: &RoundLeg, time: WorldTime) -> bool {
    time.office == Office::Lamplight
        && leg.from == Office::Lamplight
        && leg.doing == Arrival::Idle
        && leg.label == SQUARE
}

/// Keep the ordinary street journey until the last few metres. Once
/// there, change places every quarter hour on the game clock.
pub(super) fn place(id: &ActorId, leg: &RoundLeg, time: WorldTime, from: Vec3) -> Option<Vec3> {
    if id.as_str() != GILE || !evening(leg, time) || from.distance(leg.at) > TAVERN_HEARTH_RADIUS_M
    {
        return None;
    }
    let quarter = (time.fraction * 96.0).floor() as usize;
    Some(PLACES[quarter % 2])
}

/// Whether somebody who stands at `p` all evening leaves him his room at both places.
pub(super) fn leaves_room(p: Vec3) -> bool {
    PLACES.iter().all(|at| p.distance(*at) > RADIUS + 0.05)
}

pub(super) fn is_place(id: &ActorId, at: Vec3) -> bool {
    id.as_str() == GILE && PLACES.contains(&at)
}

fn is_bed(leg: &RoundLeg) -> bool {
    leg.from == Office::Snuffing && leg.doing == Arrival::Sleep && leg.label == "Bellfoot Passage"
}

/// Both short walks start on open paving. Joining the nearest street
/// node on the way home would send him back through the counter.
pub(super) fn local_walk(id: &ActorId, to: Vec3) -> bool {
    id.as_str() == GILE && (to == pillory::ATTENDANT || to == BED || PLACES.contains(&to))
}

/// Approach in the last half hour of the morning's work. A well
/// binding or a changed leg takes precedence. No ladle before noon.
pub(super) fn pillory_post(id: &ActorId, person: &Townsperson, time: WorldTime) -> Option<Vec3> {
    if id.as_str() != GILE || !time.weekday.is_market_day() {
        return None;
    }
    let leg = round_leg(person, time)?;
    let noon = match time.office {
        Office::HighWick => leg,
        Office::Dayspring
            if time.fraction >= 11.5 / 24.0
                && leg.label == SQUARE
                && leg.doing == Arrival::Work =>
        {
            active_leg(&person.legs, Office::HighWick, time.weekday)?
        }
        _ => return None,
    };
    (noon.from == Office::HighWick && noon.doing == Arrival::Stand && noon.label == SQUARE)
        .then_some(pillory::ATTENDANT)
}

/// The household register puts him at the River Gate. Only his night
/// lodging differs. Keep the curfew itself, including its pressure.
pub(super) fn lodging<'a>(
    id: &ActorId,
    person: &'a Townsperson,
    time: WorldTime,
) -> Option<&'a RoundLeg> {
    if id.as_str() != GILE || !matches!(time.office, Office::Snuffing | Office::Watch) {
        return None;
    }
    active_leg(&person.legs, time.office, time.weekday).filter(|leg| is_bed(leg))
}

impl Round {
    pub fn hangman_at_pillory(&self, world: &World) -> Option<Vec3> {
        if !pillory::occupied(world) {
            return None;
        }
        let (id, person) = self.people.get_key_value(GILE)?;
        let time = world.current_time?;
        let mark = pillory_post(id, person, time)?;
        let actor = world.characters.get(id)?;
        (world.is_present(id)
            && !actor.is_walking()
            && actor.position_m().distance(mark) <= pillory::AT_POST
            && !world.custody.holds(id)
            && !world.custody.is_escorting(id)
            && actor.state.intent.is_none()
            && person.food.is_none()
            && matches!(person.phase, Phase::Idle | Phase::Travelling)
            && !self.market_errands.contains_key(id)
            && !self.weather_shelter_intents.contains_key(id)
            && crate::orders::lead_point(world, id).is_none()
            && !things::examining(world, id)
            && things::errand_live(world, id, time.game_days()).is_none())
        .then_some(actor.position_m())
    }

    pub(crate) fn face_pillory(&self, world: &mut World, moved: &mut BTreeSet<ActorId>) {
        let Some(at) = self.hangman_at_pillory(world) else {
            return;
        };
        let actor = world.characters.get_mut(GILE).unwrap();
        let to = pillory::FEET + Vec3::X * 0.45 - at;
        let yaw = (-to.x).atan2(-to.z);
        if actor.facing_yaw() != yaw || actor.speed() != 0.0 {
            actor.state.facing_yaw = yaw;
            if let Some(walk) = &mut actor.state.movement {
                walk.speed = 0.0;
            }
            moved.insert(actor.id().clone());
        }
    }

    /// One source for the pot in his hand and the space in the crowd.
    /// Derive it from this visit, including the walk between his places,
    /// so reloading needs no timer or saved copy of the centre.
    pub fn hangman_at_ladle(&self, world: &World, time: WorldTime) -> Option<Vec3> {
        if time.office != Office::Lamplight {
            return None;
        }
        let (id, person) = self.people.get_key_value(GILE)?;
        let actor = world.characters.get(id)?;
        if !evening(round_leg(person, time)?, time)
            || !world.is_present(id)
            || world.custody.holds(id)
            || world.custody.is_escorting(id)
            || actor.state.intent.is_some()
            || person.food.is_some()
            || self.market_errands.contains_key(id)
            || self.weather_shelter_intents.contains_key(id)
        {
            return None;
        }
        let p = actor.position_m();
        let nearest = Vec3::new(PLACES[0].x, WALK_Y, p.z.clamp(PLACES[1].z, PLACES[0].z));
        (p.distance(nearest) <= 0.6).then_some(p)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Space(pub Vec3);

impl Space {
    /// Only the people mingling by the pot need a local walk. A long
    /// leash at another post does not change all their other walks.
    pub(super) fn near(self, p: Vec3) -> bool {
        p.distance_squared(self.0) <= TAVERN_HEARTH_RADIUS_M * TAVERN_HEARTH_RADIUS_M
    }

    /// A walk can have two different ends: the chosen target and the
    /// street vertex the mover would actually reach. Check both even
    /// between ladder turns. Someone already walking out can finish.
    pub(super) fn displaced(self, person: &Townsperson, actor: &Character) -> bool {
        if actor.id().as_str() == GILE
            || !actor.control().is_llm()
            || actor.state.intent.is_some()
            || actor.state.leaving_city
            || person.leash_m <= 0.0
        {
            return false;
        }
        let inside = |p: Vec3| p.distance_squared(self.0) < RADIUS * RADIUS;
        match person.phase {
            Phase::Idle => !actor.is_walking() && inside(actor.position_m()),
            Phase::Travelling if person.motion_cause == motion::MotionCause::Wander => {
                person.travel_target.is_some_and(inside)
                    || actor.state.movement.as_ref().is_some_and(|walk| {
                        let from = actor.position_m();
                        walk.path.last().is_some_and(|&p| inside(p))
                            || (inside(from)
                                && walk
                                    .path
                                    .first()
                                    .is_some_and(|&next| (next - from).dot(from - self.0) < 0.0))
                    })
            }
            _ => false,
        }
    }

    /// On this patch of paving use the actual point instead of snapping
    /// it back to a node inside the gap. A social walk may not cut
    /// straight through Gile to join somebody on the opposite side.
    pub(super) fn allows(self, nav: &NavData, from: Vec3, to: Vec3) -> bool {
        // The last step of an on-stage walk can be pushed 4.5 cm.
        if to.distance(self.0) < RADIUS + 0.05 {
            return false;
        }
        let delta = to - from;
        let along = (self.0 - from).dot(delta) / delta.length_squared().max(1e-9);
        let closest = from + delta * along.clamp(0.0, 1.0);
        closest.distance(self.0) >= from.distance(self.0).min(RADIUS)
            && nav.segment_walkable_exact(from, to)
    }

    /// Try the near edge first. A blocked direction or a short leash
    /// can require stepping to one side instead. No new roll to stay.
    pub(super) fn step_aside(
        self,
        nav: &NavData,
        actor: &Character,
        anchor: Vec3,
        leash: f64,
    ) -> Option<Vec3> {
        let from = actor.position_m();
        let away = from - self.0;
        let angle = if away.length_squared() < 1e-6 {
            hash01("bellstand", actor.id(), 0) * TAU
        } else {
            away.z.atan2(away.x)
        };
        (0..16).find_map(|i| {
            let offset = if i % 2 == 0 { i / 2 } else { -(i + 1) / 2 };
            let (z, x) = (angle + offset as f64 * TAU / 16.0).sin_cos();
            let to = self.0 + Vec3::new(x, 0.0, z) * (RADIUS + 0.4);
            (to.distance(anchor) <= leash && !planar_close(from, to) && self.allows(nav, from, to))
                .then_some(to)
        })
    }
}
