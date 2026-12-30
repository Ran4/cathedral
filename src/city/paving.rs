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
use std::{sync::LazyLock, thread};

/// The paving before the west doors, from the Gradine to the doorstep of the church, and
/// beside that on to the corners of its front: X from and to, then Z.
pub(super) const FORECOURT: [[f32; 4]; 3] = [
    [-50.0, 50.0, 84.4, 105.0],
    [-50.0, -42.9, 81.0, 84.4],
    [42.9, 50.0, 81.0, 84.4],
];

/// A stretch of a street that is laid along another line than that of the plan: which street, how broad
/// it is there and where it goes.
type Stretch = (&'static str, f32, Vec<[f32; 2]>);

/// The plan has the street within the west wall go into that wall and out on its far side for 280 m, and nobody
/// can walk on it there. It is laid within the wall, round its towers, and narrow where a house comes close.
/// `scripts/gator/laid.py` reads the same file for the picture of the streets.
static STRETCHES: LazyLock<Vec<Stretch>> = LazyLock::new(|| {
    let rows = include_str!("paving/laid.tsv").lines().skip(1);
    rows.map(|row| {
        let mut cells = row.split('\t');
        let street = cells.next().unwrap();
        let breadth = cells.next().unwrap().parse().unwrap();
        let points = cells.map(|point| {
            let (x, z) = point.split_once(',').unwrap();
            [x, z].map(|number| number.parse().unwrap())
        });
        (street, breadth, points.collect())
    })
    .collect()
});

/// How broad a street is and where it goes, stretch by stretch, if it is laid beside the line of the plan.
pub(crate) fn beside_the_plan(street: &str) -> impl Iterator<Item = (f32, &'static [[f32; 2]])> {
    let own = STRETCHES.iter().filter(move |(name, ..)| *name == street);
    own.map(|(_, breadth, points)| (*breadth, points.as_slice()))
}

/// The streets as they are laid. One that goes another way than in the plan comes in stretches.
pub(super) fn laid(roads: &[Road]) -> Vec<Road> {
    let mut all = Vec::with_capacity(roads.len());
    for road in roads {
        let before = all.len();
        all.extend(beside_the_plan(&road.id).map(|(width_m, points)| Road {
            points: points.to_vec(),
            width_m,
            ..road.clone()
        }));
        if all.len() == before {
            all.push(road.clone());
        }
    }
    all
}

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
        for road in &laid(roads) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{WALL_THICKNESS, plan, point_in_polygon, segment_distance_squared};

    /// From the middle of a tower of the wall to its corners, which look along the wall and out from it, and
    /// where the towers of the west wall are.
    const TOWER_REACH: f32 = 8.49;
    const TOWERS_X: [f32; 5] = [-221.67, -110.83, 0.0, 110.83, 221.67];
    const WALL_Z: f32 = 339.5;

    /// The places along both edges of a street that lie in the wall, in one of its towers or outside.
    fn in_the_wall(roads: &[Road], wall: &[[f32; 2]]) -> usize {
        let mut found = 0;
        for road in roads.iter().filter(|road| road.id == "west_inner_wall") {
            for pair in road.points.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(Vec2::from_array);
                let side = (b - a).normalize().perp() * road.width_m * 0.5;
                let steps = (a.distance(b) / 0.5).ceil() as usize;
                for step in 0..=steps {
                    let middle = a.lerp(b, step as f32 / steps as f32);
                    for at in [middle - side, middle + side] {
                        let far = (WALL_THICKNESS * 0.5).powi(2);
                        let near = wall
                            .iter()
                            .zip(wall.iter().cycle().skip(1))
                            .any(|(&c, &d)| segment_distance_squared(at, c.into(), d.into()) < far);
                        let tower = TOWERS_X
                            .iter()
                            .any(|x| (at.x - x).abs() + (at.y - WALL_Z).abs() < TOWER_REACH);
                        found += usize::from(near || tower || !point_in_polygon(at, wall));
                    }
                }
            }
        }
        found
    }

    #[test]
    fn the_street_within_the_west_wall_is_within_it() {
        let plan = plan::load();
        let wall = &plan.wall_polygon_xz;
        let streets = laid(&plan.roads);
        assert_eq!(in_the_wall(&streets, wall), 0);
        // Control: where the plan has it, it goes through the wall.
        assert!(in_the_wall(&plan.roads, wall) > 500);

        // It begins and ends where it does in the plan, and has no gap on its way. The others are as they were.
        let stretches: Vec<&Road> = streets
            .iter()
            .filter(|road| road.id == "west_inner_wall")
            .collect();
        let planned = plan.roads.iter().find(|road| road.id == "west_inner_wall");
        let planned = &planned.unwrap().points;
        assert_eq!(stretches[0].points.first(), planned.first());
        assert_eq!(stretches.last().unwrap().points.last(), planned.last());
        for pair in stretches.windows(2) {
            assert_eq!(pair[0].points.last(), pair[1].points.first());
        }
        assert_eq!(streets.len(), plan.roads.len() - 1 + stretches.len());
        // No house stands on it.
        for house in &plan.buildings {
            for road in &stretches {
                for pair in road.points.windows(2) {
                    let [a, b] = [pair[0], pair[1]].map(Vec2::from_array);
                    let near = house
                        .polygon
                        .iter()
                        .map(|&corner| segment_distance_squared(corner.into(), a, b).sqrt());
                    // And from a bend of the street to the walls between them.
                    let ring = house.polygon.iter().copied().map(Vec2::from_array);
                    let walls = ring.clone().zip(ring.cycle().skip(1));
                    let bends = walls.take(house.polygon.len()).flat_map(|(c, d)| {
                        [a, b].map(|bend| segment_distance_squared(bend, c, d).sqrt())
                    });
                    let near = near.chain(bends).fold(f32::MAX, f32::min);
                    assert!(near > road.width_m * 0.5 - 0.01, "{} {near}", house.id);
                }
            }
        }
    }
}
