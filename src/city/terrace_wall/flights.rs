//! The rails of the stairs that climb along a wall.
//!
//! Such a flight has the wall at one side, and at its head a landing beside an opening
//! in the wall. Through that one comes out on the terrace. The other side of the flight
//! and the far end of the landing are open, over the street that the stair came from. An
//! oak rail goes there from a stone post at the foot, up along the treads and round the
//! landing to the wall.

use super::*;
use cathedral_sim::terrain::Stair;

/// What an opening leaves beside a landing for the post at the end of the wall, and how
/// far that post stands out over it.
const ROOM_M: f64 = 0.31;
const PROUD_M: f64 = POST_M * 0.5 - HALF_M;
/// How far a rail and a wall go into the stone that they end at.
const INTO_POST_M: f64 = 0.08;
/// A stone post is this much higher than the rail that comes to it.
const OVER_RAIL_M: f32 = 0.05;
/// The post at the foot stands on the first treads, for the street beside it can be
/// narrow. It goes so far out over their ends.
const FOOT_OUT_M: f64 = 0.1;
/// From rod to rod under a level rail, more or less. Every third is a post.
const ROD_M: f64 = 0.37;
/// The flags of a landing over its stone.
const FLAGS_M: f32 = 0.024;
/// Stone in the slits beside the treads and before the landing. It goes so far in under
/// the one and into the other, and ends so far below what is seen of them.
const UNDER_M: f64 = 0.07;
const BELOW_M: f32 = 0.01;
/// The front of a tread stands a little behind its line, and this stone behind that.
const BEHIND_M: f64 = 0.02;
/// The slab of a landing.
const SLAB_M: f32 = 0.12;
/// A side of the landing that goes on straight from that of the flight is the open one.
const FLUSH_M: f64 = 0.1;

/// A flight along a wall with the landing at its head. Places are given by how far up
/// the flight they are, and how far out from its middle to the open side.
pub(super) struct Climb<'a> {
    pub flight: &'a Stair,
    /// 1 if the open side is on the right of the way up, and -1 on the left.
    pub open: f64,
    /// The end of the treads at the open side and at the wall, and of the landing in the
    /// wall.
    pub edge: f64,
    pub treads: f64,
    pub inner: f64,
    /// From where to where the landing goes.
    pub landing: [f64; 2],
}

/// The flights that have a landing which reaches into a wall.
pub(super) fn climbs(stairs: &[Stair]) -> Vec<Climb<'_>> {
    let landings = stairs.iter().filter(|stair| stair.steps == 0);
    let climb = |landing: &Stair| {
        let away =
            |stair: &Stair| DVec2::from_array(stair.head).distance(DVec2::from_array(landing.foot));
        let flights = stairs.iter().filter(|stair| stair.steps > 0);
        let flight = flights.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let corners = landing.outline().map(|p| flight.local(p));
        let ends = |k: usize| {
            let all = corners.map(|corner| corner[k]);
            [f64::min, f64::max].map(|pick: fn(f64, f64) -> f64| all.into_iter().reduce(pick))
        };
        let ([from, to], [left, right]) = (ends(0), ends(1));
        let (left, right) = (left?, right?);
        let [first, second] = flight.sides[1];
        let (open, edge, treads, inner) = if (right - second).abs() < FLUSH_M {
            (1.0, second, first, left)
        } else if (left - first).abs() < FLUSH_M {
            (-1.0, -first, -second, -right)
        } else {
            return None;
        };
        Some(Climb {
            flight,
            open,
            edge,
            treads,
            inner,
            landing: [from?, to?],
        })
    };
    landings.filter_map(climb).collect()
}

impl Climb<'_> {
    pub fn at(&self, along: f64, out: f64) -> DVec2 {
        DVec2::from_array(self.flight.place(along, out * self.open))
    }

    /// The slope through the middle of every tread, and the landing after it.
    fn slope(&self, along: f64) -> f32 {
        let share = (along / self.flight.length()).clamp(0.0, 1.0);
        self.flight.at(share, self.edge * self.open) as f32
    }

    /// The tops of the rail: over the lower street as high as a parapet, and so over the
    /// middle of every tread.
    fn top(&self, along: f64) -> f32 {
        self.slope(along) + PARAPET_M
    }

    /// The line that a rail stands beside, with the stair on its upper side. The two
    /// places are in the order of the way up and round the landing.
    fn leg(&self, ends: [DVec2; 2]) -> Leg {
        let [a, b] = if self.open > 0.0 {
            [ends[1], ends[0]]
        } else {
            ends
        };
        let across = (b - a).normalize().perp();
        Leg([a, b].map(|at| Joint { at, across }))
    }

    /// The same share of such a line, from its other end if it had to be turned.
    fn share(&self, share: f64) -> f64 {
        if self.open > 0.0 { 1.0 - share } else { share }
    }

    fn span(&self, reach: [f64; 2]) -> [f64; 2] {
        let [a, b] = reach.map(|share| self.share(share));
        [a.min(b), a.max(b)]
    }

    /// The rail over the treads from the post on, with a rod or a post of oak on each. What
    /// stops a body is level over every tread, as the tread is.
    fn over_treads(&self, stone: &mut Stone, line: f64, start: f64, seed: usize) {
        let long = self.flight.length();
        let tread = long / f64::from(self.flight.steps);
        let leg = self.leg([self.at(start, line), self.at(long, line)]);
        let share = |along: f64| (along - start) / (long - start);
        let [low, high] = [start, long].map(|along| self.top(along));
        let ends = if self.open > 0.0 {
            [high, low]
        } else {
            [low, high]
        };
        stone.grip(&leg, [0.0, 1.0], ends, seed);
        for step in 0..=self.flight.steps {
            let middle = f64::from(step) * tread;
            let reach = [-0.5, 0.5].map(|half| (middle + tread * half).clamp(start, long));
            let [from, to] = reach;
            if to <= from {
                continue;
            }
            let floor = self.slope(middle);
            let low = self.top(from) - RAIL_THICK_M;
            let solid = leg.solid(self.span(reach.map(share)), RAIL);
            stone.solids.push((solid, [low, floor + PARAPET_M]));
            if from > start {
                let middle = (from + to) * 0.5;
                let y = [floor, self.top(middle) - RAIL_THICK_M];
                let thick = thick(step as usize);
                stone.upright(&leg, self.share(share(middle)), thick, y);
            }
        }
    }

    /// The rail along a side of the landing.
    fn over_landing(&self, stone: &mut Stone, ends: [DVec2; 2], seed: usize) {
        let leg = self.leg(ends);
        let floor = self.slope(self.flight.length());
        let top = floor + PARAPET_M;
        stone.grip(&leg, [0.0, 1.0], [top; 2], seed);
        let solid = leg.solid([0.0, 1.0], RAIL);
        stone.solids.push((solid, [top - RAIL_THICK_M, top]));
        let count = (leg.length() / ROD_M).round().max(1.0);
        for i in 0..count as usize {
            let share = (i as f64 + 0.5) / count;
            stone.upright(&leg, share, thick(i + 1), [floor, top - RAIL_THICK_M]);
        }
    }

    /// Stone from below the lowest ground around it. `reach` is from where to where it
    /// goes, up the flight and then out.
    fn plan(&self, reach: [[f64; 2]; 2], ground: Ground) -> ([Vec2; 4], [f64; 2], f32) {
        let [along, out] = reach;
        let half = [along, out].map(|[from, to]| (to - from) * 0.5);
        let middle = self.at((along[0] + along[1]) * 0.5, (out[0] + out[1]) * 0.5);
        let plan = square(middle, self.way(), half);
        let foot = plan.map(ground).into_iter().fold(f32::MAX, f32::min) - FOOT_M;
        (plan, half, foot)
    }

    fn way(&self) -> DVec2 {
        (self.at(1.0, 0.0) - self.at(0.0, 0.0)).normalize()
    }

    fn rail(&self, stone: &mut Stone, ground: Ground, seed: usize) {
        let long = self.flight.length();
        let [first, last] = self.landing;
        let floor = self.slope(long);
        // A rail stands on the last of the treads, flush with their ends.
        let line = self.edge + RAIL[0];
        let corner = last + RAIL[0];
        let half = POST_M * 0.5;
        let posts = [
            (half, self.edge + FOOT_OUT_M - half, self.top(POST_M)),
            (corner, line, floor + PARAPET_M),
        ];
        for (i, (along, out, top)) in posts.into_iter().enumerate() {
            let reach = [along, out].map(|middle| [middle - half, middle + half]);
            let (_, _, foot) = self.plan(reach, ground);
            let y = [foot, top + OVER_RAIL_M];
            let middle = self.at(along, out);
            let solid = post(&mut stone.copings, middle, self.way(), y, seed + i);
            stone.solids.push(solid);
        }

        let into = half - INTO_POST_M;
        // The face of the wall towards the lower street.
        let face = self.inner + 2.0 * HALF_M;
        self.over_treads(stone, line, POST_M - INTO_POST_M, seed + 2);
        let side = [self.at(long, line), self.at(corner - into, line)];
        self.over_landing(stone, side, seed + 3);
        let end = [
            self.at(corner, line - into),
            self.at(corner, face - INTO_POST_M),
        ];
        self.over_landing(stone, end, seed + 4);

        // The wall goes on from its post as far as the rail, and a little over it.
        let post_at = last + ROOM_M - PROUD_M;
        let along = [last - (RAIL[1] - RAIL[0]) - 0.01, post_at + INTO_POST_M];
        let (plan, half, foot) = self.plan([along, [self.inner, face]], ground);
        let terrace = along.into_iter().flat_map(|along| {
            BESIDE_M.map(|out| ground(self.at(along, self.inner - out).as_vec2()))
        });
        let top = terrace.fold(floor + OVER_RAIL_M, f32::max) + PARAPET_M;
        let bed = top - COPING_M;
        stone.faces.set_brush(FIELDSTONE);
        block(
            &mut stone.faces,
            plan,
            [[foot, bed]; 4],
            FIELDSTONE_M,
            seed + 5,
        );
        let middle = self.at((along[0] + along[1]) * 0.5, (self.inner + face) * 0.5);
        let coping = square(middle, self.way(), half.map(|half| half + LIP_M));
        block(
            &mut stone.copings,
            coping,
            [[bed, top]; 4],
            DRESSED_M,
            seed + 5,
        );
        stone.solids.push((plan.map(|p| p.to_array()), [foot, top]));

        // A sill closes the slit to the post on the other side of the opening.
        let post_at = first - ROOM_M + PROUD_M;
        let along = [post_at - INTO_POST_M, first];
        let (plan, _, foot) = self.plan([along, [self.inner, face]], ground);
        block(
            &mut stone.copings,
            plan,
            [[foot, floor + FLAGS_M]; 4],
            DRESSED_M,
            seed + 6,
        );
        stone
            .floors
            .push((plan.map(|p| p.to_array()), [foot, floor]));
        self.close(stone, ground, face, seed + 7);
    }

    /// Stone in the slit between the treads and the wall, and in the one before the
    /// landing.
    fn close(&self, stone: &mut Stone, ground: Ground, face: f64, seed: usize) {
        let long = self.flight.length();
        let tread = long / f64::from(self.flight.steps);
        let beside = [face - 0.02, self.treads + UNDER_M];
        let mut fill = |reach: [[f64; 2]; 2], level: f32, below: f32| {
            let (plan, _, foot) = self.plan(reach, ground);
            let y = [[foot, level - below]; 4];
            block(&mut stone.faces, plan, y, FIELDSTONE_M, seed);
            stone
                .floors
                .push((plan.map(|p| p.to_array()), [foot, level]));
        };
        // Each piece lies a little behind the front of its tread, whose end by the wall is
        // where it takes its height from. The last goes in under the landing.
        let under = self.landing[0] + UNDER_M;
        for step in 0..=self.flight.steps {
            let front = |step: u32| (f64::from(step) - 0.5) * tread + BEHIND_M;
            let from = if step == 0 { 0.0 } else { front(step) };
            let last = step == self.flight.steps;
            let to = if last { under } else { front(step + 1) };
            let share = f64::from(step) / f64::from(self.flight.steps);
            let level = self.flight.at(share, self.treads * self.open) as f32;
            fill([[from, to], beside], level, BELOW_M - FLAGS_M);
        }
        let along = [long - UNDER_M, under];
        let across = [self.treads + UNDER_M, self.edge - 0.02];
        fill([along, across], self.slope(long), SLAB_M);
    }
}

/// Every third upright is a post, the others are rods.
fn thick(number: usize) -> f64 {
    let [rod, post, _] = UPRIGHTS.map(|(_, thick)| thick);
    if number % 3 == 2 { post } else { rod }
}

/// The rails of all these stairs that climb along a wall, and how many those are.
pub(super) fn rails(stone: &mut Stone, stairs: &[Stair], ground: Ground) -> usize {
    let climbs = climbs(stairs);
    for (number, climb) in climbs.iter().enumerate() {
        climb.rail(stone, ground, 8000 + 10 * number);
    }
    climbs.len()
}
