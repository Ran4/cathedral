//! The city's ground finish, in two startup passes.
//!
//! First clip the proposed footprints into disjoint patches in the host,
//! optionally with partition for already separated local support domains.
//! Include the unpaved remainder. Then supply one owner for every finished
//! patch and exposed edge interval of the resulting street surface. The
//! second pass only knows the final triangles, including their winding.
//! Keep these in world coordinates through culling/tile partitioning.

mod contours;
mod geometry;
mod partition;
mod sides;

pub(super) use partition::*;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use bevy::prelude::{Color, Handle, StandardMaterial};
use cathedral_sim::street_surface::{EdgeSlot, StreetSurface, SupportId, Xz};

use super::{CityMaterials, CityPlan, MeshData};

/// Each distinct key uses one existing handle and one indexed buffer before
/// the city's normal tile split. Ground includes all ordinary exposed earth.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum FinishMaterial {
    Ground,
    Yard,
    Cobbles,
    Paving,
    DryCut,
    CutMargin,
    Limestone,
    Fieldstone,
}

impl FinishMaterial {
    pub(super) fn handle(self, materials: &CityMaterials) -> &Handle<StandardMaterial> {
        match self {
            Self::Ground => &materials.ground,
            Self::Yard => &materials.yard,
            Self::Cobbles => &materials.cobbles,
            Self::Paving => &materials.paving,
            Self::DryCut => &materials.dry_cut,
            Self::CutMargin => &materials.cut_margin,
            Self::Limestone => &materials.limestone,
            Self::Fieldstone => &materials.fieldstone,
        }
    }
}

/// For the 29 → 30 control view under the same game lighting and shadows.
/// Leave back-face culling on so reversed triangles stay conspicuous.
pub(super) fn reference_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.54, 0.50, 0.44),
        perceptual_roughness: 0.92,
        ..Default::default()
    }
}

/// Source indices are local to the indicated road or Cut plan. Stair part
/// zero is the landing, followed by six treads and two partly buried slabs.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum FinishSource<'a> {
    Wagon,
    Forecourt,
    Site(&'a str),
    Strip { road: &'a str, segment: usize },
    Cap { road: &'a str, point: usize },
    DryCentre,
    Margin { strip: usize },
    Kerb { run: usize },
    Mark { run: usize, stone: usize },
    Ramp { fixture: usize },
    Stair { fixture: usize, part: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct FinishOutline<'a> {
    pub source: FinishSource<'a>,
    pub material: FinishMaterial,
    /// World XZ, implicit closing edge. No interior diagonals or Y offsets.
    pub xz: Vec<Xz>,
}

/// Lowest to highest proposed priority. A higher claim clips a lower one.
/// The host resolves supports, obstacles, water, openings and the final cut
/// lines before the single StreetSurface build.
pub(super) fn outlines(plan: &CityPlan) -> Result<Vec<FinishOutline<'_>>, MeshFault> {
    contours::collect(plan)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TopOwner {
    Terrain,
    /// The host draws this support, e.g. a timber deck or the church floor.
    External,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PatchFinish {
    pub support: SupportId,
    pub patch: u32,
    pub owner: TopOwner,
    pub material: FinishMaterial,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum EdgeOwner {
    /// Explicitly left clear, e.g. under a bridge, an open stair or water.
    Open,
    House,
    Fortification,
    External,
    /// The slot is on the upper surface. Lower heights follow that slot's
    /// directed corner order, even for a reversed boundary. A positive
    /// course_m exposes a thin lip of the top finish above the substrate.
    Face {
        bottom_y: [f32; 2],
        material: FinishMaterial,
        course_m: f32,
    },
}

/// One record per exposed physical interval. The slot identifies the
/// support, boundary and part in BoundaryChain. Paired slots jointly own
/// one interval even if there is only one outgoing traversal permission.
#[derive(Clone, Copy, Debug)]
pub(super) struct EdgeFinish<S = u32> {
    pub slot: EdgeSlot,
    pub owner: EdgeOwner,
    /// The host's actual obstacle key where applicable.
    pub solid: Option<S>,
}

pub(super) struct FinishPlan<'a, S = u32> {
    pub patches: &'a [PatchFinish],
    pub edges: &'a [EdgeFinish<S>],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct GroupStats {
    pub vertices: usize,
    pub indices: usize,
    /// Packed attributes and u32 indices as selected by MeshData::into_mesh.
    pub mesh_bytes: usize,
    /// Allocated MeshData vector buffers including the CPU colour channel.
    pub buffer_bytes: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct MeshStats {
    pub top_triangles: usize,
    pub external_triangles: usize,
    pub open_intervals: usize,
    pub reserved_intervals: usize,
    pub face_intervals: usize,
    pub side_triangles: usize,
    pub groups: BTreeMap<FinishMaterial, GroupStats>,
    pub total: GroupStats,
    /// Peak scratch vector capacity in the larger of the two geometry
    /// stages. As with BuildStats, map nodes and allocator overhead excluded.
    pub scratch_bytes: usize,
}

pub(super) struct TerrainMesh {
    pub groups: BTreeMap<FinishMaterial, MeshData>,
    pub stats: MeshStats,
}

#[derive(Debug, PartialEq)]
pub(super) enum MeshFault {
    InvalidOutline {
        source: String,
        point: usize,
    },
    DuplicatePatch(SupportId, u32),
    MissingPatch(SupportId, u32),
    UnknownPatch(SupportId, u32),
    InvalidTop(u32),
    BrokenSeam(EdgeSlot),
    InvalidSlot(EdgeSlot),
    DuplicateOwner(EdgeSlot),
    MissingOwner(EdgeSlot),
    ConflictingOwner(EdgeSlot),
    InvalidFace(EdgeSlot),
    BottomMismatch {
        slot: EdgeSlot,
        expected: [f32; 2],
        supplied: [f32; 2],
    },
    IndexOverflow(FinishMaterial),
}

impl std::fmt::Display for MeshFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "terrain mesh: {self:?}")
    }
}

impl std::error::Error for MeshFault {}

/// Emit one top for each terrain triangle and only explicitly assigned
/// vertical sides. No lookup of H, re-triangulation or additional colliders.
pub(super) fn build<S>(
    surface: &StreetSurface,
    plan: &FinishPlan<'_, S>,
) -> Result<TerrainMesh, MeshFault> {
    geometry::build(surface, plan)
}
