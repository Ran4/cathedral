//! Serle wharves. The timber, the dry forecourt and the river are distinct.
//!
//! 1. `plan` owns the wood rings, the notched shoreline and the openings.
//!    `QuayPlan::with_input` lends them to the host for its ONE street build.
//!    Walk the selected `Landing::shore` chains along increasing Z as part
//!    of the dry outer ring. The host supplies the rest of that ring, the
//!    ground profiles, and the gate approach on the same street support.
//! 2. Assign exposed intervals from `QuayPlan::sides` in the host ledger.
//!    `fit` checks these assignments and the two directions of each crossing
//!    against the delivered mesh. It returns material batches, physical
//!    volumes and the original local fixtures. Do not retain the old floor
//!    under the river, draw a second deck or register an extra walking lid.
//!
//! 3. `Bed` adds the river bed and the open shore on either side to the
//!    same build. Without it a fall from the wharf has no end.
//! 4. `Serle` does all of this on its own, for a city whose streets are not
//!    yet one surface with the wharves. Its river goes on through the country
//!    beyond the plan, which is drawn but not walked on.
//!
//! There is no update system. A wet column is neither a solid nor a rule
//! for resolving a fall. The player solver owns movement and actual contact.

// The tests measure much more than the city draws: every fixture, owner and count.
#![cfg_attr(not(test), allow(dead_code, unused_imports))]

mod bed;
mod fit;
mod layout;
mod mesh;
mod outland;
mod serle;
mod structure;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use cathedral_sim::street_surface::{
    Boundary, EdgeKind, EdgeRef, EdgeSlot, Link, LinkId, Pad, Patch, Profile, StreetInput,
    StreetSurface, SupportId, Xz,
};

use super::MeshData;

pub(crate) use bed::{Bed, BedKeys};
pub(crate) use fit::{Side, SurfaceView, fit};
pub(crate) use layout::{Landing, QuayPlan, plan};
pub(super) use mesh::Batches;
#[allow(unused_imports)] // For the land beyond the city in the private host.
pub(super) use outland::is_river_country;
pub(crate) use serle::Serle;
pub(crate) use structure::{Anchor, Fixture, Footprint, Lid, Solid};

/// One member of a permanent group, never the offset in the set selected
/// for a particular build. 11 uses the gap towards 10, without a join to 10.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Reach {
    OneTwo,
    ThreeFour,
    FiveSix,
    SevenEight,
    NineTen,
    Eleven,
}

impl Reach {
    pub const ALL: [Self; 6] = [
        Self::OneTwo,
        Self::ThreeFour,
        Self::FiveSix,
        Self::SevenEight,
        Self::NineTen,
        Self::Eleven,
    ];

    pub fn decks(self) -> &'static [u8] {
        match self {
            Self::OneTwo => &[1, 2],
            Self::ThreeFour => &[3, 4],
            Self::FiveSix => &[5, 6],
            Self::SevenEight => &[7, 8],
            Self::NineTen => &[9, 10],
            Self::Eleven => &[11],
        }
    }

    pub fn landing_z(self) -> f64 {
        let n = self.decks()[0];
        deck_z(n) + if n == 11 { 19. } else { -19. }
    }
}

/// The box centres were f32 in build_ground_context. Start with those
/// actual XZ, not a second nearly coincident set of decimal corners.
const DECK_X: f64 = -419.6_f32 as f64;
const SHED_X: f64 = -397.6_f32 as f64;
const BANK_X: f64 = -402.5;
const HALF: f64 = 2.;
const FREEBOARD: f64 = 0.330;
const THICKNESS: f64 = 0.350;

fn deck_z(n: u8) -> f64 {
    66.5 - (f64::from(n) - 1.) * 38.
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub min: Xz,
    pub max: Xz,
}

impl Rect {
    fn corners(self) -> [Xz; 4] {
        let [x, z] = self.min;
        let [u, v] = self.max;
        [[x, z], [u, z], [u, v], [x, v]]
    }

    fn rounded(self) -> Self {
        let round = |v: f64| f64::from(v as f32);
        Self {
            min: self.min.map(round),
            max: self.max.map(round),
        }
    }

    fn valid(self) -> bool {
        (0..2).all(|k| {
            let (a, b) = (self.min[k] as f32, self.max[k] as f32);
            a.is_finite() && b.is_finite() && a < b
        })
    }

    fn inside(self, outer: Rect) -> bool {
        (0..2).all(|k| outer.min[k] < self.min[k] && self.max[k] < outer.max[k])
    }

    fn covers(self, p: Xz) -> bool {
        (0..2).all(|k| self.min[k] <= p[k] && p[k] <= self.max[k])
    }

    fn intersects(self, b: Self) -> bool {
        (0..2).all(|k| self.min[k] < b.max[k] && b.min[k] < self.max[k])
    }

    fn area(self) -> f64 {
        (self.max[0] - self.min[0]) * (self.max[1] - self.min[1])
    }
}

/// The reference plane can continue underneath a slab. Check the actual
/// first obstruction before treating its height as an exposed water hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WaterRef {
    pub bounds: Rect,
    pub world_y: f64,
}

impl WaterRef {
    pub const SERLE: Self = Self {
        bounds: Rect {
            // To the ends of the old floor. The country beyond has its own.
            min: [-483., -521.5],
            max: [BANK_X, 455.],
        },
        world_y: 0.025,
    };

    pub fn at(self, xz: Xz) -> Option<f32> {
        self.bounds
            .rounded()
            .covers(xz)
            .then_some(self.world_y as f32)
    }

    pub fn deck_y(self) -> f64 {
        self.world_y + FREEBOARD
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Platform {
    Deck(u8),
    Cross(Reach),
    Arm(Reach),
}

/// Stable local names to map into the host's separate ID tables.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Border {
    Neck(u8),
    Elbow(Reach),
    Rim(Platform, u8),
    /// The side of a deck that meets the riverward wall of its shed.
    Berth(u8),
    Bank(Reach, u8),
    /// Three straight faces on dry land: the end at low Z, the back and
    /// the end at high Z. The host may give each to another dry patch.
    Shed(u8, u8),
}

/// A small rectangular opening may divide a slab into several disjoint
/// physical boxes. The T1B top is still a single patch with real holes.
/// Identify each box by the two cuts starting its X strip and Z run.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Panel {
    /// None is the original riverward end. Otherwise (hole boundary, far end).
    pub start_x: Option<(u32, bool)>,
    /// None is the original low-Z end, otherwise the preceding hole.
    pub after_z: Option<u32>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Part {
    Slab(Platform, Panel),
    Beam(Platform, u8),
    Pile(Platform, u8, u8),
    Abutment(Reach),
    Bank(Reach, u8),
    Shed(u8),
    Post(u8, u8),
    CraneBase(u8),
    Mast(u8),
    Arm(u8),
    Chain(u8),
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct SolidId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LandingKeys {
    pub reach: Reach,
    pub wood: SupportId,
    pub land: SupportId,
    pub wood_edge: u32,
    pub land_edge: u32,
    pub ashore: LinkId,
    pub aboard: LinkId,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Opening {
    pub platform: Platform,
    pub boundary: u32,
    pub bounds: Rect,
}

pub(crate) struct QuayInput<'a> {
    pub water: WaterRef,
    /// Lower end of the piers and revetments. Never a riverbed collider.
    pub footing_y: f32,
    pub landings: &'a [LandingKeys],
    pub openings: &'a [Opening],
    pub spacing_m: f64,
    pub patch_id: &'a dyn Fn(Platform) -> Option<u32>,
    pub edge_id: &'a dyn Fn(Border) -> Option<u32>,
    pub solid_id: &'a dyn Fn(Part) -> Option<SolidId>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stats {
    pub wood_m2: f64,
    pub rim_m: f64,
    pub top_triangles: usize,
    pub underside_triangles: usize,
    pub side_intervals: usize,
    /// Each matched interval counted once, with both permissions checked.
    pub landing_intervals: usize,
    pub solid_count: usize,
    pub vertices: usize,
    pub indices: usize,
    pub groups: usize,
    pub mesh_bytes: usize,
    pub buffer_bytes: usize,
}

pub(crate) struct QuayFit {
    pub water: WaterRef,
    pub solids: Vec<Solid>,
    pub fixtures: Vec<Fixture>,
    pub(super) batches: Batches,
    pub stats: Stats,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum QuayFault {
    InvalidInput,
    InvalidLanding(Reach),
    InvalidOpening(u32),
    BlockedOpening {
        boundary: u32,
        part: Part,
    },
    MissingPatch(Platform),
    MissingBorder(Border),
    MissingSolid(Part),
    DuplicatePatch(u32),
    DuplicateBoundary(u32),
    DuplicateLink(LinkId),
    DuplicateSolid(SolidId),
    MissingChain {
        support: SupportId,
        boundary: u32,
    },
    WrongChain {
        support: SupportId,
        boundary: u32,
        segment: u32,
        at: f64,
    },
    InvalidSlot(EdgeSlot),
    DuplicateSide(EdgeSlot),
    MissingSide(EdgeSlot),
    UnknownSide(EdgeSlot),
    WrongOwner {
        slot: EdgeSlot,
        expected: SolidId,
        actual: SolidId,
    },
    NoHandoff {
        slot: EdgeSlot,
        link: LinkId,
    },
    Height {
        support: SupportId,
        patch: u32,
        expected: f32,
        point: [f32; 3],
    },
    Footprint {
        support: SupportId,
        patch: u32,
        missing_m2: f64,
    },
    UnexpectedPatch {
        support: SupportId,
        patch: u32,
    },
    LandInWater {
        support: SupportId,
        patch: u32,
        triangle: u32,
        reach: Reach,
    },
    Obstruction(Part),
    UnsupportedFixture {
        anchor: Anchor,
        support: SupportId,
        xz: Xz,
    },
    Capacity,
}

impl std::fmt::Display for QuayFault {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "quay ground: {self:?}")
    }
}

impl std::error::Error for QuayFault {}
