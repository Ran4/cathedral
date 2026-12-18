//! One immutable mesh per material on the stand, the buck and the stocks.

use super::{MeshData, SHAFT};
use crate::city::{add_dressed_stone, add_oriented_box};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, TAU};

// Linear tints on the city's dark timber and ochre awning canvas.
const OAK: [f32; 3] = [3.7, 3.1, 2.5];
const TAR: [f32; 3] = [0.85, 0.84, 0.81];
const LINEN: [f32; 3] = [2.15, 2.55, 4.1];
const MADDER: [f32; 3] = [1.1, 0.15, 0.18];
const FLOOR: f32 = 4.65;

fn block(wood: &mut MeshData, centre: Vec3, size: Vec3) {
    add_oriented_box(wood, centre, size * 0.5, Vec2::X);
}

fn place(mesh: &mut MeshData, start: usize, centre: Vec3, rotation: Quat) {
    for p in &mut mesh.positions[start..] {
        *p = (centre + rotation * Vec3::from_array(*p)).to_array();
    }
    for n in &mut mesh.normals[start..] {
        *n = (rotation * Vec3::from_array(*n)).to_array();
    }
}

fn beam(mesh: &mut MeshData, a: Vec3, b: Vec3, width: f32, depth: f32) {
    let start = mesh.positions.len();
    let axis = b - a;
    block(mesh, Vec3::ZERO, vec3(width, axis.length(), depth));
    place(
        mesh,
        start,
        (a + b) * 0.5,
        Quat::from_rotation_arc(Vec3::Y, axis.normalize()),
    );
}

// Wheel, windshaft and hub, all on horizontal axes.
fn drum(mesh: &mut MeshData, a: Vec3, b: Vec3, radius: f32) {
    let across = (b - a).normalize().cross(Vec3::Y);
    let rim = |i| {
        let (s, c) = (i as f32 * TAU / 12.).sin_cos();
        (Vec3::Y * c + across * s) * radius
    };
    for i in 0..12 {
        let (p, q) = (rim(i), rim(i + 1));
        mesh.quad(
            [a + p, a + q, b + q, b + p],
            p + q,
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|uv| uv * 0.18),
        );
        let uv = |v: Vec3| vec2(v.y, v.dot(across)) * 0.4;
        mesh.triangle([a, a + q, a + p], [Vec2::ZERO, uv(q), uv(p)], false);
        mesh.triangle([b, b + p, b + q], [Vec2::ZERO, uv(p), uv(q)], false);
    }
}

pub(super) fn trestle() -> (MeshData, MeshData) {
    let mut stone = MeshData::default();
    let mut oak = MeshData::default();
    oak.set_brush(OAK);
    for x in [-2.05, 2.05] {
        for z in [-2.05, 2.05] {
            let foot = vec3(x, 0.62, z);
            add_dressed_stone(&mut stone, foot.with_y(0.13), vec3(0.47, 0.22, 0.47));
            add_dressed_stone(&mut stone, foot.with_y(0.39), vec3(0.4, 0.07, 0.4));
            // The two crossing sills and four quarter bars bear on
            // the same stones. Leave daylight between the braces.
            if z > 0. {
                beam(&mut oak, foot, vec3(-x, foot.y, -z), 0.4, 0.4);
            }
            beam(&mut oak, foot, vec3(0., 4.12, 0.), 0.34, 0.34);
        }
    }
    block(&mut oak, vec3(0., 2.52, 0.), vec3(0.82, 4.12, 0.82));
    oak.set_brush(TAR);
    for y in [0.98, 3.72, 4.28] {
        block(&mut oak, Vec3::Y * y, vec3(0.91, 0.14, 0.91));
    }
    (stone, oak)
}

pub(super) fn house() -> (MeshData, MeshData) {
    let mut wood = MeshData::default();
    let mut slate = MeshData::default();
    wood.set_brush(OAK);
    block(&mut wood, Vec3::Y * FLOOR, vec3(4.44, 0.35, 5.06));
    // Board both gables right up to the rafters and return the same
    // vertical boarding along the flanks. Raised battens cover the seams.
    let ridge = 11.7;
    for side in [-1., 1.] {
        for (out, count) in [(Vec3::Z * side, 12), (Vec3::X * side, 14)] {
            let along = Vec3::Y.cross(out);
            let gable = out.z != 0.;
            let half = count as f32 * 0.175;
            let face = out * if gable { 2.45 } else { 2.1 };
            let top = |x: f32| if gable { ridge - x.abs() } else { ridge - 2.1 };
            for i in 0..count {
                let a = i as f32 * 0.35 - half;
                let b = a + 0.35;
                let panel = [
                    vec2(a, FLOOR),
                    vec2(b, FLOOR),
                    vec2(b, top(b)),
                    vec2(a, top(a)),
                ];
                let tone = 5.7 + (i * 3 % 5) as f32 * 0.65;
                wood.set_brush([tone, tone * 0.79, tone * 0.59]);
                wood.quad(
                    panel.map(|p| face + along * p.x + Vec3::Y * p.y),
                    out,
                    panel.map(|p| p / 3.5),
                );
                let h = top(a) - FLOOR;
                wood.set_brush(OAK);
                block(
                    &mut wood,
                    (face + along * a).with_y(FLOOR + h * 0.5),
                    vec3(0.058, h, 0.058),
                );
            }
            wood.set_brush(TAR);
            block(
                &mut wood,
                face.with_y(FLOOR + 0.23),
                along.abs() * (2. * half) + out.abs() * 0.18 + Vec3::Y * 0.2,
            );
        }
        let peak = Vec3::Y * ridge;
        let eave = peak + vec3(2.5 * side, -2.5, 0.);
        beam(&mut slate, peak, eave, 0.25, 5.64);
        wood.set_brush(OAK);
        for end in [-2.83, 2.83] {
            beam(&mut wood, peak.with_z(end), eave.with_z(end), 0.29, 0.16);
        }
        // A little shutter under each eave makes a side-on mill readable.
        let hatch = vec3(2.16 * side, 7.72, 0.76);
        wood.set_brush(TAR);
        block(&mut wood, hatch, vec3(0.1, 1.18, 0.91));
        wood.set_brush(OAK);
        for i in -2..=2 {
            block(
                &mut wood,
                hatch + vec3(0.07 * side, i as f32 * 0.19, 0.),
                vec3(0.1, 0.12, 0.78),
            );
        }
    }
    block(&mut slate, Vec3::Y * ridge, vec3(0.32, 0.32, 5.88));

    // The little wheel at the end of the tail rolls tangentially to the
    // turning circle, with its axle pointing back at the post.
    let wheel = vec3(0., 0.39, 6.56);
    wood.set_brush(OAK);
    beam(&mut wood, vec3(0., FLOOR, 2.23), wheel, 0.26, 0.26);
    drum(
        &mut wood,
        wheel + Vec3::Z * 0.15,
        wheel + Vec3::Z * 0.36,
        0.44,
    );
    wood.set_brush(TAR);
    drum(
        &mut wood,
        wheel - Vec3::Z * 0.21,
        wheel + Vec3::Z * 0.41,
        0.11,
    );
    drum(&mut wood, SHAFT, SHAFT.with_z(-2.39), 0.23);
    (wood, slate)
}

pub(super) fn sails() -> (MeshData, MeshData) {
    let mut wood = MeshData::default();
    let mut cloth = MeshData::default();
    for (arm, repair) in [5, 3, 1, 4].into_iter().enumerate() {
        let stock = wood.positions.len();
        let sheet = cloth.positions.len();
        wood.set_brush(OAK);
        block(&mut wood, Vec3::Y * 3.25, vec3(0.2, 6.5, 0.2));

        // Draw one upright sail. Its trailing edge sits downwind of
        // the stock. Bend the hem in over a short batten on each sail.
        let edge = |i| {
            let width = if i == repair { 1.16 } else { 1.39 };
            vec3(width, 1.68 + i as f32 * 0.66, 0.27)
        };
        let at = |i, t: f32| {
            let p = edge(i);
            vec3(p.x * t, p.y, p.z * t)
        };
        let offset = Vec3::Z * 0.042;
        for i in 0..=7 {
            beam(
                &mut wood,
                at(i, 0.) + offset,
                edge(i) + offset,
                0.077,
                0.077,
            );
            if i == 7 {
                break;
            }
            beam(
                &mut wood,
                edge(i) + offset,
                edge(i + 1) + offset,
                0.063,
                0.063,
            );
            // Sew the repair into the two-sided canvas itself. There
            // is no decal to disappear or fight the sail at the gate.
            for (a, b, middle) in [(0., 0.18, false), (0.18, 0.86, true), (0.86, 1., false)] {
                let dye = if middle && i == repair {
                    MADDER
                } else if middle && arm % 2 == 0 && i == 6 - repair {
                    [1.38, 1.12, 1.07]
                } else {
                    LINEN
                };
                // A dark sewn seam at the batten and a little belly
                // in each bay make the ribs visible from the windward side.
                let section = |u: f32, t: f32| {
                    at(i, u).lerp(at(i + 1, u), t) + Vec3::Z * (t * (1. - t) * u * (1. - u))
                };
                for (lo, hi, tint) in [(0., 0.06, [0.64; 3]), (0.06, 0.5, dye), (0.5, 1., dye)] {
                    cloth.set_brush(tint);
                    let p = [
                        section(a, lo),
                        section(a, hi),
                        section(b, hi),
                        section(b, lo),
                    ];
                    cloth.quad(p, (p[1] - p[0]).cross(p[3] - p[0]), p.map(|v| v.xy() / 2.8));
                }
            }
        }
        let angle = Quat::from_rotation_z(arm as f32 * FRAC_PI_2);
        place(&mut wood, stock, Vec3::ZERO, angle);
        place(&mut cloth, sheet, Vec3::ZERO, angle);
    }
    wood.set_brush(TAR);
    drum(&mut wood, -Vec3::Z * 0.22, Vec3::Z * 0.2, 0.48);
    wood.set_brush(OAK);
    drum(&mut wood, -Vec3::Z * 0.32, Vec3::ZERO, 0.34);
    (wood, cloth)
}
