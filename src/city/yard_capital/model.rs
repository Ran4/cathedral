//! Metres from the centre of the stack top. Each pass cuts into the
//! previous silhouette. The last two leave a rib along each leaf.
use super::{Cut, PAVING, Site, TOP};
use crate::city::MeshData;
use bevy::{math::vec3, prelude::*};
use std::f32::consts::{FRAC_PI_2, TAU};

const LEAVES: usize = 6;
const HEIGHT: f32 = 1.32;

// Height and outside radius. Leave a thick lip for the final mouldings.
const BELL: &[(f32, f32)] = &[
    (0., 0.34),
    (0.12, 0.35),
    (0.34, 0.36),
    (0.55, 0.403),
    (0.72, 0.463),
    (0.89, 0.548),
    (1.03, 0.638),
    (1.065, 0.636),
    (1.08, 0.621),
    (1.299, 0.621),
    (HEIGHT, 0.608),
];

pub(super) fn carve(cut: Cut, site: &Site) -> Mesh {
    let mut stone = Stone::default();
    match cut {
        Cut::Block => stone.loft(
            cut,
            8,
            &[
                (0., 0.642),
                (0.034, 0.66),
                (0.78, 0.658),
                (1.286, 0.66),
                (HEIGHT, 0.63),
            ],
        ),
        Cut::Drum => stone.loft(
            cut,
            32,
            &[(0., 0.633), (0.035, 0.648), (1.28, 0.648), (HEIGHT, 0.621)],
        ),
        Cut::Bell => stone.loft(cut, 32, BELL),
        Cut::Blanks | Cut::Lobes | Cut::Capital => {
            let finished = cut == Cut::Capital;
            let mut profile = if finished {
                vec![
                    (0., 0.294),
                    (0.021, 0.322),
                    (0.056, 0.328),
                    (0.086, 0.31),
                    (0.101, 0.28),
                ]
            } else {
                vec![(0., 0.332), (0.095, 0.333), (0.11, 0.29)]
            };
            profile.extend([(0.18, 0.268), (0.38, 0.274), (0.62, 0.298), (0.72, 0.326)]);
            if finished {
                profile.extend([
                    (0.8, 0.343),
                    (0.97, 0.419),
                    (1.047, 0.49),
                    (1.063, 0.567),
                    (1.078, 0.608),
                    (1.105, 0.612),
                    (1.124, 0.579),
                    (1.14, 0.575),
                    (1.158, 0.61),
                    (1.184, 0.612),
                    (1.20, 0.58),
                    (1.216, 0.58),
                    (1.23, 0.615),
                    (1.293, 0.615),
                    (HEIGHT, 0.598),
                ]);
            } else {
                // Reserve the band under the rim until the mason cuts
                // away the stone between the scrolls on Seventh.
                profile.extend([(0.77, 0.442), (0.91, 0.5), (1.047, 0.56)]);
                profile.extend_from_slice(&BELL[7..]);
            }
            stone.loft(cut, 48, &profile);
            for i in 0..LEAVES {
                let angle = FRAC_PI_2 + i as f32 * TAU / LEAVES as f32;
                stone.leaf(cut, angle);
                if finished {
                    stone.scroll(angle + TAU / (2 * LEAVES) as f32);
                }
            }
        }
    }
    stone.chips(site, cut as usize);
    stone.0.into_mesh()
}

#[derive(Default)]
struct Stone(MeshData);

fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}

impl Stone {
    fn face(&mut self, tri: [Vec3; 3], light: f32) {
        let [a, b, c] = tri;
        let normal = (b - a).cross(c - a).normalize();
        // Sample the grain inside a single ashlar in ombreval_limestone,
        // keeping mortar lines off the work. Warm the fresh breaks and
        // darken the sheltered undersides of the mouldings.
        let shade = light * (1.0 + 0.34 * normal.y.min(0.));
        self.0.set_brush([1.62 * shade, 1.29 * shade, 0.88 * shade]);
        let uv = tri.map(|p| {
            let q = if p.y < 0. || p.xz().length_squared() > 1. {
                p.xz() * 0.22
            } else if normal.y.abs() > 0.7 {
                p.xz()
            } else {
                let across = if normal.x.abs() > normal.z.abs() {
                    p.z
                } else {
                    p.x
                };
                Vec2::new(across, p.y - HEIGHT * 0.5)
            };
            Vec2::new(0.177, 0.456) + q * Vec2::new(0.088, 0.04)
        });
        self.0.triangle(tri, uv, false);
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, shade: f32) {
        self.face([a, b, c], shade);
        self.face([a, c, d], shade);
    }

    fn loft(&mut self, cut: Cut, sides: usize, profile: &[(f32, f32)]) {
        let point = |row: usize, i: usize| {
            let (y, radius) = profile[row];
            let angle = TAU * i as f32 / sides as f32;
            let edge = match cut {
                Cut::Block => {
                    // Paired points on each face give the four knocked
                    // corners independent, uneven bevels.
                    let out = radial((i / 2) as f32 * FRAC_PI_2);
                    let nick = 0.034 + ((i * 13 + row * 7) % 17) as f32 * 0.005;
                    let sign = if i % 2 == 0 { -1. } else { 1. };
                    out * radius + out.cross(Vec3::Y) * sign * (radius - nick)
                }
                Cut::Drum => radial(angle) * (radius - 0.009 * (i % 2) as f32),
                _ => radial(angle) * radius,
            };
            edge + Vec3::Y * y
        };
        let last = profile.len() - 1;
        for i in 0..sides {
            let j = (i + 1) % sides;
            for k in 0..last {
                let shade = if cut == Cut::Drum && i % 2 == 0 {
                    0.9
                } else {
                    1.
                };
                self.quad(
                    point(k, i),
                    point(k + 1, i),
                    point(k + 1, j),
                    point(k, j),
                    shade,
                );
            }
            self.face([Vec3::ZERO, point(0, i), point(0, j)], 0.7);
            self.face([Vec3::Y * HEIGHT, point(last, j), point(last, i)], 1.0);
        }
    }

    fn leaf(&mut self, cut: Cut, angle: f32) {
        // Height and half-angle. On Fifth the chisel has only separated
        // the tongues. The next pass notches both sides in three places.
        let blank = cut == Cut::Blanks;
        let rows: &[(f32, f32)] = if blank {
            &[
                (0.115, 0.16),
                (0.17, 0.33),
                (0.37, 0.435),
                (0.55, 0.45),
                (0.72, 0.46),
                (0.85, 0.475),
                (0.973, 0.423),
                (1.021, 0.29),
                (1.045, 0.15),
            ]
        } else {
            &[
                (0.115, 0.15),
                (0.17, 0.29),
                (0.37, 0.417),
                (0.403, 0.27),
                (0.59, 0.424),
                (0.625, 0.255),
                (0.803, 0.407),
                (0.835, 0.24),
                (0.94, 0.363),
                (1.007, 0.197),
                (1.045, 0.08),
            ]
        };
        let point = |i: usize, lane: i32| {
            let (mut y, width) = rows[i];
            let s = lane as f32 / 4.;
            // A V cut running up and out from the midrib to each notch.
            let veined = cut == Cut::Capital && (2..=8).contains(&i);
            if veined {
                y -= (1. - s.abs()) * 0.12;
            }
            let root = 0.235 + 0.17 * y.powi(4);
            let r = if lane.abs() == 4 || i == 0 || i + 1 == rows.len() {
                root
            } else {
                let pair = BELL.windows(2).find(|p| p[1].0 >= y).unwrap();
                let [(lo, a), (hi, b)] = [pair[0], pair[1]];
                let outside = a + (b - a) * (y - lo) / (hi - lo);
                let flute = if blank {
                    0.03 * s * s
                } else {
                    [0., 0.055, 0.039, 0.025][lane.unsigned_abs() as usize]
                };
                let vein = if veined && i % 2 == 1 && lane != 0 {
                    0.036
                } else {
                    0.
                };
                outside - 0.012 - flute - vein
            };
            Vec3::Y * y + radial(angle + width * s) * r
        };
        for i in 0..rows.len() - 1 {
            for j in -4..4 {
                let shade = if j == -4 || j == 3 { 0.67 } else { 1. };
                self.quad(
                    point(i, j),
                    point(i + 1, j),
                    point(i + 1, j + 1),
                    point(i, j + 1),
                    shade,
                );
            }
        }
    }

    // A coil in high relief between every pair of leaf tips. The sides
    // return into the bell, including on the inside of the turn.
    fn scroll(&mut self, angle: f32) {
        let out = radial(angle);
        let across = out.cross(Vec3::Y);
        let section = [
            (-0.032, 0.27),
            (-0.026, 0.446),
            (0., 0.477),
            (0.026, 0.446),
            (0.032, 0.27),
        ];
        let point = |i: usize, j: usize| {
            let t = i as f32 / 32.;
            let a = FRAC_PI_2 + TAU * 1.24 * t;
            let (w, depth) = section[j];
            let r = 0.115 - t * 0.089 + w * (1. - t * 0.36);
            let rise = a.sin() * r;
            across * (a.cos() * r) + Vec3::Y * (0.91 + rise) + out * (depth + rise * 0.4)
        };
        for i in 0..32 {
            for j in 0..4 {
                let shade = if j == 0 || j == 3 { 0.57 } else { 1.1 };
                self.quad(
                    point(i, j),
                    point(i + 1, j),
                    point(i + 1, j + 1),
                    point(i, j + 1),
                    shade,
                );
            }
        }
        for j in 1..4 {
            self.face([point(0, 0), point(0, j), point(0, j + 1)], 0.8);
            self.face([point(32, 0), point(32, j + 1), point(32, j)], 0.8);
        }
    }

    fn chips(&mut self, site: &Site, passes: usize) {
        // Take a longer prefix of one scatter each day. Project rays onto
        // the rectangular footprint so the ends get chips as well.
        let mut placed: Vec<(Vec2, f32)> = Vec::new();
        for i in 0..passes * 48 {
            let sample = |step: f32| ((i + 1) as f32 * step).fract();
            let dir = Vec2::from_angle(i as f32 * 2.399_963);
            let r = 0.045 + 0.067 * sample(0.75488);
            let on_top = i % 4 == 0;
            let p = if on_top {
                dir * (0.826 + 0.39 * sample(0.39837))
            } else {
                let border = site.half + Vec2::splat(0.156 + 0.54 * sample(0.56984).powi(2));
                dir / (dir.abs() / border).max_element()
            };
            let center = vec3(p.x, if on_top { 0. } else { PAVING - TOP }, p.y);
            if site
                .tracing
                .inflate(r)
                .contains(site.stand.transform_point(center).xz())
                || placed
                    .iter()
                    .any(|&(q, size)| p.distance_squared(q) < (r + size).powi(2))
            {
                continue;
            }
            placed.push((p, r));
            let turn = Quat::from_rotation_y(TAU * sample(0.27341));
            let corner = |x, y, z| center + turn * vec3(x, y, z) * r;
            let base = [
                corner(-0.88, 0., -0.36),
                corner(0.25, 0., -0.65),
                corner(0.97, 0., 0.09),
                corner(-0.4, 0., 0.59),
            ];
            let top = [
                corner(-0.67, 0.09, -0.24),
                corner(0.21, 0.30, -0.48),
                corner(0.55, 0.38, 0.04),
                corner(-0.34, 0.19, 0.47),
            ];
            for j in 0..4 {
                let next = (j + 1) % 4;
                self.quad(base[j], top[j], top[next], base[next], 0.69);
            }
            self.quad(top[0], top[3], top[2], top[1], 0.94 + sample(0.649) * 0.34);
        }
    }
}
