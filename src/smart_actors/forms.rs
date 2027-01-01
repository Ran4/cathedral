//! What the scripts make for the game to read: shapes with a colour to each corner
//! (`scripts/animals/build_animals.py --forms`), and pictures that bring their own smaller copies.
//!
//! The grain of such a shape, its wood or weave, is the grey picture of what people carry
//! (`scripts/figures/thing_paint.py`), under the colours.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Bytes to a corner.
const CORNER: usize = 18;
/// The grey of the picture where it should be left alone.
const NEUTRAL: u8 = 182;

/// One shape out of a pack.
#[derive(Clone, Copy)]
pub(crate) struct Form {
    corners: &'static [u8],
    triangles: &'static [u8],
}

impl Form {
    /// The one with this number. A pack begins with eight bytes that say what it is.
    pub(crate) fn of(pack: &'static [u8], name: &[u8; 8], number: usize) -> Self {
        assert!(pack.starts_with(name), "assets/figures: git lfs pull?");
        let word = |at: usize| u32::from_le_bytes(pack[at..at + 4].try_into().unwrap()) as usize;
        let at = word(name.len() + 4 * number);
        let [corners, triangles] = [at, at + 4].map(word);
        let (corners, rest) = pack[at + 8..].split_at(corners * CORNER);
        Self {
            corners,
            triangles: &rest[..triangles * 6],
        }
    }

    pub(crate) fn places(self) -> Vec<Vec3> {
        let corners = self.corners.chunks_exact(CORNER);
        corners
            .map(|b| Vec3::from([0, 2, 4].map(|k| part(b, k) / 1e4)))
            .collect()
    }

    /// Three numbers for each triangle.
    pub(crate) fn triangles(self) -> Vec<u16> {
        let numbers = self.triangles.chunks_exact(2);
        numbers.map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
    }

    pub(crate) fn mesh(self) -> Mesh {
        let grey = Color::srgb_u8(NEUTRAL, NEUTRAL, NEUTRAL).to_linear().red;
        let (mut normals, mut picture, mut colours) = (Vec::new(), Vec::new(), Vec::new());
        for b in self.corners.chunks_exact(CORNER) {
            let up = Vec3::from([6, 7, 8].map(|k| f32::from(b[k] as i8)));
            normals.push(up.normalize_or(Vec3::Y).to_array());
            picture.push([10, 12].map(|k| part(b, k) / 4096.0));
            let c = Color::srgb_u8(b[14], b[15], b[16]).to_linear();
            colours.push([c.red / grey, c.green / grey, c.blue / grey, 1.0]);
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, picture)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U16(self.triangles()))
    }
}

fn part(b: &[u8], k: usize) -> f32 {
    f32::from(i16::from_le_bytes([b[k], b[k + 1]]))
}

/// Timber, iron, rope and cloth, for shapes that have their colours in their corners.
pub(crate) fn stuff(server: Option<&AssetServer>) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: server.map(|server| {
            let path = "textures/npc/things.ktx2".into();
            picture(server, path, ImageAddressMode::Repeat)
        }),
        perceptual_roughness: 0.88,
        reflectance: 0.3,
        ..default()
    }
}

/// A picture that brings its own smaller copies. Nothing on the processor reads it. Whoever asks
/// first for one decides how it is read, so all of them are asked for here.
pub(crate) fn picture(
    server: &AssetServer,
    path: String,
    edges: ImageAddressMode,
) -> Handle<Image> {
    server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler.set_address_mode(edges).set_anisotropic_filter(4);
            settings.sampler = ImageSampler::Descriptor(sampler);
            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
        })
        .load(path)
}
