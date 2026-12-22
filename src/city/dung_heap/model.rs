use super::{COURTS, CobbleRoadNetwork, YARD};
use crate::city::MeshData;
use bevy::{math::vec3, prelude::*};
use std::f32::consts::TAU;

// A single uneven skirt, higher at the back. The pale broken stalks lie
// along individual facets so neither end hangs out in the air.
pub(super) fn heap() -> Mesh {
    let mut mesh = MeshData::default();
    let point = |ring: usize, sector: usize| {
        let a = TAU * sector as f32 / 28.0;
        let r = ring as f32 / 8.0;
        let edge = 1.0 + 0.069 * (a * 5.0).sin() + 0.045 * (a * 9.0 + r).cos();
        let shoulder = 1.0 - r * r;
        let x = 1.04 * r * edge * a.cos() + 0.12 * shoulder;
        let z = 0.83 * r * edge * a.sin() - 0.09 * shoulder;
        let clumps = 0.10 * (9.0 * x + 3.0 * z).sin() * (8.0 * z).cos()
            + 0.05 * (23.0 * z - 11.0 * x).sin()
            + 0.04 * (31.0 * x + 17.0 * z).cos();
        vec3(x, shoulder * (0.50 + 0.24 * shoulder + clumps) - 0.008, z)
    };
    for ring in 0..8 {
        for i in 0..28 {
            let a = point(ring, i);
            let b = point(ring + 1, i);
            let c = point(ring + 1, i + 1);
            let d = point(ring, i + 1);
            let shade = 0.72 + a.y * 0.45 + ((i * 13 + ring * 7) % 17) as f32 * 0.013;
            mesh.set_brush([0.128 * shade, 0.057 * shade, 0.019 * shade]);
            mesh.triangle([a, b, c], [Vec2::ZERO; 3], true);
            if ring > 0 {
                mesh.triangle([a, c, d], [Vec2::ZERO; 3], true);
            }
            if (i * 11 + ring * 17) % 5 == 0 {
                let (p, q, tip) = if i % 2 == 0 { (a, b, c) } else { (c, a, b) };
                let stem = p.lerp(q, 0.14);
                let end = tip.lerp(q, 0.14);
                let across = (end - stem).cross(Vec3::Y).normalize() * 0.008;
                let lift = Vec3::Y * 0.007;
                mesh.set_brush(if i % 3 == 0 {
                    [0.74, 0.49, 0.15]
                } else {
                    [0.46, 0.27, 0.07]
                });
                mesh.quad(
                    [
                        stem - across,
                        stem + across,
                        end + across * 0.4,
                        end - across * 0.4,
                    ]
                    .map(|p| p + lift),
                    Vec3::Y,
                    [Vec2::ZERO; 4],
                );
            }
        }
    }
    for (x, z, r) in [
        (-0.91, 0.43, 0.19),
        (-0.77, 0.58, 0.11),
        (-0.56, 0.80, 0.065),
        (0.50, 0.67, 0.16),
        (0.97, -0.15, 0.21),
        (1.12, -0.34, 0.075),
        (-0.11, -0.82, 0.14),
        (-0.28, -0.90, 0.05),
    ] {
        clod(&mut mesh, vec3(x, 0.0, z), r);
    }
    shovel(&mut mesh);
    mesh.into_mesh()
}

fn clod(mesh: &mut MeshData, at: Vec3, r: f32) {
    let rim = |i| {
        let p = Vec2::from_angle(i as f32 * TAU / 7.0);
        at + vec3(p.x, -0.05, 0.81 * p.y) * r
    };
    let peak = at + vec3(0.13, 0.73, -0.17) * r;
    mesh.set_brush([0.11, 0.048, 0.015]);
    for i in 0..7 {
        let (a, b) = (rim(i), rim(i + 1));
        let (c, d) = (a.lerp(peak, 0.51), b.lerp(peak, 0.51));
        let shoulder = (c + d) * 0.5 + (c - at).with_y(0.0) * 0.35;
        for points in [[a, b, shoulder], [b, peak, shoulder], [peak, a, shoulder]] {
            mesh.triangle(points, [Vec2::ZERO; 3], true);
        }
    }
}

fn shovel(mesh: &mut MeshData) {
    let lean = Quat::from_rotation_z(0.23) * Quat::from_rotation_x(0.09);
    let at = |x, y, z| vec3(-0.31, 0.71, 0.35) + lean * vec3(x, y, z);
    let up = |h| at(0.0, h, 0.0);
    // The iron scoop flares below the socket. Fold each side forward
    // slightly, with a bright narrow lip along the exposed shoulder.
    let blade = |i: usize, back: f32| {
        let x = i as f32 * 0.5 - 1.0;
        let z = 0.05 * x * x + back;
        [
            at(0.195 * x, -0.39, z + 0.04),
            at(0.155 * x, -0.035 * x * x, z),
        ]
    };
    let mut face = |points: [Vec3; 4], tint| {
        mesh.set_brush(tint);
        let normal = (points[1] - points[0]).cross(points[3] - points[0]);
        mesh.quad(points, normal, [Vec2::ZERO; 4]);
    };
    for i in 0..4 {
        let [a, b] = blade(i, 0.01);
        let [c, d] = blade(i + 1, 0.01);
        let [e, f] = blade(i, -0.01);
        let [g, h] = blade(i + 1, -0.01);
        face([a, c, d, b], [0.26, 0.25, 0.21]);
        face([g, e, f, h], [0.17, 0.16, 0.14]);
        face([b, d, h, f], [0.43, 0.41, 0.33]);
        face([e, g, c, a], [0.13, 0.10, 0.07]);
        if i == 0 {
            face([e, a, b, f], [0.20, 0.19, 0.15]);
        }
        if i == 3 {
            face([c, g, h, d], [0.20, 0.19, 0.15]);
        }
    }
    mesh.set_brush([0.12, 0.105, 0.084]);
    rod(mesh, up(-0.11), up(0.12), 0.043);
    mesh.set_brush([0.34, 0.17, 0.055]);
    rod(mesh, up(0.11), up(1.0), 0.029);
    mesh.set_brush([0.24, 0.105, 0.033]);
    rod(mesh, at(-0.19, 1.0, 0.0), at(0.19, 1.0, 0.0), 0.039);
}

fn rod(mesh: &mut MeshData, a: Vec3, b: Vec3, radius: f32) {
    let frame = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize());
    let offset = |i| frame * Vec2::from_angle(i as f32 * TAU / 9.0).extend(0.0) * radius;
    for i in 0..9 {
        let (p, q) = (offset(i), offset(i + 1));
        mesh.quad([a + p, a + q, b + q, b + p], p + q, [Vec2::ZERO; 4]);
        mesh.triangle([a, a + q, a + p], [Vec2::ZERO; 3], false);
        mesh.triangle([b, b + p, b + q], [Vec2::ZERO; 3], false);
    }
}

/// The streets by the three doors never rise so much in the span of one stroke.
pub(super) const EDGE_M: f32 = 0.08;

pub(super) fn smear(
    i: usize,
    roads: &CobbleRoadNetwork,
    trial: Option<&crate::city::terrain_trial::View>,
) -> Mesh {
    let mut mesh = MeshData::default();
    let a = COURTS[(i + COURTS.len() - 1) % COURTS.len()].at;
    let [b, c] = COURTS[i].via;
    let d = COURTS[i].at;
    let curve = |t: f32| {
        let s = 1.0 - t;
        a * (s * s * s) + b * (3.0 * s * s * t) + c * (3.0 * s * t * t) + d * (t * t * t)
    };
    // The scraped patch where it stood narrows to three dirty streaks.
    // Feather the outside into the paving and break up the stroke on its way.
    let opacity = [
        0.0, 0.24, 0.75, 0.34, 0.43, 0.82, 0.47, 0.31, 0.70, 0.17, 0.0,
    ];
    let stride = opacity.len() as u32;
    let mut ground = Vec::new();
    for row in -5..=120 {
        let t = row as f32 / 120.0;
        let p = curve(t);
        let across = (curve(t + 0.001) - p).normalize().perp();
        let patch = (1.0 - (24.0 * t).powi(2)).max(0.0).sqrt();
        let width = 0.28 + 0.44 * patch + 0.047 * (t * 58.0).sin() + 0.03 * (t * 97.0).cos();
        let weight = (0.70 + 0.18 * (t * 36.0).cos() + 0.14 * (t * 101.0).sin())
            * if t < 0.0 { patch } else { 1.0 };
        for (col, alpha) in opacity.into_iter().enumerate() {
            let x = col as f32 * 0.2 - 1.0;
            let at = p + across * (x * width + 0.024 * (t * 83.0 + x * 4.0).sin());
            let floor = if roads.contains(at) { 0.024 } else { YARD };
            // The drag is some twenty metres long and lies on the ground all the way.
            ground.push(trial.map_or(0., |view| view.ground(at)));
            let floor = floor + ground[ground.len() - 1];
            let dirt = alpha + patch * (0.8 - alpha) * (1.0 - x * x);
            mesh.brush = [0.095, 0.038, 0.012, weight * dirt];
            let k = mesh.vertex(vec3(at.x, floor + 0.004, at.y), Vec3::Y, Vec2::ZERO);
            if row > -5 && col > 0 {
                // Where a wall holds the street up, no dirt lies on its face.
                let under = [k - stride - 1, k - stride, k, k - 1].map(|k| ground[k as usize]);
                let low = under.into_iter().fold(f32::INFINITY, f32::min);
                if under.iter().all(|y| y - low <= EDGE_M) {
                    mesh.indices
                        .extend([k - stride - 1, k - stride, k, k - stride - 1, k, k - 1]);
                }
            }
        }
    }
    // Bits knocked loose at either end stay in the yards. Only the
    // flattened streaks run out onto the road.
    for (t, side, r) in [
        (0.01, 0.62, 0.11),
        (0.05, -0.38, 0.08),
        (0.23, -0.36, 0.05),
        (0.86, 0.36, 0.09),
        (0.9, 0.28, 0.04),
    ] {
        let at = curve(t) + (curve(t + 0.001) - curve(t)).normalize().perp() * side;
        let floor = YARD;
        let floor = floor + trial.map_or(0., |view| view.ground(at));
        clod(&mut mesh, vec3(at.x, floor, at.y), r);
    }
    mesh.into_mesh()
}
