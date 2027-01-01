//! Coarse top-down precipitation occlusion.
//!
//! The procedural city is batched, so asking render entities which roof owns a
//! point would be both slow and incomplete. This 2 m grid is instead baked once
//! from the same committed plan the city builder consumes, then augmented with
//! the deliberately permeable structures (passages, awnings and well roofs)
//! whose lower space matters to rain and listener audio.

use bevy::{math::DVec3, prelude::*};
use serde::Deserialize;

use crate::{
    city::{
        CutMarginProfile, beside_the_plan, cut_margin, fronts, roofs,
        tallage::{COURT_STAIR_ROOF_Z, STAIR_ROOF_X, court_stair_roof_y},
    },
    ground::{City, Ground},
};

const CELL_M: f32 = 2.0;
const MIN_X: f32 = -620.0;
const MIN_Z: f32 = -700.0;
const MAX_X: f32 = 550.0;
const MAX_Z: f32 = 520.0;
/// The paving over the ground. The rain ends on it.
const PAVING_M: f32 = 0.024;
/// The rooms that one can walk into and that have lamps of their own, from wall to wall as
/// `[x0, z0, x1, z1]`, and how high over the floor they are.
const ROOMS: [([f32; 4], f32); 4] = [
    // The nave, the choir and their aisles, and the two arms.
    ([-44.0, -95.5, 44.0, 78.6], LANTHORN_M),
    ([-67.0, -39.0, 67.0, -7.0], LANTHORN_M),
    // The pawnshop on the Tallage and the Stone House.
    ([-196.2, 29.8, -181.4, 46.5], 6.5),
    ([38.75, -210.6, 49.5, -203.8], 4.4),
];
/// The hall under the old Gaunt house and as much of the lane beside it as has a roof, the end
/// of the hall beyond that, and the arcade to the yard. It is open to the street at both ends.
const GAUNT_HALL: [([f32; 4], f32); 3] = [
    ([-161.4, -15.9, -155.9, 20.5], 3.9),
    ([-157.8, 20.5, -155.9, 27.3], 3.9),
    ([-166.8, 26.1, -155.9, 27.3], 3.9),
];
/// The ambulatory goes round behind the high altar.
const LANTHORN_APSE: Vec2 = Vec2::new(0.0, -82.0);
const LANTHORN_APSE_M: f32 = 23.0;
/// Whoever flies any higher can be over the roofs of its aisles.
const LANTHORN_M: f32 = 17.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CoverMaterial {
    #[default]
    Open,
    Slate,
    Tile,
    Thatch,
    Stone,
    Timber,
    Canvas,
    #[allow(
        dead_code,
        reason = "reserved for glazed galleries in authored cover data"
    )]
    Glass,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverSample {
    pub impact_y: f32,
    pub ground_y: f32,
    pub material: CoverMaterial,
    pub sheltered_listener: bool,
    /// True only on rendered non-Cut road ribbons and court/square paving.
    /// Used by the one-time puddle bake; it has no movement semantics.
    pub puddle_surface: bool,
}

impl Default for CoverSample {
    fn default() -> Self {
        Self {
            impact_y: PAVING_M,
            ground_y: PAVING_M,
            material: CoverMaterial::Open,
            sheltered_listener: false,
            puddle_surface: false,
        }
    }
}

#[derive(Resource, Clone)]
pub struct PrecipitationOcclusionMap {
    width: usize,
    height: usize,
    /// The roofs are as high as they are drawn. The ground is asked for at each
    /// drop, since two metres can hold both streets of a terrace wall.
    cells: Vec<CoverSample>,
    ground: Ground,
    /// The raised margin of the Cut in the level city. The streets of the terraces have
    /// theirs in `ground`.
    margin: CutMarginProfile,
    /// The roofs that houses carry out over their streets.
    fronts: fronts::Roofs,
    /// Those of the houses themselves.
    roofs: roofs::Rain,
    /// Whether the city is the one of the terraces.
    climbs: bool,
}

/// The rain of the level city.
impl Default for PrecipitationOcclusionMap {
    fn default() -> Self {
        Self::of(City::Level, Ground::default())
    }
}

#[derive(Deserialize)]
struct Plan {
    buildings: Vec<Building>,
    roads: Vec<Road>,
    sites: Vec<Site>,
}

#[derive(Deserialize)]
struct Building {
    id: String,
    polygon: Vec<[f32; 2]>,
    #[serde(rename = "use")]
    use_name: String,
    material: String,
    levels: u32,
}

#[derive(Deserialize)]
struct Road {
    id: String,
    points: Vec<[f32; 2]>,
    width_m: f32,
    tier: String,
}

#[derive(Deserialize)]
struct Site {
    polygon: Vec<[f32; 2]>,
    kind: String,
}

impl PrecipitationOcclusionMap {
    /// Make the map for the city of this run. The weather and its sounds both need
    /// it, and the first of the two to be added makes it.
    pub(crate) fn install(app: &mut App) {
        let world = app.world_mut();
        if world.contains_resource::<Self>() {
            return;
        }
        let city = world.get_resource::<City>().copied();
        let city = city.unwrap_or(City::Level);
        let ground = world.get_resource::<Ground>().cloned().unwrap_or_default();
        world.insert_resource(Self::of(city, ground));
    }

    pub(crate) fn of(city: City, ground: Ground) -> Self {
        let width = ((MAX_X - MIN_X) / CELL_M).ceil() as usize;
        let height = ((MAX_Z - MIN_Z) / CELL_M).ceil() as usize;
        let mut map = Self {
            width,
            height,
            cells: vec![CoverSample::default(); width * height],
            ground,
            margin: match city {
                City::Level => cut_margin(),
                City::Terraces => CutMarginProfile::default(),
            },
            fronts: fronts::Roofs::new(matches!(city, City::Terraces)),
            roofs: roofs::Rain::new(matches!(city, City::Terraces)),
            climbs: matches!(city, City::Terraces),
        };
        let plan: Plan =
            serde_json::from_str(include_str!("../../lore/places/ombreval_buildings.json"))
                .expect("the city plan already validated by the city builder");

        for road in &plan.roads {
            if road.tier == "cut" {
                continue;
            }
            // Puddles lie where its stone does, and that is not always where the plan has it.
            let mut stretches: Vec<_> = beside_the_plan(&road.id).collect();
            if stretches.is_empty() {
                stretches.push((road.width_m, road.points.as_slice()));
            }
            for (breadth, points) in stretches {
                for segment in points.windows(2) {
                    map.rasterize_road_surface(segment[0], segment[1], breadth * 0.5);
                }
            }
        }
        for site in &plan.sites {
            if matches!(
                site.kind.as_str(),
                "square" | "court" | "precinct" | "monument"
            ) {
                map.rasterize_puddle_polygon(&site.polygon);
            }
        }

        for building in plan.buildings {
            // Its roofs are narrower than its plan: see `sample`.
            if building.id == "named_tally_bridge" {
                continue;
            }
            // The most of its plan is a churchyard now. The roofs of the church come below, and
            // so do those of the Eel Bridge, which is much narrower than its plan.
            if ["named_saint_marens", "named_eel_bridge"].contains(&building.id.as_str()) {
                continue;
            }
            let material = roof_material(&building.material);
            let impact_y = if building.id == "named_lanthorn" {
                84.0
            } else {
                1.0 + building.levels.max(1) as f32 * 3.25 + 2.1
            };
            let permeable = building.use_name == "bridge"
                || matches!(
                    building.id.as_str(),
                    "named_lanthorn"
                        | "named_malt_house"
                        | "named_gaunt_house"
                        | "named_copp_shop"
                        | "named_hungry_ox"
                        | "named_moorings_3"
                        | "gate_reed_1"
                );
            map.rasterize(&building.polygon, impact_y, material, permeable);
        }

        // The Tallage court stair's roof rakes up over the treads to a level
        // hood over the landing. Each 2 m row it crosses stops the rain at the
        // roof's uphill end in that row, so nobody on the row stands above it.
        // A cell takes the roof only when its centre is under it, so on this
        // 2 m grid the column the treads climb in is covered, while the strip
        // over the parapet lies in the open court's column and stays wet.
        let [roof_south, roof_north] = COURT_STAIR_ROOF_Z;
        let first_row = ((roof_south - MIN_Z) / CELL_M).floor() as usize;
        let last_row = ((roof_north - MIN_Z) / CELL_M).ceil() as usize;
        for row in first_row..last_row {
            let south = (MIN_Z + row as f32 * CELL_M).max(roof_south);
            let north = (MIN_Z + (row + 1) as f32 * CELL_M).min(roof_north);
            map.rasterize_rect(
                Vec2::new(STAIR_ROOF_X[0], south),
                Vec2::new(STAIR_ROOF_X[1], north),
                court_stair_roof_y(north),
                CoverMaterial::Slate,
                true,
            );
        }

        // Gate vaults: they are open routes under masonry, not house interiors. The Reed Postern has its own within a house.
        for (centre, half, height) in [
            (Vec2::new(-24.5, 332.0), Vec2::new(8.0, 10.0), 13.0),
            (Vec2::new(346.5, 94.5), Vec2::new(10.0, 8.0), 13.0),
            (Vec2::new(10.5, -465.5), Vec2::new(9.0, 9.0), 13.0),
            (Vec2::new(-353.5, -94.5), Vec2::new(9.0, 9.0), 13.0),
        ] {
            map.rasterize_rect(
                centre - half,
                centre + half,
                height,
                CoverMaterial::Stone,
                true,
            );
        }

        // Two houses that are built by hand and are not in the plan: the eaves of the
        // Stone House, and the upper rooms of the dev building. Its gallery is open.
        for ([x0, z0, x1, z1], height) in [
            ([38.75, -211.45, 50.25, -202.95], 4.8),
            ([171.85, -462.15, 184.15, -453.85], 6.25),
        ] {
            map.rasterize_rect(
                Vec2::new(x0, z0),
                Vec2::new(x1, z1),
                height,
                CoverMaterial::Slate,
                true,
            );
        }

        // Saint Maren's: the nave, its two arms and the chancel (`BLOCKS` in
        // `city/maren/church.rs`), each as high as the middle of its slopes.
        for ([x0, z0, x1, z1], height) in [
            ([-147.7, -275.0, -133.3, -236.6], 9.5),
            ([-175.5, -269.4, -147.7, -254.6], 9.2),
            ([-133.3, -269.1, -106.5, -257.6], 8.4),
            ([-146.1, -298.6, -134.9, -275.0], 7.8),
        ] {
            let (min, max) = (Vec2::new(x0, z0), Vec2::new(x1, z1));
            map.rasterize_rect(min, max, height, CoverMaterial::Tile, false);
        }
        // The roof on posts at its north door, where people wait out the rain, and that of the
        // gate to its yard.
        for ([x0, z0, x1, z1], height) in [
            ([-119.07, -257.7, -111.93, -250.98], 3.6),
            ([-176.62, -273.69, -172.85, -269.81], 3.6),
        ] {
            let (min, max) = (Vec2::new(x0, z0), Vec2::new(x1, z1));
            map.rasterize_rect(min, max, height, CoverMaterial::Slate, true);
        }

        // The Eel Bridge, and the sails on both sides of it over those who wait out the rain there,
        // as far as the wall of the warehouse. Then the gatehouse and the loading gallery of the
        // Alder Moorings.
        for ([x0, z0, x1, z1], height, material) in [
            ([-251.4, -257.3, -245.6, -241.3], 7.3, CoverMaterial::Timber),
            ([-254.5, -257.3, -250.8, -249.9], 3.8, CoverMaterial::Canvas),
            ([-246.2, -257.3, -242.5, -249.9], 3.8, CoverMaterial::Canvas),
            ([-284.6, -310.1, -271.8, -304.8], 8.5, CoverMaterial::Timber),
            ([-285.1, -304.9, -281.8, -289.2], 3.9, CoverMaterial::Timber),
            // Two sails over the yard, on masts.
            ([-282.4, -303.9, -277.6, -297.6], 6.0, CoverMaterial::Canvas),
            ([-271.2, -305.2, -265.7, -300.6], 6.2, CoverMaterial::Canvas),
        ] {
            let (min, max) = (Vec2::new(x0, z0), Vec2::new(x1, z1));
            map.rasterize_rect(min, max, height, material, true);
        }

        // Social market roofs. Only their small pitch is covered; the square
        // around each remains honestly exposed.
        for centre in [
            Vec2::new(-19.95, 247.45),
            Vec2::new(223.5, 108.57),
            Vec2::new(-213.43, 63.07),
            Vec2::new(-211.05, -254.45),
            Vec2::new(-215.95, -256.55),
        ] {
            map.rasterize_rect(
                centre - Vec2::new(3.2, 2.4),
                centre + Vec2::new(3.2, 2.4),
                3.4,
                CoverMaterial::Canvas,
                true,
            );
        }

        // The two cooked-food counters are inside public tavern hearth rooms.
        // Their graph place nodes sit at the serving pitches, so mark only the
        // compact rooms instead of treating the whole building shell as public
        // precipitation cover.
        for centre in [Vec2::new(-231.9, -324.7), Vec2::new(25.9, -173.9)] {
            map.rasterize_rect(
                centre - Vec2::splat(3.2),
                centre + Vec2::splat(3.2),
                7.0,
                CoverMaterial::Tile,
                true,
            );
        }

        // Roofed public water points and catch sheds. These are intentionally
        // explicit because their posts occupy only tiny collision footprints.
        for (centre, half, material, height) in [
            (
                Vec2::new(88.0, 35.0),
                Vec2::new(3.2, 3.0),
                CoverMaterial::Tile,
                4.4,
            ),
            (
                Vec2::new(172.0, 120.0),
                Vec2::new(3.1, 2.8),
                CoverMaterial::Slate,
                4.2,
            ),
            (
                Vec2::new(-239.2, 218.6),
                Vec2::new(3.4, 4.0),
                CoverMaterial::Tile,
                4.3,
            ),
            (
                Vec2::new(8.0, 254.4),
                Vec2::new(3.2, 1.8),
                CoverMaterial::Slate,
                3.2,
            ),
            (
                Vec2::new(135.0, 184.2),
                Vec2::new(3.8, 1.9),
                CoverMaterial::Tile,
                3.2,
            ),
            (
                Vec2::new(-196.5, -231.8),
                Vec2::new(3.1, 1.7),
                CoverMaterial::Tile,
                3.2,
            ),
        ] {
            map.rasterize_rect(centre - half, centre + half, height, material, true);
        }
        map
    }

    pub fn sample(&self, x: f32, z: f32) -> CoverSample {
        let Some(index) = self.index(x, z) else {
            return CoverSample::default();
        };
        let mut sample = self.cells[index];
        let street = self.ground.y(Vec2::new(x, z)) + self.margin.ground_lift(x, z);
        sample.ground_y = street + PAVING_M;
        if sample.material == CoverMaterial::Open {
            sample.impact_y = sample.ground_y;
        }
        // A cell knows how high a house is, and this how its roof falls. It ends in the eaves, and
        // who stands under those is still out in the rain.
        if let Some(y) = self.roofs.over(x, z) {
            sample.impact_y = y;
            if sample.material == CoverMaterial::Open {
                sample.material = CoverMaterial::Tile;
            }
        }
        // The Ilvane chapel and the house of the cell stand higher than the plan has them.
        if let Some(y) = crate::city::ilvane::roof(x, z, self.climbs) {
            sample.impact_y = y;
            sample.material = CoverMaterial::Slate;
        }
        // A single cell can contain both a tread and open air. Sample the
        // real horizontal sections at the drop, keeping the ground beneath.
        // The square before the Bellstand is level in both cities.
        if let Some((height, material)) = crate::city::walk_rain_surface(x, z) {
            sample.impact_y = street + height;
            sample.material = material;
            sample.sheltered_listener = material != CoverMaterial::Open;
        }
        // The lane between the Gaunt house and Ferrant's is narrower than a cell.
        if let Some(y) = crate::city::gaunt::roof(x, z) {
            sample.impact_y = street + y;
            sample.material = CoverMaterial::Slate;
            sample.sheltered_listener = true;
        }
        let tiles = crate::city::coswald::roof(x, z)
            .or_else(|| crate::city::tally::roof(x, z))
            .or_else(|| crate::city::bell_square::roof(x, z));
        if let Some(y) = tiles {
            sample.impact_y = street + y;
            sample.material = CoverMaterial::Tile;
            sample.sheltered_listener = true;
        }
        if let Some(y) = crate::city::drapers::roof(x, z, self.climbs) {
            sample.impact_y = y;
            sample.material = CoverMaterial::Tile;
            sample.sheltered_listener = true;
        }
        if let Some(y) = crate::city::tanners::roof(x, z, self.climbs) {
            sample.impact_y = y;
            sample.material = CoverMaterial::Tile;
            sample.sheltered_listener = true;
        }
        // The Hungry Ox stands askew to the cells, and the lane behind it is no wider than one.
        if let Some((y, material)) = crate::city::hungry_ox::roof(x, z) {
            // Over the house itself its tiles say where the rain ends.
            if material != CoverMaterial::Tile || self.roofs.over(x, z).is_none() {
                sample.impact_y = street + y;
            }
            sample.material = material;
            sample.sheltered_listener = true;
        }
        // The square is level in both cities.
        if let Some((y, material)) = crate::city::green::roof(x, z) {
            sample.impact_y = street + y;
            sample.material = material;
            sample.sheltered_listener = true;
        }
        if let Some((y, material)) = crate::city::west_field::roof(x, z) {
            sample.impact_y = street + y;
            sample.material = material;
            sample.sheltered_listener = true;
        }
        if let Some(y) = self.fronts.over(x, z) {
            sample.impact_y = y;
            sample.material = CoverMaterial::Tile;
            sample.sheltered_listener = true;
        }
        if let Some(y) = crate::city::wickmarket::roof(x, z) {
            sample.impact_y = street + y;
            sample.material = CoverMaterial::Tile;
            sample.sheltered_listener = true;
        }
        // The houses in Skinners' Court have one height, and the court falls away between them.
        if let Some(y) = crate::city::skinners::roof(x, z) {
            sample.impact_y = self.ground.y(crate::city::skinners::COURT) + y;
            sample.material = CoverMaterial::Tile;
            sample.sheltered_listener = true;
        }
        // Up on the wall the rain ends on the walk, on the roof in the corner and on the towers.
        if let Some(over) = crate::city::wall_walk::rain::over(x, z) {
            sample.impact_y = self.ground.raise(DVec3::new(x.into(), over.y.into(), z.into())).y as f32;
            sample.material = over.material;
            sample.sheltered_listener = over.dry;
        }
        // Here the two-metre cells used to leave the last 1.2 m of the
        // bread awning wet. Clip the rain and the listener to the same hem.
        if let Some(y) = crate::city::bread_awning::height(x, z) {
            sample.impact_y = street + y;
            sample.material = CoverMaterial::Canvas;
            sample.sheltered_listener = true;
        }
        sample
    }

    pub fn is_sheltered(&self, position: Vec3) -> bool {
        let sample = self.sample(position.x, position.z);
        sample.sheltered_listener && position.y < sample.impact_y - 0.15
    }

    /// Is this a room with walls round it? Not an awning, a well house or the vault of a gate,
    /// where the light of the street comes in from the sides.
    pub fn is_indoors(&self, position: Vec3) -> bool {
        let apse = position.xz().distance(LANTHORN_APSE) < LANTHORN_APSE_M;
        (apse && self.ground.level(position).y < LANTHORN_M)
            || ROOMS.iter().any(|room| self.is_in(room, position))
    }

    /// Is the shade of the day as deep here as in a room? It is in Gaunt Passage, in the Hungry
    /// Ox and in the towers that one goes through on the wall too. But the street goes on at both ends of the one and in the doors of the other, and in
    /// the rain or by night that is not to grow dark for who comes in.
    pub fn is_in_deep_shade(&self, position: Vec3) -> bool {
        self.is_indoors(position)
            || GAUNT_HALL.iter().any(|part| self.is_in(part, position))
            || crate::city::hungry_ox::within(self.ground.level(position))
            || crate::city::wall_walk::rain::within(self.ground.level(position))
    }

    fn is_in(&self, &([x0, z0, x1, z1], top): &([f32; 4], f32), position: Vec3) -> bool {
        self.ground.level(position).y < top && Rect::new(x0, z0, x1, z1).contains(position.xz())
    }

    pub fn bounds(&self) -> (Vec2, Vec2) {
        (Vec2::new(MIN_X, MIN_Z), Vec2::new(MAX_X, MAX_Z))
    }

    fn index(&self, x: f32, z: f32) -> Option<usize> {
        if !x.is_finite() || !z.is_finite() || x < MIN_X || z < MIN_Z {
            return None;
        }
        let col = ((x - MIN_X) / CELL_M) as usize;
        let row = ((z - MIN_Z) / CELL_M) as usize;
        (row < self.height && col < self.width).then_some(row * self.width + col)
    }

    fn rasterize_rect(
        &mut self,
        min: Vec2,
        max: Vec2,
        impact_y: f32,
        material: CoverMaterial,
        sheltered: bool,
    ) {
        self.rasterize(
            &[
                [min.x, min.y],
                [max.x, min.y],
                [max.x, max.y],
                [min.x, max.y],
            ],
            impact_y,
            material,
            sheltered,
        );
    }

    /// A roof this high over its own ground, which is that in the middle of it. No
    /// house has its floor more than 1.6 m from there.
    fn rasterize(
        &mut self,
        polygon: &[[f32; 2]],
        impact_y: f32,
        material: CoverMaterial,
        sheltered: bool,
    ) {
        if polygon.len() < 3 || !impact_y.is_finite() {
            return;
        }
        let middle = polygon.iter().copied().map(Vec2::from).sum::<Vec2>() / polygon.len() as f32;
        let roof = middle.extend(impact_y).xzy().as_dvec3();
        // Up in the pawnshop this is its floor, and not the court below.
        let impact_y = self.ground.raise(roof).y as f32;
        let min_x = polygon.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        let max_x = polygon
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = polygon.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max_z = polygon
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let first_col = (((min_x - MIN_X) / CELL_M).floor() as isize).max(0) as usize;
        let last_col = (((max_x - MIN_X) / CELL_M).ceil() as usize).min(self.width);
        let first_row = (((min_z - MIN_Z) / CELL_M).floor() as isize).max(0) as usize;
        let last_row = (((max_z - MIN_Z) / CELL_M).ceil() as usize).min(self.height);
        for row in first_row..last_row {
            for col in first_col..last_col {
                let point = [
                    MIN_X + (col as f32 + 0.5) * CELL_M,
                    MIN_Z + (row as f32 + 0.5) * CELL_M,
                ];
                if !point_in_polygon(point, polygon) {
                    continue;
                }
                let cell = &mut self.cells[row * self.width + col];
                if impact_y >= cell.impact_y {
                    cell.impact_y = impact_y;
                    cell.material = material;
                }
                cell.sheltered_listener |= sheltered;
            }
        }
    }

    fn rasterize_road_surface(&mut self, a: [f32; 2], b: [f32; 2], half_width: f32) {
        if !half_width.is_finite() || half_width <= 0.0 {
            return;
        }
        let min_x = a[0].min(b[0]) - half_width;
        let max_x = a[0].max(b[0]) + half_width;
        let min_z = a[1].min(b[1]) - half_width;
        let max_z = a[1].max(b[1]) + half_width;
        let first_col = (((min_x - MIN_X) / CELL_M).floor() as isize).max(0) as usize;
        let last_col = (((max_x - MIN_X) / CELL_M).ceil() as usize).min(self.width);
        let first_row = (((min_z - MIN_Z) / CELL_M).floor() as isize).max(0) as usize;
        let last_row = (((max_z - MIN_Z) / CELL_M).ceil() as usize).min(self.height);
        for row in first_row..last_row {
            for col in first_col..last_col {
                let point = [
                    MIN_X + (col as f32 + 0.5) * CELL_M,
                    MIN_Z + (row as f32 + 0.5) * CELL_M,
                ];
                if distance_squared_to_segment(point, a, b) <= half_width * half_width {
                    self.cells[row * self.width + col].puddle_surface = true;
                }
            }
        }
    }

    fn rasterize_puddle_polygon(&mut self, polygon: &[[f32; 2]]) {
        if polygon.len() < 3 {
            return;
        }
        let min_x = polygon
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min);
        let max_x = polygon
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = polygon
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min);
        let max_z = polygon
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let first_col = (((min_x - MIN_X) / CELL_M).floor() as isize).max(0) as usize;
        let last_col = (((max_x - MIN_X) / CELL_M).ceil() as usize).min(self.width);
        let first_row = (((min_z - MIN_Z) / CELL_M).floor() as isize).max(0) as usize;
        let last_row = (((max_z - MIN_Z) / CELL_M).ceil() as usize).min(self.height);
        for row in first_row..last_row {
            for col in first_col..last_col {
                let point = [
                    MIN_X + (col as f32 + 0.5) * CELL_M,
                    MIN_Z + (row as f32 + 0.5) * CELL_M,
                ];
                if point_in_polygon(point, polygon) {
                    self.cells[row * self.width + col].puddle_surface = true;
                }
            }
        }
    }
}

fn distance_squared_to_segment(point: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let point = Vec2::from_array(point);
    let a = Vec2::from_array(a);
    let b = Vec2::from_array(b);
    let edge = b - a;
    let length_squared = edge.length_squared();
    if length_squared <= f32::EPSILON {
        return point.distance_squared(a);
    }
    let along = ((point - a).dot(edge) / length_squared).clamp(0.0, 1.0);
    point.distance_squared(a + edge * along)
}

fn roof_material(material: &str) -> CoverMaterial {
    match material {
        "slate" | "limestone" => CoverMaterial::Slate,
        "terracotta" | "stone_timber" => CoverMaterial::Tile,
        "thatch" => CoverMaterial::Thatch,
        "timber" | "half_timber" => CoverMaterial::Timber,
        _ => CoverMaterial::Stone,
    }
}

fn point_in_polygon(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut previous = polygon.len() - 1;
    for current in 0..polygon.len() {
        let [x0, z0] = polygon[current];
        let [x1, z1] = polygon[previous];
        if (z0 > point[1]) != (z1 > point[1])
            && point[0] < (x1 - x0) * (point[1] - z0) / (z1 - z0) + x0
        {
            inside = !inside;
        }
        previous = current;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim::rooms::{ROOMS_JSON, Rooms};

    /// Places under a roof, by their height over the street or the floor.
    const COVERED: [(&str, Vec3); 30] = [
        ("Lanthorn nave", Vec3::new(0.0, 1.5, 20.0)),
        ("Bellfoot Passage", Vec3::new(35.8, 1.5, -167.0)),
        ("Chain Bridge", Vec3::new(-213.5, 1.5, 297.5)),
        ("Wickmarket awning", Vec3::new(-15.05, 1.5, 249.55)),
        ("Ford Well roof", Vec3::new(88.0, 1.5, 35.0)),
        ("Tallage court stair", Vec3::new(-180.55, 2.9, 27.9)),
        ("Tallage court landing", Vec3::new(-180.55, 4.9, 32.4)),
        ("Stone House", Vec3::new(44.5, 1.5, -207.2)),
        ("dev hall", Vec3::new(178.0, 4.65, -456.0)),
        ("Gaunt Passage", Vec3::new(-158.4, 1.5, 15.0)),
        ("Gaunt salt hall", Vec3::new(-159.0, 1.5, -10.0)),
        ("the masons' workshop", Vec3::new(200.6, 1.5, 119.4)),
        ("its loft", Vec3::new(203.0, 5.0, 118.6)),
        ("Tally Bridge", Vec3::new(-213.4, 1.5, 73.6)),
        ("the hall of the toll", Vec3::new(-194.5, 1.5, 78.5)),
        ("the arch at the Bellstand", Vec3::new(31.2, 1.5, -206.8)),
        ("Saint Maren's north door", Vec3::new(-115.4, 1.5, -254.0)),
        ("the gate of her yard", Vec3::new(-174.6, 1.5, -271.8)),
        ("the Wax Gate", Vec3::new(-17.0, 1.5, 281.0)),
        ("the chandlers' pound-house", Vec3::new(-8.5, 1.5, 237.0)),
        ("the Eel Bridge", Vec3::new(-248.5, 1.5, -243.0)),
        ("the sail beside it", Vec3::new(-253.0, 1.5, -254.0)),
        ("the gate of the Moorings", Vec3::new(-278.0, 1.5, -307.5)),
        ("their loading gallery", Vec3::new(-283.0, 1.5, -297.0)),
        ("the room of the Hungry Ox", Vec3::new(-233.1, 1.5, -332.4)),
        ("its door to the Cut", Vec3::new(-227.1, 1.5, -331.2)),
        ("the lane behind it", Vec3::new(-231.9, 1.5, -323.4)),
        ("the passage of the Reed Postern", Vec3::new(-318.5, 1.5, -374.5)),
        ("its doorway", Vec3::new(-327.9, 1.5, -373.3)),
        ("its arch to the city", Vec3::new(-309.6, 1.5, -375.6)),
    ];

    #[test]
    fn named_cover_probes_and_open_square_are_classified() {
        let map = PrecipitationOcclusionMap::default();
        for (name, point) in COVERED {
            assert!(map.is_sheltered(point), "{name} should be covered");
            assert!(map.sample(point.x, point.z).impact_y > point.y);
        }
        assert!(!map.is_sheltered(Vec3::new(-17.5, 1.5, 241.5)));
        // Beside the arches, where the plan still has the bridge.
        assert!(!map.is_sheltered(Vec3::new(-213.4, 1.5, 78.5)));
        // Before the Reed Postern, on both sides.
        assert!(!map.is_sheltered(Vec3::new(-331.4, 1.5, -372.9)));
        assert!(!map.is_sheltered(Vec3::new(-306.6, 1.5, -376.0)));
    }

    /// The same roofs, squares and open streets at both heights. In both the rain ends on
    /// the paving, and in the level city on the raised flags of the Cut as well.
    #[test]
    fn the_rain_ends_on_the_streets_of_both_cities() {
        let ground = Ground::of(City::Terraces);
        let margin = cut_margin();
        let level = PrecipitationOcclusionMap::of(City::Level, Ground::of(City::Level));
        let terraces = PrecipitationOcclusionMap::of(City::Terraces, ground.clone());
        let (mut roofs, mut sunk, mut open, mut flags) = (0, 0, 0, 0);
        let mut lowest = f32::INFINITY;
        let (mut apart, mut hoist) = (Vec::new(), 0);
        for row in (0..level.height).step_by(3) {
            for col in (0..level.width).step_by(3) {
                let x = MIN_X + (col as f32 + 0.3) * CELL_M;
                let z = MIN_Z + (row as f32 + 0.6) * CELL_M;
                let street = ground.y(Vec2::new(x, z));
                let [low, high] = [&level, &terraces].map(|map| map.sample(x, z));
                let kerb = margin.ground_lift(x, z);
                flags += usize::from(kerb > 0.2);
                assert_eq!(low.ground_y, kerb + PAVING_M);
                assert_eq!(high.ground_y, street + PAVING_M);
                // Two houses at Tanners' Slip stand on the wall over the yard in one city, and a
                // little farther back in the other. Between the two there is a roof in one only.
                let [here, there] = [false, true].map(|climbs| {
                    let roof = crate::city::tanners::roof(x, z, climbs);
                    roof.is_some()
                });
                if here != there {
                    assert_ne!(high.material, low.material, "{x}, {z}");
                    apart.push((x, z));
                    continue;
                }
                // The merchant's hoist over a stair in the south is in the city that climbs alone.
                let [here, there] = [&level, &terraces].map(|map| map.fronts.over(x, z).is_some());
                if here != there {
                    assert!(there && low.material == CoverMaterial::Open, "{x}, {z}");
                    hoist += 1;
                    continue;
                }
                assert_eq!(high.material, low.material, "{x}, {z}");
                assert_eq!(high.sheltered_listener, low.sheltered_listener);
                assert_eq!(high.puddle_surface, low.puddle_surface);
                // The treads of the walk by the Bellstand are no roofs.
                if crate::city::walk_rain_surface(x, z).is_some() {
                    assert_eq!(high.impact_y, street + low.impact_y);
                } else if low.material != CoverMaterial::Open {
                    roofs += 1;
                    sunk += usize::from(low.impact_y < street);
                    lowest = lowest.min(high.impact_y - street);
                } else {
                    open += 1;
                    assert_eq!(low.impact_y, low.ground_y);
                    assert_eq!(high.impact_y, high.ground_y);
                }
            }
        }
        eprintln!(
            "KAJ_RAIN roofs={roofs} sunk={sunk} open={open} flags={flags} lowest={lowest:.2}"
        );
        assert!(lowest > 2.5, "a roof {lowest} m over the street");
        // By their fronts and their backs, and nowhere else.
        let by_the_wall =
            |(x, z): &(f32, f32)| (-314.0..-300.0).contains(x) && (-242.0..-202.0).contains(z);
        assert!((1..=4).contains(&apart.len()) && apart.iter().all(by_the_wall));
        assert_eq!(hoist, 1);
        assert!(flags > 20, "only {flags} places on the margin of the Cut");
        // The roofs of the level city are below half of these streets.
        assert!(open > 10_000 && roofs > 4_000 && sunk * 5 > roofs * 2);

        let mut wet = 0;
        for (name, point) in COVERED {
            let there = ground.raise(point.as_dvec3()).as_vec3();
            assert!(terraces.is_sheltered(there), "{name} should be covered");
            wet += usize::from(!level.is_sheltered(there));
        }
        assert!(
            wet > 3,
            "the old roofs cover all but {wet} of them up there too"
        );
        assert!(!terraces.is_sheltered(ground.over(Vec3::new(-17.5, 1.5, 241.5))));
    }

    /// The plan has the church and its yard as one house. It rains on the graves, and not in
    /// the air over them.
    #[test]
    fn the_churchyard_of_saint_maren_lies_under_the_open_sky() {
        for city in [City::Level, City::Terraces] {
            let map = PrecipitationOcclusionMap::of(city, Ground::of(city));
            for (x, z) in [
                (-150.0, -290.0),
                (-160.0, -280.0),
                (-125.0, -285.0),
                (-160.0, -245.0),
            ] {
                let sample = map.sample(x, z);
                assert_eq!(sample.material, CoverMaterial::Open, "{x}, {z}");
                assert_eq!(sample.impact_y, sample.ground_y);
            }
            for (x, z) in [
                (-140.5, -250.0),
                (-160.0, -262.0),
                (-120.0, -263.0),
                (-140.0, -290.0),
            ] {
                let sample = map.sample(x, z);
                assert_eq!(sample.material, CoverMaterial::Tile, "{x}, {z}");
                assert!(sample.impact_y > sample.ground_y + 6.0, "{sample:?}");
            }
        }
    }

    /// The plan has the bridge as broad as the shelter under it. Now it is dry under the sails, up
    /// to the wall of the warehouse, and beyond them it rains on both sides of the bridge.
    #[test]
    fn it_rains_beside_the_eel_bridge_and_not_under_its_sails() {
        use CoverMaterial::{Canvas, Open, Timber};
        for city in [City::Level, City::Terraces] {
            let ground = Ground::of(city);
            let map = PrecipitationOcclusionMap::of(city, ground.clone());
            for (x, z, material, height) in [
                (-248.5, -256.4, Timber, 7.3),
                (-248.5, -243.0, Timber, 7.3),
                (-253.0, -251.0, Canvas, 3.8),
                (-244.0, -251.0, Canvas, 3.8),
                (-280.0, -300.0, Canvas, 6.0),
                (-268.5, -303.0, Canvas, 6.2),
                (-253.0, -245.0, Open, 0.0),
                (-244.0, -245.0, Open, 0.0),
                // The stair down from its outer end, and the yard of the Moorings.
                (-250.0, -238.0, Open, 0.0),
                (-275.0, -295.0, Open, 0.0),
            ] {
                let sample = map.sample(x, z);
                assert_eq!(sample.material, material, "{x}, {z}");
                if material == Open {
                    assert_eq!(sample.impact_y, sample.ground_y, "{x}, {z}");
                } else {
                    let over = sample.impact_y - ground.y(Vec2::new(x, z));
                    assert!((over - height).abs() < 0.1, "{x}, {z}: {over} m");
                }
            }
            // Where the simulation lets people wait: from the wall to seven metres out from the
            // middle of the shelter, between the outer edges of the sails.
            for i in 0..=22 {
                for j in 0..=11 {
                    let at = Vec3::new(-253.75 + 0.5 * i as f32, 1.5, -256.4 + 0.5 * j as f32);
                    let there = ground.raise(at.as_dvec3()).as_vec3();
                    assert!(map.is_sheltered(there), "{at}");
                }
            }
        }
    }

    /// The Stone House from wall to wall, and the rooms of the dev building. Outside the
    /// door of the one and on the gallery of the other it rains.
    #[test]
    fn no_rain_falls_in_the_houses_that_are_built_by_hand() {
        let rooms = Rooms::parse(ROOMS_JSON).unwrap();
        let rooms = rooms
            .spaces
            .iter()
            .filter(|room| room.id.starts_with("dev_"));
        let mut rooms: Vec<[Vec3; 2]> = rooms
            .map(|room| [room.min.as_vec3(), room.max.as_vec3()])
            .collect();
        assert_eq!(rooms.len(), 2);
        rooms.push([Vec3::new(39.0, 0.0, -210.5), Vec3::new(49.3, 4.4, -203.9)]);
        for city in [City::Level, City::Terraces] {
            let ground = Ground::of(city);
            let map = PrecipitationOcclusionMap::of(city, ground.clone());
            let dry = |at: Vec3| map.is_sheltered(ground.raise(at.as_dvec3()).as_vec3());
            for [min, max] in &rooms {
                for i in 0..=24 {
                    for j in 0..=24 {
                        let share = Vec3::new(i as f32, 0.0, j as f32) / 24.0;
                        let mut at = min + (max - min) * share;
                        // Not on the line itself, where the next square begins.
                        at.x = at.x.clamp(min.x + 0.01, max.x - 0.01);
                        at.z = at.z.clamp(min.z + 0.01, max.z - 0.01);
                        assert!(dry(at + Vec3::Y * 1.5), "{at}");
                    }
                }
            }
            for wet in [Vec3::new(37.5, 1.5, -206.8), Vec3::new(180.0, 4.65, -453.2)] {
                assert!(!dry(wet), "{wet}");
            }
        }
    }

    #[test]
    fn bellfoot_rain_distinguishes_the_porch_the_walk_and_the_light_slot() {
        use CoverMaterial::{Open, Stone, Timber};
        let map = PrecipitationOcclusionMap::default();
        for (x, z, y, material) in [
            (37.5, -170.0, 3.24, Timber),
            (37.5, -167.0, 4.20, Timber),
            (40.5, -163.5, 2.765, Stone),
            (40.5, -175.86, 8.71, Stone),
            (41.4, -175.86, 8.71, Stone),
            (33.0, -175.86, 8.71, Stone),
        ] {
            let surface = map.sample(x, z);
            assert_eq!(surface.material, material);
            assert!(
                (surface.impact_y - y).abs() < 0.001,
                "{x}, {z}: {surface:?}"
            );
            assert!(map.is_sheltered(Vec3::new(x, y - 0.16, z)));
            assert!(!map.is_sheltered(Vec3::new(x, y - 0.14, z)));
            assert!(!map.is_sheltered(Vec3::new(x, y + 1.552, z)));
        }
        // The slot and the step adjoining it share a two-metre cell.
        for (x, z) in [(38.82, -170.0), (33.0, -164.0), (28.8, -170.0)] {
            let sample = map.sample(x, z);
            assert_eq!(sample.material, Open, "{x}, {z}");
            assert!(!sample.sheltered_listener);
        }
        assert_eq!(map.sample(39.1, -170.0).material, Stone);
        assert!(crate::city::walk_rain_surface(-31.0, 161.0).is_none());
    }

    #[test]
    fn a_room_has_walls_and_an_awning_has_none() {
        for city in [City::Level, City::Terraces] {
            let ground = Ground::of(city);
            let map = PrecipitationOcclusionMap::of(city, ground.clone());
            let there = |at: Vec3| ground.raise(at.as_dvec3()).as_vec3();
            for (name, point) in COVERED {
                let room = ["Lanthorn nave", "Stone House"].contains(&name);
                assert_eq!(map.is_indoors(there(point)), room, "{name}");
                let deep = room || name.starts_with("Gaunt") || name == "the room of the Hungry Ox";
                assert_eq!(map.is_in_deep_shade(there(point)), deep, "{name}");
            }
            for (name, point) in [
                ("the south aisle", Vec3::new(-41.0, 1.5, 40.0)),
                ("an arm of the Lanthorn", Vec3::new(60.0, 1.5, -23.0)),
                ("the ambulatory", Vec3::new(12.0, 1.5, -97.0)),
                ("the pawnshop", Vec3::new(-192.4, 1.75, 44.3)),
                ("its loft", Vec3::new(-190.0, 4.9, 33.2)),
                ("by the wall to its yard", Vec3::new(-181.96, 4.9, 36.0)),
            ] {
                assert!(map.is_indoors(there(point)), "{name}");
            }
            for (name, point) in [
                ("by the last Gaunt lantern", Vec3::new(-157.2, 1.5, 25.2)),
                ("its arcade", Vec3::new(-163.0, 1.5, 26.7)),
            ] {
                assert!(map.is_in_deep_shade(there(point)), "{name}");
                assert!(!map.is_indoors(there(point)), "{name}");
            }
            for (name, point) in [
                ("before the west door", Vec3::new(0.0, 1.5, 84.0)),
                ("beside the apse", Vec3::new(35.0, 1.5, -100.0)),
                ("before the pawnshop", Vec3::new(-197.9, 1.5, 35.0)),
                ("before the Gaunt arch", Vec3::new(-160.0, 1.5, -17.0)),
                ("over its lane", Vec3::new(-159.0, 5.0, 5.0)),
                ("where the lane has no roof", Vec3::new(-158.4, 1.5, 23.0)),
                ("over the roof of an aisle", Vec3::new(30.0, 25.0, 40.0)),
                ("over the dome", Vec3::new(0.0, 90.0, -23.0)),
            ] {
                assert!(!map.is_in_deep_shade(there(point)), "{name}");
            }
        }
    }

    #[test]
    fn flying_above_a_roof_is_exposed_but_keeps_the_roof_impact() {
        let map = PrecipitationOcclusionMap::default();
        let sample = map.sample(0.0, 20.0);
        assert!(sample.impact_y > 50.0);
        assert!(!map.is_sheltered(Vec3::new(0.0, sample.impact_y + 5.0, 20.0)));
    }

    #[test]
    fn puddle_surface_follows_cobbles_and_excludes_the_dry_cut() {
        let map = PrecipitationOcclusionMap::default();
        assert!(map.sample(-17.5, 241.5).puddle_surface);
        assert!(!map.sample(-213.5, -140.0).puddle_surface);
    }

    #[test]
    fn committed_cover_grid_stays_within_its_memory_budget() {
        let map = PrecipitationOcclusionMap::default();
        let bytes = map.cells.len() * std::mem::size_of::<CoverSample>();
        assert!(bytes < 8 * 1024 * 1024, "cover map uses {bytes} bytes");
    }
}
