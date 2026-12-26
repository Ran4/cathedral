//! The open grave by the choir, as far as it has been dug: the pit, the turf and the earth out of
//! it, and the spade. There is room for those who work there on the side that is free and at the foot.

use super::{shape::*, yard};
use crate::city::{
    cathedral::carve::*,
    ilvane::stone::{beam, chance},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::TAU;

/// The pit, as a box [x0, z0, x1, z1] in the plan.
pub(in crate::city) const PIT: [f32; 4] = [-151.25, -287.85, -149.25, -287.15];
/// How deep it is under the grass. In the city that climbs the soil below the old walls lies a
/// metre under the street, and would be seen in anything deeper.
pub(super) const DEEP: f32 = 0.85;
/// The earth: its middle in the plan, how far it goes from there and how high.
pub(super) const HEAP: [f32; 2] = [-150.20, -288.62];
pub(super) const HEAP_HALF: [f32; 2] = [0.95, 0.56];
pub(super) const HEAP_HIGH: f32 = 0.55;

/// `grass` is the height of the grass at a place.
pub(super) fn build(b: &mut Batches, grass: &dyn Fn(Vec2) -> f32) {
    pit(&mut b.turf, grass);
    heap(&mut b.turf, grass);
    clods(&mut b.turf, grass);
    sods(&mut b.turf, grass);
    spade(b, grass);
}

/// Does no grass grow here?
pub(super) fn dug(p: Vec2) -> bool {
    let [x0, z0, x1, z1] = PIT;
    let pit = p.x > x0 - 0.1 && p.x < x1 + 0.1 && p.y > z0 - 0.1 && p.y < z1 + 0.1;
    let x = (p.x - HEAP[0]) / (HEAP_HALF[0] + 0.05);
    let z = (p.y - HEAP[1]) / (HEAP_HALF[1] + 0.05);
    pit || x * x + z * z < 1.
}

/// The colour of the side of the pit so far down: black soil under the grass and then clay, with
/// less and less of the light.
fn earth(down: f32) -> [f32; 3] {
    let clay = ((down - 0.12) / 0.2).clamp(0., 1.);
    let light = 1. - 0.80 * (down / DEEP).clamp(0., 1.);
    soil(clay, light)
}

/// Black soil at 0 and clay at 1.
fn soil(clay: f32, light: f32) -> [f32; 3] {
    [
        (0.150 + 0.160 * clay) * light,
        (0.118 + 0.108 * clay) * light,
        (0.088 + 0.064 * clay) * light,
    ]
}

/// How far the grass is trodden down at a place, from 0 to 1.
pub(super) fn worn(p: Vec2) -> f32 {
    let [x0, z0, x1, z1] = PIT;
    let x = (x0 - 0.6 - p.x).max(p.x - x1).max(0.);
    let z = (z0 - 1.3 - p.y).max(p.y - z1).max(0.);
    (1.25 - x.hypot(z)).clamp(0., 1.)
}

fn pit(m: &mut Carving, grass: &dyn Fn(Vec2) -> f32) {
    const ROWS: [f32; 6] = [0., 0.10, 0.28, 0.48, 0.68, 0.92];
    let [x0, z0, x1, z1] = PIT;
    let ring = [vec2(x0, z0), vec2(x1, z0), vec2(x1, z1), vec2(x0, z1)];
    let heart = (ring[0] + ring[2]) / 2.;
    for k in 0..4 {
        let (from, to) = (ring[k], ring[(k + 1) % 4]);
        let long = from.distance(to);
        let way = (to - from) / long;
        let into = (heart - (from + to) / 2.).normalize();
        // Straight where it meets the grass and at the corners, and rough where the spade went.
        let at = |s: f32, row: usize| {
            let inner = s > 0.01 && s < long - 0.01 && row > 0;
            let i = (s * 8.) as usize;
            let rough = if inner {
                0.02 + 0.02 * chance(31 + k, 7 * row + i)
            } else {
                0.
            };
            let p = from + way * s;
            let q = p + into * rough;
            vec3(q.x, grass(p) - ROWS[row], q.y)
        };
        let out = vec3(into.x, 0., into.y);
        for [s, t] in split([0., long], 0.5) {
            for row in 0..5 {
                let points = [at(s, row), at(t, row), at(t, row + 1), at(s, row + 1)];
                m.brush(earth((ROWS[row] + ROWS[row + 1]) / 2.));
                let uv = [
                    vec2(s, ROWS[row]),
                    vec2(t, ROWS[row]),
                    vec2(t, ROWS[row + 1]),
                    vec2(s, ROWS[row + 1]),
                ];
                m.face(points, out, uv);
            }
        }
    }
    m.brush(earth(DEEP));
    for [a, c] in split([x0, x1], 0.5) {
        for [e, g] in split([z0, z1], 0.5) {
            let corners = [vec2(a, e), vec2(c, e), vec2(c, g), vec2(a, g)];
            let points = corners.map(|p| vec3(p.x, grass(p) - DEEP, p.y));
            m.face(points, Vec3::Y, corners);
        }
    }
}

/// Earth and clay in lumps. It has the shape of what was thrown there spade by spade.
fn heap(m: &mut Carving, grass: &dyn Fn(Vec2) -> f32) {
    const RINGS: [f32; 5] = [1., 0.82, 0.58, 0.32, 0.12];
    const ROUND: usize = 16;
    let heart = Vec2::from_array(HEAP);
    let at = |j: usize, i: usize| {
        let i = i % ROUND;
        let (sin, cos) = (TAU * i as f32 / ROUND as f32).sin_cos();
        let r = RINGS[j] * (0.90 + 0.10 * chance(41 + j, i));
        let p = heart + vec2(cos * HEAP_HALF[0], sin * HEAP_HALF[1]) * r;
        // Its rim goes down among the grass.
        let up = if j == 0 {
            -0.06
        } else {
            HEAP_HIGH * (1. - r.powf(1.6)) * (0.88 + 0.12 * chance(47 + j, i))
        };
        vec3(p.x, grass(p) + up, p.y)
    };
    let top = vec3(heart.x, grass(heart) + HEAP_HIGH * 0.96, heart.y);
    let colour = |j: usize, i: usize| {
        let light = 1. + 0.22 * chance(53 + j, i);
        // The black soil came out first and lies at the bottom.
        soil(0.3 + 0.17 * j as f32, light)
    };
    for j in 0..5 {
        for i in 0..ROUND {
            m.brush(colour(j, i));
            if j == 4 {
                let points = [at(j, i), at(j, i + 1), top];
                let out = (points[1] - points[0]).cross(points[2] - points[0]);
                let out = if out.y < 0. { -out } else { out };
                m.face(points, out.normalize(), points.map(|p| p.xz()));
                continue;
            }
            let points = [at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)];
            let out = (points[2] - points[0]).cross(points[3] - points[1]);
            let out = if out.y < 0. { -out } else { out };
            m.face(points, out.normalize(), points.map(|p| p.xz()));
        }
    }
}

/// A block with a back to it, for one can walk round these.
fn lump(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span) {
    block(m, w, u, y, d);
    let back = Wall::new(w.at(0., 0., d[0]), -w.out);
    panel(m, &back, [-u[1], -u[0]], y, 0., 1.);
}

/// Lumps that rolled off the heap and fell from the spade.
fn clods(m: &mut Carving, grass: &dyn Fn(Vec2) -> f32) {
    for i in 0..22 {
        let turn = TAU * (0.5 + 0.5 * chance(71, i));
        let (sin, cos) = turn.sin_cos();
        let far = 0.98 + 0.30 * (0.5 + 0.5 * chance(73, i));
        let p = Vec2::from_array(HEAP) + vec2(cos * HEAP_HALF[0], sin * HEAP_HALF[1]) * far;
        let size = 0.028 + 0.018 * chance(79, i);
        let w = Wall::new(
            vec3(p.x, grass(p), p.y),
            vec3(sin, 0.35 * chance(83, i), cos),
        );
        m.brush(soil(0.5 + 0.5 * chance(89, i), 1. + 0.15 * chance(97, i)));
        let half = [-size, size];
        lump(m, &w, half, [-0.02, size * 1.5], half);
    }
}

/// The turf was cut off first, and lies in two piles to go back on top.
fn sods(m: &mut Carving, grass: &dyn Fn(Vec2) -> f32) {
    for (k, [x, z, many]) in [[-148.86, -287.72, 3.], [-148.80, -287.26, 2.]]
        .into_iter()
        .enumerate()
    {
        for i in 0..many as usize {
            let turn = 0.07 * chance(61 + k, i);
            let w = Wall::new(vec3(x, grass(vec2(x, z)), z), yard::facing(turn));
            let low = -0.04 + 0.095 * i as f32;
            let half = 0.19 + 0.015 * chance(67 + k, i);
            let first = m.mesh.positions.len();
            m.brush(soil(0.1, 1.));
            lump(m, &w, [-half, half], [low, low + 0.085], [-0.14, 0.14]);
            for (n, colour) in m.mesh.normals[first..]
                .iter()
                .zip(&mut m.mesh.colors[first..])
            {
                if n[1] > 0.5 {
                    colour[0] = 0.115;
                    colour[1] = 0.17;
                    colour[2] = 0.09;
                }
            }
        }
    }
}

/// It stands in the heap, where it was left.
fn spade(b: &mut Batches, grass: &dyn Fn(Vec2) -> f32) {
    let foot = vec2(HEAP[0] + 0.24, HEAP[1] - 0.10);
    let foot = vec3(foot.x, grass(foot) + 0.27, foot.y);
    let way = vec3(-0.16, 1., -0.13).normalize();
    let side = way.cross(vec3(0.5, 0., 1.)).normalize();
    let face = side.cross(way);
    b.iron.brush([1., 1., 1.]);
    beam(
        &mut b.iron,
        [foot, foot + way * 0.27],
        [0.095, 0.007],
        face,
        3,
    );
    limb(
        &mut b.iron,
        foot + way * 0.25,
        foot + way * 0.40,
        [0.024, 0.02],
    );
    b.wood.brush([0.62, 0.52, 0.40]);
    limb(
        &mut b.wood,
        foot + way * 0.38,
        foot + way * 1.04,
        [0.018, 0.016],
    );
    let head = foot + way * 1.03;
    limb(
        &mut b.wood,
        head - side * 0.075,
        head + side * 0.075,
        [0.016, 0.016],
    );
}
