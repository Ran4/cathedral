//! A day's work has a particular place. Bind the five outdoor workplaces
//! inside the resolved round, so a keeper, a case post or a later set_round
//! still wins. The renderer asks about arrival, never just the person's id.

use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DayPitch {
    occupation: String,
    at: String,
    doing: Arrival,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Letter,
    Stone,
    Rushlights,
    Oakum,
    Badges,
    Oven,
    Needlework,
    Wax,
}

pub const WORKERS: [Work; 8] = [
    Work::Letter,
    Work::Stone,
    Work::Rushlights,
    Work::Oakum,
    Work::Badges,
    Work::Oven,
    Work::Needlework,
    Work::Wax,
];

const WRITERS_STATION: Vec3 = Vec3::new(-171.0, WALK_Y, 27.0);
const OVEN_DOOR: Vec3 = Vec3::new(-95.875, WALK_Y, 324.875);
pub(super) const AT_SEAT: f64 = 0.12;

impl Work {
    pub fn who(self) -> &'static str {
        match self {
            Self::Letter => "fg4br",
            Self::Stone => "b5ewk",
            Self::Rushlights => "dtib0",
            Self::Oakum => "g6cbb",
            Self::Badges => "a2gpk",
            Self::Oven => "danqn",
            Self::Needlework => "em3rl",
            Self::Wax => "a3crk",
        }
    }

    pub fn of(id: &str) -> Option<Self> {
        WORKERS.into_iter().find(|job| job.who() == id)
    }

    /// The bridge parapet, the tracing floor, the mouth (not the pinch)
    /// of the Needle, the side of the slip and the church end of the steps.
    /// The last two sit just inside the open runner, beyond the mothers'
    /// turns. Neither the closed quire nor a church wall is a destination.
    pub fn pitch(self) -> Vec3 {
        match self {
            Self::Letter => Vec3::new(-205.875, WALK_Y, 67.625),
            Self::Stone => Vec3::new(239.625, WALK_Y, 115.5),
            Self::Rushlights => Vec3::new(-53.875, WALK_Y, 218.375),
            Self::Oakum => Vec3::new(-299.875, WALK_Y, -227.625),
            Self::Badges => Vec3::new(-6.625, WALK_Y, 106.375),
            Self::Oven => Vec3::new(-95.625, WALK_Y, 326.25),
            Self::Needlework => Vec3::new(-2.875, WALK_Y, 29.625),
            Self::Wax => Vec3::new(2.875, WALK_Y, 29.625),
        }
    }

    /// Look into the street. At the writer's station face the lower beam.
    pub fn yaw(self, at: Vec3) -> f64 {
        let degrees: f64 = match self {
            Self::Letter if at == WRITERS_STATION => 133.0,
            Self::Letter => 162.0,
            Self::Stone => 26.0,
            Self::Rushlights => -58.0,
            Self::Oakum => -96.0,
            Self::Badges => -123.0,
            Self::Oven => -73.0,
            Self::Needlework => -142.0,
            Self::Wax => 142.0,
        };
        degrees.to_radians()
    }
}

fn working_day(office: Office) -> bool {
    matches!(
        office,
        Office::Dayspring | Office::HighWick | Office::Waning
    )
}

/// Keep the bedless writer's exact leg numbers. In particular his Dayspring
/// leg runs through dinner. The case posts legs 1, 2 and 4 after binding.
pub(super) fn bind(
    rounds: &RoundsDoc,
    resolver: &PlaceResolver,
    id: &ActorId,
    occupation: Option<&str>,
    legs: &mut Vec<RoundLeg>,
) {
    let Some(job) = Work::of(id.as_str()) else {
        return;
    };
    if matches!(
        (job, occupation),
        (Work::Needlework, Some("cloth_worker")) | (Work::Wax, Some("candor_cleric"))
    ) {
        for leg in legs {
            if working_day(leg.from)
                && leg.label == "The Lanthorn"
                && matches!(
                    (job, leg.doing),
                    (Work::Needlework, Arrival::Work) | (Work::Wax, Arrival::Pray)
                )
            {
                leg.at = job.pitch();
            }
        }
        return;
    }
    let Some(post) = rounds.day_pitches.get(id.as_str()) else {
        return;
    };
    if occupation != Some(post.occupation.as_str())
        || rounds.routes.contains_key(id.as_str())
        || resolver.resolve(&post.at).is_none()
    {
        return;
    }

    // Tib sells here on both market days too. Drop the redundant market
    // alternatives. The Bellday visits to the church remain in force.
    if job == Work::Rushlights {
        legs.retain(|leg| !(leg.doing == Arrival::Trade && leg.only_on.is_some()));
    }
    let mut bellday = Vec::new();
    for leg in legs.iter_mut() {
        if !working_day(leg.from) || leg.only_on.is_some() {
            continue;
        }
        // Pike worships with Dunstan. Ewart still dines at home on Bellday.
        if leg.doing == Arrival::Pray || leg.is_home {
            let mut original = leg.clone();
            original.only_on = Some(vec![Weekday::Bellday]);
            bellday.push(original);
        }
        leg.at = job.pitch();
        leg.label.clone_from(&post.at);
        leg.doing = post.doing;
        leg.is_home = false;
    }
    legs.extend(bellday);
}

pub(super) fn is_pitch(id: &ActorId, at: Vec3) -> bool {
    Work::of(id.as_str())
        .is_some_and(|job| job.pitch() == at || job == Work::Letter && at == WRITERS_STATION)
}

pub(super) fn place(id: &ActorId, leg: &RoundLeg, time: WorldTime) -> Option<Vec3> {
    if !working_day(time.office) || !working_day(leg.from) {
        return None;
    }
    let job = Work::of(id.as_str())?;
    match (job, leg.doing) {
        // Keep the home, hearth and delivery point at the half-door. The
        // working position clears both its threshold and Averil's approach.
        (Work::Oven, Arrival::Work) if leg.is_home && leg.at == OVEN_DOOR => Some(job.pitch()),
        (Work::Letter, Arrival::Work)
            if leg.at == WRITERS_STATION && leg.label == "the writer's station" =>
        {
            Some(leg.at)
        }
        (Work::Wax, Arrival::Pray)
        | (Work::Letter | Work::Stone | Work::Oakum | Work::Needlework, Arrival::Work)
        | (Work::Rushlights | Work::Badges, Arrival::Trade)
            if leg.at == job.pitch() =>
        {
            Some(leg.at)
        }
        _ => None,
    }
}

/// Ford Well is only 93 m through the wall, but nearly 700 m on foot.
/// Choose by the round trip, including the return through the west doors.
/// Return the curb and the outward metres needed before the draw. Only
/// setting off commits the worker to that curb.
pub(super) fn needlework_trip(
    round: &Round,
    world: &World,
    nav: &NavData,
    id: &ActorId,
    from: Vec3,
) -> Option<(usize, f64)> {
    if id.as_str() != Work::Needlework.who() {
        return None;
    }
    let time = world.current_time?;
    let person = round.people.get(id)?;
    let post = place(id, round_leg(person, time)?, time)?;
    if person.is_household || delivery_point(person, time.office, time.weekday) != post {
        return None;
    }
    let (door, runner) = nav.street_connector(post)?;
    let (start, first) = if from == post {
        (door, runner)
    } else {
        nav.street_connector(from)?
    };
    // Both local connectors are common to every choice. The undirected
    // street graph caches one distance table per well, even across draws.
    let index = tallied_source_by(round, world, |source| {
        let well = nav.place(&source.name)?.node;
        Some(nav.cached_distance_m(start, well)? + nav.cached_distance_m(door, well)?)
    })?;
    let well = nav.place(&round.sources[index].name)?.node;
    Some((index, first.length_m + nav.cached_distance_m(start, well)?))
}

/// A seamstress can finish some more stitches before a voluntary top-up.
/// Never postpone a pressing draw or touch a walk, queue, vessel or gauge.
pub(super) fn can_keep_sewing(
    round: &Round,
    world: &World,
    nav: &NavData,
    actor: &Character,
    clock: &WorldClock,
) -> bool {
    let job = Work::Needlework;
    if actor.id().as_str() != job.who()
        || clock.scale() != 1.
        || actor.appearance().limp.is_some()
        || round.seated_work(world, job).is_none()
    {
        return false;
    }
    let Some(time) = world.current_time else {
        return false;
    };
    // At this post the only local check is a straight line along the
    // nave runner. Don't search for a way through the grid on each poll.
    let from = actor.position_m();
    if nav.nave_door(from).is_none() {
        return false;
    }
    let Some((index, metres)) = needlework_trip(round, world, nav, actor.id(), from) else {
        return false;
    };
    // Allow 15% for lane offsets, turns and passing people. Reserve a
    // whole short queue ahead (including room for another household), our
    // own draw and the maximum wait for the next decision. Each can also
    // cost a full movement poll before it is noticed.
    let poll = crate::MOVEMENT_TICK_SECONDS * crate::MAX_MOVEMENT_CATCHUP_SLICES as f64;
    let walk = metres * 1.15 / WALK_SPEED_MPS;
    let turns = round.sources[index].queue.len().max(WELL_QUEUE_SHORT) + 1;
    let seconds =
        walk + turns as f64 * (WATER_DRAW_SECONDS + poll) + LADDER_DECISION_MAX_SECONDS + poll;
    let game_seconds = seconds * 86_400. / clock.seconds_per_day();
    if !game_seconds.is_finite() || game_seconds <= 0. {
        return false;
    }
    // If dinner will be due at the next bell, don't defer the last
    // opportunity to draw before the walk home takes precedence.
    if time.office == Office::Dayspring {
        let to_noon = (Office::HighWick.start_fraction() - time.fraction) * 86_400.;
        if to_noon <= game_seconds
            && actor.needs().hunger - to_noon * HUNGER_DECAY_PER_GAME_SECOND < HUNGER_FAMISHED
        {
            return false;
        }
    }
    actor.needs().thirst > THIRST_PARCHED + game_seconds * crate::THIRST_DECAY_PER_GAME_SECOND
}

/// The last domestic destination survives arrival and a save. A passer-by
/// in the same hearth radius, or a worker sent elsewhere, owes no wait.
pub(super) fn finishing_dinner(
    person: &Townsperson,
    actor: &Character,
    time: WorldTime,
) -> Option<Decision> {
    let id = actor.id();
    if id.as_str() != Work::Needlework.who() && id.as_str() != Work::Badges.who() {
        return None;
    }
    let home = person.home?;
    if !is_meal_office(time.office)
        || person.motion_cause != motion::MotionCause::Domestic
        || person.travel_target != Some(home)
        || person.travel_for_intent
    {
        return None;
    }
    place(id, round_leg(person, time)?, time)?;

    // Marle passes within five metres, then leaves that circle to round
    // the corner to her door. Keep the existing walk through the bend.
    // The hearth still feeds only inside its ordinary radius.
    if id.as_str() == Work::Needlework.who() && person.phase == Phase::Travelling {
        return Some(Decision::Travel(home));
    }
    // Pike needs nearly two hours to walk back. Leaving as soon as hunger
    // crosses FAMISHED sends him home again before he reaches the steps.
    (actor.needs().hunger < HUNGER_MAX && actor.position_m().distance(home) <= CENSUS_HOME_RADIUS_M)
        .then_some(Decision::Stay)
}

/// Turn somebody who stands still towards `yaw`.
pub(super) fn turn(
    world: &mut World,
    id: &ActorId,
    yaw: f64,
    dt: f64,
    moved: &mut BTreeSet<ActorId>,
) {
    let actor = world.characters.get_mut(id).unwrap();
    let delta = yaw - actor.facing_yaw();
    let delta = delta.sin().atan2(delta.cos());
    if delta.abs() > 1e-6 || actor.speed() != 0.0 {
        let turn = dt * 3.8;
        actor.state.facing_yaw += delta.clamp(-turn, turn);
        if let Some(walk) = &mut actor.state.movement {
            walk.speed = 0.0;
        }
        moved.insert(actor.id().clone());
    }
}

impl Round {
    /// Whether `id` stands at `at` with nothing else to do. `post` is where the walk there was
    /// bound for, which can be the post that the place belongs to.
    pub(super) fn settled(&self, world: &World, id: &ActorId, at: Vec3, post: Vec3) -> bool {
        let (Some(time), Some(person)) = (world.current_time, self.people.get(id)) else {
            return false;
        };
        world.characters.get(id).is_some_and(|actor| {
            actor.position_m().distance_squared(at) <= AT_SEAT * AT_SEAT
                && !actor.is_walking()
                && world.is_present(id)
                && !world.custody.holds(id)
                && !world.custody.is_escorting(id)
                && actor.state.intent.is_none()
                && person.food.is_none()
                && (person.phase == Phase::Idle
                    || person.phase == Phase::Travelling
                        && person.travel_target == Some(post)
                        && !person.travel_for_intent)
                && self.procession_post(id, time).is_none()
                && !self.market_errands.contains_key(id)
                && !self.weather_shelter_intents.contains_key(id)
                && crate::orders::lead_point(world, id).is_none()
                && !things::examining(world, id)
                && things::errand_live(world, id, time.game_days()).is_none()
        })
    }

    fn arrived_for_work(&self, world: &World, job: Work) -> Option<Vec3> {
        let time = world.current_time?;
        let (id, person) = self.people.get_key_value(job.who())?;
        let at = place(id, round_leg(person, time)?, time)?;
        self.settled(world, id, at, at).then_some(at)
    }

    /// Wait for the last turn as well as the last stride. No independent
    /// timer or second set of positions to persist across a checkpoint.
    pub fn seated_work(&self, world: &World, job: Work) -> Option<Vec3> {
        let at = self.arrived_for_work(world, job)?;
        let actor = world.characters.get(job.who())?;
        ((actor.facing_yaw() - job.yaw(at)).cos() > 0.999 && actor.speed() == 0.0).then_some(at)
    }

    pub(crate) fn face_seated_work(
        &self,
        world: &mut World,
        dt: f64,
        moved: &mut BTreeSet<ActorId>,
    ) {
        for job in WORKERS {
            let Some(at) = self.arrived_for_work(world, job) else {
                continue;
            };
            let id = ActorId::from_raw(job.who());
            turn(world, &id, job.yaw(at), dt, moved);
        }
    }
}
