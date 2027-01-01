//! Who works behind the public room of the Hungry Ox (`features/vardshuskvallen.md`): three cooks
//! and two who wash up in the kitchen, and three brewers in the brewhouse. Sibbe Hobbe draws the
//! ale before the casks in the room itself ([`super::ox_room`]).
//!
//! Their round still ends at the street node of the Ox, and they stand at their places as those do
//! who work in the open houses ([`super::at_work`]). The floors there lie a step over the walk
//! plane, so each place is a node of `assets/world/rooms.json`, which `scripts/hungry_ox/rooms/ways.py`
//! writes and where the two have to agree.
use super::{
    at_work::{Place, Room, place, room},
    *,
};

const KITCHEN: Room = room("The Hungry Ox", "The kitchen of The Hungry Ox");
const BREWHOUSE: Room = room("The Hungry Ox", "The brewhouse of The Hungry Ox");

/// So much the floors there lie over the walk plane (`STEP` in `scripts/hungry_ox/rooms/plan.py`).
const STEP_M: f64 = 0.12;

/// So near to the place where they stand is being there.
const BY_IT_M: f64 = 2.0;

/// They are at it from the first bell until the house shuts, as they were in the room.
const ALWAYS: &[Office] = &[
    Office::Kindling,
    Office::Dayspring,
    Office::HighWick,
    Office::Waning,
    Office::Lamplight,
    Office::Snuffing,
    Office::Watch,
];

/// `at` is how far that is along the front of the house and into it, and `looks` counts from there
/// too: 0 is into the house, and 90 along its front. So the files of the rooms have it.
const fn behind(who: &'static str, room: Room, at: [f64; 2], looks: f64) -> Place {
    let [corner, along, into] = ox_room::HOUSE;
    let x = corner[0] + along[0] * at[0] + into[0] * at[1];
    let z = corner[1] + along[1] * at[0] + into[1] * at[1];
    place(who, room, ALWAYS, [x, z], looks + 185.0).up(STEP_M)
}

/// The first is at the fire, two are at the table, one at the tub and one at the hatch. In the
/// brewhouse one is at the mash, one at the cooler and one at the copper.
pub static PLACES: [Place; 8] = [
    behind("p001m", KITCHEN, [17.72, 14.25], 90.0),
    behind("p001k", KITCHEN, [15.60, 14.90], 90.0),
    behind("p001l", KITCHEN, [17.28, 13.10], -90.0),
    behind("p001d", KITCHEN, [18.05, 16.50], 0.0),
    behind("p001c", KITCHEN, [12.50, 16.95], 0.0),
    behind("p001w", BREWHOUSE, [3.36, 1.55], -90.0),
    behind("p001v", BREWHOUSE, [2.62, 4.45], -130.0),
    behind("p001x", BREWHOUSE, [5.92, 2.05], 90.0),
];

/// Whether `who` works there, and has no seat in the room.
pub(super) fn is_behind(who: &ActorId) -> bool {
    PLACES.iter().any(|place| place.who == who.as_str())
}

/// Whether `who` works there and is at it.
pub(super) fn is_by_their_place(who: &ActorId, at: Vec3) -> bool {
    let mine = |place: &&Place| place.who == who.as_str();
    PLACES
        .iter()
        .find(mine)
        .is_some_and(|place| place.at.distance(at) <= BY_IT_M)
}
