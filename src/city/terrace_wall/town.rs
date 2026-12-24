//! All the terrace walls of the town, from the lines that its ground is divided by.
//!
//! What a wall is like comes from the ground that is there. A low edge gets a kerb.
//! From a metre on it gets a parapet, and where one sees out over a street, a square
//! or the water that is an oak rail. High walls have buttresses.

use super::*;
use crate::city::{crew::Threads, plan::CityPlan};
use cathedral_sim::{
    street_surface::{Crew, EdgeKind},
    terrain::{self, Shoulder, Stair},
};

#[cfg(test)]
mod tests;

/// From this fall on a wall has a parapet.
const FALL_M: f32 = 1.0;
/// So far out over the lower street the view has to go for a rail.
const VIEW_M: usize = 6;
/// Ground so much higher than the upper street shuts it, and so does the parapet of another
/// wall whose top is the second over it.
const SHUT_M: [f32; 2] = [0.6, 1.0];

/// A kerb between two parapets, a parapet and a rail are no shorter than this.
const LEAST_KERB_M: f64 = 1.8;
const LEAST_PARAPET_M: f64 = 2.2;
const LEAST_RAIL_M: f64 = 3.3;

/// On a street that falls more than 4 % along the wall a jump gets higher over it.
/// The highest parapet is enough for 15 % at a walk and for 11 % at a run.
const RUN_M: [f32; 2] = [1.12, 4.2];
/// The height changes so much from stone to stone at most, and that of the low stone.
const CHANGE_M: [f32; 2] = [0.1, 0.05];
/// Where the street below is not deep enough, the low stone of a rail is as much higher as
/// it takes to be out of reach of a jump from there. It goes no higher than this.
const LOW_M: f32 = 0.45;
/// Lower than this under both its ends a short piece of a parapet is a notch.
const NOTCH_M: f32 = 0.05;
/// The fall of a street is taken over so far to both sides.
const ALONG_M: f64 = 1.0;

/// What is left of a wall beside a stair can be shorter than this. The falls of other
/// walls reach in over the ground around it, so there only its own counts.
const STUB_M: f64 = 4.0;

/// No stone is cut shorter than this for the end of another wall.
const LEAST_STONE_M: f64 = 0.5;

/// Whoever stands on a kerb as near as this to a parapet has its height over the kerb
/// too, if that is so much higher than the street of the parapet. A run and a jump off
/// the kerb carry further along the wall, and over it.
const BY_KERB_M: f64 = 1.4;
const OVER_KERB_M: [f32; 2] = [0.15, 1.2];

/// A buttress to so much of a straight part that is no shorter than the second.
const BAY_M: f64 = 6.5;
const LEAST_BAY_M: f64 = 4.0;
/// The walls that have buttresses, and those that have large ones and a course.
const PROPPED_M: f32 = 2.0;
const GREAT_M: f32 = 3.6;
const GREAT_BUTTRESS_M: [f64; 2] = [1.0, 0.8];
/// A post goes down to the street as a buttress does. Beside one, and not in the middle of
/// it, there is no buttress as near as this.
const BY_POST_M: [f64; 2] = [0.2, 0.5];
/// What a buttress leaves of the lower street, and between it and another wall.
const PASS_M: usize = 4;
const CLEAR_M: f64 = 1.5;
/// The ground at its foot is no more uneven than this.
const EVEN_M: f32 = 0.25;
/// What a buttress leaves beside a stair, and before one that it faces.
const STAIR_M: [f64; 2] = [0.3, 0.9];
/// Where a body is that climbs a stair along a wall, from the face of the wall.
const CLIMB_M: [f64; 2] = [0.35, 0.7];

/// An end this close to a house or to another line stands at it.
const NEAR_M: f64 = 0.06;
/// An end meets a face square enough to be cut along it.
const SQUARE: f64 = 0.55;

/// The ground, for several threads to ask at once.
type Shared<'a> = &'a (dyn Fn(Vec2) -> f32 + Sync);

/// The houses that the walls stand between, the ground with its steps and the stairs on
/// it, which are not in its height.
pub(super) struct Town<'a> {
    houses: Vec<(&'a [Xz], [DVec2; 2])>,
    ground: Shared<'a>,
    /// Each with the low and the high corner around it.
    stairs: Vec<(&'a Stair, [DVec2; 2])>,
    rows: &'a [Shoulder],
}

impl<'a> Town<'a> {
    pub fn new(houses: &'a [Vec<Xz>], ground: Shared<'a>) -> Self {
        let around = |ring: &'a Vec<Xz>| {
            let pick = |pick: fn(DVec2, DVec2) -> DVec2| {
                let corners = ring.iter().copied().map(DVec2::from_array);
                corners.reduce(pick).unwrap()
            };
            (ring.as_slice(), [pick(DVec2::min), pick(DVec2::max)])
        };
        Self {
            houses: houses.iter().map(around).collect(),
            ground,
            stairs: Vec::new(),
            rows: &[],
        }
    }

    /// With the stairs and the rows of stone beside them.
    pub fn with(self, stairs: &'a [Stair], rows: &'a [Shoulder]) -> Self {
        // A stair goes on a little past its ends.
        let around = |stair: &'a Stair| {
            let corners = stair.outline().map(DVec2::from_array);
            let [lo, hi] = [DVec2::min, DVec2::max]
                .map(|pick: fn(DVec2, DVec2) -> DVec2| corners.into_iter().reduce(pick).unwrap());
            (stair, [lo - 0.1, hi + 0.1])
        };
        Self {
            stairs: stairs.iter().map(around).collect(),
            rows,
            ..self
        }
    }

    fn stairs_at(&self, p: DVec2) -> impl Iterator<Item = &'a Stair> {
        let near = self.stairs.iter();
        let near = near.filter(move |(_, [lo, hi])| p.cmpge(*lo).all() && p.cmple(*hi).all());
        near.map(|&(stair, _)| stair)
            .filter(move |stair| stair.holds(p.to_array()))
    }

    fn climbed(&self, p: DVec2) -> bool {
        self.stairs_at(p).next().is_some()
    }

    /// The ground with the slopes of the stairs on it. Below a stair the ground can be a
    /// metre lower than the steps.
    fn street(&self, at: Vec2) -> f32 {
        let slope = |stair: &Stair| {
            let [along, side] = stair.local(at.as_dvec2().to_array());
            stair.at((along / stair.length()).clamp(0.0, 1.0), side) as f32
        };
        let slopes = self.stairs_at(at.as_dvec2()).map(slope);
        slopes.fold((self.ground)(at), f32::max)
    }

    /// The top of the highest tread or stone beside a stair at a place.
    fn stone(&self, p: DVec2) -> Option<f32> {
        let tops = self.stairs_at(p).map(|stair| stair.tread(p.to_array()));
        let p = p.to_array();
        let rows = self.rows.iter().filter(|row| row.holds(p));
        tops.chain(rows.map(|row| row.height(p)))
            .map(|top| top as f32)
            .reduce(f32::max)
    }

    fn built(&self, p: DVec2) -> bool {
        self.houses
            .iter()
            .any(|(ring, [lo, hi])| p.cmpge(*lo).all() && p.cmple(*hi).all() && inside(ring, p))
    }

    /// How many metres one sees out from a wall, over ground no higher than `upper`.
    fn view(&self, from: DVec2, out: DVec2, upper: f32, most: usize) -> usize {
        let shut = (1..=most).find(|&metres| {
            let p = from + out * metres as f64;
            self.built(p) || (self.ground)(p.as_vec2()) > upper + SHUT_M[0]
        });
        shut.map_or(most, |metres| metres - 1)
    }
}

pub(super) fn inside(ring: &[Xz], p: DVec2) -> bool {
    let next = ring.iter().cycle().skip(1);
    let crossed = ring.iter().zip(next).filter(|(a, b)| {
        (a[1] > p.y) != (b[1] > p.y) && p.x < (b[0] - a[0]) * (p.y - a[1]) / (b[1] - a[1]) + a[0]
    });
    crossed.count() % 2 == 1
}

/// Do two straight parts cross?
fn cross([a, b]: [DVec2; 2], [c, d]: [DVec2; 2]) -> bool {
    let whole = (b - a).perp_dot(d - c);
    let shares = [(c - a).perp_dot(d - c), (c - a).perp_dot(b - a)].map(|part| part / whole);
    whole != 0.0 && shares.into_iter().all(|share| (0.0..=1.0).contains(&share))
}

/// The share of a straight part where it is nearest to a place.
fn nearest(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let along = b - a;
    ((p - a).dot(along) / along.length_squared()).clamp(0.0, 1.0)
}

/// How far a place is from a straight part.
fn away(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    p.distance(a + (b - a) * nearest(p, a, b))
}

/// Each line as a wall that ends at the houses and at the other walls it runs up to.
/// The lower ground is on the left of a line.
pub(super) fn walls(lines: &[Vec<Xz>], houses: &[Vec<Xz>]) -> Vec<TerraceWall> {
    let wall = |(number, line): (usize, &Vec<Xz>)| TerraceWall {
        line: line.clone(),
        ends: [true, false].map(|first| meets(lines, number, first, houses)),
        buttresses: Vec::new(),
    };
    lines.iter().enumerate().map(wall).collect()
}

fn parts(ring: &[Xz]) -> impl Iterator<Item = [DVec2; 2]> {
    ring.windows(2).map(|w| [w[0], w[1]].map(DVec2::from_array))
}

fn meets(lines: &[Vec<Xz>], number: usize, first: bool, houses: &[Vec<Xz>]) -> End {
    let line = &lines[number];
    let [at, before] = if first {
        [line[0], line[1]]
    } else {
        [line[line.len() - 1], line[line.len() - 2]]
    }
    .map(DVec2::from_array);
    let out = (at - before).normalize();
    // The face it meets most squarely, and how square that is.
    let squarest = |faces: &mut dyn Iterator<Item = [DVec2; 2]>| {
        let near = faces.filter(|&[a, b]| a != b && away(at, a, b) < NEAR_M);
        let square = near.map(|[a, b]| (out.perp_dot((b - a).normalize()).abs(), [a, b]));
        square.max_by(|a, b| a.0.total_cmp(&b.0))
    };
    let cut = |(square, face): (f64, [DVec2; 2])| {
        if square > SQUARE {
            End::House(face.map(|p| p.to_array()))
        } else {
            // On until the whole width is at the face, or nearly so.
            End::On((HALF_M * (1.0 - square * square).sqrt() / square).min(2.0 * HALF_M))
        }
    };

    let mut faces = houses.iter().flat_map(|ring| {
        let last = [ring[ring.len() - 1], ring[0]].map(DVec2::from_array);
        parts(ring).chain([last])
    });
    if let Some(found) = squarest(&mut faces) {
        return cut(found);
    }
    let others = || (0..).zip(lines).filter(move |&(other, _)| other != number);
    let ends = |other: &[Xz]| {
        [other[0], other[other.len() - 1]].map(|p| at.distance(DVec2::from_array(p)) < NEAR_M)
    };
    let passes = |other: &[Xz]| ends(other) == [false; 2];
    let through = others().filter(|(_, other)| passes(other));
    let found = squarest(&mut through.flat_map(|(_, other)| parts(other)));
    // Where only ends meet, the first of them goes on round the corner.
    let sharing = || others().filter(|(_, other)| !passes(other));
    let found = found.or_else(|| {
        let earlier = sharing().filter(|&(other, _)| other < number);
        squarest(&mut earlier.flat_map(|(_, other)| parts(other)))
    });
    let Some((square, [a, b])) = found else {
        return if sharing().next().is_some() {
            End::On(HALF_M)
        } else {
            End::Post
        };
    };
    // At the side of the other wall that this one comes from.
    let across = (b - a).normalize().perp();
    let side = across * HALF_M * across.dot(-out).signum();
    cut((square, [a + side, b + side]))
}

/// The outlines of all houses. No line of the town ends at one of those that a street
/// goes on below, so they make no difference.
pub(in crate::city) fn houses(plan: &CityPlan) -> Vec<Vec<Xz>> {
    let outline =
        |ring: &[[f32; 2]]| -> Vec<Xz> { ring.iter().map(|p| p.map(f64::from)).collect() };
    let buildings = plan.buildings.iter();
    buildings.map(|house| outline(&house.polygon)).collect()
}

/// The holes that the walls take out of the ground, each with what the ground meets
/// along its sides. They are as wide as the walls and end where they do, a little
/// inside a house.
pub(in crate::city) fn holes(
    lines: &[Vec<Xz>],
    houses: &[Vec<Xz>],
) -> Vec<([Xz; 4], [EdgeKind; 4])> {
    let hole = |leg: Leg| {
        let corners = [(0.0, -HALF_M), (1.0, -HALF_M), (1.0, HALF_M), (0.0, HALF_M)];
        let sides = [
            EdgeKind::Wall,
            EdgeKind::Wall,
            EdgeKind::Drop,
            EdgeKind::Wall,
        ];
        let corners = corners.map(|(share, out)| leg.at(share, out).to_array());
        (corners, sides)
    };
    let walls = walls(lines, houses);
    walls.iter().flat_map(TerraceWall::legs).map(hole).collect()
}

/// Where other walls end at a straight part, for the street beside it steps there. The
/// cut is where the higher of the two parts has gone past the whole of that wall.
fn stops(leg: &Leg, others: &[&[Xz]]) -> Vec<f64> {
    let [a, b] = leg.0.map(|joint| joint.at);
    let way = leg.way();
    let mut found = Vec::new();
    for line in others {
        let last = line.len() - 1;
        for (end, next) in [(0, 1), (last, last - 1)] {
            let [at, next] = [line[end], line[next]].map(DVec2::from_array);
            let from = (next - at).normalize();
            // How its own upper side lies along this wall.
            let up = if end == 0 { from } else { -from }.perp().dot(way);
            if away(at, a, b) < NEAR_M && up.abs() > SQUARE {
                let side = from.dot(way.perp()).signum();
                found.push(((at - a).dot(way) - side * HALF_M / up) / leg.length());
            }
        }
    }
    found.sort_by(f64::total_cmp);
    let mut before = 0.0;
    found.retain(|&share| {
        let room = (share - before).min(1.0 - share) * leg.length() >= LEAST_STONE_M;
        if room {
            before = share;
        }
        room
    });
    found
}

/// What decides how a piece is built.
struct Place {
    leg: usize,
    span: [f64; 2],
    length: f64,
    /// The least and the greatest fall along it.
    fall: [f32; 2],
    /// The most that the highest ground at one side stands over that at the other.
    step: f32,
    /// The highest ground beside it, at both ends.
    ground: [f32; 2],
    /// Does a rail do? And has it a view too?
    fits: bool,
    open: bool,
    height: f32,
    /// The low stone of the rail.
    low: f32,
    /// Its top is no lower than this, for whoever stands on the kerb of another wall.
    over: f32,
    edge: Edge,
}

impl Place {
    fn new(number: usize, leg: &Leg, span: [f64; 2], town: &Town) -> Self {
        let extent = |ys: [f32; 3]| {
            [f32::min, f32::max]
                .map(|pick: fn(f32, f32) -> f32| ys.into_iter().reduce(pick).unwrap())
        };
        // On the upper side whoever comes to the wall can stand on a stair.
        let street = |at: Vec2| town.street(at);
        let grounds: [Ground; 2] = [town.ground, &street];
        let sides = |share: f64| {
            let low = extent(leg.beside(share, -1.0, grounds[0]));
            [low, extent(leg.beside(share, 1.0, grounds[1]))]
        };
        // A jump comes from the highest ground below, and a body falls to the lowest.
        let at = samples(leg.length(), span);
        let falls = at.iter().map(|&share| {
            let [low, up] = sides(share);
            [up[1] - low[1], (up[1] - low[0]).max(low[1] - up[0])]
        });
        let [least, most] = falls
            .reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
            .unwrap();
        let share = (span[0] + span[1]) * 0.5;
        let upper = leg.highest(share, grounds);
        let view = town.view(leg.at(share, 0.0), -leg.way().perp(), upper, VIEW_M);
        let highest = at.iter().map(|&share| leg.highest(share, grounds));
        let highest: Vec<f32> = highest.collect();
        // How the upper street falls along the wall, as far as this part goes. Up on
        // the next terrace nobody comes running from.
        let step = ALONG_M / leg.length();
        let slopes = [(share - step).max(0.0), (share + step).min(1.0)].map(|other| {
            let span = [share.min(other), share.max(other)];
            let between = samples(leg.length(), span).into_iter();
            let between = between.map(|share| leg.highest(share, grounds));
            let between: Vec<f32> = between.collect();
            if stepped(&between) {
                return 0.0;
            }
            let rise = (between[between.len() - 1] - between[0]).abs();
            rise / ((other - share).abs() * leg.length()) as f32
        });
        let slope = slopes[0].max(slopes[1]);
        let steps = at.iter().map(|&share| {
            let [low, up] = sides(share);
            (up[1] - low[1]).abs()
        });
        let step_up = steps.fold(0.0, f32::max);
        // No jump may get up on the low stone of a rail, be it from the lower street or from
        // the steps of a stair there. One down the stair still can, and that only leads to
        // where the stair goes.
        let lows = at.iter().map(|&share| {
            let [low, up] = sides(share);
            let treads = CLIMB_M.map(|out| town.stone(leg.at(share, -HALF_M - out)));
            let below = treads.into_iter().flatten().fold(low[1], f32::max);
            PARAPET_M - (up[1] - below)
        });
        let low = lows.fold(PLINTH_M, f32::max);
        let fits = low <= LOW_M && !stepped(&highest);
        Self {
            leg: number,
            span,
            length: leg.length() * (span[1] - span[0]),
            fall: [least, most],
            step: step_up,
            ground: [highest[0], highest[highest.len() - 1]],
            fits,
            open: fits && view == VIEW_M,
            height: (RUN_M[0] + RUN_M[1] * slope).clamp(PARAPET_M, HIGHEST_M),
            low,
            over: f32::MIN,
            edge: if most < FALL_M {
                Edge::Kerb
            } else {
                Edge::Stone
            },
        }
    }
}

/// Runs of places that are alike, as the first one and the one after the last.
fn runs(places: &[Place], alike: impl Fn(&Place) -> bool) -> Vec<([usize; 2], bool)> {
    let mut from = 0;
    let chunks = places.chunk_by(|a, b| alike(a) == alike(b));
    let run = |run: &[Place]| {
        from += run.len();
        ([from - run.len(), from], alike(&run[0]))
    };
    chunks.map(run).collect()
}

fn length(places: &[Place]) -> f64 {
    places.iter().map(|place| place.length).sum()
}

/// Kerb or parapet, with no run too short to look like something that was meant. A
/// short parapet grows, and only then are the kerbs measured that are left between
/// them.
fn choose(places: &mut [Place]) {
    let low = |place: &Place| place.edge == Edge::Kerb;
    let count = places.len();
    for ([mut from, mut to], kerb) in runs(places, low) {
        while !kerb && length(&places[from..to]) < LEAST_PARAPET_M && (from > 0 || to < count) {
            from = from.saturating_sub(1);
            to = (to + 1).min(count);
        }
        if !kerb {
            places[from..to]
                .iter_mut()
                .for_each(|place| place.edge = Edge::Stone);
        }
    }
    for ([from, to], kerb) in runs(places, low) {
        let whole = from == 0 && to == count;
        let least = if from == 0 || to == count {
            POSTS_M
        } else {
            LEAST_KERB_M
        };
        if kerb && !whole && length(&places[from..to]) < least {
            places[from..to]
                .iter_mut()
                .for_each(|place| place.edge = Edge::Stone);
        }
    }
}

/// A rail where it is long enough, and on what is left between two of them if that is
/// short.
fn rails(places: &mut [Place]) {
    let open = |place: &Place| place.edge != Edge::Kerb && place.open;
    let rail = |place: &mut Place| place.edge = Edge::Rail;
    for ([from, to], open) in runs(places, open) {
        if open && length(&places[from..to]) >= LEAST_RAIL_M {
            places[from..to].iter_mut().for_each(rail);
        }
    }
    let count = places.len();
    for ([from, to], stone) in runs(places, |place| place.edge == Edge::Stone) {
        let between = from > 0 && to < count && {
            let beside = [&places[from - 1], &places[to]];
            beside.into_iter().all(|place| place.edge == Edge::Rail)
        };
        let part = &mut places[from..to];
        let fit = part
            .iter()
            .all(|place| place.fits && place.over == f32::MIN);
        if stone && between && fit && length(part) < NARROW_M {
            part.iter_mut().for_each(rail);
        }
    }
}

/// Behind the stone parapet of another wall, as high as its own, a rail has no view.
fn hide(plans: &mut [Vec<Place>], legs: &[Vec<Leg>]) {
    let ends = |wall: usize, place: &Place| {
        let leg = &legs[wall][place.leg];
        place.span.map(|share| leg.at(share, 0.0))
    };
    let mut stones = Vec::new();
    for (wall, places) in plans.iter().enumerate() {
        let open = |place: &Place| place.edge != Edge::Kerb && place.open;
        for ([from, to], open) in runs(places, open) {
            let part = &places[from..to];
            // One sees through a rail.
            if open && length(part) >= LEAST_RAIL_M {
                continue;
            }
            let high = part.iter().filter(|place| place.edge != Edge::Kerb);
            stones.extend(high.map(|place| {
                let top = place.ground[0].max(place.ground[1]) + PARAPET_M;
                (wall, ends(wall, place), top)
            }));
        }
    }
    for (wall, places) in plans.iter_mut().enumerate() {
        for place in places.iter_mut().filter(|place| place.open) {
            let leg = &legs[wall][place.leg];
            let from = leg.at((place.span[0] + place.span[1]) * 0.5, 0.0);
            let sight = [from, from - leg.way().perp() * VIEW_M as f64];
            let least = place.ground[0].max(place.ground[1]) + SHUT_M[1];
            let shut = stones.iter().any(|&(other, stone, top)| {
                let far = 2.0 * VIEW_M as f64;
                top > least
                    && other != wall
                    && stone[0].distance_squared(from) < far * far
                    && cross(sight, stone)
            });
            place.open = !shut;
        }
    }
}

/// Let the height of a parapet change little by little, and that of the low stone. A stone
/// over a step of the ground is level and high over the lower side of it already.
fn ease(places: &mut [Place]) {
    let last = places.len() - 1;
    let mut follow = |i: usize, before: usize| {
        let edges = [i, before].map(|i| places[i].edge);
        let [a, b] = places[i].ground;
        if !edges.contains(&Edge::Kerb) && (b - a).abs() <= JUMP_M {
            let least = places[before].height - CHANGE_M[0];
            places[i].height = places[i].height.max(least);
        }
        if edges == [Edge::Rail; 2] {
            let least = places[before].low - CHANGE_M[1];
            places[i].low = places[i].low.max(least);
        }
    };
    (1..=last).for_each(|i| follow(i, i - 1));
    (0..last).rev().for_each(|i| follow(i, i + 1));
}

/// Where a wall with a kerb and one with a parapet meet, the kerb may be up to a metre
/// higher than the street that the parapet stands over. There it is stone, and as high
/// over the kerb.
fn over_kerbs(plans: &mut [Vec<Place>], legs: &[Vec<Leg>]) {
    let ends = |wall: usize, place: &Place| {
        let leg = &legs[wall][place.leg];
        place.span.map(|share| leg.at(share, 0.0))
    };
    let mut kerbs = Vec::new();
    for (wall, places) in plans.iter().enumerate() {
        let low = places.iter().filter(|place| place.edge == Edge::Kerb);
        kerbs.extend(low.map(|place| (wall, ends(wall, place), place.ground.map(|y| y + KERB_M))));
    }
    for (wall, places) in plans.iter_mut().enumerate() {
        for place in places.iter_mut().filter(|place| place.edge != Edge::Kerb) {
            let [a, b] = ends(wall, place);
            for &(other, [c, d], tops) in &kerbs {
                if other == wall || a.distance_squared(c) > 16.0 {
                    continue;
                }
                let here = [away(a, c, d), away(b, c, d)];
                let there = [away(c, a, b), away(d, a, b)];
                let near = here.into_iter().chain(there).fold(f64::MAX, f64::min);
                // The street and the kerb where they are next to each other.
                let street = place.ground[usize::from(here[1] < here[0])];
                let kerb = tops[usize::from(there[1] < there[0])];
                let [least, most] = OVER_KERB_M;
                if near < BY_KERB_M && (least..most).contains(&(kerb - street)) {
                    place.over = place.over.max(tops[0].max(tops[1]) + PARAPET_M);
                    place.open = false;
                }
            }
        }
    }
}

/// The buttresses of one straight part: how far along it, and how large.
fn props(leg: &Leg, places: &[Place], town: &Town, others: &[[DVec2; 2]]) -> Vec<(f64, [f64; 2])> {
    if leg.length() < LEAST_BAY_M {
        return Vec::new();
    }
    let count = (leg.length() / BAY_M).round().max(1.0);
    let fits = |k: usize| {
        let share = (k as f64 + 0.5) / count;
        let place = places.iter().find(|place| share <= place.span[1])?;
        if place.fall[0] < PROPPED_M || place.edge == Edge::Kerb {
            return None;
        }
        let size = if place.fall[0] < GREAT_M {
            BUTTRESS_M
        } else {
            GREAT_BUTTRESS_M
        };
        let out = -leg.way().perp();
        let middle = leg.at(share, 0.0);
        let upper = leg.highest(share, [town.ground; 2]);
        let front = middle + out * (HALF_M + size[1]);
        let clear = others.iter().all(|&[a, b]| away(front, a, b) > CLEAR_M);
        // The ground round its foot, as far as a body beside it.
        let foot = [-1.0, 0.0, 1.0].into_iter().flat_map(|along| {
            [0.1, 0.7, 1.3].map(|far| middle + leg.way() * along + out * (HALF_M + far))
        });
        let [low, high] = foot
            .map(|p| (town.ground)(p.as_vec2()))
            .fold([f32::MAX, f32::MIN], |[low, high], y| {
                [low.min(y), high.max(y)]
            });
        // Nothing opposite it, neither a house nor a wall that may have its own.
        let free = [-0.5, 0.0, 0.5].into_iter().all(|part| {
            let from = middle + leg.way() * (size[0] * part);
            let sight = [from, from + out * PASS_M as f64];
            town.view(from, out, upper, PASS_M) == PASS_M
                && !others.iter().any(|&other| cross(sight, other))
        });
        // The ground does not tell of a stair.
        let [beside, before] = [size[0] * 0.5 + STAIR_M[0], size[1] + STAIR_M[1]];
        let climbed = [-beside, 0.0, beside].into_iter().any(|along| {
            [0.2, before * 0.5, before].into_iter().any(|far| {
                let at = middle + leg.way() * along + out * (HALF_M + far);
                town.climbed(at)
            })
        });
        let good = clear && free && !climbed && high - low < EVEN_M;
        good.then_some((share * leg.length(), size))
    };
    (0..count as usize).filter_map(fits).collect()
}

/// The stones along one of the walls, each with a kerb or a parapet.
fn plan(walls: &[TerraceWall], number: usize, legs: &[Leg], town: &Town) -> Vec<Place> {
    let others = walls.iter().enumerate();
    let others = others.filter(|&(other, _)| other != number);
    let others: Vec<&[Xz]> = others.map(|(_, other)| other.line.as_slice()).collect();
    let mut places: Vec<Place> = Vec::new();
    for (i, leg) in legs.iter().enumerate() {
        let spans = divide(i, leg, &stops(leg, &others)).into_iter();
        places.extend(spans.map(|span| Place::new(i, leg, span, town)));
    }
    if length(&places) < STUB_M && places.iter().all(|place| place.step < FALL_M) {
        for place in &mut places {
            place.edge = Edge::Kerb;
        }
    }
    choose(&mut places);
    places
}

/// The highest of the other walls that come so near a place, each with its top as it is
/// there. `from` is the way back along the wall that ends there. From its lower side a wall
/// with a rail has only the low stone to end at.
fn beside(
    pieces: &[Vec<Piece>],
    legs: &[Vec<Leg>],
    number: usize,
    [at, from]: [DVec2; 2],
    reach: f64,
) -> f32 {
    let mut highest = f32::MIN;
    for (other, (pieces, legs)) in pieces.iter().zip(legs).enumerate() {
        for piece in pieces.iter().filter(|_| other != number) {
            let leg = &legs[piece.leg];
            let [a, b] = piece.span.map(|share| leg.at(share, 0.0));
            if away(at, a, b) < reach {
                let below = from.dot(leg.way().perp()) < 0.0;
                let [y, z] = if below { piece.coping } else { piece.top };
                highest = highest.max(y + (z - y) * nearest(at, a, b) as f32);
            }
        }
    }
    highest
}

/// Fill the notches: a short piece of a parapet that is lower than what stands at both
/// its ends, be that of this wall or of another one, becomes as high as the lower of them.
fn notches(pieces: &mut [Vec<Piece>], legs: &[Vec<Leg>]) {
    for number in 0..pieces.len() {
        let own = &pieces[number];
        let mut to = 0;
        let mut found = Vec::new();
        for run in own.chunk_by(|a, b| !a.apart(b)) {
            let from = to;
            to += run.len();
            let long: f64 = run.iter().map(|piece| piece.length(&legs[number])).sum();
            if run[0].edge == Edge::Kerb || long >= NARROW_M {
                continue;
            }
            let next = [from.checked_sub(1), Some(to)].map(|i| own.get(i?));
            let ends = [&run[0], &run[run.len() - 1]];
            let stands = [0, 1].map(|end| match next[end] {
                Some(next) if next.edge == Edge::Kerb => f32::MIN,
                Some(next) => next.top[1 - end],
                None => {
                    let leg = &legs[number][ends[end].leg];
                    let at = leg.at(ends[end].span[end], 0.0);
                    let from = if end == 0 { leg.way() } else { -leg.way() };
                    beside(pieces, legs, number, [at, from], HALF_M + INTO_M)
                }
            });
            let level = stands[0].min(stands[1]);
            let top = run.iter().flat_map(|piece| piece.top);
            if level > top.fold(f32::MIN, f32::max) + NOTCH_M {
                found.push((from..to, level));
            }
        }
        for (run, level) in found {
            for piece in &mut pieces[number][run] {
                piece.raise(level);
                piece.course = false;
            }
        }
    }
}

/// Would the end of a parapet be in the air? It is neither at a house nor at anything
/// nearly as high. Where stone ends in the face of a lower wall, that is no fault.
fn free(
    walls: &[TerraceWall],
    pieces: &[Vec<Piece>],
    legs: &[Vec<Leg>],
    [number, end]: [usize; 2],
    town: &Town,
) -> bool {
    let own = &pieces[number];
    let piece = &own[if end == 0 { 0 } else { own.len() - 1 }];
    match walls[number].ends[end] {
        End::Post => true,
        End::House(_) if piece.edge != Edge::Rail => false,
        End::House(_) | End::On(_) => {
            let leg = &legs[number][piece.leg];
            let at = leg.at(piece.span[end], 0.0);
            let from = if end == 0 { leg.way() } else { -leg.way() };
            // This end can go on past the middle of the other wall, and that one may only
            // begin at the side of this.
            !town.built(at - from * INTO_M)
                && beside(pieces, legs, number, [at, from], 2.0 * HALF_M) < piece.top[end] - JUMP_M
        }
    }
}

/// A buttress: the straight part it stands at, how far along it, and how large.
type Prop = (usize, f64, [f64; 2]);

/// The pieces of every wall, each as its own ground has it, and where buttresses can stand.
fn measure(walls: &[TerraceWall], legs: &[Vec<Leg>], town: &Town) -> Vec<(Vec<Piece>, Vec<Prop>)> {
    let count = walls.len();
    let mut plans = Threads.each(count, |number| plan(walls, number, &legs[number], town));
    over_kerbs(&mut plans, legs);
    hide(&mut plans, legs);
    for places in &mut plans {
        rails(places);
        ease(places);
    }
    let lines: Vec<Vec<Xz>> = walls.iter().map(|wall| wall.line.clone()).collect();

    Threads.each(count, |number| {
        let (places, legs) = (&plans[number], &legs[number]);
        let piece = |place: &Place| {
            let kerb = place.edge == Edge::Kerb;
            let height = if kerb { KERB_M } else { place.height };
            let leg = &legs[place.leg];
            let street = |at: Vec2| town.street(at);
            let grounds: [Ground; 2] = [town.ground, &street];
            let mut piece = Piece::new(place.leg, leg, place.span, place.edge, height, grounds);
            if place.edge == Edge::Rail {
                piece.coping = piece.street.map(|y| y + place.low);
            }
            piece.course = !kerb && place.fall[0] >= GREAT_M;
            if place.over > piece.top[0].min(piece.top[1]) {
                piece.raise(place.over);
                piece.course = false;
            }
            // The rest of a wall beside a stair, with a kerb where the fall asks for more.
            if kerb && places.len() == 1 && place.fall[1] >= FALL_M {
                piece.alone();
            }
            piece
        };
        let pieces: Vec<Piece> = places.iter().map(piece).collect();

        let mut buttresses = Vec::new();
        for places in places.chunk_by(|a, b| a.leg == b.leg) {
            let part = places[0].leg;
            // Every other straight part, of this wall too.
            let others = lines.iter().enumerate().flat_map(|(wall, line)| {
                let all = parts(line).enumerate();
                all.filter(move |&(i, _)| (wall, i) != (number, part))
            });
            let others: Vec<[DVec2; 2]> = others.map(|(_, ends)| ends).collect();
            let props = props(&legs[part], places, town, &others).into_iter();
            buttresses.extend(props.map(|(along, size)| (part, along, size)));
        }
        (pieces, buttresses)
    })
}

/// The stone of all the walls on the ground as it is with them in it. They get their
/// buttresses, and the kerbs are its `floors`.
pub(super) fn stone(walls: &mut [TerraceWall], town: &Town) -> Stone {
    let legs: Vec<Vec<Leg>> = walls.iter().map(TerraceWall::legs).collect();
    let measured = measure(walls, &legs, town).into_iter();
    let (mut pieces, buttresses): (Vec<Vec<Piece>>, Vec<Vec<Prop>>) = measured.unzip();
    notches(&mut pieces, &legs);
    for (pieces, legs) in pieces.iter_mut().zip(&legs) {
        even(pieces, legs);
    }
    let mut stone = Stone::default();
    for (wall, (pieces, legs)) in walls.iter().zip(pieces.iter().zip(&legs)) {
        let long: f64 = pieces.iter().map(|piece| piece.length(legs)).sum();
        if long < NARROW_M && pieces.iter().all(|piece| piece.edge == Edge::Stone) {
            let last = pieces.len() - 1;
            let ends = [wall.line[0], wall.line[wall.line.len() - 1]].map(DVec2::from_array);
            let tops = [pieces[0].top[0], pieces[last].top[1]];
            stone.piers.extend(ends.into_iter().zip(tops));
        }
    }
    for (number, buttresses) in buttresses.into_iter().enumerate() {
        let free = [0, 1].map(|end| free(walls, &pieces, &legs, [number, end], town));
        let (wall, legs) = (&mut walls[number], &legs[number]);
        wall.buttresses.clear();
        let others = stone.posts.len();
        wall.build(&mut stone, legs, &pieces[number], free);
        for (part, along, size) in buttresses {
            let leg = &legs[part];
            let middle = leg.at(along / leg.length(), 0.0);
            let [inside, room] = BY_POST_M;
            let near = inside..(size[0] + POST_M) * 0.5 + room;
            let mut posts = stone.posts[others..].iter();
            if !posts.any(|(post, _)| near.contains(&post.distance(middle))) {
                stone.buttress(leg, along, size, town.ground);
                wall.buttresses.push((part, along));
            }
        }
    }
    stone
}

/// The walls of the terraced city. `ground` is its streets and squares, with the steps
/// between the terraces. It gives the heads of the posts back, for the lanterns.
pub(in crate::city) fn build(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    materials: &CityMaterials,
    collision: &mut CollisionWorld,
    plan: &CityPlan,
    ground: Shared,
) -> Vec<Vec3> {
    let houses = houses(plan);
    let mut walls = walls(terrain::walls(), &houses);
    let stairs = terrain::stairs();
    let mut stone = stone(
        &mut walls,
        &Town::new(&houses, ground).with(stairs, terrain::shoulders()),
    );
    let rails = flights::rails(&mut stone, stairs, ground);
    let sides = sides::rails(&mut stone, stairs, ground);
    // A kerb is only stepped up on when it comes before the walls.
    for solid in stone.floors.iter().chain(&stone.solids) {
        stop(collision, solid);
    }
    debug!(
        "TERRACE_TOWN walls={} rails={rails} sides={sides} buttresses={} kerbs={} solids={}",
        walls.len(),
        walls
            .iter()
            .map(|wall| wall.buttresses.len())
            .sum::<usize>(),
        stone.floors.len(),
        stone.solids.len()
    );
    let heads = stone.heads();
    stone.show(commands, assets, materials, "Terrace");
    heads
}
