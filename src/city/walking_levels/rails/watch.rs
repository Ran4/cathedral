//! The Bellstand stair in side elevation. On all three flights the uphill
//! end is at smaller Z. Cut each end plumb, including at the change in pitch.
use super::super::{
    joinery::{face, wrap},
    layout::{MID, WATCH},
};
use super::{Builder, Run, Strip, TOP, Vec2, WIDTH, at, beam, block};
use crate::city::MeshData;
use bevy::math::Vec3;
use std::ops::Range;

/// Hands follow the top arris round the bend. Fade the exposed oak down
/// the same timber towards the outside flight, leaving its underside dark.
pub(super) fn rubbed_end(mesh: &mut MeshData, start: usize, p: Strip, top: f32) {
    for (&[x, y, _], tint) in mesh.positions[start..]
        .iter()
        .zip(&mut mesh.colors[start..])
    {
        let rub = (x - p.x0) / p.length(true) * (1. - (top - y) * 5.);
        tint[0] *= 1. + 1.08 * rub;
        tint[1] *= 1. + 1.34 * rub;
        tint[2] *= 1. + 1.45 * rub;
    }
}

/// Square heel and head, with broad stopped chamfers between. The shoulders
/// stay inside the old post and the oak pin ends inside the iron strap width.
pub(super) fn newel(b: &mut Builder<'_>, post: Strip, bed: f32, head: f32) {
    let foot = bed + 0.12;
    let neck = head - 0.18;
    b.oak_tint(1.38);
    block(b.wood, post, bed, foot, 0.);
    b.oak_tint(2.18);
    block(b.wood, post, neck, head, 0.);
    let corners = post.corners();
    let shaft = |p, q| [at(p, foot), at(p, neck), at(q, neck), at(q, foot)];
    for i in 0..4 {
        let a = corners[i];
        let c = corners[(i + 1) % 4];
        let d = corners[(i + 2) % 4];
        let end = c.lerp(a, 0.19);
        face(b.wood, shaft(a.lerp(c, 0.19), end), 0.84);
        face(b.wood, shaft(end, c.lerp(d, 0.19)), 1.13);
    }
    let pin = Strip {
        z0: post.z0 - 0.004,
        z1: post.z1 + 0.004,
        ..post.slice(true, 0.045, 0.089)
    };
    b.oak_tint(1.04);
    block(b.wood, pin, neck + 0.034, neck + 0.078, 0.005);
}

/// Carry the worn bevel round the diagonal without projecting into the
/// opening. The lower shoulder keeps the full section of the original seat.
fn elbow(b: &mut Builder<'_>, a: Vec3, end: Vec3, width: f32, depth: f32) {
    let axis = (end - a).normalize();
    let side = axis.cross(Vec3::Y).normalize();
    let up = side.cross(axis);
    let rim = |height: f32, cut: f32| {
        let half = side * (0.5 * width - cut);
        let rise = up * height;
        [a - half, end - half, end + half, a + half].map(|p| p + rise)
    };
    let bed = rim(-0.5 * depth, 0.);
    let shoulder = rim(0.5 * depth - 0.022, 0.);
    let mut crown = rim(0.5 * depth, 0.022);
    b.oak_tint(2.85);
    face(b.wood, bed, 0.63);
    wrap(b.wood, bed, shoulder, 0.86);
    wrap(b.wood, shoulder, crown, 1.14);
    crown.reverse();
    face(b.wood, crown, 1.);
}

/// A pitched course with an optional level bed. Leave a small V at the end
/// joint while taking a much broader bevel off the two working edges.
fn course(mesh: &mut MeshData, p: Strip, bed: [f32; 2], top: [f32; 2], bevel: f32) {
    let plane = |strip: Strip, [low, high]: [f32; 2], drop: f32| {
        strip.corners().map(|q| {
            let t = (p.z1 - q.y) / p.length(false);
            at(q, low + (high - low) * t - drop)
        })
    };
    let bottom = plane(p, bed, 0.);
    let rim = plane(p, top, bevel);
    let inner = p.slice(true, bevel, p.length(true) - bevel);
    let joint = bevel * 0.27;
    let mut crown = plane(inner.slice(false, joint, p.length(false) - joint), top, 0.);
    face(mesh, bottom, 0.68);
    wrap(mesh, bottom, rim, 0.86);
    wrap(mesh, rim, crown, 1.16);
    crown.reverse();
    face(mesh, crown, 1.);
}

pub(super) fn parapet(b: &mut Builder<'_>, run: Run, side: bool, first: usize) {
    // Keep the paired collision contacts and their original heights.
    // The stone shaft is narrower than its coping, clear of the tread ends.
    let end = run.count();
    let crown = |i: usize| {
        if i == end {
            (if run == Run::Porch { MID } else { WATCH }) + TOP
        } else {
            run.tread(i).y + TOP
        }
    };
    for i in (first..end).step_by(2) {
        let next = (i + 2).min(end);
        let p = run.edge(side, i, next);
        let base = run.tread(i).y;
        p.solid(b.world, base, crown(next - 1));
        let wear = ((i * 3 + 2) % 7) as f32 * 0.022;
        b.stone.set_brush([0.60 + wear, 0.57 + wear, 0.53 + wear]);
        let shaft = p.slice(true, 0.012, WIDTH - 0.012);
        let foot = shaft.corners().map(|q| at(q, base));
        let mut head = shaft.corners().map(|q| {
            let y = if q.y == shaft.z1 {
                crown(i)
            } else {
                crown(next)
            };
            at(q, y - 0.126)
        });
        face(b.stone, foot, 0.62);
        wrap(b.stone, foot, head, 0.94);
        head.reverse();
        face(b.stone, head, 1.);
    }

    // Long capstones bridge the upright joints. Break the low coping at
    // step 16, where the going changes from 42 to 32 cm at the portal.
    let joints: &[usize] = if run == Run::Porch {
        &[9, 12, 15, 16, 18, 20]
    } else {
        &[0, 3, 5, 9, 12, 16, 18, 21]
    };
    for pair in joints.windows(2) {
        let (i, next) = (pair[0], pair[1]);
        let top = [crown(i), crown(next)];
        let wear = ((i * 5 + 2) % 9) as f32 * 0.014;
        b.stone.set_brush([0.86 + wear, 0.82 + wear, 0.74 + wear]);
        course(
            b.stone,
            run.edge(side, i, next),
            top.map(|y| y - 0.138),
            top,
            0.021,
        );
    }
    if run == Run::Porch && !side {
        // The coping and the crosswalk meet at a re-entrant corner.
        // Bed the rail diagonally across the angle, over the void.
        let corner = run.rail_point(side, end);
        elbow(
            b,
            at(corner + Vec2::Y * 0.083, MID + TOP - 0.105),
            at(corner - Vec2::new(WIDTH, WIDTH * 0.5), MID + TOP - 0.063),
            0.114,
            0.112,
        );
    }
}

pub(super) fn handrail(
    b: &mut Builder<'_>,
    run: Run,
    side: bool,
    steps: Range<usize>,
    [low, high]: [f32; 2],
) {
    let p = run.edge(side, steps.start, steps.end);
    let len = p.length(false);
    let rise = high - low;
    let axis = |z: f32| low + rise * ((p.z1 - z) / len);
    let porch = run == Run::Porch;
    // House the grip in the head of the post without coplanar side faces.
    let span = p.slice(true, 0.006, WIDTH - 0.006);
    let span = if porch {
        span
    } else {
        span.slice(false, 0.132, len)
    };
    let half = if porch { 0.078 } else { 0.083 };
    // At the portal the oak dies flush into the first capstone. On the
    // upper flights the end is cut back into the head of the newel.
    let grip = [low, if porch { high - half } else { axis(span.z0) }];
    b.oak_tint(1.70);
    course(
        b.wood,
        span,
        grip.map(|y| y - half),
        grip.map(|y| y + half),
        0.033,
    );
    if porch {
        // Slender forged standards are pinned into the fourth and seventh
        // stones, below the continuous grip. A body overlapping a pin is
        // already stopped by that step or grip, including on side approach.
        // Like the forked balusters, the ironwork leaves the bay open to rays.
        for i in steps.step_by(3) {
            let edge = run.edge(side, i, i + 1);
            let lug = edge.slice(false, 0.20, 0.37);
            let foot = lug.centre();
            let y = run.tread(i).y;
            let z = foot.y - 0.35;
            block(b.iron, lug, y, y + 0.071, 0.013);
            beam(
                b.iron,
                at(foot, y + 0.04),
                at(foot, axis(foot.y)),
                0.053,
                0.063,
            );
            beam(
                b.iron,
                at(foot, y + 0.78),
                at(Vec2::new(foot.x, z), axis(z)),
                0.037,
                0.044,
            );
            block(
                b.iron,
                lug.slice(true, 0.026, WIDTH - 0.026),
                y + 0.70,
                y + 0.78,
                0.009,
            );
        }
        return;
    }

    // Seat the sawn end on the final post. The two inside rails turn over
    // the well, the outside one runs straight on along the landing edge.
    let head = p.slice(false, 0., 0.238);
    b.oak_tint(1.32);
    block(b.wood, head, high - 0.161, high + 0.012, 0.026);
    block(b.iron, head, high - 0.206, high - 0.161, 0.006);
    let turn = match (run, side) {
        (Run::Tower, _) => -WIDTH,
        (Run::Outside, true) => WIDTH,
        _ => 0.,
    };
    let x = p.centre().x;
    let upper = Vec2::new(x + turn, p.z0 - WIDTH * 0.5);
    let lower = Vec2::new(x + turn, p.z1 + WIDTH * 0.5);
    b.oak_tint(1.53);
    if turn != 0. {
        beam(
            b.wood,
            at(head.centre(), high - 0.092),
            at(upper, high - 0.063),
            0.114,
            0.117,
        );
    }
    let foot = at(lower, low - 0.205 - 0.063);
    let toe = at(Vec2::new(x, p.z1 - 0.075), low + 0.025);
    if run == Run::Tower {
        elbow(b, foot, toe, 0.115, 0.126);
    } else {
        beam(b.wood, foot, toe, 0.115, 0.126);
    }
}
