//! The pawnshop on the Tallage and the court behind it (M8): two properties
//! that meet only upstairs.
//!
//! The plan building `named_copp_shop` keeps its own walls and roof from
//! [`SHELL_BASE_Y`] up. Everything under that is built here: the shop, one
//! step up off the square behind its street door; the stair and the pledge
//! loft over it; the comparison room next to the loft, through the service
//! door; and the court stair from that room down to the court. Four walls close
//! the court, so on foot the way round from the one door to the other is out
//! past the toll-house and back up the lane by the salt cellar.
//!
//! North is +x and west is +z: the shop fronts the square on its south face,
//! the court lies to its north, and the yard with the goods door to its west.
//!
//! The rooms' spaces, nodes, doors and furniture are in
//! `assets/world/rooms.json`; `dev_house` hangs the doors and draws the
//! furniture, and its tests hold these blocks to that file. The shop's raised
//! floor fills its whole footprint in the walk band, so to the 2D nav bake the
//! building is solid.

use std::collections::BTreeMap;

use bevy::prelude::*;
use cathedral_sim::rooms::{ROOMS_JSON, Rooms};

use super::{
    CityMaterials, CityMeshes, FacadeOpening, MeshData, OpeningKind, SACKING, add_hoist_beam,
    add_oriented_box, add_rope_ribbons, add_sack, add_timber_framing, building_tint, grime_shade,
    house_stone, plan::CityPlan, spawn_batch, spawn_mesh_named, stable_hash,
};
use crate::{controller::CollisionWorld, smart_actors::WorldClockState};

/// Where `named_copp_shop`'s own storey starts, over the rooms built here.
pub(super) const SHELL_BASE_Y: f32 = 6.3;

const SHOP_FLOOR_Y: f32 = 0.175;
const UPPER_FLOOR_Y: f32 = 3.325;
/// Stone below this, plaster and timber above, on the Tallage side.
const STONE_TOP_Y: f32 = 3.1;
/// Where the two properties meet: south of it the pawnshop, plaster and timber
/// over stone; north of it the house the comparison room is in, stone to the
/// eaves.
const SEAM_X: f32 = -188.75;

const TREADS: usize = 18;
const RISE_M: f32 = 0.175;
const GOING_M: f32 = 0.28;

/// The court stair's foot, and the landing its treads climb to.
const COURT_FOOT_Z: f32 = 26.16;
const LANDING_Z: f32 = COURT_FOOT_Z + GOING_M * TREADS as f32;
/// How far the stair's parapet stands over the highest tread beside it, which
/// is more than a jump, and its roof over every tread and over the landing.
/// Whoever walks down leaves the treads for a moment and needs more room than
/// they would standing. Nobody stands upright between the parapet and the roof,
/// so there is no way off the stair but its foot.
const PARAPET_M: f32 = 1.3;
const STAIR_ROOF_M: f32 = 3.3;
const HOOD_M: f32 = 3.0;
/// Where the raked roof meets the level hood, two treads before the landing.
const HOOD_Z: f32 = LANDING_Z - (STAIR_ROOF_M - HOOD_M) * GOING_M / RISE_M;
const TREADS_PER_PARAPET_STEP: usize = 3;
pub(crate) const STAIR_ROOF_X: [f32; 2] = [-181.3, -179.35];
/// Where the court stair's roof runs, from the rake's foot to the hood's
/// end over the landing: `weather::cover` keeps rain off what is under it.
pub(crate) const COURT_STAIR_ROOF_Z: [f32; 2] = [COURT_FOOT_Z - 0.35, 33.05];

/// The hoist hangs over the middle of the loading stone, off the front.
const FRONT_X: f32 = -196.3;
const HOIST_Z: f32 = 39.8;
/// Its loading hatch, which `build_buildings` cuts in the front of the storey
/// over these rooms (the plan polygon's edge 3, running south from z 46.6) as
/// it cuts that storey's windows: clear of them, and studs keep off it.
pub(super) const HOIST_HATCH: (usize, FacadeOpening) = (
    3,
    FacadeOpening {
        along: 46.6 - HOIST_Z,
        center_y: SHELL_BASE_Y + 0.8,
        width: 1.1,
        height: 1.6,
        hash: 0,
        kind: OpeningKind::Door,
    },
);
/// The beam, under the eave as `build_hoist_gantries` hangs every beam, its
/// brace footed on the hatch's lintel, and its pulley block over the stone.
const HOIST_BEAM_Y: f32 = 9.15;
const HOIST_REACH_M: f32 = 0.8;
const ROPE_TOP: Vec3 = Vec3::new(FRONT_X - HOIST_REACH_M + 0.1, HOIST_BEAM_Y - 0.31, HOIST_Z);
/// Where the load stands, on the loading stone and on the hatch's sill.
const LOAD_LOW_Y: f32 = 0.5;
const LOAD_HIGH_Y: f32 = SHELL_BASE_Y + 0.12;
const LOAD_HEIGHT_M: f32 = 0.44;

/// The rope and the load of the hoist, which [`pose_hoist`] moves.
#[derive(Component, Debug, Clone, Copy)]
pub(super) enum HoistPart {
    Rope,
    Load,
}

impl HoistPart {
    /// Where this part is with the load `height` of the way up to the hatch.
    fn pose(self, height: f64) -> Transform {
        let foot = LOAD_LOW_Y + (LOAD_HIGH_Y - LOAD_LOW_Y) * height as f32;
        match self {
            HoistPart::Rope => Transform::from_translation(ROPE_TOP).with_scale(Vec3::new(
                1.0,
                ROPE_TOP.y - foot - LOAD_HEIGHT_M,
                1.0,
            )),
            HoistPart::Load => Transform::from_translation(ROPE_TOP.with_y(foot)),
        }
    }
}

/// The hoist keeps the clock (`cathedral_sim::hoist`); with no clock it stays
/// where it is.
pub(super) fn pose_hoist(
    clock: Option<Res<WorldClockState>>,
    mut parts: Query<(&HoistPart, &mut Transform)>,
    trial: Option<Res<super::terrain_trial::View>>,
) {
    let Some(clock) = clock.filter(|clock| clock.present) else {
        return;
    };
    let height = cathedral_sim::hoist::height(clock.fraction);
    let lift = trial_lift(trial.as_deref());
    for (part, mut transform) in &mut parts {
        let pose = part.pose(height);
        let pose = pose.with_translation(pose.translation + Vec3::Y * lift);
        transform.set_if_neq(pose);
    }
}

/// The pawnshop, its rooms and the hoist go up as one, with the plan's shell.
pub(super) fn trial_lift(trial: Option<&super::terrain_trial::View>) -> f32 {
    trial.map_or(0., |view| view.town_lift("named_copp_shop"))
}

/// What begins at the ground goes down into it in a lifted town, where the soil
/// slopes and is drawn a little lower than the heights.
pub(super) fn trial_foot(trial: Option<&super::terrain_trial::View>, min: Vec3) -> Vec3 {
    const DEEP_M: f32 = 0.6;
    if min.y == 0. && trial_lift(trial) > 0. {
        min.with_y(-DEEP_M)
    } else {
        min
    }
}

/// What stands on ground of its own, as ranges of x and z: the four walls that
/// close the court, the loading stone, the lower beam and the writer's desk.
const STANDS_FREE: [[[f32; 2]; 2]; 7] = [
    [[-182.42, -181.38], [46.28, 53.2]],
    [[-182.0, -176.5], [21.38, 22.62]],
    [[-160.3, -157.9], [56.88, 58.12]],
    [[-169.12, -166.28], [31.68, 33.52]],
    [[-197.6, -196.4], [39.2, 40.4]],
    [[-175.95, -172.05], [30.7, 31.3]],
    [[-171.65, -170.35], [25.3, 26.04]],
];

/// The ground under a box that stands free of the house.
fn own_ground(trial: Option<&super::terrain_trial::View>, (min, max): (Vec3, Vec3)) -> Option<f32> {
    let [x, z] = STANDS_FREE
        .into_iter()
        .find(|[x, z]| x[0] <= min.x && max.x <= x[1] && z[0] <= min.z && max.z <= z[1])?;
    Some(trial?.ground(Vec2::new(x[0] + x[1], z[0] + z[1]) * 0.5))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stuff {
    Limestone,
    Fieldstone,
    Plaster,
    Timber,
    DarkWood,
    Slate,
    Iron,
    Lantern,
}

/// A box: what it is of, then its x, y and z ranges.
type Block = (Stuff, [f32; 2], [f32; 2], [f32; 2]);

use Stuff::{DarkWood, Fieldstone, Iron, Lantern, Limestone, Plaster, Slate, Timber};

#[rustfmt::skip]
const MASONRY: &[Block] = &[
    // The house east of the shop, solid; then the one behind its party wall,
    // solid too, but for the comparison room over its east end.
    (Fieldstone, [-196.3, -181.3], [0.0, STONE_TOP_Y], [19.6, 29.85]),
    (Plaster, [-196.3, SEAM_X], [STONE_TOP_Y, SHELL_BASE_Y], [19.6, 29.85]),
    (Fieldstone, [SEAM_X, -181.3], [STONE_TOP_Y, SHELL_BASE_Y], [19.6, 29.85]),
    (Fieldstone, [SEAM_X, -181.3], [0.0, STONE_TOP_Y], [29.85, 46.6]),
    (Timber, [SEAM_X, -181.3], [STONE_TOP_Y, UPPER_FLOOR_Y], [29.85, 38.4]),
    (Fieldstone, [SEAM_X, -181.3], [STONE_TOP_Y, SHELL_BASE_Y], [38.4, 46.6]),
    // The shop: floor, the front round its street door, the yard wall, and the
    // party wall round the service door.
    (Limestone, [-196.3, -189.05], [0.0, SHOP_FLOOR_Y], [29.85, 46.6]),
    (Fieldstone, [-196.3, -196.0], [0.0, STONE_TOP_Y], [29.85, 34.4]),
    (Fieldstone, [-196.3, -196.0], [0.0, STONE_TOP_Y], [35.6, 46.6]),
    (Fieldstone, [-196.3, -196.0], [2.375, STONE_TOP_Y], [34.4, 35.6]),
    (Plaster, [-196.3, -196.0], [STONE_TOP_Y, SHELL_BASE_Y], [29.85, 46.6]),
    (Fieldstone, [-196.0, -189.05], [0.0, STONE_TOP_Y], [46.3, 46.6]),
    (Plaster, [-196.0, -189.05], [STONE_TOP_Y, SHELL_BASE_Y], [46.3, 46.6]),
    (Fieldstone, [-189.05, -188.75], [0.0, UPPER_FLOOR_Y], [29.85, 46.6]),
    (Plaster, [-189.05, -188.75], [UPPER_FLOOR_Y, SHELL_BASE_Y], [29.85, 32.65]),
    (Plaster, [-189.05, -188.75], [5.525, SHELL_BASE_Y], [32.65, 33.75]),
    (Plaster, [-189.05, -188.75], [UPPER_FLOOR_Y, SHELL_BASE_Y], [33.75, 46.6]),
    // The loft's floor round the stairwell, and the boards that rail it.
    (Timber, [-196.0, -190.4], [STONE_TOP_Y, UPPER_FLOOR_Y], [29.85, 46.3]),
    (Timber, [-190.4, -189.05], [STONE_TOP_Y, UPPER_FLOOR_Y], [29.85, 36.36]),
    (Timber, [-190.4, -189.05], [STONE_TOP_Y, UPPER_FLOOR_Y], [41.4, 46.3]),
    (Timber, [-190.48, -190.4], [UPPER_FLOOR_Y, 4.325], [36.36, 41.48]),
    (Timber, [-190.4, -189.05], [UPPER_FLOOR_Y, 4.325], [41.4, 41.48]),
    // The comparison room's court wall, round the court door.
    (Fieldstone, [-181.6, -181.3], [UPPER_FLOOR_Y, SHELL_BASE_Y], [29.85, 31.35]),
    (Fieldstone, [-181.6, -181.3], [5.525, SHELL_BASE_Y], [31.35, 32.45]),
    (Fieldstone, [-181.6, -181.3], [UPPER_FLOOR_Y, SHELL_BASE_Y], [32.45, 38.4]),
    // Boarded ceilings over the loft and the room.
    (Timber, [-196.0, -189.05], [6.2, SHELL_BASE_Y], [29.85, 46.3]),
    (Timber, [-188.75, -181.6], [6.2, SHELL_BASE_Y], [29.85, 38.4]),
    // The counter.
    (Timber, [-196.0, -192.2], [SHOP_FLOOR_Y, 1.1], [42.6, 43.3]),
    (DarkWood, [-196.0, -192.14], [1.1, 1.16], [42.54, 43.36]),
    // The court stair's landing. The shelf its end parapet stands on is over
    // the walk band, off the ground the plan's east door edge is stood at.
    (Limestone, [-181.3, -179.8], [0.0, UPPER_FLOOR_Y], [LANDING_Z, 32.6]),
    (Limestone, [-181.3, -179.5], [2.9, UPPER_FLOOR_Y], [32.6, 32.9]),
    (Limestone, [-179.8, -179.5], [0.0, UPPER_FLOOR_Y + PARAPET_M], [LANDING_Z, 32.6]),
    (Limestone, [-179.8, -179.5], [UPPER_FLOOR_Y, UPPER_FLOOR_Y + PARAPET_M], [32.6, 32.9]),
    (Limestone, [-181.3, -179.8], [UPPER_FLOOR_Y, UPPER_FLOOR_Y + PARAPET_M], [32.6, 32.9]),
    // The walls that close the court, with their copings. The map draws them
    // too (`scripts/generate_top_down_map.py`).
    (Limestone, [-182.3, -181.5], [0.0, 6.5], [46.4, 53.2]),
    (Limestone, [-182.0, -176.5], [0.0, 6.5], [21.5, 22.5]),
    (Limestone, [-160.3, -157.9], [0.0, 6.5], [57.0, 58.0]),
    (Limestone, [-169.0, -166.4], [0.0, 6.5], [31.8, 33.4]),
    (Slate, [-182.42, -181.38], [6.5, 6.64], [46.28, 53.2]),
    (Slate, [-182.0, -176.5], [6.5, 6.64], [21.38, 22.62]),
    (Slate, [-160.3, -157.9], [6.5, 6.64], [56.88, 58.12]),
    (Slate, [-169.12, -166.28], [6.5, 6.64], [31.68, 33.52]),
    // The loading stone under the hoist.
    (Limestone, [-197.6, -196.4], [0.0, 0.5], [39.2, 40.4]),
    // In the court: the lower beam, and the writer's desk.
    (Timber, [-175.65, -175.35], [0.0, 3.2], [30.85, 31.15]),
    (Timber, [-172.65, -172.35], [0.0, 3.2], [30.85, 31.15]),
    (DarkWood, [-175.95, -172.05], [3.2, 3.5], [30.87, 31.13]),
    (DarkWood, [-171.6, -171.5], [0.0, 1.0], [25.3, 26.0]),
    (DarkWood, [-170.5, -170.4], [0.0, 1.0], [25.3, 26.0]),
    (Timber, [-171.65, -170.35], [1.0, 1.06], [25.3, 26.04]),
];

/// What is only drawn: thin facings on the masonry, and fittings out of reach.
#[rustfmt::skip]
const DRESSING: &[Block] = &[
    // The beam between the pawnshop's two storeys, and on the stone house a
    // string course, broken by the court stair; between them the seam, a
    // stone quoin up the yard face over the goods door and up the east end.
    (DarkWood, [-196.4, -196.3], [3.02, 3.45], [19.5, 46.7]),
    (DarkWood, [-196.4, SEAM_X], [3.02, 3.45], [19.5, 19.6]),
    (DarkWood, [-196.4, SEAM_X], [3.02, 3.45], [46.6, 46.7]),
    (Limestone, [SEAM_X, -181.22], [3.0, 3.32], [19.52, 19.6]),
    (Limestone, [SEAM_X, -181.22], [3.0, 3.32], [46.6, 46.68]),
    (Limestone, [-181.3, -181.22], [3.0, 3.32], [19.52, COURT_FOOT_Z]),
    (Limestone, [-181.3, -181.22], [3.0, 3.32], [32.9, 46.68]),
    (Limestone, [-189.1, -188.4], [0.0, SHELL_BASE_Y], [19.48, 19.6]),
    (Limestone, [-189.1, -188.4], [2.75, SHELL_BASE_Y], [46.6, 46.72]),
    // A plinth to the square, the yard and the court.
    (Limestone, [-196.37, -196.3], [0.0, 0.5], [19.6, 34.1]),
    (Limestone, [-196.37, -196.3], [0.0, 0.5], [35.9, 46.67]),
    (Limestone, [-196.37, -189.7], [0.0, 0.5], [46.6, 46.67]),
    (Limestone, [-187.9, -182.3], [0.0, 0.5], [46.6, 46.67]),
    (Limestone, [-181.3, -181.23], [0.0, 0.5], [32.6, 46.4]),
    // The street door's stone frame and sign arm.
    (Limestone, [-196.42, -195.96], [0.0, 2.36], [34.12, 34.42]),
    (Limestone, [-196.42, -195.96], [0.0, 2.36], [35.58, 35.88]),
    (Limestone, [-196.46, -195.94], [2.36, 2.72], [34.0, 36.0]),
    (DarkWood, [-197.15, -196.3], [2.95, 3.05], [33.65, 33.75]),
    // The shop's walls, plastered inside.
    (Plaster, [-196.0, -189.05], [SHOP_FLOOR_Y, STONE_TOP_Y], [29.85, 29.87]),
    (Plaster, [-196.0, -189.05], [SHOP_FLOOR_Y, STONE_TOP_Y], [46.28, 46.3]),
    (Plaster, [-189.07, -189.05], [SHOP_FLOOR_Y, STONE_TOP_Y], [29.85, 46.3]),
    (Plaster, [-196.0, -195.98], [SHOP_FLOOR_Y, STONE_TOP_Y], [29.85, 34.12]),
    (Plaster, [-196.0, -195.98], [2.72, STONE_TOP_Y], [34.12, 35.88]),
    (Plaster, [-196.0, -195.98], [SHOP_FLOOR_Y, STONE_TOP_Y], [35.88, 46.3]),
    // The service door's frame, and the court door's.
    (Timber, [-189.1, -188.7], [UPPER_FLOOR_Y, 5.6], [32.55, 32.67]),
    (Timber, [-189.1, -188.7], [UPPER_FLOOR_Y, 5.6], [33.73, 33.85]),
    (Timber, [-189.1, -188.7], [5.5, 5.65], [32.5, 33.9]),
    (Limestone, [-181.65, -181.2], [UPPER_FLOOR_Y, 5.6], [31.25, 31.37]),
    (Limestone, [-181.65, -181.2], [UPPER_FLOOR_Y, 5.6], [32.43, 32.55]),
    (Limestone, [-181.65, -181.2], [5.5, 5.72], [31.2, 32.6]),
    // The comparison room is plastered inside its stone walls.
    (Plaster, [SEAM_X, -181.6], [UPPER_FLOOR_Y, 6.2], [29.85, 29.87]),
    (Plaster, [SEAM_X, -181.6], [UPPER_FLOOR_Y, 6.2], [38.38, 38.4]),
    (Plaster, [-181.62, -181.6], [UPPER_FLOOR_Y, 6.2], [29.87, 31.25]),
    (Plaster, [-181.62, -181.6], [5.72, 6.2], [31.25, 32.55]),
    (Plaster, [-181.62, -181.6], [UPPER_FLOOR_Y, 6.2], [32.55, 38.38]),
    // The goods door, planked and strapped, in the yard.
    (DarkWood, [-189.5, -188.1], [0.0, 2.5], [46.6, 46.66]),
    (Timber, [-189.72, -189.5], [0.0, 2.6], [46.6, 46.75]),
    (Timber, [-188.1, -187.88], [0.0, 2.6], [46.6, 46.75]),
    (Timber, [-189.85, -187.75], [2.5, 2.75], [46.6, 46.78]),
    (Iron, [-189.5, -188.2], [0.5, 0.58], [46.66, 46.69]),
    (Iron, [-189.5, -188.2], [1.9, 1.98], [46.66, 46.69]),
    // The shelves behind the counter, and some of what is on them.
    (Timber, [-195.6, -190.2], [1.0, 1.05], [45.95, 46.3]),
    (Timber, [-195.6, -190.2], [1.6, 1.65], [45.95, 46.3]),
    (Timber, [-195.6, -190.2], [2.2, 2.25], [45.95, 46.3]),
    (Timber, [-195.65, -195.6], [SHOP_FLOOR_Y, 2.5], [45.95, 46.3]),
    (Timber, [-190.2, -190.15], [SHOP_FLOOR_Y, 2.5], [45.95, 46.3]),
    (DarkWood, [-195.2, -194.6], [1.05, 1.4], [46.0, 46.28]),
    (DarkWood, [-192.0, -191.2], [1.05, 1.3], [46.0, 46.28]),
    (DarkWood, [-194.0, -193.6], [1.65, 2.05], [46.0, 46.28]),
    (DarkWood, [-191.4, -190.8], [2.25, 2.5], [46.0, 46.28]),
    // The lower beam's balance, and the two pans it hangs over everyone's
    // head.
    (Iron, [-174.03, -173.97], [2.7, 3.2], [30.97, 31.03]),
    (DarkWood, [-175.0, -173.0], [2.62, 2.72], [30.95, 31.05]),
    (Iron, [-174.92, -174.88], [1.91, 2.62], [30.98, 31.02]),
    (Iron, [-173.12, -173.08], [1.91, 2.62], [30.98, 31.02]),
    (Iron, [-175.2, -174.6], [1.85, 1.91], [30.7, 31.3]),
    (Iron, [-173.4, -172.8], [1.85, 1.91], [30.7, 31.3]),
    // The pledge rack's two ledges, and what is pledged on them.
    (Timber, [-195.45, -195.2], [3.92, 3.96], [37.65, 40.15]),
    (Timber, [-195.45, -195.2], [4.5, 4.54], [37.65, 40.15]),
    (DarkWood, [-195.43, -195.25], [3.96, 4.12], [37.8, 38.15]),
    (Iron, [-195.4, -195.28], [3.96, 4.22], [38.5, 38.62]),
    (DarkWood, [-195.44, -195.26], [3.96, 4.06], [39.0, 39.45]),
    (Iron, [-195.36, -195.32], [3.96, 4.3], [39.85, 39.89]),
    (DarkWood, [-195.42, -195.26], [4.54, 4.66], [37.75, 38.1]),
    (Iron, [-195.4, -195.3], [4.54, 4.6], [39.65, 39.95]),
];

/// Where the lamps hang: over the counter, at both ends of the loft, in the
/// comparison room.
const LAMPS: [Vec3; 4] = [
    Vec3::new(-193.2, 2.45, 41.6),
    Vec3::new(-192.6, 5.4, 41.0),
    Vec3::new(-192.6, 5.4, 32.4),
    Vec3::new(-185.1, 5.4, 36.0),
];

/// The shut casements of the storeys built here: the plan polygon's edge, how
/// far along it, and the height of the middle.
const CASEMENTS: &[(usize, f32, f32)] = &[
    // The front, on the square.
    (3, 2.4, 1.75),
    (3, 14.8, 1.75),
    (3, 19.6, 1.75),
    (3, 24.1, 1.75),
    (3, 2.6, 4.75),
    (3, 11.5, 4.75),
    (3, 15.5, 4.75),
    (3, 19.5, 4.75),
    (3, 24.0, 4.75),
    // The court.
    (1, 4.0, 4.75),
    (1, 16.4, 4.75),
    (1, 21.5, 4.75),
    (1, 21.5, 1.75),
    // The east end, and the yard.
    (0, 4.0, 4.75),
    (0, 11.0, 4.75),
    (0, 11.0, 1.75),
    (2, 3.6, 4.75),
    (2, 11.4, 4.75),
    (2, 11.4, 1.75),
];

/// A solid stone flight climbing from `foot_z` and `base_y`, each tread with a
/// nosing over the riser below it.
fn flight(blocks: &mut Vec<Block>, x: [f32; 2], base_y: f32, foot_z: f32, going: f32) {
    for tread in 0..TREADS {
        let front = foot_z + going * tread as f32;
        let back = front + going;
        let top = base_y + RISE_M * (tread + 1) as f32;
        let span = |from: f32| [from.min(back), from.max(back)];
        blocks.push((Limestone, x, [base_y, top - 0.04], span(front)));
        let nosing = span(front - 0.03 * going.signum());
        blocks.push((Limestone, x, [top - 0.04, top], nosing));
    }
}

/// The court stair's parapet, stepping up with its treads, and what carries
/// its roof.
fn wall_the_court_stair(blocks: &mut Vec<Block>) {
    let parapet_top = |z: f32| {
        let step = ((z - COURT_FOOT_Z) / GOING_M) as usize / TREADS_PER_PARAPET_STEP;
        RISE_M * ((step + 1) * TREADS_PER_PARAPET_STEP) as f32 + PARAPET_M
    };
    let run = GOING_M * TREADS_PER_PARAPET_STEP as f32;
    for step in 0..TREADS / TREADS_PER_PARAPET_STEP {
        let from = COURT_FOOT_Z + run * step as f32;
        let top = parapet_top(from + run * 0.5);
        blocks.push((Limestone, [-179.8, -179.5], [0.0, top], [from, from + run]));
        blocks.push((
            Slate,
            [-179.87, -179.43],
            [top, top + 0.07],
            [from - 0.04, from + run],
        ));
    }
    let landing_top = UPPER_FLOOR_Y + PARAPET_M;
    blocks.push((
        Slate,
        [-179.87, -179.43],
        [landing_top, landing_top + 0.07],
        [LANDING_Z - 0.04, 32.97],
    ));
    blocks.push((
        Slate,
        [-181.3, -179.87],
        [landing_top, landing_top + 0.07],
        [32.53, 32.97],
    ));

    // The posts its roof stands on, and the hood over the landing.
    for (z, foot) in [
        (26.3, parapet_top(26.3)),
        (28.75, parapet_top(28.75)),
        (31.1, parapet_top(31.1)),
        (32.75, landing_top),
    ] {
        blocks.push((
            Timber,
            [-179.72, -179.58],
            [foot + 0.07, court_stair_roof_y(z)],
            [z - 0.07, z + 0.07],
        ));
    }
    let hood_y = UPPER_FLOOR_Y + HOOD_M;
    for (stuff, y) in [(Timber, 0.0), (Slate, 0.06)] {
        blocks.push((
            stuff,
            STAIR_ROOF_X,
            [hood_y + y, hood_y + y + 0.06],
            [HOOD_Z - 0.04, COURT_STAIR_ROOF_Z[1]],
        ));
    }
}

/// The line the court stair's nosings lie on.
fn nosing_y(z: f32) -> f32 {
    RISE_M + (z - COURT_FOOT_Z) * RISE_M / GOING_M
}

/// The underside of the court stair's roof at `z`: raked over the treads,
/// level over the landing.
pub(crate) fn court_stair_roof_y(z: f32) -> f32 {
    (nosing_y(z) + STAIR_ROOF_M).min(UPPER_FLOOR_Y + HOOD_M)
}

/// What stops a head under the court stair's raked roof: a box over each
/// tread, and one before the foot.
fn stair_roof_boxes() -> impl Iterator<Item = (Vec3, Vec3)> {
    (0..=TREADS).map(|tread| {
        let z = COURT_FOOT_Z + GOING_M * (tread as f32 - 1.0);
        let end = z + GOING_M;
        (
            Vec3::new(STAIR_ROOF_X[0], court_stair_roof_y(z), z),
            Vec3::new(STAIR_ROOF_X[1], court_stair_roof_y(end) + 0.12, end),
        )
    })
}

/// A slab raked as the court stair is, `up` over the line of its nosings.
fn add_raked_slab(mesh: &mut MeshData, x: [f32; 2], z: [f32; 2], up: f32, thickness: f32) {
    let pitch = RISE_M.atan2(GOING_M);
    let middle = (z[0] + z[1]) * 0.5;
    let center = Vec3::new(
        (x[0] + x[1]) * 0.5,
        nosing_y(middle) + up + thickness * 0.5 / pitch.cos(),
        middle,
    );
    let turn = Quat::from_rotation_x(-pitch);
    let mut slab = MeshData {
        brush: mesh.brush,
        ..default()
    };
    add_oriented_box(
        &mut slab,
        Vec3::ZERO,
        Vec3::new(x[1] - x[0], thickness, (z[1] - z[0]) / pitch.cos()) * 0.5,
        Vec2::X,
    );
    let first = mesh.positions.len() as u32;
    let turned = |v: [f32; 3]| turn * Vec3::from_array(v);
    mesh.positions.extend(
        slab.positions
            .into_iter()
            .map(|p| (center + turned(p)).to_array()),
    );
    mesh.normals
        .extend(slab.normals.into_iter().map(|n| turned(n).to_array()));
    mesh.uvs.extend(slab.uvs);
    mesh.colors.extend(slab.colors);
    mesh.indices
        .extend(slab.indices.into_iter().map(|index| first + index));
}

/// Every block that is in the way, the court stair's roof aside.
fn solid_blocks() -> Vec<Block> {
    let mut blocks = MASONRY.to_vec();
    flight(&mut blocks, [-190.4, -189.05], SHOP_FLOOR_Y, 41.4, -GOING_M);
    flight(&mut blocks, [-181.3, -179.8], 0.0, COURT_FOOT_Z, GOING_M);
    wall_the_court_stair(&mut blocks);
    // The joists under the loft's floor, short of the stairwell beside it.
    for joist in 0..8 {
        let z = 31.0 + 2.0 * joist as f32;
        let end = if (36.0..41.8).contains(&z) {
            -190.4
        } else {
            -189.05
        };
        blocks.push((
            Timber,
            [-196.0, end],
            [STONE_TOP_Y - 0.2, STONE_TOP_Y],
            [z, z + 0.18],
        ));
    }
    blocks
}

/// Every collider of the district built here, as `(min, max)` boxes.
pub(crate) fn tallage_solids() -> Vec<(Vec3, Vec3)> {
    solid_blocks()
        .into_iter()
        .map(corners)
        .chain(stair_roof_boxes())
        .collect()
}

fn corners((_, x, y, z): Block) -> (Vec3, Vec3) {
    (Vec3::new(x[0], y[0], z[0]), Vec3::new(x[1], y[1], z[1]))
}

pub(super) fn build_tallage(
    commands: &mut Commands,
    meshes: &CityMeshes,
    mesh_assets: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    collision_world: &mut CollisionWorld,
    trial: Option<&super::terrain_trial::View>,
) {
    let house = plan
        .buildings
        .iter()
        .find(|building| building.id == "named_copp_shop")
        .expect("the plan has the pawnshop");
    let tint = building_tint(house);

    let lift = trial_lift(trial);
    for (min, max) in tallage_solids() {
        let min = trial_foot(trial, min);
        let [min, max] =
            [min, max].map(|p| p + Vec3::Y * own_ground(trial, (min, max)).unwrap_or(lift));
        collision_world.add_box(min, max);
    }

    // The batches are built at their own heights, and lifted once they are whole.
    let mut free = Vec::new();
    let mut batches = BTreeMap::<Stuff, MeshData>::new();
    for block in solid_blocks().into_iter().chain(DRESSING.iter().copied()) {
        let (min, max) = corners(block);
        let min = trial_foot(trial, min);
        let mesh = batches.entry(block.0).or_default();
        let first = mesh.positions.len();
        mesh.set_brush(match block.0 {
            // Scrubbed oak, where the plan's houses show weathered.
            Timber => tint.map(|channel| channel * 1.5),
            Fieldstone => house_stone(tint),
            _ => tint,
        });
        add_oriented_box(mesh, (min + max) * 0.5, (max - min) * 0.5, Vec2::X);
        if let Some(ground) = own_ground(trial, (min, max)) {
            free.push((block.0, first..mesh.positions.len(), ground));
        }
    }
    let rake = [COURT_STAIR_ROOF_Z[0], HOOD_Z];
    for (stuff, x, up, thickness) in [
        (Timber, STAIR_ROOF_X, STAIR_ROOF_M, 0.06),
        (Slate, STAIR_ROOF_X, STAIR_ROOF_M + 0.06, 0.06),
        (DarkWood, [-179.74, -179.56], STAIR_ROOF_M - 0.16, 0.16),
    ] {
        add_raked_slab(batches.entry(stuff).or_default(), x, rake, up, thickness);
    }
    // The street's filth, as `add_extruded_walls` lays it on the other houses.
    for stuff in [Limestone, Fieldstone, Plaster] {
        let mesh = batches.entry(stuff).or_default();
        for (position, color) in mesh.positions.iter().zip(&mut mesh.colors) {
            let shade = grime_shade(position[1], 0.0);
            for channel in &mut color[..3] {
                *channel *= shade;
            }
        }
    }

    // The shut casements, each with its inside face where a room is behind
    // it, and the pawnshop's timber frame over its stone storey, which leaves
    // room for them and stops at the seam. The seam edge is all opening, so
    // no stud stands on it.
    let rooms = Rooms::parse(ROOMS_JSON).expect("the shipped rooms.json parses");
    let pawnshop = [
        [-196.3, 19.6],
        [SEAM_X, 19.6],
        [SEAM_X, 46.6],
        [-196.3, 46.6],
    ];
    let mut framed = vec![Vec::new(); pawnshop.len()];
    framed[1].push(FacadeOpening {
        along: (46.6 - 19.6) * 0.5,
        center_y: (UPPER_FLOOR_Y + SHELL_BASE_Y) * 0.5,
        width: 46.6 - 19.6,
        height: SHELL_BASE_Y - UPPER_FLOOR_Y,
        hash: 0,
        kind: OpeningKind::Door,
    });
    for &(edge, along, center_y) in CASEMENTS {
        let casement = FacadeOpening {
            along,
            center_y,
            width: 0.9,
            height: 1.2,
            hash: 0,
            kind: OpeningKind::Window { shutters: true },
        };
        let corners = [edge, (edge + 1) % house.polygon.len()];
        let [a, b] = corners.map(|corner| Vec2::from_array(house.polygon[corner]));
        let direction = (b - a).normalize();
        let out = Vec2::new(direction.y, -direction.x);
        let face = a + direction * along;
        let dressing = if center_y < STONE_TOP_Y || face.x > SEAM_X {
            Limestone
        } else {
            Timber
        };
        add_casement(&mut batches, face, direction, out, &casement, dressing);
        // Through 0.3 m of wall and its plaster.
        let inside = face - out * 0.32;
        if rooms
            .space_of(Vec3::new(inside.x, center_y, inside.y).as_dvec3())
            .is_some()
        {
            add_casement(&mut batches, inside, -direction, -out, &casement, Timber);
        }
        // The pawnshop's edges start where the house's do, but for its yard
        // face, which starts at the seam.
        if face.x < SEAM_X {
            let start = Vec2::from_array(pawnshop[edge]);
            framed[edge].push(FacadeOpening {
                along: face.distance(start),
                ..casement
            });
        }
    }
    add_timber_framing(
        batches.entry(DarkWood).or_default(),
        &pawnshop,
        UPPER_FLOOR_Y,
        SHELL_BASE_Y,
        0.0,
        &framed,
        stable_hash(&house.id),
        tint,
        None,
        // Up to the lowest rail of the shell above.
        Some(0.01),
        &[],
    );

    // The hoist's beam, and the rope and load that hang from it.
    add_hoist_beam(
        batches.entry(DarkWood).or_default(),
        Vec2::new(FRONT_X, HOIST_Z),
        Vec2::NEG_X,
        Vec2::Y,
        0.0,
        HOIST_REACH_M,
        HOIST_BEAM_Y,
    );
    let mut rope = MeshData::default();
    add_rope_ribbons(&mut rope, Vec3::ZERO, Vec3::NEG_Y, 0.017);
    // A corded bale, as the city's other hoists hang, which reads against the
    // dark stone storey as well as against the plaster.
    let mut load = MeshData::default();
    let half = LOAD_HEIGHT_M * 0.5;
    add_oriented_box(
        &mut load,
        Vec3::Y * half,
        Vec3::new(0.25, half, 0.25),
        Vec2::X,
    );
    load.set_brush([0.25, 0.2, 0.16]);
    for y in [0.07, LOAD_HEIGHT_M - 0.07] {
        add_oriented_box(
            &mut load,
            Vec3::Y * y,
            Vec3::new(0.265, 0.035, 0.265),
            Vec2::X,
        );
    }
    for (part, mesh, material, name) in [
        (
            HoistPart::Rope,
            rope,
            &materials.dark_wood,
            "Pawnshop hoist rope",
        ),
        (
            HoistPart::Load,
            load,
            &materials.cloth_ochre,
            "Pawnshop hoist load",
        ),
    ] {
        let pose = part.pose(0.0);
        let pose = pose.with_translation(pose.translation + Vec3::Y * lift);
        commands.spawn((
            Name::new(name),
            part,
            Mesh3d(mesh_assets.add(mesh.into_mesh())),
            MeshMaterial3d(material.clone()),
            pose,
        ));
    }

    // Two small sacks pledged on the rack's upper ledge.
    let mut sacks = MeshData::default();
    sacks.set_brush(SACKING[0]);
    for (z, high) in [(38.55, 0.18), (39.1, 0.15)] {
        let foot = Vec3::new(-195.33, 4.54, z);
        add_sack(&mut sacks, foot, Vec3::new(0.10, high, 0.12), z, false);
    }
    super::terrain_trial::parcels::shift(&mut sacks, 0, lift);
    spawn_batch(
        commands,
        mesh_assets,
        &materials.canvas,
        sacks,
        "Pawnshop goods",
    );

    for lamp in LAMPS {
        for (stuff, half, up) in [
            (Lantern, Vec3::new(0.11, 0.15, 0.11), 0.0),
            (Iron, Vec3::new(0.15, 0.03, 0.15), 0.18),
            (Iron, Vec3::new(0.015, 0.3, 0.015), 0.5),
        ] {
            let mesh = batches.entry(stuff).or_default();
            mesh.reset_brush();
            add_oriented_box(mesh, lamp + Vec3::Y * up, half, Vec2::X);
        }
        let lamp = lamp + Vec3::Y * lift;
        commands.spawn((
            Name::new("Pawnshop lamp"),
            PointLight {
                color: Color::srgb(1.0, 0.66, 0.32),
                // Seen at daylight exposure. The rooms get little else in the evening.
                intensity: 1_500_000.0,
                range: 9.0,
                radius: 0.12,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(lamp),
        ));
    }
    // The three balls over the street door.
    for (z, y) in [(-0.16, 2.72), (0.16, 2.72), (0.0, 2.46)] {
        let y = y + lift;
        spawn_mesh_named(
            commands,
            &meshes.sphere,
            &materials.cloth_ochre,
            Transform::from_xyz(-196.95, y, 33.7 + z).with_scale(Vec3::splat(0.14)),
            "Pawnbroker's sign",
        );
    }

    for (stuff, mesh) in &mut batches {
        for (i, position) in mesh.positions.iter_mut().enumerate() {
            let own = free
                .iter()
                .find(|(of, vertices, _)| of == stuff && vertices.contains(&i));
            position[1] += own.map_or(lift, |(.., ground)| *ground);
        }
    }
    for (stuff, mesh) in batches {
        let (material, name) = match stuff {
            Limestone => (&materials.limestone, "limestone"),
            Fieldstone => (&materials.rubble, "fieldstone"),
            Plaster => (&materials.plaster, "plaster"),
            Timber => (&materials.timber, "timber"),
            DarkWood => (&materials.dark_wood, "dark wood"),
            Slate => (&materials.slate, "slate"),
            Iron => (&materials.iron, "iron"),
            Lantern => (&materials.lantern_glass, "lanterns"),
        };
        spawn_batch(
            commands,
            mesh_assets,
            material,
            mesh,
            format!("Pawnshop and court: {name}"),
        );
    }
}

/// A casement with its shutters closed: two boarded leaves in a frame of
/// `frame`, on the face of a wall that has nothing cut in it.
fn add_casement(
    batches: &mut BTreeMap<Stuff, MeshData>,
    face: Vec2,
    along: Vec2,
    out: Vec2,
    opening: &FacadeOpening,
    frame: Stuff,
) {
    let (half_w, half_h) = (opening.width * 0.5, opening.height * 0.5);
    let at = |side: f32, up: f32, proud: f32| {
        let xz = face + along * side + out * proud;
        Vec3::new(xz.x, opening.center_y + up, xz.y)
    };
    let leaves = batches.entry(DarkWood).or_default();
    // Dark behind the cracks round the leaves, where the bare wall was a line of bright dots.
    add_oriented_box(
        leaves,
        at(0.0, 0.0, 0.0),
        Vec3::new(half_w, half_h, 0.01),
        along,
    );
    for side in [-0.5, 0.5] {
        add_oriented_box(
            leaves,
            at(half_w * side, 0.0, 0.03),
            Vec3::new(half_w * 0.5 - 0.012, half_h, 0.03),
            along,
        );
    }
    let frame = batches.entry(frame).or_default();
    for side in [-1.0, 1.0] {
        add_oriented_box(
            frame,
            at(side * (half_w + 0.06), 0.0, 0.04),
            Vec3::new(0.06, half_h, 0.05),
            along,
        );
        add_oriented_box(
            frame,
            at(0.0, side * (half_h + 0.05), 0.05),
            Vec3::new(half_w + 0.16, 0.05, 0.08),
            along,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    use cathedral_sim::{HEARING_RADIUS_M, NavData, WALK_SPEED_MPS, WALK_Y, hoist};

    use super::super::{
        building_verticals, cut_margin_profile, plan, plan_facade_openings,
        segment_distance_squared,
    };
    use super::*;
    use crate::{
        city::terrain_trial::View,
        controller::EYE_OFFSET,
        ground::{City, Ground as Land},
    };

    const NAV_JSON: &str = include_str!("../../assets/world/navigation.json");
    const NAV_BIN: &[u8] = include_bytes!("../../assets/world/navigation.bin");

    /// A player as `controller` moves one: half as wide as a column is near a
    /// solid, as tall as a body, a jump rising 7²/(2·22) m and carrying a
    /// 12 m/s run for 2·7/22 s.
    const HALF_WIDTH_M: f32 = 0.35;
    const BODY_M: f32 = 1.8;
    const JUMP_RISE_M: f32 = 1.11;
    const JUMP_CARRY_M: f32 = 7.6;
    const RUN_MPS: f32 = 12.0;
    /// The ground searched, a column every 0.25 m: x -260..-100, z -60..140.
    const CELL_M: f32 = 0.25;
    const MIN_X: f32 = -260.0;
    const MIN_Z: f32 = -60.0;
    const ACROSS_X: usize = 640;
    const ACROSS_Z: usize = 800;
    /// Out of a column: to its eight neighbours and the eight a knight's move off.
    const WAYS: [(i32, i32); 16] = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
        (2, 1),
        (1, 2),
        (-1, 2),
        (-2, 1),
        (-2, -1),
        (-1, -2),
        (1, -2),
        (2, -1),
    ];

    fn node(rooms: &Rooms, id: &str) -> Vec3 {
        let node = rooms.nodes.iter().find(|node| node.id == id);
        node.unwrap_or_else(|| panic!("rooms.json has no node {id}"))
            .at
            .as_vec3()
    }

    /// The ground of a city, and everything solid that stands on it.
    fn built(city: City) -> (Land, CollisionWorld) {
        match city {
            City::Level => (Land::default(), crate::city::tests::built_collision_world()),
            City::Terraces => {
                let mut app = crate::city::tests::built_terraces();
                app.update();
                let mut solids = app.world_mut().resource_mut::<CollisionWorld>();
                let land = Land::on(View::terraces().feet());
                (land, std::mem::take(&mut *solids))
            }
        }
    }

    /// Its street graph, with the rooms.
    fn streets(city: City) -> NavData {
        let nav = match city {
            City::Level => NavData::from_parts(NAV_JSON, NAV_BIN),
            City::Terraces => NavData::terraced(),
        };
        nav.and_then(|nav| nav.with_rooms(ROOMS_JSON))
            .expect("the street graph and the rooms layer load")
    }

    fn centre(column: usize) -> Vec2 {
        let (i, j) = (column % ACROSS_X, column / ACROSS_X);
        Vec2::new(
            MIN_X + (i as f32 + 0.5) * CELL_M,
            MIN_Z + (j as f32 + 0.5) * CELL_M,
        )
    }

    fn neighbour(column: usize, di: i32, dj: i32) -> Option<usize> {
        let i = (column % ACROSS_X) as i32 + di;
        let j = (column / ACROSS_X) as i32 + dj;
        ((0..ACROSS_X as i32).contains(&i) && (0..ACROSS_Z as i32).contains(&j))
            .then(|| j as usize * ACROSS_X + i as usize)
    }

    /// How far `p` is from a convex footprint: nothing inside it.
    fn distance_to(footprint: &[Vec2], p: Vec2) -> f32 {
        let edges = || footprint.iter().zip(footprint.iter().cycle().skip(1));
        let sides = || edges().map(move |(a, b)| (*b - *a).perp_dot(p - *a));
        if sides().all(|side| side >= 0.0) || sides().all(|side| side <= 0.0) {
            return 0.0;
        }
        edges()
            .map(|(a, b)| segment_distance_squared(p, *a, *b))
            .fold(f32::INFINITY, f32::min)
            .sqrt()
    }

    /// Where a player can be, read from the colliders alone: a body centred on
    /// a column meets every solid whose footprint comes within its half-width,
    /// and stands on the top of any of them with a body's height clear over it.
    struct Ground {
        /// Per column, its solids as merged `(bottom, top)` spans, lowest first.
        spans: Vec<Vec<(f32, f32)>>,
        /// Every place to stand: its column, its height and the clear height
        /// over it, column by column.
        stands: Vec<(usize, f32, f32)>,
        /// Column `c` stands at `stands[first[c]..first[c + 1]]`.
        first: Vec<usize>,
    }

    impl Ground {
        /// In the terraced city no collider holds the streets up, but `land` does.
        fn read(collision: &CollisionWorld, land: Option<&Land>) -> Self {
            let covered = |low: f32, high: f32, origin: f32, across: usize| {
                let first = ((low - origin) / CELL_M - 0.5).ceil().max(0.0) as usize;
                let end = ((high - origin) / CELL_M - 0.5).floor() + 1.0;
                let end = end.clamp(0.0, across as f32) as usize;
                first.min(end)..end
            };
            let mut spans = vec![Vec::new(); ACROSS_X * ACROSS_Z];
            for (footprint, bottom, top) in collision.solids() {
                let low = footprint.iter().copied().reduce(Vec2::min).unwrap() - HALF_WIDTH_M;
                let high = footprint.iter().copied().reduce(Vec2::max).unwrap() + HALF_WIDTH_M;
                for j in covered(low.y, high.y, MIN_Z, ACROSS_Z) {
                    for i in covered(low.x, high.x, MIN_X, ACROSS_X) {
                        let column = j * ACROSS_X + i;
                        if distance_to(&footprint, centre(column)) <= HALF_WIDTH_M {
                            spans[column].push((bottom, top));
                        }
                    }
                }
            }
            // The Cut's raised margin is ground that no collider holds up.
            let margin = cut_margin_profile(&plan::load());
            let mut stands = Vec::new();
            let mut first = vec![0];
            for (column, spans) in spans.iter_mut().enumerate() {
                let at = centre(column);
                let shop = (-196.3..=-181.3).contains(&at.x) && (19.6..=46.6).contains(&at.y);
                let lift = match land {
                    // The rooms have floors of their own.
                    Some(_) if shop => 0.0,
                    Some(land) => land.y(at),
                    None => margin.ground_lift(at.x, at.y),
                };
                if lift > 0.0 {
                    spans.push((-1.0, lift));
                }
                spans.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut merged: Vec<(f32, f32)> = Vec::new();
                for &(bottom, top) in spans.iter() {
                    match merged.last_mut() {
                        Some(last) if bottom <= last.1 + 1e-3 => last.1 = last.1.max(top),
                        _ => merged.push((bottom, top)),
                    }
                }
                for (k, &(_, top)) in merged.iter().enumerate() {
                    let ceiling = merged.get(k + 1).map_or(f32::INFINITY, |above| above.0);
                    if ceiling - top >= BODY_M {
                        stands.push((column, top, ceiling));
                    }
                }
                *spans = merged;
                first.push(stands.len());
            }
            Ground {
                spans,
                stands,
                first,
            }
        }

        fn clear(&self, column: usize, low: f32, high: f32) -> bool {
            self.spans[column]
                .iter()
                .all(|&(bottom, top)| top <= low || bottom >= high)
        }

        /// The place to stand at a rooms.json node.
        fn stand_at(&self, at: Vec3) -> usize {
            let i = ((at.x - MIN_X) / CELL_M) as usize;
            let column = ((at.z - MIN_Z) / CELL_M) as usize * ACROSS_X + i;
            let floor = at.y - WALK_Y as f32;
            (self.first[column]..self.first[column + 1])
                .find(|&stand| (self.stands[stand].1 - floor).abs() < 0.2)
                .unwrap_or_else(|| panic!("nowhere to stand at {at}"))
        }

        /// The shortest run from one place to another, in metres, and the
        /// places it stands on. Two moves: a step to one of sixteen columns
        /// round about, up no more than a jump rises and down any drop, with a
        /// body's height clear over the higher of the two in both columns; and
        /// a running jump straight on, over whatever stays under the body at
        /// the top of the jump, down onto anything no higher than that.
        fn fastest(&self, from: usize, to: usize) -> Option<(f32, Vec<usize>)> {
            let mut best = vec![f32::INFINITY; self.stands.len()];
            let mut came_from = vec![usize::MAX; self.stands.len()];
            let mut open = BinaryHeap::from([Reverse((0.0_f32.to_bits(), from))]);
            best[from] = 0.0;
            while let Some(Reverse((run, here))) = open.pop() {
                let run = f32::from_bits(run);
                if run > best[here] {
                    continue;
                }
                if here == to {
                    let mut way = vec![to];
                    while way[way.len() - 1] != from {
                        way.push(came_from[way[way.len() - 1]]);
                    }
                    way.reverse();
                    return Some((run, way));
                }
                let (column, height, ceiling) = self.stands[here];
                let mut reach = |there: usize, metres: f32| {
                    if run + metres < best[there] {
                        best[there] = run + metres;
                        came_from[there] = here;
                        open.push(Reverse(((run + metres).to_bits(), there)));
                    }
                };
                for (di, dj) in WAYS {
                    let step = CELL_M * ((di * di + dj * dj) as f32).sqrt();
                    if let Some(next) = neighbour(column, di, dj) {
                        for there in self.first[next]..self.first[next + 1] {
                            let (_, up, room) = self.stands[there];
                            let head = height.max(up) + BODY_M;
                            if up - height <= JUMP_RISE_M && ceiling >= head && room >= head {
                                reach(there, step);
                            }
                        }
                    }
                    let top = height + JUMP_RISE_M;
                    for k in 1..=(JUMP_CARRY_M / step) as i32 {
                        let Some(over) = neighbour(column, di * k, dj * k) else {
                            break;
                        };
                        if !self.clear(over, top, top + BODY_M) {
                            break;
                        }
                        for there in self.first[over]..self.first[over + 1] {
                            if self.stands[there].1 <= top {
                                reach(there, step * k as f32);
                            }
                        }
                    }
                }
            }
            None
        }

        /// The way as a point every 20 m or so, and the highest it stands.
        fn describe(&self, way: &[usize]) -> (String, f32) {
            let mut points = Vec::new();
            let mut since = f32::INFINITY;
            for (n, &stand) in way.iter().enumerate() {
                let (column, height, _) = self.stands[stand];
                if n > 0 {
                    since += centre(column).distance(centre(self.stands[way[n - 1]].0));
                }
                if since >= 20.0 || n + 1 == way.len() {
                    let at = centre(column);
                    points.push(format!("({:.1}, {height:.2}, {:.1})", at.x, at.y));
                    since = 0.0;
                }
            }
            let highest = way
                .iter()
                .map(|&stand| self.stands[stand].1)
                .fold(0.0, f32::max);
            (points.join(" "), highest)
        }
    }

    /// Whoever walks off the edge of a tread, or of the landing, falls beside
    /// the stair for a moment and has their head higher than the treads say.
    #[test]
    fn whoever_walks_down_the_court_stair_keeps_their_head_clear() {
        // As `controller` moves a player who does not run.
        const WALK_MPS: f32 = 8.0;
        const GRAVITY: f32 = 22.0;
        let boxes: Vec<_> = stair_roof_boxes().collect();
        let room = |lower: f32| {
            let mut least = f32::INFINITY;
            for tread in 0..=TREADS {
                let edge = COURT_FOOT_Z + GOING_M * tread as f32;
                for step in 0..100 {
                    let t = step as f32 * 0.005;
                    let feet = nosing_y(edge) - 0.5 * GRAVITY * t * t;
                    let z = edge - HALF_WIDTH_M - WALK_MPS * t;
                    let landed = feet < nosing_y(z + HALF_WIDTH_M) - RISE_M;
                    if landed || z < COURT_FOOT_Z - HALF_WIDTH_M {
                        break;
                    }
                    for (min, max) in &boxes {
                        if min.z < z + HALF_WIDTH_M && max.z > z - HALF_WIDTH_M {
                            least = least.min(min.y - lower - feet - BODY_M);
                        }
                    }
                }
            }
            least
        };
        assert!(room(0.0) > 0.0, "{} m over the head", room(0.0));
        // Control: the roof as low as it once was.
        assert!(room(STAIR_ROOF_M - 2.6) < 0.0);
    }

    /// M8's go/no-go, and its check 2. While the hoist's load goes up the
    /// counter is unwatched; the private way, up the shop stair and through
    /// the service door, gets from it to the comparison table and back inside
    /// that, and the public way, out of the street door and round to the court
    /// stair, does not, however a player runs, jumps or climbs it: drops, roofs
    /// and the Cut count exactly when a chain of real moves gets there. The
    /// counter cannot be seen from the hoist yard, and a cry at the table is
    /// heard in the court.
    #[test]
    fn the_public_way_is_longer_than_the_hoist() {
        measure_the_public_way(City::Level);
    }

    /// The same up on the terraces, where one can jump down off the walls between
    /// them and off a higher street on to a roof.
    #[test]
    fn the_public_way_is_longer_than_the_hoist_in_the_terraces() {
        measure_the_public_way(City::Terraces);
    }

    fn measure_the_public_way(city: City) {
        // Chosen before anything was measured.
        const MARGIN_S: f32 = 4.0;
        let walk_mps = WALK_SPEED_MPS as f32;
        let rooms = Rooms::parse(ROOMS_JSON).expect("rooms.json parses");
        let counter = node(&rooms, "the pawn counter");
        let table = node(&rooms, "the comparison room");
        let clock_minute_s = WorldClockState::default().seconds_per_day / (24.0 * 60.0);
        let lift_s = (hoist::LIFT_MINUTES * clock_minute_s) as f32;

        let nav = streets(city);
        let walked = |from: Vec3, to: Vec3| {
            let route = nav.route_between(from.as_dvec3(), to.as_dvec3());
            route.expect("a private way").length_m as f32
        };
        let private_m = walked(counter, table) + walked(table, counter);
        let private_s = private_m / walk_mps + 8.0;
        // The keeper is out of the street door watching the load.
        let watch_m = 2.0 * node(&rooms, "shop_door").distance(node(&rooms, "the hoist yard"));
        let unseen_s = lift_s + watch_m / walk_mps;

        // The public way, with the service door shut and the others open.
        let (land, mut collision) = built(city);
        // A node of the rooms, where the city has it.
        let there = |at: Vec3| land.raise(at.as_dvec3()).as_vec3();
        let lift = there(counter).y - counter.y;
        collision.add_box(
            Vec3::new(-189.05, UPPER_FLOOR_Y + lift, 32.65),
            Vec3::new(-188.75, 5.525 + lift, 33.75),
        );
        let ground = Ground::read(&collision, (city == City::Terraces).then_some(&land));
        let [start, goal] = [counter, table].map(|at| ground.stand_at(there(at)));
        let (out_m, out) = ground
            .fastest(start, goal)
            .expect("a public way to the table");
        let (back_m, back) = ground.fastest(goal, start).expect("a public way back");
        let detour_s = (out_m + back_m) / RUN_MPS;
        let (out, out_top) = ground.describe(&out);
        let (back, back_top) = ground.describe(&back);

        let yard = node(&rooms, "the hoist yard");
        let keeper = [EYE_OFFSET, 0.3].map(|over| there(counter) + Vec3::Y * over);
        let mut sightlines = Vec::new();
        for dx in [-0.5, 0.0, 0.5] {
            for dz in [-0.5, 0.0, 0.5] {
                let eye = there(yard) + Vec3::new(dx, EYE_OFFSET, dz);
                sightlines.extend(keeper.map(|to| (eye, to - eye)));
            }
        }
        let seen: Vec<Vec3> = sightlines
            .iter()
            .filter(|(eye, to)| collision.nearest_ray_hit(*eye, *to, to.length()).is_none())
            .map(|(eye, _)| *eye)
            .collect();

        let doors = rooms.initial_states();
        let mut street_door_open = doors.clone();
        street_door_open.insert(
            "tallage_shop_door".into(),
            cathedral_sim::rooms::DoorState::Open,
        );
        // A cry at the table goes out by the court door, and no further into
        // the shop when the player has left its street door open behind them.
        let cry_m = |to: Vec3, doors: &BTreeMap<String, cathedral_sim::rooms::DoorState>| {
            let way = rooms.sound_path(table.as_dvec3(), to.as_dvec3(), doors);
            way.map_or(f32::INFINITY, |way| way as f32)
        };
        let beam_m = cry_m(node(&rooms, "the lower beam"), &doors);
        let writer_m = cry_m(node(&rooms, "the writer's station"), &doors);
        let yard_m = cry_m(yard, &doors);
        let shop_m = cry_m(counter, &doors);
        let shop_open_m = cry_m(counter, &street_door_open);

        let short = detour_s < unseen_s + MARGIN_S;
        let top = out_top.max(back_top) - lift;
        println!(
            "\nLIV_PUBLIC_WAY {city:?}: from the pawn counter to the comparison table and back, \
             while the hoist lifts"
        );
        println!(
            "  lift       {lift_s:.1} s ({} clock minutes)",
            hoist::LIFT_MINUTES
        );
        println!(
            "  unseen     {unseen_s:.1} s: the lift, and {watch_m:.1} m to the hoist yard and back"
        );
        println!(
            "  private    {private_s:.1} s: {private_m:.1} m at {walk_mps} m/s, 8 s at the table"
        );
        println!(
            "  detour     {detour_s:.1} s: {out_m:.1} m there, {back_m:.1} m back at {RUN_MPS} m/s"
        );
        println!("             standing no higher than {top:.2} m");
        let verdict = if short { "TOO SHORT" } else { "holds" };
        let spare_s = detour_s - unseen_s;
        println!(
            "  margin     {spare_s:.1} s over the unseen time, {MARGIN_S} s wanted: {verdict}"
        );
        let open = seen.len();
        println!(
            "  sightline  {open} of {} lines from the hoist yard to the keeper open",
            sightlines.len(),
        );
        println!(
            "  cry        {beam_m:.1} m to the lower beam, {writer_m:.1} m to the writer's station, \
             {yard_m:.1} m to the hoist yard, by the court door"
        );
        println!("  there      {out}");
        println!("  back       {back}");

        assert!(!short, "a public way beats the hoist: {detour_s:.1} s");
        assert!(detour_s < 60.0, "the public way takes {detour_s:.1} s");
        assert!(
            private_s <= lift_s,
            "the private way takes {private_s:.1} s"
        );
        assert!(seen.is_empty(), "the counter is seen from {seen:?}");
        let hearing_m = HEARING_RADIUS_M as f32;
        assert!(beam_m <= hearing_m && writer_m <= hearing_m);
        assert!(
            yard_m > hearing_m,
            "the hoist yard hears the table, {yard_m} m round"
        );
        assert!(
            shop_m.is_infinite(),
            "the shop hears the table, {shop_m} m round"
        );
        assert!(
            shop_open_m.is_infinite(),
            "not even with the street door open"
        );
    }

    /// The hoist keeps the clock: the load stands on the stone, rises to the
    /// hatch in twelve clock minutes and comes down again, and the rope always
    /// reaches it. With no clock it stays where it was.
    #[test]
    fn the_load_rides_the_hoist_clock() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, pose_hoist);
        let rope = app
            .world_mut()
            .spawn((HoistPart::Rope, Transform::default()))
            .id();
        let load = app
            .world_mut()
            .spawn((HoistPart::Load, Transform::default()))
            .id();
        let foot = |app: &App| app.world().get::<Transform>(load).unwrap().translation.y;
        for (hour, minute, height) in [
            (7, 0, 0.0),
            (7, 6, 0.5),
            (7, 13, 1.0),
            (7, 17, 0.5),
            (7, 21, 0.0),
            (17, 44, 0.5),
            (20, 0, 0.0),
        ] {
            let fraction = (hour * 60 + minute) as f64 / (24.0 * 60.0);
            assert!((hoist::height(fraction) - height).abs() < 1e-9);
            app.insert_resource(WorldClockState {
                present: true,
                fraction,
                ..default()
            });
            app.update();
            let want = LOAD_LOW_Y + (LOAD_HIGH_Y - LOAD_LOW_Y) * height as f32;
            assert!(
                (foot(&app) - want).abs() < 1e-4,
                "at {hour:02}:{minute:02} the load stands at {}, not {want}",
                foot(&app)
            );
            let hung = app.world().get::<Transform>(rope).unwrap();
            let rope_end = hung.translation.y - hung.scale.y;
            assert!((rope_end - foot(&app) - LOAD_HEIGHT_M).abs() < 1e-4);
        }
        app.insert_resource(WorldClockState {
            present: false,
            fraction: 13.0 / 24.0,
            ..default()
        });
        app.update();
        assert_eq!(foot(&app), LOAD_LOW_Y);
    }

    /// The hatch is cut clear of the windows of the storey it is in.
    #[test]
    fn the_hoist_hatch_is_clear_of_the_windows_beside_it() {
        let plan = plan::load();
        let house = plan
            .buildings
            .iter()
            .find(|building| building.id == "named_copp_shop");
        let house = house.expect("the plan has the pawnshop");
        let (base_y, eave_y) = building_verticals(house);
        let (edge, hatch) = HOIST_HATCH;
        let openings = plan_facade_openings(house, None, base_y, eave_y);
        assert!(!openings[edge].is_empty());
        for window in &openings[edge] {
            let apart = (window.along - hatch.along).abs() - (window.width + hatch.width) * 0.5;
            assert!(
                apart > 0.25,
                "a window {apart} m from the hatch, frames and all"
            );
        }
    }

    /// What is only drawn is in nobody's way out of doors: in the walk band,
    /// nothing drawn stands further off the masonry than the door frames do,
    /// so nothing stands free. Anything deeper is masonry, and drawn and
    /// collided as one; what hangs free hangs over the band.
    #[test]
    fn a_facing_out_of_doors_stands_no_prouder_than_a_door_frame() {
        const FRAME_M: f32 = 0.15;
        let in_band = |(_, _, y, _): &&Block| y[0] < 1.81 && y[1] > 0.01;
        let solids: Vec<Block> = solid_blocks().iter().filter(in_band).copied().collect();
        // How far the point (x, z) is off a block's footprint.
        let off = |x: f32, z: f32, (_, bx, _, bz): &Block| {
            let dx = (bx[0] - x).max(x - bx[1]).max(0.0);
            let dz = (bz[0] - z).max(z - bz[1]).max(0.0);
            dx.hypot(dz)
        };
        for block in DRESSING.iter().filter(in_band) {
            let (_, x, _, z) = *block;
            let indoors = x[0] >= -196.3 - 1e-4
                && x[1] <= -181.3 + 1e-4
                && z[0] >= 19.6 - 1e-4
                && z[1] <= 46.6 + 1e-4;
            if indoors {
                continue;
            }
            let proud = [(x[0], z[0]), (x[0], z[1]), (x[1], z[0]), (x[1], z[1])]
                .into_iter()
                .map(|(x, z)| {
                    solids
                        .iter()
                        .map(|solid| off(x, z, solid))
                        .fold(f32::MAX, f32::min)
                })
                .fold(0.0, f32::max);
            assert!(
                proud <= FRAME_M + 1e-4,
                "{block:?} stands {proud:.2} m proud"
            );
        }
    }

    /// The scrivener's way from the pledge rack to his desk as the shipped nav
    /// routes it, a point every 0.25 m or less, each at the middle of his body,
    /// which is where the camera aims at a watched puppet.
    fn the_carry(nav: &NavData, rooms: &Rooms) -> Vec<Vec3> {
        let at = |id: &str| {
            let piece = rooms.furniture(id);
            piece
                .unwrap_or_else(|| panic!("rooms.json has no {id}"))
                .at
                .as_vec3()
        };
        let (rack, desk) = (at("tallage_rack"), at("tallage_desk"));
        let route = nav.route_between(rack.as_dvec3(), desk.as_dvec3());
        let route = route.expect("a way from the rack to the desk");
        let mut corners = vec![rack];
        corners.extend(route.points.iter().map(|point| point.as_vec3()));
        corners.push(desk);
        let mut samples = vec![rack];
        for leg in corners.windows(2) {
            let steps = (leg[0].distance(leg[1]) / 0.25).ceil() as usize;
            let along = |step: usize| leg[0].lerp(leg[1], step as f32 / steps as f32);
            samples.extend((1..=steps).map(along));
        }
        samples
    }

    /// The two vantages the acceptance drives watch the scrivener's Lamplight
    /// carry from: `tp <x> 4.235 <z> <yaw> <pitch>; key Quote` stands the
    /// player there on the floor, at eye height, looking that way. Eye A is
    /// at the south end of the pledge loft, looking up it; eye B is in the
    /// comparison room, looking through the service doorway at the rack.
    const EYE_A: (f32, f32, f32, f32) = (-194.5, 30.25, 182.0, -4.0);
    const EYE_B: (f32, f32, f32, f32) = (-187.25, 31.25, 142.0, -2.0);

    /// What the host makes of the scrivener at each step of his carry, seen
    /// from the eyes the drives stand at, with the service door open: from eye
    /// A he is in sight the whole way from the rack to his desk, so a watch
    /// begun at the take holds to the put; from eye B he is in sight at the
    /// rack, and the first step that takes him out of it puts a wall between
    /// them, so a watch begun there is broken off as passing behind a wall.
    #[test]
    fn the_watching_and_walled_eyes_see_what_the_drives_need() {
        use crate::smart_actors::targeting::sighting;
        use cathedral_sim::things::Sighting;

        let rooms = Rooms::parse(ROOMS_JSON).expect("rooms.json parses");
        for city in [City::Level, City::Terraces] {
            let (land, collision) = built(city);
            // Where the sim has him, and where the city draws him.
            let there = |at: Vec3| land.raise(at.as_dvec3()).as_vec3();
            let carry = the_carry(&streets(city), &rooms).into_iter().map(there);
            let carry: Vec<Vec3> = carry.collect();
            let seen_from = |(x, z, yaw, pitch): (f32, f32, f32, f32)| {
                let stand = Vec3::new(x, UPPER_FLOOR_Y + WALK_Y as f32, z);
                let eye = there(stand) + Vec3::Y * EYE_OFFSET;
                let forward = Quat::from_rotation_y(yaw.to_radians())
                    * Quat::from_rotation_x(pitch.to_radians())
                    * Vec3::NEG_Z;
                carry
                    .iter()
                    .map(|body| sighting(eye, forward, *body, &collision, &[], false))
                    .collect::<Vec<_>>()
            };
            let a = seen_from(EYE_A);
            let b = seen_from(EYE_B);
            println!("LIV_EYES {city:?} up={:.3} A={a:?} B={b:?}", carry[0].y);
            assert!(a.iter().all(|seen| *seen == Sighting::Seen), "eye A: {a:?}");
            assert_eq!(b[0], Sighting::Seen, "eye B at the rack: {b:?}");
            let lost = b.iter().find(|seen| **seen != Sighting::Seen);
            assert_eq!(lost, Some(&Sighting::Walled), "eye B: {b:?}");
        }
    }
}
