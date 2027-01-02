//! The ring dance in the dance hall: who dances, where in the ring they are, and the hand that is held out
//! to the player. The ring is `DANCE_STANDS` in [`super::rooms`], and [`step`] moves those who are in it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{Chance, Moment, Offer};
use crate::{error::ActionError, ids::ActorId, round::Round, world::World};

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ring {}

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

/// Move those who dance, for so many seconds.
pub(super) fn step(_: &mut World, _: &Round, _: f64, _: &mut BTreeSet<ActorId>) {}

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
