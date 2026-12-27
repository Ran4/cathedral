//! The churchyard. It lies where the old walls of the church stood. A low wall with an iron
//! fence keeps to the old line.

use super::{church, grave, shape::*};
use crate::city::{
    cathedral::carve::*,
    ilvane::stone::{self, *},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Where there is grass, as boxes [x0, z0, x1, z1] in the plan.
pub(in crate::city) const GARTHS: [[f32; 4]; 6] = [
    [-175.5, -280.6, -147.7, -269.4],
    [-163.5, -298.6, -146.1, -275.],
    [-163.5, -254.6, -147.7, -236.6],
    [-133.3, -257.6, -118.5, -236.6],
    [-134.9, -298.6, -118.5, -269.1],
    [-118.5, -276.6, -106.5, -269.1],
];
/// The middle line of the wall, in five runs, each on from corner to corner.
pub(super) const WALLS: [&[[f32; 2]]; 5] = [
    &[
        [-175.22, -273.9],
        [-175.22, -280.32],
        [-163.22, -280.32],
        [-163.22, -298.32],
        [-146.1, -298.32],
    ],
    &[
        [-134.9, -298.32],
        [-118.78, -298.32],
        [-118.78, -276.32],
        [-106.78, -276.32],
        [-106.78, -269.1],
    ],
    &[[-118.78, -257.6], [-118.78, -236.88], [-133.3, -236.88]],
    &[[-147.7, -236.88], [-163.22, -236.88]],
    &[[-163.22, -236.88], [-163.22, -254.6]],
];
/// Half as thick as the wall is, how high it is over the street, and how high the fence.
pub(super) const WALL_HALF: f32 = 0.26;
pub(super) const WALL_TOP: f32 = 0.46;
pub(super) const FENCE_TOP: f32 = 1.20;
/// The grass lies over whatever the city draws below it.
const TURF: f32 = 0.07;
/// The old line of the wall where the gate goes through it.
const THRESHOLD: f32 = -175.5;

/// The gate: the middle of its outer gable in the plan, half its breadth and its depth. The
/// lanes that people walk in pass half a metre from the outer posts.
pub(super) const GATE: [f32; 2] = [-176., -271.75];
pub(super) const GATE_SIZE: Span = [1.32, 2.7];
/// Its posts, along the gable and out from it. The first two stand in the street.
pub(super) const GATE_POSTS: [[f32; 2]; 4] =
    [[-1.32, -0.3], [1.32, -0.3], [-1.32, -2.6], [1.32, -2.6]];
/// Half as thick as a post of a gate or a porch.
pub(super) const POST_HALF: f32 = 0.125;
/// The stone post at the end of the wall, where the gate is hung.
pub(super) const PIER: [f32; 2] = [-175.2, -273.62];
pub(super) const PIER_HALF: f32 = 0.29;
pub(super) const PIER_TOP: f32 = 1.12;

/// The graves: place in the plan, the way the stone looks (0 to the south, 1 to the west),
/// height, breadth and shape.
pub(super) const GRAVES: [[f32; 6]; 46] = [
    [-173.9, -274.6, 0.05, 1.25, 0.62, 0.],
    [-174.0, -276.7, -0.08, 1.5, 0.7, 1.],
    [-173.7, -278.9, 0.1, 1.05, 0.56, 0.],
    [-171.4, -279.2, 0.04, 1.35, 0.6, 2.],
    [-171.2, -277., -0.1, 0.95, 0.52, 0.],
    [-171.5, -274.4, 0.12, 1.4, 0.66, 0.],
    [-168.6, -279., -0.05, 1.2, 0.58, 1.],
    [-168.4, -276.6, 0.08, 1.6, 0.72, 0.],
    [-168.8, -274.1, -0.12, 0.85, 0.5, 2.],
    [-165.6, -278.9, 0.1, 1.15, 0.6, 0.],
    [-165.3, -276.3, 0., 1.3, 0.62, 2.],
    [-165.8, -273.4, -0.06, 1.05, 0.55, 1.],
    [-162., -278.4, 0.07, 1.5, 0.68, 0.],
    [-161.6, -275.3, -0.1, 1.1, 0.58, 0.],
    [-161.9, -272.6, 0.05, 1.25, 0.6, 1.],
    [-158.2, -277.6, 0.1, 0.9, 0.52, 0.],
    [-158., -274.4, -0.05, 1.35, 0.64, 2.],
    [-154.4, -276.8, 0.06, 1.2, 0.6, 0.],
    [-154.6, -273.2, -0.09, 1.0, 0.56, 1.],
    [-151., -276.2, 0.03, 1.3, 0.6, 0.],
    [-160.4, -283.4, 0.05, 1.2, 0.6, 0.],
    [-157., -285.8, -0.08, 1.4, 0.66, 1.],
    [-160.7, -288.6, 0.1, 1.0, 0.55, 0.],
    [-153.2, -284.2, 0.02, 1.1, 0.58, 2.],
    [-156.6, -291.2, -0.1, 1.3, 0.62, 0.],
    [-160.2, -294.6, 0.08, 1.15, 0.6, 0.],
    [-152.6, -292.4, -0.04, 1.25, 0.6, 1.],
    [-161.7, -239.3, 1.04, 1.3, 0.64, 0.],
    [-159.2, -239.6, 0.94, 1.05, 0.56, 2.],
    [-156.5, -239.1, 1.08, 1.55, 0.7, 0.],
    [-153.9, -239.7, 0.96, 1.1, 0.58, 1.],
    [-151.2, -239.2, 1.02, 1.3, 0.62, 0.],
    [-161.4, -242.8, 0.9, 1.0, 0.54, 0.],
    [-158.3, -243.2, 1.06, 1.45, 0.68, 1.],
    [-155.1, -242.6, 0.97, 1.2, 0.6, 0.],
    [-161.8, -246.6, 0.06, 1.35, 0.64, 0.],
    [-161.5, -249.6, -0.08, 1.1, 0.56, 2.],
    [-161.9, -252.3, 0.05, 1.25, 0.6, 0.],
    [-157.6, -247.4, 1.1, 0.95, 0.52, 0.],
    [-154.2, -247., 0.95, 1.3, 0.62, 1.],
    [-157.3, -251.4, 1.03, 1.15, 0.58, 0.],
    [-130.6, -239.4, 1.05, 1.2, 0.6, 0.],
    [-127.4, -239.8, 0.95, 1.4, 0.66, 1.],
    [-124.2, -239.2, 1.02, 1.0, 0.55, 0.],
    [-121.3, -243.6, 2.05, 1.3, 0.62, 0.],
    [-121.6, -248.2, 1.94, 1.1, 0.58, 2.],
];

/// So much of one block in the picture of the ashlar is clear of its joints.
const WHOLE: Vec2 = vec2(0.54, 0.27);
/// The shape of a cross of stone. What comes after that lies down.
pub(super) const CROSS: f32 = 4.;

/// Where the other graves are looked for, clear of the walls and the buttresses.
const PLOTS: [[f32; 4]; 4] = [
    [-174.4, -279.6, -149.5, -271.6],
    [-162.4, -297., -148.2, -281.],
    [-162.4, -252.6, -150., -237.8],
    [-131., -256., -119.8, -238.],
];

/// `ground` is the height of the street over the floor of the church.
pub(super) fn build(b: &mut Batches, ground: &dyn Fn(Vec2) -> f32) {
    let graves = graves();
    for (i, garth) in GARTHS.into_iter().enumerate() {
        turf(b, garth, ground);
        tufts(b, garth, &graves, ground, i);
    }
    for (i, run) in WALLS.into_iter().enumerate() {
        for (k, pair) in run.windows(2).enumerate() {
            let line = [Vec2::from_array(pair[0]), Vec2::from_array(pair[1])];
            low_wall(b, line, ground, 7 * i + k);
            fence(b, line, ground, 7 * i + k);
        }
    }
    for (i, grave) in graves.iter().enumerate() {
        headstone(b, grave, ground, i);
    }
    gate(b, ground);
    let grass = |p: Vec2| grass(p, ground);
    grave::build(b, &grass);
}

/// How much further than its neighbours a place lies up: the ground has sunk over some of the
/// dead and swells over others.
fn swell(p: Vec2) -> f32 {
    0.045 * (p.x * 1.7).sin() * (p.y * 1.3 + 0.6).sin() + 0.03 * (p.x * 0.6 - p.y * 0.9).sin()
}

/// How much of its height the grass has at a place: at the gate it runs out to the level of
/// the street.
fn raised(p: Vec2) -> f32 {
    let within = (p.x - THRESHOLD) / 1.7;
    let beside = ((p.y - GATE[1]).abs() - 1.95) / 0.8;
    within.max(beside).clamp(0., 1.)
}

/// The height of the grass at a place.
fn grass(p: Vec2, ground: &dyn Fn(Vec2) -> f32) -> f32 {
    ground(p) + (TURF + 0.04 + swell(p)) * raised(p)
}

/// The pieces of the grass along one side of a garth. Where the open grave is they are small, and
/// two of them end at its sides.
fn pieces([lo, hi]: Span, [from, to]: Span, open: bool) -> Vec<Span> {
    if !open {
        return split([lo, hi], 1.2);
    }
    let mut all = split([lo, from], 1.2);
    all.extend(split([from, to], 0.5));
    all.extend(split([to, hi], 1.2));
    all
}

fn turf(b: &mut Batches, [x0, z0, x1, z1]: [f32; 4], ground: &dyn Fn(Vec2) -> f32) {
    let m = &mut b.turf;
    let first = m.mesh.positions.len();
    m.brush([1., 1., 1.]);
    let at = |x: f32, z: f32| vec3(x, grass(vec2(x, z), ground), z);
    let [left, back, right, front] = grave::PIT;
    let open = x0 < left && right < x1 && z0 < back && front < z1;
    for [a, c] in pieces([x0, x1], [left, right], open) {
        for [e, g] in pieces([z0, z1], [back, front], open) {
            let (x, z) = ((a + c) / 2., (e + g) / 2.);
            if left < x && x < right && back < z && z < front {
                continue;
            }
            let points = [at(a, e), at(c, e), at(c, g), at(a, g)];
            m.face(points, Vec3::Y, points.map(|p| p.xz()));
        }
    }
    // Its edge where the wall has a gap, down into the soil.
    if x0 == THRESHOLD {
        let deep = Vec3::Y * 0.4;
        // The wall ends where the gate begins.
        let from = WALLS[0][0][1] + 0.2;
        for [e, g] in split([from, z1], 1.2) {
            let (a, c) = (at(x0, e), at(x0, g));
            let points = [a, c, c - deep, a - deep];
            m.face(points, Vec3::NEG_X, points.map(|p| vec2(p.z, p.y)));
        }
    }
    // Greenest where nobody walks, and trodden brown in patches.
    let places = m.mesh.positions[first..].iter();
    for (p, colour) in places.zip(&mut m.mesh.colors[first..]) {
        let dry = 0.5 + 0.5 * (p[0] * 0.55 + (p[2] * 0.4).sin() * 2.).sin();
        colour[0] = 0.132 + 0.084 * dry;
        colour[1] = 0.238 + 0.043 * dry;
        colour[2] = 0.171 + 0.027 * dry;
        // Where they stand and dig there is as much mud as grass.
        let mud = 0.75 * grave::worn(vec2(p[0], p[2]));
        colour[0] += (0.215 - colour[0]) * mud;
        colour[1] += (0.170 - colour[1]) * mud;
        colour[2] += (0.120 - colour[2]) * mud;
    }
}

/// An uneven number from 0 to 1 for the `i`th of many.
fn scatter(i: usize, k: usize) -> f32 {
    0.5 + 0.5 * chance(7 + i % 83, (i / 83) * 5 + k)
}

/// High grass, in tufts of a few blades. It is highest by the walls and the stones, where no
/// scythe comes.
fn tufts(
    b: &mut Batches,
    [x0, z0, x1, z1]: [f32; 4],
    graves: &[[f32; 6]],
    ground: &dyn Fn(Vec2) -> f32,
    seed: usize,
) {
    // Thickest by the Green and by the way up to the city.
    const THICK: [f32; 6] = [6., 3.4, 6., 3., 1.8, 1.8];
    let many = ((x1 - x0) * (z1 - z0) * THICK[seed]) as usize;
    let m = &mut b.plain;
    for i in 0..many {
        let i = i + seed * 1009;
        let p = vec2(
            x0 + 0.1 + (x1 - x0 - 0.2) * scatter(i, 0),
            z0 + 0.1 + (z1 - z0 - 0.2) * scatter(i, 1),
        );
        if trodden(p) || grave::dug(p) {
            continue;
        }
        let rim = (p.x - x0).min(x1 - p.x).min(p.y - z0).min(z1 - p.y);
        let stones = graves.iter().map(|g| p.distance(vec2(g[0], g[1])));
        let near = stones.fold(rim, f32::min);
        let tall = 0.21 + 0.25 * scatter(i, 2) + 0.24 * (1. - near / 0.7).clamp(0., 1.);
        let foot = vec3(p.x, ground(p) + (TURF + swell(p)) * raised(p), p.y);
        let dry = scatter(i, 3);
        let colour = [0.04 + 0.035 * dry, 0.08 + 0.02 * dry, 0.045 + 0.01 * dry];
        for blade in 0..4 {
            let turn = TAU * scatter(i + 31 * blade, 4);
            let way = vec3(turn.cos(), 0., turn.sin());
            let side = vec3(-way.z, 0., way.x) * 0.014;
            let from = foot + way * (0.07 * scatter(i, 5 + blade));
            let tip = from + way * (tall * 0.45) + Vec3::Y * (tall * (0.75 + 0.1 * blade as f32));
            m.brush(colour);
            let before = m.mesh.positions.len();
            grass_blade(m, from, side, tip);
            // Dark down among the others.
            for (p, colour) in m.mesh.positions[before..]
                .iter()
                .zip(&mut m.mesh.colors[before..])
            {
                if p[1] < from.y + 0.01 {
                    colour[0] *= 0.45;
                    colour[1] *= 0.45;
                    colour[2] *= 0.45;
                }
            }
        }
    }
}

/// The path from the gate to the door in the south arm.
fn trodden(p: Vec2) -> bool {
    let south = p.x < -168.2 && (-272.9..-270.6).contains(&p.y);
    south || (-170.4..-168.2).contains(&p.x) && p.y > -271.
}

/// How the old wall has sunk at a place: up, and to the side.
pub(super) fn sunk(p: Vec2) -> Span {
    let up = 0.055 * (p.x * 0.9 + p.y * 1.3).sin() + 0.045 * (p.x * 0.37 - p.y * 0.53 + 1.).sin();
    [up, 0.055 * (p.x * 0.43 + p.y * 0.61).sin()]
}

/// Rough stones up to a man's knee, with worn slabs on them. Neither its top nor its sides are
/// straight any more, and some of the slabs are gone.
fn low_wall(b: &mut Batches, [from, to]: [Vec2; 2], ground: &dyn Fn(Vec2) -> f32, seed: usize) {
    let way = (to - from).normalize();
    let long = from.distance(to);
    let out = vec3(way.y, 0., -way.x);
    // The faces meet at the corners. The end of one run lies a little behind the face of the
    // next.
    let reach = WALL_HALF - 0.015;
    let ends = [-reach, long + reach];
    let head = |s: f32| {
        let p = from + way * s;
        ground(p) + WALL_TOP - 0.12 + sunk(p)[0]
    };
    // The sides bend in the middle of a run, and not at the corners.
    let bend = |s: f32| sunk(from + way * s)[1] * (s / 1.5).min((long - s) / 1.5).clamp(0., 1.);
    let m = &mut b.rubble;
    m.shift = vec2(0.31 * seed as f32, 0.13 * seed as f32);
    for side in [-1., 1.] {
        let foot = vec3(from.x, 0., from.y) + out * (side * WALL_HALF);
        let w = Wall::new(foot, out * side);
        let turn = w.along.dot(vec3(way.x, 0., way.y));
        let mut s = ends[0];
        let mut i = 0;
        while s < ends[1] - 0.01 {
            let mut t = s + 0.62 + 0.22 * chance(seed + 21, i);
            if ends[1] - t < 0.3 {
                t = ends[1];
            }
            let d = bend((s + t) / 2.) * side;
            let low = ground(from + way * s).min(ground(from + way * t)) - 0.4;
            let face = Wall::new(w.at(0., 0., d), w.out);
            b.rubble.brush([0.58, 0.565, 0.54]);
            // One piece goes on from the other, however the wall bends.
            let corners = [(s, low), (t, low), (t, head(t)), (s, head(s))];
            let points = corners.map(|(s, y)| w.at(s * turn, y, bend(s) * side));
            let uv = corners.map(|(s, y)| vec2(s * turn, y));
            b.rubble.face(points, w.out, uv);
            let u = beside(0., turn, [s, t]);
            let y = [low + 0.3, head(s).min(head(t))];
            let tone = 0.62 * (1. + 0.18 * chance(seed + 23, i));
            b.stone.brush([1., 0.975, 0.92].map(|c| c * tone));
            boss(&mut b.stone, &face, [u, y], seed * 7 + i);
            s = t;
            i += 1;
        }
        let m = &mut b.rubble;
        m.brush([0.62, 0.61, 0.57]);
        for (s, end) in [(ends[0], -1.), (ends[1], 1.)] {
            let y = [ground(from + way * s) - 0.4, head(s)];
            cheek(m, &w, s * turn, y, [-2. * WALL_HALF, 0.], end * turn);
        }
    }
    let at = |s: f32, d: f32, y: f32| {
        let p = from + way * s;
        vec3(p.x, head(s) + y, p.y) + out * (d + bend(s))
    };
    let m = &mut b.rubble;
    m.brush([0.55, 0.56, 0.44]);
    for [s, t] in split(ends, 1.) {
        let half = WALL_HALF - 0.004;
        let top = [
            at(s, -half, 0.),
            at(t, -half, 0.),
            at(t, half, 0.),
            at(s, half, 0.),
        ];
        m.face(top, Vec3::Y, top.map(|p| p.xz()));
    }
    m.shift = Vec2::ZERO;
    let m = &mut b.stone;
    let mut s = ends[0] - 0.02;
    let mut i = 0;
    while s < ends[1] - 0.2 {
        let wide = (0.80 + 0.30 * chance(seed + 3, i)).min(ends[1] + 0.02 - s);
        let first = i == 0 || s + wide > ends[1] - 0.1;
        if first || chance(seed + 13, i) > -0.8 {
            let half = WALL_HALF + 0.05 + 0.03 * chance(seed + 5, i);
            let tilt = 0.022 * chance(seed + 7, i);
            let dip = 0.018 * chance(seed + 8, i);
            let aside = 0.035 * chance(seed + 9, i);
            let corner =
                |s: f32, d: f32, dip: f32| at(s, d + aside, 0.12 + dip + tilt * d.signum());
            let (a, z) = (s + 0.01, s + wide - 0.01);
            let top = [
                corner(a, -half, dip),
                corner(z, -half, -dip),
                corner(z, half, -dip),
                corner(a, half, dip),
            ];
            m.brush([0.62, 0.61, 0.57].map(|c| c * (1. + 0.14 * chance(seed + 11, i))));
            slab(m, top, 0.135, seed * 3 + i);
        }
        s += wide;
        i += 1;
    }
}

/// Wrought iron on top of the wall: uprights with a point, and two rails that have sagged.
fn fence(b: &mut Batches, [from, to]: [Vec2; 2], ground: &dyn Fn(Vec2) -> f32, seed: usize) {
    let way = (to - from).normalize();
    let long = from.distance(to);
    let out = vec3(way.y, 0., -way.x);
    let n = (long / 1.45).round().max(1.) as usize;
    let at = |i: usize, y: f32| {
        let p = from + way * (long * i as f32 / n as f32);
        let lean = 0.10 * chance(seed + 2, i) * (y - WALL_TOP);
        vec3(p.x, ground(p) + y + sunk(p)[0], p.y) + out * lean
    };
    let m = &mut b.iron;
    m.brush([1., 1., 1.]);
    for i in 0..=n {
        let head = FENCE_TOP - 0.1;
        beam(
            m,
            [at(i, WALL_TOP - 0.05), at(i, head)],
            [0.017, 0.017],
            out,
            seed,
        );
        limb(m, at(i, head - 0.02), at(i, FENCE_TOP), [0.034, 0.002]);
        limb(m, at(i, head - 0.075), at(i, head - 0.02), [0.012, 0.034]);
    }
    for i in 0..n {
        for (k, y) in [0.22, 0.54].into_iter().enumerate() {
            let y = WALL_TOP + y;
            let sag = 0.028 + 0.026 * chance(seed + 4 + k, i);
            let middle = (at(i, y) + at(i + 1, y)) / 2. - Vec3::Y * sag;
            beam(m, [at(i, y), middle], [0.011, 0.015], out, 0);
            beam(m, [middle, at(i + 1, y)], [0.011, 0.015], out, 0);
        }
    }
}

/// All the graves: those with a place of their own, and between them the small and the broken
/// ones, wherever there is room.
pub(super) fn graves() -> Vec<[f32; 6]> {
    let mut all = GRAVES.to_vec();
    for i in 0..260 {
        let [x0, z0, x1, z1] = PLOTS[i % PLOTS.len()];
        let p = vec2(
            x0 + (x1 - x0) * scatter(i, 2),
            z0 + (z1 - z0) * scatter(i + 40, 3),
        );
        let near = all.iter().map(|g| p.distance(vec2(g[0], g[1])));
        if near.fold(9., f32::min) < 1.25 || trodden(p) || all.len() >= 84 {
            continue;
        }
        let turn = if i % PLOTS.len() == 2 { 1. } else { 0. };
        let turn = turn + 0.22 * chance(i, 3);
        let shape = [3., 0., 4., 3., 5., 2., 1.][i % 7];
        let tall = 0.72 + 0.26 * chance(i, 4);
        let wide = 0.48 + 0.09 * chance(i, 6);
        all.push([p.x, p.y, turn, tall, wide, shape]);
    }
    all
}

/// The side view of a headstone `wide` and `tall`: round, with shoulders, like a gable, or
/// broken off.
fn outline(shape: f32, wide: f32, tall: f32) -> Vec<Vec2> {
    let half = wide / 2.;
    if shape < 0.5 {
        half_ring(vec2(0., tall - half * 0.72), half, 8)
            .into_iter()
            .map(|p| vec2(p.x, tall - half * 0.72 + (p.y - tall + half * 0.72) * 0.72))
            .collect()
    } else if shape < 1.5 {
        let round = half * 0.68;
        let low = tall - round - 0.05;
        [vec2(-half, low), vec2(-round, low)]
            .into_iter()
            .chain(half_ring(vec2(0., tall - round), round, 6))
            .chain([vec2(round, low), vec2(half, low)])
            .collect()
    } else if shape < 2.5 {
        vec![
            vec2(-half, tall - half * 0.8),
            vec2(0., tall),
            vec2(half, tall - half * 0.8),
        ]
    } else {
        vec![
            vec2(-half, tall * 0.62),
            vec2(-half * 0.3, tall * 0.8),
            vec2(half * 0.25, tall * 0.66),
            vec2(half, tall),
        ]
    }
}

/// How a grave stands: the ground under it, and three ways: along the face, up and out of it.
struct Stand {
    foot: Vec3,
    along: Vec3,
    up: Vec3,
    out: Vec3,
}

impl Stand {
    fn at(&self, q: Vec2, d: f32) -> Vec3 {
        self.foot + self.along * q.x + self.up * q.y + self.out * d
    }

    /// A slab with this outline from `below` up, `half` as thick to either side.
    fn plate(&self, m: &mut Carving, line: &[Vec2], below: f32, half: f32, seed: usize) {
        let (bed, even) = stone::block(seed);
        let brush = m.mesh.brush;
        m.mesh.brush = brush.map(|c| c * even);
        // All of it is one block of the picture, on end: a grave has no joints.
        let (low, high) = (
            below.max(0.),
            line.iter().fold(below, |top, q| top.max(q.y)),
        );
        let ends = [line[0].x, line[line.len() - 1].x];
        let wide = (ends[1] - ends[0]).abs();
        let middle = vec2((ends[0] + ends[1]) / 2., (low + high) / 2.);
        let size = (WHOLE.x / (high - low)).min(WHOLE.y / wide);
        let picture = |q: Vec2| bed + vec2(q.y - middle.y, q.x - middle.x) * size;
        for pair in line.windows(2) {
            let (a, z) = (pair[0], pair[1]);
            let strip = [a.with_y(below), z.with_y(below), z, a];
            for side in [-1., 1.] {
                let points = strip.map(|q| self.at(q, side * half));
                m.face(points, self.out * side, strip.map(&picture));
            }
        }
        for pair in stilted(line, below).windows(2) {
            let (a, z) = (pair[0], pair[1]);
            let away = (z - a).perp().normalize_or_zero();
            let points = [
                self.at(a, -half),
                self.at(z, -half),
                self.at(z, half),
                self.at(a, half),
            ];
            let edge = vec2(0.02, 0.);
            let uv = [picture(a), picture(z), picture(z) + edge, picture(a) + edge];
            m.face(points, self.along * away.x + self.up * away.y, uv);
        }
        m.mesh.brush = brush;
    }
}

/// The way a stone looks: 0 to the south, 1 to the west.
pub(super) fn facing(turn: f32) -> Vec3 {
    let (sin, cos) = (turn * FRAC_PI_2).sin_cos();
    vec3(-cos, 0., sin)
}

/// A slab on end that has sunk to one side, with a cross that the rain has nearly taken; a
/// cross of stone; or a slab that lies on its grave.
fn headstone(b: &mut Batches, grave: &[f32; 6], ground: &dyn Fn(Vec2) -> f32, seed: usize) {
    let [x, z, turn, tall, wide, shape] = *grave;
    let out = facing(turn);
    // It leans to the side, and forward or back.
    let lean = [0.17 * chance(seed + 1, 3), 0.20 * chance(seed + 2, 5)];
    let along = Vec3::Y.cross(out);
    let up = (Vec3::Y + along * lean[0] + out * lean[1]).normalize();
    let out = (out - up * out.dot(up)).normalize();
    let stand = Stand {
        foot: vec3(x, ground(vec2(x, z)) + TURF, z),
        along: up.cross(out),
        up,
        out,
    };
    // One that lies in the grass is drawn with the path, or it is black at night (`LIFTED`).
    let m = if shape > CROSS {
        &mut b.path
    } else {
        &mut b.stone
    };
    m.shift = Vec2::ZERO;
    let tone = 0.55 + 0.13 * chance(seed + 4, 1);
    let green = 0.06 * chance(seed + 6, 2);
    m.brush([tone * (1. - green), tone, tone * (0.92 - green)]);
    let half = 0.055 + 0.012 * chance(seed + 5, 1);
    if shape > CROSS {
        // Sunk so far that the grass closes over its corners.
        let corner = |a: f32, c: f32| {
            let p = vec2(x, z) + stand.out.xz() * (a * 0.88) + stand.along.xz() * (c * 0.40);
            vec3(
                p.x,
                ground(p) + TURF + 0.10 + 0.05 * (a * lean[0] + c * lean[1]),
                p.y,
            )
        };
        let top = [
            corner(-1., -1.),
            corner(1., -1.),
            corner(1., 1.),
            corner(-1., 1.),
        ];
        slab_of_one(m, top, 0.14, [0.3, 0.3], seed);
        return;
    }
    if shape > 3.5 {
        let (arm, thin) = (wide * 0.55, wide * 0.17);
        let level = tall * 0.72;
        let shaft = [vec2(-thin, tall), vec2(thin, tall)];
        stand.plate(m, &shaft, -0.35, half * 1.2, seed);
        for side in [-1., 1.] {
            let [a, z] = beside(0., side, [thin, arm]);
            let line = [vec2(a, level + thin), vec2(z, level + thin)];
            stand.plate(m, &line, level - thin, half * 1.2, seed);
        }
        return;
    }
    stand.plate(m, &outline(shape, wide, tall), -0.35, half, seed);
    if shape > 2.5 {
        return;
    }
    m.brush([0.26, 0.255, 0.24]);
    let heart = vec2(0., tall - wide * 0.62);
    let arm = wide * 0.2;
    for (size, middle) in [
        (vec2(0.016, arm * 1.5), heart - Vec2::Y * arm * 0.4),
        (vec2(arm, 0.016), heart),
    ] {
        let corners = [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)];
        let corners = corners.map(|c| middle + c * size);
        for side in [-1., 1.] {
            let points = corners.map(|q| stand.at(q, side * (half + 0.002)));
            m.face(points, stand.out * side, [Vec2::ZERO; 4]);
        }
    }
}

pub(super) fn gate_front() -> Wall {
    Wall::new(vec3(GATE[0], 0., GATE[1]), Vec3::NEG_X)
}

/// The gate where the bearers wait with the dead: a roof of slates on four posts, a stone at
/// the end of the wall, and flags on to the door.
fn gate(b: &mut Batches, ground: &dyn Fn(Vec2) -> f32) {
    let front = gate_front();
    let posts = GATE_POSTS.map(|[u, d]| [u, d, ground(front.at(u, 0., d).xz())]);
    let low = ground(front.at(0., 0., -1.).xz()) + 2.42;
    hood(b, &front, GATE_SIZE, [low, low + 1.95], &posts, 131);
    let foot = ground(PIER.into());
    let w = Wall::new(vec3(PIER[0] - PIER_HALF, 0., PIER[1]), Vec3::NEG_X);
    let m = &mut b.stone;
    m.brush([0.78, 0.77, 0.73]);
    let u = [-PIER_HALF, PIER_HALF];
    for (i, y) in [[-0.4, 0.3], [0.3, 0.68], [0.68, 0.98]]
        .into_iter()
        .enumerate()
    {
        let y = y.map(|y| y + foot);
        stone(
            m,
            &w,
            u,
            [y[0] + 0.004, y[1] - 0.004],
            [-2. * PIER_HALF, 0.],
            137 + i,
        );
    }
    let lid = [u[0] - 0.05, u[1] + 0.05];
    let y = [foot + 0.98, foot + PIER_TOP];
    stone(m, &w, lid, y, [-2. * PIER_HALF - 0.05, 0.05], 141);
    // Flags on to the door, sunk in the grass.
    let m = &mut b.path;
    let door = church::SOUTH_DOOR;
    let bend = vec2(door[0], GATE[1]);
    let line = [
        vec2(GATE[0] + 0.9, GATE[1]),
        bend,
        vec2(door[0], door[1] - 0.5),
    ];
    let mut i = 0;
    for pair in line.windows(2) {
        let way = (pair[1] - pair[0]).normalize();
        for [s, t] in split([0., pair[0].distance(pair[1])], 0.82) {
            let middle = pair[0] + way * ((s + t) / 2.);
            let (long, wide) = ((t - s) / 2. - 0.03, 0.62 + 0.12 * chance(151, i));
            let turn = Vec2::from_angle(0.08 * chance(152, i));
            let way = turn.rotate(way);
            let corner = |a: f32, c: f32| {
                let p = middle + way * (a * long) + way.perp() * (c * wide);
                let lies = (TURF + 0.04) * raised(p) + 0.015 + 0.012 * chance(153, i);
                vec3(p.x, ground(p) + lies, p.y)
            };
            let top = [
                corner(-1., -1.),
                corner(1., -1.),
                corner(1., 1.),
                corner(-1., 1.),
            ];
            m.brush([0.48, 0.47, 0.43]);
            slab(m, top, 0.12, 160 + i);
            i += 1;
        }
    }
}
