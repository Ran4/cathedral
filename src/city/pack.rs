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

/// A piece of what the houses along the Cut carry over the street (`cut_fronts.rs`). It counts
/// from the middle of the street and the floor of its house, and has its Z in the city.
pub(super) struct Front {
    /// The house in the plan.
    pub house: &'static str,
    /// The cities that have the piece, a bit for each.
    pub cities: u32,
    /// The X of the wall that it stands before, and the middle of that wall.
    pub face: f32,
    pub middle: f32,
    /// What it covers of the wall: from and to along it, and from and to over the floor.
    pub covered: Vec<[f32; 4]>,
    /// Its windows: the middle along the wall, the foot, the breadth, the height, how far out they
    /// are, and how deep a room can be behind them.
    pub panes: Vec<[f32; 6]>,
    /// Its roofs: from and to along the wall and where the ridge is, from and to out from it, how
    /// high the ridge is, and how the roof falls beside it.
    pub tents: Vec<[f32; 7]>,
    pub batches: Vec<Batch>,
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

    fn name(&mut self, count: usize) -> &'static str {
        let name = std::str::from_utf8(self.bytes(count)).unwrap();
        name.trim_end_matches('\0')
    }

    fn batch(&mut self) -> Batch {
        let name = self.name(8);
        let [corners, indices] = std::array::from_fn(|_| self.word());
        let positions = self.floats(corners);
        let normals = self.quads(corners, |b| {
            let [x, y, z, _] = way(b);
            [x, y, z]
        });
        let tangents = self.quads(corners, way);
        let uvs = self.floats(corners);
        let colors = self.quads(corners, |b| b.map(|b| f32::from(b) * (BRIGHT / 255.0)));
        let indices = (0..indices).map(|_| self.word() as u32).collect();
        Batch {
            name,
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
    }
}

/// Read the fronts of the Cut.
pub(super) fn fronts(bytes: &'static [u8]) -> Vec<Front> {
    const MAGIC: &[u8] = b"THECUT02";
    let mut rest = Rest(bytes);
    let first = rest.bytes(MAGIC.len());
    assert_eq!(first, MAGIC, "assets/places/the_cut.bin: git lfs pull?");
    let count = rest.word();
    let fronts = (0..count).map(|_| {
        let house = rest.name(16);
        let [cities, batches, covered, panes, tents] = std::array::from_fn(|_| rest.word());
        let [face, middle] = rest.floats(1)[0];
        Front {
            house,
            cities: cities as u32,
            face,
            middle,
            covered: rest.floats(covered),
            panes: rest.floats(panes),
            tents: rest.floats(tents),
            batches: (0..batches).map(|_| rest.batch()).collect(),
        }
    });
    let fronts = fronts.collect();
    assert!(rest.0.is_empty(), "assets/places/the_cut.bin is too long");
    fronts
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
    let batches = (0..batches).map(|_| rest.batch()).collect();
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
