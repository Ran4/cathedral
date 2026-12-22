//! Only exposed intervals can have a side. The selected owner retains the
//! original directed slot even when the lookup key is the opposite slot.

use std::collections::BTreeMap;

use bevy::prelude::{Vec2, Vec3};
use cathedral_sim::street_surface::{EdgeKind, EdgeSlot, StreetSurface};

use super::{
    EdgeFinish, EdgeOwner, FinishMaterial as Mat, MeshData, MeshFault, MeshStats,
    geometry::{position, vertex},
};

type Groups = BTreeMap<Mat, MeshData>;

pub(super) fn append<S>(
    surface: &StreetSurface,
    materials: &[Option<Mat>],
    entries: &[EdgeFinish<S>],
    groups: &mut Groups,
    stats: &mut MeshStats,
) -> Result<(), MeshFault> {
    let mut owners = BTreeMap::new();
    for entry in entries {
        let slot = entry.slot;
        let edge = surface.edge(slot).ok_or(MeshFault::InvalidSlot(slot))?;
        if matches!(edge.kind, EdgeKind::Interior | EdgeKind::Seam) {
            return Err(MeshFault::InvalidSlot(slot));
        }
        let key = slot.min(edge.other.unwrap_or(slot));
        if owners.insert(key, entry).is_some() {
            return Err(MeshFault::DuplicateOwner(key));
        }
    }

    // One pass over canonical boundary parts, independent of host input
    // order and of which way a one-way step may be traversed.
    for chain in surface.boundaries() {
        if chain.kind == EdgeKind::Seam {
            continue;
        }
        for part in &chain.parts {
            let slot = part
                .forward
                .or(part.reverse)
                .expect("exposed boundary slot");
            let edge = surface.edge(slot).unwrap();
            if edge.other.is_some_and(|mate| mate < slot) {
                continue;
            }
            let entry = owners.remove(&slot).ok_or(MeshFault::MissingOwner(slot))?;
            let slot = entry.slot;
            match entry.owner {
                EdgeOwner::Open => {
                    if entry.solid.is_some() {
                        return Err(MeshFault::ConflictingOwner(slot));
                    }
                    stats.open_intervals += 1;
                }
                EdgeOwner::House | EdgeOwner::Fortification => {
                    if entry.solid.is_none() {
                        return Err(MeshFault::ConflictingOwner(slot));
                    }
                    stats.reserved_intervals += 1;
                }
                EdgeOwner::External => stats.reserved_intervals += 1,
                EdgeOwner::Face {
                    bottom_y,
                    material,
                    course_m,
                } => {
                    let top = materials[slot.triangle as usize]
                        .ok_or(MeshFault::ConflictingOwner(slot))?;
                    let edge = surface.edge(slot).unwrap();
                    if matches!(edge.kind, EdgeKind::Water | EdgeKind::Hole) {
                        return Err(MeshFault::ConflictingOwner(slot));
                    }
                    if let Some(other) = edge.other {
                        let [b, a] = ends(surface, other);
                        let expected = [a.y, b.y];
                        if expected.map(f32::to_bits) != bottom_y.map(f32::to_bits) {
                            return Err(MeshFault::BottomMismatch {
                                slot,
                                expected,
                                supplied: bottom_y,
                            });
                        }
                    }
                    let upper = ends(surface, slot);
                    let bottom = [upper[0].with_y(bottom_y[0]), upper[1].with_y(bottom_y[1])];
                    if !course_m.is_finite()
                        || course_m < 0.
                        || !bottom_y.into_iter().all(f32::is_finite)
                        || bottom[0].y > upper[0].y
                        || bottom[1].y > upper[1].y
                        || bottom == upper
                    {
                        return Err(MeshFault::InvalidFace(slot));
                    }
                    let lip = std::array::from_fn(|i| {
                        upper[i].with_y((upper[i].y - course_m).max(bottom_y[i]))
                    });
                    stats.face_intervals += 1;
                    stats.side_triangles += band(groups, top, upper, lip)?;
                    stats.side_triangles += band(groups, material, lip, bottom)?;
                }
            }
        }
    }
    if let Some((&slot, _)) = owners.first_key_value() {
        return Err(MeshFault::InvalidSlot(slot));
    }
    Ok(())
}

fn ends(surface: &StreetSurface, slot: EdgeSlot) -> [Vec3; 2] {
    let v = surface.triangles()[slot.triangle as usize].corners;
    let i = slot.edge as usize;
    [v[i], v[(i + 1) % 3]].map(|index| position(surface, index))
}

/// Separate side vertices preserve the sharp nose. A taper ending at
/// grade needs one triangle. A zero-height band needs no vertices at all.
fn band(
    groups: &mut Groups,
    key: Mat,
    [a, b]: [Vec3; 2],
    [c, d]: [Vec3; 2],
) -> Result<usize, MeshFault> {
    if a == c && b == d {
        return Ok(0);
    }
    let mesh = groups.entry(key).or_default();
    let normal = Vec3::NEG_Y.cross(b - a).normalize();
    // World projections follow add_dressed_stone on all four cardinal
    // faces. Adjacent parts keep their phase along the length of a wall.
    let mut put = |p: Vec3| {
        let uv = if normal.x.abs() > normal.z.abs() {
            if normal.x > 0. {
                Vec2::new(p.y, p.z)
            } else {
                Vec2::new(p.z, p.y)
            }
        } else if normal.z > 0. {
            Vec2::new(p.x, p.y)
        } else {
            Vec2::new(p.y, p.x)
        };
        vertex(mesh, key, p, normal, uv / 2.4)
    };
    let i = put(a)?;
    let j = if a == c { i } else { put(c)? };
    let k = put(d)?;
    let l = if b == d { k } else { put(b)? };
    let mut count = 0;
    if i != j {
        mesh.indices.extend_from_slice(&[i, j, k]);
        count += 1;
    }
    if k != l {
        mesh.indices.extend_from_slice(&[i, k, l]);
        count += 1;
    }
    Ok(count)
}
