//! The terraced city has a street graph of its own. The simulation walks on the
//! same plane there: whoever draws a body puts it on the ground. What the walls
//! between the terraces take from the plane is closed in the bitset, so no route,
//! lane or local walk comes near one.

use super::{NavData, NavError};
use crate::{
    math::Vec3,
    terrain::{Profile, Terrain, stairs},
};

#[cfg(test)]
pub(crate) mod tests;

// Both are made by `scripts/terrain/bake_terrace_navigation.py`.
pub(super) const TERRACES_JSON: &str =
    include_str!("../../../../assets/world/terraces/navigation.json");
pub(super) const TERRACES_BIN: &[u8] =
    include_bytes!("../../../../assets/world/terraces/navigation.bin");

/// Where the ground falls less there is only a kerb, and a hand reaches over it.
const WALL_M: f64 = 1.0;
/// The ground is read this close to both sides of a line.
const SIDE_M: f64 = 0.1;
/// A foot goes over a gap in the stone if it finds stone so far to both sides.
const FOOT_M: f64 = 0.05;

impl NavData {
    /// The streets of the terraced city, before the rooms layer. Every node of
    /// the level city keeps its number, so homes, places and shelters are shared.
    pub fn terraced() -> Result<Self, NavError> {
        Self::from_parts(TERRACES_JSON, TERRACES_BIN)
    }

    /// The streets of the city on level ground, as [`NavData::terraced`] has the others.
    #[cfg(test)]
    pub(crate) fn level() -> Self {
        let json = include_str!("../../../../assets/world/navigation.json");
        let bitset = include_bytes!("../../../../assets/world/navigation.bin");
        Self::from_parts(json, bitset).expect("the committed nav loads")
    }

    /// The streets for the tests of a module. A file of tests whose people walk in the
    /// streets is taken in twice, and the second module has `climbing` in its name: there
    /// the same tests are in the city that climbs. `tests/climbing_tests.rs` does the same
    /// for the tests outside the crate.
    #[cfg(test)]
    pub(crate) fn for_tests(module: &str) -> Self {
        if module.contains("climbing") {
            Self::terraced().expect("the committed nav of the terraces loads")
        } else {
            Self::level()
        }
    }

    /// Are these the streets of the terraced city?
    pub fn is_terraced(&self) -> bool {
        !self.walls.is_empty()
    }

    /// Does a wall between two terraces stand between two points, or the side of a
    /// stair as high as one? This is asked in plan, and a wall is as long as its line.
    /// Where a stair goes through a wall there is none. Never in the level city.
    pub fn wall_between(&self, a: Vec3, b: Vec3) -> bool {
        if !self.is_terraced() {
            return false;
        }
        let ends = [a, b].map(|p| [p.x, p.z]);
        let long = (b.x - a.x).hypot(b.z - a.z);
        let height = |along: f64| {
            let t = along.clamp(0.0, long) / long;
            footing([0, 1].map(|k| ends[0][k] + (ends[1][k] - ends[0][k]) * t))
        };
        let walls = self.walls.iter().flat_map(|wall| wall.windows(2));
        let walls = walls.map(|part| [part[0], part[1]]);
        let sides = stairs().iter().flat_map(|stair| {
            let [foot_left, head_left, head_right, foot_right] = stair.outline();
            [[foot_left, head_left], [head_right, foot_right]]
        });
        walls.chain(sides).any(|part| {
            crossing(ends, part).is_some_and(|t| {
                let [near, far] = [-SIDE_M, SIDE_M].map(|side| height(t * long + side));
                near.zip(far)
                    .is_some_and(|(near, far)| (near - far).abs() >= WALL_M)
            })
        })
    }
}

/// The height that a foot finds in the streets of the terraced city.
pub(crate) fn footing(at: [f64; 2]) -> Option<f64> {
    let step = |x: f64, z: f64| {
        let at = [at[0] + x, at[1] + z];
        let stair = stairs().iter().find(|stair| stair.holds(at));
        stair.map(|stair| stair.tread(at))
    };
    // Between a flight and its landing the stone is open by three centimetres.
    let across = |x: f64, z: f64| step(x, z).and(step(-x, -z));
    step(0.0, 0.0)
        .or_else(|| across(FOOT_M, 0.0))
        .or_else(|| across(0.0, FOOT_M))
        .or_else(|| {
            let ground = Terrain::new(Profile::City).ok()?.sample(at)?;
            Some(ground[0])
        })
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
