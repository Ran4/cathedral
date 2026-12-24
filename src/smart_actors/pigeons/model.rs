//! Local +X follows the bill, +Z spans the wings. Vertex colours are linear.
//! Each wing is one continuous barred surface, rolled down against the
//! flank at rest and fanned from the shoulder in flight.
use super::{BatchScratch, Bird};
use bevy::{math::vec3, prelude::*};
use std::f32::consts::{FRAC_1_SQRT_2 as D, FRAC_PI_2, PI, TAU};

// The greys of a rock dove, which the sun must not bleach: it is brighter here than on a photograph.
const INK: Vec3 = vec3(0.026, 0.028, 0.034);
const SLATE: Vec3 = vec3(0.085, 0.098, 0.122);
const TEAL: Vec3 = vec3(0.040, 0.112, 0.088);
const RED: Vec3 = vec3(0.30, 0.105, 0.085);
const OCTAGON: [(f32, f32); 8] = [
    (1., 0.),
    (D, D),
    (0., 1.),
    (-D, D),
    (-1., 0.),
    (-D, -D),
    (0., -1.),
    (D, -D),
];

struct Paint<'a>(&'a mut BatchScratch);

impl Paint<'_> {
    fn vertex(&mut self, frame: Transform, at: Vec3, normal: Vec3, tint: Vec3) {
        self.0.positions.push((frame * at).to_array());
        self.0.normals.push((frame.rotation * normal).to_array());
        self.0.colors.push(tint.extend(1.).to_array());
        self.0.uvs.push([0., 0.]);
    }

    // Closed cross-sections with a single vertex at either tip. A station
    // describes distance along the axis, fullness and colour.
    fn shape(&mut self, frame: Transform, size: Vec3, stations: &[(f32, f32, Vec3)]) {
        let start = self.0.positions.len() as u32;
        let last = stations.len() - 1;
        let along = size.x * Vec3::X;
        self.vertex(frame, along * stations[0].0, Vec3::NEG_X, stations[0].2);
        for i in 1..last {
            let (x, fullness, tint) = stations[i];
            let first = self.0.positions.len() as u32;
            for (j, (c, s)) in OCTAGON.into_iter().enumerate() {
                let direction = vec3(0., c * size.y, s * size.z);
                let at = |(u, r, _): (f32, f32, Vec3)| along * u + direction * r;
                let slope = at(stations[i + 1]) - at(stations[i - 1]);
                let normal = vec3(0., -s * size.y, c * size.z).cross(slope).normalize();
                self.vertex(frame, along * x + direction * fullness, normal, tint);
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
        self.vertex(frame, along * stations[last].0, Vec3::X, stations[last].2);
    }

    fn oval(&mut self, frame: Transform, radii: Vec3, tint: Vec3) {
        self.shape(
            frame,
            radii,
            &[
                (-1., 0., tint),
                (-D, D, tint),
                (0., 1., tint),
                (D, D, tint),
                (1., 0., tint),
            ],
        );
    }

    fn stroke(&mut self, frame: Transform, a: Vec3, b: Vec3, radius: f32, tint: Vec3) {
        let axis = b - a;
        let part = Transform::from_translation(a.midpoint(b))
            .with_rotation(Quat::from_rotation_arc(Vec3::X, axis.normalize()));
        self.oval(
            frame * part,
            vec3(axis.length() * 0.57, radius, radius),
            tint,
        );
    }

    fn wing(&mut self, body: Transform, side: f32, bird: &Bird, mantle: Vec3, close: bool) {
        let open = bird.spread;
        let stroke = (0.25 + 0.98 * bird.beat) * open;
        let wing = body
            * Transform::from_xyz(0.057, 0.008 + 0.029 * open, side * 0.056).with_rotation(
                Quat::from_rotation_y(-side * (PI - 0.065 - 1.34 * open))
                    * Quat::from_rotation_z(stroke)
                    * Quat::from_rotation_x(side * FRAC_PI_2 * (1. - open)),
            );
        let length = 0.232 + 0.081 * open;
        let light = mantle * 1.2;
        self.shape(
            wing,
            vec3(length, 0.019, 0.057 + 0.044 * open),
            &[
                (-0.08, 0., light),
                (0.08, 0.83, light),
                (0.29, 1., light),
                (0.42, 0.95, light),
                (0.44, 0.94, INK),
                (0.49, 0.89, INK),
                (0.51, 0.87, light),
                (0.59, 0.78, light),
                (0.61, 0.75, INK),
                (0.66, 0.68, INK),
                (0.68, 0.66, mantle),
                (0.84, 0.43, SLATE),
                (1., 0., INK),
            ],
        );
        if close && open > 0.35 {
            for j in -2..=2 {
                let k = j as f32;
                let tip = wing
                    * Transform::from_xyz(length * 0.86, 0., k * 0.018 * open)
                        .with_rotation(Quat::from_rotation_y(-k * 0.135 * open));
                self.oval(
                    tip,
                    vec3(0.091 - k.abs() * 0.009, 0.005, 0.019),
                    SLATE * 0.72,
                );
            }
        }
    }

    fn legs(&mut self, frame: Transform, bird: &Bird, close: bool) {
        for side in [-1., 1.] {
            // The stance foot travels back at the ground speed for half
            // a stride. The other toes clear the paving on the way forward.
            let bad = bird.bold && side > 0.;
            let phase = bird.stride + if side > 0. { PI } else { 0. };
            let x = -phase.sin().asin() * (0.235 / TAU) * bird.walking;
            let y = if bad {
                0.029
            } else {
                (-phase.cos()).max(0.) * 0.028 * bird.walking
            };
            let ankle = vec3(-0.006, 0.075, 0.023 * side);
            let foot = vec3(x, y + 0.005, 0.026 * side)
                .lerp(vec3(-0.081, 0.074, 0.022 * side), bird.spread);
            self.stroke(frame, ankle, foot, 0.006, RED);
            if close {
                for s in [-1., 1.] {
                    let toe = if bad {
                        vec3(0.019, -0.015, 0.008 * s)
                    } else {
                        vec3(0.032, 0., 0.014 * s)
                    };
                    self.stroke(frame, foot, foot + toe, 0.0045, RED);
                    if bad {
                        self.stroke(
                            frame,
                            foot + toe,
                            foot + vec3(0.009, -0.022, 0.008 * s),
                            0.004,
                            RED,
                        );
                    }
                }
            }
        }
    }
}

pub(super) fn draw(batch: &mut BatchScratch, bird: &Bird, feet: Vec3, close: bool) {
    let mut paint = Paint(batch);
    let mantle = if bird.bold {
        // Darker than all the others, and larger, with a crest.
        vec3(0.046, 0.060, 0.086)
    } else {
        vec3(0.158, 0.166, 0.182) * bird.shade
    };
    let frame = Transform::from_translation(feet)
        .with_rotation(Quat::from_rotation_y(-bird.facing.to_angle()))
        .with_scale(Vec3::splat(if bird.bold { 1.14 } else { 1. }));
    let step = bird.walking * bird.stride.sin();
    let bob = step.abs() * if bird.bold { 0.018 } else { 0.008 };
    let body = frame
        * Transform::from_xyz(0., 0.123 + bob - 0.018 * bird.peck, 0.).with_rotation(
            Quat::from_rotation_z(bird.pitch) * Quat::from_rotation_x(bird.bank + step * 0.09),
        );
    paint.legs(frame, bird, close);
    paint.oval(body, vec3(0.126, 0.076, 0.071), mantle);
    let tail =
        body * Transform::from_xyz(-0.153, -0.009, 0.).with_rotation(Quat::from_rotation_z(0.13));
    paint.shape(
        tail,
        vec3(0.087, 0.016, 0.047 + 0.033 * bird.spread),
        &[
            (-1., 0., INK),
            (-0.87, 0.96, INK),
            (-0.63, 1., INK),
            (-0.55, 1., SLATE),
            (0.36, 0.87, mantle),
            (1., 0., mantle),
        ],
    );
    for side in [-1., 1.] {
        paint.wing(body, side, bird, mantle, close);
    }

    let upright = vec3(0.093 + step * 0.011, 0.119, 0.);
    let neck = upright
        .lerp(vec3(0.164, 0.049, 0.), bird.spread)
        .lerp(vec3(0.151, -0.043, 0.), bird.peck);
    let throat = if bird.bold {
        TEAL * 1.54
    } else {
        SLATE.lerp(TEAL, 0.45)
    };
    paint.stroke(body, vec3(0.045, -0.018, 0.), neck, 0.052, throat);
    let tilt = if bird.looking_up {
        0.49
    } else {
        -0.09 - 0.68 * bird.peck
    };
    let turn = (bird.phase * 1.79).sin() * 0.43 * (1. - bird.spread) * (1. - bird.peck);
    let head = body
        * Transform::from_translation(neck)
            .with_rotation(Quat::from_rotation_y(turn) * Quat::from_rotation_z(tilt));
    let hood = if bird.bold { mantle } else { SLATE * 1.2 };
    paint.oval(head, vec3(0.048, 0.044, 0.043), hood);
    paint.shape(
        head,
        vec3(0.083, 0.011, 0.014),
        &[
            (0.32, 0., INK),
            (0.48, 1., INK),
            (0.80, 0.59, INK),
            (1., 0., INK),
        ],
    );
    if bird.bold {
        for x in [-0.036, -0.019, 0.] {
            paint.stroke(
                head,
                vec3(x, 0.022, 0.),
                vec3(x - 0.017, 0.063, 0.),
                0.011,
                hood,
            );
        }
    }
    if close {
        paint.oval(
            head * Transform::from_xyz(0.051, 0.009, 0.),
            vec3(0.013, 0.006, 0.011),
            Vec3::splat(0.69),
        );
        for side in [-1., 1.] {
            let eye = head * Transform::from_xyz(0.016, 0.007, 0.039 * side);
            paint.oval(eye, Vec3::splat(0.009), vec3(0.81, 0.37, 0.065));
            paint.oval(
                eye * Transform::from_xyz(0.001, 0., 0.004 * side),
                Vec3::splat(0.006),
                Vec3::splat(0.004),
            );
        }
    }
}
