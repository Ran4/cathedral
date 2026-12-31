//! Where the leaves of the Stone Gate and the River Gate hang, and where they go when they swing.
//!
//! They are shut from the Snuffing to Dayspring ([`crate::Office::gates_are_shut`]), and swing in over the passage. The
//! game draws them and moves them (`src/city/gates.rs`, whose tests compare the measures). Nobody walks round them
//! here, for they only move twice a day. So nobody has a place to stand in their way or outside them: the watch and
//! whoever is held there stand under the vault within, between the two arcs that the leaves go by. The bake of the
//! streets keeps the residents out of there too (`scripts/gate_leaves.py`).

use crate::{Vec3, nav::WALK_Y};

/// So far from the wood, for a body and some air.
pub const ROOM_M: f64 = 0.5;
/// This near the passage is by the gate, and not up on the wall beside it.
const BESIDE_M: f64 = 1.0;
/// So far out one stands before the leaves of a gate, and nowhere else.
const BEFORE_M: f64 = 12.0;

/// A gate with two leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leaves {
    /// The place of that name lies right under them when they are shut.
    pub place: &'static str,
    pub plane_x: f64,
    /// The two hinges, on both sides of the passage.
    pub hinges_z: [f64; 2],
    pub long_m: f64,
    /// Which way along X the city is.
    pub inward: f64,
    /// Where the watch stand, and those they keep: under the vault, and clear of the leaves.
    pub post: Vec3,
}

pub const LEAVES: [Leaves; 2] = [
    Leaves {
        place: "The Stone Gate",
        plane_x: 346.5,
        hinges_z: [82.5, 106.5],
        long_m: 11.92,
        inward: -1.0,
        post: Vec3::new(338.0, WALK_Y, 94.5),
    },
    Leaves {
        place: "The River Gate",
        plane_x: -353.5,
        hinges_z: [-111.0, -78.0],
        long_m: 16.42,
        inward: 1.0,
        post: Vec3::new(-346.7, WALK_Y, -94.5),
    },
];

impl Leaves {
    /// How far within the leaves `p` is, less than nothing outside.
    pub fn within(&self, p: Vec3) -> f64 {
        (p.x - self.plane_x) * self.inward
    }

    fn is_in_the_passage(&self, p: Vec3) -> bool {
        let [low, high] = self.hinges_z;
        (low - BESIDE_M..=high + BESIDE_M).contains(&p.z)
    }

    /// Whether the leaves come this near `p` when they swing, or are there when they are shut.
    pub fn sweep(&self, p: Vec3, room: f64) -> bool {
        let within = self.within(p);
        self.is_in_the_passage(p)
            && within > -room
            && self
                .hinges_z
                .iter()
                .any(|hinge| within.hypot(p.z - hinge) < self.long_m + room)
    }

    /// Whether whoever stands at `p` is shut out when the leaves are shut.
    pub fn shut_out(&self, p: Vec3) -> bool {
        self.is_in_the_passage(p) && (-BEFORE_M..=0.0).contains(&self.within(p))
    }
}

/// Whether the leaves go clear of whoever stands at `p`, and leave them in the city.
pub fn leave_room(p: Vec3) -> bool {
    LEAVES
        .iter()
        .all(|gate| !gate.sweep(p, ROOM_M) && !gate.shut_out(p))
}

/// The gate that shuts whoever is at `p` out.
pub fn shutting_out(p: Vec3) -> Option<&'static Leaves> {
    LEAVES.iter().find(|gate| gate.shut_out(p))
}

/// Where one stands who has something to do at `place`, whose own point is `at`.
pub fn post_at(place: &str, at: Vec3) -> Vec3 {
    let gate = LEAVES.iter().find(|gate| gate.place == place);
    // A small world of a test may have a gate of that name and no leaves.
    gate.filter(|gate| gate.sweep(at, ROOM_M))
        .map_or(at, |gate| gate.post)
}

/// Whether `at` is such a post.
pub fn is_post(at: Vec3) -> bool {
    LEAVES.iter().any(|gate| gate.post == at)
}
