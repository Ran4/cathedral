//! What the house keeps in mind of the evenings that the player has been there: who sat with them, what
//! they drank and played, and what those people think of it the next time. It is for the prompts, and for
//! the first words of whoever knows the player again.

use serde::{Deserialize, Serialize};

use super::Moment;
use crate::{ids::ActorId, round::Round, world::World};

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {}

pub(super) fn tick(_: &mut World, _: &mut Round, _: &Moment) -> Vec<String> {
    Vec::new()
}

pub(super) fn briefing(_: &World, _: &ActorId) -> Option<String> {
    None
}

pub(super) fn stage(_: &mut World, _: &mut Round, _: &Moment, _: &str) -> Result<String, String> {
    Err("there is nothing to stage yet".into())
}
