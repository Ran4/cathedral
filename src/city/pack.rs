//! The files of `assets/places` that `scripts/tally` writes: the meshes of a place by their
//! material, and the solids that stop a body there.

use super::MeshData;
use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::vec3,
    prelude::*,
};

#[cfg(test)]
mod tests;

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

/// What the houses along a street carry out over it (`fronts.rs`).
pub(super) struct Fronts {
    /// Where on the map the meshes count from.
    pub middle: Vec2,
    /// From wall to wall, and how far from the middle of the street the carts go.
    #[cfg_attr(not(test), expect(dead_code, reason = "the rules of the street"))]
    pub width: f32,
    #[cfg_attr(not(test), expect(dead_code, reason = "the rules of the street"))]
    pub carts: f32,
    /// How far from the middle of a stretch its simple form takes over, or 0 if there is none.
    pub change: f32,
    pub fronts: Vec<Front>,
}

/// What a piece of the fronts is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// The storeys of a house, which both cities have.
    House,
    /// What stands on the ground before it.
    Ground,
    /// A bridge or a beam from house to house.
    Crossing,
    /// The walls of a covered way that the city has over the street (`spans/galleries.rs`).
    Way,
    /// What a workshop has put out on the street, a wall of its own that a house has on a lane, or
    /// the house of a hoist that stands on the wall of a terrace.
    Stand,
}

/// A piece of that. It counts from the middle of its street and the floor of its house.
pub(super) struct Front {
    /// The house in the plan, and the number of the wall that the piece stands before.
    pub house: &'static str,
    pub edge: usize,
    pub kind: Kind,
    /// The house at the other end of what goes over the street.
    pub other: &'static str,
    /// The stretch of the street that it is on.
    pub stretch: usize,
    /// The cities that have the piece, a bit for each.
    pub cities: u32,
    /// The middle of the wall on the map, and which way is out over the street.
    pub middle: Vec2,
    pub out: Vec2,
    /// What it covers of the wall: from and to along it, and from and to over the floor.
    pub covered: Vec<[f32; 4]>,
    /// Its windows: the middle along the wall, the foot, the breadth, the height, how far out they
    /// are, and how deep a room can be behind them. Where that is less than nothing it is no window
    /// but an open workshop, and the wall has a hole there.
    pub panes: Vec<[f32; 6]>,
    /// Its roofs: from and to along the wall and where the ridge is, from and to out from it, how
    /// high the ridge is, and how the roof falls beside it.
    pub tents: Vec<[f32; 7]>,
    /// Its storeys: from and to along the wall, from and to over the floor, and how far out.
    pub storeys: Vec<[f32; 5]>,
    pub batches: Vec<Batch>,
    /// The same piece as one sees it from far away.
    pub simple: Vec<Batch>,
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

    fn skip_batch(&mut self) {
        self.name(8);
        let [corners, indices] = std::array::from_fn(|_| self.word());
        // The place, the normal, the tangent, the place in the picture and the colour.
        self.bytes(corners * (12 + 4 + 4 + 8 + 4) + indices * 4);
    }

    fn batch(&mut self) -> Batch {
        let name = self.name(8);
        let [corners, indices] = std::array::from_fn(|_| self.word());
        let positions: Vec<[f32; 3]> = self.floats(corners);
        let normals = self.quads(corners, |b| {
            let [x, y, z, _] = way(b);
            [x, y, z]
        });
        let tangents = self.quads(corners, way);
        let uvs = self.floats(corners);
        let colors = self.quads(corners, |b| b.map(|b| f32::from(b) * (BRIGHT / 255.0)));
        let mut indices: Vec<u32> = (0..indices).map(|_| self.word() as u32).collect();
        if name == "cloth" {
            fold_alike(&positions, &mut indices);
        }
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

/// A cloth is two sheets, one for each side, with 12 mm between them at the most. Each is made of
/// pieces with four corners that are not quite flat, and `Kit.face` begins at the other end of a
/// piece when it turns the other way. So the one sheet was folded from corner to corner where the
/// other was not, they went through each other, and from below there were white patches in an
/// awning where the upper one came through with the sun on it. Now each piece is folded along the
/// one of its two diagonals that lies farther up, or to one side if it hangs, in both sheets.
fn fold_alike(positions: &[[f32; 3]], indices: &mut [u32]) {
    const UP: Vec3 = vec3(0.3, 1.0, 0.7);
    let at = |corner: u32| Vec3::from_array(positions[corner as usize]);
    let mut from = 0;
    while from < indices.len() {
        // The triangles of a piece all begin in its first corner, and each goes on from the last.
        let first = indices[from];
        let mut to = from + 3;
        while to < indices.len() && indices[to] == first && indices[to + 1] == indices[to - 1] {
            to += 3;
        }
        let piece = &mut indices[from..to];
        from = to;
        if let &mut [a, b, c, _, _, d] = piece
            && (at(a) + at(c) - at(b) - at(d)).dot(UP) < 0.0
        {
            piece.copy_from_slice(&[b, c, d, b, d, a]);
        }
    }
}

/// Read the fronts of a street.
pub(super) fn fronts(bytes: &'static [u8], name: &str) -> Fronts {
    read_fronts(bytes, name, |rest| Some(rest.batch()))
}

/// The same without their meshes.
pub(super) fn pieces(bytes: &'static [u8], name: &str) -> Fronts {
    read_fronts(bytes, name, |rest| {
        rest.skip_batch();
        None
    })
}

fn read_fronts(bytes: &'static [u8], name: &str, batch: fn(&mut Rest) -> Option<Batch>) -> Fronts {
    const MAGIC: &[u8] = b"FRONTS04";
    let mut rest = Rest(bytes);
    let first = rest.bytes(MAGIC.len());
    assert_eq!(first, MAGIC, "the fronts of {name}: git lfs pull?");
    let [x, z, width, carts, change] = rest.floats(1)[0];
    let count = rest.word();
    let fronts = (0..count).map(|_| {
        let [house, other] = [rest.name(16), rest.name(16)];
        let [edge, stretch, cities, kind] = std::array::from_fn(|_| rest.word());
        let [batches, simple] = std::array::from_fn(|_| rest.word());
        let [covered, panes, tents, storeys] = std::array::from_fn(|_| rest.word());
        let [mx, mz, ox, oz] = rest.floats(1)[0];
        Front {
            house,
            edge,
            kind: match kind {
                0 => Kind::House,
                1 => Kind::Ground,
                2 => Kind::Crossing,
                3 => Kind::Way,
                4 => Kind::Stand,
                other => panic!("a piece of {name} is of kind {other}"),
            },
            other,
            stretch,
            cities: cities as u32,
            middle: Vec2::new(mx, mz),
            out: Vec2::new(ox, oz),
            covered: rest.floats(covered),
            panes: rest.floats(panes),
            tents: rest.floats(tents),
            storeys: rest.floats(storeys),
            batches: (0..batches).filter_map(|_| batch(&mut rest)).collect(),
            simple: (0..simple).filter_map(|_| batch(&mut rest)).collect(),
        }
    });
    let fronts = fronts.collect();
    assert!(rest.0.is_empty(), "the fronts of {name} are too long");
    Fronts {
        middle: Vec2::new(x, z),
        width,
        carts,
        change,
        fronts,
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
