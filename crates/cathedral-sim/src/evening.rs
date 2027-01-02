//! A long evening at the Hungry Ox (`features/vardshuskvallen.md`): from the Lamplight bell to
//! the Watch, for whoever comes in and sits down.
//!
//! Each part of it has a file of its own, and they all have the same few functions, which only this
//! file calls. So a part never touches the engine or the round:
//!
//! - `chances`: what a press of a key does where the player is, in words,
//! - `act`: that press,
//! - `tick`: what goes on by itself, in every poll, with the round at hand,
//! - `briefing`: what somebody's prompt says of it, and nothing for who is no part of it,
//! - `offers` and `take_up`: what somebody may do about it with the verb `join_in`,
//! - `view`: what the game draws of it,
//! - `stage`: the short way to it for a scripted run.
//!
//! Who is to be at which seat or which spot of the floor is kept here ([`Evening::place`]), for all
//! the parts together. A part sends somebody there with [`send`] and lets them go with [`let_go`],
//! and the round does the walking, the turning and the sitting down. The parts come before each
//! other in the order of [`Part`]: whoever is asked up to dance gets up from a table, and sits
//! down at it again after that.
//!
//! What somebody is told they may do is never a sentence to repeat. The model hears what is so, and
//! finds its own words.

pub mod ale;
pub mod closing;
pub mod drinks;
pub mod guests;
pub mod keeper;
pub mod memory;
pub mod ring;
pub mod rooms;
pub mod seats;
pub mod shove;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    clock::{Office, WorldTime},
    error::{ActionError, ActionErrorCode},
    event::DomainEvent,
    ids::ActorId,
    math::Vec3,
    round::{Round, ox_room::Spot},
    world::World,
};

/// Everything that is kept of the evening, and saved with the world.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Evening {
    /// Where each part wants somebody to be.
    places: BTreeMap<ActorId, BTreeMap<Part, Spot>>,
    pub seats: seats::Seats,
    pub guests: guests::Guests,
    pub drinks: drinks::Drinks,
    pub memory: memory::Memory,
    pub keeper: keeper::Keeper,
    pub shove: shove::Shove,
    pub ring: ring::Ring,
    pub ale: ale::Ale,
    pub closing: closing::Closing,
    /// The last thing that the player is to be told, and how many there have been.
    notice: Option<(u32, String)>,
    /// Who is to have the next word, before the turn that the clock would give them.
    pub(crate) turns: Vec<ActorId>,
}

/// The parts that send people about, and which of them comes first: the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Part {
    Guests,
    Drinks,
    Keeper,
    Shove,
    Ring,
    Closing,
}

/// The keys of the evening. [`Self::Up`] and [`Self::Down`] are the wheel and the brackets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Key {
    /// The hand: sit down, drink, shove the coin.
    E,
    /// To ask for something.
    H,
    P,
    Up,
    Down,
}

/// What one press of a key does where the player is. Without an act it says why not.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chance {
    pub key: Key,
    pub act: Option<EveningAct>,
    /// What the line under the crosshair says of it. Empty for a key that need not be told.
    pub line: String,
}

impl Chance {
    pub(crate) fn of(key: Key, act: EveningAct, line: impl Into<String>) -> Self {
        Self {
            key,
            act: Some(act),
            line: line.into(),
        }
    }

    /// A key that does nothing now, and why.
    #[allow(dead_code, reason = "for the parts that are not built yet")]
    pub(crate) fn idle(key: Key, line: impl Into<String>) -> Self {
        Self {
            key,
            act: None,
            line: line.into(),
        }
    }
}

/// A press, for the part that it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EveningAct {
    Seats(seats::Act),
    Drinks(drinks::Act),
    Keeper(keeper::Act),
    Shove(shove::Act),
    Ring(ring::Act),
    Closing(closing::Act),
}

/// What somebody may do with the verb `join_in {"what": …}`, and how their prompt puts it.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub what: &'static str,
    pub does: String,
}

/// What the game is told of the evening.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EveningView {
    /// At most one for each key.
    pub chances: Vec<Chance>,
    pub seats: seats::View,
    pub drinks: drinks::View,
    pub shove: shove::View,
    pub ring: ring::View,
    pub ale: ale::View,
    pub closing: closing::View,
    /// The last thing that the player was told, and how many there have been: one is news once.
    pub notice: Option<(u32, String)>,
}

/// When it is, and who is who in this poll.
#[derive(Debug, Clone)]
pub struct Moment {
    pub player: ActorId,
    pub time: WorldTime,
    /// The engine's own seconds.
    pub now: f64,
    /// Whom the player talks with, who is not to be sent anywhere.
    pub talks: Option<ActorId>,
}

impl Evening {
    /// Where somebody is to be in the house, if any part has sent them to a place there.
    pub fn place(&self, who: &ActorId) -> Option<Spot> {
        self.places.get(who)?.values().next_back().copied()
    }

    /// Everybody who has been sent to a place, with it.
    pub fn places(&self) -> impl Iterator<Item = (&ActorId, Spot)> {
        self.places
            .iter()
            .filter_map(|(who, places)| Some((who, *places.values().next_back()?)))
    }

    /// Whose place that is, also while another part has them elsewhere.
    pub fn kept_for(&self, spot: Spot) -> Option<&ActorId> {
        let mut all = self.places.iter();
        all.find_map(|(who, places)| places.values().any(|to| *to == spot).then_some(who))
    }

    /// Where one part wants somebody, whatever comes before it.
    pub fn place_by(&self, part: Part, who: &ActorId) -> Option<Spot> {
        self.places.get(who)?.get(&part).copied()
    }

    /// Whom a part has sent somewhere.
    pub fn sent_by(&self, part: Part) -> impl Iterator<Item = (&ActorId, Spot)> {
        self.places
            .iter()
            .filter_map(move |(who, places)| Some((who, *places.get(&part)?)))
    }
}

/// Send somebody to a place in the house. The round walks them there, turns them the way it looks,
/// and has them sit down if it is a seat.
pub(crate) fn send(world: &mut World, part: Part, who: &ActorId, to: Spot) {
    let places = world.evening.places.entry(who.clone()).or_default();
    places.insert(part, to);
}

/// The part is done with somebody, who goes back to where another part has them, or to their round.
pub(crate) fn let_go(world: &mut World, part: Part, who: &ActorId) {
    if let Some(places) = world.evening.places.get_mut(who) {
        places.remove(&part);
        if places.is_empty() {
            world.evening.places.remove(who);
        }
    }
}

/// Whether somebody has come to the place that they were sent to, and stands or sits there.
pub fn is_there(world: &World, who: &ActorId) -> bool {
    let to = world.evening.place(who);
    to.is_some_and(|to| {
        world.characters.get(who).is_some_and(|character| {
            !character.is_walking() && character.position_m().distance(to.at) <= AT_IT_M
        })
    })
}

/// So near to the place is at it.
pub(crate) const AT_IT_M: f64 = 0.12;

/// The evening runs from the Lamplight bell to the Watch.
pub fn is_on(time: WorldTime) -> bool {
    matches!(time.office, Office::Lamplight | Office::Snuffing)
}

/// How many hours of it have gone, from 0 at Lamplight to 8 when the Watch rings.
pub fn hours(time: WorldTime) -> Option<f64> {
    is_on(time).then(|| (time.fraction * 24.0 - 18.0).rem_euclid(24.0))
}

/// Which evening it is, by the day on which it began: after midnight it is still yesterday's.
pub fn night(time: WorldTime) -> i64 {
    time.day - i64::from(time.fraction < Office::Dayspring.start_fraction())
}

/// A number that chance has given this evening, from 0 up to 1, for whatever `of` names. It is the
/// same whenever it is asked for, so nothing has to be saved of it.
pub(crate) fn lot(night: i64, of: &str) -> f64 {
    // FNV-1a, and its high bits stirred once more.
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for byte in night.to_le_bytes().into_iter().chain(of.bytes()) {
        h = (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h = (h ^ (h >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    (h >> 11) as f64 / (1_u64 << 53) as f64
}

pub(crate) fn refusal(message: impl Into<String>) -> ActionError {
    ActionError::new(ActionErrorCode::InvalidAction, message)
}

/// Tell the player something that answers no press.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn tell_player(world: &mut World, line: impl Into<String>) {
    let notice = &mut world.evening.notice;
    let count = notice.as_ref().map_or(0, |(count, _)| *count) + 1;
    *notice = Some((count, line.into()));
}

/// Somebody is to have the next word: to answer a press of a key, to greet, or to drink to somebody.
/// What they say is their own.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn wants_a_word(world: &mut World, who: &ActorId) {
    let turns = &mut world.evening.turns;
    if !turns.contains(who) {
        turns.push(who.clone());
    }
}

/// Something has been said, by the player or by anybody else, wherever in the city.
pub(crate) fn heard(world: &mut World, player: &ActorId, said: &DomainEvent) {
    memory::heard(world, player, said);
}

/// Whether it is the evening and the player is within the walls of the house.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn player_is_in(world: &World, player: &ActorId) -> bool {
    world.current_time.is_some_and(is_on)
        && world.characters.get(player).is_some_and(|player| {
            crate::round::ox_room::within_the_house(player.position_m())
        })
}

/// What each key does where the player is. The room above and its keeper have P and H before the
/// evening has, where they say something of them. Of its own parts the game comes before the
/// dance, and the seat last.
pub(crate) fn chances(world: &World, player: &ActorId) -> Vec<Chance> {
    let lodging = crate::tenancy::chance(world);
    let says = |it: &crate::tenancy::Chance| it.act.is_some() || !it.line.is_empty();
    let pays = lodging.as_ref().is_some_and(says).then_some(Key::P);
    let asks = lodging.and_then(|it| it.aside).map(|_| Key::H);
    let mut all: Vec<Key> = pays.into_iter().chain(asks).collect();
    let parts = [
        closing::chances(world, player),
        shove::chances(world, player),
        ring::chances(world, player),
        drinks::chances(world, player),
        keeper::chances(world, player),
        seats::chances(world, player),
    ];
    let mut chances = parts.concat();
    chances.retain(|chance| {
        let free = !all.contains(&chance.key);
        if free {
            all.push(chance.key);
        }
        free
    });
    chances
}

/// The press of a key that the last [`EveningView`] named.
pub(crate) fn act(
    world: &mut World,
    moment: &Moment,
    act: EveningAct,
) -> Result<String, ActionError> {
    match act {
        EveningAct::Seats(act) => seats::act(world, moment, act),
        EveningAct::Drinks(act) => drinks::act(world, moment, act),
        EveningAct::Keeper(act) => keeper::act(world, moment, act),
        EveningAct::Shove(act) => shove::act(world, moment, act),
        EveningAct::Ring(act) => ring::act(world, moment, act),
        EveningAct::Closing(act) => closing::act(world, moment, act),
    }
}

/// What goes on by itself. Each line is for the log.
pub(crate) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let mut lines = Vec::new();
    // When the Watch has rung nobody is kept any longer.
    if !is_on(moment.time) && !world.evening.places.is_empty() {
        world.evening.places.clear();
        lines.push("the evening is over".into());
    }
    lines.extend(seats::tick(world, round, moment));
    lines.extend(guests::tick(world, round, moment));
    lines.extend(drinks::tick(world, round, moment));
    lines.extend(memory::tick(world, round, moment));
    lines.extend(keeper::tick(world, round, moment));
    lines.extend(shove::tick(world, round, moment));
    lines.extend(ring::tick(world, round, moment));
    lines.extend(ale::tick(world, round, moment));
    lines.extend(closing::tick(world, round, moment));
    lines
        .into_iter()
        .map(|line| format!("[evening] {line}"))
        .collect()
}

/// Whoever moves in another way than the round walks them, a tick of the movement at a time: the
/// ring of those who dance. Whoever was moved goes into `moved`.
pub(crate) fn step(world: &mut World, round: &Round, dt: f64, moved: &mut BTreeSet<ActorId>) {
    ring::step(world, round, dt, moved);
}

/// What somebody's prompt says of the evening. Whoever has nothing to do with it has the same
/// prompt as ever, to the byte.
pub fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    // What they remember of it, and what they have drunk, they have with them by day too.
    let kept = [memory::briefing(world, actor), ale::briefing(world, actor)];
    let mut parts: Vec<String> = kept.into_iter().flatten().collect();
    if world.current_time.is_some_and(is_on) {
        let now = [
            guests::briefing(world, actor),
            seats::briefing(world, actor),
            drinks::briefing(world, actor),
            keeper::briefing(world, actor),
            shove::briefing(world, actor),
            ring::briefing(world, actor),
            closing::briefing(world, actor),
        ];
        parts.extend(now.into_iter().flatten());
    }
    (!parts.is_empty()).then(|| parts.join("\n"))
}

/// What somebody may do with `join_in` now.
pub fn offers(world: &World, actor: &ActorId) -> Vec<Offer> {
    if !world.current_time.is_some_and(is_on) {
        return Vec::new();
    }
    [
        drinks::offers(world, actor),
        keeper::offers(world, actor),
        shove::offers(world, actor),
        ring::offers(world, actor),
        closing::offers(world, actor),
    ]
    .concat()
}

/// The verb `join_in {"what": …}`. A part answers `None` for what is another's.
pub(crate) fn join_in(
    world: &mut World,
    actor: &ActorId,
    what: &str,
) -> Result<String, ActionError> {
    if !offers(world, actor).iter().any(|offer| offer.what == what) {
        return Err(refusal("there is nothing of the kind to join in here now"));
    }
    drinks::take_up(world, actor, what)
        .or_else(|| keeper::take_up(world, actor, what))
        .or_else(|| shove::take_up(world, actor, what))
        .or_else(|| ring::take_up(world, actor, what))
        .or_else(|| closing::take_up(world, actor, what))
        .unwrap_or_else(|| Err(refusal("nobody has heard of that here")))
}

pub(crate) fn view(world: &World, player: &ActorId) -> EveningView {
    EveningView {
        chances: chances(world, player),
        seats: seats::view(world, player),
        drinks: drinks::view(world, player),
        shove: shove::view(world, player),
        ring: ring::view(world, player),
        ale: ale::view(world, player),
        closing: closing::view(world, player),
        notice: world.evening.notice.clone(),
    }
}

/// The short way to something for a scripted run: `evening <part> <what>`.
pub(crate) fn stage(
    world: &mut World,
    round: &mut Round,
    moment: &Moment,
    words: &str,
) -> Result<String, String> {
    let (part, what) = words.trim().split_once(' ').unwrap_or((words.trim(), ""));
    let what = what.trim();
    match part {
        "seats" => seats::stage(world, round, moment, what),
        "guests" => guests::stage(world, round, moment, what),
        "drinks" => drinks::stage(world, round, moment, what),
        "memory" => memory::stage(world, round, moment, what),
        "keeper" => keeper::stage(world, round, moment, what),
        "shove" => shove::stage(world, round, moment, what),
        "ring" => ring::stage(world, round, moment, what),
        "ale" => ale::stage(world, round, moment, what),
        "closing" => closing::stage(world, round, moment, what),
        other => Err(format!("the evening has no part {other:?}")),
    }
}

/// How far somebody is from a spot, if they are in the world at all.
pub(crate) fn how_far(world: &World, who: &ActorId, to: Vec3) -> Option<f64> {
    Some(world.characters.get(who)?.position_m().distance(to))
}
