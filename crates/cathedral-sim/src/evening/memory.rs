//! What the house keeps in mind of the evenings that the player has been there: who sat with them, what
//! they drank and played, and what was talked of. It fills while they sit there, and the day after they
//! know the player again.
//!
//! It is for the prompts, which are told what was so and nothing of what to say about it. Without a
//! model whoever knows the player again nods, and the player is told from where.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    Moment, ale, hours, is_on, is_there, night,
    seats::{self, Number, place_of},
    tell_player, wants_a_word,
};
use crate::{
    actions::apply_action,
    clock::WorldTime,
    event::DomainEvent,
    ids::ActorId,
    perception::{cap_first, identify_ids, sees},
    round::{Round, ox_room},
    world::World,
};

/// Somebody has so many evenings with the player in mind, the last ones.
const EVENINGS: usize = 3;
/// So much of what was said stays with them, and no line of it is longer.
const LINES: usize = 6;
const LINE_CHARS: usize = 140;
/// A line with less in it than that ([`weight`]) is talk about nothing, and is not kept.
const WORTH_KEEPING: usize = 2;
/// What was said is gone after so many days, and only what they did is left.
const TALK_DAYS: i64 = 3;
/// Whoever has not seen the player for longer than that gives no sign of it.
const KNOWN_DAYS: i64 = 7;
/// And so many evenings later it is out of mind altogether.
const GONE_DAYS: i64 = 30;
/// Who has sat together for so many hours of the game has had an evening together, and who has
/// said so much to each other.
const SAT_H: f64 = 0.25;
const TALKED: u32 = 4;
/// A look round, in seconds of the engine.
const LOOK_S: f64 = 0.5;
/// So near they know the player again. Further off than an arm's length or two they wave.
const KNOWS_M: f64 = 6.0;
const WAVES_M: f64 = 3.0;
/// So close there is no house between them, and so close to a wall one can stand.
const CLOSE_M: f64 = 2.5;
const AT_A_WALL_M: f64 = 1.0;
/// The next one waits so long, so that a whole table does not nod at once.
const APART_S: f64 = 8.0;
/// So many a day have a word of it, and the player is told of them. The others only nod.
const SPEAK_A_DAY: usize = 2;
/// From here on one is merry, and from here on far gone ([`ale::felt`]).
pub(super) const MERRY: f64 = 0.3;
pub(super) const FAR_GONE: f64 = 0.6;

/// Something that somebody has of an evening with the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Happened {
    /// They had a drink together.
    Drank,
    /// The player paid for a round, or they did.
    PlayerPaid,
    TheyPaid,
    /// The player won a game against them, or they did.
    PlayerWon,
    TheyWon,
    Danced,
}

/// Something that was said, by the player or by them, at an hour of the evening.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Said {
    hour: f64,
    player: bool,
    words: String,
}

/// An evening that somebody had with the player.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// Which one, as [`night`] has it.
    night: i64,
    /// From when to when, in hours of it, and how many of them they sat at one table.
    from: f64,
    until: f64,
    sat: f64,
    /// The seat that the player had then, and who else sat there.
    seat: Option<Number>,
    with: BTreeSet<ActorId>,
    often: BTreeMap<Happened, u32>,
    /// Whether the player won the last game.
    player_won_last: Option<bool>,
    /// How much the player had drunk at the most, and how much they had.
    drunk: [f64; 2],
    /// How many times one of them spoke, and what has stayed of it.
    spoke: u32,
    said: Vec<Said>,
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The evenings that somebody had with the player, the last one last.
    evenings: BTreeMap<ActorId, Vec<Kept>>,
    /// On which day somebody last gave a sign that they know the player, and when the last of
    /// them did, in the engine's seconds.
    greeted: BTreeMap<ActorId, i64>,
    last_sign: Option<f64>,
    /// The evening and the hour of the last look at who sits with the player.
    looked: Option<(i64, f64)>,
    next_look: f64,
}

/// What the house knows of how an evening went for the player, all tables together.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Went {
    pub won: u32,
    pub lost: u32,
    pub paid: u32,
    pub danced: bool,
    pub drunk: f64,
    pub with: BTreeSet<ActorId>,
    pub until: f64,
}

impl Kept {
    fn of(&self, what: Happened) -> u32 {
        self.often.get(&what).copied().unwrap_or(0)
    }

    /// Whether there was anything to it. A word in passing is none.
    fn is_one(&self) -> bool {
        self.sat >= SAT_H || self.spoke >= TALKED || !self.often.is_empty()
    }
}

impl Memory {
    /// The last evening that somebody had with the player before the one of `tonight`, and how many
    /// days ago that is.
    pub(super) fn before(&self, who: &ActorId, tonight: i64) -> Option<(&Kept, i64)> {
        let mut evenings = self.evenings.get(who)?.iter().rev();
        let kept = evenings.find(|kept| kept.night < tonight && kept.is_one())?;
        Some((kept, tonight - kept.night))
    }

    /// Whether somebody has had an evening with the player, this one or another.
    pub(super) fn knows(&self, who: &ActorId) -> bool {
        let evenings = self.evenings.get(who);
        evenings.is_some_and(|evenings| evenings.iter().any(Kept::is_one))
    }

    /// How the evening with this number went for the player.
    pub(super) fn went(&self, night: i64) -> Option<Went> {
        let all = self.evenings.iter();
        let of_it = all.filter_map(|(who, evenings)| {
            let kept = evenings.iter().find(|kept| kept.night == night)?;
            kept.is_one().then_some((who, kept))
        });
        let mut went = Went::default();
        for (who, kept) in of_it {
            went.won += kept.of(Happened::PlayerWon);
            went.lost += kept.of(Happened::TheyWon);
            // A round is for everybody at the table, and each of them has it in mind.
            went.paid = went.paid.max(kept.of(Happened::PlayerPaid));
            went.danced |= kept.of(Happened::Danced) > 0;
            went.drunk = went.drunk.max(kept.drunk[0]);
            went.until = went.until.max(kept.until);
            went.with.insert(who.clone());
        }
        (!went.with.is_empty()).then_some(went)
    }
}

/// The evening that somebody is having with the player now.
fn tonight<'w>(world: &'w mut World, who: &ActorId) -> Option<&'w mut Kept> {
    let time = world.current_time?;
    let night = night(time);
    let hour = hours(time).unwrap_or(8.0);
    let evenings = &mut world.evening.memory.evenings;
    let evenings = evenings.entry(who.clone()).or_default();
    if evenings.last().is_none_or(|last| last.night != night) {
        evenings.retain(Kept::is_one);
        evenings.push(Kept {
            night,
            from: hour,
            ..Kept::default()
        });
        let old = evenings.len().saturating_sub(EVENINGS);
        evenings.drain(..old);
    }
    let kept = evenings.last_mut()?;
    kept.until = kept.until.max(hour);
    Some(kept)
}

/// Something has come about between the player and somebody else. Every part says so here, once for
/// each time.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn happened(world: &mut World, with: &ActorId, what: Happened) {
    let Some(kept) = tonight(world, with) else {
        return;
    };
    *kept.often.entry(what).or_default() += 1;
    match what {
        Happened::PlayerWon => kept.player_won_last = Some(true),
        Happened::TheyWon => kept.player_won_last = Some(false),
        _ => {}
    }
}

/// Words that a sentence often begins with, so that the capital says nothing.
const BEGINNINGS: &str = " a an and are as at aye bah because but can come could did do does even ever every fine for from give \
     go good had has have he hello her here hey his how i if in is it its just last let like look maybe may more most my \
     nah nay never no nobody nor not now of oh on once one or our perhaps please pray right say see she should so some \
     somebody such sure take tell than thank thanks that the their them then there these they this those to too true up \
     very was we well were what when where which who whom whose why will with would yes yet you your ";

/// How much there is in a line: its longer words, and a good deal more for a name or a number,
/// for those are what one has in mind afterwards.
fn weight(words: &str) -> usize {
    let mut all = BTreeSet::new();
    let mut begins = true;
    let mut sum = 0;
    for word in words.split_whitespace() {
        let first = std::mem::replace(&mut begins, word.ends_with(['.', '!', '?', '…']));
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        let small = word.to_lowercase();
        let long = word.chars().count();
        // "I'm" and "That's" are no names, and neither is what a sentence is likely to begin with.
        let common = word.contains(['\'', '’']) || BEGINNINGS.contains(&format!(" {small} "));
        let name = long > 2 && word.starts_with(char::is_uppercase) && !(first && common);
        let name = name && !word.starts_with("I'");
        if !all.insert(small) {
            continue;
        }
        let number = word.starts_with(|c: char| c.is_ascii_digit());
        sum += usize::from(long > 4) + 3 * usize::from(name || number);
    }
    sum
}

/// On one line, and no longer than somebody has it in mind.
fn short(words: &str) -> String {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= LINE_CHARS {
        return words;
    }
    let cut: String = words.chars().take(LINE_CHARS).collect();
    let end = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}…", &cut[..end])
}

/// Somebody has said something aloud, anywhere in the city. What the player says in the house stays
/// with whom it is said to and with who sits at the same table, and what they say themselves too.
pub(super) fn heard(world: &mut World, player: &ActorId, said: &DomainEvent) {
    let Some(hour) = world.current_time.and_then(hours) else {
        return;
    };
    let (Some(who), Some(words), Some(at)) = (&said.actor_id, &said.text, said.position_m) else {
        return;
    };
    let by_player = who == player;
    if !ox_room::within_the_house(at) || !by_player && !said.recipient_ids.contains(player) {
        return;
    }
    let meant = said.conversation.as_ref();
    let meant = meant.and_then(|conversation| conversation.addressee.as_ref());
    let to = said.target_id.as_ref().or(meant);
    let company = seats::company(world);
    let keep: Vec<ActorId> = if by_player {
        let hear = said.recipient_ids.iter();
        hear.filter(|who| to == Some(who) || company.contains(who))
            .cloned()
            .collect()
    } else {
        let with_them = company.contains(&who) || to == Some(player);
        with_them.then(|| who.clone()).into_iter().collect()
    };
    for who in keep {
        let Some(kept) = tonight(world, &who) else {
            continue;
        };
        kept.spoke += 1;
        let words = short(words);
        if weight(&words) < WORTH_KEEPING || kept.said.iter().any(|said| said.words == words) {
            continue;
        }
        kept.said.push(Said {
            hour,
            player: by_player,
            words,
        });
        if kept.said.len() > LINES {
            // The one with the least in it goes, and of those alike the oldest.
            let all = kept.said.iter().enumerate();
            let least = all.min_by_key(|(_, said)| weight(&said.words));
            let least = least.map_or(0, |(k, _)| k);
            kept.said.remove(least);
        }
    }
}

pub(super) fn tick(world: &mut World, _: &mut Round, moment: &Moment) -> Vec<String> {
    let memory = &mut world.evening.memory;
    // A load can have taken the seconds back.
    let waits = memory.next_look - moment.now;
    if waits > 0.0 && waits <= LOOK_S {
        return Vec::new();
    }
    memory.next_look = moment.now + LOOK_S;
    sit_together(world, moment);
    know_again(world, moment).into_iter().collect()
}

/// Whoever sits with the player has that in mind.
fn sit_together(world: &mut World, moment: &Moment) {
    let now = hours(moment.time).map(|hour| (night(moment.time), hour));
    let before = std::mem::replace(&mut world.evening.memory.looked, now);
    let Some((night, hour)) = now else {
        return;
    };
    let gone = before.map_or(0.0, |(then, last)| match then == night {
        true => (hour - last).clamp(0.0, 0.5),
        false => 0.0,
    });
    let company: Vec<ActorId> = seats::company(world)
        .into_iter()
        .filter(|who| !world.characters[*who].is_walking() && is_there_or_idle(world, who))
        .cloned()
        .collect();
    let seat = world.evening.seats.player;
    for who in &company {
        let drunk = [&moment.player, who].map(|who| ale::felt(world, who));
        let Some(kept) = tonight(world, who) else {
            continue;
        };
        kept.sat += gone;
        kept.seat = seat;
        let others = company.iter().filter(|other| *other != who);
        kept.with.extend(others.cloned());
        for (most, now) in kept.drunk.iter_mut().zip(drunk) {
            *most = most.max(now);
        }
    }
}

/// Whoever the evening has sent to the seat is to have come to it.
fn is_there_or_idle(world: &World, who: &ActorId) -> bool {
    world.evening.place(who).is_none() || is_there(world, who)
}

/// Somebody who had an evening with the player sees them on another day: a nod or a wave, and a
/// turn to say something of their own, if they will.
fn know_again(world: &mut World, moment: &Moment) -> Option<String> {
    let today = night(moment.time);
    let memory = &world.evening.memory;
    let last = memory.last_sign.map_or(f64::INFINITY, |at| moment.now - at);
    if (0.0..APART_S).contains(&last) {
        return None;
    }
    let (_, who) = memory
        .evenings
        .keys()
        .filter(|who| memory.greeted.get(*who) != Some(&today))
        .filter(|who| matches!(memory.before(who, today), Some((_, days)) if days <= KNOWN_DAYS))
        .filter_map(|who| Some((meets(world, who, &moment.player)?, who.clone())))
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let memory = &mut world.evening.memory;
    let others = memory.greeted.values().filter(|day| **day == today).count();
    memory.greeted.insert(who.clone(), today);
    // Who talks with the player has found them already.
    if moment.talks.as_ref() == Some(&who) {
        return None;
    }
    memory.last_sign = Some(moment.now);
    let far = super::how_far(world, &who, world.characters[&moment.player].position_m())?;
    let sign = if far > WAVES_M { "wave" } else { "nod" };
    let to = json!({"kind": sign, "to": moment.player.as_str()});
    let _ = apply_action(world, &who, "gesture", &to);
    let (kept, days) = world.evening.memory.before(&who, today)?;
    let when = when(days, moment.time);
    let player = cap_first(&identify_ids(world, &who, &moment.player));
    let (sat, met) = match kept.seat.and_then(place_of) {
        Some(table) => ("sat", format!("{} in The Hungry Ox", table.name)),
        None => ("talked", "in The Hungry Ox".to_string()),
    };
    let news = format!("{player} is here, with whom you {sat} {met} {when}.");
    let knows = world.characters[&moment.player].state.knows.contains(&who);
    let name = match knows {
        true => world.characters[&who].name().to_string(),
        false => "Somebody".to_string(),
    };
    let told = format!("{name} {sign}s to you: you {sat} together {met} {when}");
    world.characters.get_mut(&who)?.notify_percept(news);
    if others < SPEAK_A_DAY {
        wants_a_word(world, &who);
        tell_player(world, told);
    }
    Some(format!("{who} knows the player again, from {when}"))
}

/// How far off the player is, if they can be known there.
fn meets(world: &World, who: &ActorId, player: &ActorId) -> Option<f64> {
    let (them, you) = (world.characters.get(who)?, world.characters.get(player)?);
    let (a, b) = (them.position_m(), you.position_m());
    let far = a.distance(b);
    let free = world.is_present(who)
        && !world.custody.holds(who)
        && !world.custody.is_held(player)
        && !crate::neighbours::is_abed(world, who);
    if far > KNOWS_M || !free || !sees(them, you, world.view_cone_degrees) {
        return None;
    }
    // Not through a floor, nor from one room into the next.
    let space = crate::neighbours::space_of(world, who);
    if (a.y - b.y).abs() > 1.0 || space != crate::neighbours::space_of(world, player) {
        return None;
    }
    // Not from the room to the lane, and not round the corner of a house. Whoever stands close to a
    // wall is off the ground that is for walking, so only what is between them counts.
    let within = ox_room::inside(a);
    let street = !within && space.is_none();
    let nav = world.nav.as_deref().filter(|_| street && far > CLOSE_M);
    let step = (b - a) * (AT_A_WALL_M / far);
    let open = nav.is_none_or(|nav| nav.segment_walkable(a + step, b - step));
    (within == ox_room::inside(b) && open && world.hears_between(a, b)).then_some(far)
}

/// How one says which evening it was, `days` after it.
pub(super) fn when(days: i64, time: WorldTime) -> String {
    match days {
        0 if is_on(time) => "this evening".into(),
        0 => "tonight".into(),
        1 => "yesterday evening".into(),
        2 => "the evening before yesterday".into(),
        days => format!("{days} evenings ago"),
    }
}

/// An hour of the evening as one says it.
pub(super) fn o_clock(hour: f64) -> &'static str {
    const HOURS: [&str; 9] = [
        "six", "seven", "eight", "nine", "ten", "eleven", "midnight", "one", "two",
    ];
    HOURS[(hour.round().max(0.0) as usize).min(HOURS.len() - 1)]
}

pub(super) fn number(n: u32) -> String {
    const SMALL: [&str; 11] = [
        "none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    SMALL
        .get(n as usize)
        .map_or_else(|| n.to_string(), |n| (*n).to_string())
}

/// "Wyn Alder, Ewart Alder and Renn", as `who` knows them.
pub(super) fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [all @ .., last] => format!("{} and {last}", all.join(", ")),
    }
}

/// What somebody has in mind of the evenings with the player, and nothing for who has none.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let time = world.current_time?;
    let evenings = world.evening.memory.evenings.get(actor)?;
    let player = identify_ids(world, actor, world.player_id()?);
    let today = night(time);
    let evenings = evenings.iter().rev().filter(|kept| kept.is_one());
    let mut evenings = evenings.filter(|kept| today - kept.night <= GONE_DAYS);
    let last = evenings.next()?;
    let mut told = in_full(world, actor, last, &player, today - last.night, time);
    let mut past = last.night < today;
    for kept in evenings {
        let when = cap_first(&when(today - kept.night, time));
        told.push_str(&format!("\n{when} you were there with them too."));
        past = true;
    }
    if past {
        told.push_str(
            "\nThat is what you know of it. Whether you speak of it, and how, is your own affair.",
        );
    }
    Some(told)
}

fn in_full(
    world: &World,
    actor: &ActorId,
    kept: &Kept,
    player: &str,
    days: i64,
    time: WorldTime,
) -> String {
    let mut told = vec![together(world, actor, kept, player, days, time)];
    let [drank, paid, they_paid, won, lost, danced] = [
        Happened::Drank,
        Happened::PlayerPaid,
        Happened::TheyPaid,
        Happened::PlayerWon,
        Happened::TheyWon,
        Happened::Danced,
    ]
    .map(|what| kept.of(what));
    match drank {
        0 => {}
        1 => told.push("You had a drink together.".into()),
        n => told.push(format!("You had {} drinks together.", number(n))),
    }
    if paid + they_paid > 0 {
        told.push(format!(
            "Of the rounds they paid for {}, and you for {}.",
            number(paid),
            number(they_paid)
        ));
    }
    if won + lost > 0 {
        let last = match kept.player_won_last {
            Some(true) => " The last one was theirs.",
            Some(false) => " The last one was yours.",
            None => "",
        };
        told.push(format!(
            "Of the games between you they won {} and you {}.{last}",
            number(won),
            number(lost)
        ));
    }
    if danced > 0 {
        told.push("You danced in the same ring.".into());
    }
    let how = |much: f64| match much {
        much if much >= FAR_GONE => Some("far gone in drink"),
        much if much >= MERRY => Some("merry with drink"),
        _ => None,
    };
    match kept.drunk.map(how) {
        [None, None] => {}
        [Some(they), None] => told.push(format!("They were {they}, and you were not.")),
        [None, Some(you)] => told.push(format!("You were {you}, and they were not.")),
        [Some(they), Some(you)] if they == you => told.push(format!("You were both {you}.")),
        [Some(they), Some(you)] => told.push(format!("They were {they}, and you {you}.")),
    }
    let said = if days <= TALK_DAYS {
        still_in_mind(world, actor, kept, days)
    } else {
        Vec::new()
    };
    let mut told = told.join(" ");
    if !said.is_empty() {
        told.push_str("\nSome of what was said between you then:");
        for said in said {
            let who = if said.player { "they" } else { "you" };
            told.push_str(&format!("\n- {who}: \"{}\"", said.words));
        }
    }
    told
}

/// Where they were together, from when to when, and who else was there.
fn together(
    world: &World,
    actor: &ActorId,
    kept: &Kept,
    player: &str,
    days: i64,
    time: WorldTime,
) -> String {
    let when = cap_first(&when(days, time));
    let (from, until) = (o_clock(kept.from), o_clock(kept.until));
    let table = kept.seat.and_then(place_of).filter(|_| kept.sat >= SAT_H);
    let sits = days == 0 && is_on(time) && seats::company(world).contains(&actor);
    let hours = match (sits, from == until) {
        (true, _) => format!("since about {from}"),
        (false, true) => format!("about {from}"),
        (false, false) => format!("from about {from} until about {until}"),
    };
    let have = if sits { "have " } else { "" };
    let mut told = match table {
        Some(table) => format!(
            "{when} you {have}sat {} in The Hungry Ox with {player}, {hours}.",
            table.name
        ),
        None => format!("{when} you {have}talked with {player} in The Hungry Ox, {hours}."),
    };
    // Who sits there now is told beside this ([`seats::briefing`]).
    if sits || table.is_none() {
        return told;
    }
    let knows = |who: &&ActorId| world.characters[actor].state.knows.contains(*who);
    let with = kept.with.iter();
    let with = with.filter(|who| *who != actor && world.characters.contains_key(*who));
    let (known, others): (Vec<&ActorId>, Vec<&ActorId>) = with.partition(knows);
    let mut with: Vec<String> = known
        .into_iter()
        .map(|who| identify_ids(world, actor, who))
        .collect();
    match others.len() {
        0 => {}
        1 => with.push("one whom you do not know".into()),
        n => with.push(format!("{} whom you do not know", number(n as u32))),
    }
    if !with.is_empty() {
        told.push_str(&format!(
            " {} sat there as well.",
            cap_first(&listed(&with))
        ));
    }
    told
}

/// What was said then. Of this evening it is only what the rest of the prompt does not have any more.
fn still_in_mind<'k>(world: &World, actor: &ActorId, kept: &'k Kept, days: i64) -> Vec<&'k Said> {
    let Some(actor) = world.characters.get(actor).filter(|_| days == 0) else {
        return kept.said.iter().collect();
    };
    let fresh = [
        actor.recent_history(),
        actor.pending_history(),
        actor.inbox(),
    ];
    let said = kept.said.iter().filter(|said| {
        let words = said.words.trim_end_matches('…');
        let has = |lines: &&[String]| lines.iter().any(|line| line.contains(words));
        !fresh.iter().any(has)
    });
    said.collect()
}

/// `evening memory Wyn Alder`: they had an evening with the player yesterday, and have not seen
/// them since.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    let who = world
        .resolve_debug_handle(what)
        .ok_or_else(|| format!("nobody is called {what:?}"))?;
    let kept = Kept {
        night: night(moment.time) - 1,
        from: 1.0,
        until: 5.5,
        sat: 4.5,
        seat: Some(2),
        often: BTreeMap::from([
            (Happened::Drank, 3),
            (Happened::PlayerPaid, 1),
            (Happened::TheyPaid, 1),
            (Happened::TheyWon, 1),
        ]),
        player_won_last: Some(false),
        drunk: [MERRY; 2],
        ..Kept::default()
    };
    let memory = &mut world.evening.memory;
    memory.greeted.remove(&who);
    memory.evenings.insert(who.clone(), vec![kept]);
    Ok(format!("{who} had an evening with the player yesterday"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_with_a_name_or_a_number_stays_longer_than_talk_of_nothing() {
        for nothing in [
            "Well, well.",
            "Is it late?",
            "It is good. This is good.",
            "I'm so, so, so.",
            "That's good!",
            "Aye.",
        ] {
            assert!(weight(nothing) < WORTH_KEEPING, "{nothing}");
        }
        let fire = weight("There is a pleasant warmth from that hearth.");
        assert!(fire >= WORTH_KEEPING);
        assert!(weight("My name is Aldous, from Ferrick.") > fire);
        assert!(weight("Aldous.") >= WORTH_KEEPING);
        assert!(weight("He wants 12 sparks for it.") >= WORTH_KEEPING);
    }

    #[test]
    fn a_long_line_is_cut_between_two_words() {
        assert_eq!(short(" two\nlines  of it "), "two lines of it");
        let cut = short(&"värmen ".repeat(40));
        assert!(
            cut.ends_with("värmen…") && cut.chars().count() <= LINE_CHARS + 1,
            "{cut}"
        );
        assert!(short(&"å".repeat(200)).chars().count() <= LINE_CHARS + 1);
    }

    #[test]
    fn the_hours_of_an_evening_have_names() {
        let hours = [0.0, 0.4, 1.6, 5.9, 7.1, 8.0, 9.0].map(o_clock);
        assert_eq!(
            hours,
            ["six", "six", "eight", "midnight", "one", "two", "two"]
        );
    }
}
