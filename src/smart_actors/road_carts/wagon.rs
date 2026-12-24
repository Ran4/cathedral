//! The wagon itself: the bed with its sides, a wheel, the bar and the shafts before it, and the load.
//! `scripts/animals/wagon.py` makes them, and `build_animals.py --wagon` says how they are packed.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

static PACK: &[u8] = include_bytes!("../../../assets/figures/wagon.bin");
const MAGIC: &[u8] = b"WAGON001";
/// Bytes to a corner.
const CORNER: usize = 18;
/// The grey of the picture that they share with what people carry (`thing_paint.py`). The colour of
/// each corner is laid over it.
const NEUTRAL: u8 = 182;

/// In the order of `PARTS` in wagon.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    /// With the axles, in the frame of the wagon, as the load is.
    Bed,
    /// About its hub, rolling along Z.
    Wheel,
    /// One metre long about its middle.
    Bar,
    /// In the frame of the horse, and joined to its harness.
    Shafts,
    GrainLeft,
    GrainRight,
    Wool,
    Cloth,
}

impl Part {
    pub const ALL: [Self; 8] = [
        Self::Bed,
        Self::Wheel,
        Self::Bar,
        Self::Shafts,
        Self::GrainLeft,
        Self::GrainRight,
        Self::Wool,
        Self::Cloth,
    ];

    /// Its corners, and three numbers for each triangle.
    fn read(self) -> (std::slice::ChunksExact<'static, u8>, Vec<u16>) {
        assert!(PACK.starts_with(MAGIC), "wagon.bin is not checked out");
        let word = |at: usize| u32::from_le_bytes(PACK[at..at + 4].try_into().unwrap()) as usize;
        let at = word(MAGIC.len() + 4 * self as usize);
        let [corners, triangles] = [at, at + 4].map(word);
        let first = at + 8;
        let last = first + corners * CORNER;
        let numbers = PACK[last..last + triangles * 6].chunks_exact(2);
        (
            PACK[first..last].chunks_exact(CORNER),
            numbers.map(|b| u16::from_le_bytes([b[0], b[1]])).collect(),
        )
    }

    pub fn mesh(self) -> Mesh {
        let (corners, triangles) = self.read();
        let part = |b: &[u8], k: usize| f32::from(i16::from_le_bytes([b[k], b[k + 1]]));
        let grey = Color::srgb_u8(NEUTRAL, NEUTRAL, NEUTRAL).to_linear().red;
        let (mut places, mut normals) = (Vec::new(), Vec::new());
        let (mut picture, mut colours) = (Vec::new(), Vec::new());
        for b in corners {
            places.push([0, 2, 4].map(|k| part(b, k) / 1e4));
            let up = Vec3::from([6, 7, 8].map(|k| f32::from(b[k] as i8)));
            normals.push(up.normalize_or(Vec3::Y).to_array());
            picture.push([10, 12].map(|k| part(b, k) / 4096.0));
            let c = Color::srgb_u8(b[14], b[15], b[16]).to_linear();
            colours.push([c.red / grey, c.green / grey, c.blue / grey, 1.0]);
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, picture)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
            .with_inserted_indices(Indices::U16(triangles))
    }
}

#[cfg(test)]
mod tests {
    use super::super::team::{RADIUS, TRACK};
    use super::*;
    use std::f32::consts::TAU;

    fn points(part: Part) -> (Vec<Vec3>, Vec<u16>) {
        let (corners, triangles) = part.read();
        let half = |b: &[u8], k: usize| f32::from(i16::from_le_bytes([b[k], b[k + 1]])) / 1e4;
        let points = corners.map(|b| Vec3::from([0, 2, 4].map(|k| half(b, k))));
        (points.collect(), triangles)
    }

    #[test]
    fn road_cart_wheel_has_timber_from_hub_to_rim_and_a_matching_rolling_radius() {
        let (points, triangles) = points(Part::Wheel);
        let radius = points.iter().map(|p| p.y.hypot(p.z)).fold(0., f32::max);
        assert!((radius - RADIUS).abs() < 0.0001, "{radius}");
        // Count directions with a triangle spanning the gap. A tyre and
        // hub alone can rotate correctly without any visible motion.
        let mut spokes = [false; 12];
        for face in triangles.chunks_exact(3) {
            let face = [face[0], face[1], face[2]].map(|i| points[usize::from(i)]);
            if face.iter().any(|p| p.length() < 0.12)
                && let Some(p) = face.iter().find(|p| p.length() > 0.42)
            {
                let sector = (p.y.atan2(p.z) * 12. / TAU).round() as i32;
                spokes[sector.rem_euclid(12) as usize] = true;
            }
        }
        assert!(spokes.into_iter().all(|present| present));
    }

    /// People go round it by the measures in the simulation (`PARTS` in wagon.rs there): half its
    /// length is 1.6 m, and half its breadth 1.2 m, over which the hubs have always stood 3 cm.
    #[test]
    fn the_wagon_and_its_load_keep_within_the_measures_that_people_go_by() {
        for part in Part::ALL {
            let (points, triangles) = points(part);
            assert!(triangles.iter().all(|&k| usize::from(k) < points.len()), "{part:?}");
            assert!(!triangles.is_empty(), "{part:?}");
            if matches!(part, Part::Wheel | Part::Bar | Part::Shafts) {
                continue;
            }
            for p in points {
                assert!(p.x.abs() < 1.24 && p.z.abs() < 1.6, "{part:?} {p}");
                assert!(p.y > 0.3 && p.y < 1.6, "{part:?} {p}");
                // Clear of the wheels, but for the axles that they turn on.
                let hub = Vec2::new(RADIUS, p.z.signum());
                let in_wheel = Vec2::new(p.y, p.z).distance(hub) < RADIUS + 0.02;
                let on_axle = Vec2::new(p.y, p.z).distance(hub) < 0.10;
                assert!(!in_wheel || on_axle || p.x.abs() < TRACK - 0.03, "{part:?} {p}");
            }
        }
    }
}
