//! A bay in working harness. All the measures are in metres from the
//! road, facing -Z. Bake the coat, tack and wheel timber into the meshes
//! once. Only the joints move.
use super::super::dogs::geometry::{Section as S, Surface};
use super::team::{RADIUS, STRIDE};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const BAY: Vec3 = Vec3::new(0.55, 0.30, 0.145);
const MANE: Vec3 = Vec3::new(0.112, 0.073, 0.057);
const LEATHER: Vec3 = Vec3::new(0.205, 0.103, 0.059);
const BRASS: Vec3 = Vec3::new(0.82, 0.565, 0.245);
const FLAX: Vec3 = Vec3::new(0.90, 0.805, 0.645);
const ASH: Vec3 = Vec3::new(0.57, 0.355, 0.156);
const IRON: Vec3 = Vec3::new(0.18, 0.16, 0.14);
const POLL: Vec3 = Vec3::new(0., 1.86, -1.02);
const DOCK: Vec3 = Vec3::new(0., 1.46, 0.86);
pub(super) const HITCH: Vec3 = Vec3::new(0., 0.76, 1.34);

pub(super) struct Forms {
    pub body: Handle<Mesh>,
    pub head: Handle<Mesh>,
    pub jaw: Handle<Mesh>,
    pub tail: Handle<Mesh>,
    pub upper: [Handle<Mesh>; 2],
    pub lower: [Handle<Mesh>; 2],
    pub hoof: Handle<Mesh>,
    pub shafts: Handle<Mesh>,
    pub wheel: Handle<Mesh>,
}

impl Forms {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            body: meshes.add(body().finish()),
            head: meshes.add(head().finish()),
            jaw: meshes.add(jaw().finish()),
            tail: meshes.add(tail().finish()),
            upper: [false, true].map(|rear| meshes.add(upper(rear).finish())),
            lower: [false, true].map(|rear| meshes.add(lower(rear).finish())),
            hoof: meshes.add(hoof().finish()),
            shafts: meshes.add(shafts().finish()),
            wheel: meshes.add(wheel().finish()),
        }
    }
}

fn oval(s: &mut Surface, centre: Vec3, radii: Vec3, color: Vec3) {
    s.ellipsoid(centre, radii, Quat::IDENTITY, 10, 6, |_| color);
}

fn rod(s: &mut Surface, a: Vec3, b: Vec3, width: f32, color: Vec3) {
    let dir = (b - a).normalize();
    let u = dir.any_orthonormal_vector();
    let end = |center| S {
        center,
        radii: Vec2::splat(width),
    };
    s.tube(&[end(a), end(b)], u, dir.cross(u), 8, 1, |_| color);
}

/// A closed, elliptical band. The two radii are in the plane of the band
/// and across it, so the same sweep makes a flat strap or an iron tyre.
fn band(s: &mut Surface, centre: Vec3, u: Vec3, v: Vec3, width: f32, depth: f32, color: Vec3) {
    const A: u32 = 32;
    const B: u32 = 8;
    let axis = u.cross(v).normalize();
    let base = s.positions.len() as u32;
    for i in 0..A {
        let (y, x) = (TAU * i as f32 / A as f32).sin_cos();
        let outward = (u * (x / u.length_squared()) + v * (y / v.length_squared())).normalize();
        for j in 0..B {
            let (z, r) = (TAU * j as f32 / B as f32).sin_cos();
            let p = centre + u * x + v * y + outward * (r * width) + axis * (z * depth);
            s.vertex(p, outward * (r / width) + axis * (z / depth), color);
        }
    }
    for i in 0..A {
        for j in 0..B {
            let at = |i, j| base + (i % A) * B + j % B;
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            s.indices.extend([a, b, c, b, d, c]);
        }
    }
}

fn wheel() -> Surface {
    let mut s = Surface::default();
    let rim = RADIUS - 0.057;
    band(
        &mut s,
        Vec3::ZERO,
        Vec3::Y * rim,
        Vec3::Z * rim,
        0.041,
        0.05,
        ASH,
    );
    let tyre = RADIUS - 0.016;
    band(
        &mut s,
        Vec3::ZERO,
        Vec3::Y * tyre,
        Vec3::Z * tyre,
        0.016,
        0.05,
        IRON,
    );
    for spoke in 0..12 {
        let (y, z) = (spoke as f32 * TAU / 12.).sin_cos();
        let dir = Vec3::new(0., y, z);
        let timber = if spoke == 0 { ASH * 0.75 } else { ASH * 1.1 };
        rod(&mut s, dir * 0.055, dir * rim, 0.023, timber);
    }
    rod(&mut s, Vec3::NEG_X * 0.113, Vec3::X * 0.113, 0.096, ASH);
    rod(&mut s, Vec3::NEG_X * 0.132, Vec3::X * 0.132, 0.056, IRON);
    s
}

#[test]
fn road_cart_wheel_has_timber_from_hub_to_rim_and_a_matching_rolling_radius() {
    let mesh = wheel();
    let radius = mesh
        .positions
        .iter()
        .map(|p| p[1].hypot(p[2]))
        .fold(0., f32::max);
    assert!((radius - RADIUS).abs() < 0.0001);
    // Count directions with a triangle spanning the gap. A tyre and
    // hub alone can rotate correctly without any visible motion.
    let mut spokes = [false; 12];
    for face in mesh.indices.chunks_exact(3) {
        let points =
            [face[0], face[1], face[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
        if points.iter().any(|p| p.length() < 0.12)
            && let Some(p) = points.iter().find(|p| p.length() > 0.42)
        {
            let sector = (p.y.atan2(p.z) * 12. / TAU).round() as i32;
            spokes[sector.rem_euclid(12) as usize] = true;
        }
    }
    assert!(spokes.into_iter().all(|present| present));
}

fn shafts() -> Surface {
    let mut s = Surface::default();
    let end = Vec3::X * 0.61;
    rod(&mut s, HITCH - end, HITCH + end, 0.056, ASH);
    for side in [-1., 1.] {
        let rear = HITCH + side * end;
        let tip = Vec3::new(0.475 * side, 1.13, -0.63);
        rod(&mut s, rear, tip, 0.043, ASH * 1.14);
        rod(&mut s, tip, tip.lerp(rear, 0.065), 0.048, IRON);
        rod(
            &mut s,
            tip,
            Vec3::new(0.30 * side, 1.21, -0.74),
            0.034,
            LEATHER,
        );
        rod(
            &mut s,
            rear.lerp(tip, 0.60),
            Vec3::new(0.394 * side, 1.29, 0.15),
            0.026,
            LEATHER,
        );
        oval(&mut s, tip, Vec3::splat(0.053), BRASS);
    }
    s
}

fn body() -> Surface {
    let mut s = Surface::default();
    let coat = |p: Vec3| BAY * (0.91 + 0.20 * (p.y - 0.8) + 0.025 * (p.z * 16.).cos());
    s.tube(
        &[
            S::new(0., 1.15, -0.94, 0.12, 0.14),
            S::new(0., 1.19, -0.78, 0.305, 0.335),
            S::new(0., 1.235, -0.54, 0.365, 0.411),
            S::new(0., 1.16, -0.09, 0.39, 0.418),
            S::new(0., 1.195, 0.29, 0.342, 0.355),
            S::new(0., 1.23, 0.62, 0.383, 0.394),
            S::new(0., 1.22, 0.85, 0.293, 0.303),
            S::new(0., 1.25, 0.95, 0.135, 0.16),
        ],
        Vec3::X,
        Vec3::Y,
        20,
        3,
        coat,
    );
    s.tube(
        &[
            S::new(0., 1.12, -0.59, 0.30, 0.32),
            S::new(0., 1.43, -0.645, 0.295, 0.343),
            S::new(0., 1.65, -0.752, 0.228, 0.298),
            S::new(0., 1.857, -0.929, 0.158, 0.229),
            S::new(0., 1.958, -1.053, 0.085, 0.14),
        ],
        Vec3::X,
        Vec3::Z,
        16,
        3,
        coat,
    );
    // A ridge of dark hair, falling in uneven locks on the near side.
    s.tube(
        &[
            S::new(0., 1.51, -0.33, 0.077, 0.125),
            S::new(0., 1.71, -0.483, 0.094, 0.115),
            S::new(0., 1.89, -0.70, 0.083, 0.124),
            S::new(0., 2.01, -0.99, 0.058, 0.103),
        ],
        Vec3::X,
        Vec3::Z,
        10,
        3,
        |_| MANE,
    );
    for i in 0..7 {
        let t = i as f32 / 6.;
        let y = 1.99 - 0.36 * t;
        let z = -0.96 + 0.58 * t;
        s.tube(
            &[
                S::new(0.045, y, z, 0.056, 0.09),
                S::new(0.142 + 0.05 * t, y - 0.087, z - 0.025, 0.055, 0.09),
                S::new(
                    0.18 + 0.09 * t,
                    y - 0.21 + 0.035 * (i % 2) as f32,
                    z - 0.095,
                    0.015,
                    0.016,
                ),
            ],
            Vec3::X,
            Vec3::Z,
            7,
            2,
            |_| MANE * (1. + 0.08 * (i % 3) as f32),
        );
    }
    // A stuffed collar, bound in hide and edged with a lighter hame.
    let collar = Vec3::new(0., 1.342, -0.741);
    let up = Vec3::new(0., 0.382, 0.242);
    band(&mut s, collar, Vec3::X * 0.36, up, 0.072, 0.093, LEATHER);
    band(
        &mut s,
        collar + Vec3::new(0., 0.026, -0.043),
        Vec3::X * 0.397,
        up * 1.1,
        0.035,
        0.034,
        BRASS,
    );
    band(
        &mut s,
        Vec3::new(0., 1.165, 0.13),
        Vec3::X * 0.381,
        Vec3::Y * 0.411,
        0.023,
        0.054,
        LEATHER,
    );
    for side in [-1., 1.] {
        oval(
            &mut s,
            Vec3::new(side * 0.394, 1.255, 0.13),
            Vec3::new(0.02, 0.047, 0.062),
            BRASS,
        );
    }
    s
}

// Face sections run from the poll towards the muzzle. UP is the outward
// direction of the bridge of the nose.
const UP: Vec3 = Vec3::new(0., 0.6, -0.8);
fn face(t: f32) -> Vec3 {
    Vec3::new(0., 0.08 - 0.8 * t, -0.02 - 0.6 * t)
}

fn head() -> Surface {
    let mut s = Surface::default();
    let ring = |t, x, y| S {
        center: face(t),
        radii: Vec2::new(x, y),
    };
    s.tube(
        &[
            ring(-0.09, 0.09, 0.075),
            ring(0.035, 0.16, 0.154),
            ring(0.165, 0.17, 0.168),
            ring(0.31, 0.135, 0.15),
            ring(0.51, 0.102, 0.106),
            ring(0.62, 0.119, 0.121),
            ring(0.692, 0.119, 0.104),
            ring(0.737, 0.082, 0.065),
        ],
        Vec3::X,
        UP,
        24,
        3,
        |p| {
            let along = (p - face(0.)).dot(Vec3::new(0., -0.8, -0.6));
            let blaze =
                p.x.abs() < 0.033 + 0.011 * (along * 15.).sin() && (p - face(0.)).dot(UP) > 0.073;
            if blaze && along < 0.58 {
                FLAX
            } else {
                BAY.lerp(LEATHER, ((along - 0.47) * 3.1).clamp(0., 1.))
            }
        },
    );
    for side in [-1., 1.] {
        let ear = |y, z, x, a, b| S::new(x * side, y, z, a, b);
        s.tube(
            &[
                ear(0.105, 0.031, 0.09, 0.052, 0.072),
                ear(0.205, 0.03, 0.118, 0.049, 0.063),
                ear(0.31, -0.01, 0.132, 0.012, 0.017),
            ],
            Vec3::X,
            Vec3::Z,
            10,
            3,
            |p| if p.z < 0. && p.y > 0.17 { LEATHER } else { BAY },
        );
        let eye = face(0.16) + UP * 0.081 + Vec3::X * (side * 0.145);
        oval(&mut s, eye, Vec3::new(0.027, 0.034, 0.043), MANE);
        oval(
            &mut s,
            eye + Vec3::new(0.013 * side, 0., -0.008),
            Vec3::new(0.018, 0.025, 0.029),
            Vec3::splat(0.03),
        );
        oval(
            &mut s,
            eye + Vec3::new(0.029 * side, 0.01, -0.013),
            Vec3::splat(0.0065),
            FLAX,
        );
        oval(
            &mut s,
            face(0.642) + UP * 0.092 + Vec3::X * (side * 0.081),
            Vec3::new(0.027, 0.029, 0.026),
            MANE,
        );
        let buckle = face(0.51) + Vec3::X * (side * 0.117);
        let cheek = face(0.23) + Vec3::X * (side * 0.171) - UP * 0.030;
        rod(
            &mut s,
            Vec3::new(side * 0.13, 0.118, 0.073),
            cheek,
            0.016,
            LEATHER,
        );
        rod(&mut s, cheek, buckle, 0.015, LEATHER);
        oval(&mut s, buckle, Vec3::splat(0.025), BRASS);
    }
    band(
        &mut s,
        face(0.51),
        Vec3::X * 0.109,
        UP * 0.124,
        0.015,
        0.025,
        LEATHER,
    );
    band(
        &mut s,
        face(0.051),
        Vec3::X * 0.161,
        UP * 0.16,
        0.012,
        0.018,
        LEATHER,
    );
    s
}

fn jaw() -> Surface {
    let mut s = Surface::default();
    let ring = |t, x, y| S {
        center: face(t) - UP * 0.10,
        radii: Vec2::new(x, y),
    };
    s.tube(
        &[
            ring(0.18, 0.12, 0.095),
            ring(0.37, 0.115, 0.096),
            ring(0.55, 0.084, 0.06),
            ring(0.66, 0.095, 0.057),
            ring(0.704, 0.067, 0.035),
        ],
        Vec3::X,
        UP,
        12,
        2,
        |p| if p.y < -0.397 { LEATHER } else { BAY * 0.90 },
    );
    s
}

fn tail() -> Surface {
    let mut s = Surface::default();
    s.tube(
        &[
            S::new(0., 0., 0., 0.085, 0.088),
            S::new(0., -0.164, 0.14, 0.092, 0.103),
            S::new(0., -0.53, 0.21, 0.086, 0.085),
            S::new(0., -0.92, 0.22, 0.109, 0.08),
            S::new(0., -1.19, 0.28, 0.044, 0.036),
        ],
        Vec3::X,
        Vec3::Z,
        12,
        3,
        |p| MANE * (1.12 + 0.16 * (p.x * 105.).cos()),
    );
    s
}

fn bones(rear: bool) -> (f32, f32) {
    if rear { (0.608, 0.483) } else { (0.59, 0.46) }
}

fn upper(rear: bool) -> Surface {
    let (a, _) = bones(rear);
    let mut s = Surface::default();
    let bow = if rear { -0.123 } else { 0.079 };
    s.tube(
        &[
            S::new(0., 0.167, 0., 0.128, 0.182),
            S::new(0., 0., 0., 0.173, 0.22),
            S::new(0., -0.207, bow, 0.142, 0.163),
            S::new(0., -0.428, bow * 0.52, 0.079, 0.092),
            S::new(0., -a, 0., 0.074, 0.084),
            S::new(0., -a - 0.044, 0., 0.060, 0.053),
        ],
        Vec3::X,
        Vec3::Z,
        12,
        2,
        |p| BAY * (1. + p.y * 0.41),
    );
    s
}

fn lower(rear: bool) -> Surface {
    let (_, b) = bones(rear);
    let mut s = Surface::default();
    s.tube(
        &[
            S::new(0., 0.048, 0., 0.064, 0.071),
            S::new(0., -0.022, 0., 0.074, 0.078),
            S::new(0., -0.16, 0., 0.05, 0.061),
            S::new(0., -b + 0.07, 0., 0.055, 0.06),
            S::new(0., -b, 0., 0.069, 0.072),
            S::new(0., -b - 0.054, 0., 0.066, 0.072),
        ],
        Vec3::X,
        Vec3::Z,
        10,
        2,
        |p| BAY.lerp(MANE, (-p.y * 1.67 + 0.22).clamp(0., 1.)),
    );
    s
}

fn hoof() -> Surface {
    let mut s = Surface::default();
    // Fetlock feather overlapping a flared hoof with a flat iron sole.
    s.tube(
        &[
            S::new(0., 0., -0.015, 0.094, 0.115),
            S::new(0., 0.02, -0.015, 0.094, 0.115),
            S::new(0., 0.109, 0.018, 0.074, 0.086),
        ],
        Vec3::X,
        Vec3::Z,
        12,
        1,
        |p| if p.y < 0.015 { IRON } else { MANE * 1.48 },
    );
    s.tube(
        &[
            S::new(0., 0.08, 0.029, 0.096, 0.10),
            S::new(0., 0.131, 0.032, 0.094, 0.101),
            S::new(0., 0.217, 0.036, 0.066, 0.071),
        ],
        Vec3::X,
        Vec3::Z,
        12,
        2,
        |p| FLAX * (0.85 + 0.103 * (p.x * 142.).cos()),
    );
    s
}

pub(super) struct Pose {
    pub body: Transform,
    pub head: Transform,
    pub jaw: Transform,
    pub tail: Transform,
    pub legs: [[Transform; 3]; 4],
}

impl Pose {
    pub fn new(phase: f32, walk: f32, clock: f32) -> Self {
        let beat = phase * TAU;
        let idle = 1.0 - walk;
        let rise = 0.017 * (beat * 2.).sin() * walk;
        let nod =
            -0.046 * walk * (1. + (beat * 2.).cos()) - idle * (0.13 + 0.032 * (clock * 1.35).sin());
        let chew = idle * (0.5 + 0.5 * (clock * 5.7).sin());
        Self {
            body: Transform::from_xyz(0., rise, 0.),
            head: Transform::from_translation(POLL).with_rotation(Quat::from_rotation_x(nod)),
            jaw: Transform::from_xyz(chew * 0.016, 0., 0.)
                .with_rotation(Quat::from_rotation_x(-chew * 0.05)),
            tail: Transform::from_translation(DOCK).with_rotation(Quat::from_rotation_z(
                0.114 * beat.sin() * walk + 0.12 * (clock * 1.21).sin() * idle,
            )),
            legs: std::array::from_fn(|i| leg(i, phase, walk, rise)),
        }
    }
}

/// Four beats, left hind → left fore → right hind → right fore.
/// While bearing weight the hoof travels back one metre per metre the
/// horse travels forward. Only the return arc comes off the pavement.
fn leg(index: usize, phase: f32, walk: f32, rise: f32) -> [Transform; 3] {
    const DUTY: f32 = 0.64;
    let rear = index >= 2;
    let x = if index.is_multiple_of(2) {
        -0.209
    } else {
        0.209
    };
    let z = if rear { 0.579 } else { -0.569 };
    let p = (phase + [0.75, 0.25, 0., 0.5][index]).fract();
    let t = ((p - DUTY) / (1. - DUTY)).max(0.);
    let step = if p < DUTY {
        p - DUTY * 0.5
    } else {
        DUTY * (0.5 - t * t * (3. - 2. * t))
    };
    let sweep = STRIDE * step * walk;
    let lift = 0.148 * (PI * t).sin().powi(2) * walk;
    let hoof = Vec3::new(x, lift, z + sweep);
    let fetlock = hoof + Vec3::new(0., 0.164, 0.035);
    let top = Vec3::new(x, 1.185 + rise - 0.22 * sweep * sweep, z + 0.48 * sweep);

    // Keep the shank and cannon rigid. A front knee folds forward, a
    // hind hock backward. Both meet the grounded hoof at the fetlock.
    let (a, b) = bones(rear);
    let span = fetlock - top;
    let axis = span.normalize();
    let reach = (a * a - b * b + span.length_squared()) / (2. * span.length());
    let bend = (a * a - reach * reach).max(0.).sqrt();
    let knee = top + axis * reach + Vec3::X.cross(axis) * (if rear { -bend } else { bend });
    let bone = |from: Vec3, to: Vec3| {
        Transform::from_translation(from).with_rotation(Quat::from_rotation_arc(
            Vec3::NEG_Y,
            (to - from).normalize(),
        ))
    };
    [
        bone(top, knee),
        bone(knee, fetlock),
        Transform::from_translation(hoof),
    ]
}
