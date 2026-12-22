//! Raised ground beside a street, and level platforms on a slope.
//!
//! Both change the height of ordinary ground without adding a second top.
use super::geometry::*;
use super::{ErrorKind, SurfaceError, Xz};
use std::collections::BTreeMap;

/// A wall this close to the edge of the raised ground closes that edge.
const REACH: f64 = 0.01;
/// Shorter openings are only rounding between two outlines.
const LEAST: f64 = 0.02;
/// Two feet this close carry on as one.
const JOIN: f64 = 0.03;
const CELL: f64 = 8.0;

/// Ground at a fixed rise above the street, which comes down to it at every
/// opening.
///
/// An edge is shut where something solid stands against it: a kerb, a house
/// or the side of a ramp. Every other part of the outline is a foot. The rise
/// at a point is its share of `run_m` from the nearest foot, so it is zero on
/// the foot itself, and no steeper than rise over run anywhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Margin {
    rise_m: f64,
    run_m: f64,
    rects: Vec<[Xz; 2]>,
    feet: Vec<[Xz; 2]>,
    ends: Vec<Xz>,
    /// Rectangles and feet by raster cell.
    cells: BTreeMap<[i32; 2], [Vec<u32>; 2]>,
}

fn cell(p: Xz) -> [i32; 2] {
    p.map(|v| (v / CELL).floor() as i32)
}

/// Where the line on which coordinate `k` is `at` runs inside a ring.
fn across(ring: &[Xz], k: usize, at: f64) -> Vec<[f64; 2]> {
    let j = 1 - k;
    let mut cuts: Vec<f64> = sides(ring)
        .filter(|(a, b)| (a[k] > at) != (b[k] > at))
        .map(|(a, b)| a[j] + (b[j] - a[j]) * ((at - a[k]) / (b[k] - a[k])))
        .collect();
    cuts.sort_by(f64::total_cmp);
    cuts.chunks_exact(2).map(|w| [w[0], w[1]]).collect()
}

/// What the intervals leave of a span.
fn open([lo, hi]: [f64; 2], mut shut: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    shut.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut left = Vec::new();
    let mut from = lo;
    for [a, b] in shut.into_iter().chain([[hi, hi]]) {
        let to = a.min(hi);
        if to - from > LEAST {
            left.push([from, to]);
        }
        from = from.max(b);
    }
    left
}

impl Margin {
    /// `rects` are the raised ground as [low, high] corners. They may share
    /// edges or overlap. `solids` are the outlines that can shut an edge.
    pub fn new(
        rise_m: f64,
        run_m: f64,
        rects: &[[Xz; 2]],
        solids: &[&[Xz]],
    ) -> std::result::Result<Self, SurfaceError> {
        let err = SurfaceError::new(ErrorKind::InvalidProfile);
        if !rise_m.is_finite() || !run_m.is_finite() || run_m <= 0.0 {
            return Err(err);
        }
        for &[lo, hi] in rects {
            if !finite(lo) || !finite(hi) || lo[0] >= hi[0] || lo[1] >= hi[1] {
                return Err(err.at(lo));
            }
        }
        let mut feet = Vec::new();
        for [lo, hi] in rects {
            for k in 0..2 {
                let j = 1 - k;
                for (at, beyond) in [(lo[k], lo[k] - REACH), (hi[k], hi[k] + REACH)] {
                    let mut shut: Vec<_> = rects
                        .iter()
                        .filter(|r| r[0][k] < beyond && beyond < r[1][k])
                        .map(|r| [r[0][j], r[1][j]])
                        .collect();
                    shut.extend(solids.iter().flat_map(|ring| across(ring, k, beyond)));
                    for part in open([lo[j], hi[j]], shut) {
                        feet.push(part.map(|v| {
                            let mut p = [at; 2];
                            p[j] = v;
                            p
                        }));
                    }
                }
            }
        }
        let near = |p: Xz, foot: &[Xz; 2]| foot.iter().any(|&q| length(sub(p, q)) < JOIN);
        let ends = feet
            .iter()
            .flatten()
            .copied()
            .filter(|&p| feet.iter().filter(|foot| near(p, foot)).count() == 1)
            .collect();
        let mut cells: BTreeMap<_, [Vec<u32>; 2]> = BTreeMap::new();
        for (kind, list, reach) in [(0, rects, REACH), (1, &feet[..], run_m + REACH)] {
            for (i, &[a, b]) in list.iter().enumerate() {
                let [x0, z0] = cell([0, 1].map(|k| a[k].min(b[k]) - reach));
                let [x1, z1] = cell([0, 1].map(|k| a[k].max(b[k]) + reach));
                for x in x0..=x1 {
                    for z in z0..=z1 {
                        cells.entry([x, z]).or_default()[kind].push(i as u32);
                    }
                }
            }
        }
        Ok(Self {
            rise_m,
            run_m,
            rects: rects.to_vec(),
            feet,
            ends,
            cells,
        })
    }

    /// The open edges, where the raised ground is level with the street.
    pub fn feet(&self) -> &[[Xz; 2]] {
        &self.feet
    }

    /// Where a foot stops at something solid. The rise fans out from there.
    pub fn ends(&self) -> &[Xz] {
        &self.ends
    }

    /// Height above the ground below. Zero outside the raised ground.
    pub fn rise(&self, p: Xz) -> f64 {
        let Some([rects, feet]) = self.cells.get(&cell(p)) else {
            return 0.0;
        };
        // A wall may stand a few millimetres outside. It meets the same edge.
        let near = |reach: f64| {
            rects.iter().find_map(|&i| {
                let [lo, hi] = self.rects[i as usize];
                let q = [0, 1].map(|k| p[k].clamp(lo[k], hi[k]));
                (length(sub(p, q)) <= reach).then_some(q)
            })
        };
        let Some(q) = near(0.0).or_else(|| near(REACH)) else {
            return 0.0;
        };
        let far = feet
            .iter()
            .map(|&i| {
                let [a, b] = self.feet[i as usize];
                project(q, a, b).1
            })
            .fold(f64::INFINITY, f64::min);
        self.rise_m * (far / self.run_m).min(1.0)
    }
}

/// A level platform on sloping ground, at the height of its centre or lower.
///
/// The ground around it is moved by the difference at the nearest point of
/// its edge, fading to nothing over `reach_m`. On an even slope s, half as
/// wide as c along it, the steepest ground is then s (1 + c / reach). The
/// blend of a Pad takes the difference at the point itself, which gives up to
/// s (2 + c / reach).
///
/// `StreetSurface::build_gentle` makes the same ground around a Pad with the
/// same outline and height and `reach_m` as its blend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Platform {
    pub lo: Xz,
    pub hi: Xz,
    /// How far the level is below the ground at the centre.
    pub drop_m: f64,
    pub reach_m: f64,
}

impl Platform {
    pub fn outline(&self) -> [Xz; 4] {
        let ([x0, z0], [x1, z1]) = (self.lo, self.hi);
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
    }

    pub fn world_y(&self, ground: impl Fn(Xz) -> Option<f64>) -> Option<f64> {
        Some(ground(lerp(self.lo, self.hi, 0.5))? - self.drop_m)
    }

    /// What to add to the ground at a point. Zero from `reach_m` outwards.
    pub fn shift(&self, p: Xz, ground: impl Fn(Xz) -> Option<f64>) -> Option<f64> {
        self.shift_between(&[], p, ground)
    }

    /// The same between walls, each a convex ring in positive order: nothing
    /// where one of them stands in the way.
    pub fn shift_between(
        &self,
        walls: &[[Xz; 4]],
        p: Xz,
        ground: impl Fn(Xz) -> Option<f64>,
    ) -> Option<f64> {
        let q = [0, 1].map(|k| p[k].clamp(self.lo[k], self.hi[k]));
        let far = length(sub(p, q));
        if far > 0.0 && (far >= self.reach_m || walls.iter().any(|wall| goes_through(wall, p, q))) {
            return Some(0.0);
        }
        let share = if far == 0.0 {
            1.0
        } else {
            1.0 - far / self.reach_m
        };
        Some((self.world_y(&ground)? - ground(q)?) * share)
    }
}
