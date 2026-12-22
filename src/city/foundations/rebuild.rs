//! Houses whose drawn facade or plot cannot take the slope of proposal A, and
//! the change agreed for each. These are exceptions by name. They never widen
//! a common limit, and a house that is not listed gets none of them. The
//! street builder and the town must read this same list. The facade builder
//! needs none: `footings` follows the ground and gives the same windows.

use super::{Xz, geometry::*};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// No ground-floor window at this station on the original edge.
    NoWindow { edge: usize, along: f64 },
    /// Plain stone that the ground may stand this high against. The windows it
    /// comes too near are walled up, and nobody walks under the jetty here.
    StoneWall { edge: usize, ground: f64 },
    /// The street door starts this much further down. Its head stays.
    TallDoor(f32),
    /// An exposed cellar storey, no taller than this.
    Cellar(f64),
    /// Sunk paving around one corner of the house.
    Drain {
        corner: usize,
        depth: f64,
        reach: f64,
    },
}

/// named_gaunt_house, named_glaziers_guild and named_saint_marens have no change
/// here. They stand whole with the hill against their back walls, over the
/// limit for ground on a wall, so the seating still lists them as refused.
const FOR_A: &[(&str, &[Change])] = &[
    ("named_bonded_warehouse", &[Change::TallDoor(0.55)]),
    ("named_gaunt_salt_1", &[Change::Cellar(2.16)]),
    (
        "omb_f0190",
        &[
            Change::NoWindow {
                edge: 2,
                along: 3.5,
            },
            Change::Drain {
                corner: 2,
                depth: 0.09,
                reach: 3.,
            },
        ],
    ),
    (
        "omb_i0036",
        &[
            Change::StoneWall {
                edge: 2,
                ground: 1.5,
            },
            Change::StoneWall {
                edge: 3,
                ground: 1.5,
            },
        ],
    ),
    (
        "omb_i0124",
        &[Change::Drain {
            corner: 3,
            depth: 0.03,
            reach: 3.,
        }],
    ),
    (
        "omb_i0169",
        &[
            Change::NoWindow {
                edge: 1,
                along: 8.3,
            },
            Change::Drain {
                corner: 2,
                depth: 0.09,
                reach: 5.,
            },
        ],
    ),
];

pub fn changes(building: &str) -> &'static [Change] {
    let entry = FOR_A.iter().find(|entry| entry.0 == building);
    entry.map_or(&[], |entry| entry.1)
}

/// Deepest at the corner of the wall and gone at the full reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drain {
    pub corner: Xz,
    pub depth: f64,
    pub reach: f64,
}

impl Drain {
    pub fn new(polygon: &[[f32; 2]], change: Change) -> Option<Self> {
        let Change::Drain {
            corner,
            depth,
            reach,
        } = change
        else {
            return None;
        };
        Some(Self {
            corner: polygon.get(corner)?.map(f64::from),
            depth,
            reach,
        })
    }

    /// To subtract from the ground before any landing is laid.
    pub fn at(&self, p: Xz) -> f64 {
        self.depth * (1. - len(sub(p, self.corner)) / self.reach).max(0.)
    }
}
