//! +X points along the bill, +Z across the wings. Colours are linear.

use super::{BatchScratch, Pose};
use bevy::{math::vec3, prelude::*};
use std::f32::consts::FRAC_1_SQRT_2 as DIAGONAL;

const COAL: Vec3 = vec3(0.014, 0.017, 0.026);
const MANTLE: Vec3 = vec3(0.030, 0.042, 0.072);
const INK: Vec3 = vec3(0.009, 0.011, 0.016);
const HORN: Vec3 = vec3(0.043, 0.045, 0.052);

struct Plumage<'a>(&'a mut BatchScratch);

impl Plumage<'_> {
    fn vertex(&mut self, frame: Transform, at: Vec3, normal: Vec3, tint: Vec3) {
        self.0.positions.push((frame * at).to_array());
        self.0.normals.push((frame.rotation * normal).to_array());
        self.0.colors.push(tint.extend(1.0).to_array());
        self.0.uvs.push([0.0; 2]);
    }

    // Closed sections along X. Each row gives X, rise and the two radii.
    // Each end comes to one point, including the bent tip of the bill.
    fn shell(&mut self, frame: Transform, profile: &[[f32; 4]], tint: Vec3) {
        const RING: [(f32, f32); 8] = [
            (1., 0.),
            (DIAGONAL, DIAGONAL),
            (0., 1.),
            (-DIAGONAL, DIAGONAL),
            (-1., 0.),
            (-DIAGONAL, -DIAGONAL),
            (0., -1.),
            (DIAGONAL, -DIAGONAL),
        ];
        let start = self.0.positions.len() as u32;
        let last = profile.len() - 1;
        let tip = |i: usize| vec3(profile[i][0], profile[i][1], 0.);
        self.vertex(frame, tip(0), Vec3::NEG_X, tint);
        for i in 1..last {
            let first = self.0.positions.len() as u32;
            let [_, _, h, w] = profile[i];
            for (j, (c, s)) in RING.into_iter().enumerate() {
                let at = |[x, y, ry, rz]: [f32; 4]| vec3(x, y + c * ry, s * rz);
                let slope = at(profile[i + 1]) - at(profile[i - 1]);
                let normal = vec3(0., -s * h, c * w).cross(slope).normalize();
                self.vertex(frame, at(profile[i]), normal, tint * (0.87 + c * 0.13));
                let a = first + j as u32;
                let b = first + (j as u32 + 1) % 8;
                if i == 1 {
                    self.0.indices.extend([start, b, a]);
                } else {
                    self.0.indices.extend([a - 8, b - 8, a, b - 8, b, a]);
                }
                if i + 1 == last {
                    self.0.indices.extend([a, b, first + 8]);
                }
            }
        }
        self.vertex(frame, tip(last), Vec3::X, tint);
    }

    fn oval(&mut self, frame: Transform, r: Vec3, colour: Vec3) {
        let side = r * DIAGONAL;
        self.shell(
            frame,
            &[
                [-r.x, 0., 0., 0.],
                [-side.x, 0., side.y, side.z],
                [0., 0., r.y, r.z],
                [side.x, 0., side.y, side.z],
                [r.x, 0., 0., 0.],
            ],
            colour,
        );
    }

    fn shaft(&mut self, from: Vec3, to: Vec3, radius: f32, tint: Vec3) {
        let frame = Transform::from_translation(from.midpoint(to))
            .with_rotation(Quat::from_rotation_arc(Vec3::X, (to - from).normalize()));
        self.oval(frame, vec3(from.distance(to) * 0.55, radius, radius), tint);
    }

    fn feather(&mut self, from: Vec3, to: Vec3, normal: Vec3, width: f32, tint: Vec3) {
        let x = (to - from).normalize();
        let y = normal.cross(x).normalize();
        let frame = Transform::from_translation(from)
            .with_rotation(Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))));
        let l = from.distance(to);
        self.shell(
            frame,
            &[
                [0., 0., 0., 0.],
                [l * 0.27, 0., width, width * 0.31],
                [l * 0.80, 0., width * 0.82, width * 0.15],
                [l, 0., 0., 0.],
            ],
            tint,
        );
    }

    fn head(&mut self, frame: Transform, gape: f32, close: bool) {
        self.oval(frame, vec3(0.085, 0.073, 0.068), COAL);
        self.shell(
            frame,
            &[
                [0.032, 0.004, 0., 0.],
                [0.055, 0.003, 0.032, 0.036],
                [0.098, 0.005, 0.021, 0.024],
                [0.131, -0.005, 0.012, 0.013],
                [0.146, -0.024, 0., 0.],
            ],
            HORN,
        );
        let jaw = frame
            * Transform::from_xyz(0.047, -0.019, 0.)
                .with_rotation(Quat::from_rotation_z(-0.41 * gape));
        self.shell(
            jaw,
            &[
                [-0.015, 0., 0., 0.],
                [0.012, -0.004, 0.014, 0.028],
                [0.058, -0.002, 0.009, 0.015],
                [0.092, 0.004, 0., 0.],
            ],
            INK,
        );
        if close {
            for s in [-1.0, 1.0] {
                let eye = frame * Transform::from_xyz(0.035, 0.010, s * 0.059);
                self.oval(eye, vec3(0.014, 0.014, 0.009), HORN);
                self.oval(
                    eye * Transform::from_xyz(0.001, 0., s * 0.004),
                    Vec3::splat(0.010),
                    INK * 0.32,
                );
                self.oval(
                    eye * Transform::from_xyz(0.005, 0.004, s * 0.013),
                    Vec3::splat(0.003),
                    Vec3::splat(0.81),
                );
            }
        }
    }

    fn wing(&mut self, body: Transform, side: f32, spread: f32, beat: f32) {
        // The wrist flexes below the arm on the downstroke. The trailing
        // secondaries open from the flank, the long fingers from the wrist.
        let shoulder = vec3(0.070, 0.042, side * 0.072);
        let radial = |a: f32| vec3(0., a.sin(), side * a.cos());
        let arm = radial(beat);
        let hand = radial(beat * 1.16 - 0.18);
        let wrist = shoulder + arm * 0.28 + Vec3::X * 0.034;
        let normal =
            body.rotation * (Vec3::Z * side).lerp(vec3(0., beat.cos(), -side * beat.sin()), spread);
        for i in 0..6 {
            let u = i as f32 / 5.0;
            let base = shoulder.lerp(wrist, u);
            let tip = base + arm * 0.045 - Vec3::X * (0.25 + 0.06 * u);
            let closed = vec3(-0.125 - 0.088 * u, -0.065 + 0.12 * u, side * 0.085);
            self.feather(
                body * (shoulder - Vec3::X * 0.045).lerp(base, spread),
                body * closed.lerp(tip, spread),
                normal,
                0.048,
                MANTLE * (0.75 + 0.2 * u),
            );
        }
        for i in 0..7 {
            let u = i as f32 / 6.0;
            let tip = wrist
                + hand * (0.34 - 0.15 * (2.0 * u - 1.35).powi(2))
                + Vec3::X * (0.33 * u - 0.30);
            let closed = vec3(-0.194 - 0.1 * u, 0.046 - 0.086 * u, side * 0.082);
            self.feather(
                body * vec3(-0.048, 0.014, side * 0.099)
                    .lerp(wrist - Vec3::X * (0.15 * (1.0 - u)), spread),
                body * closed.lerp(tip, spread),
                normal,
                0.036,
                COAL.lerp(MANTLE, u * 0.55),
            );
        }
        self.feather(
            body * (shoulder + Vec3::X * 0.023),
            body * vec3(-0.175, 0.015, side * 0.108)
                .lerp(wrist + hand * 0.115 - Vec3::X * 0.055, spread),
            normal,
            0.080,
            MANTLE,
        );
    }
}

pub(super) fn draw(batch: &mut BatchScratch, pose: Pose, close: bool) {
    let mut p = Plumage(batch);
    let upright = Transform::from_translation(pose.feet)
        .with_rotation(Quat::from_rotation_y(-pose.facing.to_angle()));
    let root = Transform::from_xyz(0., 0.2, 0.).with_rotation(pose.tumble);
    let root = upright * root * Transform::from_xyz(0., -0.2, 0.);
    let Pose {
        peck, spread, beat, ..
    } = pose;
    let body = root
        * Transform::from_xyz(0., 0.213 - 0.032 * peck, 0.).with_rotation(Quat::from_rotation_z(
            0.29 * (1.0 - spread) + pose.pitch - 0.52 * peck,
        ));
    p.shell(
        body,
        &[
            [-0.228, 0.010, 0., 0.],
            [-0.163, 0.010, 0.056, 0.054],
            [-0.066, 0.006, 0.094, 0.084],
            [0.028, -0.009, 0.109, 0.089],
            [0.103, 0.001, 0.092, 0.075],
            [0.157, 0.012, 0., 0.],
        ],
        COAL,
    );
    for i in -3..=3 {
        let u = i as f32 / 3.0;
        p.feather(
            body * vec3(-0.122, 0.011, u * 0.038),
            body * vec3(
                -0.415 + 0.073 * u.abs(),
                0.012,
                u * (0.070 + 0.043 * spread),
            ),
            body.rotation * Vec3::Y,
            0.032,
            COAL.lerp(MANTLE, u.abs() * 0.45),
        );
    }
    let crown = (root * vec3(0.149, 0.357 + pose.call * 0.022, 0.))
        .lerp(body * vec3(0.206, 0.051, 0.), spread)
        .lerp(root * vec3(0.236, 0.14, 0.), peck);
    p.shaft(body * vec3(0.053, 0.005, 0.), crown, 0.082, COAL);
    let skull = Transform::from_translation(crown).with_rotation(
        root.rotation
            * Quat::from_rotation_y(pose.look)
            * Quat::from_rotation_z(pose.call * 0.28 - peck * 0.98 + pose.pitch * 0.5),
    );
    p.head(skull, pose.call, close);
    for side in [-1.0, 1.0] {
        p.wing(body, side, spread, beat);
        let hock = vec3(
            -0.032 - 0.063 * spread,
            0.076 + 0.081 * spread,
            side * 0.041,
        );
        let foot = vec3(0.011 - 0.14 * spread, 0.007 + 0.122 * spread, side * 0.042);
        p.shaft(
            body * vec3(0., -0.057, side * 0.045),
            root * hock,
            0.024,
            COAL,
        );
        p.shaft(root * hock, root * foot, 0.011, HORN);
        if close {
            for z in [-0.027, 0., 0.027] {
                let tip = foot + vec3(0.065 - 0.09 * spread, 0.029 * spread, z);
                p.shaft(root * foot, root * tip, 0.006, HORN);
            }
            p.shaft(root * foot, root * (foot - Vec3::X * 0.041), 0.006, HORN);
        }
    }
}

/// What a raven sees of itself: its own bill, and the ends of its wings. `eye` looks along +X,
/// and the wings go out from behind it.
pub(super) fn draw_own(batch: &mut BatchScratch, eye: Transform, bird: OwnBody) {
    let mut p = Plumage(batch);
    let bill = eye * own_bill(bird.peck);
    // So near the eye it is seen against the sky, and is dark.
    let (bare, black) = (HORN * 0.42, COAL * 0.6);
    // Without the head that it sits on, for the eye is inside that.
    p.shell(
        bill,
        &[
            [0.040, 0.004, 0., 0.],
            [0.056, 0.003, 0.018, 0.0125],
            [0.090, 0.005, 0.016, 0.0096],
            [0.120, 0.003, 0.012, 0.0068],
            [0.146, -0.004, 0.0075, 0.0042],
            [0.163, -0.014, 0.0035, 0.0022],
            [0.169, -0.030, 0., 0.],
        ],
        bare,
    );
    if bird.spread < 0.02 {
        return;
    }
    // The long fingers alone, and further forward than they are: a bird that looks ahead sees
    // nothing else of its wings, and that only at the edge of its eye.
    let up = -0.13 + 0.42 * bird.beat.sin();
    for side in [-1.0, 1.0] {
        let wrist = vec3(0.24, -0.14 + 0.22 * bird.beat.sin(), side * (0.42 + 0.24 * bird.spread));
        for i in 0..6 {
            let u = i as f32 / 5.0;
            let tip = vec3(0.50 + 0.42 * u, up + 0.11 * u, side * (1.0 - 0.27 * u));
            let tip = wrist.lerp(tip, bird.spread);
            p.feather(
                eye * (wrist + vec3(0.03 * u, 0., 0.)),
                eye * tip,
                eye.rotation * vec3(0., bird.beat.cos(), -side * bird.beat.sin()),
                0.023,
                black.lerp(MANTLE, u * 0.3),
            );
        }
    }
}

fn own_bill(peck: f32) -> Transform {
    Transform::from_xyz(0.055 + 0.05 * peck, -0.070 - 0.012 * peck, 0.)
        .with_rotation(Quat::from_rotation_z(-0.16 - 0.30 * peck))
}

/// Where something lies that the sleeper's own raven holds by the edge, with the end of its bill.
/// It sticks out before the bill and is turned up towards the eye, or the bill would hide it.
/// `eye` looks along +X.
pub(crate) fn in_own_bill(eye: Transform, peck: f32) -> Transform {
    let held = Transform::from_xyz(0.172, -0.003, 0.);
    eye * own_bill(peck) * held.with_rotation(Quat::from_rotation_z(0.6))
}

/// How the sleeper's own raven holds itself.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct OwnBody {
    pub spread: f32,
    pub beat: f32,
    pub peck: f32,
}
