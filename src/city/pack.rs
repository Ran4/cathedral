//! The files of `assets/places` that `scripts/tally` writes: the meshes of a place by their
//! material, and the solids that stop a body there.

use super::MeshData;
use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::vec3,
    prelude::*,
};

/// The largest colour of a corner.
const BRIGHT: f32 = 4.0;

/// An upright prism with a convex plan.
pub(super) struct Solid {
    pub ring: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
}

/// The mesh of one material.
pub(super) struct Batch {
    pub name: &'static str,
    pub mesh: MeshData,
    pub tangents: Vec<[f32; 4]>,
}

pub(super) struct Pack {
    pub batches: Vec<Batch>,
    pub solids: Vec<Solid>,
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

    fn floats<const N: usize>(&mut self, count: usize) -> Vec<[f32; N]> {
        let float = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
        let rows = self.bytes(count * N * 4).chunks_exact(N * 4);
        rows.map(|row| std::array::from_fn(|k| float(&row[4 * k..4 * k + 4])))
            .collect()
    }

    /// Four small numbers to a corner, each a byte.
    fn quads<T>(&mut self, count: usize, read: impl Fn([u8; 4]) -> T) -> Vec<T> {
        let rows = self.bytes(count * 4).chunks_exact(4);
        rows.map(|row| read(row.try_into().unwrap())).collect()
    }
}

/// A direction and a hand, from -127 to 127.
fn way(b: [u8; 4]) -> [f32; 4] {
    let [x, y, z, hand] = b.map(|b| f32::from(i8::from_le_bytes([b])));
    let way = vec3(x, y, z).normalize_or(Vec3::Y);
    way.extend(hand.signum()).to_array()
}

/// Read the file `name` of assets/places, which begins with `magic`.
pub(super) fn read(bytes: &'static [u8], magic: &[u8], name: &str) -> Pack {
    let mut rest = Rest(bytes);
    let first = rest.bytes(magic.len());
    assert_eq!(first, magic, "assets/places/{name}: git lfs pull?");
    let [batches, solids] = std::array::from_fn(|_| rest.word());
    let batches = (0..batches).map(|_| {
        let name = std::str::from_utf8(rest.bytes(8)).unwrap();
        let [corners, indices] = std::array::from_fn(|_| rest.word());
        let positions = rest.floats(corners);
        let normals = rest.quads(corners, |b| {
            let [x, y, z, _] = way(b);
            [x, y, z]
        });
        let tangents = rest.quads(corners, way);
        let uvs = rest.floats(corners);
        let colors = rest.quads(corners, |b| b.map(|b| f32::from(b) * (BRIGHT / 255.0)));
        let indices = (0..indices).map(|_| rest.word() as u32).collect();
        Batch {
            name: name.trim_end_matches('\0'),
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
    let solids = (0..solids).map(|_| {
        let corners = rest.word();
        let [low, high] = rest.floats(1)[0];
        Solid {
            ring: rest.floats(corners),
            low,
            high,
        }
    });
    let solids = solids.collect();
    assert!(rest.0.is_empty(), "assets/places/{name} is too long");
    Pack { batches, solids }
}

/// A relief is numbers and no colour, and so is how wet a surface is. Read as a colour, every
/// face leans down and gets no sun.
pub(super) fn numbers(settings: &mut ImageLoaderSettings) {
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler
        .set_address_mode(ImageAddressMode::Repeat)
        .set_anisotropic_filter(8);
    settings.sampler = ImageSampler::Descriptor(sampler);
    settings.is_srgb = false;
}
