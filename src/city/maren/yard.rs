//! The churchyard. It lies where the old walls of the church stood, and nobody but the player
//! can walk in it. A low wall with an iron fence keeps to the old line.

use super::{church, shape::*};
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
pub(super) const GARTHS: [[f32; 4]; 6] = [
    [-175.5, -280.6, -147.7, -269.4],
    [-163.5, -298.6, -146.1, -275.],
    [-163.5, -254.7, -147.7, -236.6],
    [-133.3, -257.7, -118.5, -236.6],
    [-134.9, -298.6, -118.5, -269.1],
    [-118.5, -276.6, -106.5, -269.1],
];
/// The middle line of the wall, in five runs, each on from corner to corner.
pub(super) const WALLS: [&[[f32; 2]]; 5] = [
    &[
        [-175.22, -273.3],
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
    &[[-118.78, -257.7], [-118.78, -236.88], [-133.3, -236.88]],
    &[[-147.7, -236.88], [-163.22, -236.88]],
    &[[-163.22, -236.88], [-163.22, -254.7]],
];
/// Half as thick as the wall is, how high it is over the street, and how high the fence.
pub(super) const WALL_HALF: f32 = 0.26;
pub(super) const WALL_TOP: f32 = 0.58;
pub(super) const FENCE_TOP: f32 = 1.34;
/// The grass lies over whatever the city draws below it.
const TURF: f32 = 0.07;

/// The gate: the middle of its outer gable in the plan, half its breadth and its depth. The
/// lane passes 0.7 m from the outer posts.
pub(super) const GATE: [f32; 2] = [-176.35, -271.4];
pub(super) const GATE_SIZE: Span = [1.32, 2.7];
/// The stone post at the end of the wall, where the gate is hung.
pub(super) const PIER: [f32; 2] = [-175.2, -273.05];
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

/// `ground` is the height of the street over the floor of the church.
pub(super) fn build(b: &mut Batches, ground: &dyn Fn(Vec2) -> f32) {
    for (i, garth) in GARTHS.into_iter().enumerate() {
        turf(b, garth, ground);
        tufts(b, garth, ground, i);
    }
    for (i, run) in WALLS.into_iter().enumerate() {
        for (k, pair) in run.windows(2).enumerate() {
            let line = [Vec2::from_array(pair[0]), Vec2::from_array(pair[1])];
            low_wall(b, line, ground, 7 * i + k);
            fence(b, line, ground, 7 * i + k);
        }
    }
    for (i, grave) in GRAVES.iter().enumerate() {
        headstone(b, grave, ground, i);
    }
    gate(b, ground);
}

/// How much further than its neighbours a place lies up: the ground has sunk over some of the
/// dead and swells over others.
fn swell(p: Vec2) -> f32 {
    0.045 * (p.x * 1.7).sin() * (p.y * 1.3 + 0.6).sin() + 0.03 * (p.x * 0.6 - p.y * 0.9).sin()
}

fn turf(b: &mut Batches, [x0, z0, x1, z1]: [f32; 4], ground: &dyn Fn(Vec2) -> f32) {
    let m = &mut b.turf;
    let first = m.mesh.positions.len();
    m.brush([1., 1., 1.]);
    let at = |x: f32, z: f32| {
        let p = vec2(x, z);
        vec3(x, ground(p) + TURF + 0.04 + swell(p), z)
    };
    for [a, c] in split([x0, x1], 1.2) {
        for [e, g] in split([z0, z1], 1.2) {
            let points = [at(a, e), at(c, e), at(c, g), at(a, g)];
            m.face(points, Vec3::Y, points.map(|p| p.xz()));
        }
    }
    // Greenest where nobody walks, and trodden brown in patches.
    let places = m.mesh.positions[first..].iter();
    for (p, colour) in places.zip(&mut m.mesh.colors[first..]) {
        let dry = 0.5 + 0.5 * (p[0] * 0.55 + (p[2] * 0.4).sin() * 2.).sin();
        colour[0] = 0.50 + 0.22 * dry;
        colour[1] = 0.62 + 0.10 * dry;
        colour[2] = 0.46 + 0.10 * dry;
    }
}

/// An uneven number from 0 to 1 for the `i`th of many.
fn scatter(i: usize, k: usize) -> f32 {
    0.5 + 0.5 * chance(7 + i % 83, (i / 83) * 5 + k)
}

/// High grass, in tufts of a few blades. It is highest by the walls and the stones, where no
/// scythe comes.
fn tufts(b: &mut Batches, [x0, z0, x1, z1]: [f32; 4], ground: &dyn Fn(Vec2) -> f32, seed: usize) {
    let many = ((x1 - x0) * (z1 - z0) * 4.2) as usize;
    let m = &mut b.plain;
    for i in 0..many {
        let i = i + seed * 1009;
        let p = vec2(
            x0 + 0.1 + (x1 - x0 - 0.2) * scatter(i, 0),
            z0 + 0.1 + (z1 - z0 - 0.2) * scatter(i, 1),
        );
        if trodden(p) {
            continue;
        }
        let rim = (p.x - x0).min(x1 - p.x).min(p.y - z0).min(z1 - p.y);
        let stones = GRAVES.iter().map(|g| p.distance(vec2(g[0], g[1])));
        let near = stones.fold(rim, f32::min);
        let tall = 0.15 + 0.17 * scatter(i, 2) + 0.17 * (1. - near / 0.6).clamp(0., 1.);
        let foot = vec3(p.x, ground(p) + TURF + swell(p), p.y);
        let dry = scatter(i, 3);
        let colour = [0.15 + 0.14 * dry, 0.18 + 0.07 * dry, 0.065 + 0.045 * dry];
        for blade in 0..4 {
            let turn = TAU * scatter(i + 31 * blade, 4);
            let way = vec3(turn.cos(), 0., turn.sin());
            let side = vec3(-way.z, 0., way.x) * 0.014;
            let from = foot + way * (0.07 * scatter(i, 5 + blade));
            let tip = from + way * (tall * 0.45) + Vec3::Y * (tall * (0.75 + 0.1 * blade as f32));
            m.brush(colour);
            let before = m.mesh.positions.len();
            m.face([from - side, from + side, tip], Vec3::Y, [Vec2::ZERO; 3]);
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
    let south = p.x < -168.2 && (-272.6..-270.2).contains(&p.y);
    south || (-170.4..-168.2).contains(&p.x) && p.y > -271.
}

/// Field stones up to a man's knee, with worn slabs on them.
fn low_wall(b: &mut Batches, [from, to]: [Vec2; 2], ground: &dyn Fn(Vec2) -> f32, seed: usize) {
    let way = (to - from).normalize();
    let long = from.distance(to);
    let out = vec3(way.y, 0., -way.x);
    // The faces meet at the corners. The end of one run lies a little behind the face of the
    // next.
    let reach = WALL_HALF - 0.015;
    let ends = [-reach, long + reach];
    let m = &mut b.rubble;
    m.brush([0.84, 0.82, 0.78]);
    m.shift = vec2(0.31 * seed as f32, 0.13 * seed as f32);
    for side in [-1., 1.] {
        let foot = vec3(from.x, 0., from.y) + out * (side * WALL_HALF);
        let w = Wall::new(foot, out * side);
        let turn = w.along.dot(vec3(way.x, 0., way.y));
        for [s, t] in split(ends, 1.) {
            let y = |s: f32| ground(from + way * s);
            let points = [
                vec2(s * turn, y(s) - 0.4),
                vec2(t * turn, y(t) - 0.4),
                vec2(t * turn, y(t) + WALL_TOP - 0.12),
                vec2(s * turn, y(s) + WALL_TOP - 0.12),
            ];
            m.flat(&w, points, 0.);
        }
        for (s, end) in [(ends[0], -1.), (ends[1], 1.)] {
            let y = ground(from + way * s);
            let y = [y - 0.4, y + WALL_TOP - 0.12];
            cheek(m, &w, s * turn, y, [-2. * WALL_HALF, 0.], end * turn);
        }
    }
    m.shift = Vec2::ZERO;
    let m = &mut b.stone;
    let mut s = ends[0] - 0.02;
    let mut i = 0;
    while s < ends[1] - 0.2 {
        let wide = (0.78 + 0.24 * chance(seed + 3, i)).min(ends[1] + 0.02 - s);
        let half = WALL_HALF + 0.045 + 0.02 * chance(seed + 5, i);
        let tilt = 0.012 * chance(seed + 7, i);
        let lie = vec3(out.x, 0., out.z) * (0.02 * chance(seed + 9, i));
        let corner = |s: f32, d: f32| {
            let p = from + way * s;
            vec3(p.x, ground(p) + WALL_TOP + tilt * d.signum(), p.y) + out * d + lie
        };
        let (a, z) = (s + 0.008, s + wide - 0.008);
        let top = [
            corner(a, -half),
            corner(z, -half),
            corner(z, half),
            corner(a, half),
        ];
        m.brush([0.62, 0.61, 0.57].map(|c| c * (1. + 0.09 * chance(seed + 11, i))));
        slab(m, top, 0.14, seed * 3 + i);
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
        let lean = 0.035 * chance(seed + 2, i) * (y - WALL_TOP);
        vec3(p.x, ground(p) + y, p.y) + out * lean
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
        for (k, y) in [0.2, 0.55].into_iter().enumerate() {
            let y = WALL_TOP + y;
            let sag = 0.018 + 0.016 * chance(seed + 4 + k, i);
            let middle = (at(i, y) + at(i + 1, y)) / 2. - Vec3::Y * sag;
            beam(m, [at(i, y), middle], [0.011, 0.015], out, 0);
            beam(m, [middle, at(i + 1, y)], [0.011, 0.015], out, 0);
        }
    }
}

/// The side view of a headstone `wide` and `tall`: round, with shoulders, or like a gable.
fn outline(shape: f32, wide: f32, tall: f32) -> Vec<Vec2> {
    let half = wide / 2.;
    if shape < 0.5 {
        half_ring(vec2(0., tall - half * 0.72), half, 8)
            .into_iter()
            .map(|p| vec2(p.x, tall - half * 0.72 + (p.y - tall + half * 0.72) * 0.72))
            .collect()
    } else if shape < 1.5 {
        let round = half * 0.68;
        let head = half_ring(vec2(0., tall - round), round, 6);
        [
            vec2(-half, tall - round - 0.05),
            vec2(-round, tall - round - 0.05),
        ]
        .into_iter()
        .chain(head)
        .chain([
            vec2(round, tall - round - 0.05),
            vec2(half, tall - round - 0.05),
        ])
        .collect()
    } else {
        vec![
            vec2(-half, tall - half * 0.8),
            vec2(0., tall),
            vec2(half, tall - half * 0.8),
        ]
    }
}

/// A slab on end that has sunk to one side, with a cross that the rain has nearly taken.
fn headstone(b: &mut Batches, grave: &[f32; 6], ground: &dyn Fn(Vec2) -> f32, seed: usize) {
    const THICK: f32 = 0.11;
    let [x, z, turn, tall, wide, shape] = *grave;
    let (sin, cos) = (turn * FRAC_PI_2).sin_cos();
    let out = vec3(-cos, 0., sin);
    let p = vec2(x, z);
    // It leans to the side, and forward or back.
    let lean = [0.10 * chance(seed + 1, 3), 0.13 * chance(seed + 2, 5)];
    let along = Vec3::Y.cross(out);
    let up = (Vec3::Y + along * lean[0] + out * lean[1]).normalize();
    let out = (out - up * out.dot(up)).normalize();
    let along = up.cross(out);
    let foot = vec3(x, ground(p) + TURF, z);
    let at = |q: Vec2, d: f32| foot + along * q.x + up * q.y + out * d;
    let line = outline(shape, wide, tall);
    let (bed, even) = stone::block(seed);
    let picture = |q: Vec2| bed + vec2(q.x, tall / 2. - q.y) * 0.8;
    let m = &mut b.stone;
    m.shift = Vec2::ZERO;
    let pale = even * (0.56 + 0.10 * chance(seed + 4, 1));
    m.brush([1., 0.99, 0.93].map(|c| c * pale));
    let below = -0.35;
    for pair in line.windows(2) {
        let (a, z) = (pair[0], pair[1]);
        let strip = [a.with_y(below), z.with_y(below), z, a];
        for side in [-1., 1.] {
            let d = side * THICK / 2.;
            m.face(strip.map(|q| at(q, d)), out * side, strip.map(&picture));
        }
    }
    let sides = stilted(&line, below);
    for pair in sides.windows(2) {
        let (a, z) = (pair[0], pair[1]);
        let away = (z - a).perp().normalize_or_zero();
        let half = THICK / 2.;
        m.face(
            [at(a, -half), at(z, -half), at(z, half), at(a, half)],
            along * away.x + up * away.y,
            [
                picture(a),
                picture(z),
                picture(z) + vec2(0.1, 0.),
                picture(a) + vec2(0.1, 0.),
            ],
        );
    }
    m.brush([0.26, 0.255, 0.24]);
    let heart = vec2(0., tall - wide * 0.62);
    let arm = wide * 0.2;
    for (half, middle) in [
        (vec2(0.016, arm * 1.5), heart - Vec2::Y * arm * 0.4),
        (vec2(arm, 0.016), heart),
    ] {
        let corners = [vec2(-1., -1.), vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.)];
        let corners = corners.map(|c| middle + c * half);
        for side in [-1., 1.] {
            let d = side * (THICK / 2. + 0.002);
            m.face(corners.map(|q| at(q, d)), out * side, [bed; 4]);
        }
    }
}

/// The gate where the bearers wait with the dead: a roof of slates on four posts, a stone at
/// the end of the wall, and flags on to the door.
fn gate(b: &mut Batches, ground: &dyn Fn(Vec2) -> f32) {
    let front = Wall::new(vec3(GATE[0], 0., GATE[1]), Vec3::NEG_X);
    let [half, deep] = GATE_SIZE;
    let post = |side: f32, d: f32| {
        let u = side * half;
        [u, d, ground(front.at(u, 0., d).xz())]
    };
    let posts = [
        post(-1., -0.3),
        post(1., -0.3),
        post(-1., 0.1 - deep),
        post(1., 0.1 - deep),
    ];
    let low = ground(front.at(0., 0., -1.).xz()) + 2.42;
    hood(b, &front, [half, deep], [low, low + 1.95], &posts, 131);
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
                vec3(p.x, ground(p) + TURF + 0.055 + 0.012 * chance(153, i), p.y)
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
