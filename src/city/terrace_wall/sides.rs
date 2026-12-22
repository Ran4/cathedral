//! The rails of the stairs with a side that is open over a lower street.
//!
//! Most stairs have a wall, a house or stones beside them, or a street that climbs as they
//! do. Where there is nothing, and a body would fall a metre, an oak rail goes along the
//! steps. It is bolted to the side of the stair. So the steps are as wide as before, and
//! the paths over them stay where they are.

use super::*;
use cathedral_sim::terrain::{self, Stair};

/// From this fall on a side is not left open, as with the walls.
const FALL_M: f32 = 1.0;
/// What stands so high over the steps is as good as a wall.
const STANDS_M: f32 = 0.5;
/// A body that has gone over the side has the ground under it so far out.
const OUT_M: [f64; 5] = [0.05, 0.2, 0.35, 0.5, 0.7];
const EVERY_M: f64 = 0.1;
/// The rail goes so far into the stone that it ends at.
const INTO_POST_M: f64 = 0.08;
/// From rod to rod, more or less. Every third is a post.
const ROD_M: f64 = 0.37;
/// The beam that they stand on is so far below the slope of the steps. That is more than
/// half a riser, so that nobody on the steps stands on it.
const BEAM_M: f32 = 0.1;

/// The left or the right side of a stair, for whoever goes up.
struct Side<'a> {
    stair: &'a Stair,
    right: bool,
}

impl Side<'_> {
    fn edge(&self, along: f64) -> f64 {
        let share = (along / self.stair.length()).clamp(0.0, 1.0);
        self.stair.reach(share)[usize::from(self.right)]
    }

    /// A place so far up the stair and so far out from its steps.
    fn at(&self, along: f64, out: f64) -> DVec2 {
        let out = if self.right { out } else { -out };
        DVec2::from_array(self.stair.place(along, self.edge(along) + out))
    }

    /// The slope through the middle of the steps.
    fn slope(&self, along: f64) -> f32 {
        let share = (along / self.stair.length()).clamp(0.0, 1.0);
        self.stair.at(share, self.edge(along)) as f32
    }

    /// How far a body falls there, if nothing stands beside the steps.
    fn fall(&self, along: f64, solids: &[&Solid], ground: Ground) -> Option<f32> {
        let slope = self.slope(along);
        let mut street = f32::MIN;
        for out in OUT_M {
            let p = self.at(along, out);
            let there = solids.iter().filter(|solid| {
                let plan = solid.0.map(|corner| corner.map(f64::from));
                town::inside(&plan, p)
            });
            let top = there.map(|solid| solid.1[1]).fold(f32::MIN, f32::max);
            if top > slope + STANDS_M {
                return None;
            }
            let steps = terrain::stone(p.to_array()).map_or(f32::MIN, |y| y as f32);
            street = street.max(top).max(steps).max(ground(p.as_vec2()));
        }
        Some(slope - street)
    }

    /// From where to where it needs a rail: from a step before the fall is too deep, and up
    /// to what stands there or to the street above.
    fn open(&self, solids: &[&Solid], ground: Ground) -> Option<[f64; 2]> {
        let long = self.stair.length();
        let count = (long / EVERY_M) as usize;
        let falls = (0..=count).map(|i| self.fall(i as f64 * EVERY_M, solids, ground));
        let falls: Vec<Option<f32>> = falls.collect();
        let deep = |fall: &Option<f32>| fall.is_some_and(|fall| fall >= FALL_M);
        let first = falls.iter().position(deep)?;
        let last = falls.iter().rposition(deep)?;
        let stands = falls[last..].iter().position(Option::is_none);
        let to = stands.map_or(long, |k| (last + k) as f64 * EVERY_M + INTO_POST_M);
        let tread = long / f64::from(self.stair.steps);
        let from = first as f64 * EVERY_M - tread;
        Some([from.max(0.0), to.min(long)])
    }

    fn rail(&self, stone: &mut Stone, [from, to]: [f64; 2], seed: usize) {
        // The stair is on the upper side of this line, and the rail between the two.
        let ends = if self.right { [to, from] } else { [from, to] };
        let joints = ends.map(|along| self.at(along, RAIL[1]));
        let across = (joints[1] - joints[0]).normalize().perp();
        let leg = Leg(joints.map(|at| Joint { at, across }));
        let share = |along: f64| (along - ends[0]) / (ends[1] - ends[0]);
        for (over, seed) in [(PARAPET_M, seed), (-BEAM_M, seed + 1)] {
            let tops = ends.map(|along| self.slope(along) + over);
            stone.grip(&leg, [0.0, 1.0], tops, seed);
        }
        let [rod, post, _] = UPRIGHTS.map(|(_, thick)| thick);
        let first = from + post * 0.5;
        let count = ((to - first) / ROD_M).round().max(1.0) as usize;
        for i in 0..count {
            let along = first + (to - first) * i as f64 / count as f64;
            let slope = self.slope(along);
            let y = [slope - BEAM_M, slope + PARAPET_M - RAIL_THICK_M];
            let thick = if i % 3 == 0 { post } else { rod };
            stone.upright(&leg, share(along), thick, y);
        }
        // Rail and beam stop a body, both level beside every step.
        let tread = self.stair.length() / f64::from(self.stair.steps);
        for step in 0..=self.stair.steps {
            let middle = f64::from(step) * tread;
            let [a, b] = [-0.5, 0.5].map(|half| (middle + tread * half).clamp(from, to));
            if b <= a {
                continue;
            }
            let [s, t] = [a, b].map(share);
            let plan = leg.solid([s.min(t), s.max(t)], RAIL);
            let (low, floor) = (self.slope(a) - RAIL_THICK_M, self.slope(middle));
            let rail = [low + PARAPET_M, floor + PARAPET_M];
            stone.solids.push((plan, rail));
            stone.solids.push((plan, [low - BEAM_M, floor - 0.01]));
        }
    }
}

/// The sides that are open over too deep a fall beside these walls, and from where to
/// where. A stair that climbs along a wall has a rail of its own.
fn open<'a>(stone: &Stone, stairs: &'a [Stair], ground: Ground) -> Vec<(Side<'a>, [f64; 2])> {
    let climbs = flights::climbs(stairs);
    let mut found = Vec::new();
    for stair in stairs.iter().filter(|stair| stair.steps > 0) {
        if climbs.iter().any(|climb| climb.flight == stair) {
            continue;
        }
        let [lo, hi] = bounds(stair.outline().map(|p| DVec2::from_array(p).as_vec2()));
        let solids = stone.solids.iter().chain(&stone.floors);
        let near = solids.filter(|solid| {
            let [low, high] = bounds(solid.0.map(Vec2::from_array));
            low.cmple(hi + 1.0).all() && high.cmpge(lo - 1.0).all()
        });
        let near: Vec<&Solid> = near.collect();
        for right in [false, true] {
            let side = Side { stair, right };
            if let Some(reach) = side.open(&near, ground) {
                found.push((side, reach));
            }
        }
    }
    found
}

/// Give all of them a rail, and tell how many those are.
pub(super) fn rails(stone: &mut Stone, stairs: &[Stair], ground: Ground) -> usize {
    let open = open(stone, stairs, ground);
    for (number, (side, reach)) in open.iter().enumerate() {
        side.rail(stone, *reach, 8500 + 10 * number);
    }
    open.len()
}
