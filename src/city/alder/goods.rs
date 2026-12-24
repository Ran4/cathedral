//! What lies about in the yard of the Alder Moorings, waiting for a cart, a boat or a buyer.

use super::{
    works::*,
    yard::{DECK_Y, at, hank, ways},
};
use crate::city::{
    cathedral::carve::{Carving, Span, Wall, lathe, limb},
    ilvane::stone::{beam, chance, slab},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

/// How a load stands: its place in the plan, the height of the ground, and the way its longer
/// side goes.
#[derive(Clone, Copy)]
pub(super) struct Stand {
    pub(super) foot: Vec3,
    long: Vec3,
    wide: Vec3,
}

impl Stand {
    pub(super) fn new(p: Vec2, turn: f32, ground: &dyn Fn(Vec2) -> f32) -> Self {
        let (sin, cos) = turn.sin_cos();
        // It lies as the ground slopes, but not over the edge of a wall.
        let along = |way: Vec2| {
            let rise = (ground(p + way * 0.7) - ground(p - way * 0.7)) / 1.4;
            vec3(way.x, rise.clamp(-0.13, 0.13), way.y)
        };
        Self {
            foot: vec3(p.x, ground(p) - 0.02, p.y),
            long: along(vec2(cos, sin)),
            wide: along(vec2(-sin, cos)),
        }
    }

    pub(super) fn at(&self, a: f32, y: f32, c: f32) -> Vec3 {
        self.foot + self.long * a + self.wide * c + Vec3::Y * y
    }
}

/// A bale of wool or cloth in sacking, corded twice each way. `low` is what it stands on.
fn bale(
    b: &mut Works,
    stand: &Stand,
    [a, low, c]: [f32; 3],
    [long, tall, wide]: [f32; 3],
    seed: usize,
) {
    const N: usize = 16;
    let m = &mut b.cloth;
    let tone = 1. + 0.16 * chance(seed, 1);
    m.brush([0.47 * tone, 0.54 * tone, 0.86 * tone]);
    // Its sides are full and its corners are round.
    let levels = [
        [0., 0.80],
        [0.10, 0.95],
        [0.38, 1.03],
        [0.70, 1.02],
        [0.92, 0.92],
        [1., 0.70],
    ];
    let place = |[share, size]: Span, i: usize| {
        let (sin, cos) = (TAU * (i as f32 + 0.5) / N as f32).sin_cos();
        let square = |x: f32| x.signum() * x.abs().powf(0.42);
        let lump = 1. + 0.03 * (cos * 2.1 + share * 5. + seed as f32).sin();
        let (x, z) = (square(cos) * long / 2., square(sin) * wide / 2.);
        stand.at(a + x * size * lump, low + tall * share, c + z * size * lump)
    };
    let middle = stand.at(a, low + tall * 0.5, c);
    for pair in levels.windows(2) {
        for i in 0..N {
            let j = (i + 1) % N;
            let points = [
                place(pair[0], i),
                place(pair[0], j),
                place(pair[1], j),
                place(pair[1], i),
            ];
            let normals = points.map(|p| {
                let away = p - middle;
                (away * vec3(1., 0.8, 1.)).normalize()
            });
            let uv = [
                vec2(i as f32 * 0.2, pair[0][0] * tall),
                vec2((i + 1) as f32 * 0.2, pair[0][0] * tall),
                vec2((i + 1) as f32 * 0.2, pair[1][0] * tall),
                vec2(i as f32 * 0.2, pair[1][0] * tall),
            ];
            m.smooth(points, normals, uv);
        }
    }
    let top = stand.at(a, low + tall + 0.012, c);
    for i in 0..N {
        let rim = [place(levels[5], i), place(levels[5], (i + 1) % N)];
        let uv = [vec2(0.5, 0.5), vec2(0.1, 0.1), vec2(0.3, 0.1)];
        m.face([top, rim[0], rim[1]], Vec3::Y, uv);
    }
    let m = &mut b.plain;
    m.brush(ROPE.map(|c| c * 0.8));
    let cord = 0.014;
    for side in [-0.27_f32, 0.27] {
        let x = a + side * long;
        let ring = [[0.02, 0.41], [0.38, 0.525], [0.9, 0.475], [1.012, 0.36]];
        for end in [-1_f32, 1.] {
            for pair in ring.windows(2) {
                let points = [pair[0], pair[1]]
                    .map(|[share, out]| stand.at(x, low + tall * share, c + end * out * wide));
                limb(m, points[0], points[1], [cord, cord]);
            }
        }
        let over = [-1_f32, 1.].map(|end| stand.at(x, low + tall * 1.012, c + end * 0.36 * wide));
        limb(m, over[0], over[1], [cord, cord]);
    }
    let over = [-1_f32, 1.].map(|end| stand.at(a + end * 0.36 * long, low + tall * 1.02, c));
    limb(m, over[0], over[1], [cord, cord]);
    for end in [-1_f32, 1.] {
        let points = [[1.02, 0.36], [0.9, 0.475], [0.38, 0.525], [0.02, 0.41]]
            .map(|[share, out]| stand.at(a + end * out * long, low + tall * share, c));
        for pair in points.windows(2) {
            limb(m, pair[0], pair[1], [cord, cord]);
        }
    }
}

/// A box of rough boards with battens round it.
fn crate_box(
    b: &mut Works,
    stand: &Stand,
    [a, low, c]: [f32; 3],
    [long, tall, wide]: [f32; 3],
    seed: usize,
) {
    let m = &mut b.wood;
    let tone = 0.60 * (1. + 0.25 * chance(seed, 1));
    let half = [long / 2., wide / 2.];
    let faces = [
        (stand.long, half[0], half[1]),
        (stand.wide, half[1], half[0]),
        (-stand.long, half[0], half[1]),
        (-stand.wide, half[1], half[0]),
    ];
    let heart = stand.at(a, low, c);
    for (i, (out, far, half)) in faces.into_iter().enumerate() {
        let mut w = Wall::new(heart + out * far, out.with_y(0.).normalize());
        // The boards follow the ground as the lid does.
        w.along = faces[(i + 3) % 4].0;
        let w = &w;
        m.brush(GREY.map(|c| c * tone));
        boarded(m, w, [[-half, half], [0.02, tall]], 0., WHOLE, seed + i);
        m.brush(GREY.map(|c| c * tone * 0.75));
        for y in [0.07, tall - 0.07] {
            beam(
                m,
                [w.at(-half - 0.02, y, 0.02), w.at(half + 0.02, y, 0.02)],
                [0.045, 0.014],
                w.out,
                seed + 5,
            );
        }
    }
    let lid = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    m.brush(GREY.map(|c| c * tone * 1.1));
    let uv = lid.map(|(p, q)| vec2(q * half[1], p * half[0]));
    m.face(
        lid.map(|(p, q)| stand.at(a + p * half[0], low + tall, c + q * half[1])),
        Vec3::Y,
        uv,
    );
}

/// A handcart on two wheels, with its shafts on the ground before it. The load lies on it.
fn handcart(b: &mut Works, stand: &Stand, seed: usize) {
    const R: f32 = 0.42;
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.62));
    for c in [-0.40_f32, 0.40] {
        let ends = [stand.at(-0.95, 0.60, c), stand.at(1.75, 0.42, c * 0.85)];
        beam(m, ends, [0.045, 0.05], stand.wide, seed);
    }
    for i in 0..9 {
        let a = -0.92 + 0.21 * i as f32;
        let y = 0.645 - 0.066 * (a + 0.95);
        m.brush(GREY.map(|c| c * 0.58 * (1. + 0.2 * chance(seed + 1, i))));
        beam(
            m,
            [stand.at(a, y, -0.52), stand.at(a, y, 0.52)],
            [0.095, 0.018],
            Vec3::Y,
            seed + i,
        );
    }
    m.brush(TARRED);
    beam(
        m,
        [stand.at(-0.1, R, -0.66), stand.at(-0.1, R, 0.66)],
        [0.045, 0.045],
        Vec3::Y,
        seed + 2,
    );
    beam(
        m,
        [stand.at(1.05, 0., 0.), stand.at(1.05, 0.52, 0.)],
        [0.035, 0.035],
        stand.long,
        seed + 3,
    );
    beam(
        m,
        [stand.at(1.05, 0.5, -0.4), stand.at(1.05, 0.5, 0.4)],
        [0.04, 0.035],
        Vec3::Y,
        seed + 4,
    );
    for c in [-0.62_f32, 0.62] {
        let hub = stand.at(-0.1, R, c);
        let rim = |i: usize, r: f32| {
            let (sin, cos) = (TAU * i as f32 / 12.).sin_cos();
            hub + stand.long * (cos * r) + Vec3::Y * (sin * r)
        };
        m.brush(TARRED.map(|c| c * 1.2));
        for i in 0..12 {
            beam(
                m,
                [rim(i, R - 0.035), rim(i + 1, R - 0.035)],
                [0.035, 0.035],
                stand.wide,
                1,
            );
            if i % 2 == 0 {
                beam(m, [hub, rim(i, R - 0.05)], [0.022, 0.018], stand.wide, 1);
            }
        }
        limb(
            m,
            hub - stand.wide * 0.09,
            hub + stand.wide * 0.09,
            [0.075, 0.075],
        );
    }
}

/// The long table where the porters have everything written down: ledgers, loose papers, an ink
/// pot, candles, and stools on both sides.
fn desk(b: &mut Works, stand: &Stand, seed: usize) {
    let m = &mut b.wood;
    m.brush(GREY.map(|c| c * 0.64));
    for (i, c) in [-0.30, 0., 0.30].into_iter().enumerate() {
        let ends = [stand.at(-1.15, 0.80, c), stand.at(1.15, 0.80, c)];
        beam(m, ends, [0.145, 0.03], Vec3::Y, seed + i);
    }
    m.brush(TARRED.map(|c| c * 1.2));
    for a in [-0.88_f32, 0.88] {
        for c in [-0.34, 0.34] {
            let ends = [stand.at(a * 1.08, 0., c * 1.1), stand.at(a, 0.78, c * 0.8)];
            beam(m, ends, [0.05, 0.05], stand.long, seed + 5);
        }
        let ends = [stand.at(a, 0.72, -0.38), stand.at(a, 0.72, 0.38)];
        beam(m, ends, [0.04, 0.05], Vec3::Y, seed + 6);
    }
    for (i, [a, c]) in [[-0.55, -0.85], [0.45, -0.8], [0.1, 0.86]]
        .into_iter()
        .enumerate()
    {
        m.brush(GREY.map(|c| c * 0.55));
        let ends = [stand.at(a - 0.18, 0.45, c), stand.at(a + 0.18, 0.45, c)];
        beam(m, ends, [0.15, 0.025], Vec3::Y, seed + 7 + i);
        for (p, q) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let ends = [
                stand.at(a + 0.17 * p, 0., c + 0.13 * q),
                stand.at(a + 0.12 * p, 0.44, c + 0.09 * q),
            ];
            beam(m, ends, [0.022, 0.022], stand.long, seed + 9);
        }
    }
    let m = &mut b.plain;
    let sheet = |a: f32, c: f32, size: [f32; 2], turn: f32| {
        let (sin, cos) = turn.sin_cos();
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(p, q)| {
            let (p, q) = (p * size[0], q * size[1]);
            stand.at(a + p * cos - q * sin, 0.835, c + p * sin + q * cos)
        })
    };
    for i in 0..9 {
        let a = -0.72 + 0.19 * i as f32 + 0.05 * chance(seed + 11, i);
        let c = 0.17 * chance(seed + 12, i);
        let turn = 0.6 * chance(seed + 13, i);
        let tone = 1. + 0.2 * chance(seed + 14, i);
        m.brush([0.50 * tone, 0.42 * tone, 0.28 * tone]);
        let lift = Vec3::Y * (0.004 * (i % 4) as f32);
        let paper = sheet(a, c, [0.15, 0.11], turn).map(|p| p + lift);
        m.face(paper, Vec3::Y, [Vec2::ZERO; 4]);
        // What is written on it, line by line.
        m.brush([0.055, 0.04, 0.03]);
        for k in 0..3 {
            let line = sheet(0., 0., [0.10, 0.006], turn);
            let middle = stand.at(0., 0.835, 0.);
            let (sin, cos) = turn.sin_cos();
            let off = 0.045 * (k as f32 - 1.);
            let to = stand.at(a - off * sin, 0.837, c + off * cos) - middle + lift;
            m.face(line.map(|p| p + to), Vec3::Y, [Vec2::ZERO; 4]);
        }
    }
    for (i, (a, c, y, tint)) in [
        (-0.88, 0.12, 0.07, [0.075, 0.035, 0.018]),
        (-0.87, 0.10, 0.13, [0.05, 0.045, 0.03]),
        (0.92, -0.14, 0.06, [0.09, 0.03, 0.02]),
    ]
    .into_iter()
    .enumerate()
    {
        m.brush(tint);
        let turn = 0.15 + 0.2 * chance(seed + 15, i);
        let book = sheet(a, c, [0.17, 0.13], turn).map(|p| p + Vec3::Y * y);
        slab(m, book, 0.06, seed + 16 + i);
    }
    m.brush([0.55, 0.47, 0.32]);
    for (a, c, tall) in [(0.72, 0.2, 0.15), (-0.62, 0.24, 0.10), (0.80, 0.17, 0.08)] {
        let rings = [[0.026, 0.], [0.024, tall], [0., tall + 0.005]];
        lathe(m, stand.at(a, 0.83, c), &rings, 7);
    }
    m.brush([0.03, 0.03, 0.035]);
    let rings = [[0.035, 0.], [0.045, 0.03], [0.02, 0.055], [0.024, 0.07]];
    lathe(m, stand.at(0.36, 0.83, 0.24), &rings, 8);
}

/// A coil of rope that lies on the ground.
fn coil(m: &mut Carving, at: Vec3, r: f32, seed: usize) {
    m.brush(ROPE);
    for k in 0..4 {
        let (wide, y) = (r * (1. - 0.05 * k as f32), 0.03 + 0.05 * k as f32);
        let aside = vec3(chance(seed, k), 0., chance(seed + 1, k)) * 0.03;
        let ring = [
            [wide - 0.03, y - 0.026],
            [wide + 0.012, y - 0.022],
            [wide + 0.028, y],
            [wide + 0.012, y + 0.022],
            [wide - 0.03, y + 0.028],
            [wide - 0.06, y],
        ];
        lathe(m, at + aside, &ring, 14);
    }
}

/// A barrel, tall and with four hoops of split hazel on it.
fn barrel(b: &mut Works, at: Vec3, [r, tall]: Span, seed: usize) {
    let m = &mut b.wood;
    let tone = 0.55 * (1. + 0.2 * chance(seed, 1));
    m.brush(GREY.map(|c| c * tone));
    let rings = [
        [r * 0.82, 0.],
        [r, tall * 0.34],
        [r, tall * 0.66],
        [r * 0.82, tall],
        [r * 0.76, tall],
        [r * 0.75, tall - 0.05],
        [0., tall - 0.05],
    ];
    lathe(m, at, &rings, 12);
    let m = &mut b.plain;
    m.brush(ROPE.map(|c| c * 0.6));
    for (share, wide) in [(0.08, 0.865), (0.27, 0.975), (0.73, 0.975), (0.92, 0.865)] {
        let (y, r) = (tall * share, r * wide);
        let hoop = [
            [r, y - 0.025],
            [r + 0.012, y - 0.02],
            [r + 0.012, y + 0.02],
            [r, y + 0.025],
        ];
        lathe(m, at, &hoop, 12);
    }
}

/// A handcart with one great bale on it.
fn great_bale(b: &mut Works, stand: &Stand, seed: usize) {
    handcart(b, stand, seed);
    bale(b, stand, [-0.12, 0.66, 0.], [1.45, 0.72, 0.92], seed + 2);
}

fn cart_of_bales(b: &mut Works, stand: &Stand, seed: usize) {
    handcart(b, stand, seed);
    bale(b, stand, [-0.45, 0.66, 0.], [0.8, 0.55, 0.85], seed + 3);
    bale(b, stand, [0.38, 0.62, 0.02], [0.75, 0.5, 0.82], seed + 4);
}

/// Two bales, and a third across them.
fn bales(b: &mut Works, stand: &Stand, seed: usize) {
    bale(b, stand, [-0.5, 0., 0.], [0.95, 0.6, 0.85], seed);
    bale(b, stand, [0.52, 0., 0.04], [0.95, 0.56, 0.82], seed + 1);
    bale(b, stand, [-0.05, 0.58, 0.], [1.0, 0.52, 0.8], seed + 2);
}

fn stack_of_bales(b: &mut Works, stand: &Stand, seed: usize) {
    let places = [
        [-0.85, 0., -0.45],
        [0.2, 0., -0.5],
        [-0.75, 0., 0.5],
        [0.3, 0., 0.45],
        [-0.3, 0.58, 0.],
    ];
    for (i, place) in places.into_iter().enumerate() {
        bale(b, stand, place, [0.98, 0.58, 0.84], seed + i);
    }
    coil(&mut b.plain, stand.at(1.05, 0., 0.1), 0.34, seed + 6);
}

/// Two boxes and a smaller one on top.
fn boxes(b: &mut Works, stand: &Stand, seed: usize) {
    crate_box(b, stand, [-0.45, 0., 0.], [0.85, 0.62, 0.8], seed);
    crate_box(b, stand, [0.48, 0., 0.05], [0.8, 0.5, 0.7], seed + 6);
    crate_box(b, stand, [-0.4, 0.62, 0.02], [0.7, 0.45, 0.62], seed + 12);
}

fn stack_of_boxes(b: &mut Works, stand: &Stand, seed: usize) {
    let all = [
        [-0.5, 0., -0.3, 0.9, 0.62, 0.7],
        [0.5, 0., -0.28, 0.85, 0.55, 0.7],
        [-0.45, 0., 0.42, 0.85, 0.5, 0.62],
        [-0.42, 0.62, -0.28, 0.75, 0.5, 0.6],
    ];
    for (i, [a, low, c, long, tall, wide]) in all.into_iter().enumerate() {
        crate_box(b, stand, [a, low, c], [long, tall, wide], seed + 7 * i);
    }
    coil(&mut b.plain, stand.at(0.5, 0.55, -0.28), 0.3, seed + 30);
}

fn chest(b: &mut Works, stand: &Stand, seed: usize) {
    crate_box(b, stand, [0., 0., 0.], [1.1, 0.66, 0.8], seed);
    coil(&mut b.plain, stand.at(0., 0.66, 0.), 0.3, seed + 6);
}

/// Baskets in a row, the first of them full of fish.
fn fish(b: &mut Works, stand: &Stand, seed: usize) {
    for (i, a) in [-0.95, -0.2, 0.55, 1.15].into_iter().enumerate() {
        let at = stand.at(a, 0., 0.05 * chance(seed, i));
        let size = [0.35 - 0.02 * i as f32, 0.55 - 0.05 * i as f32];
        basket(b, at, size, i < 3, seed + 1 + i);
    }
}

/// Empty baskets, two of them in others.
fn baskets(b: &mut Works, stand: &Stand, seed: usize) {
    for (i, [a, c]) in [[-0.55, -0.1], [0.2, 0.12], [0.75, -0.16]]
        .into_iter()
        .enumerate()
    {
        let size = [0.33 - 0.03 * i as f32, 0.5];
        basket(b, stand.at(a, 0., c), size, false, seed + i);
        if i < 2 {
            basket(b, stand.at(a, 0.24, c), [0.30, 0.46], false, seed + 5 + i);
        }
    }
}

fn barrels(b: &mut Works, stand: &Stand, seed: usize) {
    for (i, [a, c]) in [[-0.56, 0.02], [0.06, -0.06], [0.62, 0.05]]
        .into_iter()
        .enumerate()
    {
        let tall = 0.86 + 0.06 * chance(seed, i);
        barrel(b, stand.at(a, 0., c), [0.29, tall], seed + 1 + i);
    }
}

fn coils(b: &mut Works, stand: &Stand, seed: usize) {
    for (i, [a, y, c]) in [[-0.42, 0., 0.], [0.36, 0., 0.04], [-0.4, 0.22, 0.02]]
        .into_iter()
        .enumerate()
    {
        coil(
            &mut b.plain,
            stand.at(a, y, c),
            0.35 - 0.03 * i as f32,
            seed + i,
        );
    }
    let across = [stand.at(-0.9, 0.05, 0.3), stand.at(0.85, 0.05, -0.3)];
    b.wood.brush(GREY.map(|c| c * 0.6));
    limb(&mut b.wood, across[0], across[1], [0.045, 0.035]);
}

/// Planks and beams, laid up on two sleepers.
fn timber(b: &mut Works, stand: &Stand, seed: usize) {
    let m = &mut b.wood;
    m.brush(TARRED);
    for a in [-1.1, 1.1] {
        beam(
            m,
            [stand.at(a, 0.06, -0.42), stand.at(a, 0.06, 0.42)],
            [0.08, 0.07],
            Vec3::Y,
            seed,
        );
    }
    for i in 0..9 {
        let (row, k) = (i / 4, i % 4);
        let c = -0.3 + 0.2 * k as f32 + 0.05 * row as f32;
        let y = 0.17 + 0.09 * row as f32;
        let (from, to) = (
            -1.65 + 0.15 * chance(seed + 1, i),
            1.65 + 0.15 * chance(seed + 2, i),
        );
        let tone = if i % 3 == 0 { OAK } else { GREY };
        m.brush(tone.map(|c| c * (0.66 + 0.12 * chance(seed + 3, i))));
        beam(
            m,
            [stand.at(from, y, c), stand.at(to, y, c)],
            [0.092, 0.036],
            Vec3::Y,
            seed + 4 + i,
        );
    }
}

/// Old sails, rolled up and tied.
fn rolls(b: &mut Works, stand: &Stand, seed: usize) {
    for (i, [y, c]) in [[0.16, -0.2], [0.16, 0.16], [0.44, -0.02]]
        .into_iter()
        .enumerate()
    {
        let tone = 1. + 0.2 * chance(seed, i);
        b.cloth.brush([0.60 * tone, 0.70 * tone, 1.10 * tone]);
        let ends = [stand.at(-1.05, y, c), stand.at(1.05, y, c + 0.04)];
        limb(&mut b.cloth, ends[0], ends[1], [0.16, 0.15]);
        limb(&mut b.cloth, ends[1], ends[0], [0.10, 0.16]);
        b.plain.brush(ROPE.map(|c| c * 0.8));
        for share in [0.2, 0.5, 0.8] {
            let middle = ends[0].lerp(ends[1], share);
            limb(
                &mut b.plain,
                middle - stand.long * 0.02,
                middle + stand.long * 0.02,
                [0.168, 0.168],
            );
        }
    }
}

/// Poles on end, tied together at the top.
fn poles(b: &mut Works, stand: &Stand, seed: usize) {
    for i in 0..9 {
        let turn = TAU * (i as f32 + 0.3 * chance(seed, i)) / 9.;
        let (sin, cos) = turn.sin_cos();
        let tall = 4.3 + 0.7 * chance(seed + 1, i);
        let foot = stand.at(0.72 * cos, 0., 0.72 * sin);
        let head = stand.at(-0.16 * cos, tall, -0.16 * sin);
        b.wood
            .brush(GREY.map(|c| c * (0.66 + 0.14 * chance(seed + 2, i))));
        limb(&mut b.wood, foot, head, [0.052, 0.032]);
    }
    hank(
        &mut b.plain,
        stand.at(0.42, 2.0, 0.42),
        stand.long,
        0.24,
        seed + 4,
    );
}

/// Makes one load on its place.
type Pile = fn(&mut Works, &Stand, usize);
/// A load: its place in the plan, which way its longer side goes, from where to where that is,
/// half its breadth and its height, and what it is.
type Load = ([f32; 2], f32, Span, Span, Pile);

/// The way along the first warehouse, as a turn.
const ALONG: f32 = PI / 2. + 0.035;

/// They stand against the walls and round the posts, where nobody walks in either city.
pub(super) const LOADS: [Load; 33] = [
    // Under the gallery.
    ([-283.0, -302.7], ALONG, [-0.95, 0.95], [0.5, 1.07], boxes),
    ([-283.0, -299.0], ALONG, [-1.05, 1.05], [0.5, 1.1], bales),
    ([-283.05, -295.3], ALONG, [-0.95, 0.95], [0.5, 1.07], boxes),
    ([-283.15, -291.6], ALONG, [-0.9, 0.95], [0.36, 0.9], barrels),
    // Along the low lane, by the pier and the wall of the upper ground.
    ([-280.62, -307.6], ALONG, [-1.3, 1.5], [0.36, 0.55], fish),
    ([-280.15, -303.7], ALONG, [-0.9, 0.95], [0.36, 0.9], barrels),
    ([-280.25, -301.2], ALONG, [-0.9, 0.9], [0.36, 0.45], coils),
    ([-280.35, -298.8], ALONG, [-0.9, 1.05], [0.36, 0.7], baskets),
    // At the edge of the upper ground: fish by the arch, the table, and more.
    ([-277.6, -306.2], ALONG, [-1.3, 1.5], [0.36, 0.55], fish),
    (
        [-275.6, -303.4],
        ALONG + 0.1,
        [-1.15, 1.15],
        [0.45, 0.85],
        desk,
    ),
    ([-277.6, -300.3], ALONG, [-0.9, 0.95], [0.36, 0.9], barrels),
    ([-276.6, -298.3], 0.2, [-1.1, 1.1], [0.36, 0.6], rolls),
    // Before the second warehouse, under the sail.
    (
        [-270.2, -297.6],
        0.3,
        [-1.35, 1.35],
        [1.0, 1.16],
        stack_of_bales,
    ),
    (
        [-266.6, -296.4],
        1.45,
        [-0.95, 0.95],
        [0.75, 1.12],
        stack_of_boxes,
    ),
    ([-268.4, -301.5], 0.05, [-1.8, 1.8], [0.45, 0.4], timber),
    ([-273.1, -301.6], 0.5, [-0.55, 0.55], [0.4, 0.8], chest),
    ([-266.1, -299.0], 1.5, [-0.9, 0.95], [0.36, 0.9], barrels),
    ([-268.6, -299.6], 0.1, [-0.9, 0.9], [0.36, 0.45], coils),
    ([-274.4, -296.6], 0.2, [-0.75, 0.75], [0.75, 2.5], poles),
    ([-272.9, -299.3], 1.2, [-0.9, 1.05], [0.36, 0.7], baskets),
    // Where the lane opens on the yard.
    ([-277.4, -293.0], 0.75, [-1., 1.75], [0.72, 1.4], great_bale),
    ([-280.2, -290.5], 1.9, [-0.9, 1.05], [0.36, 0.7], baskets),
    // Below the wall that goes across the yard.
    (
        [-272.3, -279.3],
        2.55,
        [-1., 1.75],
        [0.72, 1.2],
        cart_of_bales,
    ),
    ([-275.0, -276.6], 2.3, [-1.3, 1.5], [0.36, 0.55], fish),
    ([-268.4, -281.2], 2.45, [-1.05, 1.05], [0.5, 1.1], bales),
    ([-270.0, -278.4], 2.4, [-0.9, 0.95], [0.36, 0.9], barrels),
    // Over it, before the fourth warehouse and round the willow.
    (
        [-268.5, -270.6],
        0.2,
        [-1.35, 1.35],
        [1.0, 1.16],
        stack_of_bales,
    ),
    (
        [-268.2, -267.4],
        0.1,
        [-0.95, 0.95],
        [0.75, 1.12],
        stack_of_boxes,
    ),
    ([-271.6, -271.9], 2.4, [-0.9, 0.95], [0.36, 0.9], barrels),
    ([-266.3, -274.4], 2.5, [-1.8, 1.8], [0.45, 0.4], timber),
    ([-272.0, -268.4], 0.4, [-0.55, 0.55], [0.4, 0.8], chest),
    ([-263.2, -271.6], 1.5, [-1.1, 1.1], [0.36, 0.6], rolls),
    ([-265.6, -278.0], 2.3, [-0.9, 1.05], [0.36, 0.7], baskets),
];

/// The ladder and the poles that lean on the gallery, as [from, to] along it, [from, to] out
/// from the wall, and as high as people are.
pub(super) const LEANING: [[Span; 2]; 2] =
    [[[26.1, 26.6], [3.2, 3.8]], [[15.1, 16.4], [2.85, 3.5]]];

pub(super) fn goods(b: &mut Works, ground: &dyn Fn(Vec2) -> f32) {
    for (i, (p, turn, _, _, pile)) in LOADS.into_iter().enumerate() {
        pile(b, &Stand::new(p.into(), turn, ground), 421 + 37 * i);
    }
    // What stands on the gallery.
    let deck = Stand {
        foot: at(1.25, DECK_Y, 25.2),
        long: ways()[0],
        wide: -ways()[1],
    };
    bale(b, &deck, [0., 0., 0.], [0.95, 0.6, 0.8], 501);
    bale(b, &deck, [1.05, 0., 0.05], [0.95, 0.56, 0.8], 502);
    crate_box(b, &deck, [2.0, 0., 0.], [0.7, 0.7, 0.7], 503);
    let deck = Stand {
        foot: at(0.75, DECK_Y, 17.4),
        ..deck
    };
    boxes(b, &deck, 1701);
    barrel(b, deck.at(1.5, 0., 0.), [0.28, 0.84], 1721);
    barrel(b, deck.at(-1.45, 0., 0.05), [0.28, 0.84], 1723);
}
