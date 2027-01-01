//! Crake calls the file forward one person at a time. The shared clock
//! releases feet, it never supplies positions or declares an arrival.
use super::*;
use crate::{GestureKind, nav::LocalPathBudget};

/// Sibbe Pike, Clemence of Ostrelle, Averil Hobbe and Dunstan Pike.
pub const BEARERS: [&str; 4] = ["a5sbp", "a1clo", "a6avh", "amt4p"];
pub const PROVOST: &str = "a3crk";
pub const PILGRIM: &str = "k0fb1";
const CAST: [&str; 6] = [
    BEARERS[0], BEARERS[1], BEARERS[2], BEARERS[3], PROVOST, PILGRIM,
];
pub(super) const SQUARE: &str = "The Gradine";
const DOORS: &str = "The Great Rose and eye";
const ATTEMPTS: u8 = 4;
const INTERVAL: f64 = 2.0;
const PACE: f64 = 1.4;
pub(super) const AT_MARK_M: f64 = 0.08; // includes a final separation step

// Keep the centre clear. The Provost needs a view *past* the first
// shoulder, and Ilse must have somewhere to stand as they turn back.
pub const WATCH: Vec3 = Vec3::new(-1.5, WALK_Y, 81.85);
pub const WAIT: Vec3 = Vec3::new(3.35, WALK_Y, 91.25);
// Stay on the square's side of the street-node divide at z = 113.125.
// Someone leaving the queue for supper must not set out via the nave.
pub const QUEUE: Vec3 = Vec3::new(1.8, WALK_Y, 114.0);

pub fn square(index: usize) -> Vec3 {
    Vec3::new(1.55, WALK_Y, 106.25 + 1.65 * index as f64)
}

pub fn doors(index: usize) -> Vec3 {
    Vec3::new(1.55, WALK_Y, 84.6 + 1.65 * index as f64)
}

fn scheduled(time: WorldTime) -> bool {
    time.office == Office::Waning && matches!(time.weekday, Weekday::Fourth | Weekday::Seventh)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Stage {
    Gathering,
    Forward { released: usize, next: f64 },
    Inspect { until: f64 },
    Refusal { until: f64 },
    AboutTurn { until: f64 },
    Returning,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct Rehearsal {
    day: i64,
    attempt: u8,
    stage: Stage,
    pilgrim: bool,
    #[serde(default)]
    following: bool,
    #[serde(default)]
    supper: [bool; CAST.len()],
}

/// The hands need only this much of the live round. The head shake
/// travels separately as the existing one-shot gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessionPose {
    pub attempt: u8,
    pub dismissing: bool,
}

impl Rehearsal {
    fn after_refusal(&mut self, next: Stage) -> Stage {
        if self.attempt == ATTEMPTS {
            Stage::Finished
        } else {
            self.attempt += 1;
            next
        }
    }

    fn post(self, round: &Round, who: &str) -> Option<(Vec3, &'static str)> {
        if self.stage == Stage::Finished || (who == PILGRIM && !self.pilgrim) {
            return None;
        }
        let i = CAST.iter().position(|&id| id == who)?;
        if self.supper[i] {
            return Some((round.people.get(who)?.home?, "their home"));
        }
        if who == PROVOST {
            return Some((WATCH, DOORS));
        }
        if who == PILGRIM {
            return Some(if self.following {
                (WAIT, DOORS)
            } else {
                (QUEUE, SQUARE)
            });
        }
        let forward = match self.stage {
            Stage::Forward { released, .. } => i < released,
            Stage::Inspect { .. } | Stage::Refusal { .. } | Stage::AboutTurn { .. } => true,
            _ => false,
        };
        Some(if forward {
            (doors(i), DOORS)
        } else {
            (square(i), SQUARE)
        })
    }
}

impl Round {
    pub fn procession_pose(&self) -> Option<ProcessionPose> {
        let practice = self.procession?;
        (!matches!(practice.stage, Stage::Gathering | Stage::Finished)).then_some(ProcessionPose {
            attempt: practice.attempt,
            dismissing: matches!(practice.stage, Stage::Refusal { .. }),
        })
    }

    pub(super) fn procession_post(
        &self,
        id: &ActorId,
        time: WorldTime,
    ) -> Option<(Vec3, &'static str)> {
        let practice = self.procession?;
        if practice.day != time.day || !scheduled(time) {
            return None;
        }
        practice.post(self, id.as_str())
    }

    /// Once the last file has gone, Ilse can walk straight to her prayer
    /// post. The nearest street node would take her back into the square.
    pub(super) fn procession_exit(&self, id: &ActorId, position: Vec3, leg: &RoundLeg) -> bool {
        id.as_str() == PILGRIM
            && position.distance(WAIT) <= AT_MARK_M
            && leg.label == DOORS
            && leg.doing == Arrival::Pray
            && self
                .procession
                .is_some_and(|p| p.stage == Stage::Finished && p.pilgrim && p.following)
    }

    // A name alone is insufficient. A replaced leg, a keeper's binding,
    // or an old checkpoint with the ordinary prayer legs takes precedence.
    fn called(&self, world: &World, time: WorldTime, who: &str) -> bool {
        let Some((id, person)) = self.people.get_key_value(who) else {
            return false;
        };
        let (doing, place) = match who {
            PROVOST => (Arrival::Stand, DOORS),
            PILGRIM => (Arrival::Pray, DOORS),
            _ => (Arrival::Rehearse, SQUARE),
        };
        round_leg(person, time).is_some_and(|leg| {
            leg.from == Office::Waning && leg.doing == doing && leg.label == place
        }) && world.is_present(id)
            && !world.custody.holds(id)
            && !self.sources.iter().any(|s| s.keeper.as_ref() == Some(id))
            && !self.stalls.iter().any(|s| s.vendor.as_ref() == Some(id))
    }

    pub(super) fn tick_procession(
        &mut self,
        world: &mut World,
        nav: &NavData,
        time: WorldTime,
        now: f64,
        held: &BTreeSet<ActorId>,
    ) {
        if !scheduled(time) {
            if self.procession.take().is_some() {
                self.release_file(now);
            }
            return;
        }
        let previous = self.procession.filter(|p| p.day == time.day);
        if previous.is_some_and(|p| p.stage == Stage::Finished) {
            return;
        }
        let mut practice = previous.unwrap_or(Rehearsal {
            day: time.day,
            attempt: 1,
            stage: Stage::Gathering,
            pilgrim: false,
            following: false,
            supper: [false; CAST.len()],
        });
        let company = BEARERS.into_iter().chain([PROVOST]);
        if !company.clone().all(|who| self.called(world, time, who)) {
            if previous.is_some() {
                practice.stage = Stage::Finished;
                self.procession = Some(practice);
                self.release_file(now);
            }
            return;
        }
        practice.pilgrim = self.called(world, time, PILGRIM);
        // Waning is already a meal office. Those hungry at the bell go
        // home first, before committing to a long walk and four passes.
        // Only the ordinary hearth, a meal or food they hold can fill the
        // gauge. Once fed, don't recall them as it falls on the way back.
        for (pending, who) in practice.supper.iter_mut().zip(CAST) {
            if previous.is_none() || *pending {
                let threshold = if *pending {
                    HUNGER_MAX / 2.0
                } else {
                    HUNGER_HUNGRY
                };
                *pending = (who != PILGRIM || practice.pilgrim)
                    && self.people[who].home.is_some()
                    && world.characters[who].needs().hunger < threshold;
            }
        }
        let free = company.clone().all(|who| {
            let actor = &world.characters[who];
            let id = actor.id();
            let person = &self.people[id];
            !held.contains(id)
                && !world.custody.is_escorting(id)
                && matches!(person.phase, Phase::Idle | Phase::Travelling)
                && person.food.is_none()
                && actor.state.intent.is_none()
                && !self.market_errands.contains_key(id)
                && !self.weather_shelter_intents.contains_key(id)
                && !self.lightning_reflex_until.contains_key(id)
                && !things::examining(world, id)
                && things::errand_live(world, id, time.game_days()).is_none()
                && crate::orders::lead_point(world, id).is_none()
        });
        let at = |who: &str, mark: Vec3| {
            let actor = &world.characters[who];
            !actor.is_walking() && actor.position_m().distance(mark) <= AT_MARK_M
        };
        let together = |mark: fn(usize) -> Vec3| {
            free && at(PROVOST, WATCH)
                && BEARERS.iter().enumerate().all(|(i, who)| at(who, mark(i)))
        };
        let ready = Stage::Forward {
            released: 0,
            next: now + INTERVAL,
        };
        practice.stage = match practice.stage {
            Stage::Gathering if together(square) => ready,
            // A broken file reforms before trying again. Never let a late
            // arrival inherit an elapsed departure clock or elicit a refusal.
            Stage::Forward { .. } | Stage::Inspect { .. } if !free => Stage::Gathering,
            // Once he's said no, the attempt counts. Put the props away
            // during a diversion instead of holding a walking Crake in
            // his one-foot stance or replaying the same refusal.
            Stage::Refusal { .. } | Stage::AboutTurn { .. } | Stage::Returning if !free => {
                practice.after_refusal(Stage::Gathering)
            }
            Stage::Forward { released, next }
                if released <= BEARERS.len()
                    && now + 1e-8 >= next
                    && (released == 0
                        || world.characters[BEARERS[released - 1]].position_m().z
                            < square(released - 1).z - 1.5) =>
            {
                // Ilse sets off two seconds after Dunstan, on whichever
                // pass finds her back from supper and waiting in line.
                if released == BEARERS.len()
                    && practice.post(self, PILGRIM) == Some((QUEUE, SQUARE))
                    && at(PILGRIM, QUEUE)
                {
                    practice.following = true;
                }
                Stage::Forward {
                    released: released + 1,
                    next: now + INTERVAL,
                }
            }
            Stage::Forward { released, .. } if released > BEARERS.len() && together(doors) => {
                // Crake takes a longer look on the fourth attempt.
                let pause = if practice.attempt == ATTEMPTS {
                    5.0
                } else {
                    3.25
                };
                Stage::Inspect { until: now + pause }
            }
            Stage::Inspect { until } if now >= until && together(doors) => {
                let crake = &world.characters[PROVOST];
                let origin = crake.position_m();
                // An unobstructed view down the file, with all four in
                // his cone, even if a passer-by nudged the final footfall.
                if BEARERS.iter().all(|&who| {
                    let bearer = &world.characters[who];
                    crate::sees(crake, bearer, 90.0)
                        && nav.segment_walkable_exact(origin, bearer.position_m())
                }) {
                    world.emit(DomainEvent::gesture(
                        crake.id().clone(),
                        None,
                        GestureKind::ShakeHead.as_verb(),
                        origin,
                        world.characters_within(origin, HEARING_RADIUS_M, Some(crake.id())),
                    ));
                    Stage::Refusal { until: now + 1.8 }
                } else {
                    practice.stage
                }
            }
            Stage::Refusal { until } if now >= until => Stage::AboutTurn { until: now + 1.1 },
            Stage::AboutTurn { until } if now >= until => Stage::Returning,
            Stage::Returning if together(square) => practice.after_refusal(ready),
            stage => stage,
        };
        self.procession = Some(practice);
        // The usual 1–6 s per-person jitter would scramble a two-second
        // cue. Wake only the changed post, still through the whole ladder.
        if let Some(old) = previous
            && old != practice
        {
            for who in CAST {
                if old.post(self, who) != practice.post(self, who)
                    && let Some(person) = self.people.get_mut(who)
                {
                    person.next_decision = now;
                }
            }
        }
    }

    fn release_file(&mut self, now: f64) {
        for who in CAST {
            if let Some(person) = self.people.get_mut(who) {
                person.next_decision = now;
            }
        }
    }

    /// Make the last approach, the about-turn and Crake's gaze visible on
    /// the movement channel, even while the people concerned stand still.
    pub(crate) fn face_procession(
        &self,
        world: &mut World,
        time: WorldTime,
        dt: f64,
        moved: &mut BTreeSet<ActorId>,
    ) {
        let Some(p) = self.procession else { return };
        if p.day != time.day || !scheduled(time) || p.stage == Stage::Finished {
            return;
        }
        let lead = world
            .characters
            .get(BEARERS[0])
            .map(|a| a.position_m())
            .unwrap_or(square(0));
        for (i, who) in CAST.into_iter().enumerate() {
            if p.supper[i] {
                continue;
            }
            let Some((mark, _)) = p.post(self, who) else {
                continue;
            };
            let Some((id, _)) = self.people.get_key_value(who) else {
                continue;
            };
            if !world.is_present(id)
                || world.custody.holds(id)
                || self.owed_at_hold.contains_key(id)
            {
                continue;
            }
            let actor = world.characters.get_mut(id).unwrap();
            let pos = actor.position_m();
            if actor.is_walking() || actor.state.intent.is_some() || pos.distance(mark) > AT_MARK_M
            {
                continue;
            }
            let dir = match who {
                PROVOST if p.stage == Stage::Gathering => square(0) - pos,
                PROVOST => lead - pos,
                PILGRIM => WATCH - pos,
                _ if matches!(p.stage, Stage::AboutTurn { .. } | Stage::Returning) => Vec3::Z,
                _ if mark.z < 100.0 => WATCH - pos,
                _ => Vec3::NEG_Z,
            };
            let yaw = (-dir.x).atan2(-dir.z);
            let delta = yaw - actor.facing_yaw();
            let delta = delta.sin().atan2(delta.cos());
            if delta.abs() > 1e-6 || actor.speed() != 0.0 {
                let turn = dt * 3.8;
                actor.state.facing_yaw += delta.clamp(-turn, turn);
                if let Some(walk) = &mut actor.state.movement {
                    walk.speed = 0.0;
                }
                moved.insert(id.clone());
            }
        }
    }
}

/// Preserve the measured inward pace only on this short local walk. The
/// approach from town, the retreat and any replacement errand are ordinary.
pub(crate) fn pace(id: &ActorId, walk: &Movement) -> Option<f64> {
    if !walk.exact_local {
        return None;
    }
    let target = *walk.path.last()?;
    let inward = (id.as_str() == PILGRIM && target == WAIT)
        || BEARERS
            .iter()
            .enumerate()
            .any(|(i, &who)| id.as_str() == who && target == doors(i));
    inward.then_some(PACE)
}

pub(super) fn walk_to_mark(
    round: &mut Round,
    world: &mut World,
    nav: &NavData,
    id: &ActorId,
    target: Vec3,
) {
    let from = world.characters[id].position_m();
    let local = nav.on_layer(from).is_none()
        && from.distance(target) <= LocalPathBudget::VISIT.max_distance_m
        && nav.segment_walkable_exact(from, target);
    let supper = round.people[id].home == Some(target);
    let path = if local {
        vec![target]
    } else if supper {
        // Go straight to the person's own door on the street network.
        let Some(path) = route_path_to_point(nav, id, from, target) else {
            return;
        };
        path
    } else {
        // The two street approaches face each other across open paving
        // but are far apart on the graph. Use the nearer journey from
        // town, with an exact final stride from that side of the square.
        let approach = [SQUARE, DOORS]
            .into_iter()
            .filter_map(|name| {
                let entry = nav.node_point(nav.place(name)?.node);
                if !nav.segment_walkable_exact(entry, target) {
                    return None;
                }
                let mut path = route_path_to_point(nav, id, from, entry)?;
                if *path.last()? != entry {
                    return None;
                }
                if entry != target {
                    path.push(target);
                }
                let length = from.distance(path[0])
                    + path
                        .windows(2)
                        .map(|pair| pair[0].distance(pair[1]))
                        .sum::<f64>();
                Some((length, path))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, path)) = approach else { return };
        path
    };
    set_route(world, id, path);
    if let Some(walk) = &mut world.characters.get_mut(id).unwrap().state.movement {
        walk.exact_local = local;
    }
    let person = round.people.get_mut(id).unwrap();
    person.motion_cause = if supper {
        motion::MotionCause::Domestic
    } else {
        motion::MotionCause::Round
    };
    person.phase = Phase::Travelling;
    person.travel_target = Some(target);
    person.travel_for_intent = false;
}
