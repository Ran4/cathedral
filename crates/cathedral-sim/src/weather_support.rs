//! Weather against the delivered city, in world metres.
//!
//! The host supplies final f32 corners (including any local lift), stable names,
//! and a coverage contract per point. Static geometry is borrowed. Rebuild on
//! any static change, including a change to the domain or its declared supports.
//! Only the small moving leaves are copied. The 2 m bins store references, no Y.
//!
//! A sky streak, a ray to the sun, cover over an ear, an entire waiting body
//! and exposure of a particular paving triangle are distinct questions. None
//! changes the weather, selects a floor, moves an actor or grants access.

mod geometry;
mod index;
mod query;
mod waiting;

#[cfg(test)]
mod tests;

use std::cell::Cell;

pub use index::{CoverIndex, prepare};
pub use waiting::{WaitingBody, WaitingCover, WaitingScratch};

pub type Xz = [f64; 2];
pub type Point = [f64; 3];

/// Closed. The final row and column also contain the far boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub lo: Xz,
    pub hi: Xz,
}

/// The required base at this XZ. A hole in an upper deck is left out of
/// its triangles. Use Hole here only if there is no required base below it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Column<S> {
    Required(S),
    Water(u32),
    Hole,
    Outside,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Receiver<S> {
    Support(S),
    Part(u32),
    Water(u32),
}

/// Independent physical roles. For example, a single sheet of cloth can
/// stop rain, provide a soffit and cast a shadow. Glass can pass light.
/// The host decides the material response, including eligibility for pools.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Roles {
    pub rain: bool,
    pub underside: bool,
    pub wet: bool,
    pub light: bool,
}

impl Roles {
    pub const TOP: Self = Self {
        rain: true,
        underside: false,
        wet: true,
        light: true,
    };
    pub const SOFFIT: Self = Self {
        rain: false,
        underside: true,
        wet: false,
        light: true,
    };
    pub const SHEET: Self = Self {
        underside: true,
        ..Self::TOP
    };
    pub const WALL: Self = Self {
        wet: false,
        ..Self::TOP
    };
}

/// Triangle number is its index in the source. Corners refer to that source's
/// vertex list. Edges follow corners 0→1, 1→2, 2→0. Name real boundaries only.
/// Assign Support only to up-facing bearing triangles. Give the sides and
/// underside of a thick deck their own Part receiver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle<S> {
    pub corners: [u32; 3],
    pub receiver: Receiver<S>,
    pub patch: u32,
    pub material: u32,
    pub roles: Roles,
    pub edges: [Option<u32>; 3],
}

/// One spatially compact part of a building or fixture. A source number must
/// be unique across the street, fixed parts and moving slots in this revision.
/// Multiple parts may have the same owning Receiver.
#[derive(Clone, Copy, Debug)]
pub struct Mesh<'a, S> {
    pub source: u32,
    pub vertices: &'a [[f32; 3]],
    pub triangles: &'a [Triangle<S>],
}

/// The envelope must contain every pose, including a leaf swung into a room.
/// An absent leaf has an explicitly empty mesh with its own source number.
#[derive(Clone, Copy, Debug)]
pub struct Opening<'a, S> {
    pub envelope: Bounds,
    pub initial: Mesh<'a, S>,
}

/// A thin host adapter to the already indexed street. Map the original
/// triangle's support, patch and corner indices and supply its weather roles.
/// Use the street's point_on result (triangle, world_y) and forward visit_bounds
/// unchanged. The callback receives each candidate once, including edge ties.
/// No second copy of the street mesh or its triangle index is needed.
pub trait Street<S> {
    fn vertices(&self) -> &[[f32; 3]];
    fn triangle_count(&self) -> usize;
    fn triangle(&self, id: u32) -> Option<Triangle<S>>;
    fn point_on(&self, support: S, xz: Xz) -> Option<(u32, f64)>;
    fn visit_bounds(&self, support: S, lo: Xz, hi: Xz, visit: &mut dyn FnMut(u32));
}

pub struct CoverInput<'a, S> {
    pub revision: u64,
    pub bounds: Bounds,
    /// Stable ids for all bearing levels, including stairs and upper decks.
    pub supports: &'a [S],
    pub street: Option<(u32, &'a dyn Street<S>)>,
    pub fixed: &'a [Mesh<'a, S>],
    pub openings: &'a [Opening<'a, S>],
    /// Local lookup supplied by the owner of the finished domain.
    pub column: &'a dyn Fn(Xz) -> Column<S>,
}

/// Short-lived view for one reader. A generation starts at zero and changes
/// on each successful batch of moving leaves. Make a new frame after updating.
/// Counters are local to the reader. The shared index stays immutable in use.
pub struct Frame<'a, S> {
    input: &'a CoverInput<'a, S>,
    generation: u64,
    cost: Cell<QueryCost>,
}

impl<'a, S> Frame<'a, S> {
    pub fn new(input: &'a CoverInput<'a, S>, generation: u64) -> Self {
        Self {
            input,
            generation,
            cost: Cell::default(),
        }
    }

    /// Totals since construction or the last read. A frame needs no heap.
    pub fn take_cost(&self) -> QueryCost {
        self.cost.take()
    }

    fn count(&self, add: impl FnOnce(&mut QueryCost)) {
        let mut cost = self.cost.get();
        add(&mut cost);
        self.cost.set(cost);
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct QueryCost {
    pub columns: u64,
    pub segments: u64,
    pub cells: u64,
    pub references: u64,
    pub groups: u64,
    pub street_points: u64,
    pub street_bounds: u64,
    /// Includes every street candidate handed to this module. Work internal
    /// to the street's point lookup is accounted for by its owner.
    pub triangles: u64,
    pub projected: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BuildStats {
    pub cells: usize,
    pub references: usize,
    pub groups: usize,
    pub max_cell_groups: usize,
    pub street_triangles: usize,
    pub fixed_triangles: usize,
    pub moving_triangles: usize,
    /// Allocated vector buffers, excluding borrowed geometry and allocator
    /// overhead. Includes the current leaf buffers.
    pub buffer_bytes: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UpdateStats {
    pub generation: u64,
    pub changed: usize,
    pub triangles: usize,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FaceId {
    pub source: u32,
    pub triangle: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit<S> {
    pub face: FaceId,
    pub patch: u32,
    pub receiver: Receiver<S>,
    pub material: u32,
    pub roles: Roles,
    pub point: Point,
    /// Unit geometric normal from the delivered winding.
    pub normal: Point,
    /// Parameter in [0,1] on a directed segment, zero for a column sample.
    pub t: f64,
    pub edge: Option<u32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Sky,
    /// Begin on this named drainage edge. Ignore its own contact at t=0
    /// only. A lower roof of the same building can still catch the drop.
    Eave {
        source: u32,
        edge: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub from: Point,
    pub to: Point,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fall<S> {
    Occluded(Hit<S>),
    Hit(Hit<S>),
    Clear,
    Hole,
    Outside,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ray {
    Rain,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact<S> {
    pub support: S,
    /// The actual contact from the movement owner. Its XZ can differ from
    /// the body centre, for instance on the nose of a stair.
    pub point: Point,
}

/// When the movement owner supplies a bearing face and height in place of
/// a contact XZ, identify only that face. A box top can span two triangles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BearingFace {
    Triangle(FaceId),
    SolidTop { source: u32, patch: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearing<S> {
    pub support: S,
    pub face: BearingFace,
    /// Bounds as evaluated by the movement owner, including its own skin.
    pub footprint: Bounds,
    pub ground_y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe<S> {
    pub point: Point,
    /// None means explicitly airborne.
    pub contact: Option<Contact<S>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover<S> {
    pub column: Column<S>,
    pub contact: Option<Hit<S>>,
    /// Nearest physical ceiling above the probe.
    pub underside: Option<Hit<S>>,
    /// Outermost rain-stopping face above the probe.
    pub rain: Option<Hit<S>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wet<S> {
    pub surface: Hit<S>,
    /// None means exposed to vertical rain. Wetness and retained water are
    /// time-dependent and remain with the host.
    pub blocker: Option<Hit<S>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    BadBounds,
    Capacity,
    DuplicateSource,
    DuplicateSupport,
    UnknownSupport,
    InvalidTriangle,
    InvalidIndex,
    InvalidPoint,
    InvalidSegment,
    MissingBase,
    MissingContact,
    WrongContact,
    ConflictingFaces,
    UnknownOpening,
    OutsideEnvelope,
    InvalidEave,
    StaleRevision,
    StaleGeneration,
    ScratchFull,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverFault<S> {
    pub kind: Fault,
    pub revision: u64,
    pub source: Option<u32>,
    pub triangle: Option<u32>,
    pub other: Option<FaceId>,
    pub support: Option<S>,
    pub xz: Option<Xz>,
}

impl<S> CoverFault<S> {
    fn new(revision: u64, kind: Fault) -> Self {
        Self {
            kind,
            revision,
            source: None,
            triangle: None,
            other: None,
            support: None,
            xz: None,
        }
    }
    fn at(mut self, xz: Xz) -> Self {
        self.xz = Some(xz);
        self
    }
    fn on(mut self, support: S) -> Self {
        self.support = Some(support);
        self
    }
    fn source(mut self, source: u32) -> Self {
        self.source = Some(source);
        self
    }
    fn face(mut self, id: FaceId) -> Self {
        self.source = Some(id.source);
        self.triangle = Some(id.triangle);
        self
    }
}

impl<S: std::fmt::Debug> std::fmt::Display for CoverFault<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "weather support {:?}", self)
    }
}

impl<S: std::fmt::Debug> std::error::Error for CoverFault<S> {}
