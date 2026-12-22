//! A single indexed mesh for street stone, simulation queries and support tests.
//!
//! The host supplies disjoint patches with explicit shared boundaries. All planning
//! uses horizontal [x, z] in metres. Only the delivered corners use [x, y, z] and
//! f32. No height in this module identifies a layer or decides who may step up.
//! A query uses exactly one named support and the delivered corners widened to f64.

mod approach;
mod build;
mod cdt;
pub mod city;
mod fill;
mod geometry;
mod margin;
mod ramp;
mod sweep;
mod topology;

#[cfg(test)]
mod tests;

pub use margin::{Margin, Platform};
pub use ramp::CutRamp;

use std::collections::BTreeMap;
use std::fmt;

pub type Xz = [f64; 2];

/// Stable host-assigned key. Never persist a triangle number in its place.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SupportId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LinkId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EdgeRef {
    pub id: u32,
    pub reverse: bool,
}

impl EdgeRef {
    pub const fn forward(id: u32) -> Self {
        Self { id, reverse: false }
    }

    pub const fn reversed(id: u32) -> Self {
        Self { id, reverse: true }
    }
}

/// Interior is generated. A Seam is listed by exactly two adjacent patches
/// on the same support. Other kinds describe exposed, singly owned edges.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EdgeKind {
    Interior,
    Seam,
    Limit,
    Wall,
    Hole,
    Water,
    Threshold,
    Stair,
    Ramp,
    Drop,
}

#[derive(Clone, Copy, Debug)]
pub struct Boundary<'a> {
    pub id: u32,
    /// Ordered polyline. A closed polyline repeats the first point at the end.
    pub xz: &'a [Xz],
    pub kind: EdgeKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub xz: Xz,
    pub half_width_m: f64,
    /// Additional height on the centreline, tapering to zero at either edge.
    /// Use zero at a plain junction. A 1.2% crown on a 4.25 m half is 0.051 m.
    pub crown_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Profile<'a> {
    Ground,
    /// Local offset above the varying ground (for example the Cut margin).
    Offset {
        rise_m: f64,
    },
    /// Offset above H interpolated along a horizontal axis. Bound the patch
    /// by its two end sections and its sides. Each open end needs a Link.
    Ramp {
        from: Xz,
        to: Xz,
        from_m: f64,
        to_m: f64,
    },
    Street {
        centre: &'a [Station],
    },
    /// Ground raised by a margin, which comes down to the street at its feet.
    Raised {
        margin: &'a Margin,
    },
    /// A ramp cut into a margin, straight up from the street at `from` to
    /// whatever height the margin has at `to`. Use the same margin on both
    /// sides of the open end, so that they agree also where another opening
    /// lowers it. Bound the patch like a Ramp.
    Climb {
        from: Xz,
        to: Xz,
        margin: &'a Margin,
    },
    /// An independent absolute surface, e.g. a deck outside the ground domain.
    Level {
        world_y: f64,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Patch<'a> {
    pub id: u32,
    pub support: SupportId,
    /// Each ring must close exactly. Shared edges use opposite references.
    pub outer: &'a [EdgeRef],
    pub holes: &'a [&'a [EdgeRef]],
    pub profile: Profile<'a>,
    /// Local upper bound on spacing along the two sweep coordinates.
    pub spacing_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Pad<'a> {
    pub id: u32,
    pub support: SupportId,
    /// Closed implicitly. The polygon and its edges have one fixed height.
    pub xz: &'a [Xz],
    pub world_y: f64,
    /// Permitted distance outside the polygon for blending back to the profile.
    pub blend_m: f64,
}

/// Explicit, local alternatives to the ordinary pad blend. Both use the same
/// matched cuts. Neither changes the input polygon, its level or its reach.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Approach {
    /// Keep the bounded part of the terrain rise along the approach.
    G2,
    /// Fade that contribution to zero on arrival at the level core.
    G2t,
}

/// A directed permission between two coincident XZ polylines. The two
/// references run in matching order. A return trip needs its own Link.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Link {
    pub id: LinkId,
    pub from: SupportId,
    pub from_edge: EdgeRef,
    pub to: SupportId,
    pub to_edge: EdgeRef,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StreetInput<'a> {
    pub patches: &'a [Patch<'a>],
    pub edges: &'a [Boundary<'a>],
    pub pads: &'a [Pad<'a>],
    pub links: &'a [Link],
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EdgeSlot {
    pub triangle: u32,
    /// From corners[edge] to corners[(edge + 1) % 3].
    pub edge: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TriangleEdge {
    pub kind: EdgeKind,
    pub boundary: Option<u32>,
    /// Geometric partner, including the closed direction of a one-way link.
    pub other: Option<EdgeSlot>,
    /// Outgoing permission only. The caller still checks the moving volume.
    pub link: Option<LinkId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Triangle {
    /// Upward winding in XYZ. Indices into StreetSurface::vertices().
    pub corners: [u32; 3],
    pub support: SupportId,
    pub patch: u32,
    pub edges: [TriangleEdge; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundaryPart {
    /// Index into the original polyline and increasing fractions on that segment.
    pub segment: u32,
    pub t0: f64,
    pub t1: f64,
    /// Incident slots in the order of the boundary, and opposite to it.
    pub forward: Option<EdgeSlot>,
    pub reverse: Option<EdgeSlot>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryChain {
    pub id: u32,
    pub support: SupportId,
    pub kind: EdgeKind,
    /// Part i runs from corners[i] to corners[i + 1] in input order.
    pub corners: Vec<u32>,
    pub parts: Vec<BoundaryPart>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceHit {
    pub support: SupportId,
    pub triangle: u32,
    pub world_y: f64,
    /// [dy/dx, dy/dz] of the final triangle.
    pub gradient: [f64; 2],
}

impl SurfaceHit {
    pub fn normal(self) -> [f64; 3] {
        let [x, z] = self.gradient;
        let length = (1.0 + x * x + z * z).sqrt();
        [-x / length, 1.0 / length, -z / length]
    }
}

/// Counts for the host's coordinated cost measurements.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BuildStats {
    pub patches: usize,
    pub height_samples: usize,
    pub columns: usize,
    pub vertices: usize,
    pub triangles: usize,
    pub boundary_parts: usize,
    pub index_cells: usize,
    pub index_entries: usize,
    pub max_cell_triangles: usize,
    /// Allocated vector buffers, excluding map nodes and allocator overhead.
    pub buffer_bytes: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    DuplicateId,
    UnknownBoundary,
    InvalidBoundary,
    OpenRing,
    InvalidRing,
    InvalidHole,
    InvalidProfile,
    InvalidPad,
    ConflictingHeight,
    MissingHeight,
    NonFinite,
    PrecisionLoss,
    InvalidSpacing,
    Overlap,
    UnsharedEdge,
    InvalidLink,
    Capacity,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceError {
    pub kind: ErrorKind,
    pub support: Option<SupportId>,
    pub patch: Option<u32>,
    pub boundary: Option<u32>,
    pub pad: Option<u32>,
    pub link: Option<LinkId>,
    pub xz: Option<Xz>,
}

impl fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "street surface: {self:?}")
    }
}

impl std::error::Error for SurfaceError {}

#[derive(Debug, Default)]
pub struct StreetSurface {
    vertices: Vec<[f32; 3]>,
    triangles: Vec<Triangle>,
    boundaries: BTreeMap<(SupportId, u32), BoundaryChain>,
    links: Vec<Link>,
    index: geometry::Index,
    stats: BuildStats,
}

impl StreetSurface {
    pub fn build(
        input: &StreetInput<'_>,
        height: impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<Self, SurfaceError> {
        build::build(input, height, approach::Selection::Standard)
    }

    /// Build large ground from many patches. The heights are those of
    /// `build`. Only the division into triangles differs: each named boundary
    /// is divided once for both owners, and the interior follows one raster of
    /// the world. Spacing is refined to half the blend around a pad.
    /// A pad corner within 0.04 mm of a boundary is a corner of it.
    pub fn build_even(
        input: &StreetInput<'_>,
        height: impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<Self, SurfaceError> {
        build::build(input, height, approach::Selection::Even { gentle: false })
    }

    /// As `build_even`, but the blend of a pad takes the step at the nearest
    /// point of its edge, not the difference at the point itself. On an even
    /// slope s with a step h at the edge the ground beside the pad is then no
    /// steeper than s + h / blend, against 2 s + h / blend. Two blends may
    /// overlap. The surface still meets each pad at its own height. Spacing is
    /// refined to a third of the blend.
    ///
    /// `height` is also asked at the edges of the pads.
    pub fn build_gentle(
        input: &StreetInput<'_>,
        height: impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<Self, SurfaceError> {
        build::build(input, height, approach::Selection::Even { gentle: true })
    }

    /// Compare one isolated approach, identified by both keys. Set its
    /// permitted reach on the input pad. A zero reach keeps the ordinary
    /// surface. The blend can cross material seams and meet the straight
    /// wall backing the pad. It must clear other pads and their blends,
    /// exposed openings, wall returns and unrelated limits on that support.
    /// A missing key or a non-isolated approach returns InvalidPad. Existing
    /// input errors (including globally duplicate pad IDs) retain their kinds.
    /// The reach limits changed corner heights. Interpolation on incident
    /// triangles and contacts under a wide body can extend beyond that reach.
    /// Triangle and corner indices are local to the resulting build.
    pub fn build_with_approach(
        input: &StreetInput<'_>,
        height: impl Fn(Xz) -> Option<[f64; 3]>,
        support: SupportId,
        pad_id: u32,
        approach: Approach,
    ) -> Result<Self, SurfaceError> {
        build::build(
            input,
            height,
            approach::Selection::One(support, pad_id, approach),
        )
    }

    pub fn vertices(&self) -> &[[f32; 3]] {
        &self.vertices
    }

    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }

    pub fn boundary(&self, support: SupportId, id: u32) -> Option<&BoundaryChain> {
        self.boundaries.get(&(support, id))
    }

    pub fn boundaries(&self) -> impl ExactSizeIterator<Item = &BoundaryChain> {
        self.boundaries.values()
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    pub fn link(&self, id: LinkId) -> Option<&Link> {
        self.links
            .binary_search_by_key(&id, |item| item.id)
            .ok()
            .map(|i| &self.links[i])
    }

    pub fn edge(&self, slot: EdgeSlot) -> Option<&TriangleEdge> {
        self.triangles
            .get(slot.triangle as usize)?
            .edges
            .get(slot.edge as usize)
    }

    pub fn stats(&self) -> BuildStats {
        self.stats
    }

    /// The lower triangle index wins an exact tie. No closest-floor fallback.
    pub fn point_on(&self, support: SupportId, xz: Xz) -> Option<SurfaceHit> {
        self.index
            .at(support, xz)?
            .iter()
            .find_map(|&id| self.hit_on(id, xz))
    }

    /// Test a particular triangle, e.g. while following a known edge partner.
    pub fn hit_on(&self, triangle: u32, xz: Xz) -> Option<SurfaceHit> {
        let face = self.triangles.get(triangle as usize)?;
        geometry::hit(triangle, face, &self.vertices, xz)
    }
}
