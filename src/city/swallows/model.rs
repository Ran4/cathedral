//! Bill along +X, span along Z. The tips trail the wrist on each stroke.

use super::{BatchScratch, Bird};
use bevy::{math::vec3, prelude::*};

const INK: Vec3 = vec3(0.009, 0.016, 0.034);
const BLUE: Vec3 = vec3(0.030, 0.092, 0.198);
const BIB: Vec3 = vec3(0.63, 0.081, 0.024);
const CREAM: Vec3 = vec3(0.93, 0.83, 0.63);

struct Plumage<'a> {
    mesh: &'a mut BatchScratch,
    bird: Bird,
}

impl Plumage<'_> {
    fn vertex(&mut self, p: Vec3, n: Vec3, tint: Vec3) {
        let frame = self.bird.rotation;
        self.mesh
            .positions
            .push((self.bird.at + frame * p).to_array());
        self.mesh.normals.push((frame * n).to_array());
        self.mesh.uvs.push([0., 0.]);
        self.mesh.colors.push(tint.extend(1.).to_array());
    }

    fn body(&mut self) {
        // Eight sides around the keel. A dark collar separates the
        // russet chin from the cream breast. Last two rings form the bill.
        let rings = [
            (-0.086, 0.003, 0.009, 0.013, INK),
            (-0.035, 0.000, 0.023, 0.024, CREAM),
            (0.008, -0.003, 0.031, 0.029, CREAM),
            (0.030, -0.001, 0.030, 0.027, CREAM),
            (0.037, 0.003, 0.027, 0.025, INK),
            (0.051, 0.009, 0.025, 0.023, BIB),
            (0.067, 0.011, 0.022, 0.020, BIB),
            (0.079, 0.012, 0.015, 0.015, BIB),
            (0.081, 0.011, 0.006, 0.012, INK),
            (0.102, 0.009, 0.001, 0.001, INK),
        ];
        let start = self.mesh.positions.len() as u32;
        for (i, (x, y, h, w, underside)) in rings.into_iter().enumerate() {
            let before = rings[i.saturating_sub(1)];
            let after = rings[(i + 1).min(rings.len() - 1)];
            for j in 0..8 {
                let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let slope = vec3(
                    after.0 - before.0,
                    after.1 - before.1 + (after.2 - before.2) * c,
                    (after.3 - before.3) * s,
                );
                let n = vec3(0., -h * s, w * c).cross(slope).normalize();
                let colour = if i >= 8 {
                    INK
                } else if (3..=5).contains(&j) {
                    underside
                } else {
                    BLUE
                };
                self.vertex(vec3(x, y + h * c, w * s), n, colour);
                let a = start + i as u32 * 8 + j;
                let b = start + i as u32 * 8 + (j + 1) % 8;
                if i > 0 {
                    self.mesh.indices.extend([a - 8, b - 8, a, b - 8, b, a]);
                }
                if (1..7).contains(&j) {
                    if i == 0 {
                        self.mesh.indices.extend([start, b, a]);
                    } else if i + 1 == rings.len() {
                        self.mesh.indices.extend([a - j, a, b]);
                    }
                }
            }
        }
    }

    // At 35 m the whole breast is barely a pixel wide.
    fn distant_body(&mut self) {
        let start = self.mesh.positions.len() as u32;
        for (point, normal, tint) in [
            (vec3(-0.09, 0., 0.), Vec3::NEG_X, INK),
            (vec3(0.10, 0.01, 0.), Vec3::X, INK),
            (vec3(0.02, 0.035, 0.), Vec3::Y, BLUE),
            (vec3(0.02, 0., 0.03), Vec3::Z, BLUE),
            (vec3(0.02, -0.035, 0.), Vec3::NEG_Y, CREAM),
            (vec3(0.02, 0., -0.03), Vec3::NEG_Z, BLUE),
        ] {
            self.vertex(point, normal, tint);
        }
        for j in 0..4 {
            let a = start + 2 + j;
            let b = start + 2 + (j + 1) % 4;
            self.mesh.indices.extend([start, b, a, start + 1, a, b]);
        }
    }

    // Thin feather surfaces have a darker reverse. Both sides need their
    // own normals so the wings still read when banked into the light.
    fn panel(&mut self, a: Vec3, b: Vec3, c: Vec3, tint: Vec3) {
        let n = (b - a).cross(c - a).normalize();
        let start = self.mesh.positions.len() as u32;
        for (normal, points) in [(n, [a, b, c]), (-n, [a, c, b])] {
            let shade = if normal.y < 0. { tint * 0.62 } else { tint };
            for p in points {
                self.vertex(p, normal, shade);
            }
        }
        self.mesh.indices.extend(start..start + 6);
    }

    fn wing(&mut self, side: f32, close: bool) {
        let shoulder = vec3(0.034, 0.007, side * 0.016);
        let root = vec3(-0.049, 0.004, side * 0.012);
        let radial = |angle: f32| vec3(0., angle.sin(), side * angle.cos());
        let arm = radial(self.bird.beat);
        let hand = radial(1.13 * self.bird.beat - 0.31);
        let wrist = shoulder + arm * 0.095 + Vec3::X * 0.022;
        let elbow = wrist - vec3(0.096, 0.009, 0.);
        let knuckle = wrist + hand * 0.054 - Vec3::X * 0.029;
        let tip = wrist + hand * 0.119 - Vec3::X * 0.144;
        let edge = elbow + hand * 0.064 - Vec3::X * 0.008;
        self.panel(root, shoulder, wrist, BLUE);
        if close {
            self.panel(root, wrist, elbow, BLUE * 0.81);
            self.panel(elbow, wrist, knuckle, BLUE);
            self.panel(elbow, knuckle, edge, BLUE * 0.75);
            self.panel(edge, knuckle, tip, INK);
        } else {
            self.panel(root, wrist, tip, BLUE * 0.68);
        }

        let fork = vec3(-0.074, 0.003, 0.);
        let vane = vec3(-0.069, 0.005, side * 0.017);
        let streamer = vec3(-0.181, 0.009, side * 0.057);
        let notch = vec3(-0.112, 0.002, side * 0.007);
        self.panel(fork, vane, notch, BLUE);
        self.panel(vane, notch, streamer, INK);

        if close {
            let eye = vec3(0.065, 0.016, side * 0.021);
            let x = Vec3::X * 0.004;
            let y = Vec3::Y * 0.004;
            self.panel(eye - x, eye + y, eye + x, INK * 0.1);
            self.panel(eye - x, eye - y, eye + x, INK * 0.1);
        }
    }
}

pub(super) fn draw(mesh: &mut BatchScratch, bird: Bird, close: bool) {
    let mut shape = Plumage { mesh, bird };
    if close {
        shape.body();
    } else {
        shape.distant_body();
    }
    shape.wing(-1., close);
    shape.wing(1., close);
}
