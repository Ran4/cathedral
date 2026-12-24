//! The Alder Moorings: the gatehouse over the lane from the Slip, the loading gallery along the
//! first warehouse, the loft that leans out of the fourth, and the goods between them.
//!
//! Places are counted from the corner of the first warehouse where the lane comes in: `s`
//! along its wall into the yard and `v` out from it. Heights here are over its floor.

use super::works::*;
use crate::city::{
    cathedral::carve::{
        Carving, Span, Wall, below, beside, footed, lathe, limb, panel, shelf, split,
    },
    ilvane::stone::{self, Slope, beam, chance, shade, slab, voussoirs},
    maren::{
        shape::{Courses, laid, strips},
        worn::limed,
    },
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

/// That corner in the plan, and the way along the wall. The second warehouse is parallel.
const CORNER: Vec2 = vec2(-284.564, -317.235);
const WAY: Vec2 = vec2(-0.0349, 0.99939);
/// From the first warehouse to the second.
pub(super) const ACROSS: f32 = 13.17;

/// The gatehouse: where it lies along the lane, and the pier between its two arches.
pub(super) const GATE: Span = [7.9, 11.2];
pub(super) const PIER: Span = [4.95, 6.35];
/// The arches: the middle, half the breadth, where they spring and how much they rise. The
/// second goes over the upper lane.
pub(super) const ARCHES: [[f32; 4]; 2] = [[2.5, 2.45, 1.95, 2.45], [9.74, 3.39, 3.35, 1.65]];
/// The top of its stone, the plate of the timber floor over it, and the ridge.
pub(super) const STONE_TOP: f32 = 5.55;
pub(super) const GATE_PLATE: f32 = 7.85;
pub(super) const GATE_RIDGE: f32 = 9.35;

/// The loading gallery: its ends, how far out its posts stand and its floor reaches, and the
/// height of that floor.
pub(super) const DECK: Span = [12.3, 28.1];
pub(super) const POST_V: f32 = 2.65;
pub(super) const DECK_V: Span = [-0.05, 2.95];
pub(super) const DECK_Y: f32 = 3.95;
pub(super) const POSTS: [f32; 5] = [12.7, 16.4, 20.1, 23.8, 27.6];
/// The posts that go on up and carry the sail or the hoist.
const TALL: f32 = 6.75;
const HOIST_S: f32 = 23.8;

/// The loft: the middle of its foot on the wall of the fourth warehouse, the way that looks
/// out, half its breadth, how far it leans out, and its heights over the floor of that house.
const LOFT: Vec2 = vec2(-282.134, -262.836);
const LOFT_OUT: Vec2 = vec2(0.0349, -0.99939);
pub(super) const LOFT_HALF: f32 = 3.1;
pub(super) const LOFT_REACH: f32 = 1.75;
pub(super) const LOFT_Y: [f32; 4] = [3.35, 6.35, 9.0, 12.7];

/// How high things are in one of the two cities: the floors of the first and of the fourth
/// warehouse.
#[derive(Clone, Copy)]
pub(super) struct Floors {
    pub(super) first: f32,
    pub(super) fourth: f32,
}

/// A place in the plan.
pub(super) fn spot(v: f32, s: f32) -> Vec2 {
    CORNER + WAY * s + vec2(WAY.y, -WAY.x) * v
}

pub(super) fn at(v: f32, y: f32, s: f32) -> Vec3 {
    let p = spot(v, s);
    vec3(p.x, y, p.y)
}

/// The two ways of these places in space: along the wall, and out from it.
pub(super) fn ways() -> [Vec3; 2] {
    [vec3(WAY.x, 0., WAY.y), vec3(WAY.y, 0., -WAY.x)]
}

/// All of it, over the floor of the first warehouse. `ground` is the height of the street over
/// that floor.
pub(super) fn build(b: &mut Works, floors: Floors, ground: &dyn Fn(Vec2) -> f32) {
    gatehouse(b);
    gallery(b);
    hoist(b);
    let first = lengths(b);
    loft(b);
    raise(b, first, floors.fourth - floors.first);
    goods(b, ground);
}

/// How much there is of everything, so that what comes after can be moved.
fn lengths(b: &mut Works) -> [usize; 8] {
    b.batches().map(|m| m.mesh.positions.len())
}

fn raise(b: &mut Works, first: [usize; 8], lift: f32) {
    for (m, first) in b.batches().into_iter().zip(first) {
        for p in &mut m.mesh.positions[first..] {
            p[1] += lift;
        }
    }
}

/// A part of a circle over an opening, from the left springing to the right one.
fn bow([middle, half, spring, rise]: [f32; 4], n: usize) -> Vec<Vec2> {
    let r = (half * half + rise * rise) / (2. * rise);
    let reach = (half / r).min(1.).asin();
    let reach = if rise >= half { PI / 2. } else { reach };
    (0..=n)
        .map(|i| {
            let turn = reach * (2. * i as f32 / n as f32 - 1.);
            vec2(
                middle + r * turn.sin(),
                spring + rise - r * (1. - turn.cos()),
            )
        })
        .collect()
}

/// The same curve seen from the other side.
fn mirrored(curve: &[Vec2]) -> Vec<Vec2> {
    curve.iter().rev().map(|p| vec2(-p.x, p.y)).collect()
}

fn gatehouse(b: &mut Works) {
    const FOOT: f32 = -0.7;
    const RING: f32 = 0.46;
    let [way, _] = ways();
    let curves = ARCHES.map(|arch| bow(arch, 18));
    // Both faces. In the one to the yard a place counts out from the warehouse, and in the
    // one to the Slip it counts the other way.
    for (k, side) in [-1_f32, 1.].into_iter().enumerate() {
        let w = &Wall::new(at(0., 0., GATE[k]), way * side);
        let half = (PIER[0] + PIER[1]) / 2.;
        let [near, far] = curves.clone();
        let (near, far) = if side > 0. {
            (near, far)
        } else {
            (mirrored(&near), mirrored(&far))
        };
        let parts = [
            (beside(0., side, [0., half]), below(&near, FOOT)),
            (beside(0., side, [half, ACROSS]), below(&far, FOOT)),
        ];
        let parts = if side > 0. {
            parts
        } else {
            let [a, z] = parts;
            [z, a]
        };
        let m = &mut b.rubble;
        m.brush([0.72, 0.70, 0.66]);
        m.shift = vec2(0.37 * k as f32, 0.21);
        strips(m, w, FOOT, &parts, |_| STONE_TOP);
        m.shift = Vec2::ZERO;
        // Where the blocks of the wall leave room for the arches.
        let mut gaps = Vec::new();
        for curve in [&near, &far] {
            for pair in curve.windows(2) {
                let high = pair[0].y.max(pair[1].y) + RING;
                gaps.push([pair[0].x - 0.02, FOOT, pair[1].x + 0.02, high]);
            }
            let (from, to) = (curve[0], curve[curve.len() - 1]);
            gaps.push([from.x - RING, from.y - 0.1, from.x, from.y + RING * 1.5]);
            gaps.push([to.x, to.y - 0.1, to.x + RING, to.y + RING * 1.5]);
        }
        let m = &mut b.stone;
        m.brush([0.98, 0.96, 0.92]);
        let first = m.mesh.positions.len();
        let how = Courses {
            size: 1.05,
            rows: 71,
            seed: 73 + k,
        };
        let u = beside(0., side, [0.02, ACROSS - 0.02]);
        laid(
            m,
            w,
            [u, [-0.35, STONE_TOP - 0.05]],
            &gaps,
            |_| STONE_TOP - 0.05,
            how,
        );
        shade(m, w, first, |p| 0.66 + 0.34 * (p.y / 1.4).clamp(0., 1.));
        m.brush([1.12, 1.10, 1.05]);
        for (i, curve) in [&near, &far].into_iter().enumerate() {
            voussoirs(m, w, curve, RING, [-0.3, 0.05], 0.36, 81 + 3 * k + i);
        }
    }
    // Under the arches: the vault, and the sides of the pier.
    let deep = GATE[1] - GATE[0];
    for (i, curve) in curves.iter().enumerate() {
        let m = &mut b.stone;
        m.brush([0.74, 0.72, 0.68]);
        let mut run = 0.;
        for pair in curve.windows(2) {
            let (a, z) = (pair[0], pair[1]);
            let next = run + a.distance(z);
            let middle = vec2(ARCHES[i][0], ARCHES[i][2]);
            let corners = [(a, 0), (z, 0), (z, 1), (a, 1)];
            let points = corners.map(|(p, k)| at(p.x, p.y, GATE[k]));
            let [_, out] = ways();
            let normals = corners.map(|(p, _)| {
                let into = (middle - p).normalize();
                out * into.x + Vec3::Y * into.y
            });
            let uv = [
                vec2(0., run),
                vec2(0., next),
                vec2(deep, next),
                vec2(deep, run),
            ];
            m.smooth(points, normals, uv);
            run = next;
        }
        // A string of stones where it springs.
        for (k, side) in [-1_f32, 1.].into_iter().enumerate() {
            let v = ARCHES[i][0] + side * ARCHES[i][1];
            let face = pier_face(v, -side);
            let y = [ARCHES[i][2] - 0.2, ARCHES[i][2]];
            let along = beside(0., side, GATE);
            m.brush([1.05, 1.03, 0.98]);
            for (j, u) in split(along, 0.7).into_iter().enumerate() {
                let u = [u[0] + 0.004, u[1] - 0.004];
                stone::stone(m, &face, u, y, [-0.1, 0.07], 91 + 8 * i + 4 * k + j);
            }
        }
    }
    for (k, v) in PIER.into_iter().enumerate() {
        let side = if k == 0 { -1. } else { 1. };
        let face = pier_face(v, side);
        let y = [FOOT, ARCHES[k][2] - 0.18];
        let u = beside(0., -side, GATE);
        b.rubble.brush([0.62, 0.60, 0.57]);
        let corners = [
            vec2(u[0], y[0]),
            vec2(u[1], y[0]),
            vec2(u[1], y[1]),
            vec2(u[0], y[1]),
        ];
        b.rubble.flat(&face, corners, 0.);
        let m = &mut b.stone;
        m.brush([0.92, 0.90, 0.86]);
        let first = m.mesh.positions.len();
        let how = Courses {
            size: 1.05,
            rows: 71,
            seed: 97 + k,
        };
        laid(m, &face, [u, [-0.35, y[1]]], &[], |_| 99., how);
        shade(m, &face, first, |p| 0.6 + 0.4 * (p.y / 1.4).clamp(0., 1.));
    }
    upper_floor(b);
    gate_leaf(b);
}

/// The side of the pier or of a warehouse at `v`, which looks out along `v` by `side`. A place
/// on it is `-side` times `s`: a wall counts to the right as one faces it.
fn pier_face(v: f32, side: f32) -> Wall {
    let [_, out] = ways();
    Wall::new(at(v, 0., 0.), out * side)
}

/// The timber floor over the arches: boards between posts, under a roof of shingles.
fn upper_floor(b: &mut Works) {
    const LEAN: f32 = 0.28;
    let [way, out] = ways();
    let run = [0.35, ACROSS - 0.2];
    for (k, side) in [-1_f32, 1.].into_iter().enumerate() {
        let w = &Wall::new(at(0., 0., GATE[k] + side * LEAN), way * side);
        let u = |v: f32| side * v;
        let m = &mut b.wood;
        // The ends of the joists that carry it out.
        for i in 0..15 {
            let v = 0.6 + (ACROSS - 1.2) * i as f32 / 14.;
            m.brush(TARRED.map(|c| c * (1. + 0.2 * chance(101, i))));
            let ends = [
                w.at(u(v), STONE_TOP + 0.09, -0.7),
                w.at(u(v), STONE_TOP + 0.09, 0.14),
            ];
            beam(m, ends, [0.08, 0.09], Vec3::Y, 102 + i);
        }
        m.brush(TARRED);
        for (i, y) in [STONE_TOP + 0.28, GATE_PLATE].into_iter().enumerate() {
            let ends = [w.at(u(run[0]), y, 0.), w.at(u(run[1]), y, 0.)];
            beam(m, ends, [0.11, 0.12], w.out, 111 + i + 2 * k);
        }
        let posts = split(run, 2.2);
        for (i, [a, z]) in posts.iter().copied().enumerate() {
            m.brush(TARRED);
            let foot = w.at(u(a), STONE_TOP + 0.36, 0.01);
            beam(
                m,
                [foot, w.at(u(a), GATE_PLATE - 0.08, 0.01)],
                [0.1, 0.1],
                w.out,
                115 + i,
            );
            let across = beside(0., side, [a + 0.1, z - 0.1]);
            let tone = 0.62 + 0.10 * chance(121 + k, i);
            m.brush(GREY.map(|c| c * tone));
            let middle = (across[0] + across[1]) / 2.;
            let hole = if (i + k) % 2 == 1 {
                [middle - 0.32, 6.6, middle + 0.32, 7.35]
            } else {
                WHOLE
            };
            let y = [STONE_TOP + 0.36, GATE_PLATE - 0.08];
            boarded(m, w, [across, y], -0.03, hole, 123 + 9 * k + i);
            if (i + k) % 2 == 1 {
                m.brush(TARRED);
                for y in [hole[1], hole[3]] {
                    let ends = [w.at(hole[0] - 0.1, y, 0.), w.at(hole[2] + 0.1, y, 0.)];
                    beam(m, ends, [0.04, 0.05], w.out, 131 + i);
                }
            }
        }
        // One side of the roof.
        let reach = (GATE[1] - GATE[0]) / 2. + LEAN;
        let over = reach + 0.5;
        let line = |x: f32| GATE_RIDGE - (GATE_RIDGE - GATE_PLATE - 0.1) / reach * x;
        let middle = (GATE[0] + GATE[1]) / 2.;
        let slope = Slope {
            eaves: run.map(|v| at(v, line(over), middle + side * over)),
            ridge: run.map(|v| at(v, GATE_RIDGE, middle)),
            sag: 0.12,
            seed: 141 + k,
        };
        m.brush(SHINGLES);
        shingled(m, &slope, 143 + 40 * k);
        m.brush(TARRED);
        for i in 0..14 {
            let v = run[0] + 0.1 + (run[1] - run[0] - 0.2) * i as f32 / 13.;
            let low = at(v, line(over - 0.05) - 0.11, middle + side * (over - 0.05));
            beam(
                m,
                [low, at(v, GATE_RIDGE - 0.11, middle)],
                [0.05, 0.06],
                out,
                147 + i,
            );
        }
    }
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.42));
    let y = STONE_TOP + 0.12;
    for [a, z] in split(run, 1.5) {
        let corners = [(a, GATE[0]), (z, GATE[0]), (z, GATE[1]), (a, GATE[1])];
        let uv = corners.map(|(v, s)| vec2(s, v));
        m.face(corners.map(|(v, s)| at(v, y, s)), Vec3::Y, uv);
    }
}

/// One leaf of the gate stands open against the pier, and nobody has shut it for years.
fn gate_leaf(b: &mut Works) {
    let face = &pier_face(PIER[0] - 0.16, -1.);
    let u = [GATE[0] + 0.35, GATE[1] + 1.1];
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.46));
    boarded(m, face, [u, [0.1, 3.0]], 0., WHOLE, 161);
    m.brush(TARRED);
    for y in [0.45, 1.6, 2.7] {
        beam(
            m,
            [face.at(u[0], y, 0.04), face.at(u[1], y, 0.04)],
            [0.09, 0.035],
            face.out,
            162,
        );
    }
    let m = &mut b.iron;
    m.brush([1., 1., 1.]);
    for y in [0.45, 2.7] {
        beam(
            m,
            [face.at(u[0], y, 0.085), face.at(u[1] - 0.6, y, 0.085)],
            [0.04, 0.008],
            face.out,
            163,
        );
    }
    // A chain down from the string of the arch.
    for i in 0..13 {
        let turn = if i % 2 == 0 { face.along } else { face.out };
        let top = face.at(GATE[1] - 0.16, 1.74 - 0.085 * i as f32, 0.21);
        for side in [-0.028, 0.028] {
            limb(
                m,
                top + turn * side,
                top + turn * side - Vec3::Y * 0.1,
                [0.010, 0.010],
            );
        }
    }
}

/// The gallery where the goods go in on the upper floor: posts on stones, a floor on joists, a
/// rail with a gap in it, and an old sail over one half.
fn gallery(b: &mut Works) {
    let [way, out] = ways();
    let m = &mut b.wood;
    let [d0, d1] = DECK;
    for (i, [a, z]) in [[d0, 20.1], [20.1, d1]].into_iter().enumerate() {
        m.brush(if i == 0 { TARRED } else { OAK.map(|c| c * 0.7) });
        let y = DECK_Y - 0.42;
        beam(
            m,
            [at(POST_V, y, a), at(POST_V, y, z)],
            [0.13, 0.15],
            out,
            201 + i,
        );
    }
    let n = 26;
    for i in 0..n {
        let s = d0 + 0.12 + (d1 - d0 - 0.24) * i as f32 / (n - 1) as f32;
        m.brush(TARRED.map(|c| c * (1. + 0.2 * chance(203, i))));
        let reach = DECK_V[1] + 0.12 + 0.05 * chance(204, i);
        let y = DECK_Y - 0.16;
        beam(
            m,
            [at(DECK_V[0], y, s), at(reach, y, s)],
            [0.07, 0.1],
            Vec3::Y,
            205 + i,
        );
    }
    let mut v = DECK_V[0];
    let mut i = 0;
    while v < DECK_V[1] - 0.02 {
        let z = (v + 0.26 + 0.04 * chance(231, i)).min(DECK_V[1]);
        for (k, run) in split(DECK, 5.4).into_iter().enumerate() {
            let tone = 0.62 * (1. + 0.2 * chance(232 + k, i));
            m.shift = vec2(0.27 * i as f32, 0.4 * k as f32);
            let corners = [
                (v + 0.005, run[0]),
                (z - 0.005, run[0]),
                (z - 0.005, run[1]),
                (v + 0.005, run[1]),
            ];
            let uv = corners.map(|(v, s)| vec2(v, s));
            m.brush(GREY.map(|c| c * tone));
            m.face(corners.map(|(v, s)| at(v, DECK_Y, s)), Vec3::Y, uv);
            m.brush(GREY.map(|c| c * tone * 0.7));
            m.face(
                corners.map(|(v, s)| at(v, DECK_Y - 0.05, s)),
                Vec3::NEG_Y,
                uv,
            );
        }
        v = z;
        i += 1;
    }
    m.shift = Vec2::ZERO;
    for (i, s) in POSTS.into_iter().enumerate() {
        m.brush(if i == 2 { OAK.map(|c| c * 0.8) } else { TARRED });
        beam(
            m,
            [at(POST_V, 0.12, s), at(POST_V, DECK_Y - 0.55, s)],
            [0.14, 0.14],
            out,
            241 + i,
        );
        let top = if i < 4 { TALL } else { DECK_Y + 1.15 };
        beam(
            m,
            [at(POST_V, DECK_Y - 0.28, s), at(POST_V, top, s)],
            [0.10, 0.10],
            out,
            246 + i,
        );
        for side in [-1_f32, 1.] {
            let low = at(POST_V, 2.72, s + side * 0.1);
            let inside = s + side * 0.95;
            if d0 < inside && inside < d1 {
                beam(
                    m,
                    [low, at(POST_V, DECK_Y - 0.52, inside)],
                    [0.08, 0.08],
                    out,
                    251 + i,
                );
            }
        }
        beam(
            m,
            [
                at(POST_V - 0.1, 2.75, s),
                at(POST_V - 0.95, DECK_Y - 0.3, s),
            ],
            [0.08, 0.08],
            way,
            256 + i,
        );
        // Each on a stone of its own.
        let m = &mut b.stone;
        m.brush([0.9, 0.88, 0.84]);
        let half = [-0.25, 0.25];
        let y = [-0.5, 0.14];
        footed(m, &Wall::new(at(POST_V, 0., s), way), half, y, half);
        panel(m, &Wall::new(at(POST_V, 0., s), -way), half, y, 0.25, 1.6);
    }
    // The rail. Nothing hangs in it before the hoist.
    let m = &mut b.wood;
    for (i, pair) in POSTS.windows(2).enumerate() {
        let run = if i == 3 {
            [pair[0] + 1.75, pair[1]]
        } else {
            [pair[0], pair[1]]
        };
        m.brush(GREY.map(|c| c * 0.62));
        for (k, y) in [0.42, 0.98].into_iter().enumerate() {
            let y = DECK_Y + y;
            beam(
                m,
                [at(POST_V, y, run[0]), at(POST_V, y, run[1])],
                [0.035, 0.06],
                out,
                261 + i + 5 * k,
            );
        }
        for [a, _] in split(run, 0.62).into_iter().skip(1) {
            m.brush(GREY.map(|c| c * 0.55));
            beam(
                m,
                [at(POST_V, DECK_Y, a), at(POST_V, DECK_Y + 0.96, a)],
                [0.04, 0.035],
                out,
                271,
            );
        }
        if i == 3 {
            m.brush(TARRED);
            beam(
                m,
                [
                    at(POST_V, DECK_Y - 0.05, run[0]),
                    at(POST_V, DECK_Y + 1.1, run[0]),
                ],
                [0.07, 0.07],
                out,
                272,
            );
        }
    }
    // The door from the upper floor of the warehouse.
    let wall = &pier_face(0.16, 1.);
    let hinges = beside(0., -1., [21.9, 23.1]);
    m.brush(GREY.map(|c| c * 0.5));
    let door = [hinges, [DECK_Y, DECK_Y + 1.95]];
    boarded(m, wall, door, 0., WHOLE, 273);
    m.brush(TARRED);
    for s in hinges {
        let ends = [wall.at(s, DECK_Y, 0.02), wall.at(s, DECK_Y + 2., 0.02)];
        beam(m, ends, [0.07, 0.07], wall.out, 274);
    }
    let y = DECK_Y + 2.02;
    let ends = [
        wall.at(hinges[0] - 0.12, y, 0.02),
        wall.at(hinges[1] + 0.12, y, 0.02),
    ];
    beam(m, ends, [0.08, 0.08], wall.out, 275);
    // The sail, from the wall down to a boom between the tall posts.
    let boom = [
        at(POST_V + 0.12, TALL - 0.75, d0 + 0.1),
        at(POST_V + 0.12, TALL - 0.65, 20.4),
    ];
    m.brush(GREY.map(|c| c * 0.6));
    beam(m, boom, [0.06, 0.06], out, 281);
    b.cloth.brush([0.86, 0.98, 1.50]);
    let high = [at(0.14, TALL + 0.35, d0 + 0.2), at(0.14, TALL + 0.35, 20.3)];
    let low = [
        at(POST_V + 0.35, TALL - 0.72, d0 + 0.2),
        at(POST_V + 0.35, TALL - 0.62, 20.3),
    ];
    sail(&mut b.cloth, [high, low], [0.2, 3.7], 0.26, 283);
    // Hanks of rope on the posts, and poles that lean on them.
    for (i, s) in POSTS.into_iter().enumerate() {
        if i != 3 {
            hank(&mut b.plain, at(POST_V + 0.2, 2.35, s), way, 0.26, 285 + i);
        }
        if i % 2 == 1 {
            hank(
                &mut b.plain,
                at(POST_V + 0.17, DECK_Y - 0.62, s + 0.5),
                way,
                0.22,
                291 + i,
            );
        }
    }
    let m = &mut b.wood;
    for i in 0..7 {
        let s = 15.2 + 0.15 * i as f32 + 0.05 * chance(295, i);
        let foot = at(POST_V + 0.75 + 0.12 * chance(296, i), 0., s);
        let head = at(
            POST_V + 0.17,
            3.7 + 0.8 * chance(297, i),
            s + 0.5 + 0.2 * chance(298, i),
        );
        m.brush(GREY.map(|c| c * (0.62 + 0.14 * chance(299, i))));
        limb(m, foot, head, [0.05, 0.035]);
    }
    ladder(
        m,
        [
            at(POST_V + 1.1, 0., 26.35),
            at(POST_V + 0.22, DECK_Y + 0.95, 26.35),
        ],
        way,
    );
}

fn ladder(m: &mut Carving, [low, high]: [Vec3; 2], side: Vec3) {
    m.brush(GREY.map(|c| c * 0.7));
    for k in [-0.21, 0.21] {
        beam(
            m,
            [low + side * k, high + side * k],
            [0.03, 0.04],
            side,
            301,
        );
    }
    let n = 15;
    for i in 1..n {
        let p = low.lerp(high, i as f32 / n as f32);
        limb(m, p - side * 0.21, p + side * 0.21, [0.018, 0.018]);
    }
}

/// A gallows out from the wall with a strut under it, and a block on a rope.
fn hoist(b: &mut Works) {
    let [way, _] = ways();
    let m = &mut b.wood;
    m.brush(TARRED);
    let s = HOIST_S;
    beam(
        m,
        [at(-0.1, TALL + 0.1, s), at(5.0, TALL + 0.22, s)],
        [0.11, 0.13],
        way,
        311,
    );
    beam(
        m,
        [at(POST_V + 0.1, TALL - 1.2, s), at(4.2, TALL + 0.08, s)],
        [0.08, 0.09],
        way,
        312,
    );
    let hook = at(4.75, TALL + 0.1, s);
    let block = hook - Vec3::Y * 3.3;
    pulley(b, hook - Vec3::Y * 0.28, way);
    pulley(b, block, way);
    let m = &mut b.plain;
    for k in [-0.09, 0.09] {
        let across = ways()[1] * k;
        rope(
            m,
            [hook - Vec3::Y * 0.3 + across, block + across],
            0.,
            0.016,
        );
    }
    rope(
        m,
        [
            hook - Vec3::Y * 0.2,
            at(POST_V + 0.12, DECK_Y + 0.9, s + 0.25),
        ],
        0.35,
        0.016,
    );
    let m = &mut b.iron;
    m.brush([1., 1., 1.]);
    limb(
        m,
        block - Vec3::Y * 0.16,
        block - Vec3::Y * 0.36,
        [0.016, 0.016],
    );
    limb(
        m,
        block - Vec3::Y * 0.36,
        block - Vec3::Y * 0.40 + way * 0.09,
        [0.016, 0.008],
    );
}

/// Two cheeks of elm and the wheel between them, hung at `at`.
fn pulley(b: &mut Works, at: Vec3, axis: Vec3) {
    let m = &mut b.wood;
    m.brush(OAK.map(|c| c * 0.55));
    for side in [-0.055, 0.055] {
        let ends = [
            at + axis * side + Vec3::Y * 0.2,
            at + axis * side - Vec3::Y * 0.2,
        ];
        beam(m, ends, [0.13, 0.02], axis, 321);
    }
    m.brush(TARRED);
    limb(m, at - axis * 0.035, at + axis * 0.035, [0.13, 0.13]);
    let m = &mut b.iron;
    m.brush([1., 1., 1.]);
    limb(m, at + Vec3::Y * 0.17, at + Vec3::Y * 0.33, [0.014, 0.014]);
}

/// A hank of rope over a peg: a few loops, not quite in one another.
fn hank(m: &mut Carving, at: Vec3, along: Vec3, r: f32, seed: usize) {
    const N: usize = 13;
    m.brush(ROPE);
    for k in 0..3 {
        let wide = r * (0.62 + 0.10 * chance(seed, k));
        let tall = r * (1.25 + 0.14 * chance(seed + 1, k));
        let aside = along * (0.03 * chance(seed + 2, k));
        let out = along.cross(Vec3::Y) * (0.025 * (k as f32 - 1.));
        let place = |i: usize| {
            let (sin, cos) = (TAU * i as f32 / N as f32).sin_cos();
            at + aside + out + along * (sin * wide) + Vec3::Y * (cos * tall - tall)
        };
        for i in 0..N {
            limb(m, place(i), place(i + 1), [0.021, 0.021]);
        }
    }
}

/// Plaster between timbers: `u` and `y` are the edges of the wall, `lines` where the studs
/// stand. The plaster has fallen off and been put on again.
fn timbered(b: &mut Works, w: &Wall, [u, y]: [Span; 2], lines: &[f32], seed: usize) {
    b.lime.brush(DAUB.map(|c| c * 0.92));
    let corners = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    b.lime
        .face(corners.map(|p| w.at(p.x, p.y, -0.04)), w.out, corners);
    let face = Wall::new(w.at(0., 0., -0.038), w.out);
    b.lime.brush(DAUB.map(|c| c * 1.25));
    let inside = |p: Vec2| u[0] < p.x && p.x < u[1] && y[0] < p.y && p.y < y[1];
    let tall = y[1] - y[0];
    for (i, [a, z]) in split(u, 1.7).into_iter().enumerate() {
        let level = y[0] + tall * (0.5 + 0.2 * chance(seed, i));
        let size = [(z - a) * 0.62, tall * (0.42 + 0.1 * chance(seed + 1, i))];
        let patch = [(a + z) / 2., level, size[0], size[1]];
        limed(&mut b.lime, &face, patch, inside, seed + 3 + i);
    }
    let m = &mut b.wood;
    m.brush(TARRED);
    for (i, line) in lines.iter().enumerate() {
        beam(
            m,
            [w.at(*line, y[0], 0.), w.at(*line, y[1], 0.)],
            [0.09, 0.06],
            w.out,
            seed + 11 + i,
        );
    }
    for (i, y) in y.into_iter().enumerate() {
        beam(
            m,
            [w.at(u[0], y, 0.01), w.at(u[1], y, 0.01)],
            [0.11, 0.08],
            w.out,
            seed + 21 + i,
        );
    }
}

/// A window with its frame and a cross in it. What is behind it is dark.
fn window(b: &mut Works, w: &Wall, [u, y]: [Span; 2], seed: usize) {
    let m = &mut b.plain;
    m.brush([0.008, 0.009, 0.011]);
    let corners = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    m.face(corners.map(|p| w.at(p.x, p.y, 0.012)), w.out, corners);
    let m = &mut b.wood;
    m.brush(TARRED.map(|c| c * 1.15));
    for line in u {
        beam(
            m,
            [w.at(line, y[0], 0.03), w.at(line, y[1], 0.03)],
            [0.05, 0.05],
            w.out,
            seed,
        );
    }
    for (i, level) in y.into_iter().enumerate() {
        let ends = [
            w.at(u[0] - 0.09, level, 0.04),
            w.at(u[1] + 0.09, level, 0.04),
        ];
        beam(m, ends, [0.05, 0.07], w.out, seed + 1 + i);
    }
    let (middle, level) = ((u[0] + u[1]) / 2., y[0] + (y[1] - y[0]) * 0.6);
    beam(
        m,
        [w.at(middle, y[0], 0.02), w.at(middle, y[1], 0.02)],
        [0.02, 0.02],
        w.out,
        seed + 3,
    );
    beam(
        m,
        [w.at(u[0], level, 0.02), w.at(u[1], level, 0.02)],
        [0.02, 0.02],
        w.out,
        seed + 4,
    );
}

/// The wall that the loft hangs on, with `u` = 0 in its middle.
pub(super) fn loft_wall() -> Wall {
    Wall::new(vec3(LOFT.x, 0., LOFT.y), vec3(LOFT_OUT.x, 0., LOFT_OUT.y))
}

/// Two floors of plaster and timber under a gable, held up over the yard by great knees.
fn loft(b: &mut Works) {
    let out = vec3(LOFT_OUT.x, 0., LOFT_OUT.y);
    let foot = vec3(LOFT.x, 0., LOFT.y);
    let half = LOFT_HALF;
    let [low, middle, eaves, ridge] = LOFT_Y;
    // The upper floor leans out a little further than the lower one.
    let fronts = [LOFT_REACH - 0.35, LOFT_REACH].map(|d| Wall::new(foot + out * d, out));
    for (i, (w, y)) in fronts
        .iter()
        .zip([[low, middle], [middle, eaves]])
        .enumerate()
    {
        let lines = [-half, -half * 0.36, half * 0.36, half];
        timbered(b, w, [[-half, half], y], &lines, 331 + 30 * i);
        let side = if i == 0 { 1. } else { 0. };
        let u = half * 0.68 * side;
        window(
            b,
            w,
            [[u - 0.42, u + 0.42], [y[0] + 0.95, y[0] + 1.95]],
            345 + i,
        );
        let m = &mut b.wood;
        m.brush(TARRED);
        for side in [-1_f32, 1.] {
            let from = w.at(side * half * 0.94, y[0] + 0.1, 0.02);
            beam(
                m,
                [from, w.at(side * half * 0.42, y[1] - 0.1, 0.02)],
                [0.08, 0.05],
                w.out,
                347 + i,
            );
        }
        let deep = LOFT_REACH - 0.35 * (1 - i) as f32;
        for side in [-1_f32, 1.] {
            let flank = Wall::new(w.at(side * half, 0., 0.), w.along * side);
            // Along the flank a place counts back from the front, by the turn of its side.
            let back = beside(0., side, [0., deep]);
            timbered(b, &flank, [back, y], &[side * deep * 0.55], 351 + i);
        }
        let m = &mut b.wood;
        m.brush(TARRED.map(|c| c * 0.8));
        shelf(m, w, [-half, half], y[0] - 0.1, [-deep, 0.], -1.);
        for k in 0..7 {
            let u = -half + 0.12 + (2. * half - 0.24) * k as f32 / 6.;
            m.brush(TARRED);
            beam(
                m,
                [w.at(u, y[0] - 0.12, -deep), w.at(u, y[0] - 0.12, 0.2)],
                [0.08, 0.09],
                Vec3::Y,
                353 + k,
            );
        }
    }
    let m = &mut b.wood;
    for u in [-half + 0.12, 0., half - 0.12] {
        m.brush(TARRED);
        let w = &fronts[0];
        let wall = -(LOFT_REACH - 0.35) + 0.08;
        beam(
            m,
            [w.at(u, low - 1.0, wall), w.at(u, low - 0.2, -0.1)],
            [0.1, 0.12],
            w.along,
            361,
        );
    }
    // The gable, and the hatch in it under a beam with a wheel.
    let w = &fronts[1];
    let top = |u: f32| ridge - 0.12 - (ridge - eaves) / (half + 0.05) * u.abs();
    let m = &mut b.lime;
    m.brush(DAUB.map(|c| c * 1.05));
    for [a, z] in split([-half, half], 0.44) {
        let corners = [
            vec2(a, eaves),
            vec2(z, eaves),
            vec2(z, top(z).max(eaves)),
            vec2(a, top(a).max(eaves)),
        ];
        let points = corners.map(|p| w.at(p.x, p.y, -0.04));
        let [p, q, r, s] = points;
        let uv = corners;
        if corners[2].y > corners[3].y {
            m.face([p, q, r], w.out, [uv[0], uv[1], uv[2]]);
            m.face([p, r, s], w.out, [uv[0], uv[2], uv[3]]);
        } else {
            m.face([p, q, s], w.out, [uv[0], uv[1], uv[3]]);
            m.face([q, r, s], w.out, [uv[1], uv[2], uv[3]]);
        }
    }
    window(b, w, [[-0.5, 0.5], [eaves + 0.35, eaves + 1.6]], 363);
    let m = &mut b.wood;
    m.brush(TARRED);
    beam(
        m,
        [w.at(0., ridge - 0.55, -0.6), w.at(0., ridge - 0.5, 1.25)],
        [0.1, 0.12],
        Vec3::Y,
        365,
    );
    for side in [-1_f32, 1.] {
        beam(
            m,
            [
                w.at(side * 1.25, eaves, 0.),
                w.at(side * 1.25, top(1.25), 0.),
            ],
            [0.08, 0.05],
            w.out,
            366,
        );
        // The board along the edge of the roof.
        let ends = [
            w.at(side * (half + 0.34), top(half + 0.34), 0.42),
            w.at(0., ridge + 0.02, 0.42),
        ];
        beam(m, ends, [0.1, 0.025], w.out, 367);
    }
    let along = w.along;
    let back = 5.;
    for (i, side) in [-1_f32, 1.].into_iter().enumerate() {
        let edge = |u: f32, y: f32, d: f32| w.at(side * u, y, d);
        let wide = half + 0.38;
        let slope = Slope {
            eaves: [
                edge(wide, top(wide) + 0.1, 0.45),
                edge(wide, top(wide) + 0.1, -back),
            ],
            ridge: [edge(0., ridge, 0.45), edge(0., ridge, -back)],
            sag: 0.1,
            seed: 371 + i,
        };
        let m = &mut b.wood;
        m.brush(RED);
        shingled(m, &slope, 373 + 40 * i);
    }
    let hook = w.at(0., ridge - 0.62, 1.1);
    pulley(b, hook - Vec3::Y * 0.3, along);
    rope(
        &mut b.plain,
        [hook - Vec3::Y * 0.4, hook - Vec3::Y * 6.2],
        0.,
        0.016,
    );
    b.plain.brush(ROPE);
    hank(&mut b.plain, hook - Vec3::Y * 6.1, along, 0.16, 379);
}

/// How a load stands: its place in the plan, the height of the ground, and the way its longer
/// side goes.
#[derive(Clone, Copy)]
pub(super) struct Stand {
    pub(super) foot: Vec3,
    long: Vec3,
    wide: Vec3,
}

impl Stand {
    pub(super) fn new(p: Vec2, turn: f32, ground: &dyn Fn(Vec2) -> f32) -> Self {
        let (sin, cos) = turn.sin_cos();
        Self {
            foot: vec3(p.x, ground(p), p.y),
            long: vec3(cos, 0., sin),
            wide: vec3(-sin, 0., cos),
        }
    }

    pub(super) fn at(&self, a: f32, y: f32, c: f32) -> Vec3 {
        self.foot + self.long * a + self.wide * c + Vec3::Y * y
    }
}

/// A bale of wool or cloth in sacking, corded twice each way. `low` is what it stands on.
fn bale(
    b: &mut Works,
    stand: &Stand,
    [a, low, c]: [f32; 3],
    [long, tall, wide]: [f32; 3],
    seed: usize,
) {
    const N: usize = 16;
    let m = &mut b.cloth;
    let tone = 1. + 0.16 * chance(seed, 1);
    m.brush([0.47 * tone, 0.54 * tone, 0.86 * tone]);
    // Its sides are full and its corners are round.
    let levels = [
        [0., 0.80],
        [0.10, 0.95],
        [0.38, 1.03],
        [0.70, 1.02],
        [0.92, 0.92],
        [1., 0.70],
    ];
    let place = |[share, size]: Span, i: usize| {
        let (sin, cos) = (TAU * (i as f32 + 0.5) / N as f32).sin_cos();
        let square = |x: f32| x.signum() * x.abs().powf(0.42);
        let lump = 1. + 0.03 * (cos * 2.1 + share * 5. + seed as f32).sin();
        let (x, z) = (square(cos) * long / 2., square(sin) * wide / 2.);
        stand.at(a + x * size * lump, low + tall * share, c + z * size * lump)
    };
    let middle = stand.at(a, low + tall * 0.5, c);
    for pair in levels.windows(2) {
        for i in 0..N {
            let j = (i + 1) % N;
            let points = [
                place(pair[0], i),
                place(pair[0], j),
                place(pair[1], j),
                place(pair[1], i),
            ];
            let normals = points.map(|p| {
                let away = p - middle;
                (away * vec3(1., 0.8, 1.)).normalize()
            });
            let uv = [
                vec2(i as f32 * 0.2, pair[0][0] * tall),
                vec2((i + 1) as f32 * 0.2, pair[0][0] * tall),
                vec2((i + 1) as f32 * 0.2, pair[1][0] * tall),
                vec2(i as f32 * 0.2, pair[1][0] * tall),
            ];
            m.smooth(points, normals, uv);
        }
    }
    let top = stand.at(a, low + tall + 0.012, c);
    for i in 0..N {
        let rim = [place(levels[5], i), place(levels[5], (i + 1) % N)];
        let uv = [vec2(0.5, 0.5), vec2(0.1, 0.1), vec2(0.3, 0.1)];
        m.face([top, rim[0], rim[1]], Vec3::Y, uv);
    }
    let m = &mut b.plain;
    m.brush(ROPE.map(|c| c * 0.8));
    let cord = 0.014;
    for side in [-0.27_f32, 0.27] {
        let x = a + side * long;
        let ring = [[0.02, 0.41], [0.38, 0.525], [0.9, 0.475], [1.012, 0.36]];
        for end in [-1_f32, 1.] {
            for pair in ring.windows(2) {
                let points = [pair[0], pair[1]]
                    .map(|[share, out]| stand.at(x, low + tall * share, c + end * out * wide));
                limb(m, points[0], points[1], [cord, cord]);
            }
        }
        let over = [-1_f32, 1.].map(|end| stand.at(x, low + tall * 1.012, c + end * 0.36 * wide));
        limb(m, over[0], over[1], [cord, cord]);
    }
    let over = [-1_f32, 1.].map(|end| stand.at(a + end * 0.36 * long, low + tall * 1.02, c));
    limb(m, over[0], over[1], [cord, cord]);
    for end in [-1_f32, 1.] {
        let points = [[1.02, 0.36], [0.9, 0.475], [0.38, 0.525], [0.02, 0.41]]
            .map(|[share, out]| stand.at(a + end * out * long, low + tall * share, c));
        for pair in points.windows(2) {
            limb(m, pair[0], pair[1], [cord, cord]);
        }
    }
}

/// A box of rough boards with battens round it.
fn crate_box(
    b: &mut Works,
    stand: &Stand,
    [a, low, c]: [f32; 3],
    [long, tall, wide]: [f32; 3],
    seed: usize,
) {
    let m = &mut b.wood;
    let tone = 0.60 * (1. + 0.25 * chance(seed, 1));
    let half = [long / 2., wide / 2.];
    let faces = [
        (stand.long, half[0], half[1]),
        (stand.wide, half[1], half[0]),
        (-stand.long, half[0], half[1]),
        (-stand.wide, half[1], half[0]),
    ];
    let heart = stand.at(a, low, c);
    for (i, (out, far, half)) in faces.into_iter().enumerate() {
        let w = &Wall::new(heart + out * far, out);
        m.brush(GREY.map(|c| c * tone));
        boarded(m, w, [[-half, half], [0.02, tall]], 0., WHOLE, seed + i);
        m.brush(GREY.map(|c| c * tone * 0.75));
        for y in [0.07, tall - 0.07] {
            beam(
                m,
                [w.at(-half - 0.02, y, 0.02), w.at(half + 0.02, y, 0.02)],
                [0.045, 0.014],
                w.out,
                seed + 5,
            );
        }
    }
    let lid = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    m.brush(GREY.map(|c| c * tone * 1.1));
    let uv = lid.map(|(p, q)| vec2(q * half[1], p * half[0]));
    m.face(
        lid.map(|(p, q)| stand.at(a + p * half[0], low + tall, c + q * half[1])),
        Vec3::Y,
        uv,
    );
}

/// A handcart on two wheels, with its shafts on the ground before it. The load lies on it.
fn handcart(b: &mut Works, stand: &Stand, seed: usize) {
    const R: f32 = 0.42;
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.62));
    for c in [-0.40_f32, 0.40] {
        let ends = [stand.at(-0.95, 0.60, c), stand.at(1.75, 0.42, c * 0.85)];
        beam(m, ends, [0.045, 0.05], stand.wide, seed);
    }
    for i in 0..9 {
        let a = -0.92 + 0.21 * i as f32;
        let y = 0.645 - 0.066 * (a + 0.95);
        m.brush(GREY.map(|c| c * 0.58 * (1. + 0.2 * chance(seed + 1, i))));
        beam(
            m,
            [stand.at(a, y, -0.52), stand.at(a, y, 0.52)],
            [0.095, 0.018],
            Vec3::Y,
            seed + i,
        );
    }
    m.brush(TARRED);
    beam(
        m,
        [stand.at(-0.1, R, -0.66), stand.at(-0.1, R, 0.66)],
        [0.045, 0.045],
        Vec3::Y,
        seed + 2,
    );
    beam(
        m,
        [stand.at(1.05, 0., 0.), stand.at(1.05, 0.52, 0.)],
        [0.035, 0.035],
        stand.long,
        seed + 3,
    );
    beam(
        m,
        [stand.at(1.05, 0.5, -0.4), stand.at(1.05, 0.5, 0.4)],
        [0.04, 0.035],
        Vec3::Y,
        seed + 4,
    );
    for c in [-0.62_f32, 0.62] {
        let hub = stand.at(-0.1, R, c);
        let rim = |i: usize, r: f32| {
            let (sin, cos) = (TAU * i as f32 / 12.).sin_cos();
            hub + stand.long * (cos * r) + Vec3::Y * (sin * r)
        };
        m.brush(TARRED.map(|c| c * 1.2));
        for i in 0..12 {
            beam(
                m,
                [rim(i, R - 0.035), rim(i + 1, R - 0.035)],
                [0.035, 0.035],
                stand.wide,
                1,
            );
            if i % 2 == 0 {
                beam(m, [hub, rim(i, R - 0.05)], [0.022, 0.018], stand.wide, 1);
            }
        }
        limb(
            m,
            hub - stand.wide * 0.09,
            hub + stand.wide * 0.09,
            [0.075, 0.075],
        );
    }
}

/// The table where everything is written down: a book, loose sheets, a candle and two stools.
fn desk(b: &mut Works, stand: &Stand) {
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.64));
    for (i, c) in [-0.28, 0., 0.28].into_iter().enumerate() {
        beam(
            m,
            [stand.at(-0.9, 0.80, c), stand.at(0.9, 0.80, c)],
            [0.135, 0.03],
            Vec3::Y,
            401 + i,
        );
    }
    m.brush(TARRED.map(|c| c * 1.2));
    for a in [-0.68_f32, 0.68] {
        for c in [-0.32, 0.32] {
            beam(
                m,
                [stand.at(a * 1.08, 0., c * 1.1), stand.at(a, 0.78, c * 0.8)],
                [0.05, 0.05],
                stand.long,
                405,
            );
        }
        beam(
            m,
            [stand.at(a, 0.72, -0.36), stand.at(a, 0.72, 0.36)],
            [0.04, 0.05],
            Vec3::Y,
            406,
        );
    }
    for (i, [a, c]) in [[-0.35, -0.85], [0.55, -0.78]].into_iter().enumerate() {
        m.brush(GREY.map(|c| c * 0.55));
        beam(
            m,
            [stand.at(a - 0.18, 0.45, c), stand.at(a + 0.18, 0.45, c)],
            [0.15, 0.025],
            Vec3::Y,
            407 + i,
        );
        for (p, q) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let ends = [
                stand.at(a + 0.17 * p, 0., c + 0.13 * q),
                stand.at(a + 0.12 * p, 0.44, c + 0.09 * q),
            ];
            beam(m, ends, [0.022, 0.022], stand.long, 409);
        }
    }
    let m = &mut b.plain;
    let sheet = |a: f32, c: f32, size: [f32; 2], turn: f32| {
        let (sin, cos) = turn.sin_cos();
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(p, q)| {
            let (p, q) = (p * size[0], q * size[1]);
            stand.at(a + p * cos - q * sin, 0.835, c + p * sin + q * cos)
        })
    };
    for (i, [a, c, turn]) in [[-0.12, -0.08, 0.1], [0.22, 0.05, -0.25], [0.5, -0.12, 0.35]]
        .into_iter()
        .enumerate()
    {
        m.brush([0.46, 0.38, 0.25].map(|c| c * (1. - 0.12 * i as f32)));
        let lift = Vec3::Y * (0.004 * i as f32);
        m.face(
            sheet(a, c, [0.15, 0.11], turn).map(|p| p + lift),
            Vec3::Y,
            [Vec2::ZERO; 4],
        );
    }
    m.brush([0.075, 0.035, 0.018]);
    let book = sheet(-0.55, 0.1, [0.17, 0.13], 0.15).map(|p| p + Vec3::Y * 0.07);
    slab(m, book, 0.07, 411);
    m.brush([0.55, 0.47, 0.32]);
    lathe(
        m,
        stand.at(0.72, 0.83, 0.16),
        &[[0.028, 0.], [0.026, 0.15], [0., 0.155]],
        7,
    );
}

/// A coil of rope that lies on the ground.
fn coil(m: &mut Carving, at: Vec3, r: f32, seed: usize) {
    m.brush(ROPE);
    for k in 0..4 {
        let (wide, y) = (r * (1. - 0.05 * k as f32), 0.03 + 0.05 * k as f32);
        let aside = vec3(chance(seed, k), 0., chance(seed + 1, k)) * 0.03;
        let ring = [
            [wide - 0.03, y - 0.026],
            [wide + 0.012, y - 0.022],
            [wide + 0.028, y],
            [wide + 0.012, y + 0.022],
            [wide - 0.03, y + 0.028],
            [wide - 0.06, y],
        ];
        lathe(m, at + aside, &ring, 14);
    }
}

/// A load: its place in the plan, which way its longer side goes, from where to where that is,
/// and half its breadth and its height.
type Load = ([f32; 2], f32, Span, Span);

/// The way along the first warehouse, as a turn.
const ALONG: f32 = PI / 2. + 0.035;

/// They stand where nobody walks, in either city.
pub(super) const LOADS: [Load; 11] = [
    // The handcart with the great bale, and the one by the lower wall.
    ([-277.4, -293.0], 0.75, [-1., 1.75], [0.72, 1.4]),
    ([-272.3, -279.3], 2.55, [-1., 1.75], [0.72, 1.2]),
    // The table by the lane.
    ([-280.55, -302.4], ALONG, [-0.95, 0.95], [0.42, 0.85]),
    // Under the gallery: bales, boxes, and more bales.
    ([-283.0, -299.0], ALONG, [-1.05, 1.05], [0.5, 1.1]),
    ([-283.05, -295.6], ALONG, [-0.95, 0.95], [0.5, 1.07]),
    // On the upper ground.
    ([-270.2, -297.6], 0.3, [-1.35, 1.35], [1.0, 1.16]),
    ([-274.6, -300.2], 1.9, [-0.55, 0.55], [0.4, 0.8]),
    // Baskets at the pier, and by the lower wall.
    ([-280.62, -307.6], ALONG, [-1.3, 1.55], [0.36, 0.55]),
    ([-275.0, -276.6], 2.3, [-1.15, 1.1], [0.42, 0.5]),
    // Boxes by the upper wall, and a stack of poles on end.
    ([-266.6, -296.4], 1.45, [-0.95, 0.95], [0.75, 1.12]),
    ([-267.6, -300.0], 0.2, [-0.75, 0.75], [0.75, 2.5]),
];

/// The ladder and the poles that lean on the gallery, as [from, to] along it, [from, to] out
/// from the wall, and as high as people are.
pub(super) const LEANING: [[Span; 2]; 2] =
    [[[26.1, 26.6], [3.2, 3.8]], [[15.1, 16.4], [2.85, 3.5]]];

fn goods(b: &mut Works, ground: &dyn Fn(Vec2) -> f32) {
    let stands = LOADS.map(|(p, turn, _, _)| Stand::new(p.into(), turn, ground));
    handcart(b, &stands[0], 421);
    bale(b, &stands[0], [-0.12, 0.66, 0.], [1.45, 0.72, 0.92], 423);
    handcart(b, &stands[1], 431);
    bale(b, &stands[1], [-0.45, 0.66, 0.], [0.8, 0.55, 0.85], 433);
    bale(b, &stands[1], [0.38, 0.62, 0.02], [0.75, 0.5, 0.82], 434);
    desk(b, &stands[2]);
    bale(b, &stands[3], [-0.5, 0., 0.], [0.95, 0.6, 0.85], 441);
    bale(b, &stands[3], [0.52, 0., 0.04], [0.95, 0.56, 0.82], 442);
    bale(b, &stands[3], [-0.05, 0.58, 0.], [1.0, 0.52, 0.8], 443);
    crate_box(b, &stands[4], [-0.45, 0., 0.], [0.85, 0.62, 0.8], 445);
    crate_box(b, &stands[4], [0.48, 0., 0.05], [0.8, 0.5, 0.7], 451);
    crate_box(b, &stands[4], [-0.4, 0.62, 0.02], [0.7, 0.45, 0.62], 457);
    for (i, [a, low, c]) in [
        [-0.85, 0., -0.45],
        [0.2, 0., -0.5],
        [-0.75, 0., 0.5],
        [0.3, 0., 0.45],
        [-0.3, 0.58, 0.],
    ]
    .into_iter()
    .enumerate()
    {
        bale(b, &stands[5], [a, low, c], [0.98, 0.58, 0.84], 461 + i);
    }
    coil(&mut b.plain, stands[5].at(1.05, 0., 0.1), 0.34, 467);
    crate_box(b, &stands[6], [0., 0., 0.], [1.1, 0.66, 0.8], 471);
    coil(&mut b.plain, stands[6].at(0., 0.66, 0.), 0.3, 477);
    for (i, a) in [-0.95, -0.2, 0.6, 1.25].into_iter().enumerate() {
        let at = stands[7].at(a, 0., 0.05 * chance(481, i));
        basket(
            b,
            at,
            [0.34 - 0.02 * i as f32, 0.55 - 0.05 * i as f32],
            i < 2,
            482 + i,
        );
    }
    coil(&mut b.plain, stands[7].at(1.25, 0.36, 0.), 0.24, 487);
    for (i, a) in [-0.8, 0., 0.75].into_iter().enumerate() {
        let at = stands[8].at(a, 0., 0.08 * chance(491, i));
        basket(b, at, [0.36, 0.5], i != 1, 492 + i);
    }
    let boxes = [
        [-0.5, 0., -0.3, 0.9, 0.62, 0.7],
        [0.5, 0., -0.28, 0.85, 0.55, 0.7],
        [-0.45, 0., 0.42, 0.85, 0.5, 0.62],
        [-0.42, 0.62, -0.28, 0.75, 0.5, 0.6],
    ];
    for (i, [a, low, c, long, tall, wide]) in boxes.into_iter().enumerate() {
        crate_box(b, &stands[9], [a, low, c], [long, tall, wide], 511 + 7 * i);
    }
    coil(&mut b.plain, stands[9].at(0.5, 0.55, -0.28), 0.3, 541);
    for i in 0..9 {
        let turn = TAU * (i as f32 + 0.3 * chance(543, i)) / 9.;
        let (sin, cos) = turn.sin_cos();
        let tall = 4.3 + 0.7 * chance(544, i);
        let foot = stands[10].at(0.72 * cos, 0., 0.72 * sin);
        let head = stands[10].at(-0.16 * cos, tall, -0.16 * sin);
        b.wood
            .brush(GREY.map(|c| c * (0.66 + 0.14 * chance(545, i))));
        limb(&mut b.wood, foot, head, [0.052, 0.032]);
    }
    hank(
        &mut b.plain,
        stands[10].at(0.42, 2.0, 0.42),
        stands[10].long,
        0.24,
        547,
    );
    // What stands on the gallery.
    let deck = Stand {
        foot: at(1.25, DECK_Y, 25.2),
        long: ways()[0],
        wide: -ways()[1],
    };
    bale(b, &deck, [0., 0., 0.], [0.95, 0.6, 0.8], 501);
    bale(b, &deck, [1.05, 0., 0.05], [0.95, 0.56, 0.8], 502);
    crate_box(b, &deck, [2.0, 0., 0.], [0.7, 0.7, 0.7], 503);
}
