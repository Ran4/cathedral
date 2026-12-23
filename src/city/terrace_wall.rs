//! A wall that holds the ground of an upper street above a lower one.
//!
//! The wall follows a line in the plan. Its heights come from the question
//! the whole private city asks, the ground at a point. That ground has its step
//! in the middle of the wall, so the answer at either face is the street on
//! that side.
//!
//! The parapet follows the upper side, be it a terrace or a stair that lies along
//! the wall there. A stair can lie along the lower side too. Beside falling steps
//! a parapet of this height stops whoever walks and whoever jumps at it, but not
//! a jump down the stair: from its head that is about 3 m over the treads at a
//! walk and up to 4 m at a run.
//!
//! What stops a body is the stone that is seen. A solid has a level top, so a
//! coping that slopes gets as many of them as it takes to follow it.
//!
//! Where the view is worth something a part is open: low stone with an oak rail
//! as high as the parapet. Nothing is solid between the two, so that a look
//! down at the lower street is not stopped either.
//!
//! `town` takes the lines of all the terraces and picks what each stone needs.

// A wall that is raised by itself is only there to test.
#![cfg_attr(not(test), allow(dead_code))]

use bevy::math::DVec2;
use bevy::prelude::*;
use cathedral_sim::street_surface::Xz;

use super::{CityMaterials, MeshData, spawn_batch, stable_hash};
use crate::controller::CollisionWorld;

mod flights;
mod sides;
#[cfg(test)]
mod tests;
pub(super) mod town;

const HALF_M: f64 = 0.25;
/// The coping above the highest ground beside it. A jump lifts the feet 1.085 m,
/// and 1.28 m over a smooth street that falls 5 % when it comes out of a run. A
/// fall of 5.5 % would need more than this.
const PARAPET_M: f32 = 1.3;
/// None is higher than this, or it would hide the view from whoever walks beside it.
const HIGHEST_M: f32 = 1.6;
/// Between two joints that are higher one is lifted so much towards the line from the one
/// to the other. With every unevenness of the street a rail would go up and down.
const FILL_M: f32 = 0.1;
const FILL_ROUNDS: usize = 4;
/// How far the stone goes on below the lowest ground at its side.
const FOOT_M: f32 = 0.4;
/// How far the wall goes into a house.
const INTO_M: f64 = 0.12;
/// Where the ground is asked beside a face: at the stone, and under the middle
/// and the far side of a body that stands against it.
const BESIDE_M: [f64; 3] = [0.01, 0.35, 0.7];
const SAMPLE_M: f64 = 0.25;

/// The stone of an open part over the upper street, below its rail.
const PLINTH_M: f32 = 0.3;
/// From where to where the rail goes across the wall. It is flush with the upper
/// face. Were there stone in front of it, a body could step up on that and jump
/// over the rail from there.
const RAIL: [f64; 2] = [HALF_M - 0.15, HALF_M];
const RAIL_THICK_M: f32 = 0.125;
/// The solid of the low stone ends this far behind the face of the rail. In the
/// everyday controller a body flush with an oblique prism is over it, and would
/// come down on the stone.
const BEHIND_M: f64 = 0.01;
/// What stands under it on each coping stone, as shares of the stone, with the
/// thickness of each: a post and a rod on either side.
const UPRIGHTS: [(f64, f64); 3] = [(1.0 / 6.0, 0.056), (0.5, 0.134), (5.0 / 6.0, 0.056)];
/// The weathered oak of the market stalls.
const OAK: [f32; 3] = [2.35, 2.10, 1.80];
const TIMBER_M: f32 = 2.4;

const COPING_M: f32 = 0.14;
const LIP_M: f64 = 0.05;
const JOINT_M: f64 = 0.006;
/// One coping stone, more or less.
const STONE_M: f64 = 1.1;
/// The most that the top of a solid may stand over the coping.
const PLAY_M: f32 = 0.1;

const POST_M: f64 = 0.62;
/// The stone on a post lies on the same bed as the copings. Over their top it goes
/// so far up to its eaves and to its flat middle, which is so wide.
const POST_EAVES_M: f32 = 0.06;
const POST_TOP_M: f32 = 0.12;
const POST_HEAD_M: f64 = 0.24;

/// A kerb over the highest ground beside it. A body walks over it.
const KERB_M: f32 = 0.08;
const KERB_PLAY_M: f32 = 0.06;
/// Where the ground along a wall steps by more than this from one sample to the next,
/// or one coping stone to the next, the coping steps too. Else it slopes.
const JUMP_M: f32 = 0.35;
/// Two posts need a parapet this long between them.
const POSTS_M: f64 = 1.3;
/// Stone shorter than this between a rail and its own end is like a post itself, and one
/// post on it is enough.
const PIER_M: f64 = 2.25;
/// On a pier shorter than this there is no room for two, whatever they are for.
const NARROW_M: f64 = 1.65;
/// So near a post of another wall a parapet ends without one, and stone meets a rail.
const BY_OTHER_M: [f64; 2] = [1.0, 0.5];
/// The sine of a turn from which on a post stands in the corner.
const TURN: f64 = 0.5;
/// The course in the face of a high wall at the level of the upper street, how far
/// it stands out and how far it goes in.
const COURSE_M: f32 = 0.16;
const COURSE_OUT_M: [f64; 2] = [0.04, 0.13];

/// Along the wall and out from it.
const BUTTRESS_M: [f64; 2] = [0.7, 0.4];
/// The head of a buttress below the upper ground, its fall away from the wall
/// and the slab on it.
const BUTTRESS_HEAD_M: f32 = 0.4;
const BUTTRESS_FALL_M: f32 = 0.2;
const BUTTRESS_CAP_M: f32 = 0.12;

/// The fieldstone of the houses gives back 3 % of the light and is black in the
/// shade. So much lighter it is like the paving.
const FIELDSTONE: [f32; 3] = [3.5, 3.5, 3.5];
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
    /// Cut square so far on past the end of the line.
    On(f64),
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
    /// The straight parts with an open rail. No jump from the lower street may
    /// reach the stone there, nor a buttress, which is a step on the way to it.
    open: Vec<usize>,
}

/// Where a post stands at the end of a piece.
#[derive(Clone, Copy)]
enum Stand {
    /// Within that end.
    End,
    /// In the corner with a part that is not as high, whose foot is there. So it hides
    /// the slanting cut of both.
    Corner(f32),
    /// Between a rail and stone, which is solid beyond it.
    Joint,
}

/// What is drawn and what stops a body.
#[derive(Default)]
struct Stone {
    faces: MeshData,
    copings: MeshData,
    oak: MeshData,
    solids: Vec<Solid>,
    /// The kerbs, that a body may walk on.
    floors: Vec<Solid>,
    /// The middle of every post along the walls, and how high the parapet there is.
    posts: Vec<(DVec2, f32)>,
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
    fn outline(&self, [s, t]: [f64; 2], [low, up]: [f64; 2]) -> [Vec2; 4] {
        [(s, low), (t, low), (t, up), (s, up)].map(|(share, out)| self.at(share, out).as_vec2())
    }

    /// The plan of a solid. Along an axis it is a box, for a body that leans on
    /// a row of prisms there stops at each of them. The box at a corner goes on
    /// to its outer point, and that end lies inside the next part. The prisms of
    /// an oblique part let a body by, though the everyday controller loses speed
    /// at their joints. The one for sloping ground does not.
    fn solid(&self, span: [f64; 2], across: [f64; 2]) -> [[f32; 2]; 4] {
        let plan = self.outline(span, across);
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

    /// The highest ground beside it, as the lower and the upper side have it. Where the two
    /// sides meet it may be the lower one.
    fn highest(&self, share: f64, [low, up]: [Ground; 2]) -> f32 {
        let both = [(-1.0, low), (1.0, up)].map(|(side, ground)| self.beside(share, side, ground));
        both.into_iter().flatten().fold(f32::MIN, f32::max)
    }
}

/// What a wall has along the upper street.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edge {
    /// Only its coping, a little over the ground, where the fall is low.
    Kerb,
    /// A parapet.
    Stone,
    /// Low stone with an oak rail.
    Rail,
}

/// The wall under one coping stone.
#[derive(Clone, Debug)]
struct Piece {
    leg: usize,
    span: [f64; 2],
    edge: Edge,
    /// The line along the highest ground beside it, the top of the coping and the top of
    /// stone or rail, at both ends.
    street: [f32; 2],
    coping: [f32; 2],
    top: [f32; 2],
    /// Has the lower face a course at the level of the upper street?
    course: bool,
    /// Where the lower and the upper face end in the ground.
    foot: [f32; 2],
}

impl Piece {
    fn new(
        number: usize,
        leg: &Leg,
        span: [f64; 2],
        edge: Edge,
        height: f32,
        grounds: [Ground; 2],
    ) -> Self {
        let at = samples(leg.length(), span);
        let mut wanted: Vec<f32> = at
            .iter()
            .map(|&share| leg.highest(share, grounds) + height)
            .collect();
        if stepped(&wanted) {
            let high = wanted.iter().copied().fold(f32::MIN, f32::max);
            wanted.fill(high);
        }
        // A straight stone over the highest place of a bent ground.
        let (first, last) = (wanted[0], wanted[wanted.len() - 1]);
        let line = |k: usize| first + (last - first) * k as f32 / (wanted.len() - 1) as f32;
        let over = wanted.iter().enumerate().map(|(k, y)| y - line(k));
        let over = over.fold(0.0, f32::max);
        let [low, up] = grounds;
        let foot = [(-1.0, low), (1.0, up)].map(|(side, ground)| {
            let ground = at.iter().flat_map(|&share| leg.beside(share, side, ground));
            ground.fold(f32::MAX, f32::min) - FOOT_M
        });
        let top = [first + over, last + over];
        let street = top.map(|y| y - height);
        Self {
            leg: number,
            span,
            edge,
            street,
            coping: if edge == Edge::Rail {
                street.map(|y| y + PLINTH_M)
            } else {
                top
            },
            top,
            course: false,
            foot,
        }
    }

    /// As many parts as it takes for none to rise more than `play`. Only the first and
    /// the last of a leg have to be longer than the slanting cut there goes along the
    /// wall, or they would be inside out.
    fn split(&self, leg: &Leg, play: f32) -> Vec<Piece> {
        let [s, t] = self.span;
        let rises = [self.top, self.coping].map(|[a, b]| (b - a).abs());
        let count = (rises[0].max(rises[1]) / play).ceil().max(1.0) as usize;
        let slant = |end: usize| {
            let along = leg.0[end].across.dot(leg.way()).abs() * HALF_M;
            if along < 0.001 {
                0.0
            } else {
                (along + 0.1) / leg.length()
            }
        };
        let [first, last] = [slant(0), 1.0 - slant(1)];
        let marks = (1..count).map(|k| k as f64 / count as f64);
        let marks = marks.filter(|part| (first..=last).contains(&(s + (t - s) * part)));
        let marks: Vec<f64> = [0.0].into_iter().chain(marks).chain([1.0]).collect();
        let between = |[a, b]: [f32; 2], part: f64| a + (b - a) * part as f32;
        let part = |ends: &[f64]| Piece {
            span: [ends[0], ends[1]].map(|part| s + (t - s) * part),
            street: [ends[0], ends[1]].map(|part| between(self.street, part)),
            coping: [ends[0], ends[1]].map(|part| between(self.coping, part)),
            top: [ends[0], ends[1]].map(|part| between(self.top, part)),
            ..self.clone()
        };
        marks.windows(2).map(part).collect()
    }

    fn deepest(&self) -> f32 {
        self.foot[0].min(self.foot[1])
    }

    fn length(&self, legs: &[Leg]) -> f64 {
        legs[self.leg].length() * (self.span[1] - self.span[0])
    }

    /// Stone up to at least that height.
    fn raise(&mut self, level: f32) {
        self.edge = Edge::Stone;
        self.top = self.top.map(|y| y.max(level));
        self.coping = self.top;
    }

    /// Does the coping step where the next piece begins?
    fn apart(&self, next: &Piece) -> bool {
        let [here, there] = [self, next].map(|piece| piece.edge == Edge::Kerb);
        here != there || (self.top[1] - next.top[0]).abs() > JUMP_M
    }
}

/// Where the pieces of a wall meet, both take the higher top, and so does the line that
/// their copings follow.
fn even(pieces: &mut [Piece], legs: &[Leg]) {
    let lengths = pieces.iter().map(|piece| piece.length(legs) as f32);
    let lengths: Vec<f32> = lengths.collect();
    // How high each joint may be lifted, if it is one. A body walks over a kerb.
    let joint = |pair: &[Piece]| {
        let [a, b] = [&pair[0], &pair[1]];
        let most = if a.edge == Edge::Kerb {
            f32::MIN
        } else {
            a.street[1].min(b.street[0]) + HIGHEST_M
        };
        (!a.apart(b)).then_some(most)
    };
    let joints: Vec<Option<f32>> = pieces.windows(2).map(joint).collect();
    let mut streets: Vec<[f32; 2]> = pieces.iter().map(|piece| piece.street).collect();
    let mut tops: Vec<[f32; 2]> = pieces.iter().map(|piece| piece.top).collect();
    for ends in [&mut streets, &mut tops] {
        meet(ends, &lengths, &joints);
    }
    // The low stone of a rail does not go on into a parapet.
    let mut copings: Vec<[f32; 2]> = pieces.iter().map(|piece| piece.coping).collect();
    let alike = pieces.windows(2).map(|pair| pair[0].edge == pair[1].edge);
    let joints = joints.into_iter().zip(alike);
    let joints: Vec<Option<f32>> = joints.map(|(most, alike)| most.filter(|_| alike)).collect();
    meet(&mut copings, &lengths, &joints);
    let lines = streets.into_iter().zip(tops).zip(copings);
    for (piece, ((street, top), coping)) in pieces.iter_mut().zip(lines) {
        piece.street = street;
        piece.top = top;
        piece.coping = if piece.edge == Edge::Rail {
            coping
        } else {
            top
        };
    }
}

/// Make one line of parts that follow one another, from the heights at both ends of each.
/// A joint that is lifted goes no higher than `joints` has it.
fn meet(ends: &mut [[f32; 2]], lengths: &[f32], joints: &[Option<f32>]) {
    let joints = joints.iter().enumerate();
    let joints: Vec<(usize, f32)> = joints.filter_map(|(i, most)| Some((i, (*most)?))).collect();
    for &(i, _) in &joints {
        let y = ends[i][1].max(ends[i + 1][0]);
        (ends[i][1], ends[i + 1][0]) = (y, y);
    }
    let first: Vec<f32> = ends.iter().map(|ends| ends[1]).collect();
    for _ in 0..FILL_ROUNDS {
        let before = ends.to_vec();
        for &(i, most) in &joints {
            let [a, b] = [lengths[i], lengths[i + 1]];
            let straight = (before[i][0] * b + before[i + 1][1] * a) / (a + b);
            let most = most.min(first[i] + FILL_M);
            let y = straight.min(most).max(before[i][1]);
            (ends[i][1], ends[i + 1][0]) = (y, y);
        }
    }
}

impl TerraceWall {
    fn legs(&self) -> Vec<Leg> {
        let at: Vec<DVec2> = self.line.iter().copied().map(DVec2::from_array).collect();
        let ways: Vec<DVec2> = at.windows(2).map(|w| (w[1] - w[0]).normalize()).collect();
        assert!(!ways.is_empty(), "a wall without a length");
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
            // The lines of the town turn 91 degrees at most.
            assert!(share > 0.98, "a sharp corner at {:?}", at[i]);
            Joint {
                at: at[i],
                across: (a + b) / share,
            }
        };
        let legs: Vec<Leg> = (0..last).map(|i| Leg([joint(i), joint(i + 1)])).collect();
        for leg in &legs {
            // Between two corners the same way the inner side is the shorter one.
            let inner = [-HALF_M, HALF_M].map(|out| {
                let [a, b] = leg.0.map(|joint| joint.at + joint.across * out);
                (b - a).dot(leg.way())
            });
            assert!(
                inner.into_iter().all(|run| run > 0.05),
                "too short at {:?}",
                leg.0[0].at
            );
        }
        legs
    }

    /// Build the stone on the ground as it is with the wall in it.
    fn raise(&self, ground: Ground) -> Stone {
        let legs = self.legs();
        let mut pieces: Vec<Piece> = Vec::new();
        for (i, leg) in legs.iter().enumerate() {
            let open = self.open.contains(&i);
            let edge = if open { Edge::Rail } else { Edge::Stone };
            let spans = divide(i, leg, &[]).into_iter();
            pieces.extend(spans.map(|span| Piece::new(i, leg, span, edge, PARAPET_M, [ground; 2])));
            if open {
                let step = if self.buttresses.iter().any(|&(at, _)| at == i) {
                    BUTTRESS_CAP_M * 0.5 - BUTTRESS_HEAD_M
                } else {
                    PLINTH_M
                };
                clear_of_jumps(leg, step, ground);
            }
        }
        let mut stone = Stone::default();
        even(&mut pieces, &legs);
        let free = self.ends.map(|end| matches!(end, End::Post));
        self.build(&mut stone, &legs, &pieces, free);
        for &(leg, along) in &self.buttresses {
            stone.buttress(&legs[leg], along, BUTTRESS_M, ground);
        }
        stone
    }

    /// Add those pieces of the whole length to `stone`. They meet as `even` has them. An
    /// end that is free has nothing beside it as high as the wall.
    fn build(&self, stone: &mut Stone, legs: &[Leg], pieces: &[Piece], free: [bool; 2]) {
        let low = |piece: &Piece| piece.edge == Edge::Kerb;
        stone.faces.set_brush(FIELDSTONE);
        for (number, piece) in (0..).zip(pieces) {
            stone.lay(&legs[piece.leg], piece, number);
        }
        for run in pieces.chunk_by(|a, b| a.leg == b.leg && a.edge == b.edge) {
            let leg = &legs[run[0].leg];
            stone.fill(leg, run);
            if run[0].edge == Edge::Rail {
                for piece in run {
                    stone.rail(leg, piece);
                }
            }
        }
        let length = |run: &[Piece]| run.iter().map(|piece| piece.length(legs)).sum::<f64>();
        let turns = |a: &Piece, b: &Piece| {
            let [a, b] = [a, b].map(|piece| legs[piece.leg].way());
            a.perp_dot(b).abs() > TURN
        };
        let others = stone.posts.len();
        let mut first = 0_usize;
        for run in pieces.chunk_by(|a, b| !a.apart(b)) {
            let beyond = [first.checked_sub(1), Some(first + run.len())];
            let beyond = beyond.map(|i| pieces.get(i?));
            first += run.len();
            let piers = if low(&run[0]) {
                Vec::new()
            } else {
                Pier::all(run, &length, &turns)
            };
            // Beside stone a rail ends in a post, and so does a parapet where it is higher
            // than what comes after it.
            let mut posts = [false; 2];
            for (end, piece) in [&run[0], &run[run.len() - 1]].into_iter().enumerate() {
                let next = beyond[end];
                if next.is_some_and(|next| next.top[1 - end] > piece.top[end]) {
                    continue;
                }
                let leg = &legs[piece.leg];
                stone.close(leg, end, piece);
                if low(piece) || length(run) <= POSTS_M || next.is_none() && !free[end] {
                    continue;
                }
                // A narrow pier has its post in the corner at its other end.
                let narrow = |pier: &Pier| {
                    pier.ends(run)[end] && pier.length < NARROW_M && pier.turns[1 - end]
                };
                if piers.iter().any(narrow) {
                    continue;
                }
                let next = next.filter(|&next| turns(next, piece));
                let stand = next.map_or(Stand::End, |next| Stand::Corner(next.deepest()));
                if piece.edge == Edge::Stone {
                    let inset = if next.is_some() { 0.0 } else { HALF_M };
                    let inward = if end == 0 { leg.way() } else { -leg.way() };
                    let middle = leg.at(piece.span[end], 0.0) + inward * inset;
                    if stone.has_post(others, middle, BY_OTHER_M[0], piece.top[end]) {
                        continue;
                    }
                }
                stone.post(leg, end, piece, stand);
                posts[end] = true;
            }
            for pier in piers {
                let ends = pier.ends(run);
                let has = (0..2).any(|end| ends[end] && posts[end]);
                let last = (0..2).any(|end| ends[end] && beyond[end].is_none());
                let wanted = if pier.length >= PIER_M {
                    [true; 2]
                } else if pier.turns != [false; 2] {
                    pier.turns
                } else if has {
                    [false; 2]
                } else if ends == [false; 2] {
                    [true, pier.length >= NARROW_M]
                } else {
                    [last; 2]
                };
                for (end, wanted) in wanted.into_iter().enumerate() {
                    let piece = &run[[pier.from, pier.to - 1][end]];
                    let rail = [pier.from.checked_sub(1), Some(pier.to)][end];
                    let Some(rail) = rail.and_then(|i| run.get(i)) else {
                        continue;
                    };
                    let leg = &legs[piece.leg];
                    let joint = leg.at(piece.span[end], 0.0);
                    let other = stone.has_post(others, joint, BY_OTHER_M[1], f32::MIN);
                    if wanted && !other {
                        stone.post(&legs[rail.leg], 1 - end, rail, Stand::Joint);
                    } else {
                        stone.close(leg, end, piece);
                    }
                }
            }
        }
    }
}

/// The stone from one of the pieces that follow one another to another one, with a rail
/// or the end of them all on either side.
struct Pier {
    from: usize,
    to: usize,
    length: f64,
    /// Does a rail go round a corner there?
    turns: [bool; 2],
}

impl Pier {
    /// All of them beside a rail.
    fn all(
        run: &[Piece],
        length: &dyn Fn(&[Piece]) -> f64,
        turns: &dyn Fn(&Piece, &Piece) -> bool,
    ) -> Vec<Pier> {
        let mut to = 0;
        let mut piers = Vec::new();
        for part in run.chunk_by(|a, b| a.edge == b.edge) {
            let from = to;
            to += part.len();
            if part[0].edge == Edge::Stone && part.len() < run.len() {
                let turns = [
                    from > 0 && turns(&run[from - 1], &run[from]),
                    to < run.len() && turns(&run[to - 1], &run[to]),
                ];
                piers.push(Pier {
                    from,
                    to,
                    length: length(part),
                    turns,
                });
            }
        }
        piers
    }

    /// Does it go on to the first and to the last of the pieces?
    fn ends(&self, run: &[Piece]) -> [bool; 2] {
        [self.from == 0, self.to == run.len()]
    }
}

/// The end of the line at `at`, where `out` leads on from the wall and `normal` to
/// its upper side. Against a house the wall is cut along its face.
fn end(at: DVec2, out: DVec2, normal: DVec2, kind: End) -> Joint {
    let on = if let End::On(on) = kind { on } else { 0.0 };
    let End::House(face) = kind else {
        return Joint {
            at: at + out * on,
            across: normal,
        };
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

/// Let a solid stop whoever walks into it.
fn stop(collision: &mut CollisionWorld, solid: &Solid) {
    match as_box(solid) {
        Some([lo, hi]) => collision.add_box(lo, hi),
        None => collision.add_convex_prism(&solid.0, solid.1[0], solid.1[1]),
    }
}

/// Even steps from one share of a leg to another, both included.
fn samples(length: f64, [s, t]: [f64; 2]) -> Vec<f64> {
    let count = ((t - s) * length / SAMPLE_M).ceil().max(1.0) as usize;
    let inner = (0..count).map(|i| s + (t - s) * i as f64 / count as f64);
    inner.chain([t]).collect()
}

/// The first that a body could stand on below a rail lies `step` metres over the
/// upper street, and out of reach from the lower one.
fn clear_of_jumps(leg: &Leg, step: f32, ground: Ground) {
    for share in samples(leg.length(), [0.0, 1.0]) {
        let [low, up] = [-1.0, 1.0].map(|side| {
            let beside = leg.beside(share, side, ground);
            beside.into_iter().fold(f32::MIN, f32::max)
        });
        assert!(
            up + step - low >= PARAPET_M,
            "a jump from {low} gets up on the open part at {:?}",
            leg.at(share, 0.0)
        );
    }
}

/// One leg in coping stones, each from one share of it to another. At each of the
/// `stops` one stone ends and another begins.
fn divide(number: usize, leg: &Leg, stops: &[f64]) -> Vec<[f64; 2]> {
    let mut spans = Vec::new();
    let marks = [&[0.0][..], stops, &[1.0]].concat();
    for mark in marks.windows(2) {
        let [from, to] = [mark[0], mark[1]];
        let count = (leg.length() * (to - from) / STONE_M).ceil().max(1.0) as usize;
        let first = spans.len();
        let cut = |i: usize| {
            if i == 0 {
                return from;
            } else if i == count {
                return to;
            }
            // No two stones quite alike.
            let hash = stable_hash(&format!("terrace {number} {}", first + i));
            let uneven = f64::from(hash % 101) * 0.0012 - 0.06;
            from + (to - from) * (i as f64 + uneven) / count as f64
        };
        spans.extend((0..count).map(|i| [cut(i), cut(i + 1)]));
    }
    spans
}

/// Is there a step in these heights along a face, and not only a slope or a stair?
fn stepped(heights: &[f32]) -> bool {
    heights.windows(2).any(|w| (w[1] - w[0]).abs() > JUMP_M)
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

/// A rectangle in the plan, half as long and half as wide as `half` says.
fn square(middle: DVec2, way: DVec2, [long, wide]: [f64; 2]) -> [Vec2; 4] {
    [(-long, -wide), (long, -wide), (long, wide), (-long, wide)]
        .map(|(s, out)| (middle + way * s + way.perp() * out).as_vec2())
}

/// A square post for a parapet of that height, proud of the wall and with a stone
/// on it. The solid for it is flush with both faces of the wall, or a body along
/// it would stop at every post.
fn post(
    mesh: &mut MeshData,
    middle: DVec2,
    way: DVec2,
    [foot, parapet]: [f32; 2],
    seed: usize,
) -> Solid {
    let half = POST_M * 0.5;
    let plan = |half: f64| square(middle, way, [half, half]);
    block(mesh, plan(half), [[foot, parapet]; 4], DRESSED_M, seed);
    let [bed, eaves] = [parapet - COPING_M, parapet + POST_EAVES_M];
    let top = parapet + POST_TOP_M;
    let wide = half + LIP_M;
    block(mesh, plan(wide), [[bed, eaves]; 4], DRESSED_M, seed + 500);
    let ring = |half: f64, y: f32| plan(half).map(|p| Vec3::new(p.x, y, p.y));
    let (low, high) = (ring(wide, eaves), ring(POST_HEAD_M * 0.5, top));
    for i in 0..4 {
        let k = (i + 1) % 4;
        let slope = [low[k], low[i], high[i], high[k]];
        flat(mesh, slope, DRESSED_M, Vec2::splat(i as f32));
    }
    let head = [3, 2, 1, 0].map(|i| high[i]);
    flat(mesh, head, DRESSED_M, Vec2::ZERO);
    let solid = square(middle, way, [half, HALF_M]);
    (solid.map(|p| p.to_array()), [foot, top])
}

impl Stone {
    fn show(
        self,
        commands: &mut Commands,
        assets: &mut Assets<Mesh>,
        materials: &CityMaterials,
        name: &str,
    ) {
        for (material, data, part) in [
            (&materials.fieldstone, self.faces, "wall"),
            (&materials.paving, self.copings, "coping"),
            (&materials.timber, self.oak, "rail"),
        ] {
            spawn_batch(commands, assets, material, data, format!("{name} {part}"));
        }
    }

    /// Both faces and the coping stone on them.
    fn lay(&mut self, leg: &Leg, piece: &Piece, number: usize) {
        let [s, t] = piece.span;
        let [c, d] = piece.coping;
        let [a, b] = [c - COPING_M, d - COPING_M];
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
        let out = HALF_M + LIP_M;
        let plan = leg.outline([from, to], [-out, out]);
        let y = [[a, c], [b, d], [b, d], [a, c]];
        block(&mut self.copings, plan, y, DRESSED_M, number);
        if piece.course {
            let [lip, deep] = COURSE_OUT_M;
            let out = [-HALF_M - lip, deep - HALF_M];
            let [e, f] = piece.street;
            let y = [
                [e - COURSE_M, e],
                [f - COURSE_M, f],
                [f - COURSE_M, f],
                [e - COURSE_M, e],
            ];
            block(
                &mut self.copings,
                leg.outline([from, to], out),
                y,
                DRESSED_M,
                7000 + number,
            );
        }
    }

    /// The end of the wall, as far up as the bed of the coping.
    fn close(&mut self, leg: &Leg, end: usize, piece: &Piece) {
        let (share, foot) = (piece.span[end], piece.deepest());
        let head = piece.coping[end] - COPING_M;
        let out = if end == 0 { HALF_M } else { -HALF_M };
        let corners = [
            leg.spot(share, -out, foot),
            leg.spot(share, out, foot),
            leg.spot(share, out, head),
            leg.spot(share, -out, head),
        ];
        flat(&mut self.faces, corners, FIELDSTONE_M, Vec2::new(0.0, foot));
    }

    /// The rail over one coping stone and what it stands on.
    fn rail(&mut self, leg: &Leg, piece: &Piece) {
        self.grip(leg, piece.span, piece.top, 5000 + piece.leg);
        for (part, thick) in UPRIGHTS {
            let share = piece.span[0] + (piece.span[1] - piece.span[0]) * part;
            let there = |[a, b]: [f32; 2]| a + (b - a) * part as f32;
            let y = [there(piece.coping), there(piece.top) - RAIL_THICK_M];
            self.upright(leg, share, thick, y);
        }
    }

    /// A beam along the upper side with its top at those two heights.
    fn grip(&mut self, leg: &Leg, span: [f64; 2], [a, b]: [f32; 2], seed: usize) {
        let [c, d] = [a - RAIL_THICK_M, b - RAIL_THICK_M];
        let first = self.oak.positions.len();
        self.oak.set_brush(OAK);
        let plan = leg.outline(span, RAIL);
        let y = [[c, a], [d, b], [d, b], [c, a]];
        block(&mut self.oak, plan, y, TIMBER_M, seed);
        // The grain follows the rail and runs on from piece to piece.
        let start = leg.0[0].at.as_vec2();
        let way = leg.way();
        let uvs = self.oak.uvs[first..].iter_mut();
        for (uv, p) in uvs.zip(&self.oak.positions[first..]) {
            let along = (Vec2::new(p[0], p[2]) - start).dot(way.as_vec2());
            *uv = [uv[1], along / TIMBER_M];
        }
    }

    /// What a rail stands on, from the stone up to its lower side. It is let into
    /// both, so far that it still is on a slope of 45 %.
    fn upright(&mut self, leg: &Leg, share: f64, thick: f64, [low, high]: [f32; 2]) {
        let middle = leg.at(share, (RAIL[0] + RAIL[1]) * 0.5);
        let half = thick * 0.5;
        let y = [low - 0.04, high + 0.04];
        let seed = 5100 + self.oak.positions.len();
        self.oak.set_brush(OAK);
        let plan = square(middle, leg.way(), [half, half]);
        block(&mut self.oak, plan, [y; 4], TIMBER_M, seed);
    }

    /// One solid for as many pieces of a leg as a level top can follow, and one
    /// for the rail of an open part.
    fn fill(&mut self, leg: &Leg, run: &[Piece]) {
        let edge = run[0].edge;
        let play = if edge == Edge::Kerb {
            KERB_PLAY_M
        } else {
            PLAY_M
        };
        let parts: Vec<Piece> = run
            .iter()
            .flat_map(|piece| piece.split(leg, play))
            .collect();
        let wider =
            |[low, high]: [f32; 2], [a, b]: [f32; 2]| [low.min(a).min(b), high.max(a).max(b)];
        let mut rest = parts.as_slice();
        while !rest.is_empty() {
            // From where to where the tops go, and the copings under a rail.
            let [mut tops, mut beds] = [[f32::MAX, f32::MIN]; 2];
            let mut count = 0;
            for piece in rest {
                let next = [wider(tops, piece.top), wider(beds, piece.coping)];
                if count > 0 && next.iter().any(|[low, high]| high - low > play) {
                    break;
                }
                [tops, beds] = next;
                count += 1;
            }
            let (these, after) = rest.split_at(count);
            let foot = these.iter().map(Piece::deepest).fold(f32::MAX, f32::min);
            let span = [these[0].span[0], these[count - 1].span[1]];
            let behind = if edge == Edge::Rail { BEHIND_M } else { 0.0 };
            let stone = leg.solid(span, [-HALF_M, HALF_M - behind]);
            let solids = if edge == Edge::Kerb {
                &mut self.floors
            } else {
                &mut self.solids
            };
            solids.push((stone, [foot, beds[1]]));
            if edge == Edge::Rail {
                let rail = leg.solid(span, RAIL);
                self.solids.push((rail, [tops[0] - RAIL_THICK_M, tops[1]]));
            }
            rest = after;
        }
    }

    /// Has another wall a post so near a place, and no lower than that? The posts of this
    /// one come after the first `others`.
    fn has_post(&self, others: usize, at: DVec2, near: f64, top: f32) -> bool {
        let mut posts = self.posts[..others].iter();
        posts.any(|&(post, y)| post.distance(at) < near && y > top - JUMP_M)
    }

    /// The post where a parapet ends, or between a rail and stone.
    fn post(&mut self, leg: &Leg, end: usize, piece: &Piece, stand: Stand) {
        let way = leg.way();
        let inward = if end == 0 { way } else { -way };
        let share = piece.span[end];
        // Halfway through it, so that a rising coping stays under the eaves.
        let long = (piece.span[1] - piece.span[0]) * leg.length();
        let rise = |along: f64| (piece.top[1 - end] - piece.top[end]) * (along / long) as f32;
        let (inset, rise, foot) = match stand {
            Stand::End => (HALF_M, rise(HALF_M), piece.deepest()),
            Stand::Corner(foot) => (0.0, rise(POST_M * 0.25).max(0.0), foot.min(piece.deepest())),
            Stand::Joint => (0.0, 0.0, piece.deepest()),
        };
        let middle = leg.at(share, 0.0) + inward * inset;
        let y = [foot, piece.top[end] + rise];
        let seed = 1000 + 2 * piece.leg + end;
        self.posts.push((middle, y[1]));
        let mut solid = post(&mut self.copings, middle, way, y, seed);
        let plan = match stand {
            Stand::End => None,
            // Flush with the faces of both parts, or nearly so.
            Stand::Corner(_) => {
                Some(square(middle, way, [HALF_M, HALF_M]).map(|corner| corner.to_array()))
            }
            Stand::Joint => {
                let part = POST_M * 0.5 / leg.length();
                let span = [[share, share + part], [share - part, share]][end];
                Some(leg.solid(span, [-HALF_M, HALF_M]))
            }
        };
        solid.0 = plan.unwrap_or(solid.0);
        self.solids.push(solid);
    }

    fn buttress(&mut self, leg: &Leg, along: f64, [wide, deep]: [f64; 2], ground: Ground) {
        let way = leg.way();
        let at = |s: f64, out: f64| (leg.0[0].at + way * (along + s) + way.perp() * out).as_vec2();
        // From a little inside the wall to the front.
        let (back, front) = (-HALF_M + LIP_M, -HALF_M - deep);
        let half = wide * 0.5;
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
