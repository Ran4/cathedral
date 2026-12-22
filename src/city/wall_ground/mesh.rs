use super::super::MeshData;
use super::{Part, WallFit};
use bevy::prelude::{Vec2, Vec3};

fn vertical(mesh: &mut MeshData, face: [[f32; 3]; 3]) {
    let v = face.map(Vec3::from_array);
    let tangent = Vec2::new(v[2].x - v[0].x, v[2].z - v[0].z).normalize();
    let uv = v.map(|p| Vec2::new(Vec2::new(p.x, p.z).dot(tangent), p.y) / 4.0);
    mesh.triangle(v, uv, false);
}

fn slab(mesh: &mut MeshData, corners: [[f32; 3]; 4], upper: bool) {
    for mut ids in [[0, 1, 2], [0, 2, 3]] {
        if upper {
            ids.swap(1, 2);
        }
        let v = ids.map(|i| Vec3::from_array(corners[i]));
        let uv = v.map(|p| Vec2::new(p.x, p.z) / 4.0);
        mesh.triangle(v, uv, false);
    }
}

pub(super) fn append(fit: &WallFit, limestone: &mut MeshData, paving: &mut MeshData) {
    for panel in &fit.panels {
        for triangle in panel.triangles() {
            vertical(limestone, triangle);
        }
    }
    let insets = fit.insets.iter().map(|wall| (wall.bottom, wall.top));
    let skirts = fit.skirts.iter().map(|wall| (wall.bottom, wall.top));
    for ([a, b], [c, d]) in insets.chain(skirts) {
        vertical(limestone, [a, c, d]);
        vertical(limestone, [a, d, b]);
    }
    for solid in &fit.solids {
        if let (Part::Tower(_), Some(at)) = (solid.part, solid.eave_y) {
            slab(
                limestone,
                solid.footprint.map(|[x, z]| [x as f32, at, z as f32]),
                true,
            );
        }
    }
    for cap in &fit.caps {
        slab(paving, cap.top, true);
        slab(paving, cap.bottom, false);
        for i in 0..4 {
            if i == 3 && !cap.ends[0] || i == 1 && !cap.ends[1] {
                continue;
            }
            let j = (i + 1) % 4;
            vertical(paving, [cap.bottom[i], cap.top[i], cap.top[j]]);
            vertical(paving, [cap.bottom[i], cap.top[j], cap.bottom[j]]);
        }
    }
}
