use bevy::prelude::Vec3;
use cathedral_sim::street_surface::{
    Boundary, EdgeKind, EdgeRef, Link, LinkId, Pad, Patch, Profile, StreetInput, Xz,
};

use super::*;
use crate::city::{BATCH_TILE_M, split_batch_into_tiles};
use crate::materials::one_layout;
use FinishMaterial as Mat;

mod intervals;

const LAND: SupportId = SupportId(10);
const UPPER: SupportId = SupportId(21);

fn patch(id: u32, outer: &[EdgeRef], spacing_m: f64) -> Patch<'_> {
    Patch {
        id,
        support: LAND,
        outer,
        holes: &[],
        profile: Profile::Ground,
        spacing_m,
    }
}

fn boundary(id: u32, kind: EdgeKind, xz: &[Xz]) -> Boundary<'_> {
    Boundary { id, kind, xz }
}

fn finish(patch: u32, material: Mat) -> PatchFinish {
    PatchFinish {
        support: LAND,
        patch,
        material,
        owner: TopOwner::Terrain,
    }
}

// Derive the assignments independently from triangle incidence. The mesh
// builder goes the other way, visiting the ordered boundary chains.
fn openings(surface: &StreetSurface) -> Vec<EdgeFinish> {
    let mut list = Vec::new();
    for (triangle, face) in surface.triangles().iter().enumerate() {
        for (i, e) in face.edges.iter().enumerate() {
            if matches!(e.kind, EdgeKind::Interior | EdgeKind::Seam) {
                continue;
            }
            let slot = EdgeSlot {
                triangle: triangle as u32,
                edge: i as u8,
            };
            if e.other.is_none_or(|o| o > slot) {
                list.push(EdgeFinish {
                    slot,
                    owner: EdgeOwner::Open,
                    solid: None,
                });
            }
        }
    }
    list
}

fn draw(surface: &StreetSurface, patches: &[PatchFinish]) -> TerrainMesh {
    let edges = openings(surface);
    let result = build(
        surface,
        &FinishPlan {
            patches,
            edges: &edges,
        },
    )
    .unwrap();
    check_tops(surface, patches, &result);
    assert_eq!(result.stats.open_intervals, edges.len());
    assert_eq!(result.stats.side_triangles, 0);
    result
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!(
        (a - b).abs() <= tolerance,
        "{a} vs {b}, tolerance {tolerance}"
    );
}

fn points(group: &MeshData, indices: &[u32]) -> [[f32; 3]; 3] {
    [0, 1, 2].map(|i| group.positions[indices[i] as usize])
}

/// Independent vertical line / rendered triangle intersection in f64.
/// Multiple hits are expected at shared edges. A vertical side has no area.
fn vertical(group: &MeshData, [x, z]: Xz) -> Vec<f64> {
    let mut ys = Vec::new();
    for indices in group.indices.chunks_exact(3) {
        let [a, b, c] = points(group, indices).map(|p| Vec3::from_array(p).as_dvec3());
        let normal = (b - a).cross(c - a);
        if normal.y == 0. {
            continue;
        }
        let inside = [(a, b), (b, c), (c, a)]
            .into_iter()
            .all(|(p, q)| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x) <= 1e-11);
        if inside {
            ys.push(a.y - (normal.x * (x - a.x) + normal.z * (z - a.z)) / normal.y);
        }
    }
    ys
}

fn check_hit(surface: &StreetSurface, support: SupportId, group: &MeshData, xz: Xz) -> f64 {
    let hit = surface.point_on(support, xz).unwrap();
    let ys = vertical(group, xz);
    assert!(!ys.is_empty(), "visible gap at {xz:?} on {support:?}");
    for y in ys {
        close(y, hit.world_y, 2e-8);
    }
    hit.world_y
}

/// Every top must keep every f32 bit, even at duplicated material vertices.
/// Compare an interior point with simulation interpolation for every face.
fn check_tops(surface: &StreetSurface, patches: &[PatchFinish], result: &TerrainMesh) {
    let mut offsets = BTreeMap::<Mat, usize>::new();
    let mut external = 0;
    for (id, face) in surface.triangles().iter().enumerate() {
        let finish = patches
            .iter()
            .find(|p| (p.support, p.patch) == (face.support, face.patch))
            .unwrap();
        if finish.owner == TopOwner::External {
            external += 1;
            continue;
        }
        let mesh = &result.groups[&finish.material];
        let offset = offsets.entry(finish.material).or_default();
        let indices = &mesh.indices[*offset..*offset + 3];
        *offset += 3;
        let pts = points(mesh, indices);
        for (v, p) in face.corners.into_iter().zip(pts) {
            assert_eq!(
                p.map(f32::to_bits),
                surface.vertices()[v as usize].map(f32::to_bits),
                "triangle {id} support {:?} corner {v}",
                face.support
            );
        }
        let [a, b, c] = pts.map(|p| Vec3::from_array(p).as_dvec3());
        let n = (b - a).cross(c - a);
        assert!(n.y > 0., "triangle {id} wound downwards");
        let p = (a + b + c * 2.) * 0.25;
        let hit = surface.hit_on(id as u32, [p.x, p.z]).unwrap();
        close(p.y, hit.world_y, 2e-8);
        let [x, z] = hit.gradient;
        let up = bevy::math::DVec3::new(-x, 1., -z).normalize();
        for (u, v) in n.normalize().to_array().into_iter().zip(up.to_array()) {
            close(u, v, 1e-8);
        }
    }
    assert_eq!(result.stats.external_triangles, external);
    assert_eq!(
        result.stats.top_triangles + external,
        surface.triangles().len()
    );
    assert_eq!(result.stats.groups.len(), result.groups.len());
    let mut total = GroupStats::default();
    for (key, mesh) in &result.groups {
        let count = mesh.positions.len();
        assert_eq!(mesh.normals.len(), count);
        assert_eq!(mesh.uvs.len(), count);
        assert_eq!(mesh.colors.len(), count);
        assert!(mesh.uvs_b.is_empty());
        assert!(mesh.uvs.iter().flatten().all(|n| n.is_finite()));
        assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
        for n in &mesh.normals {
            close(Vec3::from_array(*n).length() as f64, 1., 2e-6);
        }
        let stats = result.stats.groups[key];
        assert_eq!(stats.vertices, count);
        assert_eq!(stats.indices, mesh.indices.len());
        let white = mesh.colors.iter().all(|&c| c == [1.; 4]);
        let stride = if white && !one_layout() { 32 } else { 48 };
        assert_eq!(stats.mesh_bytes, count * stride + mesh.indices.len() * 4);
        assert!(stats.buffer_bytes >= count * 48 + mesh.indices.len() * 4);
        total.vertices += count;
        total.indices += mesh.indices.len();
        total.mesh_bytes += stats.mesh_bytes;
        total.buffer_bytes += stats.buffer_bytes;
    }
    assert_eq!(result.stats.total, total);
    assert_eq!(
        total.indices,
        3 * (result.stats.top_triangles + result.stats.side_triangles)
    );
}

fn square(gx: f64, gz: f64) -> StreetSurface {
    let outline = [[-8., -8.], [8., -8.], [8., 8.], [-8., 8.], [-8., -8.]];
    StreetSurface::build(
        &StreetInput {
            patches: &[patch(12, &[EdgeRef::forward(1)], 2.)],
            edges: &[boundary(1, EdgeKind::Limit, &outline)],
            ..Default::default()
        },
        |[x, z]| Some([3. + gx * x + gz * z, gx, gz]),
    )
    .unwrap()
}

#[test]
fn flat_and_signed_plane_match_the_visible_face_at_border_and_interior() {
    for (gx, gz, at_probe) in [(0., 0., 3.), (0.04, -0.02, 3.24)] {
        let surface = square(gx, gz);
        let result = draw(&surface, &[finish(12, Mat::Ground)]);
        let mesh = &result.groups[&Mat::Ground];
        assert_eq!(mesh.positions.len(), surface.vertices().len());
        assert!(mesh.indices.len() > mesh.positions.len());
        let expected = Vec3::new(-gx as f32, 1., -gz as f32).normalize();
        for ((p, n), uv) in mesh.positions.iter().zip(&mesh.normals).zip(&mesh.uvs) {
            assert!(Vec3::from_array(*n).distance(expected) < 1e-6);
            assert_eq!(*uv, [p[0] / 9., p[2] / 9.]);
        }
        close(check_hit(&surface, LAND, mesh, [5., -2.]), at_probe, 3e-7);
        for [x, z] in [[8., -8.], [-8., 1.5], [0., 0.], [-7.17, 4.52]] {
            close(
                check_hit(&surface, LAND, mesh, [x, z]),
                3. + gx * x + gz * z,
                3e-7,
            );
        }
        assert!(vertical(mesh, [8.001, 0.]).is_empty());
        assert!(surface.point_on(LAND, [8.001, 0.]).is_none());
    }
}

fn joined(with_pad: bool) -> StreetSurface {
    let seam = [[0., -4.], [0., 1.], [0., 4.]];
    let west = [[0., 4.], [-6., 4.], [-6., -4.], [0., -4.]];
    let east = [[0., -4.], [7., -4.], [7., 4.], [0., 4.]];
    let pad = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
    let pads = [Pad {
        id: 2,
        support: LAND,
        xz: &pad,
        world_y: 3.125,
        blend_m: 0.75,
    }];
    StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(10, &[EdgeRef::forward(1), EdgeRef::forward(2)], 2.),
                patch(20, &[EdgeRef::reversed(1), EdgeRef::forward(3)], 0.5),
            ],
            edges: &[
                boundary(1, EdgeKind::Seam, &seam),
                boundary(2, EdgeKind::Wall, &west),
                boundary(3, EdgeKind::Limit, &east),
            ],
            pads: if with_pad { &pads } else { &[] },
            links: &[],
        },
        |[x, z]| Some([3. + 0.08 * x.abs() + 0.01 * z, 0.08 * x.signum(), 0.01]),
    )
    .unwrap()
}

#[test]
fn reversed_seam_merges_resolution_shares_normals_and_keeps_distinct_uvs() {
    for padded in [false, true] {
        let surface = joined(padded);
        let seam = surface.boundary(LAND, 1).unwrap();
        assert!(
            seam.parts
                .iter()
                .all(|p| p.forward.is_some() && p.reverse.is_some())
        );
        assert!(seam.parts.len() >= 16);
        let same = draw(&surface, &[finish(20, Mat::Yard), finish(10, Mat::Yard)]);
        assert_eq!(same.stats.total.vertices, surface.vertices().len());
        let split = draw(
            &surface,
            &[finish(10, Mat::Ground), finish(20, Mat::Cobbles)],
        );
        let left = &split.groups[&Mat::Ground];
        let right = &split.groups[&Mat::Cobbles];
        assert_eq!(
            split.stats.total.vertices,
            same.stats.total.vertices + seam.corners.len()
        );
        for &v in &seam.corners {
            let at = surface.vertices()[v as usize];
            let idx = |mesh: &MeshData| mesh.positions.iter().position(|&p| p == at).unwrap();
            let a = idx(left);
            let b = idx(right);
            assert_eq!(
                left.normals[a].map(f32::to_bits),
                right.normals[b].map(f32::to_bits)
            );
            assert_eq!(left.uvs[a], [0., at[2] / 9.]);
            assert_eq!(right.uvs[b], [0., at[2] / 6.]);
        }
        for x in [-0.001, 0., 0.001] {
            let h = check_hit(&surface, LAND, if x < 0. { left } else { right }, [x, 0.25]);
            if padded {
                close(h, 3.125, 1e-8);
            }
        }
        check_hit(&surface, LAND, left, [0., 0.25]);
    }
}

// Here one vertex serves several triangles, also across the edge of a tile. The
// colours are told apart as well, since every top is plain.
#[test]
fn existing_128m_tiles_keep_every_world_triangle_normal_and_uv() {
    let outline = [
        [-150., -150.],
        [150., -150.],
        [150., 150.],
        [-150., 150.],
        [-150., -150.],
    ];
    let surface = StreetSurface::build(
        &StreetInput {
            patches: &[patch(12, &[EdgeRef::forward(1)], 10.)],
            edges: &[boundary(1, EdgeKind::Limit, &outline)],
            ..Default::default()
        },
        |[x, z]| Some([3. + 0.04 * x - 0.02 * z, 0.04, -0.02]),
    )
    .unwrap();
    let mut result = draw(&surface, &[finish(12, Mat::Cobbles)]);
    let mut mesh = result.groups.remove(&Mat::Cobbles).unwrap();
    for (i, colour) in mesh.colors.iter_mut().enumerate() {
        colour[0] = i as f32;
    }
    let triangles = |mesh: &MeshData| {
        mesh.indices
            .chunks_exact(3)
            .map(|indices| {
                [0, 1, 2].map(|i| {
                    let v = indices[i] as usize;
                    (
                        mesh.positions[v].map(f32::to_bits),
                        mesh.normals[v].map(f32::to_bits),
                        mesh.uvs[v].map(f32::to_bits),
                        mesh.colors[v].map(f32::to_bits),
                    )
                })
            })
            .collect::<Vec<_>>()
    };
    let mut before = triangles(&mesh);
    let vertices = mesh.positions.len();
    let tiles = split_batch_into_tiles(mesh, BATCH_TILE_M);
    assert_eq!(tiles.len(), 16);
    let after_vertices: usize = tiles.iter().map(|(_, _, m)| m.positions.len()).sum();
    assert!(after_vertices > vertices);
    let mut after: Vec<_> = tiles
        .iter()
        .flat_map(|(_, _, tile)| triangles(tile))
        .collect();
    before.sort_unstable();
    after.sort_unstable();
    assert_eq!(before, after);
}
