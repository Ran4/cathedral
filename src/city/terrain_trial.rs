//! The city on the ground that it stands on. The terraced city is in the game.
//! The level one is there without this view, as it always was. The two hills
//! before the terraces are only for tests and pictures.

use super::{gates, plan, wall_ground as w};
use bevy::{prelude::*, transform::TransformSystems};
use cathedral_sim::{
    NavData,
    street_surface::StreetSurface,
    terrain::{Profile, Terrain},
};

mod heights;
mod land;
#[cfg(test)]
mod light;
pub(super) mod parcels;
pub(super) mod props;
mod render;
#[cfg(test)]
mod trial;
mod yards;

pub(super) use heights::BANK_X;
#[cfg(test)]
pub(super) use light::{light, wall_bottom};
#[cfg(test)]
pub(crate) use trial::*;

/// A process has one terrain. Every builder and every later system asks the
/// same one, and builds the level city when there is none.
#[derive(Resource)]
pub(crate) struct View {
    /// The position that the gate has in this run.
    #[cfg(test)]
    pub(crate) closed: bool,
    pub(super) profile: Profile,
    /// The gate and the level ground it stands on.
    pub(crate) river: w::stand::River,
    /// The household register of a live city, where there is no engine to ask.
    #[cfg(test)]
    pub(super) nav: Option<NavData>,
    heights: heights::Heights,
}

/// Where people walk on the plan. The height is not in it.
pub(crate) fn navigation() -> NavData {
    NavData::from_parts(
        include_str!("../../assets/world/navigation.json"),
        include_bytes!("../../assets/world/navigation.bin"),
    )
    .expect("committed city navigation")
}

/// All that a body can stand on along the Serle: the wharves, the bed of the river
/// and the slopes beside it. It has no other solid.
#[derive(Resource)]
pub(crate) struct Shore(#[allow(dead_code)] pub(crate) StreetSurface);

impl View {
    /// Put the city on its ground, before anything of it is built.
    pub(crate) fn stand(self, app: &mut App) {
        app.insert_resource(self).add_systems(
            PostStartup,
            gates::trial::place.before(TransformSystems::Propagate),
        );
    }
}
