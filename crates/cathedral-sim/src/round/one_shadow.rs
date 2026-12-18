//! Nan and Corin count a shadow on their afternoon errand. The renderer
//! knows where the light falls. The round owns the two walks and the count.
use super::*;

pub const CHILDREN: [&str; 2] = ["p005t", "p0060"];
// The clear sides of the provisions and bread pitches, outside the queue.
pub const STALLS: [Vec3; 2] = [
    Vec3::new(-20.375, WALK_Y, 245.125),
    Vec3::new(-14.875, WALK_Y, 251.375),
];
pub const IMPACT: f64 = 0.72;
pub const STAMP_SECONDS: f64 = 1.65;
pub(super) const AT_MARK: f64 = 0.06; // includes a final crowd separation step
const TROT: f64 = 2.95;
const REACH: f64 = 14.0;

fn time_to_play(clock: &WorldClock, time: WorldTime) -> bool {
    let remaining = (Office::Lamplight.start_fraction() - time.fraction) * clock.seconds_per_day()
        / clock.scale();
    time.office == Office::Waning
        && time.weekday != Weekday::Bellday
        && time.fraction >= 17.0 / 24.0
        && remaining >= 12.0
}

fn child(id: &ActorId) -> Option<usize> {
    CHILDREN.iter().position(|&who| who == id.as_str())
}

fn working(leg: &RoundLeg, time: WorldTime) -> bool {
    time.office == Office::Waning
        && time.weekday != Weekday::Bellday
        && leg.from == Office::Waning
        && leg.label == "The Wickmarket"
        && leg.doing == Arrival::Work
}

/// A routine top-up comes due every 380 m. Neither child can walk from
/// Step Cistern via their household door to work in that distance. Bring
/// that draw forward if the water won't last to Lamplight. Never touch
/// the gauge, the pressing rung above this one, a queue or a delivery.
pub(super) fn refill_due(
    world: &World,
    actor: &Character,
    person: &Townsperson,
    time: WorldTime,
    thirst: f64,
) -> bool {
    let id = actor.id();
    if child(id).is_some()
        && round_leg(person, time).is_some_and(|leg| working(leg, time))
        && actor.state.intent.is_none()
        && things::errand_live(world, id, time.game_days()).is_none()
        && !things::examining(world, id)
    {
        let until_home = (Office::Lamplight.start_fraction() - time.fraction) * 86_400.0;
        return thirst < THIRST_PARCHED + until_home * crate::THIRST_DECAY_PER_GAME_SECOND;
    }
    thirst < THIRST_THIRSTY
}

/// The actual sunlit footprint, both ends expressed on the walk plane.
/// The date keeps an old observation out of a different evening.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub day: i64,
    pub fraction: f64,
    pub feet: Vec3,
    pub head: Vec3,
}

impl Shadow {
    fn direction(self) -> Vec3 {
        (self.head - self.feet).normalize_or_zero()
    }

    fn marks(self, behind: bool) -> [Vec3; 2] {
        let along = self.direction();
        let across = along.cross(Vec3::Y);
        let (centre, offset) = if behind {
            (self.feet - along * 1.65, 1.1)
        } else {
            // The children face inwards. Leave room for their bodies
            // either side, with the stamping boots on the same head.
            (self.head, 0.255)
        };
        [centre - across * offset, centre + across * offset]
    }

    fn live(self, world: &World, player: &ActorId, time: WorldTime) -> bool {
        let Some(actor) = world.characters.get(player) else {
            return false;
        };
        let market = |p| {
            world
                .area_map
                .containing_area(p)
                .is_some_and(|a| a.id == "wickmarket")
        };
        self.day == time.day
            && (0.0..=1.0 / 1440.0).contains(&(time.fraction - self.fraction))
            && self.feet.y == WALK_Y
            && self.head.y == WALK_Y
            && (3.0..=5.6).contains(&self.feet.distance(self.head))
            && actor.position_m().distance(self.feet) < 0.45
            && market(self.feet)
            && market(self.head)
            && !world.custody.holds(player)
            && world.current_weather.is_some_and(|w| {
                w.kind == WeatherKind::Clear
                    && w.precipitation == 0.0
                    && w.fog < 0.1
                    && w.cloud_cover < 0.4
                    && w.thunder == 0.0
            })
    }

    fn open(self, nav: &NavData, player: &Character) -> bool {
        let (sin, cos) = player.facing_yaw().sin_cos();
        let forward = Vec3::new(-sin, 0.0, -cos);
        let back = self.marks(true);
        let end = self.marks(false);
        self.direction().dot(forward) > 0.65
            && nav.segment_walkable_exact(self.feet, self.head)
            && (0..2).all(|i| {
                STALLS[i].distance(self.feet) <= REACH
                    && nav.segment_walkable_exact(STALLS[i], back[i])
                    && nav.segment_walkable_exact(back[i], end[i])
                    && nav.segment_walkable_exact(end[i], STALLS[i])
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    Behind,
    Chase,
    Stamp,
    Scatter,
    Counted,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub day: i64,
    pub stage: Stage,
    pub head: Vec3,
    pub elapsed: f64,
    started: f64,
    since: f64,
    origin: Vec3,
    marks: [Vec3; 2],
}

impl Game {
    fn next(&mut self, stage: Stage, marks: [Vec3; 2], now: f64) {
        self.stage = stage;
        self.marks = marks;
        self.since = now;
        self.elapsed = 0.0;
    }

    pub fn counted(self) -> bool {
        matches!(self.stage, Stage::Scatter | Stage::Counted)
            || (self.stage == Stage::Stamp && self.elapsed >= IMPACT)
    }
}

impl Round {
    pub(crate) fn observe_shadow(&mut self, now: f64, shadow: Option<Shadow>) {
        self.player_shadow = shadow.map(|s| (now, s));
    }

    pub fn shadow_game(&self) -> Option<Game> {
        self.shadow_game
    }

    /// The ordinary street graph brings the pair to the square. Only
    /// the last few metres and the game itself use exact local walks.
    pub(super) fn shadow_destination(
        &self,
        id: &ActorId,
        leg: &RoundLeg,
        time: WorldTime,
        from: Vec3,
    ) -> Option<Vec3> {
        let i = child(id)?;
        if !working(leg, time) {
            return None;
        }
        if let Some(game) = self.shadow_game {
            // After both walks back, release even the stall marks. Ordinary
            // work at this post includes visiting neighbours and wandering.
            return (game.stage != Stage::Counted).then_some(game.marks[i]);
        }
        (from.distance(leg.at) <= ROUND_ARRIVE_RADIUS_M).then_some(STALLS[i])
    }

    pub(super) fn shadow_mark(&self, id: &ActorId, target: Vec3) -> bool {
        child(id).is_some_and(|i| {
            target == STALLS[i] || self.shadow_game.is_some_and(|g| g.marks[i] == target)
        })
    }

    pub(crate) fn shadow_pace(
        &self,
        id: &ActorId,
        walk: &Movement,
        time: Option<WorldTime>,
    ) -> Option<f64> {
        let i = child(id)?;
        if walk.exact_local {
            let game = self.shadow_game?;
            return (matches!(game.stage, Stage::Behind | Stage::Chase | Stage::Scatter)
                && walk.path.last() == Some(&game.marks[i]))
            .then_some(TROT);
        }
        // A brisk errand, even off stage. Stay on the ordinary street
        // graph and leave the pail, queues and walks for other jobs alone.
        let p = self.people.get(id)?;
        let time = time?;
        let leg = round_leg(p, time)?;
        (working(leg, time)
            && p.phase == Phase::Travelling
            && !p.travel_for_intent
            && p.travel_target == Some(leg.at))
        .then_some(2.6)
    }

    /// Only a new destination needs a decision ahead of cadence.
    fn release_for_decision(&mut self, now: f64) {
        for who in CHILDREN {
            if let Some(person) = self.people.get_mut(who) {
                person.next_decision = now;
            }
        }
    }

    fn available(
        &self,
        world: &World,
        nav: &NavData,
        time: WorldTime,
        held: &BTreeSet<ActorId>,
    ) -> bool {
        CHILDREN.iter().enumerate().all(|(i, &who)| {
            let Some((id, p)) = self.people.get_key_value(who) else {
                return false;
            };
            let Some(actor) = world.characters.get(id) else {
                return false;
            };
            let free = world.is_present(id)
                && actor.lore().is_some_and(|l| {
                    !l.generated && l.age < 16 && l.title.as_deref() == Some("Errand child")
                })
                && round_leg(p, time).is_some_and(|leg| working(leg, time))
                && !held.contains(id)
                && !world.custody.holds(id)
                && !world.custody.is_escorting(id)
                && p.food.is_none()
                && actor.state.intent.is_none()
                && !self.weather_shelter_intents.contains_key(id)
                && !self.market_errands.contains_key(id)
                && !things::examining(world, id)
                && things::errand_live(world, id, time.game_days()).is_none()
                && actor.holds().iter().all(|key| {
                    world.items.get(key).is_some_and(|it| {
                        it.kind.as_str() == "spark" || world.pocketed_quantity(key) >= it.quantity
                    })
                })
                && !world
                    .offers
                    .values()
                    .any(|o| o.giver_id == *id || o.target_id.as_ref() == Some(id))
                && !self.sources.iter().any(|s| s.keeper.as_ref() == Some(id))
                && !self.stalls.iter().any(|s| s.vendor.as_ref() == Some(id));
            if !free {
                return false;
            }
            let at = actor.position_m();
            let mark = self.shadow_game.map_or(STALLS[i], |g| g.marks[i]);
            let on_task =
                (p.phase == Phase::Idle && !actor.is_walking() && at.distance(mark) <= AT_MARK)
                    || (self.shadow_game.is_some()
                        && p.phase == Phase::Travelling
                        && p.travel_target == Some(mark)
                        && !p.travel_for_intent);
            // Ask the real ladder: hunger with food in hand, a newly staffed
            // counter, an urgent drink or a call to shelter takes precedence.
            on_task
                && match decide(self, world, nav, id, p.epoch, time).0 {
                    Decision::Stay => true,
                    Decision::Travel(to) => to == mark,
                    _ => false,
                }
        })
    }

    fn break_off(&mut self, world: &mut World, mut game: Game, now: f64) {
        // Drop only our own route. A new task may already own the feet.
        for (i, who) in CHILDREN.into_iter().enumerate() {
            let Some(p) = self.people.get_mut(who) else {
                continue;
            };
            if p.phase == Phase::Travelling
                && !p.travel_for_intent
                && p.travel_target == Some(game.marks[i])
            {
                p.phase = Phase::Idle;
                p.travel_target = None;
                if let Some(actor) = world.characters.get_mut(who)
                    && actor.state.movement.as_ref().is_some_and(|walk| {
                        walk.exact_local && walk.path.last() == Some(&game.marks[i])
                    })
                {
                    actor.state.movement = None;
                }
            }
        }
        self.shadow_game = game.counted().then(|| {
            game.next(Stage::Counted, STALLS, now);
            game
        });
        self.release_for_decision(now);
    }

    pub(super) fn tick_shadow_game(
        &mut self,
        world: &mut World,
        nav: &NavData,
        clock: &WorldClock,
        now: f64,
        player: &ActorId,
        held: &BTreeSet<ActorId>,
    ) {
        let time = clock.at(now);
        if let Some(game) = self.shadow_game {
            if game.day != time.day || time.office != Office::Waning {
                if game.stage != Stage::Counted {
                    self.break_off(world, game, now);
                }
                self.shadow_game = None;
                return;
            }
            if game.stage == Stage::Counted {
                return;
            }
        }
        if time.office != Office::Waning || time.fraction < 17.0 / 24.0 {
            return;
        }
        let shadow = self
            .player_shadow
            .and_then(|(seen, s)| (now - seen <= 0.3 && s.live(world, player, time)).then_some(s));
        let Some(mut game) = self.shadow_game else {
            let Some(s) = shadow else { return };
            if !time_to_play(clock, time)
                || !self.available(world, nav, time, held)
                || !s.open(nav, &world.characters[player])
            {
                return;
            }
            self.shadow_game = Some(Game {
                day: time.day,
                stage: Stage::Behind,
                started: now,
                since: now,
                elapsed: 0.0,
                origin: s.feet,
                head: s.head,
                marks: s.marks(true),
            });
            self.release_for_decision(now);
            return;
        };
        if !self.available(world, nav, time, held) || now - game.started > 22.0 {
            self.break_off(world, game, now);
            return;
        }
        let arrived = CHILDREN.iter().enumerate().all(|(i, &who)| {
            let actor = &world.characters[who];
            !actor.is_walking() && actor.position_m().distance(game.marks[i]) <= AT_MARK
        });
        let old = game;
        game.elapsed = now - game.since;
        if old.counted() {
            if game.stage == Stage::Stamp && game.elapsed >= STAMP_SECONDS {
                game.next(Stage::Scatter, STALLS, now);
            } else if game.stage == Stage::Scatter && arrived {
                game.next(Stage::Counted, STALLS, now);
            }
        } else {
            let Some(s) = shadow.filter(|s| s.feet.distance(game.origin) <= 2.5) else {
                self.break_off(world, old, now);
                return;
            };
            game.head = s.head;
            let marks = s.marks(game.stage == Stage::Behind);
            let drift = marks[0].distance(old.marks[0]);
            // Once the knees are raised the boots can absorb the last
            // few centimetres of solar drift, but not another player step.
            let tolerance = if game.stage == Stage::Stamp {
                0.085
            } else {
                0.05
            };
            if drift > tolerance {
                if game.stage == Stage::Stamp
                    || !(0..2).all(|i| {
                        nav.segment_walkable_exact(
                            world.characters[CHILDREN[i]].position_m(),
                            marks[i],
                        )
                    })
                {
                    self.break_off(world, old, now);
                    return;
                }
                game.marks = marks;
            } else if arrived {
                match game.stage {
                    Stage::Behind => game.next(Stage::Chase, s.marks(false), now),
                    Stage::Chase => game.next(Stage::Stamp, old.marks, now),
                    _ => {}
                }
            }
        }
        if game.marks != old.marks {
            self.release_for_decision(now);
        }
        self.shadow_game = Some(game);
    }

    /// A final turn must reach the hot movement channel even when the
    /// children's feet are already still.
    pub(crate) fn face_shadow(&self, world: &mut World, moved: &mut BTreeSet<ActorId>) {
        let Some(game) = self.shadow_game.filter(|g| g.stage == Stage::Stamp) else {
            return;
        };
        for who in CHILDREN {
            let Some(actor) = world.characters.get_mut(who) else {
                continue;
            };
            if actor.is_walking() || actor.state.intent.is_some() || world.custody.holds(actor.id())
            {
                continue;
            }
            let to = game.head - actor.position_m();
            let yaw = (-to.x).atan2(-to.z);
            if actor.facing_yaw() != yaw || actor.speed() != 0.0 {
                actor.state.facing_yaw = yaw;
                if let Some(walk) = &mut actor.state.movement {
                    walk.speed = 0.0;
                }
                moved.insert(actor.id().clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_working_evening_with_time_for_both_walks() {
        let day = |day| WorldClock::new(3600.0, Office::Waning, day, 0.05);
        let can_start = |clock: WorldClock, now| time_to_play(&clock, clock.at(now));
        assert!(!can_start(day(2), 299.95)); // 16:59
        assert!(can_start(day(2), 300.05)); // 17:00
        assert!(can_start(day(4), 365.0)); // 17:26 on a non-market day
        assert!(!can_start(day(0), 365.0)); // Bellday
        assert!(!can_start(day(2), 439.0)); // eleven real seconds to the bell
        assert!(!can_start(day(2).with_scale(365.0, 10.0), 365.0));
        assert!(!can_start(day(2), 450.0)); // Lamplight
        assert!(!can_start(day(2), 1200.0)); // the moon
    }
}
