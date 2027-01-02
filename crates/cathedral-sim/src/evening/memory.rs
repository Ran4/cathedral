//! What the house keeps in mind of the evenings that the player has been there: who sat with them, what
//! they drank and played, and what those people think of it the next time. It is for the prompts, and for
//! the first words of whoever knows the player again.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Moment, night};
use crate::{event::DomainEvent, ids::ActorId, round::Round, world::World};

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

/// What is saved of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The last evening that somebody had with the player, and how often each thing came about then.
    last: BTreeMap<ActorId, (i64, BTreeMap<Happened, u32>)>,
}

/// Something has come about between the player and somebody else. Every part says so here, once for
/// each time.
#[allow(dead_code, reason = "for the parts that are not built yet")]
pub(crate) fn happened(world: &mut World, with: &ActorId, what: Happened) {
    let Some(tonight) = world.current_time.map(night) else {
        return;
    };
    let last = world.evening.memory.last.entry(with.clone()).or_default();
    if last.0 != tonight {
        *last = (tonight, BTreeMap::new());
    }
    *last.1.entry(what).or_default() += 1;
}

/// Somebody has said something.
pub(super) fn heard(_: &mut World, _: &ActorId, _: &DomainEvent) {}

pub(super) fn tick(_: &mut World, _: &mut Round, _: &Moment) -> Vec<String> {
    Vec::new()
}

pub(super) fn briefing(_: &World, _: &ActorId) -> Option<String> {
    None
}

pub(super) fn stage(_: &mut World, _: &mut Round, _: &Moment, _: &str) -> Result<String, String> {
    Err("there is nothing to stage yet".into())
}
