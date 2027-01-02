//! Who else lives over the Ox (`features/implemented/eget_rum.md`, R5), and what they come
//! to know of the lodger behind the red door.
//!
//! Four of the tavern's people have their beds on the same corridor. They go
//! up when the pot is put out and come down at sunrise, by the one stair, and
//! the third step of it creaks. Whoever lives there hears it, the player too.
//! So a lodger who comes in from the street in the night is heard, now and
//! then, by those who sleep lightly, and that is remembered for a week
//! ([`Homecoming`]). Whoever sat in the taproom all evening came home when
//! they came in, and nobody thinks twice about the stair.
//!
//! They get used to the player by meeting them, in the corridor, on the stair
//! or downstairs, a little more each day ([`Known`]): a stranger gets a nod, a
//! face gets a word with it, and a neighbour a kind one. That needs no model,
//! and there is one greeting between two bells. With a model, what they know
//! of the lodger is a paragraph on their prompts alone ([`briefing`]).
//!
//! Their doors have no locks, and one knocks ([`knock`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    actions::apply_action,
    clock::{Office, WorldTime},
    error::{ActionError, ActionErrorCode},
    event::DomainEvent,
    ids::ActorId,
    math::Vec3,
    nav::NavData,
    perception::{cap_first, identify_ids},
    rooms::Rooms,
    tenancy::{self, HOST},
    world::World,
};

/// One who lives there.
pub struct Neighbour {
    pub id: &'static str,
    /// Their door in `rooms.json`.
    pub door: &'static str,
    /// What it is called on the prompt of whoever lives behind it.
    colour: &'static str,
    /// The node beside their bed, in `rooms.json`, where they are while they
    /// lie in it.
    bed: &'static str,
    /// In how many nights of ten the step wakes them.
    ears: u64,
}

/// Gude Mere and her girl Lise, Rohese Dunn and Jonet Pell.
pub const NEIGHBOURS: [Neighbour; 4] = [
    Neighbour {
        id: "p001l",
        door: "ox_mere_door",
        colour: "blue",
        bed: "ox_gude_bed",
        ears: 5,
    },
    Neighbour {
        id: "p001f",
        door: "ox_mere_door",
        colour: "blue",
        bed: "ox_lise_bed",
        ears: 3,
    },
    Neighbour {
        id: "p001d",
        door: "ox_dunn_door",
        colour: "green",
        bed: "ox_rohese_bed",
        ears: 6,
    },
    Neighbour {
        id: "p001m",
        door: "ox_pell_door",
        colour: "ochre",
        bed: "ox_jonet_bed",
        ears: 9,
    },
];

/// The stair and the corridor, in `rooms.json`.
const STAIR: &str = "ox_stair";
/// A body past the third step stands higher than this.
const STEP_Y: f64 = 1.6;
/// Nobody goes past it by more than this between two looks, but by a load or
/// a teleport, and that makes no sound.
const STRIDE_M: f64 = 0.9;
/// The sound of it, and of a hand on a door, in the catalog.
pub const CREAK: &str = "stair_creak";
pub const KNOCK: &str = "door_knock";
/// So near the place beside it one is in bed.
const AT_BED_M: f64 = 0.35;
/// Whoever is over this is upstairs.
const UP_Y: f64 = 4.0;
/// The corridor, and the floor below, are greeted over so far.
const MEET_M: f64 = 3.2;
/// So many homecomings are remembered.
pub const REMEMBERED: usize = 7;
/// After so many days of meeting, somebody is a neighbour.
const DAYS_TO_KNOW: u32 = 3;

/// What those who live there have noticed of the lodger.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Neighbours {
    /// The last nights the lodger came home late, oldest first.
    pub homecomings: Vec<Homecoming>,
    pub known: BTreeMap<ActorId, Known>,
    /// How high whoever is on the stair stood when it was last looked.
    stood: BTreeMap<ActorId, f64>,
    /// Since when the lodger has been in the house, in game days, or `None`
    /// while they are out.
    within: Option<f64>,
}

/// The lodger came in from the street in the night, and up the stair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Homecoming {
    /// When they came in, in game days.
    pub at: f64,
    /// Who knows of it.
    pub heard: Vec<ActorId>,
    /// Who of them has said so to the lodger.
    pub told: Vec<ActorId>,
}

/// How well one of them knows the lodger.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Known {
    /// On how many days they have met.
    pub days: u32,
    /// The last of those.
    day: i64,
    /// Between which two bells they last greeted each other.
    greeted: i64,
}

/// What somebody is to a neighbour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terms {
    Stranger,
    Face,
    Neighbour,
}

impl Known {
    /// Somebody who has met the lodger on so many days.
    pub fn met(days: u32) -> Self {
        Self {
            days,
            ..Self::default()
        }
    }

    pub fn terms(&self) -> Terms {
        match self.days {
            0 => Terms::Stranger,
            days if days < DAYS_TO_KNOW => Terms::Face,
            _ => Terms::Neighbour,
        }
    }
}

/// From the curfew until the kindling the stair is heard.
fn is_night(at: f64) -> bool {
    !(5.0 / 24.0..21.0 / 24.0).contains(&(at - at.floor()))
}

/// A night goes from one noon to the next.
fn night_of(at: f64) -> i64 {
    (at - 0.5).floor() as i64
}

/// In how many bells from the first day on. The Snuffing goes on over midnight.
fn bell(time: WorldTime) -> i64 {
    let past_midnight = time.office == Office::Snuffing && time.fraction < 0.5;
    (time.day - i64::from(past_midnight)) * 7 + time.office as i64
}

/// The hour as one says it: "two in the morning".
fn spoken(at: f64) -> String {
    const HOURS: [&str; 12] = [
        "twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven",
    ];
    let hour = ((at - at.floor()) * 24.0).floor() as usize;
    match hour {
        0 => "midnight".into(),
        1..12 => format!("{} in the morning", HOURS[hour]),
        12 => "noon".into(),
        _ => format!("{} at night", HOURS[hour - 12]),
    }
}

pub(crate) fn space_of(world: &World, who: &ActorId) -> Option<String> {
    let nav = world.nav.as_deref()?;
    let space = nav
        .rooms()
        .space_of(world.characters.get(who)?.position_m())?;
    Some(nav.rooms().spaces[space].id.clone())
}

fn is_up(world: &World, who: &ActorId) -> bool {
    let at = world.characters.get(who).map(|who| who.position_m().y);
    at.is_some_and(|y| y > UP_Y)
        && space_of(world, who).is_some_and(|space| space.starts_with("ox_"))
}

/// Where somebody who lives there sleeps, beside their bed. They have no
/// house that anybody else knows of.
pub(crate) fn bed_of(nav: &NavData, who: &ActorId) -> Option<Vec3> {
    let one = NEIGHBOURS.iter().find(|one| one.id == who.as_str())?;
    let mut nodes = nav.rooms().nodes.iter();
    nodes.find(|node| node.id == one.bed).map(|node| node.at)
}

/// Whether somebody lies in their bed: their round sends them there to sleep,
/// by night or for an afternoon.
pub fn is_abed(world: &World, who: &ActorId) -> bool {
    let bed = world.nav.as_deref().and_then(|nav| bed_of(nav, who));
    let free = || world.is_present(who) && !world.custody.holds(who);
    let body = world.characters.get(who);
    bed.zip(body).is_some_and(|(bed, body)| {
        !body.is_walking() && body.position_m().distance(bed) < AT_BED_M && free()
    })
}

/// Everybody who lives there.
pub(crate) fn all() -> impl Iterator<Item = ActorId> {
    NEIGHBOURS.iter().map(|one| ActorId::from_raw(one.id))
}

/// Who lies in their bed now, and who of [`NEIGHBOURS`] it is.
pub fn sleepers(world: &World) -> impl Iterator<Item = (usize, ActorId)> + '_ {
    let all = NEIGHBOURS.iter().enumerate();
    let all = all.map(|(k, one)| (k, ActorId::from_raw(one.id)));
    all.filter(|(_, who)| is_abed(world, who))
}

/// Whether somebody of the house is there and free to look up.
fn is_about(world: &World, who: &ActorId) -> bool {
    world.is_present(who) && !world.custody.holds(who) && !is_abed(world, who)
}

/// Look at the stair and at who meets whom. Every poll.
pub fn tick(world: &mut World) {
    let (Some(time), Some(player)) = (world.current_time, world.player_id().cloned()) else {
        return;
    };
    if world.tenancy.is_none() {
        return;
    }
    let house = NEIGHBOURS.iter().map(|one| ActorId::from_raw(one.id));
    let house: Vec<ActorId> = house.chain([ActorId::from_raw(HOST)]).collect();
    let came_in = comes_in(world, &player, time.game_days());
    for who in house.iter().chain([&player]) {
        if climbs(world, who, &player) == Some(true) && *who == player {
            comes_home(world, &player, &house, came_in);
        }
    }
    if tenancy::is_let(world) {
        for (k, who) in house.iter().take(NEIGHBOURS.len()).enumerate() {
            meets(world, k, who, &player, time);
        }
    }
}

/// Since when the lodger is in the house. The street is out.
fn comes_in(world: &mut World, player: &ActorId, now: f64) -> f64 {
    let at = world.characters[player].position_m();
    let in_it = crate::round::ox_room::within_the_house(at);
    let Some(tenancy) = world.tenancy.as_mut() else {
        return now;
    };
    let within = &mut tenancy.neighbours.within;
    *within = in_it.then(|| within.unwrap_or(now));
    within.unwrap_or(now)
}

/// Whether `who` has just gone past the step that creaks, up or down. It
/// creaks.
fn climbs(world: &mut World, who: &ActorId, player: &ActorId) -> Option<bool> {
    let at = world.characters.get(who)?.position_m();
    let on_it = space_of(world, who).as_deref() == Some(STAIR);
    let stood = &mut world.tenancy.as_mut()?.neighbours.stood;
    let before = if on_it {
        stood.insert(who.clone(), at.y)?
    } else {
        stood.remove(who)?
    };
    let up = at.y > STEP_Y;
    if !on_it || up == (before > STEP_Y) || (at.y - before).abs() > STRIDE_M {
        return None;
    }
    creak(world, at, player);
    Some(up)
}

/// The step gives way a little. That is for the player alone: those who live
/// there know it, and nobody is to turn round for it.
fn creak(world: &mut World, at: Vec3, player: &ActorId) {
    sounds(world, CREAK, at, &[player]);
}

/// A sound of the house, for those of `who` that are near enough.
pub(crate) fn sounds(world: &mut World, sound: &str, at: Vec3, who: &[&ActorId]) {
    let Some(sound) = world.sound_catalog.get(sound).cloned() else {
        return;
    };
    if !world.sounds_enabled {
        return;
    }
    let far = sound.audible_distance;
    let near = |who: &&&ActorId| world.characters[**who].position_m().distance(at) <= far;
    let hears = who.iter().filter(near).map(|who| (*who).clone()).collect();
    world.emit(DomainEvent::sound(
        sound.sound_class.clone(),
        None,
        sound.sound_id.clone(),
        far,
        at,
        hears,
        Vec::new(),
    ));
}

/// The lodger, who came in from the street `then`, goes up the stair. In the
/// night that is remembered by whoever it wakes, and by those who are still
/// about and see them.
fn comes_home(world: &mut World, player: &ActorId, house: &[ActorId], then: f64) {
    if !is_night(then) || !tenancy::is_home(world) {
        return;
    }
    let night = night_of(then);
    let at = world.characters[player].position_m();
    let mut heard = Vec::new();
    for (k, who) in house.iter().enumerate() {
        let Some(body) = world.characters.get(who) else {
            continue;
        };
        let near = body.position_m().distance(at);
        let knows = match NEIGHBOURS.get(k) {
            _ if !world.is_present(who) || world.custody.holds(who) => false,
            Some(one) if is_abed(world, who) => {
                let luck = (night as u64).wrapping_mul(7).wrapping_add(k as u64 * 3) % 10;
                luck < one.ears
            }
            // Awake, in the house.
            Some(_) => near < 12.0,
            None => near < 9.0,
        };
        if knows {
            heard.push(who.clone());
        }
    }
    let Some(tenancy) = world.tenancy.as_mut() else {
        return;
    };
    let nights = &mut tenancy.neighbours.homecomings;
    match nights.last_mut().filter(|last| night_of(last.at) == night) {
        // Up and down and up again.
        Some(last) if last.at == then => {}
        // Out again and in again: one night, and the last hour of it.
        Some(last) => {
            last.at = then;
            for who in heard {
                if !last.heard.contains(&who) {
                    last.heard.push(who);
                }
            }
        }
        None => nights.push(Homecoming {
            at: then,
            heard,
            told: Vec::new(),
        }),
    }
    let old = nights.len().saturating_sub(REMEMBERED);
    nights.drain(..old);
}

/// The lodger and one of the house come near each other.
fn meets(world: &mut World, k: usize, who: &ActorId, player: &ActorId, time: WorldTime) {
    let Some(body) = world.characters.get(who) else {
        return;
    };
    let (a, b) = (body.position_m(), world.characters[player].position_m());
    if (a.y - b.y).abs() > 1.0 || a.distance(b) > MEET_M {
        return;
    }
    let here = space_of(world, who);
    let inside = here.is_some() || crate::round::ox_room::inside(a);
    if !inside || here != space_of(world, player) || !is_about(world, who) {
        return;
    }
    let Some(tenancy) = world.tenancy.as_mut() else {
        return;
    };
    let known = tenancy.neighbours.known.entry(who.clone()).or_default();
    if known.days > 0 && known.greeted == bell(time) {
        return;
    }
    let terms = known.terms();
    known.greeted = bell(time);
    if known.days == 0 || known.day != time.day {
        (known.days, known.day) = (known.days + 1, time.day);
    }
    let asked = crate::arrears::passed_on(tenancy);
    let late = (!asked).then(|| late_night(tenancy, who, time)).flatten();
    let nod = json!({"kind": "nod", "to": player.as_str()});
    let _ = apply_action(world, who, "gesture", &nod);
    let words = match (late, terms) {
        _ if asked => ASKED[k].to_string(),
        (Some(hour), _) => cap_first(&LATE[k].replace("{hour}", &hour)),
        (None, Terms::Stranger) => return,
        (None, terms) => {
            let lines = match terms {
                Terms::Neighbour => &KNOWN[k],
                _ => &SEEN[k],
            };
            lines[(bell(time) as usize + k) % lines.len()].to_string()
        }
    };
    let said = json!({"text": words, "target": player.as_str()});
    let _ = apply_action(world, who, "say", &said);
}

/// The hour of a night that `who` has heard of and not yet spoken of, when the
/// day has come. It is then spoken of.
fn late_night(tenancy: &mut tenancy::Tenancy, who: &ActorId, time: WorldTime) -> Option<String> {
    if is_night(time.game_days()) {
        return None;
    }
    let last = tenancy.neighbours.homecomings.last_mut()?;
    let fresh = time.game_days() - last.at < 1.0;
    if !fresh || !last.heard.contains(who) || last.told.contains(who) {
        return None;
    }
    last.told.push(who.clone());
    Some(spoken(last.at))
}

/// Gude chatters and laughs at herself, Lise speaks softly and will not be
/// talked over, Rohese asks one blunt question, and Jonet tests every claim.
const SEEN: [[&str; 3]; 4] = [
    [
        "Oh! It is only you. I thought it was the cat, and we have no cat.",
        "Red door, is it not? I am blue. The door, I mean, not me. Well.",
        "Mind the step that groans. It tells on all of us.",
    ],
    [
        "You have the end room. With the chimney.",
        "Mother talks. You need not answer all of it.",
        "I was going first. But go on.",
    ],
    [
        "Is that bed any good?",
        "You eat down here, or do you not eat?",
        "Does he charge you for the candle?",
    ],
    [
        "So. The end room. We shall see how long.",
        "They say you pay by the week. They say many things.",
        "You wipe your feet. I had wondered.",
    ],
];
const KNOWN: [[&str; 3]; 4] = [
    [
        "There you are! I was just saying, and then I forgot what I was saying.",
        "Your room is over the pot, you get all the warmth of it. I am not envious. I am a little.",
        "Sit when you can. Nobody does in this house but the chairs.",
    ],
    [
        "I kept the good bread back for you. Say nothing.",
        "Mother likes you. She drops things when she likes somebody.",
        "It is quieter since you came. I do not know why.",
    ],
    [
        "You look thin. Do you want the end of the pot?",
        "Anything of yours need washing with mine?",
        "Who mends that sleeve for you? Nobody? Leave it by my door.",
    ],
    [
        "Good. You are still here. I said you would be, to somebody who said not.",
        "You keep your word about the rent, I hear. I asked twice.",
        "If you hear spoons at night, that is me. I count them.",
    ],
];
const LATE: [&str; 4] = [
    "Was that you on the stair, at {hour}? I thought it was my conscience!",
    "You came in at {hour}. I have not told anyone.",
    "{hour}. Are you in trouble, or in love?",
    "The step groaned at {hour}. It was not Gude, she was snoring. So. Where does one go, at {hour}?",
];

/// Bertran has been up and asked for the lodger, who owes him.
const ASKED: [&str; 4] = [
    "Bertran was up asking for you. He stood there and folded his apron, twice. It is the rent, I \
     think. Is it the rent?",
    "Bertran asked for you. He did not like asking.",
    "You owe him. Pay him. He will not ask three times, and then he will cry.",
    "So. Bertran says it has been a week. I said, perhaps they are ill. Are you ill?",
];

/// One who lives behind `door` there.
fn behind(door: &str) -> impl Iterator<Item = (usize, ActorId)> + '_ {
    let theirs = NEIGHBOURS.iter().enumerate();
    let theirs = theirs.filter(move |(_, one)| one.door == door);
    theirs.map(|(k, one)| (k, ActorId::from_raw(one.id)))
}

/// Whether whoever stands at `at` knocks at that door rather than opens it:
/// it is a neighbour's, and they are not within.
pub fn knocks(rooms: &Rooms, door: &str, at: Vec3) -> bool {
    let space = || {
        rooms
            .space_of(at)
            .map(|space| rooms.spaces[space].id.as_str())
    };
    NEIGHBOURS.iter().any(|one| one.door == door) && space() == Some(STAIR)
}

/// The player at a neighbour's door, which is shut. Whoever knows them and is
/// awake lets them open it. Otherwise it is no, in a word or two.
pub(crate) fn knock(world: &mut World, player: &ActorId, door: &str) -> Result<(), ActionError> {
    let no = |words: String| Err(ActionError::new(ActionErrorCode::InvalidAction, words));
    let at = world.characters[player].position_m();
    let there = |world: &World| {
        let nav = world.nav.as_deref();
        nav.is_some_and(|nav| knocks(nav.rooms(), door, at))
    };
    if world.tenancy.is_none() || !there(world) {
        return Ok(());
    }
    let home: Vec<(usize, ActorId)> = behind(door)
        .filter(|(_, who)| is_up(world, who) && world.is_present(who))
        .filter(|(_, who)| space_of(world, who).as_deref() != Some(STAIR))
        .collect();
    let mut hear = vec![player];
    hear.extend(home.iter().map(|(_, who)| who));
    sounds(world, KNOCK, at, &hear);
    let tenancy = world.tenancy.as_ref().expect("checked above");
    let Some((k, who)) = home.first() else {
        return no("you knock, and nobody answers".into());
    };
    let awake = || home.iter().filter(|(_, who)| !is_abed(world, who));
    let Some((_, answers)) = awake().next() else {
        const ASLEEP: [&str; 4] = [
            "Whoever it is, I am asleep! Oh. Now I am not.",
            "No.",
            "Is anything on fire? Then go to bed.",
            "I know what hour it is. Do you?",
        ];
        let name = world.characters[who].name();
        return no(format!("“{}”, {name} says through the door", ASLEEP[*k]));
    };
    let known = &tenancy.neighbours.known;
    let knows = |who| known.get(who).is_some_and(|it| it.terms() == Terms::Neighbour);
    if awake().any(|(_, who)| knows(who)) {
        return Ok(());
    }
    let name = world.characters[answers].name();
    no(format!("“Who is it?” {name} does not open"))
}

/// What is on a neighbour's prompt while the red door has a lodger.
pub(crate) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let one = NEIGHBOURS.iter().find(|one| one.id == actor.as_str())?;
    let tenancy = world.tenancy.as_ref()?;
    let lease = tenancy.lease.as_ref()?;
    let who = identify_ids(world, actor, world.player_id()?);
    let known = tenancy.neighbours.known.get(actor);
    let terms = match known.map_or(Terms::Stranger, Known::terms) {
        Terms::Stranger => "You have not met on the stair yet.",
        Terms::Face => "You know them by sight, and nod.",
        Terms::Neighbour => "You meet them every day, and they are a neighbour to you by now.",
    };
    let late = heard_by(tenancy, actor)
        .map(|nights| {
            format!(
                " You heard them come up the stair late: {nights}. You do not know where they \
                 had been."
            )
        })
        .unwrap_or_default();
    Some(format!(
        "You sleep over The Hungry Ox, behind the {} door, and since day {} the red door at the \
         end of your corridor has a lodger: {who}. {terms}{late}",
        one.colour,
        lease.since.floor() as i64,
    ))
}

/// The last three nights that `who` has heard the lodger come home in.
pub(crate) fn heard_by(tenancy: &tenancy::Tenancy, who: &ActorId) -> Option<String> {
    let nights = tenancy.neighbours.homecomings.iter().rev();
    let nights = nights.filter(|night| night.heard.contains(who)).take(3);
    let mut nights: Vec<String> = nights
        .map(|night| format!("at {} on day {}", spoken(night.at), night.at.floor() as i64))
        .collect();
    nights.reverse();
    (!nights.is_empty()).then(|| nights.join(", "))
}

/// The same for the keeper's prompt, where it has its own sentence.
pub(crate) fn seen_by_the_keeper(tenancy: &tenancy::Tenancy, host: &ActorId) -> String {
    heard_by(tenancy, host)
        .map(|nights| format!(" You saw them come in from the street late: {nights}."))
        .unwrap_or_default()
}
