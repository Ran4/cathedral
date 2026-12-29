//! The stacks of firewood beside the doors: oak that was cloven into quarters, with its bark on, and
//! here and there a log that nobody has split. It lies with its sawn ends to the street.
//!
//! They are drawn in the timber of the city (`textures/ombreval_timber.png`). Its boards have dark
//! seams between them at known places. One of those lies along the edge of every sawn end, where the
//! bark is, and many of them close together are the furrows of the bark.

use super::{MeshData, SETTLED_M};
use bevy::{math::vec2, prelude::*};
use std::f32::consts::TAU;

#[cfg(test)]
mod tests;

/// The room of a stack: along the wall, and from behind it to the street.
const WIDTH_M: f32 = 1.05;
const DEPTH_M: f32 = 0.53;
/// So far behind the middle of its place it begins.
const BEHIND_M: f32 = 0.215;
/// Its rows. In each, billets with the pith up and with the pith down take turns, so that a row is
/// cut to and fro from its lower line to its upper one. There are so many with the pith up.
const ROWS: usize = 5;
const CELLS: usize = 5;
const ROW_M: f32 = 0.14;
const CELL_M: f32 = WIDTH_M / CELLS as f32;
/// How far the bark curves out, and how far a billet is from such a cut.
const CURVE_M: f32 = 0.02;
const GAP_M: f32 = 0.004;
/// A log that has the place of two billets, from its pith to its bark.
const ROUND_M: f32 = 0.055;
const SIDES: usize = 6;

/// What makes bark of the timber, cloven oak that has stood in the weather, and a sawn end.
const BARK: [f32; 3] = [3.0, 3.6, 4.3];
const CLEFT: [f32; 3] = [7.5, 8.1, 8.2];
const SAWN: [f32; 3] = [11.0, 12.4, 12.6];
/// What a billet that has lain there for years has of each colour.
const OLD: [f32; 3] = [0.58, 0.66, 0.80];
/// And in between them it is dark.
const WITHIN: [f32; 3] = [0.50; 3];

/// Boards in the picture without a seam, from the pith of a billet to its bark, where one lies.
const BOARDS: [[f32; 2]; 4] = [
    [0.142, 0.267],
    [0.275, 0.392],
    [0.538, 0.635],
    [0.737, 0.861],
];
/// How many metres one picture covers: of the bark, round a log and along it, and of the length of a
/// cloven side.
const BARK_M: [f32; 2] = [0.50, 0.75];
const CLEFT_M: f32 = 1.30;

/// One of them as it is seen from the street, from the left end of the stack and from the ground.
struct Billet {
    pith: Vec2,
    /// Along the bark from left to right. All the way round if nobody has split it.
    rim: Vec<Vec2>,
    /// Whether one sees its left side, its bark and its right side, or others lie against them.
    open: [bool; 3],
}

#[cfg(test)]
impl Billet {
    fn is_cloven(&self) -> bool {
        self.rim.first() != self.rim.last()
    }
}

/// All of them from the ground up, and how many cells of the topmost row nobody has burnt yet.
fn billets(chance: &mut impl FnMut() -> f32) -> (Vec<Billet>, usize) {
    let left = 2 + (chance() * 4.0) as usize;
    // The lines between the rows. The lowest and the highest are where they always are.
    let line = |k: usize| {
        let off = 0.03 * (chance() - 0.5);
        k as f32 * ROW_M + if k % ROWS == 0 { 0.0 } else { off }
    };
    let lines: [f32; ROWS + 1] = std::array::from_fn(line);
    let mut all = Vec::new();
    for row in 0..ROWS {
        let cells = if row + 1 < ROWS { CELLS } else { left };
        // From this cell on nothing lies on the row.
        let bare = match ROWS - row {
            1 => 0,
            2 if left < CELLS => left,
            _ => usize::MAX,
        };
        let (low, high) = (lines[row], lines[row + 1]);
        let end = cells as f32 * CELL_M;
        let mut near = |at: f32| at * CELL_M + 0.06 * (chance() - 0.5);
        let mut foot: Vec<f32> = (0..=cells).map(|i| near(i as f32)).collect();
        let mut head: Vec<f32> = (0..=cells + 1).map(|i| near(i as f32 - 0.5)).collect();
        (foot[0], foot[cells]) = (0.0, end);
        (head[0], head[cells + 1]) = (0.0, end);
        let cut =
            |i: usize, k: usize, y: f32| foot[i] + (head[k] - foot[i]) * (y - low) / (high - low);
        // One between two cuts, with its pith at one height and the edges of its bark at another.
        let wedge = |cuts: [[usize; 2]; 2], pith: f32, bark: f32, curve: f32, open| {
            let [a, b] = cuts;
            let across = |y| [cut(a[0], a[1], y), cut(b[0], b[1], y)];
            let [l, r] = across(pith);
            let pith = vec2((l + r) / 2.0, pith);
            let [l, r] = across(bark);
            let mut rim = vec![vec2(l + GAP_M, bark), vec2(r - GAP_M, bark)];
            if curve != 0.0 {
                rim.insert(1, vec2((l + r) / 2.0, bark + curve));
            }
            Billet { pith, rim, open }
        };
        let mut taken = false;
        for i in 0..=cells {
            if !taken {
                let cuts = [[i, i], [i, i + 1]];
                let open = [i == 0, i >= bare, i == cells];
                // Those at both ends of the row are only half as wide.
                all.push(if i == 0 || i == cells {
                    wedge(cuts, low + 0.02, high - GAP_M, 0.0, open)
                } else {
                    let curve = CURVE_M - 0.002;
                    wedge(cuts, low + 2.0 * GAP_M, high - CURVE_M, curve, open)
                });
            }
            if i == cells {
                break;
            }
            // Beside a whole log one sees far in, so there is none on top.
            taken = i + 1 < cells.min(bare) && chance() < 0.12;
            all.push(if taken {
                // It lies on the row below it.
                let y = low + ROUND_M + GAP_M;
                let pith = vec2((cut(i, i + 1, y) + cut(i + 1, i + 2, y)) / 2.0, y);
                let turn = |k: usize| Vec2::from_angle((k % SIDES) as f32 / SIDES as f32 * TAU);
                Billet {
                    pith,
                    rim: (0..=SIDES).map(|k| pith + turn(k) * ROUND_M).collect(),
                    open: [false; 3],
                }
            } else {
                let cuts = [[i, i + 1], [i + 1, i + 1]];
                let open = [i >= bare, false, i >= bare];
                let curve = 0.002 - CURVE_M;
                wedge(cuts, high - 2.0 * GAP_M, low + CURVE_M, curve, open)
            });
        }
    }
    (all, left)
}

/// Down by the ground it is darker.
fn light(at: Vec2) -> f32 {
    0.70 + 0.30 * (at.y / 0.15).min(1.0)
}

/// A corner: where it is, the way that it looks, its place in the picture, and its shade.
type Corner = (Vec3, Vec3, Vec2, f32);

/// Adds faces that are turned the way that their corners look.
fn add_faces(mesh: &mut MeshData, corners: &[Corner], faces: impl IntoIterator<Item = [usize; 3]>) {
    let first = mesh.positions.len() as u32;
    for &(at, out, picture, shade) in corners {
        mesh.vertex_shaded(at, out, picture, shade);
    }
    for [a, b, c] in faces {
        let [p, q, r] = [a, b, c].map(|k| corners[k].0);
        let away = (q - p).cross(r - p).dot(corners[a].1) < 0.0;
        let face = if away { [a, c, b] } else { [a, b, c] };
        mesh.indices.extend(face.map(|k| first + k as u32));
    }
}

/// A whole stack on the ground at `base`, by a wall that runs along `direction` with the street the
/// way of `normal`. No two are the same.
///
/// Of a billet that has others about it one sees the sawn end alone, so there is no more of it than
/// that. Close behind the ends it is dark.
pub(super) fn add_firewood(mesh: &mut MeshData, base: Vec3, direction: Vec2, normal: Vec2) {
    let mut seed = base.x * 12.9 + base.z * 78.2;
    let mut chance = || {
        seed += 37.7;
        (seed.sin() * 4_375.8).rem_euclid(1.0)
    };
    let [along, out] = [direction, normal].map(|way| Vec3::new(way.x, 0.0, way.y));
    let way = |at: Vec2| along * at.x + Vec3::Y * at.y;
    let corner = base - along * (WIDTH_M / 2.0) - Vec3::Y * SETTLED_M - out * BEHIND_M;
    let place = |at: Vec2, deep: f32| corner + way(at) + out * deep;
    let brush = mesh.brush;
    let (stack, left) = billets(&mut chance);

    for billet in &stack {
        let front = DEPTH_M - 0.03 * chance();
        let (tone, old, from) = (0.72 + 0.42 * chance(), chance(), chance());
        let board = BOARDS[(chance() * 4.0) as usize % 4];
        let paint = |colour: [f32; 3]| -> [f32; 3] {
            std::array::from_fn(|i| colour[i] * tone * (1.0 + (OLD[i] - 1.0) * old))
        };
        // From the back to the front over some places, each with the way that it looks and its place across
        // the picture.
        let side = |mesh: &mut MeshData, places: &[(Vec2, Vec2, f32)], long: f32| {
            let mut corners = Vec::<Corner>::new();
            for &(at, looks, across) in places {
                for (deep, shade) in [(0.0, 0.55), (front, 1.0)] {
                    let picture = vec2(across, from + deep / long);
                    corners.push((place(at, deep), way(looks), picture, shade * light(at)));
                }
            }
            let steps = (0..places.len() - 1).map(|step| 2 * step);
            let faces = steps.flat_map(|a| [[a, a + 1, a + 3], [a, a + 3, a + 2]]);
            add_faces(mesh, &corners, faces);
        };

        let (pith, rim) = (billet.pith, &billet.rim);
        if billet.open[1] {
            mesh.set_brush(paint(BARK));
            let mut round = from;
            let mut last = rim[0];
            let mut places = Vec::new();
            for &at in rim {
                round += at.distance(last) / BARK_M[0];
                last = at;
                places.push((at, (at - pith).normalize(), round));
            }
            side(mesh, &places, BARK_M[1]);
        }
        mesh.set_brush(paint(CLEFT));
        let (one, other) = (rim[0], rim[rim.len() - 1]);
        for (open, edge, beyond) in [(billet.open[0], one, other), (billet.open[2], other, one)] {
            if open {
                let across = (edge - pith).perp().normalize();
                let looks = across * -across.dot(beyond - pith).signum();
                let places = [(pith, looks, board[0]), (edge, looks, board[1])];
                side(mesh, &places, CLEFT_M);
            }
        }

        // The rings lie round the pith, for the grain of the picture goes along the bark here.
        mesh.set_brush(paint(SAWN));
        let sawn = |at: Vec2, across: f32, round: f32, shade: f32| {
            (
                place(at, front),
                out,
                vec2(across, round),
                shade * light(at),
            )
        };
        let mut corners = vec![sawn(pith, board[0], from + 0.1, 0.78)];
        // To and fro, so that they meet round a whole log.
        let bark = rim.iter().enumerate();
        corners.extend(bark.map(|(k, &at)| sawn(at, board[1], from + 0.2 * (k % 2) as f32, 1.0)));
        add_faces(mesh, &corners, (1..rim.len()).map(|a| [0, a, a + 1]));
    }

    // What one sees in between them: behind the ends of the whole rows and of the topmost one, and
    // under those that nothing lies on.
    mesh.set_brush(WITHIN);
    let [whole, top] = [ROWS - 1, ROWS].map(|line| line as f32 * ROW_M - 0.045);
    let (behind, below) = (DEPTH_M - 0.06, whole - 0.025);
    let upright = |x: f32, low: f32, high: f32| {
        let ring = [(0.02, low), (x - 0.02, low), (x - 0.02, high), (0.02, high)];
        (ring.map(|(x, y)| place(vec2(x, y), behind)), out)
    };
    let ends = [0.02, WIDTH_M - 0.02].map(|x| vec2(x, below));
    let level = [
        place(ends[0], 0.0),
        place(ends[1], 0.0),
        place(ends[1], behind),
        place(ends[0], behind),
    ];
    for (ring, looks) in [
        upright(WIDTH_M, 0.02, whole),
        upright(left as f32 * CELL_M, whole, top),
        (level, Vec3::Y),
    ] {
        let corners = ring.map(|at| (at, looks, vec2(0.33, 0.5), 1.0));
        add_faces(mesh, &corners, [[0, 1, 2], [0, 2, 3]]);
    }
    mesh.brush = brush;
}
