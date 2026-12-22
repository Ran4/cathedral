use super::super::MeshData;
use super::{Part, WallFit};
use bevy::prelude::{Vec2, Vec3};

/// Metres to one repeat of the picture. The stone has the scale of the house
/// walls, so the curtain matches the gate towers it runs into.
const STONE_M: f32 = 7.0;
const PAVING_M: f32 = 4.0;

fn vertical(mesh: &mut MeshData, face: [[f32; 3]; 3], span: f32) {
    let v = face.map(Vec3::from_array);
    let tangent = Vec2::new(v[2].x - v[0].x, v[2].z - v[0].z).normalize();
    let uv = v.map(|p| Vec2::new(Vec2::new(p.x, p.z).dot(tangent), p.y) / span);
    mesh.triangle(v, uv, false);
}

fn slab(mesh: &mut MeshData, corners: [[f32; 3]; 4], upper: bool, span: f32) {
    for mut ids in [[0, 1, 2], [0, 2, 3]] {
        if upper {
            ids.swap(1, 2);
        }
        let v = ids.map(|i| Vec3::from_array(corners[i]));
        let uv = v.map(|p| Vec2::new(p.x, p.z) / span);
        mesh.triangle(v, uv, false);
    }
}

pub(super) fn append(fit: &WallFit, limestone: &mut MeshData, paving: &mut MeshData) {
    for panel in &fit.panels {
        for triangle in panel.triangles() {
            vertical(limestone, triangle, STONE_M);
        }
    }
    let insets = fit.insets.iter().map(|wall| (wall.bottom, wall.top));
    let skirts = fit.skirts.iter().map(|wall| (wall.bottom, wall.top));
    for ([a, b], [c, d]) in insets.chain(skirts) {
        vertical(limestone, [a, c, d], STONE_M);
        vertical(limestone, [a, d, b], STONE_M);
    }
    for solid in &fit.solids {
        if let (Part::Tower(_), Some(at)) = (solid.part, solid.eave_y) {
            slab(
                limestone,
                solid.footprint.map(|[x, z]| [x as f32, at, z as f32]),
                true,
                STONE_M,
            );
        }
    }
    for cap in &fit.caps {
        slab(paving, cap.top, true, PAVING_M);
        slab(paving, cap.bottom, false, PAVING_M);
        for i in 0..4 {
            if i == 3 && !cap.ends[0] || i == 1 && !cap.ends[1] {
                continue;
            }
            let j = (i + 1) % 4;
            let [a, b, c, d] = [cap.bottom[i], cap.top[i], cap.top[j], cap.bottom[j]];
            vertical(paving, [a, b, c], PAVING_M);
            vertical(paving, [a, c, d], PAVING_M);
        }
    }
}
