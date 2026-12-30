//! What stands beside the doors: barrels, crates, sacks and firewood. The player walks through
//! it, for it is in no `CollisionWorld`, but the people of the city go round it. So the bakes of
//! the streets read where each thing stands in `assets/world/door_props.json`, and tell in the
//! streets which of them leave no room to get by, or take the last place where the people of a house
//! can stand (`scripts/door_props.py`). Those are not put out. A few boards stand by the wall in the
//! alleys that would be empty then.
use super::{MeshData, add_oriented_box, bell_square::grain};
use bevy::math::{Vec2, Vec3};

/// Three or more things in a row leave no room to get by here, and nothing else stands near.
const BARE: [&str; 4] = ["omb_f0276", "omb_f0296", "omb_f0054", "omb_f0015"];
/// Each board: how far along the wall from the middle, its breadth and its height.
const BOARDS: [[f32; 3]; 4] = [
    [-0.27, 0.19, 1.04],
    [-0.08, 0.15, 0.86],
    [0.10, 0.20, 1.12],
    [0.36, 0.13, 0.71],
];
/// The outer side of a board is so far from the wall. Nobody comes nearer to it than 35 cm with the
/// middle of the body, so these take no room, and the streets need not know of them.
const OUT_M: f32 = 0.09;
const THICK_M: f32 = 0.03;
/// Oak that has stood out in the rain, as on the stalls of the markets.
const GREYED: [f32; 3] = [0.85, 1.0, 1.17];

/// One of them.
pub(super) struct DoorProp {
    /// The middle of it, or of the place where it would stand.
    pub(super) at: Vec2,
    /// The house, which of its things it is, and a plus for the second barrel of two.
    #[cfg(test)]
    name: String,
    /// Its corners in plan. None if it is not drawn.
    #[cfg(test)]
    ring: Option<[Vec2; 4]>,
}

impl DoorProp {
    #[cfg_attr(not(test), allow(unused_variables))]
    pub(super) fn new(name: &str, at: Vec2) -> Self {
        Self {
            at,
            #[cfg(test)]
            name: name.to_owned(),
            #[cfg(test)]
            ring: None,
        }
    }
}

/// Stand some boards against the wall where the first thing by a door was not put out. `foot` is on
/// the ground at the wall.
pub(super) fn stand_boards(wood: &mut MeshData, house: &str, foot: Vec3, along: Vec2, out: Vec2) {
    if !BARE.contains(&house) {
        return;
    }
    for (k, [aside, broad, high]) in BOARDS.into_iter().enumerate() {
        let from_wall = OUT_M - THICK_M * (0.5 + (k % 2) as f32);
        let at = along * aside + out * from_wall;
        let shade = 0.9 + 0.07 * (k % 3) as f32;
        wood.set_brush(GREYED.map(|part| part * shade));
        let first = wood.positions.len();
        add_oriented_box(
            wood,
            foot + Vec3::new(at.x, high * 0.5, at.y),
            Vec3::new(broad, high, THICK_M) * 0.5,
            along,
        );
        grain(wood, first..wood.positions.len(), Vec3::Y);
    }
    wood.reset_brush();
}

#[cfg(test)]
pub(super) mod tests;
