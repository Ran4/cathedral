//! A russet laying hen, local +X towards the beak, +Y up, +Z across.
//! All colours are linear. The flight feathers share a shoulder but fan
//! out to different tips as the wing unfolds.

use super::{BatchScratch, FLIGHT_S, Visit};
use bevy::{math::vec3, prelude::*};
use std::f32::consts::{PI, TAU};

const CHESTNUT: Vec3 = vec3(0.38, 0.121, 0.038);
const HACKLE: Vec3 = vec3(0.63, 0.265, 0.082);
const UMBER: Vec3 = vec3(0.12, 0.032, 0.015);
const TAIL: Vec3 = vec3(0.054, 0.024, 0.020);
const COMB: Vec3 = vec3(0.75, 0.029, 0.019);
const OCHRE: Vec3 = vec3(0.85, 0.403, 0.062);

struct Painter<'a>(&'a mut BatchScratch);

// Along, height, vertical and lateral radii, colour. A single pole at
// either end avoids duplicate vertices at the tips of the primaries.
type Ring = (f32, f32, f32, f32, Vec3);

impl Painter<'_> {
    fn vertex(&mut self, frame: Transform, at: Vec3, normal: Vec3, colour: Vec3) {
        self.0.positions.push((frame * at).to_array());
        self.0.normals.push((frame.rotation * normal).to_array());
        self.0.uvs.push([0.0, 0.0]);
        self.0.colors.push(colour.extend(1.0).to_array());
    }

    fn loft(&mut self, frame: Transform, rings: &[Ring]) {
        const N: u32 = 10;
        let start = self.0.positions.len() as u32;
        let end = rings.len() - 1;
        let (x, y, _, _, colour) = rings[0];
        self.vertex(frame, vec3(x, y, 0.0), Vec3::NEG_X, colour);
        for i in 1..end {
            let (_, _, ry, rz, colour) = rings[i];
            let first = self.0.positions.len() as u32;
            for j in 0..N {
                let (s, c) = (TAU * j as f32 / N as f32).sin_cos();
                let at = |(x, y, h, w, _): Ring| vec3(x, y + c * h, s * w);
                let slope = at(rings[i + 1]) - at(rings[i - 1]);
                let normal = vec3(0.0, -s * ry, c * rz).cross(slope).normalize();
                self.vertex(frame, at(rings[i]), normal, colour * (0.90 + 0.10 * c));
                let a = first + j;
                let b = first + (j + 1) % N;
                if i == 1 {
                    self.0.indices.extend([start, b, a]);
                } else {
                    self.0.indices.extend([a - N, b - N, a, b - N, b, a]);
                }
                if i == end - 1 {
                    self.0.indices.extend([a, b, first + N]);
                }
            }
        }
        let (x, y, _, _, colour) = rings[end];
        self.vertex(frame, vec3(x, y, 0.0), Vec3::X, colour);
    }

    fn oval(&mut self, frame: Transform, r: Vec3, colour: Vec3) {
        self.loft(
            frame,
            &[
                (-r.x, 0., 0., 0., colour),
                (-0.70 * r.x, 0., 0.71 * r.y, 0.71 * r.z, colour),
                (0., 0., r.y, r.z, colour),
                (0.70 * r.x, 0., 0.71 * r.y, 0.71 * r.z, colour),
                (r.x, 0., 0., 0., colour),
            ],
        );
    }

    fn shaft(&mut self, from: Vec3, to: Vec3, radius: f32, colour: Vec3) {
        let length = from.distance(to);
        let frame = Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, (to - from) / length));
        self.loft(
            frame,
            &[
                (-radius, 0., 0., 0., colour),
                (0., 0., radius, radius, colour),
                (length * 0.74, 0., radius * 0.45, radius * 0.45, colour),
                (length, 0., 0., 0., colour),
            ],
        );
    }

    fn feather(&mut self, base: Vec3, tip: Vec3, normal: Vec3, width: f32, colour: Vec3) {
        let x = (tip - base).normalize();
        let y = normal.cross(x).normalize();
        let frame = Transform::from_translation(base)
            .with_rotation(Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))));
        let length = base.distance(tip);
        self.loft(
            frame,
            &[
                (0., 0., 0., 0., colour),
                (length * 0.34, 0., width, 0.015, colour),
                (length * 0.78, 0., width * 0.79, 0.009, colour * 0.82),
                (length * 0.95, 0., width * 0.42, 0.005, colour * 0.56),
                (length, 0., 0., 0., colour * 0.44),
            ],
        );
    }

    fn head(&mut self, frame: Transform) {
        self.oval(frame, vec3(0.070, 0.073, 0.062), HACKLE);
        for side in [-1.0, 1.0] {
            let eye = frame * Transform::from_xyz(0.038, 0.012, side * 0.049);
            self.oval(eye, vec3(0.015, 0.014, 0.011), OCHRE);
            self.oval(
                eye * Transform::from_xyz(0.004, 0., side * 0.005),
                vec3(0.010, 0.010, 0.009),
                Vec3::splat(0.006),
            );
            self.oval(
                eye * Transform::from_xyz(0.009, 0.004, side * 0.011),
                Vec3::splat(0.003),
                Vec3::splat(0.95),
            );
            self.oval(
                frame * Transform::from_xyz(0.055, -0.052, side * 0.014),
                vec3(0.015, 0.036, 0.012),
                COMB * 0.7,
            );
        }
        // The comb rides the skull through the entire peck.
        for (x, y, h) in [
            (-0.040, 0.059, 0.027),
            (-0.012, 0.071, 0.037),
            (0.014, 0.073, 0.030),
            (0.038, 0.062, 0.024),
        ] {
            self.oval(
                frame * Transform::from_xyz(x, y, 0.),
                vec3(0.022, h, 0.012),
                COMB,
            );
        }
        self.loft(
            frame,
            &[
                (0.042, -0.012, 0., 0., OCHRE),
                (0.058, -0.013, 0.020, 0.025, OCHRE),
                (0.088, -0.015, 0.011, 0.015, OCHRE),
                (0.105, -0.024, 0., 0., OCHRE * 0.6),
            ],
        );
    }

    fn wing(&mut self, body: Transform, side: f32, spread: f32, beat: f32) {
        let shoulder = vec3(0.048, 0.041, side * 0.084);
        let (s, c) = beat.sin_cos();
        let hinge = vec3(0., s, side * c);
        let normal = body.rotation * (Vec3::Z * side).lerp(vec3(0., c, -side * s), spread);
        for i in 0..8 {
            let f = i as f32 / 7.0;
            let closed = vec3(-0.192 + 0.096 * f, 0.035 - 0.102 * f, side * 0.099);
            let open = shoulder + hinge * (0.19 + 0.17 * f) + Vec3::X * (0.30 * f - 0.25);
            self.feather(
                body * (shoulder - Vec3::X * (0.105 * (1.0 - f))),
                body * closed.lerp(open, spread),
                normal,
                0.035,
                UMBER.lerp(CHESTNUT, f * 0.8),
            );
        }
        // The overlapping coverts hide the roots of the long feathers.
        self.oval(
            body * Transform::from_xyz(-0.012, 0.016, side * 0.095),
            vec3(0.113, 0.073, 0.035),
            CHESTNUT * 0.9,
        );
        for i in 0..4 {
            let from = vec3(0.043 - i as f32 * 0.028, 0.050, side * 0.115);
            self.feather(
                body * from,
                body * (from + vec3(-0.049, -0.074, side * 0.009)),
                body.rotation * Vec3::Z,
                0.021,
                CHESTNUT * 1.23,
            );
        }
    }
}

pub(super) fn draw(batch: &mut BatchScratch, bird: &Visit, time: f32) {
    let mut p = Painter(batch);
    let root = Transform::from_translation(bird.feet)
        .with_rotation(Quat::from_rotation_y(-bird.facing.to_angle()));
    let t = bird.flight.as_ref().map_or(0.0, |f| f.elapsed / FLIGHT_S);
    let spread = ((PI * t).sin() * 2.4).min(1.0);
    let beat = 0.88 * (3.0 * TAU * t).sin();
    let alert = (bird.watch * 3.0).min(1.0);
    let idle = (1.0 - alert) * (1.0 - spread);
    let phase = time.rem_euclid(5.2);
    let dip = |when: f32| 0.5 + 0.5 * (PI * ((phase - when) / 0.23).clamp(-1.0, 1.0)).cos();
    let peck = (dip(0.85) + dip(1.42)) * idle;
    let look = (phase * TAU / 5.2).sin() * 0.83 * idle * (1.0 - peck);
    let bob = (time * 3.8).sin() * 0.004 * idle * (1.0 - peck);
    let body = root
        * Transform::from_xyz(0., 0.202 + bob - 0.029 * peck, 0.)
            .with_rotation(Quat::from_rotation_z(-0.15 * peck + 0.12 * beat));

    p.loft(
        body,
        &[
            (-0.219, 0.046, 0., 0., UMBER),
            (-0.176, 0.024, 0.076, 0.064, UMBER),
            (-0.088, 0.001, 0.120, 0.108, CHESTNUT),
            (0.008, -0.003, 0.135, 0.119, CHESTNUT),
            (0.090, 0.004, 0.117, 0.099, CHESTNUT * 1.22),
            (0.149, 0.032, 0.079, 0.063, HACKLE),
            (0.178, 0.04, 0., 0., HACKLE),
        ],
    );
    for i in -3..=3 {
        let f = i as f32 / 3.0;
        let tip = vec3(
            -0.323 + f.abs() * 0.048,
            0.210 - 0.086 * f.abs() - spread * 0.10,
            f * 0.098,
        );
        p.feather(
            body * vec3(-0.121, 0.049, f * 0.046),
            body * tip,
            body.rotation * Vec3::Z,
            0.043,
            TAIL.lerp(UMBER, f.abs()),
        );
    }

    let crown = vec3(
        0.149 + 0.045 * spread,
        0.394 + bob + 0.037 * alert - 0.075 * spread,
        0.,
    )
    .lerp(vec3(0.246, 0.107, 0.), peck);
    let neck = body * vec3(0.068, 0.033, 0.);
    let up = root * crown - neck;
    let length = up.length();
    let frame = Transform::from_translation(neck)
        .with_rotation(Quat::from_rotation_arc(Vec3::X, up / length));
    p.loft(
        frame,
        &[
            (-0.05, 0., 0., 0., CHESTNUT),
            (0., 0., 0.108, 0.102, CHESTNUT),
            (length * 0.49, 0., 0.084, 0.076, HACKLE),
            (length * 0.85, 0., 0.061, 0.060, HACKLE),
            (length + 0.02, 0., 0., 0., HACKLE),
        ],
    );
    p.head(
        root * Transform::from_translation(crown).with_rotation(
            Quat::from_rotation_y(look) * Quat::from_rotation_z(0.22 * alert - 1.20 * peck),
        ),
    );

    for side in [-1.0, 1.0] {
        p.wing(body, side, spread, beat);
        let foot = vec3(
            side * 0.013 - spread * 0.105,
            0.011 + spread * 0.08,
            side * 0.046,
        );
        let hock = vec3(-0.032, 0.075 - peck * 0.018 + spread * 0.036, side * 0.055);
        p.shaft(
            body * vec3(0., -0.046, side * 0.055),
            root * hock,
            0.042,
            CHESTNUT,
        );
        p.shaft(root * foot, root * hock, 0.011, OCHRE);
        for (x, z) in [(0.081, 0.), (0.060, 0.037), (0.056, -0.033), (-0.042, 0.)] {
            p.shaft(
                root * foot,
                root * (foot + vec3(x, -0.0105, z)),
                0.0065,
                OCHRE,
            );
        }
    }
}
