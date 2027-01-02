//! Who works behind the public room of the Hungry Ox (`features/vardshuskvallen.md`): three cooks
//! and two who wash up in the kitchen, and three brewers in the brewhouse. Sibbe Hobbe draws the
//! ale before the casks in the room itself ([`super::ox_room`]).
//!
//! Their round still ends at the street node of the Ox, and they stand at their places as those do
//! who work in the open houses ([`super::at_work`]). The floors there lie a step over the walk
//! plane, so each place is a node of `assets/world/rooms.json`, which `scripts/hungry_ox/rooms/ways.py`
//! writes and where the two have to agree.
use super::{
    at_work::{Craft, Place, Room, place, room},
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

/// In the kitchen one is at the fire, one has the dough and one the knife, one washes up, and the last
/// stands behind the hatch. In the brewhouse one stirs the mash, one the cooler, and one is at the copper.
/// The benches are measured on the models of the rooms (`scripts/hungry_ox/rooms/the_kitchen.py` and
/// `the_brewhouse.py`): how far it is to the edge, to what the hands are at, and how high that lies.
pub static PLACES: [Place; 8] = [
    behind("p001m", KITCHEN, [17.72, 14.25], 90.0).does(Craft::Fire, [0.61, 1.05, 0.40]),
    behind("p001l", KITCHEN, [17.20, 13.30], -90.0).does(Craft::Knead, [0.26, 0.52, 0.91]),
    behind("p001k", KITCHEN, [15.66, 14.12], 90.0).does(Craft::Chop, [0.32, 0.55, 0.875]),
    behind("p001d", KITCHEN, [18.05, 16.62], 0.0).does(Craft::Scrub, [0.30, 0.50, 0.80]),
    behind("p001c", KITCHEN, [12.50, 16.95], 0.0),
    behind("p001w", BREWHOUSE, [2.154, 4.416], -45.0).does(Craft::Stir, [0.40, 0.65, 1.175]),
    behind("p001v", BREWHOUSE, [4.08, 6.68], 180.0).does(Craft::Stir, [0.36, 0.65, 0.825]),
    behind("p001x", BREWHOUSE, [3.36, 1.55], -90.0),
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
