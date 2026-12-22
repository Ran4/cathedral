//! A wall that holds the ground of an upper street above a lower one.
//!
//! The wall follows a line in the plan. Its heights come from the question
//! the whole private city asks, the ground at a point. That ground has its step
//! in the middle of the wall, so the answer at either face is the street on
//! that side.
//!
//! The upper side is always a terrace and never a stair, and its parapet
//! follows that terrace. A stair lies along the lower side. Beside falling steps
//! no parapet of this height would do: a jump from the head of a stair is about
//! 2.5 m over the treads at a walk and 3.4 m at a run.
//!
//! What stops a body is the stone that is seen. A solid has a level top, so a
//! coping that slopes gets as many of them as it takes to follow it.

use bevy::math::DVec2;
use bevy::prelude::*;
use cathedral_sim::street_surface::Xz;

use super::{MeshData, spawn_batch, stable_hash};
use crate::controller::CollisionWorld;

#[cfg(test)]
mod tests;
pub(super) mod trial;

const HALF_M: f64 = 0.25;
/// The coping above the highest ground beside it. A jump lifts the feet 1.085 m,
/// and 1.28 m over a smooth street that falls 5 % when it comes out of a run. A
/// fall of 5.5 % would need more than this.
const PARAPET_M: f32 = 1.3;
/// How far the stone goes on below the lowest ground at its side.
const FOOT_M: f32 = 0.4;
/// How far the wall goes into a house.
const INTO_M: f64 = 0.12;
/// Where the ground is asked beside a face: at the stone, and under the middle
/// and the far side of a body that stands against it.
const BESIDE_M: [f64; 3] = [0.01, 0.35, 0.7];
const SAMPLE_M: f64 = 0.25;

const COPING_M: f32 = 0.14;
const LIP_M: f64 = 0.05;
const JOINT_M: f64 = 0.006;
/// One coping stone, more or less.
const STONE_M: f64 = 1.1;
/// The most that the top of a solid may stand over the coping.
const PLAY_M: f32 = 0.1;

const POST_M: f64 = 0.62;
const POST_TOP_M: f32 = 0.10;

/// Along the wall and out from it.
const BUTTRESS_M: [f64; 2] = [0.7, 0.4];
/// The head of a buttress below the upper ground, its fall away from the wall
/// and the slab on it.
const BUTTRESS_HEAD_M: f32 = 0.4;
const BUTTRESS_FALL_M: f32 = 0.2;
const BUTTRESS_CAP_M: f32 = 0.12;

/// Metres to one repeat of the picture, for the walls of the houses and for
/// dressed stone.
const FIELDSTONE_M: f32 = 3.5;
const DRESSED_M: f32 = 2.4;

type Ground<'a> = &'a dyn Fn(Vec2) -> f32;
/// An outline in the plan with its bottom and its level top.
type Solid = ([[f32; 2]; 4], [f32; 2]);

#[derive(Clone, Copy, Debug)]
enum End {
    /// Goes on to a house and into it. Two points on its face.
    House([Xz; 2]),
    /// A square post, as at the head of a stair.
    Post,
    /// Where the two grounds have met.
    Open,
}

#[derive(Clone, Debug)]
struct TerraceWall {
    /// The middle of the wall. A wall towards +X has the upper ground on its
    /// +Z side.
    line: Vec<Xz>,
    ends: [End; 2],
    /// The straight part each of them stands at, on the lower side, and how far
    /// along it. A body that gets up on one still has the parapet above it.
    buttresses: Vec<(usize, f64)>,
}

/// What is drawn and what stops a body.
#[derive(Default)]
struct Stone {
    faces: MeshData,
    copings: MeshData,
    solids: Vec<Solid>,
}

/// A place where a straight part ends. `across` leads along the cut there, one
/// metre out from the middle for each metre of thickness.
#[derive(Clone, Copy)]
struct Joint {
    at: DVec2,
    across: DVec2,
}

#[derive(Clone, Copy)]
struct Leg([Joint; 2]);

impl Leg {
    /// A share of the way along, and so far out towards the upper side. Only
    /// the two ends are cut as their joints are, all between is square.
    fn at(&self, share: f64, out: f64) -> DVec2 {
        let [a, b] = self.0;
        if share <= 0.0 {
            a.at + a.across * out
        } else if share >= 1.0 {
            b.at + b.across * out
        } else {
            a.at.lerp(b.at, share) + self.way().perp() * out
        }
    }

    fn spot(&self, share: f64, out: f64, y: f32) -> Vec3 {
        let p = self.at(share, out).as_vec2();
        Vec3::new(p.x, y, p.y)
    }

    fn length(&self) -> f64 {
        self.0[0].at.distance(self.0[1].at)
    }

    fn way(&self) -> DVec2 {
        (self.0[1].at - self.0[0].at).normalize()
    }

    /// Along the lower side and back along the upper.
    fn outline(&self, [s, t]: [f64; 2], half: f64) -> [Vec2; 4] {
        [(s, -half), (t, -half), (t, half), (s, half)]
            .map(|(share, out)| self.at(share, out).as_vec2())
    }

    /// The plan of a solid. Along an axis it is a box, for a body that leans on
    /// a row of prisms there stops at each of them. The box at a corner goes on
    /// to its outer point, and that end lies inside the next part. The prisms of
    /// an oblique part let a body by, though the everyday controller loses speed
    /// at their joints. The one for sloping ground does not.
    fn solid(&self, span: [f64; 2]) -> [[f32; 2]; 4] {
        let plan = self.outline(span, HALF_M);
        let way = self.way();
        if way.x != 0.0 && way.y != 0.0 {
            return plan.map(|p| p.to_array());
        }
        let [lo, hi] = bounds(plan);
        [[lo.x, lo.y], [hi.x, lo.y], [hi.x, hi.y], [lo.x, hi.y]]
    }

    /// The ground beside one face, 1 for the upper and -1 for the lower.
    fn beside(&self, share: f64, side: f64, ground: Ground) -> [f32; 3] {
        BESIDE_M.map(|out| ground(self.at(share, side * (HALF_M + out)).as_vec2()))
    }
}

/// The wall under one coping stone.
struct Piece {
    leg: usize,
    span: [f64; 2],
    /// The top of the coping at both ends.
    top: [f32; 2],
    /// Where the lower and the upper face end in the ground.
    foot: [f32; 2],
}

impl Piece {
    fn deepest(&self) -> f32 {
        self.foot[0].min(self.foot[1])
    }
}

impl TerraceWall {
    fn legs(&self) -> Vec<Leg> {
        let at: Vec<DVec2> = self.line.iter().copied().map(DVec2::from_array).collect();
        let ways: Vec<DVec2> = at.windows(2).map(|w| (w[1] - w[0]).normalize()).collect();
        assert!(!ways.is_empty(), "a wall without a length");
        let short = |w: &[DVec2]| w[0].distance(w[1]) < STONE_M;
        assert!(!at.windows(2).any(short), "a part shorter than a stone");
        let last = ways.len();
        let joint = |i: usize| {
            if i == 0 {
                return end(at[0], -ways[0], ways[0].perp(), self.ends[0]);
            }
            if i == last {
                return end(at[i], ways[i - 1], ways[i - 1].perp(), self.ends[1]);
            }
            let [a, b] = [ways[i - 1], ways[i]].map(DVec2::perp);
            let share = 1.0 + a.dot(b);
            assert!(share > 0.999, "a sharp corner at {:?}", at[i]);
            Joint {
                at: at[i],
                across: (a + b) / share,
            }
        };
        (0..last).map(|i| Leg([joint(i), joint(i + 1)])).collect()
    }

    /// Build the stone on the ground as it is with the wall in it.
    fn raise(&self, ground: Ground) -> Stone {
        let legs = self.legs();
        let mut pieces: Vec<Piece> = Vec::new();
        for (i, leg) in legs.iter().enumerate() {
            pieces.extend(divide(i, leg, ground));
        }
        // Where two copings meet, both take the higher.
        for i in 1..pieces.len() {
            let y = pieces[i - 1].top[1].max(pieces[i].top[0]);
            pieces[i - 1].top[1] = y;
            pieces[i].top[0] = y;
        }
        let mut stone = Stone::default();
        for (number, piece) in (0..).zip(&pieces) {
            stone.lay(&legs[piece.leg], piece, number);
        }
        for run in pieces.chunk_by(|a, b| a.leg == b.leg) {
            stone.fill(&legs[run[0].leg], run);
        }
        for (i, piece) in [&pieces[0], &pieces[pieces.len() - 1]]
            .into_iter()
            .enumerate()
        {
            stone.close(&legs[piece.leg], i, piece);
            if let End::Post = self.ends[i] {
                stone.post(&legs[piece.leg], i, piece);
            }
        }
        for &(leg, along) in &self.buttresses {
            stone.buttress(&legs[leg], along, ground);
        }
        stone
    }
}

/// The end of the line at `at`, where `out` leads on from the wall and `normal` to
/// its upper side. Against a house the wall is cut along its face.
fn end(at: DVec2, out: DVec2, normal: DVec2, kind: End) -> Joint {
    let End::House(face) = kind else {
        return Joint { at, across: normal };
    };
    let [a, b] = face.map(DVec2::from_array);
    let along = (b - a).normalize();
    let square = out.perp_dot(along);
    assert!(
        square.abs() > 0.5,
        "the wall runs along the house at {at:?}"
    );
    let to_face = (a - at).perp_dot(along) / square;
    Joint {
        at: at + out * (to_face + INTO_M / square.abs()),
        across: along / along.dot(normal),
    }
}

/// The low and the high corner of the square around a plan.
fn bounds(plan: [Vec2; 4]) -> [Vec2; 2] {
    [Vec2::min, Vec2::max].map(|pick| plan.into_iter().reduce(pick).unwrap())
}

/// The corners of a solid that is a box.
fn as_box((outline, [bottom, top]): &Solid) -> Option<[Vec3; 2]> {
    let plan = outline.map(Vec2::from_array);
    let [lo, hi] = bounds(plan);
    let square = |p: Vec2| (p.x == lo.x || p.x == hi.x) && (p.y == lo.y || p.y == hi.y);
    let corners = [Vec3::new(lo.x, *bottom, lo.y), Vec3::new(hi.x, *top, hi.y)];
    plan.into_iter().all(square).then_some(corners)
}

/// Even steps from one share of a leg to another, both included.
fn samples(length: f64, [s, t]: [f64; 2]) -> Vec<f64> {
    let count = ((t - s) * length / SAMPLE_M).ceil().max(1.0) as usize;
    let inner = (0..count).map(|i| s + (t - s) * i as f64 / count as f64);
    inner.chain([t]).collect()
}

/// One leg in coping stones.
fn divide(number: usize, leg: &Leg, ground: Ground) -> Vec<Piece> {
    let length = leg.length();
    let coping = |share: f64| {
        let upper = leg.beside(share, 1.0, ground);
        upper.into_iter().fold(f32::MIN, f32::max) + PARAPET_M
    };
    let count = (length / STONE_M).ceil().max(1.0) as usize;
    let cut = |i: usize| {
        // No two stones quite alike.
        let uneven = if i == 0 || i == count {
            0.0
        } else {
            let hash = stable_hash(&format!("terrace {number} {i}"));
            f64::from(hash % 101) * 0.0012 - 0.06
        };
        (i as f64 + uneven) / count as f64
    };
    (0..count)
        .map(|i| {
            let span = [cut(i), cut(i + 1)];
            let at = samples(length, span);
            let wanted: Vec<f32> = at.iter().map(|&share| coping(share)).collect();
            // A straight stone over the highest place of a bent ground.
            let (first, last) = (wanted[0], wanted[wanted.len() - 1]);
            let line = |k: usize| first + (last - first) * k as f32 / (wanted.len() - 1) as f32;
            let over = wanted.iter().enumerate().map(|(k, y)| y - line(k));
            let over = over.fold(0.0, f32::max);
            let top = [first + over, last + over];
            let foot = [-1.0, 1.0].map(|side| {
                let ground = at.iter().flat_map(|&share| leg.beside(share, side, ground));
                ground.fold(f32::MAX, f32::min) - FOOT_M
            });
            Piece {
                leg: number,
                span,
                top,
                foot,
            }
        })
        .collect()
}

/// A flat side. Its corners go round to the left for whoever looks at it, from
/// the lower left one. The picture begins `shift` metres in.
fn flat(mesh: &mut MeshData, p: [Vec3; 4], span: f32, shift: Vec2) {
    let right = (p[1] - p[0]).normalize();
    let normal = right.cross(p[3] - p[0]).normalize();
    let up = normal.cross(right);
    let uvs = p.map(|q| {
        let local = Vec2::new((q - p[0]).dot(right), (q - p[0]).dot(up));
        (local + shift) / span
    });
    mesh.quad(p, normal, uvs);
}

/// A stone with four upright sides. The plan goes round from +X towards +Z, and
/// each corner has its own bottom and top. `seed` picks its part of the picture.
fn block(mesh: &mut MeshData, plan: [Vec2; 4], y: [[f32; 2]; 4], span: f32, seed: usize) {
    let at = |i: usize, end: usize| Vec3::new(plan[i].x, y[i][end], plan[i].y);
    let hash = stable_hash(&format!("terrace stone {seed}"));
    let shift = Vec2::new((hash % 97) as f32, (hash / 97 % 89) as f32) * 0.05;
    for i in 0..4 {
        let k = (i + 1) % 4;
        flat(mesh, [at(k, 0), at(i, 0), at(i, 1), at(k, 1)], span, shift);
    }
    flat(mesh, [3, 2, 1, 0].map(|i| at(i, 1)), span, shift);
    flat(mesh, [0, 1, 2, 3].map(|i| at(i, 0)), span, shift);
}

impl Stone {
    /// Both faces and the coping stone on them.
    fn lay(&mut self, leg: &Leg, piece: &Piece, number: usize) {
        let [s, t] = piece.span;
        let [a, b] = piece.top.map(|y| y - COPING_M);
        let sides = [(-HALF_M, [t, s], [b, a]), (HALF_M, [s, t], [a, b])];
        for ((out, [from, to], [y, z]), foot) in sides.into_iter().zip(piece.foot) {
            // The courses run on from piece to piece.
            let along = (leg.at(from, out) - leg.0[0].at).dot(leg.way());
            let shift = Vec2::new((along * out.signum()) as f32, foot);
            let corners = [
                leg.spot(from, out, foot),
                leg.spot(to, out, foot),
                leg.spot(to, out, z),
                leg.spot(from, out, y),
            ];
            flat(&mut self.faces, corners, FIELDSTONE_M, shift);
        }
        // Seen through the joints of the coping.
        let bed = [
            leg.spot(s, HALF_M, a),
            leg.spot(t, HALF_M, b),
            leg.spot(t, -HALF_M, b),
            leg.spot(s, -HALF_M, a),
        ];
        flat(&mut self.faces, bed, FIELDSTONE_M, Vec2::ZERO);

        let joint = JOINT_M * 0.5 / leg.length();
        let from = if s > 0.0 { s + joint } else { s };
        let to = if t < 1.0 { t - joint } else { t };
        let plan = leg.outline([from, to], HALF_M + LIP_M);
        let [c, d] = piece.top;
        let y = [[a, c], [b, d], [b, d], [a, c]];
        block(&mut self.copings, plan, y, DRESSED_M, number);
    }

    /// The end of the wall, as far up as the bed of the coping.
    fn close(&mut self, leg: &Leg, end: usize, piece: &Piece) {
        let (share, foot) = (piece.span[end], piece.deepest());
        let head = piece.top[end] - COPING_M;
        let out = if end == 0 { HALF_M } else { -HALF_M };
        let corners = [
            leg.spot(share, -out, foot),
            leg.spot(share, out, foot),
            leg.spot(share, out, head),
            leg.spot(share, -out, head),
        ];
        flat(&mut self.faces, corners, FIELDSTONE_M, Vec2::new(0.0, foot));
    }

    /// One solid for as many pieces of a leg as a level top can follow.
    fn fill(&mut self, leg: &Leg, mut rest: &[Piece]) {
        while !rest.is_empty() {
            let [mut low, mut high] = [f32::MAX, f32::MIN];
            let mut count = 0;
            for piece in rest {
                let [a, b] = piece.top;
                let next = [low.min(a).min(b), high.max(a).max(b)];
                if count > 0 && next[1] - next[0] > PLAY_M {
                    break;
                }
                [low, high] = next;
                count += 1;
            }
            let (these, after) = rest.split_at(count);
            let foot = these.iter().map(Piece::deepest).fold(f32::MAX, f32::min);
            let span = [these[0].span[0], these[count - 1].span[1]];
            self.solids.push((leg.solid(span), [foot, high]));
            rest = after;
        }
    }

    /// A square post around one end of a leg, proud of the wall on three sides.
    /// Its solid is flush with both faces, or a body along the wall would stop at
    /// every post.
    fn post(&mut self, leg: &Leg, end: usize, piece: &Piece) {
        let half = POST_M * 0.5;
        let way = leg.way();
        let inward = if end == 0 { way } else { -way };
        let middle = leg.0[end].at + inward * HALF_M;
        let plan = |out: f64| {
            [(-half, -out), (half, -out), (half, out), (-half, out)]
                .map(|(s, side)| (middle + way * s + way.perp() * side).as_vec2())
        };
        let top = piece.top[0].max(piece.top[1]) + POST_TOP_M;
        let y = [piece.deepest(), top];
        block(&mut self.copings, plan(half), [y; 4], DRESSED_M, 1000 + end);
        self.solids.push((plan(HALF_M).map(|p| p.to_array()), y));
    }

    fn buttress(&mut self, leg: &Leg, along: f64, ground: Ground) {
        let way = leg.way();
        let at = |s: f64, out: f64| (leg.0[0].at + way * (along + s) + way.perp() * out).as_vec2();
        // From a little inside the wall to the front.
        let (back, front) = (-HALF_M + LIP_M, -HALF_M - BUTTRESS_M[1]);
        let half = BUTTRESS_M[0] * 0.5;
        let high = ground(at(0.0, HALF_M + BESIDE_M[0])) - BUTTRESS_HEAD_M;
        let low = ground(at(-half, front)).min(ground(at(half, front)));
        let foot = low - FOOT_M;
        let head = |out: f64| high - BUTTRESS_FALL_M * ((back - out) / (back - front)) as f32;
        let plan = |half: f64, front: f64| {
            [(-half, front), (half, front), (half, back), (-half, back)].map(|(s, out)| at(s, out))
        };
        let seed = 2000 + self.solids.len();

        let body = plan(half, front);
        let y = [head(front), head(front), high, high].map(|y| [foot, y]);
        block(&mut self.faces, body, y, FIELDSTONE_M, seed);
        let y = [head(front - LIP_M), head(front - LIP_M), high, high];
        let y = y.map(|y| [y, y + BUTTRESS_CAP_M]);
        block(
            &mut self.copings,
            plan(half + LIP_M, front - LIP_M),
            y,
            DRESSED_M,
            seed,
        );
        // The slab slopes across this level.
        let y = [foot, high + BUTTRESS_CAP_M * 0.5];
        self.solids.push((body.map(|p| p.to_array()), y));
    }
}
