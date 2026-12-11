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

use super::{
    CityMaterials, CityMeshes, FacadeOpening, MeshData, OpeningKind, add_barrel, add_oriented_box,
    add_sack, add_timber_framing, building_tint, grime_shade,
    plan::CityPlan,
    spawn_batch, spawn_mesh_named, stable_hash,
};
use crate::controller::CollisionWorld;

/// Where `named_copp_shop`'s own storey starts, over the rooms built here.
pub(super) const SHELL_BASE_Y: f32 = 6.3;

const SHOP_FLOOR_Y: f32 = 0.175;
const UPPER_FLOOR_Y: f32 = 3.325;
/// Stone below this, plaster and timber above.
const STONE_TOP_Y: f32 = 3.1;

const TREADS: usize = 18;
const RISE_M: f32 = 0.175;
const GOING_M: f32 = 0.28;

/// The court stair's foot, and the landing its treads climb to.
const COURT_FOOT_Z: f32 = 26.16;
const LANDING_Z: f32 = COURT_FOOT_Z + GOING_M * TREADS as f32;
/// How far the stair's parapet stands over the highest tread beside it, which
/// is more than a jump, and its roof over every tread. Nobody stands upright
/// between the two, so there is no way off the stair but its foot.
const PARAPET_M: f32 = 1.3;
const STAIR_ROOF_M: f32 = 2.6;
const TREADS_PER_PARAPET_STEP: usize = 3;
const STAIR_ROOF_X: [f32; 2] = [-181.3, -179.35];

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
    (Plaster, [-196.3, -181.3], [STONE_TOP_Y, SHELL_BASE_Y], [19.6, 29.85]),
    (Fieldstone, [-188.75, -181.3], [0.0, STONE_TOP_Y], [29.85, 46.6]),
    (Timber, [-188.75, -181.3], [STONE_TOP_Y, UPPER_FLOOR_Y], [29.85, 38.4]),
    (Plaster, [-188.75, -181.3], [STONE_TOP_Y, SHELL_BASE_Y], [38.4, 46.6]),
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
    (Plaster, [-181.6, -181.3], [UPPER_FLOOR_Y, SHELL_BASE_Y], [29.85, 31.35]),
    (Plaster, [-181.6, -181.3], [5.525, SHELL_BASE_Y], [31.35, 32.45]),
    (Plaster, [-181.6, -181.3], [UPPER_FLOOR_Y, SHELL_BASE_Y], [32.45, 38.4]),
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
    // The beam between the two storeys, on all four faces.
    (DarkWood, [-196.4, -196.3], [3.02, 3.37], [19.5, 46.7]),
    (DarkWood, [-181.3, -181.2], [3.02, 3.37], [19.5, 46.7]),
    (DarkWood, [-196.4, -181.2], [3.02, 3.37], [19.5, 19.6]),
    (DarkWood, [-196.4, -181.2], [3.02, 3.37], [46.6, 46.7]),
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
    (Timber, [-181.65, -181.2], [UPPER_FLOOR_Y, 5.6], [31.25, 31.37]),
    (Timber, [-181.65, -181.2], [UPPER_FLOOR_Y, 5.6], [32.43, 32.55]),
    (Timber, [-181.65, -181.2], [5.5, 5.65], [31.2, 32.6]),
    // The goods door, planked and strapped, in the yard.
    (DarkWood, [-189.5, -188.1], [0.0, 2.5], [46.6, 46.66]),
    (Timber, [-189.72, -189.5], [0.0, 2.6], [46.6, 46.75]),
    (Timber, [-188.1, -187.88], [0.0, 2.6], [46.6, 46.75]),
    (Timber, [-189.85, -187.75], [2.5, 2.75], [46.6, 46.78]),
    (Iron, [-189.5, -188.2], [0.5, 0.58], [46.66, 46.69]),
    (Iron, [-189.5, -188.2], [1.9, 1.98], [46.66, 46.69]),
    (Timber, [-186.9, -186.1], [0.0, 0.7], [46.7, 47.3]),
    (Timber, [-186.7, -186.2], [0.7, 1.2], [46.75, 47.2]),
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
    // The lower beam's balance, and the two pans it hangs.
    (Iron, [-174.03, -173.97], [2.7, 3.2], [30.97, 31.03]),
    (DarkWood, [-175.0, -173.0], [2.62, 2.72], [30.95, 31.05]),
    (Iron, [-174.92, -174.88], [1.2, 2.62], [30.98, 31.02]),
    (Iron, [-173.12, -173.08], [1.2, 2.62], [30.98, 31.02]),
    (Iron, [-175.2, -174.6], [1.14, 1.2], [30.7, 31.3]),
    (Iron, [-173.4, -172.8], [1.14, 1.2], [30.7, 31.3]),
];

/// Where the lamps hang: over the counter, in the loft, in the comparison room.
const LAMPS: [Vec3; 3] = [
    Vec3::new(-193.2, 2.45, 41.6),
    Vec3::new(-192.6, 5.4, 41.0),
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
    (0, 7.5, 1.75),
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
    let hood_y = UPPER_FLOOR_Y + STAIR_ROOF_M;
    let eaves_y = |z: f32| nosing_y(z) + STAIR_ROOF_M;
    for (z, foot, head) in [
        (26.3, parapet_top(26.3), eaves_y(26.3)),
        (28.75, parapet_top(28.75), eaves_y(28.75)),
        (31.1, parapet_top(31.1), eaves_y(31.1)),
        (32.75, landing_top, hood_y),
    ] {
        blocks.push((
            Timber,
            [-179.72, -179.58],
            [foot + 0.07, head],
            [z - 0.07, z + 0.07],
        ));
    }
    for (stuff, y) in [(Timber, 0.0), (Slate, 0.06)] {
        blocks.push((
            stuff,
            STAIR_ROOF_X,
            [hood_y + y, hood_y + y + 0.06],
            [LANDING_Z - 0.04, 33.05],
        ));
    }
}

/// The line the court stair's nosings lie on.
fn nosing_y(z: f32) -> f32 {
    RISE_M + (z - COURT_FOOT_Z) * RISE_M / GOING_M
}

/// What stops a head under the court stair's raked roof: a box over each
/// tread, and one before the foot.
fn stair_roof_boxes() -> impl Iterator<Item = (Vec3, Vec3)> {
    (0..=TREADS).map(|tread| {
        let z = COURT_FOOT_Z + GOING_M * (tread as f32 - 1.0);
        let y = nosing_y(z) + STAIR_ROOF_M;
        (
            Vec3::new(STAIR_ROOF_X[0], y, z),
            Vec3::new(STAIR_ROOF_X[1], y + RISE_M + 0.12, z + GOING_M),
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
    mesh.positions
        .extend(slab.positions.into_iter().map(|p| (center + turned(p)).to_array()));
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
) {
    let house = plan
        .buildings
        .iter()
        .find(|building| building.id == "named_copp_shop")
        .expect("the plan has the pawnshop");
    let tint = building_tint(house);

    for (min, max) in tallage_solids() {
        collision_world.add_box(min, max);
    }

    let mut batches = BTreeMap::<Stuff, MeshData>::new();
    for block in solid_blocks().into_iter().chain(DRESSING.iter().copied()) {
        let (min, max) = corners(block);
        let mesh = batches.entry(block.0).or_default();
        mesh.set_brush(match block.0 {
            // Scrubbed oak, where the plan's houses show weathered.
            Timber => tint.map(|channel| channel * 1.5),
            _ => tint,
        });
        add_oriented_box(mesh, (min + max) * 0.5, (max - min) * 0.5, Vec2::X);
    }
    let rake = [COURT_FOOT_Z - 0.35, LANDING_Z];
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

    // The timber frame over the stone storey, and the shut casements it leaves
    // room for.
    let mut openings = vec![Vec::new(); house.polygon.len()];
    for &(edge, along, center_y) in CASEMENTS {
        openings[edge].push(FacadeOpening {
            along,
            center_y,
            width: 0.9,
            height: 1.2,
            hash: 0,
            kind: OpeningKind::Window { shutters: true },
        });
    }
    // The court door, so no stud crosses it.
    openings[1].push(FacadeOpening {
        along: 12.3,
        center_y: UPPER_FLOOR_Y + 1.1,
        width: 1.4,
        height: 2.2,
        hash: 0,
        kind: OpeningKind::Door,
    });
    add_timber_framing(
        batches.entry(DarkWood).or_default(),
        &house.polygon,
        UPPER_FLOOR_Y,
        SHELL_BASE_Y,
        0.0,
        &openings,
        stable_hash(&house.id),
        tint,
        true,
        true,
    );
    for (edge, openings) in openings.iter().enumerate() {
        let a = Vec2::from_array(house.polygon[edge]);
        let b = Vec2::from_array(house.polygon[(edge + 1) % house.polygon.len()]);
        let along = (b - a).normalize();
        let out = Vec2::new(along.y, -along.x);
        for opening in openings
            .iter()
            .filter(|opening| opening.kind != OpeningKind::Door)
        {
            let face = a + along * opening.along;
            add_casement(&mut batches, face, along, out, opening);
        }
    }

    // What stands in the yard by the goods door.
    let mut sacks = MeshData::default();
    let mut timber = MeshData::default();
    let mut iron = MeshData::default();
    for x in [-185.4, -184.7] {
        add_barrel(&mut timber, &mut iron, Vec3::new(x, 0.0, 47.15));
    }
    for (x, height) in [(-190.6, 0.24), (-191.2, 0.2), (-191.7, 0.26)] {
        add_sack(
            &mut sacks,
            Vec3::new(x, height * 0.8, 47.1),
            Vec3::new(0.32, height, 0.28),
        );
    }
    for (material, mesh) in [
        (&materials.timber, timber),
        (&materials.iron, iron),
        (&materials.cloth_ochre, sacks),
    ] {
        spawn_batch(commands, mesh_assets, material, mesh, "Pawnshop yard goods");
    }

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
        commands.spawn((
            Name::new("Pawnshop lamp"),
            PointLight {
                color: Color::srgb(1.0, 0.66, 0.32),
                intensity: 350_000.0,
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
        spawn_mesh_named(
            commands,
            &meshes.sphere,
            &materials.cloth_ochre,
            Transform::from_xyz(-196.95, y, 33.7 + z).with_scale(Vec3::splat(0.14)),
            "Pawnbroker's sign",
        );
    }

    for (stuff, mesh) in batches {
        let (material, name) = match stuff {
            Limestone => (&materials.limestone, "limestone"),
            Fieldstone => (&materials.fieldstone, "fieldstone"),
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

/// A casement with its shutters closed: two boarded leaves in a frame, on the
/// face of a wall that has nothing cut in it.
fn add_casement(
    batches: &mut BTreeMap<Stuff, MeshData>,
    face: Vec2,
    along: Vec2,
    out: Vec2,
    opening: &FacadeOpening,
) {
    let (half_w, half_h) = (opening.width * 0.5, opening.height * 0.5);
    let at = |side: f32, up: f32, proud: f32| {
        let xz = face + along * side + out * proud;
        Vec3::new(xz.x, opening.center_y + up, xz.y)
    };
    let leaves = batches.entry(DarkWood).or_default();
    for side in [-0.5, 0.5] {
        add_oriented_box(
            leaves,
            at(half_w * side, 0.0, 0.03),
            Vec3::new(half_w * 0.5 - 0.012, half_h, 0.03),
            along,
        );
    }
    let frame = if opening.center_y < STONE_TOP_Y {
        Limestone
    } else {
        Timber
    };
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
