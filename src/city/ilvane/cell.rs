//! The north side: the gable wall of an old wing with the anchoress's cell behind it. `u`
//! runs along the lane from the west, as the wall is seen, `y` up from the floor of the
//! cell and `d` out into the lane.
//!
//! The wing had one huge arch. It was walled up in at least three goes, and the last of
//! the masons left the squint. Nobody walks nearer than a quarter of a metre, and nothing
//! under 2.5 m stands further out than that.

use super::stone::*;
use crate::city::cathedral::carve::*;
use bevy::{math::vec2, prelude::*};

/// The wall is 19 m long. A low piece with a timbered storey on it, the wing, and a shed.
pub(super) const LOW: Span = [0., 3.];
pub(super) const WING: Span = [3., 11.75];
pub(super) const SHED: Span = [11.75, 19.];
pub(super) const MIDDLE: f32 = 7.375;
pub(super) const EAVES: f32 = 8.6;
pub(super) const RIDGE: f32 = 13.4;
/// How far the wing goes back, into the wall of the nave.
pub(super) const WING_BACK: f32 = -15.2;
/// The timbered storey stands on the low wall and leans out over it.
pub(super) const STOREY: Span = [4.7, 7.5];
pub(super) const JETTY: f32 = 0.36;
pub(super) const SHED_EAVES: f32 = 4.2;
pub(super) const SHED_RIDGE: f32 = 7.;
/// The wall of the shed stands back, and the shores have the room before it.
const SHED_D: f32 = -0.42;
/// The face of the wing. The ashlar round the squint was laid a finger further out, in
/// the plane of the solid, where chalk is drawn.
const WING_D: f32 = -0.02;

/// The arch of the wing, and how deep its mouldings go.
const GREAT: Arch = Arch {
    u: MIDDLE,
    half: 3.1,
    spring: 5.,
    rise: 4.5,
};
const GREAT_D: f32 = -0.44;
const GREAT_ORDERS: usize = 3;
const GREAT_WIDE: f32 = 0.34;
/// The doorway that was left in it, and the smaller one left in that.
const DOOR: Arch = Arch {
    u: 6.3,
    half: 1.55,
    spring: 3.6,
    rise: 2.55,
};
const DOOR_D: f32 = -0.66;
const WICKET: Arch = Arch {
    u: 6.3,
    half: 1.33,
    spring: 2.3,
    rise: 1.85,
};
const WICKET_D: f32 = -0.86;
/// The last wall: the ashlar with the squint, from the doorway to the corner.
const LAST: Span = [8.15, 11.75];
const LAST_TOP: f32 = 5.75;
const LOFT: [Span; 2] = [[8.62, 9.36], [4.05, 5.35]];

/// The one living opening in the wall, with its middle at the height of a mouth.
pub(super) const SQUINT: [Span; 2] = [[9.95, 10.69], [1.40, 1.74]];
/// Where the grille sits.
const GRILLE_D: f32 = -0.17;
const THROAT: [Span; 2] = [[10.05, 10.59], [1.43, 1.715]];
/// The room behind, seen only through the squint. The anchoress stands 3.5 m in.
pub(super) const ROOM: [Span; 3] = [[8.3, 11.7], [-0.1, 2.5], [-4.4, -0.62]];
/// The candle in it: along the wall, up and in.
pub(super) const CANDLE: [f32; 3] = [10.12, 1.62, -2.45];
/// The one flue of the place, on the ridge of the shed.
pub(super) const STACK: [Span; 3] = [
    [17., 17.62],
    [SHED_RIDGE - 0.6, SHED_RIDGE + 1.15],
    [-4.5, -3.9],
];
/// The shelf under the squint, as high as a breast.
pub(super) const SHELF: [Span; 3] = [[9.86, 10.78], [1.27, 1.39], [-0.02, 0.14]];

pub(super) fn gable(u: f32) -> f32 {
    let half = (WING[1] - WING[0]) / 2.;
    RIDGE - (RIDGE - EAVES) * (u - MIDDLE).abs() / half
}

/// The walls as they are seen from outside: east, north, west, and the one in the chapel.
pub(super) fn build(b: &mut Works, walls: &[Wall]) {
    let [east, north, west] = [walls[0], walls[1], walls[2]];
    let w = &north;
    wing(b, w);
    doorway(b, w);
    last_wall(b, w);
    squint(b, w);
    room(b, w);
    cross(b, w);
    low_wall(b, w);
    shed(b, w);
    storey(b, w, &west);
    ends(b, &east, &west);
    roofs(b, w);
    age(b, w, &east, &west);
    super::lane::basket(b, w);
}

fn wing(b: &mut Works, w: &Wall) {
    let wide = GREAT_ORDERS as f32 * GREAT_WIDE;
    let m = &mut b.ashlar;
    m.brush(OLD);
    let outer = Arch::new(MIDDLE, GREAT.half, GREAT.spring, GREAT.rise).curve(wide, 12);
    let first = m.mesh.positions.len();
    walled(
        m,
        w,
        [WING, [SOIL, SOIL], [0.8, 0.8]],
        WING_D,
        &below(&outer, SOIL),
        gable,
    );
    // Soot under the slopes of the gable.
    shade(m, w, first, |p| {
        0.72 + 0.28 * ((gable(p.x) - p.y) / 1.1).clamp(0., 1.)
    });
    // The old mouldings. On the right the last wall hides their foot.
    m.brush(ARCH);
    let path = stilted(&GREAT.curve(0., 14), SOIL);
    let first = m.mesh.positions.len();
    sweep(
        m,
        w,
        &path,
        &orders(GREAT_ORDERS, GREAT_WIDE, [GREAT_D, WING_D]),
    );
    shade(m, w, first, |p| {
        0.58 + 0.42 * ((p.z - GREAT_D + 0.06) / 0.4).clamp(0., 1.)
    });
    // Imposts where the arch springs, on the side that still shows.
    for i in 0..GREAT_ORDERS {
        let r = GREAT.u - GREAT.half - i as f32 * GREAT_WIDE;
        let d = GREAT_D + i as f32 * (WING_D - GREAT_D) / GREAT_ORDERS as f32;
        let y = [GREAT.spring - 0.24, GREAT.spring + 0.03];
        moulding(m, w, [r - GREAT_WIDE, r + 0.05], y, d - 0.04, 0.2, CORNICE);
        let foot = [SOIL, 0.46 - 0.05 * i as f32];
        footed(
            m,
            w,
            [r - GREAT_WIDE, r + 0.03],
            foot,
            [GREAT_D - 0.1, d + 0.13],
        );
    }
    // The first filling, up to the point of the arch.
    let m = &mut b.rubble;
    m.brush(FILL);
    m.shift = vec2(0.31, 0.12);
    let hole = below(&DOOR.curve(0., 10), SOIL);
    let first = m.mesh.positions.len();
    let line = stilted(&GREAT.curve(0., 10), SOIL);
    // The last wall took the lower part of it away on the right, where the cell is.
    let [from, to] = beside(GREAT.u, 1., [-GREAT.half, GREAT.half]);
    let part = LAST[0] + 0.05;
    for (u, foot, hole) in [
        ([from, part], SOIL, &hole[..]),
        ([part, to], LAST_TOP - 0.3, &[]),
    ] {
        let size = [u, [foot, foot], [0.3, 0.45]];
        walled(m, w, size, GREAT_D, hole, |u| crown(&GREAT, u));
    }
    shade(m, w, first, |p| {
        let near = line.windows(2).map(|s| near(p.xy(), s[0], s[1]));
        let open = (near.fold(9., f32::min) / 0.7).clamp(0., 1.);
        0.5 + 0.5 * open * (2. - open)
    });
}

fn near(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let step = b - a;
    let share = ((p - a).dot(step) / step.dot(step).max(1e-9)).clamp(0., 1.);
    p.distance(a + step * share)
}

/// The doorway in the filling, and the wicket in the doorway, each shut in its turn.
fn doorway(b: &mut Works, w: &Wall) {
    b.ashlar.brush(ARCH);
    voussoirs(
        &mut b.ashlar,
        w,
        &DOOR.curve(0., 12),
        0.25,
        [DOOR_D, GREAT_D + 0.10],
        0.33,
        11,
    );
    // Its left jamb leans on the old shafts, its right one is a pier of its own.
    let m = &mut b.ashlar;
    m.brush([0.6, 0.6, 0.6]);
    for side in [-1., 1.] {
        cheek(
            m,
            w,
            DOOR.u + side * (DOOR.half + 0.005),
            [SOIL, DOOR.spring + 0.02],
            [DOOR_D, GREAT_D],
            -side,
        );
    }
    m.brush(OLD);
    for (u, seed) in [([4.40, 4.76], 40), ([7.83, 8.15], 60)] {
        let right = seed == 60;
        let out = if right { 0.05 } else { GREAT_D + 0.08 };
        let mut y = SOIL;
        let mut i = 0;
        while y < DOOR.spring - 0.3 {
            let high = (0.44 + 0.10 * chance(seed, i)).min(DOOR.spring - 0.2 - y);
            let step = 0.012 * chance(seed + 1, i);
            stone(
                m,
                w,
                u,
                [y + 0.004, y + high - 0.004],
                [DOOR_D, out + step],
                seed + i,
            );
            y += high;
            i += 1;
        }
        let cap = [DOOR.spring - 0.21, DOOR.spring + 0.02];
        moulding(
            m,
            w,
            [u[0] - 0.03, u[1] + 0.05],
            cap,
            out - 0.03,
            0.11,
            CORNICE,
        );
    }
    stone(m, w, [7.73, 8.23], [SOIL, 0.34], [DOOR_D, 0.13], 3);
    stone(m, w, [7.78, 8.19], [0.345, 0.55], [DOOR_D, 0.09], 5);
    let m = &mut b.rubble;
    m.brush(FILL);
    m.shift = vec2(0.67, 0.43);
    let hole = below(&WICKET.curve(0., 10), SOIL);
    let span = [DOOR.u - DOOR.half, DOOR.u + DOOR.half];
    let line = DOOR.curve(0., 10);
    let first = m.mesh.positions.len();
    walled(m, w, [span, [SOIL, SOIL], [0.3, 0.4]], DOOR_D, &hole, |u| {
        crown(&DOOR, u)
    });
    shade(m, w, first, |p| {
        let near = line.windows(2).map(|s| near(p.xy(), s[0], s[1]));
        let open = (near.fold(9., f32::min) / 0.5).clamp(0., 1.);
        0.42 + 0.58 * open
    });
    b.ashlar.brush([0.92, 0.92, 0.92]);
    let ring = WICKET.curve(0., 10);
    voussoirs(
        &mut b.ashlar,
        w,
        &ring,
        0.17,
        [WICKET_D, DOOR_D + 0.075],
        0.27,
        23,
    );
    for side in [-1., 1.] {
        let u = beside(WICKET.u, side, [WICKET.half, WICKET.half + 0.17]);
        let m = &mut b.ashlar;
        cheek(
            m,
            w,
            WICKET.u + side * WICKET.half,
            [SOIL, WICKET.spring],
            [WICKET_D, DOOR_D + 0.06],
            -side,
        );
        panel(m, w, u, [SOIL, WICKET.spring], DOOR_D + 0.06, 0.5);
    }
    b.rubble.shift = vec2(0.13, 0.71);
    sealed(&mut b.rubble, w, &WICKET, SOIL, WICKET_D, 0.5);
}

/// The ashlar that carries the squint and the cross. It hides one leg of the great arch
/// and ends raggedly over the window of the loft.
fn last_wall(b: &mut Works, w: &Wall) {
    let m = &mut b.ashlar;
    m.brush(OLD);
    m.shift = vec2(0.37, 0.58);
    let part = 9.66;
    let first = m.mesh.positions.len();
    walled(
        m,
        w,
        [[LAST[0], part], [SOIL, SOIL], [0.45, 0.6]],
        0.,
        &square(LOFT[0], LOFT[1]),
        |_| LAST_TOP,
    );
    walled(
        m,
        w,
        [[part, LAST[1]], [SOIL, SOIL], [0.45, 0.6]],
        0.,
        &square(SQUINT[0], SQUINT[1]),
        |_| LAST_TOP,
    );
    shade(m, w, first, |p| {
        0.80 + 0.20 * ((p.y + 0.1) / 1.2).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    cheek(m, w, LAST[0], [SOIL, LAST_TOP], [GREAT_D, 0.], -1.);
    torn(m, w, LAST, LAST_TOP, [GREAT_D, 0.01], 31);
    // The corner towards the shed, in stones no larger than the others and worn round.
    let mut y = SOIL;
    let mut i = 0;
    while y < LAST_TOP - 0.1 {
        let high = 0.235 + 0.035 * chance(77, i);
        let long = if i % 2 == 0 { 0.43 } else { 0.25 } + 0.05 * chance(79, i);
        let out = 0.006 + 0.005 * chance(78, i);
        let u = [LAST[1] - long, LAST[1] + 0.012];
        stone(m, w, u, [y, y + high], [SHED_D, out], 80 + i);
        y += high;
        i += 1;
    }
    // The window of the loft. The boards in it are as black as what is behind them.
    let [u, y] = LOFT;
    m.brush([0.5, 0.49, 0.47]);
    for (side, x) in [(1., u[0]), (-1., u[1])] {
        cheek(m, w, x, y, [-0.36, 0.], side);
    }
    shelf(m, w, u, y[1], [-0.36, 0.], -1.);
    shelf(m, w, u, y[0], [-0.36, 0.], 1.);
    m.brush(ARCH);
    stone(
        m,
        w,
        [u[0] - 0.13, u[1] + 0.15],
        [y[0] - 0.13, y[0]],
        [-0.1, 0.09],
        8,
    );
    stone(
        m,
        w,
        [u[0] - 0.16, u[1] + 0.12],
        [y[1], y[1] + 0.27],
        [-0.1, 0.02],
        9,
    );
    let m = &mut b.wood;
    m.brush([0.22, 0.22, 0.22]);
    panel(m, w, u, y, -0.36, 1.);
    m.brush(TARRED);
    for i in 0..3 {
        let x = u[0] + 0.1 + 0.21 * i as f32;
        let (low, high) = (
            w.at(x, y[0], -0.24),
            w.at(x + 0.03, y[1] - 0.1 * i as f32, -0.24),
        );
        beam(m, [low, high], [0.07, 0.014], w.out, 50 + i);
    }
}

/// The opening narrows to its grille and widens again to the room.
fn squint(b: &mut Works, w: &Wall) {
    let ring = |[u, y]: [Span; 2], d: f32| {
        [
            w.at(u[0], y[0], d),
            w.at(u[1], y[0], d),
            w.at(u[1], y[1], d),
            w.at(u[0], y[1], d),
        ]
    };
    let rings = [
        (ring(SQUINT, 0.), 0.72),
        (ring(THROAT, GRILLE_D - 0.06), 0.45),
        (ring([[9.92, 10.72], [1.26, 1.95]], ROOM[2][1]), 0.1),
    ];
    for pair in rings.windows(2) {
        let ((near, light), (far, _)) = (pair[0], pair[1]);
        let m = if light < 0.5 {
            &mut b.room
        } else {
            &mut b.ashlar
        };
        m.brush([light, light * 0.98, light * 0.95]);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let inward = [w.up, -w.along, -w.up, w.along][i];
            let long = near[i].distance(near[j]);
            m.face(
                [near[i], near[j], far[j], far[i]],
                inward,
                [
                    vec2(0.9, 1.95),
                    vec2(0.9 + long * 0.6, 1.95),
                    vec2(0.9 + long * 0.6, 2.1),
                    vec2(0.9, 2.1),
                ],
            );
        }
    }
    // One long stone over it, and a longer one over that.
    let [u, y] = SQUINT;
    let m = &mut b.ashlar;
    m.brush(ARCH);
    stone(
        m,
        w,
        [u[0] - 0.12, u[1] + 0.16],
        [y[1], y[1] + 0.15],
        [-0.05, 0.02],
        1,
    );
    m.brush([1.04, 1.03, 1.]);
    stone(
        m,
        w,
        [u[0] - 0.24, u[0] + 0.45],
        [y[1] + 0.156, y[1] + 0.41],
        [-0.05, 0.012],
        2,
    );
    stone(
        m,
        w,
        [u[0] + 0.456, u[1] + 0.22],
        [y[1] + 0.156, y[1] + 0.40],
        [-0.05, 0.016],
        4,
    );
    worn_shelf(m, w);
    let m = &mut b.iron;
    m.brush([2.4, 1.9, 1.5]);
    let [u, y] = THROAT;
    for i in 0..3 {
        let x = u[0] + (u[1] - u[0]) * (i as f32 + 1.) / 4.;
        let ends = [
            w.at(x, y[0] - 0.02, GRILLE_D),
            w.at(x, y[1] + 0.02, GRILLE_D),
        ];
        beam(m, ends, [0.010, 0.010], w.out, i);
    }
    for i in 0..2 {
        let at = y[0] + (y[1] - y[0]) * (i as f32 + 1.) / 3.;
        let ends = [
            w.at(u[0] - 0.02, at, GRILLE_D + 0.012),
            w.at(u[1] + 0.02, at, GRILLE_D + 0.012),
        ];
        beam(m, ends, [0.0085, 0.0085], w.out, 4 + i);
    }
}

/// Elbows and bowls have worn a hollow in the shelf.
fn worn_shelf(m: &mut Carving, w: &Wall) {
    const PARTS: usize = 12;
    let [u, y, d] = SHELF;
    let bed = vec2(0.80, 5.25);
    m.brush([1.34, 1.32, 1.26]);
    let at = |i: usize, k: usize| {
        let s = i as f32 / PARTS as f32;
        let x = (s - 0.5) / 0.27;
        let dip = 0.034 * (-x * x).exp();
        // From the wall over the hollow, round the edge and in under it.
        let [out, high] = [
            [0., 1.],
            [0.5, 1.02 - 6. * dip],
            [0.90, 0.97 - 9. * dip],
            [1., 0.82 - 7. * dip],
            [0.94, 0.25],
            [0.55, 0.],
            [0., 0.],
        ][k];
        let deep = d[1] - 0.25 * dip + 0.006 * chance(5, i);
        w.at(
            u[0] + (u[1] - u[0]) * s,
            y[0] + (y[1] - y[0]) * high,
            d[0] + (deep - d[0]) * out,
        )
    };
    for i in 0..PARTS {
        for k in 0..6 {
            let corners = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
            let out = if k < 3 { w.out + w.up } else { w.out - w.up };
            let normal = if normal.dot(out) < 0. {
                -normal
            } else {
                normal
            };
            let uv =
                |i: usize, k: usize| bed + vec2(0.055 * i as f32 - 0.33, 0.045 * k as f32 - 0.13);
            m.face(
                corners,
                normal,
                [uv(i, k), uv(i + 1, k), uv(i + 1, k + 1), uv(i, k + 1)],
            );
        }
    }
    for (i, side) in [(0, -1.), (PARTS, 1.)] {
        for k in 1..5 {
            m.face(
                [at(i, 0), at(i, k), at(i, k + 1)],
                w.along * side,
                [bed, bed + vec2(0.1, 0.), bed + vec2(0.1, 0.1)],
            );
        }
    }
    // Two small corbels carry it.
    m.brush(OLD);
    for x in [u[0] + 0.14, u[1] - 0.14] {
        stone(
            m,
            w,
            [x - 0.06, x + 0.06],
            [y[0] - 0.13, y[0]],
            [-0.05, 0.075],
            7,
        );
    }
}

/// Four walls that only the candle lights, a board for it to stand on and nothing else to
/// be seen from the lane.
fn room(b: &mut Works, w: &Wall) {
    let [u, y, d] = ROOM;
    let m = &mut b.room;
    m.brush([0.8, 0.78, 0.74]);
    panel(m, w, u, y, d[0], 1.3);
    cheek(m, w, u[0], y, d, 1.);
    cheek(m, w, u[1], y, d, -1.);
    shelf(m, w, u, y[0], d, 1.);
    shelf(m, w, u, y[1], d, -1.);
    // The inside of the front wall, round the squint.
    let back = Wall::new(w.at(0., 0., d[1]), -w.out);
    let hole = square([-10.72, -9.92], [1.26, 1.95]);
    let foot = [y[0], y[0]];
    walled(
        m,
        &back,
        [[-u[1], -u[0]], foot, [1.3, 1.3]],
        0.,
        &hole,
        |_| y[1],
    );
    let [x, high, deep] = CANDLE;
    let at = w.at(x, high - 0.165, deep);
    lathe(
        m,
        at,
        &[
            [0.05, 0.],
            [0.055, 0.02],
            [0.016, 0.03],
            [0.015, 0.16],
            [0., 0.165],
        ],
        8,
    );
    let m = &mut b.wood;
    m.brush([0.35, 0.33, 0.3]);
    let from = w.at(u[0], high - 0.19, deep);
    beam(
        m,
        [from, w.at(x + 0.15, high - 0.19, deep)],
        [0.10, 0.018],
        w.up,
        9,
    );
}

/// Wrought iron, let into the wall over the squint.
fn cross(b: &mut Works, w: &Wall) {
    const FOOT: Vec2 = vec2(10.30, 2.42);
    const HEAD: Vec2 = vec2(10.22, 3.84);
    let m = &mut b.iron;
    m.brush([1.7, 1.35, 1.1]);
    let knot = FOOT.lerp(HEAD, 0.66);
    let across = (HEAD - FOOT).perp().normalize();
    let arms = [
        (FOOT, knot, [0.006, 0.026]),
        (HEAD, knot, [0.017, 0.030]),
        (knot + across * 0.27, knot, [0.014, 0.024]),
        (knot - across * 0.25 + vec2(0., 0.02), knot, [0.009, 0.024]),
    ];
    for (tip, root, half) in arms {
        let side = (root - tip).perp().normalize();
        let root = root + (root - tip).normalize() * 0.024;
        let at = |p: Vec2, r: f32, d: f32| w.at(p.x + side.x * r, p.y + side.y * r, d);
        let edge = |r: f32| (at(tip, half[0] * r, 0.028), at(root, half[1] * r, 0.028));
        let foot = |r: f32| (at(tip, half[0] * r, -0.01), at(root, half[1] * r, -0.01));
        let ridge = (at(tip, 0., 0.043), at(root, 0., 0.05));
        for r in [-1., 1.] {
            let away = w.along * side.x * r + w.up * side.y * r;
            let ((a, b), (c, d)) = (edge(r), foot(r));
            m.face(
                [a, b, ridge.1, ridge.0],
                w.out + away * 0.5,
                [Vec2::ZERO; 4],
            );
            m.face([a, b, d, c], away, [Vec2::ZERO; 4]);
        }
    }
    // Rust has run down from it.
    for p in [
        knot + across * 0.2,
        knot - across * 0.18,
        FOOT + vec2(0.0, 0.15),
    ] {
        let nail = w.at(p.x, p.y, 0.05);
        beam(
            m,
            [nail - w.out * 0.05, nail + w.out * 0.012],
            [0.016, 0.016],
            w.up,
            3,
        );
    }
}

/// The old boundary wall with its small arch, and the timbered storey somebody built on it.
fn low_wall(b: &mut Works, w: &Wall) {
    const GATE: Arch = Arch {
        u: 1.46,
        half: 1.08,
        spring: 2.3,
        rise: 1.65,
    };
    let m = &mut b.ashlar;
    m.brush([0.94, 0.92, 0.88]);
    m.shift = vec2(0.71, 0.21);
    let first = m.mesh.positions.len();
    let hole = below(&GATE.curve(0., 9), SOIL);
    walled(m, w, [LOW, [SOIL, SOIL], [0.6, 0.6]], WING_D, &hole, |_| {
        STOREY[0]
    });
    shade(m, w, first, |p| {
        0.55 + 0.45 * ((STOREY[0] - p.y) / 1.2).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    m.brush(ARCH);
    voussoirs(m, w, &GATE.curve(0., 10), 0.19, [-0.34, 0.02], 0.27, 5);
    for side in [-1., 1.] {
        let u = GATE.u + side * GATE.half;
        cheek(m, w, u, [SOIL, GATE.spring], [-0.34, WING_D], -side);
        moulding(
            m,
            w,
            beside(GATE.u, side, [GATE.half - 0.03, GATE.half + 0.24]),
            [2.19, 2.35],
            WING_D,
            0.08,
            STRING,
        );
    }
    b.rubble.brush(FILL);
    b.rubble.shift = vec2(0.52, 0.05);
    sealed(&mut b.rubble, w, &GATE, SOIL, -0.34, 0.5);
    // Old planks somebody has leaned there.
    let m = &mut b.wood;
    m.brush([1.35, 1.55, 1.35]);
    for (i, [foot, head, tall]) in [
        [2.72, 2.96, 2.05],
        [2.94, 3.08, 1.82],
        [3.16, 3.21, 2.2],
        [3.34, 3.30, 1.6],
    ]
    .into_iter()
    .enumerate()
    {
        let out = 0.23 - 0.02 * i as f32;
        let ends = [w.at(foot, -0.2, out), w.at(head, tall, 0.05)];
        beam(m, ends, [0.1, 0.022], w.out, 60 + i);
    }
}

/// The low shed on the other side of the corner, of field stones, and what props it.
fn shed(b: &mut Works, w: &Wall) {
    const HATCH: Arch = Arch {
        u: 16.1,
        half: 0.85,
        spring: 1.55,
        rise: 1.05,
    };
    let m = &mut b.rubble;
    m.brush(ROUGH);
    m.shift = vec2(0.05, 0.33);
    let hole = below(&HATCH.curve(0., 8), SOIL);
    let first = m.mesh.positions.len();
    walled(
        m,
        w,
        [SHED, [SOIL, SOIL], [0.6, 0.6]],
        SHED_D,
        &hole,
        |_| SHED_EAVES + 0.25,
    );
    shade(m, w, first, |p| {
        let corner = ((p.x - SHED[0]) / 1.2).clamp(0., 1.);
        let roof = ((SHED_EAVES + 0.2 - p.y) / 1.2).clamp(0., 1.);
        (0.5 + 0.5 * corner) * (0.45 + 0.55 * roof)
    });
    sealed(m, w, &HATCH, SOIL, SHED_D - 0.2, 0.5);
    let m = &mut b.ashlar;
    m.brush([0.9, 0.9, 0.9]);
    voussoirs(
        m,
        w,
        &HATCH.curve(0., 9),
        0.2,
        [SHED_D - 0.2, SHED_D + 0.05],
        0.28,
        41,
    );
    for side in [-1., 1.] {
        cheek(
            m,
            w,
            HATCH.u + side * HATCH.half,
            [SOIL, HATCH.spring],
            [SHED_D - 0.2, SHED_D],
            -side,
        );
    }
    // The end of the last wall, and a buttress built against it.
    cheek(m, w, SHED[0], [SOIL, EAVES], [SHED_D - 0.1, WING_D], 1.);
    m.brush([0.94, 0.93, 0.90]);
    m.shift = vec2(0.27, 0.61);
    let u = [SHED[0], SHED[0] + 0.78];
    panel(m, w, u, [SOIL, 3.], -0.1, 0.5);
    cheek(m, w, u[1], [SOIL, 3.], [SHED_D, -0.1], 1.);
    slope(m, w, u, [3., 3.5], [SHED_D, -0.05], SHED_D);
    m.shift = Vec2::ZERO;
    // Boulders at the foot of the corner.
    m.brush([0.72, 0.72, 0.70]);
    for (i, [u, wide, high, out]) in [
        [11.52, 0.42, 0.33, 0.13],
        [11.95, 0.5, 0.46, 0.06],
        [12.45, 0.4, 0.3, 0.02],
    ]
    .into_iter()
    .enumerate()
    {
        dressed(
            m,
            w,
            [
                vec2(u - wide * 0.55, SOIL),
                vec2(u + wide * 0.6, SOIL),
                vec2(u + wide * 0.36, high),
                vec2(u - wide * 0.3, high * 0.9),
            ],
            [SHED_D, out],
            20 + i,
        );
    }
    shores(b, w);
}

/// A raking shore rests on a post by the corner. Behind it stands a frame that has held up
/// the eaves for longer than anybody remembers.
fn shores(b: &mut Works, w: &Wall) {
    let m = &mut b.wood;
    // From the corner.
    let at = |u: f32, y: f32, d: f32| w.at(SHED[0] + u, y, d);
    m.brush(WEATHERED);
    let mut lay = |ends: [Vec3; 2], half: Span, face: Vec3, seed: usize| {
        beam(m, ends, half, face, seed);
    };
    let out = w.out;
    lay(
        [at(-0.36, 1.24, 0.12), at(3.35, 3.1, 0.05)],
        [0.14, 0.09],
        out,
        1,
    );
    lay(
        [at(0.0, -0.4, 0.11), at(-0.03, 1.22, 0.11)],
        [0.115, 0.095],
        out,
        2,
    );
    lay(
        [at(-0.22, 1.25, 0.11), at(0.2, 1.27, 0.11)],
        [0.10, 0.045],
        w.up,
        3,
    );
    for (i, u) in [1.5, 3.1, 5.6].into_iter().enumerate() {
        let lean = 0.05 * chance(12, i);
        let ends = [at(u, -0.4, -0.12), at(u + lean, SHED_EAVES - 0.25, -0.18)];
        lay(ends, [0.09, 0.085], out, 10 + i);
    }
    let plate = [
        at(0.1, SHED_EAVES - 0.16, -0.18),
        at(7.15, SHED_EAVES - 0.2, -0.18),
    ];
    lay(plate, [0.10, 0.09], out, 14);
    lay(
        [at(0.8, 2.95, -0.05), at(3.9, 2.86, -0.04)],
        [0.075, 0.05],
        out,
        15,
    );
    lay(
        [at(7., -0.3, 0.06), at(5.6, 2.9, -0.06)],
        [0.10, 0.08],
        out,
        16,
    );
    let strut = [at(2.25, SHED_EAVES - 0.3, -0.16), at(1.55, 3.1, -0.14)];
    lay(strut, [0.06, 0.05], out, 17);
}

/// A timbered storey over the low wall: posts, rails and lime, on brackets over the lane.
/// Its one window is boarded up.
fn storey(b: &mut Works, w: &Wall, west: &Wall) {
    let [y0, y1] = STOREY;
    let u = [LOW[0] - JETTY, LOW[1]];
    // Lower at its west end: the roof leans on the wing.
    let top = |u: f32| y1 + 0.35 * (u - LOW[0]);
    let m = &mut b.plaster;
    m.brush([0.80, 0.77, 0.71]);
    let first = m.mesh.positions.len();
    walled(m, w, [u, [y0, y0], [0.8, 0.8]], JETTY, &[], top);
    // The end wall is seen from the west. It stands out as far.
    let deep = [2., 8. + JETTY];
    panel(m, west, deep, [y0, top(u[0])], JETTY, 0.9);
    shade(m, w, first, |p| {
        0.62 + 0.38 * ((top(p.x.clamp(u[0], u[1])) - p.y) / 1.).clamp(0., 1.)
    });
    m.brush([0.3, 0.29, 0.27]);
    shelf(m, w, u, y0, [-6., JETTY], -1.);
    let m = &mut b.wood;
    m.brush([0.95, 0.95, 0.95]);
    let at = |u: f32, y: f32| w.at(u, y, JETTY + 0.01);
    let rails = [y0 + 0.12, y0 + 1.42];
    beam(
        m,
        [at(u[0] - 0.05, rails[0]), at(u[1], rails[0])],
        [0.14, 0.09],
        w.out,
        30,
    );
    beam(
        m,
        [at(u[0], rails[1]), at(u[1], rails[1])],
        [0.075, 0.045],
        w.out,
        31,
    );
    beam(
        m,
        [at(u[0] - 0.05, top(u[0]) - 0.1), at(u[1], top(u[1]) - 0.1)],
        [0.1, 0.06],
        w.out,
        32,
    );
    for (i, x) in [u[0] + 0.09, 0.72, 1.62, 2.42, 2.92]
        .into_iter()
        .enumerate()
    {
        beam(
            m,
            [at(x, y0 + 0.2), at(x, top(x) - 0.1)],
            [0.08, 0.05],
            w.out,
            33 + i,
        );
    }
    beam(
        m,
        [at(0.05, y0 + 0.25), at(0.66, rails[1] - 0.05)],
        [0.065, 0.04],
        w.out,
        39,
    );
    beam(
        m,
        [at(2.86, y0 + 0.25), at(2.48, rails[1] - 0.05)],
        [0.065, 0.04],
        w.out,
        40,
    );
    for i in 0..4 {
        let x = 1.76 + 0.18 * i as f32;
        beam(
            m,
            [
                at(x, rails[1] + 0.1),
                at(x + 0.01, top(x) - 0.22 - 0.04 * (i % 2) as f32),
            ],
            [0.082, 0.05],
            w.out,
            41 + i,
        );
    }
    // Brackets, from the wall out to the foot of the storey.
    for (i, x) in [0.12, 1.06, 2.0, 2.88].into_iter().enumerate() {
        beam(
            m,
            [w.at(x, y0 - 0.72, 0.02), w.at(x, y0 - 0.02, JETTY - 0.04)],
            [0.06, 0.07],
            w.along,
            46 + i,
        );
        beam(
            m,
            [w.at(x, y0 - 0.07, -0.1), w.at(x, y0 - 0.07, JETTY + 0.07)],
            [0.07, 0.07],
            w.up,
            50 + i,
        );
    }
    let at = |u: f32, y: f32| west.at(u, y, JETTY + 0.01);
    let end = top(u[0]);
    beam(
        m,
        [at(deep[0], rails[0]), at(deep[1] + 0.05, rails[0])],
        [0.14, 0.09],
        west.out,
        54,
    );
    beam(
        m,
        [at(deep[0], rails[1]), at(deep[1], rails[1])],
        [0.075, 0.045],
        west.out,
        55,
    );
    beam(
        m,
        [at(deep[0], end - 0.1), at(deep[1] + 0.05, end - 0.1)],
        [0.1, 0.06],
        west.out,
        56,
    );
    for (i, x) in [2.1, 3.3, 4.5, 5.7, 6.9, deep[1] - 0.09]
        .into_iter()
        .enumerate()
    {
        beam(
            m,
            [at(x, y0 + 0.2), at(x, end - 0.1)],
            [0.08, 0.05],
            west.out,
            57 + i,
        );
        if i > 0 {
            beam(
                m,
                [
                    west.at(x, y0 - 0.72, 0.02),
                    west.at(x, y0 - 0.02, JETTY - 0.04),
                ],
                [0.06, 0.07],
                west.along,
                64 + i,
            );
        }
    }
    beam(
        m,
        [at(2.2, y0 + 0.25), at(3.22, end - 0.2)],
        [0.065, 0.04],
        west.out,
        70,
    );
    beam(
        m,
        [at(6.98, end - 0.2), at(8.2, y0 + 0.25)],
        [0.065, 0.04],
        west.out,
        71,
    );
}

/// The walls on either side, back to the chapel.
fn ends(b: &mut Works, east: &Wall, west: &Wall) {
    const BLIND: Arch = Arch {
        u: 4.9,
        half: 0.75,
        spring: 1.95,
        rise: 1.15,
    };
    let m = &mut b.ashlar;
    m.brush([0.94, 0.92, 0.88]);
    m.shift = vec2(0.44, 0.83);
    let first = m.mesh.positions.len();
    let hole = below(&BLIND.curve(0., 8), SOIL);
    walled(
        m,
        west,
        [[0., 8.], [SOIL, SOIL], [0.8, 0.8]],
        WING_D,
        &hole,
        |_| STOREY[0],
    );
    shade(m, west, first, |p| {
        0.55 + 0.45 * ((STOREY[0] - p.y) / 1.2).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    m.brush(ARCH);
    voussoirs(m, west, &BLIND.curve(0., 9), 0.2, [-0.3, 0.03], 0.27, 17);
    for side in [-1., 1.] {
        cheek(
            m,
            west,
            BLIND.u + side * BLIND.half,
            [SOIL, BLIND.spring],
            [-0.3, WING_D],
            -side,
        );
    }
    b.rubble.brush(FILL);
    b.rubble.shift = vec2(0.22, 0.5);
    sealed(&mut b.rubble, west, &BLIND, SOIL, -0.3, 0.5);
    // The gable of the shed. The lane sees two thirds of it.
    let m = &mut b.rubble;
    m.brush(ROUGH);
    m.shift = vec2(0.77, 0.11);
    let first = m.mesh.positions.len();
    let top = |u: f32| SHED_RIDGE - 0.1 - (SHED_RIDGE - SHED_EAVES) * (u - 4.2).abs() / 4.2;
    walled(
        m,
        east,
        [[0., 8.], [SOIL, SOIL], [0.8, 0.8]],
        WING_D,
        &[],
        top,
    );
    shade(m, east, first, |p| {
        0.62 + 0.38 * ((top(p.x) - p.y) / 1.).clamp(0., 1.)
    });
    let m = &mut b.wood;
    m.brush(WEATHERED);
    let at = |u: f32, y: f32, d: f32| east.at(u, y, d);
    beam(
        m,
        [at(5.6, -0.3, 0.12), at(3.1, 3.4, 0.06)],
        [0.11, 0.09],
        east.out,
        90,
    );
    beam(
        m,
        [at(2.4, 3.42, 0.05), at(4.4, 3.36, 0.05)],
        [0.1, 0.05],
        east.out,
        91,
    );
}

fn roofs(b: &mut Works, w: &Wall) {
    // The wing, behind a gable that has lost half its coping.
    let m = &mut b.slate;
    m.brush([0.9, 0.91, 0.93]);
    for side in [-1., 1.] {
        let half = (WING[1] - WING[0]) / 2.;
        let eaves = MIDDLE + side * (half + 0.28);
        let low = gable(eaves) - 0.12;
        pitch(
            m,
            [w.at(eaves, low, -0.3), w.at(eaves, low, WING_BACK)],
            [
                w.at(MIDDLE, RIDGE - 0.12, -0.3),
                w.at(MIDDLE, RIDGE - 0.12, WING_BACK),
            ],
            0.18,
            21,
        );
    }
    // The storey leans on the wing.
    let roof = |u: f32| STOREY[1] + 0.35 * (u - LOW[0]);
    let m = &mut b.slate;
    m.brush([1.05, 0.96, 0.88]);
    let [low, high] = [LOW[0] - JETTY - 0.3, LOW[1] + 0.02];
    pitch(
        m,
        [w.at(low, roof(low), JETTY + 0.3), w.at(low, roof(low), -6.)],
        [
            w.at(high, roof(high), JETTY + 0.3),
            w.at(high, roof(high), -6.),
        ],
        0.05,
        25,
    );
    b.wood.brush([0.9, 0.9, 0.9]);
    let verge = [
        w.at(low, roof(low) - 0.09, JETTY + 0.27),
        w.at(high, roof(high) - 0.09, JETTY + 0.27),
    ];
    beam(&mut b.wood, verge, [0.09, 0.02], w.out, 95);
    // The shed: field stones under more boards than slates.
    let m = &mut b.slate;
    m.brush([0.82, 0.86, 0.82]);
    let (ridge, back) = (-4.2, -8.);
    for [d, y] in [[-0.02, SHED_EAVES], [back, SHED_EAVES + 0.5]] {
        pitch(
            m,
            [w.at(SHED[0], y, d), w.at(SHED[1] + 0.2, y, d)],
            [
                w.at(SHED[0], SHED_RIDGE, ridge),
                w.at(SHED[1] + 0.2, SHED_RIDGE, ridge),
            ],
            0.14,
            27,
        );
    }
    let m = &mut b.wood;
    m.brush([1.6, 1.7, 1.8]);
    let up = (w.at(0., SHED_RIDGE, ridge) - w.at(0., SHED_EAVES, -0.02)).normalize();
    for (i, [u, t]) in [[12.8, 0.12], [15.9, 0.42]].into_iter().enumerate() {
        let foot = w
            .at(u, SHED_EAVES, -0.02)
            .lerp(w.at(u, SHED_RIDGE, ridge), t);
        mended(m, foot, [w.along, up], [2.1, 1.7], 25 + i);
    }
    // The flue, of the same field stones.
    let m = &mut b.rubble;
    m.brush([0.7, 0.68, 0.66]);
    let [u, y, d] = STACK;
    let at = w.at((u[0] + u[1]) / 2., 0., (d[0] + d[1]) / 2.);
    let half = (u[1] - u[0]) / 2.;
    for out in [w.out, -w.out, w.along, -w.along] {
        let side = Wall::new(at, out);
        panel(m, &side, [-half, half], y, half, 0.9);
        let cap = half + 0.07;
        panel(m, &side, [-cap, cap], [y[1] - 0.12, y[1]], cap, 0.9);
    }
    shelf(
        m,
        w,
        [u[0] - 0.07, u[1] + 0.07],
        y[1],
        [d[0] - 0.07, d[1] + 0.07],
        1.,
    );
    shelf(
        m,
        w,
        [u[0] - 0.07, u[1] + 0.07],
        y[1] - 0.12,
        [d[0] - 0.07, d[1] + 0.07],
        -1.,
    );
    // The sides of the wing over the lower roofs.
    let m = &mut b.ashlar;
    m.brush([0.9, 0.89, 0.86]);
    m.shift = vec2(0.09, 0.66);
    for (u, foot, side) in [(WING[0], STOREY[0], -1.), (WING[1], SHED_EAVES - 0.4, 1.)] {
        let wall = Wall::new(w.at(u, 0., 0.), w.along * side);
        let back = -WING_BACK;
        let span = if side < 0. {
            [-back, WING_D]
        } else {
            [-WING_D, back]
        };
        panel(m, &wall, span, [foot, EAVES - 0.05], 0., 1.6);
    }
    m.shift = Vec2::ZERO;
    // Coping up the gable, and the stones it started from.
    m.brush([0.97, 0.97, 0.95]);
    for side in [-1., 1.] {
        let foot = vec2(MIDDLE + side * 4.52, EAVES - 0.2);
        let tip = vec2(MIDDLE + side * 0.02, RIDGE + 0.02);
        let n = 10;
        for i in 0..n {
            // On the west side a run of them has fallen into the valley.
            if side < 0. && (3..6).contains(&i) {
                continue;
            }
            let (p, q) = (
                foot.lerp(tip, i as f32 / n as f32),
                foot.lerp(tip, (i as f32 + 0.985) / n as f32),
            );
            let up = vec2(0., 0.24 + 0.03 * chance(33, i));
            dressed(
                m,
                w,
                [p, q, q + up, p + up],
                [-0.42, 0.07 + 0.02 * chance(34, i)],
                i + 3,
            );
        }
        stone(
            m,
            w,
            beside(MIDDLE, side, [4.22, 4.67]),
            [EAVES - 0.55, EAVES - 0.05],
            [-0.42, 0.09],
            7,
        );
    }
    stone(
        m,
        w,
        [MIDDLE - 0.16, MIDDLE + 0.16],
        [RIDGE + 0.1, RIDGE + 0.62],
        [-0.36, 0.05],
        2,
    );
}

/// What four hundred years have done to the wall: cracks, and black under every ledge.
fn age(b: &mut Works, w: &Wall, east: &Wall, west: &Wall) {
    let m = &mut b.rubble;
    m.shift = Vec2::ZERO;
    crack(m, w, vec2(11.2, LAST_TOP), 3.3, 0.003, -1., 61);
    crack(m, w, vec2(9.05, LOFT[1][0] - 0.13), 2.3, 0.003, -1., 64);
    crack(m, w, vec2(6.4, 9.6), 6.6, GREAT_D + 0.004, 1., 67);
    putlogs(m, w, &[[8.5, 3.05], [11.3, 2.95], [9.75, 4.75]], 0.004);
    let m = &mut b.soot;
    m.brush([1., 1., 1.]);
    for (u, y, d) in [
        ([8.45, 9.6], [2.1, LOFT[1][0] - 0.1], 0.),
        ([10.3, 11.7], [2.7, LAST_TOP], 0.),
        ([9.7, 10.95], [-0.1, SHELF[1][0]], 0.),
        ([0.1, 2.9], [2.9, STOREY[0]], WING_D + 0.02),
        ([12.6, 15.1], [0.4, SHED_EAVES], SHED_D),
        ([15.6, 18.9], [1.2, SHED_EAVES], SHED_D),
    ] {
        stain(m, w, u, y, d);
    }
    stain(m, east, [0.3, 3.2], [0.3, 4.6], WING_D);
    stain(m, west, [2.2, 4.3], [1., STOREY[0]], WING_D);
    stain(m, west, [5.8, 7.9], [1.6, STOREY[0]], WING_D);
}
