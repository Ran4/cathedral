//! A night lived through in bed (`features/implemented/eget_rum.md`, R3).
//!
//! The player lies down in a bed of their own and names the bell to be woken
//! by. From then on the host polls the engine as fast as it can, [`STEP_SECONDS`]
//! at a time, behind a dark picture, and the city lives the whole night
//! through: people walk home and go to bed, the watch goes its round, rents
//! and reviews fall due at their bells. Nobody is put where they ought to be by
//! morning; they walk there.
//!
//! While it lasts the engine tells the host nothing but the clock, no voice is
//! made, and no model is asked for a turn. The one lane that goes on is the
//! Night Office ([`crate::night`]), which has the stage to itself. When the
//! player wakes ([`Waking`]) the engine says everything anew, as a restored one
//! does, and for the host it is another hour of the same city. They wake at the bell, or before it, when somebody speaks to them, the
//! law lays hold of them, or anything else in the world rouses them
//! ([`World::rouse`]).

use serde::{Deserialize, Serialize};

use crate::{
    MAX_MOVEMENT_CATCHUP_SLICES, MOVEMENT_TICK_SECONDS,
    clock::{Office, WorldTime},
    engine::EngineMessage,
    error::{ActionError, ActionErrorCode},
    ids::ActorId,
    tenancy,
    world::World,
};

/// The longest step a night may be polled in: so much walking, and no more, is
/// realised in one poll.
pub const STEP_SECONDS: f64 = MAX_MOVEMENT_CATCHUP_SLICES as f64 * MOVEMENT_TICK_SECONDS;
/// The round is looked at this often in such a night, so at every third step.
/// It is two thirds of what a night costs, and all that comes of it is that
/// somebody who has arrived sees it a second later.
pub(crate) const ROUND_SECONDS: f64 = 1.0;
/// How near the bed one stands to lie down in it.
pub const BED_REACH_M: f64 = 1.1;
/// The player's bed, in `rooms.json`.
pub const BED: &str = "ox_bed";
/// So many of those who were to have the next word when the player fell asleep
/// still get it when they wake. The rest of the night's nudges were for
/// moments long gone.
pub(crate) const WORDS_KEPT: usize = 6;

/// The player, asleep. Never saved: a host saves the city awake.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sleep {
    /// When they lay down, in game days.
    pub since: f64,
    /// When the bell that is to wake them rings.
    pub until: f64,
    pub office: Office,
}

/// What ends a sleep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Waking {
    /// The bell that they meant to wake to.
    Bell(Office),
    /// They woke by themselves, in the night.
    Themselves,
    /// Something woke them, in words for the player.
    Roused(String),
}

/// Whether the host is told `message` while the player sleeps.
pub(crate) fn is_heard(message: &EngineMessage) -> bool {
    matches!(
        message,
        EngineMessage::Clock { .. }
            | EngineMessage::Asleep(_)
            | EngineMessage::Woke { .. }
            | EngineMessage::CommandResult { .. }
            | EngineMessage::PromptExchange { .. }
            | EngineMessage::Status(_)
            | EngineMessage::Diagnostic(_)
    )
}

/// Whether `player` stands by a bed that is theirs to lie in, in reach of it.
pub fn by_the_bed(world: &World, player: &ActorId) -> bool {
    let Some(body) = world.characters.get(player) else {
        return false;
    };
    let Some(nav) = world.nav.as_deref() else {
        return false;
    };
    let at = body.position_m();
    nav.rooms().surface(BED).is_some_and(|bed| {
        nav.rooms().space_of(at) == Some(bed.space) && bed.away(at) <= BED_REACH_M
    })
}

/// Why the player may not go to sleep here, or `Ok`.
pub fn may_sleep(world: &World, player: &ActorId) -> Result<(), ActionError> {
    let no = |code, words: &str| Err(ActionError::new(code, words));
    if !by_the_bed(world, player) {
        return no(ActionErrorCode::OutOfRange, "you are not by a bed");
    }
    if !tenancy::is_home(world) {
        return no(ActionErrorCode::InvalidAction, "this is not your bed");
    }
    if world.custody.holds(player) {
        return no(
            ActionErrorCode::InvalidAction,
            "you are held, and nobody lets you lie down",
        );
    }
    Ok(())
}

/// The bell that one who lies down at `time` most likely means: the morning's
/// for the night, and by day the next one.
pub fn usual_bell(time: WorldTime) -> Office {
    match time.office {
        Office::Lamplight | Office::Snuffing | Office::Watch | Office::Kindling => {
            Office::Dayspring
        }
        _ => time.next_bell().0,
    }
}

/// How long a sleep has been, as one would say it.
pub fn slept_for(days: f64) -> String {
    let quarters = (days * 96.0).round() as i64;
    match quarters {
        ..=0 => "no time at all".into(),
        1 => "a quarter of an hour".into(),
        2 => "half an hour".into(),
        3 => "three quarters of an hour".into(),
        4..=6 => "an hour".into(),
        _ => format!("{} hours", (quarters as f64 / 4.0).round() as i64),
    }
}
