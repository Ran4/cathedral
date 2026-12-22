//! The visible finish of a street surface. The host supplies one owner for every
//! patch and every exposed edge interval. This only knows the final triangles,
//! including their winding.
//! Keep these in world coordinates through culling/tile partitioning.

// The Serle uses two of the materials and none of the counts. The tests use all.
#![cfg_attr(not(test), allow(dead_code))]

mod geometry;
mod sides;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use bevy::prelude::{Handle, StandardMaterial};
use cathedral_sim::street_surface::{EdgeSlot, StreetSurface, SupportId};

use super::{CityMaterials, MeshData};

/// Each distinct key uses one existing handle and one indexed buffer before
/// the city's normal tile split. Ground includes all ordinary exposed earth.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum FinishMaterial {
    Ground,
    Yard,
    Cobbles,
    Paving,
    Fieldstone,
}

impl FinishMaterial {
    pub(super) fn handle(self, materials: &CityMaterials) -> &Handle<StandardMaterial> {
        match self {
            Self::Ground => &materials.ground,
            Self::Yard => &materials.yard,
            Self::Cobbles => &materials.cobbles,
            Self::Paving => &materials.paving,
            Self::Fieldstone => &materials.fieldstone,
        }
    }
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
