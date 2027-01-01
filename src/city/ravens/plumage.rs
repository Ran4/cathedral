//! What a bird is made of: smooth bodies drawn out along a line, and feathers, each with its
//! shaft and the two vanes beside it. Colours are linear.

use super::BatchScratch;
use bevy::{math::vec3, prelude::*};
use std::f32::consts::TAU;

/// How near a bird is, and so how finely it is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Detail {
    Afar,
    Middling,
    Near,
    /// The sleeper's own wings, right before the eyes.
    Own,
}

impl Detail {
    /// For a bird so many metres off.
    pub fn at(metres: f32) -> Self {
        match metres {
            ..5.0 => Self::Near,
            ..30.0 => Self::Middling,
            _ => Self::Afar,
        }
    }
}

/// One ring of a body. The way along it is +X of `turn`, and up is +Y.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ring {
    pub at: Vec3,
    pub turn: Quat,
    /// How far it reaches up, down and out to the sides.
    pub reach: Vec3,
    pub tint: Vec3,
    /// How sharp its upper edge is, as the ridge of a bill.
    pub ridge: f32,
}

impl Ring {
    pub fn new(frame: Transform, at: Vec3, reach: [f32; 3], tint: Vec3) -> Self {
        Self {
            at: frame * at,
            turn: frame.rotation,
            reach: reach.into(),
            tint,
            ridge: 0.0,
        }
    }

    pub fn ridged(self, ridge: f32) -> Self {
        Self { ridge, ..self }
    }

    pub fn turned(self, turn: Quat) -> Self {
        Self { turn, ..self }
    }

    fn out(&self, angle: f32) -> Vec3 {
        let (sin, cos) = angle.sin_cos();
        let rise = if cos > 0.0 {
            self.reach.x
        } else {
            self.reach.y
        };
        let side = self.reach.z * (1.0 - self.ridge * cos.max(0.0));
        self.turn * vec3(0.0, cos * rise, sin * side)
    }
}

/// The skin of a body, to set feathers on.
#[derive(Default)]
pub(super) struct Skin {
    places: Vec<(Vec3, Vec3)>,
    around: usize,
}

impl Skin {
    pub fn rows(&self) -> usize {
        self.places.len() / self.around.max(1)
    }

    /// The place, and the way out from it.
    fn at(&self, row: usize, turn: f32) -> (Vec3, Vec3) {
        let along = turn.rem_euclid(1.0) * self.around as f32;
        let (one, share) = (along as usize, along.fract());
        let pick = |n: usize| self.places[row * self.around + n % self.around];
        let (a, b) = (pick(one), pick(one + 1));
        let out = a.1.lerp(b.1, share).normalize_or(Vec3::Y);
        (a.0.lerp(b.0, share), out)
    }

    /// The place on the skin so far back from there, and the way out from it. Where the skin ends
    /// it goes on along `tailward`.
    fn back(&self, row: usize, turn: f32, far: f32, tailward: Vec3) -> (Vec3, Vec3) {
        let mut left = far;
        let mut here = self.at(row, turn);
        for row in (0..row).rev() {
            let next = self.at(row, turn);
            let step = here.0.distance(next.0);
            if step >= left {
                let share = left / step.max(1e-5);
                let out = here.1.lerp(next.1, share).normalize_or(here.1);
                return (here.0.lerp(next.0, share), out);
            }
            // At the very end all places are one.
            if row == 0 {
                break;
            }
            left -= step;
            here = next;
        }
        (here.0 + tailward * left, here.1)
    }
}

/// How wide a feather is on its way from the root to the tip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cut {
    /// As those that lie over each other on the back.
    Round,
    /// The long ones of the hand, narrower from the middle on, so that there is air between them.
    Finger,
    /// Of the throat, long and pointed.
    Lance,
    /// The small ones of the body, like tiles.
    Tile,
}

impl Cut {
    fn wide(self, t: f32) -> f32 {
        let root = (t * 7.0 + 0.22).min(1.0);
        match self {
            Self::Round | Self::Tile => {
                root * (1.0 - ((t - 0.58).max(0.0) / 0.42).powi(3)).max(0.0).sqrt()
            }
            Self::Finger => {
                let notch = 1.0 - 0.44 * smooth((t - 0.36) / 0.20);
                root * notch
                    * (1.0 - ((t - 0.55).max(0.0) / 0.45).powf(2.6))
                        .max(0.0)
                        .powf(0.8)
            }
            Self::Lance => root * (1.0 - t.powi(3)).max(0.0) * 0.95 + 0.02,
        }
    }
}

/// How much feathers in a row are turned about their shafts, so that none cuts through the next.
pub(super) const SHINGLED: f32 = 0.13;
/// How far the sides of a feather bend down, in shares of its width, as round as a body is.
pub(super) const ARCH: f32 = 0.16;

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Feather {
    pub from: Vec3,
    pub to: Vec3,
    /// The side that is seen from above.
    pub face: Vec3,
    /// How far the middle bulges to that side and how far the tip is bent, in shares of the length.
    pub bulge: f32,
    pub bend: f32,
    pub width: f32,
    /// How much of the width is before the shaft, on the side of `to` × `face`.
    pub before: f32,
    pub cut: Cut,
    pub tint: Vec3,
    /// The way out of the body that it lies on, at its root and at its tip, and how much it is lit
    /// as that is, from 0 to 1. Small feathers make one soft surface.
    pub skin: [Vec3; 2],
    pub soft: f32,
    /// How round that body is across the feather, as one over its radius in metres.
    pub round: f32,
    /// See `ARCH`. Long feathers that lie close over each other must be flatter, or the edge of
    /// each would sink into the next.
    pub arch: f32,
}

pub(super) struct Plumage<'a> {
    pub batch: &'a mut BatchScratch,
    pub detail: Detail,
    /// Who looks at it: the gloss of a raven is another colour from the side.
    pub eye: Vec3,
    /// In the dream a raven is made of dark glass: each feather is a pane with lead about it.
    pub glass: bool,
    /// How many feathers it has so far, which says what colour the next pane is.
    pub panes: u32,
}

/// Panes of a raven of glass. Most are as good as black.
const PANES: [Vec3; 8] = [
    vec3(0.0030, 0.0036, 0.0058),
    vec3(0.0042, 0.0058, 0.0110),
    vec3(0.0030, 0.0036, 0.0058),
    vec3(0.0072, 0.0038, 0.0135),
    vec3(0.0036, 0.0044, 0.0074),
    vec3(0.0032, 0.0085, 0.0205),
    vec3(0.0050, 0.0042, 0.0085),
    vec3(0.0030, 0.0076, 0.0096),
];
const LEAD: Vec3 = vec3(0.0006, 0.0006, 0.0008);

/// The gloss of the feathers, looked straight at and from the side.
const STEEL: Vec3 = vec3(0.0060, 0.0110, 0.0250);
const RIM: Vec3 = vec3(0.0075, 0.0100, 0.0170);
const GREEN: Vec3 = vec3(0.0050, 0.0180, 0.0230);
const VIOLET: Vec3 = vec3(0.0200, 0.0135, 0.0400);

impl Plumage<'_> {
    fn vertex(&mut self, at: Vec3, normal: Vec3, tint: Vec3) {
        self.batch.positions.push(at.to_array());
        self.batch.normals.push(normal.to_array());
        self.batch.colors.push(tint.extend(1.0).to_array());
        self.batch.uvs.push([0.0; 2]);
    }

    fn gloss(&self, at: Vec3, normal: Vec3) -> Vec3 {
        if self.glass {
            return Vec3::ZERO;
        }
        let sees = (self.eye - at).normalize_or(Vec3::Y);
        let aside = 1.0 - sees.dot(normal).abs();
        // Blue from the front, then green for a moment, and violet from the side.
        let hue = STEEL
            .lerp(GREEN, smooth(aside * 2.4))
            .lerp(VIOLET, smooth(aside * 2.0 - 0.8));
        hue * (0.35 + 0.70 * aside)
    }

    /// Draws a body out through these rings, with so many more between each pair.
    pub fn body(&mut self, rings: &[Ring], between: usize, around: usize, glossy: f32) -> Skin {
        let last = rings.len() - 1;
        let rows = last * between + 1;
        let mut places = Vec::with_capacity(rows * around);
        let mut tints = Vec::with_capacity(rows);
        let mut crests = Vec::with_capacity(rows);
        for row in 0..rows {
            let (n, share) = (row / between, (row % between) as f32 / between as f32);
            let pick = |step: isize| &rings[(n as isize + step).clamp(0, last as isize) as usize];
            let (before, a, b, after) = (pick(-1), pick(0), pick(1), pick(2));
            let curve = |p: Vec3, q: Vec3, r: Vec3, s: Vec3| {
                let (one, two) = ((r - p) * 0.5, (s - q) * 0.5);
                let t = share;
                q + t
                    * (one
                        + t * ((r - q) * 3.0 - one * 2.0 - two + t * (one + two - (r - q) * 2.0)))
            };
            let ring = Ring {
                at: curve(before.at, a.at, b.at, after.at),
                turn: a.turn.slerp(b.turn, share),
                reach: curve(before.reach, a.reach, b.reach, after.reach).max(Vec3::ZERO),
                tint: a.tint.lerp(b.tint, share),
                ridge: a.ridge.lerp(b.ridge, share),
            };
            // In the dream the skin is dark under the panes, and the bill and the legs are smoke.
            tints.push(if self.glass {
                ring.tint.min(Vec3::splat(0.5)) * 0.15
            } else {
                ring.tint
            });
            crests.push(if self.glass { ring.ridge } else { 0.0 });
            places.extend((0..around).map(|n| {
                let angle = n as f32 / around as f32 * TAU;
                (ring.at + ring.out(angle), ring.out(angle))
            }));
        }
        let middle = |row: usize| {
            let ring = &places[row * around..(row + 1) * around];
            ring.iter().map(|own| own.0).sum::<Vec3>() / around as f32
        };
        let ends = [middle(1) - middle(0), middle(rows - 1) - middle(rows - 2)];
        let first = self.batch.positions.len() as u32;
        let mut out = Vec::with_capacity(places.len());
        for row in 0..rows {
            for n in 0..around {
                let of = |row: usize, n: usize| places[row * around + n % around].0;
                let across = of(row, n + 1) - of(row, n + around - 1);
                let along = of((row + 1).min(rows - 1), n) - of(row.saturating_sub(1), n);
                let normal = across.cross(along).normalize_or_zero();
                // At a point the way out is the way along.
                let normal = match row {
                    _ if normal != Vec3::ZERO && across.length_squared() > 1e-9 => normal,
                    0 => -ends[0].normalize_or(Vec3::X),
                    _ => ends[1].normalize_or(Vec3::X),
                };
                let at = of(row, n);
                let gloss = self.gloss(at, normal) * glossy;
                // A pane of its own along the ridge of the bill.
                let crest = crests[row] * (1.0 - 0.8 * (n.min(around - n)) as f32).max(0.0);
                self.vertex(at, normal, tints[row] * (1.0 + 24.0 * crest) + gloss);
                out.push((at, normal));
            }
        }
        for row in 0..rows as u32 - 1 {
            for n in 0..around as u32 {
                let a = first + row * around as u32 + n;
                let b = first + row * around as u32 + (n + 1) % around as u32;
                let (c, d) = (a + around as u32, b + around as u32);
                self.batch.indices.extend([a, b, c, b, d, c]);
            }
        }
        Skin {
            places: out,
            around,
        }
    }

    pub fn feather(&mut self, own: Feather) {
        const LEADED: &[f32] = &[-1.0, -0.80, 0.0, 0.80, 1.0];
        const WIDE_LEAD: &[f32] = &[-1.0, -0.82, -0.68, -0.09, 0.0, 0.09, 0.68, 0.82, 1.0];
        let (rows, across): (usize, &[f32]) = match (self.detail, own.cut) {
            (Detail::Own, Cut::Finger | Cut::Round) if self.glass => (12, WIDE_LEAD),
            (Detail::Own, Cut::Finger | Cut::Round) => (12, &[-1.0, -0.1, 0.0, 0.1, 1.0]),
            (Detail::Own, _) => (6, &[-1.0, 0.0, 1.0]),
            (Detail::Near, Cut::Finger | Cut::Round) if self.glass => (8, LEADED),
            (Detail::Near, Cut::Finger) => (8, &[-1.0, -0.1, 0.0, 0.1, 1.0]),
            (Detail::Near, Cut::Round) => (6, &[-1.0, -0.12, 0.12, 1.0]),
            (Detail::Near, _) if own.width > 0.03 => (5, &[-1.0, 0.0, 1.0]),
            (Detail::Near, _) => (3, &[-1.0, 0.0, 1.0]),
            (Detail::Middling, Cut::Finger | Cut::Round) => (4, &[-1.0, 0.0, 1.0]),
            (Detail::Middling, _) => (3, &[-1.0, 0.0, 1.0]),
            (Detail::Afar, _) => (3, &[-1.0, 1.0]),
        };
        let of_the_panes = PANES[(self.panes.wrapping_mul(2_654_435_769) >> 29) as usize];
        // A wing that is shut shows one long feather above all others. It is never a bright one.
        let hides = own.cut == Cut::Round && own.soft > 0.25;
        let is_bright = of_the_panes.max_element() > 0.009 && !hides;
        self.panes += 1;
        let way = own.to - own.from;
        let long = way.length();
        if long < 1e-4 {
            return;
        }
        let ahead = way / long;
        let side = ahead.cross(own.face).normalize_or(Vec3::Z);
        let face = side.cross(ahead);
        let hollow = match own.cut {
            Cut::Tile | Cut::Lance => 0.14,
            _ => 0.28,
        };
        let first = self.batch.positions.len() as u32;
        for row in 0..=rows {
            // Closer together towards the tip, which is round.
            let t = 1.0 - (1.0 - row as f32 / rows as f32).powf(1.6);
            let middle = own.from
                + way * t
                + face * long * (own.bulge * 4.0 * t * (1.0 - t) + own.bend * t * t);
            let slope = own.bulge * 4.0 * (1.0 - 2.0 * t) + own.bend * 2.0 * t;
            let up = (face - ahead * slope).normalize();
            let wide = own.width * own.cut.wide(t);
            for &c in across {
                let reach = if c < 0.0 {
                    1.0 - own.before
                } else {
                    own.before
                };
                // A little hollow on the lower side, as every vane is.
                let at = middle + side * c * reach * wide - up * wide * own.arch * c * c;
                let normal = (up + side * c * hollow).normalize();
                // Where two of them meet they are lit alike, or each would shine by itself.
                let skin = own.skin[0].lerp(own.skin[1], t) + side * (c * reach * wide * own.round);
                let normal = normal.lerp(skin, own.soft).normalize_or(up);
                if self.glass {
                    // From some way off only the brightest panes are seen.
                    let pane = of_the_panes;
                    let pane = match self.detail {
                        _ if hides => pane * 0.42,
                        Detail::Own | Detail::Near if is_bright => pane * 1.45,
                        Detail::Own | Detail::Near => pane * 0.9,
                        Detail::Middling if is_bright => pane * 4.2,
                        Detail::Middling => pane * 0.45,
                        Detail::Afar => PANES[0],
                    };
                    let leaded = match across.len() {
                        9 => c.abs() > 0.8 || c == 0.0,
                        2 => false,
                        _ => c.abs() == 1.0,
                    };
                    let lead = if leaded || row == rows { 0.92 } else { 0.0 };
                    self.vertex(at, normal, pane.lerp(LEAD, lead));
                    continue;
                }
                // The edges are worn lighter, and the shaft is bare horn.
                let shade = match own.cut {
                    Cut::Tile | Cut::Lance => 0.86 + 0.22 * c.abs() + 0.12 * t,
                    _ if c.abs() < 0.05 && across.len() == 5 => 1.9,
                    _ => 0.72 + 0.42 * c.abs() + 0.28 * t * t,
                };
                let gloss = self.gloss(at, normal) * (0.55 + 0.65 * c.abs() * (1.0 - own.soft));
                // Each shines a little along its rim, so that one sees where the next begins.
                let rim = if own.cut == Cut::Tile {
                    smooth((t - 0.66) / 0.34)
                } else {
                    0.45 * c.abs().powi(3)
                };
                let rim = if self.detail >= Detail::Near {
                    RIM * rim
                } else {
                    Vec3::ZERO
                };
                self.vertex(at, normal, own.tint * shade + gloss + rim);
            }
        }
        let wide = across.len() as u32;
        for row in 0..rows as u32 {
            for n in 0..wide - 1 {
                let a = first + row * wide + n;
                self.batch
                    .indices
                    .extend([a, a + 1, a + wide, a + 1, a + wide + 1, a + wide]);
            }
        }
    }

    /// Small feathers over a skin, in rows like tiles. `dress` says how long and how wide those at
    /// this row and this share of the way round are, and how far their tips stand out. None is bare.
    pub fn dress(
        &mut self,
        skin: &Skin,
        [every, around]: [usize; 2],
        cut: Cut,
        tint: Vec3,
        tailward: Vec3,
        radius: f32,
        dress: impl Fn(f32, f32) -> Option<[f32; 3]>,
    ) {
        let rows = skin.rows();
        for (course, row) in (1..rows - 1).step_by(every).enumerate() {
            for n in 0..around {
                let odd = (course % 2) as f32 * 0.5;
                // No two lie quite alike.
                let jitter = ((row * 37 + n * 61) % 17) as f32 / 17.0 - 0.5;
                let turn = (n as f32 + odd + jitter * 0.24) / around as f32;
                let Some([long, wide, out]) = dress(row as f32 / (rows - 1) as f32, turn) else {
                    continue;
                };
                let long = long * (1.0 + 0.22 * jitter);
                let (at, up) = skin.at(row, turn);
                let (middle, _) = skin.back(row, turn, long * 0.5, tailward);
                let (end, lies) = skin.back(row, turn, long, tailward);
                let from = at - up * 0.0012;
                let to = end + lies * out;
                // It follows the skin under it, which may be rounder than the feather.
                let rises = (middle - from.lerp(to, 0.5)).dot(up) / long;
                // Each lies with one side under its neighbour.
                let way = (to - from).normalize_or(tailward);
                let face = (up + lies).normalize_or(up);
                self.feather(Feather {
                    from,
                    to,
                    face: face + way.cross(face) * SHINGLED,
                    bulge: rises.clamp(0.0, 0.35) + 0.035,
                    bend: 0.0,
                    width: wide,
                    before: 0.5,
                    cut,
                    tint: tint * (1.0 + 0.24 * jitter),
                    skin: [up, lies],
                    soft: 0.84,
                    round: 1.0 / radius,
                    arch: ARCH,
                });
            }
        }
    }
}
