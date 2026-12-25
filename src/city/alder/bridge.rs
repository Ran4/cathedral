//! The Eel Bridge: a low covered gallery of tarred oak over the fish-market lane, from the
//! upper floor of the warehouse to a pier with an outside stair. Old sails on booms keep the
//! rain off those who stand under it.
//!
//! Places on it are counted from the warehouse: `s` along the bridge, `x` across it towards
//! the Green, and heights from the street.

use super::works::*;
use crate::city::{
    cathedral::carve::{Span, Wall, beside, shelf},
    ilvane::stone::{Slope, beam, chance, shade},
    maren::{
        shape::{Courses, laid},
        worn::flaked,
    },
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::PI;

/// Where the middle of the bridge meets the wall of the warehouse, in the plan.
pub(super) const PLACE: Vec2 = vec2(-248.5, -256.8);
/// How far it goes from there, and half its breadth.
pub(super) const LONG: f32 = 14.7;
pub(super) const HALF: f32 = 2.2;
/// It runs a little way into the wall, which stands askew.
pub(super) const ROOT: f32 = -0.45;
/// The walking floor, the rail, the plate under the roof, and the ridge.
pub(super) const FLOOR: f32 = 4.25;
pub(super) const RAIL: f32 = 5.32;
pub(super) const PLATE: f32 = 6.62;
pub(super) const RIDGE: f32 = 8.3;
pub(super) const OVER: f32 = 0.62;
/// The sill that the posts stand on: its top, and how far it stands out from the boards.
/// The rod is lashed to it.
const SILL: Span = [4.08, 4.36];
pub(super) const SILL_OUT: f32 = 0.13;
/// The posts of both sides. The rod leans on the fifth.
pub(super) const POSTS: [f32; 7] = [0.1, 2.45, 4.85, 7.25, 9.64, 12.1, 14.55];
/// The pier under the outer end: its middle, and half its side.
const PIER_S: f32 = 14.1;
const PIER_HALF: f32 = 0.625;
/// The landing beyond the end, and the stair down from it: where it lies across the bridge,
/// where it begins and ends along it, and how many steps it has.
pub(super) const LANDING: Span = [14.7, 16.];
pub(super) const STAIR_X: Span = [-2.1, -0.75];
pub(super) const STAIR: Span = [16., 21.6];
pub(super) const STEPS: usize = 20;
/// The booms that carry the sails, how far they reach from the middle, and how high.
const BOOMS: [f32; 3] = [0.5, 3.5, 6.5];
pub(super) const REACH: f32 = 6.;
const BOOM_Y: Span = [3.86, 3.62];
/// Where the fishing rod is lashed to the sill, by the fifth post.
pub(super) const ROD: Vec3 = vec3(PLACE.x + HALF, 4.34, PLACE.y + 9.64);
/// Baskets by the pier and under the stair: across, along, half as wide and as tall.
pub(super) const BASKETS: [[f32; 4]; 5] = [
    [-1.55, 16.75, 0.36, 0.5],
    [-1.2, 17.5, 0.33, 0.62],
    [-1.75, 18.2, 0.3, 0.4],
    [-1.15, 13.0, 0.34, 0.55],
    [-1.2, 12.25, 0.3, 0.42],
];
/// The lantern on the side to the Green, on an iron arm: across, up to its ring, and along.
pub(super) const LANTERN: [f32; 3] = [2.6, 3.74, 8.3];

/// What fills the frame between two posts.
#[derive(Clone, Copy)]
struct Bay {
    /// Boards or daub all the way up to the plate, or a breast of boards with nothing over it.
    closed: bool,
    /// Daub under the rail. Over it one half is boarded and the other open.
    daub: bool,
    /// A brace that goes right across the bay.
    brace: bool,
    /// A window in the boards, [from, low, to, high], counted from the post before it.
    hole: [f32; 4],
}

const OPEN: Bay = Bay {
    closed: false,
    daub: false,
    brace: false,
    hole: WHOLE,
};
const BOARDS: Bay = Bay {
    closed: true,
    ..OPEN
};
const DAUBED: Bay = Bay {
    daub: true,
    ..BOARDS
};

/// The side to the Green, and the side to the yard of the Moorings.
const SIDES: [(f32, [Bay; 6]); 2] = [
    (
        1.,
        [
            Bay {
                brace: true,
                ..DAUBED
            },
            DAUBED,
            Bay {
                hole: [1.2, 5.25, 1.85, 6.1],
                ..BOARDS
            },
            Bay {
                hole: [0.45, 5.3, 1.05, 6.15],
                ..BOARDS
            },
            OPEN,
            OPEN,
        ],
    ),
    (
        -1.,
        [
            BOARDS,
            OPEN,
            OPEN,
            Bay {
                hole: [0.5, 5.3, 1.7, 6.3],
                ..BOARDS
            },
            OPEN,
            OPEN,
        ],
    ),
];

/// The bays of a side that one cannot look or climb out of: from where to where.
pub(super) fn walled(side: f32) -> Vec<Span> {
    let bays = if side > 0. { SIDES[0].1 } else { SIDES[1].1 };
    let shut = |i: &usize| bays[*i].closed;
    (0..6)
        .filter(shut)
        .map(|i| [POSTS[i], POSTS[i + 1]])
        .collect()
}

/// A place on the bridge, in the plan of the city.
pub(super) fn at(x: f32, y: f32, s: f32) -> Vec3 {
    vec3(PLACE.x + x, y, PLACE.y + s)
}

/// One of its long sides as a wall. A place on it is `-side` times `s`.
pub(super) fn flank(side: f32) -> Wall {
    Wall::new(at(side * HALF, 0., 0.), Vec3::X * side)
}

pub(super) fn build(b: &mut Works) {
    floor(b);
    for (side, bays) in SIDES {
        frame(b, side, &bays);
    }
    ends(b);
    roof(b);
    pier(b);
    stair(b);
    sails(b);
    let [x, y, s] = LANTERN;
    cage(&mut b.iron, at(x, 3.98, s), at(x, y, s));
    let arm = [at(HALF - 0.1, 3.99, s), at(x + 0.07, 3.99, s)];
    beam(&mut b.iron, arm, [0.022, 0.022], Vec3::Y, 1);
    let stay = [at(HALF - 0.02, 3.62, s), at(x - 0.12, 3.97, s)];
    beam(&mut b.iron, stay, [0.016, 0.016], Vec3::Z, 1);
    wares(b);
}

/// Three girders, the joists that stick out over them, and the planks one walks on.
fn floor(b: &mut Works) {
    let m = &mut b.wood;
    for (i, x) in [-HALF + 0.16, 0., HALF - 0.16].into_iter().enumerate() {
        // No oak was ever as long as this. The two halves meet over a strut, and one of them
        // is much younger than the rest.
        let meet = 7.6 + 1.3 * chance(3, i);
        let y = 3.72;
        for (k, [a, z]) in [[ROOT, meet], [meet, LONG]].into_iter().enumerate() {
            m.brush(if i == 2 && k == 1 { OAK } else { TARRED });
            let sink = if k == 0 { [0., -0.03] } else { [-0.03, 0.] };
            let ends = [at(x, y + sink[0], a), at(x, y + sink[1], z)];
            beam(m, ends, [0.17, 0.18], Vec3::Y, 11 + 2 * i + k);
        }
    }
    let n = 23;
    for i in 0..n {
        let s = 0.25 + (LONG - 0.5) * i as f32 / (n - 1) as f32;
        let out = HALF + 0.2 + 0.05 * chance(21, i);
        m.brush(TARRED.map(|c| c * (1. + 0.2 * chance(22, i))));
        let ends = [at(-out, 3.98, s), at(out, 3.98, s)];
        beam(m, ends, [0.075, 0.09], Vec3::Z, 23 + i);
    }
    let mut s = ROOT;
    let mut i = 0;
    while s < LONG - 0.05 {
        let z = (s + 0.27 + 0.05 * chance(41, i)).min(LONG);
        let tone = 1. + 0.18 * chance(42, i);
        m.brush(GREY.map(|c| c * 0.62 * tone));
        m.shift = vec2(0.29 * i as f32, 0.17 * i as f32);
        let corners = [
            (-HALF, s + 0.006),
            (HALF, s + 0.006),
            (HALF, z - 0.006),
            (-HALF, z - 0.006),
        ];
        let uv = corners.map(|(x, s)| vec2(s, x));
        m.face(corners.map(|(x, s)| at(x, FLOOR, s)), Vec3::Y, uv);
        m.brush(TARRED.map(|c| c * 0.7 * tone));
        m.face(
            corners.map(|(x, s)| at(x, FLOOR - 0.17, s)),
            Vec3::NEG_Y,
            uv,
        );
        s = z;
        i += 1;
    }
    m.shift = Vec2::ZERO;
}

/// One long side: sill, posts, rail and plate, and what stands between the posts.
fn frame(b: &mut Works, side: f32, bays: &[Bay; 6]) {
    let w = &flank(side);
    let u = |s: f32| -side * s;
    let seed = if side > 0. { 51 } else { 91 };
    let m = &mut b.wood;
    for (k, [a, z]) in [[ROOT, 7.4], [7.4, LONG]].into_iter().enumerate() {
        m.brush(if side > 0. && k == 0 {
            OAK.map(|c| c * 0.8)
        } else {
            TARRED
        });
        let mid = (SILL[0] + SILL[1]) / 2.;
        let half = (SILL[1] - SILL[0]) / 2.;
        let ends = [
            w.at(u(a), mid, SILL_OUT - 0.12),
            w.at(u(z), mid, SILL_OUT - 0.12),
        ];
        beam(m, ends, [half, 0.12], w.out, seed + k);
        m.brush(TARRED);
        let ends = [w.at(u(a), PLATE, 0.), w.at(u(z), PLATE, 0.)];
        beam(m, ends, [0.12, 0.12], w.out, seed + 3 + k);
        m.brush(TARRED.map(|c| c * 1.15));
        let ends = [w.at(u(a), RAIL - 0.07, 0.), w.at(u(z), RAIL - 0.07, 0.)];
        beam(m, ends, [0.075, 0.1], w.out, seed + 5 + k);
    }
    for (i, s) in POSTS.into_iter().enumerate() {
        m.brush(if i % 3 == 1 {
            OAK.map(|c| c * 0.85)
        } else {
            TARRED
        });
        let ends = [
            w.at(u(s), SILL[1] - 0.02, 0.01),
            w.at(u(s), PLATE - 0.08, 0.01),
        ];
        beam(m, ends, [0.105, 0.11], w.out, seed + 9 + i);
        // A knee up to the plate on one side of it.
        if i > 0 && i < 6 {
            let way = if i % 2 == 0 { 0.62 } else { -0.62 };
            let ends = [w.at(u(s), 5.95, 0.02), w.at(u(s + way), PLATE - 0.08, 0.02)];
            beam(m, ends, [0.065, 0.07], w.out, seed + 17 + i);
        }
    }
    for (i, bay) in bays.iter().enumerate() {
        let run = [POSTS[i] + 0.1, POSTS[i + 1] - 0.1];
        let across = beside(0., -side, run);
        let d = -0.035;
        let m = &mut b.wood;
        let tone = 0.95 + 0.22 * chance(seed + 23, i);
        m.brush(GREY.map(|c| c * 0.66 * tone));
        if bay.daub {
            daub(b, side, run, bay.brace, seed + 47 + i);
            continue;
        }
        let top = if bay.closed { PLATE } else { RAIL };
        let [from, low, to, high] = bay.hole;
        let window = beside(0., -side, [run[0] + from, run[0] + to]);
        let hole = [window[0], low, window[1], high];
        let area = [across, [SILL[1], top - 0.1]];
        gappy(m, w, area, d, hole, seed + 31 + i);
        if to > from {
            m.brush(TARRED);
            for y in [low, high] {
                let ends = [w.at(window[0] - 0.12, y, 0.), w.at(window[1] + 0.12, y, 0.)];
                beam(m, ends, [0.04, 0.05], w.out, seed + 41 + i);
            }
        }
        // Lime that somebody once put on the breast, and that has nearly all come off.
        let face = Wall::new(w.at(0., 0., d + 0.014), w.out);
        let breast = [SILL[1] + 0.04, RAIL - 0.13];
        let inside = |p: Vec2| {
            let along = across[0] < p.x && p.x < across[1];
            along && breast[0] < p.y && p.y < breast[1]
        };
        b.lime.brush(DAUB.map(|c| c * 0.56));
        // One broad scab of it to a bay, which the sill or the rail cuts off.
        if chance(seed + 69, i) > -0.55 {
            let spot = 0.5 + 0.34 * chance(seed + 61, i);
            let u = across[0] + (across[1] - across[0]) * spot;
            let y = breast[0] + 0.36 + 0.34 * chance(seed + 63, i);
            let wide = 0.50 + 0.22 * chance(seed + 65, i);
            let patch = [u, y, wide, 0.40];
            flaked(&mut b.lime, &face, patch, inside, seed + 67 + i);
        }
    }
}

/// Daub between studs below the rail. Over it one half is boarded and the other open.
fn daub(b: &mut Works, side: f32, run: Span, brace: bool, seed: usize) {
    let w = &flank(side);
    let span = |a: f32, z: f32| beside(0., -side, [a, z]);
    let middle = (run[0] + run[1]) / 2.;
    b.lime.brush(DAUB.map(|c| c * 0.80));
    for (i, [a, z]) in [[run[0], middle - 0.07], [middle + 0.07, run[1]]]
        .into_iter()
        .enumerate()
    {
        let u = span(a, z);
        let y = [SILL[1], RAIL - 0.12];
        let corners = [
            vec2(u[0], y[0]),
            vec2(u[1], y[0]),
            vec2(u[1], y[1]),
            vec2(u[0], y[1]),
        ];
        for (way, d) in [(1., -0.06), (-1., -0.1)] {
            let points = corners.map(|p| w.at(p.x, p.y, d));
            b.lime.face(points, w.out * way, corners);
        }
        let half = [(u[1] - u[0]) * 0.52, (y[1] - y[0]) * 0.52];
        let patch = [(u[0] + u[1]) / 2., (y[0] + y[1]) / 2., half[0], half[1]];
        let inside = |p: Vec2| u[0] < p.x && p.x < u[1] && y[0] < p.y && p.y < y[1];
        // A later coat, which has begun to fall off the first.
        let face = Wall::new(w.at(0., 0., -0.058), w.out);
        b.lime.brush(DAUB);
        flaked(&mut b.lime, &face, patch, inside, seed + i);
        b.lime.brush(DAUB.map(|c| c * 0.80));
    }
    let m = &mut b.wood;
    m.brush(TARRED);
    let u = -side * middle;
    beam(
        m,
        [w.at(u, SILL[1], 0.), w.at(u, RAIL - 0.1, 0.)],
        [0.07, 0.07],
        w.out,
        seed,
    );
    m.brush(GREY.map(|c| c * 0.6));
    let shut = span(middle + 0.25, run[1]);
    boarded(m, w, [shut, [RAIL, PLATE - 0.1]], -0.035, WHOLE, seed + 3);
    m.brush(TARRED.map(|c| c * 1.2));
    if brace {
        let ends = [
            w.at(-side * (run[0] + 0.1), PLATE - 0.15, 0.075),
            w.at(-side * (run[1] - 0.05), SILL[1] + 0.1, 0.075),
        ];
        beam(m, ends, [0.1, 0.055], w.out, seed + 5);
    }
}

/// The outer end over the stair: a door with nothing in it, and boards in the gable. The
/// inner end is the wall of the warehouse.
fn ends(b: &mut Works) {
    let w = &Wall::new(at(0., 0., LONG), Vec3::Z);
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.62));
    // Along Z the wall counts the same way as `x`.
    boarded(
        m,
        w,
        [[-HALF, STAIR_X[0]], [SILL[1], PLATE]],
        -0.03,
        WHOLE,
        131,
    );
    boarded(
        m,
        w,
        [[STAIR_X[1] + 0.1, HALF], [SILL[1], PLATE]],
        -0.03,
        [0.3, 5.3, 1.3, 6.15],
        132,
    );
    m.brush(TARRED);
    for x in [STAIR_X[0] - 0.02, STAIR_X[1] + 0.04] {
        beam(
            m,
            [w.at(x, FLOOR, 0.), w.at(x, PLATE, 0.)],
            [0.08, 0.08],
            w.out,
            133,
        );
    }
    beam(
        m,
        [w.at(-HALF, PLATE, 0.), w.at(HALF, PLATE, 0.)],
        [0.11, 0.1],
        w.out,
        134,
    );
    beam(
        m,
        [
            w.at(-HALF, SILL[1] - 0.14, 0.),
            w.at(HALF, SILL[1] - 0.14, 0.),
        ],
        [0.13, 0.11],
        w.out,
        135,
    );
    // The gable, board by board up to the shingles.
    let top = |x: f32| {
        let under = RIDGE - 0.1 - (RIDGE - PLATE) / (HALF + 0.12) * x.abs();
        under.max(PLATE + 0.02)
    };
    let mut x = -HALF;
    let mut i = 0;
    while x < HALF - 0.05 {
        let z = (x + 0.23).min(HALF);
        m.brush(GREY.map(|c| c * 0.62 * (1. + 0.22 * chance(136, i))));
        m.shift = vec2(0.19 * i as f32, 0.);
        let corners = [
            vec2(x + 0.005, PLATE),
            vec2(z - 0.005, PLATE),
            vec2(z - 0.005, top(z)),
            vec2(x + 0.005, top(x)),
        ];
        for (way, d) in [(1., 0.), (-1., -0.03)] {
            m.face(corners.map(|p| w.at(p.x, p.y, d)), w.out * way, corners);
        }
        x = z;
        i += 1;
    }
    m.shift = Vec2::ZERO;
}

/// Shingles on rafters, over both sides and a little way out over the landing.
fn roof(b: &mut Works) {
    let run = [ROOT, LONG + 0.75];
    let over = HALF + OVER;
    let line = |x: f32| RIDGE - (RIDGE - PLATE - 0.1) / HALF * x.abs();
    let m = &mut b.wood;
    m.brush(TARRED);
    let n = 17;
    for side in [-1_f32, 1.] {
        for i in 0..n {
            let s = 0.1 + (LONG + 0.4) * i as f32 / (n - 1) as f32;
            let ends = [
                at(side * (over - 0.05), line(over - 0.05) - 0.11, s),
                at(0., RIDGE - 0.11, s),
            ];
            beam(m, ends, [0.05, 0.065], Vec3::Z, 141 + i);
        }
    }
    for (i, side) in [-1_f32, 1.].into_iter().enumerate() {
        let slope = Slope {
            eaves: run.map(|s| at(side * over, line(over), s)),
            ridge: run.map(|s| at(0., RIDGE, s)),
            sag: 0.15,
            seed: 151 + i,
        };
        shingled(b, SHINGLES, &slope, 153 + 40 * i);
        // The board that hides their feet.
        let m = &mut b.wood;
        m.brush(TARRED);
        for (k, [a, z]) in [[run[0], 7.2], [7.2, run[1]]].into_iter().enumerate() {
            let y = line(over) - 0.09;
            let sink = |s: f32| 0.1 * (PI * (s - run[0]) / (run[1] - run[0])).sin();
            let ends = [
                at(side * over, y - sink(a), a),
                at(side * over, y - sink(z), z),
            ];
            beam(m, ends, [0.07, 0.02], Vec3::X * side, 155 + k);
        }
        let edge = [
            at(side * over, line(over) + 0.01, run[1]),
            at(0., RIDGE + 0.01, run[1]),
        ];
        beam(m, edge, [0.09, 0.022], Vec3::Z, 157 + i);
    }
    // Two boards along the ridge.
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.7));
    for side in [-1_f32, 1.] {
        for (k, [a, z]) in [[run[0], 4.], [4., 9.5], [9.5, run[1]]]
            .into_iter()
            .enumerate()
        {
            let sink = |s: f32| 0.15 * (PI * (s - run[0]) / (run[1] - run[0])).sin();
            let place = |s: f32, x: f32, y: f32| at(side * x, RIDGE + y - sink(s), s);
            let points = [
                place(a, 0., 0.07),
                place(z, 0., 0.07),
                place(z, 0.2, -0.06),
                place(a, 0.2, -0.06),
            ];
            let uv = [vec2(0., a), vec2(0., z), vec2(0.24, z), vec2(0.24, a)];
            m.shift = vec2(0.3 * k as f32, 0.);
            m.face(points, Vec3::Y + Vec3::X * side, uv);
        }
    }
    m.shift = Vec2::ZERO;
}

/// The pier of worn blocks, the bolster on it, and the struts that shorten the leap.
fn pier(b: &mut Works) {
    const TOP: f32 = 3.12;
    let middle = at(0., 0., PIER_S);
    for (i, out) in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z]
        .into_iter()
        .enumerate()
    {
        let w = &Wall::new(middle + out * PIER_HALF, out);
        let u = [-PIER_HALF, PIER_HALF];
        let m = &mut b.rubble;
        m.brush([0.8, 0.79, 0.76]);
        let corners = [
            vec2(u[0], -0.6),
            vec2(u[1], -0.6),
            vec2(u[1], TOP),
            vec2(u[0], TOP),
        ];
        m.shift = vec2(0.3 * i as f32, 0.1);
        m.flat(w, corners, 0.);
        m.shift = Vec2::ZERO;
        let m = &mut b.stone;
        m.brush([1.28, 1.28, 1.32]);
        let first = m.mesh.positions.len();
        let how = Courses {
            size: 0.8,
            rows: 61,
            seed: 63 + 7 * i,
        };
        laid(m, w, [u, [-0.3, TOP - 0.28]], &[], |_| 99., how);
        shade(m, w, first, |p| 0.62 + 0.38 * (p.y / 1.2).clamp(0., 1.));
        // The cap stone, a hand wider.
        m.brush([1.2, 1.2, 1.22]);
        let wide = PIER_HALF + 0.12;
        let cap = [
            vec2(-wide, TOP - 0.26),
            vec2(wide, TOP - 0.26),
            vec2(wide, TOP),
            vec2(-wide, TOP),
        ];
        m.flat(w, cap, 0.12);
    }
    let flat = &Wall::new(middle, Vec3::Z);
    let wide = PIER_HALF + 0.12;
    shelf(&mut b.stone, flat, [-wide, wide], TOP, [-wide, wide], 1.);
    shelf(
        &mut b.stone,
        flat,
        [-wide, wide],
        TOP - 0.26,
        [-wide, wide],
        -1.,
    );
    let m = &mut b.wood;
    m.brush(TARRED);
    for s in [PIER_S - 0.38, PIER_S + 0.38] {
        let ends = [at(-HALF - 0.1, 3.36, s), at(HALF + 0.1, 3.36, s)];
        beam(m, ends, [0.15, 0.17], Vec3::Y, 171);
        for side in [-1_f32, 1.] {
            let strut = [at(side * 0.66, 2.35, s), at(side * 1.75, 3.24, s)];
            beam(m, strut, [0.09, 0.09], Vec3::Z, 172);
        }
    }
    // Long struts to the girders, from the pier and from posts against the warehouse.
    for (i, x) in [-HALF + 0.16, HALF - 0.16].into_iter().enumerate() {
        m.brush(if i == 1 {
            OAK.map(|c| c * 0.75)
        } else {
            TARRED
        });
        let low = at(x * 0.27, 2.45, PIER_S - PIER_HALF + 0.05);
        beam(
            m,
            [low, at(x, 3.6, PIER_S - 2.7)],
            [0.14, 0.15],
            Vec3::X,
            175 + i,
        );
        m.brush(TARRED);
        beam(
            m,
            [at(x, -0.3, 0.02), at(x, 3.56, 0.02)],
            [0.12, 0.12],
            Vec3::Z,
            177 + i,
        );
        beam(
            m,
            [at(x, 2.5, 0.08), at(x, 3.6, 2.2)],
            [0.13, 0.15],
            Vec3::X,
            179 + i,
        );
    }
}

/// The outside stair: open treads between two strings, worn hollow, with a rail on both sides.
fn stair(b: &mut Works) {
    let m = &mut b.wood;
    let [x0, x1] = STAIR_X;
    let rise = FLOOR / STEPS as f32;
    let tread = (STAIR[1] - STAIR[0]) / STEPS as f32;
    // The landing, on two posts.
    let mut x = -HALF;
    let mut i = 0;
    while x < -0.3 {
        let z = x + 0.24;
        m.brush(GREY.map(|c| c * 0.66 * (1. + 0.2 * chance(181, i))));
        m.shift = vec2(0.21 * i as f32, 0.1);
        let ends = LANDING;
        let corners = [
            (x + 0.005, ends[0]),
            (z - 0.005, ends[0]),
            (z - 0.005, ends[1]),
            (x + 0.005, ends[1]),
        ];
        let uv = corners.map(|(x, s)| vec2(x, s));
        m.face(corners.map(|(x, s)| at(x, FLOOR, s)), Vec3::Y, uv);
        m.face(
            corners.map(|(x, s)| at(x, FLOOR - 0.05, s)),
            Vec3::NEG_Y,
            uv,
        );
        x = z;
        i += 1;
    }
    let right = x;
    m.shift = Vec2::ZERO;
    m.brush(TARRED);
    for s in [LANDING[0] + 0.1, LANDING[1] - 0.1] {
        beam(
            m,
            [
                at(-HALF - 0.05, FLOOR - 0.15, s),
                at(right + 0.05, FLOOR - 0.15, s),
            ],
            [0.1, 0.09],
            Vec3::Y,
            183,
        );
    }
    for x in [-HALF + 0.08, right - 0.08] {
        beam(
            m,
            [
                at(x, -0.3, LANDING[1] - 0.1),
                at(x, FLOOR + 1.05, LANDING[1] - 0.1),
            ],
            [0.09, 0.09],
            Vec3::Z,
            184,
        );
    }
    let foot = |s: f32| FLOOR - rise * ((s - STAIR[0]) / tread);
    for (i, x) in [x0, x1].into_iter().enumerate() {
        m.brush(if i == 0 {
            TARRED
        } else {
            TARRED.map(|c| c * 1.3)
        });
        let ends = [
            at(x, FLOOR - 0.22, STAIR[0] - 0.05),
            at(x, foot(STAIR[1]) - 0.02, STAIR[1] + 0.05),
        ];
        beam(m, ends, [0.045, 0.17], Vec3::X, 185 + i);
        // The hand rail, a rail below it, and four posts.
        let high = |up: f32| {
            [
                at(x, FLOOR + up, STAIR[0] - 0.1),
                at(x, foot(STAIR[1] - 0.3) + up, STAIR[1] - 0.3),
            ]
        };
        m.brush(GREY.map(|c| c * 0.72));
        beam(m, high(1.02), [0.045, 0.06], Vec3::X, 187 + i);
        beam(m, high(0.52), [0.03, 0.05], Vec3::X, 189 + i);
        for k in 0..4 {
            let s = STAIR[0] + 0.35 + 1.62 * k as f32;
            m.brush(TARRED.map(|c| c * 1.2));
            beam(
                m,
                [at(x, foot(s) - 0.25, s), at(x, foot(s) + 1.03, s)],
                [0.045, 0.045],
                Vec3::X,
                191 + k,
            );
        }
        // Its long legs.
        for s in [STAIR[0] + 1.5, STAIR[0] + 3.2] {
            beam(
                m,
                [at(x, -0.3, s), at(x, foot(s) - 0.2, s)],
                [0.07, 0.07],
                Vec3::X,
                195 + i,
            );
        }
    }
    for i in 1..STEPS {
        let y = FLOOR - rise * i as f32;
        let s = STAIR[0] + tread * (i as f32 - 0.5);
        m.brush(GREY.map(|c| c * 0.68 * (1. + 0.2 * chance(197, i))));
        let ends = [at(x0, y - 0.025, s), at(x1, y - 0.025, s)];
        beam(m, ends, [tread * 0.56, 0.025], Vec3::Y, 198 + i);
    }
    // The rail of the landing on the two sides where nobody goes on.
    m.brush(GREY.map(|c| c * 0.72));
    for y in [0.52, 1.02] {
        let side = [
            at(right - 0.08, FLOOR + y, LANDING[0]),
            at(right - 0.08, FLOOR + y, LANDING[1] - 0.1),
        ];
        beam(m, side, [0.04, 0.055], Vec3::X, 221);
        let end = [
            at(x1, FLOOR + y, LANDING[1] - 0.1),
            at(right - 0.08, FLOOR + y, LANDING[1] - 0.1),
        ];
        beam(m, end, [0.04, 0.055], Vec3::Z, 222);
        let other = [
            at(x0 - 0.02, FLOOR + y, LANDING[0]),
            at(x0 - 0.02, FLOOR + y, LANDING[1] - 0.1),
        ];
        beam(m, other, [0.04, 0.055], Vec3::X, 223);
    }
}

/// Three booms to either side, held up by ropes from the plate, and a sail over them.
fn sails(b: &mut Works) {
    for side in [-1_f32, 1.] {
        let tip = |s: f32| at(side * (REACH - 0.05), BOOM_Y[1], s);
        for (i, s) in BOOMS.into_iter().enumerate() {
            b.wood.brush(GREY.map(|c| c * 0.62));
            let from = at(side * (HALF - 0.3), BOOM_Y[0], s);
            beam(
                &mut b.wood,
                [from, at(side * REACH, BOOM_Y[1] - 0.02, s)],
                [0.065, 0.065],
                Vec3::Y,
                231 + i,
            );
            rope(
                &mut b.plain,
                [at(side * (HALF + 0.12), PLATE, s), tip(s)],
                0.,
                0.014,
            );
        }
        let ends = [BOOMS[0] - 0.45, BOOMS[2] + 0.35];
        let high = ends.map(|s| at(side * (HALF + 0.16), 4.02, s));
        let low = ends.map(|s| at(side * (REACH - 0.02), BOOM_Y[1] + 0.1, s));
        b.cloth.brush(if side > 0. {
            [0.80, 0.90, 1.36]
        } else {
            [0.66, 0.78, 1.26]
        });
        let ties = [0.45, BOOMS[1] - BOOMS[0]];
        sail(&mut b.cloth, [high, low], ties, 0.16, 233);
    }
}

/// What waits by the pier and under the stair, and the fish that hangs over the stall.
fn wares(b: &mut Works) {
    for (i, [x, s, r, tall]) in BASKETS.into_iter().enumerate() {
        basket(b, at(x, 0., s), [r, tall], i % 2 == 0, 241 + i);
    }
    // One on top of another.
    basket(b, at(-1.16, 0.56, 13.02), [0.31, 0.45], false, 247);
    let m = &mut b.plain;
    let pole = [at(HALF + 0.35, 3.42, 0.62), at(REACH - 0.45, 3.36, 0.62)];
    rope(
        m,
        [at(HALF + 0.6, 3.75, 0.55), at(HALF + 0.6, 3.42, 0.62)],
        0.,
        0.012,
    );
    rope(
        m,
        [at(REACH - 0.7, 3.65, 0.55), at(REACH - 0.7, 3.36, 0.62)],
        0.,
        0.012,
    );
    let n = 13;
    for i in 0..n {
        let from = pole[0].lerp(pole[1], (i as f32 + 0.5) / n as f32);
        string_of_fish(m, from, 251 + i);
    }
    b.wood.brush(GREY.map(|c| c * 0.6));
    beam(&mut b.wood, pole, [0.028, 0.028], Vec3::Z, 253);
}
