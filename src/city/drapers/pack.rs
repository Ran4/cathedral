//! Reads `assets/places/drapers.bin`, which `scripts/drapers/write.py` writes: six halls, each
//! with its meshes by their material, its solids, its lanterns and its chimneys, and after them the
//! two lofts in the same way. The houses of
//! Tanners' Slip are written the same way (`tanners/pack.rs`).

use crate::city::MeshData;
use bevy::math::{Vec2, Vec3, Vec4, vec2, vec3};

static FILE: &[u8] = include_bytes!("../../../assets/places/drapers.bin");
const MAGIC: &[u8] = b"DRAPERS1";
const PATH: &str = "assets/places/drapers.bin";
/// The largest colour of a corner.
const BRIGHT: f32 = 4.0;
/// The bytes of a corner.
const CORNER: usize = 8 + 4 + 4 + 4 + 4;

/// Everything counts from the middle of the house in the plan, and from its floor.
pub(in crate::city) struct Hall {
    /// The house in the plan.
    pub house: &'static str,
    pub place: Vec2,
    pub batches: Vec<Batch>,
    pub solids: Vec<Solid>,
    pub lamps: Vec<Lamp>,
    pub flues: Vec<Vec3>,
}

/// The mesh of one material.
pub(in crate::city) struct Batch {
    pub name: &'static str,
    pub mesh: MeshData,
    pub tangents: Vec<[f32; 4]>,
    /// How much higher each corner is in the city that climbs. There the street rises along the
    /// halls, and their floors do not.
    pub rise: Vec<f32>,
}

/// An upright prism with a convex plan.
pub(in crate::city) struct Solid {
    pub ring: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
    /// As that of a corner.
    pub rise: f32,
}

pub(in crate::city) struct Lamp {
    pub at: Vec3,
    pub reach: f32,
    pub strong: f32,
}

/// What is left of the file to read.
pub(in crate::city) struct Rest(&'static [u8]);

impl Rest {
    /// A file that begins as it should. `path` is for whoever has only the pointer to it.
    pub fn of(file: &'static [u8], magic: &[u8], path: &str) -> Self {
        let mut rest = Self(file);
        assert_eq!(rest.bytes(magic.len()), magic, "{path}: git lfs pull?");
        rest
    }

    pub fn end(self, path: &str) {
        assert!(self.0.is_empty(), "{path} is too long");
    }

    fn bytes(&mut self, count: usize) -> &'static [u8] {
        let (part, after) = self.0.split_at(count);
        self.0 = after;
        part
    }

    fn rows<const N: usize>(&mut self, count: usize) -> impl Iterator<Item = [u8; N]> + use<N> {
        let rows = self.bytes(count * N).chunks_exact(N);
        rows.map(|row| -> [u8; N] { row.try_into().unwrap() })
    }

    pub fn word(&mut self) -> usize {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap()) as usize
    }

    pub fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| f32::from_le_bytes(self.bytes(4).try_into().unwrap()))
    }

    fn name(&mut self, count: usize) -> &'static str {
        let name = std::str::from_utf8(self.bytes(count)).unwrap();
        name.trim_end_matches('\0')
    }

    /// `None` if the meshes are not wanted.
    fn batch(&mut self, meshes: bool) -> Option<Batch> {
        let name = self.name(8);
        let [corners, indices] = std::array::from_fn(|_| self.word());
        let [x, y, z, step, span] = self.floats();
        if !meshes {
            self.bytes(corners * CORNER + indices * 2);
            return None;
        }
        let mut rise = Vec::with_capacity(corners);
        let positions = self.rows(corners).map(|row: [u8; 8]| {
            let [a, b, c, up] = std::array::from_fn(|k| [row[2 * k], row[2 * k + 1]]);
            rise.push(f32::from(i16::from_le_bytes(up)) / 1000.0);
            let [a, b, c] = [a, b, c].map(|v| f32::from(u16::from_le_bytes(v)) * step);
            [x + a, y + b, z + c]
        });
        let positions = positions.collect();
        let normals = self.rows(corners).map(|row| {
            let [x, y, z, _] = way(row);
            [x, y, z]
        });
        let normals = normals.collect();
        let tangents = self.rows(corners).map(way).collect();
        let uvs = self.rows(corners).map(|[a, b, c, d]: [u8; 4]| {
            [[a, b], [c, d]].map(|v| f32::from(i16::from_le_bytes(v)) * span)
        });
        let uvs = uvs.collect();
        // Most of them are dark, so the file has their square roots.
        let colors = self.rows(corners).map(|[r, g, b, _]: [u8; 4]| {
            let [r, g, b] = [r, g, b].map(|v| (f32::from(v) / 255.0).powi(2) * BRIGHT);
            [r, g, b, 1.0]
        });
        let colors = colors.collect();
        let indices = self.rows(indices).map(|v| u32::from(u16::from_le_bytes(v)));
        let mesh = MeshData {
            positions,
            normals,
            uvs,
            colors,
            indices: indices.collect(),
            ..Default::default()
        };
        Some(Batch {
            name,
            mesh,
            tangents,
            rise,
        })
    }

    fn solid(&mut self) -> Solid {
        let corners = self.word();
        let [low, high, rise] = self.floats();
        Solid {
            ring: (0..corners).map(|_| self.floats()).collect(),
            low,
            high,
            rise,
        }
    }

    pub fn hall(&mut self, meshes: bool) -> Hall {
        let house = self.name(24);
        let [x, z] = self.floats();
        let [batches, solids, lamps, flues] = std::array::from_fn(|_| self.word());
        Hall {
            house,
            place: vec2(x, z),
            batches: (0..batches).filter_map(|_| self.batch(meshes)).collect(),
            solids: (0..solids).map(|_| self.solid()).collect(),
            lamps: (0..lamps)
                .map(|_| {
                    let [x, y, z, reach, strong] = self.floats();
                    let at = vec3(x, y, z);
                    Lamp { at, reach, strong }
                })
                .collect(),
            flues: (0..flues).map(|_| Vec3::from(self.floats::<3>())).collect(),
        }
    }
}

/// A direction and a hand, from -127 to 127.
fn way(b: [u8; 4]) -> [f32; 4] {
    let [x, y, z, hand] = b.map(|b| f32::from(i8::from_le_bytes([b])));
    let way: Vec4 = vec3(x, y, z).normalize_or(Vec3::Y).extend(hand.signum());
    way.to_array()
}

/// The six halls, and what is within the lofts over two of them.
fn read(meshes: bool) -> [Vec<Hall>; 2] {
    let mut rest = Rest::of(FILE, MAGIC, PATH);
    let both = [(), ()].map(|()| {
        let count = rest.word();
        (0..count).map(|_| rest.hall(meshes)).collect()
    });
    rest.end(PATH);
    both
}

/// The six halls from the Wickmarket on, with their meshes or without.
pub(super) fn halls(meshes: bool) -> Vec<Hall> {
    let [halls, _] = read(meshes);
    halls
}

/// What stands and hangs within the tenter loft, over the fifth hall and the sixth. Their walls,
/// their floors and the way up are with the halls.
pub(super) fn lofts(meshes: bool) -> Vec<Hall> {
    let [_, lofts] = read(meshes);
    lofts
}
