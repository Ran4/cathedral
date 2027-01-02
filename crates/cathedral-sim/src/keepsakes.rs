//! What the lodger sets down in their own room (`features/implemented/eget_rum.md`, R4).
//!
//! A thing that the player sets down lies on one of the room's flats
//! ([`crate::rooms::Surface`]): the table, the window ledge, the floor. It is
//! placed as what lies in furniture is ([`crate::things::Things::placed`],
//! with the flat's id), so it is in one place like everything else, and it has
//! a [`Spot`] besides, for it lies where the player put it and is seen there.
//! Nobody else takes it: the door is locked, and the room is the lodger's.
//!
//! The room has a candle on the wall by its window, and a candle or a lamp
//! that is set down can be lit as well. Each burns for [`BURNS_HOURS`], or
//! until somebody puts it out. Whoever goes to sleep puts out the lot.

use serde::{Deserialize, Serialize};

use crate::{
    actions::{counted_noun, inventory_action_error},
    error::{ActionError, ActionErrorCode},
    ids::{ActorId, ItemId},
    math::Vec3,
    rooms::{FURNITURE_REACH_M, Surface},
    tenancy,
    world::World,
};

/// So much is enough for one room, and for what draws it.
pub const MOST: usize = 40;
/// The chest in the room, in `rooms.json`.
const CHEST: &str = "ox_chest";
/// A candle is gone after so long.
pub const BURNS_HOURS: f64 = 6.0;
/// What one sets down is at least so wide and at most so, in metres from its
/// middle, whatever the host makes of it.
pub const BREADTHS: (f64, f64) = (0.03, 0.55);
/// How much of their breadths two things on one flat may share. They are
/// round for this, and few things are.
const CLOSE: f64 = 0.8;

/// Where a thing lies that the player has set down.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    /// Its foot, in the plan.
    pub at: Vec3,
    /// Which way it is turned, in radians about the vertical.
    pub yaw: f64,
    /// How far it reaches from its middle.
    pub breadth: f64,
    /// When it was lit, in game days, if it burns.
    pub lit: Option<f64>,
}

/// What the player sees of their things: every one that is set down, and
/// whether the candle on the wall burns.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Room {
    pub things: Vec<SetDown>,
    pub candle: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetDown {
    pub item: ItemId,
    /// "the loaf", "the 3 apples".
    pub name: String,
    pub visual_key: String,
    pub quantity: u32,
    pub surface: String,
    pub at: Vec3,
    pub yaw: f64,
    pub breadth: f64,
    pub lit: bool,
    /// Whether it is a thing that one lights.
    pub burns: bool,
}

fn no(code: ActionErrorCode, words: impl Into<String>) -> ActionError {
    ActionError::new(code, words)
}

fn in_the_way(words: impl Into<String>) -> ActionError {
    no(ActionErrorCode::InvalidAction, words)
}

/// In game days. Before the clock runs nobody lights anything.
fn now(world: &World) -> f64 {
    world.current_time.map_or(0.0, |time| time.game_days())
}

/// Whether one lights a thing of this kind.
fn burns(world: &World, item: &ItemId) -> bool {
    let stack = world.items.get(item);
    stack.is_some_and(|stack| matches!(stack.kind.as_str(), "candle" | "lamp"))
}

fn flat<'a>(world: &'a World, id: &str) -> Result<&'a Surface, ActionError> {
    let nav = world.nav.as_deref();
    let flat = nav.and_then(|nav| nav.rooms().surface(id));
    flat.ok_or_else(|| in_the_way("nothing stands there"))
}

/// Whether `actor` is in the lodger's room, which is where a hand reaches
/// what lies in it.
fn within(world: &World, actor: &ActorId) -> bool {
    let (Some(body), Some(nav)) = (world.characters.get(actor), world.nav.as_deref()) else {
        return false;
    };
    nav.rooms()
        .space_of(body.position_m())
        .is_some_and(|space| nav.rooms().spaces[space].id == tenancy::ROOM)
}

fn reaches(world: &World, actor: &ActorId, at: Vec3) -> bool {
    let here = world.characters[actor].position_m();
    (here.x - at.x).hypot(here.z - at.z) <= FURNITURE_REACH_M
}

/// What is wrong with a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amiss<'a> {
    /// It would fall, or something that stands there is in its way.
    NoRoom,
    /// Another thing that was set down lies there.
    Taken(&'a ItemId),
}

/// Why a thing that reaches `breadth` from its middle may not lie at `at` on
/// `flat`, where `others` lie already, each with its middle and how far it
/// reaches. The host asks before the player lets go, and the engine again.
pub fn amiss<'a>(
    flat: &Surface,
    others: impl IntoIterator<Item = (&'a ItemId, Vec3, f64)>,
    at: Vec3,
    breadth: f64,
) -> Option<Amiss<'a>> {
    if !flat.holds(at, breadth) {
        return Some(Amiss::NoRoom);
    }
    let taken = others
        .into_iter()
        .find(|(_, other, wide)| (other.x - at.x).hypot(other.z - at.z) < (wide + breadth) * CLOSE);
    taken.map(|(item, ..)| Amiss::Taken(item))
}

/// `actor` sets the whole of `item` down on the flat `surface` of their own
/// room, with its middle at `at` and turned by `yaw`. `breadth` is how far it
/// reaches from there, as the host draws it.
pub fn set_down(
    world: &mut World,
    actor: &ActorId,
    item: &ItemId,
    surface: &str,
    (at, yaw, breadth): (Vec3, f64, f64),
) -> Result<String, ActionError> {
    if !within(world, actor) || !tenancy::is_home(world) {
        return Err(in_the_way("you put things down in a room of your own"));
    }
    if !(at.is_finite() && yaw.is_finite() && breadth.is_finite()) {
        return Err(no(ActionErrorCode::InvalidArguments, "that is no place"));
    }
    let breadth = breadth.clamp(BREADTHS.0, BREADTHS.1);
    let flat = flat(world, surface)?;
    let name = flat.name.clone();
    let at = Vec3 {
        y: flat.max.y,
        ..at
    };
    if !reaches(world, actor, at) {
        return Err(no(
            ActionErrorCode::OutOfRange,
            format!("that end of {name} is out of reach"),
        ));
    }
    let others = world.things.spots.iter().filter(|(other, _)| {
        *other != item
            && world
                .things
                .placed
                .get(*other)
                .is_some_and(|on| on == surface)
    });
    let others = others.map(|(other, spot)| (other, spot.at, spot.breadth));
    match amiss(flat, others, at, breadth) {
        None => {}
        Some(Amiss::NoRoom) => {
            return Err(in_the_way(format!("it does not lie well there on {name}")));
        }
        Some(Amiss::Taken(other)) => {
            let stack = &world.items[other];
            let noun = counted_noun(world, stack, stack.quantity);
            return Err(in_the_way(format!("the {noun} is in the way")));
        }
    }
    if world.things.spots.len() >= MOST {
        return Err(in_the_way("the room is full of your things"));
    }
    world
        .put_in(actor, item, surface)
        .map_err(inventory_action_error)?;
    let spot = Spot {
        at,
        yaw: yaw.rem_euclid(std::f64::consts::TAU),
        breadth,
        lit: None,
    };
    world.things.spots.insert(item.clone(), spot);
    world.touch_public_state();
    let stack = &world.items[item];
    let noun = counted_noun(world, stack, stack.quantity);
    Ok(format!("you put the {noun} on {name}"))
}

/// `actor` takes up what they set down.
pub fn take_up(world: &mut World, actor: &ActorId, item: &ItemId) -> Result<String, ActionError> {
    let Some(spot) = world.things.spots.get(item).copied() else {
        return Err(no(
            ActionErrorCode::UnknownItem,
            "it does not lie there any more",
        ));
    };
    if !within(world, actor) || !reaches(world, actor, spot.at) {
        return Err(no(ActionErrorCode::OutOfRange, "it is out of reach"));
    }
    let stack = &world.items[item];
    let noun = counted_noun(world, stack, stack.quantity);
    world
        .take_out(actor, item)
        .map_err(inventory_action_error)?;
    world.touch_public_state();
    Ok(format!("you take up the {noun}"))
}

/// `actor` lights `what`, or puts it out if it burns: a thing that is set down,
/// or the candle on the wall, for `None`.
pub fn light(
    world: &mut World,
    actor: &ActorId,
    what: Option<&ItemId>,
) -> Result<String, ActionError> {
    let now = now(world);
    if !within(world, actor) {
        return Err(no(ActionErrorCode::OutOfRange, "it is out of reach"));
    }
    let (name, burning) = match what {
        None => {
            let tenancy = world.tenancy.as_mut();
            let tenancy = tenancy.ok_or_else(|| in_the_way("there is no candle there"))?;
            ("the candle by the window".to_string(), &mut tenancy.candle)
        }
        Some(item) => {
            if !burns(world, item) {
                return Err(in_the_way("that does not burn, and had better not"));
            }
            let at = world.things.spots.get(item).map(|spot| spot.at);
            if !at.is_some_and(|at| reaches(world, actor, at)) {
                return Err(no(ActionErrorCode::OutOfRange, "it is out of reach"));
            }
            let noun = counted_noun(world, &world.items[item], 1);
            let spot = world.things.spots.get_mut(item);
            (format!("the {noun}"), &mut spot.expect("found above").lit)
        }
    };
    *burning = match burning {
        Some(_) => None,
        None => Some(now),
    };
    let verb = if burning.is_some() {
        "light"
    } else {
        "put out"
    };
    world.touch_public_state();
    Ok(format!("you {verb} {name}"))
}

/// Whether anything burns in the room.
pub fn is_lit(world: &World) -> bool {
    let candle = world.tenancy.as_ref().and_then(|tenancy| tenancy.candle);
    candle.is_some() || world.things.spots.values().any(|spot| spot.lit.is_some())
}

/// Every light in the room goes out that was lit before `since`, in game days.
fn put_out(world: &mut World, since: f64) {
    let candle = world.tenancy.as_mut().map(|tenancy| &mut tenancy.candle);
    let things = world.things.spots.values_mut().map(|spot| &mut spot.lit);
    for burning in candle.into_iter().chain(things) {
        if burning.is_some_and(|lit| lit <= since) {
            *burning = None;
        }
    }
}

/// Whoever goes to sleep puts out the lights.
pub(crate) fn go_dark(world: &mut World) {
    put_out(world, f64::INFINITY);
}

/// Candles burn down.
pub fn tick(world: &mut World) {
    if is_lit(world) {
        put_out(world, now(world) - BURNS_HOURS / 24.0);
    }
}

/// How many things the lodger has set down in the room.
pub(crate) fn set_down_by_hand(world: &World) -> usize {
    world.things.spots.len()
}

/// Everything of `player`'s in the room that they give up goes back to their
/// hands, what is set down and what lies in the chest. Returns whether there
/// was anything.
pub(crate) fn clear_out(world: &mut World, player: &ActorId) -> bool {
    go_dark(world);
    let things: Vec<ItemId> = world
        .things
        .placed
        .iter()
        .filter(|(item, on)| *on == CHEST || world.things.spots.contains_key(*item))
        .map(|(item, _)| item.clone())
        .collect();
    for item in &things {
        let _ = world.take_out(player, item);
    }
    !things.is_empty()
}

/// The room as its lodger sees it. Empty, for who has never had one.
pub fn view(world: &World) -> Room {
    let things = world.things.spots.iter().filter_map(|(item, spot)| {
        let stack = world.items.get(item)?;
        let noun = counted_noun(world, stack, stack.quantity);
        Some(SetDown {
            item: item.clone(),
            name: format!("the {noun}"),
            visual_key: world.item_catalog.visual_key(stack),
            quantity: stack.quantity,
            surface: world.things.placed.get(item)?.clone(),
            at: spot.at,
            yaw: spot.yaw,
            breadth: spot.breadth,
            lit: spot.lit.is_some(),
            burns: burns(world, item),
        })
    });
    Room {
        things: things.collect(),
        candle: world.tenancy.as_ref().is_some_and(|t| t.candle.is_some()),
    }
}
