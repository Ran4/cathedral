//! What the ale does to whoever has drunk it: how much is in them, and that it goes off again.
//!
//! [`swallow`] is the one way in, for the player as for everybody else, and [`felt`] says how it
//! is with them. Those who are not grown get nothing of it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Moment;
use crate::{ids::ActorId, round::Round, world::World};

/// From this age on one drinks strong ale, gambles and dances with whom one likes.
pub const GROWN: u32 = 18;
/// So much goes off in an hour of the game. A pot of ale is 0.16, so that one who drinks a pot an
/// hour is merry by midnight, and never more than that.
const AN_HOUR: f64 = 0.07;

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ale {
    /// How much is in somebody, and when they drank last, in game days.
    drunk: BTreeMap<ActorId, (f64, f64)>,
}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// How it is with the player, from 0 to 1.
    pub player: f64,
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
    let (Some((much, at)), Some(time)) =
        (world.evening.ale.drunk.get(who), world.current_time)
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

pub(super) fn tick(_: &mut World, _: &mut Round, _: &Moment) -> Vec<String> {
    Vec::new()
}

pub(super) fn briefing(_: &World, _: &ActorId) -> Option<String> {
    None
}

pub(super) fn view(world: &World, player: &ActorId) -> View {
    // In steps, so that the game is not told of it in every poll.
    let player = (felt(world, player) * 50.0).round() / 50.0;
    View { player }
}

/// `evening ale 0.5`: the player has so much in them.
pub(super) fn stage(
    world: &mut World,
    _: &mut Round,
    moment: &Moment,
    what: &str,
) -> Result<String, String> {
    let much: f64 = what.parse().map_err(|_| format!("how much is {what:?}?"))?;
    world.evening.ale.drunk.remove(&moment.player);
    swallow(world, &moment.player, much);
    Ok(format!("the player has {much} in them"))
}
