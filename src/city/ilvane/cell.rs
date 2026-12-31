//! The north side: the gable wall of an old wing with the anchoress's cell behind it. `u`
//! runs along the lane from the west, as the wall is seen, `y` up from the floor of the
//! cell and `d` out into the lane.
//!
//! The wing had one huge arch. It was walled up in at least three goes, and the last of
//! the masons left the squint. Nobody walks nearer than a quarter of a metre, and nothing
//! under 2.5 m stands further out than that.

use super::{
    LANE_LIGHT,
    stone::*,
    verses::{CELL_M, SIDE, VERSES},
};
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
pub(super) const STOREY: Span = [5.2, 7.9];
pub(super) const JETTY: f32 = 0.36;
/// A roof of boards runs along the low wall between the arch and the timber.
const PENTICE: Span = [4.2, 4.42];
pub(super) const SHED_EAVES: f32 = 4.2;
pub(super) const SHED_RIDGE: f32 = 7.;
/// How far in its ridge lies, and its far eaves.
const SHED_TOP: f32 = -4.2;
const SHED_BACK: f32 = -8.;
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
const GREAT_D: f32 = -0.32;
const GREAT_ORDERS: usize = 4;
const GREAT_WIDE: f32 = 0.255;
/// The doorway that was left in it, and the smaller one left in that.
const DOOR: Arch = Arch {
    u: 6.3,
    half: 1.55,
    spring: 3.6,
    rise: 2.55,
};
const DOOR_D: f32 = -0.52;
const WICKET: Arch = Arch {
    u: 6.3,
    half: 1.33,
    spring: 2.3,
    rise: 1.85,
};
const WICKET_D: f32 = -0.66;
/// The last wall: the ashlar with the squint, from the doorway to the corner.
const LAST: Span = [8.15, 11.75];
const LAST_TOP: f32 = 5.75;
const LOFT: [Span; 2] = [[8.62, 9.36], [4.05, 5.35]];

/// The one living opening in the wall, with its middle at the height of a mouth.
pub(super) const SQUINT: [Span; 2] = [[9.97, 10.63], [1.40, 1.72]];
/// Where the grille sits.
const GRILLE_D: f32 = -0.17;
const THROAT: [Span; 2] = [[10.03, 10.57], [1.42, 1.70]];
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
pub(super) const SHELF: [Span; 3] = [[9.88, 10.72], [1.31, 1.40], [-0.05, 0.095]];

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
}

/// How near a place is to a line of straight pieces, up to 9 m.
fn near(p: Vec2, line: &[Vec2]) -> f32 {
    let mut least = 9_f32;
    for pair in line.windows(2) {
        let step = pair[1] - pair[0];
        let share = ((p - pair[0]).dot(step) / step.dot(step).max(1e-9)).clamp(0., 1.);
        least = least.min(p.distance(pair[0] + step * share));
    }
    least
}

fn wing(b: &mut Works, w: &Wall) {
    let wide = GREAT_ORDERS as f32 * GREAT_WIDE;
    let m = &mut b.ashlar;
    m.brush(OLD);
    let outer = Arch::new(MIDDLE, GREAT.half, GREAT.spring, GREAT.rise).curve(wide, 12);
    let first = m.mesh.positions.len();
    let size = [WING, [SOIL, SOIL], [0.8, 0.8]];
    walled(m, w, size, WING_D, &below(&outer, SOIL), gable);
    // Soot under the slopes of the gable.
    shade(m, w, first, |p| {
        0.72 + 0.28 * ((gable(p.x) - p.y) / 1.1).clamp(0., 1.)
    });
    // The old mouldings. On the right they end behind the last wall.
    m.brush(ARCH);
    let mut path = stilted(&GREAT.curve(0., 14), SOIL);
    // The right leg would come down through the squint.
    let end = path.len() - 1;
    path[end].y = GREAT.spring - 0.1;
    let first = m.mesh.positions.len();
    let profile = orders(GREAT_ORDERS, GREAT_WIDE, [GREAT_D, WING_D]);
    drums(m, w, &path, &profile, 0.62, 3);
    shade(m, w, first, |p| {
        0.62 + 0.38 * ((p.z - GREAT_D + 0.05) / 0.3).clamp(0., 1.)
    });
    for i in 0..GREAT_ORDERS {
        let r = GREAT.u - GREAT.half - i as f32 * GREAT_WIDE;
        let d = GREAT_D + i as f32 * (WING_D - GREAT_D) / GREAT_ORDERS as f32;
        let high = 0.40 - 0.05 * i as f32;
        let u = [r - GREAT_WIDE + 0.01, r];
        stone(m, w, u, [SOIL, high], [GREAT_D - 0.1, d + 0.10], 40 + i);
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
        let open = (near(p.xy(), &line) / 0.6).clamp(0., 1.);
        0.60 + 0.40 * open * (2. - open)
    });
}

/// The doorway in the filling, and the wicket in the doorway, each shut in its turn.
fn doorway(b: &mut Works, w: &Wall) {
    let m = &mut b.ashlar;
    m.brush(ARCH);
    let ring = DOOR.curve(0., 12);
    voussoirs(m, w, &ring, 0.25, [DOOR_D, GREAT_D + 0.08], 0.33, 11);
    // Its left jamb leans on the old shafts, its right one is a pier of its own.
    m.brush([0.7, 0.69, 0.67]);
    for side in [-1., 1.] {
        let u = DOOR.u + side * (DOOR.half + 0.005);
        cheek(
            m,
            w,
            u,
            [SOIL, DOOR.spring + 0.02],
            [DOOR_D, GREAT_D],
            -side,
        );
    }
    m.brush(OLD);
    for (u, seed) in [([4.44, 4.76], 40), ([7.83, 8.15], 60)] {
        let right = seed == 60;
        let out = if right { 0.045 } else { GREAT_D + 0.06 };
        let mut y = SOIL;
        let mut i = 0;
        while y < DOOR.spring - 0.3 {
            let high = (0.42 + 0.10 * chance(seed, i)).min(DOOR.spring - 0.16 - y);
            let step = 0.010 * chance(seed + 1, i);
            stone(m, w, u, [y, y + high], [DOOR_D, out + step], seed + i);
            y += high;
            i += 1;
        }
        // One dark block for a capital.
        m.brush([0.66, 0.63, 0.58]);
        let cap = [DOOR.spring - 0.16, DOOR.spring + 0.01];
        stone(
            m,
            w,
            [u[0] - 0.05, u[1] + 0.05],
            cap,
            [DOOR_D, out + 0.055],
            seed,
        );
        m.brush(OLD);
    }
    stone(m, w, [7.78, 8.19], [SOIL, 0.33], [DOOR_D, 0.13], 3);
    let m = &mut b.rubble;
    m.brush(FILL);
    m.shift = vec2(0.67, 0.43);
    let hole = below(&WICKET.curve(0., 10), SOIL);
    let line = stilted(&DOOR.curve(0., 10), SOIL);
    let first = m.mesh.positions.len();
    let span = [DOOR.u - DOOR.half, DOOR.u + DOOR.half];
    let size = [span, [SOIL, SOIL], [0.3, 0.4]];
    walled(m, w, size, DOOR_D, &hole, |u| crown(&DOOR, u));
    shade(m, w, first, |p| {
        0.62 + 0.38 * (near(p.xy(), &line) / 0.4).clamp(0., 1.)
    });
    let m = &mut b.ashlar;
    m.brush([0.94, 0.94, 0.93]);
    let ring = WICKET.curve(0., 10);
    voussoirs(m, w, &ring, 0.17, [WICKET_D, DOOR_D + 0.06], 0.27, 23);
    for side in [-1., 1.] {
        let u = beside(WICKET.u, side, [WICKET.half, WICKET.half + 0.17]);
        let edge = WICKET.u + side * WICKET.half;
        let mut y = SOIL;
        let mut i = 0;
        while y < WICKET.spring - 0.02 {
            let high = (0.33 + 0.09 * chance(24, i)).min(WICKET.spring - y);
            stone(m, w, u, [y, y + high], [WICKET_D, DOOR_D + 0.05], 24 + i);
            y += high;
            i += 1;
        }
        cheek(m, w, edge, [SOIL, WICKET.spring], [WICKET_D, DOOR_D], -side);
    }
    b.rubble.shift = vec2(0.13, 0.71);
    sealed(&mut b.rubble, w, &WICKET, SOIL, WICKET_D, 0.36);
}

/// Long and short stones at a corner, worn round. The wall ends at `u[0]`, and the long
/// ones reach in to `u[1]`.
fn corner(m: &mut Carving, w: &Wall, u: Span, y: Span, d: Span, seed: usize) {
    let at = u[0];
    let side = (u[0] - u[1]).signum();
    let mut low = y[0];
    let mut i = 0;
    while low < y[1] - 0.1 {
        let high = (0.285 + 0.04 * chance(seed, i)).min(y[1] - low);
        let long = (u[0] - u[1]).abs() * if i % 2 == 0 { 0.9 } else { 0.5 };
        let long = long * (1. + 0.1 * chance(seed + 2, i));
        let out = d[1] + 0.006 * chance(seed + 1, i);
        // The corner of each has worn away by its own measure, and some have broken.
        let worn = 0.018 + 0.016 * chance(seed + 3, i);
        let broken = if chance(seed + 4, i) > 0.72 { 0.07 } else { 0. };
        let edge = at - side * worn;
        let points = [
            vec2(at - side * long, low),
            vec2(edge - side * broken, low),
            vec2(edge, low + high),
            vec2(at - side * long, low + high),
        ];
        // The mortar beside it and under it, and the stone.
        let brush = m.mesh.brush;
        m.mesh.brush = brush.map(|c| c * 0.62);
        let end = at - side * (long + 0.005);
        let joint = [
            vec2(end, low - 0.005),
            vec2(edge, low - 0.005),
            vec2(edge, low + high),
            vec2(end, low + high),
        ];
        m.flat(w, joint, d[1] - 0.008);
        m.mesh.brush = brush;
        dressed(m, w, points, [d[0], out], seed + i);
        low += high;
        i += 1;
    }
}

/// The ashlar that carries the squint and the cross. It hides one leg of the great arch
/// and ends raggedly over the window of the loft.
fn last_wall(b: &mut Works, w: &Wall) {
    let m = &mut b.ashlar;
    m.brush(OLD);
    m.shift = vec2(0.37, 0.58);
    let part = 9.66;
    let first = m.mesh.positions.len();
    let size = |u: Span| [u, [SOIL, SOIL], [0.45, 0.6]];
    let hole = square(LOFT[0], LOFT[1]);
    walled(m, w, size([LAST[0], part]), 0., &hole, |_| LAST_TOP);
    let hole = square(SQUINT[0], SQUINT[1]);
    walled(m, w, size([part, LAST[1] - 0.04]), 0., &hole, |_| LAST_TOP);
    shade(m, w, first, |p| {
        0.84 + 0.16 * ((p.y + 0.1) / 1.2).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    cheek(m, w, LAST[0], [SOIL, LAST_TOP], [GREAT_D, 0.], -1.);
    torn(m, w, LAST, LAST_TOP, [GREAT_D, 0.01], 31);
    let u = [LAST[1], LAST[1] - 0.6];
    corner(m, w, u, [SOIL, LAST_TOP], [SHED_D, 0.010], 77);
    // The window of the loft. The boards in it are as black as what is behind them.
    let [u, y] = LOFT;
    m.brush([0.5, 0.49, 0.47]);
    for (side, x) in [(1., u[0]), (-1., u[1])] {
        cheek(m, w, x, y, [-0.36, 0.], side);
    }
    shelf(m, w, u, y[1], [-0.36, 0.], -1.);
    shelf(m, w, u, y[0], [-0.36, 0.], 1.);
    m.brush(ARCH);
    let sill = [y[0] - 0.13, y[0]];
    stone(m, w, [u[0] - 0.13, u[1] + 0.15], sill, [-0.1, 0.08], 8);
    let head = [y[1], y[1] + 0.27];
    stone(m, w, [u[0] - 0.16, u[1] + 0.12], head, [-0.1, 0.008], 9);
    let m = &mut b.wood;
    m.brush([0.22, 0.22, 0.22]);
    panel(m, w, u, y, -0.36, 1.);
    m.brush(TARRED);
    for i in 0..3 {
        let x = u[0] + 0.1 + 0.24 * i as f32;
        let low = w.at(x, y[0], -0.24);
        let high = w.at(x + 0.03, y[1] - 0.1 * i as f32, -0.24);
        beam(m, [low, high], [0.08, 0.014], w.out, 50 + i);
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
            let deep = near[i].distance(far[i]);
            // The joints of the wall go on into it.
            let from = vec2(0.7 * i as f32, 0.3);
            m.face(
                [near[i], near[j], far[j], far[i]],
                inward,
                [
                    from,
                    from + vec2(long, 0.),
                    from + vec2(long, deep),
                    from + vec2(0., deep),
                ],
            );
        }
    }
    // Long cracked stones over it, in the face of the wall.
    let [u, y] = SQUINT;
    let m = &mut b.ashlar;
    m.brush([1.04, 1.03, 1.01]);
    let [low, middle, high] = [y[1] + 0.008, y[1] + 0.165, y[1] + 0.35];
    for (i, [a, z, foot, head, dip]) in [
        [u[0] - 0.14, u[0] + 0.395, low, middle, 0.010],
        [u[0] + 0.41, u[1] + 0.17, low, middle - 0.004, -0.006],
        [u[0] - 0.28, u[0] + 0.29, middle + 0.014, high, -0.008],
        [
            u[0] + 0.305,
            u[1] + 0.05,
            middle + 0.012,
            high - 0.012,
            0.012,
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let corners = [
            vec2(a, foot),
            vec2(z, foot + dip * 0.4),
            vec2(z - 0.004, head + dip),
            vec2(a + 0.003, head),
        ];
        bedded(
            m,
            w,
            corners,
            0.,
            0.006 + 0.002 * (i % 2) as f32,
            [1, 6, 3, 9][i],
        );
    }
    worn_shelf(m, w);
    let m = &mut b.iron;
    m.brush([2.4, 1.9, 1.5]);
    let [u, y] = THROAT;
    for i in 0..5 {
        let x = u[0] + (u[1] - u[0]) * (i as f32 + 1.) / 6.;
        let foot = w.at(x, y[0] - 0.02, GRILLE_D);
        let head = w.at(x + 0.004 * chance(6, i), y[1] + 0.02, GRILLE_D);
        beam(m, [foot, head], [0.007, 0.007], w.out, i);
    }
    for i in 0..2 {
        let at = y[0] + (y[1] - y[0]) * (i as f32 + 1.) / 3.;
        let ends = [
            w.at(u[0] - 0.02, at, GRILLE_D + 0.012),
            w.at(u[1] + 0.02, at, GRILLE_D + 0.012),
        ];
        beam(m, ends, [0.006, 0.006], w.out, 4 + i);
    }
}

/// Whoever brings honest news to the squint gets a verse for it, and cuts a stroke in the wall there,
/// five and five. The oldest are all but worn away. Those low down are the children's. The picture
/// has the depth of them, so that they lie in the stone and not on it.
pub(super) fn verses(w: &Wall) -> Carving {
    let mut m = Carving::new(1.);
    for ([u, y], size, turn, place) in VERSES {
        // As light as the stone they are cut in, which is darker towards its foot. The rain and the
        // moss come later, as on the wall.
        let light = 0.84 + 0.16 * ((y + 0.1) / 1.2).clamp(0., 1.);
        m.brush(LANE_LIGHT.map(|c| c * light));
        let half = CELL_M / 2. * size;
        let (sin, cos) = (turn.sin(), turn.cos());
        let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
        m.face(
            corners.map(|[a, b]| {
                let along = u + (a * cos - b * sin) * half;
                w.at(along, y + (a * sin + b * cos) * half, 0.003)
            }),
            w.out,
            corners.map(|[a, b]| vec2(place[0] + 0.5 + a * 0.5, place[1] + 0.5 - b * 0.5) / SIDE),
        );
    }
    m
}

/// Elbows and bowls have worn a hollow in the shelf. It is one stone of the wall that was
/// left a hand further out.
fn worn_shelf(m: &mut Carving, w: &Wall) {
    const PARTS: usize = 14;
    const EDGE: usize = 8;
    let [u, y, d] = SHELF;
    let (bed, even) = super::stone::block(9);
    m.brush([0.92, 0.91, 0.88].map(|c| c * even));
    let shift = m.shift;
    m.shift = Vec2::ZERO;
    let at = |i: usize, k: usize| {
        let s = i as f32 / PARTS as f32;
        let x = (s - 0.5) / 0.27;
        let dip = (-x * x).exp();
        // From the wall over the hollow, round the edge and in under it.
        let [out, high, low] = [
            [0., 1., 0.10],
            [0.55, 1., 0.24],
            [0.86, 0.95, 0.27],
            [0.97, 0.80, 0.22],
            [1., 0.56, 0.10],
            [0.97, 0.28, 0.02],
            [0.86, 0.08, 0.],
            [0.55, 0., 0.],
            [0., 0., 0.],
        ][k];
        let deep = d[1] - 0.010 * dip + 0.004 * chance(5, i);
        let high = high - low * dip + 0.02 * chance(8 + k, i);
        w.at(
            u[0] + (u[1] - u[0]) * s,
            y[0] + (y[1] - y[0]) * high,
            d[0] + (deep - d[0]) * out,
        )
    };
    let normal = |i: usize, k: usize| {
        let (a, z) = (i.max(1) - 1, (i + 1).min(PARTS));
        let (e, f) = (k.max(1) - 1, (k + 1).min(EDGE));
        let n = (at(z, k) - at(a, k)).cross(at(i, f) - at(i, e));
        let out = w.out + w.up * (1. - k as f32 / 4.);
        let n = if n.dot(out) < 0. { -n } else { n };
        n.normalize_or(w.out)
    };
    for i in 0..PARTS {
        for k in 0..EDGE {
            let knots = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)];
            m.smooth(
                knots.map(|(i, k)| at(i, k)),
                knots.map(|(i, k)| normal(i, k)),
                knots.map(|(i, k)| bed + vec2(0.04 * i as f32 - 0.28, 0.028 * k as f32 - 0.11)),
            );
        }
    }
    for (i, side) in [(0, -1.), (PARTS, 1.)] {
        for k in 1..EDGE {
            m.face(
                [at(i, 0), at(i, k), at(i, k + 1)],
                w.along * side,
                [bed, bed + vec2(0.1, 0.), bed + vec2(0.1, 0.1)],
            );
        }
    }
    m.shift = shift;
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
    let size = [[-u[1], -u[0]], [y[0], y[0]], [1.3, 1.3]];
    walled(m, &back, size, 0., &hole, |_| y[1]);
    let [x, high, deep] = CANDLE;
    let stick = [
        [0.05, 0.],
        [0.055, 0.02],
        [0.016, 0.03],
        [0.015, 0.16],
        [0., 0.165],
    ];
    lathe(m, w.at(x, high - 0.165, deep), &stick, 8);
    let m = &mut b.wood;
    m.brush([0.35, 0.33, 0.3]);
    let ends = [
        w.at(u[0], high - 0.19, deep),
        w.at(x + 0.15, high - 0.19, deep),
    ];
    beam(m, ends, [0.10, 0.018], w.up, 9);
}

/// Wrought iron, let into the wall over the squint. The smith drew every arm to a point,
/// and none of them straight.
fn cross(b: &mut Works, w: &Wall) {
    const FOOT: Vec2 = vec2(10.32, 2.42);
    const HEAD: Vec2 = vec2(10.24, 3.82);
    let m = &mut b.iron;
    m.brush([1.9, 1.5, 1.2]);
    let knot = FOOT.lerp(HEAD, 0.66);
    let across = (HEAD - FOOT).perp().normalize();
    let arms = [
        (FOOT, [0.007, 0.034]),
        (HEAD, [0.012, 0.034]),
        (knot + across * 0.27 + vec2(0., 0.022), [0.013, 0.029]),
        (knot - across * 0.25 - vec2(0., 0.004), [0.008, 0.029]),
    ];
    for (arm, (tip, half)) in arms.into_iter().enumerate() {
        const PARTS: usize = 6;
        let side = (knot - tip).perp().normalize();
        let end = knot + (knot - tip).normalize() * 0.03;
        let at = |k: usize, r: f32, d: f32| {
            let s = k as f32 / PARTS as f32;
            let hand = if k == 0 { 0. } else { 0.0045 };
            let middle = tip.lerp(end, s) + side * (hand * chance(90 + arm, k));
            let wide = half[0] + (half[1] - half[0]) * s.sqrt() + hand * chance(95 + arm, k);
            let p = middle + side * (r * wide);
            w.at(p.x, p.y, d)
        };
        for k in 0..PARTS {
            for r in [-1., 1.] {
                let away = (w.along * side.x + w.up * side.y) * r;
                let edge = [at(k, r, 0.026), at(k + 1, r, 0.026)];
                let ridge = [at(k, 0.15, 0.044), at(k + 1, 0.15, 0.047)];
                let foot = [at(k, r, -0.01), at(k + 1, r, -0.01)];
                let face = [edge[0], edge[1], ridge[1], ridge[0]];
                m.face(face, w.out + away * 0.5, [Vec2::ZERO; 4]);
                let flank = [edge[0], edge[1], foot[1], foot[0]];
                m.face(flank, away, [Vec2::ZERO; 4]);
            }
        }
    }
    for p in [
        knot + across * 0.2,
        knot - across * 0.17,
        FOOT + vec2(0.0, 0.2),
        HEAD - vec2(0., 0.16),
    ] {
        let nail = w.at(p.x, p.y, 0.05);
        beam(
            m,
            [nail - w.out * 0.05, nail + w.out * 0.010],
            [0.017, 0.016],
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
        spring: 2.05,
        rise: 1.5,
    };
    const GATE_D: f32 = -0.24;
    let m = &mut b.ashlar;
    m.brush([0.97, 0.95, 0.91]);
    m.shift = vec2(0.71, 0.21);
    let first = m.mesh.positions.len();
    let hole = below(&GATE.curve(0., 9), SOIL);
    // The corner is all of its own stones.
    let u = [LOW[0] + 0.05, LOW[1]];
    let size = [u, [SOIL, SOIL], [0.6, 0.6]];
    walled(m, w, size, WING_D, &hole, |_| STOREY[0]);
    shade(m, w, first, |p| {
        0.55 + 0.45 * ((STOREY[0] - p.y) / 1.2).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    m.brush(ARCH);
    voussoirs(m, w, &GATE.curve(0., 10), 0.19, [GATE_D, 0.015], 0.27, 5);
    for side in [-1., 1.] {
        let u = GATE.u + side * GATE.half;
        cheek(m, w, u, [SOIL, GATE.spring], [GATE_D, WING_D], -side);
        let u = beside(GATE.u, side, [GATE.half - 0.03, GATE.half + 0.22]);
        stone(
            m,
            w,
            u,
            [GATE.spring - 0.15, GATE.spring + 0.01],
            [GATE_D, 0.045],
            7,
        );
    }
    // The arch leaves little room beside it.
    let u = [LOW[0], LOW[0] + 0.37];
    let y = [SOIL, STOREY[0]];
    corner(m, w, u, y, [-0.5, WING_D + 0.012], 57);
    b.rubble.brush(FILL);
    b.rubble.shift = vec2(0.52, 0.05);
    sealed(&mut b.rubble, w, &GATE, SOIL, GATE_D, 0.36);
    // Rotten planks somebody has leaned there, one of them as broad as a door.
    let m = &mut b.wood;
    let planks = [
        [2.66, 2.86, 1.95, 0.085, 0.23],
        [2.98, 3.02, 2.12, 0.165, 0.20],
        [3.24, 3.10, 1.72, 0.07, 0.235],
        [3.42, 3.36, 1.5, 0.09, 0.17],
    ];
    for (i, [foot, head, tall, half, out]) in planks.into_iter().enumerate() {
        let green = if i == 1 { 1.2 } else { 1. };
        m.brush([1.7, 2.0 * green, 1.95]);
        let ends = [w.at(foot, -0.2, out), w.at(head, tall, 0.045)];
        beam(m, ends, [half, 0.019], w.out, 60 + i);
    }
    // The roof of boards over the arch, on a ledge of stone.
    let m = &mut b.wood;
    m.brush([1.5, 1.65, 1.8]);
    for i in 0..9 {
        let x = LOW[0] - 0.12 + 0.35 * i as f32;
        let slip = 0.03 * chance(66, i);
        let ends = [
            w.at(x + 0.16, PENTICE[1] + 0.02, -0.03),
            w.at(x + 0.16, PENTICE[0] + slip, 0.30 + slip),
        ];
        beam(m, ends, [0.168, 0.013], w.up + w.out * 0.7, 66 + i);
    }
    let ends = [
        w.at(LOW[0] - 0.1, PENTICE[0] - 0.03, 0.2),
        w.at(LOW[1], PENTICE[0] - 0.05, 0.2),
    ];
    beam(m, ends, [0.05, 0.045], w.out, 65);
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
    let size = [SHED, [SOIL, SOIL], [0.6, 0.6]];
    walled(m, w, size, SHED_D, &hole, |_| SHED_EAVES + 0.25);
    shade(m, w, first, |p| {
        let corner = ((p.x - SHED[0]) / 1.2).clamp(0., 1.);
        let roof = ((SHED_EAVES + 0.2 - p.y) / 1.2).clamp(0., 1.);
        (0.6 + 0.4 * corner) * (0.5 + 0.5 * roof)
    });
    sealed(m, w, &HATCH, SOIL, SHED_D - 0.16, 0.4);
    let m = &mut b.ashlar;
    m.brush([0.88, 0.88, 0.87]);
    let deep = [SHED_D - 0.16, SHED_D + 0.04];
    voussoirs(m, w, &HATCH.curve(0., 9), 0.2, deep, 0.28, 41);
    for side in [-1., 1.] {
        let u = beside(HATCH.u, side, [HATCH.half, HATCH.half + 0.2]);
        let mut y = SOIL;
        let mut i = 0;
        while y < HATCH.spring - 0.02 {
            let high = (0.34 + 0.08 * chance(44, i)).min(HATCH.spring - y);
            stone(m, w, u, [y, y + high], [deep[0], deep[1] - 0.01], 44 + i);
            y += high;
            i += 1;
        }
    }
    // The end of the last wall, and a buttress built against it. It is wetter there.
    cheek(
        m,
        w,
        SHED[0] - 0.05,
        [SOIL, EAVES],
        [SHED_D - 0.1, WING_D],
        1.,
    );
    m.brush([0.84, 0.84, 0.82]);
    m.shift = vec2(0.27, 0.61);
    let u = [SHED[0] - 0.05, SHED[0] + 0.78];
    panel(m, w, u, [SOIL, 3.1], -0.1, 0.5);
    cheek(m, w, u[1], [SOIL, 3.1], [SHED_D, -0.1], 1.);
    m.shift = Vec2::ZERO;
    // It is of stones that go from side to side, or meet once, in its own courses.
    let mut y = SOIL;
    let mut i = 0;
    while y < 3. {
        let high = (0.33 + 0.07 * chance(87, i)).min(3.1 - y);
        let part = u[0] + if i % 2 == 0 { 0.34 } else { 0.51 } + 0.04 * chance(88, i);
        for (k, [a, z]) in [[u[0], part], [part, u[1]]].into_iter().enumerate() {
            let out = -0.088 + 0.010 * chance(89 + k, i);
            stone(
                m,
                w,
                [a + 0.004, z - 0.004],
                [y + 0.004, y + high - 0.004],
                [-0.2, out],
                87 + 2 * i + k,
            );
        }
        y += high;
        i += 1;
    }
    // Two heavy slabs keep the rain off it. The upper one has slid.
    m.brush([0.60, 0.59, 0.50]);
    let plate = |[a, z]: Span, [low, high]: Span, [out, back]: Span| {
        [
            w.at(a, low, out),
            w.at(z, low + 0.02, out + 0.015),
            w.at(z, high, back),
            w.at(a, high - 0.02, back),
        ]
    };
    slab(
        m,
        plate([u[0], u[1] + 0.06], [3.12, 3.42], [0.0, -0.3]),
        0.11,
        5,
    );
    slab(
        m,
        plate([u[0], u[1] - 0.05], [3.36, 3.74], [-0.14, -0.46]),
        0.10,
        8,
    );
    // Field stones at the foot of the corner, half sunk.
    m.brush([0.52, 0.51, 0.47]);
    for (i, [u, d, wide, high, deep]) in [
        [11.42, 0.03, 0.22, 0.24, 0.12],
        [11.70, 0.00, 0.26, 0.40, 0.16],
        [11.98, -0.02, 0.21, 0.27, 0.17],
        [11.62, 0.05, 0.14, 0.52, 0.08],
        [12.26, -0.05, 0.24, 0.33, 0.18],
        [12.52, -0.12, 0.17, 0.20, 0.2],
        [12.10, 0.06, 0.15, 0.15, 0.12],
        [12.78, -0.24, 0.20, 0.24, 0.17],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(m, w, w.at(u, 0.02, d), Vec3::new(wide, high, deep), 20 + i);
    }
    shores(b, w);
}

/// A raking shore rests on a post by the corner. Behind it stands a frame that has held up
/// the eaves for longer than anybody remembers.
fn shores(b: &mut Works, w: &Wall) {
    let m = &mut b.wood;
    // From the corner.
    let at = |u: f32, y: f32, d: f32| w.at(SHED[0] + u, y, d);
    let out = w.out;
    m.brush(WEATHERED);
    let shore = [at(-0.36, 1.27, 0.12), at(3.35, 3.1, 0.05)];
    beam(m, shore, [0.105, 0.09], out, 1);
    // Its end is split, and a long shake runs up it.
    let way = (shore[1] - shore[0]).normalize();
    let across = way.cross(out).normalize();
    for (i, [from, long, aside]) in [
        [-0.09, 0.5, 0.062],
        [-0.05, 0.42, -0.05],
        [0.02, 0.3, 0.005],
    ]
    .into_iter()
    .enumerate()
    {
        let foot = shore[0] + way * from + across * aside;
        beam(m, [foot, foot + way * long], [0.034, 0.085], out, 5 + i);
    }
    m.brush([0.35, 0.36, 0.38]);
    for (i, [from, long, aside]) in [[0.35, 1.5, 0.02], [1.3, 1.7, -0.035], [2.5, 1.2, 0.03]]
        .into_iter()
        .enumerate()
    {
        let foot = shore[0] + way * from + across * aside + out * 0.0935;
        let bend = across * (0.02 * chance(7, i));
        beam(
            m,
            [foot, foot + way * long + bend],
            [0.006, 0.002],
            out,
            8 + i,
        );
    }
    m.brush(WEATHERED);
    trunk(
        m,
        [at(0.02, -0.4, 0.08), at(-0.04, 1.32, 0.09)],
        [0.14, 0.115],
        2,
    );
    for (i, u) in [1.5, 3.1, 5.6].into_iter().enumerate() {
        let lean = 0.07 * chance(12, i);
        let ends = [at(u, -0.4, -0.14), at(u + lean, SHED_EAVES - 0.2, -0.18)];
        trunk(m, ends, [0.11, 0.085], 10 + i);
    }
    let plate = [
        at(0.1, SHED_EAVES - 0.12, -0.18),
        at(7.15, SHED_EAVES - 0.16, -0.18),
    ];
    beam(m, plate, [0.09, 0.09], out, 14);
    let rail = [at(0.8, 2.95, -0.05), at(3.9, 2.86, -0.04)];
    beam(m, rail, [0.07, 0.045], out, 15);
    beam(
        m,
        [at(7., -0.3, 0.05), at(5.6, 2.9, -0.06)],
        [0.085, 0.07],
        out,
        16,
    );
    let strut = [at(2.25, SHED_EAVES - 0.25, -0.16), at(1.55, 3.1, -0.14)];
    beam(m, strut, [0.055, 0.045], out, 17);
}

/// How high the timbered storey is. It is lower at its west end, for its roof leans on the
/// wing.
fn storey_top(u: f32) -> f32 {
    STOREY[1] + 0.30 * (u - LOW[0])
}

/// A timbered storey over the low wall: close posts, rails and grey lime, on crooked
/// brackets over the lane. Its one window is boarded up.
fn storey(b: &mut Works, w: &Wall, west: &Wall) {
    let y0 = STOREY[0];
    let u = [LOW[0] - JETTY, LOW[1]];
    let end = storey_top(u[0]);
    let m = &mut b.plaster;
    m.brush([0.66, 0.65, 0.61]);
    let first = m.mesh.positions.len();
    let size = [u, [y0, y0], [0.8, 0.5]];
    walled(m, w, size, JETTY, &[], storey_top);
    // The end wall is seen from the west. It stands out as far.
    let deep = [2., 8. + JETTY];
    panel(m, west, deep, [y0, end], JETTY, 0.6);
    // Black under the eaves and under every rail.
    let rail = y0 + 1.34;
    shade(m, w, first, |p| {
        let top = storey_top(p.x.clamp(u[0], u[1]));
        let under = |y: f32| ((y - p.y) / 0.9).clamp(0., 1.);
        let low = if p.y < rail { under(rail) } else { 1. };
        (0.6 + 0.4 * under(top)) * (0.8 + 0.2 * low)
    });
    m.brush([0.3, 0.29, 0.27]);
    shelf(m, w, u, y0, [-6., JETTY], -1.);
    timbers(b, w, [u, [0.08, 0.1]], storey_top, 30);
    timbers(b, west, [deep, [0.1, 0.09]], |_| end, 70);
    let m = &mut b.wood;
    // Boards over the window.
    for i in 0..4 {
        let x = 1.74 + 0.17 * i as f32;
        let short = 0.04 * (i % 2) as f32;
        let ends = [
            w.at(x, rail + 0.1, JETTY + 0.03),
            w.at(x + 0.01, storey_top(x) - 0.22 - short, JETTY + 0.03),
        ];
        beam(m, ends, [0.078, 0.03], w.out, 41 + i);
    }
    for (i, x) in [0.10, 0.66, 1.22, 1.78, 2.34, 2.86].into_iter().enumerate() {
        bracket(m, w, x, 46 + i);
    }
    for i in 0..10 {
        bracket(m, west, 2.35 + 0.605 * i as f32, 56 + i);
    }
}

/// The frame on one face of the storey, posts and all, leaning a little every way.
fn timbers(b: &mut Works, w: &Wall, [u, ends]: [Span; 2], top: impl Fn(f32) -> f32, seed: usize) {
    let m = &mut b.wood;
    m.brush([1.25, 1.3, 1.35]);
    let y0 = STOREY[0];
    let at = |u: f32, y: f32| w.at(u, y, JETTY + 0.01);
    let [a, z] = u;
    let rails = [y0 + 0.11, y0 + 1.34];
    beam(
        m,
        [at(a - 0.06, rails[0]), at(z + 0.06, rails[0])],
        [0.13, 0.085],
        w.out,
        seed,
    );
    beam(
        m,
        [at(a, rails[1]), at(z, rails[1] + 0.02)],
        [0.07, 0.04],
        w.out,
        seed + 1,
    );
    let heads = [at(a - 0.06, top(a) - 0.09), at(z, top(z) - 0.09)];
    beam(m, heads, [0.09, 0.06], w.out, seed + 2);
    let n = ((z - a) / 0.44).round() as usize;
    for i in 0..n + 1 {
        let x = a + ends[0] + (z - a - ends[0] - ends[1]) * i as f32 / n as f32;
        let lean = if i == 0 || i == n {
            0.
        } else {
            0.035 * chance(seed + 5, i)
        };
        let post = [at(x - lean, y0 + 0.2), at(x + lean, top(x) - 0.1)];
        beam(m, post, [0.068, 0.045], w.out, seed + 3 + i);
    }
    // A brace at either end of the lower row.
    let low = y0 + 0.24;
    let high = rails[1] - 0.06;
    for (x, side) in [(a + 0.16, 1.), (z - 0.16, -1.)] {
        let brace = [at(x, low), at(x + side * 0.62, high)];
        beam(m, brace, [0.06, 0.05], w.out, seed + 4);
    }
}

/// A crooked bracket from the wall out to the foot of the storey, with the joist on it.
fn bracket(m: &mut Carving, w: &Wall, u: f32, seed: usize) {
    let y = STOREY[0];
    let bow = [
        w.at(u, y - 0.72, 0.03),
        w.at(u, y - 0.40, 0.09),
        w.at(u, y - 0.17, 0.20),
        w.at(u, y - 0.06, JETTY + 0.01),
    ];
    for (i, pair) in bow.windows(2).enumerate() {
        let long = (pair[1] - pair[0]).normalize() * 0.02;
        let ends = [pair[0] - long, pair[1] + long];
        beam(m, ends, [0.062, 0.058], w.along, seed + i);
    }
    let joist = [w.at(u, y - 0.02, -0.1), w.at(u, y - 0.02, JETTY + 0.09)];
    beam(m, joist, [0.068, 0.068], w.up, seed + 3);
}

/// The walls on either side, back to the chapel.
fn ends(b: &mut Works, east: &Wall, west: &Wall) {
    const BLIND: Arch = Arch {
        u: 4.9,
        half: 0.75,
        spring: 1.85,
        rise: 1.1,
    };
    let m = &mut b.ashlar;
    m.brush([0.97, 0.95, 0.91]);
    m.shift = vec2(0.44, 0.83);
    let first = m.mesh.positions.len();
    let hole = below(&BLIND.curve(0., 8), SOIL);
    let size = [[0., 8.], [SOIL, SOIL], [0.8, 0.8]];
    let short = [[0., 7.95], size[1], size[2]];
    walled(m, west, short, WING_D, &hole, |_| STOREY[0]);
    shade(m, west, first, |p| {
        0.55 + 0.45 * ((STOREY[0] - p.y) / 1.2).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    let y = [SOIL, STOREY[0]];
    corner(m, west, [8., 7.4], y, [-0.5, WING_D + 0.012], 58);
    m.brush(ARCH);
    voussoirs(m, west, &BLIND.curve(0., 9), 0.2, [-0.24, 0.02], 0.27, 17);
    for side in [-1., 1.] {
        let u = BLIND.u + side * BLIND.half;
        cheek(m, west, u, [SOIL, BLIND.spring], [-0.24, WING_D], -side);
    }
    b.rubble.brush(FILL);
    b.rubble.shift = vec2(0.22, 0.5);
    sealed(&mut b.rubble, west, &BLIND, SOIL, -0.24, 0.4);
    // The gable of the shed. The lane sees two thirds of it.
    let m = &mut b.rubble;
    m.brush(ROUGH);
    m.shift = vec2(0.77, 0.11);
    let first = m.mesh.positions.len();
    let top = |u: f32| SHED_RIDGE - 0.1 - (SHED_RIDGE - SHED_EAVES) * (u - 4.2).abs() / 4.2;
    walled(m, east, size, WING_D, &[], top);
    shade(m, east, first, |p| {
        0.62 + 0.38 * ((top(p.x) - p.y) / 1.).clamp(0., 1.)
    });
    let m = &mut b.wood;
    m.brush(WEATHERED);
    let at = |u: f32, y: f32, d: f32| east.at(u, y, d);
    trunk(
        m,
        [at(5.6, -0.3, 0.11), at(3.1, 3.4, 0.05)],
        [0.10, 0.08],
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

/// How high the slates of the wing, of the storey beside it and of the shed are over a place, along
/// the wall to the lane and out of it: the highest of them, as `roofs` lays them.
pub(super) fn over([u, out]: [f32; 2]) -> Option<f32> {
    // The eaves and the ridge as places across the slope, with how high they are, how far the ridge
    // sags, and where one is along it.
    let slope =
        |at: f32, foot: [f32; 2], head: [f32; 2], sag: f32, [from, to]: Span, along: f32| {
            let (t, s) = (
                (at - foot[0]) / (head[0] - foot[0]),
                (along - from) / (to - from),
            );
            let on = (0. ..=1.).contains(&t) && (0. ..=1.).contains(&s);
            on.then(|| Slope::height([foot[1], head[1]], sag, s, t))
        };
    let wing = [-1., 1.].map(|side| {
        let eaves = MIDDLE + side * ((WING[1] - WING[0]) / 2. + 0.28);
        let foot = [eaves, gable(eaves) - 0.12];
        slope(
            u,
            foot,
            [MIDDLE, RIDGE - 0.12],
            0.24,
            [-0.3, WING_BACK],
            out,
        )
    });
    let [low, high] = [LOW[0] - JETTY - 0.28, LOW[1] + 0.02].map(|u| [u, storey_top(u)]);
    let storey = slope(u, low, high, 0.06, [JETTY + 0.26, -6.], out);
    let span = [SHED[0] - 0.02, SHED[1] + 0.2];
    let shed = [[-0.02, SHED_EAVES], [SHED_BACK, SHED_EAVES + 0.9]]
        .map(|eaves| slope(out, eaves, [SHED_TOP, SHED_RIDGE], 0.18, span, u));
    let all = wing.into_iter().chain([storey]).chain(shed);
    all.flatten().reduce(f32::max)
}

fn roofs(b: &mut Works, w: &Wall) {
    // The wing, behind a gable that has lost half its coping.
    for side in [-1., 1.] {
        let eaves = MIDDLE + side * ((WING[1] - WING[0]) / 2. + 0.28);
        let low = gable(eaves) - 0.12;
        let roof = Slope {
            eaves: [w.at(eaves, low, -0.3), w.at(eaves, low, WING_BACK)],
            ridge: [
                w.at(MIDDLE, RIDGE - 0.12, -0.3),
                w.at(MIDDLE, RIDGE - 0.12, WING_BACK),
            ],
            sag: 0.24,
            seed: 21,
        };
        b.slate.brush(SLATES);
        roof.lay(&mut b.slate);
        roof.gaps(&mut b.slate, 5);
        b.wood.brush([1.6, 1.8, 2.]);
        roof.mend(&mut b.wood, [0.2, 0.3], [1.9, 1.5], 12);
    }
    // The storey leans on the wing.
    let [low, high] = [LOW[0] - JETTY - 0.28, LOW[1] + 0.02];
    let front = JETTY + 0.26;
    let roof = Slope {
        eaves: [
            w.at(low, storey_top(low), front),
            w.at(low, storey_top(low), -6.),
        ],
        ridge: [
            w.at(high, storey_top(high), front),
            w.at(high, storey_top(high), -6.),
        ],
        sag: 0.06,
        seed: 25,
    };
    b.slate.brush([1.35, 1.12, 0.92]);
    roof.lay(&mut b.slate);
    let m = &mut b.wood;
    m.brush([1.2, 1.25, 1.3]);
    let verge = [
        w.at(low, storey_top(low) - 0.08, front - 0.03),
        w.at(high, storey_top(high) - 0.08, front - 0.03),
    ];
    beam(m, verge, [0.08, 0.02], w.out, 95);
    // The shed: field stones under more boards than slates.
    let span = [SHED[0] - 0.02, SHED[1] + 0.2];
    for (i, [d, y]) in [[-0.02, SHED_EAVES], [SHED_BACK, SHED_EAVES + 0.9]]
        .into_iter()
        .enumerate()
    {
        let roof = Slope {
            eaves: span.map(|u| w.at(u, y, d)),
            ridge: span.map(|u| w.at(u, SHED_RIDGE, SHED_TOP)),
            sag: 0.18,
            seed: 27,
        };
        b.slate.brush([1.0, 0.98, 0.84]);
        roof.lay(&mut b.slate);
        if i == 0 {
            roof.gaps(&mut b.slate, 4);
            b.wood.brush([1.7, 1.95, 2.2]);
            roof.mend(&mut b.wood, [0.13, 0.10], [2., 1.6], 25);
            roof.mend(&mut b.wood, [0.56, 0.42], [1.5, 1.9], 26);
        }
    }
    // The flue, of the same field stones.
    let m = &mut b.rubble;
    m.brush([0.90, 0.88, 0.86]);
    let [u, y, d] = STACK;
    let at = w.at((u[0] + u[1]) / 2., 0., (d[0] + d[1]) / 2.);
    let half = (u[1] - u[0]) / 2.;
    for out in [w.out, -w.out, w.along, -w.along] {
        let side = Wall::new(at, out);
        panel(m, &side, [-half, half], y, half, 0.9);
        let cap = half + 0.07;
        panel(m, &side, [-cap, cap], [y[1] - 0.12, y[1]], cap, 0.9);
    }
    let rim = [u[0] - 0.07, u[1] + 0.07];
    let deep = [d[0] - 0.07, d[1] + 0.07];
    shelf(m, w, rim, y[1], deep, 1.);
    shelf(m, w, rim, y[1] - 0.12, deep, -1.);
    // The sides of the wing over the lower roofs.
    let m = &mut b.ashlar;
    m.brush([0.92, 0.91, 0.88]);
    m.shift = vec2(0.09, 0.66);
    for (u, foot, side) in [
        (WING[0], STOREY[0], -1.),
        (WING[1] - 0.01, SHED_EAVES - 0.4, 1.),
    ] {
        let wall = Wall::new(w.at(u, 0., 0.), w.along * side);
        let span = if side < 0. {
            [WING_BACK, WING_D]
        } else {
            [-WING_D, -WING_BACK]
        };
        panel(m, &wall, span, [foot, EAVES - 0.05], 0., 1.6);
    }
    m.shift = Vec2::ZERO;
    let u = [WING[1], WING[1] - 0.4];
    let y = [LAST_TOP + 0.2, EAVES - 0.5];
    corner(m, w, u, y, [-0.5, WING_D + 0.012], 59);
    // Coping up the gable, and the stones it started from.
    m.brush([0.95, 0.95, 0.92]);
    for side in [-1., 1.] {
        let foot = vec2(MIDDLE + side * 4.52, EAVES - 0.2);
        let tip = vec2(MIDDLE + side * 0.02, RIDGE + 0.02);
        let n = 13;
        for i in 0..n {
            // On the west side a run of them has fallen into the valley, and one on the east.
            if side < 0. && (4..8).contains(&i) || side > 0. && i == 9 {
                continue;
            }
            let p = foot.lerp(tip, i as f32 / n as f32);
            let q = foot.lerp(tip, (i as f32 + 0.985) / n as f32);
            let up = vec2(0., 0.24 + 0.04 * chance(33, i));
            let turn = vec2(0., 0.025 * chance(35, i));
            let out = 0.06 + 0.03 * chance(34, i);
            dressed(m, w, [p, q, q + up, p + up + turn], [-0.42, out], i + 3);
        }
        let u = beside(MIDDLE, side, [4.22, 4.67]);
        stone(m, w, u, [EAVES - 0.55, EAVES - 0.05], [-0.42, 0.08], 7);
    }
    let u = [MIDDLE - 0.16, MIDDLE + 0.13];
    stone(m, w, u, [RIDGE + 0.1, RIDGE + 0.52], [-0.36, 0.05], 2);
}

/// What four hundred years have done to the wall: cracks, and black under every ledge.
fn age(b: &mut Works, w: &Wall, east: &Wall, west: &Wall) {
    let m = &mut b.rubble;
    m.shift = Vec2::ZERO;
    crack(m, w, vec2(9.9, LAST_TOP), 3.5, 0.003, 1., 61);
    crack(m, w, vec2(6.4, 9.3), 6.7, GREAT_D + 0.004, 1., 67);
    crack(m, west, vec2(6.4, 4.9), 3.3, WING_D + 0.003, -1., 71);
    putlogs(m, w, &[[9.35, 2.72], [11.32, 2.6], [11.1, 4.6]], 0.003);
    let m = &mut b.soot;
    m.brush([1., 1., 1.]);
    // The sill of the loft, the torn top, the shelf and the foot of the cross.
    runs(
        m,
        w,
        [LOFT[0][0] - 0.1, LOFT[0][1] + 0.15],
        LOFT[1][0] - 0.13,
        2.4,
        0.,
        3,
    );
    runs(m, w, [9.45, 11.7], LAST_TOP, 2.6, 0., 5);
    runs(m, w, [LAST[0], 8.6], LAST_TOP, 1.5, 0., 7);
    runs(m, w, [9.8, 10.8], SHELF[1][0], 1.3, 0., 9);
    streak(m, w, [10.2, 10.42], [1.98, 2.55], 0.012, 4);
    streak(m, w, [10.0, 10.6], [2.9, 3.6], 0., 6);
    runs(m, w, [LOW[0], LOW[1]], PENTICE[0], 0.6, WING_D + 0.002, 36);
    runs(
        m,
        w,
        [LOW[0], LOW[1]],
        STOREY[0] - 0.1,
        0.8,
        WING_D + 0.002,
        37,
    );
    runs(m, west, [2., 8.], STOREY[0] - 0.1, 2.4, WING_D + 0.002, 38);
    runs(m, w, [SHED[0] + 0.8, 15.1], SHED_EAVES, 3., SHED_D, 15);
    runs(m, w, [17.1, SHED[1]], SHED_EAVES, 3., SHED_D, 17);
    runs(m, east, [0.2, 5.8], 4.4, 3., WING_D, 19);
    // The lime under the rails.
    runs(m, w, [-0.3, 2.9], STOREY[0] + 1.27, 0.9, JETTY, 21);
    runs(m, west, [2.1, 8.3], STOREY[0] + 1.27, 0.9, JETTY, 23);
    runs(m, west, [2.1, 8.3], storey_top(-0.36) - 0.18, 1., JETTY, 25);
}
