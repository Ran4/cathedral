//! The soil of the city, and what its streets and squares are laid with.
//!
//! In the city that climbs each triangle of it is cut by those of the ground, and that takes as
//! long as all the houses. So `build_city` has it made beside them, and nothing here touches the
//! world before [`Paving::lay`].

use super::{
    CityMaterials, FLOOR_TEXTURE_SPAN_METERS, GROUND_MAX_X, GROUND_MAX_Z, GROUND_MIN_X,
    GROUND_MIN_Z, MeshData, add_polygon_surface, add_road_ribbon, add_surface_quad, maren,
    plan::{Road, Site},
    spawn_batch, terrain_trial,
};
use crate::start;
use bevy::prelude::*;
use std::thread;

/// The paving before the west doors, from the Gradine to the doorstep of the church, and
/// beside that on to the corners of its front: X from and to, then Z.
pub(super) const FORECOURT: [[f32; 4]; 3] = [
    [-50.0, 50.0, 84.4, 105.0],
    [-50.0, -42.9, 81.0, 84.4],
    [42.9, 50.0, 81.0, 84.4],
];

/// The layers, before anybody has seen them.
pub(super) struct Paving {
    pub soil: MeshData,
    pub squares: MeshData,
    pub yards: MeshData,
    pub cobbles: MeshData,
    pub cut: MeshData,
    /// The stone of the banks of the Cut. The level city has none.
    pub banks: MeshData,
}

impl Paving {
    pub(super) fn of(sites: &[Site], roads: &[Road], trial: Option<&terrain_trial::View>) -> Self {
        let mut soil = MeshData::default();
        let sheet = [GROUND_MIN_X, GROUND_MAX_X, GROUND_MIN_Z, GROUND_MAX_Z];
        for [x0, x1, z0, z1] in maren::round_the_grave(sheet) {
            add_surface_quad(&mut soil, x0, x1, z0, z1, -0.035, 9.0);
        }

        let (mut squares, mut yards) = (MeshData::default(), MeshData::default());
        // The cathedral has its own non-overlapping floor and apron meshes.
        for site in sites.iter().filter(|site| site.id != "lanthorn_precinct") {
            let target = match site.kind.as_str() {
                "square" | "monument" | "precinct" => &mut squares,
                _ => &mut yards,
            };
            add_polygon_surface(target, &site.polygon, 0.012, FLOOR_TEXTURE_SPAN_METERS);
        }
        for [x0, x1, z0, z1] in FORECOURT {
            let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
            add_polygon_surface(&mut squares, &ring, 0.012, FLOOR_TEXTURE_SPAN_METERS);
        }

        let (mut cobbles, mut cut) = (MeshData::default(), MeshData::default());
        for road in roads {
            let target = if road.tier == "cut" {
                &mut cut
            } else {
                &mut cobbles
            };
            add_road_ribbon(target, road, 0.024);
        }

        let banks = match trial {
            Some(view) => thread::scope(|scope| {
                scope.spawn(|| view.trim_soil(&mut soil));
                scope.spawn(|| view.lay_sites(&mut squares, &mut yards));
                view.trim_roads(&mut cobbles, &mut cut)
            }),
            None => {
                [&mut squares, &mut yards]
                    .into_iter()
                    .for_each(terrain_trial::hem_level);
                terrain_trial::level_roads(&mut cobbles, &mut cut);
                MeshData::default()
            }
        };
        start::done("paving");
        Self {
            soil,
            squares,
            yards,
            cobbles,
            cut,
            banks,
        }
    }

    pub(super) fn lay(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &CityMaterials,
    ) {
        for (material, layer, name) in [
            (&materials.ground, self.soil, "Ombreval ground"),
            (&materials.paving, self.squares, "Named paved places"),
            (&materials.yard, self.yards, "Named working grounds"),
            (
                &materials.cobbles,
                self.cobbles,
                "The forty-eight streets of Ombreval",
            ),
            (&materials.dry_cut, self.cut, "The dry Cut"),
            (&materials.cut_margin, self.banks, "The banks of the Cut"),
        ] {
            spawn_batch(commands, meshes, material, layer, name);
        }
    }
}
