//! The wagons of the road parties against all that stands in the streets. Their runs lie in the
//! simulation (`round/cart_road.rs`). It knows the streets as they were baked, and nothing of
//! what a place has set in them since, or outside `build_city`.

use super::{
    built_collision_world, built_terraces, plan,
    terrain_trial::{self, View},
    treadwheel::Crane,
};
use crate::controller::{CollisionWorld, WALK_BAND_HI};
use bevy::{math::vec2, prelude::*};
use cathedral_sim::{
    NavData, Vec3 as DVec3, WALK_Y,
    round::{wagon_days, wagon_drive},
};

/// As much is left free on every side.
const ROOM_M: f64 = 0.05;
/// A wheel goes over what is lower.
const KERB_M: f32 = 0.2;
/// So many plans are looked at together first: six metres of the way.
const STRETCH: usize = 90;

/// The plan of something fixed, its foot and its top.
type Solid = (Vec<Vec2>, f32, f32);

fn bounds(plan: &[Vec2]) -> Rect {
    let min = plan.iter().copied().fold(Vec2::INFINITY, Vec2::min);
    let max = plan.iter().copied().fold(Vec2::NEG_INFINITY, Vec2::max);
    Rect { min, max }
}

fn near(a: Rect, b: Rect) -> bool {
    a.min.cmplt(b.max).all() && b.min.cmplt(a.max).all()
}

/// Do two convex plans share more than an edge? They do unless a side of one parts them.
fn meet(a: &[Vec2], b: &[Vec2]) -> bool {
    let parted = |by: &[Vec2]| {
        let mut sides = by.iter().zip(by.iter().cycle().skip(1));
        sides.any(|(&from, &to)| {
            let out = (to - from).perp();
            let reach = |plan: &[Vec2]| {
                let along = plan.iter().map(|corner| corner.dot(out));
                along.fold([f32::MAX, f32::MIN], |[low, high], at| {
                    [low.min(at), high.max(at)]
                })
            };
            let ([a_low, a_high], [b_low, b_high]) = (reach(a), reach(b));
            from != to && (a_high <= b_low || b_high <= a_low)
        })
    };
    !parted(a) && !parted(b)
}

fn drive(walk: &[DVec3]) -> Vec<[Vec2; 4]> {
    let plan = |plan: [DVec3; 4]| plan.map(|p| vec2(p.x as f32, p.z as f32));
    wagon_drive(walk, ROOM_M).into_iter().map(plan).collect()
}

/// What a wagon goes into on a walk, with the horse and those who lead it, and where.
fn met(solids: &[Solid], ground: &dyn Fn(Vec2) -> f32, walk: &[DVec3]) -> Vec<String> {
    let plans = drive(walk);
    let stretches: Vec<_> = plans
        .chunks(STRETCH)
        .map(|plans| (bounds(plans.as_flattened()), plans))
        .collect();
    let hit = |(plan, foot, top): &Solid| {
        let own = bounds(plan);
        let mut close = stretches
            .iter()
            .filter(|(all, _)| near(*all, own))
            .flat_map(|(_, plans)| *plans);
        let at = close.find(|part| {
            meet(*part, plan) && {
                // On a slope the end that is higher up comes to it as well.
                let street = part.iter().map(|&at| ground(at)).fold(f32::MIN, f32::max);
                *top > street + KERB_M && *foot < street + WALK_BAND_HI
            }
        })?;
        let [low, high] = [own.min, own.max];
        Some(format!(
            "{low:.1} to {high:.1}, from {foot:.2} to {top:.2} m, by {:.1}",
            at[0]
        ))
    };
    solids.iter().filter_map(hit).collect()
}

/// On none of its days does a wagon go into anything between the gate and home again. A place
/// that sets something in its way has to move it, or the run in `round/cart_road.rs`. Whatever
/// is drawn and has no solid must be named here, as the crane in Coswald's Yard is.
#[test]
fn the_wagons_go_through_nothing_that_stands_in_the_streets() {
    let mut terraces = built_terraces();
    terraces.update();
    let climbs = terraces.world().resource::<CollisionWorld>().solids();
    let view = terraces.world().resource::<View>();
    let level = built_collision_world().solids();
    let cities: [(_, _, _, &dyn Fn(Vec2) -> f32); 2] = [
        ("level", terrain_trial::navigation(), level, &|_| 0.0),
        ("terraced", NavData::terraced().unwrap(), climbs, &|at| {
            view.ground(at)
        }),
    ];
    let mut fixtures = plan::load().fixtures.into_iter();
    let crane = fixtures.find(|fixture| fixture.id == "coswald_crane");
    let crane = crane.expect("the crane of the masons");
    let [x, z] = crane.position;
    let crane = Crane::new(Vec3::new(x, 0.0, z), crane.angle_deg.to_radians()).plans();
    for (city, nav, mut solids, ground) in cities {
        solids.extend(crane.map(|plan| {
            let street = ground(plan[0]);
            (plan.to_vec(), street, street + 3.0)
        }));
        let days = wagon_days(&nav).expect("both gates and every stand");
        for (day, walk) in days.iter().enumerate() {
            let metres: f64 = walk.windows(2).map(|leg| leg[0].distance(leg[1])).sum();
            println!(
                "WAGON_WAYS {city} day={day} metres={metres:.0} solids={}",
                solids.len()
            );
            assert!(metres > 600.0, "{city}, day {day}: {metres} m");
            let hit = met(&solids, ground, walk);
            assert!(hit.is_empty(), "{city}, day {day}: {hit:#?}");

            // Control: a stone by a wheel, halfway. One as low as a kerb is driven over.
            let plans = drive(walk);
            let wheel = plans[plans.len() / 6 * 3 + 2][0];
            let street = ground(wheel);
            for (high, stops) in [(0.6, 1), (0.05, 0)] {
                let stone = [[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]];
                let stone = stone.map(|corner| wheel + Vec2::from(corner)).to_vec();
                solids.push((stone, street - 0.5, street + high));
                let hit = met(&solids, ground, walk);
                assert_eq!(hit.len(), stops, "{city}, day {day}, {high} m: {hit:#?}");
                solids.pop();
            }
        }
        // Controls: where Lantern Road drove to the Tallage while Coswald's Yard was empty, and
        // through the wheel of the crane.
        let yard = [(232.0, 99.5), (215.0, 113.0), (103.0, 111.0)];
        let wheel = [(254.0, 97.5), (230.0, 97.5)];
        for (way, least) in [(&yard[..], 6), (&wheel[..], 1)] {
            let way = way.iter().map(|&(x, z)| DVec3::new(x, WALK_Y, z));
            let hit = met(&solids, ground, &way.collect::<Vec<_>>());
            println!("WAGON_WAYS {city} control: {} of {least}", hit.len());
            assert!(hit.len() >= least, "{city}: {hit:#?}");
        }
    }
}
