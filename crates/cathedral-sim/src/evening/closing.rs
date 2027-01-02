//! The last hour: the last round is called, the candles are put out one by one, and at the Watch the house
//! shuts and everybody goes home.
//!
//! It follows the clock, and nobody has to do anything for it. At half past one somebody of the
//! house cries the last round, and the band plays its last tune. Meanwhile the candles go out a
//! group at a time ([`Candles`]), at the hand of one of the two who wait on the tables, or without
//! her if she is held up. Those who sit with the player take their leave one after the other, and
//! the others drift off. At two the house is shut.
//!
//! Whoever has a model to think with is told what is so and finds their own words. Only if nothing
//! comes of it do they say the short thing that is written here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    Chance, Moment, Offer, Part, ale, hours, is_there, lot, night, seats, send, tell_player,
    wants_a_word,
};
use crate::{
    actions::apply_action,
    error::ActionError,
    ids::ActorId,
    math::Vec3,
    music::{Company, Tune, play_tune},
    perception::{cap_first, identify_ids},
    round::{
        Round,
        ox_room::{self, Spot},
    },
    tenancy::{self, HOST, say_to},
    world::World,
};

/// The hours of the evening, in which the Watch rings at 8: when the keeper comes in from his stall,
/// when the last round is called, and when those at the tables begin to leave.
const KEEPER_COMES_H: f64 = 7.2;
pub const LAST_ROUND_H: f64 = 7.5;
const LEAVING_H: f64 = 7.72;
/// The last tune is a minute long, and then the band packs up, at the latest then.
const LAST_TUNE_H: f64 = 7.93;
const PACKS_UP_H: f64 = 7.97;
/// From the Watch until the Kindling all the candles are out, by the hours of the clock. Then
/// somebody lights them again, for those who clean.
const DARK: std::ops::Range<f64> = 2.0..5.0;

/// So long somebody has to find their own words, in seconds of the engine.
const OWN_WORDS_S: f64 = 9.0;
/// And so long it is between two who take their leave.
const ONE_AT_A_TIME_S: f64 = 6.0;
/// So near the keeper tells the player that it is shut.
const TOLD_M: f64 = 14.0;

/// Who cries the last round, and the first of them who is in the room does it: Bertran, Sibbe Hobbe
/// at the casks, and the two who wait on the tables.
const CRIERS: [&str; 4] = [HOST, "dsbhb", SERVER, TAPSTER];
/// Aldith Lark puts out the candles in the public room, and Sibbe Pell those of the two others.
const TAPSTER: &str = "p001e";
const SERVER: &str = "p001g";

/// The candles that are put out together, or nearly so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Candles {
    /// Ede Rook's room.
    Games,
    /// On the tables and the walls of the public room.
    Tables,
    /// The ring that hangs towards the kitchen.
    KitchenRing,
    Dance,
    /// The ring over the long table, the last.
    LongTable,
}

impl Candles {
    /// In the order in which they are put out.
    pub const ALL: [Self; 5] = [
        Self::Games,
        Self::Tables,
        Self::KitchenRing,
        Self::Dance,
        Self::LongTable,
    ];

    /// When somebody puts them out, and when they are out at the latest.
    fn due(self) -> [f64; 2] {
        match self {
            Self::Games => [7.64, 7.72],
            Self::Tables => [7.66, 7.76],
            Self::KitchenRing => [7.82, 7.87],
            Self::Dance => [7.94, 7.97],
            Self::LongTable => [7.96, 7.99],
        }
    }

    /// Who does it, and where they stand for it.
    fn hand(self) -> (&'static str, Spot) {
        match self {
            Self::Games => (SERVER, seats::stand([6.15, 11.1], 0.0)),
            Self::Dance => (SERVER, seats::stand([7.6, 20.05], 270.0)),
            Self::Tables => (TAPSTER, stand([-235.125, -329.875], -90.0)),
            Self::KitchenRing => (TAPSTER, stand([-233.625, -331.875], 180.0)),
            Self::LongTable => (TAPSTER, stand([-231.625, -328.625], -50.0)),
        }
    }

    fn room(self) -> seats::Room {
        match self {
            Self::Games => seats::Room::Games,
            Self::Dance => seats::Room::Dance,
            Self::Tables | Self::KitchenRing | Self::LongTable => seats::Room::Taproom,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Where the keeper stands to cry the last round, if nothing else has brought him in by then.
const KEEPER: Spot = stand([-231.125, -333.125], 180.0);

/// On the floor of the public room.
const fn stand([x, z]: [f64; 2], looks: f64) -> Spot {
    Spot {
        at: Vec3::new(x, crate::nav::WALK_Y, z),
        looks,
        seat: None,
    }
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Closing {
    /// The evening that the rest is about.
    night: Option<i64>,
    /// The last round has been called.
    called: bool,
    /// Which candles are out, in the order of [`Candles::ALL`].
    out: [bool; 5],
    /// The band has been asked for its last tune, and has packed up.
    last_tune: bool,
    packed: bool,
    /// Who has taken leave of the player, or is about to.
    leaves: BTreeMap<ActorId, Leave>,
    /// Who has left the house.
    gone: Vec<ActorId>,
    /// When the last of them began, in the engine's seconds.
    last_leave: Option<f64>,
    /// The house is shut, and the player has been told.
    shut: bool,
}

/// Somebody takes leave of the player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Leave {
    /// Since when, in the engine's seconds.
    at: f64,
    /// The last thing that they said before that.
    said: Option<String>,
    done: bool,
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// Which candles are out, in the order of [`Candles::ALL`].
    pub out: [bool; 5],
}

impl View {
    pub fn is_out(&self, candles: Candles) -> bool {
        self.out[candles.index()]
    }
}

pub(super) fn chances(_: &World, _: &ActorId) -> Vec<Chance> {
    Vec::new()
}

pub(super) fn act(_: &mut World, _: &Moment, act: Act) -> Result<String, ActionError> {
    match act {}
}

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let tonight = night(moment.time);
    let Some(hour) = hours(moment.time) else {
        return shut(world, moment, tonight).into_iter().collect();
    };
    if world.evening.closing.night != Some(tonight) {
        world.evening.closing = Closing {
            night: Some(tonight),
            ..Closing::default()
        };
    }
    if hour < KEEPER_COMES_H {
        return Vec::new();
    }
    let mut lines = Vec::new();
    lines.extend(the_keeper_comes_in(world, round, moment));
    if hour < LAST_ROUND_H && !world.evening.closing.called {
        return lines;
    }
    lines.extend(the_last_round(world, moment, tonight));
    lines.extend(the_band(world, hour));
    lines.extend(put_out_the_candles(world, round, moment, hour));
    lines.extend(the_others_go(world, moment, tonight, hour));
    lines.extend(good_night(world, moment, tonight, hour));
    lines
}

fn id(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

/// Whether somebody is in the public room.
fn is_in(world: &World, who: &ActorId) -> bool {
    world.is_present(who) && seats::is_in(world, who, seats::Room::Taproom)
}

/// The last thing that somebody said.
fn last_words(world: &World, who: &ActorId) -> Option<String> {
    let history = world.characters.get(who)?.recent_history();
    let said = history
        .iter()
        .rev()
        .find(|line| line.starts_with("You said"));
    said.cloned()
}

fn notify(world: &mut World, who: &ActorId, percept: impl Into<String>) {
    if let Some(character) = world.characters.get_mut(who) {
        character.notify_percept(percept);
    }
}

/// One of a few things to say. The same person says the same that night.
fn words<'a, const N: usize>(night: i64, of: &str, all: [&'a str; N]) -> &'a str {
    all[(lot(night, of) * N as f64) as usize % N]
}

/// Bertran has his pot in the lane until late, and comes in to shut his house.
fn the_keeper_comes_in(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let host = id(HOST);
    let comes = !is_in(world, &host)
        && world.evening.place(&host).is_none()
        && moment.talks.as_ref() != Some(&host)
        && round.has_a_moment(world, &host, moment.time);
    comes.then(|| {
        send(world, Part::Closing, &host, KEEPER);
        "the keeper comes in to shut the house".into()
    })
}

/// Somebody of the house cries that it is the last round.
fn the_last_round(world: &mut World, moment: &Moment, tonight: i64) -> Option<String> {
    if world.evening.closing.called {
        return None;
    }
    world.evening.closing.called = true;
    super::drinks::call_the_last_round(world);
    let crier = CRIERS.map(id).into_iter().find(|who| is_in(world, who));
    let Some(crier) = crier else {
        return Some("it is time for the last round, and nobody is there to call it".into());
    };
    let cry = words(
        tonight,
        "last round",
        [
            "Last round! Last round, and then we shut!",
            "Last round, all of you! At two the door is shut!",
            "That is the last round! Drink up when you have it!",
        ],
    );
    let said = json!({"text": cry, "how": "shouting"});
    let _ = apply_action(world, &crier, "say", &said);
    if super::player_is_in(world, &moment.player) {
        tell_player(world, "The last round is called. The house shuts at two");
    }
    Some(format!("{crier} calls the last round"))
}

/// The band plays its last tune, and packs up after it.
fn the_band(world: &mut World, hour: f64) -> Option<String> {
    let band = || Company::Ox.members().iter().map(|who| id(who));
    let ready = band().find(|who| world.music.is_ready(who));
    if !world.evening.closing.last_tune {
        world.evening.closing.last_tune = true;
        let leader = ready?;
        let last = json!({"tune": Tune::OneMoreTurn.title()});
        // If it is the one that they play already, or are about to, it is the last one all the same.
        return play_tune(world, &leader, &last).ok();
    }
    let plays = world.music.stage(Company::Ox).playing().is_some();
    if world.evening.closing.packed || hour < LAST_TUNE_H || plays && hour < PACKS_UP_H {
        return None;
    }
    world.evening.closing.packed = true;
    let leader = ready?;
    let _ = play_tune(world, &leader, &json!({"tune": null}));
    for who in band() {
        if world.music.is_ready(&who) {
            notify(
                world,
                &who,
                "That was the last tune of the evening. You pack up what you play on.",
            );
            goes_home(world, &who);
        }
    }
    Some("the band packs up".into())
}

/// Whoever leaves the house sets out for their own door, or for Maren's Green if they have none. At two
/// they are let go, and their round has them as before.
fn goes_home(world: &mut World, who: &ActorId) -> bool {
    let green = || {
        let nav = world.nav.as_deref()?;
        Some(nav.node_point(nav.place("Maren's Green")?.node))
    };
    let home = world.places.home_of(who).map(|home| home.point);
    let Some(at) = home.or_else(green) else {
        return false;
    };
    let to = Spot {
        at,
        looks: 0.0,
        seat: None,
    };
    send(world, Part::Closing, who, to);
    let gone = &mut world.evening.closing.gone;
    if !gone.contains(who) {
        gone.push(who.clone());
    }
    true
}

/// One of the two who wait on the tables goes from candle to candle. Whoever is held up does not hold
/// up the night: when it is time they go out by themselves.
fn put_out_the_candles(
    world: &mut World,
    round: &Round,
    moment: &Moment,
    hour: f64,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut busy: Vec<&str> = Vec::new();
    for candles in Candles::ALL {
        if world.evening.closing.out[candles.index()] {
            continue;
        }
        let [mut due, mut late] = candles.due();
        // Nobody puts out the light over what the player is at in the two rooms behind, until the
        // house shuts.
        let room = candles.room();
        if room != seats::Room::Taproom && seats::is_in(world, &moment.player, room) {
            [due, late] = [7.94_f64.max(due), 7.98];
        }
        let (who, spot) = candles.hand();
        let hand = id(who);
        // The next of hers after this one waits.
        let hers = !busy.contains(&who);
        busy.push(who);
        let sent = world.evening.place_by(Part::Closing, &hand) == Some(spot);
        if hers && !sent && hour < late {
            let free = moment.talks.as_ref() != Some(&hand)
                && round.has_a_moment(world, &hand, moment.time);
            if free {
                send(world, Part::Closing, &hand, spot);
            }
        }
        let does = hers && sent && hour >= due && is_there(world, &hand);
        if !does && hour < late {
            continue;
        }
        world.evening.closing.out[candles.index()] = true;
        lines.push(match does {
            true => format!("{who} puts out the candles: {candles:?}"),
            false => format!("the candles have burnt down: {candles:?}"),
        });
    }
    lines
}

/// Whoever does not sit with the player gets up and goes, one now and one then. The rooms behind
/// empty before their candles are put out.
fn the_others_go(world: &mut World, moment: &Moment, tonight: i64, hour: f64) -> Vec<String> {
    let company: Vec<ActorId> = seats::company(world).into_iter().cloned().collect();
    let sent: Vec<(ActorId, Option<seats::Number>)> = world
        .evening
        .sent_by(Part::Guests)
        .map(|(who, spot)| (who.clone(), seats::number(spot)))
        .collect();
    let mut lines = Vec::new();
    for (who, seat) in sent {
        let stays = company.contains(&who)
            || moment.talks.as_ref() == Some(&who)
            || world.evening.place_by(Part::Closing, &who).is_some();
        if stays {
            continue;
        }
        let chance = lot(tonight, &format!("leaves {who}"));
        let at = match seat.and_then(seats::place_of).map(|place| place.room) {
            Some(seats::Room::Games) => 7.56 + 0.1 * chance,
            Some(seats::Room::Dance) => 7.9 + 0.05 * chance,
            _ => LEAVING_H + 0.24 * chance,
        };
        if hour >= at && goes_home(world, &who) {
            lines.push(format!("{who} leaves for the night"));
        }
    }
    lines
}

/// Those who sit with the player say good night, one after the other, and the guests among them
/// leave with that.
fn good_night(world: &mut World, moment: &Moment, tonight: i64, hour: f64) -> Vec<String> {
    let mut lines = Vec::new();
    let begun: Vec<(ActorId, Leave)> = world.evening.closing.leaves.clone().into_iter().collect();
    for (who, leave) in begun {
        if leave.done {
            continue;
        }
        let spoke = last_words(world, &who) != leave.said;
        let waited = !(0.0..OWN_WORDS_S).contains(&(moment.now - leave.at));
        if !spoke && !waited {
            continue;
        }
        if let Some(leave) = world.evening.closing.leaves.get_mut(&who) {
            leave.done = true;
        }
        if !spoke {
            say_to(world, &who, &moment.player, farewell(world, &who, tonight));
        }
        let wave = json!({"kind": "wave", "to": moment.player.as_str()});
        let _ = apply_action(world, &who, "gesture", &wave);
        let guest = world.evening.place_by(Part::Guests, &who).is_some();
        if guest && moment.talks.as_ref() != Some(&who) {
            goes_home(world, &who);
        }
        lines.push(format!("{who} says good night to the player"));
    }
    if hour < LEAVING_H {
        return lines;
    }
    let last = world.evening.closing.last_leave;
    if last.is_some_and(|last| (0.0..ONE_AT_A_TIME_S).contains(&(moment.now - last))) {
        return lines;
    }
    let guest = |who: &ActorId| world.evening.place_by(Part::Guests, who).is_some();
    let company = seats::company(world);
    // Children are asleep on the bench by then, and nobody waits for a word from the band.
    let next = company
        .into_iter()
        .filter(|who| {
            !world.evening.closing.leaves.contains_key(*who)
                && world.evening.place_by(Part::Closing, who).is_none()
                && ale::is_grown(world, who)
                && Company::of(who).is_none()
        })
        .min_by_key(|who| (!guest(who), (*who).clone()))
        .cloned();
    let Some(who) = next else {
        return lines;
    };
    let player = identify_ids(world, &who, &moment.player);
    let percept = if guest(&who) {
        format!(
            "It is nearly two and the house shuts. You get up to go home, and take leave of {player}, with whom you have sat this evening."
        )
    } else {
        format!(
            "It is nearly two and the house shuts. You take leave of {player}, with whom you have sat this evening."
        )
    };
    let leave = Leave {
        at: moment.now,
        said: last_words(world, &who),
        done: false,
    };
    notify(world, &who, percept);
    wants_a_word(world, &who);
    let closing = &mut world.evening.closing;
    closing.leaves.insert(who, leave);
    closing.last_leave = Some(moment.now);
    lines
}

/// What somebody says at leaving who has no words of their own. Drink has its part in it.
fn farewell(world: &World, who: &ActorId, tonight: i64) -> &'static str {
    let of = format!("good night {who}");
    if ale::felt(world, who) < 0.3 {
        return words(
            tonight,
            &of,
            [
                "Good night to you. Mind how you go.",
                "That is me for home. Good night.",
                "Until another evening, then.",
                "Good night. You were good company.",
            ],
        );
    }
    match ale::manner(who) {
        ale::Manner::Loud => words(
            tonight,
            &of,
            [
                "Good night! Good night, all of you!",
                "Best table in the house, this was! Good night!",
            ],
        ),
        ale::Manner::Soft => words(
            tonight,
            &of,
            [
                "You are a good soul, you are. Good night.",
                "I could sit here until morning. Good night, good night.",
            ],
        ),
        ale::Manner::Sleepy => words(
            tonight,
            &of,
            ["Bed. Good night.", "I was nearly asleep there. Good night."],
        ),
    }
}

/// At the Watch the keeper shuts the house, and whoever still sits there is told.
fn shut(world: &mut World, moment: &Moment, tonight: i64) -> Option<String> {
    let closing = &world.evening.closing;
    if closing.shut || !closing.called || closing.night != Some(tonight) {
        return None;
    }
    world.evening.closing.shut = true;
    let player = &moment.player;
    let at = world.characters.get(player)?.position_m();
    if !ox_room::within_the_house(at) {
        return Some("the house is shut".into());
    }
    let home = tenancy::is_home(world);
    let host = id(HOST);
    let near = super::how_far(world, &host, at).is_some_and(|far| far <= TOLD_M);
    let hears = world.characters.get(&host).is_some_and(|host| {
        world.is_present(host.id()) && world.hears_between(host.position_m(), at)
    });
    if near && hears {
        let player_is = cap_first(&identify_ids(world, &host, player));
        notify(
            world,
            &host,
            match home {
                true => format!(
                    "It is two, and you shut the house for the night. {player_is} is still there, and has the room upstairs."
                ),
                false => format!(
                    "It is two, and you shut the house for the night. {player_is} is still there, and has no bed here."
                ),
            },
        );
        let said = match home {
            true => "That is two, and I shut. You know the way up. Good night.",
            false => "That is two, and I shut. Home with you, and good night.",
        };
        say_to(world, &host, player, said);
    }
    tell_player(
        world,
        match home {
            true => "The Hungry Ox is shut for the night. Your room is up the stair",
            false => "The Hungry Ox is shut for the night",
        },
    );
    Some("the house is shut, and the player is still there".into())
}

/// Whoever is in the house knows that it is about to shut.
pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let closing = &world.evening.closing;
    let character = world.characters.get(actor)?;
    if !closing.called || !ox_room::within_the_house(character.position_m()) {
        return None;
    }
    let dark = closing.out.iter().filter(|out| **out).count();
    let candles = match dark {
        0 => "",
        5 => " The candles are out, and only the fire still gives some light.",
        _ => " The candles are being put out one after the other.",
    };
    let house = CRIERS.contains(&actor.as_str());
    let shuts = match house {
        true => "You have to have everybody out by then.",
        false => "Everybody is to go home then, and so are you.",
    };
    Some(format!(
        "The last round has been called at The Hungry Ox, and the house shuts at two, which is soon.{candles} {shuts}"
    ))
}

/// Who sits with the player can leave before the others do.
const GOOD_NIGHT: &str = "good_night";

pub(super) fn offers(world: &World, actor: &ActorId) -> Vec<Offer> {
    let evening = &world.evening;
    let may = evening.closing.called
        && evening.place_by(Part::Guests, actor).is_some()
        && evening.place_by(Part::Closing, actor).is_none()
        && seats::company(world).contains(&actor);
    may.then(|| Offer {
        what: GOOD_NIGHT,
        does: "get up from the table and go home. Say good night to those you sat with as well"
            .into(),
    })
    .into_iter()
    .collect()
}

pub(super) fn take_up(
    world: &mut World,
    actor: &ActorId,
    what: &str,
) -> Option<Result<String, ActionError>> {
    if what != GOOD_NIGHT {
        return None;
    }
    let name = world.characters.get(actor)?.name().to_string();
    if !goes_home(world, actor) {
        return Some(Err(super::refusal("there is no way home from here")));
    }
    // They have said what they wanted to.
    let done = Leave {
        at: 0.0,
        said: None,
        done: true,
    };
    world.evening.closing.leaves.insert(actor.clone(), done);
    Some(Ok(format!("{name} gets up to go home")))
}

pub(super) fn view(world: &World, _: &ActorId) -> View {
    let Some(time) = world.current_time else {
        return View::default();
    };
    let out = match hours(time) {
        Some(_) if world.evening.closing.night == Some(night(time)) => world.evening.closing.out,
        Some(_) => [false; 5],
        // After the Watch has rung they are all out.
        None => [DARK.contains(&(time.fraction * 24.0)); 5],
    };
    View { out }
}

/// `evening closing now`: the last round is called, at any hour of the evening, and the rest goes by
/// the clock. `evening closing candles 3`: so many of the five groups of candles are out.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    hours(moment.time).ok_or("it is not evening")?;
    let tonight = night(moment.time);
    if world.evening.closing.night != Some(tonight) {
        world.evening.closing = Closing {
            night: Some(tonight),
            ..Closing::default()
        };
    }
    if what == "now" {
        return the_last_round(world, moment, tonight).ok_or("it has been called already".into());
    }
    let count: usize = what
        .strip_prefix("candles ")
        .and_then(|count| count.trim().parse().ok())
        .filter(|count| *count <= Candles::ALL.len())
        .ok_or_else(|| {
            format!("closing {what:?}? There is `now` and `candles 0` to `candles 5`")
        })?;
    for (k, out) in world.evening.closing.out.iter_mut().enumerate() {
        *out = k < count;
    }
    Ok(format!("{count} of the five groups of candles are out"))
}
