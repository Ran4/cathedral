//! The Eel Bridge between the fish market and the Alder Moorings, and the yard of the Moorings
//! behind it: old oak over the lanes, a gatehouse, a loading gallery and the goods of a week.
//!
//! In the plan the bridge is a house in the air, as broad as the shelter under it, and the
//! yard is empty. The walking net knows no more than that. What is built here stands where
//! nobody walks, in either city, and the bridge keeps the pier that the net goes round.

mod bridge;
mod goods;
mod solids;
#[cfg(test)]
mod tests;
mod walls;
mod works;
mod yard;

use super::{
    Building, CityMaterials, FacadeOpening, MeshData, OpeningKind,
    cathedral::carve::{Carving, Wall, block, panel, weather},
    coswald,
    ilvane::{
        self, Solid, brighten, embossed,
        stone::{join, moss},
    },
    roofs, terrain_trial,
};
use crate::{controller::CollisionWorld, materials::load_repeating_texture};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};
use works::Works;
use yard::Floors;

pub(super) const BRIDGE: &str = "named_eel_bridge";
const FIRST: &str = "named_moorings_1";
const SECOND: &str = "named_moorings_2";
const THIRD: &str = "named_moorings_3";
const FOURTH: &str = "named_moorings_4";

/// The zero of all this: what is small fades with the distance from here.
const HEART: Vec3 = Vec3::new(-264., 0., -274.);

/// Windows that something is built before now: the house, which of its walls, from where to
/// where along that, and between what heights.
const HIDDEN: [(&str, usize, [f32; 2], [f32; 2]); 9] = [
    // The gatehouse, the door on the gallery, where that climbs, and the loft over the yard.
    (FIRST, 1, [7.0, 12.2], [4., 10.]),
    (FIRST, 1, [21.2, 23.8], [4., 7.]),
    (FIRST, 1, [40.0, 54.0], [1.5, 7.]),
    (FIRST, 1, [32.4, 38.6], [6., 10.]),
    (SECOND, 3, [0., 4.7], [4., 10.]),
    (THIRD, 2, [7.2, 13.8], [4., 10.]),
    // The two lofts of the fourth.
    (FOURTH, 0, [5.6, 13.6], [3.2, 10.]),
    (FOURTH, 0, [5.6, 7.2], [1.5, 3.2]),
    (FOURTH, 0, [21.0, 27.6], [4., 10.]),
];

fn behind(opening: &FacadeOpening, along: [f32; 2], y: [f32; 2]) -> bool {
    (along[0]..along[1]).contains(&opening.along) && (y[0]..y[1]).contains(&opening.center_y)
}

/// Takes these windows away before anything is built from them.
pub(super) fn wall_up(building: &Building, openings: &mut [Vec<FacadeOpening>]) {
    for (house, edge, along, y) in HIDDEN {
        if building.id == house {
            openings[edge].retain(|opening| {
                !behind(opening, along, y) || !matches!(opening.kind, OpeningKind::Window { .. })
            });
        }
    }
}

/// Where the fishing rod is lashed to the bridge, over the street under it.
pub(super) fn rod_seat() -> Vec3 {
    bridge::ROD
}

fn add(world: &mut CollisionWorld, solids: Vec<Solid>, floor: f32) {
    for (ring, y) in solids {
        world.add_convex_prism(&ring, y[0] + floor, y[1] + floor);
    }
}

/// The bridge, in the place of the solid house in the air.
pub(super) fn span(world: &mut CollisionWorld, floor: f32) {
    add(world, solids::span(), floor);
}

/// How high the floors of this place are.
struct Heights {
    bridge: f32,
    yard: Floors,
}

impl Heights {
    fn new(lift: impl Fn(&str) -> f32) -> Self {
        Self {
            bridge: lift(BRIDGE),
            yard: Floors {
                first: lift(FIRST),
                second: lift(SECOND),
                fourth: lift(FOURTH),
            },
        }
    }
}

/// The walking net is baked from the solids of `build_city`. All this came later, and leaves
/// the net as it is.
pub(super) fn stand(
    mut collision_world: ResMut<CollisionWorld>,
    trial: Option<Res<terrain_trial::View>>,
) {
    let view = trial.as_deref();
    let heights = Heights::new(|id| view.map_or(0., |view| view.town_lift(id)));
    let floor = heights.yard.first;
    let street = |at: Vec2| view.map_or(0., |view| view.ground(at)) - floor;
    let world = &mut *collision_world;
    add(world, solids::stair(), heights.bridge);
    add(world, solids::goods(heights.yard, &street), floor);
    add(world, solids::overhead(heights.yard), floor);
}

/// The bridge and the yard, each counted from its own floor. `street` is the height of the
/// street over the floor of the first warehouse.
fn carved(street: &dyn Fn(Vec2) -> f32, floors: Floors) -> [Works; 2] {
    let [mut span, mut yard] = [Works::new(), Works::new()];
    bridge::build(&mut span);
    yard::build(&mut yard, floors, street);
    // Rain runs black from the cap of the pier and from the top of the arches.
    for (b, ledge) in [(&mut span, 3.1), (&mut yard, 5.5)] {
        brighten(&mut b.stone.mesh, [1.65, 1.70, 1.86]);
        brighten(&mut b.rubble.mesh, [1.30, 1.33, 1.44]);
        weather(&mut b.lime.mesh, &[ledge]);
        for stone in [&mut b.stone, &mut b.rubble] {
            weather(&mut stone.mesh, &[ledge]);
            moss(&mut stone.mesh);
        }
    }
    [span, yard]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    masonry: &coswald::Stuff,
    ground: &dyn Fn(Vec2) -> f32,
    lift: &dyn Fn(&str) -> f32,
) {
    let heights = Heights::new(lift);
    let floor = heights.yard.first;
    let [mut span, mut yard] = carved(&|at| ground(at) - floor, heights.yard);
    let ashlar = materials.add(ilvane::masonry(assets, ilvane::ASHLAR));
    let rubble = materials.add(ilvane::masonry(assets, ilvane::RUBBLE));
    let wicker = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.8, 0.8, 0.8),
        base_color_texture: Some(load_repeating_texture(
            assets,
            "textures/wickmarket_wicker.ktx2",
        )),
        perceptual_roughness: 0.92,
        reflectance: 0.2,
        ..default()
    });
    // Rope and fish: the colour is in the corners.
    let plain = materials.add(StandardMaterial {
        perceptual_roughness: 1.,
        reflectance: 0.1,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    // From up in the city nobody sees a rope or a basket.
    let near = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 125.0..145.0,
        use_aabb: false,
    };
    let [shadow, bare] = [true, false];
    // The first four have a relief.
    let looks = [
        (&ashlar, "Alder Moorings stone", shadow, true),
        (&rubble, "Alder Moorings rubble", shadow, true),
        (&masonry.oak, "Eel Bridge oak", shadow, true),
        (&masonry.oak, "Alder Moorings shingles", bare, true),
        (&city.plaster, "Alder Moorings plaster", shadow, true),
        (&city.iron, "Alder Moorings ironwork", bare, false),
        (&city.canvas, "Alder Moorings sails", shadow, true),
        (&wicker, "Alder Moorings baskets", bare, false),
        (&plain, "Alder Moorings ropes", bare, false),
    ];
    let parts = span.batches().into_iter().zip(yard.batches());
    for (i, ((part, more), (material, name, shadow, far))) in parts.zip(looks).enumerate() {
        let mut mesh = MeshData::default();
        join(&mut mesh, std::mem::take(&mut part.mesh), heights.bridge);
        join(&mut mesh, std::mem::take(&mut more.mesh), floor);
        for p in &mut mesh.positions {
            *p = (Vec3::from_array(*p) - HEART).to_array();
        }
        let mesh = if i < 4 {
            embossed(mesh)
        } else {
            mesh.into_mesh()
        };
        let mut batch = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(HEART),
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            batch.insert(near.clone());
        }
    }
    let [x, y, s] = bridge::LANTERN;
    lantern(commands, meshes, city, bridge::at(x, y + heights.bridge, s));
}

/// Tiles the lofts that hang on a warehouse like its own roof, while that is built, so that it is
/// `gator` that gives them their moss. Heights are over the floor of the house.
pub(super) fn tile_lofts(building: &Building, roof: &mut MeshData, colour: [f32; 3]) {
    let own = match building.id.as_str() {
        FOURTH => 0..2,
        FIRST => 2..3,
        _ => return,
    };
    let mut tiles = Carving::new(roofs::PICTURE_M);
    for i in own {
        walls::tiled(&mut tiles, i, colour);
    }
    join(roof, tiles.mesh, 0.);
}

/// It burns on the bridge by day and by night, as the old ones did.
fn lantern(commands: &mut Commands, meshes: &mut Assets<Mesh>, city: &CityMaterials, ring: Vec3) {
    let mut flame = Carving::new(1.);
    let middle = Wall::new(Vec3::ZERO, Vec3::X);
    let half = [-0.09, 0.09];
    let y = [-0.2, 0.14];
    block(&mut flame, &middle, half, y, half);
    let behind = Wall::new(Vec3::ZERO, Vec3::NEG_X);
    panel(&mut flame, &behind, half, y, 0.09, 1.);
    commands.spawn((
        Name::new("The lantern of the Eel Bridge"),
        Mesh3d(meshes.add(flame.mesh.into_mesh())),
        MeshMaterial3d(city.lantern_glass.clone()),
        NotShadowCaster,
        PointLight {
            color: Color::srgb(1., 0.62, 0.28),
            intensity: 60_000.,
            range: 11.,
            radius: 0.1,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(ring - Vec3::Y * 0.55),
    ));
}
