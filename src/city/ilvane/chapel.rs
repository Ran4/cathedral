//! The chapel itself: a nave between two aisles, 34 by 51 m, mortared shut on every side.
//! The buttresses stand in the plane of the plan and the walls between them lie back, for
//! people pass within half a metre. Heights count from the floor of the chapel.

use super::stone::*;
use crate::city::cathedral::carve::*;
use bevy::{math::vec2, prelude::*};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

pub(super) const WIDE: f32 = 34.;
pub(super) const LONG: f32 = 51.;
/// Each aisle, and the nave between them.
pub(super) const AISLE: f32 = 8.5;
/// Under the eaves of the aisles, as high as the old barn of a wall was.
pub(super) const LOW_EAVES: f32 = 6.75;
/// Where the roofs of the aisles meet the nave.
const LEAN: f32 = 9.5;
pub(super) const EAVES: f32 = 10.6;
pub(super) const RIDGE: f32 = 16.5;
/// The top of the stone on the tip of the gable.
pub(super) const TIP: f32 = RIDGE + 0.8;
/// The walls between the buttresses.
const FIELD: f32 = -0.45;
const FILLED: f32 = -0.85;

/// The great door to the west, and the window over it.
const PORTAL: Arch = Arch {
    u: 17.,
    half: 1.9,
    spring: 3.5,
    rise: 2.7,
};
const PORTAL_ORDERS: usize = 4;
const PORTAL_WIDE: f32 = 0.36;
const PORTAL_D: f32 = -1.35;
/// The wall that was built across the door stands flush with the buttresses, and reaches in
/// among the shafts.
const BARRED: [Span; 2] = [[14.62, 19.38], [SOIL, 2.75]];
const WINDOW: Arch = Arch {
    u: 17.,
    half: 2.5,
    spring: 10.1,
    rise: 3.1,
};
const WINDOW_SILL: f32 = 7.9;
/// A moulding ran across the ends of the nave at this height.
const STRING_Y: f32 = 5.6;

/// The walls as they are seen from outside: east, north, west, south.
pub(super) fn build(b: &mut Works, walls: &[Wall]) {
    let [east, north, west, south] = [walls[0], walls[1], walls[2], walls[3]];
    front(b, &west, true);
    front(b, &east, false);
    // The wing with the cell stands before the middle of the north side.
    flank(b, &north, &[0.65, 5.7, 10.81, 15.9]);
    flank(b, &north, &[36.4, 41.1, 45.8, 50.35]);
    flank(
        b,
        &south,
        &[0.65, 6.2, 11.7, 17.2, 22.7, 28.2, 33.7, 39.2, 44.7, 50.35],
    );
    roofs(b, &west);
    age(b, walls);
}

/// The outline of the nave with its parapets, over the slopes of the aisles.
fn skyline(u: f32) -> f32 {
    let from = (u - WIDE / 2.).abs();
    let half = WIDE / 2. - AISLE;
    if from < half + 0.4 {
        RIDGE + 0.35 - (RIDGE - EAVES) * from / half
    } else {
        LEAN + 0.3 - (LEAN - LOW_EAVES) * (from - half) / AISLE
    }
}

/// The west front with the door, or the plainer end to the east.
fn front(b: &mut Works, w: &Wall, west: bool) {
    let half = WIDE / 2.;
    let piers = [[0., 1.2], [7.7, 9.3], [24.7, 26.3], [32.8, 34.]];
    let m = &mut b.ashlar;
    m.brush(OLD);
    m.shift = vec2(if west { 0.15 } else { 0.62 }, 0.4);
    let wide = PORTAL_ORDERS as f32 * PORTAL_WIDE;
    // The nave: the door below, the window above.
    let door = if west {
        below(&PORTAL.curve(wide, 10), SOIL)
    } else {
        Vec::new()
    };
    let light = below(&WINDOW.curve(0.45, 10), WINDOW_SILL);
    let nave = [9.3, 24.7];
    let first = m.mesh.positions.len();
    walled(m, w, [nave, [SOIL, SOIL], [1.2, 1.1]], FIELD, &door, |_| {
        WINDOW_SILL
    });
    walled(
        m,
        w,
        [nave, [WINDOW_SILL, WINDOW_SILL], [1.2, 1.1]],
        FIELD,
        &light,
        skyline,
    );
    // The ends of the aisles, each with a shut window.
    for side in [-1., 1.] {
        let arch = Arch::new(half + side * 12., 1.05, 4.3, 1.7);
        let u = beside(half, side, [half - 9.3, half - 1.2]);
        walled(
            m,
            w,
            [u, [SOIL, SOIL], [1.2, 1.1]],
            FIELD,
            &below(&arch.curve(0.3, 8), 2.2),
            skyline,
        );
    }
    shade(m, w, first, |p| {
        let top = ((skyline(p.x) - p.y) / 1.4).clamp(0., 1.);
        let near = piers
            .iter()
            .map(|pier| (p.x - pier[0]).abs().min((p.x - pier[1]).abs()));
        let corner = (near.fold(9., f32::min) / 0.9).clamp(0., 1.);
        (0.72 + 0.28 * top) * (0.66 + 0.34 * corner)
    });
    m.shift = Vec2::ZERO;
    for side in [-1., 1.] {
        window(
            b,
            w,
            &Arch::new(half + side * 12., 1.05, 4.3, 1.7),
            2.2,
            0.3,
        );
    }
    window(b, w, &WINDOW, WINDOW_SILL, 0.45);
    tracery(b, w);
    if west {
        portal(b, w);
    }
    for (i, u) in piers.into_iter().enumerate() {
        let inner = i == 1 || i == 2;
        let top = if inner { EAVES - 0.9 } else { LOW_EAVES - 0.9 };
        buttress(b, w, u, top, i + if west { 0 } else { 4 });
    }
    parapet(b, w);
}

/// A buttress in two stages, of stones that have come loose at the edges.
fn buttress(b: &mut Works, w: &Wall, u: Span, top: f32, seed: usize) {
    let m = &mut b.ashlar;
    m.brush([1.02, 1.01, 0.99]);
    m.shift = vec2(0.13 * seed as f32, 0.29 * seed as f32);
    let step = top * 0.56;
    let first = m.mesh.positions.len();
    panel(m, w, u, [SOIL, step], 0., 0.8);
    for (x, side) in [(u[0], -1.), (u[1], 1.)] {
        cheek(m, w, x, [SOIL, step], [FIELD, 0.], side);
    }
    slope(m, w, u, [step, step + 0.42], [-0.17, 0.], FIELD);
    panel(m, w, u, [step + 0.42, top], -0.17, 0.8);
    for (x, side) in [(u[0], -1.), (u[1], 1.)] {
        cheek(m, w, x, [step + 0.42, top], [FIELD, -0.17], side);
    }
    slope(m, w, u, [top, top + 0.7], [FIELD, -0.17], FIELD);
    shade(m, w, first, |p| {
        0.80 + 0.20 * ((p.y + 0.3) / 1.6).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    // Corner stones, here and there.
    let mut y = SOIL + 0.2;
    let mut i = 0;
    while y < step - 0.5 {
        let high = 0.38 + 0.07 * chance(seed + 40, i);
        if chance(seed + 41, i) > -0.3 {
            let long = if i % 2 == 0 { 0.52 } else { 0.34 };
            let x = if chance(seed + 42, i) > 0. {
                [u[0] - 0.012, u[0] + long]
            } else {
                [u[1] - long, u[1] + 0.012]
            };
            stone(m, w, x, [y, y + high - 0.01], [-0.2, 0.004], seed * 9 + i);
        }
        y += high;
        i += 1;
    }
}

/// A pointed window that has been shut with rubble: its moulded frame, its sill and the
/// filling.
fn window(b: &mut Works, w: &Wall, arch: &Arch, sill: f32, wide: f32) {
    let m = &mut b.ashlar;
    m.brush(ARCH);
    let path = stilted(&arch.curve(0., 9), sill);
    let first = m.mesh.positions.len();
    sweep(m, w, &path, &orders(2, wide / 2., [FILLED, FIELD]));
    shade(m, w, first, |p| {
        0.55 + 0.45 * ((p.z - FILLED) / (FIELD - FILLED)).clamp(0., 1.)
    });
    let edge = arch.half + wide;
    let u = [arch.u - edge - 0.05, arch.u + edge + 0.05];
    slope(
        m,
        w,
        u,
        [sill - 0.16, sill + 0.05],
        [FILLED, FIELD + 0.12],
        FIELD,
    );
    shelf(m, w, u, sill - 0.16, [FIELD, FIELD + 0.12], -1.);
    // A hood over the arch, broken off on one side.
    let hood = arch.curve(wide + 0.02, 9);
    let kept = if (arch.u * 3.) as usize % 2 == 0 {
        14
    } else {
        hood.len()
    };
    let profile = [
        vec2(0., FIELD),
        vec2(0.02, FIELD + 0.12),
        vec2(0.13, FIELD + 0.09),
        vec2(0.16, FIELD),
    ];
    sweep(m, w, &hood[..kept], &profile);
    let m = &mut b.rubble;
    m.brush(FILL);
    m.shift = vec2(arch.u * 0.173, arch.half * 0.31);
    sealed(m, w, arch, sill, FILLED, 0.45);
}

/// What is left of the bars in the great window. The masons built round them.
fn tracery(b: &mut Works, w: &Wall) {
    let m = &mut b.ashlar;
    m.brush([0.9, 0.9, 0.9]);
    let d = [FILLED - 0.02, FILLED + 0.13];
    for (x, top) in [(-0.84, 1.), (0.84, 0.62)] {
        let foot = vec2(WINDOW.u + x, WINDOW_SILL);
        bar(
            m,
            w,
            foot,
            foot + Vec2::Y * (WINDOW.spring - WINDOW_SILL) * top,
            0.09,
            d,
        );
    }
    let light = Arch::new(WINDOW.u - 1.67, 0.83, WINDOW.spring, 0.9);
    sweep(m, w, &light.curve(0., 6), &bead(0.08, d));
    let light = Arch::new(WINDOW.u, 0.84, WINDOW.spring, 0.95);
    sweep(m, w, &light.curve(0., 6)[..8], &bead(0.08, d));
    hoop(
        m,
        w,
        &ring(vec2(WINDOW.u, WINDOW.spring + 1.75), 0.72, 16),
        &bead(0.08, d),
    );
}

/// The door: four orders of mouldings round a carved field, and across it a wall as thick
/// as a man is long.
fn portal(b: &mut Works, w: &Wall) {
    let wide = PORTAL_ORDERS as f32 * PORTAL_WIDE;
    let m = &mut b.ashlar;
    m.brush(ARCH);
    let first = m.mesh.positions.len();
    let path = stilted(&PORTAL.curve(0., 12), SOIL);
    sweep(
        m,
        w,
        &path,
        &orders(PORTAL_ORDERS, PORTAL_WIDE, [PORTAL_D, FIELD]),
    );
    shade(m, w, first, |p| {
        0.42 + 0.58 * ((p.z - PORTAL_D) / (FIELD - PORTAL_D)).clamp(0., 1.)
    });
    for side in [-1., 1.] {
        for i in 0..PORTAL_ORDERS {
            let r = PORTAL.half + i as f32 * PORTAL_WIDE;
            let d = PORTAL_D + i as f32 * (FIELD - PORTAL_D) / PORTAL_ORDERS as f32;
            let u = beside(PORTAL.u, side, [r - 0.04, r + PORTAL_WIDE]);
            moulding(
                m,
                w,
                u,
                [PORTAL.spring - 0.26, PORTAL.spring + 0.03],
                d - 0.05,
                0.22,
                CORNICE,
            );
        }
    }
    let hood = PORTAL.curve(wide + 0.03, 12);
    let profile = [
        vec2(0., FIELD),
        vec2(0.03, FIELD + 0.17),
        vec2(0.17, FIELD + 0.12),
        vec2(0.21, FIELD),
    ];
    sweep(m, w, &hood, &profile);
    for side in [-1., 1.] {
        let u = beside(
            PORTAL.u,
            side,
            [PORTAL.half + wide, PORTAL.half + wide + 0.27],
        );
        let y = [PORTAL.spring - 0.2, PORTAL.spring + 0.04];
        stone(m, w, u, y, [FIELD - 0.05, FIELD + 0.19], 5);
    }
    // The field over the lintel, with a wheel so worn that nobody can say what it held.
    m.brush([0.8, 0.79, 0.77]);
    let first = m.mesh.positions.len();
    sealed(
        m,
        w,
        &Arch::new(PORTAL.u, PORTAL.half, PORTAL.spring, PORTAL.rise),
        3.,
        PORTAL_D,
        0.35,
    );
    let mid = vec2(PORTAL.u, PORTAL.spring + 0.95);
    hoop(
        m,
        w,
        &ring(mid, 0.72, 18),
        &bead(0.09, [PORTAL_D, PORTAL_D + 0.10]),
    );
    for i in 0..4 {
        let way = Vec2::from_angle(FRAC_PI_4 + FRAC_PI_2 * i as f32);
        hoop(
            m,
            w,
            &ring(mid + way * 0.31, 0.27, 10),
            &bead(0.05, [PORTAL_D, PORTAL_D + 0.07]),
        );
    }
    shade(m, w, first, |_| 0.9);
    stone(
        m,
        w,
        [PORTAL.u - PORTAL.half, PORTAL.u - 0.12],
        [2.98, 3.36],
        [PORTAL_D - 0.1, PORTAL_D + 0.16],
        2,
    );
    stone(
        m,
        w,
        [PORTAL.u - 0.11, PORTAL.u + PORTAL.half],
        [2.96, 3.34],
        [PORTAL_D - 0.1, PORTAL_D + 0.13],
        4,
    );
    // The wall across it. In the middle one great slab, where people chalk and scratch.
    let [u, y] = BARRED;
    let m = &mut b.rubble;
    m.brush([1.06, 1.05, 1.02]);
    m.shift = vec2(0.42, 0.18);
    let slab = [16.42, 17.6];
    let first = m.mesh.positions.len();
    walled(
        m,
        w,
        [u, [SOIL, SOIL], [0.5, 0.5]],
        -0.012,
        &square(slab, [0.3, 2.05]),
        |_| y[1],
    );
    shade(m, w, first, |p| {
        0.74 + 0.26 * ((p.y + 0.2) / 1.3).clamp(0., 1.)
    });
    for (x, side) in [(u[0], -1.), (u[1], 1.)] {
        cheek(m, w, x, y, [PORTAL_D, -0.012], side);
    }
    panel(
        m,
        w,
        [PORTAL.u - PORTAL.half, PORTAL.u + PORTAL.half],
        [2.5, 3.],
        PORTAL_D,
        0.5,
    );
    let m = &mut b.ashlar;
    m.brush([1.10, 1.09, 1.05]);
    stone(m, w, slab, [0.3, 1.02], [-0.2, 0.], 0);
    stone(m, w, slab, [1.026, 2.05], [-0.2, 0.], 6);
    torn(m, w, u, y[1], [PORTAL_D, -0.045], 13);
    m.brush(OLD);
    shelf(m, w, u, y[1] - 0.02, [PORTAL_D, -0.02], 1.);
}

/// Coping stones up the gable and down the aisles. Some have fallen.
fn parapet(b: &mut Works, w: &Wall) {
    let m = &mut b.ashlar;
    m.brush([0.94, 0.94, 0.92]);
    let half = WIDE / 2.;
    let at = |u: f32| vec2(u, skyline(u));
    for side in [-1., 1.] {
        let u = |s: f32| half + side * s;
        let nave = half - AISLE;
        let runs = [
            [at(u(0.01)), at(u(nave + 0.35))],
            [at(u(nave + 0.45)), at(u(half - 0.02))],
        ];
        for (k, [a, z]) in runs.into_iter().enumerate() {
            let long = a.distance(z);
            let n = (long / 0.85) as usize;
            for i in 0..n {
                if chance(57 + k, i + if side > 0. { 40 } else { 0 }) < -0.8 {
                    continue;
                }
                let (p, q) = (
                    a.lerp(z, (i as f32 + 0.01) / n as f32),
                    a.lerp(z, (i as f32 + 0.99) / n as f32),
                );
                let up = vec2(0., 0.2 + 0.03 * chance(58, i));
                dressed(m, w, [p, q, q + up, p + up], [-0.95, FIELD + 0.12], i);
            }
        }
        // The nave stands up over the aisle, and its back shows over their roofs.
        cheek(
            m,
            w,
            u(nave + 0.4),
            [LOW_EAVES, EAVES + 0.2],
            [-0.95, FIELD],
            side,
        );
    }
    // The other side of it, from the roofs up.
    let back = Wall::new(w.at(0., 0., -0.95), -w.out);
    let nave = [-half - 8.9, -half + 8.9];
    for (u, foot) in [
        ([-WIDE, nave[0]], LOW_EAVES - 0.3),
        (nave, EAVES - 0.3),
        ([nave[1], 0.], LOW_EAVES - 0.3),
    ] {
        walled(m, &back, [u, [foot, foot], [2.2, 3.]], 0., &[], |u| {
            skyline(-u)
        });
    }
    // A flat stone on the tip. The cat of Crookneck Lane has the last sun there.
    stone(
        m,
        w,
        [half - 0.4, half + 0.4],
        [RIDGE + 0.2, TIP],
        [-0.95, FIELD + 0.16],
        0,
    );
}

/// One side of an aisle between its buttresses, which stand with their middles at `piers`.
fn flank(b: &mut Works, w: &Wall, piers: &[f32]) {
    let ends = [piers[0] - 0.65, piers[piers.len() - 1] + 0.65];
    for (i, pair) in piers.windows(2).enumerate() {
        let u = [pair[0] + 0.65, pair[1] - 0.65];
        let arch = Arch::new((u[0] + u[1]) / 2., 1.0, 4., 1.55);
        let m = &mut b.ashlar;
        m.brush([0.97, 0.96, 0.94]);
        m.shift = vec2(0.21 * i as f32, 0.17 * i as f32);
        let first = m.mesh.positions.len();
        // Every third one was a door, or is a plain wall now.
        let sill = if i % 3 == 2 { SOIL } else { 2.3 };
        let hole = below(&arch.curve(0.3, 8), sill);
        walled(m, w, [u, [SOIL, SOIL], [1., 1.]], FIELD, &hole, |_| {
            LOW_EAVES + 0.1
        });
        shade(m, w, first, |p| {
            let corner = ((p.x - u[0]).min(u[1] - p.x) / 0.8).clamp(0., 1.);
            let roof = ((LOW_EAVES - p.y) / 1.3).clamp(0., 1.);
            (0.62 + 0.38 * corner) * (0.52 + 0.48 * roof)
        });
        m.shift = Vec2::ZERO;
        window(b, w, &arch, sill, 0.3);
    }
    for (i, u) in piers.iter().enumerate() {
        buttress(b, w, [u - 0.65, u + 0.65], LOW_EAVES - 1.1, i + 10);
    }
    let m = &mut b.ashlar;
    m.brush([0.85, 0.84, 0.82]);
    // Small stones under the eaves. Every fourth or so is gone.
    let n = ((ends[1] - ends[0]) / 0.7) as usize;
    for i in 0..n {
        let x = ends[0] + (i as f32 + 0.5) * (ends[1] - ends[0]) / n as f32;
        if chance(n + 11, i) > -0.55 {
            let y = [LOW_EAVES - 0.34, LOW_EAVES - 0.06];
            stone(
                m,
                w,
                [x - 0.12, x + 0.12],
                y,
                [FIELD - 0.05, FIELD + 0.24 + 0.03 * chance(n, i)],
                i,
            );
        }
    }
    moulding(
        m,
        w,
        ends,
        [LOW_EAVES - 0.06, LOW_EAVES + 0.14],
        FIELD,
        0.34,
        STRING,
    );
}

/// How far the ridges of the nave and of the aisles have sunk at their middle.
const SAG: [f32; 2] = [0.34, 0.16];
/// How far the slates go in from the west front, and from the east.
const VERGE: f32 = 0.8;

/// How high the slates are over a place, along the west front and out of it.
pub(super) fn over([u, out]: [f32; 2]) -> Option<f32> {
    let along = (-out - VERGE) / (LONG - 2. * VERGE);
    let half = WIDE / 2.;
    let nave = half - AISLE;
    let side = (u - half).abs();
    let (sag, foot, head) = if side <= nave + 0.4 {
        let steep = (RIDGE - EAVES) / nave;
        (SAG[0], [nave + 0.4, EAVES - 0.4 * steep], [0., RIDGE])
    } else {
        let lean = (LEAN - LOW_EAVES) / AISLE;
        let foot = [half + 0.12, LOW_EAVES + 0.16 - 0.12 * lean];
        (SAG[1], foot, [nave, LEAN])
    };
    let up = (foot[0] - side) / (foot[0] - head[0]);
    let on = (0. ..=1.).contains(&along) && up >= 0.;
    on.then(|| Slope::height([foot[1], head[1]], sag, along, up))
}

/// The nave and the aisles under slates that have slipped, sunk and been mended with
/// whatever was at hand.
fn roofs(b: &mut Works, west: &Wall) {
    let half = WIDE / 2.;
    let back = -LONG + VERGE;
    let front = -VERGE;
    for side in [-1., 1.] {
        let at = |s: f32, y: f32, d: f32| west.at(half + side * s, y, d);
        let nave = half - AISLE;
        let ends = [front, back];
        let steep = (RIDGE - EAVES) / nave;
        let high = Slope {
            eaves: ends.map(|d| at(nave + 0.4, EAVES - 0.4 * steep, d)),
            ridge: ends.map(|d| at(0., RIDGE, d)),
            sag: SAG[0],
            seed: 3,
        };
        b.slate.brush(SLATES);
        high.lay(&mut b.slate);
        high.gaps(&mut b.slate, 11);
        let lean = (LEAN - LOW_EAVES) / AISLE;
        let low = Slope {
            eaves: ends.map(|d| at(half + 0.12, LOW_EAVES + 0.16 - 0.12 * lean, d)),
            ridge: ends.map(|d| at(nave, LEAN, d)),
            sag: SAG[1],
            seed: 8,
        };
        b.slate.brush([1.02, 0.97, 0.86]);
        low.lay(&mut b.slate);
        low.gaps(&mut b.slate, 9);
        // Boards over the worst holes.
        b.wood.brush([1.5, 1.6, 1.7]);
        for (i, place) in [[0.15, 0.35], [0.53, 0.2], [0.76, 0.5]]
            .into_iter()
            .enumerate()
        {
            high.mend(&mut b.wood, place, [2.3 - 0.4 * i as f32, 1.9], 5 + i);
        }
        for (i, place) in [[0.05, 0.3], [0.35, 0.45], [0.85, 0.25]]
            .into_iter()
            .enumerate()
        {
            low.mend(&mut b.wood, place, [2.6, 2.2 - 0.3 * i as f32], 15 + i);
        }
        // The nave wall shows between the roofs, with small blind windows.
        let wall = Wall::new(at(nave, 0., 0.), west.along * side);
        let turned = wall.along.dot(west.out);
        let u = if turned > 0. {
            [-LONG + 0.8, -0.8]
        } else {
            [0.8, LONG - 0.8]
        };
        let m = &mut b.ashlar;
        m.brush([0.86, 0.85, 0.83]);
        panel(m, &wall, u, [LEAN - 0.4, EAVES + 0.1], 0., 2.4);
    }
    // Lead over the ridge, let down by the rafters.
    let m = &mut b.slate;
    m.brush([1.25, 1.27, 1.3]);
    for i in 0..23 {
        let along = |k: usize| {
            let s = k as f32 / 23.;
            front + (back - front) * s
        };
        let sunk = |k: usize| {
            let s = k as f32 / 23.;
            RIDGE + 0.05 - 0.34 * 4. * s * (1. - s)
        };
        for side in [-1., 1.] {
            m.face(
                [
                    west.at(half, sunk(i) + 0.05, along(i)),
                    west.at(half, sunk(i + 1) + 0.05, along(i + 1)),
                    west.at(half + side * 0.26, sunk(i + 1) - 0.14, along(i + 1)),
                    west.at(half + side * 0.26, sunk(i) - 0.14, along(i)),
                ],
                Vec3::Y + west.along * side * 0.6,
                [
                    vec2(0.1, 0.05),
                    vec2(0.3, 0.05),
                    vec2(0.3, 0.15),
                    vec2(0.1, 0.15),
                ],
            );
        }
    }
}

/// The chapel was shut because it might fall, and nobody has touched it since.
fn age(b: &mut Works, walls: &[Wall]) {
    let west = &walls[2];
    let m = &mut b.rubble;
    m.shift = Vec2::ZERO;
    let d = FIELD + 0.004;
    crack(m, west, vec2(21.2, 13.4), 6.9, d, 1., 5);
    crack(m, west, vec2(12.1, 8.6), 3.2, d, -1., 9);
    crack(m, west, vec2(28.4, 7.6), 4.9, d, 1., 14);
    crack(m, &walls[0], vec2(12.4, 13.), 4.1, d, -1., 21);
    crack(m, &walls[1], vec2(8.9, 6.6), 1.4, d, -1., 25);
    crack(m, &walls[3], vec2(30.4, 6.6), 0.9, d, 1., 29);
    // What is left of a string course. The rest of it lies under the leaves.
    for w in [west, &walls[0]] {
        let m = &mut b.ashlar;
        m.brush([0.9, 0.89, 0.86]);
        for u in [[9.3, 10.8], [11.1, 12.], [20.8, 22.9], [23.1, 24.7]] {
            moulding(
                m,
                w,
                u,
                [STRING_Y - 0.02, STRING_Y + 0.16],
                FIELD,
                0.13,
                STRING,
            );
        }
    }
    let m = &mut b.rubble;
    let holes = [
        [11.2, 5.1],
        [13., 7.3],
        [21.7, 5.],
        [23.4, 7.2],
        [10.6, 9.2],
        [23.6, 10.4],
        [13.4, 10.9],
        [3., 6.4],
        [31., 6.3],
    ];
    putlogs(m, west, &holes, d);
    putlogs(m, &walls[0], &holes[..6], d);
    for (at, lean) in [(vec2(22.3, 8.6), 0.6), (vec2(11.5, 6.4), 0.9)] {
        tie(&mut b.iron, west, at, FIELD, lean);
    }
    let m = &mut b.soot;
    m.brush([1., 1., 1.]);
    // Under the great window, under the slopes of the gable, and beside the door.
    for (u, y) in [
        ([14.4, 19.6], [5.2, WINDOW_SILL - 0.16]),
        ([9.4, 11.9], [1.6, STRING_Y]),
        ([20.9, 24.6], [0.9, STRING_Y]),
        ([1.4, 4.2], [3.4, 7.]),
        ([29.4, 32.6], [3.2, 7.]),
        ([3.6, 6.8], [-0.2, 2.1]),
        ([27.2, 30.2], [-0.2, 2.1]),
    ] {
        stain(m, west, u, y, FIELD);
        stain(m, &walls[0], u, y, FIELD);
    }
    // The barring wall is black from the top down.
    stain(m, west, BARRED[0], [0.4, BARRED[1][1]], -0.01);
    for (side, u) in [
        (1, 0.65),
        (1, 5.7),
        (1, 10.81),
        (1, 36.4),
        (1, 41.1),
        (1, 45.8),
    ] {
        stain(
            m,
            &walls[side],
            [u + 0.8, u + 4.1],
            [2.6, LOW_EAVES - 0.35],
            FIELD,
        );
        stain(m, &walls[side], [u + 1.3, u + 3.9], [-0.3, 2.1], FIELD);
    }
    for i in 0..9 {
        let u = 0.65 + 5.52 * i as f32;
        stain(
            m,
            &walls[3],
            [u + 0.8, u + 4.6],
            [2.6, LOW_EAVES - 0.35],
            FIELD,
        );
        stain(m, &walls[3], [u + 1.5, u + 4.2], [-0.3, 2.1], FIELD);
    }
}
