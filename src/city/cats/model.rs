//! Centimetres in the sculpt, metres in the mesh. +X from rump to chest,
//! +Z towards the street. All markings are vertex colours in linear light.

use super::MeshData;
use bevy::{math::vec3, prelude::*};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Pose {
    Loaf,
    Curl,
    Sit,
}

impl Pose {
    pub(super) const ALL: [Self; 3] = [Self::Loaf, Self::Curl, Self::Sit];
}

#[derive(Clone, Copy)]
pub(super) enum Coat {
    Ginger,
    Silver,
    Tuxedo,
    Cream,
    Mackerel,
}

#[derive(Clone, Copy)]
struct Fur {
    back: Vec3,
    stripe: Vec3,
    bib: Vec3,
}

impl Coat {
    fn fur(self) -> Fur {
        let (back, stripe, bib) = match self {
            Self::Ginger => (
                vec3(0.69, 0.235, 0.048),
                vec3(0.23, 0.053, 0.013),
                vec3(0.94, 0.76, 0.51),
            ),
            Self::Silver => (
                vec3(0.36, 0.39, 0.41),
                vec3(0.066, 0.072, 0.086),
                vec3(0.76, 0.77, 0.74),
            ),
            Self::Tuxedo => (
                vec3(0.027, 0.025, 0.031),
                Vec3::splat(0.012),
                vec3(0.94, 0.91, 0.82),
            ),
            Self::Cream => (
                vec3(0.83, 0.67, 0.47),
                vec3(0.56, 0.36, 0.18),
                vec3(0.96, 0.87, 0.72),
            ),
            Self::Mackerel => (
                vec3(0.27, 0.16, 0.083),
                vec3(0.041, 0.023, 0.015),
                vec3(0.67, 0.49, 0.29),
            ),
        };
        Fur { back, stripe, bib }
    }
}

struct Sculpt(MeshData);

impl Sculpt {
    // Rings around the long axis with one vertex at each pole. The unit
    // surface normal before stretching doubles as a coat coordinate.
    fn shape(
        &mut self,
        frame: Transform,
        r: Vec3,
        rings: u32,
        sides: u32,
        dye: impl Fn(Vec3) -> Vec3,
    ) {
        let mesh = &mut self.0;
        let start = mesh.positions.len() as u32;
        for i in 0..=rings {
            let (radius, x) = (PI * i as f32 / rings as f32).sin_cos();
            let first = mesh.positions.len() as u32;
            let pole = i == 0 || i == rings;
            for j in 0..if pole { 1 } else { sides } {
                let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
                let p = vec3(-x, radius * c, radius * s);
                mesh.set_brush(dye(p).to_array());
                mesh.vertex(
                    (frame * (p * r)) * 0.01,
                    frame.rotation * (p / r),
                    Vec2::ZERO,
                );
            }
            if !pole {
                for j in 0..sides {
                    let a = first + j;
                    let b = first + (j + 1) % sides;
                    if i == 1 {
                        mesh.indices.extend([start, b, a]);
                    } else {
                        mesh.indices
                            .extend([a - sides, b - sides, a, b - sides, b, a]);
                    }
                    if i == rings - 1 {
                        mesh.indices.extend([a, b, first + sides]);
                    }
                }
            }
        }
    }

    fn oval(&mut self, at: Vec3, r: Vec3, color: Vec3) {
        self.shape(Transform::from_translation(at), r, 8, 12, |_| color);
    }

    fn stroke(&mut self, a: Vec3, b: Vec3, width: f32, color: Vec3) {
        let frame = Transform::from_translation(a.midpoint(b))
            .with_rotation(Quat::from_rotation_arc(Vec3::X, (b - a).normalize()));
        self.shape(
            frame,
            vec3(a.distance(b) * 0.55, width, width),
            6,
            8,
            |_| color,
        );
    }

    fn tabby(&mut self, frame: Transform, r: Vec3, fur: Fur) {
        self.shape(frame, r, 40, 20, |p| {
            // Stripes bend back over the ribs and taper out above the belly.
            let phase = (p.x + 0.075 * p.y * p.y) * 5.2 * PI;
            let stripe = ((phase.cos() + p.y * 0.42 - 0.42) * 2.8).clamp(0.0, 1.0);
            fur.back.lerp(fur.stripe, stripe) * (0.90 + 0.10 * p.y)
        });
    }

    // A continuous tapered, ringed tail, with each section perpendicular
    // to the centre line even around the tight bend beside the haunch.
    fn tail(&mut self, path: &[Vec3], fur: Fur) {
        const N: u32 = 10;
        let mesh = &mut self.0;
        let mut up = Vec3::Y;
        let last = path.len() - 1;
        for (i, &p) in path.iter().enumerate() {
            let axis = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize();
            let side = axis.cross(up).normalize();
            up = side.cross(axis);
            let first = mesh.positions.len() as u32;
            let r = if i == last {
                0.85
            } else {
                2.48 - 0.68 * i as f32 / last as f32
            };
            let band = if i % 3 == 1 || i + 1 >= last {
                fur.stripe
            } else {
                fur.back
            };
            mesh.set_brush(band.to_array());
            for j in 0..N {
                let (s, c) = (TAU * j as f32 / N as f32).sin_cos();
                let normal = up * c + side * s;
                let a = mesh.vertex((p + normal * r) * 0.01, normal, Vec2::ZERO);
                let b = first + (j + 1) % N;
                if i > 0 {
                    mesh.indices.extend([a - N, b - N, a, b - N, b, a]);
                }
                if i == last {
                    mesh.indices.extend([a, b, first + N]);
                }
            }
            if i == last {
                mesh.vertex((p + axis * 0.45) * 0.01, axis, Vec2::ZERO);
            }
        }
    }

    fn ear(&mut self, head: Transform, side: f32, fur: Fur) {
        let mut facet = |mut points: [Vec3; 3], color: Vec3| {
            if side < 0.0 {
                points.swap(1, 2);
            }
            self.0.set_brush(color.to_array());
            self.0
                .triangle(points.map(|v| (head * v) * 0.01), [Vec2::ZERO; 3], false);
        };
        let a = vec3(1.7 * side, 4.1, 4.1);
        let b = vec3(7.7 * side, 2.0, 2.6);
        let c = vec3(5.2 * side, 2.1, -4.4);
        let tip = vec3(6.7 * side, 10.6, -0.5);
        facet([a, b, tip], fur.stripe);
        facet([b, c, tip], fur.back * 0.8);
        facet([c, a, tip], fur.back);
        let centre = (a + b + tip) / 3.0;
        facet(
            [a, b, tip].map(|p| p.lerp(centre, 0.27) + Vec3::Z * 0.09),
            vec3(0.55, 0.21, 0.15),
        );
    }

    fn head(&mut self, head: Transform, awake: bool, fur: Fur) {
        let ink = Vec3::splat(0.006);
        self.shape(head, vec3(8.2, 7.2, 7.3), 24, 24, |p| {
            let brow = (p.y > 0.31
                && p.z > 0.0
                && (p.x.abs() < 0.075 || (p.x.abs() - 0.26).abs() < 0.065))
                || (p.x.abs() > 0.66
                    && p.z > 0.0
                    && (p.y.abs() < 0.07 || (p.y + 0.31).abs() < 0.09));
            if brow {
                fur.stripe
            } else {
                fur.back.lerp(fur.bib, (-p.y - 0.36).max(0.0))
            }
        });
        for side in [-1.0, 1.0] {
            self.ear(head, side, fur);
            let at = |x: f32, y, z| head * vec3(x * side, y, z);
            if awake {
                let eye = head
                    * Transform::from_xyz(3.35 * side, 0.85, 6.46)
                        .with_rotation(Quat::from_rotation_y(0.38 * side));
                self.shape(eye, vec3(1.44, 1.04, 0.52), 8, 12, |_| ink);
                self.shape(
                    eye * Transform::from_xyz(0., 0., 0.23),
                    vec3(1.22, 0.85, 0.47),
                    8,
                    12,
                    |_| vec3(0.68, 0.50, 0.075),
                );
                self.oval(eye * vec3(0., 0., 0.62), vec3(0.34, 0.82, 0.22), ink);
                self.oval(
                    eye * vec3(-0.25, 0.35, 0.81),
                    Vec3::splat(0.19),
                    Vec3::splat(0.97),
                );
            } else {
                let lid = at(3.4, 0.17, 6.77);
                self.stroke(at(2.0, 0.92, 7.10), lid, 0.25, ink);
                self.stroke(lid, at(4.92, 1.12, 5.85), 0.25, ink);
            }
            self.shape(
                head * Transform::from_xyz(1.56 * side, -2.02, 6.55),
                vec3(2.28, 1.82, 1.88),
                10,
                12,
                |_| fur.bib,
            );
            self.stroke(at(0., -2., 8.18), at(1.1, -2.70, 8.34), 0.115, ink);
            for dy in [-1.0, 1.0] {
                self.stroke(
                    at(2.38, -1.86 + dy * 0.41, 8.13),
                    at(10.2, -2.0 + dy * 1.48, 7.35),
                    0.078,
                    fur.bib,
                );
            }
        }
        // Embed the edges of the nose in the two whisker pads.
        let left = vec3(-1.29, -0.82, 7.83);
        let right = vec3(1.29, -0.82, 7.83);
        let lip = vec3(0., -2.26, 7.83);
        let tip = vec3(0., -1.32, 8.75);
        self.0.set_brush([0.24, 0.072, 0.059]);
        for face in [[left, lip, tip], [lip, right, tip], [right, left, tip]] {
            self.0
                .triangle(face.map(|p| (head * p) * 0.01), [Vec2::ZERO; 3], false);
        }
    }
}

pub(super) fn cat(coat: Coat, pose: Pose) -> MeshData {
    let fur = coat.fur();
    let mut m = Sculpt(MeshData::default());
    let head = match pose {
        Pose::Loaf => {
            m.tabby(
                Transform::from_xyz(-3.3, 10.3, -0.5),
                vec3(19.3, 10.3, 10.1),
                fur,
            );
            m.oval(vec3(11.9, 7.7, 0.6), vec3(7.5, 7.6, 8.9), fur.back);
            m.oval(vec3(13.6, 6.7, 3.8), vec3(6.3, 6.6, 6.7), fur.bib);
            m.oval(vec3(10.3, 2.3, 7.0), vec3(5.3, 2.3, 3.8), fur.bib);
            m.tail(
                &[
                    vec3(-18., 8., -3.),
                    vec3(-21., 6., -2.),
                    vec3(-22.8, 4.7, 0.),
                    vec3(-23., 3.7, 3.),
                    vec3(-21.7, 3., 6.),
                    vec3(-19., 2.6, 8.),
                    vec3(-16., 2.5, 9.4),
                    vec3(-13., 2.4, 10.),
                    vec3(-10., 2.35, 10.3),
                    vec3(-7., 2.3, 10.4),
                    vec3(-4., 2.3, 10.3),
                    vec3(-1., 2.2, 10.2),
                    vec3(2., 2.15, 10.),
                    vec3(4., 2., 9.4),
                    vec3(5.5, 2., 8.8),
                ],
                fur,
            );
            Transform::from_xyz(12.8, 17.4, 1.65).with_rotation(Quat::from_rotation_y(0.48))
        }
        Pose::Curl => {
            // Rounded back, paw under cheek, muzzle turned into the tail.
            m.tabby(
                Transform::from_xyz(-1.3, 9.8, -2.),
                vec3(16.1, 9.8, 10.5),
                fur,
            );
            m.oval(vec3(-8.2, 8.5, 2.), vec3(9.3, 8.5, 8.4), fur.back);
            m.oval(vec3(10., 5.2, 0.), vec3(7.8, 5.2, 8.4), fur.back);
            m.oval(vec3(6.5, 2.6, 7.2), vec3(5.8, 2.6, 3.8), fur.bib);
            m.tail(
                &[
                    vec3(-13., 6.3, -4.),
                    vec3(-16., 5., -2.),
                    vec3(-17.4, 4.2, 1.),
                    vec3(-17.1, 3.6, 4.3),
                    vec3(-15.4, 3., 7.),
                    vec3(-13., 2.7, 9.),
                    vec3(-10., 2.5, 10.5),
                    vec3(-7., 2.5, 11.2),
                    vec3(-4., 2.8, 11.4),
                    vec3(-1., 3.2, 11.5),
                    vec3(2., 4., 11.4),
                    vec3(4., 4.4, 11.1),
                    vec3(5.7, 4.7, 10.8),
                ],
                fur,
            );
            Transform::from_xyz(9.1, 11.15, 3.4)
                .with_rotation(Quat::from_rotation_y(-0.88) * Quat::from_rotation_x(0.19))
        }
        Pose::Sit => {
            m.tabby(
                Transform::from_xyz(-2.2, 17.4, 0.).with_rotation(Quat::from_rotation_z(1.09)),
                vec3(15.7, 8.8, 8.7),
                fur,
            );
            m.oval(vec3(4.5, 21.3, 2.4), vec3(6.9, 9.2, 6.7), fur.bib);
            for side in [-1., 1.] {
                m.oval(vec3(-7.2, 8.4, 4.35 * side), vec3(8.9, 8.4, 6.3), fur.back);
                m.oval(vec3(6.4, 11.4, 3.6 * side), vec3(3.2, 10.3, 2.84), fur.back);
                m.oval(vec3(7.75, 2.0, 3.6 * side), vec3(4.1, 2., 2.84), fur.bib);
            }
            m.tail(
                &[
                    vec3(-11., 6.1, 1.3),
                    vec3(-14., 4.7, 1.),
                    vec3(-17., 3.5, 0.7),
                    vec3(-20., 2.8, 0.4),
                    vec3(-23., 2.8, 0.),
                    vec3(-26., 3.6, -0.5),
                    vec3(-28., 5.1, -1.2),
                    vec3(-29., 7.3, -2.),
                    vec3(-28.9, 9.5, -2.7),
                    vec3(-27.7, 11.3, -3.2),
                    vec3(-26.2, 12.2, -3.4),
                ],
                fur,
            );
            Transform::from_xyz(6.45, 32.3, 1.15)
                .with_rotation(Quat::from_rotation_y(0.31) * Quat::from_rotation_x(-0.09))
        }
    };
    m.head(head, pose == Pose::Sit, fur);
    m.0
}
