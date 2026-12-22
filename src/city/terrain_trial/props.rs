//! What hangs on a house goes up with it, and what stands by its door leans with the
//! street.
use super::View;
use crate::city::MeshData;
use bevy::math::Vec2;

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

/// How the street falls under a group by a door, along the wall and out from it. A terrace
/// wall can stand in the place of the group, and there it has no answer.
pub(in crate::city) fn slope(
    ground: &dyn Fn(Vec2) -> f32,
    at: Vec2,
    along: Vec2,
    out: Vec2,
) -> Option<Vec2> {
    /// Half a group along the wall, and as far out as it goes without meeting the house.
    const REACH_M: [f32; 2] = [0.5, 0.4];
    /// No street is so steep that it falls this much on the way.
    const STEP_M: f32 = 0.25;
    let here = ground(at);
    let fall = |way: Vec2, reach: f32| {
        let [back, on] = [-reach, reach].map(|far| ground(at + way * far));
        let whole = (on - here).abs().max((here - back).abs()) < STEP_M;
        whole.then_some(way * ((on - back) / (2.0 * reach)))
    };
    Some(fall(along, REACH_M[0])? + fall(out, REACH_M[1])?)
}

/// A group is drawn level, at the height of its middle. Lean all of it with the street.
pub(in crate::city) fn lean(batch: &mut MeshData, start: usize, at: Vec2, slope: Vec2) {
    for p in &mut batch.positions[start..] {
        p[1] += slope.dot(Vec2::new(p[0], p[2]) - at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{add_firewood, add_sack_pair};
    use bevy::math::Vec3;

    const AT: Vec2 = Vec2::new(12.0, -7.0);
    const ALONG: Vec2 = Vec2::new(0.8, 0.6);
    const OUT: Vec2 = Vec2::new(0.6, -0.8);

    /// The highest and the lowest place where the underside of a sack or of a lowest log
    /// is over the ground.
    fn over(grade: Vec2, hill: bool) -> [f32; 2] {
        let ground = |p: Vec2| 14.0 + grade.dot(p - AT);
        let slope = slope(&ground, AT, ALONG, OUT).unwrap();
        let base = Vec3::new(AT.x, ground(AT), AT.y);
        let [mut sacks, mut logs] = [MeshData::default(), MeshData::default()];
        add_sack_pair(&mut sacks, base, ALONG, OUT, hill);
        add_firewood(&mut logs, base, ALONG, OUT, hill);
        let mut range = [f32::MIN, f32::MAX];
        // Two sacks, and six logs of which two lie on the ground.
        for (batch, pieces) in [(&mut sacks, 2), (&mut logs, 6)] {
            let one = batch.positions.len() / pieces;
            let mut under = Vec::new();
            for piece in 0..2 {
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
            let [high, low] = over(grade.into(), true);
            assert!(high <= 0.0 && low > -0.04, "{grade:?} {high} {low}");
        }
        // Control: the sacks of the level city hang 19 cm over it.
        assert!(over(Vec2::ZERO, false)[0] > 0.15);
    }

    #[test]
    fn nothing_is_put_where_a_terrace_wall_stands() {
        let wall = |way: Vec2| move |p: Vec2| if way.dot(p - AT) > 0.2 { 2.0 } else { 0.0 };
        assert!(slope(&wall(ALONG), AT, ALONG, OUT).is_none());
        assert!(slope(&wall(-OUT), AT, ALONG, OUT).is_none());
        let steep = |p: Vec2| 0.3 * ALONG.dot(p);
        let found = slope(&steep, AT, ALONG, OUT).unwrap();
        assert!(found.distance(ALONG * 0.3) < 0.001, "{found}");
    }
}
