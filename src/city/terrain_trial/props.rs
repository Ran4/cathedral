//! What hangs on a house goes up with it. What stands by its door leans with the street
//! and keeps clear of the terrace walls.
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
    if cfg!(test) && count > 0 {
        eprintln!("M2_SIGN id={id} edge={edge} vertices={count} y={y}");
    }
}

/// How the street falls under a group by a door, along the wall and out from it. It is
/// taken as level the way that it steps.
pub(in crate::city) fn slope(
    ground: &dyn Fn(Vec2) -> f32,
    at: Vec2,
    along: Vec2,
    out: Vec2,
) -> Vec2 {
    /// Half a group along the wall, and as far out as it goes without meeting the house.
    const REACH_M: [f32; 2] = [0.5, 0.4];
    /// No street is so steep that it falls this much on the way.
    const STEP_M: f32 = 0.25;
    let here = ground(at);
    let fall = |way: Vec2, reach: f32| {
        let [back, on] = [-reach, reach].map(|far| ground(at + way * far));
        if (on - here).abs().max((here - back).abs()) < STEP_M {
            way * ((on - back) / (2.0 * reach))
        } else {
            Vec2::ZERO
        }
    };
    fall(along, REACH_M[0]) + fall(out, REACH_M[1])
}

/// A group is drawn level, at the height of its middle. Lean all of it with the street.
pub(in crate::city) fn lean(batch: &mut MeshData, start: usize, at: Vec2, slope: Vec2) {
    for p in &mut batch.positions[start..] {
        p[1] += slope.dot(Vec2::new(p[0], p[2]) - at);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{add_firewood, add_sack_pair};
    use bevy::math::Vec3;

    const AT: Vec2 = Vec2::new(12.0, -7.0);
    const ALONG: Vec2 = Vec2::new(0.8, 0.6);
    const OUT: Vec2 = Vec2::new(0.6, -0.8);

    /// The highest and the lowest place where the underside of a sack or of a lowest billet
    /// is over the ground, for goods set down this much too high.
    fn over(grade: Vec2, high: f32) -> [f32; 2] {
        let ground = |p: Vec2| 14.0 + grade.dot(p - AT);
        let slope = slope(&ground, AT, ALONG, OUT);
        let base = Vec3::new(AT.x, ground(AT) + high, AT.y);
        let [mut sacks, mut logs] = [MeshData::default(), MeshData::default()];
        add_sack_pair(&mut sacks, base, ALONG, OUT);
        add_firewood(&mut logs, base, ALONG, OUT);
        let mut range = [f32::MIN, f32::MAX];
        // Two sacks, and a stack whose lowest billets lie on the ground.
        for (batch, pieces) in [(&mut sacks, 2), (&mut logs, 1)] {
            let one = batch.positions.len() / pieces;
            let mut under = Vec::new();
            for piece in 0..pieces {
                let all = piece * one..(piece + 1) * one;
                let y = |i: usize| batch.positions[i][1];
                let low = all.clone().map(y).fold(f32::MAX, f32::min);
                under.extend(all.filter(|&i| y(i) < low + 0.01));
            }
            lean(batch, 0, AT, slope);
            for i in under {
                let [x, y, z] = batch.positions[i];
                let gap = y - ground(Vec2::new(x, z));
                range = [range[0].max(gap), range[1].min(gap)];
            }
        }
        range
    }

    #[test]
    fn sacks_and_firewood_by_a_door_rest_on_a_sloping_street() {
        for grade in [[0.0, 0.0], [0.2, 0.0], [-0.12, 0.16], [0.0, -0.2]] {
            let [high, low] = over(grade.into(), 0.0);
            assert!(high <= 0.0 && low > -0.04, "{grade:?} {high} {low}");
        }
        // Control: the sacks of the level city used to hang 19 cm over it.
        assert!(over(Vec2::ZERO, 0.19)[0] > 0.15);
    }

    #[test]
    fn a_group_beside_a_step_leans_with_its_own_side_alone() {
        let wall = |p: Vec2| if ALONG.dot(p - AT) > 0.2 { 2.0 } else { 0.0 };
        let steep = |p: Vec2| wall(p) + 0.1 * OUT.dot(p);
        let found = slope(&steep, AT, ALONG, OUT);
        assert!(found.distance(OUT * 0.1) < 0.001, "{found}");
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
}
