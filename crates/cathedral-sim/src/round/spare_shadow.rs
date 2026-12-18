//! Four households make a short visit during their regular Bellday prayers.
//! The ladder still owns their feet. Only the shared turn and the children
//! in arms need state beyond the existing travel targets.
use super::*;

/// In order along the runner. Renna, the wick-priest, goes last.
pub const MOTHERS: [&str; 4] = ["p0037", "p003m", "p0048", "p004e"];

pub fn mother_index(id: &str) -> Option<usize> {
    MOTHERS.iter().position(|&who| who == id)
}

const ROSE: Vec3 = Vec3::new(0.0, 21.5, 78.83);
pub(super) const AT_MARK_M: f64 = 0.08; // allows the last on-stage separation step
const SETTLE: f64 = 2.0;
const RAISE: f64 = 1.6;
const BREATH: f64 = 2.8;
const LOWER: f64 = 1.7;
const REST: f64 = 1.2;
const TURN: f64 = RAISE + BREATH + LOWER + REST;
const SERVICE: f64 = SETTLE + 4.0 * TURN + REST;

fn mark(index: usize) -> Vec3 {
    // A little uneven, shoulder room either side, in the middle of the
    // six nave bays (z = -8..72). West, towards the glass, is +Z here.
    let (x, z) = [(-2.22, 32.60), (-0.74, 32.05), (0.74, 31.92), (2.22, 32.44)][index];
    Vec3::new(x, WALK_Y, z)
}

pub(super) fn is_mark(id: &ActorId, target: Vec3) -> bool {
    mother_index(id.as_str()).is_some_and(|i| target == mark(i))
}

fn morning(time: WorldTime) -> bool {
    time.weekday == Weekday::Bellday && time.office == Office::Dayspring
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Stage {
    Gathering,
    Turns { started_at: f64 },
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct Visit {
    day: i64,
    stage: Stage,
    carrying: [bool; 4],
    /// One final empty-handed sample when the ordinary walk ends.
    previous: [bool; 4],
}

impl Visit {
    fn lift(self, index: usize, now: f64) -> Option<f32> {
        if !self.carrying[index] {
            return None;
        }
        let Stage::Turns { started_at } = self.stage else {
            return Some(0.0);
        };
        // One shared clock. A late arrival cannot cut in or skip her turn.
        let t = now - started_at - SETTLE - index as f64 * TURN;
        let u = (t / RAISE).min((TURN - REST - t) / LOWER).clamp(0.0, 1.0);
        Some((u * u * (3.0 - 2.0 * u)) as f32)
    }
}

impl Round {
    pub(super) fn spare_shadow_mark(&self, id: &ActorId, time: WorldTime) -> Option<Vec3> {
        let visit = self.spare_shadow?;
        if visit.stage == Stage::Finished || visit.day != time.day || !morning(time) {
            return None;
        }
        mother_index(id.as_str()).map(mark)
    }

    /// The four named mothers must still have their Dayspring prayer leg.
    /// In particular never borrow a well keeper in a reduced cast or walk
    /// somebody away from a replaced round.
    fn families_at_prayer(&self, world: &World, time: WorldTime) -> bool {
        MOTHERS.iter().all(|&who| {
            let Some((id, person)) = self.people.get_key_value(who) else {
                return false;
            };
            world.is_present(id)
                && !world.custody.holds(id)
                && !self
                    .sources
                    .iter()
                    .any(|source| source.keeper.as_ref() == Some(id))
                && !self
                    .stalls
                    .iter()
                    .any(|stall| stall.vendor.as_ref() == Some(id))
                && round_leg(person, time).is_some_and(|leg| {
                    leg.from == Office::Dayspring
                        && leg.doing == Arrival::Pray
                        && (leg.label == "The Lanthorn"
                            || (who == "p004e" && leg.label == "Chapter house and Grey Press"))
                })
        })
    }

    pub(super) fn tick_spare_shadow(
        &mut self,
        world: &World,
        nav: &NavData,
        clock: &WorldClock,
        now: f64,
        held: &BTreeSet<ActorId>,
    ) {
        let time = clock.at(now);
        if !morning(time) && self.spare_shadow.is_none() {
            return;
        }
        if self.spare_shadow.is_some_and(|v| v.day != time.day) {
            self.spare_shadow = None;
        }
        let open = morning(time) && self.families_at_prayer(world, time);
        if self.spare_shadow.is_none() && open && nav.nave_door(mark(0)).is_some() {
            self.spare_shadow = Some(Visit {
                day: time.day,
                stage: Stage::Gathering,
                carrying: [false; 4],
                previous: [false; 4],
            });
        }
        let Some(visit) = &mut self.spare_shadow else {
            return;
        };
        visit.previous = visit.carrying;
        let mut together = true;
        for (i, &who) in MOTHERS.iter().enumerate() {
            let Some((id, person)) = self.people.get_key_value(who) else {
                together = false;
                visit.carrying[i] = false;
                continue;
            };
            let Some(actor) = world.characters.get(id).filter(|_| world.is_present(id)) else {
                together = false;
                visit.carrying[i] = false;
                continue;
            };
            let here = actor.position_m().distance(mark(i)) <= AT_MARK_M;
            let en_route = person.travel_target == Some(mark(i)) && !person.travel_for_intent;
            let free = !world.custody.holds(id)
                && !world.custody.is_escorting(id)
                && person.food.is_none()
                && actor.state.intent.is_none()
                && !self.market_errands.contains_key(id)
                && !self.weather_shelter_intents.contains_key(id)
                && !things::examining(world, id);
            together &= here
                && free
                && !held.contains(id)
                && person.phase == Phase::Idle
                && !actor.is_walking();
            // An interruption can change the destination, but never leave
            // the child behind in the aisle. Keep carrying to the next stop.
            visit.carrying[i] = (free && (here || en_route))
                || (visit.carrying[i]
                    && !world.custody.holds(id)
                    && (nav.nave_door(actor.position_m()).is_some()
                        || (actor.is_walking() && person.food.is_none())));
        }
        // Never start a partial round of lifts just before the dinner bell.
        let seconds_left =
            (Office::HighWick.start_fraction() - time.fraction) * clock.seconds_per_day();
        visit.stage = match visit.stage {
            _ if !open => Stage::Finished,
            Stage::Gathering if seconds_left < SERVICE => Stage::Finished,
            Stage::Gathering if together && seconds_left >= SERVICE * clock.scale() => {
                Stage::Turns { started_at: now }
            }
            Stage::Turns { started_at } if !together || now - started_at >= SERVICE => {
                Stage::Finished
            }
            stage => stage,
        };
        if !morning(time) && !visit.carrying.contains(&true) && !visit.previous.contains(&true) {
            self.spare_shadow = None;
        }
    }

    /// The four carriers stay on the 20 Hz movement channel even when their
    /// feet stop. Restoring a checkpoint gives the same samples as continuing
    /// to walk, including the final empty arms at an ordinary post.
    pub(crate) fn spare_shadow_motion(
        &self,
        world: &mut World,
        time: WorldTime,
        now: f64,
        moved: &mut BTreeSet<ActorId>,
    ) -> [Option<f32>; 4] {
        let mut arms = [None; 4];
        let Some(visit) = self.spare_shadow else {
            return arms;
        };
        for (i, &who) in MOTHERS.iter().enumerate() {
            if !visit.carrying[i] && !visit.previous[i] {
                continue;
            }
            let Some((id, _)) = self.people.get_key_value(who) else {
                continue;
            };
            if !world.is_present(id) {
                continue;
            }
            moved.insert(id.clone());
            if world.custody.holds(id) {
                continue;
            }
            arms[i] = visit.lift(i, now);
            let actor = world.characters.get_mut(id).unwrap();
            if arms[i].is_none()
                || actor.is_walking()
                || actor.state.intent.is_some()
                || self.owed_at_hold.contains_key(id)
                || self.spare_shadow_mark(id, time).is_none()
                || actor.position_m().distance(mark(i)) > AT_MARK_M
            {
                continue;
            }
            let to = ROSE - actor.position_m();
            let yaw = (-to.x).atan2(-to.z);
            if actor.facing_yaw() != yaw || actor.speed() != 0.0 {
                actor.state.facing_yaw = yaw;
                if let Some(walk) = &mut actor.state.movement {
                    walk.speed = 0.0;
                }
            }
        }
        arms
    }
}

/// Turn through a small half circle on the last strides. This leaves the
/// woman's body facing the Rose before she pauses. Both the approach and
/// every chord of the turn pass the ordinary swept walk check.
pub(super) fn processional_path(
    nav: &NavData,
    id: &ActorId,
    from: Vec3,
    target: Vec3,
) -> Option<Vec<Vec3>> {
    let towards = Vec3::new(-target.x, 0.0, ROSE.z - target.z).normalize();
    let side = Vec3::new(towards.z, 0.0, -towards.x) * target.x.signum();
    let start = target - towards * 0.6;
    let centre = start + side * 0.38;
    let join = centre + side * 0.38;
    let mut path = route_path_to_point(nav, id, from, join)?;
    // The approach has its own check, including any rooms-layer edges.
    // Validate only the appended floor walk, from the exact join.
    if path.last() != Some(&join) {
        return None;
    }
    let turn = path.len() - 1;
    for step in 1..=6 {
        let angle = std::f64::consts::PI * step as f64 / 6.0;
        path.push(centre + (side * angle.cos() - towards * angle.sin()) * 0.38);
    }
    path.push(target);
    path[turn..]
        .windows(2)
        .all(|p| nav.segment_walkable_exact(p[0], p[1]))
        .then_some(path)
}
