//! Metres from the timber joint for the rig, from the hook bend for a catch.
//! The player approaching from the bridge mouth sees the cane in profile.

use super::Catch;
use crate::city::{MeshData, add_oriented_box};
use bevy::{math::vec3, prelude::*};
use std::f32::consts::TAU;

pub(super) const BEND: Vec3 = vec3(3.25, -1.52, 0.);
const TIP: Vec3 = vec3(3.20, 0.84, 0.);
type Dye = [f32; 3];
const IRON: Dye = [0.085, 0.073, 0.057];
const HEMP: Dye = [0.76, 0.49, 0.21];
/// The rod itself is as grey as the bridge, and a little lighter.
const CANE: Dye = [0.24, 0.175, 0.082];
const LASHING: Dye = [0.20, 0.146, 0.063];
const TAR: Dye = [0.039, 0.018, 0.009];
const BRASS: Dye = [0.79, 0.43, 0.082];

// Centre and two radii. Their cross product points along the work.
type Section = (Vec3, Vec3, Vec3);

fn loft(mesh: &mut MeshData, dye: Dye, rings: &[Section]) {
    const N: u32 = 12;
    mesh.set_brush(dye);
    let first = mesh.positions.len() as u32;
    let last = rings.len() - 1;
    for (i, &(p, u, v)) in rings.iter().enumerate() {
        let start = first + i as u32 * N;
        for j in 0..N {
            let (s, c) = (j as f32 * TAU / N as f32).sin_cos();
            let at = |(centre, a, b): Section| centre + a * c + b * s;
            let along = at(rings[(i + 1).min(last)]) - at(rings[i.saturating_sub(1)]);
            mesh.vertex(at((p, u, v)), (v * c - u * s).cross(along), Vec2::ZERO);
            if i > 0 {
                let a = start + j;
                let b = start + (j + 1) % N;
                mesh.indices.extend([a - N, b - N, b, a - N, b, a]);
            }
        }
    }
    if rings[0].0 == rings[last].0 {
        return;
    }
    for i in [0, last] {
        for j in 0..N {
            let point = |k| Vec3::from_array(mesh.positions[(first + i as u32 * N + k) as usize]);
            let (p, a, b) = (rings[i].0, point(j), point((j + 1) % N));
            mesh.triangle(
                if i == 0 { [p, b, a] } else { [p, a, b] },
                [Vec2::ZERO; 3],
                false,
            );
        }
    }
}

fn wire(mesh: &mut MeshData, dye: Dye, radius: f32, normal: Vec3, path: &[Vec3]) {
    let mut rings = Vec::with_capacity(path.len());
    let last = path.len() - 1;
    let closed = path[0] == path[last];
    for (i, &p) in path.iter().enumerate() {
        let before = path[if closed && i == 0 {
            last - 1
        } else {
            i.saturating_sub(1)
        }];
        let after = path[if closed && i == last {
            1
        } else {
            (i + 1).min(last)
        }];
        let tangent = (p - before).normalize_or_zero() + (after - p).normalize_or_zero();
        rings.push((
            p,
            normal.cross(tangent).normalize() * radius,
            normal * radius,
        ));
    }
    loft(mesh, dye, &rings);
}

fn turn(mesh: &mut MeshData, dye: Dye, centre: Vec3, profile: &[(f32, f32)]) {
    let rings: Vec<_> = profile
        .iter()
        .map(|&(y, r)| (centre + Vec3::Y * y, Vec3::X * r, Vec3::NEG_Z * r))
        .collect();
    loft(mesh, dye, &rings);
}

fn hoop(mesh: &mut MeshData, dye: Dye, centre: Vec3, normal: Vec3, r: f32, bar: f32) {
    let across = Vec3::Y.cross(normal).normalize_or(Vec3::X);
    let up = normal.cross(across);
    let points: [_; 21] = std::array::from_fn(|i| {
        let (s, c) = (TAU * (i % 20) as f32 / 20.).sin_cos();
        centre + (across * c + up * s) * r
    });
    wire(mesh, dye, bar, normal, &points);
}

pub(super) fn rig() -> Mesh {
    let mut m = MeshData::default();
    // A projecting saddle dogged into the sill, three turns around both
    // the saddle and the cane. The sill stands 13 cm proud of the plaster.
    m.set_brush([0.145, 0.108, 0.055]);
    add_oriented_box(
        &mut m,
        vec3(0.17, -0.056, 0.),
        vec3(0.145, 0.067, 0.265),
        Vec2::X,
    );
    m.set_brush(IRON);
    for z in [-0.20, 0.20] {
        add_oriented_box(
            &mut m,
            vec3(0.17, -0.046, z),
            vec3(0.157, 0.025, 0.025),
            Vec2::X,
        );
    }
    let cane = [
        (vec3(0.068, 0.001, 0.), 0.058),
        (vec3(0.36, 0.16, 0.), 0.055),
        (vec3(0.94, 0.44, 0.), 0.046),
        (vec3(1.48, 0.67, 0.), 0.038),
        (vec3(1.99, 0.85, 0.), 0.032),
        (vec3(2.42, 0.97, 0.), 0.026),
        (vec3(2.73, 1.02, 0.), 0.023),
        (vec3(2.90, 1.01, 0.), 0.021),
        (vec3(3.04, 0.96, 0.), 0.018),
        (TIP, 0.016),
    ];
    loft(
        &mut m,
        CANE,
        &cane.map(|(p, r)| (p, Vec3::Y * r, Vec3::Z * r)),
    );
    for i in [1, 3, 5, 8] {
        let (p, r) = cane[i];
        let step = (cane[i + 1].0 - p).normalize() * 0.021;
        wire(&mut m, TAR, r * 1.16, Vec3::Z, &[p, p + step]);
    }
    for x in [0.163, 0.211, 0.259] {
        let h = 0.55 * x + 0.022;
        wire(
            &mut m,
            LASHING,
            0.018,
            Vec3::X,
            &[
                vec3(x, -0.137, -0.256),
                vec3(x, -0.137, 0.256),
                vec3(x, -0.113, 0.28),
                vec3(x, 0.004, 0.28),
                vec3(x, 0.028, 0.25),
                vec3(x, h - 0.05, 0.068),
                vec3(x, h, 0.039),
                vec3(x, h + 0.009, 0.),
                vec3(x, h, -0.039),
                vec3(x, h - 0.05, -0.068),
                vec3(x, 0.028, -0.25),
                vec3(x, 0.004, -0.28),
                vec3(x, -0.113, -0.28),
                vec3(x, -0.137, -0.256),
            ],
        );
    }

    // Solid cord so the line keeps its width from either approach.
    let eye = BEND + vec3(-0.05, 0.193, 0.);
    wire(
        &mut m,
        [0.16, 0.085, 0.035],
        0.012,
        Vec3::Z,
        &[TIP, eye + Vec3::Y * 0.024],
    );
    let float = TIP - Vec3::Y * 1.25;
    turn(
        &mut m,
        [0.95, 0.85, 0.61],
        float,
        &[(-0.144, 0.016), (-0.073, 0.061), (0., 0.081)],
    );
    turn(
        &mut m,
        [0.80, 0.043, 0.012],
        float,
        &[(-0.004, 0.082), (0.06, 0.065), (0.139, 0.015)],
    );
    turn(&mut m, TAR, float, &[(-0.009, 0.084), (0.009, 0.084)]);
    hoop(&mut m, IRON, eye, Vec3::Z, 0.027, 0.009);
    let hook = [
        (-0.05, 0.171, 0.012),
        (-0.05, 0.05, 0.012),
        (-0.043, 0.025, 0.012),
        (-0.025, 0.007, 0.012),
        (0., 0., 0.012),
        (0.025, 0.007, 0.011),
        (0.043, 0.025, 0.010),
        (0.05, 0.05, 0.008),
        (0.045, 0.095, 0.001),
    ];
    let rings: Vec<_> = hook
        .iter()
        .enumerate()
        .map(|(i, &(x, y, r))| {
            let (a, b, _) = hook[i.saturating_sub(1)];
            let (c, d, _) = hook[(i + 1).min(hook.len() - 1)];
            (
                BEND + vec3(x, y, 0.),
                vec3(b - d, c - a, 0.).normalize() * r,
                Vec3::Z * r,
            )
        })
        .collect();
    loft(&mut m, IRON, &rings);
    m.into_mesh()
}

pub(super) fn catch(catch: Catch) -> Mesh {
    let mut m = MeshData::default();
    match catch {
        Catch::Shoe => shoe(&mut m),
        Catch::Key => key(&mut m),
        Catch::Bottle => bottle(&mut m),
        Catch::Pail => pail(&mut m),
        Catch::Glove => glove(&mut m),
    }
    m.into_mesh()
}

// A loop over the iron in the plane across the hook.
fn loop_over(mesh: &mut MeshData, dye: Dye, drop: f32, width: f32) {
    wire(
        mesh,
        dye,
        0.009,
        Vec3::X,
        &[
            vec3(0., -drop, -width),
            vec3(0., 0.001, -0.024),
            vec3(0., 0.018, 0.),
            vec3(0., 0.001, 0.024),
            vec3(0., -drop, width),
        ],
    );
}

fn shoe(m: &mut MeshData) {
    // The heel still holds. The toe and the sole go their separate ways.
    let tilt = Quat::from_rotation_z(-0.49);
    let at = |x, y| tilt * vec3(x, y, 0.);
    let across = |(x, y, h, w)| (at(x, y), tilt * Vec3::Y * h, Vec3::Z * w);
    let leather = [0.48, 0.118, 0.032];
    loft(
        m,
        TAR,
        &[
            (-0.075, -0.208, 0.012, 0.029),
            (-0.047, -0.207, 0.020, 0.066),
            (0.057, -0.202, 0.016, 0.064),
            (0.137, -0.224, 0.014, 0.073),
            (0.225, -0.275, 0.011, 0.063),
            (0.262, -0.275, 0.008, 0.023),
        ]
        .map(across),
    );
    loft(
        m,
        leather,
        &[
            (-0.074, -0.142, 0.049, 0.032),
            (-0.039, -0.135, 0.065, 0.068),
            (0.075, -0.142, 0.060, 0.067),
            (0.152, -0.147, 0.044, 0.077),
            (0.233, -0.141, 0.039, 0.061),
            (0.279, -0.132, 0.018, 0.018),
        ]
        .map(across),
    );
    let ankle = |(y, r)| (at(0.002, y), tilt * Vec3::X * r, Vec3::NEG_Z * r * 0.92);
    loft(
        m,
        leather,
        &[(-0.158, 0.081), (-0.093, 0.07), (-0.049, 0.074)].map(ankle),
    );
    loft(m, TAR, &[(-0.054, 0.076), (-0.045, 0.077)].map(ankle));
    loop_over(m, [0.26, 0.064, 0.017], 0.072, 0.051);
    for x in [0.084, 0.11] {
        let p = at(x, -0.094);
        wire(
            m,
            HEMP,
            0.006,
            tilt * Vec3::X,
            &[
                p + tilt * vec3(0., -0.04, -0.063),
                p + tilt * Vec3::Y * 0.018,
                p + tilt * vec3(0., -0.04, 0.063),
            ],
        );
    }
}

fn key(m: &mut MeshData) {
    // Turn the bow across the iron so the hook passes through its opening.
    hoop(
        m,
        BRASS,
        vec3(0., -0.032, 0.),
        vec3(-0.6, 0., 0.8),
        0.056,
        0.016,
    );
    turn(
        m,
        BRASS,
        Vec3::ZERO,
        &[(-0.368, 0.011), (-0.352, 0.019), (-0.087, 0.019)],
    );
    for y in [-0.273, -0.13, -0.11] {
        turn(
            m,
            [0.48, 0.21, 0.03],
            Vec3::Y * y,
            &[(-0.007, 0.026), (0.007, 0.026)],
        );
    }
    m.set_brush(BRASS);
    for (y, span) in [(-0.30, 0.067), (-0.339, 0.089)] {
        add_oriented_box(
            m,
            vec3(span * 0.5, y, 0.),
            vec3(span * 0.5, 0.012, 0.014),
            Vec2::X,
        );
    }
}

fn bottle(m: &mut MeshData) {
    loop_over(m, HEMP, 0.124, 0.04);
    let green = [0.027, 0.246, 0.148];
    turn(
        m,
        green,
        Vec3::ZERO,
        &[
            (-0.362, 0.071),
            (-0.345, 0.086),
            (-0.227, 0.09),
            (-0.19, 0.076),
            (-0.147, 0.032),
            (-0.081, 0.033),
            (-0.08, 0.045),
            (-0.059, 0.045),
        ],
    );
    turn(
        m,
        [0.43, 0.205, 0.068],
        Vec3::ZERO,
        &[(-0.061, 0.028), (-0.039, 0.032)],
    );
    turn(m, HEMP, Vec3::ZERO, &[(-0.131, 0.039), (-0.097, 0.042)]);
}

fn pail(m: &mut MeshData) {
    let copper = [0.63, 0.19, 0.069];
    turn(
        m,
        copper,
        Vec3::ZERO,
        &[
            (-0.35, 0.096),
            (-0.34, 0.104),
            (-0.147, 0.137),
            (-0.14, 0.129),
            (-0.15, 0.122),
            (-0.334, 0.093),
        ],
    );
    for (y, r) in [(-0.325, 0.106), (-0.151, 0.135)] {
        hoop(m, [0.26, 0.064, 0.02], Vec3::Y * y, Vec3::Y, r, 0.009);
    }
    let bail: [_; 13] = std::array::from_fn(|i| {
        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
        vec3(0.104 * c, -0.17 + 0.188 * s, 0.09 * c)
    });
    wire(m, IRON, 0.01, vec3(-0.09, 0., 0.104).normalize(), &bail);
}

fn glove(m: &mut MeshData) {
    loop_over(m, TAR, 0.062, 0.029);
    let grey = [0.39, 0.405, 0.42];
    let palm = |(y, w, d)| (Vec3::Y * y, Vec3::X * w, Vec3::NEG_Z * d);
    loft(
        m,
        grey,
        &[
            (-0.251, 0.065, 0.022),
            (-0.211, 0.079, 0.037),
            (-0.132, 0.058, 0.03),
            (-0.092, 0.072, 0.033),
            (-0.052, 0.088, 0.04),
        ]
        .map(palm),
    );
    loft(
        m,
        [0.172, 0.182, 0.20],
        &[(-0.089, 0.078, 0.037), (-0.053, 0.091, 0.045)].map(palm),
    );
    loft(
        m,
        [0.76, 0.75, 0.68],
        &[(-0.077, 0.086, 0.043), (-0.069, 0.09, 0.045)].map(palm),
    );
    // Unequal fingers curl a little towards the palm. Separate the tips
    // so the spread reads against the passage even at walking distance.
    for (i, len) in [0.111_f32, 0.125, 0.114, 0.083].into_iter().enumerate() {
        let x = (i as f32 - 1.5) * 0.035;
        let finger = |(t, r): (f32, f32)| {
            (
                vec3(x * (1. + 0.39 * t), -0.23 - len * t, -0.046 * t * t),
                Vec3::X * r,
                Vec3::Z * r,
            )
        };
        loft(
            m,
            grey,
            &[(0., 0.021), (0.51, 0.018), (0.92, 0.014), (1., 0.007)].map(finger),
        );
    }
    wire(
        m,
        grey,
        0.022,
        Vec3::Z,
        &[
            vec3(-0.045, -0.165, 0.),
            vec3(-0.087, -0.196, 0.),
            vec3(-0.12, -0.239, 0.),
            vec3(-0.126, -0.259, 0.),
        ],
    );
}
