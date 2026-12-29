//! The walls round the yard of the Alder Moorings: the lofts that lean out of them, and the
//! hatches and braces between their few windows.

use super::{
    works::*,
    yard::{DECK_Y, Floors, at, hank, pulley, ways},
};
use crate::city::{
    cathedral::carve::{Carving, Span, Wall, beside, shelf, split},
    ilvane::stone::{Slope, beam, chance},
    maren::worn::limed,
};
use bevy::{
    math::{vec2, vec3},
    prelude::*,
};

/// Plaster between timbers: `u` and `y` are the edges of the wall, `lines` where the studs
/// stand, and `under` how far below its upper edge the timber along that is, where a roof comes
/// down over it. The plaster has fallen off and been put on again.
fn timbered(b: &mut Works, w: &Wall, [u, y]: [Span; 2], lines: &[f32], under: f32, seed: usize) {
    b.lime.brush(DAUB.map(|c| c * 0.92));
    let corners = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    b.lime
        .face(corners.map(|p| w.at(p.x, p.y, -0.04)), w.out, corners);
    let face = Wall::new(w.at(0., 0., -0.038), w.out);
    b.lime.brush(DAUB.map(|c| c * 1.25));
    let inside = |p: Vec2| u[0] < p.x && p.x < u[1] && y[0] < p.y && p.y < y[1];
    let tall = y[1] - y[0];
    for (i, [a, z]) in split(u, 1.7).into_iter().enumerate() {
        let level = y[0] + tall * (0.5 + 0.2 * chance(seed, i));
        let size = [(z - a) * 0.62, tall * (0.42 + 0.1 * chance(seed + 1, i))];
        let patch = [(a + z) / 2., level, size[0], size[1]];
        limed(&mut b.lime, &face, patch, inside, seed + 3 + i);
    }
    let m = &mut b.wood;
    m.brush(TARRED);
    let y = [y[0], y[1] - under];
    for (i, line) in lines.iter().enumerate() {
        beam(
            m,
            [w.at(*line, y[0], 0.), w.at(*line, y[1], 0.)],
            [0.09, 0.06],
            w.out,
            seed + 11 + i,
        );
    }
    for (i, y) in y.into_iter().enumerate() {
        beam(
            m,
            [w.at(u[0], y, 0.01), w.at(u[1], y, 0.01)],
            [0.11, 0.08],
            w.out,
            seed + 21 + i,
        );
    }
}

/// A window with its frame and a cross in it. What is behind it is dark.
fn window(b: &mut Works, w: &Wall, [u, y]: [Span; 2], seed: usize) {
    let m = &mut b.plain;
    m.brush([0.008, 0.009, 0.011]);
    let corners = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    m.face(corners.map(|p| w.at(p.x, p.y, 0.012)), w.out, corners);
    let m = &mut b.wood;
    m.brush(TARRED.map(|c| c * 1.15));
    for line in u {
        beam(
            m,
            [w.at(line, y[0], 0.03), w.at(line, y[1], 0.03)],
            [0.05, 0.05],
            w.out,
            seed,
        );
    }
    for (i, level) in y.into_iter().enumerate() {
        let ends = [
            w.at(u[0] - 0.09, level, 0.04),
            w.at(u[1] + 0.09, level, 0.04),
        ];
        beam(m, ends, [0.05, 0.07], w.out, seed + 1 + i);
    }
    let (middle, level) = ((u[0] + u[1]) / 2., y[0] + (y[1] - y[0]) * 0.6);
    beam(
        m,
        [w.at(middle, y[0], 0.02), w.at(middle, y[1], 0.02)],
        [0.02, 0.02],
        w.out,
        seed + 3,
    );
    beam(
        m,
        [w.at(u[0], level, 0.02), w.at(u[1], level, 0.02)],
        [0.02, 0.02],
        w.out,
        seed + 4,
    );
}

/// A gabled loft that leans out of a warehouse: the middle of its foot on the wall in the plan,
/// the way it looks, half its breadth, how far it leans out, and its heights over the floor of
/// the house: its foot, its upper floor if it has two, the eaves and the ridge.
#[derive(Clone, Copy)]
pub(super) struct Loft {
    pub(super) foot: Vec2,
    pub(super) out: Vec2,
    pub(super) half: f32,
    pub(super) reach: f32,
    pub(super) y: [f32; 4],
}

/// The one with two floors in the corner of the yard, and one beside it, both on the fourth
/// warehouse. The last is on the first, over the way through the yard.
pub(super) const LOFTS: [Loft; 3] = [
    Loft {
        foot: vec2(-282.134, -262.836),
        out: vec2(0.0349, -0.99939),
        half: 3.1,
        reach: 1.75,
        y: [3.35, 6.35, 9.0, 12.7],
    },
    Loft {
        foot: vec2(-267.443, -262.323),
        out: vec2(0.0349, -0.99939),
        half: 2.5,
        reach: 1.15,
        y: [6.3, 6.3, 9.1, 12.2],
    },
    Loft {
        foot: vec2(-285.803, -281.757),
        out: vec2(0.99939, 0.0349),
        half: 2.3,
        reach: 1.05,
        y: [6.3, 6.3, 9.1, 12.1],
    },
];

/// The loft with this number has timber and boards of its own.
pub(super) fn grain(i: usize) -> usize {
    331 + 200 * i
}

/// And so its gable.
const GABLE: usize = 90;

impl Loft {
    /// The wall that it hangs on, with `u` = 0 in its middle.
    pub(super) fn wall(&self) -> Wall {
        let out = vec3(self.out.x, 0., self.out.y);
        Wall::new(vec3(self.foot.x, 0., self.foot.y), out)
    }
}

/// Plaster and timber under a gable, held up over the yard by great knees.
pub(super) fn gabled(b: &mut Works, spec: &Loft, seed: usize) {
    let wall = spec.wall();
    let half = spec.half;
    let [low, middle, eaves, ridge] = spec.y;
    // Of two floors the upper leans out a little further than the lower one.
    let back = if middle > low { 0.35 } else { 0. };
    let floors = if middle > low {
        vec![
            ([low, middle], spec.reach - back),
            ([middle, eaves], spec.reach),
        ]
    } else {
        vec![([low, eaves], spec.reach)]
    };
    let front = |deep: f32| Wall::new(wall.at(0., 0., deep), wall.out);
    for (i, (y, deep)) in floors.iter().enumerate() {
        let (y, deep, seed) = (*y, *deep, seed + 40 * i);
        let w = &front(deep);
        // Under the roof the timbers end below its boards, on the sides more than in front.
        let under = if y[1] == eaves { [0.14, 0.37] } else { [0.; 2] };
        timbered(
            b,
            w,
            [[-half, half], y],
            &[-half, -half * 0.36, half * 0.36, half],
            under[0],
            seed,
        );
        let u = if i == 0 && back > 0. { half * 0.68 } else { 0. };
        window(
            b,
            w,
            [[u - 0.42, u + 0.42], [y[0] + 0.95, y[0] + 1.95]],
            seed + 14,
        );
        let m = &mut b.wood;
        m.brush(TARRED);
        for side in [-1_f32, 1.] {
            let from = w.at(side * half * 0.94, y[0] + 0.1, 0.02);
            let to = w.at(side * half * 0.42, y[1] - 0.1, 0.02);
            beam(m, [from, to], [0.08, 0.05], w.out, seed + 16);
        }
        for side in [-1_f32, 1.] {
            let flank = Wall::new(w.at(side * half, 0., 0.), w.along * side);
            // Along the flank a place counts back from the front, by the turn of its side.
            let back = beside(0., side, [0., deep]);
            timbered(
                b,
                &flank,
                [back, y],
                &[side * deep * 0.55],
                under[1],
                seed + 20,
            );
        }
        let m = &mut b.wood;
        m.brush(TARRED.map(|c| c * 0.8));
        shelf(m, w, [-half, half], y[0] - 0.1, [-deep, 0.], -1.);
        for k in 0..7 {
            let u = -half + 0.14 + (2. * half - 0.28) * k as f32 / 6.;
            m.brush(TARRED);
            let ends = [w.at(u, y[0] - 0.12, -deep), w.at(u, y[0] - 0.12, 0.2)];
            beam(m, ends, [0.08, 0.09], Vec3::Y, seed + 22 + k);
        }
    }
    let m = &mut b.wood;
    let deep = spec.reach - back;
    for u in [-half + 0.12, 0., half - 0.12] {
        m.brush(TARRED);
        let ends = [
            wall.at(u, low - 1.0, 0.08),
            wall.at(u, low - 0.2, deep - 0.1),
        ];
        beam(m, ends, [0.1, 0.12], wall.along, seed + 30);
    }
    gable(b, &front(spec.reach), half, [eaves, ridge], seed + GABLE);
}

/// How high the wall of a gable is under its roof.
fn head(half: f32, [eaves, ridge]: Span, u: f32) -> f32 {
    ridge - 0.12 - (ridge - eaves) / (half + 0.05) * u.abs()
}

/// The two sides of the roof over a gable, which go back into the roof of the house.
fn pitches(w: &Wall, half: f32, [eaves, ridge]: Span, seed: usize) -> [Slope; 2] {
    let wide = half + 0.38;
    let line = head(half, [eaves, ridge], wide) + 0.1;
    [-1_f32, 1.].map(|side| {
        let edge = |u: f32, y: f32, d: f32| w.at(side * u, y, d);
        Slope {
            eaves: [edge(wide, line, 0.45), edge(wide, line, -5.)],
            ridge: [edge(0., ridge, 0.45), edge(0., ridge, -5.)],
            sag: 0.1,
            seed: seed + 11 + usize::from(side > 0.),
        }
    })
}

/// The gable of a loft with its window, and over it the boards of a roof, and a beam with a wheel.
fn gable(b: &mut Works, w: &Wall, half: f32, [eaves, ridge]: Span, seed: usize) {
    let top = |u: f32| head(half, [eaves, ridge], u);
    let m = &mut b.lime;
    m.brush(DAUB.map(|c| c * 1.05));
    for [a, z] in split([-half, half], 0.44) {
        let corners = [
            vec2(a, eaves),
            vec2(z, eaves),
            vec2(z, top(z).max(eaves)),
            vec2(a, top(a).max(eaves)),
        ];
        let [p, q, r, s] = corners.map(|p| w.at(p.x, p.y, -0.04));
        let uv = corners;
        if corners[2].y > corners[3].y {
            m.face([p, q, r], w.out, [uv[0], uv[1], uv[2]]);
            m.face([p, r, s], w.out, [uv[0], uv[2], uv[3]]);
        } else {
            m.face([p, q, s], w.out, [uv[0], uv[1], uv[3]]);
            m.face([q, r, s], w.out, [uv[1], uv[2], uv[3]]);
        }
    }
    let wide = half * 0.16;
    window(b, w, [[-wide, wide], [eaves + 0.35, eaves + 1.5]], seed);
    let m = &mut b.wood;
    m.brush(TARRED);
    let ends = [w.at(0., ridge - 0.55, -0.6), w.at(0., ridge - 0.5, 1.25)];
    beam(m, ends, [0.1, 0.12], Vec3::Y, seed + 5);
    for side in [-1_f32, 1.] {
        let u = side * half * 0.4;
        beam(
            m,
            [w.at(u, eaves, 0.), w.at(u, top(u), 0.)],
            [0.08, 0.05],
            w.out,
            seed + 6,
        );
        // The board along the edge of the roof.
        let ends = [
            w.at(side * (half + 0.34), top(half + 0.34), 0.42),
            w.at(0., ridge + 0.02, 0.42),
        ];
        beam(m, ends, [0.1, 0.025], w.out, seed + 7);
    }
    // The tiles on them are those of the house ([`tiled`]).
    for slope in pitches(w, half, [eaves, ridge], seed) {
        sheathed(&mut b.wood, SHINGLES, &slope);
    }
    let hook = w.at(0., ridge - 0.62, 1.1);
    pulley(b, hook - Vec3::Y * 0.3, w.along);
    let m = &mut b.plain;
    rope(m, [hook - Vec3::Y * 0.4, hook - Vec3::Y * 4.6], 0., 0.016);
    hank(m, hook - Vec3::Y * 4.5, w.along, 0.16, seed + 19);
}

/// The tiles over a loft, of the colour of those on its warehouse. Heights are over the floor of that.
pub(super) fn tiled(m: &mut Carving, i: usize, colour: [f32; 3]) {
    /// They lie so far over the middle of the boards, and those are so thick below it.
    const OVER: f32 = 0.035;
    const UNDER: f32 = 0.06;
    let spec = &LOFTS[i];
    let wall = spec.wall();
    let w = &Wall::new(wall.at(0., 0., spec.reach), wall.out);
    let [_, _, eaves, ridge] = spec.y;
    let slopes = pitches(w, spec.half, [eaves, ridge], grain(i) + GABLE);
    // As the boards are cut, so that none comes through.
    let (along, up) = (|| split([0., 1.], 0.12), || split([0., 1.], 0.2));
    for slope in &slopes {
        let out = upwards(slope);
        let long = slope.eaves[0].distance(slope.eaves[1]);
        let tall = slope.eaves[0].distance(slope.ridge[0]);
        // The lower edge of a tile is further down in the picture.
        let picture = |s: f32, t: f32| vec2(s * long, -t * tall);
        for [s, z] in along() {
            for [t, u] in up() {
                let places = [(s, t), (z, t), (z, u), (s, u)];
                m.brush(colour);
                m.face(
                    places.map(|(s, t)| slope.at(s, t) + out * OVER),
                    out,
                    places.map(|(s, t)| picture(s, t)),
                );
            }
        }
        // One sees how thick they are along the eaves and over the gable.
        let mut edge = |[a, b]: [(f32, f32); 2], way: Vec3| {
            let [p, q] = [a, b].map(|(s, t)| slope.at(s, t));
            let points = [
                p + out * OVER,
                q + out * OVER,
                q - out * UNDER,
                p - out * UNDER,
            ];
            let [a, b] = [a, b].map(|(s, t)| picture(s, t));
            m.brush(colour.map(|c| c * 0.6));
            m.face(points, way, [a, b, b, a]);
        };
        for [s, z] in along() {
            edge(
                [(s, 0.), (z, 0.)],
                (slope.eaves[0] - slope.ridge[0]).normalize(),
            );
        }
        for [t, u] in up() {
            edge([(0., t), (0., u)], w.out);
        }
    }
    // The round tiles along the ridge, over the higher of its two sides.
    let steep = (ridge - eaves) / (spec.half + 0.05);
    let crest = |s: f32| {
        let [a, b] = [0, 1].map(|k| slopes[k].at(s, 1.));
        a.with_y(a.y.max(b.y))
    };
    let round = |at: Vec3| {
        let low = Vec3::Y * (0.08 - 0.15 * steep);
        [
            at + Vec3::Y * 0.10,
            at + w.along * 0.15 + low,
            at - w.along * 0.15 + low,
        ]
    };
    m.brush(colour.map(|c| c * 0.92));
    for [s, z] in along() {
        let (from, to) = (round(crest(s)), round(crest(z)));
        for side in [1, 2] {
            let way = (from[side] - from[0]).cross(to[0] - from[0]).normalize();
            let way = if way.y < 0. { -way } else { way };
            let wide = from[0].distance(from[side]);
            let long = from[0].distance(to[0]);
            m.face(
                [from[0], to[0], to[side], from[side]],
                way,
                [
                    vec2(0., 0.),
                    vec2(long, 0.),
                    vec2(long, wide),
                    vec2(0., wide),
                ],
            );
        }
    }
    m.brush(colour.map(|c| c * 0.6));
    m.face(
        round(crest(0.)),
        w.out,
        [Vec2::ZERO, Vec2::X * 0.1, Vec2::Y * 0.1],
    );
}

/// What there is on a long wall besides its few windows: two leaves of old boards before a
/// hatch, with a sill and iron on them. `u` and `y` are its middle and its foot.
fn hatch(b: &mut Works, w: &Wall, [u, y]: Span, [wide, tall]: Span, seed: usize) {
    let half = wide / 2.;
    let face = &Wall::new(w.at(u, y, 0.15), w.out);
    for (i, side) in [-1_f32, 1.].into_iter().enumerate() {
        let leaf = beside(0., side, [0.01, half]);
        let m = &mut b.wood;
        m.brush(GREY.map(|c| c * (0.52 + 0.1 * chance(seed, i))));
        boarded(m, face, [leaf, [0., tall]], 0., WHOLE, seed + 3 + i);
        m.brush(TARRED);
        let jamb = side * (half + 0.05);
        beam(
            m,
            [face.at(jamb, -0.05, 0.), face.at(jamb, tall, 0.)],
            [0.07, 0.08],
            w.out,
            seed,
        );
        let m = &mut b.iron;
        m.brush([1., 1., 1.]);
        for share in [0.18, 0.82] {
            let y = tall * share;
            let ends = [
                face.at(side * half, y, 0.025),
                face.at(side * 0.12, y, 0.025),
            ];
            beam(m, ends, [0.028, 0.008], w.out, 1);
        }
    }
    let m = &mut b.wood;
    m.brush(TARRED);
    for (y, more) in [(-0.07, 0.2), (tall + 0.06, 0.16)] {
        let ends = [
            face.at(-half - more, y, 0.03),
            face.at(half + more, y, 0.03),
        ];
        beam(m, ends, [0.075, 0.1], w.out, seed + 7);
    }
}

/// Long braces across the plain fields of a wall, two and two towards one another.
fn braced(m: &mut Carving, w: &Wall, [u, y]: [Span; 2], seed: usize) {
    m.brush(TARRED);
    let middle = (u[0] + u[1]) / 2.;
    for (i, from) in u.into_iter().enumerate() {
        let near = from + (middle - from) * 0.12;
        let ends = [
            w.at(near, y[1], 0.14),
            w.at(from + (middle - from) * 0.8, y[0], 0.14),
        ];
        beam(m, ends, [0.09, 0.05], w.out, seed + i);
    }
}

/// Hatches and braces on the wall of a house whose floor is at `floor`: the middle and the foot
/// of each hatch with its size, and the field of each pair of braces.
fn dressed_wall(
    b: &mut Works,
    w: &Wall,
    floor: f32,
    hatches: &[[f32; 4]],
    braces: &[[f32; 4]],
    seed: usize,
) {
    let w = &Wall::new(w.at(0., floor, 0.), w.out);
    for (i, [u, y, wide, tall]) in hatches.iter().copied().enumerate() {
        hatch(b, w, [u, y], [wide, tall], seed + 10 * i);
    }
    for (i, [from, low, to, high]) in braces.iter().copied().enumerate() {
        braced(
            &mut b.wood,
            w,
            [[from, to], [low, high]],
            seed + 200 + 3 * i,
        );
    }
}

/// The three warehouses round the yard. Heights are over the floor of the first.
pub(super) fn warehouses(b: &mut Works, floors: Floors) {
    let [_, out] = ways();
    // Along the first a place is `-s`.
    let first = &Wall::new(at(0., 0., 0.), out);
    let hatches = [
        [-14.6, DECK_Y + 0.02, 1.5, 1.93],
        [-18.4, 7.15, 1.1, 1.5],
        [-28.9, 7.15, 1.1, 1.5],
        [-18.2, 0.02, 1.9, 2.45],
        [-31.0, 0.02, 1.7, 2.35],
        [-47.6, 7.15, 1.1, 1.5],
    ];
    let braces = [
        [-27.4, 6.5, -24.6, 9.6],
        [-32.6, 3.4, -29.4, 6.2],
        [-17., 6.5, -13.4, 9.6],
        [-42., 6.5, -39., 9.6],
        [-52., 6.5, -49.2, 9.6],
    ];
    dressed_wall(b, first, 0., &hatches, &braces, 601);
    // The fourth, from its corner by the first. A place on it goes the other way.
    let fourth = &Wall::new(vec3(-291.728, 0., -263.171), LOFTS[0].wall().out);
    let floor = floors.fourth - floors.first;
    let hatches = [
        [-19.7, 3.6, 1.2, 1.7],
        [-29.4, 3.6, 1.2, 1.7],
        [-30.2, 6.9, 1.0, 1.4],
        [-23.6, 0.65, 1.8, 1.8],
    ];
    let braces = [
        [-21.6, 6.4, -17.8, 9.6],
        [-25., 3.3, -21.6, 6.1],
        [-32.4, 6.4, -31., 9.6],
        [-32.6, 3.3, -30.6, 6.1],
    ];
    dressed_wall(b, fourth, floor, &hatches, &braces, 701);
    // The second looks down the yard, from its corner by the gatehouse.
    let second = &Wall::new(vec3(-271.8, 0., -305.408), vec3(-0.0349, 0., 0.99939));
    let floor = floors.second - floors.first;
    let hatches = [
        [4.2, 3.7, 1.4, 1.9],
        [3.6, 0.05, 1.8, 2.4],
        [6.2, 6.9, 1.0, 1.4],
    ];
    let braces = [[0.6, 6.4, 3.4, 9.6], [5.6, 3.3, 7.6, 6.1]];
    dressed_wall(b, second, floor, &hatches, &braces, 801);
}
