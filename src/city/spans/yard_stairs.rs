//! External timber stairs up to first-floor balconies.

use super::{Ground, Lift, footing};
use crate::city::{
    CityMaterials, MeshData, add_face_member, add_oriented_box, add_rotated_box_collider_at,
    building_tint,
    plan::{self, CityPlan, Site},
    point_in_polygon, segment_distance_squared, spawn_batch, stable_hash,
};
use crate::controller::CollisionWorld;
use bevy::prelude::*;
use std::collections::HashMap;

/// The first floor, where the landing hangs.
const LANDING_Y: f32 = 3.15;
/// The steepest a flight climbs, and the length of its treads where the wall
/// has room for them.
pub(super) const RISE: f32 = 0.27;
const TREAD: f32 = 0.36;
/// The middle of the top tread, on a wall that needs no more room than the
/// level city's eleven treads take.
const TOP: f32 = 4.26;
const LEVEL_TREADS: usize = 11;
const RUN_ALONG: f32 = 6.4;
/// Half a tread along the wall, and half its thickness.
const BOARD: Vec2 = Vec2::new(0.19, 0.032);
/// Half the height of a stringer, across its slope.
pub(super) const STRINGER: f32 = 0.10;
/// The posts of the landing, along the wall and out from it.
pub(super) const POSTS: [f32; 2] = [4.72, 6.27];
pub(super) const POSTS_OUT: f32 = 1.46;

/// One straight flight up along a wall, laid down from the landing until it
/// meets the ground. Heights are over the house's own zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Flight {
    pub treads: usize,
    /// Tread to tread along the wall.
    pub run: f32,
    /// How much farther along the wall the landing hangs than in the level city.
    pub shift: f32,
}

impl Flight {
    /// `ground` answers for a distance along the wall. `room` is how far the
    /// landing may move. Where that is too little, the treads get shorter.
    pub fn fit(ground: impl Fn(f32) -> f32, room: f32) -> Self {
        let mut treads = 1;
        loop {
            let flight = Self::of(treads, room);
            let (along, y) = flight.tread(treads - 1);
            if y - ground(along) <= RISE || treads == 2 * LEVEL_TREADS {
                return flight;
            }
            treads += 1;
        }
    }

    fn of(treads: usize, room: f32) -> Self {
        let more = treads.saturating_sub(LEVEL_TREADS) as f32 * TREAD;
        let shift = more.min(room);
        let run = if more > room {
            ((LEVEL_TREADS - 1) as f32 * TREAD + room) / (treads - 1) as f32
        } else {
            TREAD
        };
        Self { treads, run, shift }
    }

    /// The middle and the height of a tread, counted down from the landing.
    pub fn tread(&self, down: usize) -> (f32, f32) {
        (
            TOP + self.shift - self.run * down as f32,
            LANDING_Y - RISE * (down + 1) as f32,
        )
    }

    /// The ends of the middle line of both stringers, and how far the treads lie over it.
    /// It follows the treads, just low enough to hide each of them from below.
    pub fn stringers(&self) -> ([Vec2; 2], f32) {
        let (low, y) = self.tread(self.treads - 1);
        let ends = [low - 0.26, 4.6 + self.shift];
        let slope = RISE / self.run;
        let under = BOARD.x * slope + BOARD.y - STRINGER * slope.hypot(1.0) + 0.01;
        let line = |along: f32| Vec2::new(along, y + (along - low) * slope - under);
        (ends.map(line), under)
    }

    /// Where the posts of the handrail stand along the wall: one at each end of it, and the
    /// others at most 1.2 m apart.
    pub fn rail_posts(&self) -> impl Iterator<Item = f32> {
        let [low, high] = self.stringers().0.map(|end| end.x);
        let (first, last) = (low + 0.10, high - 0.10);
        let gaps = ((last - first) / 1.2).ceil();
        (0..=gaps as usize).map(move |post| first + (last - first) * post as f32 / gaps)
    }

    /// How far a tread comes out below stringers between these two ends at the most.
    #[cfg(test)]
    pub fn sticks_out(&self, [low, high]: [Vec2; 2]) -> f32 {
        let slope = (high.y - low.y) / (high.x - low.x);
        let below = |down: usize| {
            let (along, y) = self.tread(down);
            let middle = low.y + (along + BOARD.x - low.x) * slope;
            middle - STRINGER * slope.hypot(1.0) - (y - BOARD.y)
        };
        (0..self.treads).map(below).fold(f32::MIN, f32::max)
    }
}

/// A stair the plan has a yard for: a straight flight against one wall.
pub(super) struct YardStair<'a> {
    pub building: &'a plan::Building,
    corner: Vec2,
    direction: Vec2,
    normal: Vec2,
    /// How far along the wall the landing may move from its usual place.
    pub room: f32,
}

/// The left edge of `the_bellstand_001.png`, on a hash-picked tenth of the
/// taller ordinary houses, and only where the flight provably stands in a
/// yard: clear of every other footprint, every road, every fixture, the
/// squares and the curtain wall.
pub(super) fn plan_yard_stairs<'a>(
    plan: &'a CityPlan,
    door_edges: &HashMap<String, usize>,
) -> Vec<YardStair<'a>> {
    let bounds: Vec<(Vec2, Vec2)> = plan
        .buildings
        .iter()
        .map(|building| {
            let mut min = Vec2::splat(f32::INFINITY);
            let mut max = Vec2::splat(f32::NEG_INFINITY);
            for point in &building.polygon {
                min = min.min(Vec2::from_array(*point));
                max = max.max(Vec2::from_array(*point));
            }
            (min, max)
        })
        .collect();
    let squares: Vec<&Site> = plan
        .sites
        .iter()
        .filter(|site| site.kind == "square")
        .collect();

    let clear = |probe: Vec2, skip: usize| {
        plan.buildings.iter().enumerate().all(|(index, building)| {
            index == skip
                || probe.x < bounds[index].0.x
                || probe.y < bounds[index].0.y
                || probe.x > bounds[index].1.x
                || probe.y > bounds[index].1.y
                || !point_in_polygon(probe, &building.polygon)
        }) && plan.roads.iter().all(|road| {
            let margin = road.width_m * 0.5 + 0.8;
            road.points.windows(2).all(|pair| {
                segment_distance_squared(
                    probe,
                    Vec2::from_array(pair[0]),
                    Vec2::from_array(pair[1]),
                ) > margin * margin
            })
        }) && plan.fixtures.iter().all(|fixture| {
            let angle = fixture.angle_deg.to_radians();
            let delta = probe - Vec2::from_array(fixture.position);
            let local_x = delta.x * angle.cos() - delta.y * angle.sin();
            let local_z = delta.x * angle.sin() + delta.y * angle.cos();
            local_x.abs() > fixture.size[0] * 0.5 + 0.8
                || local_z.abs() > fixture.size[1] * 0.5 + 0.8
        }) && !squares
            .iter()
            .any(|square| point_in_polygon(probe, &square.polygon))
            && point_in_polygon(probe, &plan.wall_polygon_xz)
            && plan
                .wall_polygon_xz
                .windows(2)
                .chain(std::iter::once(
                    &[
                        *plan.wall_polygon_xz.last().unwrap(),
                        plan.wall_polygon_xz[0],
                    ][..],
                ))
                .all(|pair| {
                    segment_distance_squared(
                        probe,
                        Vec2::from_array(pair[0]),
                        Vec2::from_array(pair[1]),
                    ) > 3.2 * 3.2
                })
    };

    let mut stairs = Vec::new();
    for (building_index, building) in plan.buildings.iter().enumerate() {
        let hash = stable_hash(&building.id).rotate_left(3);
        if building.named || building.levels < 2 || !hash.is_multiple_of(10) {
            continue;
        }
        let door_edge = door_edges.get(&building.id).copied();
        let orientation = plan::signed_area(&building.polygon).signum();
        let edge_count = building.polygon.len();
        for edge_offset in 0..edge_count {
            let edge_index = (edge_offset + hash as usize) % edge_count;
            if door_edge == Some(edge_index) {
                continue;
            }
            let a2 = Vec2::from_array(building.polygon[edge_index]);
            let b2 = Vec2::from_array(building.polygon[(edge_index + 1) % edge_count]);
            let edge = b2 - a2;
            let length = edge.length();
            if length < RUN_ALONG + 0.6 {
                continue;
            }
            let direction = edge / length;
            let mut normal2 = Vec2::new(edge.y, -edge.x).normalize();
            if orientation < 0.0 {
                normal2 = -normal2;
            }
            let probes_clear = [0.6_f32, 2.4, 4.2, 6.2]
                .into_iter()
                .flat_map(|along| [0.6_f32, 1.7].map(|out| (along, out)))
                .all(|(along, out)| clear(a2 + direction * along + normal2 * out, building_index));
            if !probes_clear {
                continue;
            }

            // On falling ground the flight needs more treads than usual, and
            // the landing moves on along the wall if the yard goes that far.
            let spare = (length - RUN_ALONG - 0.6).min(5.0 * TREAD);
            let reaches = [0.5_f32, 1.0]
                .into_iter()
                .flat_map(|part| [0.6_f32, 1.7].map(|out| (6.2 + spare * part, out)))
                .all(|(along, out)| clear(a2 + direction * along + normal2 * out, building_index));
            stairs.push(YardStair {
                building,
                corner: a2,
                direction,
                normal: normal2,
                room: if reaches { spare } else { 0.0 },
            });
            break;
        }
    }
    stairs
}

impl YardStair<'_> {
    pub fn at(&self, along: f32, out: f32) -> Vec2 {
        self.corner + self.direction * along + self.normal * out
    }

    pub fn flight(&self, ground: Ground, lift: f32) -> Flight {
        Flight::fit(|along| ground(self.at(along, 0.8)) - lift, self.room)
    }

    /// Where the two posts stand that carry the landing. A terrace wall can run under its
    /// edge. They then stand farther in, where the street is whole around both.
    pub fn posts(&self, ground: Ground, shift: f32) -> [Vec2; 2] {
        /// Half a wall and half a post, with room for a hand.
        const CLEAR_M: f32 = 0.40;
        const STEP_M: f32 = 0.4;
        let feet = |out: f32| POSTS.map(|along| self.at(along + shift, out));
        let ways = [self.direction, -self.direction, self.normal, -self.normal];
        let whole = |foot: Vec2| {
            let here = ground(foot);
            let step = |way: Vec2| (ground(foot + way * CLEAR_M) - here).abs();
            ways.into_iter().all(|way| step(way) < STEP_M)
        };
        let farther_in = [POSTS_OUT, 1.26, 1.06].map(feet);
        let free = farther_in
            .into_iter()
            .find(|feet| feet.iter().all(|&foot| whole(foot)));
        free.unwrap_or(feet(POSTS_OUT))
    }
}

/// Raise every yard stair. The flight itself is scenery (the baked navigation
/// predates it, like the props); only the landing high above the walk band
/// gets a collider, so a flying player can put down on it. The landing hangs
/// on its house, and the flight and the posts reach the ground below it.
#[allow(clippy::too_many_arguments)]
pub(in crate::city) fn build_yard_stairs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    plan: &CityPlan,
    door_edges: &HashMap<String, usize>,
    collision_world: &mut CollisionWorld,
    ground: Ground,
    lift: Lift,
) {
    let mut timber = MeshData::default();
    let stairs = plan_yard_stairs(plan, door_edges);
    for stair in &stairs {
        add_yard_stair(
            &mut timber,
            collision_world,
            stair,
            ground,
            lift(&stair.building.id),
        );
    }
    spawn_batch(
        commands,
        meshes,
        &materials.timber,
        timber,
        "Yard stairs and balconies",
    );
    info!("raised {} yard stairs", stairs.len());
}

/// Stringers, treads and a handrail up to a railed landing at first-floor
/// height, with a dark upper door behind it.
fn add_yard_stair(
    timber: &mut MeshData,
    collision_world: &mut CollisionWorld,
    stair: &YardStair,
    ground: Ground,
    lift: f32,
) {
    let YardStair {
        corner: a2,
        direction,
        normal: normal2,
        ..
    } = *stair;
    let at = |along: f32, out: f32| stair.at(along, out);
    let tint = building_tint(stair.building);
    let flight = stair.flight(ground, lift);
    let shift = flight.shift;
    let landing_y = lift + LANDING_Y;
    timber.set_brush(tint);

    // Stringers on both flanks of the flight.
    let (ends, under) = flight.stringers();
    let [low, high] = ends.map(|end| Vec2::new(end.x, lift + end.y));
    for out in [0.38, 1.22] {
        add_face_member(
            timber,
            a2 + normal2 * out,
            direction,
            normal2,
            low,
            high,
            STRINGER,
            0.10,
            true,
        );
    }
    // Where the first step comes out high, a sill carries the stringers.
    let sill = at(low.x + 0.12, 0.8);
    let sill_half = Vec2::new(0.14, 0.54);
    let sill_foot = footing(ground, sill, direction, sill_half);
    if low.y - 0.15 > ground(sill) {
        let half = (low.y - sill_foot) * 0.5;
        add_oriented_box(
            timber,
            Vec3::new(sill.x, sill_foot + half, sill.y),
            Vec3::new(sill_half.x, half, sill_half.y),
            direction,
        );
    }
    // Treads.
    for down in 0..flight.treads {
        let (along, rise) = flight.tread(down);
        let center = at(along, 0.8);
        add_oriented_box(
            timber,
            Vec3::new(center.x, lift + rise, center.y),
            Vec3::new(BOARD.x, BOARD.y, 0.44),
            direction,
        );
    }
    // Handrail and balusters on the open side.
    add_face_member(
        timber,
        a2 + normal2 * 1.26,
        direction,
        normal2,
        low + Vec2::Y * (0.95 + under),
        high + Vec2::Y * (0.95 + under),
        0.045,
        0.05,
        true,
    );
    for along in flight.rail_posts() {
        let height = under + low.y + (along - low.x) / (high.x - low.x) * (high.y - low.y);
        let foot = at(along, 1.24);
        add_oriented_box(
            timber,
            Vec3::new(foot.x, height + 0.48, foot.y),
            Vec3::new(0.038, 0.48, 0.038),
            direction,
        );
    }

    // The landing: platform, two full-height posts, rails, and the door it
    // serves.
    let platform = at(5.5 + shift, 0.85);
    add_oriented_box(
        timber,
        Vec3::new(platform.x, landing_y, platform.y),
        Vec3::new(0.92, 0.055, 0.72),
        direction,
    );
    for foot in stair.posts(ground, shift) {
        let bottom = footing(ground, foot, direction, Vec2::splat(0.07));
        let half = (lift + 4.1 - bottom) * 0.5;
        add_oriented_box(
            timber,
            Vec3::new(foot.x, bottom + half, foot.y),
            Vec3::new(0.07, half, 0.07),
            direction,
        );
    }
    // Outer rail along the balcony edge, and the closed far end.
    let rail_y = landing_y + 0.92;
    add_face_member(
        timber,
        a2 + normal2 * 1.5,
        direction,
        normal2,
        Vec2::new(4.72 + shift, rail_y),
        Vec2::new(6.27 + shift, rail_y),
        0.045,
        0.05,
        true,
    );
    add_face_member(
        timber,
        at(6.34 + shift, 0.0),
        normal2,
        direction,
        Vec2::new(0.15, rail_y),
        Vec2::new(1.45, rail_y),
        0.045,
        0.05,
        true,
    );
    // The dark upper door the stair exists for.
    let door = at(5.5 + shift, 0.05);
    timber.set_brush([tint[0] * 0.30, tint[1] * 0.28, tint[2] * 0.26]);
    add_oriented_box(
        timber,
        Vec3::new(door.x, landing_y + 1.08, door.y),
        Vec3::new(0.52, 1.02, 0.05),
        direction,
    );
    timber.reset_brush();

    // Only the landing carries collision — it floats far above the walk band,
    // so the baked navigation below stays honest.
    add_rotated_box_collider_at(
        collision_world,
        Vec3::new(platform.x, landing_y, platform.y),
        Vec3::new(1.84, 0.11, 1.44),
        (-direction.y).atan2(direction.x),
    );
}
