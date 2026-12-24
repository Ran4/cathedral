//! What the masons of the Ilvane had beside the tools of the Lanthorn: arches of single
//! stones, the rubble that shut them, torn wall tops, old beams and sagging roofs.

use crate::city::{MeshData, cathedral::carve::*};
use bevy::{math::vec2, prelude::*};

/// Metres of surface in one tile of each picture.
const ASHLAR_M: f32 = 5.4;
const RUBBLE_M: f32 = 4.8;
const TIMBER_M: f32 = 3.5;
const PLASTER_M: f32 = 7.;
const SLATE_M: f32 = 7.;

/// Walls go on down into the soil. The ground round the chapel lies up to 0.7 m over its
/// floor on one side and as much under it on another.
pub(super) const SOIL: f32 = -1.;

/// The middles of the largest stones in the picture of the ashlar, in metres. The script
/// that makes the picture prints them.
const BLOCKS: [Vec2; 10] = [
    vec2(0.80, 5.25),
    vec2(1.17, 2.03),
    vec2(3.67, 4.09),
    vec2(3.95, 2.50),
    vec2(0.54, 2.03),
    vec2(1.80, 2.03),
    vec2(3.40, 2.03),
    vec2(0.98, 4.10),
    vec2(2.58, 4.09),
    vec2(4.24, 4.09),
];

/// Old stone, and the paler one of the arches.
pub(super) const OLD: [f32; 3] = [1., 1., 1.];
pub(super) const ARCH: [f32; 3] = [1.16, 1.18, 1.2];
/// The rubble in the arches, and the darker one of the low walls.
pub(super) const FILL: [f32; 3] = [0.98, 0.98, 0.97];
pub(super) const ROUGH: [f32; 3] = [0.80, 0.79, 0.78];
/// Oak that has stood out in the rain.
pub(super) const WEATHERED: [f32; 3] = [2.3, 2.9, 3.7];
pub(super) const TARRED: [f32; 3] = [0.85, 0.85, 0.85];

/// Everything under the chisel, one batch to a material.
pub(super) struct Works {
    pub(super) ashlar: Carving,
    pub(super) rubble: Carving,
    pub(super) wood: Carving,
    pub(super) plaster: Carving,
    pub(super) slate: Carving,
    pub(super) iron: Carving,
    /// The inside of the cell, which has a material of its own.
    pub(super) room: Carving,
    /// Dark runs, laid a hair before the stone.
    pub(super) soot: Carving,
}

impl Works {
    pub(super) fn new() -> Self {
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

    pub(super) fn batches(&mut self) -> [&mut Carving; 8] {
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
pub(super) fn chance(seed: usize, i: usize) -> f32 {
    ((seed * 7919 + i * 3571 + seed * i * 31) % 2003) as f32 / 1001. - 1.
}

/// Paints what has been carved since `first`, by its place on the wall: along, up and out.
pub(super) fn shade(m: &mut Carving, w: &Wall, first: usize, light: impl Fn(Vec3) -> f32) {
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
pub(super) fn crown(arch: &Arch, u: f32) -> f32 {
    let radius = (arch.half * arch.half + arch.rise * arch.rise) / (2. * arch.half);
    let from = radius - arch.half + (u - arch.u).abs();
    arch.spring + (radius * radius - from * from).max(0.).sqrt()
}

/// A wall from `foot` to `top`, which may slope or be torn, with a hole in it.
pub(super) fn walled(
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
pub(super) fn square(u: Span, y: Span) -> Hole {
    vec![[u[0], y[0], y[1]], [u[1], y[0], y[1]]]
}

/// The rubble that shuts an arch, darkest in its corners.
pub(super) fn sealed(m: &mut Carving, w: &Wall, arch: &Arch, foot: f32, d: f32, deep: f32) {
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
pub(super) fn dressed(m: &mut Carving, w: &Wall, corners: [Vec2; 4], d: Span, seed: usize) {
    const WORN: f32 = 0.017;
    let middle = (corners[0] + corners[1] + corners[2] + corners[3]) / 4.;
    let face = corners.map(|p| p + (middle - p).normalize_or_zero() * WORN * 1.4);
    let bed = BLOCKS[seed % 10];
    let picture = |p: Vec2| bed + (p - middle) * vec2(1., -1.);
    let before = m.shift;
    m.shift = Vec2::ZERO;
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
        m.mesh.brush = brush.map(|c| c * 1.24);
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
    m.shift = before;
}

/// The same for an upright one.
pub(super) fn stone(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span, seed: usize) {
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
pub(super) fn voussoirs(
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
pub(super) fn orders(n: usize, wide: f32, d: Span) -> Vec<Vec2> {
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
pub(super) fn torn(m: &mut Carving, w: &Wall, u: Span, y: f32, d: Span, seed: usize) {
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
pub(super) fn beam(m: &mut Carving, [a, b]: [Vec3; 2], half: Span, face: Vec3, seed: usize) {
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

/// One slope of a roof: from the eaves up to the ridge, which has sunk by `sag` in the
/// middle. Both run the same way.
pub(super) fn pitch(m: &mut Carving, eaves: [Vec3; 2], ridge: [Vec3; 2], sag: f32, seed: usize) {
    const ROWS: usize = 4;
    let long = eaves[0].distance(eaves[1]);
    let parts = (long / 2.2).ceil() as usize;
    let at = |i: usize, k: usize| {
        let (s, t) = (i as f32 / parts as f32, k as f32 / ROWS as f32);
        let low = eaves[0].lerp(eaves[1], s);
        let high = ridge[0].lerp(ridge[1], s) - Vec3::Y * (sag * 4. * s * (1. - s));
        let hollow = (sag * 0.7 + 0.03) * 4. * t * (1. - t);
        let wave = if k == 0 || i == 0 || i == parts {
            0.02
        } else {
            0.05
        };
        low.lerp(high, t) - Vec3::Y * (hollow * s * (1. - s) * 4. + wave * chance(seed + k, i))
    };
    let slope = (eaves[0] + eaves[1]).distance(ridge[0] + ridge[1]) / 2.;
    let across = (eaves[1] - eaves[0]).cross(ridge[0] - eaves[0]);
    let up = if across.y < 0. { -across } else { across };
    for i in 0..parts {
        for k in 0..ROWS {
            let corners = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
            let normal = if normal.dot(up) < 0. { -normal } else { normal };
            let uv = |i: usize, k: usize| {
                vec2(
                    i as f32 / parts as f32 * long,
                    -(k as f32 / ROWS as f32) * slope,
                )
            };
            m.face(
                corners,
                normal,
                [uv(i, k), uv(i + 1, k), uv(i + 1, k + 1), uv(i, k + 1)],
            );
        }
    }
}

/// Boards nailed over a hole in a roof. `corner` lies at the eaves' end of it, `along` and
/// `up` go along the roof and up its slope.
pub(super) fn mended(
    m: &mut Carving,
    corner: Vec3,
    [along, up]: [Vec3; 2],
    [wide, tall]: Span,
    seed: usize,
) {
    let out = up.cross(along).normalize();
    let out = if out.y < 0. { -out } else { out };
    let n = (wide / 0.26) as usize;
    for i in 0..n {
        let at = corner + along * (0.26 * (i as f32 + 0.5)) + out * 0.07;
        let slip = 0.16 * chance(seed, i);
        let long = tall * (1. + 0.12 * chance(seed + 2, i));
        beam(
            m,
            [at + up * slip, at + up * (slip + long)],
            [0.122, 0.016],
            out,
            seed + i,
        );
    }
    for share in [0.22, 0.78] {
        let at = corner + up * (tall * share) + out * 0.105;
        beam(
            m,
            [at, at + along * (0.26 * n as f32)],
            [0.05, 0.02],
            out,
            seed + 3,
        );
    }
}

/// A crack that runs down through the joints from `from` to the height `to`, and leans to
/// one side (`way` -1 or 1). It is a line of black laid on the stone.
pub(super) fn crack(m: &mut Carving, w: &Wall, from: Vec2, to: f32, d: f32, way: f32, seed: usize) {
    let before = m.mesh.brush;
    m.brush([0.05, 0.048, 0.045]);
    let mut at = from;
    let mut i = 0;
    let long = from.y - to;
    while at.y > to {
        // Widest in the middle of its way.
        let share = ((from.y - at.y) / long).clamp(0., 1.);
        let half = 0.004 + 0.016 * (4. * share * (1. - share)) + 0.003 * chance(seed, i);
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
pub(super) fn tie(m: &mut Carving, w: &Wall, at: Vec2, d: f32, lean: f32) {
    m.brush([1.6, 1.25, 1.]);
    for turn in [lean, lean + 1.45] {
        let way = Vec2::from_angle(turn) * 0.34;
        let ends = [at - way, at + way].map(|p| w.at(p.x, p.y, d + 0.022));
        beam(m, ends, [0.032, 0.014], w.out, 2);
    }
}

/// Holes where the masons' scaffold went into the wall. Nobody filled them.
pub(super) fn putlogs(m: &mut Carving, w: &Wall, places: &[[f32; 2]], d: f32) {
    let before = m.mesh.brush;
    m.brush([0.07, 0.066, 0.06]);
    for (i, [u, y]) in places.iter().enumerate() {
        let half = 0.075 + 0.012 * chance(3, i);
        let u = [u - half, u + half];
        panel(m, w, u, [y - half, y + half * 0.8], d, 1.);
    }
    m.mesh.brush = before;
}

/// Green by the foot of the walls and on every ledge, where the wet stays.
pub(super) fn moss(mesh: &mut MeshData) {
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
pub(super) fn join(all: &mut MeshData, part: MeshData, lift: f32) {
    let first = all.positions.len() as u32;
    all.positions
        .extend(part.positions.iter().map(|p| [p[0], p[1] + lift, p[2]]));
    all.normals.extend(part.normals);
    all.uvs.extend(part.uvs);
    all.colors.extend(part.colors);
    all.indices.extend(part.indices.iter().map(|i| i + first));
}
