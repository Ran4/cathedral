//! The Alder Moorings: the gatehouse over the lane from the Slip, the loading gallery along the
//! first warehouse, the loft that leans out of the fourth, and the goods between them.
//!
//! Places are counted from the corner of the first warehouse where the lane comes in: `s`
//! along its wall into the yard and `v` out from it. Heights here are over its floor.

use super::{
    goods::goods,
    walls::{LOFTS, gabled, grain, warehouses},
    works::*,
};
use crate::city::{
    cathedral::carve::{Carving, Span, Wall, below, beside, footed, limb, panel, split},
    ilvane::stone::{self, Slope, beam, chance, shade, voussoirs},
    maren::shape::{Courses, laid, strips},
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

/// From there a narrower gallery goes on along the wall on knees, and climbs to the height of
/// the lofts: its ends, how far out it reaches, and where it climbs, past the loft over it.
pub(super) const TURN: Span = [28.1, 51.35];
pub(super) const TURN_V: Span = [-0.05, 1.75];
const CLIMB: Span = [38.3, 45.];
/// It turns the corner before the loft, on two posts: from where to where across the front of
/// that and out from the wall, and where the posts stand.
pub(super) const CORNER_U: Span = [-3.1, 4.25];
pub(super) const CORNER_D: Span = [1.45, 3.1];
/// How much of that front the gallery comes in through.
pub(super) const CORNER_WAY: f32 = 1.6;
pub(super) const CORNER_POSTS: [Span; 2] = [[-0.6, 2.95], [2.2, 2.95]];

/// Two masts at the edge of the upper ground, and two before the second warehouse, for the
/// sails. Then how high they are.
pub(super) const MASTS: [[f32; 2]; 4] = [
    [-277.72, -302.59],
    [-277.88, -297.99],
    [-271.2, -300.9],
    [-265.9, -300.6],
];
pub(super) const MAST_TOP: [f32; 4] = [5.75, 5.8, 6.1, 6.1];

/// How high things are in one of the two cities: the floors of the first, the second and the
/// fourth warehouse.
#[derive(Clone, Copy)]
pub(super) struct Floors {
    pub(super) first: f32,
    pub(super) second: f32,
    pub(super) fourth: f32,
}

impl Floors {
    /// The floor of the gallery at a place along the first warehouse. The lofts of the fourth
    /// are higher up where the city climbs.
    pub(super) fn deck(&self, s: f32) -> f32 {
        let share = ((s - CLIMB[0]) / (CLIMB[1] - CLIMB[0])).clamp(0., 1.);
        DECK_Y + (self.fourth - self.first) * share
    }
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
    turn(b, floors, ground);
    hoist(b);
    aloft(b, floors, ground);
    warehouses(b, floors);
    for (i, spec) in LOFTS.iter().enumerate() {
        let first = lengths(b);
        gabled(b, spec, grain(i));
        // The last hangs on the first warehouse, and the others on the fourth.
        if i < 2 {
            raise(b, first, floors.fourth - floors.first);
        }
    }
    goods(b, ground);
}

/// How much there is of everything, so that what comes after can be moved.
fn lengths(b: &mut Works) -> [usize; 9] {
    b.batches().map(|m| m.mesh.positions.len())
}

fn raise(b: &mut Works, first: [usize; 9], lift: f32) {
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
            voussoirs(m, w, curve, RING, [-0.3, 0.06], 0.36, 81 + 3 * k + i);
        }
    }
    // Under the arches: the vault, and the sides of the pier.
    // It begins behind the stones of the two faces.
    let vault = [GATE[0] + 0.29, GATE[1] - 0.29];
    let deep = vault[1] - vault[0];
    for (i, curve) in curves.iter().enumerate() {
        let m = &mut b.stone;
        m.brush([0.74, 0.72, 0.68]);
        let mut run = 0.;
        for pair in curve.windows(2) {
            let (a, z) = (pair[0], pair[1]);
            let next = run + a.distance(z);
            let middle = vec2(ARCHES[i][0], ARCHES[i][2]);
            let corners = [(a, 0), (z, 0), (z, 1), (a, 1)];
            let points = corners.map(|(p, k)| at(p.x, p.y, vault[k]));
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
        shingled(b, SHINGLES, &slope, 143 + 40 * k);
        let m = &mut b.wood;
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
pub(super) fn pulley(b: &mut Works, at: Vec3, axis: Vec3) {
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
pub(super) fn hank(m: &mut Carving, at: Vec3, along: Vec3, r: f32, seed: usize) {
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

/// The gallery that goes on to the lofts: boards and a rail along the wall, and round the
/// corner before the great loft.
fn turn(b: &mut Works, floors: Floors, ground: &dyn Fn(Vec2) -> f32) {
    let [way, out] = ways();
    let [v0, v1] = TURN_V;
    let y = |s: f32| floors.deck(s);
    let m = &mut b.wood;
    let mut from = TURN[0];
    let stops = [CLIMB[0], (CLIMB[0] + CLIMB[1]) / 2., CLIMB[1], TURN[1]];
    for (i, to) in stops.into_iter().enumerate() {
        for (k, [a, z]) in split(TURN_V, 0.27).into_iter().enumerate() {
            let tone = 0.62 * (1. + 0.2 * chance(901 + i, k));
            m.shift = vec2(0.31 * k as f32, 0.4 * i as f32);
            let corners = [
                (a + 0.005, from),
                (z - 0.005, from),
                (z - 0.005, to),
                (a + 0.005, to),
            ];
            let uv = corners.map(|(v, s)| vec2(v, s));
            m.brush(GREY.map(|c| c * tone));
            m.face(corners.map(|(v, s)| at(v, y(s), s)), Vec3::Y, uv);
            m.brush(GREY.map(|c| c * tone * 0.7));
            m.face(corners.map(|(v, s)| at(v, y(s) - 0.05, s)), Vec3::NEG_Y, uv);
        }
        m.shift = Vec2::ZERO;
        m.brush(TARRED);
        beam(
            m,
            [
                at(v1 - 0.12, y(from) - 0.36, from),
                at(v1 - 0.12, y(to) - 0.36, to),
            ],
            [0.1, 0.12],
            out,
            903 + i,
        );
        m.brush(GREY.map(|c| c * 0.62));
        for (k, up) in [0.5, 1.].into_iter().enumerate() {
            let ends = [
                at(v1 - 0.08, y(from) + up, from),
                at(v1 - 0.08, y(to) + up, to),
            ];
            beam(m, ends, [0.035, 0.055], out, 907 + i + 4 * k);
        }
        from = to;
    }
    for (k, [a, z]) in split(TURN, 0.78).into_iter().enumerate() {
        let s = (a + z) / 2.;
        m.brush(TARRED.map(|c| c * (1. + 0.2 * chance(911, k))));
        let ends = [at(v0, y(s) - 0.15, s), at(v1 + 0.12, y(s) - 0.15, s)];
        beam(m, ends, [0.065, 0.09], Vec3::Y, 912 + k);
        if k % 2 == 0 {
            m.brush(GREY.map(|c| c * 0.6));
            beam(
                m,
                [at(v1 - 0.08, y(s) - 0.1, s), at(v1 - 0.08, y(s) + 1.04, s)],
                [0.05, 0.05],
                out,
                913,
            );
        }
        // Every third joist has a knee under it.
        if k % 3 == 1 {
            m.brush(TARRED);
            beam(
                m,
                [at(0.07, y(s) - 1.7, s), at(0.07, y(s) - 0.2, s)],
                [0.08, 0.08],
                out,
                914 + k,
            );
            beam(
                m,
                [at(0.1, y(s) - 1.45, s), at(v1 - 0.2, y(s) - 0.32, s)],
                [0.08, 0.1],
                way,
                915 + k,
            );
        }
    }
    // The step in the rail where the broad gallery ends.
    m.brush(GREY.map(|c| c * 0.6));
    for up in [0.42, 0.98] {
        let ends = [
            at(v1 - 0.08, DECK_Y + up, DECK[1]),
            at(POST_V, DECK_Y + up, DECK[1] - 0.5),
        ];
        beam(m, ends, [0.035, 0.055], way, 921);
    }
    // Round the corner.
    let w = &LOFTS[0].wall();
    let floor = y(TURN[1]);
    let [u0, u1] = CORNER_U;
    let [d0, d1] = CORNER_D;
    for (k, [a, z]) in split(CORNER_D, 0.27).into_iter().enumerate() {
        let tone = 0.62 * (1. + 0.2 * chance(923, k));
        m.shift = vec2(0.31 * k as f32, 0.7);
        let corners = [
            (u0, a + 0.005),
            (u1, a + 0.005),
            (u1, z - 0.005),
            (u0, z - 0.005),
        ];
        let uv = corners.map(|(u, d)| vec2(d, u));
        m.brush(GREY.map(|c| c * tone));
        m.face(corners.map(|(u, d)| w.at(u, floor + 0.01, d)), Vec3::Y, uv);
        m.brush(GREY.map(|c| c * tone * 0.7));
        m.face(
            corners.map(|(u, d)| w.at(u, floor - 0.06, d)),
            Vec3::NEG_Y,
            uv,
        );
    }
    m.shift = Vec2::ZERO;
    for (k, [a, z]) in split(CORNER_U, 0.75).into_iter().enumerate() {
        m.brush(TARRED);
        let u = (a + z) / 2.;
        let ends = [
            w.at(u, floor - 0.15, d0 - 0.1),
            w.at(u, floor - 0.15, d1 + 0.12),
        ];
        beam(m, ends, [0.065, 0.09], Vec3::Y, 925 + k);
    }
    m.brush(TARRED);
    let front = d1 - 0.15;
    beam(
        m,
        [w.at(u0, floor - 0.36, front), w.at(u1, floor - 0.36, front)],
        [0.12, 0.12],
        w.out,
        931,
    );
    m.brush(GREY.map(|c| c * 0.6));
    let open = u1 - CORNER_WAY;
    for up in [0.5, 1.] {
        // The way in from the wall of the first warehouse stays open.
        beam(
            m,
            [
                w.at(u0, floor + up, d1 - 0.08),
                w.at(open, floor + up, d1 - 0.08),
            ],
            [0.055, 0.035],
            w.out,
            932,
        );
        beam(
            m,
            [
                w.at(u0 + 0.05, floor + up, d0),
                w.at(u0 + 0.05, floor + up, d1 - 0.08),
            ],
            [0.035, 0.055],
            w.along,
            933,
        );
    }
    let posts = split([u0 + 0.05, open], 1.2);
    for a in posts.into_iter().map(|[a, _]| a).chain([open]) {
        beam(
            m,
            [
                w.at(a, floor - 0.1, d1 - 0.08),
                w.at(a, floor + 1.04, d1 - 0.08),
            ],
            [0.05, 0.05],
            w.out,
            934,
        );
    }
    for (k, [u, d]) in CORNER_POSTS.into_iter().enumerate() {
        m.brush(if k == 0 {
            OAK.map(|c| c * 0.75)
        } else {
            TARRED
        });
        let foot = ground(w.at(u, 0., d).xz());
        beam(
            m,
            [w.at(u, foot - 0.3, d), w.at(u, floor - 0.45, d)],
            [0.13, 0.13],
            w.out,
            935 + k,
        );
        for side in [-1_f32, 1.] {
            let ends = [
                w.at(u + side * 0.1, floor - 1.3, d),
                w.at(u + side * 0.95, floor - 0.44, d),
            ];
            beam(m, ends, [0.075, 0.08], w.out, 937 + k);
        }
        hank(
            &mut b.plain,
            w.at(u, foot + 2.3, d + 0.2),
            w.along,
            0.25,
            939 + k,
        );
    }
    // The door of the loft.
    let face = &Wall::new(w.at(0., floor, d0 + 0.02), w.out);
    let leaf = [-2.0, -0.95];
    m.brush(GREY.map(|c| c * 0.5));
    boarded(m, face, [leaf, [0., 1.9]], 0., WHOLE, 941);
    m.brush(TARRED);
    for u in leaf {
        beam(
            m,
            [face.at(u, 0., 0.02), face.at(u, 1.95, 0.02)],
            [0.07, 0.06],
            face.out,
            942,
        );
    }
    beam(
        m,
        [
            face.at(leaf[0] - 0.1, 1.97, 0.02),
            face.at(leaf[1] + 0.1, 1.97, 0.02),
        ],
        [0.07, 0.07],
        face.out,
        943,
    );
}

/// What hangs over the yard: a sail over the lane and one before the second warehouse, ropes
/// from wall to wall, and on them blocks, hanks and old canvas.
fn aloft(b: &mut Works, floors: Floors, ground: &dyn Fn(Vec2) -> f32) {
    let [way, out] = ways();
    let up = floors.fourth - floors.first;
    let heads = [0, 1, 2, 3].map(|i| vec3(MASTS[i][0], MAST_TOP[i], MASTS[i][1]));
    for (i, head) in heads.into_iter().enumerate() {
        b.wood.brush(GREY.map(|c| c * (0.6 + 0.1 * chance(951, i))));
        let foot = head.with_y(ground(head.xz()) - 0.4);
        limb(&mut b.wood, foot, head + Vec3::Y * 0.3, [0.085, 0.06]);
        hank(
            &mut b.plain,
            head - Vec3::Y * 1.6 + out * 0.09,
            way,
            0.2,
            953 + i,
        );
    }
    let tall = [
        at(POST_V + 0.1, TALL - 0.25, 13.2),
        at(POST_V + 0.1, TALL - 0.2, 19.9),
    ];
    b.cloth.brush([0.82, 0.94, 1.42]);
    sail(
        &mut b.cloth,
        [tall, [heads[0], heads[1]]],
        [0.1, 4.4],
        0.34,
        957,
    );
    let eave = [vec3(-271.2, 7.7, -305.25), vec3(-265.7, 7.7, -305.05)];
    b.cloth.brush([0.70, 0.84, 1.34]);
    sail(
        &mut b.cloth,
        [eave, [heads[2], heads[3]]],
        [0.1, 5.1],
        0.42,
        961,
    );
    let ropes = [
        ([at(0., 9.3, 17.), vec3(-268.2, 9.3, -305.3)], 0.7),
        ([at(0., 9.4, 22.5), vec3(-262.4, 9.5, -305.1)], 1.0),
        ([at(0., 9.2, 29.6), vec3(-257.3, 9.0, -279.)], 1.3),
        (
            [at(POST_V, TALL - 0.1, 23.8), vec3(-268.8, 8.6 + up, -263.5)],
            1.1,
        ),
        ([at(1.1, 8.9, 34.), vec3(-265.9, 8.8 + up, -263.42)], 0.8),
        ([heads[1], vec3(-257.1, 8.2, -284.)], 0.9),
    ];
    for (i, (ends, sag)) in ropes.into_iter().enumerate() {
        rope(&mut b.plain, ends, sag, 0.017);
        let place =
            |share: f32| ends[0].lerp(ends[1], share) - Vec3::Y * (4. * sag * share * (1. - share));
        let along = (ends[1] - ends[0]).with_y(0.).normalize();
        // A block with its fall on most of them, and canvas that hangs to dry on the others.
        if i % 3 != 2 {
            let top = place(0.36 + 0.06 * chance(963, i)) - Vec3::Y * 0.3;
            pulley(b, top, along);
            let fall = top - Vec3::Y * (1.5 + 0.4 * chance(964, i));
            rope(&mut b.plain, [top - Vec3::Y * 0.15, fall], 0., 0.014);
            hank(&mut b.plain, fall + Vec3::Y * 0.08, along, 0.17, 965 + i);
        }
        if i % 2 == 0 {
            // The wind is in it, and one corner has come loose.
            let share = 0.52 + 0.05 * chance(967, i);
            let high = [place(share), place(share + 0.075)];
            let blown = along.cross(Vec3::Y) * (0.5 + 0.2 * chance(968, i));
            let drop = Vec3::Y * (1.25 + 0.3 * chance(970, i)) - blown;
            let low = [high[0] - drop, high[1] - drop * 0.72 + along * 0.18];
            b.cloth.brush([0.66, 0.78, 1.26]);
            sail(&mut b.cloth, [high, low], [0.3, 1.1], 0.22, 969 + i);
        }
    }
}
