//! Two who come about the room above the Ox (`features/implemented/eget_rum.md`, R8): the
//! woman it was made for, and the one who has a licence for her own beds.
//!
//! Nan, Bertran's mother, comes up the stairs on the first Bellday morning
//! after the room is let, stands before the red door and says what she thinks
//! of it all. From then on she takes the lodger's washing for a spark a week,
//! which her son puts on the rent, for she would never ask him for it. With
//! the linen she leaves word of the rent day, before he has said a thing.
//!
//! Clemence Pike hears that the room is let. She comes to Bertran at his pot
//! and wants a name and a reason, and the day after she comes for the answer.
//! The lodger has until then: they may say that they are family, which those
//! along the corridor will be asked about, let him buy the licence, which costs
//! a spark a week more, or go and tell Nan.
//!
//! Both walk there on their own feet, above their round and below their needs
//! ([`called`]).

use serde::{Deserialize, Serialize};

use crate::{
    arrears,
    clock::{Office, Weekday, WorldTime},
    error::{ActionError, ActionErrorCode},
    ids::ActorId,
    inquiry::counted,
    knowledge::player_in_earshot,
    math::Vec3,
    neighbours::{self, Terms},
    perception::{cap_first, identify_ids},
    sleep::Waking,
    tenancy::{self, Chance, HOST, KEY, LodgingAct, ROOM},
    world::World,
};

/// Bertran's mother.
pub const NAN: &str = "e9nan";
/// The bencher of the Fabric Ward who keeps a licensed lodging.
pub const PIKE: &str = "bn4cp";

const HOUR: f64 = 1.0 / 24.0;
/// How long between two lines of what is said aloud.
const LINE: f64 = 7.0 / 3600.0;
/// Nan sets out when they ring the Kindling, and goes home again at ten, seen
/// or not. So many Belldays she takes the trouble.
const NAN_SETS_OUT: f64 = 5.0 * HOUR;
const NAN_GOES: f64 = 10.0 * HOUR;
const BELLDAYS: u32 = 3;
/// She says it to whoever is so near.
const SPEAKS_M: f64 = 4.5;
const AT_PLACE_M: f64 = 1.2;
/// Clemence Pike sets out within this hour, and has other things to do from
/// then on.
const PIKE_SETS_OUT: f64 = 10.0 * HOUR;
const PIKE_GOES: f64 = 17.0 * HOUR;
/// The word of the room reaches her by then, whoever brings it.
const WORD_TAKES: f64 = 12.0;
/// What the ward wants for a licence, in sparks a week.
const LICENCE: u32 = 1;
/// What Nan wants for the washing.
const WASHING: u32 = 1;
/// So many of the four have to know the lodger for a family.
const WITNESSES: usize = 2;
/// Nan leaves word of the rent so many days before.
const BEFORE: f64 = 1.5;
/// How far from Bertran somebody stands who has come to speak with him.
const FACING_M: f64 = 1.3;

/// Who has been about the room, and what has come of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Callers {
    /// Since when the room has been let, as far as they are concerned.
    since: Option<f64>,
    nan: Nan,
    pike: Pike,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct Nan {
    /// She has said what she thinks.
    been: bool,
    /// How often she has come up for it, and on which day last.
    tries: u32,
    last: i64,
    call: Option<Call>,
    /// How much of it she has said.
    said: usize,
    washing: bool,
    /// The rent day that she has left word of.
    reminded: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct Pike {
    /// When she heard of it.
    heard: Option<f64>,
    /// She has asked, and comes back for the answer.
    asked: bool,
    /// Bertran has told the lodger.
    told: bool,
    answer: Option<Answer>,
    /// The next day on which she comes.
    day: i64,
    call: Option<Call>,
    outcome: Option<Outcome>,
}

/// Somebody on their way, or there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Call {
    to: Vec3,
    /// So many lines of it are said, the last of them then.
    said: usize,
    at: f64,
    knocked: bool,
}

/// What the lodger has said to the question, or had said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Answer {
    Family,
    Licence,
    Nan,
}

/// What came of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Bertran has bought a licence.
    Licensed,
    /// She has written the lodger down as family.
    Family,
    /// Nobody up there knew their name: a licence, and a fine.
    Caught,
    /// Nan has had a word with her.
    LetLie,
}

fn id(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

fn callers(world: &World) -> Option<&Callers> {
    world.tenancy.as_ref().map(|tenancy| &tenancy.callers)
}

fn change(world: &mut World) -> &mut Callers {
    &mut world.tenancy.as_mut().expect("there is a room").callers
}

fn refusal(message: impl Into<String>) -> ActionError {
    ActionError::new(ActionErrorCode::InvalidAction, message)
}

fn is_free(world: &World, who: &ActorId) -> bool {
    world.is_present(who) && !world.custody.holds(who)
}

fn at(world: &World, who: &ActorId) -> Vec3 {
    world.characters[who].position_m()
}

/// Whether the ward has its licence for the bed, which hangs by the door then.
pub fn is_licensed(world: &World) -> bool {
    tenancy::is_let(world)
        && callers(world).is_some_and(|callers| {
            matches!(
                callers.pike.outcome,
                Some(Outcome::Licensed | Outcome::Caught)
            )
        })
}

/// Whether Nan does the lodger's washing, which lies on the stool then.
pub fn is_washed(world: &World) -> bool {
    tenancy::is_let(world) && callers(world).is_some_and(|callers| callers.nan.washing)
}

/// Where somebody's own feet take them about the room, before their round.
pub fn called(world: &World, who: &ActorId) -> Option<Vec3> {
    let callers = callers(world)?;
    let call = match who.as_str() {
        NAN if callers.nan.call.is_some() => callers.nan.call,
        // She goes down to have a word with her as well.
        NAN if callers.pike.answer == Some(Answer::Nan) => {
            let to = callers.pike.call?.to;
            return facing(world, 1).filter(|spot| *spot != to);
        }
        PIKE => callers.pike.call,
        _ => None,
    };
    call.map(|call| call.to)
}

/// A place on open ground to speak with Bertran from, the `k`th there is.
fn facing(world: &World, k: usize) -> Option<Vec3> {
    let nav = world.nav.as_deref()?;
    let host = at(world, &id(HOST));
    let around = (0..8).map(|turn| {
        let way = f64::from(turn) * std::f64::consts::FRAC_PI_4;
        host + Vec3::new(way.cos(), 0.0, way.sin()) * FACING_M
    });
    around
        .filter(|spot| nav.segment_walkable_exact(host, *spot))
        .nth(k * 2)
}

/// Look at who is to come, and go on with what they have to say. Every poll.
pub(crate) fn tick(world: &mut World, player: &ActorId, time: WorldTime) -> Vec<String> {
    if !tenancy::is_home(world) {
        let gone = !tenancy::is_let(world);
        if world.tenancy.is_some() {
            let callers = change(world);
            (callers.nan.call, callers.pike.call) = (None, None);
            if gone && callers.since.is_some() {
                // Nan has had her say. Whoever takes the room again begins anew
                // with the rest of it.
                callers.since = None;
                callers.nan.washing = false;
                callers.pike = Pike::default();
            }
        }
        return Vec::new();
    }
    let now = time.game_days();
    if change(world).since.is_none() {
        change(world).since = Some(now);
        let words = "Bertran of the Ox has let the room over his taproom, and there is no licence \
                     on the door";
        arrears::word(world, player, words, time);
    }
    let mut lines = Vec::new();
    lines.extend(nan_comes(world, player, time));
    nan_leaves_word(world, player, now);
    lines.extend(pike_comes(world, player, time));
    he_tells_of_her(world, player);
    lines
}

// --- Nan --------------------------------------------------------------------

/// What she says at the red door, a line at a time. What the second and the
/// third are depends on how it stands.
fn nans_line(world: &World, k: usize) -> String {
    let lease = world.tenancy.as_ref().and_then(|t| t.lease.as_ref());
    let (owed, late) = lease.map_or((0, false), |lease| (lease.owed, lease.late.is_some()));
    match k {
        0 => "So you're the one. That bed was made for me. I told him I wasn't finished yet, and \
              he went and had oxen painted on it."
            .to_string(),
        1 if late => format!(
            "And you're on his slate, {}. He'll never ask you twice, so I'm asking you once.",
            counted(owed as usize, "spark")
        ),
        1 if owed > 0 => {
            "The first week's on the slate. I know what's on that slate before he does. You'll \
             pay it."
                .to_string()
        }
        1 => "You pay him, I hear. Good. He'd never tell you that he needs it, so I'm telling you."
            .to_string(),
        2 if crate::keepsakes::set_down_by_hand(world) > 0 => {
            "And you've put your things about. It looks as if somebody lives here. Well. That's \
             what it was made for."
                .to_string()
        }
        2 => "There's nothing of yours in it. A room wants something on the sill, or it's only a \
              box with a bed in."
            .to_string(),
        _ => "Here. Two candles. Put one in the window of an evening. I can see it from the Cut, \
              and I like to know that it's lit. And I'll take your washing, if you ask me nicely."
            .to_string(),
    }
}

const NANS_LINES: usize = 4;

fn nan_comes(world: &mut World, player: &ActorId, time: WorldTime) -> Option<String> {
    let (now, nan) = (time.game_days(), id(NAN));
    let Callers {
        since, nan: her, ..
    } = callers(world)?;
    let (since, her) = ((*since)?, her.clone());
    if !is_free(world, &nan) {
        change(world).nan.call = None;
        return None;
    }
    let Some(mut call) = her.call else {
        let hours = (NAN_SETS_OUT..NAN_SETS_OUT + HOUR).contains(&time.fraction);
        let due = !her.been
            && her.tries < BELLDAYS
            && time.weekday == Weekday::Bellday
            && hours
            && time.day > her.last
            && time.day > since.floor() as i64;
        if due {
            let to = arrears::before_door(world)?;
            let her = &mut change(world).nan;
            (her.tries, her.last) = (her.tries + 1, time.day);
            her.call = Some(Call {
                to,
                said: 0,
                at: now,
                knocked: false,
            });
            return Some("[lodging] Nan sets out for the red door".to_string());
        }
        return None;
    };
    if time.fraction >= NAN_GOES || time.day > her.last {
        change(world).nan.call = None;
        return None;
    }
    let here = at(world, &nan);
    if world.characters[&nan].is_walking() || here.distance(call.to) > AT_PLACE_M {
        return None;
    }
    // Before the Dayspring bell she lets people sleep.
    if time.fraction < Office::Dayspring.start_fraction() {
        return None;
    }
    let sees =
        player_in_earshot(world, &nan).is_some() && here.distance(at(world, player)) <= SPEAKS_M;
    if !sees {
        if !call.knocked && neighbours::space_of(world, player).as_deref() == Some(ROOM) {
            call.knocked = true;
            change(world).nan.call = Some(call);
            neighbours::sounds(world, neighbours::KNOCK, here, &[player]);
            let line = "“Well, open up. I've not come up all those stairs to look at a door”, \
                        an old woman says through it"
                .to_string();
            world.rouse = Some(Waking::Roused(line.clone()));
            tenancy::notify_player(world, line);
        }
        return None;
    }
    if her.been {
        // She has said it. She stays a little, for an answer.
        if now - call.at > HOUR * 0.5 {
            change(world).nan.call = None;
        }
        return None;
    }
    if her.said > 0 && now - call.at < LINE {
        return None;
    }
    let words = nans_line(world, her.said);
    tenancy::say_to(world, &nan, player, &words);
    call.at = now;
    let her = &mut change(world).nan;
    her.said += 1;
    her.been = her.said == NANS_LINES;
    her.call = Some(call);
    if !her.been {
        return None;
    }
    let _ = tenancy::give(world, player, "candle", 2);
    let who = identify_ids(world, &nan, player);
    percept(
        world,
        NAN,
        format!(
            "You went up to have a look at {who}, who sleeps in the bed that Bertran made for \
             you, and gave them two candles."
        ),
    );
    Some("[lodging] Nan has said what she thinks of it".to_string())
}

fn percept(world: &mut World, who: &str, words: String) {
    if let Some(body) = world.characters.get_mut(&id(who)) {
        body.notify_percept(words);
    }
}

/// With the clean linen she leaves word of the rent.
fn nan_leaves_word(world: &mut World, player: &ActorId, now: f64) {
    let Some(callers) = callers(world).filter(|callers| callers.nan.washing) else {
        return;
    };
    let reminded = callers.nan.reminded;
    let lease = world.tenancy.as_ref().and_then(|t| t.lease.as_ref());
    let Some(lease) = lease else { return };
    let (due, short) = (lease.due, lease.rent.saturating_sub(lease.ahead));
    let soon = (0.0..BEFORE).contains(&(due - now));
    let home = neighbours::space_of(world, player).as_deref() == Some(ROOM);
    if !soon || reminded == due || short + lease.owed == 0 || !home {
        return;
    }
    let sparks = counted((short + lease.owed) as usize, "spark");
    change(world).nan.reminded = due;
    let day = tenancy::rent_day(due);
    tenancy::notify_player(
        world,
        format!("Nan has left word with the clean linen: {sparks} by {day}"),
    );
}

// --- Clemence Pike ----------------------------------------------------------

/// What is said at Bertran's pot, by whom and to whom.
type Scene = Vec<(&'static str, &'static str, &'static str)>;

const ASKS: [(&str, &str, &str); 3] = [
    (
        PIKE,
        HOST,
        "You've let a bed, Bertran. Mine have a licence on the door. Where's yours?",
    ),
    (HOST, PIKE, "It's not a bed. It's my mother's room."),
    (
        PIKE,
        HOST,
        "And is your mother in it? I'll be back tomorrow, and then I'll have a name, and a reason.",
    ),
];

fn ending(outcome: Outcome, nan_is_there: bool) -> Scene {
    match outcome {
        Outcome::Licensed => vec![
            (PIKE, HOST, "Well, Bertran? A name and a reason."),
            (
                HOST,
                PIKE,
                "It's a lodger. It's a let bed. I'll have the licence.",
            ),
            (
                PIKE,
                HOST,
                "There. That didn't hurt. A spark a week to the ward, and this goes up by the \
                 door, where it can be read.",
            ),
        ],
        Outcome::Family => vec![
            (HOST, PIKE, "It's family. That's who it is. Family."),
            (
                PIKE,
                HOST,
                "So I hear. I asked upstairs. One says a cousin, one says a nephew, and one says \
                 it's none of my business. Family, then. Nobody would invent it as badly as that.",
            ),
        ],
        Outcome::Caught => vec![
            (HOST, PIKE, "It's family. That's who it is. Family."),
            (
                PIKE,
                HOST,
                "I asked upstairs, and not one of them could tell me what your family is called. \
                 That's a let bed with a lie on top of it. The licence, and four sparks for the lie.",
            ),
            (HOST, PIKE, "I said I was no good at it."),
        ],
        Outcome::LetLie if nan_is_there => vec![
            (PIKE, HOST, "Well, Bertran? A name and a reason."),
            (
                NAN,
                PIKE,
                "Clemence Pike. I washed your sheets the year you opened, and I've never said one \
                 word about them to anybody. Shall I?",
            ),
            (
                PIKE,
                NAN,
                "The ward takes no interest in the room. Good day to you, Nan.",
            ),
        ],
        Outcome::LetLie => vec![(
            PIKE,
            HOST,
            "I met your mother in the Cut. The ward takes no interest in the room. Don't ask me \
             why, and don't ask her.",
        )],
    }
}

/// How it will end, as it stands now.
fn outcome(world: &World, answer: Option<Answer>) -> Outcome {
    match answer {
        None | Some(Answer::Licence) => Outcome::Licensed,
        Some(Answer::Nan) => Outcome::LetLie,
        Some(Answer::Family) => {
            let known = world.tenancy.as_ref().map(|t| &t.neighbours.known);
            let known = known.into_iter().flatten();
            let know = known.filter(|(_, known)| known.terms() != Terms::Stranger);
            if know.count() >= WITNESSES {
                Outcome::Family
            } else {
                Outcome::Caught
            }
        }
    }
}

/// Whether she has been told of it by anybody.
fn has_heard(world: &World) -> bool {
    let mut facts = world.knowledge.facts();
    facts.any(|(key, fact)| {
        fact.said.contains("there is no licence on the door")
            && crate::knowledge::holds_key(world, &id(PIKE), key).is_some()
    })
}

fn pike_comes(world: &mut World, player: &ActorId, time: WorldTime) -> Option<String> {
    let (now, pike, host) = (time.game_days(), id(PIKE), id(HOST));
    let Callers {
        since, pike: her, ..
    } = callers(world)?;
    let (since, her) = ((*since)?, her.clone());
    if her.outcome.is_some() || !world.characters.contains_key(&pike) {
        return None;
    }
    if her.heard.is_none() {
        if now - since < 1.0 || !(now - since >= WORD_TAKES || has_heard(world)) {
            return None;
        }
        let her = &mut change(world).pike;
        (her.heard, her.day) = (Some(now), time.day + 1);
        return Some("[lodging] Clemence Pike has heard of the room".to_string());
    }
    let both = is_free(world, &pike) && is_free(world, &host);
    let Some(mut call) = her.call else {
        let hours = (PIKE_SETS_OUT..PIKE_SETS_OUT + HOUR).contains(&time.fraction);
        if both && hours && time.day >= her.day && time.weekday != Weekday::Bellday {
            let to = facing(world, 0)?;
            let her = &mut change(world).pike;
            her.day = time.day + 1;
            her.call = Some(Call {
                to,
                said: 0,
                at: now,
                knocked: false,
            });
            return Some("[lodging] Clemence Pike sets out for the Ox".to_string());
        }
        return None;
    };
    if !both || time.fraction >= PIKE_GOES || time.day >= her.day {
        // Another day, then, and from the beginning.
        change(world).pike.call = None;
        return None;
    }
    let there = |who: &ActorId| {
        !world.characters[who].is_walking()
            && at(world, who).distance(at(world, &host)) <= FACING_M + AT_PLACE_M
    };
    if !there(&pike) || call.said > 0 && now - call.at < LINE {
        return None;
    }
    let (scene, end) = if her.asked {
        let end = outcome(world, her.answer);
        let nan = id(NAN);
        let nan_is_there = world.characters.contains_key(&nan) && there(&nan);
        if end == Outcome::LetLie
            && !nan_is_there
            && call.said == 0
            && is_free(world, &nan)
            && time.fraction < PIKE_GOES - HOUR
        {
            return None;
        }
        (ending(end, nan_is_there), Some(end))
    } else {
        (ASKS.to_vec(), None)
    };
    let (who, to, words) = scene[call.said.min(scene.len() - 1)];
    tenancy::say_to(world, &id(who), &id(to), words);
    (call.said, call.at) = (call.said + 1, now);
    let last = call.said >= scene.len();
    let her = &mut change(world).pike;
    her.call = (!last).then_some(call);
    if !last {
        return None;
    }
    let Some(end) = end else {
        her.asked = true;
        return Some("[lodging] Clemence Pike has asked who sleeps over the Ox".to_string());
    };
    her.outcome = Some(end);
    Some(conclude(world, player, end, time))
}

/// What it comes to for the lodger.
fn conclude(world: &mut World, player: &ActorId, end: Outcome, time: WorldTime) -> String {
    let tenancy = world.tenancy.as_mut().expect("there is a lodger");
    let lease = tenancy.lease.as_mut().expect("there is a lodger");
    let line = match end {
        Outcome::Licensed => {
            lease.rent += LICENCE;
            let rent = lease.rent;
            tenancy.write(time, "a licence for the bed, a spark a week more".into());
            format!("Bertran has bought a licence for your bed: {rent} sparks a week from now on")
        }
        Outcome::Caught => {
            lease.rent += LICENCE;
            lease.owed += KEY;
            let rent = lease.rent;
            let line = format!("a licence for the bed, a spark a week more, and a fine of {KEY}");
            tenancy.write(time, line);
            format!(
                "nobody upstairs could say who you are: a licence, {rent} sparks a week from now \
                 on, and a fine of {KEY} on the slate"
            )
        }
        Outcome::Family => {
            "those upstairs have sworn to you, and Clemence Pike has written you down as family"
                .to_string()
        }
        Outcome::LetLie => {
            "Nan has had a word with Clemence Pike, and nobody asks about your room any more"
                .to_string()
        }
    };
    tenancy::rewrite(world, player);
    tenancy::notify_player(world, line);
    format!("[lodging] Clemence Pike goes away again: {end:?}")
}

/// For [`tenancy::stage`]: as when Bertran has bought it.
pub(crate) fn stage_licence(world: &mut World, player: &ActorId, time: WorldTime) -> String {
    let end = Outcome::Licensed;
    if change(world).pike.outcome.replace(end).is_some() {
        return "Clemence Pike has her answer already".into();
    }
    conclude(world, player, end, time)
}

/// For [`tenancy::stage`]: as when Nan has been, and has been asked for it.
pub(crate) fn stage_washing(world: &mut World) {
    let nan = &mut change(world).nan;
    (nan.been, nan.washing) = (true, true);
}

/// Bertran tells the lodger of her, the next time they are by him.
fn he_tells_of_her(world: &mut World, player: &ActorId) {
    let Some(callers) = callers(world) else {
        return;
    };
    let pike = &callers.pike;
    if !is_open(pike) || pike.told || pike.call.is_some() || !tenancy::is_by_him(world) {
        return;
    }
    change(world).pike.told = true;
    tenancy::tell(
        world,
        player,
        "Clemence Pike's been, about your bed. Hers have a licence. She'll be back tomorrow for a \
         name and a reason, and I'm no good at lying. Are you family? Or do I buy the thing? It's \
         a spark a week. My mother knows her, but then my mother knows everybody.",
    );
}

fn is_open(pike: &Pike) -> bool {
    pike.asked && pike.answer.is_none() && pike.outcome.is_none()
}

// --- What a press does about them -------------------------------------------

/// At Bertran's side, while he waits for an answer: both keys are for that.
pub(crate) fn to_answer(world: &World) -> Option<Chance> {
    callers(world).filter(|callers| is_open(&callers.pike) && callers.pike.told)?;
    Some(Chance {
        aside: Some((
            LodgingAct::Licence,
            "let him buy the licence, a spark a week".to_string(),
        )),
        ..Chance::of(
            LodgingAct::Family,
            "say that you are family, when Clemence Pike comes".to_string(),
        )
    })
}

/// At Nan's side, once she has been up to look at the lodger.
pub(crate) fn chance(world: &World) -> Option<Chance> {
    let nan = id(NAN);
    let callers = callers(world)?;
    let player = player_in_earshot(world, &nan)?;
    let free = tenancy::is_home(world) && is_free(world, &nan) && !world.custody.holds(player);
    if !free || !crate::actions::within_hands_reach(world, at(world, player), at(world, &nan)) {
        return None;
    }
    let washing = callers.nan.been.then(|| {
        let line = if callers.nan.washing {
            "have no more washing done"
        } else {
            "let Nan do your washing, a spark a week with the rent"
        };
        (LodgingAct::Washing, line.to_string())
    });
    if is_open(&callers.pike) && callers.pike.told {
        let line = "tell Nan that Clemence Pike has been about your bed".to_string();
        return Some(Chance {
            aside: washing,
            ..Chance::of(LodgingAct::TellNan, line)
        });
    }
    washing.map(|(act, line)| Chance::of(act, line))
}

/// The answer to what Bertran asked.
pub(crate) fn answer(
    world: &mut World,
    player: &ActorId,
    act: LodgingAct,
) -> Result<String, ActionError> {
    if to_answer(world).is_none() {
        return Err(refusal("nobody is waiting for an answer"));
    }
    let family = act == LodgingAct::Family;
    change(world).pike.answer = Some(if family {
        Answer::Family
    } else {
        Answer::Licence
    });
    let words = if family {
        "Family. Right. Don't tell me any more, I'll only forget it. But she asks upstairs. She \
         always asks upstairs. I hope they know you."
    } else {
        "Honest, then. It's a spark a week to the ward, and I'll have to put it on you. I'm sorry \
         for it. I'd take it myself, if my mother weren't watching."
    };
    tenancy::tell(world, player, words);
    Ok(if family {
        "Bertran will say that you are family".to_string()
    } else {
        "Bertran will buy the licence".to_string()
    })
}

/// What the lodger asks of Nan.
pub(crate) fn ask_nan(
    world: &mut World,
    act: LodgingAct,
    time: WorldTime,
) -> Result<String, ActionError> {
    let may = chance(world).is_some_and(|chance| {
        chance.act == Some(act) || chance.aside.is_some_and(|(aside, _)| aside == act)
    });
    let player = world.player_id().cloned();
    let (true, Some(player)) = (may, player) else {
        return Err(refusal("Nan is not here to ask"));
    };
    let nan = id(NAN);
    if act == LodgingAct::Washing {
        return Ok(washing(world, &player, time));
    }
    let late = world.tenancy.as_ref().and_then(|t| t.lease.as_ref());
    let late = late.is_some_and(|lease| lease.late.is_some());
    let words = if late {
        "You owe my son money, and you want me to go and speak for you? Pay him. Then come back."
    } else if !callers(world).is_some_and(|callers| callers.nan.been) {
        "And who are you, then? I don't speak for people I've not had a look at."
    } else {
        change(world).pike.answer = Some(Answer::Nan);
        "Clemence Pike? I washed her sheets the year she opened. You leave Clemence Pike to me."
    };
    tenancy::say_to(world, &nan, &player, words);
    Ok(if callers(world).is_some_and(|c| c.pike.answer.is_some()) {
        "Nan will have a word with Clemence Pike".to_string()
    } else {
        "Nan will not hear of it".to_string()
    })
}

/// She takes the washing, or leaves it.
fn washing(world: &mut World, player: &ActorId, time: WorldTime) -> String {
    let her = &mut change(world).nan;
    her.washing = !her.washing;
    let washes = her.washing;
    let tenancy = world.tenancy.as_mut().expect("there is a lodger");
    let lease = tenancy.lease.as_mut().expect("there is a lodger");
    lease.rent = if washes {
        lease.rent + WASHING
    } else {
        lease.rent - WASHING
    };
    let rent = lease.rent;
    let line = if washes {
        "the washing, a spark a week more"
    } else {
        "no more washing, a spark a week less"
    };
    tenancy.write(time, line.to_string());
    tenancy::rewrite(world, player);
    let words = if washes {
        "Leave it on the stool and I'll leave it there again. He can put it with the rent. I've \
         never asked one of mine for a spark, and I'll not begin with that one."
    } else {
        "As you like. Then we'll soon know it on the stairs."
    };
    tenancy::say_to(world, &id(NAN), player, words);
    if washes {
        format!("Nan does your washing: {rent} sparks a week with the rent")
    } else {
        format!("Nan leaves your washing: {rent} sparks a week")
    }
}

// --- What they have in mind -------------------------------------------------

/// The lines on the prompts of the two, and nothing for anybody else.
pub(crate) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let callers = callers(world).filter(|_| tenancy::is_let(world))?;
    let lodger = world.player_id()?;
    let who = identify_ids(world, actor, lodger);
    match actor.as_str() {
        NAN => {
            let been = if callers.nan.been {
                "You have been up to have a look at them, and gave them two candles."
            } else {
                "You have not had a look at them yet."
            };
            let washing = if callers.nan.washing {
                " You do their washing, for a spark that your son puts on the rent."
            } else {
                ""
            };
            let owes = world.tenancy.as_ref().and_then(|t| t.lease.as_ref());
            let owes = match owes.filter(|lease| lease.late.is_some()) {
                Some(lease) => format!(
                    " They owe your son {}, and he will not say so.",
                    counted(lease.owed as usize, "spark")
                ),
                None => String::new(),
            };
            Some(format!(
                "Your son Bertran has let the room over his taproom, which he made for you and you \
                 would not take. {} sleeps in it. {been}{washing}{owes}",
                cap_first(&who)
            ))
        }
        PIKE if callers.pike.heard.is_some() && callers.pike.outcome.is_none() => Some(
            "Bertran of the Ox has let the bed over his taproom, and has no licence for it. You \
             mean to have a name and a reason from him, or the licence."
                .to_string(),
        ),
        _ => None,
    }
}

/// The same for Bertran, while it is open.
pub(crate) fn briefing_of_the_keeper(world: &World) -> Option<String> {
    let pike = &callers(world)?.pike;
    (pike.asked && pike.outcome.is_none()).then(|| {
        let answer = match pike.answer {
            None => "You do not know what to tell her.",
            Some(Answer::Family) => "You are to say that the lodger is family.",
            Some(Answer::Licence) => "You are going to buy the licence.",
            Some(Answer::Nan) => "Your mother means to have a word with her.",
        };
        format!(
            "Clemence Pike has asked who sleeps over your taproom without a licence, and comes \
             back for the answer. {answer}"
        )
    })
}
