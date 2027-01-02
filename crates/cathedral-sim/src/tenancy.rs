//! The room above the Ox (`features/implemented/eget_rum.md`): one chamber over a taproom,
//! the tavern keeper who lets it, and the player who may come to live there.
//!
//! [`install`] puts it in a world that has both the keeper, [`HOST`], and the
//! door, [`DOOR`]. Everything that follows is the player's doing at the
//! keeper's side: they ask, take the room for a week's rent or with the first
//! week on the slate, pay, pay ahead, have a lost key cut again, and give the
//! key back. [`chance`] says which of these one press of a key does where the
//! player stands, in words, and [`act`] does it. Sparks or the key held out to
//! the keeper do the same as the press would ([`tick`]).
//!
//! The rent falls due every seventh day at Lamplight. What is not paid by
//! then is chalked on the slate, and the slate has a date on it ([`Lease::late`]).
//!
//! The keeper speaks his own few lines here, with no model asked. With a model
//! he may name another price first ([`name_price`], the verb `let_room`), and
//! his prompt alone has a paragraph about the room ([`briefing`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    actions::{apply_action, inventory_action_error, within_hands_reach},
    arrears::{self, Arrears},
    callers::{self, Callers},
    clock::{Weekday, WorldTime},
    error::{ActionError, ActionErrorCode},
    ids::{ActorId, ItemId},
    inquiry::counted,
    inventory::{InventoryError, StockSpec},
    item::{DISPLAY_METADATA_KEY, ItemKind},
    knowledge::player_in_earshot,
    neighbours::Neighbours,
    perception::{cap_first, identify_ids},
    rooms::Threshold,
    slate::{self, Slate},
    things::Text,
    world::World,
};

/// Who lets the room: Bertran of the Ox.
pub const HOST: &str = "g5brt";
/// The door of the room, in `rooms.json`.
pub const DOOR: &str = "ox_chamber_door";
/// The space behind it, in `rooms.json`.
pub const ROOM: &str = "ox_chamber";

/// A week's rent, when nobody haggles.
pub const RENT: u32 = 12;
/// The least and the most that the keeper may be talked into.
pub const RENTS: std::ops::RangeInclusive<u32> = 8..=16;
/// What the smith takes for a key, and for turning a lock.
pub const KEY: u32 = 4;
/// So many weeks may be paid ahead.
pub const WEEKS_AHEAD: u32 = 4;
/// Days in a rent week.
const WEEK: f64 = 7.0;
/// The rent is due when Lamplight rings, as a fraction of its day.
const RENT_HOUR: f64 = 0.75;
/// A price named is good for so many days.
const PRICE_HOLDS: f64 = 1.0;
/// Two locks turned on a lodger within so many days, and the keeper wants two
/// weeks in the hand before he lets the room to them again.
const HURT_FOR: f64 = 28.0;
/// He speaks of what is between them to a player who is so near.
const SPEAKS_M: f64 = 4.0;
/// The paper keeps so many lines.
const LINES: usize = 12;

/// The room, and how it stands between its keeper and the player.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Tenancy {
    /// The price named, while it holds.
    pub quote: Option<Quote>,
    pub lease: Option<Lease>,
    /// What a lodger who gave up the room still owes.
    pub debt: u32,
    /// The pattern the lock has now, once it has been changed.
    pub lock: Option<String>,
    /// When the lock was turned on the lodger, in game days.
    pub turned_out: Vec<f64>,
    /// The reckoning, line by line, oldest first.
    pub reckoning: Vec<String>,
    /// The paper with the reckoning on it, as the player was given it.
    pub paper: Option<ItemId>,
    /// When the candle on the wall of the room was lit, in game days, if it
    /// burns ([`crate::keepsakes`]).
    pub candle: Option<f64>,
    /// What those who live along the corridor have noticed of the lodger.
    pub neighbours: Neighbours,
    /// What people owe the keeper for ale, and what the player has got out of
    /// them ([`crate::slate`]).
    #[serde(default)]
    pub slate: Slate,
    /// Who has come about the room ([`crate::callers`]).
    #[serde(default)]
    pub callers: Callers,
    /// The last thing the player is to be told, and how many there have been.
    pub notice: Option<(u32, String)>,
    /// How many dealings there have been: what keeps the ids of what changes
    /// hands apart.
    pub dealings: u32,
}

/// A price named for the room, good until `until`, in game days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    pub sparks: u32,
    pub until: f64,
}

/// The player's lease of the room. Every time is in game days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lease {
    pub since: f64,
    /// Sparks a week.
    pub rent: u32,
    /// When the next week's rent falls due.
    pub due: f64,
    /// Sparks paid that no week has used yet.
    pub ahead: u32,
    /// Sparks on the slate.
    pub owed: u32,
    /// Since when they are owed past their day, or `None`: the first week may
    /// stand on the slate until its rent day without anybody being late.
    pub late: Option<f64>,
    /// What has come of that ([`crate::arrears`]).
    #[serde(default)]
    pub arrears: Arrears,
}

/// One thing the player may do about the room, at the keeper's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LodgingAct {
    /// Ask about the room, and hear what it costs.
    Ask,
    /// Take it at the price named, and pay the first week.
    Take,
    /// Take it at the price named, with the first week on the slate.
    TakeOnSlate,
    /// Pay what is owed, or as much of it as there is.
    Pay,
    /// Pay another week before it is due.
    PayAhead,
    /// Have a lost key cut again.
    NewKey,
    /// Have the door opened for an hour, after its lock has been turned.
    Fetch,
    /// Ask who owes the keeper for ale, to go and ask them for it.
    AskSlate,
    /// Ask somebody for what they owe him, at their side and not at his.
    Collect,
    /// Give him what is his of what they paid.
    HandOver,
    /// Pay him for what the player has drunk of an evening.
    PayTab,
    /// Have him say that the lodger is family, or buy the licence for the bed.
    Family,
    Licence,
    /// Ask his mother to speak with whoever wants one.
    TellNan,
    /// Have her do the washing, or have no more of it done.
    Washing,
}

/// What the key that asks leave does besides, in words.
pub type Aside = (LodgingAct, String);

/// What a press does here, or why there is nothing to press.
#[derive(Debug, Clone, PartialEq)]
pub struct Chance {
    pub act: Option<LodgingAct>,
    /// Empty where only the other key does something.
    pub line: String,
    pub aside: Option<Aside>,
}

impl Chance {
    pub(crate) fn of(act: LodgingAct, line: String) -> Self {
        Self {
            act: Some(act),
            line,
            aside: None,
        }
    }

    pub(crate) fn idle(line: String) -> Self {
        Self {
            act: None,
            line,
            aside: None,
        }
    }
}

fn host() -> ActorId {
    ActorId::from_raw(HOST)
}

fn refusal(message: impl Into<String>) -> ActionError {
    ActionError::new(ActionErrorCode::InvalidAction, message)
}

/// Put the room in `world`, if it has the door and the one who lets it.
/// Returns whether it did.
pub fn install(world: &mut World) -> bool {
    let has_door = world
        .nav
        .as_deref()
        .is_some_and(|nav| nav.rooms().thresholds.iter().any(|door| door.id == DOOR));
    if has_door && world.characters.contains_key(&host()) && world.player_id().is_some() {
        let slate = Slate::opening(world);
        world.tenancy = Some(Tenancy {
            slate,
            ..Tenancy::default()
        });
    }
    world.tenancy.is_some()
}

/// The pattern of `door`'s lock as it is now: the room's may have been
/// changed since `rooms.json` hung the door.
pub fn lock_of<'a>(world: &'a World, door: &'a Threshold) -> Option<&'a str> {
    let changed = (door.id == DOOR)
        .then(|| world.tenancy.as_ref()?.lock.as_deref())
        .flatten();
    changed.or(door.lock.as_deref())
}

/// Whether `walker` has a key of their own to `door`, which is no thing in
/// their hands: the keeper has one to every room in his house.
pub fn keeps_key(world: &World, walker: &ActorId, door: &Threshold) -> bool {
    door.id == DOOR && walker.as_str() == HOST && world.tenancy.is_some()
}

/// The next rent day for a room taken, or taken again, at `now`.
pub(crate) fn first_due(now: f64) -> f64 {
    now.floor() + WEEK + RENT_HOUR
}

/// "Lowmarket at Lamplight, day 10".
pub(crate) fn rent_day(due: f64) -> String {
    let day = due.floor() as i64;
    format!("{} at Lamplight, day {day}", Weekday::of_day(day).label())
}

/// Whether the keeper has been let down too often of late to let the room on
/// trust.
fn wary(tenancy: &Tenancy, now: f64) -> bool {
    tenancy
        .turned_out
        .iter()
        .filter(|then| now - **then < HURT_FOR)
        .count()
        >= 2
}

/// What a lodger whose lock has been turned has to pay ahead for a new key,
/// over and above what is owed: nothing the first time.
fn in_the_hand(tenancy: &Tenancy, now: f64) -> u32 {
    let lease = tenancy.lease.as_ref().filter(|lease| lease.arrears.out);
    lease
        .filter(|_| wary(tenancy, now))
        .map_or(0, |lease| (2 * lease.rent).saturating_sub(lease.ahead))
}

/// What the lodger pays on taking the room at `rent`.
fn first_payment(tenancy: &Tenancy, rent: u32, now: f64) -> u32 {
    if wary(tenancy, now) { 2 * rent } else { rent }
}

/// The player and the time, while the player stands at the keeper's side and
/// both are free to deal.
pub(crate) fn at_his_side(world: &World) -> Option<(ActorId, WorldTime)> {
    let host = host();
    let player = player_in_earshot(world, &host)?.clone();
    let time = world.current_time?;
    let (a, b) = (
        world.characters[&player].position_m(),
        world.characters[&host].position_m(),
    );
    let free = !world.custody.holds(&host) && !world.custody.holds(&player);
    (free && within_hands_reach(world, a, b)).then_some((player, time))
}

/// Whether the player is so near the keeper that he speaks to them of himself.
pub(crate) fn is_by_him(world: &World) -> bool {
    at_his_side(world).is_some_and(|(player, _)| {
        let (a, b) = (
            world.characters[&host()].position_m(),
            world.characters[&player].position_m(),
        );
        a.distance(b) <= SPEAKS_M
    })
}

/// The pattern a key to the room is cut to.
pub fn pattern(world: &World) -> Option<String> {
    let nav = world.nav.as_deref()?;
    let door = nav.rooms().thresholds.iter().find(|door| door.id == DOOR)?;
    lock_of(world, door).map(str::to_string)
}

/// Whether the player holds a key to the room as its lock is now.
fn has_key(world: &World, player: &ActorId) -> bool {
    pattern(world).is_some_and(|pattern| world.fitting_keys(player, &pattern).next().is_some())
}

/// What a press does where the player stands: at the keeper's side about the
/// room and his slate, at the side of somebody who owes him about that, and at
/// his mother's about what she does for the lodger.
pub fn chance(world: &World) -> Option<Chance> {
    // Whoever sits at a table of an evening has the keys of the evening, also with him near.
    let on_their_feet = world.evening.seats.player.is_none();
    let Some((player, time)) = at_his_side(world).filter(|_| on_their_feet) else {
        return callers::chance(world).or_else(|| slate::chance(world));
    };
    if let Some(chance) = callers::to_answer(world) {
        return Some(chance);
    }
    let aside = if arrears::may_fetch(world) {
        Some((LodgingAct::Fetch, "ask for your things".to_string()))
    } else {
        slate::to_ask(world, time)
    };
    // What is owed for the room, its price and its key come before the drink, and the drink before
    // a week ahead.
    let room = about_the_room(world, &player, time);
    let waits = room.as_ref().is_none_or(|room| {
        matches!(
            room.act,
            None | Some(LodgingAct::Ask | LodgingAct::PayAhead)
        )
    });
    let drink = waits.then(|| slate::to_pay(world, &player)).flatten();
    let here = slate::to_hand_over(world, &player)
        .or(drink)
        .or(room)
        .or_else(|| slate::short_of(world).map(Chance::idle));
    match here {
        Some(chance) => Some(Chance { aside, ..chance }),
        None => aside.map(|aside| Chance {
            aside: Some(aside),
            ..Chance::idle(String::new())
        }),
    }
}

/// What a press does about the room at the keeper's side.
fn about_the_room(world: &World, player: &ActorId, time: WorldTime) -> Option<Chance> {
    let tenancy = world.tenancy.as_ref()?;
    let purse = world.spendable_sparks(player);
    let chance = |act: Option<LodgingAct>, line: String| {
        Some(Chance {
            act,
            ..Chance::idle(line)
        })
    };
    let owed = tenancy
        .lease
        .as_ref()
        .map_or(tenancy.debt, |lease| lease.owed);
    let in_hand = in_the_hand(tenancy, time.game_days());
    if owed + in_hand > 0 {
        let sparks = counted(owed as usize, "spark");
        let out = tenancy
            .lease
            .as_ref()
            .is_some_and(|lease| lease.arrears.out);
        return match purse {
            _ if in_hand > 0 && purse >= owed + in_hand => chance(
                Some(LodgingAct::Pay),
                format!(
                    "pay {} for a new key, two weeks ahead and all",
                    counted((owed + in_hand) as usize, "spark")
                ),
            ),
            _ if owed == 0 => chance(
                None,
                format!("he wants two weeks in the hand for a new key, {in_hand} sparks"),
            ),
            0 => chance(None, format!("you owe {sparks} for the room above")),
            _ if purse < owed => chance(
                Some(LodgingAct::Pay),
                format!("pay {purse} of the {sparks} you owe for the room"),
            ),
            _ if out && in_hand == 0 => chance(
                Some(LodgingAct::Pay),
                format!("pay the {sparks} you owe, lock and all, for a new key"),
            ),
            _ => chance(
                Some(LodgingAct::Pay),
                format!("pay the {sparks} you owe for the room"),
            ),
        };
    }
    let Some(lease) = &tenancy.lease else {
        let Some(quote) = live_quote(tenancy, time) else {
            return chance(
                Some(LodgingAct::Ask),
                "ask about the room above the taproom".into(),
            );
        };
        let first = first_payment(tenancy, quote.sparks, time.game_days());
        let weekly = counted(quote.sparks as usize, "spark");
        return if purse >= first {
            let line = if first > quote.sparks {
                format!("take the room above: {weekly} a week, two weeks in the hand")
            } else {
                format!("take the room above for {weekly} a week")
            };
            chance(Some(LodgingAct::Take), line)
        } else if first > quote.sparks {
            chance(
                None,
                format!("the room above wants {first} sparks in the hand"),
            )
        } else {
            chance(
                Some(LodgingAct::TakeOnSlate),
                format!("take the room above for {weekly} a week, the first on the slate"),
            )
        };
    };
    if !has_key(world, player) {
        let line = if purse >= KEY {
            format!("have a new key cut for {KEY} sparks")
        } else {
            format!("have a new key cut, {KEY} sparks on the slate")
        };
        return chance(Some(LodgingAct::NewKey), line);
    }
    if lease.ahead / lease.rent >= WEEKS_AHEAD {
        return None;
    }
    let rent = counted(lease.rent as usize, "spark");
    (purse >= lease.rent).then(|| {
        let line = format!("pay a week ahead for your room, {rent}");
        Chance::of(LodgingAct::PayAhead, line)
    })
}

fn live_quote(tenancy: &Tenancy, time: WorldTime) -> Option<&Quote> {
    tenancy
        .quote
        .as_ref()
        .filter(|quote| time.game_days() < quote.until)
}

/// Do `act`, if it is still what a press does here.
pub fn act(world: &mut World, act: LodgingAct) -> Result<String, ActionError> {
    if world.tenancy.is_none() {
        return Err(refusal("there is no room to let"));
    }
    match act {
        LodgingAct::Collect => return slate::collect(world),
        LodgingAct::TellNan | LodgingAct::Washing => {
            let time = world.current_time;
            let time = time.ok_or_else(|| refusal("there is no clock to do it by"))?;
            return callers::ask_nan(world, act, time);
        }
        _ => {}
    }
    let Some((player, time)) = at_his_side(world) else {
        return Err(ActionError::new(
            ActionErrorCode::OutOfRange,
            "Bertran is not here to deal with",
        ));
    };
    if matches!(act, LodgingAct::Family | LodgingAct::Licence) {
        return callers::answer(world, &player, act);
    }
    if act == LodgingAct::Fetch {
        return arrears::fetch(world, &player, time);
    }
    if act == LodgingAct::AskSlate {
        return match slate::to_ask(world, time) {
            Some(_) => slate::send(world, &player),
            None => Err(refusal("he will send you to nobody now")),
        };
    }
    match chance(world) {
        Some(Chance { act: Some(now), .. }) if now == act => {}
        Some(Chance {
            act: None, line, ..
        }) => return Err(refusal(line)),
        _ => return Err(refusal("that is not how it stands between you any more")),
    }
    match act {
        LodgingAct::Ask => {
            let sparks = RENT;
            quote(world, sparks, time);
            let tenancy = world.tenancy.as_ref().expect("checked above");
            let first = first_payment(tenancy, sparks, time.game_days());
            let words = if first > sparks {
                format!(
                    "Twice I've had that lock turned on you, and it hurt me both times. It's \
                     {sparks} sparks a week still, but two weeks in the hand first. Then we'll \
                     say no more about it."
                )
            } else {
                format!(
                    "The room over the taproom? I made it up for my mother, and she'll not take \
                     it. She says she's not finished yet. {} sparks a week, and it's warm, for \
                     my chimney goes up through it. In the hand, or I chalk the first week on \
                     the slate.",
                    spelled(sparks)
                )
            };
            tell(world, &player, &words);
            let who = cap_first(&identify_ids(world, &host(), &player));
            remember(
                world,
                format!(
                    "{who} asked about the room above your taproom, and you said {sparks} sparks a week."
                ),
            );
            Ok(format!("the room above the Ox: {sparks} sparks a week"))
        }
        LodgingAct::Take => {
            let rent = live_quote(world.tenancy.as_ref().expect("checked above"), time)
                .expect("a chance to take it has a price")
                .sparks;
            let first = first_payment(
                world.tenancy.as_ref().expect("checked above"),
                rent,
                time.game_days(),
            );
            hand_over(world, &player, first)?;
            let_it(world, &player, rent, first, time)
        }
        LodgingAct::TakeOnSlate => {
            let rent = live_quote(world.tenancy.as_ref().expect("checked above"), time)
                .expect("a chance to take it has a price")
                .sparks;
            let_it(world, &player, rent, 0, time)
        }
        LodgingAct::Pay => {
            let (owed, purse) = (owed(world), world.spendable_sparks(&player));
            let tenancy = world.tenancy.as_ref().expect("checked above");
            let in_hand = in_the_hand(tenancy, time.game_days());
            let sparks = if purse >= owed + in_hand {
                owed + in_hand
            } else {
                owed.min(purse)
            };
            hand_over(world, &player, sparks)?;
            Ok(take_rent(world, &player, sparks, time))
        }
        LodgingAct::PayAhead => {
            let lease = world.tenancy.as_ref().and_then(|t| t.lease.as_ref());
            let sparks = lease.expect("only a lodger pays ahead").rent;
            hand_over(world, &player, sparks)?;
            Ok(take_rent(world, &player, sparks, time))
        }
        LodgingAct::NewKey => {
            let paid = world.spendable_sparks(&player) >= KEY;
            if paid {
                hand_over(world, &player, KEY)?;
            }
            cut_key(world, &player)?;
            let tenancy = world.tenancy.as_mut().expect("checked above");
            if !paid {
                tenancy
                    .lease
                    .as_mut()
                    .expect("only a lodger has a key")
                    .owed += KEY;
            }
            let how = if paid { "in the hand" } else { "on the slate" };
            tenancy.write(time, format!("a key cut again, {KEY} sparks {how}"));
            tell(
                world,
                &player,
                "Lost it? They all do. There's another, and four sparks for the smith. Tie this \
                 one round your neck.",
            );
            rewrite(world, &player);
            Ok("a new key to the room above the Ox".into())
        }
        LodgingAct::HandOver => slate::hand_over(world, &player, time),
        LodgingAct::PayTab => slate::pay_yours(world, &player),
        LodgingAct::Fetch
        | LodgingAct::AskSlate
        | LodgingAct::Collect
        | LodgingAct::Family
        | LodgingAct::Licence
        | LodgingAct::TellNan
        | LodgingAct::Washing => unreachable!("done above"),
    }
}

/// A scripted run's short way to what takes the player days.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Staged {
    /// The room is let to the player, the first week on the slate, wherever
    /// the two of them stand.
    Let,
    /// The rent fell due so many days ago, and nobody has paid it.
    Late(f64),
    /// Bertran has bought the licence that hangs by the door.
    Licence,
    /// Nan does the washing, and the linen lies on the stool.
    Linen,
}

/// Stage it (`CATHEDRAL_DRIVE`'s `room`). What follows is the ordinary tick's.
pub fn stage(world: &mut World, what: Staged) -> Result<String, ActionError> {
    let Some((player, time)) = world.player_id().cloned().zip(world.current_time) else {
        return Err(refusal("there is no player to let it to, or no clock"));
    };
    let Some(tenancy) = world.tenancy.as_mut() else {
        return Err(refusal("there is no room to let"));
    };
    match (what, tenancy.lease.as_mut()) {
        (Staged::Let, Some(_)) => Err(refusal("the room is let already")),
        (Staged::Let, None) => let_it(world, &player, RENT, 0, time),
        (_, None) => Err(refusal("the room is not let: `room let` first")),
        (Staged::Late(days), Some(lease)) => {
            lease.due = time.game_days() - days;
            lease.since = lease.since.min(lease.due - WEEK);
            (lease.ahead, lease.late) = (0, None);
            Ok(format!("the rent fell due {days} days ago"))
        }
        (Staged::Licence, Some(_)) => Ok(callers::stage_licence(world, &player, time)),
        (Staged::Linen, Some(_)) => {
            callers::stage_washing(world);
            Ok("Nan does the washing".into())
        }
    }
}

/// What the player owes for the room, a lodger or not.
pub fn owed(world: &World) -> u32 {
    world.tenancy.as_ref().map_or(0, |tenancy| {
        tenancy
            .lease
            .as_ref()
            .map_or(tenancy.debt, |lease| lease.owed)
    })
}

/// "Twelve", for the one price that is said out loud more than any other.
fn spelled(sparks: u32) -> String {
    const WORDS: [&str; 9] = [
        "Eight", "Nine", "Ten", "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen",
    ];
    sparks
        .checked_sub(*RENTS.start())
        .and_then(|i| WORDS.get(i as usize))
        .map_or_else(|| sparks.to_string(), ToString::to_string)
}

fn quote(world: &mut World, sparks: u32, time: WorldTime) {
    if let Some(tenancy) = world.tenancy.as_mut() {
        tenancy.quote = Some(Quote {
            sparks,
            until: time.game_days() + PRICE_HOLDS,
        });
    }
}

/// The verb `let_room`: the keeper names the player a price, which a press
/// then takes.
pub fn name_price(world: &mut World, actor: &ActorId, sparks: u32) -> Result<String, ActionError> {
    if actor.as_str() != HOST || world.tenancy.is_none() {
        return Err(refusal("you have no room to let"));
    }
    let Some(player) = player_in_earshot(world, actor).cloned() else {
        return Err(ActionError::new(
            ActionErrorCode::OutOfRange,
            "there is nobody near who is asking for the room",
        ));
    };
    if world.tenancy.as_ref().is_some_and(|t| t.lease.is_some()) {
        return Err(refusal("the room above your taproom is let already"));
    }
    if !RENTS.contains(&sparks) {
        return Err(refusal(format!(
            "you ask between {} and {} sparks a week for the room",
            RENTS.start(),
            RENTS.end()
        )));
    }
    let Some(time) = world.current_time else {
        return Err(refusal("there is no clock to let it by"));
    };
    quote(world, sparks, time);
    let name = identify_ids(world, &player, actor);
    let weekly = counted(sparks as usize, "spark");
    notify_player(
        world,
        format!(
            "{} will let you the room above the Ox for {weekly} a week",
            cap_first(&name)
        ),
    );
    let who = identify_ids(world, actor, &player);
    Ok(format!(
        "you will let the room to {who} for {weekly} a week"
    ))
}

/// Move `sparks` of the player's into the keeper's hands, all or none.
pub(crate) fn hand_over(
    world: &mut World,
    player: &ActorId,
    sparks: u32,
) -> Result<(), ActionError> {
    move_sparks(world, player, &host(), sparks)
}

/// Move `sparks` out of one purse into another, all or none.
pub(crate) fn move_sparks(
    world: &mut World,
    from: &ActorId,
    to: &ActorId,
    sparks: u32,
) -> Result<(), ActionError> {
    let mut left = sparks;
    let mut stacks = Vec::new();
    for stack in world.spark_stacks(from) {
        let take = left.min(world.uncommitted_quantity(stack));
        if take > 0 {
            stacks.push((stack.clone(), take));
            left -= take;
        }
    }
    if left > 0 {
        return Err(refusal(format!(
            "you have not got {}",
            counted(sparks as usize, "spark")
        )));
    }
    let deal = next_dealing(world);
    world
        .all_or_nothing(&[from, to], |world| {
            for (n, (stack, quantity)) in stacks.iter().enumerate() {
                let operation = format!("lodging:{deal}:{n}");
                world.transfer_item_quantity(from, to, stack, *quantity, &operation)?;
            }
            Ok::<_, InventoryError>(())
        })
        .map_err(inventory_action_error)?;
    world.touch_public_state();
    Ok(())
}

/// `sparks` come into a purse that were in none before: wages put by.
pub(crate) fn earn(world: &mut World, who: &ActorId, sparks: u32) -> Result<(), ActionError> {
    let deal = next_dealing(world);
    world
        .credit_sparks(who, sparks, &format!("lodging_earned:{deal}"))
        .map_err(inventory_action_error)?;
    world.touch_public_state();
    Ok(())
}

fn next_dealing(world: &mut World) -> u32 {
    let tenancy = world
        .tenancy
        .as_mut()
        .expect("there is a room to deal over");
    tenancy.dealings += 1;
    tenancy.dealings
}

/// Put a key to the room, as its lock is now, in the player's hand.
pub(crate) fn cut_key(world: &mut World, player: &ActorId) -> Result<ItemId, ActionError> {
    let pattern = pattern(world).ok_or_else(|| refusal("the room has no lock"))?;
    let deal = next_dealing(world);
    let key = StockSpec {
        kind: ItemKind::from_raw("key"),
        metadata: BTreeMap::from([
            ("pattern".to_string(), pattern),
            (
                DISPLAY_METADATA_KEY.to_string(),
                "key to the room above the Ox".to_string(),
            ),
        ]),
        quantity: 1,
    };
    let key = world
        .add_stock(player, &key, &format!("lodging_key:{deal}"))
        .map_err(inventory_action_error)?;
    world.touch_public_state();
    Ok(key)
}

/// The room is the player's from `time` on, at `rent` a week, with `paid` of it
/// in the keeper's hands already.
fn let_it(
    world: &mut World,
    player: &ActorId,
    rent: u32,
    paid: u32,
    time: WorldTime,
) -> Result<String, ActionError> {
    cut_key(world, player)?;
    let now = time.game_days();
    let due = first_due(now);
    let weekly = counted(rent as usize, "spark");
    let day = Weekday::of_day(due.floor() as i64).label();
    let tenancy = world.tenancy.as_mut().expect("there is a room to let");
    tenancy.quote = None;
    tenancy.lease = Some(Lease {
        since: now,
        rent,
        due,
        ahead: paid.saturating_sub(rent),
        owed: rent.saturating_sub(paid),
        late: None,
        arrears: Arrears::default(),
    });
    tenancy.reckoning.clear();
    tenancy.write(
        time,
        if paid > 0 {
            format!(
                "the key, and {} in the hand",
                counted(paid as usize, "spark")
            )
        } else {
            format!("the key, and the first week on the slate, {weekly}")
        },
    );
    give_paper(world, player);
    let words = if paid > 0 {
        format!(
            "There's your key. The third stair creaks, so nobody comes home unheard. Rent's \
             every {day}, when they ring Lamplight. Sleep well under my roof."
        )
    } else {
        format!(
            "On the slate, then. Next week, next week. There's your key, and the third stair \
             creaks, so nobody comes home unheard. Rent's every {day}, when they ring Lamplight."
        )
    };
    tell(world, player, &words);
    let who = cap_first(&identify_ids(world, &host(), player));
    let how = if paid > 0 {
        format!("paid you {}", counted(paid as usize, "spark"))
    } else {
        "has the first week on your slate".to_string()
    };
    remember(
        world,
        format!("{who} took the room above your taproom for {weekly} a week, and {how}."),
    );
    Ok(format!(
        "the room above the Ox is yours, for {weekly} a week"
    ))
}

/// The keeper has `sparks` of the player's in his hand for the room: they go
/// to what is owed, and what is over to the weeks to come.
fn take_rent(world: &mut World, player: &ActorId, sparks: u32, time: WorldTime) -> String {
    let now = time.game_days();
    let tenancy = world.tenancy.as_mut().expect("there is a room to pay for");
    let paid = counted(sparks as usize, "spark");
    let (before, left, ahead) = match tenancy.lease.as_mut() {
        Some(lease) => {
            let before = lease.owed;
            let to_slate = sparks.min(lease.owed);
            lease.owed -= to_slate;
            lease.ahead += sparks - to_slate;
            lease.late = match lease.late {
                Some(late) if lease.owed > 0 => {
                    let bought = WEEK * f64::from(to_slate) / f64::from(lease.rent);
                    Some((late + bought).min(now))
                }
                _ => None,
            };
            (before, lease.owed, lease.ahead)
        }
        None => {
            let before = tenancy.debt;
            tenancy.debt = tenancy.debt.saturating_sub(sparks);
            (before, tenancy.debt, 0)
        }
    };
    tenancy.write(time, format!("{paid} paid"));
    let out = tenancy
        .lease
        .as_ref()
        .is_some_and(|lease| lease.arrears.out);
    let in_hand = in_the_hand(tenancy, now);
    let back = out && left == 0 && in_hand == 0;
    if back {
        arrears::reopen(world, player, time);
    }
    let words = if back {
        "That's the slate clean, and that's the new key. I never slept, the night I had it \
         turned. Don't make me do that again."
            .to_string()
    } else if out && left == 0 {
        format!(
            "That's the slate clean. But I'll not have that lock turned again. Two weeks in \
             the hand, {in_hand} sparks, and then you shall have your key."
        )
    } else if out {
        let and = if in_hand > 0 {
            ", and two weeks in the hand"
        } else {
            ""
        };
        format!(
            "That's something off it. {left} still on the slate{and}, and then you shall have \
             your key."
        )
    } else if left > 0 {
        format!("That's something off it. {left} still on the slate. Next week, next week.")
    } else if before == 0 || ahead > 0 {
        "Paid before it's owed! My mother will want to have a look at you.".to_string()
    } else {
        "That's us square. You're good to have in the house, and I'll say so to anyone.".to_string()
    };
    tell(world, player, &words);
    let who = cap_first(&identify_ids(world, &host(), player));
    let stands = match left {
        0 => "nothing is owed".to_string(),
        left => format!("{} still on the slate", counted(left as usize, "spark")),
    };
    remember(
        world,
        format!("{who} paid you {paid} for the room above your taproom; {stands}."),
    );
    rewrite(world, player);
    match left {
        0 if back => format!("you pay {paid}, and have a new key to the room above the Ox"),
        0 => format!("you pay {paid} for the room above the Ox"),
        left => format!("you pay {paid}; {left} still on the slate"),
    }
}

/// The lodger has given the key back: the lease ends, and what was paid for
/// weeks to come is paid out again.
fn give_up(world: &mut World, player: &ActorId, time: WorldTime) {
    let tenancy = world.tenancy.as_mut().expect("there is a room to give up");
    let Some(lease) = tenancy.lease.take() else {
        return;
    };
    tenancy.debt = lease.owed;
    tenancy.write(time, "the key given back".to_string());
    let deal = next_dealing(world);
    let host = host();
    if lease.ahead > 0 {
        let has = world.spendable_sparks(&host).min(lease.ahead);
        let _ = world.debit_sparks(&host, has);
        let _ = world.credit_sparks(player, lease.ahead, &format!("lodging_back:{deal}"));
    }
    let left = crate::keepsakes::clear_out(world, player);
    let words = if lease.ahead > 0 {
        "You're giving it up? Well. It's a good room, and it'll be there. Here's what you paid \
         ahead."
    } else if lease.owed > 0 {
        "You're giving it up? Well. It's a good room, and it'll be there. What's on the slate \
         stays on the slate."
    } else {
        "You're giving it up? Well. It's a good room, and it'll be there."
    };
    tell(world, player, words);
    let who = cap_first(&identify_ids(world, &host, player));
    remember(
        world,
        format!("{who} gave you back the key to the room above your taproom; it stands empty."),
    );
    rewrite(world, player);
    let words = if left {
        "you have given up the room above the Ox, and your things are carried down to you"
    } else {
        "you have given up the room above the Ox"
    };
    notify_player(world, words.to_string());
    world
        .door_states
        .insert(DOOR.to_string(), crate::rooms::DoorState::Locked);
    world.touch_public_state();
}

/// The keeper takes what the player holds out to him for the room, a key or
/// sparks, and the rent falls due on its day. Called on every poll; returns
/// what there is to log.
pub fn tick(world: &mut World) -> Vec<String> {
    let mut lines = Vec::new();
    if world.tenancy.is_none() {
        return lines;
    }
    if let Some((player, time)) = at_his_side(world) {
        lines.extend(take_offers(world, &player, time));
    }
    let Some(time) = world.current_time else {
        return lines;
    };
    while world
        .tenancy
        .as_ref()
        .and_then(|tenancy| tenancy.lease.as_ref())
        .is_some_and(|lease| lease.due <= time.game_days() && !lease.arrears.out)
    {
        lines.push(fall_due(world));
    }
    if let Some(player) = world.player_id().cloned() {
        lines.extend(arrears::tick(world, &player, time));
        lines.extend(slate::tick(world, &player, time));
        lines.extend(callers::tick(world, &player, time));
    }
    lines
}

fn take_offers(world: &mut World, player: &ActorId, time: WorldTime) -> Option<String> {
    let host = host();
    let held_out: Vec<(ItemId, u32)> = world
        .offers
        .values()
        .filter(|offer| offer.giver_id == *player && offer.target_id.as_ref() == Some(&host))
        .map(|offer| (offer.item_id.clone(), offer.quantity))
        .collect();
    if held_out.is_empty() {
        return None;
    }
    let pattern = pattern(world)?;
    let tenancy = world.tenancy.clone()?;
    for (item, quantity) in held_out {
        let is_key =
            tenancy.lease.is_some() && world.fitting_keys(player, &pattern).any(|key| *key == item);
        let is_spark = world
            .items
            .get(&item)
            .is_some_and(|stack| stack.kind.as_str() == "spark");
        let price = match (&tenancy.lease, live_quote(&tenancy, time)) {
            (None, Some(quote)) if tenancy.debt == 0 => Some((
                quote.sparks,
                first_payment(&tenancy, quote.sparks, time.game_days()),
            )),
            _ => None,
        };
        let takes = match (&tenancy.lease, price) {
            _ if !is_spark => false,
            (Some(lease), _) if lease.owed > 0 => true,
            (Some(lease), _) => {
                quantity >= lease.rent && lease.ahead + quantity <= WEEKS_AHEAD * lease.rent
            }
            (None, _) if tenancy.debt > 0 => true,
            (None, Some((_, first))) => quantity >= first,
            (None, None) => false,
        };
        let is_share = is_spark && slate::is_his_share(world, quantity);
        let is_drink = is_spark && (1..=slate::yours(world)).contains(&quantity);
        if !is_key && !takes && !is_share && !is_drink {
            continue;
        }
        let args = json!({"item_id": item.as_str()});
        if apply_action(world, &host, "accept_offered_item", &args).is_err() {
            continue;
        }
        return Some(if is_key {
            give_up(world, player, time);
            format!("[lodging] {player} gave back the key")
        } else if is_share {
            format!("[lodging] {}", slate::brought(world, player, time))
        } else if !takes {
            format!("[lodging] {}", slate::paid_yours(world, player, quantity))
        } else if let Some((rent, _)) = price {
            match let_it(world, player, rent, quantity, time) {
                Ok(_) => format!("[lodging] {player} took the room for {quantity} sparks held out"),
                Err(error) => format!("[lodging] the room was paid for and not let: {error}"),
            }
        } else {
            let done = take_rent(world, player, quantity, time);
            format!("[lodging] {done}")
        });
    }
    None
}

/// A rent day has come: the week is taken out of what was paid ahead, and what
/// is short of it is chalked on the slate.
fn fall_due(world: &mut World) -> String {
    let player = world.player_id().cloned();
    let tenancy = world.tenancy.as_mut().expect("a room with a lodger");
    let lease = tenancy.lease.as_mut().expect("a room with a lodger");
    let day = lease.due;
    lease.due += WEEK;
    let from_ahead = lease.ahead.min(lease.rent);
    lease.ahead -= from_ahead;
    // Two weeks is as much as he ever writes up.
    let most = (2 * lease.rent).saturating_sub(lease.owed);
    let short = (lease.rent - from_ahead).min(most);
    lease.owed += short;
    let owed = lease.owed;
    if owed > 0 {
        lease.late.get_or_insert(day);
    }
    let (rent, next) = (counted(lease.rent as usize, "spark"), rent_day(lease.due));
    if from_ahead == lease.rent {
        tenancy.write_on(day, format!("a week's rent, {rent}, paid before"));
        return format!("[lodging] the rent was paid ahead; the next is {next}");
    }
    tenancy.write_on(day, format!("a week's rent, {rent}, on the slate"));
    let sparks = counted(owed as usize, "spark");
    notify_player(
        world,
        format!("rent day: you owe {sparks} for the room above the Ox"),
    );
    if let Some(player) = player {
        let who = cap_first(&identify_ids(world, &host(), &player));
        remember(
            world,
            format!("It is rent day for the room above your taproom. {who} owes you {sparks}."),
        );
    }
    format!("[lodging] rent day: {sparks} on the slate")
}

impl Tenancy {
    pub(crate) fn write(&mut self, time: WorldTime, line: String) {
        self.write_on(time.game_days(), line);
    }

    fn write_on(&mut self, game_days: f64, line: String) {
        let day = game_days.floor() as i64;
        self.reckoning.push(format!(
            "Day {day}, {}: {line}.",
            Weekday::of_day(day).label()
        ));
        if self.reckoning.len() > LINES {
            self.reckoning.remove(0);
        }
    }
}

/// Give the player the paper with the reckoning, or take up the old one again
/// if they still have it.
fn give_paper(world: &mut World, player: &ActorId) {
    let kept = world
        .tenancy
        .as_ref()
        .and_then(|tenancy| tenancy.paper.clone())
        .is_some_and(|paper| world.characters[player].holds().contains(&paper));
    if !kept {
        let deal = next_dealing(world);
        let paper = StockSpec {
            kind: ItemKind::from_raw("deed"),
            metadata: BTreeMap::from([(
                DISPLAY_METADATA_KEY.to_string(),
                "reckoning for a room".to_string(),
            )]),
            quantity: 1,
        };
        let paper = world
            .add_stock(player, &paper, &format!("lodging_paper:{deal}"))
            .ok();
        world.tenancy.as_mut().expect("there is a room").paper = paper;
        world.touch_public_state();
    }
    rewrite(world, player);
}

/// The keeper brings the paper up to date, if the player has it with them.
pub(crate) fn rewrite(world: &mut World, player: &ActorId) {
    let Some(tenancy) = &world.tenancy else {
        return;
    };
    let Some(paper) = tenancy.paper.clone() else {
        return;
    };
    if !world.characters[player].holds().contains(&paper) {
        return;
    }
    let mut body = String::from(
        "The chamber over the taproom of the Hungry Ox, let by Bertran, with its bed, its chest, \
         its table and the warm side of his chimney.\n\n",
    );
    match &tenancy.lease {
        Some(lease) => {
            let weekly = counted(lease.rent as usize, "spark");
            let day = Weekday::of_day(lease.due.floor() as i64).label();
            body.push_str(&format!(
                "{weekly} a week, due every {day} at Lamplight.\n\n"
            ));
        }
        None => body.push_str("Given up.\n\n"),
    }
    for line in &tenancy.reckoning {
        body.push_str(line);
        body.push('\n');
    }
    body.push('\n');
    body.push_str(&standing(tenancy));
    world.things.texts.insert(
        paper,
        Text {
            title: "The reckoning for the room above the Ox".to_string(),
            body,
        },
    );
}

/// How it stands, in a line: "Paid up to Lowmarket at Lamplight, day 10."
fn standing(tenancy: &Tenancy) -> String {
    let Some(lease) = &tenancy.lease else {
        return match tenancy.debt {
            0 => "Nothing owing.".to_string(),
            debt => format!("Owing: {}.", counted(debt as usize, "spark")),
        };
    };
    if lease.arrears.out {
        let owed = match lease.owed {
            0 => "Two weeks ahead is what he wants now.".to_string(),
            owed => format!("Owing: {}, lock and all.", counted(owed as usize, "spark")),
        };
        return format!("The lock has been changed. {owed}");
    }
    let next = rent_day(lease.due);
    if lease.owed > 0 {
        let owed = counted(lease.owed as usize, "spark");
        return match lease.late {
            Some(_) => format!("Owing: {owed}, and late with it."),
            None => format!("Owing: {owed}. Rent day is {next}."),
        };
    }
    let paid = lease.due + WEEK * f64::from(lease.ahead / lease.rent);
    format!("Paid up to {}.", rent_day(paid))
}

/// What the journal says of the room: nothing while there is nothing between
/// the player and its keeper.
pub fn account(world: &World) -> Vec<String> {
    let Some(tenancy) = &world.tenancy else {
        return Vec::new();
    };
    let mut lines = match &tenancy.lease {
        Some(lease) => vec![
            format!(
                "The room above the Ox, let to you by Bertran of the Ox since day {}, for {} a \
                 week.",
                lease.since.floor() as i64,
                counted(lease.rent as usize, "spark")
            ),
            standing(tenancy),
        ],
        None if tenancy.debt > 0 => {
            vec![format!(
                "The room above the Ox, given up. {}",
                standing(tenancy)
            )]
        }
        None => Vec::new(),
    };
    lines.extend(slate::account(world));
    lines
}

/// Whether the room has a lodger.
pub fn is_let(world: &World) -> bool {
    world
        .tenancy
        .as_ref()
        .is_some_and(|tenancy| tenancy.lease.is_some())
}

/// Whether it is the lodger's to live in: not once its lock has been turned on
/// them.
pub fn is_home(world: &World) -> bool {
    let lease = world.tenancy.as_ref().and_then(|t| t.lease.as_ref());
    lease.is_some_and(|lease| !lease.arrears.out)
}

/// Whether the keeper may name a price for the room now: the verb is on his
/// sheet only then.
pub fn may_let(world: &World, actor: &ActorId) -> bool {
    actor.as_str() == HOST
        && world
            .tenancy
            .as_ref()
            .is_some_and(|tenancy| tenancy.lease.is_none())
        && player_in_earshot(world, actor).is_some()
}

/// The paragraph about the room on the keeper's prompt, while it has a lodger,
/// and while it is to let and the player is by. Those who live beside it have
/// their own while it is let, and nobody else has any.
///
/// What stands on his slate has lines of its own, for him and for whoever the
/// player is after about it ([`crate::slate`]).
pub fn briefing(world: &World, actor: &ActorId) -> Option<String> {
    if actor.as_str() != HOST {
        return crate::neighbours::briefing(world, actor)
            .or_else(|| slate::briefing(world, actor))
            .or_else(|| callers::briefing(world, actor));
    }
    let lines = [
        briefing_of_the_room(world, actor),
        slate::briefing_of_the_keeper(world),
        callers::briefing_of_the_keeper(world),
    ];
    let lines: Vec<String> = lines.into_iter().flatten().collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}

fn briefing_of_the_room(world: &World, actor: &ActorId) -> Option<String> {
    let tenancy = world.tenancy.as_ref()?;
    let player = world.player_id()?;
    let who = identify_ids(world, actor, player);
    if let Some(lease) = &tenancy.lease {
        let weekly = counted(lease.rent as usize, "spark");
        let next = rent_day(lease.due);
        let stands = match (lease.owed, lease.late) {
            (0, _) => "They owe you nothing.".to_string(),
            (owed, None) => format!(
                "{} of it stands on your slate, and is not late.",
                cap_first(&counted(owed as usize, "spark"))
            ),
            (owed, Some(_)) => format!("They owe you {}.", counted(owed as usize, "spark")),
        };
        let now = world.current_time.map_or(0.0, |time| time.game_days());
        let stands = match arrears::briefing(lease, now) {
            Some(more) => format!("{stands} {more}"),
            None => stands,
        };
        let late = crate::neighbours::seen_by_the_keeper(tenancy, actor);
        return Some(format!(
            "{} lodges in the room above your taproom, the one you made up for your mother Nan, \
             for {weekly} a week. Rent day is {next}. {stands} They pay you by handing you \
             sparks, and give the room up by handing you its key.{late}",
            cap_first(&who)
        ));
    }
    player_in_earshot(world, actor)?;
    Some(format!(
        "The room above your taproom stands empty: a bed, a chest, a table and your own chimney \
         going up through the wall. You made it up for your mother Nan, who will not take it. If \
         {who} wants it, you ask {RENT} sparks a week; you could come down to {} for somebody you \
         like, and want {} of somebody you do not. let_room names them your price. The room is \
         theirs once they have taken it and have the key from you, so do not say that it is \
         before then; the first week may go on your slate.",
        RENTS.start(),
        RENTS.end()
    ))
}

/// The keeper says `words` to the player, in his own voice and aloud.
pub(crate) fn tell(world: &mut World, player: &ActorId, words: &str) {
    say_to(world, &host(), player, words);
}

/// Somebody says `words` to the player, or to somebody else, in their own voice
/// and aloud.
pub(crate) fn say_to(world: &mut World, who: &ActorId, player: &ActorId, words: &str) {
    let said = json!({"text": words, "target": player.as_str()});
    let _ = apply_action(world, who, "say", &said);
}

/// `quantity` of `kind` come into the player's hands as a gift.
pub(crate) fn give(
    world: &mut World,
    player: &ActorId,
    kind: &str,
    quantity: u32,
) -> Result<ItemId, ActionError> {
    let deal = next_dealing(world);
    let gift = StockSpec {
        kind: ItemKind::from_raw(kind),
        metadata: BTreeMap::new(),
        quantity,
    };
    let gift = world
        .add_stock(player, &gift, &format!("lodging_gift:{deal}"))
        .map_err(inventory_action_error)?;
    world.touch_public_state();
    Ok(gift)
}

/// Something the keeper will have in mind when he next thinks.
pub(crate) fn remember(world: &mut World, percept: String) {
    if let Some(host) = world.characters.get_mut(&host()) {
        host.notify_percept(percept);
    }
}

/// Something the player is to be told that is no answer to a press.
pub(crate) fn notify_player(world: &mut World, line: String) {
    if let Some(tenancy) = world.tenancy.as_mut() {
        let n = tenancy.notice.as_ref().map_or(0, |(n, _)| *n);
        tenancy.notice = Some((n + 1, line));
    }
}
