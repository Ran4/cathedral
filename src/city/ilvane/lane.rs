//! The lane under the walls: wet flags that end raggedly in the dirt, the leaves that the
//! wind leaves there, and what grows where nobody weeds.

use super::{cell, courses::COURSES, stone::*};
use crate::city::cathedral::carve::*;
use bevy::{math::vec2, prelude::*};

/// Metres in the picture of the flags. That of the leaves is four to the square, and has
/// the creeper on its left half, the litter over the weeds on its right.
const FLAGS_M: f32 = 5.6;
/// The flags lie so far over the street, to be clear of the roads that are drawn on it.
const OVER: f32 = 0.035;
/// Out by the end of the paving they go down into the dirt, each corner by itself. When the last
/// ones lay on the ground whole, one saw their sides, black, in steps like those of a stair.
const SUNK: f32 = -0.045;
/// Where the paving ends, as `beyond` counts it: 0.7 m outside `WAY`. There the stone of the
/// streets begins, for `scripts/gator/mask.py` leaves out what lies nearer.
const END: f32 = 1.15;
/// How far the floor goes in under the walls that stand back. The street has a hole the
/// size of each house.
const UNDER: f32 = -1.5;

/// The middle of the paving with half its breadth, from the lane in the east, past the
/// squint and along the chapel, to its western corner.
const WAY: [[f32; 3]; 9] = [
    [149.2, -79.5, 0.6],
    [147.9, -75.5, 1.7],
    [147.3, -70., 2.3],
    [147.3, -64., 2.2],
    [147., -58., 1.9],
    [145.2, -52.9, 2.4],
    [141.6, -50.4, 2.4],
    [140.6, -45., 1.5],
    [139.9, -39.6, 0.9],
];

pub(super) struct Lane {
    pub(super) flags: Carving,
    pub(super) growth: Carving,
}

/// `cell` and `chapel` are the walls of the two houses, and `ground` the height of the
/// street.
pub(super) fn build(cell: &[Wall], chapel: &[Wall], ground: &dyn Fn(Vec2) -> f32) -> Lane {
    let mut lane = Lane {
        flags: Carving::new(FLAGS_M),
        growth: Carving::new(4.),
    };
    paving(&mut lane.flags, cell, chapel, ground);
    for (w, long) in [
        (&chapel[0], 34.),
        (&chapel[1], 51.),
        (&chapel[2], 34.),
        (&chapel[3], 51.),
    ] {
        threshold(&mut lane.flags, w, long, ground);
    }
    for (w, long) in [(&cell[0], 8.), (&cell[1], 19.), (&cell[2], 8.)] {
        threshold(&mut lane.flags, w, long, ground);
    }
    worn_stone(&mut lane.flags, &cell[1], ground);
    leaves(&mut lane.growth, cell, chapel, ground);
    weeds(&mut lane.growth, cell, chapel, ground);
    creepers(&mut lane.growth, chapel);
    lane
}

/// How far a place is out of the paving: 0 well inside, 0.5 at the breadth that `WAY` gives.
fn beyond(p: Vec2) -> f32 {
    let mut least = 9_f32;
    for pair in WAY.windows(2) {
        let (a, b) = (vec2(pair[0][0], pair[0][1]), vec2(pair[1][0], pair[1][1]));
        let step = b - a;
        let share = ((p - a).dot(step) / step.dot(step)).clamp(0., 1.);
        let half = pair[0][2] + (pair[1][2] - pair[0][2]) * share;
        least = least.min(p.distance(a + step * share) - half);
    }
    least / 1.1 + 0.5
}

/// Dark by the foot of the walls, where it never dries.
fn damp(p: Vec2, walls: &[(Vec2, Vec2)]) -> f32 {
    let mut least = 9_f32;
    for &(a, b) in walls {
        let step = b - a;
        let share = ((p - a).dot(step) / step.dot(step)).clamp(0., 1.);
        least = least.min(p.distance(a + step * share));
    }
    0.52 + 0.48 * (least / 0.9).clamp(0., 1.)
}

fn paving(m: &mut Carving, cell: &[Wall], chapel: &[Wall], ground: &dyn Fn(Vec2) -> f32) {
    let line = |w: &Wall, u: Span| (w.at(u[0], 0., 0.).xz(), w.at(u[1], 0., 0.).xz());
    let walls = [
        line(&cell[0], [0., 6.]),
        line(&cell[1], [0., 19.]),
        line(&cell[2], [2., 8.]),
        line(&chapel[1], [0., 16.5]),
    ];
    // Under the floor of a house nobody sees them.
    let hidden = |p: Vec2| {
        let within = |w: &Wall| (p - w.at(0., 0., 0.).xz()).dot(w.out.xz()) < -0.6;
        within(&chapel[1]) || (within(&cell[0]) && within(&cell[1]) && within(&cell[2]))
    };
    let light = |p: Vec2| damp(p, &walls);
    for i in 24..28_usize {
        for k in 0..9_usize {
            let picture = vec2(i as f32, k as f32 - 15.) * FLAGS_M;
            for (row, (y, starts)) in COURSES.iter().enumerate() {
                for (j, from) in starts.iter().enumerate() {
                    let next = starts.get(j + 1).copied();
                    let to = next.unwrap_or(starts[0] + FLAGS_M);
                    let (low, high) = (picture + vec2(*from, y[0]), picture + vec2(to, y[1]));
                    let middle = (low + high) / 2.;
                    // A stone is there or it is not. None is cut, and none fades.
                    let out = beyond(middle);
                    let seed = row * 17 + j;
                    let place = i * 9 + k;
                    if out > END + 0.12 * chance(seed, place) || hidden(middle) {
                        continue;
                    }
                    // Towards the end they lie lower, and carts have broken their corners.
                    let loose = |out: f32| ((out - 0.5) / (END - 0.5)).clamp(0., 1.);
                    let corners = [low, vec2(low.x, high.y), high, vec2(high.x, low.y)];
                    let over = corners.map(|p| OVER + (SUNK - OVER) * loose(beyond(p)));
                    let corners = [0_usize, 1, 2, 3].map(|c| {
                        let pull = 0.012 + 0.012 * chance(seed + 41 * c, place + 3);
                        corners[c] + (middle - corners[c]).normalize() * pull * loose(out)
                    });
                    flag(m, corners, over, out > 0.45, ground, &light);
                }
            }
        }
    }
}

/// One flag, each corner so far `over` the street, with its sides where the next one may be missing.
fn flag(
    m: &mut Carving,
    corners: [Vec2; 4],
    over: [f32; 4],
    sides: bool,
    ground: &dyn Fn(Vec2) -> f32,
    light: &dyn Fn(Vec2) -> f32,
) {
    let top = [0, 1, 2, 3].map(|c| {
        let p = corners[c];
        p.extend(ground(p) + over[c]).xzy()
    });
    let first = m.mesh.positions.len();
    m.face(top, Vec3::Y, corners);
    if sides {
        let ways = [Vec3::NEG_X, Vec3::Z, Vec3::X, Vec3::NEG_Z];
        for (i, way) in ways.into_iter().enumerate() {
            let j = (i + 1) % 4;
            let (a, b) = (top[i], top[j]);
            // Down past the earth, which lies 0.035 m under the street.
            let [low, far] = [i, j].map(|c| Vec3::Y * (over[c] + 0.055));
            // Cut from the same stone as its face.
            let middle = (corners[0] + corners[2]) / 2.;
            m.face([a, b, b - far, a - low], way, [middle; 4]);
        }
    }
    let places = m.mesh.positions[first..].iter();
    for (place, colour) in places.zip(&mut m.mesh.colors[first..]) {
        let light = light(Vec3::from_array(*place).xz());
        colour[..3].fill(light);
    }
}

/// The floor in the recesses of a wall, which the street does not reach. It keeps the
/// height of the street outside.
fn threshold(m: &mut Carving, w: &Wall, long: f32, ground: &dyn Fn(Vec2) -> f32) {
    let first = m.mesh.positions.len();
    let high = |u: f32| ground(w.at(u, 0., 0.08).xz()) + OVER - 0.02;
    for [a, b] in split([0., long], 0.5) {
        let corners = [
            w.at(a, high(a), 0.09),
            w.at(b, high(b), 0.09),
            w.at(b, high(b), UNDER),
            w.at(a, high(a), UNDER),
        ];
        m.face(corners, Vec3::Y, corners.map(|p| p.xz()));
    }
    for colour in &mut m.mesh.colors[first..] {
        colour[0] = 0.44;
        colour[1] = 0.43;
        colour[2] = 0.40;
    }
}

/// One long stone lies before the squint. Two hundred years of knees and shoes have
/// hollowed it.
fn worn_stone(m: &mut Carving, w: &Wall, ground: &dyn Fn(Vec2) -> f32) {
    const PARTS: [usize; 2] = [8, 4];
    // The largest stone in the picture, which the script prints, and a piece of it.
    const FLAG: Vec2 = vec2(0.44, 2.24);
    const RIM: [Vec2; 4] = [
        vec2(-0.05, 0.),
        vec2(0.05, 0.),
        vec2(0.05, 0.02),
        vec2(-0.05, 0.02),
    ];
    let (u, d) = ([9.35, 11.2], [0.12, 0.86]);
    let at = |i: usize, k: usize| {
        let (s, t) = (i as f32 / PARTS[0] as f32, k as f32 / PARTS[1] as f32);
        let (x, z) = ((s - 0.5) / 0.3, (t - 0.55) / 0.35);
        let edge = if i == 0 || k == 0 || i == PARTS[0] || k == PARTS[1] {
            0.014
        } else {
            0.
        };
        let high = 0.036 - 0.026 * (-x * x - z * z).exp() - edge;
        // Its outline is no straighter than that of the others.
        let ragged = |n: usize| {
            if edge > 0. {
                0.028 * chance(i + 5, k + n)
            } else {
                0.
            }
        };
        let along = u[0] + (u[1] - u[0]) * s + ragged(0);
        let p = w.at(along, 0., d[0] + (d[1] - d[0]) * t + ragged(7));
        p.with_y(ground(p.xz()) + OVER + high)
    };
    let first = m.mesh.positions.len();
    for i in 0..PARTS[0] {
        for k in 0..PARTS[1] {
            let corners = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
            let normal = if normal.y < 0. { -normal } else { normal };
            m.face(
                corners,
                normal,
                corners.map(|p| {
                    let q = p - w.at(10.3, 0., 0.5);
                    FLAG + vec2(q.dot(w.along), q.dot(w.out)) * 0.33
                }),
            );
        }
    }
    let rim = |i: usize, k: usize| at(i, k) - Vec3::Y * 0.06;
    for i in 0..PARTS[0] {
        let end = PARTS[1];
        let corners = [at(i, end), at(i + 1, end), rim(i + 1, end), rim(i, end)];
        m.face(corners, w.out, RIM.map(|p| FLAG + p));
    }
    for (i, side) in [(0, -1.), (PARTS[0], 1.)] {
        for k in 0..PARTS[1] {
            let corners = [at(i, k), at(i, k + 1), rim(i, k + 1), rim(i, k)];
            m.face(corners, w.along * side, RIM.map(|p| FLAG + p));
        }
    }
    for colour in &mut m.mesh.colors[first..] {
        colour[0] = 0.92;
        colour[1] = 0.89;
        colour[2] = 0.83;
    }
}

/// A picture on a quad: the corner on the picture and its size, in metres of four.
fn card(m: &mut Carving, corners: [Vec3; 4], normal: Vec3, corner: Vec2, size: Vec2) {
    let uv = [
        corner + vec2(0., size.y),
        corner + size,
        corner + vec2(size.x, 0.),
        corner,
    ];
    m.face(corners, normal, uv);
}

/// Leaves blown against the foot of the walls. The picture is thick with them at its upper
/// edge and has hardly any at the lower.
fn leaves(m: &mut Carving, cell: &[Wall], chapel: &[Wall], ground: &dyn Fn(Vec2) -> f32) {
    m.brush([1., 1., 1.]);
    let runs: [(&Wall, Span, f32, f32); 6] = [
        (&cell[1], [0., 11.75], 0., 0.95),
        (&cell[1], [11.75, 19.], -0.4, 1.35),
        (&cell[2], [2., 8.], 0., 1.1),
        (&cell[0], [0., 6.], 0., 0.9),
        (&chapel[1], [0., 16.5], -0.42, 1.2),
        (&chapel[2], [8., 26.], -0.1, 1.1),
    ];
    for (r, (w, u, near, wide)) in runs.into_iter().enumerate() {
        for (i, [a, b]) in split(u, 1.).into_iter().enumerate() {
            let reach = wide * (1. + 0.35 * chance(r + 3, i));
            let at = |u: f32, d: f32| {
                let p = w.at(u, 0., d);
                p.with_y(ground(w.at(u, 0., d.max(0.08)).xz()) + OVER + 0.010)
            };
            let half = if chance(r, i) > 0. { 0. } else { 1. };
            let corners = [
                at(a, near + reach),
                at(b, near + reach),
                at(b, near),
                at(a, near),
            ];
            card(m, corners, Vec3::Y, vec2(2. + half, 0.), vec2(b - a, 2.));
        }
    }
}

/// Tufts at the foot of the walls and on the ledges, each of two cards across each other.
fn weeds(m: &mut Carving, cell: &[Wall], chapel: &[Wall], ground: &dyn Fn(Vec2) -> f32) {
    let mut tuft = |at: Vec3, along: Vec3, high: f32, i: usize| {
        let turn = 0.6 + 0.5 * chance(i, 3);
        let across = Vec3::Y.cross(along);
        for k in 0..2 {
            let way = turn + 1.45 * k as f32;
            let side = (along * way.cos() + across * way.sin()) * high * 0.5;
            let up = Vec3::Y * high;
            let foot = at - Vec3::Y * 0.03;
            card(
                m,
                [foot - side, foot + side, foot + side + up, foot - side + up],
                Vec3::Y + across * 0.4,
                vec2(2. + ((i + k) % 2) as f32, 2.),
                vec2(1., 1.),
            );
        }
    };
    let low = [
        (&cell[1], 12.75, -0.2, 0.62),
        (&cell[1], 14.1, -0.28, 0.48),
        (&cell[1], 17.3, -0.22, 0.72),
        (&cell[1], 18.7, -0.2, 0.55),
        (&cell[1], 2.62, 0.1, 0.4),
        (&cell[2], 2.3, 0.12, 0.6),
        (&cell[0], 5.7, 0.12, 0.7),
        (&chapel[1], 1.6, -0.25, 0.5),
        (&chapel[1], 7.1, -0.25, 0.6),
        (&chapel[1], 14.8, -0.25, 0.55),
        (&chapel[2], 14.7, -0.2, 0.5),
        (&chapel[2], 19.4, -0.25, 0.62),
        (&chapel[2], 9.9, -0.25, 0.55),
        (&chapel[2], 31.9, -0.25, 0.5),
        (&chapel[3], 12.9, -0.25, 0.6),
        (&chapel[3], 29.4, -0.25, 0.7),
    ];
    for (i, (w, u, d, high)) in low.into_iter().enumerate() {
        let p = w.at(u, 0., d);
        tuft(
            p.with_y(ground(w.at(u, 0., 0.08).xz()) + OVER),
            w.along,
            high,
            i,
        );
    }
}

/// Dead creeper on the chapel. The picture hangs from its upper edge.
fn creepers(m: &mut Carving, chapel: &[Wall]) {
    m.brush([1., 1., 1.]);
    // Which wall, where along it, from what height, how wide and how long.
    let hung = [
        (2, 26.4, 6.4, 1.9, 5.6),
        (2, 6.0, 6.2, 1.6, 4.2),
        (1, 6.45, 6.35, 1.5, 3.6),
        (1, 13.8, 6.3, 1.4, 4.4),
        (1, 47.3, 6.3, 1.8, 5.),
        (3, 24.2, 6.3, 1.7, 4.8),
        (3, 40.8, 6.3, 1.5, 3.8),
        (0, 26.6, 6.6, 1.9, 5.4),
    ];
    for (i, (side, u, top, wide, long)) in hung.into_iter().enumerate() {
        let w = &chapel[side];
        let at = |u: f32, y: f32| w.at(u, y, -0.41);
        let corners = [
            at(u, top - long),
            at(u + wide, top - long),
            at(u + wide, top),
            at(u, top),
        ];
        let (from, step) = if i % 2 == 0 { (0., 2.) } else { (2., -2.) };
        card(m, corners, w.out, vec2(from, 0.), vec2(step, 4.));
    }
}

/// A basket of alms by the wall, under the shelf. It stands on the edge of the worn stone.
pub(super) fn basket(b: &mut Works, w: &Wall, ground: &dyn Fn(Vec2) -> f32) {
    let at = w.at(9.98, 0., 0.19);
    let at = at.with_y(ground(at.xz()) + OVER + 0.025);
    let m = &mut b.wood;
    m.brush([2.6, 2.3, 1.9]);
    let mut rings: Vec<Span> = Vec::new();
    for i in 0..9 {
        let y = 0.028 * i as f32;
        let wide = 0.115 + 0.007 * i as f32;
        rings.push([wide + if i % 2 == 0 { 0.006 } else { -0.003 }, y]);
    }
    rings.push([0.178, 0.245]);
    rings.push([0.150, 0.245]);
    rings.push([0.135, 0.12]);
    rings.push([0., 0.11]);
    lathe(m, at, &rings, 14);
    // The handle, in one hoop.
    let hoop = Wall::new(at + Vec3::Y * 0.22, w.out);
    let path = half_ring(Vec2::ZERO, 0.165, 10);
    sweep(
        m,
        &hoop,
        &path,
        &[
            vec2(-0.012, -0.01),
            vec2(-0.012, 0.01),
            vec2(0.012, 0.01),
            vec2(0.012, -0.01),
            vec2(-0.012, -0.01),
        ],
    );
    // A cloth over whatever is in it.
    let m = &mut b.plaster;
    m.brush([0.55, 0.52, 0.47]);
    lathe(
        m,
        at + Vec3::Y * 0.17,
        &[[0.142, 0.], [0.12, 0.045], [0.07, 0.085], [0.0, 0.10]],
        9,
    );
}

/// What stands in front of the walls below a man's height, as solids: along the wall, up
/// from the floor and out of it. All of it is within the quarter of a metre by the wall
/// where nobody walks.
pub(super) const LOW_SOLIDS: [[Span; 3]; 6] = [
    [[7.76, 8.21], [SOIL, 3.8], [-0.1, 0.14]],
    [
        cell::SHELF[0],
        [1.2, cell::SHELF[1][1]],
        [-0.1, cell::SHELF[2][1]],
    ],
    [[9.80, 10.16], [SOIL, 0.48], [-0.1, 0.36]],
    [[2.56, 3.53], [SOIL, 2.2], [-0.1, 0.25]],
    [[11.18, 15.2], [SOIL, 3.25], [-0.1, 0.24]],
    [[17.2, 18.95], [SOIL, 3.], [-0.1, 0.14]],
];
/// The same on the short wall to the east.
pub(super) const EAST_SOLIDS: [[Span; 3]; 1] = [[[2.9, 5.75], [SOIL, 3.5], [-0.1, 0.23]]];
