//! Two regulars take their pots out into the lane. The bar, its vendor
//! and the other tavern rounds use the hearth on the opposite wall.
use super::*;

// Midpoint of named_hungry_ox edge 0, under the painted ox. The door
// node is a stride out from it. Leave that node and the barrel clear.
pub const DOOR: Vec3 = Vec3::new(-238.72018, WALK_Y, -352.54673);
pub const OUTWARD_YAW: f64 = 5_f64.to_radians();
pub const REGULARS: [(&str, Vec3); 2] = [
    ("g4ewt", Vec3::new(-240.125, WALK_Y, -353.125)),
    ("g8rnn", Vec3::new(-237.375, WALK_Y, -353.375)),
];
pub(super) const AT_STAND: f64 = 0.12;

pub(super) fn stand(id: &ActorId) -> Option<Vec3> {
    REGULARS
        .iter()
        .find(|(who, _)| *who == id.as_str())
        .map(|&(_, at)| at)
}

pub(super) fn visit(leg: &RoundLeg) -> bool {
    leg.from == Office::Lamplight
        && leg.doing == Arrival::Idle
        && leg.label == "The Hungry Ox"
        && REGULARS.iter().any(|&(_, at)| at == leg.at)
}

impl FoodStall {
    /// Nobody cries their wares in a room with a fire, where the guests sit a few paces off.
    pub(super) fn cries_its_wares(&self) -> bool {
        self.site != "The Hungry Ox"
    }
}

impl Townsperson {
    /// Only this particular stop can last through the Snuffing. The Watch
    /// still sends them home and neither gets a night trade's exemption
    /// from going home hungry. An old save or an edited leg stays as it was.
    pub(super) fn under_curfew(&self, time: WorldTime) -> bool {
        !self.curfew_exempt
            && match time.office {
                Office::Watch => true,
                Office::Snuffing => {
                    !active_leg(&self.legs, time.office, time.weekday).is_some_and(visit)
                }
                _ => false,
            }
    }
}

impl Round {
    /// Both the host's pots and the resting bearing follow actual arrival.
    /// A passer-by, an errand or an arrest at the door is not a visit.
    pub fn ox_drinkers(&self, world: &World) -> [bool; 2] {
        let Some(time) = world
            .current_time
            .filter(|t| matches!(t.office, Office::Lamplight | Office::Snuffing))
        else {
            return [false; 2];
        };
        REGULARS.map(|(who, at)| {
            let Some((id, person)) = self.people.get_key_value(who) else {
                return false;
            };
            let Some(actor) = world.characters.get(id) else {
                return false;
            };
            actor.position_m().distance_squared(at) <= AT_STAND * AT_STAND
                && !actor.is_walking()
                && world.is_present(id)
                && !world.custody.holds(id)
                && !world.custody.is_escorting(id)
                && actor.state.intent.is_none()
                && person.food.is_none()
                && matches!(person.phase, Phase::Idle | Phase::Travelling)
                && !self.market_errands.contains_key(id)
                && !self.weather_shelter_intents.contains_key(id)
                && crate::orders::lead_point(world, id).is_none()
                && !things::examining(world, id)
                && things::errand_live(world, id, time.game_days()).is_none()
                && round_leg(person, time).is_some_and(visit)
        })
    }

    pub(crate) fn face_ox_lane(&self, world: &mut World, moved: &mut BTreeSet<ActorId>) {
        for ((who, _), here) in REGULARS.into_iter().zip(self.ox_drinkers(world)) {
            if !here {
                continue;
            }
            let actor = world.characters.get_mut(who).unwrap();
            if actor.facing_yaw() != OUTWARD_YAW || actor.speed() != 0.0 {
                actor.state.facing_yaw = OUTWARD_YAW;
                if let Some(walk) = &mut actor.state.movement {
                    walk.speed = 0.0;
                }
                moved.insert(actor.id().clone());
            }
        }
    }
}
