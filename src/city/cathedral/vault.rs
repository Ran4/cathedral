//! Vaults for the inside of the Lanthorn: webs of stone between round ribs.

use super::carve::*;
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::TAU;

/// How far a vault rises over half its span, before it is stretched to fit its bay.
const LIFT: f32 = 1.06;
/// The two arcs of its profile have this radius and their centres on the springing line.
const RADIUS: f32 = (1. + LIFT * LIFT) / 2.;
const STEPS: usize = 8;

/// Half the width of a vault at a share of its height: 1 at the springing, 0 at the crown.
fn girth(share: f32) -> f32 {
    (RADIUS * RADIUS - LIFT * LIFT * share * share)
        .max(0.)
        .sqrt()
        - (RADIUS - 1.)
}

/// The share of its height at which a vault is that wide.
pub(super) fn height(wide: f32) -> f32 {
    let x = wide + RADIUS - 1.;
    (RADIUS * RADIUS - x * x).max(0.).sqrt() / LIFT
}

/// From a springing up to the crown.
pub(super) fn leap(foot: Vec3, crown: Vec3) -> Vec<Vec3> {
    let top = (LIFT / RADIUS).asin();
    (0..=STEPS)
        .map(|i| {
            let share = RADIUS * (top * i as f32 / STEPS as f32).sin() / LIFT;
            let at = crown + (foot - crown) * girth(share);
            at.with_y(foot.y + (crown.y - foot.y) * share)
        })
        .collect()
}

/// From one springing over the crown and down to the other.
pub(super) fn arch(a: Vec3, b: Vec3, crown: Vec3) -> Vec<Vec3> {
    let down = leap(b, crown);
    leap(a, crown)
        .into_iter()
        .chain(down.into_iter().rev().skip(1))
        .collect()
}

/// A curved surface between two rows of points, seen from `eye`. Its courses run from one
/// row to the other.
pub(super) fn web(m: &mut Carving, a: &[Vec3], b: &[Vec3], eye: Vec3) {
    let n = a.len();
    let normal = |row: &[Vec3], i: usize| {
        let along = row[(i + 1).min(n - 1)] - row[i.saturating_sub(1)];
        let j = i.clamp(1, n - 2);
        let normal = along.cross(b[j] - a[j]).normalize_or(Vec3::NEG_Y);
        if normal.dot(eye - row[i]) < 0. {
            -normal
        } else {
            normal
        }
    };
    let middle = n / 2;
    let across = (b[middle] - a[middle]).normalize_or(Vec3::X);
    let mut run = 0.;
    for i in 0..n - 1 {
        let step = a[i].distance(a[i + 1]).max(b[i].distance(b[i + 1]));
        m.smooth(
            [a[i], b[i], b[i + 1], a[i + 1]],
            [
                normal(a, i),
                normal(b, i),
                normal(b, i + 1),
                normal(a, i + 1),
            ],
            [
                vec2(a[i].dot(across), -run),
                vec2(b[i].dot(across), -run),
                vec2(b[i + 1].dot(across), -run - step),
                vec2(a[i + 1].dot(across), -run - step),
            ],
        );
        run += step;
    }
}

/// A round rib through a row of points. What of it lies against the vault is left out.
pub(super) fn cord(m: &mut Carving, path: &[Vec3], r: f32) {
    const SIDES: usize = 6;
    let n = path.len();
    let first = (path[1] - path[0]).normalize();
    let across = (path[n / 3] - path[0])
        .cross(path[2 * n / 3] - path[0])
        .normalize_or(first.any_orthonormal_vector());
    let mut run = 0.;
    for i in 0..n - 1 {
        let [p, q] = [i, i + 1].map(|i| {
            let way = path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)];
            across.cross(way.normalize())
        });
        let step = path[i].distance(path[i + 1]);
        for k in 0..SIDES {
            let [s, t] = [k, k + 1].map(|k| Vec2::from_angle(TAU * k as f32 / SIDES as f32));
            let way = |over: Vec3, turn: Vec2| across * turn.x + over * turn.y;
            let normals = [way(p, s), way(p, t), way(q, t), way(q, s)];
            if normals.iter().all(|n| n.y > 0.4) {
                continue;
            }
            let (u, v) = (k as f32 * r, (k + 1) as f32 * r);
            m.smooth(
                [
                    path[i] + normals[0] * r,
                    path[i] + normals[1] * r,
                    path[i + 1] + normals[2] * r,
                    path[i + 1] + normals[3] * r,
                ],
                normals,
                [
                    vec2(u, -run),
                    vec2(v, -run),
                    vec2(v, -run - step),
                    vec2(u, -run - step),
                ],
            );
        }
        run += step;
    }
}

/// A level circle for [`cord`].
pub(super) fn circle(middle: Vec3, radius: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
            middle + vec3(cos, 0., sin) * radius
        })
        .collect()
}

/// One bay of ribbed vault over a rectangle, from the springing `y[0]` to the crown: four
/// webs, two ribs from corner to corner, one along each ridge, and a boss.
pub(super) fn bay(webs: &mut Carving, m: &mut Carving, x: Span, z: Span, y: Span, r: f32) {
    let crown = vec3((x[0] + x[1]) / 2., y[1], (z[0] + z[1]) / 2.);
    let eye = crown.with_y(y[0]);
    for px in x {
        for pz in z {
            let corner = vec3(px, y[0], pz);
            let groin = leap(corner, crown);
            for middle in [vec3(px, y[1], crown.z), vec3(crown.x, y[1], pz)] {
                web(webs, &groin, &leap(corner, middle), eye);
            }
            cord(m, &groin, r);
        }
    }
    let ends = [
        [crown.with_x(x[0]), crown.with_x(x[1])],
        [crown.with_z(z[0]), crown.with_z(z[1])],
    ];
    for ridge in ends {
        cord(m, &ridge, r * 0.55);
    }
    let boss = [[0., -3.2], [1.5, -2.8], [2.6, -1.4], [2.6, -0.4], [1.8, 0.]];
    lathe(m, crown, &boss.map(|[wide, y]| [wide * r, y * r]), 8);
}
