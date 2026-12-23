//! What hangs between two supports: timber galleries, square arcades, yard
//! stairs, hoist beams, the piers and undersides of the bridge shells, and the
//! ropewalk.
//!
//! Every builder asks two questions. `lift` is how far a building was raised
//! as one rigid body, and `ground` is the height of the ground at a point.
//! What hangs on a house follows the house, what stands in the street follows
//! the ground, and what joins the two takes up the difference. The level city
//! answers zero to both.

mod arcades;
mod bridges;
mod galleries;
mod hoists;
mod ropewalk;
#[cfg(test)]
mod tests;
mod yard_stairs;

pub(super) use arcades::build_square_arcades;
#[cfg(test)]
pub(super) use bridges::BRIDGE_PIER_DEPTH;
pub(super) use bridges::{build_bridge_arches, build_bridge_supports, build_covered_passages};
pub(super) use galleries::{build_street_galleries, junctions};
pub(super) use hoists::build_hoist_gantries;
pub(super) use ropewalk::build_ropewalk;
pub(super) use yard_stairs::build_yard_stairs;

use bevy::prelude::*;

/// The height of the ground at a point.
type Ground<'a> = &'a dyn Fn(Vec2) -> f32;
/// How far a building stands above its level in the plan, by its id.
type Lift<'a> = &'a dyn Fn(&str) -> f32;

/// How deep a post or a pier is set into the ground, so that no light shows
/// under it where the paving dips between two measured points.
const SUNK: f32 = 0.10;

/// Where a post or a pier begins: `SUNK` below the lowest ground under its
/// foot. `half` is half its size along `along` and across it.
fn footing(ground: Ground, at: Vec2, along: Vec2, half: Vec2) -> f32 {
    let across = along.perp();
    [
        (0.0, 0.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
    ]
    .into_iter()
    .map(|(u, v)| ground(at + along * half.x * u + across * half.y * v))
    .fold(f32::INFINITY, f32::min)
        - SUNK
}
