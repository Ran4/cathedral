use std::{collections::BTreeMap, mem::size_of};

use bevy::prelude::{Vec2, Vec3};
use cathedral_sim::street_surface::{EdgeKind, EdgeSlot, StreetSurface};

use super::super::{
    CUT_KERB_STONE_M, CUT_KERB_WIDTH_M, CUT_LAID_REACHES, CutBank, cut_kerbstone_shade,
    cut_sounding_sag,
};
use super::{
    FinishMaterial as Mat, FinishPlan, GroupStats, MeshData, MeshFault, MeshStats, PatchFinish,
    TerrainMesh, TopOwner, sides,
};
use crate::materials::FLOOR_TEXTURE_SPAN_METERS;

type Groups = BTreeMap<Mat, MeshData>;

pub(super) fn build<S>(
    surface: &StreetSurface,
    plan: &FinishPlan<'_, S>,
) -> Result<TerrainMesh, MeshFault> {
    let mut groups = Groups::new();
    let mut stats = MeshStats::default();
    let materials = assign(surface, plan.patches, &mut groups, &mut stats)?;
    stats.scratch_bytes =
        materials.capacity() * size_of::<Option<Mat>>() + tops(surface, &materials, &mut groups)?;
    sides::append(surface, &materials, plan.edges, &mut groups, &mut stats)?;
    for (&material, mesh) in &groups {
        let group = measure(mesh);
        stats.total.vertices += group.vertices;
        stats.total.indices += group.indices;
        stats.total.mesh_bytes += group.mesh_bytes;
        stats.total.buffer_bytes += group.buffer_bytes;
        stats.groups.insert(material, group);
    }
    Ok(TerrainMesh { groups, stats })
}

/// Resolve the stable host keys once. Every top, including an independently
/// drawn deck, needs an explicit assignment. No spatial fallback at cracks.
fn assign(
    surface: &StreetSurface,
    patches: &[PatchFinish],
    groups: &mut Groups,
    stats: &mut MeshStats,
) -> Result<Vec<Option<Mat>>, MeshFault> {
    let mut by_patch = BTreeMap::new();
    for p in patches {
        let key = (p.support, p.patch);
        let material = (p.owner == TopOwner::Terrain).then_some(p.material);
        if by_patch.insert(key, (material, false)).is_some() {
            return Err(MeshFault::DuplicatePatch(p.support, p.patch));
        }
    }
    let mut counts = BTreeMap::<Mat, usize>::new();
    let mut materials = Vec::with_capacity(surface.triangles().len());
    for face in surface.triangles() {
        let (material, used) = by_patch
            .get_mut(&(face.support, face.patch))
            .ok_or(MeshFault::MissingPatch(face.support, face.patch))?;
        *used = true;
        if let Some(key) = *material {
            stats.top_triangles += 1;
            *counts.entry(key).or_default() += 1;
        } else {
            stats.external_triangles += 1;
        }
        materials.push(*material);
    }
    for ((support, patch), (_, used)) in by_patch {
        if !used {
            return Err(MeshFault::UnknownPatch(support, patch));
        }
    }
    for (material, count) in counts {
        let mesh = groups.entry(material).or_default();
        mesh.indices.reserve_exact(count * 3);
        // Interior grids have about half as many vertices as triangles.
        // Leave room for perimeter vertices on the narrower street strips.
        let hint = count * 2 / 3 + 3;
        mesh.positions.reserve_exact(hint);
        mesh.normals.reserve_exact(hint);
        mesh.uvs.reserve_exact(hint);
        mesh.colors.reserve_exact(hint);
    }
    Ok(materials)
}

/// Traverse the connected fan of a corner before splitting by material.
/// A common XZ (or even a single touching vertex) is insufficient to join
/// two fans. Each corner is enqueued once. The result doubles as the
/// visited array and preserves the exact triangle order within each batch.
fn tops(
    surface: &StreetSurface,
    materials: &[Option<Mat>],
    groups: &mut Groups,
) -> Result<usize, MeshFault> {
    const UNSEEN: u32 = u32::MAX;
    let faces = surface.triangles();
    let mut indices = vec![[UNSEEN; 3]; faces.len()];
    let mut fan = Vec::<(usize, usize)>::new();
    let mut copies = Vec::<(Mat, u32)>::new();
    for (i, &material) in materials.iter().enumerate() {
        let Some(material) = material else { continue };
        for corner in 0..3 {
            if indices[i][corner] != UNSEEN {
                continue;
            }
            fan.clear();
            fan.push((i, corner));
            indices[i][corner] = 0;
            let mut sum = Vec3::ZERO.as_dvec3();
            let mut cursor = 0;
            while cursor < fan.len() {
                let (t, c) = fan[cursor];
                cursor += 1;
                let face = &faces[t];
                let [a, b, d] = face.corners.map(|v| position(surface, v).as_dvec3());
                let area = (b - a).cross(d - a);
                if !area.is_finite() || area.y <= 0. {
                    return Err(MeshFault::InvalidTop(t as u32));
                }
                sum += area;
                // Outgoing then incoming. Across a reversed edge the
                // start maps to the end and vice versa.
                for e in [c, (c + 2) % 3] {
                    let edge = face.edges[e];
                    if !matches!(edge.kind, EdgeKind::Interior | EdgeKind::Seam) {
                        continue;
                    }
                    let slot = EdgeSlot {
                        triangle: t as u32,
                        edge: e as u8,
                    };
                    let other = edge.other.ok_or(MeshFault::BrokenSeam(slot))?;
                    let next = other.triangle as usize;
                    let k = other.edge as usize;
                    let mate = &faces[next];
                    if mate.support != face.support
                        || mate.edges[k].other != Some(slot)
                        || mate.corners[k] != face.corners[(e + 1) % 3]
                        || mate.corners[(k + 1) % 3] != face.corners[e]
                    {
                        return Err(MeshFault::BrokenSeam(slot));
                    }
                    let mapped = if e == c { (k + 1) % 3 } else { k };
                    if materials[next].is_some() && indices[next][mapped] == UNSEEN {
                        indices[next][mapped] = 0;
                        fan.push((next, mapped));
                    }
                }
            }

            let p = position(surface, faces[i].corners[corner]);
            let normal = sum.normalize().as_vec3();
            if !normal.is_finite() || normal.y <= 0. {
                return Err(MeshFault::InvalidTop(i as u32));
            }
            copies.clear();
            for &(t, c) in &fan {
                let key = materials[t].expect("only terrain faces enter the fan");
                let index = if let Some(&(_, index)) = copies.iter().find(|&&(m, _)| m == key) {
                    index
                } else {
                    let mesh = groups.get_mut(&key).unwrap();
                    let index = vertex(mesh, key, p, normal, top_uv(key, p))?;
                    copies.push((key, index));
                    index
                };
                indices[t][c] = index;
            }
        }
        groups
            .get_mut(&material)
            .unwrap()
            .indices
            .extend_from_slice(&indices[i]);
    }
    Ok(indices.capacity() * size_of::<[u32; 3]>()
        + fan.capacity() * size_of::<(usize, usize)>()
        + copies.capacity() * size_of::<(Mat, u32)>())
}

pub(super) fn position(surface: &StreetSurface, v: u32) -> Vec3 {
    Vec3::from_array(surface.vertices()[v as usize])
}

fn top_uv(key: Mat, p: Vec3) -> Vec2 {
    let xz = Vec2::new(p.x, p.z);
    match key {
        Mat::Ground => xz / 9.,
        Mat::Limestone | Mat::Fieldstone => Vec2::new(p.z, p.x) / 2.4,
        _ => xz / FLOOR_TEXTURE_SPAN_METERS,
    }
}

/// Keep the four local soundings legible on a continuous limestone strip.
/// The brush follows world Z and the original quarried-stone pitch. It
/// changes colour only. Tide, sag and heave cannot move a delivered vertex.
fn shade(p: Vec3) -> f32 {
    for bank in [CutBank::West, CutBank::East] {
        let x = bank.kerb_x();
        if p.x < x - CUT_KERB_WIDTH_M * 0.5 || p.x > x + CUT_KERB_WIDTH_M * 0.5 {
            continue;
        }
        if CUT_LAID_REACHES
            .iter()
            .any(|&(lo, hi)| (lo..=hi).contains(&p.z))
        {
            let course = (p.z / CUT_KERB_STONE_M).floor() as i32;
            let seed = (course as u32).wrapping_mul(16_777_619) ^ x.to_bits();
            return cut_kerbstone_shade(cut_sounding_sag(bank, p.z), seed);
        }
    }
    1.
}

pub(super) fn vertex(
    mesh: &mut MeshData,
    key: Mat,
    p: Vec3,
    n: Vec3,
    uv: Vec2,
) -> Result<u32, MeshFault> {
    if mesh.positions.len() >= u32::MAX as usize {
        return Err(MeshFault::IndexOverflow(key));
    }
    let tint = if key == Mat::Limestone { shade(p) } else { 1. };
    Ok(mesh.vertex_shaded(p, n, uv, tint))
}

fn measure(mesh: &MeshData) -> GroupStats {
    let vertices = mesh.positions.len();
    let indices = mesh.indices.len();
    let colour = mesh.colors.iter().any(|c| *c != [1.; 4]);
    let mesh_bytes = (32 + 16 * usize::from(colour)) * vertices + 4 * indices;
    let buffer_bytes = (mesh.positions.capacity() + mesh.normals.capacity())
        * size_of::<[f32; 3]>()
        + (mesh.uvs.capacity() + mesh.uvs_b.capacity()) * size_of::<[f32; 2]>()
        + mesh.colors.capacity() * size_of::<[f32; 4]>()
        + mesh.indices.capacity() * size_of::<u32>();
    GroupStats {
        vertices,
        indices,
        mesh_bytes,
        buffer_bytes,
    }
}
