//! Optional XZ overlay before the host's single StreetSurface build.
//!
//! The position in outlines is the priority (last wins). A selection can
//! arrive in any order. Parent rings are already disjoint on each support.
//! The caller keeps its profiles, pads, solid ownership and travel policy.

mod assemble;
mod geom;
mod overlay;
mod plan;
mod rings;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use cathedral_sim::street_surface::{
    Boundary, EdgeKind, EdgeRef, Link, LinkId, Profile, StreetInput, SupportId, Xz,
};

use super::{FinishMaterial, FinishOutline, FinishSource, PatchFinish, TopOwner};

/// Boundary ids are the host's ids. Row numbers index the original, unfiltered
/// outlines array. An axis is identified by its parent patch id.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::city) enum SplitSource {
    Boundary(u32),
    Outline(usize),
    Pad(u32),
    Axis(u32),
    Link(LinkId),
}

/// Fractions always increase in the source segment's own direction. When
/// reverse is true, the first point of the output edge is at t1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::city) struct SplitPart {
    pub source: SplitSource,
    pub segment: u32,
    pub t0: f64,
    pub t1: f64,
    pub reverse: bool,
}

/// One straight piece. EdgeRef.id is an index in FinishSplit.edges, never
/// a global boundary id. A material seam can have several coincident sources.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::city) struct SplitEdge {
    pub support: SupportId,
    pub kind: EdgeKind,
    pub xz: [Xz; 2],
    pub parts: Vec<SplitPart>,
}

/// Inherit profile, spacing and owner from parent. Give each piece its own
/// final patch id and use material for that patch's finish.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::city) struct SplitPatch {
    pub parent: PatchFinish,
    pub material: FinishMaterial,
    pub outer: Vec<EdgeRef>,
    pub holes: Vec<Vec<EdgeRef>>,
}

/// A directed piece of an existing permission. The two references run in
/// matching order. Only the host assigns a final LinkId.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::city) struct SplitLink {
    pub parent: LinkId,
    pub from: EdgeRef,
    pub to: EdgeRef,
}

/// Includes completely hidden sources. Only positive-area intersections
/// with the parent count, so a tangential contact is absent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::city) struct SplitClaim {
    pub support: SupportId,
    pub patch: u32,
    pub row: usize,
    pub wins: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::city) struct SplitStats {
    pub parents: usize,
    /// Parent boxes compared for ownership on the same support.
    pub parent_pairs: usize,
    /// Selected rows, then local box candidates, counted per parent.
    pub selected: usize,
    pub candidates: usize,
    pub max_local_segments: usize,
    pub max_local_intervals: usize,
    /// Local line comparisons after filtering, and pairs that meet.
    pub segment_pairs: usize,
    pub intersections: usize,
    /// In-domain intervals with identical finish and feature on both sides.
    pub hidden_intervals: usize,
    pub propagated_cuts: usize,
    /// Candidate pairs of retained edges checked in f64 and f32 respectively.
    pub edge_pairs: [usize; 2],
    pub seams: usize,
    pub holes: usize,
    pub largest_ring: usize,
    /// Capacity of the owned result vectors, including their nested vectors.
    /// Excludes map nodes, allocator overhead and temporary working storage.
    pub buffer_bytes: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::city) struct FinishSplit {
    pub edges: Vec<SplitEdge>,
    pub patches: Vec<SplitPatch>,
    /// Original directed boundary -> ordered local edges, once per boundary.
    pub boundaries: BTreeMap<(SupportId, u32), Vec<EdgeRef>>,
    pub links: Vec<SplitLink>,
    pub claims: Vec<SplitClaim>,
    pub stats: SplitStats,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::city) enum SplitFault {
    DuplicateId,
    MissingSelection,
    InvalidSelection,
    InvalidBoundary,
    OpenRing,
    InvalidRing,
    InvalidHole,
    InvalidOutline,
    InvalidGuide,
    UnsharedEdge,
    Overlap,
    InvalidLink,
    PinchedRing,
    PrecisionLoss,
    Capacity,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::city) struct SplitError {
    pub kind: SplitFault,
    pub support: Option<SupportId>,
    pub patch: Option<u32>,
    pub source: Option<SplitSource>,
    pub segment: Option<u32>,
    pub xz: Option<Xz>,
    pub other_xz: Option<Xz>,
}

impl SplitError {
    fn new(kind: SplitFault) -> Self {
        Self {
            kind,
            support: None,
            patch: None,
            source: None,
            segment: None,
            xz: None,
            other_xz: None,
        }
    }

    fn owner(mut self, key: ParentKey) -> Self {
        self.support = Some(key.0);
        self.patch = Some(key.1);
        self
    }

    fn on(mut self, source: SplitSource, segment: u32) -> Self {
        self.source = Some(source);
        self.segment = Some(segment);
        self
    }

    fn at(mut self, xz: Xz) -> Self {
        self.xz = Some(xz);
        self
    }

    fn pair(mut self, p: Xz, q: Xz) -> Self {
        self.xz = Some(p);
        self.other_xz = Some(q);
        self
    }
}

impl std::fmt::Display for SplitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "terrain partition {self:?}")
    }
}

impl std::error::Error for SplitError {}

type ParentKey = (SupportId, u32);
type Result<T> = std::result::Result<T, SplitError>;

/// Select by (support, original patch id). An empty row list keeps the
/// supplied base finish. Use an empty list for an external top. Provide
/// both sides of each shared boundary, including the target of a one-way
/// link. None of the input slices are modified or borrowed by the result.
pub(in crate::city) fn partition(
    input: &StreetInput<'_>,
    outlines: &[FinishOutline<'_>],
    selection: &[(PatchFinish, &[usize])],
) -> Result<FinishSplit> {
    let mut result = FinishSplit::default();
    let plan = plan::prepare(input, outlines, selection, &mut result.stats)?;
    let mut pieces = Vec::with_capacity(plan.parents.len());
    for parent in &plan.parents {
        pieces.push(overlay::clip(parent, outlines, &mut result)?);
    }
    assemble::finish(&plan, outlines, pieces, &mut result)?;
    result.stats.buffer_bytes = result.vector_bytes();
    Ok(result)
}

impl FinishSplit {
    fn vector_bytes(&self) -> usize {
        fn bytes<T>(v: &Vec<T>) -> usize {
            size_of::<T>() * v.capacity()
        }
        let mut size =
            bytes(&self.edges) + bytes(&self.patches) + bytes(&self.links) + bytes(&self.claims);
        for edge in &self.edges {
            size += bytes(&edge.parts);
        }
        for patch in &self.patches {
            size += bytes(&patch.outer) + bytes(&patch.holes);
            size += patch.holes.iter().map(bytes).sum::<usize>();
        }
        size + self.boundaries.values().map(bytes).sum::<usize>()
    }
}
