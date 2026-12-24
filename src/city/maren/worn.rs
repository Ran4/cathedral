//! What six hundred years have done to the walls: lime that has washed down over the stones,
//! what is left of the plaster, and a wall of field stones that is falling down.

use crate::city::{
    MeshData,
    cathedral::carve::{Carving, Span, Wall},
    ilvane::stone::{block, chance},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::TAU;

/// Old lime in the joints and on the stones.
const LIME: [f32; 3] = [1.02, 1., 0.95];

/// An uneven number from -1 to 1 that changes slowly from place to place, over a metre or two.
fn rough(p: Vec2) -> f32 {
    0.5 * (2.3 * p.x + 1.1 * p.y).sin()
        + 0.3 * (3.7 * p.y - 1.9 * p.x + 2.).sin()
        + 0.2 * (5.1 * p.x + 4.3 * p.y).sin()
}

/// Pales all of these walls: lime has run down them in broad streaks and filled the joints.
/// `much` of 1 would leave nothing else of a place. The walls follow the axes of the plan.
pub(in crate::city) fn washed(mesh: &mut MeshData, much: impl Fn(Vec3) -> f32) {
    for (place, colour) in mesh.positions.iter().zip(&mut mesh.colors) {
        let p = Vec3::from_array(*place);
        let run = 0.5 + 0.5 * rough(vec2((p.x + p.z) * 0.9, p.y * 0.22));
        let share = (much(p) * (0.45 + 0.85 * run)).clamp(0., 0.9);
        colour[0] += (LIME[0] - colour[0]) * share;
        colour[1] += (LIME[1] - colour[1]) * share;
        colour[2] += (LIME[2] - colour[2]) * share;
    }
}

/// What is left of the plaster round a place on a wall, as [along, up, half as wide, half as
/// tall]. It is thin, so that the largest stones come through it, and it ends in a ragged
/// line where they stand clear. It never goes where `inside` says no.
pub(in crate::city) fn limed(
    m: &mut Carving,
    w: &Wall,
    [u, y, wide, tall]: [f32; 4],
    inside: impl Fn(Vec2) -> bool,
    seed: usize,
) {
    const SIDES: usize = 34;
    let middle = vec2(u, y);
    let mut rim: Vec<Vec2> = Vec::new();
    for i in 0..SIDES {
        let turn = TAU * i as f32 / SIDES as f32;
        let (sin, cos) = turn.sin_cos();
        let wave = 0.17 * (2. * turn + seed as f32).sin() + 0.12 * (5. * turn).sin();
        let mut far = 0.86 + wave + 0.15 * chance(seed, i);
        let p = vec2(cos * wide, sin * tall);
        for _ in 0..16 {
            if !inside(middle + p * far) {
                far *= 0.86;
            }
        }
        rim.push(p * far);
    }
    scab(m, w, middle, &rim, wide.max(tall));
}

/// As `limed`, but as a thin coat comes off boards: in broad round flakes.
pub(in crate::city) fn flaked(
    m: &mut Carving,
    w: &Wall,
    [u, y, wide, tall]: [f32; 4],
    inside: impl Fn(Vec2) -> bool,
    seed: usize,
) {
    const SIDES: usize = 60;
    let middle = vec2(u, y);
    let [a, b, c] = [1, 2, 3].map(|k| TAU * chance(seed + 5, k));
    let mut rim: Vec<Vec2> = Vec::new();
    for i in 0..SIDES {
        let turn = TAU * i as f32 / SIDES as f32;
        let (sin, cos) = turn.sin_cos();
        let wave = 0.14 * (2. * turn + a).sin() + 0.08 * (3. * turn + b).sin();
        // Five bulges, and a notch between each two.
        let far = 0.80 + wave + 0.12 * (2.5 * turn + c).sin().abs();
        let p = vec2(cos * wide, sin * tall);
        // Where it would go too far it ends right at the edge, or it would be ragged there.
        let (mut low, mut high) = (0., far);
        if inside(middle + p * far) {
            low = far;
        }
        for _ in 0..12 {
            let half = (low + high) / 2.;
            if inside(middle + p * half) {
                low = half;
            } else {
                high = half;
            }
        }
        rim.push(p * low);
    }
    scab(m, w, middle, &rim, wide.max(tall));
}

/// A thin coat round `middle` out to `rim`, which is counted from there.
fn scab(m: &mut Carving, w: &Wall, middle: Vec2, rim: &[Vec2], size: f32) {
    let sides = rim.len();
    let rings = (size / 0.3).ceil() as usize;
    let place = |k: usize, i: usize| middle + rim[i % sides] * (1. - k as f32 / rings as f32);
    // Thick enough in the middle to hide the stones, and nothing at its edge.
    let deep = |k: usize, p: Vec2| {
        if k == 0 {
            0.002
        } else {
            0.036 + 0.012 * rough(p * 1.7)
        }
    };
    let normal = |p: Vec2| {
        let step = 0.05;
        let slope = vec2(
            rough((p + Vec2::X * step) * 1.7) - rough(p * 1.7),
            rough((p + Vec2::Y * step) * 1.7) - rough(p * 1.7),
        );
        let slope = slope * (0.012 / step);
        (w.out - w.along * slope.x - w.up * slope.y).normalize()
    };
    let brush = m.mesh.brush;
    for k in 0..rings {
        for i in 0..sides {
            let corners = [(k, i), (k, i + 1), (k + 1, i + 1), (k + 1, i)];
            let p = corners.map(|(k, i)| place(k, i));
            let tone = 1. + 0.09 * rough(p[0] * 0.8) - if k == 0 { 0.14 } else { 0. };
            m.mesh.brush = brush.map(|c| c * tone);
            let points = [
                w.at(p[0].x, p[0].y, deep(k, p[0])),
                w.at(p[1].x, p[1].y, deep(k, p[1])),
                w.at(p[2].x, p[2].y, deep(k + 1, p[2])),
                w.at(p[3].x, p[3].y, deep(k + 1, p[3])),
            ];
            m.smooth(points, p.map(&normal), p.map(|p| vec2(p.x, -p.y)));
        }
    }
    m.mesh.brush = brush;
}

/// Field stones in rough courses below a broken `line` and clear of the `gaps`
/// [u0, y0, u1, y1]. No two are alike, and none of them was ever cut.
pub(in crate::city) fn piled(
    m: &mut Carving,
    w: &Wall,
    [u, y]: [Span; 2],
    gaps: &[[f32; 4]],
    line: impl Fn(f32) -> f32,
    seed: usize,
) {
    let brush = m.mesh.brush;
    let shift = m.shift;
    m.shift = Vec2::ZERO;
    // The courses rise and fall as they go.
    let sway = |row: usize, u: f32| 0.045 * (u * 1.3 + 2.4 * row as f32).sin();
    let mut low = y[0];
    let mut row = 0;
    while low < y[1] {
        // The heaviest lie at the bottom.
        let grown = 0.06 * (1. - (low - y[0]) / 4.).clamp(0., 1.);
        let high = low + 0.225 + grown + 0.075 * chance(seed, row);
        let mut a = u[0] - 0.2 * (0.5 + 0.5 * chance(seed + 1, row));
        let mut i = 0;
        while a < u[1] - 0.1 {
            let k = seed + row * 17 + i;
            let z = a + 0.47 + 0.24 * chance(seed + 2 + row * 5, i);
            let (from, to) = (a.max(u[0]), z.min(u[1]));
            let free = gaps
                .iter()
                .all(|g| to <= g[0] || from >= g[2] || high <= g[1] || low >= g[3]);
            let over = (low + high) / 2. + 0.05 * chance(k, 3);
            if free && to - from > 0.14 && over < line((from + to) / 2.) {
                let corners = [
                    vec2(from, low + sway(row, from)),
                    vec2(to, low + sway(row, to)),
                    vec2(to, high + sway(row + 1, to)),
                    vec2(from, high + sway(row + 1, from)),
                ];
                let tone = 1. + 0.24 * chance(k, 5);
                let warm = 0.08 * chance(k, 7);
                m.mesh.brush = [
                    brush[0] * tone * (1. + warm),
                    brush[1] * tone,
                    brush[2] * tone * (1. - 1.4 * warm),
                    1.,
                ];
                cobble(m, w, corners, k);
            }
            a = z;
            i += 1;
        }
        low = high;
        row += 1;
    }
    m.shift = shift;
    m.mesh.brush = brush;
}

/// One of them, between these four corners, which have all worn off.
fn cobble(m: &mut Carving, w: &Wall, corners: [Vec2; 4], seed: usize) {
    let middle = (corners[0] + corners[1] + corners[2] + corners[3]) / 4.;
    // Each corner is broken off by its own measure.
    let mut rim: Vec<Vec2> = Vec::new();
    for i in 0..4 {
        let (last, here, next) = (corners[(i + 3) % 4], corners[i], corners[(i + 1) % 4]);
        let cut = 0.075 + 0.045 * chance(seed + 1, i);
        let dent = 0.010 + 0.014 * (0.5 + 0.5 * chance(seed + 4, i));
        for p in [here.lerp(last, cut), here.lerp(next, cut * 1.6)] {
            rim.push(p + (middle - p).normalize_or_zero() * dent);
        }
    }
    let out = 0.050 + 0.026 * chance(seed + 2, 1);
    let (bed, even) = block(seed);
    let picture = |p: Vec2| bed + (p - middle) * vec2(0.62, -0.62);
    let brush = m.mesh.brush;
    m.mesh.brush = brush.map(|c| c * even);
    // The face falls away to every side, more to some than to others.
    let tall = corners[0]
        .distance(corners[3])
        .min(corners[1].distance(corners[2]));
    let mut face = [Vec2::ZERO; 8];
    let mut deep = [0.; 8];
    for i in 0..8 {
        let far = (0.055 + 0.022 * chance(seed + 5, i)) * (tall / 0.24).min(1.);
        face[i] = rim[i] + (middle - rim[i]).normalize_or_zero() * far;
        deep[i] = out * (0.86 + 0.24 * chance(seed + 6, i));
    }
    let lean = |p: Vec2, much: f32| {
        let way = (p - middle).normalize_or_zero() * much;
        (w.out + w.along * way.x + w.up * way.y).normalize()
    };
    for i in 0..8 {
        let j = (i + 1) % 8;
        let points = [
            w.at(rim[i].x, rim[i].y, -0.004),
            w.at(rim[j].x, rim[j].y, -0.004),
            w.at(face[j].x, face[j].y, deep[j]),
            w.at(face[i].x, face[i].y, deep[i]),
        ];
        let normals = [
            lean(rim[i], 1.),
            lean(rim[j], 1.),
            lean(face[j], 0.3),
            lean(face[i], 0.3),
        ];
        let uv = [rim[i], rim[j], face[j], face[i]].map(&picture);
        m.smooth(points, normals, uv);
    }
    let tilt = vec2(chance(seed + 7, 1), chance(seed + 7, 2)) * 0.13;
    let normal = (w.out + w.along * tilt.x + w.up * tilt.y).normalize();
    let top = w.at(middle.x, middle.y, out);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let points = [
            w.at(face[i].x, face[i].y, deep[i]),
            w.at(face[j].x, face[j].y, deep[j]),
            top,
        ];
        m.face(points, normal, [face[i], face[j], middle].map(&picture));
    }
    m.mesh.brush = brush;
}

/// A loose stone that lies on something: its middle, half its size, and how it is turned.
pub(in crate::city) fn lump(m: &mut Carving, at: Vec3, half: Vec3, turn: f32, seed: usize) {
    const SIDES: usize = 7;
    let (bed, even) = block(seed);
    let brush = m.mesh.brush;
    m.mesh.brush = brush.map(|c| c * even);
    let shift = m.shift;
    m.shift = Vec2::ZERO;
    let rings = [[0.88, -0.7], [1., 0.05], [0.74, 0.72], [0., 1.]];
    let place = |k: usize, i: usize| {
        let i = i % SIDES;
        let around = turn + TAU * i as f32 / SIDES as f32;
        let far = rings[k][0] * (1. + 0.20 * chance(seed + k, i));
        let high = rings[k][1] + 0.12 * chance(seed + 5, i + k);
        let (sin, cos) = around.sin_cos();
        vec3(cos * far, if k == 3 { 1. } else { high }, sin * far)
    };
    for k in 0..3 {
        for i in 0..SIDES {
            let corners = [(k, i), (k, i + 1), (k + 1, i + 1), (k + 1, i)];
            let p = corners.map(|(k, i)| place(k, i));
            let normals = p.map(|p| (p / half).normalize());
            let uv = p.map(|p| bed + vec2(p.x + 0.4 * p.z, p.y) * 0.14);
            m.smooth(p.map(|p| at + p * half), normals, uv);
        }
    }
    m.shift = shift;
    m.mesh.brush = brush;
}
