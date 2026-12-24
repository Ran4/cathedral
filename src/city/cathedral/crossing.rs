//! The arms of the transept, the apse behind the choir, and the great dome over the
//! crossing: eight sides of slate between ribs of stone, on a drum with a round window in
//! each. The dome over the floor hangs inside it, on walls of its own.

use super::{
    Works,
    body::{AISLES_END, CHOIR, HIGH_WALL, flyer, high_wall, sheet},
    carve::*,
    rose::wheel,
    west_front::{GROUND, Gable, Lancet, foil, framed, parapet},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_4, PI};

pub(super) const MIDDLE: Vec3 = Vec3::new(0., 0., -23.);
/// The transept: how far out its end walls stand, and half its width.
pub(super) const ARM: f32 = 68.;
const HALF: f32 = 17.;
const EAVES: f32 = 39.2;
const RIDGE: f32 = 54.8;
/// The round window in either end wall.
pub(super) const ROSE: (Vec2, f32) = (vec2(0., 30.), 5.4);

pub(super) fn build(b: &mut Works) {
    for side in [-1., 1.] {
        transept(b, side);
        choir_end(b, side);
    }
    apse(b);
    yard(b);
    dome(b);
}

/// Flags behind the choir like those before the west front. They cover the seam between the
/// soil of the town and that under the church, through which the sky shone.
fn yard(b: &mut Works) {
    const EDGE: f32 = 104.7;
    let w = &Wall::new(Vec3::ZERO, Vec3::NEG_Z);
    let m = &mut b.stone;
    m.brush(FLAGS);
    // From the straight walls, and round the ring of the ambulatory.
    let near = |u: f32| {
        let ring = (23.6_f32 * 23.6 - u * u).max(0.).sqrt() - CHOIR[1];
        ring.clamp(-AISLES_END - 0.1, EDGE)
    };
    for [a, e] in split([-44.6, 44.6], 1.8) {
        let points = [
            vec2(a, near(a)),
            vec2(e, near(e)),
            vec2(e, EDGE),
            vec2(a, EDGE),
        ];
        m.face(points.map(|p| w.at(p.x, 0.015, p.y)), Vec3::Y, points);
        panel(m, w, [a, e], [GROUND, 0.015], EDGE, 2.);
    }
    for side in [-1., 1.] {
        let run = [-AISLES_END - 0.1, EDGE];
        cheek(m, w, side * 44.6, [GROUND, 0.015], run, side);
    }
    m.brush(WARM);
}

fn transept(b: &mut Works, side: f32) {
    // The long walls, seen over the aisles and beside them.
    for out in [-1., 1.] {
        let w = &Wall::new(MIDDLE + Vec3::Z * out * HALF, Vec3::Z * out);
        let mut ends = [24., 32.8, 41.6, 50.4, 59.2, ARM].map(|x| side * out * x);
        if ends[0] > ends[1] {
            ends.reverse();
        }
        high_wall(b, w, &ends);
        let low = beside(0., side * out, [45., ARM]);
        for u in split(low, 7.7) {
            Lancet {
                c: (u[0] + u[1]) / 2.,
                half: 1.7,
                sill: 4.6,
                spring: 10.4,
                rise: 3.,
                deep: 0.5,
                louvres: false,
            }
            .cut(b, w, [u, [GROUND, 17.5]], 0.);
        }
        for x in [low[0] + 7.67, low[1] - 7.67] {
            let pier = [x - 0.5, x + 0.5];
            footed(&mut b.stone, w, pier, [GROUND, 15.6], [0., 0.3]);
            gablet(&mut b.fine, w, x, 0.5, [15.6, 17.], 0., 0.3);
        }
        moulding(&mut b.fine, w, low, [16.9, 18.], 0., 0.45, CORNICE);
        let roof = MIDDLE + vec3(side * 20., EAVES, out * (HALF + 0.6));
        let up = vec3(0., RIDGE - EAVES, -out * (HALF + 0.6));
        let normal = vec3(0., HALF, out * (RIDGE - EAVES));
        sheet(&mut b.lead, roof, up, Vec3::X * side * (ARM - 20.4), normal);
    }

    // The end wall: a blind arcade, tall windows, a round one, and the gable.
    let w = &Wall::new(MIDDLE + Vec3::X * side * ARM, Vec3::X * side);
    let wide = [-HALF, HALF];
    panel(&mut b.stone, w, wide, [GROUND, 10.6], 0., 1.5);
    stain(&mut b.soot, w, wide, [4.4, 10.4], 0.);
    for u in split([-13.2, 13.2], 3.3) {
        framed(b, w, [u[0] + 0.3, u[1] - 0.3], [1.7, 9.8], 0., true);
    }
    let g = &mut b.fine;
    moulding(g, w, wide, [1.2, 1.6], 0., 0.2, STRING);
    moulding(g, w, wide, [10.4, 11.1], 0., 0.4, CORNICE);
    for u in split([-13.2, 13.2], 5.3) {
        Lancet {
            c: (u[0] + u[1]) / 2.,
            half: 1.45,
            sill: 12.2,
            spring: 17.8,
            rise: 2.7,
            deep: 0.5,
            louvres: false,
        }
        .cut(b, w, [u, [10.6, 21.4]], 0.);
    }
    let (rose, r) = ROSE;
    let field = [[-13.2, 13.2], [21.4, 39.2]];
    pierced(&mut b.stone, w, field, 0., &round_hole(rose, r + 0.5, 20));
    b.stone.brush(DEEP);
    let steps = [
        vec2(0., -0.5),
        vec2(0., -0.2),
        vec2(0.5, -0.2),
        vec2(0.5, 0.),
    ];
    hoop(&mut b.stone, w, &ring(rose, r, 40), &steps);
    b.stone.brush(WARM);
    let g = &mut b.fine;
    moulding(g, w, wide, [21.2, 21.7], 0., 0.35, STRING);
    hoop(g, w, &ring(rose, r + 0.5, 40), &roll(0., 0.4, -0.02, 0.3));
    hoop(
        g,
        w,
        &ring(rose, r + 0.25, 40),
        &roll(-0.12, 0.24, -0.2, 0.2),
    );
    wheel(g, w, rose, r - 0.02, [-0.42, -0.24]);
    for x in [-1., 1.] {
        for y in [23.8, 36.2] {
            foil(&mut b.thin, w, vec2(x * 10.6, y), 1.3, 0., 4);
        }
        // Corner buttresses, shallow at the ground, with pinnacles over the eaves.
        let u = beside(0., x, [13.2, HALF + 0.03]);
        footed(&mut b.stone, w, u, [GROUND, 40.4], [-0.6, 0.34]);
        let c = (u[0] + u[1]) / 2.;
        for at in [u[0] + 0.14, c, u[1] - 0.14] {
            colonnette(&mut b.thin, w.at(at, 0., 0.36), 0.14, [1.4, 40.2], 5);
        }
        Pinnacle {
            half: 1.2,
            foot: 40.4,
            shaft: 4.2,
            top: 55.,
            buds: 7,
            size: 0.4,
        }
        .raise(&mut b.fine, w.at(c, 0., -1.));
        for y in split([1.6, 40.], 9.7) {
            for field in split(u, 1.9) {
                let field = [field[0] + 0.34, field[1] - 0.34];
                framed(b, w, field, [y[0] + 0.3, y[1] - 0.3], 0.34, false);
            }
        }
    }
    Gable {
        c: 0.,
        half: 17.8,
        foot: 39.2,
        tip: 59.5,
        d: [-0.8, 0.],
        buds: 11,
        size: 0.46,
        finial: true,
    }
    .raise(b, w, &[]);
    foil(&mut b.thin, w, vec2(0., 46.6), 2.1, 0., 6);
    for x in [-1., 1.] {
        for (at, top) in [
            (3.6, 51.4),
            (5., 49.4),
            (6.4, 47.4),
            (7.8, 45.4),
            (9.2, 43.4),
        ] {
            let u = beside(0., x, [at - 0.6, at + 0.6]);
            framed(b, w, u, [40., top], 0., false);
        }
    }
}

/// The round windows in the two end walls: the plane of each and the depth of its glass.
pub(super) fn arm_roses() -> [(Wall, Vec2, f32, f32); 2] {
    [-1., 1.].map(|side| {
        let out = Vec3::X * side;
        (Wall::new(MIDDLE + out * ARM, out), ROSE.0, ROSE.1, -0.42)
    })
}

/// The round windows of the drum, with the glass of the rose and no stone before it.
pub(super) fn drum_eyes() -> [(Wall, Vec2, f32, f32); 8] {
    [0, 1, 2, 3, 4, 5, 6, 7].map(|i| {
        let w = Wall::new(MIDDLE, out_at(i as f32 * FRAC_PI_4));
        (w, EYE, 2.45, DRUM - 0.6)
    })
}

/// The aisles of the choir end in a straight wall beside the apse.
fn choir_end(b: &mut Works, side: f32) {
    let w = &Wall::new(Vec3::Z * AISLES_END, Vec3::NEG_Z);
    let u = beside(0., -side, [19., 45.]);
    panel(&mut b.stone, w, u, [GROUND, 18.2], 0., 1.5);
    let g = &mut b.fine;
    moulding(g, w, u, [16.9, 18.2], 0., 0.5, CORNICE);
    corbels(g, w, u, 16.9, 0.);
    for field in split(beside(0., -side, [25., 44.2]), 4.8) {
        framed(b, w, [field[0] + 0.6, field[1] - 0.6], [2., 14.6], 0., true);
    }
    let points = [
        vec2(45.3, 18.2),
        vec2(HIGH_WALL, 18.2),
        vec2(HIGH_WALL, 26.8),
    ];
    b.stone.face(
        points.map(|p| vec3(side * p.x, p.y, AISLES_END)),
        Vec3::NEG_Z,
        points.map(|p| vec2(p.x, -p.y)),
    );
    // Under the upper edge of the leaning roof, where the tall sides turn away from it.
    let inner = Wall::new(vec3(side * HIGH_WALL, 0., 0.), Vec3::X * -side);
    let u = beside(0., side, [CHOIR[1], AISLES_END]);
    panel(&mut b.stone, &inner, u, [18.2, 26.8], 0., 1.6);
}

/// The apse: a low ring of twelve sides round the old walls, seven tall sides over it, and
/// buttresses that fly between them.
fn apse(b: &mut Works) {
    const LOW: f32 = 23.75;
    let centre = Vec3::Z * CHOIR[1];
    let way = |turn: f32| vec3(turn.cos(), 0., -turn.sin());
    let half = LOW * (PI / 24.).tan();
    for i in 0..12 {
        let w = &Wall::new(centre, way((i as f32 + 0.5) * PI / 12.));
        if i == 2 || i == 9 {
            // Half of these two stands behind the end wall of the aisle.
            panel(&mut b.stone, w, [-half, half], [GROUND, 18.2], LOW, 1.5);
        } else {
            Lancet {
                c: 0.,
                half: 1.3,
                sill: 5.,
                spring: 11.,
                rise: 2.4,
                deep: 0.02,
                louvres: false,
            }
            .cut(b, w, [[-half, half], [GROUND, 18.2]], LOW);
        }
        let g = &mut b.fine;
        moulding(g, w, [-half, half], [16.9, 18.2], LOW, 0.5, CORNICE);
        moulding(g, w, [-half, half], [1.2, 1.6], LOW, 0.2, STRING);
        corbels(g, w, [-half, half], 16.9, LOW);
    }
    // The leaning roof of the ring, and the piers that stand in it.
    let tall = 15.2;
    for i in 0..12 {
        let (a, e) = (way(i as f32 * PI / 12.), way((i + 1) as f32 * PI / 12.));
        let foot = centre + Vec3::Y * 18.25;
        let head = centre + Vec3::Y * 26.8;
        let points = [
            foot + a * 24.5,
            foot + e * 24.5,
            head + e * (tall - 0.3),
            head + a * (tall - 0.3),
        ];
        let uv = [
            vec2(0., 0.),
            vec2(6.4, 0.),
            vec2(5.2, -12.6),
            vec2(1.2, -12.6),
        ];
        b.lead.face(points, a + e + Vec3::Y, uv);
    }
    let half = tall * (PI / 14.).tan();
    // The step from the high walls of the choir out to the first of the tall sides.
    for side in [-1., 1.] {
        let u = beside(0., side, [HIGH_WALL, tall / (PI / 14.).cos()]);
        let w = Wall::new(centre, Vec3::Z);
        panel(&mut b.stone, &w, u, [17.5, 39.3], 0., 1.6);
    }
    for i in 0..7 {
        let w = &Wall::new(centre, way((i as f32 + 0.5) * PI / 7.));
        Lancet {
            c: 0.,
            half: 1.75,
            sill: 28.,
            spring: 33.2,
            rise: 3.2,
            deep: 0.5,
            louvres: false,
        }
        .cut(b, w, [[-half, half], [17.5, 38.2]], tall);
        let g = &mut b.fine;
        moulding(
            g,
            w,
            [-half - 0.2, half + 0.2],
            [38., 39.3],
            tall,
            0.6,
            CORNICE,
        );
        corbels(g, w, [-half, half], 38., tall);
        // One facet of the roof, up to the end of the ridge.
        let foot = [w.at(-half, EAVES, tall), w.at(half, EAVES, tall)];
        let tip = centre + Vec3::Y * RIDGE;
        b.lead.face(
            [foot[0], foot[1], tip],
            w.out + Vec3::Y,
            [vec2(-half, 0.), vec2(half, 0.), vec2(0., -22.)],
        );
    }
    for i in 1..7 {
        let out = way(i as f32 * PI / 7.);
        // A wall along the radius, with `u` outward.
        let w = &Wall::new(centre, out.cross(Vec3::Y));
        let corner = tall / (PI / 14.).cos();
        let deep = [-0.42, 0.42];
        for (u, foot, top) in [
            ([corner - 0.4, corner + 0.8], 17.5, 37.4),
            // It stands on the wall of the ring, up through the leaning roof.
            ([21.6, 23.6], 16., 25.),
        ] {
            let m = &mut b.stone;
            footed(m, w, u, [foot, top], deep);
            let rear = Wall::new(centre, -w.out);
            panel(m, &rear, [-u[1], -u[0]], [foot, top], 0.42, 1.6);
        }
        flyer(b, w, 1., [vec2(21.8, 24.4), vec2(corner + 0.7, 35.)], 0.4);
        Pinnacle {
            half: 0.5,
            foot: 25.,
            shaft: 2.,
            top: 32.5,
            buds: 4,
            size: 0.24,
        }
        .raise(&mut b.fine, w.at(22.6, 0., 0.));
        Pinnacle {
            half: 0.5,
            foot: 39.4,
            shaft: 2.,
            top: 45.5,
            buds: 4,
            size: 0.24,
        }
        .raise(&mut b.fine, w.at(corner + 0.2, 0., 0.));
    }
}

const BASE_TOP: f32 = 41.;
const DRUM_TOP: f32 = 63.5;
/// From the middle to the sides of the drum, clear of the dome within.
const DRUM: f32 = 23.4;

fn dome(b: &mut Works) {
    // A square base fills the corners between the roofs.
    const BASE: f32 = 24.;
    for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
        let w = &Wall::new(MIDDLE, out);
        for side in [-1., 1.] {
            let u = beside(0., side, [14.6, BASE]);
            panel(&mut b.stone, w, u, [17.5, BASE_TOP], BASE, 1.6);
            // Over the slope of the roof beside it, which has not come so high here.
            let gore = [(13.7, BASE_TOP), (14.7, BASE_TOP - 1.), (14.7, BASE_TOP)];
            b.stone.flat(w, gore.map(|(x, y)| vec2(side * x, y)), BASE);
            stain(&mut b.soot, w, u, [32.8, BASE_TOP - 1.5], BASE);
            for field in split(beside(0., side, [15.4, 23.2]), 2.6) {
                let field = [field[0] + 0.2, field[1] - 0.2];
                framed(b, w, field, [28.6, 37.8], BASE, false);
            }
        }
        // Between the roofs alone: behind them it would run through the vaults.
        for side in [-1., 1.] {
            let u = beside(0., side, [14.6, BASE + 0.5]);
            let y = [BASE_TOP - 1.6, BASE_TOP];
            moulding(&mut b.fine, w, u, y, BASE, 0.6, CORNICE);
        }
    }
    // Its flat top is seen only round the foot of the drum. The room within goes on up
    // through the middle.
    let turn = DRUM * (PI / 8.).tan();
    let edge = DRUM - 0.1;
    for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
        let w = &Wall::new(MIDDLE, out);
        let m = &mut b.stone;
        shelf(m, w, [-turn, turn], BASE_TOP, [edge, BASE], 1.);
        let corner = [
            vec2(BASE, BASE),
            vec2(turn, BASE),
            vec2(turn, edge),
            vec2(edge, turn),
            vec2(BASE, turn),
        ];
        m.face(corner.map(|p| w.at(p.x, BASE_TOP, p.y)), Vec3::Y, corner);
    }
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        Pinnacle {
            half: 1.7,
            foot: BASE_TOP,
            shaft: 6.5,
            top: 62.,
            buds: 8,
            size: 0.5,
        }
        .raise(&mut b.fine, MIDDLE + vec3(x, 0., z) * 21.9);
    }
    for i in 0..8 {
        drum_side(b, i as f32 * FRAC_PI_4);
        dome_side(b, i as f32 * FRAC_PI_4);
    }
    lantern(b);
}

fn out_at(turn: f32) -> Vec3 {
    vec3(turn.sin(), 0., turn.cos())
}

/// The middle of the round window in every side of the drum.
const EYE: Vec2 = vec2(0., 58.);

fn drum_side(b: &mut Works, turn: f32) {
    let w = &Wall::new(MIDDLE, out_at(turn));
    let half = DRUM * (PI / 8.).tan();
    let eye = EYE;
    let field = [[-half, half], [BASE_TOP, DRUM_TOP]];
    pierced(&mut b.stone, w, field, DRUM, &round_hole(eye, 2.9, 14));
    stain(&mut b.soot, w, [-half, half], [47., 53.6], DRUM);
    // The ledge between the drum and the foot of the dome.
    let inner = (DRUM - 1.) * (PI / 8.).tan();
    let ledge = [
        vec2(-half, DRUM),
        vec2(half, DRUM),
        vec2(inner, DRUM - 1.),
        vec2(-inner, DRUM - 1.),
    ];
    let points = ledge.map(|p| w.at(p.x, DRUM_TOP, p.y));
    b.stone.face(points, Vec3::Y, ledge);
    b.stone.brush(DEEP);
    let frame = ring(eye, 2.9, 28);
    let splay = [vec2(-0.5, DRUM - 0.6), vec2(0., DRUM)];
    hoop(&mut b.stone, w, &frame, &splay);
    b.stone.brush(WARM);
    let g = &mut b.fine;
    hoop(g, w, &frame, &roll(0., 0.5, DRUM - 0.02, 0.34));
    moulding(g, w, [-half, half], [53.6, 54.2], DRUM, 0.35, STRING);
    let rim = [-half - 0.35, half + 0.35];
    moulding(g, w, rim, [62.2, DRUM_TOP], DRUM, 0.9, CORNICE);
    corbels(g, w, [-half, half], 62.2, DRUM);
    parapet(
        g,
        w,
        [-half + 0.6, half - 0.6],
        [DRUM_TOP, 64.9],
        DRUM + 0.7,
        9,
    );
    for u in split([-half + 1.2, half - 1.2], 2.4) {
        framed(b, w, [u[0] + 0.2, u[1] - 0.2], [42., 53.2], DRUM, false);
    }
    for side in [-1., 1.] {
        foil(&mut b.thin, w, vec2(side * 6., 58.), 1.2, DRUM, 4);
        // Half of the pier that stands on the corner to the next side.
        let u = beside(0., side, [half - 1., half + 0.2]);
        footed(&mut b.stone, w, u, [BASE_TOP, 62.4], [DRUM, DRUM + 0.55]);
    }
    let corner = DRUM / (PI / 8.).cos() + 0.2;
    Pinnacle {
        half: 0.75,
        foot: DRUM_TOP,
        shaft: 3.,
        top: 73.,
        buds: 5,
        size: 0.32,
    }
    .raise(&mut b.fine, MIDDLE + out_at(turn + PI / 8.) * corner);
}

/// How far the corners of the dome stand from its axis at a share of its height: two arcs
/// that would meet in a point under the lantern.
fn girth(share: f32) -> f32 {
    let y = share * DOME_HEIGHT;
    (28.5 * 28.5 - y * y).sqrt() - 3.6
}

const DOME_FOOT: f32 = DRUM_TOP;
const DOME_HEIGHT: f32 = 27.6;
const ROWS: usize = 9;

fn dome_side(b: &mut Works, turn: f32) {
    let corner = |side: f32, i: usize| {
        let share = i as f32 / ROWS as f32;
        let y = DOME_FOOT + share * DOME_HEIGHT;
        MIDDLE + out_at(turn + side * PI / 8.) * girth(share) + Vec3::Y * y
    };
    // The dome is round from foot to head: a slope of its own for every row of corners.
    let lean = |i: usize| {
        let (low, high) = (i.saturating_sub(1), (i + 1).min(ROWS));
        let [low, high] = [low, high].map(|i| i as f32 / ROWS as f32);
        let rise = (high - low) * DOME_HEIGHT;
        let drawn = (girth(low) - girth(high)) * (PI / 8.).cos();
        (out_at(turn) * rise + Vec3::Y * drawn).normalize()
    };
    let mut run = 0.;
    for i in 0..ROWS {
        let points = [
            corner(-1., i),
            corner(1., i),
            corner(1., i + 1),
            corner(-1., i + 1),
        ];
        let (low, high) = (
            points[0].distance(points[1]) / 2.,
            points[2].distance(points[3]) / 2.,
        );
        let up = ((points[2] + points[3]) - (points[0] + points[1])).length() / 2.;
        let uv = [
            vec2(-low, -run),
            vec2(low, -run),
            vec2(high, -run - up),
            vec2(-high, -run - up),
        ];
        let (foot, head) = (lean(i), lean(i + 1));
        b.lead.smooth(points, [foot, foot, head, head], uv);
        run += up;
        // The rib on the corner to the next side.
        let (p, q) = (corner(1., i), corner(1., i + 1));
        let out = out_at(turn + PI / 8.);
        let across = out.cross(Vec3::Y) * (0.62 - 0.03 * i as f32);
        let lift = (q - p).cross(across).normalize() * 0.55;
        let lift = if lift.dot(out + Vec3::Y * 0.2) < 0. {
            -lift
        } else {
            lift
        };
        let long = p.distance(q);
        for (side, normal) in [(-1., -across), (1., across)] {
            let edge = across * side;
            b.stone.face(
                [
                    p + edge - lift,
                    q + edge - lift,
                    q + edge + lift,
                    p + edge + lift,
                ],
                normal,
                [vec2(0., 0.), vec2(long, 0.), vec2(long, 1.), vec2(0., 1.)],
            );
        }
        b.stone.face(
            [
                p - across + lift,
                q - across + lift,
                q + across + lift,
                p + across + lift,
            ],
            lift,
            [vec2(0., 0.), vec2(long, 0.), vec2(long, 1.2), vec2(0., 1.2)],
        );
        bud(&mut b.fine, p.lerp(q, 0.5) + lift, out + Vec3::Y * 0.3, 0.7);
    }
}

/// The lantern that gives the church its name, open to all winds.
fn lantern(b: &mut Works) {
    let foot = DOME_FOOT + DOME_HEIGHT;
    let g = &mut b.fine;
    let deck = [
        [3.4, foot - 0.9],
        [4.5, foot - 0.1],
        [4.5, foot + 0.5],
        [3.6, foot + 0.8],
        [0., foot + 0.8],
    ];
    lathe(g, MIDDLE, &deck, 8);
    let (low, high) = (foot + 0.8, foot + 9.4);
    let side = 2.7 * (PI / 8.).tan();
    for i in 0..8 {
        let w = &Wall::new(MIDDLE, out_at(i as f32 * FRAC_PI_4));
        let arch = Arch::new(0., side - 0.2, high - 2.6, 1.6);
        let path = arch.curve(0., 5);
        let head = [[-side, side], [high - 2.6, high]];
        pierced(&mut b.stone, w, head, 2.7, &below(&path, high - 2.6));
        sweep(g, w, &stilted(&path, low), &roll(-0.02, 0.24, 2.68, 0.2));
        moulding(
            g,
            w,
            [-side - 0.1, side + 0.1],
            [high - 0.4, high + 0.3],
            2.7,
            0.4,
            CORNICE,
        );
        gablet(g, w, 0., side, [high + 0.3, high + 2.6], 2.2, 0.6);
        let post = MIDDLE + out_at((i as f32 + 0.5) * FRAC_PI_4) * 2.95;
        colonnette(g, post, 0.3, [low, high], 7);
        Pinnacle {
            half: 0.2,
            foot: high + 0.3,
            shaft: 1.2,
            top: high + 4.4,
            buds: 2,
            size: 0.14,
        }
        .raise(g, post);
    }
    let cap = [
        [3., high + 0.3],
        [2.2, high + 2.],
        [1.1, high + 5.],
        [0.35, high + 8.6],
        [0.16, high + 9.4],
        [0.62, high + 10.],
        [0.62, high + 10.4],
        [0.12, high + 11.],
        [0.08, high + 13.2],
        [0., high + 13.3],
    ];
    lathe(&mut b.lead, MIDDLE, &cap, 8);
}
