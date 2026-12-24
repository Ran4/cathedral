//! What stops a body in the room under the old Gaunt house. `scripts/gaunt/plan.py` and
//! `build_gaunt.py` have the same measures for what is drawn, and a test lays the two over
//! each other.
//!
//! All that stands lower than a head is within the old walls of the house. People walk past
//! in the lane, and nothing may be in their way there.

use super::super::{Building, CollisionWorld, add_footprint_colliders};
use super::{HOUSE, WALL_X, ferrant_x};
use bevy::{math::vec2, prelude::*};

/// The underside of the beams, and the top of what covers the lane.
pub(super) const BEAMS: f32 = 3.42;
const ROOF: f32 = 4.3;
/// Within the wall on the far side of the room, for whatever is let into it.
const INTO: f32 = 0.05;

/// The foot of the wall with the salt: Z and X.
pub(super) const WALL: [[f32; 2]; 5] = [
    [-15.9, -155.9],
    [2.0, -155.9],
    [9.0, -156.45],
    [18.0, -156.75],
    [27.3, -156.75],
];
/// Where that wall has given way: z, y, half sizes along and up, depth.
pub(super) const BELLIES: [[f32; 5]; 6] = [
    [-13.55, 2.95, 0.85, 1.10, 0.55],
    [-12.0, 2.85, 0.98, 1.20, 0.74],
    [-10.15, 2.80, 1.12, 1.25, 0.88],
    [-8.10, 2.72, 1.18, 1.32, 0.96],
    [-5.95, 2.66, 1.12, 1.36, 0.92],
    [5.2, 2.95, 1.7, 1.05, 0.42],
];
/// The middle of the arch to the street, half its width, and where it springs.
pub(super) const ARCH: [f32; 3] = [-160.05, 1.35, 1.75];
/// The arch from the yard: from Z to Z, where it springs, and how much higher it is.
const YARD_ARCH: [f32; 4] = [25.0, 27.2, 2.35, 0.78];
/// The gate in the arch to the street.
pub(super) const GATE_Z: [f32; 2] = [-15.55, -15.35];
/// The posts: x, z and half their width.
const POSTS: [[f32; 3]; 5] = [
    [-156.10, -4.35, 0.16],
    [-156.12, 2.05, 0.14],
    [-157.58, 26.32, 0.17],
    [-162.0, 26.30, 0.15],
    [-161.20, -6.10, 0.16],
];
const CART: Vec2 = vec2(-157.22, -6.75);
const CART_TURN: f32 = 17.0;

/// A solid by its outline in the plan and its heights over the floor of the house.
pub(super) struct Solid {
    pub ring: Vec<[f32; 2]>,
    pub y: [f32; 2],
}

fn upright(x: [f32; 2], z: [f32; 2], y: [f32; 2]) -> Solid {
    Solid {
        ring: vec![[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]],
        y,
    }
}

/// A box about a place, turned the way the scripts turn things, from `low` to `high` on it.
fn turned(at: Vec2, angle: f32, low: Vec2, high: Vec2, y: [f32; 2]) -> Solid {
    let (sin, cos) = angle.sin_cos();
    let corners = [low, vec2(high.x, low.y), high, vec2(low.x, high.y)];
    let place = |p: Vec2| (at + vec2(p.x * cos + p.y * sin, p.y * cos - p.x * sin)).to_array();
    Solid {
        ring: corners.map(place).to_vec(),
        y,
    }
}

/// The far wall at a place along the room.
pub(super) fn wall_x(z: f32) -> f32 {
    let last = WALL.len() - 2;
    let k = WALL[1..=last].iter().take_while(|[at, _]| z > *at).count();
    let [[z0, x0], [z1, x1]] = [WALL[k], WALL[k + 1]];
    x0 + (x1 - x0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0)
}

/// What is left of the house on the ground floor.
fn shell(bottom: f32) -> Vec<Solid> {
    let y = [bottom, BEAMS];
    let [middle, half, _] = ARCH;
    let mut shell = vec![
        // The wing to the left of the arch to the street, and the pier to the right of it.
        upright([-166.8, middle - half], [-15.9, -5.9], y),
        upright([middle + half, WALL[0][1]], [-15.9, -14.5], y),
        // Behind the arcade, with the jamb of the arch from the yard.
        upright([-166.8, -121.8], [WALL[4][0], 32.1], y),
        upright([-166.8, -166.0], [YARD_ARCH[1], WALL[4][0]], y),
    ];
    for pair in WALL.windows(2) {
        let [[z0, x0], [z1, x1]] = [pair[0], pair[1]];
        shell.push(Solid {
            ring: vec![[x0, z0], [-121.8, z0], [-121.8, z1], [x1, z1]],
            y,
        });
    }
    shell
}

/// What is under an arch from `from` to `to`, in upright slices: the way through is free as
/// high as the stones let it be in the middle of a slice.
fn under_an_arch(
    [from, to]: [f32; 2],
    height: impl Fn(f32) -> f32,
    slice: impl Fn([f32; 2], f32) -> Solid,
) -> Vec<Solid> {
    const SLICES: usize = 8;
    let at = |k: f32| from + (to - from) * k / SLICES as f32;
    (0..SLICES)
        .map(|k| {
            let k = k as f32;
            slice([at(k), at(k + 1.0)], height(at(k + 0.5)))
        })
        .collect()
}

fn arches() -> Vec<Solid> {
    let [middle, half, spring] = ARCH;
    let round = |x: f32| spring + (half * half - (x - middle) * (x - middle)).max(0.0).sqrt();
    let mut arches = under_an_arch([middle - half, middle + half], round, |x, low| {
        upright(x, [-15.9, -14.5], [low, BEAMS])
    });
    let [from, to, spring, rise] = YARD_ARCH;
    let (middle, half) = ((from + to) * 0.5, (to - from) * 0.5);
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let flat = |z: f32| {
        let up = (radius * radius - (z - middle) * (z - middle))
            .max(0.0)
            .sqrt();
        spring + up - (radius - rise)
    };
    arches.extend(under_an_arch([from, to], flat, |z, low| {
        upright([-166.8, -166.0], z, [low, 3.96])
    }));
    arches
}

/// The bellies of the wall, in layers: each is as deep as the wall is anywhere in it.
fn bellies() -> Vec<Solid> {
    let mut solids = Vec::new();
    for [z, middle, long, high, deep] in BELLIES {
        let foot = middle - 0.93 * high;
        let cuts = [foot, foot + 0.25, foot + 0.55, BEAMS];
        for pair in cuts.windows(2) {
            let out = (middle.clamp(pair[0], pair[1]) - middle).abs() / high;
            let long = long * (1.0 - out * out).sqrt();
            let deep = deep * (1.0 - out.powf(2.5)).powf(1.0 / 2.2);
            let wall = wall_x(z);
            let ring = [
                [-1.0, 0.0],
                [-0.72, 0.72],
                [-0.25, 1.0],
                [0.25, 1.0],
                [0.72, 0.72],
                [1.0, 0.0],
            ];
            let place = |[along, out]: [f32; 2]| {
                let out = if out == 0.0 { -INTO } else { out * deep };
                [wall - out, z + along * long]
            };
            solids.push(Solid {
                ring: ring.map(place).to_vec(),
                y: [pair[0], pair[1]],
            });
        }
    }
    solids
}

/// The cart, the sacks and what else stands or hangs in the room.
fn things(bottom: f32) -> Vec<Solid> {
    let cart = |low, high, top| turned(CART, CART_TURN.to_radians(), low, high, [bottom, top]);
    let sack = |x, z, angle, half: Vec2, y| turned(vec2(x, z), angle, -half, half, y);
    let around =
        |x: f32, z: f32, half: f32, y| upright([x - half, x + half], [z - half, z + half], y);
    let mut things = vec![
        cart(vec2(-0.76, -1.43), vec2(0.76, 1.43), 1.62),
        // Its shafts, down on the setts.
        cart(vec2(-0.46, -2.75), vec2(0.46, -1.43), 0.62),
        sack(-156.52, -2.65, 1.95, vec2(0.58, 0.38), [bottom, 0.50]),
        sack(-156.50, -2.75, 1.35, vec2(0.46, 0.30), [0.42, 0.82]),
        sack(-156.95, -3.52, 0.35, vec2(0.40, 0.27), [bottom, 0.34]),
        around(-156.72, -1.85, 0.32, [bottom, 0.48]),
        around(-161.00, -7.00, 0.29, [bottom, 0.44]),
        // The shovel and the plank by the post, and the braces of the post.
        upright([-156.75, wall_x(-5.2)], [-5.5, -4.95], [bottom, 1.35]),
        upright([-156.75, -156.1], [-4.47, -4.23], [2.1, BEAMS]),
        upright([-156.22, -155.98], [-4.35, -3.5], [2.2, BEAMS]),
        // The two lanterns on the walls.
        around(-156.35, -3.05, 0.15, [1.78, 2.5]),
        around(-160.72, -6.08, 0.11, [1.64, 2.3]),
        // The frame of the grate to the cellar.
        upright([-156.63, wall_x(10.1)], [9.25, 10.95], [0.55, 2.0]),
        // The gate, from jamb to jamb and up to the crown.
        upright(
            [ARCH[0] - ARCH[1], ARCH[0] + ARCH[1]],
            GATE_Z,
            [bottom, BEAMS],
        ),
    ];
    things.extend(POSTS.map(|[x, z, half]| around(x, z, half, [bottom, BEAMS])));
    things
}

/// What covers the lane between the two houses, with the slit past Ferrant's corner.
fn cover() -> Vec<Solid> {
    let y = [BEAMS, ROOF];
    let [from, to] = super::ROOFED_Z;
    vec![
        Solid {
            ring: vec![
                [ferrant_x(from), from],
                [WALL_X, from],
                [WALL_X, to],
                [ferrant_x(to), to],
            ],
            y,
        },
        upright([-161.95, -160.85], [from, -5.4], y),
    ]
}

/// The floor of the room in the city that climbs. There is no street under a house, and the
/// ground there slopes by a few centimetres to the metre, so it is laid in level pieces.
/// The level city has its own ground under everything.
fn floor(rise: &dyn Fn(Vec2) -> f32) -> Vec<Solid> {
    const PIECE: f32 = 1.8;
    // The wing, the side of the lane, and the arcade: from x to x, from z to z.
    let rooms = [
        [[-161.5, -155.8], [-15.9, -5.9]],
        [[WALL_X, -155.8], [-5.9, 27.4]],
        [[-166.8, WALL_X], [26.1, 27.4]],
    ];
    let mut floor = Vec::new();
    for [x, z] in rooms {
        let count = [x, z].map(|[from, to]| ((to - from) / PIECE).ceil() as usize);
        let piece = |[from, to]: [f32; 2], n: usize, k: usize| {
            let at = |k: usize| from + (to - from) * k as f32 / n as f32;
            [at(k), at(k + 1)]
        };
        for i in 0..count[0] {
            for j in 0..count[1] {
                let (x, z) = (piece(x, count[0], i), piece(z, count[1], j));
                let top = rise(vec2(x[0] + x[1], z[0] + z[1]) * 0.5);
                floor.push(upright(x, z, [top - 0.8, top]));
            }
        }
    }
    floor
}

/// All of it, with the heights from the floor of the house. The foot of the house is at
/// `bottom`. `rise` is how far the ground lies over that floor, in the city that climbs.
pub(super) fn all(bottom: f32, rise: Option<&dyn Fn(Vec2) -> f32>) -> Vec<Solid> {
    let mut all = shell(bottom);
    all.extend(arches());
    all.extend(bellies());
    all.extend(things(bottom));
    all.extend(cover());
    all.extend(rise.into_iter().flat_map(floor));
    all
}

/// The solids of the house with the room in it, in place of the plain ones. Says whether
/// this is that house.
pub(in crate::city) fn add(
    world: &mut CollisionWorld,
    building: &Building,
    [bottom, top]: [f32; 2],
    rise: Option<&dyn Fn(Vec2) -> f32>,
) -> bool {
    if building.id != HOUSE {
        return false;
    }
    for solid in all(bottom, rise) {
        world.add_convex_prism(&solid.ring, solid.y[0], solid.y[1]);
    }
    // The floors above, from the beams up.
    add_footprint_colliders(world, &building.polygon, BEAMS, top);
    true
}
