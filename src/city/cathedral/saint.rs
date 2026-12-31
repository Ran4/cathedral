//! The figures of the Lanthorn, each cut from one block. Those near the ground are seen from a
//! few steps off and have faces, hair and deep folds. The others are seen from far below.

use super::carve::*;
use bevy::{math::vec2, prelude::*};
use std::f32::consts::PI;

/// Where a figure stands, and how large. Within it everything has the measures of a person
/// 1.92 m tall who faces us: `x` to our right, `y` up and `z` towards us.
struct Figure<'a> {
    w: &'a Wall,
    foot: Vec2,
    d: f32,
    k: f32,
    /// How far the weight rests on one hip.
    hip: f32,
}

impl Figure<'_> {
    fn sway(&self, y: f32) -> f32 {
        self.hip * (y * PI / 1.92).sin()
    }

    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let across = self.foot.x + (self.sway(y) + x) * self.k;
        self.w
            .at(across, self.foot.y + y * self.k, self.d + z * self.k)
    }
}

/// A saint `h` high. `seed` tells one from the next: a queen, an apostle with his staff, a nun
/// with a book, a king, a bishop, a prophet. The stone has the colour of the brush.
pub(in crate::city) fn saint(m: &mut Carving, w: &Wall, foot: Vec2, d: f32, h: f32, seed: usize) {
    m.single = true;
    let k = h / 1.92;
    let hip = ((seed * 37) % 11) as f32 * 0.014 - 0.07;
    let f = &Figure { w, foot, d, k, hip };
    let large = h > 1.7;
    let near = h > 1.3 && foot.y < 12.;
    let kind = seed % 6;
    if m.is_coarse() {
        distant_figure(m, f);
        if large {
            let middle = vec2(foot.x + f.sway(1.78) * k, foot.y + 1.77 * k);
            let disc = ring(middle, 0.24 * k, 6);
            for i in 1..5 {
                m.flat(w, [disc[0], disc[i], disc[i + 1]], d - 0.05 * k);
            }
        }
        m.single = false;
        return;
    }
    if near {
        robe(m, f, seed);
        head(m, f, seed);
    } else {
        block_figure(m, f, seed);
    }
    let hand = if seed.is_multiple_of(2) { 0.05 } else { -0.05 };
    let holds = kind == 1 || (kind == 4 && near);
    for side in [-1., 1.] {
        let shoulder = f.at(side * 0.165, 1.4, 0.);
        let elbow = f.at(side * 0.268, 1.1, 0.06);
        let (wrist, tip) = if holds && side > 0. {
            (f.at(0.215, 1.13, 0.19), f.at(0.2, 1.2, 0.27))
        } else {
            let wrist = f.at(hand + side * 0.055, 1.17 + side * 0.03, 0.235);
            (wrist, f.at(hand, 1.25, 0.285))
        };
        if near {
            sleeve(m, f, [shoulder, elbow, wrist, tip]);
        } else {
            limb(m, shoulder, elbow, [0.05 * k, 0.078 * k]);
            limb(m, elbow, wrist, [0.074 * k, 0.05 * k]);
            limb(m, wrist, tip, [0.034 * k, 0.018 * k]);
        }
    }
    if large {
        halo(m, f);
        for side in [-1., 1.] {
            let shoe = [
                (f.at(side * 0.08, 0.05, 0.12), 0.05, 0.7),
                (f.at(side * 0.095, 0.042, 0.23), 0.05, 1.),
                (f.at(side * 0.102, 0.024, 0.295), 0.012, 0.95),
            ];
            tube(m, f, 5, &shoe.map(|(at, r, light)| (at, r, -0.4, light)));
        }
    }
    let staff = [0.02 * k, 0.02 * k];
    match kind {
        1 => limb(m, f.at(0.2, 0., 0.25), f.at(0.2, 2.02, 0.25), staff),
        2 | 5 => {
            let x = foot.x + (f.sway(1.2) + 0.03) * k;
            let book = [foot.y + 1.14 * k, foot.y + 1.4 * k];
            let (wide, deep) = (0.1 * k, [d + 0.2 * k, d + 0.27 * k]);
            block(m, w, [x - wide, x + wide], book, deep);
        }
        4 if near => {
            // A crozier, curled in over his shoulder.
            let curl = [
                [0.2, 0.],
                [0.2, 1.8],
                [0.24, 1.93],
                [0.2, 2.03],
                [0.12, 2.0],
                [0.13, 1.92],
            ];
            for pair in curl.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|[x, y]| f.at(x, y, 0.25));
                limb(m, a, b, staff);
            }
        }
        _ => {}
    }
    m.single = false;
}

/// A rounded limb. With each place along it go how thick it is there, how much further its
/// underside hangs down and how bright it is to look at. The seam of an arm is on the side of
/// the wall. Gives back its last ring.
fn tube(
    m: &mut Carving,
    f: &Figure,
    sides: usize,
    path: &[(Vec3, f32, f32, f32)],
) -> Vec<(Vec3, f32)> {
    let mut over = f.w.out;
    let mut rows: Vec<Vec<(Vec3, f32)>> = Vec::new();
    for (j, &(at, r, hang, light)) in path.iter().enumerate() {
        let axis = path[(j + 1).min(path.len() - 1)].0 - path[j.saturating_sub(1)].0;
        let axis = axis.normalize();
        over = (over - axis * over.dot(axis)).normalize();
        let across = axis.cross(over);
        let row = (0..=sides).map(|i| {
            let turn = PI * (2. * i as f32 / sides as f32 - 1.);
            let (sin, cos) = turn.sin_cos();
            let reach = (over * cos + across * sin) * (r * f.k);
            let low = reach.dot(f.w.up).min(0.);
            (at + reach + f.w.up * (low * hang), light)
        });
        rows.push(row.collect());
    }
    skin(m, &rows);
    rows.pop().unwrap_or_default()
}

/// An arm in a wide sleeve that hangs open under the wrist, and the hand that comes out of it.
fn sleeve(m: &mut Carving, f: &Figure, [shoulder, elbow, wrist, tip]: [Vec3; 4]) {
    let up = f.w.up * f.k;
    let arm = [
        (shoulder, 0.055, 0., 0.9),
        (
            shoulder.lerp(elbow, 0.45) + f.w.out * (0.012 * f.k),
            0.062,
            0.,
            1.,
        ),
        (elbow - up * 0.004, 0.044, 0., 0.95),
        (elbow.lerp(wrist, 0.75), 0.05, 0.7, 0.9),
        (wrist, 0.056, 1.7, 1.),
    ];
    let cuff = tube(m, f, 6, &arm);
    // The dark of its inside.
    let out = (wrist - elbow).normalize();
    let middle = elbow.lerp(wrist, 0.9) - up * 0.03;
    let before = m.mesh.brush;
    m.brush(SHADE);
    for pair in cuff.windows(2) {
        m.face([middle, pair[0].0, pair[1].0], out, [Vec2::ZERO; 3]);
    }
    m.mesh.brush = before;
    let palm = wrist.lerp(tip, 0.45) + up * 0.006;
    let hand = [
        (wrist.lerp(elbow, 0.15), 0.026, 0., 0.7),
        (palm, 0.033, 0., 1.),
        (tip + up * 0.02, 0.007, 0., 0.95),
    ];
    tube(m, f, 5, &hand);
}

/// High up the robe, the head and the folds are flat faces, and nobody sees the back. The
/// small ones in the arches of a door are seen from beside, and only a narrow strip is open.
fn block_figure(m: &mut Carving, f: &Figure, seed: usize) {
    let (parts, round) = if f.k < 0.6 { (9, 1.38) } else { (7, 1.17) };
    let fat = 0.94 + ((seed * 53) % 7) as f32 * 0.02;
    // Half the width, the height, half the depth, and how deep the folds are.
    let rim = |[wide, y, deep, fold]: [f32; 4]| -> Vec<Vec3> {
        (0..=parts)
            .map(|i| {
                let turn = PI * (0.5 + (round - 0.5) * (1. - 2. * i as f32 / parts as f32));
                let (sin, cos) = turn.sin_cos();
                let r = if i % 2 == 0 { 1. - fold } else { 1. + fold };
                f.at(cos * wide * fat * r, y, sin * deep * r)
            })
            .collect()
    };
    let robe = [
        [0.29, 0.03, 0.22, 0.15],
        [0.265, 0.24, 0.205, 0.15],
        [0.235, 0.6, 0.18, 0.13],
        [0.215, 0.92, 0.16, 0.10],
        [0.195, 1.08, 0.145, 0.06],
        [0.225, 1.25, 0.16, 0.03],
        [0.235, 1.4, 0.145, 0.],
        [0.18, 1.49, 0.115, 0.],
        [0.075, 1.54, 0.08, 0.],
        [0.058, 1.6, 0.062, 0.],
    ];
    loft(m, &robe.map(rim), false);
    let head = [
        [0.045, 1.575, 0.055, 0.],
        [0.078, 1.63, 0.09, 0.],
        [0.094, 1.71, 0.11, 0.],
        [0.098, 1.79, 0.115, 0.],
        [0.074, 1.875, 0.088, 0.],
        [0.008, 1.915, 0.01, 0.],
    ];
    loft(m, &head.map(rim), false);
    if seed.is_multiple_of(3) {
        let crown = [[0.1, 1.81, 0.117, 0.], [0.122, 1.95, 0.14, 0.12]];
        loft(m, &crown.map(rim), false);
    }
}

/// From two hundred metres away a figure is a dozen dots high: a robe, as wide at the elbows as
/// the arms are, and a head.
fn distant_figure(m: &mut Carving, f: &Figure) {
    let rim = |[wide, y, deep]: [f32; 3]| -> Vec<Vec3> {
        [-1., -0.5, 0.5, 1.]
            .map(|x: f32| f.at(x * wide, y, if x.abs() < 0.9 { deep } else { -0.3 * deep }))
            .to_vec()
    };
    let robe = [
        [0.28, 0.03, 0.22],
        [0.26, 1.1, 0.2],
        [0.24, 1.4, 0.15],
        [0.06, 1.56, 0.06],
    ];
    loft(m, &robe.map(rim), false);
    let head = [[0.06, 1.56, 0.07], [0.105, 1.78, 0.12], [0.05, 1.93, 0.06]];
    loft(m, &head.map(rim), false);
}

/// Half the width of a clothed body at this height, half its depth and how deep the folds are.
fn girth(y: f32) -> [f32; 3] {
    const BODY: [[f32; 4]; 13] = [
        [0., 0.258, 0.2, 0.15],
        [0.1, 0.25, 0.196, 0.16],
        [0.35, 0.232, 0.184, 0.14],
        [0.6, 0.22, 0.174, 0.12],
        [0.85, 0.212, 0.165, 0.09],
        [1.02, 0.192, 0.15, 0.05],
        [1.1, 0.186, 0.145, 0.03],
        [1.25, 0.22, 0.16, 0.02],
        [1.37, 0.226, 0.15, 0.],
        [1.44, 0.196, 0.128, 0.],
        [1.5, 0.12, 0.1, 0.],
        [1.545, 0.072, 0.078, 0.],
        [1.62, 0.055, 0.06, 0.],
    ];
    let i = BODY.partition_point(|row| row[0] < y).clamp(1, 12);
    let (a, b) = (BODY[i - 1], BODY[i]);
    let share = ((y - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    [1, 2, 3].map(|j| a[j] + (b[j] - a[j]) * share)
}

/// Columns of corners round the front and the sides of a figure, from our left to our right.
fn turns(n: usize) -> Vec<f32> {
    const FAR: f32 = 2.2;
    (0..=n)
        .map(|i| FAR * (2. * i as f32 / n as f32 - 1.))
        .collect()
}

/// How high the hem of the mantle hangs: it climbs from one side to the arm on the other.
fn hem(turn: f32, turned: f32) -> f32 {
    let climb = ((turn * turned + 1.) / 1.9).clamp(0., 1.);
    0.4 + 0.62 * climb * climb * (3. - 2. * climb)
}

/// A robe in rounded folds over one bent knee, and a mantle drawn across it from the hip.
fn robe(m: &mut Carving, f: &Figure, seed: usize) {
    let fat = 0.94 + ((seed * 53) % 7) as f32 * 0.02;
    let turned = if seed.is_multiple_of(2) { 1. } else { -1. };
    // From the arms to the neck the mantle hides it.
    let heights = [0.02, 0.12, 0.35, 0.58, 0.82, 1.02, 1.5, 1.545, 1.62];
    let rows = heights.map(|y| -> Vec<(Vec3, f32)> {
        let [wide, deep, fold] = girth(y);
        let columns = turns(16).into_iter().enumerate();
        columns
            .map(|(i, turn)| {
                // No two folds are as deep, and none runs quite straight.
                let own = 0.7 + ((i * 29 + seed * 7) % 10) as f32 * 0.06;
                let turn = turn + 0.07 * (y * 2.6 + (i * 5 + seed) as f32).sin();
                let knee = [(turn - 0.42 * turned) / 0.4, (y - 0.56) / 0.26];
                let knee = (-knee[0] * knee[0] - knee[1] * knee[1]).exp();
                let under = if y > hem(turn, turned) { 0.35 } else { 1. };
                let fold = fold * own * (1. - 0.8 * knee) * under;
                let ridge = i % 2 == 1;
                let r = if ridge { 1. + fold } else { 1. - fold };
                let light = if ridge { 1. } else { 1. - 3.4 * fold };
                let (sin, cos) = turn.sin_cos();
                let z = cos * deep * r + 0.05 * knee;
                (f.at(sin * wide * fat * r, y, z), light)
            })
            .collect()
    });
    skin(m, &rows);

    let rows = [0., 0.07, 0.3, 0.55, 0.78, 0.9, 1.].map(|share: f32| -> Vec<(Vec3, f32)> {
        let columns = turns(14).into_iter();
        columns
            .map(|turn| {
                let hem = hem(turn, turned);
                let y = hem + (1.53 - hem) * share;
                let [wide, deep, _] = girth(y);
                let run = (turn * 5.5 + (y - hem) * 7. * turned + seed as f32).cos();
                // It lies close round the neck and hangs free below the arms.
                let out = 0.034 - 0.024 * share + 0.014 * run * (1. - 0.8 * share);
                let (sin, cos) = turn.sin_cos();
                let light = 0.83 + 0.17 * run;
                let x = sin * (wide * fat + out);
                (f.at(x, y, cos * (deep + out)), light)
            })
            .collect()
    });
    skin(m, &rows);
}

/// A plain disc behind the head, with a rim.
fn halo(m: &mut Carving, f: &Figure) {
    let &Figure { w, foot, d, k, .. } = f;
    let middle = vec2(foot.x + f.sway(1.78) * k, foot.y + 1.77 * k);
    let disc = ring(middle, 0.225 * k, 14);
    for i in 0..14 {
        m.flat(w, [middle, disc[i], disc[(i + 1) % 14]], d - 0.05 * k);
    }
    let edge = [
        vec2(-0.02 * k, d - 0.05 * k),
        vec2(0., d - 0.01 * k),
        vec2(0.02 * k, d - 0.05 * k),
        vec2(0.02 * k, d - 0.12 * k),
    ];
    hoop(m, w, &disc, &edge);
}

/// A row of a face: its height, half the width and half the depth of the head there, then what
/// stands out from that at the middle, beside the nose, under the eye and at the cheek, and
/// last the light that reaches these four.
type Row = [f32; 11];
const FACE: [Row; 15] = [
    [1.585, 0.055, 0.060, 0., 0., 0., 0., 0.7, 0.7, 0.7, 0.7],
    [
        1.613, 0.066, 0.086, 0.004, 0.003, 0., 0., 0.62, 0.62, 0.65, 0.75,
    ],
    [
        1.634, 0.075, 0.098, 0.016, 0.012, 0.003, 0., 1., 1., 0.95, 0.95,
    ],
    [
        1.654, 0.081, 0.102, 0.003, 0.003, 0.001, 0., 0.8, 0.84, 0.92, 0.95,
    ],
    [
        1.667, 0.084, 0.105, 0.013, 0.008, 0.001, 0., 1., 0.95, 0.92, 0.95,
    ],
    [
        1.676, 0.086, 0.106, 0.005, 0.004, 0., 0., 0.55, 0.66, 0.9, 0.95,
    ],
    [
        1.686, 0.088, 0.107, 0.014, 0.009, 0., 0.003, 1., 0.95, 0.85, 0.95,
    ],
    [
        1.7, 0.091, 0.109, 0.026, 0.013, 0.003, 0.007, 0.6, 0.65, 0.85, 1.,
    ],
    [
        1.708, 0.092, 0.109, 0.04, 0.014, 0.005, 0.009, 1., 0.85, 0.9, 1.,
    ],
    [
        1.73, 0.094, 0.110, 0.029, 0.002, 0.004, 0.008, 1., 0.72, 0.9, 1.,
    ],
    [
        1.75, 0.096, 0.110, 0.018, -0.008, -0.01, 0.001, 1., 0.5, 0.45, 0.8,
    ],
    [
        1.77, 0.097, 0.111, 0.015, 0.013, 0.011, 0.005, 1., 0.95, 0.95, 1.,
    ],
    [1.808, 0.097, 0.112, 0.004, 0.004, 0.003, 0., 1., 1., 1., 1.],
    [1.848, 0.09, 0.105, 0., 0., 0., 0., 1., 1., 1., 1.],
    [1.914, 0.006, 0.008, 0., 0., 0., 0., 1., 1., 1., 1.],
];

fn head(m: &mut Carving, f: &Figure, seed: usize) {
    let kind = seed % 6;
    let veiled = kind == 0 || kind == 2;
    // The middle, beside the nose, under the eye, the cheek, the temple, the ear, the nape.
    const TURNS: [f32; 7] = [0., 0.2, 0.46, 0.76, 1.12, 1.62, 2.3];
    let rows = FACE.map(|row| -> Vec<(Vec3, f32)> {
        let [y, wide, deep] = [row[0], row[1], row[2]];
        (0..13)
            .map(|i| {
                let side = if i < 6 { -1. } else { 1. };
                let j = if i < 6 { 6 - i } else { i - 6 };
                let (mut out, mut light) = if j < 4 {
                    (row[3 + j], row[7 + j])
                } else {
                    (0., 0.92)
                };
                let hair = y > 1.84 || (j > 3 && y > 1.69) || (j > 4 && y > 1.6);
                if hair && !veiled && y < 1.9 {
                    // Locks, combed from the crown.
                    let lock = (i + seed + usize::from(y > 1.75)).is_multiple_of(2);
                    out += if lock { 0.02 } else { 0.009 };
                    light = if lock { 0.92 } else { 0.68 };
                }
                let (sin, cos) = (TURNS[j] * side).sin_cos();
                let lean = if j < 4 { out } else { out * cos };
                let across = if j < 4 { 0. } else { out * sin };
                (f.at(sin * wide + across, y, cos * deep + lean), light)
            })
            .collect()
    });
    skin(m, &rows);
    for side in [-1., 1.] {
        // The eyeball under its lids.
        let lid = [(1.74, 0.), (1.75, 0.008), (1.759, 0.002)].map(|(y, out)| {
            [-0.0165_f32, 0., 0.0165]
                .map(|x| {
                    let z = 0.096 + out - x.abs() * 0.4;
                    (f.at(side * 0.034 + x, y, z), if x == 0. { 1. } else { 0.7 })
                })
                .to_vec()
        });
        skin(m, &lid);
    }
    if kind % 2 == 1 {
        beard(m, f, if kind == 5 { 0.2 } else { 0.1 });
    }
    if veiled {
        veil(m, f);
    }
    if kind == 0 || kind == 3 {
        // A circlet with twelve points.
        let over = if veiled { 0.024 } else { 0. };
        let band = [[0.108, 1.8], [0.113, 1.85]].map(|[r, y]| crown_row(f, r + over, y, 0.));
        skin(m, &[band[0].clone(), band[1].clone()]);
        skin(
            m,
            &[band[1].clone(), crown_row(f, 0.12 + over, 1.87, 0.055)],
        );
    }
    if kind == 4 {
        mitre(m, f);
    }
}

/// Round the brow, every other corner higher by `point`.
fn crown_row(f: &Figure, r: f32, y: f32, point: f32) -> Vec<(Vec3, f32)> {
    let row = turns(16).into_iter().enumerate();
    row.map(|(i, turn)| {
        let (sin, cos) = turn.sin_cos();
        let high = if i % 2 == 1 { point } else { 0. };
        let light = if point > 0. { 1. } else { 0.85 };
        (f.at(sin * r, y + high, cos * r * 1.14), light)
    })
    .collect()
}

/// Strands from the cheeks and the lip to a point on the breast, and a moustache that falls
/// into them on both sides of the mouth.
fn beard(m: &mut Carving, f: &Figure, long: f32) {
    let rows = [1., 0.72, 0.36, 0.].map(|share: f32| -> Vec<(Vec3, f32)> {
        (0..9)
            .map(|i| {
                let turn = 0.27 * (i as f32 - 4.);
                let (sin, cos) = turn.sin_cos();
                // Up along the jaw to the ears, and under the lip in the middle.
                let top = 1.652 + 0.055 * turn * turn;
                let low = 1.632 - long * (1. - 0.62 * (turn / 1.08).abs());
                let y = top + (low - top) * share;
                let r = 0.086 * (1. - 0.5 * share * share) + 0.018 * (PI * share).sin();
                let lock = if i % 2 == 0 { 0.005 } else { -0.003 };
                let light = if i % 2 == 0 { 0.97 } else { 0.8 };
                let z = cos * (r + lock) * 1.25 + 0.012 * share;
                (f.at(sin * (r + lock), y, z), light)
            })
            .collect()
    });
    skin(m, &rows);
    let lip = [[1.682, 1.669, 1.648], [1.698, 1.694, 1.672]].map(|[low, half, end]| {
        [
            (-0.052, end, 0.096),
            (-0.027, half, 0.117),
            (0., low, 0.126),
            (0.027, half, 0.117),
            (0.052, end, 0.096),
        ]
        .map(|(x, y, z)| (f.at(x, y, z), 0.93))
        .to_vec()
    });
    skin(m, &lip);
}

/// A cloth over the head that falls on both shoulders and leaves the face free.
fn veil(m: &mut Carving, f: &Figure) {
    let line: [Span; 8] = [
        [0.19, 1.44],
        [0.148, 1.52],
        [0.12, 1.62],
        [0.119, 1.74],
        [0.107, 1.83],
        [0.078, 1.892],
        [0.041, 1.921],
        [0., 1.93],
    ];
    let row = |z: f32, wide: f32, light: f32| -> Vec<(Vec3, f32)> {
        let left = line.iter().map(|&[x, y]| [-x, y]);
        let right = line.iter().rev().skip(1).copied();
        left.chain(right)
            .enumerate()
            .map(|(i, [x, y])| {
                // Over the brow it stands forward, on the shoulders it lies back.
                let front = z + 0.035 * ((y - 1.6) * 3.5).clamp(-1., 1.);
                let fold = if i % 2 == 0 { 1. } else { 0.86 };
                (f.at(x * wide, y, front), light * fold)
            })
            .collect()
    };
    // From the edge round the face over the top and down behind.
    let cloth = [
        row(0.07, 0.83, 0.7),
        row(0.055, 1.08, 1.),
        row(-0.01, 1.12, 0.95),
        row(-0.1, 1., 0.8),
    ];
    skin(m, &cloth);
}

/// The two horns of a bishop's cap.
fn mitre(m: &mut Carving, f: &Figure) {
    let turns = turns(10);
    let rows = [[0.106, 1.8, 0.], [0.112, 1.87, 0.02], [0.07, 1.93, 0.13]];
    let rows = rows.map(|[r, y, horn]| -> Vec<(Vec3, f32)> {
        turns
            .iter()
            .map(|turn| {
                let (sin, cos) = turn.sin_cos();
                let high = y + horn * (1. - sin.abs());
                let light = if y < 1.81 { 0.75 } else { 1. };
                (f.at(sin * r * 1.05, high, cos * r * 1.12), light)
            })
            .collect()
    });
    skin(m, &rows);
    // A band down the middle of it.
    let band = [[1.8, 0.124], [1.88, 0.131], [2.03, 0.093]]
        .map(|[y, z]| [-0.014, 0.014].map(|x| (f.at(x, y, z), 0.8)).to_vec());
    skin(m, &band);
}
