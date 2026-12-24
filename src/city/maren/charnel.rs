//! The charnel house: a low house of field stones that was put up behind what a fire had left
//! of an older one. The burnt wall still looks out on the Green, and the door in it is where
//! the sexton chalks the name of whoever was buried last.

use super::{shape::*, worn::*};
use crate::city::{
    cathedral::carve::{self, *},
    ilvane::stone::*,
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::TAU;

/// The corners of its plan that lie nearest the Green and furthest from it.
pub(super) const PLAN: [[f32; 2]; 2] = [[-189.5, -257.6], [-177.5, -239.6]];
/// The low house behind: the gable to the west, half its breadth, the eaves and the ridge.
const HOUSE: [f32; 2] = [-183., -239.6];
const HOUSE_HALF: f32 = 5.5;
const HOUSE_LONG: f32 = 15.8;
const EAVES: f32 = 3.05;
const RIDGE: f32 = 5.7;
/// How thick the burnt walls are.
pub(super) const THICK: f32 = 1.05;

/// How high the burnt wall along the Green still stands, from its left end: places along it
/// and heights over the street. 0 is the middle of the door.
pub(super) const TORN: [[f32; 2]; 17] = [
    [-9., 3.4],
    [-8.1, 5.],
    [-6.9, 6.4],
    [-5.5, 8.],
    [-4.4, 8.2],
    [-3.6, 7.],
    [-2.9, 6.3],
    [-2.2, 5.],
    [-1.4, 4.2],
    [1.1, 3.8],
    [1.6, 2.8],
    [2.6, 3.3],
    [3.4, 2.2],
    [5., 1.5],
    [6.4, 2.1],
    [7.6, 1.5],
    [9., 1.],
];
/// The same of the burnt end towards the stalls, from the corner by the church to the Green.
const END: [[f32; 2]; 7] = [
    [-5.5, 2.6],
    [-3.6, 3.3],
    [-1.4, 2.9],
    [0.8, 3.1],
    [2.6, 4.],
    [4.8, 4.1],
    [6.5, 3.4],
];
/// The door to the Green: half as wide as it is, and how high.
const DOOR_HALF: f32 = 0.56;
const DOOR_HIGH: f32 = 2.05;
/// The slate over it, where the name is.
const SLATE: [Span; 2] = [[-0.72, 0.72], [2.5, 2.98]];
/// The lantern on its iron: along the wall, up to the middle of its flame, and out.
pub(super) const LANTERN: [f32; 3] = [-1.75, 2.86, 0.62];
/// The broom and the basket stand in the strip by the wall that the walking net leaves free.
pub(super) const TOOLS: [Span; 3] = [[1.05, 1.95], [-0.3, 0.55], [-0.02, 0.33]];

/// The burnt wall seen from the Green, with `u` = 0 in the middle of its door.
pub(super) fn face() -> Wall {
    let [[x, z0], [_, z1]] = PLAN;
    Wall::new(vec3(x, 0., (z0 + z1) / 2.), Vec3::NEG_X)
}

/// `foot` is the height of the street outside the door over the floor of the church, and
/// `base` that of the floor in the house.
pub(super) fn build(b: &mut Batches, foot: f32, base: f32) {
    let w = &face();
    let gap = square([-DOOR_HALF, DOOR_HALF], [SOIL, foot + DOOR_HIGH]);
    burnt(b, w, &TORN, foot, &gap, true, 7);
    let [[_, z], [x, _]] = PLAN;
    let end = Wall::new(vec3(x - HOUSE_HALF, 0., z), Vec3::NEG_Z);
    burnt(b, &end, &END, base, &Vec::new(), false, 11);
    // What the fire and the rain have left of the plaster.
    let edge = |p: Vec2| p.y < foot + crest(&TORN, p.x) - 0.45 && p.y > foot + 0.25;
    let clear = |p: Vec2| edge(p) && (p.x.abs() > 1.2 || p.y > foot + 3.35);
    b.lime.brush([0.80, 0.80, 0.90]);
    for (i, patch) in [
        [-5.9, 2.2, 1.5, 1.2],
        [-3.1, 3.6, 0.9, 1.1],
        [-4.9, 5.6, 0.8, 0.7],
        [2.3, 1.3, 0.8, 0.7],
        [-8.1, 1.1, 0.7, 0.7],
    ]
    .into_iter()
    .enumerate()
    {
        let patch = [patch[0], patch[1] + foot, patch[2], patch[3]];
        limed(&mut b.lime, w, patch, clear, 301 + i);
    }
    doorway_to_the_dead(b, w, foot);
    lantern(b, w, foot);
    tools(b, w, foot);
    house(b, base);
}

/// How high a burnt wall still stands at a place. No storm has left its edge even.
fn crest(line: &[[f32; 2]], u: f32) -> f32 {
    let mut high = line[0][1];
    for pair in line.windows(2) {
        let ([u0, y0], [u1, y1]) = (pair[0], pair[1]);
        if u >= u0 {
            high = y0 + (y1 - y0) * ((u - u0) / (u1 - u0)).min(1.);
        }
    }
    high + 0.13 * (u * 3.1 + 1.).sin() + 0.09 * (u * 7.3).sin() + 0.05 * (u * 15.7 + 2.).sin()
}

/// What the fire left of a wall: a core of small stones and mortar, field stones on the side
/// that is seen, loose ones along its broken top, and what has taken root in it.
///
/// `last` is whether its right end is seen: the other three ends stand against a wall.
fn burnt(
    b: &mut Batches,
    w: &Wall,
    line: &[[f32; 2]],
    foot: f32,
    gap: &Hole,
    last: bool,
    seed: usize,
) {
    let span = [line[0][0], line[line.len() - 1][0]];
    let edge = |u: f32| foot + crest(line, u);
    let core = |u: f32| edge(u) - 0.16;
    let m = &mut b.rubble;
    m.brush([0.60, 0.585, 0.55]);
    let cell = [0.45, 0.8];
    walled(m, w, [span, [SOIL; 2], cell], 0., gap, core);
    let back = Wall::new(w.at(0., 0., -THICK), -w.out);
    let other = [-span[1], -span[0]];
    walled(m, &back, [other, [0.6; 2], cell], 0., &[], |u| core(-u));
    if last {
        // As far back as to the corner of the house, whose gable goes on in the same plane.
        let corner = PLAN[0][0] - (HOUSE[0] - HOUSE_HALF);
        cheek(m, w, span[1], [SOIL, core(span[1])], [corner, 0.], 1.);
    }
    m.brush([0.58, 0.59, 0.47]);
    for [a, z] in split(span, 0.45) {
        let points = [
            w.at(a, core(a), 0.),
            w.at(z, core(z), 0.),
            w.at(z, core(z), -THICK),
            w.at(a, core(a), -THICK),
        ];
        m.face(points, Vec3::Y, points.map(|p| p.xz()));
    }
    let door = [-1.12, SOIL, 1.12, foot + 3.24];
    let gaps: &[[f32; 4]] = if gap.is_empty() { &[] } else { &[door] };
    b.blocks.brush([0.72, 0.715, 0.72]);
    let area = [span, [foot - 0.35, foot + 9.]];
    piled(&mut b.blocks, w, area, gaps, |u| edge(u) - 0.06, seed * 11);
    // Loose stones over the whole thickness of it, and moss on every other.
    for (row, d) in [-0.18, -0.52, -0.88].into_iter().enumerate() {
        let mut u = span[0] + 0.1 + 0.13 * row as f32;
        let mut i = 0;
        while u < span[1] - 0.12 {
            let k = seed * 7 + row * 31 + i;
            let half = vec3(
                0.27 + 0.08 * chance(k, 1),
                0.15 + 0.045 * chance(k, 2),
                0.24 + 0.05 * chance(k, 3),
            );
            let tone = 0.62 * (1. + 0.2 * chance(k, 4));
            let brush = if chance(k, 5) > 0.1 {
                [0.60 * tone, 0.66 * tone, 0.38 * tone]
            } else {
                [tone, 0.98 * tone, 0.92 * tone]
            };
            b.stone.brush(brush);
            let at = w.at(u, core(u) + 0.03, d + 0.05 * chance(k, 6));
            lump(&mut b.stone, at, half, chance(k, 7), k);
            u += 0.40 + 0.10 * chance(k, 8);
            i += 1;
        }
    }
    // Weeds along the top, and in the joints wherever a seed has fallen.
    let long = span[1] - span[0];
    for i in 0..(long * 5.) as usize {
        let u = span[0] + long * (0.5 + 0.49 * chance(seed + 3, i));
        let d = -THICK * (0.5 + 0.44 * chance(seed + 7, i));
        let at = w.at(u, core(u) + 0.08, d);
        weed(&mut b.plain, at, 0.24 + 0.1 * chance(seed, i), seed + i);
    }
    for i in 0..(long * 3.5) as usize {
        let u = span[0] + long * (0.5 + 0.49 * chance(seed + 13, i));
        let high = core(u) - foot;
        let y = foot + high * (0.52 + 0.46 * chance(seed + 17, i));
        let in_gap = gaps
            .iter()
            .any(|g| u > g[0] - 0.2 && u < g[2] + 0.2 && y < g[3] + 0.1);
        if !in_gap {
            sprig(&mut b.plain, w, vec2(u, y), seed + i);
        }
    }
}

/// A small green thing in a joint, with its leaves hanging out over the stones.
fn sprig(m: &mut Carving, w: &Wall, at: Vec2, seed: usize) {
    for leaf in 0..12 {
        let turn = 1.5 * chance(seed + 1, leaf);
        let long = 0.085 + 0.05 * chance(seed + 2, leaf);
        let way = w.along * turn.sin() - w.up * (0.2 + 0.7 * turn.cos()) + w.out * 0.45;
        let way = way.normalize() * long;
        let from = w.at(
            at.x + 0.10 * chance(seed + 3, leaf),
            at.y - 0.07 * chance(seed + 5, leaf),
            0.045,
        );
        let side = way.cross(w.out).normalize_or_zero() * (long * 0.2);
        let bright = 1. + 0.35 * chance(seed + 4, leaf);
        m.brush([0.062, 0.072, 0.030].map(|c| c * bright));
        let middle = from + way * 0.5;
        let points = [from, middle - side, from + way, middle + side];
        m.face(points, w.out + Vec3::Y * 0.6, [Vec2::ZERO; 4]);
    }
}

/// A tuft of dry grass.
fn weed(m: &mut Carving, at: Vec3, tall: f32, seed: usize) {
    for blade in 0..5 {
        let turn = TAU * (0.5 + 0.5 * chance(seed + 3, blade));
        let way = vec3(turn.cos(), 0., turn.sin());
        let side = vec3(-way.z, 0., way.x) * 0.012;
        let tip = at + way * (tall * 0.6) + Vec3::Y * tall * (0.7 + 0.12 * blade as f32);
        let dry = 0.5 + 0.5 * chance(seed, 2);
        m.brush([0.12 + 0.08 * dry, 0.125 + 0.03 * dry, 0.05 + 0.02 * dry]);
        m.face([at - side, at + side, tip], Vec3::Y, [Vec2::ZERO; 3]);
    }
}

/// Two upright stones and a lintel, the slate in its frame, and the dark behind.
fn doorway_to_the_dead(b: &mut Batches, w: &Wall, foot: f32) {
    const DARK: f32 = -0.95;
    let y = |y: f32| foot + y;
    let m = &mut b.rubble;
    m.brush([0.42, 0.41, 0.39]);
    for side in [-1., 1.] {
        let tall = [SOIL, y(DOOR_HIGH)];
        cheek(m, w, side * DOOR_HALF, tall, [DARK, 0.], -side);
    }
    shelf(m, w, [-DOOR_HALF, DOOR_HALF], y(DOOR_HIGH), [DARK, 0.], -1.);
    b.glass.brush([0.5, 0.5, 0.5]);
    let hole = [-DOOR_HALF, DOOR_HALF];
    panel(&mut b.glass, w, hole, [SOIL, y(DOOR_HIGH)], DARK, 1.6);
    let m = &mut b.stone;
    m.brush([0.98, 0.97, 0.93]);
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let u = beside(0., side, [DOOR_HALF - 0.02, DOOR_HALF + 0.38]);
        for (k, tall) in [[-0.5, 0.72], [0.73, 1.5], [1.51, DOOR_HIGH]]
            .into_iter()
            .enumerate()
        {
            stone(m, w, u, tall.map(y), [-0.45, 0.055], 181 + 3 * i + k);
        }
    }
    let wide = DOOR_HALF + 0.5;
    stone(
        m,
        w,
        [-wide, wide],
        [y(DOOR_HIGH + 0.01), y(2.42)],
        [-0.5, 0.09],
        188,
    );
    // The sill has been stepped hollow.
    m.brush([0.8, 0.79, 0.74]);
    let sill = [-DOOR_HALF - 0.1, DOOR_HALF + 0.1];
    stone(m, w, sill, [y(-0.4), y(0.06)], [DARK, 0.1], 189);
    // The frame of the slate, and a ledge that keeps the rain off the chalk.
    m.brush([0.94, 0.93, 0.89]);
    let [across, up] = SLATE;
    for side in [-1., 1.] {
        let u = beside(0., side, [across[1], across[1] + 0.14]);
        stone(m, w, u, [y(2.43), y(up[1] + 0.04)], [-0.1, 0.08], 190);
    }
    let ledge = [across[0] - 0.26, across[1] + 0.26];
    stone(
        m,
        w,
        ledge,
        [y(up[1] + 0.05), y(up[1] + 0.21)],
        [-0.1, 0.17],
        191,
    );
    b.slate.brush([0.24, 0.24, 0.26]);
    panel(&mut b.slate, w, across, up.map(y), 0.05, 1.6);
    name(b, w, foot);
    // The leaf stands open into the dark.
    let m = &mut b.wood;
    m.brush([0.55, 0.57, 0.6]);
    for i in 0..4 {
        let d = -0.2 - 0.17 * i as f32;
        let u = DOOR_HALF - 0.05 - 0.1 * i as f32;
        let ends = [w.at(u, y(0.1), d), w.at(u, y(DOOR_HIGH - 0.06), d)];
        beam(m, ends, [0.085, 0.02], -w.along, 193 + i);
    }
}

/// One given name in chalk. Nobody can read it from the lane, and it is not meant to be read
/// anywhere: the strokes are those of letters that the rain has been at.
fn name(b: &mut Batches, w: &Wall, foot: f32) {
    const STROKES: [[f32; 4]; 15] = [
        [-0.52, 0.10, -0.52, 0.36],
        [-0.52, 0.36, -0.43, 0.20],
        [-0.43, 0.20, -0.34, 0.37],
        [-0.34, 0.37, -0.33, 0.11],
        [-0.25, 0.12, -0.18, 0.30],
        [-0.18, 0.30, -0.10, 0.11],
        [-0.22, 0.19, -0.13, 0.20],
        [-0.02, 0.11, -0.01, 0.31],
        [-0.01, 0.30, 0.09, 0.25],
        [0.09, 0.25, -0.01, 0.20],
        [0.02, 0.20, 0.11, 0.10],
        [0.20, 0.12, 0.21, 0.32],
        [0.21, 0.13, 0.31, 0.12],
        [0.20, 0.22, 0.28, 0.22],
        [0.40, 0.11, 0.42, 0.30],
    ];
    let m = &mut b.plain;
    for (i, [x0, y0, x1, y1]) in STROKES.into_iter().enumerate() {
        m.brush([0.62, 0.61, 0.57].map(|c| c * (1. + 0.2 * chance(5, i))));
        let base = foot + SLATE[1][0];
        let (a, z) = (vec2(x0, base + y0), vec2(x1, base + y1));
        let side = (z - a).perp().normalize() * (0.010 + 0.003 * chance(6, i));
        m.flat(w, [a - side, z - side, z + side, a + side], 0.054);
    }
}

/// The iron and the cage of the lantern by the door. What burns in it is spawned by itself.
fn lantern(b: &mut Batches, w: &Wall, foot: f32) {
    let [u, y, d] = LANTERN;
    let y = foot + y;
    let m = &mut b.iron;
    m.brush([1., 1., 1.]);
    let hook = y + 0.52;
    beam(
        m,
        [w.at(u, hook, -0.05), w.at(u, hook, d + 0.1)],
        [0.02, 0.02],
        w.along,
        1,
    );
    beam(
        m,
        [w.at(u, hook - 0.42, 0.), w.at(u, hook - 0.02, d - 0.12)],
        [0.014, 0.014],
        w.along,
        1,
    );
    beam(
        m,
        [w.at(u, hook, d), w.at(u, y + 0.27, d)],
        [0.01, 0.01],
        w.along,
        1,
    );
    let half = 0.105;
    for (a, c) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let at = |y: f32, r: f32| w.at(u + a * r, y, d + c * r);
        beam(
            m,
            [at(y - 0.2, half), at(y + 0.16, half)],
            [0.011, 0.011],
            w.out,
            1,
        );
        beam(
            m,
            [at(y + 0.16, half + 0.02), at(y + 0.29, 0.02)],
            [0.03, 0.01],
            w.out,
            1,
        );
    }
    for [low, high] in [[y - 0.23, y - 0.2], [y + 0.15, y + 0.17]] {
        let u = [u - half - 0.02, u + half + 0.02];
        carve::block(m, w, u, [low, high], [d - half - 0.02, d + half + 0.02]);
    }
}

/// The sexton's broom, and the basket he carries the lime in.
fn tools(b: &mut Batches, w: &Wall, foot: f32) {
    let m = &mut b.wood;
    m.brush([1.1, 1.08, 1.02]);
    let handle = [w.at(1.28, foot + 0.3, 0.2), w.at(1.18, foot + 1.62, 0.03)];
    limb(m, handle[0], handle[1], [0.017, 0.013]);
    let m = &mut b.plain;
    for i in 0..26 {
        let turn = TAU * i as f32 / 26.;
        let far = 0.05 + 0.055 * (0.5 + 0.5 * chance(201, i));
        let tip = w.at(
            1.29 + turn.cos() * far * 1.4,
            foot + 0.02,
            0.2 + turn.sin() * far,
        );
        let shade = 1. + 0.25 * chance(202, i);
        m.brush([0.19, 0.135, 0.07].map(|c| c * shade));
        limb(m, w.at(1.28, foot + 0.38, 0.195), tip, [0.012, 0.008]);
    }
    let at = w.at(1.72, foot, 0.17);
    m.brush([0.17, 0.12, 0.065]);
    let rings = [
        [0.115, 0.],
        [0.15, 0.2],
        [0.155, 0.32],
        [0.14, 0.32],
        [0.11, 0.06],
        [0., 0.06],
    ];
    lathe(m, at, &rings, 12);
    for (i, y) in [0.05, 0.12, 0.19, 0.26, 0.315].into_iter().enumerate() {
        let r = 0.122 + 0.038 * (y / 0.3_f32).min(1.);
        let shade = if i % 2 == 0 { 1.25 } else { 0.85 };
        m.brush([0.21, 0.15, 0.08].map(|c| c * shade));
        let hoop = [[r, y - 0.018], [r + 0.012, y], [r, y + 0.018]];
        lathe(m, at, &hoop, 12);
    }
}

/// The house behind the burnt walls, with its floor at `base`.
pub(super) fn hall(base: f32) -> Hall {
    Hall {
        front: Wall::new(vec3(HOUSE[0], base, HOUSE[1]), Vec3::Z),
        half: HOUSE_HALF,
        eaves: EAVES,
        ridge: RIDGE,
        long: HOUSE_LONG,
        rows: 11,
    }
}

/// Its walls and its roof, with the door that the city puts in its north side.
fn house(b: &mut Batches, base: f32) {
    let hall = hall(base);
    let w = &hall.front;
    let foot = SOIL - base;
    let verge = |u: f32| hall.roof(u) + 0.08;
    let arch = Arch::new(-0.6, 0.24, 2.05, 0.3);
    let m = &mut b.rubble;
    m.brush([0.96, 0.94, 0.90]);
    let parts = [
        ([-HOUSE_HALF, -1.4], Vec::new()),
        ([-1.4, 0.], cut(&arch, 1.5)),
        ([0., HOUSE_HALF], Vec::new()),
    ];
    strips(m, w, foot, &parts, verge);
    // The end towards the stalls stands behind the burnt one.
    let end = Wall::new(w.at(0., 0., -HOUSE_LONG), -w.out);
    let halves = [
        ([-HOUSE_HALF, 0.], Vec::new()),
        ([0., HOUSE_HALF], Vec::new()),
    ];
    strips(m, &end, foot, &halves, verge);
    // Of the two long walls one has the door, and of the other only the top is seen.
    let door = HOUSE[1] + 248.6;
    let half = 1.35 / 2.;
    let parts = [
        ([0., door - 1.6], Vec::new()),
        (
            [door - 1.6, door + 1.6],
            square([door - half, door + half], [foot, 2.5]),
        ),
        ([door + 1.6, HOUSE_LONG], Vec::new()),
    ];
    let north = hall.flank(1.);
    strips(m, &north, foot, &parts, |_| EAVES + 0.1);
    let past = [HOUSE_LONG, HOUSE_LONG + 2.2];
    strips(m, &north, foot, &[(past, Vec::new())], |u| {
        2.7 + 0.1 * (u * 7.).sin()
    });
    let south = hall.flank(-1.);
    let all = [-HOUSE_LONG, 0.];
    strips(m, &south, 0.4, &[(all, Vec::new())], |_| EAVES + 0.1);
    light(b, w, &arch, 1.5, 211);
    let m = &mut b.stone;
    m.brush([0.98, 0.97, 0.93]);
    for side in [-1., 1.] {
        let u = beside(door, side, [half, half + 0.34]);
        for (k, y) in [[-0.4, 0.85], [0.86, 1.6], [1.61, 2.49]]
            .into_iter()
            .enumerate()
        {
            stone(m, &north, u, y, [-0.3, 0.02], 221 + k);
        }
    }
    let u = [door - half - 0.42, door + half + 0.42];
    stone(m, &north, u, [2.5, 2.86], [-0.3, 0.04], 227);
    roofed(b, &hall, [-0.12, HOUSE_LONG + 0.12], 0.14, true, 61);
    // Between the house and the burnt end the fallen stones lie high, and are overgrown.
    let m = &mut b.turf;
    m.brush([0.42, 0.44, 0.24]);
    let heap = Wall::new(w.at(0., 0., -HOUSE_LONG), -w.out);
    shelf(
        m,
        &heap,
        [-HOUSE_HALF, HOUSE_HALF + 0.9],
        2.2,
        [0., 1.2],
        1.,
    );
}
