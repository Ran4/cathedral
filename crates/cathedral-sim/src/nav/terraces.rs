//! The terraced city has a street graph of its own. The simulation walks on the
//! same plane there: whoever draws a body puts it on the ground. What the walls
//! between the terraces take from the plane is closed in the bitset, so no route,
//! lane or local walk comes near one.

use super::{NavData, NavError};
use crate::{
    math::Vec3,
    terrain::{Profile, Terrain},
};

#[cfg(test)]
mod tests;

// Both are made by `scripts/terrain/bake_terrace_navigation.py`.
pub(super) const TERRACES_JSON: &str =
    include_str!("../../../../assets/world/terraces/navigation.json");
pub(super) const TERRACES_BIN: &[u8] =
    include_bytes!("../../../../assets/world/terraces/navigation.bin");

/// Where the ground falls less there is only a kerb, and a hand reaches over it.
const WALL_M: f64 = 1.0;
/// The ground is read this close to both sides of a line.
const SIDE_M: f64 = 0.1;

impl NavData {
    /// The streets of the terraced city, before the rooms layer. Every node of
    /// the level city keeps its number, so homes, places and shelters are shared.
    pub fn terraced() -> Result<Self, NavError> {
        Self::from_parts(TERRACES_JSON, TERRACES_BIN)
    }

    /// Are these the streets of the terraced city?
    pub fn is_terraced(&self) -> bool {
        !self.walls.is_empty()
    }

    /// Does a wall between two terraces stand between two points? This is asked
    /// in plan, and a wall is as long as its line. Never in the level city.
    pub fn wall_between(&self, a: Vec3, b: Vec3) -> bool {
        let ends = [a, b].map(|p| [p.x, p.z]);
        let long = (b.x - a.x).hypot(b.z - a.z);
        let height = |along: f64| {
            let t = along.clamp(0.0, long) / long;
            let at = [0, 1].map(|k| ends[0][k] + (ends[1][k] - ends[0][k]) * t);
            let ground = Terrain::new(Profile::City).ok()?.sample(at)?;
            Some(ground[0])
        };
        let mut parts = self.walls.iter().flat_map(|wall| wall.windows(2));
        parts.any(|part| {
            crossing(ends, [part[0], part[1]]).is_some_and(|t| {
                let [near, far] = [-SIDE_M, SIDE_M].map(|side| height(t * long + side));
                near.zip(far)
                    .is_some_and(|(near, far)| (near - far).abs() >= WALL_M)
            })
        })
    }
}

/// Where the way from `a` to `b` crosses another straight line, as a share of it. A
/// line that ends right on the other counts as ending on its right, so that a walk
/// through a corner meets one of the two parts there.
fn crossing([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> Option<f64> {
    let turn = |from: [f64; 2], to: [f64; 2], p: [f64; 2]| {
        (to[0] - from[0]) * (p[1] - from[1]) - (to[1] - from[1]) * (p[0] - from[0])
    };
    let parted = |one: f64, other: f64| (one < 0.0) != (other < 0.0);
    let [start, end] = [turn(c, d, a), turn(c, d, b)];
    (parted(start, end) && parted(turn(a, b, c), turn(a, b, d))).then(|| start / (start - end))
}
