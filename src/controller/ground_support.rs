//! One body solve, after the tether, before clipping the controller's velocity.
//!
//! The position is always the player's centre. A street point, the highest
//! reachable part of the footprint and a ceiling are three different queries.
//! The caller owns pose history, flight, jump buffering, input and rendering.
//! Pass only solids in this scene: remove a replaced ground slab at integration,
//! and never apply the old Cut height correction on top of a solved street.

use super::{
    COLLISION_SKIN, CollisionContacts, CollisionWorld, MAX_DEPENETRATION_STEPS, MAX_SLIDE_PLANES,
    MovementResult, PLAYER_HALF_SIZE, STEP_UP_M, SWEEP_EPSILON, SolidBox, SolidConvexPrism,
    depenetrate, sweep_point_box, sweep_point_prism,
};
use bevy::math::{DVec2, Vec2, Vec3, Vec3Swizzles};
use cathedral_sim::street_surface::{EdgeKind, EdgeSlot, LinkId, StreetSurface, SupportId};

mod geometry;
mod motion;
mod probe;
mod solids;
mod trace;
mod volume;
use geometry::{Band, Interval, Panel, Piece};
pub(super) use motion::solve;
pub(super) use probe::{Column, Location, Standing, bearing, clearance, column, locate, probe};
pub(super) use volume::{Below, Cap};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod volume_tests;

fn expansion() -> Vec3 {
    PLAYER_HALF_SIZE + Vec3::splat(COLLISION_SKIN)
}

/// Host keys survive reordering. Collider slots and triangle numbers do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SolidId(pub u32);

// Wall fitting carries the very same host key in a wider field.
impl From<SolidId> for u64 {
    fn from(id: SolidId) -> Self {
        u64::from(id.0)
    }
}

impl TryFrom<u64> for SolidId {
    type Error = std::num::TryFromIntError;

    fn try_from(id: u64) -> Result<Self, Self::Error> {
        u32::try_from(id).map(Self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Collider {
    Box(usize),
    Prism(usize),
    Active(usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Owner {
    pub id: SolidId,
    /// None for a wall, door or underside with no walkable top.
    pub support: Option<SupportId>,
}

/// Directed part of a physical opening. The source is to the right of a -> b
/// in the (X,Z) chart, as on an upward-facing exported triangle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Passage {
    pub id: LinkId,
    pub from: SupportId,
    pub to: SupportId,
    pub kind: EdgeKind,
    pub a: Vec2,
    pub b: Vec2,
}

#[derive(Debug)]
pub(super) struct Bindings {
    stamp: Stamp,
    street: Street,
    index: geometry::Index,
    owners: std::collections::BTreeMap<Collider, Owner>,
    below: Vec<Below>,
    caps: volume::Caps,
    /// Additional joins to existing solid landings or flights.
    passages: Vec<Passage>,
    passage_index: geometry::Index,
}

/// Detect a world rebuild, even if the replacement has the same counts.
/// The immutable slices themselves remain with the host.
#[derive(Debug, PartialEq, Eq)]
struct Stamp([(usize, usize); 4]);

impl Stamp {
    fn new(street: &StreetSurface, world: &CollisionWorld) -> Self {
        fn slice<T>(data: &[T]) -> (usize, usize) {
            (data.as_ptr() as usize, data.len())
        }
        Self([
            slice(&world.boxes),
            slice(&world.convex_prisms),
            slice(street.vertices()),
            slice(street.triangles()),
        ])
    }
}

impl Bindings {
    pub fn bind(&mut self, collider: Collider, owner: Owner) -> Result<(), Fault> {
        if match collider {
            Collider::Box(i) => i >= self.stamp.0[0].1,
            Collider::Prism(i) => i >= self.stamp.0[1].1,
            Collider::Active(_) => false,
        } {
            return Err(Fault::UnknownCollider(collider));
        }
        if self.owners.contains_key(&collider) {
            return Err(Fault::DuplicateBinding(collider));
        }
        self.owners.insert(collider, owner);
        Ok(())
    }

    /// The caller refreshes these in the same order as the active boxes.
    pub fn clear_active(&mut self) {
        self.owners.split_off(&Collider::Active(0));
    }

    /// Replace the solid connections together, leaving mesh links untouched.
    pub fn connect(&mut self, passages: &[Passage]) -> Result<(), Fault> {
        for p in passages {
            if !p.a.is_finite()
                || !p.b.is_finite()
                || p.a == p.b
                || p.from == p.to
                || !matches!(
                    p.kind,
                    EdgeKind::Ramp | EdgeKind::Threshold | EdgeKind::Stair
                )
            {
                return Err(Fault::InvalidLink(p.id));
            }
        }
        self.passages = passages.to_vec();
        self.passage_index = geometry::Index::build(passages.iter().map(|p| geometry::Bounds {
            lo: p.a.min(p.b).as_dvec2(),
            hi: p.a.max(p.b).as_dvec2(),
        }));
        Ok(())
    }
}

/// No second street mesh. The borrowed triangulation supplies every vertex.
#[derive(Debug, Default)]
struct Street {
    ramp: Vec<bool>,
    patches: Vec<SupportId>,
    exits: std::collections::BTreeMap<u32, Vec<geometry::Exit>>,
    index: geometry::Index,
}

pub(super) struct Scene<'a> {
    pub street: &'a StreetSurface,
    pub world: &'a CollisionWorld,
    pub active: &'a [SolidBox],
    pub bindings: &'a Bindings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Face {
    Triangle(u32),
    SolidTop(SolidId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Footing {
    pub support: SupportId,
    pub bearing: Face,
    pub via: Option<LinkId>,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Mode {
    Walk(Footing),
    Jump(SupportId),
    Fall(Option<SupportId>),
    Fly,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Motion {
    pub at: Vec3,
    /// The displacement after any custody tether, including this tick's gravity.
    pub delta: Vec3,
    pub mode: Mode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Surface(u32),
    Edge(EdgeSlot),
    Solid(Collider, Option<SolidId>),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Contact {
    pub time: f32,
    pub normal: Vec3,
    pub source: Source,
}

#[derive(Debug)]
pub(super) struct Outcome {
    pub movement: MovementResult,
    pub footing: Option<Footing>,
    /// First obstruction of the chosen movement, excluding continuous support.
    pub hit: Option<Contact>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    NonFinite,
    InvalidTriangle(u32),
    InvalidEdge(EdgeSlot),
    InvalidLink(LinkId),
    DuplicateBinding(Collider),
    UnknownCollider(Collider),
    InvalidCap(Collider),
    UnknownUnderside(u32),
    MissingSupport,
    WrongSupport {
        expected: SupportId,
        found: SupportId,
    },
    BlockedInterval(Source),
    StaleWorld,
    UnboundTop(Collider),
    UnknownFooting(Face),
    Ambiguous(SupportId, SupportId),
    Occupied(Source),
}

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Stats {
    pub candidate_triangles: usize,
    pub face_pieces: usize,
    /// Narrow-phase calls, including each clipped part of a wall.
    pub solid_sweeps: usize,
    pub travel_intervals: usize,
    pub max_grade: f64,
    pub street_over_012: bool,
    pub ramp_over_016: bool,
}

/// Reused per player. No per-request copy of the street or CollisionWorld.
#[derive(Default)]
pub(super) struct Scratch {
    pub stats: Stats,
    panels: Vec<u32>,
    slots: Vec<u32>,
    solids: Vec<Collider>,
    bands: Vec<Band>,
    stationary: Vec<probe::Span>,
    pieces: Vec<Piece>,
    events: Vec<f64>,
    joins: Vec<trace::Join>,
    stops: Vec<trace::Stop>,
}
