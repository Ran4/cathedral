//! What hangs on a house goes up with it, and what stands beside its door keeps
//! clear of the terrace walls.
use super::{Profile, View};
use crate::city::MeshData;
use bevy::prelude::*;
use cathedral_sim::terrain::walls;

/// Half a wall and half a heap of goods.
const CLEAR_M: f32 = 0.9;

pub(in crate::city) fn move_sign(
    view: &View,
    id: &str,
    edge: usize,
    start: [usize; 4],
    batches: [&mut MeshData; 4],
) {
    let y = view.town_lift(id);
    let mut count = 0;
    for (batch, first) in batches.into_iter().zip(start) {
        count += batch.positions.len() - first;
        super::parcels::shift(batch, first, y);
    }
    if count > 0 {
        eprintln!("M2_SIGN id={id} edge={edge} vertices={count} y={y}");
    }
}

/// Does a terrace wall of this city leave no room for goods here?
pub(in crate::city) fn in_a_wall(view: &View, at: Vec2) -> bool {
    view.profile == Profile::City && near_a_wall(at)
}

fn near_a_wall(at: Vec2) -> bool {
    let mut ways = walls().iter().flat_map(|wall| wall.windows(2));
    ways.any(|way| {
        let [a, b] = [way[0], way[1]].map(|p| Vec2::from_array(p.map(|v| v as f32)));
        let share = (at - a).dot(b - a) / (b - a).length_squared();
        at.distance(a.lerp(b, share.clamp(0., 1.))) < CLEAR_M
    })
}

#[test]
fn goods_beside_a_door_keep_clear_of_every_terrace_wall() {
    for wall in walls() {
        let [a, b] = [wall[0], wall[1]].map(|p| Vec2::from_array(p.map(|v| v as f32)));
        assert!(near_a_wall(a) && near_a_wall(a.midpoint(b)));
    }
    // On the floor of the church, and far out in the fields.
    assert!(!near_a_wall(Vec2::ZERO) && !near_a_wall(Vec2::new(0., 380.)));
}
