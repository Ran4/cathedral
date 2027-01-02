//! What there is to drink at the Ox: what it is, what it costs, who brings it to the table, the mug in the
//! player's hand, and the slate. Whoever has drunk is told to [`super::ale::swallow`].
//!
//! The player asks for a pot from where they sit ([`Act::Ask`]), or stands the whole table a round
//! ([`Act::Round`]). One of the two who wait on the tables ([`SERVERS`]) goes to the casks, has it drawn and
//! brings it. It is paid for in the hand if the player has the sparks, and chalked on Bertran's slate if
//! not ([`slate::chalk_for_the_player`]). Small ale is two pots for a spark and next to no drink at all, and
//! whoever has it in their mind gets it all evening, also when somebody else pays.
//!
//! Whoever sits at the player's table has a pot of their own, and drinks from it by themselves. When
//! most of those are empty the house comes round, or somebody stands the next round: whoever has lost a
//! game or has said so ([`next_round_is_on`]), and one of them for each that the player has stood. Who
//! lifts the pot to somebody has theirs lifted in return.
//!
//! Hot spiced wine is Renna Tapster's, at the Bellstand ([`LADLE`]). She pours it where she stands,
//! for four sparks in the hand, and wants the cup back.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    Chance, EveningAct, Key, Moment, Offer, Part, ale, how_far, is_on, is_there, let_go, lot,
    memory::{self, Happened},
    night, player_is_in, refusal,
    rooms::{DANCE_SEATS, DANCE_STANDS, GAMES_SEATS, GAMES_STANDS},
    seats::{self, Number, Room, place_of, seat},
    send, tell_player, wants_a_word,
};
use crate::{
    HUNGER_MAX, THIRST_MAX,
    error::ActionError,
    ids::ActorId,
    inquiry::counted,
    item::{Item, ItemKind},
    math::Vec3,
    perception::{cap_first, identify_ids},
    round::{
        Round,
        ox_room::{self, LANE, STANDING, Spot},
    },
    slate, tenancy,
    world::World,
};

/// Those who wait on the tables, and the one who draws the ale, who goes if neither of them can.
const SERVERS: [&str; 2] = ["p001e", "p001g"];
const DRAWER: &str = "dsbhb";
/// Renna Tapster of the Bell and Ladle.
pub const LADLE: &str = "gr8tp";

/// A pot is empty after so many pulls.
pub const SIPS: u8 = 6;
/// A look round the table, in seconds of the engine.
const LOOK_S: f64 = 0.5;
/// So long it takes to draw what was asked for.
const DRAWS_S: f64 = 3.0;
/// Nobody has a hand free for so long, and then the order is forgotten.
const PATIENCE_S: f64 = 60.0;
/// Whoever has not come so far in that time has been stopped on the way.
const WALK_S: f64 = 40.0;
const TRIES: u8 = 3;
/// Between one pull and the next of those at the table, the least and the most.
const SIPS_S: [f64; 2] = [18.0, 40.0];
/// Most of the pots are empty for so long before somebody does something about it, and so long they
/// wait for the player whose round it is.
const DRY_S: f64 = 5.0;
const WAITS_FOR_THE_PLAYER_S: f64 = 90.0;
/// They lift their pots so long after a round has come.
const CHEERS_S: f64 = 2.0;
/// Somebody of the house takes an empty pot out of the hand of whoever stands there with it.
const TAKES_IT_BACK_S: f64 = 15.0;
/// Whom one drinks to: so near, and so near to what one looks at.
const TOAST_M: f64 = 3.4;
const TOAST_DEGREES: f64 = 14.0;
/// At the casks, and at Renna's side.
const AT_THE_CASKS_M: f64 = 2.6;
const AT_THE_LADLE_M: f64 = 2.5;
/// So far from the house the pot goes back to it.
const IN_THE_LANE_M: f64 = 9.0;
const FROM_THE_LADLE_M: f64 = 15.0;
/// Who stands so near shares a round with whoever is on their feet.
const ROUND_ME_M: f64 = 3.2;
/// Whoever waits on tables hears what is asked for from so far off.
const HEARS_M: f64 = 4.0;
/// No more than so many drink with the player at once: the nearest, where more stand about them.
pub const AT_A_TABLE: usize = 8;

/// What there is, from the weakest on.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Drink {
    Small,
    #[default]
    Ale,
    Cider,
    Mead,
    /// Renna Tapster's, and nobody else's.
    Wine,
}

impl Drink {
    pub const ALL: [Self; 5] = [Self::Small, Self::Ale, Self::Cider, Self::Mead, Self::Wine];
    /// What the Ox has.
    pub const OF_THE_HOUSE: [Self; 4] = [Self::Small, Self::Ale, Self::Cider, Self::Mead];

    /// The row of `items.json`, which has the price of it and what it does.
    pub fn kind(self) -> ItemKind {
        ItemKind::from_raw(match self {
            Self::Small => "small_ale",
            Self::Ale => "ale",
            Self::Cider => "cider",
            Self::Mead => "mead",
            Self::Wine => "spiced_wine",
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "small ale",
            Self::Ale => "ale",
            Self::Cider => "cider",
            Self::Mead => "mead",
            Self::Wine => "hot spiced wine",
        }
    }

    /// "a pot of cider".
    fn pot(self) -> String {
        let vessel = if self == Self::Wine { "cup" } else { "pot" };
        format!("a {vessel} of {}", self.name())
    }

    fn named(what: &str) -> Option<Self> {
        let what = what.replace('_', " ");
        Self::ALL.into_iter().find(|drink| {
            drink.name() == what
                || drink.kind().as_str() == what
                || what == "small" && *drink == Self::Small
                || what == "wine" && *drink == Self::Wine
        })
    }

    fn next(self) -> Self {
        let all = Self::OF_THE_HOUSE;
        let at = all.iter().position(|drink| *drink == self);
        all[at.map_or(0, |at| (at + 1) % all.len())]
    }
}

/// A pot that somebody drinks from.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pot {
    pub drink: Drink,
    /// So many pulls are left in it, of [`SIPS`].
    pub left: u8,
    /// The seat before which it stands, or `None` in the hand of whoever is on their feet.
    pub at: Option<Number>,
    /// How often its owner has drunk this evening, and how many of those times to somebody. They go
    /// on from pot to pot.
    pub sips: u32,
    pub toasts: u32,
}

/// Who pays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Pays {
    /// Each their own, as they do when the player has no part in it.
    Own,
    Player,
    Other(ActorId),
}

/// How far somebody of the house has come with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Stage {
    /// Nobody has a hand free yet.
    Called,
    /// On the way to the casks.
    Goes,
    Draws,
    /// On the way to the table, with the pots.
    Brings,
}

/// What has been asked for, and is on its way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Order {
    /// A pot for the player, and for the others at the table.
    mine: Option<(Drink, Pays)>,
    table: Option<Pays>,
    by: Option<ActorId>,
    stage: Stage,
    /// Since when it stands so, in the engine's seconds, once the next poll has seen it.
    since: Option<f64>,
    tries: u8,
}

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Drinks {
    /// The evening that the rest is of.
    night: Option<i64>,
    /// Who pays for the next round, once a game or a word has settled it.
    next_round: Option<ActorId>,
    /// The last round has been called, and nobody is served after it.
    last_round: bool,
    /// The player has had theirs of it, and the table has.
    had_the_last: [bool; 2],
    /// The pot of the player.
    mug: Option<Pot>,
    /// Since when they stand there with an empty one in the hand.
    emptied: Option<f64>,
    /// What they have in mind to drink, and whether the next is for the whole table.
    drink: Drink,
    for_all: bool,
    /// Of two pots of small ale for a spark one has come.
    half: bool,
    /// What the others at the table have, and when they drink next.
    pots: BTreeMap<ActorId, Pot>,
    thirsty: BTreeMap<ActorId, f64>,
    orders: Vec<Order>,
    /// So many rounds the others owe the player.
    returns: u32,
    /// Who stood the last one, and how many there have been.
    stood: Option<ActorId>,
    rounds: u32,
    /// Since when most of the pots are empty, and whether the player has been told that it is theirs.
    dry: Option<f64>,
    told: bool,
    cheers: Option<f64>,
    next_look: f64,
}

/// The next round is on somebody: they have lost a game, or they have said so.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn next_round_is_on(world: &mut World, who: &ActorId) {
    let drinks = &mut world.evening.drinks;
    drinks.next_round = Some(who.clone());
    drinks.told = false;
}

/// The last round of the night is called ([`super::closing`]). The player may have one pot more, the
/// others get theirs filled once, and after that nobody is served.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn call_the_last_round(world: &mut World) {
    world.evening.drinks.last_round = true;
}

/// What somebody drinks of an evening when nobody asks them: "a pot of cider".
#[allow(dead_code, reason = "for the keeper, who knows it")]
pub(crate) fn usual(world: &World, who: &ActorId) -> Option<String> {
    world.characters.get(who)?;
    Some(usual_of(world, who).pot())
}

fn usual_of(world: &World, who: &ActorId) -> Drink {
    if !ale::is_grown(world, who) {
        return Drink::Small;
    }
    match lot(0, &format!("usual {who}")) {
        x if x < 0.60 => Drink::Ale,
        x if x < 0.78 => Drink::Small,
        x if x < 0.93 => Drink::Cider,
        _ => Drink::Mead,
    }
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {
    /// A pull at the pot.
    Drink,
    /// The same, to whoever the player looks at.
    DrinkTo,
    /// A pot of it, please.
    Ask(Drink),
    /// A round for the table, with that for the player.
    Round(Drink),
    /// Have another drink in mind.
    Other,
    /// The next is for the whole table, or for the player alone.
    ForAll,
}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    pub mug: Option<Pot>,
    /// The pots of the others.
    pub pots: Vec<(ActorId, Pot)>,
    /// Who is on the way from the casks, and with how many.
    pub brings: Option<(ActorId, u8)>,
}

fn id(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

/// How long ago that was. After a load the seconds may have begun anew, and then it is long ago.
fn ago(now: f64, then: f64) -> f64 {
    if then > now { 1e9 } else { now - then }
}

/// How the player is told of somebody: by name if they know it, or else as `or`.
fn called<'a>(world: &'a World, player: &ActorId, who: &ActorId, or: &'a str) -> &'a str {
    let knows = |id: &ActorId| world.characters[id].knows().contains(who);
    if knows(player) {
        world.characters[who].name()
    } else {
        or
    }
}

fn sparks(n: u32) -> String {
    counted(n as usize, "spark")
}

/// What one pot costs.
fn price(world: &World, drink: Drink) -> u32 {
    let probe = Item::new(crate::ids::ItemId::from_raw("pot"), drink.kind().as_str());
    world.item_catalog.price_sparks(&probe).unwrap_or(1)
}

/// What they cost together, and whether a pot of small ale is paid for after that and has not come.
fn bill(world: &World, drinks: impl IntoIterator<Item = Drink>, half: bool) -> (u32, bool) {
    let (mut cost, mut half) = (0, half);
    for drink in drinks {
        if drink == Drink::Small {
            cost += if half { 0 } else { price(world, drink) };
            half = !half;
        } else {
            cost += price(world, drink);
        }
    }
    (cost, half)
}

/// The player pays in the hand or has it chalked up, and that is how the line puts it.
fn puts_it(world: &World, player: &ActorId, cost: u32) -> String {
    if cost == 0 {
        "paid for already".into()
    } else if world.spendable_sparks(player) >= cost {
        sparks(cost)
    } else {
        format!("{} on the slate", sparks(cost))
    }
}

/// Whether the keeper lets the player have it.
fn is_good_for(world: &World, player: &ActorId, drink: Drink, cost: u32) -> bool {
    let all_small = drink == Drink::Small && cost <= price(world, Drink::Small);
    all_small || world.spendable_sparks(player) >= cost || slate::has_room_for(world, cost)
}

const NO_MORE: &str =
    "Bertran chalks up no more strong drink for you before you have paid him some";

/// Who sits at the player's table and is down on the seat, or who stands about them if they are on
/// their feet themselves.
fn party(world: &World, player: &ActorId) -> Vec<(ActorId, Option<Number>)> {
    let still = |who: &ActorId, at: Vec3| {
        let who = &world.characters[who];
        !who.is_walking() && who.position_m().distance(at) <= 0.15
    };
    if let Some(number) = world.evening.seats.player {
        let Some(place) = place_of(number) else {
            return Vec::new();
        };
        let all = (place.first..place.end).filter_map(|k| {
            let who = seats::taken_by(world, k).filter(|who| !world.is_player(who))?;
            let elsewhere = world.evening.place(who).is_some_and(|at| at != seat(k));
            (!elsewhere && still(who, seat(k).at)).then(|| (who.clone(), Some(k)))
        });
        return all.collect();
    }
    let rooms = [Room::Taproom, Room::Games, Room::Dance];
    let Some(room) = rooms.into_iter().find(|r| seats::is_in(world, player, *r)) else {
        return Vec::new();
    };
    let at = world.characters[player].position_m();
    let places = world.evening.places();
    let mut all: Vec<_> = places
        .filter(|(who, spot)| {
            spot.at.distance(at) <= ROUND_ME_M
                && world.characters.contains_key(*who)
                && still(who, spot.at)
                && seats::is_in(world, who, room)
                && !is_staff(who)
        })
        .map(|(who, spot)| (spot.at.distance(at), who.clone(), seats::number(spot)))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    all.truncate(AT_A_TABLE);
    all.into_iter().map(|(_, who, at)| (who, at)).collect()
}

fn is_staff(who: &ActorId) -> bool {
    let who = who.as_str();
    SERVERS.contains(&who) || who == DRAWER || who == tenancy::HOST
}

/// Whether the player stands at the casks, and gets it there.
fn at_the_casks(world: &World, player: &ActorId) -> bool {
    world.evening.seats.player.is_none()
        && seats::is_in(world, player, Room::Taproom)
        && how_far(world, player, casks().at).is_some_and(|far| far <= AT_THE_CASKS_M)
}

/// Who of the house stands there too with a hand free, and draws it at once.
fn stands_at_the_casks(world: &World, player: &ActorId) -> Option<ActorId> {
    let all = [DRAWER, tenancy::HOST].into_iter().chain(SERVERS).map(id);
    let mut all = all.filter(|who| {
        world.is_present(who)
            && !world.custody.holds(who)
            && !world.characters[who].is_walking()
            && how_far(world, who, casks().at).is_some_and(|far| far <= AT_THE_CASKS_M)
    });
    at_the_casks(world, player).then(|| all.next())?
}

/// Where whoever draws the ale stands.
fn casks() -> Spot {
    let all = STANDING.iter().find(|(who, _)| *who == DRAWER);
    all.expect("the one at the casks has a place").1
}

/// Whether Renna Tapster stands by the player with her jug.
fn at_the_ladle(world: &World, player: &ActorId) -> bool {
    let renna = id(LADLE);
    world.tenancy.is_some()
        && world.is_present(&renna)
        && !world.characters[&renna].state.you_sell.is_empty()
        && !world.custody.holds(&renna)
        && how_far(world, player, world.characters[&renna].position_m())
            .is_some_and(|far| far <= AT_THE_LADLE_M)
}

// --- What the keys do --------------------------------------------------------

pub(super) fn chances(world: &World, player: &ActorId) -> Vec<Chance> {
    if !world.current_time.is_some_and(is_on)
        || !world.characters.contains_key(player)
        || world.custody.is_held(player)
    {
        return Vec::new();
    }
    let mut all: Vec<Chance> = lifts(world, player).into_iter().collect();
    all.extend(asks(world, player));
    all
}

fn press(key: Key, act: Act, line: impl Into<String>) -> Chance {
    Chance::of(key, EveningAct::Drinks(act), line)
}

/// The pot in the hand, or before the player on the table.
fn lifts(world: &World, player: &ActorId) -> Option<Chance> {
    let mug = world.evening.drinks.mug.filter(|mug| mug.left > 0)?;
    let sits = world.evening.seats.player;
    // Whoever stands before a seat with it in the hand sits down first.
    if mug.at != sits || sits.is_none() && !seats::chances(world, player).is_empty() {
        return None;
    }
    Some(match looks_at(world, player) {
        Some(who) => {
            let line = format!("drink to {}", called(world, player, who, "them"));
            press(Key::E, Act::DrinkTo, line)
        }
        None => press(Key::E, Act::Drink, "drink"),
    })
}

/// Who of the table is before the eyes of the player, and has something to drink with.
fn looks_at<'w>(world: &'w World, player: &ActorId) -> Option<&'w ActorId> {
    let me = &world.characters[player];
    let (at, yaw) = (me.position_m(), me.facing_yaw());
    let pots = world.evening.drinks.pots.iter();
    pots.filter(|(_, pot)| pot.left > 0)
        .filter_map(|(who, pot)| {
            let to = pot.at.and_then(|k| seat(k).seat).map(|seat| seat.at);
            let to = to.unwrap_or(world.characters.get(who)?.position_m());
            let (x, z) = (to.x - at.x, to.z - at.z);
            let far = x.hypot(z);
            let ahead = (-yaw.sin() * x - yaw.cos() * z) / far.max(1e-6);
            let off = ahead.clamp(-1.0, 1.0).acos().to_degrees();
            (far <= TOAST_M && off <= TOAST_DEGREES).then_some((off, who))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, who)| who)
}

/// What the player asks for, and the wheel that changes it.
fn asks(world: &World, player: &ActorId) -> Vec<Chance> {
    let drinks = &world.evening.drinks;
    if at_the_ladle(world, player) && !player_is_in(world, player) {
        return wine(world, player).into_iter().collect();
    }
    if !player_is_in(world, player) {
        return Vec::new();
    }
    let owes = drinks.next_round.as_ref() == Some(player);
    let sits = world.evening.seats.player.is_some();
    let party = if sits {
        drinks.pots.len()
    } else if owes {
        party(world, player).len()
    } else {
        0
    };
    if !(sits || owes && party > 0 || at_the_casks(world, player)) {
        return Vec::new();
    }
    let waits = |line: &str| vec![Chance::idle(Key::H, line)];
    for order in &drinks.orders {
        match (&order.mine, &order.table) {
            (_, Some(Pays::Player | Pays::Other(_))) => return waits("the round is on its way"),
            (Some((drink, _)), _) => {
                return waits(&format!("your {} is on its way", drink.name()));
            }
            _ => {}
        }
    }
    let [mine, table] = drinks.had_the_last.map(|had| !(drinks.last_round && had));
    let empty = drinks.mug.is_none_or(|mug| mug.left == 0) && mine;
    let round = party > 0 && table;
    if !empty && !round {
        return match drinks.mug {
            Some(mug) if mug.left > 0 && (mine || !drinks.last_round) => Vec::new(),
            _ if drinks.last_round => waits("the casks are shut for the night"),
            _ => Vec::new(),
        };
    }
    let for_all = round && (drinks.for_all || owes || !empty);
    let drink = drinks.drink;
    let (cost, _) = cost_of(world, drink, for_all);
    let mut all = Vec::new();
    if !is_good_for(world, player, drink, cost) {
        all.push(Chance::idle(Key::H, NO_MORE));
    } else if for_all {
        let put = puts_it(world, player, cost);
        let what = if owes {
            "stand the round you owe"
        } else {
            "stand the table a round"
        };
        all.push(press(Key::H, Act::Round(drink), format!("{what}, {put}")));
    } else {
        let put = puts_it(world, player, cost);
        all.push(press(
            Key::H,
            Act::Ask(drink),
            format!("ask for {}, {put}", drink.name()),
        ));
    }
    let other = drink.next().name();
    if round && empty && !owes {
        let (line, yours) = if for_all {
            ("for you alone", format!("{other} for you"))
        } else {
            ("a round for all", format!("{other} instead"))
        };
        all.push(press(Key::Up, Act::Other, format!("{yours}, or {line}")));
        all.push(press(Key::Down, Act::ForAll, ""));
    } else {
        let yours = if for_all { "for you" } else { "instead" };
        all.push(press(Key::Up, Act::Other, format!("{other} {yours}")));
        all.push(press(Key::Down, Act::Other, ""));
    }
    all
}

/// What the player would have to pay for that, and for a round of it with what the others drink.
fn cost_of(world: &World, drink: Drink, for_all: bool) -> (u32, bool) {
    let drinks = &world.evening.drinks;
    let player = world.player_id();
    let others: Vec<Drink> = match player {
        Some(player) if for_all => party(world, player)
            .iter()
            .map(|(who, _)| usual_of(world, who))
            .collect(),
        _ => Vec::new(),
    };
    bill(world, others.into_iter().chain([drink]), drinks.half)
}

/// What Renna Tapster has in the jug on her embers.
fn wine(world: &World, player: &ActorId) -> Option<Chance> {
    if world.evening.drinks.mug.is_some_and(|mug| mug.left > 0) {
        return None;
    }
    let cost = price(world, Drink::Wine);
    let line = format!("{}, {}", Drink::Wine.pot(), sparks(cost));
    Some(if world.spendable_sparks(player) >= cost {
        press(Key::H, Act::Ask(Drink::Wine), format!("ask for {line}"))
    } else {
        Chance::idle(Key::H, format!("{line} in the hand"))
    })
}

pub(super) fn act(world: &mut World, moment: &Moment, act: Act) -> Result<String, ActionError> {
    let player = &moment.player;
    if matches!(act, Act::Drink | Act::DrinkTo) {
        let held = world.custody.is_held(player) || !is_on(moment.time);
        let mug = world.evening.drinks.mug.filter(|mug| mug.left > 0 && !held);
        let mug = mug.ok_or_else(|| refusal("there is nothing in your hand to drink from"))?;
        let to = looks_at(world, player)
            .filter(|_| act == Act::DrinkTo)
            .cloned();
        return Ok(match to {
            Some(who) => drink_to(world, player, &who),
            None => {
                sips(world, player, false);
                format!("the player drinks {}", mug.drink.name())
            }
        });
    }
    let named = Some(EveningAct::Drinks(act));
    let now = chances(world, player);
    if !now.iter().any(|chance| chance.act == named) {
        let why = now
            .into_iter()
            .find(|chance| chance.key == Key::H && chance.act.is_none());
        let why = why.map_or("nobody is there to ask for that".into(), |chance| {
            chance.line
        });
        return Err(refusal(why));
    }
    match act {
        Act::Drink | Act::DrinkTo => unreachable!("done above"),
        Act::Ask(Drink::Wine) => pour_the_wine(world, player),
        Act::Ask(drink) => {
            order(world, Some((drink, Pays::Player)), None);
            Ok(format!("the player asks for {}", drink.pot()))
        }
        Act::Round(drink) => {
            order(world, Some((drink, Pays::Player)), Some(Pays::Player));
            Ok("the player stands the table a round".into())
        }
        Act::Other => {
            let drinks = &mut world.evening.drinks;
            drinks.drink = drinks.drink.next();
            Ok(format!("the player has {} in mind", drinks.drink.name()))
        }
        Act::ForAll => {
            let drinks = &mut world.evening.drinks;
            drinks.for_all = !drinks.for_all;
            let whom = if drinks.for_all {
                "the table"
            } else {
                "themselves"
            };
            Ok(format!("the player thinks of {whom}"))
        }
    }
}

fn pour_the_wine(world: &mut World, player: &ActorId) -> Result<String, ActionError> {
    let (renna, cost) = (id(LADLE), price(world, Drink::Wine));
    tenancy::move_sparks(world, player, &renna, cost)?;
    fill(world, player, Drink::Wine, None);
    let who = cap_first(&identify_ids(world, &renna, player));
    let cost = sparks(cost);
    if let Some(renna) = world.characters.get_mut(&renna) {
        renna.remember_percept(format!(
            "{who} bought a cup of your hot spiced wine for {cost}."
        ));
    }
    Ok(format!(
        "the player buys a cup of hot spiced wine for {cost}"
    ))
}

// --- Drinking ------------------------------------------------------------------

/// Somebody gets a full pot, where they sit or into the hand.
fn fill(world: &mut World, who: &ActorId, drink: Drink, at: Option<Number>) {
    let player = world.is_player(who);
    let drinks = &mut world.evening.drinks;
    let old = if player {
        drinks.mug
    } else {
        drinks.pots.get(who).copied()
    };
    let pot = Pot {
        drink,
        left: SIPS,
        at,
        sips: old.map_or(0, |old| old.sips),
        toasts: old.map_or(0, |old| old.toasts),
    };
    if player {
        drinks.mug = Some(pot);
        drinks.emptied = None;
    } else {
        drinks.pots.insert(who.clone(), pot);
    }
}

/// Somebody takes a pull at their pot, if there is anything in it.
fn sips(world: &mut World, who: &ActorId, to_somebody: bool) {
    let player = world.is_player(who);
    let drinks = &mut world.evening.drinks;
    let pot = if player {
        drinks.mug.as_mut()
    } else {
        drinks.pots.get_mut(who)
    };
    let Some(pot) = pot.filter(|pot| pot.left > 0) else {
        return;
    };
    pot.left -= 1;
    pot.sips += 1;
    pot.toasts += u32::from(to_somebody);
    let kind = pot.drink.kind();
    let of_it = 1.0 / f64::from(SIPS);
    let edible = world
        .item_catalog
        .get(&kind)
        .and_then(|def| def.edible.as_ref());
    let [satiety, thirst] = edible.map_or([0, 0], |it| [it.satiety, it.thirst]);
    let strength = world.item_catalog.strength(&kind);
    if let Some(body) = world.characters.get_mut(who) {
        let needs = &mut body.state.needs;
        needs.hunger = (needs.hunger + f64::from(satiety) * of_it).min(HUNGER_MAX);
        needs.thirst = (needs.thirst + f64::from(thirst) * of_it).min(THIRST_MAX);
    }
    ale::swallow(world, who, strength * of_it);
}

/// The player lifts their pot to somebody, who lifts theirs, and both drink.
fn drink_to(world: &mut World, player: &ActorId, who: &ActorId) -> String {
    let first = world
        .evening
        .drinks
        .pots
        .get(who)
        .is_some_and(|pot| pot.toasts == 0);
    sips(world, player, true);
    sips(world, who, true);
    memory::happened(world, who, Happened::Drank);
    let from = cap_first(&identify_ids(world, who, player));
    if let Some(who) = world.characters.get_mut(who) {
        let words =
            format!("{from} lifted their pot to you. You lifted yours, and you both drank.");
        if first {
            who.notify_percept(words);
        } else {
            who.remember_percept(words);
        }
    }
    if first {
        wants_a_word(world, who);
    }
    format!("the player drinks to {who}")
}

// --- Asking for it, and who pays -------------------------------------------------

/// Put something on the way. What nobody has drawn yet goes with it.
fn order(world: &mut World, mine: Option<(Drink, Pays)>, table: Option<Pays>) {
    let orders = &mut world.evening.drinks.orders;
    let open = |order: &&mut Order| order.stage != Stage::Brings;
    if let Some(order) = orders.iter_mut().find(open) {
        order.mine = mine.or(order.mine.take());
        order.table = table.or(order.table.take());
        return;
    }
    orders.push(Order {
        mine,
        table,
        by: None,
        stage: Stage::Called,
        since: None,
        tries: 0,
    });
}

/// Somebody at the table stands the next round, with what the player has in mind for them.
fn stands_a_round(world: &mut World, player: &ActorId, who: &ActorId) -> String {
    let drinks = &world.evening.drinks;
    let mine = (!(drinks.last_round && drinks.had_the_last[0]))
        .then(|| (drinks.drink, Pays::Other(who.clone())));
    order(world, mine, Some(Pays::Other(who.clone())));
    let name = cap_first(called(world, player, who, "somebody at the table"));
    tell_player(world, format!("{name} stands the table a round"));
    format!("{who} stands a round")
}

/// Whoever carries it has come to the table with it.
fn hand_over(world: &mut World, moment: &Moment, order: &Order, by: &ActorId) -> String {
    let player = &moment.player;
    let sits = world.evening.seats.player;
    let party = party(world, player);
    let others: Vec<(ActorId, Option<Number>, Drink)> = party
        .into_iter()
        .filter(|_| order.table.is_some())
        .map(|(who, at)| {
            let drink = usual_of(world, &who);
            (who, at, drink)
        })
        .collect();
    let mine = order.mine.clone();
    let mine_paid = mine.iter().filter(|(_, pays)| *pays == Pays::Player);
    let theirs_paid = others.iter().filter(|_| order.table == Some(Pays::Player));
    let paid = mine_paid
        .map(|(drink, _)| *drink)
        .chain(theirs_paid.map(|(_, _, drink)| *drink));
    let (cost, half) = bill(world, paid, world.evening.drinks.half);
    let has = world.spendable_sparks(player) >= cost;
    let in_the_hand = cost == 0 || has && tenancy::hand_over(world, player, cost).is_ok();
    if !in_the_hand {
        slate::chalk_for_the_player(world, cost);
    }
    if let Some((drink, _)) = &mine {
        fill(world, player, *drink, sits);
    }
    for (who, at, drink) in &others {
        fill(world, who, *drink, *at);
    }
    let drinks = &mut world.evening.drinks;
    drinks.half = half;
    drinks.for_all = false;
    drinks.dry = None;
    let last = drinks.last_round;
    drinks.had_the_last[0] |= last && mine.is_some();
    drinks.had_the_last[1] |= last && !others.is_empty();
    let name = called(world, player, by, "one of the house").to_string();
    let pays = match (cost, in_the_hand) {
        (0, _) => String::new(),
        (_, true) => format!(", for {}", sparks(cost)),
        (_, false) => match slate::yours(world) {
            all if all > cost => format!(", and chalks up {}: {all} in all", sparks(cost)),
            _ => format!(", and chalks up {}", sparks(cost)),
        },
    };
    let names: Vec<ActorId> = others.iter().map(|(who, ..)| who.clone()).collect();
    let line = match (&order.table, &mine) {
        (Some(Pays::Player), _) if !names.is_empty() => {
            the_player_stood_it(world, player, &names);
            format!("{name} fills the pots of the table{pays}")
        }
        (Some(Pays::Other(who)), _) => {
            they_stood_it(world, player, who, &names);
            format!("{name} fills the pots of the table")
        }
        (_, Some((drink, _))) => {
            let puts = if sits.is_some() { "sets" } else { "hands you" };
            let before = if sits.is_some() { " before you" } else { "" };
            format!("{name} {puts} {}{before}{pays}", drink.pot())
        }
        _ => String::new(),
    };
    if !line.is_empty() {
        tell_player(world, cap_first(&line));
    }
    if order.table.as_ref().is_some_and(|pays| *pays != Pays::Own) {
        world.evening.drinks.cheers = Some(moment.now + CHEERS_S);
    }
    let mine = mine.map_or(String::new(), |(drink, _)| {
        format!(", {} for the player", drink.name())
    });
    format!(
        "{by} brings {} to the table{mine}, {cost} to pay",
        names.len()
    )
}

fn the_player_stood_it(world: &mut World, player: &ActorId, table: &[ActorId]) {
    let drinks = &mut world.evening.drinks;
    drinks.returns += 1;
    drinks.rounds += 1;
    drinks.stood = Some(player.clone());
    drinks.told = false;
    if drinks.next_round.as_ref() == Some(player) {
        drinks.next_round = None;
    }
    for (k, who) in table.iter().enumerate() {
        memory::happened(world, who, Happened::PlayerPaid);
        let from = cap_first(&identify_ids(world, who, player));
        let words = format!("{from} stood the table a round, and your pot is full again.");
        if let Some(who) = world.characters.get_mut(who) {
            // One of them may say something of it, and not the whole table at once.
            if k == 0 {
                who.notify_percept(words);
            } else {
                who.remember_percept(words);
            }
        }
        if k == 0 {
            wants_a_word(world, who);
        }
    }
}

fn they_stood_it(world: &mut World, player: &ActorId, payer: &ActorId, table: &[ActorId]) {
    let drinks = &mut world.evening.drinks;
    drinks.returns = drinks.returns.saturating_sub(1);
    drinks.rounds += 1;
    drinks.stood = Some(payer.clone());
    if drinks.next_round.as_ref() == Some(payer) {
        drinks.next_round = None;
    }
    memory::happened(world, payer, Happened::TheyPaid);
    for who in table {
        let words = if who == payer {
            let to = identify_ids(world, who, player);
            format!("You stood the table a round, and {to} had one of it.")
        } else {
            let from = cap_first(&identify_ids(world, who, payer));
            format!("{from} stood the table a round, and your pot is full again.")
        };
        if let Some(who) = world.characters.get_mut(who) {
            who.remember_percept(words);
        }
    }
}

// --- What goes on by itself --------------------------------------------------------

pub(super) fn tick(world: &mut World, round: &mut Round, moment: &Moment) -> Vec<String> {
    let player = &moment.player;
    if !is_on(moment.time) || !world.characters.contains_key(player) {
        if world.evening.drinks.night.is_some() {
            send_them_back(world);
            world.evening.drinks = Drinks::default();
        }
        return Vec::new();
    }
    let tonight = night(moment.time);
    if world.evening.drinks.night != Some(tonight) {
        world.evening.drinks = Drinks {
            night: Some(tonight),
            // What they like they like tomorrow too.
            drink: world.evening.drinks.drink,
            ..Drinks::default()
        };
    }
    let mut lines: Vec<String> = serve(world, round, moment).into_iter().collect();
    let drinks = &mut world.evening.drinks;
    let waits = drinks.next_look - moment.now;
    if waits > 0.0 && waits <= LOOK_S {
        return lines;
    }
    drinks.next_look = moment.now + LOOK_S;
    lines.extend(goes_with_them(world, moment));
    lines.extend(sit_and_drink(world, moment));
    lines.extend(comes_round(world, moment));
    lines
}

/// The pot stands before whoever sits, goes along in their hand, and never further than the house.
fn goes_with_them(world: &mut World, moment: &Moment) -> Option<String> {
    let mug = world.evening.drinks.mug?;
    let player = &moment.player;
    let sits = world.evening.seats.player;
    let at = world.characters[player].position_m();
    let gone = if mug.drink == Drink::Wine {
        let renna = world.characters.get(&id(LADLE));
        renna.is_none_or(|renna| renna.position_m().distance(at) > FROM_THE_LADLE_M)
    } else {
        !ox_room::within_the_house(at) && at.distance(LANE) > IN_THE_LANE_M
    };
    if gone {
        world.evening.drinks.mug = None;
        if mug.at.is_none() {
            let whose = if mug.drink == Drink::Wine {
                "Renna her cup"
            } else {
                "the house its pot"
            };
            tell_player(world, format!("you give {whose} back"));
        }
        return Some("the player's pot is back where it belongs".into());
    }
    let drinks = &mut world.evening.drinks;
    if mug.left > 0 || mug.at.is_none() && sits.is_some() {
        drinks.mug = Some(Pot { at: sits, ..mug });
        drinks.emptied = None;
    } else if mug.at.is_none() {
        let since = *drinks.emptied.get_or_insert(moment.now);
        if ago(moment.now, since) >= TAKES_IT_BACK_S {
            (drinks.mug, drinks.emptied) = (None, None);
        }
    }
    None
}

/// Whoever is at the table has a pot and drinks from it.
fn sit_and_drink(world: &mut World, moment: &Moment) -> Vec<String> {
    let player = &moment.player;
    let tonight = night(moment.time);
    if world.evening.seats.player.is_some() {
        let party = party(world, player);
        for (who, at) in &party {
            let old = world.evening.drinks.pots.get(who).copied();
            if old.is_some_and(|old| old.at == *at) {
                continue;
            }
            // Whoever comes over has theirs in the hand, and has drunk of it.
            let drunk = old.map_or_else(
                || (lot(tonight, &format!("comes with {who}")) * 4.0) as u8,
                |old| SIPS - old.left,
            );
            let drink = old.map_or_else(|| usual_of(world, who), |old| old.drink);
            fill(world, who, drink, *at);
            if let Some(pot) = world.evening.drinks.pots.get_mut(who) {
                pot.left = SIPS - drunk.min(SIPS);
            }
        }
        let pots = &mut world.evening.drinks.pots;
        pots.retain(|who, _| party.iter().any(|(there, _)| there == who));
    } else {
        let gone: Vec<ActorId> = world
            .evening
            .drinks
            .pots
            .iter()
            .filter(|(who, pot)| {
                let Some(body) = world.characters.get(*who) else {
                    return true;
                };
                let near = |spot: Spot| body.position_m().distance(spot.at) <= 0.15;
                let there = match pot.at {
                    Some(k) => near(seat(k)),
                    None => is_there(world, who),
                };
                !there || body.is_walking()
            })
            .map(|(who, _)| who.clone())
            .collect();
        for who in gone {
            world.evening.drinks.pots.remove(&who);
        }
    }
    let drinks = &mut world.evening.drinks;
    let pots = &drinks.pots;
    drinks.thirsty.retain(|who, _| pots.contains_key(who));
    let cheers = drinks
        .cheers
        .filter(|at| *at <= moment.now || *at - moment.now > CHEERS_S);
    if cheers.is_some() {
        drinks.cheers = None;
    }
    let all: Vec<(ActorId, Pot)> = pots.iter().map(|(who, pot)| (who.clone(), *pot)).collect();
    for (who, pot) in all {
        let at = drinks_again(world, &who, pot, moment.now, tonight);
        let due = at <= moment.now || at - moment.now > SIPS_S[1];
        // Nobody drinks while they talk with the player.
        if cheers.is_some() || due && moment.talks.as_ref() != Some(&who) {
            sips(world, &who, cheers.is_some());
            world.evening.drinks.thirsty.remove(&who);
        }
    }
    cheers
        .map(|_| "the table lifts its pots".into())
        .into_iter()
        .collect()
}

/// When somebody drinks next.
fn drinks_again(world: &mut World, who: &ActorId, pot: Pot, now: f64, tonight: i64) -> f64 {
    let thirsty = &mut world.evening.drinks.thirsty;
    *thirsty.entry(who.clone()).or_insert_with(|| {
        let [least, most] = SIPS_S;
        now + least + (most - least) * lot(tonight, &format!("sip {who} {}", pot.sips))
    })
}

/// When most of the pots are empty the house comes round with more, or somebody stands a round.
fn comes_round(world: &mut World, moment: &Moment) -> Option<String> {
    let player = &moment.player;
    let drinks = &mut world.evening.drinks;
    if !drinks.orders.is_empty() {
        return None;
    }
    // Whoever has lost a game to the player stands it there and then.
    let owes = drinks.next_round.clone();
    let has_had = drinks.last_round && drinks.had_the_last[1];
    if let Some(who) = owes.as_ref().filter(|who| *who != player && !has_had) {
        let there = party(world, player).iter().any(|(there, _)| there == who);
        return there.then(|| stands_a_round(world, player, &who.clone()));
    }
    let drinks = &mut world.evening.drinks;
    if drinks.pots.is_empty() || has_had {
        drinks.dry = None;
        return None;
    }
    // Whoever owes the player a round does not wait until the last drop, and less when the player has
    // nothing to drink.
    let low = match (drinks.returns, drinks.mug) {
        (0, _) => 0,
        (_, Some(mug)) if mug.left > 0 => 2,
        _ => 4,
    };
    let empty = drinks.pots.values();
    let empty = empty.filter(|pot| pot.left <= low).count();
    if empty * 2 < drinks.pots.len() && !drinks.last_round {
        drinks.dry = None;
        return None;
    }
    let dry = ago(moment.now, *drinks.dry.get_or_insert(moment.now));
    if dry < DRY_S {
        return None;
    }
    if owes.as_ref() == Some(player) && dry < WAITS_FOR_THE_PLAYER_S {
        if !drinks.told {
            drinks.told = true;
            tell_player(world, "the pots are empty, and the round is yours");
        }
        return None;
    }
    // For every round of the player's one of them stands one.
    if drinks.returns > 0 && owes.is_none() {
        let (rounds, tonight) = (drinks.rounds, night(moment.time));
        let all: Vec<ActorId> = drinks.pots.keys().cloned().collect();
        let turn = |who: &ActorId| lot(tonight, &format!("stands {rounds} {who}"));
        let can = all.into_iter().filter(|who| ale::is_grown(world, who));
        if let Some(who) = can.max_by(|a, b| turn(a).total_cmp(&turn(b))) {
            return Some(stands_a_round(world, player, &who));
        }
    }
    order(world, None, Some(Pays::Own));
    None
}

// --- Who brings it ---------------------------------------------------------------------

/// Nobody is on the way with anything any more.
fn send_them_back(world: &mut World) {
    let sent: Vec<ActorId> = world
        .evening
        .sent_by(Part::Drinks)
        .map(|(who, _)| who.clone())
        .collect();
    for who in sent {
        let_go(world, Part::Drinks, &who);
    }
}

/// The first of the orders goes its way, from the casks to the table.
fn serve(world: &mut World, round: &Round, moment: &Moment) -> Option<String> {
    let Some(mut order) = world.evening.drinks.orders.first().cloned() else {
        if world.evening.sent_by(Part::Drinks).next().is_some() {
            send_them_back(world);
        }
        return None;
    };
    let player = &moment.player;
    let now = moment.now;
    // Who has asked for it has gone off, or the table has.
    let wanted = player_is_in(world, player)
        && (order.mine.is_some() || world.evening.seats.player.is_some());
    if !wanted {
        world.evening.drinks.orders.remove(0);
        send_them_back(world);
        return Some("nobody is there any more for what was asked for".into());
    }
    let since = *order.since.get_or_insert(now);
    let waited = ago(now, since);
    let mut line = None;
    let mut step = |order: &mut Order, stage: Stage| {
        order.stage = stage;
        order.since = Some(now);
    };
    // Whoever had it in hand is gone, or something else has come over them.
    if let Some(by) = &order.by {
        let on_it = world.is_present(by)
            && !world.custody.holds(by)
            && (order.stage == Stage::Draws
                || world.evening.place_by(Part::Drinks, by) == world.evening.place(by));
        if !on_it {
            let_go(world, Part::Drinks, by);
            order.by = None;
            step(&mut order, Stage::Called);
        }
    }
    match (order.stage, order.by.clone()) {
        (Stage::Called, _) | (_, None) => {
            if let Some(by) = stands_at_the_casks(world, player) {
                order.by = Some(by);
                step(&mut order, Stage::Draws);
            } else if let Some((who, to)) = has_a_hand_free(world, round, moment) {
                send(world, Part::Drinks, &who, to);
                line = Some(format!("{who} goes to the casks"));
                order.by = Some(who);
                step(&mut order, Stage::Goes);
            } else if waited > PATIENCE_S {
                return Some(forget_it(world, &order));
            }
        }
        (Stage::Draws, Some(by)) if waited >= DRAWS_S => {
            let near = |world: &World| {
                let at = world.characters[&by].position_m();
                world.evening.seats.player.is_none()
                    && how_far(world, player, at).is_some_and(|far| far <= AT_THE_CASKS_M + 0.4)
            };
            if near(world) {
                return Some(done(world, moment, &order, &by));
            }
            let Some(to) = beside_the_player(world, player, &by) else {
                return Some(forget_it(world, &order));
            };
            send(world, Part::Drinks, &by, to);
            step(&mut order, Stage::Brings);
        }
        (Stage::Draws, Some(_)) => {}
        (stage @ (Stage::Goes | Stage::Brings), Some(by)) => {
            if is_there(world, &by) {
                if stage == Stage::Goes {
                    step(&mut order, Stage::Draws);
                } else {
                    let at = world.characters[&by].position_m();
                    let goal = goal(world, player);
                    if at.distance(goal) <= 4.0 {
                        return Some(done(world, moment, &order, &by));
                    }
                    // They have moved over to another table meanwhile.
                    order.tries += 1;
                    let to = beside_the_player(world, player, &by).filter(|_| order.tries < TRIES);
                    let Some(to) = to else {
                        return Some(forget_it(world, &order));
                    };
                    send(world, Part::Drinks, &by, to);
                    step(&mut order, Stage::Brings);
                }
            } else if moment.talks.as_ref() == Some(&by) {
                // The player keeps them from it themselves.
                order.since = Some(now);
            } else if waited > WALK_S {
                order.tries += 1;
                let_go(world, Part::Drinks, &by);
                if order.tries >= TRIES {
                    return Some(forget_it(world, &order));
                }
                line = Some(format!("{by} does not get through"));
                order.by = None;
                step(&mut order, Stage::Called);
            }
        }
    }
    if let Some(first) = world.evening.drinks.orders.first_mut() {
        *first = order;
    }
    line
}

/// It has come to the table, and whoever brought it goes back to their own.
fn done(world: &mut World, moment: &Moment, order: &Order, by: &ActorId) -> String {
    world.evening.drinks.orders.remove(0);
    let_go(world, Part::Drinks, by);
    hand_over(world, moment, order, by)
}

/// It never came, and costs nothing.
fn forget_it(world: &mut World, order: &Order) -> String {
    world.evening.drinks.orders.remove(0);
    world.evening.drinks.dry = None;
    send_them_back(world);
    if order.mine.is_some() {
        tell_player(world, "nobody of the house has a hand free: ask again");
    }
    "nobody brings what was asked for".into()
}

/// Where the player is to be served.
fn goal(world: &World, player: &ActorId) -> Vec3 {
    let sits = world.evening.seats.player.map(|k| seat(k).at);
    sits.unwrap_or(world.characters[player].position_m())
}

/// Who of the house can go, and where they stand by the casks: the nearest to them.
fn has_a_hand_free(world: &World, round: &Round, moment: &Moment) -> Option<(ActorId, Spot)> {
    let casks = casks();
    let free = |who: &ActorId| {
        world.characters.contains_key(who)
            && moment.talks.as_ref() != Some(who)
            && world.evening.place(who).is_none()
            && round.has_a_moment(world, who, moment.time)
            && ox_room::within_the_house(world.characters[who].position_m())
    };
    let waits = SERVERS.map(id).into_iter().filter(free);
    let far = |who: &ActorId| world.characters[who].position_m().distance(casks.at);
    let who = waits
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .or_else(|| Some(id(DRAWER)).filter(free))?;
    if who.as_str() == DRAWER {
        return Some((who, casks));
    }
    let to = in_the_taproom(world, casks.at, &who, [0.6, 1.5])?;
    Some((
        who,
        Spot {
            looks: casks.looks,
            ..to
        },
    ))
}

/// Where somebody of the house stands to serve the player.
fn beside_the_player(world: &World, player: &ActorId, by: &ActorId) -> Option<Spot> {
    let to = goal(world, player);
    let number = world.evening.seats.player;
    let rooms = [Room::Taproom, Room::Games, Room::Dance];
    let room = number
        .and_then(place_of)
        .map(|place| place.room)
        .or_else(|| rooms.into_iter().find(|r| seats::is_in(world, player, *r)))?;
    let nodes = |seats: &'static [Spot], stands: &'static [Spot]| {
        let all = seats.iter().chain(stands).map(|spot| spot.at);
        all.filter(|at| (0.5..4.0).contains(&at.distance(to)))
            .filter(|at| is_clear(world, *at, by))
            .min_by(|a, b| a.distance(to).total_cmp(&b.distance(to)))
            .map(|at| faces(at, to))
    };
    match room {
        Room::Taproom => in_the_taproom(world, to, by, [0.5, 1.9]),
        Room::Games => nodes(&GAMES_SEATS, &GAMES_STANDS),
        Room::Dance => nodes(&DANCE_SEATS, &DANCE_STANDS),
    }
}

/// On the feet at `at`, with the face towards `to`.
fn faces(at: Vec3, to: Vec3) -> Spot {
    Spot {
        at,
        looks: (at.x - to.x).atan2(at.z - to.z).to_degrees(),
        seat: None,
    }
}

/// Whether nobody else stands or is about to stand there.
fn is_clear(world: &World, at: Vec3, but: &ActorId) -> bool {
    const ELBOW_ROOM_M: f64 = 0.45;
    let near = |to: Vec3| to.distance(at) < ELBOW_ROOM_M;
    let sent = world.evening.places();
    !sent
        .into_iter()
        .any(|(who, spot)| who != but && near(spot.at))
        && !world
            .characters
            .iter()
            .any(|(who, body)| who != but && !body.is_walking() && near(body.position_m()))
}

/// The nearest free spot of the floor of the public room, so near to `to` and so far from it, that one
/// can walk to from the lane.
fn in_the_taproom(world: &World, to: Vec3, but: &ActorId, [least, most]: [f64; 2]) -> Option<Spot> {
    const CELL_M: f64 = 0.25;
    let nav = world.nav.as_deref()?;
    let cell = |of: f64, k: i32| ((of / CELL_M).floor() + 0.5 + f64::from(k)) * CELL_M;
    let reach = (most / CELL_M).ceil() as i32;
    let mut all: Vec<(f64, Vec3)> = (-reach..=reach)
        .flat_map(|i| (-reach..=reach).map(move |k| (i, k)))
        .map(|(i, k)| Vec3::new(cell(to.x, i), LANE.y, cell(to.z, k)))
        .map(|at| (at.distance(to.with_y(LANE.y)), at))
        .filter(|(far, at)| {
            (least..=most).contains(far)
                && ox_room::inside(*at)
                && nav.segment_walkable_exact(*at, *at)
                && is_clear(world, *at, but)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter()
        .map(|(_, at)| at)
        .take(8)
        .find(|at| nav.connected_route(LANE, *at, 0.0).is_some())
        .map(|at| faces(at, to))
}

// --- What the prompts say of it ------------------------------------------------------------

/// "half empty".
fn how_full(pot: &Pot) -> &'static str {
    match pot.left {
        0 => "empty",
        1 | 2 => "nearly empty",
        3 | 4 => "half empty",
        _ => "nearly full",
    }
}

pub(super) fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    let player = world.player_id()?;
    let drinks = &world.evening.drinks;
    let who = identify_ids(world, actor, player);
    if actor.as_str() == LADLE {
        let near = crate::knowledge::player_in_earshot(world, actor).is_some();
        return near.then(|| {
            "The wine in your jug on the embers is red wine that came up the Serle with the salt \
             barges, with honey from the Wickmarket, and ginger and cinnamon off the Lantern Road. \
             That is why it is four sparks a cup. Nobody else in the city pours it, the Ox least of all."
                .to_string()
        });
    }
    let theirs = |pot: Option<&Pot>| match pot {
        Some(pot) if pot.left == 0 => {
            format!("has an empty pot, after {}", pot.drink.name())
        }
        Some(pot) => format!("drinks {}", pot.drink.name()),
        None => "has nothing to drink".into(),
    };
    if let Some(pot) = drinks.pots.get(actor) {
        let mut lines = vec![format!(
            "You have {} before you, {}. {} {}.",
            pot.drink.pot(),
            how_full(pot),
            cap_first(&who),
            theirs(drinks.mug.as_ref())
        )];
        match &drinks.stood {
            Some(last) if last == actor => lines.push("You stood the last round.".into()),
            Some(last) => {
                let last = cap_first(&identify_ids(world, actor, last));
                lines.push(format!("{last} stood the last round."));
            }
            None => {}
        }
        match &drinks.next_round {
            Some(next) if next == actor => lines.push("The next round is on you.".into()),
            Some(next) => {
                let next = identify_ids(world, actor, next);
                lines.push(format!("The next round is on {next}."));
            }
            None => {}
        }
        if drinks.last_round {
            lines.push("The last round of the night has been called.".into());
        }
        return Some(lines.join(" "));
    }
    if !serves(world, actor, player) {
        return None;
    }
    let mut lines = vec![format!(
        "The house has small ale at two pots for a spark, ale and cider at a spark, and mead at two. The ale is \
         brewed behind the taproom, without hops. The cider is pressed from the apples of the orchards \
         outside the walls, and the mead is made from the honey of the Wickmarket; few ask for it now. \
         {} {}.",
        cap_first(&who),
        theirs(drinks.mug.as_ref())
    )];
    if drinks.orders.iter().any(|order| order.mine.is_some()) {
        lines.push("What they asked for is on its way.".into());
    }
    if drinks.last_round {
        lines.push("The last round of the night has been called.".into());
    }
    Some(lines.join(" "))
}

/// Whether somebody of the house is so near the player that they can be asked for something.
fn serves(world: &World, actor: &ActorId, player: &ActorId) -> bool {
    is_staff(actor)
        && player_is_in(world, player)
        && world.is_present(actor)
        && how_far(world, player, world.characters[actor].position_m())
            .is_some_and(|far| far <= HEARS_M)
}

const BRINGS: [(&str, Drink); 4] = [
    ("bring_small_ale", Drink::Small),
    ("bring_ale", Drink::Ale),
    ("bring_cider", Drink::Cider),
    ("bring_mead", Drink::Mead),
];
const A_ROUND: &str = "stand_a_round";
const THEIR_ROUND: &str = "bring_their_round";
const LIFT: &str = "drink_to_them";

pub(super) fn offers(world: &World, actor: &ActorId) -> Vec<Offer> {
    let Some(player) = world.player_id() else {
        return Vec::new();
    };
    let drinks = &world.evening.drinks;
    let who = identify_ids(world, actor, player);
    let sits = world.evening.seats.player.is_some();
    let [mine, table] = drinks.had_the_last.map(|had| !(drinks.last_round && had));
    let on_its_way = |order: &Order| {
        order.mine.is_some() || order.table.as_ref().is_some_and(|pays| *pays != Pays::Own)
    };
    let free = !drinks.orders.iter().any(on_its_way);
    let mut all = Vec::new();
    let mut offer = |what, does| all.push(Offer { what, does });
    let their_round = || {
        format!(
            "have a round brought to the whole table that {who} pays for, only when they have just \
             said that they stand it"
        )
    };
    if let Some(pot) = drinks.pots.get(actor).filter(|_| sits) {
        if pot.left > 0 && ale::is_grown(world, actor) {
            offer(LIFT, format!("lift your pot to {who} and drink"));
        }
        if free && table && ale::is_grown(world, actor) {
            offer(
                A_ROUND,
                "stand the whole table a round that you pay for; somebody of the house brings it"
                    .into(),
            );
            offer(THEIR_ROUND, their_round());
        }
    } else if serves(world, actor, player) && free && (sits || at_the_casks(world, player)) {
        let empty = drinks.mug.is_none_or(|mug| mug.left == 0);
        for (what, drink) in BRINGS {
            if empty && mine {
                let pot = drink.pot();
                let does = format!("have {pot} brought to {who}, once they have asked for it");
                offer(what, does);
            }
        }
        if table && !drinks.pots.is_empty() {
            offer(THEIR_ROUND, their_round());
        }
    }
    all
}

pub(super) fn take_up(
    world: &mut World,
    actor: &ActorId,
    what: &str,
) -> Option<Result<String, ActionError>> {
    let player = world.player_id()?.clone();
    let who = identify_ids(world, actor, &player);
    if let Some((_, drink)) = BRINGS.iter().copied().find(|(name, _)| *name == what) {
        let (cost, _) = bill(world, [drink], world.evening.drinks.half);
        if !is_good_for(world, &player, drink, cost) {
            return Some(Err(refusal(format!(
                "{who} has drunk for too much on the slate already, and can have small ale"
            ))));
        }
        world.evening.drinks.drink = drink;
        order(world, Some((drink, Pays::Player)), None);
        return Some(Ok(format!("{} is on its way to {who}", drink.pot())));
    }
    match what {
        LIFT => {
            sips(world, actor, true);
            Some(Ok(format!("you lift your pot to {who} and drink")))
        }
        A_ROUND => {
            stands_a_round(world, &player, actor);
            Some(Ok("somebody of the house brings your round".into()))
        }
        THEIR_ROUND => {
            let drink = world.evening.drinks.drink;
            let (cost, _) = cost_of(world, drink, true);
            if !is_good_for(world, &player, drink, cost) {
                return Some(Err(refusal(format!(
                    "{who} has neither the sparks for it nor room on the slate"
                ))));
            }
            order(world, Some((drink, Pays::Player)), Some(Pays::Player));
            tell_player(world, "your round is on its way");
            Some(Ok(format!("the round that {who} stands is on its way")))
        }
        _ => None,
    }
}

// --- For the game, and for a script ----------------------------------------------------------

pub(super) fn view(world: &World, _: &ActorId) -> View {
    let drinks = &world.evening.drinks;
    let brings = drinks
        .orders
        .first()
        .filter(|order| order.stage == Stage::Brings);
    let brings = brings.and_then(|order| {
        let table = order.table.as_ref().map_or(0, |_| drinks.pots.len());
        let pots = table + usize::from(order.mine.is_some());
        Some((order.by.clone()?, pots.min(9) as u8))
    });
    View {
        mug: drinks.mug,
        pots: drinks
            .pots
            .iter()
            .map(|(who, pot)| (who.clone(), *pot))
            .collect(),
        brings,
    }
}

/// `evening drinks cider`: the player has a full pot of it at once, on the table or in the hand.
/// `round` fills the pots of the table, and they drink to each other. `sip` and `toast` have the
/// player drink, and drink to the nearest of them. `last` is the last round.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    let player = &moment.player;
    if !is_on(moment.time) {
        return Err("it is not evening".into());
    }
    if let Some(drink) = Drink::named(what) {
        let sits = world.evening.seats.player;
        fill(world, player, drink, sits);
        world.evening.drinks.drink = drink;
        return Ok(format!("the player has {}", drink.pot()));
    }
    let has = |world: &World| world.evening.drinks.mug.is_some_and(|mug| mug.left > 0);
    match what {
        "last" => {
            call_the_last_round(world);
            Ok("the last round is called".into())
        }
        "round" => {
            let party = party(world, player);
            for (who, at) in &party {
                let drink = usual_of(world, who);
                fill(world, who, drink, *at);
            }
            world.evening.drinks.cheers = Some(moment.now + CHEERS_S);
            Ok(format!("{} at the table have a full pot", party.len()))
        }
        "sip" if has(world) => {
            sips(world, player, false);
            Ok("the player drinks".into())
        }
        "toast" if has(world) => {
            let pots = world.evening.drinks.pots.iter();
            let who = pots
                .filter(|(_, pot)| pot.left > 0)
                .filter_map(|(who, _)| {
                    let at = world.characters.get(who)?.position_m();
                    Some((how_far(world, player, at)?, who))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, who)| who.clone());
            let who = who.ok_or("nobody at the table has anything to drink")?;
            Ok(drink_to(world, player, &who))
        }
        "sip" | "toast" => Err("the player has nothing to drink".into()),
        other => Err(format!("there is no {other:?} to drink")),
    }
}
