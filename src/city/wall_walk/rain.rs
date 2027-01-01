//! What one has over one's head up there, and where the rain ends: on the walk, on the boards over it in the corner, and on
//! the towers. Everything here is as in the level city, and `weather/cover.rs` lifts it with the wall.

use super::*;
use crate::weather::CoverMaterial;
use std::sync::LazyLock;

/// From the middle of a tower to the corners of its plan, and to those of its room. Both stand on a corner to the wall.
const REACH_M: f32 = 8.485;
const ROOM_M: f32 = 6.22;
/// The stone of a tower goes so high over the line of the wall, and its roof stands on that.
const TOWER_M: f32 = WALL_HEIGHT + 5.7;
/// The ridge of a porch over its floor.
const PORCH_HIGH_M: f32 = 3.0;
/// The roof in the corner: on which side, how far from both towers it ends, half as broad as it is, and its ridge over the walk
/// and how much lower its eaves are. `roofed` in `scripts/wall/wall_traits.py` has these.
const ROOFED: u32 = 2;
const ENDS_M: f32 = 5.0;
const HALF_M: f32 = 2.7;
const RIDGE_M: f32 = 3.78;
const FALLS_M: f32 = 1.85;

/// What is over a place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Over {
    /// Where a drop ends.
    pub y: f32,
    pub material: CoverMaterial,
    /// Whether one is dry under it.
    pub dry: bool,
}

struct Side {
    side: u32,
    from: Vec2,
    way: Vec2,
    long: f32,
}

struct Top {
    sides: Vec<Side>,
    towers: Vec<Vec2>,
}

static TOP: LazyLock<Top> = LazyLock::new(|| {
    let masonry = wall_stone::masonry(&super::super::plan::load(), None);
    let mut sides: Vec<Side> = Vec::new();
    for bay in bays(&masonry) {
        match sides.last_mut() {
            Some(last) if last.side == bay.side => last.long += bay.long,
            _ => sides.push(Side { side: bay.side, from: bay.from, way: bay.way, long: bay.long }),
        }
    }
    let rooms = parts(false).into_iter().filter(|part| matches!(part.of, Of::Room(_)));
    Top { sides, towers: rooms.map(|part| part.hall.place).collect() }
});

/// Most of the city is nowhere near it.
fn near(x: f32, z: f32) -> bool {
    (20.0..365.0).contains(&x) && (-485.0..100.0).contains(&z) && (x > 318.0 || z < -446.0) && !wall_stone::old()
}

fn round(at: Vec2, tower: Vec2) -> f32 {
    let far = (at - tower).abs();
    far.x + far.y
}

/// How far along a side of the wall a place is, and how far from its line.
fn on_a_side(at: Vec2) -> Option<(&'static Side, f32, f32)> {
    let mut sides = TOP.sides.iter().map(|side| {
        let far = at - side.from;
        (side, far.dot(side.way), far.dot(side.way.perp()).abs())
    });
    sides.find(|(side, u, v)| *v < BROAD_M.max(HALF_M) && (0.0..side.long).contains(u))
}

/// Whether this is before a door of a tower, in its porch.
fn in_a_porch(at: Vec2) -> bool {
    on_a_side(at).is_some_and(|(_, _, v)| v < PORCH_M) && TOP.towers.iter().any(|&tower| at.distance(tower) < FRONT_M)
}

pub(crate) fn over(x: f32, z: f32) -> Option<Over> {
    if !near(x, z) {
        return None;
    }
    let at = Vec2::new(x, z);
    if TOP.towers.iter().any(|&tower| round(at, tower) < REACH_M) {
        return Some(Over { y: TOWER_M, material: CoverMaterial::Tile, dry: true });
    }
    if in_a_porch(at) {
        return Some(Over { y: DECK_M + PORCH_HIGH_M, material: CoverMaterial::Stone, dry: true });
    }
    let (side, u, v) = on_a_side(at)?;
    if side.side == ROOFED && v < HALF_M && (ENDS_M..side.long - ENDS_M).contains(&u) {
        let y = DECK_M + RIDGE_M - FALLS_M * v / HALF_M;
        return Some(Over { y, material: CoverMaterial::Timber, dry: true });
    }
    (v < BROAD_M).then_some(Over { y: DECK_M, material: CoverMaterial::Stone, dry: false })
}

/// Whether one is within a tower there, or in the passage to one of its doors. The light comes in by narrow windows.
pub(crate) fn within(level: Vec3) -> bool {
    let at = level.xz();
    (DECK_M - 0.5..DECK_M + 3.2).contains(&level.y)
        && near(at.x, at.y)
        && (TOP.towers.iter().any(|&tower| round(at, tower) < ROOM_M) || in_a_porch(at))
}

/// Whether one stands up on the wall, where nothing keeps the wind off.
pub(crate) fn in_the_wind(level: Vec3) -> bool {
    (DECK_M - 0.5..DECK_M + 3.0).contains(&level.y)
        && near(level.x, level.z)
        && on_a_side(level.xz()).is_some()
        && !within(level)
}
