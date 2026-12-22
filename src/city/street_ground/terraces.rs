//! What the walls of the terraced city change in its ground.
//!
//! Each wall is a hole as wide as the wall, so the street ends at its foot and
//! goes on at its top. On the west bank of the Cut the walls stand between the
//! street and the houses. A ramp or a water stair that ran into one is left
//! out, and the kerb and the flags go on there.

use super::*;
use crate::city::{CUT_BREAK_RAMP_RUN_M, cut_furniture_flag_gaps, terrace_wall::town};

#[cfg(test)]
mod tests;

/// The bank behind the head of a ramp, for whoever comes up it.
const RAMP_ROOM_M: f32 = 1.0;
/// From the kerb line to the far edge of a water stair's landing.
const LANDING_M: f32 = 3.45;
/// A piece of a flag smaller than this is not drawn.
const LEAST_M2: f64 = 1e-6;

/// These two of [LEVELS] have less room, since a wall stands at a corner of the
/// Three-Curb and along the north side of the Dawn Bearer.
const BESIDE_WALLS: [(usize, [f32; 2], [f64; 2]); 2] = [
    (0, [-91.7, 116.2], [8.0, 8.0]),
    (2, [-72.0, 190.925], [10.0, 6.55]),
];

/// The street rises towards all three ramps of the east bank. They are then
/// below the slope of 0.16.
pub(super) const LONGER_RAMPS: &[LongerRamp] = &[
    (CutBank::East, 215.1, 0.10),
    (CutBank::East, 137.8, 0.10),
    (CutBank::East, -198.3, 0.04),
];

/// A way through the kerb: what it is, its bank and its place along the Cut.
pub(super) type Opening = (CutProp, CutBank, f32);

/// The holes of the walls, with what the ground meets along each side.
pub(super) fn holes(houses: &[House<'_>]) -> Vec<(Quad, [EdgeKind; 4])> {
    let houses: Vec<_> = houses.iter().map(|house| house.xz.to_vec()).collect();
    town::holes(cathedral_sim::terrain::walls(), &houses)
}

pub(super) fn levels() -> [Level; LEVELS.len()] {
    let mut levels = LEVELS;
    for (place, centre, size) in BESIDE_WALLS {
        (levels[place].0, levels[place].1) = (centre, size);
    }
    levels
}

fn meet([lo, hi]: [Xz; 2], [low, high]: [Xz; 2]) -> bool {
    (0..2).all(|k| lo[k] < high[k] && low[k] < hi[k])
}

/// The openings in the kerb that the walls leave no room for.
pub(super) fn shut(walls: &[Quad]) -> Vec<Opening> {
    let in_a_wall = |&(prop, bank, z): &Opening| {
        let reach = match prop {
            CutProp::KerbBreak => CUT_BREAK_RAMP_RUN_M + RAMP_ROOM_M,
            CutProp::WaterStair => LANDING_M,
            _ => return false,
        };
        let Some((a, b)) = prop.kerb_gap() else {
            return false;
        };
        let line = bank.kerb_x();
        let far = line + bank.outward() * reach;
        let place = bounds(&quad([line.min(far), line.max(far)], [z + a, z + b]));
        walls.iter().any(|wall| meet(place, bounds(wall)))
    };
    CUT_FURNITURE.into_iter().filter(in_a_wall).collect()
}

/// The kerb that goes on where an opening is shut.
pub(super) fn kerb(shut: &[Opening]) -> impl Iterator<Item = CutKerbRun> {
    shut.iter().filter_map(|&(prop, bank, z)| {
        let (a, b) = prop.kerb_gap()?;
        Some(CutKerbRun {
            x: bank.kerb_x(),
            bank,
            z0: z + a,
            z1: z + b,
            laid: true,
        })
    })
}

/// The strips of flags that go on behind it.
pub(super) fn strips(plan: &CityPlan, shut: &[Opening]) -> Vec<[f32; 4]> {
    let mut strips = Vec::new();
    for &(_, bank, z) in shut {
        for x in lanes(bank).windows(2) {
            let from_kerb = [x[0], x[1]].map(|x| (x - bank.kerb_x()) * bank.outward());
            let gaps = cut_furniture_flag_gaps(bank, from_kerb[0].max(from_kerb[1]));
            let streets = cut_side_gaps(plan, x[0], x[1]);
            for gap in gaps.into_iter().filter(|&(a, b)| a < z && z < b) {
                let spans = subtract_gaps(gap, &streets);
                strips.extend(spans.into_iter().map(|(a, b)| [x[0], a, x[1], b]));
            }
        }
    }
    strips
}

fn area(ring: &[Xz]) -> f64 {
    let next = ring.iter().cycle().skip(1);
    let twice = ring
        .iter()
        .zip(next)
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1]);
    twice.sum::<f64>() * 0.5
}

/// The part of a convex outline to the left of the way from `a` to `b`.
fn left_of(ring: &[Xz], a: Xz, b: Xz) -> Vec<Xz> {
    let side = |p: Xz| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut part = Vec::new();
    for (&p, &q) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let (from, to) = (side(p), side(q));
        if from >= 0.0 {
            part.push(p);
        }
        if from * to < 0.0 {
            let share = from / (from - to);
            part.push([0, 1].map(|k| p[k] + (q[k] - p[k]) * share));
        }
    }
    part
}

/// What the walls leave of a flag, in convex parts. `None` if they leave all
/// of it.
pub(super) fn beside(walls: &[Quad], flag: Quad) -> Option<Vec<Vec<Xz>>> {
    let mut parts = vec![flag.to_vec()];
    let mut reached = false;
    let near = walls
        .iter()
        .filter(|wall| meet(bounds(&flag), bounds(wall)));
    for wall in near {
        let mut left = Vec::new();
        for whole in parts {
            let mut hidden = whole.clone();
            let mut clear = Vec::new();
            for i in 0..4 {
                let (a, b) = (wall[i], wall[(i + 1) % 4]);
                clear.push(left_of(&hidden, b, a));
                hidden = left_of(&hidden, a, b);
            }
            if area(&hidden) < LEAST_M2 {
                left.push(whole);
            } else {
                reached = true;
                left.extend(clear.into_iter().filter(|part| area(part) >= LEAST_M2));
            }
        }
        parts = left;
    }
    reached.then_some(parts)
}
