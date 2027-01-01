//! The map in the player's hand (`features/implemented/fysisk_karta.md`).
//!
//! The host holds it up and says where on the plan the player's finger lies;
//! everything that follows is decided here. The finger means the named place
//! it rests on ([`lay_finger`]), the people close enough to look ([`readers`])
//! see it, and what they are told is told at the right moment: with the
//! player's next words, or after [`WORD_FIRST_SECONDS`] without any, when the
//! one they are turned to is given the turn to answer ([`tick`]).
//!
//! Whoever sees the map can lay a finger of their own on a place they know
//! ([`point_on_map`]), and can promise to meet the player somewhere
//! ([`agree_to_meet`]). A [`Meeting`] is kept by the behaviour ladder: they
//! set off in time to be there at the bell, wait [`WAIT_GAME_HOURS`], and are
//! given the turn to greet when the player comes.
//!
//! Nothing here is on any sheet, and nothing here costs anything, in a world
//! where no map was ever held up.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    HEARING_RADIUS_M, PLACE_ARRIVE_RADIUS_M, WALK_SPEED_MPS,
    actions::within_hands_reach,
    character::IntentTarget,
    clock::{Office, WorldClock},
    error::{ActionError, ActionErrorCode},
    gate_leaves,
    ids::{ActorId, PlaceId},
    inquiry::ringing,
    math::Vec3,
    perception::{cap_first, identify, identify_ids},
    places::PlaceEntry,
    things,
    world::World,
};

/// How many can lean in over one map and see what is pointed at. They stand
/// within a hand's reach of whoever holds it.
pub const READERS_MAX: usize = 3;
/// A finger this close to a named place lies on it. Further off it is near it.
pub const ON_THE_PLACE_M: f64 = 25.0;
/// Two places nearer each other than this under one finger are told apart by
/// which is nearer, and a place further off than this is no help to anybody.
const NEAR_THE_PLACE_M: f64 = 160.0;
/// The Bellstand and the stone in the middle of it are one spot on a map, and the square is what is meant.
const A_SQUARES_BREADTH_M: f64 = 8.0;
/// A finger laid down without a word is answered after this long, so that the
/// question it belongs to comes first and is answered with it.
pub const WORD_FIRST_SECONDS: f64 = 4.0;
/// A finger that lies shorter than this only passes by.
pub const SEEN_AFTER_SECONDS: f64 = 0.5;
/// Whoever has seen the map can still agree to a place on it for this long
/// after it was put away.
pub const TALK_OF_IT_GAME_HOURS: f64 = 1.0;
/// How long they wait at the place, from the bell or from when they came.
pub const WAIT_GAME_HOURS: f64 = 2.0;
/// Having met the player they stay by them this long, whatever the round says.
const MET_GAME_HOURS: f64 = 0.5;
/// They allow this much more than the walk takes.
const EARLY_GAME_HOURS: f64 = 0.25;
/// Nobody sets off more than this long before the bell, however far it is.
const EARLY_GAME_HOURS_MAX: f64 = 4.0;
/// The player has come when they are this near.
pub const MET_WITHIN_M: f64 = 12.0;
/// The offices a meeting can be set at: the gates shut and the streets clear at the next.
pub const OFFICES: [Office; 5] = [
    Office::Kindling,
    Office::Dayspring,
    Office::HighWick,
    Office::Waning,
    Office::Lamplight,
];
/// How often the meetings and the people round the map are looked at.
const LOOK_SECONDS: f64 = 0.25;
/// The streets wind more than the lanes the distance is reckoned by.
const WALK_FACTOR: f64 = 1.15;

const HOUR: f64 = 1.0 / 24.0;

/// Everything about the map that is the world's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CityMap {
    /// The player has it up before them. Not saved, and neither is what goes
    /// with it: a city that is loaded has a map that is put away.
    #[serde(skip)]
    held: bool,
    #[serde(skip)]
    finger: Option<Finger>,
    /// What the finger would mean if it were laid down where it is.
    #[serde(skip)]
    over: String,
    /// Who sees it now, nearest first.
    #[serde(skip)]
    readers: Vec<ActorId>,
    #[serde(skip)]
    answer: Option<Answer>,
    #[serde(skip)]
    answers: u64,
    #[serde(skip)]
    next_look_at: f64,
    /// When, in game days, each of those who have seen it last did.
    shown: BTreeMap<ActorId, f64>,
    /// One with each, and a new one takes the place of the old.
    meetings: BTreeMap<ActorId, Meeting>,
}

/// The player's finger on the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Finger {
    pub x: f64,
    pub z: f64,
    /// The named place it means, and whether it lies on it or only near.
    pub place: Option<(PlaceId, String)>,
    pub on_it: bool,
    /// When it was laid down, by the host's clock.
    since: f64,
    told: BTreeSet<ActorId>,
    /// It has been answered, or words came with it.
    spoken_for: bool,
}

/// Where somebody else has laid theirs.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub actor: ActorId,
    pub place: String,
    pub point: Vec3,
    /// Counts up, so that the host sees two that are alike as two.
    pub number: u64,
}

/// A promise to be somewhere when the player comes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meeting {
    pub place_id: PlaceId,
    pub place: String,
    pub point: Vec3,
    /// The bell it was set at, or `None` for at once.
    pub office: Option<Office>,
    /// In game days.
    pub due: f64,
    pub stage: MeetingStage,
}

/// How far a [`Meeting`] has come. The times are game days.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MeetingStage {
    /// Agreed, and not yet time to go.
    Agreed,
    /// On the way there.
    Going,
    /// There, since then.
    Waiting(f64),
    /// The player came, and they stay until then.
    Met(f64),
}

impl CityMap {
    pub fn finger(&self) -> Option<&Finger> {
        self.finger.as_ref()
    }

    pub fn readers(&self) -> &[ActorId] {
        &self.readers
    }

    pub fn answer(&self) -> Option<&Answer> {
        self.answer.as_ref()
    }

    pub fn meetings(&self) -> &BTreeMap<ActorId, Meeting> {
        &self.meetings
    }

    pub fn is_held(&self) -> bool {
        self.held
    }
}

/// The player takes the map up, or puts it away with the finger and the answer.
pub fn hold(world: &mut World, now: f64, held: bool) {
    see_it_go(world, now);
    let map = &mut world.city_map;
    map.held = held;
    map.finger = None;
    map.over.clear();
    map.answer = None;
    map.readers.clear();
    map.next_look_at = f64::NEG_INFINITY;
}

/// The player lays a finger on the map, at this place of the plan. On the
/// same place again it is the same finger, and nothing new to anybody.
pub fn lay_finger(world: &mut World, now: f64, x: f64, z: f64) {
    if !world.city_map.held || !x.is_finite() || !z.is_finite() {
        return;
    }
    let nearest = nearest_public(world, x, z);
    let on_it = nearest
        .as_ref()
        .is_some_and(|(_, far)| *far <= ON_THE_PLACE_M);
    let place = nearest.map(|(entry, _)| (entry.id.clone(), entry.name.clone()));
    let map = &mut world.city_map;
    if let Some(finger) = &mut map.finger
        && finger.place == place
        && finger.on_it == on_it
    {
        (finger.x, finger.z) = (x, z);
        return;
    }
    see_it_go(world, now);
    world.city_map.finger = Some(Finger {
        x,
        z,
        place,
        on_it,
        since: now,
        told: BTreeSet::new(),
        spoken_for: false,
    });
}

pub fn lift_finger(world: &mut World, now: f64) {
    see_it_go(world, now);
    world.city_map.finger = None;
}

/// A finger that lay still for a moment has been seen, and whoever saw it is told at the latest when
/// it is lifted: the player's words about it may still be on their way from the microphone.
fn see_it_go(world: &mut World, now: f64) {
    let lain = world.city_map.finger.as_ref().map(|finger| now - finger.since);
    if lain.is_some_and(|lain| lain >= SEEN_AFTER_SECONDS) {
        tell(world);
    }
}

/// The finger is over this place of the plan and not on it, or nowhere over the map. Nobody but the
/// player is told.
pub fn finger_over(world: &mut World, at: Option<(f64, f64)>) {
    let named = at
        .filter(|(x, z)| world.city_map.held && x.is_finite() && z.is_finite())
        .and_then(|(x, z)| nearest_public(world, x, z))
        .map(|(entry, far)| in_words(&entry.name, far <= ON_THE_PLACE_M));
    world.city_map.over = named.unwrap_or_default();
}

/// "The Bellstand", "near The Bellstand".
fn in_words(name: &str, on_it: bool) -> String {
    if on_it {
        name.to_string()
    } else {
        format!("near {name}")
    }
}

/// The named place nearest this spot of the plan, and how far off it is. Not
/// anybody's door, which is not for a map to tell of, and not a whole ward
/// while there is a place to name.
pub(crate) fn nearest_public(world: &World, x: f64, z: f64) -> Option<(&PlaceEntry, f64)> {
    let spot = Vec3::new(x, crate::WALK_Y, z);
    let far = |entry: &PlaceEntry| f64::hypot(entry.point.x - x, entry.point.z - z);
    // Whole wards come last, and a square counts for as much nearer than it is as a finger is broad.
    let rank = |entry: &PlaceEntry, d: f64| {
        let square = if entry.coarse {
            A_SQUARES_BREADTH_M
        } else {
            0.0
        };
        (entry.ward.is_none(), d - square)
    };
    let mut best: Option<(&PlaceEntry, f64)> = None;
    for entry in world.places.entries_within(spot, NEAR_THE_PLACE_M) {
        if world.places.owner_of_home(&entry.id).is_some() {
            continue;
        }
        let d = far(entry);
        let nearer =
            best.is_none_or(|(have, at)| (rank(entry, d), &entry.id) < (rank(have, at), &have.id));
        if nearer {
            best = Some((entry, d));
        }
    }
    best
}

/// Those who can see what is pointed at: who think, and stand within a hand's
/// reach of the player with no wall between, the nearest [`READERS_MAX`].
fn look_round(world: &World, player: &ActorId) -> Vec<ActorId> {
    let at = world.characters[player].position_m();
    world
        .characters_within(at, crate::ITEM_INTERACTION_RADIUS_M, Some(player))
        .into_iter()
        .filter(|id| {
            let character = &world.characters[id];
            character.control().is_llm() && within_hands_reach(world, at, character.position_m())
        })
        .take(READERS_MAX)
        .collect()
}

/// Whoever sees the finger and has not been told of it is told, and learns
/// the way there as they would from [`crate::actions`]' `tell_way`. Called
/// before the player's words reach anybody, so that "here" has a meaning.
pub(crate) fn tell(world: &mut World) {
    let Some(player) = world.player_id().cloned() else {
        return;
    };
    if !world.city_map.held {
        return;
    }
    world.city_map.readers = look_round(world, &player);
    let Some(finger) = &mut world.city_map.finger else {
        return;
    };
    finger.spoken_for = true;
    let finger = finger.clone();
    for reader in world.city_map.readers.clone() {
        if finger.told.contains(&reader) {
            continue;
        }
        let line = format!(
            "{} lays a finger on {} on the map they hold out.",
            cap_first(&identify_ids(world, &reader, &player)),
            spot_in_words(world, &finger, &reader)
        );
        let character = world.characters.get_mut(&reader).expect("a reader is here");
        if let Some((id, _)) = &finger.place {
            character.state.places_known.insert(id.clone());
        }
        character.notify_percept(line);
        if let Some(finger) = &mut world.city_map.finger {
            finger.told.insert(reader);
        }
    }
}

/// "The Bellstand (pl_x2vw)", "a spot near The Bellstand (pl_x2vw)".
fn spot_in_words(world: &World, finger: &Finger, reader: &ActorId) -> String {
    let mut words = match &finger.place {
        Some((id, name)) if finger.on_it => format!("{name} ({id})"),
        Some((id, name)) => format!("a spot near {name} ({id})"),
        None => "a spot with no name to it".to_string(),
    };
    let near = |point: Vec3, m: f64| f64::hypot(point.x - finger.x, point.z - finger.z) <= m;
    if world
        .places
        .home_of(reader)
        .is_some_and(|home| near(home.point, ON_THE_PLACE_M))
    {
        words.push_str(", by your own door");
    }
    if near(world.characters[reader].position_m(), ON_THE_PLACE_M) {
        words.push_str(", where you are standing now");
    }
    words
}

/// The sheet's line for whoever sees the map now.
pub(crate) fn sheet_line(world: &World, reader: &ActorId) -> Option<String> {
    let player = world.player_id()?;
    let map = &world.city_map;
    if !map.held || !map.readers.contains(reader) {
        return None;
    }
    let who = cap_first(&identify_ids(world, reader, player));
    Some(match &map.finger {
        Some(finger) => format!(
            "{who} holds out a map of the whole city. Their finger rests on {}.",
            spot_in_words(world, finger, reader)
        ),
        None => format!(
            "{who} holds out a map of the whole city. Their finger rests on nothing just now."
        ),
    })
}

/// The sheet's line about the promise they have made.
pub(crate) fn meeting_line(world: &World, actor: &ActorId) -> Option<String> {
    let player = world.player_id()?;
    let meeting = world.city_map.meetings.get(actor)?;
    let whom = identify_ids(world, actor, player);
    let place = format!("{} ({})", meeting.place, meeting.place_id);
    Some(match meeting.stage {
        MeetingStage::Agreed => format!(
            "You promised to meet {whom} at {place} at {}. You set off in time by yourself.",
            when(meeting, world)
        ),
        MeetingStage::Going => {
            format!("You are on your way to {place}, to meet {whom} as you promised.")
        }
        MeetingStage::Waiting(_) => {
            format!("You are at {place}, waiting for {whom}, who is to meet you here.")
        }
        MeetingStage::Met(_) => format!("You have met {whom} at {place}, as you promised."),
    })
}

fn when(meeting: &Meeting, world: &World) -> String {
    match meeting.office {
        Some(office) => ringing(office, meeting.due, world.current_time),
        None => "once".to_string(),
    }
}

/// Whether they could set a meeting now: they see the map, or did within the
/// hour, and the player is in earshot.
pub(crate) fn may_agree(world: &World, actor: &ActorId) -> bool {
    let map = &world.city_map;
    if map.shown.is_empty() && map.readers.is_empty() {
        return false;
    }
    let Some(player) = world.player_id() else {
        return false;
    };
    let recent = map.readers.contains(actor)
        || map.shown.get(actor).is_some_and(|seen| {
            world
                .current_time
                .is_some_and(|time| time.game_days() - seen <= TALK_OF_IT_GAME_HOURS * HOUR)
        });
    let (a, b) = (&world.characters[actor], &world.characters[player]);
    recent
        && a.position_m().distance(b.position_m()) <= HEARING_RADIUS_M
        && world.hears_between(a.position_m(), b.position_m())
}

/// The place behind a handle, if this is a handle they hold.
fn known_place<'w>(
    world: &'w World,
    actor: &ActorId,
    place_id: &PlaceId,
) -> Result<&'w PlaceEntry, ActionError> {
    world
        .places
        .get(place_id)
        .filter(|_| {
            world.characters[actor]
                .state
                .places_known
                .contains(place_id)
        })
        .ok_or_else(|| {
            ActionError::new(
                ActionErrorCode::UnknownPlace,
                format!(
                    "you know no place with id '{place_id}' (places_you_know lists those you know)"
                ),
            )
        })
}

/// `point_on_map`: their own finger on the player's map.
pub(crate) fn point_on_map(
    world: &mut World,
    actor: &ActorId,
    place_id: PlaceId,
) -> Result<String, ActionError> {
    let player = world.player_id().cloned();
    let player =
        player.filter(|player| world.city_map.held && look_round(world, player).contains(actor));
    let Some(player) = player else {
        return Err(ActionError::new(
            ActionErrorCode::OutOfRange,
            "nobody holds a map before you that you can reach",
        ));
    };
    let entry = known_place(world, actor, &place_id)?;
    let (name, point) = (entry.name.clone(), entry.point);
    let map = &mut world.city_map;
    map.answers += 1;
    map.answer = Some(Answer {
        actor: actor.clone(),
        place: name.clone(),
        point,
        number: map.answers,
    });
    for reader in look_round(world, &player) {
        if reader == *actor {
            continue;
        }
        let line = format!(
            "{} lays a finger on {name} ({place_id}) on the map.",
            cap_first(&identify_ids(world, &reader, actor))
        );
        let character = world.characters.get_mut(&reader).expect("a reader is here");
        character.state.places_known.insert(place_id.clone());
        character.notify_percept(line);
    }
    let own = format!("You laid your finger on {name} on the map before you.");
    let character = world.characters.get_mut(actor).expect("the actor is here");
    character.remember_percept(own);
    world
        .characters
        .get_mut(&player)
        .expect("the player is here")
        .state
        .places_known
        .insert(place_id);
    Ok(format!(
        "{} points at {name} on the map",
        world.characters[actor].name()
    ))
}

/// `agree_to_meet`: a promise the body keeps.
pub(crate) fn agree_to_meet(
    world: &mut World,
    actor: &ActorId,
    place_id: PlaceId,
    at: &str,
) -> Result<String, ActionError> {
    let refuse = |code, why: String| Err(ActionError::new(code, why));
    if !may_agree(world, actor) {
        return refuse(
            ActionErrorCode::OutOfRange,
            "nobody here has shown you a place on a map to meet at".to_string(),
        );
    }
    if world.custody.holds(actor) || world.custody.is_escorting(actor) {
        return refuse(
            ActionErrorCode::InCustody,
            "your time is the law's just now, and not yours to promise".to_string(),
        );
    }
    if world.characters[actor].state.leaving_city {
        return refuse(
            ActionErrorCode::LeavingCity,
            "your party is leaving the city, so you could not keep it".to_string(),
        );
    }
    let Some(time) = world.current_time else {
        return refuse(
            ActionErrorCode::InvalidAction,
            "there are no bells here to meet by".to_string(),
        );
    };
    let entry = known_place(world, actor, &place_id)?;
    let (name, point) = (entry.name.clone(), entry.point);
    let owner = world.places.owner_of_home(&place_id);
    if owner.is_some_and(|owner| owner != actor) {
        return refuse(
            ActionErrorCode::InvalidArguments,
            "that is somebody else's door: name a place in the city, or your own".to_string(),
        );
    }
    let office = match at.trim().to_ascii_lowercase().as_str() {
        "now" | "at once" | "right away" => None,
        named => match Office::from_config_name(named).filter(|o| OFFICES.contains(o)) {
            Some(office) => Some(office),
            None => {
                let names: Vec<&str> = OFFICES.iter().map(|office| office.label()).collect();
                return refuse(
                    ActionErrorCode::InvalidArguments,
                    format!(
                        "\"when\" is \"now\" or one of these bells: {}",
                        names.join(", ")
                    ),
                );
            }
        },
    };
    let abed = matches!(time.office, Office::Snuffing | Office::Watch);
    if office.is_none() && abed {
        return refuse(
            ActionErrorCode::InvalidAction,
            "the curfew has rung: name a bell of the day instead".to_string(),
        );
    }
    let gates = office.unwrap_or(time.office).gates_are_shut();
    if let Some(gate) = gate_leaves::shutting_out(point).filter(|_| gates) {
        return refuse(
            ActionErrorCode::NoRoute,
            format!("{name} lies outside {}, which is shut then", gate.place),
        );
    }
    let position = world.characters[actor].position_m();
    if walk_seconds(world, position, point).is_none() {
        return refuse(
            ActionErrorCode::NoRoute,
            format!("no way through the streets leads to {name} from where you stand"),
        );
    }
    let due = office.map_or(time.game_days(), |office| time.next_ringing(office));
    if things::errand_live(world, actor, due).is_some() {
        return refuse(
            ActionErrorCode::InvalidAction,
            "you have something to carry at that hour: name another".to_string(),
        );
    }
    let meeting = Meeting {
        place_id: place_id.clone(),
        place: name.clone(),
        point,
        office,
        due,
        stage: if office.is_none() {
            MeetingStage::Going
        } else {
            MeetingStage::Agreed
        },
    };
    let hour = when(&meeting, world);
    world.city_map.meetings.insert(actor.clone(), meeting);
    let player = world
        .player_id()
        .cloned()
        .expect("a map has somebody to hold it");
    let whom = identify_ids(world, actor, &player);
    let character = world.characters.get_mut(actor).expect("the actor is here");
    // The promise takes the place of wherever they were sending themselves.
    if office.is_none()
        && matches!(
            character.state.intent.as_ref().map(|intent| &intent.target),
            Some(IntentTarget::Place { .. })
        )
    {
        character.state.intent = None;
    }
    character.remember_percept(format!("You promised to meet {whom} at {name} at {hour}."));
    Ok(format!(
        "{} promises to meet {} at {name} at {hour}",
        world.characters[actor].name(),
        world.characters[&player].name()
    ))
}

/// Where the promise has this body go and stay, from when it is time to leave
/// until it is over ([`crate::round`]'s rung after the dated errand).
pub(crate) fn bound_for(world: &World, actor: &ActorId) -> Option<Vec3> {
    let meeting = world.city_map.meetings.get(actor)?;
    (meeting.stage != MeetingStage::Agreed).then_some(meeting.point)
}

/// They said they would come at once. Nothing needs to excuse them from the
/// talk they said it in.
pub(crate) fn goes_at_once(world: &World, actor: &ActorId) -> bool {
    let meeting = world.city_map.meetings.get(actor);
    meeting.is_some_and(|m| m.office.is_none() && m.stage == MeetingStage::Going)
}

/// How long the walk takes, or `None` where no street leads.
fn walk_seconds(world: &World, from: Vec3, to: Vec3) -> Option<f64> {
    let nav = world.nav.as_deref()?;
    let (start, goal) = (
        nav.nearest_node(from.x, from.z)?,
        nav.nearest_node(to.x, to.z)?,
    );
    let flat = |a: Vec3, b: Vec3| f64::hypot(a.x - b.x, a.z - b.z);
    let street = nav.cached_distance_m(start, goal)?;
    let tail = flat(to, nav.node_point(goal));
    // The walk ends at the street node where the place itself is no ground to stand on.
    if tail > PLACE_ARRIVE_RADIUS_M && !nav.is_walkable(to.x, to.z) {
        return None;
    }
    let metres = flat(from, nav.node_point(start)) + street + tail;
    Some(metres * WALK_FACTOR / WALK_SPEED_MPS)
}

/// Whether they stand where a meeting is.
pub(crate) fn is_there(world: &World, position: Vec3, point: Vec3) -> bool {
    match world.nav.as_deref() {
        Some(nav) => crate::round::at_post(nav, position, point, PLACE_ARRIVE_RADIUS_M),
        None => position.distance(point) <= PLACE_ARRIVE_RADIUS_M,
    }
}

/// What a tick has to say, and whom it gives the turn.
#[derive(Debug, Default, PartialEq)]
pub struct Told {
    pub lines: Vec<String>,
    pub turns: Vec<ActorId>,
}

/// Look at the people round the map and at the promises, a few times a
/// second. `turned_to` is whom the player faces or talks with, and
/// `player_speaks` whether words are on their way.
pub fn tick(
    world: &mut World,
    clock: &WorldClock,
    now: f64,
    turned_to: Option<&ActorId>,
    player_speaks: bool,
) -> Told {
    let mut told = Told::default();
    let map = &world.city_map;
    if (!map.held && map.meetings.is_empty() && map.shown.is_empty()) || now < map.next_look_at {
        return told;
    }
    world.city_map.next_look_at = now + LOOK_SECONDS;
    let Some(player) = world.player_id().cloned() else {
        return told;
    };
    let days = clock.game_days(now);
    if world.city_map.held {
        let readers = look_round(world, &player);
        for reader in &readers {
            world.city_map.shown.insert(reader.clone(), days);
        }
        world.city_map.readers = readers;
        let waited =
            world.city_map.finger.as_ref().is_some_and(|finger| {
                !finger.spoken_for && now - finger.since >= WORD_FIRST_SECONDS
            });
        if waited && !player_speaks {
            tell(world);
            // A finger for the one they face. Nobody else is asked anything.
            let asked = turned_to.filter(|id| world.city_map.readers.contains(id));
            told.turns.extend(asked.cloned());
        }
    }
    world
        .city_map
        .shown
        .retain(|_, seen| days - *seen <= TALK_OF_IT_GAME_HOURS * HOUR);
    keep_promises(world, clock, now, &player, &mut told);
    told
}

fn keep_promises(
    world: &mut World,
    clock: &WorldClock,
    now: f64,
    player: &ActorId,
    told: &mut Told,
) {
    if world.city_map.meetings.is_empty() {
        return;
    }
    let time = clock.at(now);
    let days = time.game_days();
    let days_a_second = clock.scale() / clock.seconds_per_day();
    let curfew = matches!(time.office, Office::Snuffing | Office::Watch);
    let player_at = world.characters[player].position_m();
    for (actor, mut meeting) in world.city_map.meetings.clone() {
        let Some(character) = world
            .characters
            .get(&actor)
            .filter(|_| world.is_present(&actor))
        else {
            world.city_map.meetings.remove(&actor);
            continue;
        };
        let (name, position) = (character.name().to_string(), character.position_m());
        let there = is_there(world, position, meeting.point);
        let whom = identify(character, &world.characters[player]);
        let place = meeting.place.clone();
        let was = meeting.stage;
        // How it ended, if it did: for their own memory, and for the log.
        let mut over: Option<String> = None;
        match meeting.stage {
            MeetingStage::Agreed => {
                let walk = walk_seconds(world, position, meeting.point).unwrap_or(0.0);
                let early = walk * days_a_second + EARLY_GAME_HOURS * HOUR;
                if days >= meeting.due - early.min(EARLY_GAME_HOURS_MAX * HOUR) {
                    meeting.stage = MeetingStage::Going;
                }
            }
            MeetingStage::Going if there => {
                meeting.stage = MeetingStage::Waiting(days);
                let line = format!("You have come to {place}, where you are to meet {whom}.");
                let character = world.characters.get_mut(&actor).expect("they are here");
                character.remember_percept(line);
            }
            MeetingStage::Going if days > meeting.due + 3.0 * WAIT_GAME_HOURS * HOUR => {
                over = Some(format!(
                    "You never got to {place}, where you had promised to meet {whom}."
                ));
            }
            MeetingStage::Waiting(since) => {
                let near = there
                    && position.distance(player_at) <= MET_WITHIN_M
                    && world.hears_between(position, player_at);
                if near {
                    meeting.stage = MeetingStage::Met(days + MET_GAME_HOURS * HOUR);
                    let line = format!(
                        "{} has come to {place} to meet you, as you agreed.",
                        cap_first(&whom)
                    );
                    let character = world.characters.get_mut(&actor).expect("they are here");
                    character.notify_percept(line);
                    told.turns.push(actor.clone());
                } else if days > since.max(meeting.due) + WAIT_GAME_HOURS * HOUR {
                    over = Some(format!(
                        "You waited at {place} for {whom}, as you had agreed, and they never came."
                    ));
                }
            }
            MeetingStage::Met(until) if days > until => {
                world.city_map.meetings.remove(&actor);
                continue;
            }
            MeetingStage::Going | MeetingStage::Met(_) => {}
        }
        // Before a meeting at the first bells of the day it is still night, and that ends nothing.
        let too_late = curfew && days > meeting.due;
        if over.is_none() && too_late && !matches!(meeting.stage, MeetingStage::Agreed) {
            if matches!(meeting.stage, MeetingStage::Met(_)) {
                world.city_map.meetings.remove(&actor);
                continue;
            }
            over = Some(format!(
                "The curfew rang before {whom} came to meet you at {place}."
            ));
        }
        if let Some(line) = over {
            world.city_map.meetings.remove(&actor);
            let character = world.characters.get_mut(&actor).expect("they are here");
            character.remember_percept(line.clone());
            // A promise one of the two did not keep is remembered for longer than an hour.
            if !character.state.memories.contains(&line) {
                character.state.memories.push(line);
            }
            told.lines.push(format!(
                "[map] {name}'s meeting at {place} is over, and nobody met"
            ));
            continue;
        }
        if was != meeting.stage {
            told.lines.push(format!(
                "[map] {name} and the meeting at {place}: {:?}",
                meeting.stage
            ));
            world.city_map.meetings.insert(actor, meeting);
        }
    }
}

/// What the host shows of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CityMapView {
    pub finger: Option<FingerView>,
    /// What the finger is over, in the same words, before it is laid down. Empty where there is nothing.
    pub over: String,
    /// Who sees the map now, nearest first.
    pub readers: Vec<ActorId>,
    pub answer: Option<AnswerView>,
    pub meetings: Vec<MeetingView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FingerView {
    pub point: Vec3,
    /// "The Bellstand", "near The Bellstand".
    pub words: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnswerView {
    pub actor_id: ActorId,
    /// As the player knows them.
    pub who: String,
    pub place: String,
    pub point: Vec3,
    pub number: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeetingView {
    pub actor_id: ActorId,
    pub who: String,
    pub place: String,
    pub point: Vec3,
    /// "Lamplight", "Dayspring, day 3", "now".
    pub when: String,
    /// The bell it is set at, or when they said that they would come at once, in game days.
    pub due: f64,
}

/// The map as the player sees it. Empty where there is nothing to show.
pub fn view(world: &World, player: &ActorId) -> CityMapView {
    let map = &world.city_map;
    let who = |id: &ActorId| identify(&world.characters[player], &world.characters[id]);
    let here = |id: &ActorId| world.characters.contains_key(id);
    CityMapView {
        finger: map.finger.as_ref().map(|finger| FingerView {
            point: Vec3::new(finger.x, crate::WALK_Y, finger.z),
            words: (finger.place.as_ref())
                .map(|(_, name)| in_words(name, finger.on_it))
                .unwrap_or_default(),
        }),
        over: map.over.clone(),
        readers: map.readers.clone(),
        answer: map
            .answer
            .as_ref()
            .filter(|answer| here(&answer.actor))
            .map(|answer| AnswerView {
                actor_id: answer.actor.clone(),
                who: who(&answer.actor),
                place: answer.place.clone(),
                point: answer.point,
                number: answer.number,
            }),
        meetings: map
            .meetings
            .iter()
            .filter(|(id, meeting)| here(id) && !matches!(meeting.stage, MeetingStage::Met(_)))
            .map(|(id, meeting)| MeetingView {
                actor_id: id.clone(),
                who: who(id),
                place: meeting.place.clone(),
                point: meeting.point,
                when: match meeting.office {
                    Some(office) => ringing(office, meeting.due, world.current_time),
                    None => "now".to_string(),
                },
                due: meeting.due,
            })
            .collect(),
    }
}
