//! The stacks of firewood beside the doors: oak that was cloven into quarters and less, with its
//! bark on, and one log that nobody has split yet.
//!
//! They are drawn in the timber of the city (`textures/ombreval_timber.png`). Its boards have dark
//! seams between them at known places. One of those lies along the edge of every sawn end, where the
//! bark is, and many of them close together are the furrows of the bark.

use super::{MeshData, SETTLED_M};
use bevy::{math::vec2, prelude::*};
use std::f32::consts::TAU;

#[cfg(test)]
mod tests;

/// The room of a stack: out from the wall and along it.
const DEPTH_M: f32 = 0.53;
const LENGTH_M: f32 = 1.05;
/// So far behind the middle of its place it begins.
const BEHIND_M: f32 = 0.215;

/// The billets from the ground up, seen along the wall, with the house on the left: the pith, where
/// the wedge went through, and then what follows the bark.
const CLOVEN: [&[[f32; 2]]; 14] = [
    &[[0.095, 0.170], [0.0, 0.0], [0.180, 0.0]],
    &[
        [0.193, 0.004],
        [0.109, 0.172],
        [0.200, 0.185],
        [0.288, 0.160],
    ],
    &[[0.305, 0.165], [0.207, 0.0], [0.395, 0.0]],
    &[
        [0.320, 0.165],
        [0.410, 0.005],
        [0.485, 0.062],
        [0.515, 0.155],
    ],
    &[
        [0.185, 0.200],
        [0.160, 0.360],
        [0.050, 0.310],
        [0.005, 0.185],
    ],
    &[
        [0.270, 0.360],
        [0.200, 0.205],
        [0.300, 0.178],
        [0.390, 0.185],
    ],
    &[[0.193, 0.215], [0.172, 0.365], [0.258, 0.360]],
    &[
        [0.405, 0.178],
        [0.288, 0.358],
        [0.410, 0.380],
        [0.510, 0.325],
    ],
    &[
        [0.432, 0.182],
        [0.528, 0.172],
        [0.530, 0.235],
        [0.530, 0.300],
    ],
    &[
        [0.100, 0.540],
        [0.030, 0.385],
        [0.110, 0.370],
        [0.210, 0.386],
    ],
    &[
        [0.223, 0.389],
        [0.115, 0.545],
        [0.210, 0.570],
        [0.305, 0.540],
    ],
    &[
        [0.318, 0.550],
        [0.238, 0.392],
        [0.320, 0.382],
        [0.415, 0.398],
    ],
    &[
        [0.335, 0.550],
        [0.428, 0.393],
        [0.498, 0.452],
        [0.525, 0.540],
    ],
    &[
        [0.335, 0.572],
        [0.150, 0.580],
        [0.158, 0.642],
        [0.209, 0.700],
    ],
];
/// The log on top of them: its pith, and how thick it is.
const ROUND: ([f32; 2], f32) = ([0.435, 0.632], 0.083);
const SIDES: usize = 6;

/// What makes grey bark of the timber, cloven oak that has stood in the weather, and a sawn end.
const BARK: [f32; 3] = [2.7, 3.7, 5.4];
const CLEFT: [f32; 3] = [6.1, 7.2, 8.2];
const SAWN: [f32; 3] = [8.2, 9.9, 10.9];
/// And what a billet that has lain there for years has of each colour.
const OLD: [f32; 3] = [0.78, 0.90, 1.06];

/// Boards in the picture without a seam, from the pith of a billet to its bark, where one begins.
const BOARDS: [[f32; 2]; 4] = [
    [0.142, 0.263],
    [0.275, 0.388],
    [0.538, 0.631],
    [0.737, 0.857],
];
/// How much of the wall one picture covers, for the bark round a log and along it, and for the
/// length of a cloven side.
const BARK_M: [f32; 2] = [0.50, 0.75];
const CLEFT_M: f32 = 1.30;

/// One of them, by its place in the stack.
struct Billet {
    pith: Vec2,
    /// Along the bark. All the way round if nobody has split it.
    rim: Vec<Vec2>,
}

impl Billet {
    fn is_cloven(&self) -> bool {
        self.rim.first() != self.rim.last()
    }
}

/// All of them, the highest last. The same stack `turned` round looks like another.
fn billets(turned: bool) -> Vec<Billet> {
    let place = |[x, y]: [f32; 2]| vec2(if turned { DEPTH_M - x } else { x }, y);
    let cloven = CLOVEN.iter().map(|billet| Billet {
        pith: place(billet[0]),
        rim: billet[1..].iter().copied().map(place).collect(),
    });
    let (pith, thick) = (place(ROUND.0), ROUND.1);
    let round = Billet {
        pith,
        rim: (0..=SIDES)
            .map(|k| pith + Vec2::from_angle((k % SIDES) as f32 / SIDES as f32 * TAU) * thick)
            .collect(),
    };
    cloven.chain([round]).collect()
}

/// How much light gets to a place in a stack: less behind the front, under the top and by the ground.
fn light(at: Vec2) -> f32 {
    let open = ((at.x - 0.25) / 0.28).max((at.y - 0.45) / 0.22);
    (0.32 + 0.68 * open.clamp(0.0, 1.0)) * over_ground(at)
}

fn over_ground(at: Vec2) -> f32 {
    0.72 + 0.28 * (at.y / 0.15).min(1.0)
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

/// A whole stack on the ground at `base`, with its billets along `direction` and the street the way
/// of `normal`. No two are quite the same, and from some the topmost has been burnt.
pub(super) fn add_firewood(mesh: &mut MeshData, base: Vec3, direction: Vec2, normal: Vec2) {
    let chance = |k: usize| {
        let far = base.x * 12.9 + base.z * 78.2 + k as f32 * 37.7;
        (far.sin() * 4_375.8).rem_euclid(1.0)
    };
    let [along, out] = [direction, normal].map(|way| Vec3::new(way.x, 0.0, way.y));
    let place = |at: Vec2, end: f32| {
        base + out * (at.x - BEHIND_M) + Vec3::Y * (at.y - SETTLED_M) + along * end
    };
    let brush = mesh.brush;
    let stack = billets(chance(0) < 0.5);
    let left = stack.len() - (chance(1) * 3.0) as usize;
    for (k, billet) in stack.iter().take(left).enumerate() {
        let chance = |n: usize| chance(6 * k + n + 2);
        let ends = [-0.5, 0.5].map(|end| end * (LENGTH_M - 0.10 * chance(usize::from(end > 0.0))));
        let (tone, old) = (0.84 + 0.30 * chance(2), chance(3));
        let paint = |colour: [f32; 3]| -> [f32; 3] {
            std::array::from_fn(|i| colour[i] * tone * (1.0 + (OLD[i] - 1.0) * old))
        };
        let board = BOARDS[(chance(4) * 4.0) as usize % 4];
        let from = chance(5);

        // From end to end over some places, each with the way that it looks and its place across the picture.
        let side = |mesh: &mut MeshData, places: &[(Vec2, Vec2, f32)], long: f32| {
            let corners = places.iter().flat_map(|&(at, way, across)| {
                let way = out * way.x + Vec3::Y * way.y;
                ends.map(|end| {
                    let picture = vec2(across, from + end / long);
                    (place(at, end), way, picture, light(at))
                })
            });
            let corners: Vec<Corner> = corners.collect();
            let steps = (0..places.len() - 1).map(|step| 2 * step);
            let faces = steps.flat_map(|a| [[a, a + 1, a + 3], [a, a + 3, a + 2]]);
            add_faces(mesh, &corners, faces);
        };

        mesh.set_brush(paint(BARK));
        let mut round = 0.0;
        let mut last = billet.rim[0];
        let bark = billet.rim.iter().map(|&at| {
            round += at.distance(last) / BARK_M[0];
            last = at;
            (at, (at - billet.pith).normalize(), from + round)
        });
        let bark: Vec<_> = bark.collect();
        side(mesh, &bark, BARK_M[1]);

        if billet.is_cloven() {
            mesh.set_brush(paint(CLEFT));
            let [one, other] = [billet.rim[0], billet.rim[billet.rim.len() - 1]];
            for (edge, beyond) in [(one, other), (other, one)] {
                let across = (edge - billet.pith).perp().normalize();
                let way = across * -across.dot(beyond - billet.pith).signum();
                let places = [(billet.pith, way, board[0]), (edge, way, board[1])];
                side(mesh, &places, CLEFT_M);
            }
        }

        // The rings lie round the pith, for the grain of the picture goes along the bark here.
        mesh.set_brush(paint(SAWN));
        for end in ends {
            let sawn = |at: Vec2, across: f32, along_bark: f32, shade: f32| {
                let way = along * end.signum();
                let picture = vec2(across, along_bark);
                (place(at, end), way, picture, shade * over_ground(at))
            };
            let mut corners = vec![sawn(billet.pith, board[0], from + 0.1, 0.72)];
            corners.extend(billet.rim.iter().enumerate().map(|(step, &at)| {
                // To and fro, so that it meets itself round a whole log.
                sawn(at, board[1], from + 0.2 * (step % 2) as f32, 1.0)
            }));
            add_faces(mesh, &corners, (1..billet.rim.len()).map(|a| [0, a, a + 1]));
        }
    }
    mesh.brush = brush;
}
