//! The Dawn Bearer and the Seraph: thirty metres of old bronze on either side of the last stretch
//! of the way to the cathedral.
//!
//! `scripts/statyer` sculpts them, lets real cloth fall over them and gives them their years.
//! What it packs is in `assets/places/statues.bin`: for each statue its bronze, its gilding, its
//! plinth and the flame, near by and in simpler shapes for those who see it over the roofs.
//! Both keep the places, the height and the outline of the first statues, and their backs to the
//! pilgrims. The streets were baked round their boxes.

#[cfg(test)]
mod tests;

use super::{MeshData, terrain_trial::View};
use crate::{controller::CollisionWorld, materials::load_repeating_texture};
use bevy::{
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use std::ops::Range;

/// Each statue and where it stands.
const STATUES: [(&str, Vec2); 2] = [("dawn", vec2(-72.0, 190.0)), ("seraph", vec2(72.0, 190.0))];
const HEIGHT: f32 = 30.0;
/// Half of what each of them takes of the street, X and Z.
const HALF: Vec2 = vec2(5.0, 4.2);
/// Where the middle of the flame is, over the foot of the Dawn Bearer.
const FLAME: Vec3 = vec3(1.65, 28.45, -0.2);
/// Where one shape goes over into the next, in metres from the foot. Two shapes of the same
/// part have the same stretch, and are laid in each other by dots.
const MID_FROM: Range<f32> = 62.0..72.0;
const FAR_FROM: Range<f32> = 185.0..205.0;

static PACK: &[u8] = include_bytes!("../../assets/places/statues.bin");
const MAGIC: &[u8] = b"STATUES1";

/// One material of one statue, as it is seen from one distance.
struct Batch {
    statue: &'static str,
    material: &'static str,
    level: &'static str,
    mesh: MeshData,
    tangents: Vec<[f32; 4]>,
}

/// What is left of the pack to read.
struct Rest(&'static [u8]);

impl Rest {
    fn bytes(&mut self, count: usize) -> &'static [u8] {
        let (part, after) = self.0.split_at(count);
        self.0 = after;
        part
    }

    fn word(&mut self) -> usize {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap()) as usize
    }

    fn name(&mut self) -> &'static str {
        let name = std::str::from_utf8(self.bytes(8)).unwrap();
        name.trim_end_matches('\0')
    }

    /// Rows of numbers of two bytes each, from zero up.
    fn shorts<const N: usize>(&mut self, count: usize) -> Vec<[f32; N]> {
        let rows = self.bytes(count * N * 2).chunks_exact(N * 2);
        rows.map(|row| {
            std::array::from_fn(|k| f32::from(u16::from_le_bytes([row[2 * k], row[2 * k + 1]])))
        })
        .collect()
    }

    fn rows<const N: usize>(&mut self, count: usize) -> impl Iterator<Item = [u8; N]> + use<N> {
        let rows = self.bytes(count * N).chunks_exact(N);
        rows.map(|row| row.try_into().unwrap())
    }
}

/// A direction, each part from -127 to 127.
fn way([x, y, z]: [u8; 3]) -> Vec3 {
    let [x, y, z] = [x, y, z].map(|b| f32::from(i8::from_le_bytes([b])));
    vec3(x, y, z).normalize_or(Vec3::Y)
}

fn unpack() -> Vec<Batch> {
    let mut rest = Rest(PACK);
    let magic = rest.bytes(MAGIC.len());
    assert_eq!(magic, MAGIC, "assets/places/statues.bin: git lfs pull?");
    let batches = (0..rest.word()).map(|_| {
        let [statue, material, level] = std::array::from_fn(|_| rest.name());
        let [corners, indices] = std::array::from_fn(|_| rest.word());
        let place = |[x, y, z]: [f32; 3]| [x / 2048.0 - 8.0, y / 2048.0 - 1.0, z / 2048.0 - 8.0];
        let positions = rest.shorts(corners).into_iter().map(place).collect();
        let uvs = rest.shorts(corners).into_iter();
        let uvs = uvs.map(|uv: [f32; 2]| uv.map(|k| k / 4096.0)).collect();
        let normals = rest.rows(corners).map(|b| way(b).to_array()).collect();
        let tangents = rest.rows(corners).map(|[x, y, z, hand]: [u8; 4]| {
            let hand = f32::from(i8::from_le_bytes([hand])).signum();
            way([x, y, z]).extend(hand).to_array()
        });
        let tangents = tangents.collect();
        // The root of the colour, so that the dark ones have steps enough.
        let colors = rest.rows(corners).map(|[r, g, b]: [u8; 3]| {
            let [r, g, b] = [r, g, b].map(|k| (f32::from(k) / 255.0).powi(2));
            [r, g, b, 1.0]
        });
        let colors = colors.collect();
        let indices = (0..indices).map(|_| rest.word() as u32).collect();
        Batch {
            statue,
            material,
            level,
            mesh: MeshData {
                positions,
                normals,
                uvs,
                colors,
                indices,
                ..default()
            },
            tangents,
        }
    });
    let batches = batches.collect();
    assert!(
        rest.0.is_empty(),
        "assets/places/statues.bin is longer than it says"
    );
    batches
}

/// From where to where a shape is seen. The plinth has only two, and the flame one.
fn seen(material: &str, level: &str) -> Option<VisibilityRange> {
    let never = 0.0..0.0;
    let always = f32::MAX..f32::MAX;
    let (start_margin, end_margin) = match (material, level) {
        ("light", _) => return None,
        (_, "near") => (never, MID_FROM),
        ("stone", "mid") => (MID_FROM, always),
        (_, "mid") => (MID_FROM, FAR_FROM),
        (_, "far") => (FAR_FROM, always),
        other => panic!("no distance for {other:?}"),
    };
    // From the foot, which is the zero of every shape: the shader measures from there.
    Some(VisibilityRange {
        start_margin,
        end_margin,
        use_aabb: false,
    })
}

/// A relief is numbers and no colour. Read as a colour, every face leans down and gets no sun.
fn numbers(settings: &mut ImageLoaderSettings) {
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler
        .set_address_mode(ImageAddressMode::Repeat)
        .set_anisotropic_filter(8);
    settings.sampler = ImageSampler::Descriptor(sampler);
    settings.is_srgb = false;
}

fn material_of(name: &str, assets: &AssetServer) -> StandardMaterial {
    let relief = |path: &'static str| {
        let load = assets.load_builder().with_settings(numbers);
        Some(load.load(path))
    };
    match name {
        // Under its green crust it is no metal any more, to look at. Whoever stands in the street
        // looks up past it at the sun, and with only a little more to mirror than this every
        // fold and feather that lay flat to them was white.
        "bronze" => StandardMaterial {
            base_color_texture: Some(load_repeating_texture(
                assets,
                "textures/statue_bronze.ktx2",
            )),
            normal_map_texture: relief("textures/statue_bronze_relief.ktx2"),
            perceptual_roughness: 0.75,
            reflectance: 0.14,
            // The small feathers have no backs of their own, and from afar the thin cloth shows
            // its lining here and there. Without this there were holes in both.
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        // Old gold: as it was the haze and the sky made it a pale yellow.
        "gold" => StandardMaterial {
            base_color: Color::linear_rgb(0.72, 0.54, 0.32),
            emissive: LinearRgba::rgb(0.10, 0.04, 0.004),
            metallic: 0.6,
            perceptual_roughness: 0.36,
            ..default()
        },
        "light" => StandardMaterial {
            base_color: Color::srgb(1.0, 0.72, 0.24),
            emissive: LinearRgba::rgb(18.0, 5.0, 0.32),
            perceptual_roughness: 0.12,
            ..default()
        },
        // Down to the tone of the walls round it: in the sun it was white, and the lightest thing in
        // the city. What the birds left lies on it with its back to the street.
        "stone" => StandardMaterial {
            base_color: Color::linear_rgb(0.50, 0.475, 0.44),
            base_color_texture: Some(load_repeating_texture(assets, "textures/statue_stone.ktx2")),
            normal_map_texture: relief("textures/statue_stone_relief.ktx2"),
            perceptual_roughness: 0.9,
            reflectance: 0.2,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        "mortar" => StandardMaterial {
            base_color: Color::linear_rgb(0.55, 0.52, 0.48),
            perceptual_roughness: 1.0,
            reflectance: 0.1,
            ..default()
        },
        other => panic!("no material for {other}"),
    }
}

pub(super) fn build_approach_monuments(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    collision_world: &mut CollisionWorld,
    trial: Option<&View>,
) {
    let stuff = ["bronze", "gold", "light", "stone", "mortar"]
        .map(|name| (name, materials.add(material_of(name, assets))));
    let foot = |at: Vec2| vec3(at.x, trial.map_or(0.0, |view| view.ground(at)), at.y);
    for batch in unpack() {
        let (_, at) = STATUES
            .into_iter()
            .find(|(name, _)| *name == batch.statue)
            .unwrap();
        let (_, material) = stuff
            .iter()
            .find(|(name, _)| *name == batch.material)
            .unwrap();
        let mesh = batch.mesh.into_mesh();
        let mesh = mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, batch.tangents);
        let mut part = commands.spawn((
            Name::new(format!(
                "Statue {} {} {}",
                batch.statue, batch.material, batch.level
            )),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(foot(at)),
        ));
        if let Some(range) = seen(batch.material, batch.level) {
            part.insert(range);
        }
        // The mortar lies in behind the blocks, and a flame has no shadow.
        if ["light", "mortar"].contains(&batch.material) {
            part.insert(NotShadowCaster);
        }
    }
    commands.spawn((
        Name::new("Statue dawn light"),
        PointLight {
            color: Color::srgb(1.0, 0.52, 0.16),
            intensity: 90_000.0,
            range: 38.0,
            radius: 1.4,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(foot(STATUES[0].1) + FLAME),
    ));
    for (_, at) in STATUES {
        let half = vec3(HALF.x, 0.0, HALF.y);
        collision_world.add_box(foot(at) - half, foot(at) + half + Vec3::Y * HEIGHT);
    }
}
