//! The finished tower, twin of the one left under scaffold. Its four sides are alike; the
//! west one stands behind the front up to the ledge.

use super::{
    Works,
    carve::*,
    west_front::{B3, B4, Buttress, LEDGE, Lancet, foil, framed, front, parapet, tabernacle},
};
use bevy::{math::vec2, prelude::*};

pub(super) const CENTRE: Vec3 = Vec3::new(-34., 0., 72.);
pub(super) const HALF: f32 = 7.1;
/// The roof of the side aisle, where the shaft starts.
pub(super) const FOOT: f32 = 17.7;
const MIDDLE: Span = [31.5, 46.4];
const BELFRY: Span = [46.4, 66.6];
pub(super) const TOP: f32 = BELFRY[1] + 1.2;

pub(super) fn build(b: &mut Works) {
    for (i, out) in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X]
        .into_iter()
        .enumerate()
    {
        let w = &Wall::new(CENTRE, out);
        b.stone.shift = vec2(0.23, 0.31) * i as f32;
        if out != Vec3::Z {
            shaft(b, w);
        }
        let wide = [-HALF - 0.5, HALF + 0.5];
        let m = &mut b.stone;
        block(m, w, wide, [29.6, 30.4], [HALF, HALF + 0.5]);
        slope(m, w, wide, [30.4, 31.5], [HALF, HALF + 0.5], HALF);
        middle(b, w);
        belfry(b, w);
        corners(b, w);
    }
    b.stone.shift = Vec2::ZERO;
    piers(b);
    crown(b);
}

/// The two great buttresses of the front go on past the ledge to the foot of the belfry.
/// On the other side they wait, like the tower, under the scaffold.
fn piers(b: &mut Works) {
    let w = &front();
    for u in [B3, B4] {
        let u = beside(0., -1., u);
        let c = (u[0] + u[1]) / 2.;
        Buttress {
            u,
            back: 79.,
            foot: LEDGE,
            stages: &[[38.6, 80.9], [47.4, 80.65]],
            plain: 1,
            double: true,
        }
        .build(b);
        tabernacle(b, w, vec2(c, 39.6), 80.65, (-c) as usize, 2.4);
        let rear = Wall::new(Vec3::ZERO, Vec3::NEG_Z);
        footed(
            &mut b.stone,
            &rear,
            [-u[1], -u[0]],
            [LEDGE, 47.4],
            [-79., -78.],
        );
        Pinnacle {
            half: 0.95,
            foot: 47.4,
            shaft: 4.4,
            top: 60.5,
            buds: 7,
            size: 0.36,
        }
        .raise(&mut b.fine, w.at(c, 0., 79.6));
    }
}

fn shaft(b: &mut Works, w: &Wall) {
    panel(&mut b.stone, w, [-HALF, HALF], [FOOT, 30.4], HALF, 1.6);
    stain(&mut b.soot, w, [-HALF, HALF], [23., 29.6], HALF);
    let wide = [-HALF - 0.1, HALF + 0.1];
    moulding(&mut b.fine, w, wide, [18.3, 18.9], HALF, 0.3, STRING);
    for u in [[-5.6, -2.4], [-1.6, 1.6], [2.4, 5.6]] {
        framed(b, w, u, [19.4, 28.8], HALF, true);
    }
}

/// One window between tall blind fields.
fn middle(b: &mut Works, w: &Wall) {
    let [lo, hi] = MIDDLE;
    for side in [-1., 1.] {
        let u = beside(0., side, [2., HALF]);
        panel(&mut b.stone, w, u, MIDDLE, HALF, 1.4);
        stain(&mut b.soot, w, u, [hi - 7.7, hi - 0.7], HALF);
        for u in [[2.15, 3.85], [4., 5.7]] {
            framed(b, w, beside(0., side, u), [lo + 0.4, hi - 1.6], HALF, true);
        }
    }
    let window = Lancet {
        c: 0.,
        half: 1.05,
        sill: lo + 2.4,
        spring: hi - 5.4,
        rise: 2.6,
        deep: 0.55,
        louvres: false,
    };
    window.cut(b, w, [[-2., 2.], MIDDLE], HALF);
    let hood = Arch::new(0., window.half, window.spring, window.rise).curve(0.5, 7);
    let g = &mut b.fine;
    sweep(
        g,
        w,
        &stilted(&hood, lo + 0.4),
        &roll(0., 0.2, HALF - 0.02, 0.2),
    );
    let wide = [-HALF - 0.3, HALF + 0.3];
    moulding(g, w, wide, [hi - 0.75, hi + 0.15], HALF, 0.5, CORNICE);
}

/// Two sound openings to each side of the sky, closed with louvres.
fn belfry(b: &mut Works, w: &Wall) {
    let [lo, hi] = BELFRY;
    let spring = hi - 6.4;
    for (c, u) in [(-2.65, [-HALF, 0.]), (2.65, [0., HALF])] {
        Lancet {
            c,
            half: 1.75,
            sill: lo + 1.6,
            spring,
            rise: 3.6,
            deep: 0.9,
            louvres: true,
        }
        .cut(b, w, [u, BELFRY], HALF);
        let g = &mut b.fine;
        let hood = Arch::new(c, 1.75, spring, 3.6).curve(0.55, 8);
        let bar = roll(0., 0.24, HALF - 0.02, 0.26);
        sweep(g, w, &stilted(&hood, lo + 1.), &bar);
        for x in [c - 1.86, c + 1.86] {
            colonnette(g, w.at(x, 0., HALF + 0.1), 0.17, [lo + 1.1, spring], 6);
        }
        gablet(g, w, c, 2.2, [spring + 4.1, hi + 0.2], HALF - 0.02, 0.2);
    }
    let g = &mut b.fine;
    foil(&mut b.thin, w, vec2(0., hi - 2.6), 0.62, HALF, 4);
    let wide = [-HALF - 0.55, HALF + 0.55];
    moulding(g, w, wide, [hi, TOP], HALF, 0.72, CORNICE);
    corbels(g, w, [-HALF, HALF], hi, HALF);
    let between = [-HALF + 0.9, HALF - 0.9];
    parapet(g, w, between, [TOP, TOP + 1.7], HALF + 0.45, 7);
}

/// Two buttresses to a corner, one on either side of it, in three stages.
fn corners(b: &mut Works, w: &Wall) {
    const BACK: f32 = HALF - 0.02;
    for side in [-1., 1.] {
        let u = beside(0., side, [5.9, 7.62]);
        let c = (u[0] + u[1]) / 2.;
        let head = BELFRY[1] + 0.2;
        for ([lo, hi], proud) in [([30.4, 46.], 1.2), ([46., 57.], 0.95), ([57., head], 0.7)] {
            let d = HALF + proud;
            let m = &mut b.stone;
            footed(m, w, u, [lo, hi - 0.6], [BACK, d]);
            slope(m, w, u, [hi - 0.6, hi], [d - 0.3, d], BACK);
            let g = &mut b.fine;
            gablet(g, w, c, 0.84, [hi - 0.6, hi + 1.2], d - 0.12, 0.24);
            for x in [u[0] + 0.1, u[1] - 0.1] {
                let shaft = [lo + 0.3, hi - 0.6];
                colonnette(&mut b.thin, w.at(x, 0., d + 0.02), 0.12, shaft, 5);
            }
            let field = [u[0] + 0.32, u[1] - 0.32];
            framed(b, w, field, [lo + 0.8, hi - 1.2], d, false);
        }
    }
}

/// Four pinnacles and a low roof of lead behind the parapet.
fn crown(b: &mut Works) {
    let foot = BELFRY[1] + 1.3;
    let flat = Wall::new(CENTRE, Vec3::Z);
    let wide = [-HALF - 0.5, HALF + 0.5];
    shelf(&mut b.stone, &flat, wide, TOP, wide, 1.);
    let corner = |x: f32, z: f32, y: f32| CENTRE + Vec3::new(x, y, z);
    for (x, z) in [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)] {
        let at = corner(x * 7.15, z * 7.15, 0.);
        for out in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
            let w = Wall::new(at, out);
            let y = [BELFRY[1] - 0.4, foot];
            panel(&mut b.stone, &w, [-0.97, 0.97], y, 0.97, 2.);
        }
        Pinnacle {
            half: 0.86,
            foot,
            shaft: 3.,
            top: BELFRY[1] + 11.8,
            buds: 6,
            size: 0.36,
        }
        .raise(&mut b.fine, at);
        // One side of the roof, from this corner to the next one round.
        let (a, e) = (corner(x * 7., z * 7., foot), corner(z * 7., -x * 7., foot));
        let tip = CENTRE + Vec3::Y * (BELFRY[1] + 5.6);
        let normal = (e - a).cross(tip - a);
        b.lead.face(
            [a, e, tip],
            if normal.y < 0. { -normal } else { normal },
            [vec2(0., 0.), vec2(14., 0.), vec2(7., -8.2)],
        );
    }
    let vane = [
        [0.5, 5.2],
        [0.35, 5.9],
        [0.7, 6.4],
        [0.15, 7.],
        [0.08, 9.8],
        [0., 9.9],
    ];
    let at = CENTRE + Vec3::Y * BELFRY[1];
    lathe(&mut b.fine, at, &vane, 8);
}
