//! The houses of the terraced city and its one street. A house stands rigid on the floor that
//! its table gives it. The street comes to a level landing before each street door, and ends
//! at the walls. `footings` draws the bases of the houses down to it.
//!
//! XZ coordinates and heights are in metres. No scene mutation or IO here.

mod city_street;
mod geometry;
mod houses;
mod planning;

pub(super) use city_street::terraced_ground;
pub use city_street::{ROAD, terraced_street};
pub use houses::{FLOORS, LANDINGS, Place, TERRACED, column, places};

#[cfg(test)]
pub(in crate::city) mod tests;
