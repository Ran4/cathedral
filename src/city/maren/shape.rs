//! What the houses of Saint Maren's are made of: steep roofs on low walls, narrow pointed
//! lights, buttresses, and roofs that stand on posts. The stones are cut with the tools of
//! the Ilvane.

use crate::city::{cathedral::carve::*, ilvane::stone::*};
use bevy::{math::vec2, prelude::*};

/// Metres of surface in one picture. The church is of larger stones than the Ilvane, so the
/// same picture lies half as large again on its walls.
const WALL_M: f32 = 8.1;
const TILE_M: f32 = 2.4;
const TURF_M: f32 = 3.;

pub(super) const STONE: [f32; 3] = [1., 0.985, 0.95];
/// Tiles gone brown with moss and soot.
pub(super) const TILES: [f32; 3] = [0.60, 0.90, 1.02];
pub(super) const SLATES: [f32; 3] = [1.25, 1.18, 1.02];
pub(super) const OAK: [f32; 3] = [0.95, 0.98, 1.02];

/// How thick a gable is, and how far it stands up over the roof behind it.
const THICK: f32 = 0.72;
const COPING: f32 = 0.32;
/// How far the roofs reach out over the walls.
const OVERHANG: f32 = 0.32;
/// The tiles lie this much over the line from the eaves to the ridge.
const LAID: f32 = 0.13;
/// The glass sits this deep, and the edge of the wall round it is cut away by this much.
const GLASS_D: f32 = -0.36;
const CHAMFER: f32 = 0.09;
const LEAF_D: f32 = -0.40;

/// Everything under the chisel, one batch to a material.
pub(super) struct Batches {
    /// Whole walls. It goes to the same stone as `stone`, on a larger scale.
    pub(super) wall: Carving,
    /// Single stones: arches, corners, copings and graves.
    pub(super) stone: Carving,
    pub(super) rubble: Carving,
    pub(super) wood: Carving,
    pub(super) tile: Carving,
    pub(super) slate: Carving,
    pub(super) iron: Carving,
    pub(super) glass: Carving,
    pub(super) turf: Carving,
    /// Blades of grass, chalk and straw, which have a colour and no picture.
    pub(super) plain: Carving,
}

impl Batches {
    pub(super) fn new() -> Self {
        Self {
            wall: Carving::new(WALL_M),
            stone: Carving::new(ASHLAR_M),
            rubble: Carving::new(RUBBLE_M),
            wood: Carving::new(TIMBER_M),
            tile: Carving::new(TILE_M),
            slate: Carving::new(SLATE_M),
            iron: Carving::new(1.),
            glass: Carving::new(1.),
            turf: Carving::new(TURF_M),
            plain: Carving::new(1.),
        }
    }
}

/// One arm of the church: two low walls under a steep roof, with a gable at its free end.
#[derive(Clone, Copy)]
pub(super) struct Hall {
    /// The gable seen from outside, with `u` = 0 below its tip.
    pub(super) front: Wall,
    pub(super) half: f32,
    pub(super) eaves: f32,
    pub(super) ridge: f32,
    /// From the gable to where the roof runs into another.
    pub(super) long: f32,
}

impl Hall {
    /// The height of the roof over a place on the gable.
    pub(super) fn roof(&self, u: f32) -> f32 {
        self.ridge - (self.ridge - self.eaves) / self.half * u.abs()
    }

    /// The wall to the right (1) or to the left (-1) of the gable. A place on it is `side`
    /// times its distance from the gable.
    pub(super) fn flank(&self, side: f32) -> Wall {
        let foot = self.front.at(side * self.half, 0., 0.);
        Wall::new(foot, self.front.along * side)
    }
}

/// A wall in strips side by side, each with one hole at the most.
pub(super) fn strips(
    m: &mut Carving,
    w: &Wall,
    foot: f32,
    parts: &[(Span, Hole)],
    top: impl Fn(f32) -> f32,
) {
    for (u, hole) in parts {
        walled(m, w, [*u, [foot, foot], [1.1, 1.]], 0., hole, &top);
    }
}

/// The hole that a light or a door needs in its wall.
pub(super) fn cut(arch: &Arch, sill: f32) -> Hole {
    below(&arch.curve(CHAMFER, 7), sill)
}

pub(super) fn doorway(arch: &Arch, foot: f32) -> Hole {
    below(&arch.curve(0.4, 7), foot)
}

/// A narrow light: the edge cut away, a frame of single stones, the sill and dark glass.
pub(super) fn light(b: &mut Batches, w: &Wall, arch: &Arch, sill: f32, seed: usize) {
    let m = &mut b.stone;
    m.brush([0.96, 0.95, 0.92]);
    let first = m.mesh.positions.len();
    let path = stilted(&arch.curve(0., 7), sill);
    let edge = [vec2(0., GLASS_D), vec2(0., -0.12), vec2(CHAMFER, 0.)];
    sweep(m, w, &path, &edge);
    let wide = arch.half + CHAMFER;
    let u = [arch.u - wide, arch.u + wide];
    slope(m, w, u, [sill - 0.02, sill + 0.2], [GLASS_D, 0.05], GLASS_D);
    shade(m, w, first, |p| {
        0.5 + 0.5 * (1. - p.z / GLASS_D).clamp(0., 1.)
    });
    m.brush([1.02, 1.01, 0.98]);
    let round = stilted(&arch.curve(CHAMFER, 7), sill);
    voussoirs(m, w, &round, 0.25, [-0.05, 0.012], 0.34, seed);
    let ledge = [u[0] - 0.24, u[1] + 0.24];
    stone(m, w, ledge, [sill - 0.21, sill - 0.02], [-0.1, 0.07], seed);
    b.glass.brush([1., 1., 1.]);
    fill(&mut b.glass, w, &arch.curve(0., 7), sill, GLASS_D);
    // The irons that hold the panes.
    b.iron.brush([1., 1., 1.]);
    let d = [GLASS_D, GLASS_D + 0.025];
    let top = arch.spring + arch.rise;
    let n = ((top - sill) / 0.42) as usize;
    for i in 1..n {
        let y = sill + 0.42 * i as f32;
        let half = if y > arch.spring {
            arch.half * ((top - y) / arch.rise).sqrt()
        } else {
            arch.half
        };
        let ends = [vec2(arch.u - half, y), vec2(arch.u + half, y)];
        bar(&mut b.iron, w, ends[0], ends[1], 0.016, d);
    }
    let ends = [vec2(arch.u, sill), vec2(arch.u, top)];
    bar(&mut b.iron, w, ends[0], ends[1], 0.014, d);
}

/// A pointed door of old planks, shut, in two orders of mouldings.
pub(super) fn door(b: &mut Batches, w: &Wall, arch: &Arch, foot: f32, seed: usize) {
    let m = &mut b.stone;
    m.brush([0.95, 0.94, 0.91]);
    let first = m.mesh.positions.len();
    let path = stilted(&arch.curve(0., 7), foot);
    sweep(m, w, &path, &orders(2, 0.2, [LEAF_D, 0.]));
    shade(m, w, first, |p| {
        0.55 + 0.45 * (1. - p.z / LEAF_D).clamp(0., 1.)
    });
    let hood = arch.curve(0.42, 7);
    let profile = [
        vec2(0., 0.),
        vec2(0.02, 0.1),
        vec2(0.11, 0.07),
        vec2(0.14, 0.),
    ];
    sweep(m, w, &hood, &profile);
    // A step worn hollow by six hundred years of coffins.
    let u = [arch.u - arch.half - 0.3, arch.u + arch.half + 0.3];
    stone(m, w, u, [foot - 0.3, foot + 0.09], [LEAF_D, 0.12], seed);
    const PLANKS: usize = 6;
    let wide = 2. * arch.half / PLANKS as f32;
    for i in 0..PLANKS {
        let x = arch.u - arch.half + wide * i as f32;
        let m = &mut b.wood;
        m.brush([0.62, 0.64, 0.66].map(|c| c * (1. + 0.16 * chance(seed, i))));
        m.shift = vec2(0.13 * i as f32, 0.29 * i as f32);
        let points = [
            vec2(x + 0.006, foot),
            vec2(x + wide - 0.006, foot),
            vec2(x + wide - 0.006, crown(arch, x + wide - 0.006)),
            vec2(x + 0.006, crown(arch, x + 0.006)),
        ];
        m.flat(w, points, LEAF_D + 0.012 * (i % 2) as f32);
        m.shift = Vec2::ZERO;
    }
    b.iron.brush([1., 1., 1.]);
    for y in [0.45, 1.15, 1.85] {
        let ends = [
            vec2(arch.u - arch.half + 0.04, foot + y),
            vec2(arch.u + arch.half - 0.22, foot + y),
        ];
        let d = [LEAF_D + 0.01, LEAF_D + 0.035];
        bar(&mut b.iron, w, ends[0], ends[1], 0.035, d);
    }
}

/// A buttress in two stages, `out` metres deep at the foot.
pub(super) fn buttress(b: &mut Batches, w: &Wall, [u, y]: [Span; 2], out: f32, seed: usize) {
    let [foot, top] = y;
    let step = top * 0.52;
    let thin = out * 0.55;
    let m = &mut b.wall;
    m.brush(STONE);
    m.shift = vec2(0.17 * seed as f32, 0.23 * seed as f32);
    let first = m.mesh.positions.len();
    panel(m, w, u, [foot, step], out, 0.8);
    panel(m, w, u, [step + 0.5, top], thin, 0.8);
    for (x, side) in [(u[0], -1.), (u[1], 1.)] {
        cheek(m, w, x, [foot, step], [0., out], side);
        cheek(m, w, x, [step + 0.5, top], [0., thin], side);
    }
    shade(m, w, first, |p| {
        0.78 + 0.22 * ((p.y + 0.2) / 1.5).clamp(0., 1.)
    });
    m.shift = Vec2::ZERO;
    let m = &mut b.stone;
    m.brush([0.97, 0.96, 0.92]);
    // Set-offs of large slabs, a little proud of the stage below.
    let lip = [u[0] - 0.03, u[1] + 0.03];
    slope(m, w, lip, [step, step + 0.5], [thin, out + 0.04], 0.);
    slope(m, w, lip, [top, top + 0.75], [0., thin + 0.04], 0.);
    // Corner stones, here and there.
    let mut y = foot + 0.75;
    let mut i = 0;
    while y < step - 0.3 {
        let high = 0.36 + 0.07 * chance(seed + 40, i);
        if chance(seed + 41, i) > -0.35 {
            let long = if i % 2 == 0 { 0.5 } else { 0.32 };
            let x = if chance(seed + 42, i) > 0. {
                [u[0] - 0.012, u[0] + long]
            } else {
                [u[1] - long, u[1] + 0.012]
            };
            let d = [out - 0.3, out + 0.012];
            stone(m, w, x, [y, y + high - 0.01], d, seed * 9 + i);
        }
        y += high;
        i += 1;
    }
}

/// Long and short stones up a corner. Of each of the two walls: where on it the corner is,
/// and which way the wall goes on from there.
pub(super) fn quoins(
    m: &mut Carving,
    corner: [(Wall, f32, f32); 2],
    [foot, top]: Span,
    seed: usize,
) {
    m.brush([1.03, 1.02, 0.99]);
    let mut y = foot;
    let mut i = 0;
    while y < top - 0.2 {
        let high = (0.36 + 0.08 * chance(seed, i)).min(top - y);
        for (k, (w, at, way)) in corner.iter().enumerate() {
            let long = if (i + k) % 2 == 0 { 0.74 } else { 0.38 };
            let long = long + 0.07 * chance(seed + 1, i + k);
            // The end of one lies a little behind the face of the other.
            let u = beside(*at, *way, [-0.004, long]);
            stone(
                m,
                w,
                u,
                [y + 0.004, y + high - 0.004],
                [-0.2, 0.012],
                seed + i,
            );
        }
        y += high;
        i += 1;
    }
}

/// A gable that stands up over its roof, with a coping of worn slabs. `parts` are its strips
/// from left to right.
pub(super) fn gable(b: &mut Batches, hall: &Hall, foot: f32, parts: &[(Span, Hole)], seed: usize) {
    let w = &hall.front;
    let half = hall.half;
    let top = |u: f32| hall.roof(u) + COPING;
    let m = &mut b.wall;
    m.brush(STONE);
    m.shift = vec2(0.19 * seed as f32, 0.37 * seed as f32);
    strips(m, w, foot, parts, top);
    // The other side of it, from the roof up.
    let back = Wall::new(w.at(0., 0., -THICK), -w.out);
    for u in [[-half, 0.], [0., half]] {
        let low = [hall.eaves - 0.4; 2];
        walled(m, &back, [u, low, [2.4, 3.]], 0., &[], top);
    }
    m.shift = Vec2::ZERO;
    let m = &mut b.stone;
    m.brush([0.93, 0.92, 0.88]);
    let line = |s: f32, side: f32| vec2(side * s, hall.roof(s) + COPING);
    for side in [-1., 1.] {
        let (a, z) = (line(0.02, side), line(half + 0.2, side));
        let n = (a.distance(z) / 0.8) as usize;
        for i in 0..n {
            let (p, q) = (
                a.lerp(z, (i as f32 + 0.008) / n as f32),
                a.lerp(z, (i as f32 + 0.992) / n as f32),
            );
            let up = vec2(0., 0.17 + 0.025 * chance(seed + 58, i));
            let out = 0.09 + 0.015 * chance(seed + 59, i);
            dressed(m, w, [p, q, q + up, p + up], [-THICK - 0.09, out], seed + i);
        }
        // The stone that keeps the coping from sliding down.
        let u = beside(0., side, [half - 0.5, half + 0.36]);
        let y = [hall.eaves - 0.42, hall.eaves + 0.12];
        stone(m, w, u, y, [-THICK - 0.04, 0.05], seed + 3);
        let u = beside(0., side, [half - 0.1, half + 0.18]);
        let y = [hall.eaves - 0.72, hall.eaves - 0.43];
        stone(m, w, u, y, [-THICK, 0.02], seed + 5);
    }
    // What the storms have left of the cross on the tip.
    let tip = hall.ridge + COPING;
    let d = [-THICK - 0.06, 0.12];
    stone(m, w, [-0.3, 0.3], [tip - 0.05, tip + 0.3], d, seed + 7);
    let d = [-THICK * 0.8, -0.1];
    stone(m, w, [-0.17, 0.17], [tip + 0.3, tip + 0.62], d, seed + 8);
    let mut arms = [-0.27, 0.27];
    if seed % 2 == 1 {
        arms[1] = 0.15;
    }
    stone(m, w, arms, [tip + 0.62, tip + 0.82], d, seed + 9);
}

/// Both sides of a roof of tiles or of slates, from `run[0]` to `run[1]` behind the gable. It
/// has sunk in the middle by `sag`.
pub(super) fn roofed(b: &mut Batches, hall: &Hall, run: Span, sag: f32, slates: bool, seed: usize) {
    let w = &hall.front;
    let over = hall.half + OVERHANG;
    let sides = [-1_f32, 1.].map(|side| Slope {
        eaves: run.map(|s| w.at(side * over, hall.roof(over) + LAID, -s)),
        ridge: run.map(|s| w.at(0., hall.ridge + LAID, -s)),
        sag,
        seed: if side > 0. { seed } else { seed + 5 },
    });
    let long = run[1] - run[0];
    for (slope, side) in sides.iter().zip([-1_f32, 1.]) {
        let out = w.along * side;
        let m = if slates { &mut b.slate } else { &mut b.tile };
        m.brush(if slates { SLATES } else { TILES });
        slope.lay(m);
        slope.gaps(m, (long / 7.) as usize);
        eaves(m, slope, out, [0.075, 0.42]);
        // The feet of the rafters, and boards between them.
        let m = &mut b.wood;
        m.brush(OAK);
        let wall = hall.half - 0.03;
        let under = |u: f32, s: f32| w.at(side * u, hall.roof(u) + LAID - 0.14, -s);
        let n = (long / 0.9) as usize;
        for i in 0..n {
            let s = run[0] + (i as f32 + 0.5) * long / n as f32;
            let ends = [under(wall, s), under(over - 0.04, s)];
            beam(m, ends, [0.055, 0.06], Vec3::Y, seed + i);
        }
        m.brush([0.45, 0.46, 0.48]);
        for [s, t] in split(run, 3.) {
            let lift = Vec3::Y * 0.065;
            let points = [
                under(wall, s) + lift,
                under(wall, t) + lift,
                under(over, t) + lift,
                under(over, s) + lift,
            ];
            let uv = [vec2(0., s), vec2(0., t), vec2(0.35, t), vec2(0.35, s)];
            m.face(points, Vec3::NEG_Y, uv);
        }
    }
    let m = if slates { &mut b.slate } else { &mut b.tile };
    let colour = if slates {
        [1., 0.96, 0.88]
    } else {
        [0.56, 0.78, 0.88]
    };
    saddle(m, &sides, w.along, long, colour);
}

/// The thick lower edge of a roof: it is `thick`, and as bright as `light` of what lies on it.
fn eaves(m: &mut Carving, slope: &Slope, out: Vec3, [thick, light]: Span) {
    let long = slope.eaves[0].distance(slope.eaves[1]);
    let brush = m.mesh.brush;
    m.mesh.brush = brush.map(|c| c * light);
    let n = (long / 0.85).ceil() as usize;
    for i in 0..n {
        let [s, t] = [i, i + 1].map(|i| i as f32 / n as f32);
        let (a, z) = (slope.at(s, 0.), slope.at(t, 0.));
        let down = Vec3::Y * thick;
        let uv = [
            vec2(s * long, 0.),
            vec2(t * long, 0.),
            vec2(t * long, thick),
            vec2(s * long, thick),
        ];
        m.face([a, z, z - down, a - down], out, uv);
    }
    m.mesh.brush = brush;
}

/// Half-round tiles along the ridge between two slopes, which run the same way.
fn saddle(m: &mut Carving, sides: &[Slope; 2], along: Vec3, long: f32, colour: [f32; 3]) {
    let n = (long / 0.62).ceil() as usize;
    let top = |i: usize| {
        let s = i as f32 / n as f32;
        (sides[0].at(s, 1.) + sides[1].at(s, 1.)) / 2.
    };
    for i in 0..n {
        let lift = 0.075 + 0.012 * chance(n, i);
        m.brush(colour.map(|c| c * (1. + 0.14 * chance(n + 3, i))));
        let (a, z) = (top(i) + Vec3::Y * lift, top(i + 1) + Vec3::Y * lift);
        for side in [-1_f32, 1.] {
            let mid = along * (side * 0.1) - Vec3::Y * 0.03;
            let foot = along * (side * 0.17) - Vec3::Y * 0.19;
            let uv = |v: f32| {
                [
                    vec2(0.1, v),
                    vec2(0.4, v),
                    vec2(0.4, v + 0.1),
                    vec2(0.1, v + 0.1),
                ]
            };
            let normal = Vec3::Y + along * side * 0.35;
            m.face([a, z, z + mid, a + mid], normal, uv(0.05));
            let normal = Vec3::Y * 0.5 + along * side;
            m.face([a + mid, z + mid, z + foot, a + foot], normal, uv(0.15));
        }
    }
}

/// A roof of slates on oak posts. `front` is its gable, with `u` = 0 in the middle; it goes
/// back by `deep`. Each post has its place along and out from the gable, and its foot.
pub(super) fn hood(
    b: &mut Batches,
    front: &Wall,
    [half, deep]: Span,
    [low, ridge]: Span,
    posts: &[[f32; 3]],
    seed: usize,
) {
    let w = front;
    let m = &mut b.wood;
    m.brush(OAK);
    for (i, [u, d, foot]) in posts.iter().enumerate() {
        beam(
            m,
            [w.at(*u, foot - 0.25, *d), w.at(*u, low, *d)],
            [0.125, 0.125],
            w.out,
            seed + i,
        );
        // Knees from the post to the plate and to the tie.
        let inward = -u.signum();
        let knees = [
            [
                w.at(*u, low - 0.8, *d),
                w.at(u + inward * 0.72, low + 0.02, *d),
            ],
            [w.at(*u, low - 0.8, *d), w.at(*u, low + 0.02, d + 0.62)],
            [w.at(*u, low - 0.8, *d), w.at(*u, low + 0.02, d - 0.62)],
        ];
        for (k, knee) in knees.into_iter().enumerate() {
            let face = if k == 0 { w.out } else { w.along };
            beam(m, knee, [0.075, 0.06], face, seed + i + k);
        }
    }
    let ends = [0.42, -deep - 0.3];
    for (i, side) in [-1_f32, 1.].into_iter().enumerate() {
        let plate = ends.map(|d| w.at(side * half, low + 0.08, d));
        beam(m, plate, [0.12, 0.11], w.along, seed + 11 + i);
    }
    // A truss at each end, and one between.
    let line = |u: f32| ridge - (ridge - low - 0.16) / (half + 0.1) * u.abs();
    for (i, d) in [0.2, -deep / 2., -deep - 0.1].into_iter().enumerate() {
        let at = |u: f32, y: f32| w.at(u, y, d);
        let tie = [at(-half - 0.42, low + 0.26), at(half + 0.42, low + 0.26)];
        beam(m, tie, [0.12, 0.09], w.out, seed + 21 + i);
        beam(
            m,
            [at(0., low + 0.3), at(0., ridge - 0.1)],
            [0.09, 0.08],
            w.out,
            seed + 24 + i,
        );
        for side in [-1_f32, 1.] {
            let foot = side * (half + 0.34);
            let rafter = [at(foot, line(foot) - 0.1), at(0., ridge - 0.1)];
            beam(m, rafter, [0.085, 0.075], w.out, seed + 27 + i);
            let strut = side * half * 0.52;
            let brace = [at(0., low + 0.42), at(strut, line(strut) - 0.14)];
            beam(m, brace, [0.065, 0.055], w.out, seed + 30 + i);
        }
    }
    let run = [0.62, -deep - 0.45];
    let over = half + 0.62;
    let sides = [-1_f32, 1.].map(|side| Slope {
        eaves: run.map(|d| w.at(side * over, line(over) + 0.06, d)),
        ridge: run.map(|d| w.at(0., ridge + 0.06, d)),
        sag: 0.05,
        seed: if side > 0. { seed } else { seed + 5 },
    });
    for (slope, side) in sides.iter().zip([-1_f32, 1.]) {
        // Boards under the slates, dark from below.
        let m = &mut b.wood;
        m.brush([0.42, 0.43, 0.45]);
        let drop = Vec3::Y * 0.05;
        let points = [
            slope.eaves[0] - drop,
            slope.eaves[1] - drop,
            slope.ridge[1] - drop,
            slope.ridge[0] - drop,
        ];
        let tall = slope.eaves[0].distance(slope.ridge[0]);
        let long = run[0] - run[1];
        let uv = [
            vec2(0., 0.),
            vec2(0., long),
            vec2(tall, long),
            vec2(tall, 0.),
        ];
        m.face(points, Vec3::NEG_Y - w.along * side * 0.3, uv);
        // A board along the edge of the gable.
        m.brush([0.8, 0.82, 0.85]);
        let edge = [slope.eaves[0], slope.ridge[0]].map(|p| p - Vec3::Y * 0.1);
        beam(m, edge, [0.09, 0.025], w.out, seed + 40);
        let m = &mut b.slate;
        m.brush(SLATES);
        slope.lay(m);
        eaves(m, slope, w.along * side, [0.07, 0.5]);
    }
    saddle(
        &mut b.slate,
        &sides,
        w.along,
        run[0] - run[1],
        [1., 0.96, 0.88],
    );
}
