//! What stands behind the west front, so that it is no stage set: the west block between
//! the towers, the high walls and roofs of the nave, and the walls of the side aisles.

use super::{
    Works,
    carve::*,
    west_front::{B2, B4, LEDGE, Lancet, framed, front, parapet},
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
pub(super) const BLOCK: Span = [65., 78.7];
const BLOCK_TOP: f32 = 40.3;
/// The side aisle has a flat roof of lead here, for the feet of the scaffold.
const TERRACE_Z: f32 = 62.;
/// Where the high walls run into the drum.
const DRUM_Z: f32 = -7.;

pub(super) fn build(b: &mut Works) {
    for side in [-1., 1.] {
        west_block(b, side);
        high_wall(b, side);
        roofs(b, side);
        aisle_wall(b, side);
    }
    let ridge = Wall::new(Vec3::ZERO, Vec3::X);
    let run = [-78.6, 8.];
    block(&mut b.fine, &ridge, run, [54.6, 55.], [-0.16, 0.16]);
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
        panel(&mut b.stone, &w, u, [17., BLOCK_TOP], 0., 1.6);
        let g = &mut b.fine;
        moulding(g, &w, u, [39., BLOCK_TOP], 0., 0.5, CORNICE);
        parapet(g, &w, u, [BLOCK_TOP, BLOCK_TOP + 1.35], 0.3, arches);
        for [a, e] in split([u[0] + 0.6, u[1] - 0.6], 4.4) {
            framed(b, &w, [a + 0.25, e - 0.25], [foot, 37.8], 0., false);
        }
    }
    let u = beside(0., side, [14.2, B2[1] + 0.2]);
    sheet(
        &mut b.lead,
        vec3(u[0], BLOCK_TOP + 0.3, BLOCK[0] - 0.2),
        Vec3::X * (u[1] - u[0]),
        Vec3::Z * 14.,
        Vec3::Y,
    );
}

/// Nine bays of clerestory windows between narrow buttresses.
fn high_wall(b: &mut Works, side: f32) {
    let w = &Wall::new(vec3(side * HIGH_WALL, 0., 0.), Vec3::X * side);
    let ends = [64.8, 56., 48., 40., 32., 24., 16., 8., 0., DRUM_Z];
    for pair in ends.windows(2) {
        let u = stretch(side, [pair[0], pair[1]]);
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
        let m = &mut b.stone;
        let pier = [u[0] - 0.5, u[0] + 0.5];
        footed(m, w, pier, [17.5, 37.4], [0., 0.9]);
        slope(m, w, pier, [37.4, 39.4], [0., 0.9], 0.);
    }
    let g = &mut b.fine;
    let u = stretch(side, [ends[0], DRUM_Z]);
    moulding(g, w, u, [38., 39.3], 0., 0.6, CORNICE);
    corbels(g, w, u, 38., 0.);
}

fn roofs(b: &mut Works, side: f32) {
    let lead = &mut b.lead;
    let (reach, rise) = (15.6, 15.6);
    for [z0, z1] in split([78.75, DRUM_Z - 2.], 22.) {
        sheet(
            lead,
            vec3(side * reach, 39.2, z0),
            vec3(-side * reach, rise, 0.),
            Vec3::Z * (z1 - z0),
            vec3(side * rise, reach, 0.),
        );
    }
    let (eaves, run, rise) = (AISLE_WALL + 0.3, AISLE_WALL + 0.3 - HIGH_WALL, 8.6);
    for [z0, z1] in split([TERRACE_Z, DRUM_Z + 1.], 23.) {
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
        vec2(45., 17.7),
        vec2(HIGH_WALL, 17.7),
        vec2(HIGH_WALL, 26.8),
    ];
    b.stone.face(
        points.map(|p| vec3(side * p.x, p.y, TERRACE_Z)),
        Vec3::Z,
        points.map(|p| vec2(p.x, -p.y)),
    );
}

/// The outer skin of the side aisles, nave and choir: buttresses, chapel windows, a cornice.
/// The transept breaks it.
fn aisle_wall(b: &mut Works, side: f32) {
    let w = &Wall::new(vec3(side * AISLE_WALL, 0., 0.), Vec3::X * side);
    const TOP: f32 = 16.9;
    let nave = [79., 70., 48., 24., -7.];
    let choir = [-39., -62., -86., -96.];
    for ends in [&nave[..], &choir[..]] {
        for pair in ends.windows(2) {
            let bay = stretch(side, [pair[0], pair[1]]);
            let middle = (bay[0] + bay[1]) / 2.;
            let mut piers = vec![-side * pair[1]];
            if bay[1] - bay[0] > 12. {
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
                    window.cut(b, w, [u, [0., TOP]], 0.);
                    let hood = Arch::new(window.c, 1.7, 10.4, 3.).curve(0.75, 7);
                    sweep(&mut b.fine, w, &hood, &roll(0., 0.18, -0.02, 0.18));
                }
            } else {
                panel(&mut b.stone, w, bay, [0., TOP], 0., 1.5);
            }
            for x in piers {
                let m = &mut b.stone;
                let pier = [x - 0.65, x + 0.65];
                footed(m, w, pier, [0., 14.4], [0., 0.34]);
                slope(m, w, pier, [14.4, 15.6], [0., 0.34], 0.);
                gablet(&mut b.fine, w, x, 0.64, [14.2, 16.2], 0.2, 0.22);
            }
        }
        let g = &mut b.fine;
        let u = stretch(side, [ends[0], ends[ends.len() - 1]]);
        moulding(g, w, u, [TOP, 18.2], 0., 0.55, CORNICE);
        corbels(g, w, u, TOP, 0.);
        moulding(g, w, u, [1.2, 1.5], 0., 0.2, STRING);
    }
}

/// A slope of roof from a corner at the eaves: `up` the slope and `along` it. The rows of
/// slate lie across the fall.
fn sheet(m: &mut Carving, corner: Vec3, up: Vec3, along: Vec3, normal: Vec3) {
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