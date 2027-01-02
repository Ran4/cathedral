//! What there is to drink at the Ox: what it is, what it costs, who brings it to the table, the mug in the
//! player's hand, and the slate. Whoever has drunk is told to [`super::ale::swallow`].

use serde::{Deserialize, Serialize};

use super::{Chance, Moment, Offer};
use crate::{error::ActionError, ids::ActorId, round::Round, world::World};

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Drinks {
    /// Who pays for the next round, once a game or a word has settled it.
    next_round: Option<ActorId>,
    /// The last round has been called, and nobody is served after it.
    last_round: bool,
}

/// The next round is on somebody: they have lost a game, or they have said so.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn next_round_is_on(world: &mut World, who: &ActorId) {
    world.evening.drinks.next_round = Some(who.clone());
}

/// The last round of the night is called ([`super::closing`]).
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn call_the_last_round(world: &mut World) {
    world.evening.drinks.last_round = true;
}

/// What somebody drinks of an evening when nobody asks them: "a pot of cider".
pub(crate) fn usual(_: &World, _: &ActorId) -> Option<String> {
    None
}

/// What a press of a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Act {}

/// What the game draws of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {}

pub(super) fn chances(_: &World, _: &ActorId) -> Vec<Chance> {
    Vec::new()
}

pub(super) fn act(_: &mut World, _: &Moment, act: Act) -> Result<String, ActionError> {
    match act {}
}

pub(super) fn tick(_: &mut World, _: &mut Round, _: &Moment) -> Vec<String> {
    Vec::new()
}

pub(super) fn briefing(_: &World, _: &ActorId) -> Option<String> {
    None
}

pub(super) fn offers(_: &World, _: &ActorId) -> Vec<Offer> {
    Vec::new()
}

pub(super) fn take_up(
    _: &mut World,
    _: &ActorId,
    _: &str,
) -> Option<Result<String, ActionError>> {
    None
}

pub(super) fn view(_: &World, _: &ActorId) -> View {
    View::default()
}

pub(super) fn stage(_: &mut World, _: &mut Round, _: &Moment, _: &str) -> Result<String, String> {
    Err("there is nothing to stage yet".into())
}
