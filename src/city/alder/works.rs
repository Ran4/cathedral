//! What carpenters, basket makers and sailors have made at the Alder Moorings and the Eel
//! Bridge: planks, shingles, wicker, rope and old sails.

use crate::city::{
    cathedral::carve::{self, Carving, Span, Wall, lathe, limb, split},
    ilvane::stone::{ASHLAR_M, RUBBLE_M, Slope, beam, chance},
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

/// The picture of old oak is as wide as this.
const OAK_M: f32 = 2.;
const LIME_M: f32 = 4.;
const CLOTH_M: f32 = 2.2;
const WICKER_M: f32 = 0.8;

/// Tarred oak, new oak where one has been replaced, and wood that only the sun has seen.
pub(super) const TARRED: [f32; 3] = [0.40, 0.44, 0.54];
pub(super) const OAK: [f32; 3] = [0.81, 0.88, 1.02];
pub(super) const GREY: [f32; 3] = [0.955, 1.10, 1.365];
/// Shingles of all ages.
pub(super) const SHINGLES: [f32; 3] = [0.73, 0.79, 0.89];
/// Lime that is not very white any more.
pub(super) const DAUB: [f32; 3] = [1.24, 1.25, 1.32];
pub(super) const ROPE: [f32; 3] = [0.235, 0.175, 0.095];

/// One batch to a material.
pub(super) struct Works {
    pub(super) stone: Carving,
    pub(super) rubble: Carving,
    pub(super) wood: Carving,
    /// Shingles. The boards under them throw the shadow.
    pub(super) roof: Carving,
    pub(super) lime: Carving,
    pub(super) iron: Carving,
    pub(super) cloth: Carving,
    pub(super) wicker: Carving,
    /// Rope and fish, which have a colour and no picture.
    pub(super) plain: Carving,
}

impl Works {
    pub(super) fn new() -> Self {
        Self {
            stone: Carving::new(ASHLAR_M),
            rubble: Carving::new(RUBBLE_M),
            wood: Carving::new(OAK_M),
            roof: Carving::new(OAK_M),
            lime: Carving::new(LIME_M),
            iron: Carving::new(1.),
            cloth: Carving::new(CLOTH_M),
            wicker: Carving::new(WICKER_M),
            plain: Carving::new(1.),
        }
    }

    pub(super) fn batches(&mut self) -> [&mut Carving; 9] {
        [
            &mut self.stone,
            &mut self.rubble,
            &mut self.wood,
            &mut self.roof,
            &mut self.lime,
            &mut self.iron,
            &mut self.cloth,
            &mut self.wicker,
            &mut self.plain,
        ]
    }
}

/// No window in a wall of planks.
pub(super) const WHOLE: [f32; 4] = [0.; 4];

/// Upright planks side by side on a wall, none as wide or as dark as the next. What `hole`
/// [u0, y0, u1, y1] takes is left open.
pub(super) fn boarded(
    m: &mut Carving,
    w: &Wall,
    area: [Span; 2],
    d: f32,
    hole: [f32; 4],
    seed: usize,
) {
    planks(m, w, area, d, hole, false, seed);
}

/// The same, older: they have shrunk from one another, and some are broken, so that the day
/// shows through.
pub(super) fn gappy(
    m: &mut Carving,
    w: &Wall,
    area: [Span; 2],
    d: f32,
    hole: [f32; 4],
    seed: usize,
) {
    planks(m, w, area, d, hole, true, seed);
}

fn planks(
    m: &mut Carving,
    w: &Wall,
    [u, y]: [Span; 2],
    d: f32,
    [u0, y0, u1, y1]: [f32; 4],
    old: bool,
    seed: usize,
) {
    let brush = m.mesh.brush;
    let shift = m.shift;
    let mut a = u[0];
    let mut i = 0;
    while a < u[1] - 0.02 {
        let mut z = a + 0.21 + 0.055 * chance(seed, i);
        if u[1] - z < 0.1 {
            z = u[1];
        }
        let tone = 1. + 0.24 * chance(seed + 1, i);
        let warm = 0.06 * chance(seed + 2, i);
        m.mesh.brush = [
            brush[0] * tone * (1. + warm),
            brush[1] * tone,
            brush[2] * tone * (1. - warm),
            1.,
        ];
        m.shift = vec2(0.17 * i as f32, 0.31 * i as f32 + 0.07 * seed as f32);
        let out = d + 0.012 * chance(seed + 3, i);
        // The feet have rotted off at different heights.
        let foot = y[0] + 0.03 * chance(seed + 4, i).max(0.);
        let middle = (a + z) / 2.;
        let mut pieces = if u0 < middle && middle < u1 {
            vec![[foot, y0], [y1, y[1]]]
        } else {
            vec![[foot, y[1]]]
        };
        if old && chance(seed + 6, i) > 0.45 {
            // Broken out between two nails, below the rail.
            let level = y[0] + 0.45 + 0.22 * chance(seed + 7, i);
            let half = 0.07 + 0.05 * chance(seed + 8, i);
            let top = pieces[0][1];
            pieces[0] = [foot, level - half];
            pieces.push([level + half, top]);
        }
        let shrunk = if old {
            0.012 + 0.012 * chance(seed + 5, i)
        } else {
            0.006
        };
        for [low, high] in pieces {
            if high - low < 0.02 {
                continue;
            }
            let (a, z) = (a + 0.006, z - shrunk);
            for (side, out) in [(1., out), (-1., out - 0.03)] {
                let points = [(a, low), (z, low), (z, high), (a, high)];
                m.face(
                    points.map(|(u, y)| w.at(u, y, out)),
                    w.out * side,
                    points.map(|(u, y)| vec2(u, y)),
                );
            }
        }
        a = z;
        i += 1;
    }
    m.shift = shift;
    m.mesh.brush = brush;
}

/// Straight up out of a roof.
pub(super) fn upwards(slope: &Slope) -> Vec3 {
    let out = (slope.eaves[1] - slope.eaves[0])
        .cross(slope.ridge[0] - slope.eaves[0])
        .normalize();
    if out.y < 0. { -out } else { out }
}

/// The boards under a roof, which sink with it. They throw its shadow.
pub(super) fn sheathed(m: &mut Carving, tint: [f32; 3], slope: &Slope) {
    let out = upwards(slope);
    m.shift = Vec2::ZERO;
    m.brush(tint.map(|c| c * 0.28));
    for [t, u] in split([0., 1.], 0.2) {
        for [s, z] in split([0., 1.], 0.12) {
            let points = [
                slope.at(s, t),
                slope.at(z, t),
                slope.at(z, u),
                slope.at(s, u),
            ];
            m.face(points.map(|p| p - out * 0.02), out, [Vec2::ZERO; 4]);
            m.face(points.map(|p| p - out * 0.06), -out, [Vec2::ZERO; 4]);
        }
    }
}

/// Split shingles in rows, brown at first and grey after forty winters, with moss below.
pub(super) fn shingled(b: &mut Works, tint: [f32; 3], slope: &Slope, seed: usize) {
    const ROW: f32 = 0.25;
    let long = slope.eaves[0].distance(slope.eaves[1]);
    let tall = slope.eaves[0].distance(slope.ridge[0]);
    let (n, rows) = ((long / 0.34).ceil() as usize, (tall / ROW).ceil() as usize);
    let out = upwards(slope);
    sheathed(&mut b.wood, tint, slope);
    let m = &mut b.roof;
    for k in 0..rows {
        // Every other row starts half a shingle in.
        let half = if k % 2 == 0 { 0. } else { 0.5 };
        for i in 0..=n {
            let edge = |i: usize| {
                let askew = 0.16 * chance(seed + 3 * k, i);
                ((i as f32 - half + askew) / n as f32).clamp(0., 1.)
            };
            let (s, z) = (edge(i), edge(i + 1));
            // A few have blown away.
            if z - s < 0.2 / n as f32 || chance(seed + 5 * k, i) > 0.975 {
                continue;
            }
            let slip = 0.16 * chance(seed + 7 * k, i);
            let low = ((k as f32 - 0.1 + slip) / rows as f32).max(-0.012);
            let high = (k as f32 + 1.1) / rows as f32;
            let lift = 0.030 + 0.016 * chance(seed + 2 * k, i + 5);
            let gap = 0.004 / long;
            let corners = [
                slope.at(s + gap, low) + out * lift,
                slope.at(z - gap, low) + out * (lift + 0.008 * chance(k, i)),
                slope.at(z - gap, high.min(1.)) + out * 0.006,
                slope.at(s + gap, high.min(1.)) + out * 0.006,
            ];
            let tone = 1. + 0.30 * chance(seed + 11 * k, i);
            let grey = 0.5 + 0.5 * chance(seed + 13 * k, i + 2);
            let wet = (0.75 - high * 1.6).max(0.) * (0.5 + 0.5 * chance(seed + 9, i / 3 + k));
            m.brush([
                tint[0] * tone * (1. - 0.20 * grey - 0.20 * wet),
                tint[1] * tone * (1. - 0.06 * grey),
                tint[2] * tone * (1. + 0.12 * grey - 0.34 * wet),
            ]);
            let from = vec2(0.23 * i as f32, 0.41 * k as f32 + 0.13 * i as f32);
            let wide = (z - s) * long;
            let uv = [
                from,
                from + vec2(wide, 0.),
                from + vec2(wide, ROW * 1.2),
                from + vec2(0., ROW * 1.2),
            ];
            m.face(corners, out, uv);
            m.brush(tint.map(|c| c * 0.30));
            let under = [corners[0], corners[1]].map(|p| p - out * (lift - 0.004));
            let edge = [corners[0], corners[1], under[1], under[0]];
            m.face(edge, slope.eaves[0] - slope.ridge[0], [uv[0]; 4]);
        }
    }
}

/// A fish on its side: `way` is where its tail points, `roll` how far it leans, `long` its
/// length. It is dark along the back and pale under the belly.
fn herring(m: &mut Carving, middle: Vec3, way: Vec3, roll: f32, long: f32, tone: f32) {
    // From the snout to the root of the tail: where, half as deep and half as thick.
    const BODY: [[f32; 3]; 6] = [
        [-0.50, 0.012, 0.010],
        [-0.38, 0.066, 0.046],
        [-0.14, 0.104, 0.066],
        [0.12, 0.084, 0.050],
        [0.32, 0.036, 0.021],
        [0.40, 0.024, 0.010],
    ];
    const ROUND: usize = 8;
    let (sin, cos) = roll.sin_cos();
    let deep = Vec3::Y.cross(way) * cos + Vec3::Y * sin;
    let thick = way.cross(deep);
    let turn = |i: f32| (TAU * i / ROUND as f32).sin_cos();
    let place = |k: usize, i: usize| {
        let [along, half, flat] = BODY[k];
        let (sin, cos) = turn(i as f32);
        middle + (way * along + deep * (half * cos) + thick * (flat * sin)) * long
    };
    let normal = |i: usize| {
        let (sin, cos) = turn(i as f32);
        (deep * (cos * 0.6) + thick * sin).normalize()
    };
    for i in 0..ROUND {
        let back = turn(i as f32 + 0.5).1;
        let colour: [f32; 3] = if back > 0.5 {
            [0.024, 0.029, 0.035]
        } else if back > -0.5 {
            [0.054, 0.060, 0.064]
        } else {
            [0.081, 0.083, 0.080]
        };
        m.brush(colour.map(|c| c * tone));
        for k in 0..BODY.len() - 1 {
            let corners = [
                place(k, i),
                place(k, i + 1),
                place(k + 1, i + 1),
                place(k + 1, i),
            ];
            let normals = [normal(i), normal(i + 1), normal(i + 1), normal(i)];
            m.smooth(corners, normals, [Vec2::ZERO; 4]);
        }
    }
    m.brush([0.030 * tone, 0.034 * tone, 0.038 * tone]);
    let root = middle + way * (0.38 * long);
    let notch = middle + way * (0.45 * long);
    for side in [-1., 1.] {
        let tip = middle + (way * 0.53 + deep * (0.10 * side)) * long;
        m.face([root, tip, notch], thick, [Vec2::ZERO; 3]);
    }
}

/// A basket of split willow with its foot at `at`: how wide and how tall it is, and whether
/// there is fish in it.
pub(super) fn basket(b: &mut Works, at: Vec3, [r, tall]: Span, fish: bool, seed: usize) {
    let tone = 1. + 0.24 * chance(seed, 1);
    let m = &mut b.wicker;
    m.brush([0.92 * tone, 0.86 * tone, 0.78 * tone]);
    let belly = 1.10 + 0.05 * chance(seed, 2);
    let rings = [
        [r * 0.78, 0.],
        [r * (0.4 + 0.6 * belly), tall * 0.28],
        [r * belly, tall * 0.58],
        [r, tall - 0.02],
        [r + 0.026, tall],
        [r + 0.012, tall + 0.026],
        [r - 0.03, tall + 0.012],
        [r * 0.90, tall * 0.8],
    ];
    lathe(m, at, &rings, 14);
    let m = &mut b.plain;
    let bed = if fish {
        [0.018, 0.020, 0.022]
    } else {
        [0.022, 0.016, 0.010]
    };
    m.brush(bed);
    let heap = [
        [r * 0.92, tall * 0.80],
        [r * 0.5, tall * 0.88],
        [0., tall * 0.90],
    ];
    lathe(m, at, &heap, 9);
    if !fish {
        return;
    }
    // Herring and roach, thrown in as they came. They lie highest in the middle.
    const MANY: usize = 15;
    for i in 0..MANY {
        let share = ((i as f32 + 0.5) / MANY as f32).sqrt();
        let (sin, cos) = (2.4 * i as f32 + seed as f32).sin_cos();
        let out = r * 0.52 * share;
        let high = tall * 0.885 + 0.032 * (1. - share) + 0.011 * (i % 3) as f32;
        let middle = at + vec3(cos * out, high, sin * out);
        // The next one never lies like the last: they once lay spread like a fan.
        let (sin, cos) = (1.9 * (i * i % 11) as f32 + 0.7 * i as f32).sin_cos();
        let roll = 0.5 * chance(seed + 4, i);
        let tone = 1. + 0.28 * chance(seed + 7, i);
        herring(m, middle, vec3(cos, 0., sin), roll, r * 0.62, tone);
    }
}

/// A rope from place to place, which hangs by `sag` between them.
pub(super) fn rope(m: &mut Carving, [a, z]: [Vec3; 2], sag: f32, thick: f32) {
    m.brush(ROPE);
    let parts = if sag > 0.01 { 6 } else { 1 };
    let at = |k: usize| {
        let share = k as f32 / parts as f32;
        a.lerp(z, share) - Vec3::Y * (4. * sag * share * (1. - share))
    };
    for k in 0..parts {
        limb(m, at(k), at(k + 1), [thick, thick]);
    }
}

/// An old sail made fast along its two long edges, from `high` to `low`. It hangs in a belly
/// between them, and has been mended with what there was. The lower edge is tied to a boom
/// `ties[0]` from its end and again every `ties[1]`.
pub(super) fn sail(
    m: &mut Carving,
    [high, low]: [[Vec3; 2]; 2],
    ties: Span,
    sag: f32,
    seed: usize,
) {
    let long = high[0].distance(high[1]);
    let deep = high[0].distance(low[0]);
    let (n, rows) = ((long / 0.45).ceil() as usize, (deep / 0.45).ceil() as usize);
    let brush = m.mesh.brush;
    let at = |i: usize, k: usize| {
        let (s, t) = (i as f32 / n as f32, k as f32 / rows as f32);
        let over = high[0].lerp(high[1], s);
        let under = low[0].lerp(low[1], s);
        let belly = sag * (t * (1. - t) * 4.) * (0.55 + 0.45 * (s * (1. - s) * 4.));
        // Between the booms the edge hangs a little.
        let free = (PI * (s * long - ties[0]) / ties[1]).sin();
        let slack = 0.13 * free * free * t;
        over.lerp(under, t) - Vec3::Y * (belly + slack)
    };
    for i in 0..n {
        for k in 0..rows {
            let points = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            let normal = (points[1] - points[0]).cross(points[3] - points[0]);
            let normal = (normal * normal.y.signum()).normalize();
            // One strip of the cloth is as wide as the loom was.
            let strip = 1. + 0.10 * chance(seed, i / 2);
            let patch = if chance(seed + 1, i / 2 + 7 * (k / 2)) > 0.86 {
                0.74
            } else {
                1.
            };
            let dirt = 1. - 0.22 * (k as f32 / rows as f32);
            m.mesh.brush = brush.map(|c| c * strip * patch * dirt);
            let uv = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)]
                .map(|(i, k)| vec2(i as f32 * 0.45, k as f32 * 0.45));
            m.face(points, normal, uv);
        }
    }
    m.mesh.brush = brush;
}

/// An iron cage for a flame, on a chain from `hook` down to its ring at `at`. Its floor is
/// [`CAGE`] below that.
pub(super) fn cage(m: &mut Carving, hook: Vec3, at: Vec3) {
    m.brush([1., 1., 1.]);
    limb(m, hook, at, [0.014, 0.014]);
    let half = 0.18;
    for (a, c) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let place = |r: f32, y: f32| at + vec3(a * r, y, c * r);
        let bar = [place(half, -0.82), place(half, -0.2)];
        beam(m, bar, [0.014, 0.014], Vec3::Z, 1);
        let brow = [place(half + 0.03, -0.2), place(0.012, 0.)];
        beam(m, brow, [0.045, 0.014], Vec3::Z, 1);
    }
    for y in [-0.83, -0.51, -0.2] {
        for turn in 0..4 {
            let way = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z][turn];
            let next = [Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z, Vec3::X][turn];
            let middle = at + way * half + Vec3::Y * y;
            let ends = [middle - next * half, middle + next * half];
            beam(m, ends, [0.013, 0.017], way, 1);
        }
    }
    let foot = Wall::new(at, Vec3::Z);
    let flat = [-half - 0.02, half + 0.02];
    carve::block(m, &foot, flat, [-CAGE, -0.83], flat);
}

/// From the ring of a lantern to its floor.
pub(super) const CAGE: f32 = 0.88;

/// Smoked eels and split fish on one string from `at` down.
pub(super) fn string_of_fish(m: &mut Carving, at: Vec3, seed: usize) {
    for i in 0..3 {
        let turn = 2.1 * chance(seed, i);
        let side = vec3(turn.cos(), 0., turn.sin());
        let long = 0.55 + 0.18 * chance(seed + 1, i);
        let from = at + side * 0.05 - Vec3::Y * 0.02;
        let bent = from - Vec3::Y * (long * 0.55) + side * 0.03;
        let tip = from - Vec3::Y * long + side * (0.05 * chance(seed + 2, i));
        let tone = 1. + 0.4 * chance(seed + 3, i);
        let skin = if chance(seed + 4, i) > 0. {
            [0.12, 0.065, 0.028]
        } else {
            [0.17, 0.105, 0.05]
        };
        m.brush(skin.map(|c| c * tone));
        limb(m, from, bent, [0.021, 0.034]);
        limb(m, bent, tip, [0.034, 0.007]);
    }
}
