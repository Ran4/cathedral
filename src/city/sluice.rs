//! The Old Sluice: the eight-sided gatehouse that ends the Cut, and what leans against it.
//!
//! `scripts/sluice` makes the form and packs it with its solids. Here it gets its stone and
//! its height. The gate and the houses beside it stand on the street before it, and the back on
//! the floor of the house, for the city's own door is there. A cart or a barrel stands on the
//! ground where somebody left it.

use super::{
    CityMaterials, CollisionWorld, FLOOR_TEXTURE_SPAN_METERS, FacadeOpening, MeshData, OpeningKind,
    smoke, terrain_trial::View,
};
use crate::materials::load_repeating_texture;
use bevy::{
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};

#[cfg(test)]
mod tests;

pub(super) const HOUSE: &str = "named_old_sluice";
/// The middle of the Cut on the old line of the wall. The form counts from here.
const PLACE: Vec2 = vec2(-213.5, -406.0);
/// Two corners of the old block that are open to the player now, from corner to corner of the
/// plan. The eight sides leave them free. The streets were baked with all of it solid, and
/// nobody else goes in.
pub(super) const OPEN: [[f32; 4]; 2] = [
    [-238.5, -408.95, -218.7, -406.0],
    [-208.3, -408.6, -188.5, -406.0],
];
/// The passage under the loft and the yard behind its grate. They are only seen.
const YARD: [[f32; 4]; 2] = [
    [-227.1, -411.6, -224.2, -408.95],
    [-234.5, -421.0, -223.9, -411.6],
];
/// The paving of these places, over the ground that a foot stands on. In the level city the dust
/// of the Cut goes on under the house, a little lower.
const PAVING_M: f32 = 0.028;
/// The most of a side of one stone slab under it, where the city has no ground below a house.
const SLAB_M: f32 = 1.0;
/// The mouths of the two chimneys.
const CHIMNEYS: [Vec3; 2] = [vec3(12.6, 14.36, -7.4), vec3(4.6, 13.56, -35.5)];

static PACK: &[u8] = include_bytes!("../../assets/city/old_sluice.bin");
const MAGIC: &[u8] = b"SLUICE2\0";

/// An upright prism with a convex plan.
struct Solid {
    ring: Vec<[f32; 2]>,
    low: f32,
    high: f32,
    /// The number of its place.
    on: usize,
}

/// The mesh of one material.
struct Batch {
    name: &'static str,
    mesh: MeshData,
    /// First corner, the one after the last, and the number of their place. All other corners
    /// stand with the front.
    runs: Vec<[usize; 3]>,
}

struct Pack {
    batches: Vec<Batch>,
    solids: Vec<Solid>,
    /// Where things stand, from [`PLACE`]: the front, the back, and then each loose thing.
    places: Vec<Vec2>,
}

/// The back, among the places.
const BACK: usize = 1;

fn bytes(rest: &mut &'static [u8], count: usize) -> &'static [u8] {
    let (part, after) = rest.split_at(count);
    *rest = after;
    part
}

fn word(rest: &mut &'static [u8]) -> usize {
    u32::from_le_bytes(bytes(rest, 4).try_into().unwrap()) as usize
}

fn floats<const N: usize>(rest: &mut &'static [u8], count: usize) -> Vec<[f32; N]> {
    let float = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
    bytes(rest, count * N * 4)
        .chunks_exact(N * 4)
        .map(|row| std::array::from_fn(|k| float(&row[4 * k..4 * k + 4])))
        .collect()
}

fn pack() -> Pack {
    let rest = &mut &PACK[..];
    let magic = bytes(rest, MAGIC.len());
    assert_eq!(magic, MAGIC, "assets/city/old_sluice.bin: git lfs pull?");
    let [batches, places, solids] = std::array::from_fn(|_| word(rest));
    let places = floats::<2>(rest, places);
    let batches = (0..batches).map(|_| {
        let name = std::str::from_utf8(bytes(rest, 8)).unwrap();
        let [corners, indices, runs] = std::array::from_fn(|_| word(rest));
        let positions = floats(rest, corners);
        let normals = bytes(rest, corners * 8).chunks_exact(8).map(|n| {
            let part = |k: usize| f32::from(i16::from_le_bytes([n[2 * k], n[2 * k + 1]]));
            vec3(part(0), part(1), part(2)).normalize_or(Vec3::Y).into()
        });
        let mesh = MeshData {
            positions,
            normals: normals.collect(),
            uvs: floats(rest, corners),
            colors: floats(rest, corners),
            indices: (0..indices).map(|_| word(rest) as u32).collect(),
            ..default()
        };
        let runs = (0..runs).map(|_| std::array::from_fn(|_| word(rest)));
        Batch {
            name: name.trim_end_matches('\0'),
            mesh,
            runs: runs.collect(),
        }
    });
    let batches = batches.collect();
    let solids = (0..solids).map(|_| {
        let [corners, on] = std::array::from_fn(|_| word(rest));
        let [low, high] = floats::<2>(rest, 1)[0];
        Solid {
            ring: floats(rest, corners),
            low,
            high,
            on,
        }
    });
    let solids = solids.collect();
    assert!(rest.is_empty(), "assets/city/old_sluice.bin is too long");
    Pack {
        batches,
        solids,
        places: places.into_iter().map(Vec2::from).collect(),
    }
}

/// How high each of the places is.
fn levels(places: &[Vec2], trial: Option<&View>) -> Vec<f32> {
    let level = |(number, at): (usize, &Vec2)| match trial {
        None => 0.0,
        Some(view) if number == BACK => view.town_lift(HOUSE),
        Some(view) => view.ground(PLACE + *at),
    };
    places.iter().enumerate().map(level).collect()
}

/// The only opening that the city still makes in this house is its door.
pub(super) fn keep_door(openings: &mut [Vec<FacadeOpening>]) {
    for row in openings {
        row.retain(|opening| !matches!(opening.kind, OpeningKind::Window { .. }));
    }
}

/// The solids, in the place of the whole block.
pub(super) fn stand(world: &mut CollisionWorld, trial: Option<&View>) {
    let pack = pack();
    let levels = levels(&pack.places, trial);
    for solid in pack.solids {
        let ring: Vec<_> = solid
            .ring
            .iter()
            .map(|&[x, z]| [PLACE.x + x, PLACE.y + z])
            .collect();
        let lift = levels[solid.on];
        world.add_convex_prism(&ring, solid.low + lift, solid.high + lift);
    }
    if let Some(view) = trial {
        for ([from, to], top) in slabs(&|at| view.ground(at)) {
            world.add_box(vec3(from.x, top - 1.0, from.y), vec3(to.x, top, to.y));
        }
    }
}

/// The floor of the two corners, in slabs that follow the ground, each with its top. The
/// streets of the city that climbs end at the walls of its houses.
fn slabs(ground: &dyn Fn(Vec2) -> f32) -> Vec<([Vec2; 2], f32)> {
    let mut slabs = Vec::new();
    for [x0, z0, x1, z1] in OPEN {
        let (low, size) = (vec2(x0, z0), vec2(x1 - x0, z1 - z0));
        let count = (size / SLAB_M).ceil();
        let side = size / count;
        for i in 0..count.x as u32 {
            for j in 0..count.y as u32 {
                let from = low + side * vec2(i as f32, j as f32);
                slabs.push(([from, from + side], ground(from + side * 0.5)));
            }
        }
    }
    slabs
}

/// The paving of the corners and the yard, over the same ground.
fn paving(ground: &dyn Fn(Vec2) -> f32) -> MeshData {
    const CELL_M: f32 = 0.5;
    let mut mesh = MeshData::default();
    mesh.set_brush([0.80, 0.77, 0.72]);
    for [x0, z0, x1, z1] in OPEN.into_iter().chain(YARD) {
        let (low, size) = (vec2(x0, z0), vec2(x1 - x0, z1 - z0));
        let count = (size / CELL_M).ceil().as_uvec2();
        let at = |i: u32, j: u32| {
            let p = low + size * vec2(i as f32, j as f32) / count.as_vec2();
            vec3(p.x, ground(p) + PAVING_M, p.y)
        };
        for i in 0..count.x {
            for j in 0..count.y {
                let ring = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
                let normal = (ring[1] - ring[0]).cross(ring[3] - ring[0]);
                mesh.quad(
                    ring,
                    normal,
                    ring.map(|p| p.xz() / FLOOR_TEXTURE_SPAN_METERS),
                );
            }
        }
    }
    mesh
}

/// The two hearths, for the smoke. The house they are counted with is lifted afterwards. Only
/// a seed that four divides is lit.
pub(super) fn chimneys(trial: Option<&View>) -> impl Iterator<Item = smoke::ChimneyAnchor> {
    let levels = levels(&pack().places, trial);
    let lifts = [levels[0] - levels[BACK], 0.0];
    (0..2).map(move |k| smoke::ChimneyAnchor {
        top: CHIMNEYS[k] + vec3(PLACE.x, lifts[k], PLACE.y),
        seed: super::stable_hash(&format!("smoke-{HOUSE}-{k}")) & !3,
        early: false,
        cold: false,
    })
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    city: &CityMaterials,
    trial: Option<&View>,
) {
    // As old and as smoky as the rest of the town.
    let stone = Color::linear_rgb(0.62, 0.59, 0.54);
    let mut own = |picture: &'static str, relief: Option<&'static str>, alpha_mode: AlphaMode| {
        materials.add(StandardMaterial {
            base_color: if picture.contains("soot") {
                Color::WHITE
            } else {
                stone
            },
            base_color_texture: Some(load_repeating_texture(assets, picture)),
            normal_map_texture: relief.map(|path| load_repeating_texture(assets, path)),
            perceptual_roughness: 0.93,
            reflectance: 0.2,
            alpha_mode,
            ..default()
        })
    };
    let rough = own(
        "textures/sluice_stone.ktx2",
        Some("textures/sluice_stone_relief.ktx2"),
        AlphaMode::Opaque,
    );
    let block = own("textures/sluice_block.ktx2", None, AlphaMode::Opaque);
    let lime = own("textures/sluice_lime.ktx2", None, AlphaMode::Blend);
    let soot = own("textures/lanthorn_soot.ktx2", None, AlphaMode::Blend);

    let ground = |at: Vec2| trial.map_or(0.0, |view| view.ground(at));
    let pack = pack();
    let levels = levels(&pack.places, trial);
    let front = levels[0];
    let place = Transform::from_xyz(PLACE.x, front, PLACE.y);
    for Batch {
        name,
        mut mesh,
        runs,
    } in pack.batches
    {
        for [first, last, on] in runs {
            for corner in &mut mesh.positions[first..last] {
                corner[1] += levels[on] - front;
            }
        }
        if name == "flakes" {
            // Loose slabs lie on the ground with every corner.
            for [x, y, z] in &mut mesh.positions {
                *y += ground(PLACE + vec2(*x, *z)) - front;
            }
        }
        let mut mesh = mesh.into_mesh();
        if name == "rough" {
            mesh.generate_tangents()
                .expect("the walls have corners, normals and a picture");
        }
        // A thin coat and a chain are finer than the grain of the shadow map.
        let (material, title, shadow) = match name {
            "rough" => (&rough, "Old Sluice walls", true),
            "cut" => (&block, "Old Sluice dressed stones", true),
            "wood" => (&city.timber, "Old Sluice oak", true),
            "plaster" => (&city.plaster, "Old Sluice plaster", true),
            "tile" => (&city.terracotta, "Old Sluice tiles", true),
            "slate" => (&city.slate, "Old Sluice slates", true),
            "cloth" => (&city.linen, "Old Sluice sack", true),
            "iron" => (&city.iron, "Old Sluice iron", false),
            "glow" => (&city.lantern_glass, "Old Sluice lantern", false),
            "flakes" => (&block, "Old Sluice loose slabs", false),
            "lime" => (&lime, "Old Sluice lime", false),
            "soot" => (&soot, "Old Sluice soot", false),
            other => panic!("no material for {other}"),
        };
        let mut batch = commands.spawn((
            Name::new(title),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
    }
    commands.spawn((
        Name::new("Old Sluice paving"),
        Mesh3d(meshes.add(paving(&ground).into_mesh())),
        MeshMaterial3d(city.paving.clone()),
        Transform::default(),
        NotShadowCaster,
    ));
}
