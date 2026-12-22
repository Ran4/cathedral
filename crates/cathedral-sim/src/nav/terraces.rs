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

/// Where the ground differs less there is only a kerb, and a hand reaches over it.
const WALL_M: f64 = 1.0;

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
        let mut parts = self.walls.iter().flat_map(|wall| wall.windows(2));
        parts.any(|part| crosses(ends, [part[0], part[1]])) && {
            let ground = Terrain::new(Profile::City).ok();
            let [a, b] = ends.map(|p| ground.and_then(|ground| ground.sample(p)));
            a.zip(b).is_some_and(|(a, b)| (a[0] - b[0]).abs() >= WALL_M)
        }
    }
}

/// Do two straight lines cross? One that ends right on the other counts as ending
/// on its right, so that a walk through a corner meets one of the two parts there.
fn crosses([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> bool {
    let left = |from: [f64; 2], to: [f64; 2], p: [f64; 2]| {
        (to[0] - from[0]) * (p[1] - from[1]) - (to[1] - from[1]) * (p[0] - from[0]) < 0.0
    };
    left(a, b, c) != left(a, b, d) && left(c, d, a) != left(c, d, b)
}
