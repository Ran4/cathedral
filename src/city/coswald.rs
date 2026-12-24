//! The masons' workshop in Coswald's Yard, with its scaffolds, the hand crane, the bench and
//! everything else that lies about where stone is cut for the Lanthorn.
//!
//! `scripts/coswald` makes the form and packs it with its solids. The yard is level in both
//! cities, so all of it stands on one height, and only the dirt follows the ground. The
//! treadwheel, the tracing floor, the capital of the week and the stalls are the city's own.
//!
//! The streets were baked when this was open ground, and they stay as they were. Whatever
//! stops a body stands clear of every way over the yard (`tests.rs`).

#[cfg(test)]
pub(super) mod tests;

use super::{
    CityMaterials, CollisionWorld,
    pack::{self, Batch, Pack, numbers},
    terrain_trial::View,
};
use crate::{materials::load_repeating_texture, weather::WetResponse};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};

/// The near corner of the workshop. The form counts from here.
const PLACE: Vec2 = vec2(207.8, 118.3);
/// The way along its gable, and the way back along its side.
const GABLE: Vec2 = vec2(-0.866_025_4, -0.5);
const SIDE: Vec2 = vec2(-0.5, 0.866_025_4);
/// Its roof as in `scripts/coswald/workshop.py`: the breadth of the house, the ridge, how
/// steep the tiles lie, and from where to where the roof goes along the gable and the side.
const WIDE: f32 = 13.5;
const RIDGE: f32 = 12.7;
const SLOPE: f32 = 0.755;
const ROOF: [[f32; 2]; 2] = [[-1.15, 14.65], [-0.85, 18.85]];
/// The lanterns that light something, along the gable, up, and along the side.
const LAMPS: [Vec3; 3] = [
    vec3(3.1, 6.0, 0.5),
    vec3(0.8, 6.0, 6.9),
    vec3(3.95, 2.35, 0.7),
];
/// Small things are gone where the haze has them.
const FAR_M: std::ops::Range<f32> = 170.0..200.0;

static PACK: &[u8] = include_bytes!("../../assets/places/coswald.bin");
const MAGIC: &[u8] = b"COSWALD2";
fn pack() -> Pack {
    pack::read(PACK, MAGIC, "coswald.bin")
}

/// The surfaces that only this yard has.
pub(super) struct Stuff {
    pub(super) oak: Handle<StandardMaterial>,
    pub(super) stone: Handle<StandardMaterial>,
    pub(super) tile: Handle<StandardMaterial>,
    lime: Handle<StandardMaterial>,
    pub(super) mud: Handle<StandardMaterial>,
    earth: Handle<StandardMaterial>,
}

impl Stuff {
    pub(super) fn new(assets: &AssetServer, materials: &mut Assets<StandardMaterial>) -> Self {
        let table = |path: &'static str| {
            let load = assets.load_builder().with_settings(numbers);
            Some(load.load(path))
        };
        // The tints bring them to the colours of the old picture, and `look.py` has the same.
        let rough = |face, relief, [r, g, b]: [f32; 3]| StandardMaterial {
            base_color: Color::linear_rgb(r, g, b),
            base_color_texture: Some(load_repeating_texture(assets, face)),
            normal_map_texture: table(relief),
            perceptual_roughness: 0.92,
            reflectance: 0.2,
            ..default()
        };
        Self {
            oak: materials.add(rough(
                "textures/coswald_oak.ktx2",
                "textures/coswald_oak_relief.ktx2",
                [0.98, 0.91, 0.83],
            )),
            stone: materials.add(rough(
                "textures/coswald_stone.ktx2",
                "textures/coswald_stone_relief.ktx2",
                [0.56, 0.555, 0.57],
            )),
            // As the other roofs: a smooth one shines white against the sun.
            tile: materials.add(StandardMaterial {
                reflectance: 0.1,
                ..rough(
                    "textures/coswald_tile.ktx2",
                    "textures/coswald_tile_relief.ktx2",
                    [0.62, 0.72, 0.82],
                )
            }),
            lime: materials.add(StandardMaterial {
                base_color: Color::linear_rgb(0.40, 0.385, 0.36),
                perceptual_roughness: 0.95,
                reflectance: 0.2,
                ..default()
            }),
            // The floor of the workshop. The light that a puddle mirrors knows of no roof, so there
            // is no water here.
            earth: materials.add(StandardMaterial {
                perceptual_roughness: 0.95,
                reflectance: 0.1,
                ..rough(
                    "textures/coswald_mud.ktx2",
                    "textures/coswald_mud_relief.ktx2",
                    [0.80, 0.89, 1.0],
                )
            }),
            // Water stands in its hollows, dry weather or not. It thins out over the paving. By
            // night it mirrors no more than the river does (`mirror_by_day`).
            mud: materials.add(StandardMaterial {
                metallic_roughness_texture: table("textures/coswald_mud_wet.ktx2"),
                perceptual_roughness: 1.0,
                reflectance: 0.2,
                alpha_mode: AlphaMode::Blend,
                ..rough(
                    "textures/coswald_mud.ktx2",
                    "textures/coswald_mud_relief.ktx2",
                    [0.80, 0.89, 1.0],
                )
            }),
        }
    }

    /// What the rain does to them.
    pub(super) fn wet(&self) -> [(Handle<StandardMaterial>, WetResponse); 3] {
        [
            (self.oak.clone(), WetResponse::TIMBER),
            (self.tile.clone(), WetResponse::ROOF),
            // Its puddles are as smooth before the rain as in it.
            (
                self.mud.clone(),
                WetResponse {
                    darken: 0.16,
                    smooth_to: 0.6,
                    mirrors: None,
                },
            ),
        ]
    }
}

/// How high over the yard the rain ends on the tiles of the workshop.
pub(crate) fn roof(x: f32, z: f32) -> Option<f32> {
    let from = vec2(x, z) - PLACE;
    let at = vec2(from.dot(GABLE), from.dot(SIDE));
    let under = (0..2).all(|k| (ROOF[k][0]..=ROOF[k][1]).contains(&at[k]));
    under.then(|| RIDGE - SLOPE * (at.x - WIDE * 0.5).abs())
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &Stuff,
    collision_world: &mut CollisionWorld,
    trial: Option<&View>,
) {
    let ground = |at: Vec2| trial.map_or(0.0, |view| view.ground(at));
    let level = ground(PLACE);
    let place = Transform::from_xyz(PLACE.x, level, PLACE.y);
    let Pack { batches, solids } = pack();
    for solid in solids {
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring.map(|&[x, z]| [PLACE.x + x, PLACE.y + z]).collect();
        collision_world.add_convex_prism(&ring, solid.low + level, solid.high + level);
    }
    let small = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FAR_M,
        use_aabb: true,
    };
    for Batch {
        name,
        mut mesh,
        tangents,
    } in batches
    {
        if ["mud", "earth"].contains(&name) {
            for [x, y, z] in &mut mesh.positions {
                *y += ground(PLACE + vec2(*x, *z)) - level;
            }
        }
        // Whether it throws a shadow, and whether it is seen from far away. Ropes, irons and
        // flakes are finer than the grain of the shadow map.
        let (material, title, shadow, far) = match name {
            "oak" => (&stuff.oak, "Coswald oak", true, true),
            "stone" => (&stuff.stone, "Coswald stones", true, true),
            "fine" => (&stuff.stone, "Coswald carving and flakes", false, false),
            "tile" => (&stuff.tile, "Coswald tiles", true, true),
            "rope" => (&city.linen, "Coswald ropes", false, false),
            "iron" => (&city.iron, "Coswald ironwork", false, false),
            "glow" => (&city.lantern_glass, "Coswald lanterns", false, true),
            "cloth" => (&city.canvas, "Coswald cloths", true, false),
            "lime" => (&stuff.lime, "Coswald lime", false, false),
            "mud" => (&stuff.mud, "Coswald mud", false, false),
            "earth" => (&stuff.earth, "Coswald earthen floor", false, false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mesh = mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
        let mut batch = commands.spawn((
            Name::new(title),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            batch.insert(small.clone());
        }
    }
    for lamp in LAMPS {
        let at = PLACE + GABLE * lamp.x + SIDE * lamp.z;
        commands.spawn((
            Name::new("Coswald lantern light"),
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: 260_000.0,
                range: 9.0,
                radius: 0.08,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_xyz(at.x, level + lamp.y, at.y),
        ));
    }
}
