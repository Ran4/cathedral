//! What the ale does to whoever has drunk it: how much is in them, and that it goes off again.
//!
//! [`swallow`] is the one way in, for the player as for everybody else, and [`felt`] says how it
//! is with them. Those who are not grown get nothing of it.
//!
//! It makes some loud, some soft and some sleepy, and the game draws them as it draws anybody with a
//! body status. Those at the tables drink at their own pace, also when nobody asks them to. Whoever
//! is near the player sees how it is with them and may say so. It costs the player nothing: their
//! own status is never set, for it would slow their hands when an officer holds them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Moment, Part, lot, night, seats, tell_player, wants_a_word};
use crate::{
    character::StatusKind,
    ids::ActorId,
    perception::{cap_first, identify_ids},
    round::Round,
    tenancy::say_to,
    world::World,
};

/// From this age on one drinks strong ale, gambles and dances with whom one likes.
pub const GROWN: u32 = 18;
/// So much goes off in an hour of the game. A pot of ale is 0.16, so that one who drinks a pot an
/// hour is merry by midnight, and never more than that.
const AN_HOUR: f64 = 0.07;
/// A pot of strong ale, and one of small beer.
pub const POT: f64 = 0.16;
pub const SMALL_BEER: f64 = 0.03;
/// From here on it is felt at all, and the picture of the player begins to sway.
pub const FELT: f64 = 0.2;
/// Merry, drunk, and so drunk that they should go home.
const MERRY: f64 = 0.3;
const DRUNK: f64 = 0.5;
const TOO_MUCH: f64 = 0.7;
/// What the player comes past on the way up. It has to go off by [`SLACK`] before the same one
/// counts again.
const MARKS: [f64; 4] = [FELT, MERRY, DRUNK, TOO_MUCH];
const SLACK: f64 = 0.1;

/// A look round, in seconds of the engine.
const LOOK_S: f64 = 0.5;
/// Whoever sits over a pot of their own has emptied it after so many hours, and the slowest after so
/// many more.
const OVER_A_POT_H: f64 = 0.85;
const AND_MORE_H: f64 = 0.55;
/// Whoever has had nothing for so long begins a new evening.
const LONG_AGO_H: f64 = 6.0;
/// From so near one sees how it is with somebody.
const SEEN_M: f64 = 4.0;
/// Whoever has seen it has so long to find their own words, in seconds.
const OWN_WORDS_S: f64 = 14.0;

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ale {
    /// How much is in somebody, and when they drank last, in game days.
    drunk: BTreeMap<ActorId, (f64, f64)>,
    /// How many of [`MARKS`] the player is past.
    past: usize,
    /// The player has come past one that others see, and nobody has been near enough yet.
    shows: bool,
    /// Who has seen it, and when, until they have said something.
    seen: Option<Seen>,
    next_look: f64,
}

/// Somebody has seen how it is with the player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Seen {
    by: ActorId,
    /// In the engine's seconds.
    at: f64,
    /// What they were told, as it stands in their memory.
    percept: String,
    past: usize,
}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// How it is with the player, from 0 to 1.
    pub player: f64,
}

/// What drink makes of somebody. It is the same every time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manner {
    Loud,
    Soft,
    Sleepy,
}

/// What drink makes of `who`. Of some it is known.
pub fn manner(who: &ActorId) -> Manner {
    match who.as_str() {
        // Ewart Alder tells the whole room what is wrong with the yard, and Warin Underbridge is
        // the loudest on the Cut when he is sober.
        "g4ewt" | "fw7ub" => Manner::Loud,
        // Bertran has wet eyes by the third song.
        "g5brt" => Manner::Soft,
        other => match lot(0, &format!("in drink {other}")) {
            x if x < 0.36 => Manner::Loud,
            x if x < 0.7 => Manner::Soft,
            _ => Manner::Sleepy,
        },
    }
}

/// Whether somebody is old enough for strong ale. The player is.
pub fn is_grown(world: &World, who: &ActorId) -> bool {
    world.is_player(who)
        || world
            .characters
            .get(who)
            .and_then(|who| who.lore())
            .is_some_and(|lore| lore.age >= i64::from(GROWN) as _)
}

/// How much is in somebody now, from 0 to 1: at 0.3 one is merry, and at 0.7 one should go home.
pub fn felt(world: &World, who: &ActorId) -> f64 {
    let (Some((much, at)), Some(time)) = (world.evening.ale.drunk.get(who), world.current_time)
    else {
        return 0.0;
    };
    (much - (time.game_days() - at) * 24.0 * AN_HOUR).clamp(0.0, 1.0)
}

/// Somebody has drunk so much: a pot of ale is 0.16, and small beer 0.03.
pub(crate) fn swallow(world: &mut World, who: &ActorId, much: f64) {
    let Some(time) = world.current_time.filter(|_| is_grown(world, who)) else {
        return;
    };
    let now = (felt(world, who) + much).clamp(0.0, 1.0);
    let drunk = &mut world.evening.ale.drunk;
    drunk.insert(who.clone(), (now, time.game_days()));
}

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let waits = world.evening.ale.next_look - moment.now;
    // A load can have taken the seconds back.
    if waits > 0.0 && waits <= LOOK_S {
        return Vec::new();
    }
    world.evening.ale.next_look = moment.now + LOOK_S;
    let mut lines = over_their_own_pots(world, moment);
    show_it_on_them(world, moment);
    lines.extend(how_it_is_with_the_player(world, moment));
    lines.extend(somebody_sees_it(world, round, moment));
    lines
}

/// Whoever sits at a table has a pot before them, and takes the next one at a pace of their own.
/// What they are treated to counts as well, so that nobody drinks double in company.
fn over_their_own_pots(world: &mut World, moment: &Moment) -> Vec<String> {
    let Some(hour) = super::hours(moment.time) else {
        return Vec::new();
    };
    let (night, today) = (night(moment.time), moment.time.game_days());
    let sent = world.evening.sent_by(Part::Guests);
    // Ede Rook is at her work, and the two young Motts get none.
    let drinks = |who: &ActorId, k: Option<seats::Number>| {
        k != Some(seats::EDE_ROOKS) && is_grown(world, who) && super::is_there(world, who)
    };
    let sit: Vec<ActorId> = sent
        .filter(|(who, spot)| drinks(who, seats::number(*spot)))
        .map(|(who, _)| who.clone())
        .collect();
    let mut lines = Vec::new();
    for who in sit {
        let since = world
            .evening
            .ale
            .drunk
            .get(&who)
            .map(|(_, at)| (today - at) * 24.0);
        let pace = OVER_A_POT_H + AND_MORE_H * lot(night, &format!("pot {who}"));
        match since.filter(|since| (0.0..LONG_AGO_H).contains(since)) {
            // They have just sat down, and it is still full.
            None => {
                world.evening.ale.drunk.insert(who, (0.0, today));
            }
            // Nobody is served after the last round.
            Some(since) if since >= pace && hour < super::closing::LAST_ROUND_H => {
                swallow(world, &who, POT);
                lines.push(format!(
                    "{who} empties a pot and feels it {:.2}",
                    felt(world, &who)
                ));
            }
            Some(_) => (),
        }
    }
    lines
}

/// How drunk somebody looks, from 0 to 1, in steps, so that the city is not told anew in every poll.
fn looks(felt: f64) -> f64 {
    (((felt - FELT) / (1.0 - FELT)).max(0.0) * 20.0).round() / 20.0
}

/// Whoever has drunk goes, stands and sits like it until it has gone off. The player does not.
fn show_it_on_them(world: &mut World, moment: &Moment) {
    let all: Vec<ActorId> = world.evening.ale.drunk.keys().cloned().collect();
    for who in all {
        let felt = felt(world, &who);
        let (_, at) = world.evening.ale.drunk[&who];
        let since = (moment.time.game_days() - at) * 24.0;
        if felt == 0.0 && !(0.0..LONG_AGO_H).contains(&since) {
            world.evening.ale.drunk.remove(&who);
        }
        if world.is_player(&who) {
            continue;
        }
        let drunk = looks(felt);
        let heavy = if manner(&who) == Manner::Sleepy {
            0.7 * drunk
        } else {
            0.0
        };
        let Some(character) = world.characters.get_mut(&who) else {
            continue;
        };
        let statuses = &mut character.state.statuses;
        let mut other = false;
        for (kind, is) in [
            (StatusKind::Drunkenness, drunk),
            (StatusKind::Weariness, heavy),
        ] {
            let was = statuses.get(&kind).copied().unwrap_or(0.0);
            if was == is || kind == StatusKind::Weariness && manner(&who) != Manner::Sleepy {
                continue;
            }
            other = true;
            if is > 0.0 {
                statuses.insert(kind, is);
            } else {
                statuses.remove(&kind);
            }
        }
        if other {
            world.touch_public_state();
        }
    }
}

/// What the player notices of it themselves, when it begins and when it is too much.
fn how_it_is_with_the_player(world: &mut World, moment: &Moment) -> Vec<String> {
    let felt = felt(world, &moment.player);
    let ale = &mut world.evening.ale;
    let was = ale.past;
    while ale.past < MARKS.len() && felt >= MARKS[ale.past] {
        ale.past += 1;
    }
    while ale.past > 0 && felt < MARKS[ale.past - 1] - SLACK {
        ale.past -= 1;
    }
    let past = ale.past;
    if past < 2 {
        ale.shows = false;
    }
    if past <= was {
        return Vec::new();
    }
    ale.shows = past >= 2;
    let line = match past {
        1 => Some("The ale begins to go to your head"),
        4 => Some("You have had more than is good for you"),
        _ => None,
    };
    if let Some(line) = line {
        tell_player(world, line);
    }
    vec![format!("the player feels the ale {felt:.2}")]
}

/// What `observer` sees of somebody who has drunk, from their own side.
fn is_seen(world: &World, observer: &ActorId, who: &ActorId, past: usize) -> String {
    let who = cap_first(&identify_ids(world, observer, who));
    match past {
        0..=2 => {
            format!("{who} has been drinking, and it shows a little in how they walk and talk.")
        }
        3 => format!("{who} is drunk. It shows in how they walk and talk."),
        _ => format!("{who} is very drunk, and has trouble standing up straight."),
    }
}

/// Whoever is nearest to the player has seen how it is with them, and has cause to say something.
/// Without a model they say something short of their own.
fn somebody_sees_it(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    if let Some(seen) = world.evening.ale.seen.clone() {
        if (0.0..OWN_WORDS_S).contains(&(moment.now - seen.at)) {
            return None;
        }
        world.evening.ale.seen = None;
        let near = super::how_far(
            world,
            &seen.by,
            world.characters[&moment.player].position_m(),
        );
        let waits = heard_nothing_of(world, &seen.by, &seen.percept);
        if near.is_none_or(|far| far > SEEN_M) || !waits {
            return None;
        }
        let words = about_it(night(moment.time), &seen);
        say_to(world, &seen.by, &moment.player, words);
        return Some(format!("{} remarks on it", seen.by));
    }
    if !world.evening.ale.shows {
        return None;
    }
    let at = world.characters.get(&moment.player)?.position_m();
    let by = world
        .characters_within_refs(at, SEEN_M, Some(&moment.player))
        .into_iter()
        .find(|who| is_grown(world, who) && round.has_a_moment(world, who, moment.time))?
        .clone();
    let past = world.evening.ale.past;
    let percept = is_seen(world, &by, &moment.player, past);
    world
        .characters
        .get_mut(&by)?
        .notify_percept(percept.clone());
    wants_a_word(world, &by);
    let line = format!("{by} sees that the player has been drinking");
    let ale = &mut world.evening.ale;
    ale.shows = false;
    ale.seen = Some(Seen {
        by,
        at: moment.now,
        percept,
        past,
    });
    Some(line)
}

/// Whether somebody was told something and has had no turn since to make anything of it, as when
/// there is no model.
pub(super) fn heard_nothing_of(world: &World, who: &ActorId, percept: &str) -> bool {
    let pending = world
        .characters
        .get(who)
        .map(|who| &who.state.pending_history);
    pending.is_some_and(|pending| pending.iter().any(|line| line == percept))
}

/// What somebody says of it who has no words of their own.
fn about_it(night: i64, seen: &Seen) -> &'static str {
    let words: [&str; 3] = match seen.past {
        0..=2 => [
            "There is some colour in you now.",
            "That ale sits well with you.",
            "You are louder than when you came in.",
        ],
        3 => [
            "You have had a few, then.",
            "Hold on to the table. It stands still if you do.",
            "Mind the bench when you get up.",
        ],
        _ => [
            "You want a wall to walk along.",
            "Water next, if you ask me.",
            "Time you were lying down, friend.",
        ],
    };
    words[(lot(night, &format!("says {} {}", seen.by, seen.past)) * 3.0) as usize % 3]
}

/// How it is with somebody who has drunk, and with the player beside them. They are told what is so,
/// and find their own words.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let mut lines = Vec::new();
    let own = felt(world, actor);
    if own >= FELT {
        lines.push(match own {
            x if x < MERRY => "You have been drinking ale, and begin to feel it.",
            x if x < DRUNK => "You have been drinking ale, and are merry with it.",
            x if x < TOO_MUCH => "You are drunk. Your tongue is a little thick.",
            _ => "You are very drunk. Your tongue is thick, you lose the thread, and you know that you ought to go home.",
        });
        let makes = match manner(actor) {
            Manner::Loud => [
                "Drink makes you louder than you know, and quick to laugh.",
                "Drink makes you loud: you talk over others, laugh at your own jokes and say what you think of everything.",
            ],
            Manner::Soft => [
                "Drink makes you soft: you are fond of everybody here.",
                "Drink makes you sentimental: you think of those you miss and those you are fond of, and your eyes get wet.",
            ],
            Manner::Sleepy => [
                "Drink makes you heavy and slow to answer.",
                "Drink makes you sleepy: you say little, yawn, and have trouble keeping your eyes open.",
            ],
        };
        lines.push(makes[usize::from(own >= DRUNK)]);
    }
    let mut said = lines.join(" ");
    let player = world
        .evening
        .ale
        .drunk
        .keys()
        .find(|who| world.is_player(who));
    let sees = player.filter(|player| {
        let at = |who: &ActorId| world.characters.get(who).map(|who| who.position_m());
        *player != actor
            && felt(world, player) >= MERRY
            && at(actor)
                .zip(at(player))
                .is_some_and(|(a, b)| a.distance(b) <= SEEN_M && world.hears_between(a, b))
    });
    if let Some(player) = sees {
        let past = MARKS
            .iter()
            .filter(|mark| felt(world, player) >= **mark)
            .count();
        if !said.is_empty() {
            said.push('\n');
        }
        said.push_str(&is_seen(world, actor, player, past));
        said.push_str(" There is no harm in that here, and no law against it.");
    }
    (!said.is_empty()).then_some(said)
}

pub(super) fn view(world: &World, player: &ActorId) -> View {
    // In steps, so that the game is not told of it in every poll.
    let player = (felt(world, player) * 50.0).round() / 50.0;
    View { player }
}

/// `evening ale 0.5`: the player has so much in them. `evening ale pot` and `evening ale small`: they
/// drink a pot of strong ale or of small beer. With a name before it, somebody else does:
/// `evening ale Ewart Alder 0.5`.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    let (who, much) = what
        .rsplit_once(' ')
        .map_or((None, what), |(who, much)| (Some(who), much));
    let who = match who {
        None => moment.player.clone(),
        Some(who) => world
            .resolve_debug_handle(who)
            .ok_or(format!("who is {who:?}?"))?,
    };
    if !is_grown(world, &who) {
        return Err(format!("{who} gets no strong ale"));
    }
    match much {
        "pot" => swallow(world, &who, POT),
        "small" => swallow(world, &who, SMALL_BEER),
        much => {
            let much = much.parse().map_err(|_| format!("how much is {much:?}?"))?;
            world.evening.ale.drunk.remove(&who);
            swallow(world, &who, much);
        }
    }
    Ok(format!("{who} has {:.2} in them", felt(world, &who)))
}
