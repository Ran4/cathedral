//! What stands behind the west front, so that it is no stage set: the west block between
//! the towers, the high walls and roofs of the nave, and the walls of the side aisles.

use super::{
    Works,
    carve::*,
    west_front::{B2, B4, GROUND, LEDGE, Lancet, framed, front, parapet},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};

/// The outside of the high wall, clear of the vault and the old clerestory within.
pub(super) const HIGH_WALL: f32 = 14.9;
/// The aisle walls stand where they always stood.
const AISLE_WALL: f32 = 45.;
/// The west block, from the back to the front.
pub(super) const BLOCK: Span = [65., 78.];
const BLOCK_TOP: f32 = 40.3;
/// The north aisle has a flat roof of lead from here on, for the feet of the scaffold.
const TERRACE_Z: f32 = 62.;
/// Where the high walls run into the drum.
const DRUM_Z: f32 = -7.;
/// The choir, from the transept to the start of the apse and to the end of its aisles.
pub(super) const CHOIR: Span = [-40., -82.];
pub(super) const AISLES_END: f32 = -96.05;

pub(super) fn build(b: &mut Works) {
    for side in [-1., 1.] {
        west_block(b, side);
        long_wall(b, side, &[65.1, 56., 48., 40., 32., 24., 16., 8., 0.]);
        long_wall(b, side, &[-46., -54., -62., -70., -76., -82.]);
        flyers(
            b,
            side,
            &[56., 48., 40., 32., 24., 16., 8., -54., -62., -70., -76.],
        );
        roofs(b, side);
        aisle_wall(b, side);
    }
    let ridge = Wall::new(Vec3::ZERO, Vec3::X);
    for run in [[-78.6, 0.], [46., 82.]] {
        block(&mut b.fine, &ridge, run, [54.6, 55.], [-0.16, 0.16]);
    }
}

/// A stretch of a wall that faces north or south, from one `z` to another.
fn stretch(side: f32, z: Span) -> Span {
    beside(0., -side, z)
}

fn west_block(b: &mut Works, side: f32) {
    let rear = &Wall::new(Vec3::ZERO, Vec3::NEG_Z);
    let m = &mut b.stone;
    m.brush(DEEP);
    let u = stretch(side, [B2[1], B4[1]]);
    panel(m, rear, u, [17., LEDGE], -78., 1.8);
    cheek(m, &front(), side * B4[1], [17.9, LEDGE], [78., 79.], side);
    m.brush(WARM);

    let flank = Wall::new(vec3(side * B2[1], 0., 0.), Vec3::X * side);
    let back = Wall::new(Vec3::Z * BLOCK[0], Vec3::NEG_Z);
    for (w, u, foot, arches) in [
        (flank, stretch(side, BLOCK), 19.5, 8),
        (back, stretch(side, [HIGH_WALL - 0.3, B2[1]]), 27.5, 5),
    ] {
        // Clear of the vaults of the aisle.
        panel(&mut b.stone, &w, u, [17.3, BLOCK_TOP], 0., 1.6);
        let g = &mut b.fine;
        moulding(g, &w, u, [39., BLOCK_TOP], 0., 0.5, CORNICE);
        parapet(g, &w, u, [BLOCK_TOP, BLOCK_TOP + 1.35], 0.3, arches);
        for [a, e] in split([u[0] + 0.6, u[1] - 0.6], 4.4) {
            framed(b, &w, [a + 0.25, e - 0.25], [foot, 37.8], 0., false);
        }
    }
    let u = beside(0., side, [14.2, B2[1] + 0.3]);
    sheet(
        &mut b.lead,
        vec3(u[0], BLOCK_TOP + 0.3, BLOCK[0] - 0.2),
        Vec3::X * (u[1] - u[0]),
        Vec3::Z * 14.,
        Vec3::Y,
    );
}

/// Bays of clerestory windows with a narrow buttress between each and the next.
/// `ends` runs along the wall.
pub(super) fn high_wall(b: &mut Works, w: &Wall, ends: &[f32]) {
    for pair in ends.windows(2) {
        let u = [pair[0], pair[1]];
        Lancet {
            c: (u[0] + u[1]) / 2.,
            half: 1.9,
            sill: 28.6,
            spring: 33.2,
            rise: 3.2,
            deep: 0.5,
            louvres: false,
        }
        .cut(b, w, [u, [17.5, 38.2]], 0.);
    }
    for x in &ends[1..ends.len() - 1] {
        let m = &mut b.stone;
        let pier = [x - 0.5, x + 0.5];
        footed(m, w, pier, [17.5, 36.2], [0., 0.9]);
        slope(m, w, pier, [36.2, 37.6], [0., 0.9], 0.);
    }
    let g = &mut b.fine;
    let u = [ends[0], ends[ends.len() - 1]];
    stain(&mut b.soot, w, u, [36.5, 38.], 0.);
    moulding(g, w, u, [38., 39.3], 0., 0.6, CORNICE);
    corbels(g, w, u, 38., 0.);
}

/// The high wall of the nave or the choir on one side, from its bays along z.
fn long_wall(b: &mut Works, side: f32, bays: &[f32]) {
    let w = &Wall::new(vec3(side * HIGH_WALL, 0., 0.), Vec3::X * side);
    let mut ends: Vec<f32> = bays.iter().map(|&z| -side * z).collect();
    if ends[0] > ends[1] {
        ends.reverse();
    }
    high_wall(b, w, &ends);
}

/// Two leaps of flying buttress to every pier of the high wall: from the aisle wall to a
/// pier that stands through the aisle roof, and from there to the wall under the cornice.
fn flyers(b: &mut Works, side: f32, bays: &[f32]) {
    const HALF: f32 = 0.42;
    // Where the two piers stand, how high their shafts go and their pinnacles.
    const OUTER: (f32, f32, f32) = (44.2, 26.5, 33.5);
    const INNER: (f32, f32, f32) = (30., 32.5, 40.);
    for &z in bays {
        let w = &Wall::new(Vec3::Z * z, Vec3::Z);
        for ((x, top, tip), foot) in [(OUTER, 15.), (INNER, 20.)] {
            let at = w.at(side * x, 0., 0.);
            for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
                let deep = if out.x == 0. { HALF + 0.12 } else { 0.95 };
                let wide = if out.x == 0. { 0.95 } else { HALF + 0.12 };
                let face = Wall::new(at, out);
                panel(&mut b.stone, &face, [-wide, wide], [foot, top], deep, 1.6);
                let g = &mut b.fine;
                let lip = [-wide - 0.08, wide + 0.08];
                moulding(g, &face, lip, [top - 0.4, top], deep, 0.14, STRING);
                gablet(
                    g,
                    &face,
                    0.,
                    wide,
                    [top, top + wide * 1.9],
                    deep - 0.3,
                    0.34,
                );
            }
            Pinnacle {
                half: HALF,
                foot: top,
                shaft: 2.,
                top: tip,
                buds: 4,
                size: 0.24,
            }
            .raise(&mut b.fine, at);
        }
        let head = OUTER.0 - 0.9;
        flyer(
            b,
            w,
            side,
            [vec2(head, 25.2), vec2(INNER.0 + 0.9, 30.6)],
            HALF,
        );
        let high = HIGH_WALL + 0.85;
        flyer(
            b,
            w,
            side,
            [vec2(INNER.0 - 0.9, 31.6), vec2(high, 35.9)],
            HALF,
        );
    }
}

/// One leap: a straight raking top from `ends[0]` up to `ends[1]` over half an arch. The
/// wall `w` stands across the nave, with `u` = x.
pub(super) fn flyer(b: &mut Works, w: &Wall, side: f32, ends: [Vec2; 2], half: f32) {
    let [low, high] = ends;
    let span = low.x - high.x;
    let rim = |t: f32| {
        let top = low.lerp(high, t);
        // Thick at both ends, slender over the middle of the leap.
        let sag = 0.75 + 3.4 * (1. - t).powf(2.6) + 0.9 * t.powf(3.);
        [vec2(side * top.x, top.y), vec2(side * top.x, top.y - sag)]
    };
    let ridge = (high - low).perp().normalize();
    let ridge = vec3(side * ridge.x, ridge.y, 0.) * ridge.y.signum();
    for [s, t] in split([0., 1.], 1.1 / span) {
        let ([a, c], [e, g]) = (rim(s), rim(t));
        let m = &mut b.stone;
        for face in [-1., 1.] {
            m.face(
                [a, e, g, c].map(|p| w.at(p.x, p.y, half * face)),
                w.out * face,
                [a, e, g, c].map(|p| vec2(p.x, -p.y)),
            );
        }
        for (p, q, normal) in [(a, e, ridge), (c, g, -ridge)] {
            m.face(
                [
                    w.at(p.x, p.y, -half),
                    w.at(q.x, q.y, -half),
                    w.at(q.x, q.y, half),
                    w.at(p.x, p.y, half),
                ],
                normal,
                [
                    vec2(0., p.x),
                    vec2(0., q.x),
                    vec2(2. * half, q.x),
                    vec2(2. * half, p.x),
                ],
            );
        }
    }
    // A coping along the top.
    let [a, e] = [rim(0.)[0], rim(1.)[0]];
    let edge = [
        vec2(-0.1, half),
        vec2(-0.02, half + 0.12),
        vec2(0.2, half + 0.12),
        vec2(0.2, -half - 0.12),
        vec2(-0.02, -half - 0.12),
        vec2(-0.1, -half),
    ];
    let path = if side > 0. { [e, a] } else { [a, e] };
    sweep(&mut b.fine, w, &path, &edge);
}

fn roofs(b: &mut Works, side: f32) {
    let lead = &mut b.lead;
    let (reach, rise) = (15.6, 15.6);
    // It ends within the walls of the drum, short of the dome over the crossing.
    let nave = split([78.75, DRUM_Z + 2.], 22.);
    let choir = split([CHOIR[0], CHOIR[1]], 22.);
    for [z0, z1] in nave.into_iter().chain(choir) {
        sheet(
            lead,
            vec3(side * reach, 39.2, z0),
            vec3(-side * reach, rise, 0.),
            Vec3::Z * (z1 - z0),
            vec3(side * rise, reach, 0.),
        );
    }
    // To the south there is no scaffold, and the leaning roof goes on to the tower.
    let end = if side < 0. { BLOCK[0] } else { TERRACE_Z };
    let (eaves, run, rise) = (AISLE_WALL + 0.3, AISLE_WALL + 0.3 - HIGH_WALL, 8.6);
    let nave = split([end, DRUM_Z + 1.], 23.);
    let choir = split([CHOIR[0], AISLES_END], 23.);
    for [z0, z1] in nave.into_iter().chain(choir) {
        sheet(
            lead,
            vec3(side * eaves, 18.2, z0),
            vec3(-side * run, rise, 0.),
            Vec3::Z * (z1 - z0),
            vec3(side * rise, run, 0.),
        );
    }
    sheet(
        lead,
        vec3(side * (HIGH_WALL - 0.3), 17.785, TERRACE_Z),
        Vec3::X * side * 30.4,
        Vec3::Z * 16.8,
        Vec3::Y,
    );
    // The end of the leaning roof, over the terrace.
    let points = [
        vec2(45.3, 17.7),
        vec2(HIGH_WALL, 17.7),
        vec2(HIGH_WALL, 26.8),
        vec2(45.3, 18.2),
    ];
    b.stone.face(
        points.map(|p| vec3(side * p.x, p.y, end)),
        Vec3::Z,
        points.map(|p| vec2(p.x, -p.y)),
    );
}

/// The outer skin of the side aisles, nave and choir: buttresses, chapel windows, a cornice.
/// The transept breaks it.
fn aisle_wall(b: &mut Works, side: f32) {
    let w = &Wall::new(vec3(side * AISLE_WALL, 0., 0.), Vec3::X * side);
    const TOP: f32 = 16.9;
    // The bays of the vaults within, so that no pier there stands before a window.
    let nave = [78.2, 72., 56., 40., 24., 8., -7.];
    let choir = [-39., -54., -70., -82., AISLES_END];
    for ends in [&nave[..], &choir[..]] {
        for pair in ends.windows(2) {
            let bay = stretch(side, [pair[0], pair[1]]);
            let middle = (bay[0] + bay[1]) / 2.;
            let mut piers = vec![-side * pair[1].max(AISLES_END + 0.65)];
            if bay[1] - bay[0] > 11. {
                piers.push(middle);
                for u in [[bay[0], middle], [middle, bay[1]]] {
                    let window = Lancet {
                        c: (u[0] + u[1]) / 2.,
                        half: 1.7,
                        sill: 4.6,
                        spring: 10.4,
                        rise: 3.,
                        deep: 0.5,
                        louvres: false,
                    };
                    window.cut(b, w, [u, [GROUND, TOP]], 0.);
                    let hood = Arch::new(window.c, 1.7, 10.4, 3.).curve(0.75, 7);
                    sweep(&mut b.thin, w, &hood, &roll(0., 0.18, -0.02, 0.18));
                }
            } else {
                panel(&mut b.stone, w, bay, [GROUND, TOP], 0., 1.5);
            }
            for x in piers {
                let m = &mut b.stone;
                let pier = [x - 0.65, x + 0.65];
                footed(m, w, pier, [GROUND, 14.4], [0., 0.34]);
                slope(m, w, pier, [14.4, 15.6], [0., 0.34], 0.);
                gablet(&mut b.fine, w, x, 0.64, [14.2, 16.2], 0.2, 0.22);
            }
        }
        let g = &mut b.fine;
        let u = stretch(side, [ends[0], ends[ends.len() - 1]]);
        stain(&mut b.soot, w, u, [13.6, TOP], 0.);
        moulding(g, w, u, [TOP, 18.2], 0., 0.55, CORNICE);
        corbels(g, w, u, TOP, 0.);
        moulding(g, w, u, [1.2, 1.5], 0., 0.2, STRING);
    }
}

/// A slope of roof from a corner at the eaves: `up` the slope and `along` it. The rows of
/// slate lie across the fall.
pub(super) fn sheet(m: &mut Carving, corner: Vec3, up: Vec3, along: Vec3, normal: Vec3) {
    let (high, long) = (up.length(), along.length());
    for [s0, s1] in split([0., 1.], 5. / high) {
        for [t0, t1] in split([0., 1.], 5. / long) {
            let points = [vec2(t0, s0), vec2(t1, s0), vec2(t1, s1), vec2(t0, s1)];
            m.face(
                points.map(|p| corner + along * p.x + up * p.y),
                normal,
                points.map(|p| vec2(p.x * long, -p.y * high)),
            );
        }
    }
}
