//! What the masons of the Ilvane had beside the tools of the Lanthorn: arches of single
//! stones, the rubble that shut them, torn wall tops, old beams and sagging roofs.

use crate::city::{MeshData, cathedral::carve::*};
use bevy::{math::vec2, prelude::*};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Metres of surface in one tile of each picture.
pub(in crate::city) const ASHLAR_M: f32 = 5.4;
pub(in crate::city) const RUBBLE_M: f32 = 4.8;
pub(in crate::city) const TIMBER_M: f32 = 3.5;
const PLASTER_M: f32 = 7.;
pub(in crate::city) const SLATE_M: f32 = 7.;

/// Walls go on down into the soil. The ground round the chapel lies up to 0.7 m over its
/// floor on one side and as much under it on another.
pub(in crate::city) const SOIL: f32 = -1.;

/// The middles of the largest stones in the picture of the ashlar, in metres, and how pale
/// each came out beside the whole wall. The script that makes the picture prints them.
const BLOCKS: [[f32; 3]; 12] = [
    [2.35, 2.60, 0.97],
    [3.48, 3.54, 0.71],
    [2.33, 0.39, 1.20],
    [2.56, 1.55, 1.06],
    [4.65, 1.90, 1.08],
    [2.14, 3.89, 1.21],
    [0.69, 2.05, 0.94],
    [0.56, 3.54, 1.57],
    [0.93, 0.39, 1.08],
    [1.19, 5.07, 0.88],
    [4.82, 3.04, 1.38],
    [4.68, 0.39, 0.79],
];

/// One of them, with the light that makes it as pale as its neighbours. Something of the
/// difference is left.
pub(in crate::city) fn block(seed: usize) -> (Vec2, f32) {
    let [x, y, tone] = BLOCKS[seed % 12];
    (vec2(x, y), tone.powf(-0.85))
}

/// Old stone, and the paler one of the arches.
pub(in crate::city) const OLD: [f32; 3] = [1., 1., 1.];
pub(in crate::city) const ARCH: [f32; 3] = [1.03, 1.04, 1.05];
/// The rubble in the arches, and the darker one of the low walls.
pub(in crate::city) const FILL: [f32; 3] = [1.06, 1.06, 1.05];
pub(in crate::city) const ROUGH: [f32; 3] = [1.05, 1.03, 1.01];
/// Oak that has stood out in the rain.
pub(in crate::city) const WEATHERED: [f32; 3] = [2.3, 2.9, 3.7];
pub(in crate::city) const TARRED: [f32; 3] = [0.85, 0.85, 0.85];
/// Slates gone brown.
pub(in crate::city) const SLATES: [f32; 3] = [1.18, 1.10, 0.98];

/// Everything under the chisel, one batch to a material.
pub(in crate::city) struct Works {
    pub(in crate::city) ashlar: Carving,
    pub(in crate::city) rubble: Carving,
    pub(in crate::city) wood: Carving,
    pub(in crate::city) plaster: Carving,
    pub(in crate::city) slate: Carving,
    pub(in crate::city) iron: Carving,
    /// The inside of the cell, which has a material of its own.
    pub(in crate::city) room: Carving,
    /// Dark runs, laid a hair before the stone.
    pub(in crate::city) soot: Carving,
}

impl Works {
    pub(in crate::city) fn new() -> Self {
        Self {
            ashlar: Carving::new(ASHLAR_M),
            rubble: Carving::new(RUBBLE_M),
            wood: Carving::new(TIMBER_M),
            plaster: Carving::new(PLASTER_M),
            slate: Carving::new(SLATE_M),
            iron: Carving::new(1.),
            room: Carving::new(RUBBLE_M),
            soot: Carving::new(1.),
        }
    }

    pub(in crate::city) fn batches(&mut self) -> [&mut Carving; 8] {
        [
            &mut self.ashlar,
            &mut self.rubble,
            &mut self.wood,
            &mut self.plaster,
            &mut self.slate,
            &mut self.iron,
            &mut self.room,
            &mut self.soot,
        ]
    }
}

/// A number from -1 to 1 that is always the same for the same stone.
pub(in crate::city) fn chance(seed: usize, i: usize) -> f32 {
    ((seed * 7919 + i * 3571 + seed * i * 31) % 2003) as f32 / 1001. - 1.
}

/// Paints what has been carved since `first`, by its place on the wall: along, up and out.
pub(in crate::city) fn shade(m: &mut Carving, w: &Wall, first: usize, light: impl Fn(Vec3) -> f32) {
    let foot = w.at(0., 0., 0.);
    let places = m.mesh.positions[first..].iter();
    for (place, colour) in places.zip(&mut m.mesh.colors[first..]) {
        let p = Vec3::from_array(*place) - foot;
        let light = light(Vec3::new(p.dot(w.along), p.dot(w.up), p.dot(w.out)));
        colour[0] *= light;
        colour[1] *= light;
        colour[2] *= light;
    }
}

/// How far a place is from a line of straight pieces.
fn away(p: Vec2, line: &[Vec2]) -> f32 {
    let mut least = 1e9_f32;
    for pair in line.windows(2) {
        let step = pair[1] - pair[0];
        let long = step.dot(step).max(1e-9);
        let share = ((p - pair[0]).dot(step) / long).clamp(0., 1.);
        least = least.min(p.distance(pair[0] + step * share));
    }
    least
}

/// The height of an arch over a place in it.
pub(in crate::city) fn crown(arch: &Arch, u: f32) -> f32 {
    let radius = (arch.half * arch.half + arch.rise * arch.rise) / (2. * arch.half);
    let from = radius - arch.half + (u - arch.u).abs();
    arch.spring + (radius * radius - from * from).max(0.).sqrt()
}

/// A wall from `foot` to `top`, which may slope or be torn, with a hole in it.
pub(in crate::city) fn walled(
    m: &mut Carving,
    w: &Wall,
    [u, foot, cell]: [Span; 3],
    d: f32,
    hole: &[[f32; 3]],
    top: impl Fn(f32) -> f32,
) {
    let mut columns: Vec<[[f32; 3]; 2]> = Vec::new();
    let mut plain = |a: f32, b: f32| {
        if b - a > 1e-4 {
            for [a, b] in split([a, b], cell[0]) {
                columns.push([[a, 1e9, 1e9], [b, 1e9, 1e9]]);
            }
        }
    };
    if hole.is_empty() {
        plain(u[0], u[1]);
    } else {
        plain(u[0], hole[0][0]);
        plain(hole[hole.len() - 1][0], u[1]);
        for pair in hole.windows(2) {
            columns.push([pair[0], pair[1]]);
        }
    }
    for [[a, lo0, hi0], [b, lo1, hi1]] in columns {
        if b - a < 1e-4 {
            continue;
        }
        let (left, right) = (top(a), top(b));
        for ([y0, y1], [z0, z1]) in [
            (
                [foot[0], lo0.min(left).max(foot[0])],
                [foot[1], lo1.min(right).max(foot[1])],
            ),
            ([hi0.min(left), left], [hi1.min(right), right]),
        ] {
            let tall = (y1 - y0).max(z1 - z0);
            if tall < 1e-3 {
                continue;
            }
            for [s, t] in split([0., 1.], cell[1] / tall) {
                m.flat(
                    w,
                    [
                        vec2(a, y0 + (y1 - y0) * s),
                        vec2(b, z0 + (z1 - z0) * s),
                        vec2(b, z0 + (z1 - z0) * t),
                        vec2(a, y0 + (y1 - y0) * t),
                    ],
                    d,
                );
            }
        }
    }
}

/// A square hole.
pub(in crate::city) fn square(u: Span, y: Span) -> Hole {
    vec![[u[0], y[0], y[1]], [u[1], y[0], y[1]]]
}

/// The rubble that shuts an arch, darkest in its corners.
pub(in crate::city) fn sealed(
    m: &mut Carving,
    w: &Wall,
    arch: &Arch,
    foot: f32,
    d: f32,
    deep: f32,
) {
    let curve = arch.curve(0., 9);
    let line = stilted(&curve, foot - 9.);
    let first = m.mesh.positions.len();
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for [a, b] in split([0., 1.], 0.34 / (b.x - a.x).max(1e-3))
            .iter()
            .map(|s| [a.lerp(b, s[0]), a.lerp(b, s[1])])
        {
            let tall = a.y.max(b.y) - foot;
            for [s, t] in split([0., 1.], 0.42 / tall) {
                m.flat(
                    w,
                    [
                        vec2(a.x, foot + (a.y - foot) * s),
                        vec2(b.x, foot + (b.y - foot) * s),
                        vec2(b.x, foot + (b.y - foot) * t),
                        vec2(a.x, foot + (a.y - foot) * t),
                    ],
                    d,
                );
            }
        }
    }
    shade(m, w, first, |p| {
        let open = (away(p.xy(), &line) / 0.6).clamp(0., 1.);
        1. - deep * (1. - open * (2. - open))
    });
}

/// One dressed stone. The corners stand in the plane of the wall. Its face is `d[1]` out,
/// its edge is worn and its sides go back to `d[0]`.
pub(in crate::city) fn dressed(
    m: &mut Carving,
    w: &Wall,
    corners: [Vec2; 4],
    d: Span,
    seed: usize,
) {
    const WORN: f32 = 0.009;
    let middle = (corners[0] + corners[1] + corners[2] + corners[3]) / 4.;
    let face = corners.map(|p| p + (middle - p).normalize_or_zero() * WORN * 1.4);
    let (bed, even) = block(seed);
    let picture = |p: Vec2| bed + (p - middle) * vec2(1., -1.);
    let before = (m.shift, m.mesh.brush);
    m.shift = Vec2::ZERO;
    m.mesh.brush = m.mesh.brush.map(|c| c * even);
    m.face(
        face.map(|p| w.at(p.x, p.y, d[1])),
        w.out,
        face.map(&picture),
    );
    for i in 0..4 {
        let j = (i + 1) % 4;
        let (a, b) = (corners[i], corners[j]);
        let mut out = (b - a).perp().normalize_or_zero();
        if out.dot(a - middle) < 0. {
            out = -out;
        }
        let out = w.along * out.x + w.up * out.y;
        let edge = d[1] - WORN;
        // Worn pale where the weather and shoulders reach it.
        let brush = m.mesh.brush;
        m.mesh.brush = brush.map(|c| c * 1.12);
        m.face(
            [
                w.at(face[i].x, face[i].y, d[1]),
                w.at(face[j].x, face[j].y, d[1]),
                w.at(b.x, b.y, edge),
                w.at(a.x, a.y, edge),
            ],
            w.out + out,
            [picture(face[i]), picture(face[j]), picture(b), picture(a)],
        );
        m.mesh.brush = brush;
        let back = (edge - d[0]).min(0.3);
        let inward = vec2(0., back * 0.5);
        m.face(
            [
                w.at(a.x, a.y, edge),
                w.at(b.x, b.y, edge),
                w.at(b.x, b.y, d[0]),
                w.at(a.x, a.y, d[0]),
            ],
            out,
            [
                bed - vec2(a.distance(b) / 2., 0.) - inward,
                bed + vec2(a.distance(b) / 2., 0.) - inward,
                bed + vec2(a.distance(b) / 2., 0.) + inward,
                bed - vec2(a.distance(b) / 2., 0.) + inward,
            ],
        );
    }
    (m.shift, m.mesh.brush) = before;
}

/// One stone in the face of a wall at `d`, with the mortar round it.
pub(in crate::city) fn bedded(
    m: &mut Carving,
    w: &Wall,
    corners: [Vec2; 4],
    d: f32,
    out: f32,
    seed: usize,
) {
    let middle = (corners[0] + corners[1] + corners[2] + corners[3]) / 4.;
    let brush = m.mesh.brush;
    m.mesh.brush = brush.map(|c| c * 0.66);
    let joint = corners.map(|p| p + (p - middle).signum() * 0.003);
    m.flat(w, joint, d + 0.002);
    m.mesh.brush = brush;
    dressed(m, w, corners, [d - 0.05, d + out], seed);
}

/// The same for an upright one.
pub(in crate::city) fn stone(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span, seed: usize) {
    let corners = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    dressed(m, w, corners, d, seed);
}

/// `n` + 1 places at equal distances along a line, each with the way from the opening.
fn paces(path: &[Vec2], n: usize) -> Vec<(Vec2, Vec2)> {
    let long: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut places = Vec::new();
    let mut run = 0.;
    for pair in path.windows(2) {
        let piece = pair[0].distance(pair[1]);
        let out = (pair[1] - pair[0]).perp().normalize();
        while places.len() < n + 1 && places.len() as f32 * long / n as f32 <= run + piece + 1e-3 {
            let share = (places.len() as f32 * long / n as f32 - run) / piece;
            places.push((pair[0].lerp(pair[1], share), out));
        }
        run += piece;
    }
    places
}

/// An arch of single stones, `wide` from the opening outward and about `each` along it.
/// They have moved a little since they were set, and a few are gone.
pub(in crate::city) fn voussoirs(
    m: &mut Carving,
    w: &Wall,
    path: &[Vec2],
    wide: f32,
    d: Span,
    each: f32,
    seed: usize,
) {
    let long: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
    let n = (long / each).round().max(3.) as usize;
    let places = paces(path, n);
    // What shows in the joints.
    let bed = [
        vec2(0.012, d[0]),
        vec2(0.012, d[1] - 0.05),
        vec2(wide, d[1] - 0.05),
    ];
    let before = m.mesh.brush;
    m.brush([0.32, 0.31, 0.29]);
    sweep(m, w, path, &bed);
    m.mesh.brush = before;
    for i in 0..n {
        let ((a, x), (b, y)) = (places[i], places[i + 1]);
        let joint = (b - a).normalize() * 0.005;
        let far = wide * (1. + 0.09 * chance(seed, i));
        let out = d[1] + 0.012 * chance(seed + 7, i);
        let (a, b) = (a + joint, b - joint);
        dressed(
            m,
            w,
            [a, b, b + y * far, a + x * far],
            [d[0], out],
            seed + i,
        );
    }
}

/// The mouldings of an old doorway, one order behind the other: `n` of them from the
/// opening at depth `d[0]` outward to the wall at `d[1]`, each `wide`.
pub(in crate::city) fn orders(n: usize, wide: f32, d: Span) -> Vec<Vec2> {
    let rise = (d[1] - d[0]) / n as f32;
    let mut profile = Vec::new();
    for i in 0..n {
        let (r, d) = (i as f32 * wide, d[0] + i as f32 * rise);
        profile.push(vec2(r, d - 0.05));
        profile.extend(roll(r + 0.02 * wide, 0.56 * wide, d - 0.01, 0.36 * wide));
        profile.push(vec2(r + 0.66 * wide, d - 0.05));
        profile.push(vec2(r + 0.84 * wide, d + 0.35 * rise));
        profile.push(vec2(r + wide, d + rise - 0.05));
    }
    profile.push(vec2(n as f32 * wide, d[1]));
    profile
}

/// Loose stones along the top of a wall, some of them gone.
pub(in crate::city) fn torn(m: &mut Carving, w: &Wall, u: Span, y: f32, d: Span, seed: usize) {
    let mut at = u[0];
    let mut i = 0;
    while at < u[1] - 0.12 {
        let long = (0.42 + 0.14 * chance(seed, i)).min(u[1] - at);
        let high = 0.2 + 0.07 * chance(seed + 3, i);
        if chance(seed + 5, i) > -0.72 {
            let out = 0.03 * chance(seed + 9, i);
            stone(
                m,
                w,
                [at + 0.006, at + long - 0.006],
                [y - 0.05, y + high],
                [d[0], d[1] + out],
                seed + i,
            );
        }
        at += long;
        i += 1;
    }
}

/// An old beam from `a` to `b`. `half` is half its breadth and half its depth, and the
/// broad side looks along `face`. It was hewn by hand and is nowhere quite straight.
pub(in crate::city) fn beam(
    m: &mut Carving,
    [a, b]: [Vec3; 2],
    half: Span,
    face: Vec3,
    seed: usize,
) {
    let long = a.distance(b);
    let axis = (b - a) / long;
    let side = axis.cross(face).normalize_or(Vec3::X);
    let over = side.cross(axis);
    let parts = (long / 1.1).ceil().max(1.) as usize;
    let bow = 0.010 * long.min(4.) * chance(seed, 1);
    let ring = |k: usize| {
        let share = k as f32 / parts as f32;
        let middle = a.lerp(b, share) + (over + side * 0.6) * (bow * 4. * share * (1. - share));
        let thick = 1. + 0.07 * chance(seed + k, 2);
        let (x, z) = (side * half[0] * thick, over * half[1] * thick);
        [
            middle - x + z,
            middle + x + z,
            middle + x - z,
            middle - x - z,
        ]
    };
    let start = vec2(0.19 + 0.39 * (seed % 9) as f32, 0.37 * (seed % 7) as f32);
    let wide = [half[0], half[1], half[0], half[1]].map(|h| 2. * h);
    for k in 0..parts {
        let (low, high) = (ring(k), ring(k + 1));
        let run = [k, k + 1].map(|k| k as f32 / parts as f32 * long);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let out = [over, side, -over, -side][i];
            m.face(
                [low[i], low[j], high[j], high[i]],
                out,
                [
                    start + vec2(0., run[0]),
                    start + vec2(wide[i], run[0]),
                    start + vec2(wide[i], run[1]),
                    start + vec2(0., run[1]),
                ],
            );
        }
    }
    for (end, out) in [(ring(0), -axis), (ring(parts), axis)] {
        m.face(end, out, [start, start, start, start]);
    }
}

/// Rows of squares up one side of a roof.
const ROWS: usize = 5;

/// One side of a roof, from the eaves up to a ridge that has sunk by `sag` in the middle.
/// Both run the same way.
#[derive(Clone, Copy)]
pub(in crate::city) struct Slope {
    pub(in crate::city) eaves: [Vec3; 2],
    pub(in crate::city) ridge: [Vec3; 2],
    pub(in crate::city) sag: f32,
    pub(in crate::city) seed: usize,
}

impl Slope {
    fn parts(&self) -> usize {
        (self.eaves[0].distance(self.eaves[1]) / 1.7).ceil() as usize
    }

    /// How far a roof whose ridge sags so much has sunk there: at the ridge, and between it and the
    /// eaves.
    fn sunk(sag: f32, s: f32, t: f32) -> [f32; 2] {
        let sunk = sag * 4. * s * (1. - s);
        [sunk, (sunk * 0.5 + 0.03) * 4. * t * (1. - t)]
    }

    /// How high the slates are `s` of the way along and `t` of the way up, from eaves to ridge.
    pub(in crate::city) fn height([low, high]: [f32; 2], sag: f32, s: f32, t: f32) -> f32 {
        let [sunk, hollow] = Self::sunk(sag, s, t);
        low + (high - sunk - low) * t - hollow
    }

    fn knot(&self, i: usize, k: usize) -> Vec3 {
        let n = self.parts();
        let (s, t) = (i as f32 / n as f32, k as f32 / ROWS as f32);
        let low = self.eaves[0].lerp(self.eaves[1], s);
        let [sunk, hollow] = Self::sunk(self.sag, s, t);
        let high = self.ridge[0].lerp(self.ridge[1], s) - Vec3::Y * sunk;
        let loose = if i == 0 || i == n { 0.015 } else { 0.05 };
        low.lerp(high, t) - Vec3::Y * (hollow + loose * chance(self.seed + k, i))
    }

    /// A place on it: `s` of the way along and `t` of the way up.
    pub(in crate::city) fn at(&self, s: f32, t: f32) -> Vec3 {
        let (x, y) = (s * self.parts() as f32, t * ROWS as f32);
        let i = (x as usize).min(self.parts() - 1);
        let k = (y as usize).min(ROWS - 1);
        let (x, y) = (x - i as f32, y - k as f32);
        let low = self.knot(i, k).lerp(self.knot(i + 1, k), x);
        low.lerp(self.knot(i, k + 1).lerp(self.knot(i + 1, k + 1), x), y)
    }

    /// Straight up out of the slates.
    fn out(&self) -> Vec3 {
        let across = self.eaves[1] - self.eaves[0];
        let out = across.cross(self.ridge[0] - self.eaves[0]).normalize();
        if out.y < 0. { -out } else { out }
    }

    /// The slates, brown with moss where the wet stays longest.
    pub(in crate::city) fn lay(&self, m: &mut Carving) {
        let long = self.eaves[0].distance(self.eaves[1]);
        let tall = self.eaves[0].distance(self.ridge[0]);
        let n = self.parts();
        let out = self.out();
        let brush = m.mesh.brush;
        for i in 0..n {
            for k in 0..ROWS {
                let corners = [
                    self.knot(i, k),
                    self.knot(i + 1, k),
                    self.knot(i + 1, k + 1),
                    self.knot(i, k + 1),
                ];
                let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
                let normal = if normal.dot(out) < 0. {
                    -normal
                } else {
                    normal
                };
                let tone = 1. + 0.10 * chance(self.seed + 13 * k, i);
                let moss = if k < 2 {
                    0.5 + 0.5 * chance(self.seed + 3, i + k)
                } else {
                    0.
                };
                m.mesh.brush = [
                    brush[0] * tone * (1. - 0.14 * moss),
                    brush[1] * tone,
                    brush[2] * tone * (1. - 0.34 * moss),
                    1.,
                ];
                let uv = |i: usize, k: usize| {
                    let along = i as f32 / n as f32 * long;
                    vec2(along, -(k as f32 / ROWS as f32) * tall)
                };
                let uv = [uv(i, k), uv(i + 1, k), uv(i + 1, k + 1), uv(i, k + 1)];
                m.face(corners, normal, uv);
            }
        }
        m.mesh.brush = brush;
    }

    /// Slates have slid away in `n` places, and the dark shows between the laths.
    pub(in crate::city) fn gaps(&self, m: &mut Carving, n: usize) {
        let brush = m.mesh.brush;
        m.brush([0.10, 0.095, 0.09]);
        let long = self.eaves[0].distance(self.eaves[1]);
        let tall = self.eaves[0].distance(self.ridge[0]);
        for i in 0..n {
            let s = 0.5 + 0.47 * chance(self.seed + 31, i);
            let t = 0.45 + 0.38 * chance(self.seed + 37, i);
            // A few slates wide and two or three high, all with their own edge.
            for row in 0..3 {
                let wide = (0.34 + 0.22 * chance(self.seed + row, i)) / long;
                let t = t + 0.22 * row as f32 / tall;
                let s = s + 0.12 * chance(self.seed + 41, i + row) / long;
                let s = s.min(0.98 - wide);
                let up = 0.225 / tall;
                let lift = self.out() * 0.012;
                let corners = [
                    self.at(s, t) + lift,
                    self.at(s + wide, t) + lift,
                    self.at(s + wide, t + up) + lift,
                    self.at(s, t + up) + lift,
                ];
                m.face(corners, self.out(), [Vec2::ZERO; 4]);
            }
        }
        m.mesh.brush = brush;
    }

    /// Boards nailed flat over a hole, from `s` and `t` on. One of them has slid down.
    pub(in crate::city) fn mend(
        &self,
        m: &mut Carving,
        [s, t]: Span,
        [wide, tall]: Span,
        seed: usize,
    ) {
        let long = self.eaves[0].distance(self.eaves[1]);
        let high = self.eaves[0].distance(self.ridge[0]);
        let out = self.out();
        let n = (wide / 0.24) as usize;
        for i in 0..n {
            let s = s + 0.24 * (i as f32 + 0.5) / long;
            let slip = if i == seed % n {
                -0.34
            } else {
                0.09 * chance(seed, i)
            };
            let from = t + slip / high;
            let to = from + tall * (1. + 0.14 * chance(seed + 2, i)) / high;
            let lift = out * (0.030 + 0.012 * (i % 2) as f32);
            let ends = [
                self.at(s, from.max(0.)) + lift,
                self.at(s, to.min(1.)) + lift,
            ];
            beam(m, ends, [0.112, 0.011], out, seed + i);
        }
        let s1 = s + 0.24 * n as f32 / long;
        let t = t + 0.7 * tall / high;
        let lift = out * 0.062;
        let ends = [self.at(s, t) + lift, self.at(s1, t) + lift];
        beam(m, ends, [0.045, 0.014], out, seed + 3);
    }
}

/// Draws a profile along an arch and its legs as `sweep` does, but in drums about `each`
/// long, one hardly paler than the next. The picture lies on it as on the wall beside it: its
/// courses go through from shaft to shaft, and the rain has run down along them.
pub(in crate::city) fn drums(
    m: &mut Carving,
    w: &Wall,
    path: &[Vec2],
    profile: &[Vec2],
    each: f32,
    seed: usize,
) {
    let n = path.len();
    let away: Vec<Vec2> = (0..n)
        .map(|i| {
            let (i, j) = (i.max(1), (i + 1).min(n - 1));
            let before = (path[i] - path[i - 1]).perp().normalize();
            let after = (path[j] - path[j - 1]).perp().normalize();
            let middle = (before + after).normalize_or(before);
            middle / middle.dot(before).max(0.35)
        })
        .collect();
    let (shift, brush) = (m.shift, m.mesh.brush);
    m.shift = vec2(0.11 * seed as f32, 0.07 * seed as f32);
    let mut run = 0.;
    for i in 0..n - 1 {
        let piece = path[i].distance(path[i + 1]);
        for [s, t] in split([0., 1.], each / piece) {
            let k = ((run + piece * (s + t) / 2.) / each) as usize;
            m.mesh.brush = brush.map(|c| c * (1. + 0.05 * chance(seed, k)));
            let side = |s: f32| away[i].lerp(away[i + 1], s);
            let at = |s: f32, r: Vec2| {
                let on = path[i].lerp(path[i + 1], s) + side(s) * r.x;
                w.at(on.x, on.y, r.y)
            };
            let up = [s, t].map(|s| -(run + piece * s));
            let mut across = 0.;
            for edge in profile.windows(2) {
                let (p, q) = (edge[0], edge[1]);
                let lean = (q - p).normalize_or_zero();
                let normal = |s: f32| {
                    let side = side(s).normalize();
                    (w.along * side.x + w.up * side.y) * -lean.y + w.out * lean.x
                };
                let next = across + p.distance(q);
                m.smooth(
                    [at(s, p), at(t, p), at(t, q), at(s, q)],
                    [normal(s), normal(t), normal(t), normal(s)],
                    [
                        vec2(across, up[0]),
                        vec2(across, up[1]),
                        vec2(next, up[1]),
                        vec2(next, up[0]),
                    ],
                );
                across = next;
            }
        }
        run += piece;
    }
    m.shift = shift;
    m.mesh.brush = brush;
}

/// A trunk with its bark off, as thick as `r[0]` at the foot and `r[1]` at the head.
pub(in crate::city) fn trunk(m: &mut Carving, [a, b]: [Vec3; 2], r: Span, seed: usize) {
    const SIDES: usize = 9;
    let axis = (b - a).normalize();
    let across = axis.any_orthonormal_vector();
    let over = axis.cross(across);
    let long = a.distance(b);
    let parts = (long / 0.55).ceil() as usize;
    let way = |i: usize| {
        let (sin, cos) = (TAU * i as f32 / SIDES as f32).sin_cos();
        across * cos + over * sin
    };
    let ring = |k: usize| {
        let share = k as f32 / parts as f32;
        let sway = across * (0.02 * chance(seed, k));
        let thick = (r[0] + (r[1] - r[0]) * share) * (1. + 0.05 * chance(seed + 1, k));
        (a.lerp(b, share) + sway, thick)
    };
    let start = vec2(0.21 + 0.39 * (seed % 8) as f32, 0.31 * (seed % 5) as f32);
    for k in 0..parts {
        let ((low, thick), (high, thin)) = (ring(k), ring(k + 1));
        let v = [k, k + 1].map(|k| k as f32 / parts as f32 * long);
        for i in 0..SIDES {
            // Not quite round.
            let knob = |i: usize| 1. + 0.07 * chance(seed + 2, i % SIDES);
            let (p, q) = (way(i), way(i + 1));
            let (g, h) = (knob(i), knob(i + 1));
            let u = [i, i + 1].map(|i| i as f32 * 0.045);
            m.smooth(
                [
                    low + p * (thick * g),
                    low + q * (thick * h),
                    high + q * (thin * h),
                    high + p * (thin * g),
                ],
                [p, q, q, p],
                [
                    start + vec2(u[0], v[0]),
                    start + vec2(u[1], v[0]),
                    start + vec2(u[1], v[1]),
                    start + vec2(u[0], v[1]),
                ],
            );
            if k + 1 == parts {
                let rim = [high + p * (thin * g), high + q * (thin * h)];
                m.face([high, rim[0], rim[1]], axis, [start; 3]);
            }
        }
    }
}

/// A field stone half sunk in the ground, `size` along the wall, up and out.
pub(in crate::city) fn boulder(m: &mut Carving, w: &Wall, at: Vec3, size: Vec3, seed: usize) {
    const SIDES: usize = 8;
    const TIERS: usize = 4;
    let knot = |i: usize, k: usize| {
        let turn = TAU * (i % SIDES) as f32 / SIDES as f32;
        let rise = 1.75 * k as f32 / TIERS as f32 - 0.25;
        let bump = if k == TIERS {
            1.
        } else {
            1. + 0.20 * chance(seed + k, i % SIDES)
        };
        let level = rise.min(FRAC_PI_2).cos() * bump;
        let way = w.along * (turn.cos() * level * size.x)
            + w.out * (turn.sin() * level * size.z)
            + w.up * (rise.sin() * size.y * bump);
        at + way
    };
    let before = (m.shift, m.mesh.brush);
    m.shift = Vec2::ZERO;
    let (bed, even) = block(seed);
    m.mesh.brush = m.mesh.brush.map(|c| c * even);
    for i in 0..SIDES {
        for k in 0..TIERS {
            let corners = [
                knot(i, k),
                knot(i + 1, k),
                knot(i + 1, k + 1),
                knot(i, k + 1),
            ];
            // Broken faces with worn edges between them. As round as an egg they looked like sacks.
            let flat = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
            let flat = flat.normalize_or(Vec3::Y);
            let middle = (corners[0] + corners[1] + corners[2] + corners[3]) / 4.;
            let flat = flat * (middle - at).dot(flat).signum();
            let normals = corners.map(|p| {
                let out = p - at;
                let [x, y, z] = [out.dot(w.along), out.dot(w.up), out.dot(w.out)];
                let [x, y, z] = [
                    x / (size.x * size.x),
                    y / (size.y * size.y),
                    z / (size.z * size.z),
                ];
                let round = (w.along * x + w.up * y + w.out * z).normalize_or(Vec3::Y);
                (round * 0.4 + flat).normalize_or(Vec3::Y)
            });
            let uv =
                |i: usize, k: usize| bed + vec2(0.07 * i as f32 - 0.28, 0.06 * k as f32 - 0.12);
            let uv = [uv(i, k), uv(i + 1, k), uv(i + 1, k + 1), uv(i, k + 1)];
            m.smooth(corners, normals, uv);
        }
    }
    (m.shift, m.mesh.brush) = before;
}

/// One thick slab that lies askew: the corners of its upper side, in either turn.
pub(in crate::city) fn slab(m: &mut Carving, top: [Vec3; 4], thick: f32, seed: usize) {
    slab_of_one(m, top, thick, [0.8, 1.], seed);
}

/// The same, for a slab that is larger than any block in the picture. `size` is how many metres
/// of that lie on one metre of its upper side, and of its edges.
pub(in crate::city) fn slab_of_one(
    m: &mut Carving,
    top: [Vec3; 4],
    thick: f32,
    size: [f32; 2],
    seed: usize,
) {
    let out = (top[2] - top[0]).cross(top[3] - top[1]).normalize();
    let out = if out.y < 0. { -out } else { out };
    let middle = (top[0] + top[1] + top[2] + top[3]) / 4.;
    let before = (m.shift, m.mesh.brush);
    m.shift = Vec2::ZERO;
    let (bed, even) = block(seed);
    m.mesh.brush = m.mesh.brush.map(|c| c * even);
    let along = (top[1] - top[0]).normalize();
    let up = along.cross(out);
    let uv = top.map(|p| bed + vec2((p - middle).dot(along), (p - middle).dot(up)) * size[0]);
    m.face(top, out, uv);
    for i in 0..4 {
        let (a, b) = (top[i], top[(i + 1) % 4]);
        let mut side = (b - a).cross(out).normalize();
        if side.dot(a - middle) < 0. {
            side = -side;
        }
        let half = a.distance(b) / 2. * size[1];
        let deep = thick * size[1];
        let under = out * thick;
        m.face(
            [a, b, b - under, a - under],
            side,
            [
                bed + vec2(-half, 0.),
                bed + vec2(half, 0.),
                bed + vec2(half, deep),
                bed + vec2(-half, deep),
            ],
        );
    }
    (m.shift, m.mesh.brush) = before;
}

/// What the rain has washed down from a ledge: thin black runs of all lengths. They fade
/// to either side. The picture of the soot fades downwards.
pub(in crate::city) fn runs(
    m: &mut Carving,
    w: &Wall,
    u: Span,
    y: f32,
    long: f32,
    d: f32,
    seed: usize,
) {
    let mut at = u[0];
    let mut i = 0;
    while at < u[1] - 0.08 {
        let wide = (0.34 + 0.24 * chance(seed, i)).min(u[1] - at);
        if chance(seed + 2, i) > -0.45 {
            let foot = y - long * (0.62 + 0.38 * chance(seed + 1, i));
            streak(m, w, [at, at + wide], [foot, y], d, seed + i);
        }
        at += wide * 0.75 + 0.12 + 0.12 * chance(seed + 3, i);
        i += 1;
    }
}

/// One such run.
pub(in crate::city) fn streak(m: &mut Carving, w: &Wall, u: Span, y: Span, d: f32, seed: usize) {
    const PICTURE: f32 = 7.;
    let start = 0.5 + 0.49 * chance(seed, 17);
    let middle = (u[0] + u[1]) / 2.;
    for (outer, side) in [(u[0], -1.), (u[1], 1.)] {
        let first = m.mesh.positions.len();
        let points = [
            vec2(outer, y[0]),
            vec2(middle, y[0]),
            vec2(middle, y[1]),
            vec2(outer, y[1]),
        ];
        m.face(
            points.map(|p| w.at(p.x, p.y, d + 0.004)),
            w.out,
            points.map(|p| {
                let across = start + (p.x - middle) / PICTURE;
                vec2(across, (y[1] - p.y) / (y[1] - y[0]))
            }),
        );
        let foot = w.at(middle, 0., 0.);
        let places = m.mesh.positions[first..].iter();
        for (place, colour) in places.zip(&mut m.mesh.colors[first..]) {
            let from = (Vec3::from_array(*place) - foot).dot(w.along) * side;
            colour[3] = if from > 0.01 { 0. } else { 1.15 };
        }
    }
}

/// A crack that runs down through the joints from `from` to the height `to`, and leans to
/// one side (`way` -1 or 1). It is a line of black laid on the stone.
pub(in crate::city) fn crack(
    m: &mut Carving,
    w: &Wall,
    from: Vec2,
    to: f32,
    d: f32,
    way: f32,
    seed: usize,
) {
    let before = m.mesh.brush;
    m.brush([0.05, 0.048, 0.045]);
    let mut at = from;
    let mut i = 0;
    let long = from.y - to;
    while at.y > to {
        // Widest in the middle of its way.
        let share = ((from.y - at.y) / long).clamp(0., 1.);
        let half = 0.003 + 0.009 * (4. * share * (1. - share)) + 0.002 * chance(seed, i);
        let down = 0.21 + 0.06 * chance(seed + 1, i);
        let aside = (0.13 + 0.17 * chance(seed + 2, i)) * way;
        let turn = vec2(at.x + 0.02 * chance(seed + 3, i), at.y - down);
        let next = vec2(turn.x + aside, turn.y + 0.012 * chance(seed + 4, i));
        let bed = half * 0.7;
        m.flat(
            w,
            [
                vec2(at.x - half, at.y + bed),
                vec2(at.x + half, at.y + bed),
                vec2(turn.x + half, turn.y - bed),
                vec2(turn.x - half, turn.y - bed),
            ],
            d,
        );
        m.flat(
            w,
            [
                vec2(turn.x, turn.y - bed),
                vec2(next.x, next.y - bed),
                vec2(next.x, next.y + bed),
                vec2(turn.x, turn.y + bed),
            ],
            d,
        );
        at = next;
        i += 1;
    }
    m.mesh.brush = before;
}

/// An iron tie through the wall, with a cross on its end that holds the crack together.
pub(in crate::city) fn tie(m: &mut Carving, w: &Wall, at: Vec2, d: f32, lean: f32) {
    m.brush([1.6, 1.25, 1.]);
    for turn in [lean, lean + 1.45] {
        let way = Vec2::from_angle(turn) * 0.34;
        let ends = [at - way, at + way].map(|p| w.at(p.x, p.y, d + 0.022));
        beam(m, ends, [0.032, 0.014], w.out, 2);
    }
}

/// Holes where the masons' scaffold went into the wall. Nobody filled them.
pub(in crate::city) fn putlogs(m: &mut Carving, w: &Wall, places: &[[f32; 2]], d: f32) {
    let before = m.mesh.brush;
    for (i, [u, y]) in places.iter().enumerate() {
        let corner = |k: usize, x: f32, z: f32| {
            let half = 0.055 + 0.012 * chance(i + 3, k);
            vec2(u + x * half, y + z * half)
        };
        let ring = [
            corner(0, -1., -1.),
            corner(1, 1., -1.),
            corner(2, 1., 1.),
            corner(3, -1., 1.),
        ];
        m.brush([0.13, 0.12, 0.11]);
        m.flat(w, ring, d);
        // The floor of the hole takes a little light.
        m.brush([0.42, 0.40, 0.37]);
        let low = ring[0].lerp(ring[3], 0.22);
        let to = ring[1].lerp(ring[2], 0.2);
        m.flat(w, [ring[0], ring[1], to, low], d + 0.001);
    }
    m.mesh.brush = before;
}

/// Green by the foot of the walls and on every ledge, where the wet stays.
pub(in crate::city) fn moss(mesh: &mut MeshData) {
    let normals = mesh.normals.iter();
    for ((p, n), colour) in mesh.positions.iter().zip(normals).zip(&mut mesh.colors) {
        // Unevenly, but the same at the same place.
        let wave = (p[0] * 1.9 + p[2] * 1.3).sin() * (p[0] * 0.7 - p[2] * 2.3).sin();
        let foot = ((0.75 + 0.45 * wave - p[1]) / 0.8).clamp(0., 1.);
        let ledge = ((n[1] - 0.35) / 0.4).clamp(0., 1.);
        let green = (0.62 * foot).max(ledge * (0.42 + 0.30 * wave));
        colour[0] *= 1. - 0.30 * green;
        colour[1] *= 1. - 0.14 * green;
        colour[2] *= 1. - 0.42 * green;
    }
}

/// Moves what was carved in the city of its own floor up to that floor, into one batch.
pub(in crate::city) fn join(all: &mut MeshData, part: MeshData, lift: f32) {
    let first = all.positions.len() as u32;
    all.positions
        .extend(part.positions.iter().map(|p| [p[0], p[1] + lift, p[2]]));
    all.normals.extend(part.normals);
    all.uvs.extend(part.uvs);
    all.colors.extend(part.colors);
    all.indices.extend(part.indices.iter().map(|i| i + first));
}
