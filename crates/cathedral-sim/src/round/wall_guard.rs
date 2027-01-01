//! The wall captain on the wall of the city (`features/uppe_pa_stadsmuren.md`).
//!
//! Rohese Bram goes to and fro between the Stone Gate and the Harne Gate while the gates are open. A stair takes her up, on the
//! nodes of the rooms layer, and by a stair she comes down when something else wants her: hunger, the law, an errand or the
//! night. Where she is bound follows from where she is, so nothing of it is saved. When it rains she is under the roof in the corner.
//! Whoever talks with her up there has her company, and she goes along as far as they go.
use super::*;
use crate::wall_top;

/// The places that she goes between.
pub const ENDS: [&str; 2] = ["the wall by the Stone Gate", "the wall by the Harne Gate"];
/// On the half hour she leaves an end, if no more than so much of it has passed.
const LEAVES: f64 = 0.2;
/// So near she is there.
const THERE_M: f64 = 0.5;
/// Beside somebody, so far behind them that she comes after, and so far off that she goes her own way.
const BESIDE_M: f64 = 1.8;
const BEHIND_M: f64 = 4.0;
const PARTED_M: f64 = 20.0;

/// Where she is bound up there, if this is such a leg of hers: to the end that she is under way to, or from that to the other.
/// Who comes up the stair, or has talked with somebody, has the nearer end before them.
pub(super) fn bound(
    world: &World,
    nav: &NavData,
    id: &ActorId,
    leg: &RoundLeg,
    time: WorldTime,
    under_way: Option<Vec3>,
) -> Option<Vec3> {
    if leg.doing != Arrival::Patrol {
        return None;
    }
    let character = &world.characters[id];
    let node = |id: &str| nav.rooms().nodes.iter().find(|node| node.id == id).map(|node| node.at);
    if weather_shelter_threshold(character, id, world.current_weather).is_some() {
        return node(wall_top::ROOF);
    }
    let at = character.position_m();
    let [one, other] = ENDS.map(node);
    let ends = [one?, other?];
    if let Some(end) = ends.iter().position(|end| at.distance(*end) < THERE_M) {
        let leaves = (time.fraction * 48.0).fract() < LEAVES;
        return Some(ends[if leaves { 1 - end } else { end }]);
    }
    let goes_on = ends.iter().find(|end| under_way == Some(**end));
    let nearer = || ends.iter().min_by(|a, b| at.distance(**a).total_cmp(&at.distance(**b)));
    goes_on.or_else(nearer).copied()
}

/// Whether she is at home and not done with her meal. Hunger sends her down, and nobody climbs the wall again on one bite.
pub(super) fn eats(character: &Character, home: Option<Vec3>, leg: &RoundLeg, time: WorldTime) -> bool {
    leg.doing == Arrival::Patrol
        && is_meal_office(time.office)
        && character.needs().hunger < HUNGER_MAX * 0.95
        && home.is_some_and(|home| character.position_m().distance(home) <= HOME_ARRIVE_RADIUS_M)
}

/// What she does about it.
pub(super) fn decide(nav: &NavData, position: Vec3, to: Vec3) -> Decision {
    match at_post(nav, position, to, THERE_M) {
        true => Decision::Stay,
        false => Decision::Travel(to),
    }
}

/// Whether this is a place where she turns. That can wait for a talk.
pub(super) fn is_turn(nav: &NavData, to: Vec3) -> bool {
    wall_top::name_of(nav.rooms(), to).is_some()
}

impl Round {
    /// Whether they walk the wall at this hour. Then they do not look for a roof in the streets.
    pub(super) fn walks_the_wall(&self, id: &ActorId, time: WorldTime) -> bool {
        let leg = self.people.get(id).and_then(|person| round_leg(person, time));
        leg.is_some_and(|leg| leg.doing == Arrival::Patrol)
    }
}

/// Up there she goes along with the player who talks with her, and stands still when they do.
pub(super) fn keep_company(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    time: WorldTime,
    player: &ActorId,
    in_conversation: &BTreeSet<ActorId>,
) {
    for id in in_conversation {
        if !round.walks_the_wall(id, time) || world.custody.is_escorting(id) || world.custody.holds(id) {
            continue;
        }
        let person = &round.people[id];
        let character = &world.characters[id];
        let hers = !person.excused && person.food.is_none() && matches!(person.phase, Phase::Idle | Phase::Travelling);
        let Some(to) = world.characters.get(player).map(Character::position_m) else {
            return;
        };
        let from = character.position_m();
        if !hers || character.state.intent.is_some() || ![from, to].iter().all(|at| wall_top::is_up(nav.rooms(), *at)) {
            continue;
        }
        let far = from.distance(to);
        let walking = character.is_walking();
        if walking && !(BESIDE_M..PARTED_M).contains(&far) {
            stand(round, world, id);
        } else if (BEHIND_M..PARTED_M).contains(&far)
            && !(walking && person.travel_target.is_some_and(|under_way| under_way.distance(to) < FOLLOW_REPATH_EPSILON_M))
            && let Some(mut path) = route_path_to_point(nav, id, from, to)
        {
            // The way begins at the nearest node, and that can be one that she has passed.
            if let [first, second, ..] = path[..]
                && from.distance(second) < first.distance(second)
            {
                path.remove(0);
            }
            set_route(world, id, path);
            let person = round.people.get_mut(id).expect("found above");
            person.phase = Phase::Travelling;
            person.travel_target = Some(to);
            person.travel_for_intent = false;
        }
    }
}

fn stand(round: &mut Round, world: &mut World, id: &ActorId) {
    let person = round.people.get_mut(id).expect("somebody of the round");
    person.phase = Phase::Idle;
    person.travel_target = None;
    world.characters.get_mut(id).expect("somebody of the city").state.movement = None;
}

#[cfg(test)]
#[path = "wall_guard_tests.rs"]
mod tests;
