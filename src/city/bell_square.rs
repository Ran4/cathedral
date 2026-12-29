//! The Bellstand: the watch-bell tower with the low watch-house round its foot, the great arch
//! that carries a covered way over Harne Road, the timber platform of the crier, the wall where
//! the edicts are posted, and the galleries on the houses.
//!
//! `scripts/bellstand` makes the form after `the_bellstand_001.png` and packs it with its
//! solids. The bell in it is `scold`'s, and the stairs on its north side are `walking_levels`'.
//! The square is level in both cities, and all of it is as high as the tower.
//!
//! Under those stairs is Bellfoot Passage, after `bellfoot_passage_001.png`. It has an arch to the
//! square, and the low wall on its other side is open between two posts. The streets go through both, and
//! whoever waits there for the rain to end keeps that way free (`bellfoot_wait.rs`).
//!
//! The plan has one great block for the tower. The tower is a narrow one in its north-west
//! corner, and nothing of it is outside the block lower than a man can reach. Where its walls
//! stand back there is room (`OPEN`). The arch comes down on two houses and not in the street.

#[cfg(test)]
pub(super) mod tests;

use super::{
    CityMaterials, CollisionWorld, MeshData,
    bellfoot_wait::{BASKETS, CRATE_CENTER, CRATE_SIZE},
    coswald,
    pack::{self, Batch, Pack, numbers},
    smoke, stable_hash,
    terrain_trial::View,
};
use crate::{materials::load_repeating_texture, weather::WetResponse};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use std::f32::consts::FRAC_PI_4;

pub(super) const HOUSE: &str = "named_bellstand_tower";
/// The first of the steps of the crier's platform, which keeps the place that the plan gives it.
/// All of its plan is as high as that, and the rest is in the pack.
pub(super) const STEP_M: f32 = 0.16;
/// Where the block of the plan is open now: between the buttresses of the tower, before the
/// watch-house, and before the gable to the north.
pub(super) const OPEN: [[f32; 4]; 3] = [
    [33.8, -190.25, 35.3, -176.5],
    [33.8, -201.5, 34.9, -190.25],
    [46.5, -177.1, 55.8, -176.5],
];

/// The two walls of Bellfoot Passage, as if they were whole.
#[cfg(test)]
pub(super) const PORCH_WALLS: [[f32; 4]; 2] = [
    [34.45, -176.5, 35.15, -163.5],
    [39.95, -176.5, 40.65, -163.5],
];

/// The form counts from here.
const PLACE: Vec2 = vec2(34.0, -183.0);
/// The covered way from the corner of the watch-house to that of the house over the road, by
/// `scripts/bellstand/square.py`: its breadth, and how high its eaves and its ridge are.
const WAY: [Vec2; 2] = [vec2(34.9, -201.5), vec2(27.57, -212.06)];
const WAY_HALF: f32 = 1.45;
const WAY_OVER: f32 = 0.42;
const WAY_EAVES: f32 = 9.2;
const WAY_RISE: f32 = 1.6;
/// The mouths of the chimneys that smoke.
const CHIMNEYS: [Vec3; 3] = [
    vec3(44.0, 18.9, -197.6),
    vec3(52.6, 19.7, -194.4),
    vec3(53.2, 15.1, -183.2),
];
/// The lanterns that light something: on the platform, and under the arch.
const LAMPS: [Vec3; 2] = [vec3(21.5, 4.2, -164.95), vec3(31.235, 5.2, -206.78)];
/// The lights of the porch at its foot, which burn day and night: how bright, and how far they reach.
/// Their lanterns are in the pack, by `scripts/bellstand/porch.py`.
pub(super) const PORCH_LAMPS: [(Vec3, &str, f32, f32); 3] = [
    (
        vec3(36.825, 2.2, -166.8),
        "Bellfoot passage lantern",
        22_000.0,
        12.0,
    ),
    (
        vec3(36.825, 2.2, -172.2),
        "Bellfoot passage lantern",
        22_000.0,
        12.0,
    ),
    (
        vec3(35.73, 2.71, -164.7),
        "Bellfoot mouth lantern",
        18_000.0,
        10.0,
    ),
];
/// Small things are gone where the haze has them.
const FAR_M: std::ops::Range<f32> = 150.0..180.0;

static PACK: &[u8] = include_bytes!("../../assets/places/bellstand.bin");
const MAGIC: &[u8] = b"BELLSTD1";

fn pack() -> Pack {
    pack::read(PACK, MAGIC, "bellstand.bin")
}

fn level(trial: Option<&View>) -> f32 {
    trial.map_or(0.0, |view| view.town_lift(HOUSE))
}

/// The plan of a round basket.
fn basket(x: f32, z: f32, reach: f32) -> [[f32; 2]; 8] {
    [0, 1, 2, 3, 4, 5, 6, 7].map(|k| {
        let out = Vec2::from_angle(k as f32 * FRAC_PI_4) * reach;
        [x + out.x, z + out.y]
    })
}

/// The solids, in the place of the block of the plan.
pub(super) fn stand(world: &mut CollisionWorld, trial: Option<&View>) {
    let level = level(trial);
    for solid in pack().solids {
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring.map(|&[x, z]| [PLACE.x + x, PLACE.y + z]).collect();
        world.add_convex_prism(&ring, solid.low + level, solid.high + level);
    }
    // The two baskets and the crate under the stairs are drawn by the pack, which has no solids
    // for them.
    for (x, z, reach, top) in BASKETS {
        world.add_convex_prism(&basket(x, z, reach), level, level + top);
    }
    let place = CRATE_CENTER + Vec3::Y * level;
    world.add_box(place - CRATE_SIZE * 0.5, place + CRATE_SIZE * 0.5);
    // The streets of the city that climbs end at the block of the plan. The flags in its open
    // parts carry a body.
    if trial.is_some() {
        for [x0, z0, x1, z1] in OPEN {
            world.add_box(vec3(x0, level - 1.0, z0), vec3(x1, level, z1));
        }
    }
}

/// The hearths of the watch. They are lifted with the house, as its walls would be. Only a seed
/// that four divides is lit.
pub(super) fn chimneys() -> impl Iterator<Item = smoke::ChimneyAnchor> {
    CHIMNEYS
        .into_iter()
        .enumerate()
        .map(|(k, top)| smoke::ChimneyAnchor {
            top,
            seed: stable_hash(&format!("smoke-{HOUSE}-{k}")) & !3,
            early: false,
            cold: false,
            size: 1.0,
        })
}

/// How high over the street the rain ends on the covered way over the road.
pub(crate) fn roof(x: f32, z: f32) -> Option<f32> {
    let [a, b] = WAY;
    let along = (b - a).normalize();
    let from = vec2(x, z) - (a + b) * 0.5;
    let out = from.perp_dot(along).abs();
    let under = from.dot(along).abs() <= a.distance(b) * 0.5 && out <= WAY_HALF + WAY_OVER;
    under.then(|| WAY_EAVES + WAY_RISE * (1.0 - out / WAY_HALF))
}

/// The surfaces of this place. The oak, the tiles and the dressed stone are those of the yard.
pub(super) struct Stuff {
    /// The ashlar of the tower, also on the porch at its foot.
    pub(super) stone: Handle<StandardMaterial>,
    pub(super) rubble: Handle<StandardMaterial>,
    pub(super) cut: Handle<StandardMaterial>,
    pub(super) oak: Handle<StandardMaterial>,
    pub(super) tile: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    lime: Handle<StandardMaterial>,
    pub(super) paper: Handle<StandardMaterial>,
    pub(super) glass: Handle<StandardMaterial>,
}

impl Stuff {
    pub(super) fn new(
        assets: &AssetServer,
        materials: &mut Assets<StandardMaterial>,
        yard: &coswald::Stuff,
    ) -> Self {
        // `view.py` has the same tints.
        let rough = |face: &'static str, relief: Option<&'static str>| StandardMaterial {
            base_color_texture: Some(load_repeating_texture(assets, face)),
            normal_map_texture: relief
                .map(|path| assets.load_builder().with_settings(numbers).load(path)),
            perceptual_roughness: 0.92,
            reflectance: 0.2,
            ..default()
        };
        let plain = |[r, g, b]: [f32; 3], roughness, reflectance| StandardMaterial {
            base_color: Color::linear_rgb(r, g, b),
            perceptual_roughness: roughness,
            reflectance,
            ..default()
        };
        Self {
            stone: materials.add(rough(
                "textures/bellstand_stone.ktx2",
                Some("textures/bellstand_stone_relief.ktx2"),
            )),
            rubble: materials.add(rough(
                "textures/gaunt_stone.ktx2",
                Some("textures/gaunt_stone_relief.ktx2"),
            )),
            cut: yard.stone.clone(),
            oak: yard.oak.clone(),
            tile: yard.tile.clone(),
            // As the other roofs: a smooth one shines white against the sun.
            slate: materials.add(StandardMaterial {
                reflectance: 0.1,
                ..rough("textures/lanthorn_slate.ktx2", None)
            }),
            lime: materials.add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.81, 0.70),
                ..rough("textures/ombreval_plaster.png", None)
            }),
            paper: materials.add(plain([0.40, 0.345, 0.255], 0.95, 0.15)),
            // Old glass before a dark stair. It is no window of a room, and nobody lights it. Smooth
            // panes were all white against the low sun.
            glass: materials.add(plain([0.004, 0.005, 0.0055], 0.6, 0.35)),
        }
    }

    /// What the rain does to them. The yard sees to its own.
    pub(super) fn wet(&self) -> [(Handle<StandardMaterial>, WetResponse); 1] {
        [(self.slate.clone(), WetResponse::ROOF)]
    }
}

/// The masonry of the porch in the stone of the tower. Its picture covers 3.2 m of a wall there,
/// and here twice as much, and it is paler than this one.
pub(super) fn porch(mut stone: MeshData) -> Mesh {
    for uv in &mut stone.uvs {
        *uv = uv.map(|v| v * 0.5);
    }
    for [r, g, b, _] in &mut stone.colors {
        [*r, *g, *b] = [*r * 0.78, *g * 0.76, *b * 0.76];
    }
    let mesh = stone.into_mesh().with_generated_tangents();
    mesh.expect("every corner has its place on the picture")
}

/// The oak of the platform, of the stairs of the watch and of the pillory, as `scripts/bellstand`
/// has it, and how much of a timber its picture covers.
pub(super) const OAK: [f32; 3] = [0.78, 0.74, 0.70];
const OAK_M: f32 = 2.0;

/// Lay the picture of the oak on some corners of a mesh, with its grain `along` the timber.
pub(super) fn grain(mesh: &mut MeshData, corners: impl IntoIterator<Item = usize>, along: Vec3) {
    let (one, other) = along.any_orthonormal_pair();
    for k in corners {
        let at = Vec3::from(mesh.positions[k]);
        let side = Vec3::from(mesh.normals[k]).cross(along);
        // The grain goes up the picture. A sawn end shows another cut of it.
        let uv = if side.length_squared() > 0.1 {
            vec2(at.dot(side.normalize()), at.dot(along))
        } else {
            vec2(at.dot(one), at.dot(other))
        };
        mesh.uvs[k] = (uv / OAK_M).to_array();
    }
}

/// The timber of the stairs in that oak. It was made for a plain and nearly black material, with
/// colours that brought out its edges.
pub(super) fn boards(mut wood: MeshData) -> Mesh {
    const TAR: [f32; 3] = [5.6, 4.7, 3.8];
    // The corners of a face stand together in the list, in order round it, and belong to no other.
    // The grain goes with its longest side.
    let corners = wood.indices.clone();
    let mut triangles = corners.chunks_exact(3).peekable();
    while let Some(triangle) = triangles.next() {
        let first = triangle[0];
        let mut last = triangle[1].max(triangle[2]);
        while let Some(more) = triangles.next_if(|more| more.iter().any(|&k| k <= last)) {
            last = more.iter().fold(last, |last, &k| last.max(k));
        }
        let ring: Vec<usize> = (first as usize..=last as usize).collect();
        let at = |k: usize| Vec3::from(wood.positions[k]);
        let sides = ring.iter().zip(ring.iter().cycle().skip(1));
        let sides = sides.map(|(&a, &b)| at(b) - at(a));
        let long = sides.max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        let along = long.unwrap_or(Vec3::X).normalize_or(Vec3::X);
        // The two long sides of a board run opposite ways.
        let along = along * along.dot(vec3(1.0, 1.1, 1.2)).signum();
        grain(&mut wood, ring, along);
    }
    for [r, g, b, _] in &mut wood.colors {
        for ((v, tar), oak) in [r, g, b].into_iter().zip(TAR).zip(OAK) {
            *v = 0.85 * oak * (*v / tar).powf(0.7);
        }
    }
    let mesh = wood.into_mesh().with_generated_tangents();
    mesh.expect("every corner has its place on the picture")
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &Stuff,
    trial: Option<&View>,
) {
    let level = level(trial);
    let place = Transform::from_xyz(PLACE.x, level, PLACE.y);
    let small = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FAR_M,
        use_aabb: true,
    };
    for Batch {
        name,
        mesh,
        tangents,
    } in pack().batches
    {
        // Whether it throws a shadow, and whether it is seen from far away.
        let (material, title, shadow, far) = match name {
            "stone" => (&stuff.stone, "Bellstand ashlar", true, true),
            "rubble" => (&stuff.rubble, "Bellstand rubble", true, true),
            "fine" => (&stuff.cut, "Bellstand coping", false, false),
            "lime" => (&stuff.lime, "Bellstand plaster", true, true),
            "oak" => (&stuff.oak, "Bellstand oak", true, true),
            "slate" => (&stuff.slate, "Bellstand slates", true, true),
            "tile" => (&stuff.tile, "Bellstand tiles", true, true),
            "iron" => (&city.iron, "Bellstand ironwork", false, false),
            "glass" => (&stuff.glass, "Bellstand glass", false, true),
            "glow" => (&city.lantern_glass, "Bellstand lanterns", false, true),
            "paper" => (&stuff.paper, "Bellstand edicts", false, false),
            "rope" => (&city.linen, "Bellstand ropes", false, false),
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
        commands.spawn((
            Name::new("Bellstand lantern light"),
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: 300_000.0,
                range: 10.0,
                radius: 0.08,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(lamp + Vec3::Y * level),
        ));
    }
}
