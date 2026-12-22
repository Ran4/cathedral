//! The colliders of the old city, built once and handed out as copies.
use super::*;
use std::sync::OnceLock;

pub(super) fn original() -> CollisionWorld {
    static BASE: OnceLock<CollisionWorld> = OnceLock::new();
    let base = BASE.get_or_init(crate::city::built_collision_world);
    let world = CollisionWorld {
        boxes: base.boxes.clone(),
        convex_prisms: base
            .convex_prisms
            .iter()
            .map(|p| SolidConvexPrism {
                min_y: p.min_y,
                max_y: p.max_y,
                planes: p.planes.clone(),
                footprint: p.footprint.clone(),
            })
            .collect(),
    };
    assert_eq!(
        world
            .solid_footprints_in_band(WALK_BAND_LO, WALK_BAND_HI)
            .len(),
        1848
    );
    world
}
