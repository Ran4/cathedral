//! Level ground below the gates and the wells of the terraced city.
//!
//! On the hills before it every gate stands on a level place of the terrain, and
//! these six wells stand nearly level. The terraces are fitted to their streets,
//! and there the ground slopes below all of them. The other wells have a level of
//! their own in `street_ground`.

use super::{Profile, Terrain};
use crate::city::{
    plan,
    wall_ground::{
        Rect,
        stand::{self, River},
    },
};
use cathedral_sim::street_surface::Xz;

#[cfg(test)]
mod tests;

/// A well, with the corners of its level ground from the middle of it. Its
/// aprons, troughs and drains stand inside, but for the sides of two aprons with
/// a terrace wall beside them: the low X of the Ford Well by a hand, and the high
/// X of the Reed Cistern, whose apron is half a metre high and hides the slope.
const WELLS: [(&str, [Xz; 2]); 6] = [
    ("ford_well", [[-5.2, -4.5], [5.5, 4.9]]),
    ("step_cistern", [[-4.4, -3.0], [3.5, 4.8]]),
    ("tenter_cistern", [[-3.8, -5.6], [3.8, 4.5]]),
    ("lodge_well", [[-4.5, -3.5], [4.5, 3.5]]),
    ("reed_cistern", [[-4.7, -4.8], [1.6, 5.2]]),
    ("bitter_well", [[-3.0, -2.5], [3.0, 2.8]]),
];

pub(super) struct Yard {
    pub ring: [Xz; 4],
    pub world_y: f64,
}

/// The yards that a city needs. `lift` gives the floor of a building. River Gate
/// has its own height in every city, and is always the terrain's at its middle.
pub(super) fn yards(profile: Profile, river: &River, lift: &dyn Fn(&str) -> f32) -> Vec<Yard> {
    if profile != Profile::City {
        let [min, max] = river.plate.map(|p| p.to_array().map(f64::from));
        return vec![Yard {
            ring: Rect { min, max }.corners(),
            world_y: river.gate.bottom_y.into(),
        }];
    }
    let city = plan::load();
    let floor = |id: &str| match id {
        "gate_river_1" | "gate_river_2" => river.gate.bottom_y,
        _ => lift(id),
    };
    let gates = stand::yards(&city, &floor).unwrap_or_else(|fault| panic!("{fault}"));
    let gates = gates.into_iter().map(|seat| Yard {
        ring: seat.ring_xz,
        world_y: seat.world_y,
    });
    let field = Terrain::new(profile).unwrap();
    let wells = WELLS.map(|(id, corners)| {
        let well = city.fixtures.iter().find(|fixture| fixture.id == id);
        let middle = well.unwrap_or_else(|| panic!("no {id}")).position;
        let middle = middle.map(f64::from);
        let [min, max] = corners.map(|way| [0, 1].map(|k| f64::from((middle[k] + way[k]) as f32)));
        let [world_y, ..] = field.sample(middle).unwrap();
        Yard {
            ring: Rect { min, max }.corners(),
            world_y,
        }
    });
    gates.chain(wells).collect()
}
