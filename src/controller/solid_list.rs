//! The static solids in the order they were added, and a grid that finds those near a
//! body or a ray.
//!
//! Of two solids that are hit at the same time the first one counts, so what the grid
//! finds comes in the order of the list. It leaves out only solids that cannot be hit,
//! and a sweep over the rest gives the same answer as one over all of them, to the bit.

use std::{
    ops::{Deref, DerefMut},
    sync::OnceLock,
};

use bevy::math::{UVec2, Vec2, Vec3, Vec3Swizzles};

#[cfg(test)]
pub(crate) mod tests;

const CELL_M: f32 = 8.0;
/// A larger world has larger cells instead of more of them along a side.
const MOST_CELLS: f32 = 256.0;
/// A way through more cells than this takes the whole list.
const LONGEST_WAY: f32 = 512.0;

/// The sweeps let a hit lie a millionth of the way past its end or beside the solid,
/// and they round their numbers. The grid looks this much further, and this share of
/// the largest number.
const SLACK_M: f32 = 0.01;
const SLACK: f32 = 1e-5;

pub(super) trait Footprint {
    /// The least and the greatest X and Z.
    fn bounds(&self) -> [Vec2; 2];
}

/// What a sweep goes over, always in the order of the list.
pub(super) trait Near<T> {
    /// At least every solid that comes within `reach` of the way `delta` from `from`.
    fn near<'a>(&'a self, from: Vec3, delta: Vec3, reach: Vec3) -> impl Iterator<Item = &'a T>
    where
        T: 'a;
}

/// The whole list, for tests that have only a few solids and for comparison.
#[cfg(test)]
impl<T> Near<T> for [T] {
    fn near<'a>(&'a self, _: Vec3, _: Vec3, _: Vec3) -> impl Iterator<Item = &'a T>
    where
        T: 'a,
    {
        self.iter()
    }
}

/// A list whose grid is made by the first search after a change.
#[derive(Clone, Debug)]
pub(super) struct SolidList<T> {
    solids: Vec<T>,
    grid: OnceLock<Grid>,
}

impl<T> Default for SolidList<T> {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}

impl<T> From<Vec<T>> for SolidList<T> {
    fn from(solids: Vec<T>) -> Self {
        Self {
            solids,
            grid: OnceLock::new(),
        }
    }
}

impl<T> FromIterator<T> for SolidList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(solids: I) -> Self {
        Self::from(Vec::from_iter(solids))
    }
}

impl<T> Deref for SolidList<T> {
    type Target = Vec<T>;

    fn deref(&self) -> &Vec<T> {
        &self.solids
    }
}

/// Whoever may change the list loses the grid.
impl<T> DerefMut for SolidList<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        self.grid.take();
        &mut self.solids
    }
}

impl<T: Footprint> Near<T> for SolidList<T> {
    fn near<'a>(&'a self, from: Vec3, delta: Vec3, reach: Vec3) -> impl Iterator<Item = &'a T>
    where
        T: 'a,
    {
        let grid = self.grid.get_or_init(|| Grid::new(&self.solids));
        let found = grid.along(from, delta, reach);
        let found = found.unwrap_or_else(|| (0..self.solids.len() as u32).collect());
        found.into_iter().map(|i| &self.solids[i as usize])
    }
}

/// Square cells over all the solids. Each has the numbers of those that touch it.
#[derive(Clone, Debug)]
struct Grid {
    corner: Vec2,
    cell_m: f32,
    last: UVec2,
    cells: Vec<Vec<u32>>,
}

impl Grid {
    fn new<T: Footprint>(solids: &[T]) -> Self {
        let bounds: Vec<[Vec2; 2]> = solids.iter().map(T::bounds).collect();
        let [corner, end] = bounds
            .iter()
            .fold([Vec2::INFINITY, Vec2::NEG_INFINITY], |[lo, hi], b| {
                [lo.min(b[0]), hi.max(b[1])]
            });
        let mut grid = Self {
            corner,
            cell_m: ((end - corner).max_element() / MOST_CELLS).max(CELL_M),
            last: UVec2::MAX,
            cells: Vec::new(),
        };
        grid.last = grid.cell(end);
        let count = (grid.last.x + 1) * (grid.last.y + 1);
        grid.cells.resize(count as usize, Vec::new());
        for (i, b) in (0..).zip(bounds) {
            for cell in grid.between(b) {
                grid.cells[cell].push(i);
            }
        }
        grid
    }

    /// The cell of a place, or the nearest one. A greater X never has a lesser cell, and
    /// so with Z. Bounds that overlap therefore share a cell, wherever its sides are.
    fn cell(&self, at: Vec2) -> UVec2 {
        ((at - self.corner) / self.cell_m).as_uvec2().min(self.last)
    }

    fn between(&self, bounds: [Vec2; 2]) -> impl Iterator<Item = usize> + use<> {
        let [lo, hi] = bounds.map(|at| self.cell(at));
        let row = self.last.x + 1;
        (lo.y..=hi.y).flat_map(move |z| (lo.x..=hi.x).map(move |x| (z * row + x) as usize))
    }

    /// The numbers of the solids within `reach` of a way, in order, each of them once.
    /// `None` for a way that has no end or is very long.
    fn along(&self, from: Vec3, delta: Vec3, reach: Vec3) -> Option<Vec<u32>> {
        // A way without an end upwards meets all prisms, wherever they are.
        if !(from + delta).is_finite() {
            return None;
        }
        let [from, delta, reach] = [from, delta, reach].map(|v| v.xz());
        let parts = (delta.length() / self.cell_m).ceil().max(1.0);
        if parts > LONGEST_WAY {
            return None;
        }
        let largest = from.abs().max_element() + delta.abs().max_element();
        let reach = reach + SLACK_M + SLACK * largest;
        let mut found = Vec::new();
        for part in 0..parts as u32 {
            let [a, b] = [part, part + 1].map(|end| from + delta * (end as f32 / parts));
            for cell in self.between([a.min(b) - reach, a.max(b) + reach]) {
                found.extend_from_slice(&self.cells[cell]);
            }
        }
        found.sort_unstable();
        found.dedup();
        Some(found)
    }
}
