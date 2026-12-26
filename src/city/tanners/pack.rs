//! Reads `assets/places/tanners.bin`, which `scripts/tanners/write.py` writes.

use crate::city::drapers::pack::{Hall, Rest};
use bevy::math::{Vec2, Vec3, vec2, vec3};

static FILE: &[u8] = include_bytes!("../../../assets/places/tanners.bin");
const MAGIC: &[u8] = b"TANNERS1";
const PATH: &str = "assets/places/tanners.bin";

pub(super) struct House {
    /// How high its floor is in the city that climbs.
    pub floor: f32,
    /// How far off it stands in the level city.
    pub level: Vec2,
    pub form: Hall,
}

impl House {
    /// The place that everything of it counts from.
    pub fn stands(&self, climbs: bool) -> Vec3 {
        let (by, floor) = if climbs {
            (Vec2::ZERO, self.floor)
        } else {
            (self.level, 0.0)
        };
        let at = self.form.place + by;
        vec3(at.x, floor, at.y)
    }
}

/// The houses with their meshes or without.
pub(super) fn houses(meshes: bool) -> Vec<House> {
    let mut rest = Rest::of(FILE, MAGIC, PATH);
    let houses = (0..rest.word()).map(|_| {
        let [floor, x, z] = rest.floats();
        House {
            floor,
            level: vec2(x, z),
            form: rest.hall(meshes),
        }
    });
    let houses = houses.collect();
    rest.end(PATH);
    houses
}
