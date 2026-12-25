//! What the houses of Saint Maren's are made of: steep roofs on low walls, narrow pointed
//! lights, buttresses, and roofs that stand on posts. The stones are cut with the tools of
//! the Ilvane.

use crate::city::{
    cathedral::carve::*,
    ilvane::stone::{self, *},
};
use bevy::{math::vec2, prelude::*};

/// Metres of surface in one picture. The church is of larger stones than the Ilvane, so the
/// same picture lies half as large again on its walls.
const WALL_M: f32 = 8.1;
const TILE_M: f32 = 2.2;
const TURF_M: f32 = 3.;
const LIME_M: f32 = 4.;

pub(in crate::city) const STONE: [f32; 3] = [1., 0.985, 0.95];
/// The small stones and the mortar behind the blocks.
pub(in crate::city) const BED: [f32; 3] = [0.66, 0.645, 0.61];
/// Thin tiles gone grey and brown with moss and soot.
pub(in crate::city) const TILES: [f32; 3] = [1.32, 1.80, 2.25];
pub(in crate::city) const SLATES: [f32; 3] = [1.25, 1.18, 1.02];
pub(in crate::city) const OAK: [f32; 3] = [0.95, 0.98, 1.02];

/// How far the roofs reach out over the walls, and over a gable.
const OVERHANG: f32 = 0.32;
pub(in crate::city) const VERGE: f32 = 0.15;
/// The tiles lie this much over the line from the eaves to the ridge.
const LAID: f32 = 0.13;
/// The glass sits this deep, and the edge of the wall round it is cut away by this much.
const GLASS_D: f32 = -0.36;
const CHAMFER: f32 = 0.09;
const LEAF_D: f32 = -0.40;

/// Everything under the chisel, one batch to a material.
pub(in crate::city) struct Batches {
    /// Whole walls. It goes to the same stone as `stone`, on a larger scale.
    pub(in crate::city) wall: Carving,
    /// Single stones: arches, corners, copings and graves.
    pub(in crate::city) stone: Carving,
    /// The faces of the large blocks. The wall behind them throws the shadow.
    pub(in crate::city) blocks: Carving,
    /// The flags through the churchyard.
    pub(in crate::city) path: Carving,
    pub(in crate::city) rubble: Carving,
    /// What is left of the plaster.
    pub(in crate::city) lime: Carving,
    pub(in crate::city) wood: Carving,
    pub(in crate::city) tile: Carving,
    pub(in crate::city) slate: Carving,
    pub(in crate::city) iron: Carving,
    pub(in crate::city) glass: Carving,
    pub(in crate::city) turf: Carving,
    /// Blades of grass, chalk and straw, which have a colour and no picture.
    pub(in crate::city) plain: Carving,
}

impl Batches {
    pub(in crate::city) fn new() -> Self {
        Self {
            wall: Carving::new(WALL_M),
            stone: Carving::new(ASHLAR_M),
            blocks: Carving::new(ASHLAR_M),
            path: Carving::new(ASHLAR_M),
            rubble: Carving::new(RUBBLE_M),
            lime: Carving::new(LIME_M),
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
pub(in crate::city) struct Hall {
    /// The gable seen from outside, with `u` = 0 below its tip.
    pub(in crate::city) front: Wall,
    pub(in crate::city) half: f32,
    pub(in crate::city) eaves: f32,
    pub(in crate::city) ridge: f32,
    /// From the gable to where the roof runs into another.
    pub(in crate::city) long: f32,
    /// Which courses its blocks lie in.
    pub(in crate::city) rows: usize,
}

impl Hall {
    /// The height of the roof over a place on the gable.
    pub(in crate::city) fn roof(&self, u: f32) -> f32 {
        self.ridge - (self.ridge - self.eaves) / self.half * u.abs()
    }

    /// The wall to the right (1) or to the left (-1) of the gable. A place on it is `side`
    /// times its distance from the gable.
    pub(in crate::city) fn flank(&self, side: f32) -> Wall {
        let foot = self.front.at(side * self.half, 0., 0.);
        Wall::new(foot, self.front.along * side)
    }
}

/// A wall in strips side by side, each with one hole at the most.
pub(in crate::city) fn strips(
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
pub(in crate::city) fn cut(arch: &Arch, sill: f32) -> Hole {
    below(&arch.curve(CHAMFER, 7), sill)
}

pub(in crate::city) fn doorway(arch: &Arch, foot: f32) -> Hole {
    below(&arch.curve(0.4, 7), foot)
}

/// What the frame of a hole takes of the wall round it, as `laid` wants it.
pub(in crate::city) fn frame(hole: &Hole) -> [f32; 4] {
    let (first, last) = (hole[0], hole[hole.len() - 1]);
    let low = hole.iter().fold(99_f32, |low, h| low.min(h[1]));
    let high = hole.iter().fold(-99_f32, |high, h| high.max(h[2]));
    [first[0] - 0.29, low - 0.24, last[0] + 0.29, high + 0.29]
}

/// A narrow light: the edge cut away, a frame of single stones, the sill and dark glass.
pub(in crate::city) fn light(b: &mut Batches, w: &Wall, arch: &Arch, sill: f32, seed: usize) {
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
pub(in crate::city) fn door(b: &mut Batches, w: &Wall, arch: &Arch, foot: f32, seed: usize) {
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
    // It is dark between the planks.
    b.wood.brush([0.12, 0.12, 0.12]);
    fill(&mut b.wood, w, &arch.curve(0., 7), foot, LEAF_D - 0.02);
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

/// A buttress in two stages of large blocks, `out` metres deep at the foot, under slabs that
/// throw off the rain.
pub(in crate::city) fn buttress(
    b: &mut Batches,
    w: &Wall,
    [u, y]: [Span; 2],
    out: f32,
    seed: usize,
) {
    let [foot, top] = y;
    let step = foot + (top - foot) * 0.58;
    let thin = out * 0.5;
    for (stage, [low, high], d) in [(0, [foot, step], out), (1, [step + 0.42, top], thin)] {
        let front = Wall::new(w.at(0., 0., d), w.out);
        let left = Wall::new(w.at(u[0], 0., 0.), -w.along);
        let right = Wall::new(w.at(u[1], 0., 0.), w.along);
        // On its sides a place is counted from the wall, one way or the other.
        for (k, (side, span)) in [(front, u), (left, [0., d]), (right, [-d, 0.])]
            .into_iter()
            .enumerate()
        {
            b.wall.brush(BED);
            let first = b.wall.mesh.positions.len();
            panel(&mut b.wall, &side, span, [low, high], 0., 0.9);
            shade(&mut b.wall, &side, first, |p| {
                0.78 + 0.22 * ((p.y + 0.2) / 1.5).clamp(0., 1.)
            });
            // Higher up nobody sees more of it than its front.
            if stage == 1 && k > 0 {
                continue;
            }
            let m = &mut b.blocks;
            m.brush([0.97, 0.955, 0.92]);
            let how = Courses {
                size: 0.86,
                rows: seed + stage,
                seed: seed * 5 + k + 3 * stage,
            };
            laid(m, &side, [span, [low, high]], &[], |_| 99., how);
        }
    }
    let m = &mut b.stone;
    m.brush([0.90, 0.89, 0.84]);
    let lip = [u[0] - 0.05, u[1] + 0.05];
    slope(m, w, lip, [step, step + 0.42], [thin, out + 0.06], 0.);
    slope(m, w, lip, [top, top + 0.62], [0., thin + 0.06], 0.);
    for (y, d) in [(step, out + 0.06), (top, thin + 0.06)] {
        shelf(m, w, lip, y, [0., d], -1.);
    }
}

/// How the blocks of a wall are laid. Two walls with the same `rows` have their courses at the
/// same heights, so that the blocks go round the corner between them.
#[derive(Clone, Copy)]
pub(in crate::city) struct Courses {
    /// How large the blocks are beside the ordinary ones, of 0.4 by 0.75 m.
    pub(in crate::city) size: f32,
    pub(in crate::city) rows: usize,
    pub(in crate::city) seed: usize,
}

/// Large old blocks in rough courses on the face of a wall, below `line` and clear of the
/// `gaps` [u0, y0, u1, y1]. No two are alike: the weather has worn their edges round, and a
/// few have gone, so that the small stones behind show.
pub(in crate::city) fn laid(
    m: &mut Carving,
    w: &Wall,
    [u, y]: [Span; 2],
    gaps: &[[f32; 4]],
    line: impl Fn(f32) -> f32,
    how: Courses,
) {
    let Courses { size, rows, seed } = how;
    let brush = m.mesh.brush;
    let shift = m.shift;
    m.shift = Vec2::ZERO;
    let mut low = y[0];
    let mut row = 0;
    while low < y[1] - 0.12 {
        let high = low + size * (0.40 + 0.12 * chance(rows, row));
        let mut a = u[0];
        let mut i = 0;
        while a < u[1] - 0.04 {
            let k = seed + row * 13 + i;
            let mut z = a + size * (0.76 + 0.36 * chance(seed + row * 7, i));
            if u[1] - z < 0.34 * size {
                z = u[1];
            }
            let free = gaps
                .iter()
                .all(|g| z <= g[0] || a >= g[2] || high <= g[1] || low >= g[3]);
            let under = high < line(a).min(line(z)) - 0.02 && high < y[1] + 0.02;
            if free && under && chance(k, 11) > -0.88 {
                let tone = 1. + 0.17 * chance(k, 5);
                let warm = 0.07 * chance(k, 7);
                m.mesh.brush = [
                    brush[0] * tone * (1. + warm),
                    brush[1] * tone,
                    brush[2] * tone * (1. - 1.6 * warm),
                    1.,
                ];
                // Not every stone fills its course.
                let short = 0.05 * size * chance(k, 13).max(0.);
                boss(m, w, [[a, z], [low, high - short]], k);
            }
            a = z;
            i += 1;
        }
        low = high;
        row += 1;
    }
    m.shift = shift;
    m.mesh.brush = brush;
}

/// One such block: a face that stands out by a finger or two, and edges that fall away to
/// the joints.
pub(in crate::city) fn boss(m: &mut Carving, w: &Wall, [u, y]: [Span; 2], seed: usize) {
    let corners = [
        vec2(u[0], y[0]),
        vec2(u[1], y[0]),
        vec2(u[1], y[1]),
        vec2(u[0], y[1]),
    ];
    let middle = (corners[0] + corners[2]) / 2.;
    let (bed, even) = stone::block(seed);
    let picture = |p: Vec2| bed + (p - middle) * vec2(0.62, -0.62);
    let brush = m.mesh.brush;
    m.mesh.brush = brush.map(|c| c * even);
    let inward = |i: usize| (middle - corners[i]).signum();
    let foot = [0_usize, 1, 2, 3].map(|i| {
        let askew = vec2(
            0.013 + 0.012 * chance(seed + 4, i),
            0.011 + 0.010 * chance(seed + 5, i),
        );
        corners[i] + inward(i) * askew
    });
    let face = [0_usize, 1, 2, 3].map(|i| {
        let worn = vec2(
            0.040 + 0.028 * chance(seed + 1, i),
            0.036 + 0.024 * chance(seed + 2, i),
        );
        foot[i] + inward(i) * worn
    });
    let out = 0.024 + 0.014 * chance(seed + 3, 1);
    m.face(face.map(|p| w.at(p.x, p.y, out)), w.out, face.map(&picture));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let (a, z) = (foot[i], foot[j]);
        let mut side = (z - a).perp().normalize_or_zero();
        if side.dot(a - middle) < 0. {
            side = -side;
        }
        let normal = w.out * 1.2 + w.along * side.x + w.up * side.y;
        let points = [
            w.at(face[i].x, face[i].y, out),
            w.at(face[j].x, face[j].y, out),
            w.at(z.x, z.y, 0.002),
            w.at(a.x, a.y, 0.002),
        ];
        let uv = [face[i], face[j], z, a].map(&picture);
        m.face(points, normal, uv);
    }
    m.mesh.brush = brush;
}

/// A gable from the ground to the tiles. `parts` are its strips from left to right, and `more`
/// is what else has to be clear of blocks.
pub(in crate::city) fn gable(
    b: &mut Batches,
    hall: &Hall,
    foot: f32,
    parts: &[(Span, Hole)],
    more: &[[f32; 4]],
    seed: usize,
) {
    let w = &hall.front;
    let half = hall.half;
    let top = |u: f32| hall.roof(u) + LAID - 0.03;
    let m = &mut b.wall;
    m.brush(BED);
    m.shift = vec2(0.19 * seed as f32, 0.37 * seed as f32);
    strips(m, w, foot, parts, top);
    let holes = parts.iter().filter(|part| !part.1.is_empty());
    let mut gaps: Vec<[f32; 4]> = holes.map(|part| frame(&part.1)).collect();
    gaps.extend_from_slice(more);
    b.blocks.brush(STONE);
    let mut how = Courses {
        size: 1.,
        rows: hall.rows,
        seed,
    };
    let low = [foot, hall.eaves - 0.1];
    laid(&mut b.blocks, w, [[-half, half], low], &gaps, top, how);
    // Over the eaves the blocks are smaller, and paler.
    how.size = 0.8;
    b.blocks.brush(STONE.map(|c| c * 1.06));
    let high = [hall.eaves + 0.1, hall.ridge];
    laid(&mut b.blocks, w, [[-half, half], high], &gaps, top, how);
    let m = &mut b.wall;
    m.shift = Vec2::ZERO;
    let m = &mut b.stone;
    m.brush([0.93, 0.92, 0.88]);
    // The stones that the roof rests on where it leaves the gable.
    for side in [-1., 1.] {
        let u = beside(0., side, [half - 0.42, half + OVERHANG - 0.02]);
        let y = [hall.eaves - 0.46, hall.eaves - 0.14];
        stone(m, w, u, y, [-0.5, VERGE - 0.03], seed + 3);
        let u = beside(0., side, [half - 0.2, half + 0.16]);
        let y = [hall.eaves - 0.74, hall.eaves - 0.47];
        stone(m, w, u, y, [-0.5, 0.06], seed + 5);
    }
    // What the storms have left of the cross on the tip.
    let tip = hall.ridge + LAID;
    let d = [-0.42, VERGE + 0.03];
    stone(m, w, [-0.24, 0.24], [tip - 0.12, tip + 0.26], d, seed + 7);
    let d = [-0.34, -0.02];
    stone(m, w, [-0.13, 0.13], [tip + 0.26, tip + 0.5], d, seed + 8);
}

/// Both sides of a roof of tiles or of slates, from `run[0]` to `run[1]` behind the gable. It
/// has sunk in the middle by `sag`.
pub(in crate::city) fn roofed(
    b: &mut Batches,
    hall: &Hall,
    run: Span,
    sag: f32,
    slates: bool,
    seed: usize,
) {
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
        if slates {
            slope.lay(m);
        } else {
            pans(m, slope, seed);
        }
        slope.gaps(m, (long / 6.) as usize);
        eaves(m, slope, out, [0.075, 0.42]);
        verge(m, slope, w.out);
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

/// Thin tiles in rows, each over the one below it. They have slipped and lifted here and
/// there, and are not all from the same kiln.
fn pans(m: &mut Carving, slope: &Slope, seed: usize) {
    const ROW: f32 = 0.34;
    let long = slope.eaves[0].distance(slope.eaves[1]);
    let tall = slope.eaves[0].distance(slope.ridge[0]);
    let (n, rows) = ((long / 1.35).ceil() as usize, (tall / ROW).ceil() as usize);
    let out = (slope.eaves[1] - slope.eaves[0])
        .cross(slope.ridge[0] - slope.eaves[0])
        .normalize();
    let out = if out.y < 0. { -out } else { out };
    let brush = m.mesh.brush;
    // Boards below them, or one would see through where two do not meet. They sink with the
    // roof.
    m.mesh.brush = brush.map(|c| c * 0.3);
    for [t, u] in split([0., 1.], 0.17) {
        for i in 0..n {
            let [s, z] = [i, i + 1].map(|i| i as f32 / n as f32);
            let down = out * 0.03;
            let points = [
                slope.at(s, t) - down,
                slope.at(z, t) - down,
                slope.at(z, u) - down,
                slope.at(s, u) - down,
            ];
            m.face(points, out, [Vec2::ZERO; 4]);
        }
    }
    for k in 0..rows {
        for i in 0..n {
            let [s, z] = [i, i + 1].map(|i| i as f32 / n as f32);
            let slip = 0.05 * chance(seed + k, i) - 0.05;
            let low = ((k as f32 + slip) / rows as f32).max(0.);
            let high = (k as f32 + 1.) / rows as f32;
            let lift = 0.034 + 0.016 * chance(seed + 2 * k, i + 5);
            let tilt = 0.010 * chance(seed + 3 * k, i + 9);
            let corners = [
                slope.at(s, low) + out * (lift + tilt),
                slope.at(z, low) + out * (lift - tilt),
                slope.at(z, high) + out * 0.004,
                slope.at(s, high) + out * 0.004,
            ];
            let tone = 1. + 0.20 * chance(seed + 5 * k, i);
            let grey = 0.5 + 0.5 * chance(seed + 7 * k, i + 2);
            // Moss grows from the eaves up.
            let wet = (1. - high * 2.2).max(0.) * (0.5 + 0.5 * chance(seed + 9, i + k / 3));
            m.mesh.brush = [
                brush[0] * tone * (1. - 0.24 * grey - 0.16 * wet),
                brush[1] * tone,
                brush[2] * tone * (1. + 0.16 * grey - 0.20 * wet),
                1.,
            ];
            let uv = [
                vec2(s * long, -low * tall),
                vec2(z * long, -low * tall),
                vec2(z * long, -high * tall),
                vec2(s * long, -high * tall),
            ];
            m.face(corners, out, uv);
            // The edge of the row, over the one below. From far away it is thinner than a dot of
            // the screen, and much darker than the tiles it made specks all over the roof.
            m.mesh.brush = brush.map(|c| c * 0.52);
            let under = [corners[0], corners[1]].map(|p| p - out * (lift - 0.002));
            let edge = [corners[0], corners[1], under[1], under[0]];
            m.face(edge, slope.eaves[0] - slope.ridge[0], [uv[0]; 4]);
        }
    }
    m.mesh.brush = brush;
}

/// The edge of the roof where it stands out over a gable, and boards on its underside.
fn verge(m: &mut Carving, slope: &Slope, out: Vec3) {
    let brush = m.mesh.brush;
    m.mesh.brush = brush.map(|c| c * 0.4);
    for [s, t] in split([0., 1.], 0.12) {
        let (a, z) = (slope.at(0., s), slope.at(0., t));
        let (a, z) = (a + Vec3::Y * 0.03, z + Vec3::Y * 0.03);
        let down = Vec3::Y * 0.12;
        let uv = [vec2(s, 0.), vec2(t, 0.), vec2(t, 0.1), vec2(s, 0.1)];
        m.face([a, z, z - down, a - down], out, uv);
        let back = out * (VERGE + 0.1);
        let under = [a - down, z - down, z - down - back, a - down - back];
        m.face(under, Vec3::NEG_Y, uv);
    }
    m.mesh.brush = brush;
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
        let lift = 0.085 + 0.03 * chance(n, i);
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
pub(in crate::city) fn hood(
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
        let plate = ends.map(|d| w.at(side * half, low + 0.02, d));
        beam(m, plate, [0.12, 0.11], w.along, seed + 11 + i);
    }
    // A truss at each end, and one between.
    let line = |u: f32| ridge - (ridge - low - 0.16) / (half + 0.1) * u.abs();
    for (i, d) in [0.2, -deep / 2., -deep - 0.1].into_iter().enumerate() {
        let at = |u: f32, y: f32| w.at(u, y, d);
        let tie = [at(-half, low + 0.05), at(half, low + 0.05)];
        beam(m, tie, [0.12, 0.09], w.out, seed + 21 + i);
        beam(
            m,
            [at(0., low + 0.1), at(0., ridge - 0.2)],
            [0.09, 0.08],
            w.out,
            seed + 24 + i,
        );
        for side in [-1_f32, 1.] {
            let foot = side * (half + 0.34);
            let rafter = [at(foot, line(foot) - 0.22), at(0., ridge - 0.22)];
            beam(m, rafter, [0.085, 0.075], w.out, seed + 27 + i);
            let strut = side * half * 0.52;
            let brace = [at(0., low + 0.25), at(strut, line(strut) - 0.26)];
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
        let drop = Vec3::Y * 0.17;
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
        let edge = [slope.eaves[0], slope.ridge[0]].map(|p| p - Vec3::Y * 0.12);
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

/// A blade of grass from its foot, half as broad as `side`, up to its tip. It takes the sun as
/// it leans. Were it lit as the ground is, one side of it would shine and the other be black.
pub(super) fn grass_blade(m: &mut Carving, foot: Vec3, side: Vec3, tip: Vec3) {
    let normal = side.cross(tip - foot).normalize();
    m.face([foot - side, foot + side, tip], normal, [Vec2::ZERO; 3]);
}
