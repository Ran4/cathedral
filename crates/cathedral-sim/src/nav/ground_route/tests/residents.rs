use super::*;
use crate::{
    ActorId, WALK_SPEED_MPS,
    round::procession,
    world::{GAIT_CADENCE, lane_fraction},
};

// A distance oracle for an unimpeded leg. Query the actual step and its last
// short stride. Subdividing the mesh must never add a waypoint or a tick.
fn ticks(scene: &Survey<'_>, points: &[Vec3], pace: f64) -> (usize, f64) {
    let stride = pace * 0.05;
    let mut at = marked(scene, points[0]);
    let mut ticks = 0;
    let mut metres = 0.;
    for &goal in &points[1..] {
        let start = at;
        let target = marked(scene, goal);
        let length = start.distance_xz(&target);
        let count = ((length / stride).ceil() as usize).max(1);
        for tick in 1..=count {
            let intended = if tick == count {
                goal
            } else {
                // Deliberately pass the old walk height as advisory Y.
                let v = xz(start.at).lerp(xz(goal), tick as f64 * stride / length);
                Vec3::new(v.x, WALK_Y, v.y)
            };
            let to = Position {
                at: intended,
                support: ROAD,
            };
            let moved = scene.check(travel(at, to, Travel::Street)).unwrap();
            assert_eq!(moved, marked(scene, intended));
            let step = at.distance_xz(&moved);
            assert!(step <= stride + 1e-10);
            metres += step;
            ticks += 1;
            at = moved;
        }
        assert_eq!(at, target);
    }
    (ticks, metres * GAIT_CADENCE)
}

#[test]
fn gate_28_through_29_30_to_31_both_ways_and_the_same_two_door_targets() {
    let nav = nav();
    let a = nav.door("omb_f0082").unwrap();
    let b = nav.door("omb_f0087").unwrap();
    assert_eq!((a.node, a.edge, b.node, b.edge), (1032, 2, 1046, 2));
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = terrain_mesh(terrain, [-359., -207.], [-105., -80.], 1., &[]);
        let view = delivery(&mesh);
        let scene = survey(&view);
        let raw = match profile {
            Profile::A => [0.8, 0.81198626, 2.7999902, 5.3],
            Profile::B => [0.8, 0.8192432, 4.04998384, 8.1],
            Profile::Flat => [0.; 4],
        };
        for (i, node) in [28, 29, 30, 31].into_iter().enumerate() {
            near(terrain.sample(nav.node_xz(node)).unwrap()[0], raw[i], 1e-6);
            let actual = city_node(&scene, node);
            near(actual.at.y, raw[i] + WALK_Y, 0.02);
        }
        for (start, end, middle) in [(28, 31, [29, 30]), (31, 28, [30, 29])] {
            let route = nav.route_nodes(start, end).unwrap();
            assert_eq!(route.nodes.len(), 38);
            let order: Vec<_> = route
                .nodes
                .iter()
                .copied()
                .filter(|n| middle.contains(n))
                .collect();
            assert_eq!(order, middle);
            near(route.length_m, 140.176682113, 1e-6);
            let (time, gait) = ticks(&scene, &route.points, WALK_SPEED_MPS);
            assert_eq!(time, 1354);
            near(gait, route.length_m * GAIT_CADENCE, 1e-8);
            for factor in [-0.7, 0.4, 0.7] {
                let lane = nav.offset_route(&route, factor);
                assert_eq!(lane.last(), route.points.last());
                for pair in lane.windows(2) {
                    let step = travel(
                        marked(&scene, pair[0]),
                        marked(&scene, pair[1]),
                        Travel::Street,
                    );
                    assert_eq!(scene.check(step), Ok(step.to));
                }
            }
        }
        for (from, to, distance) in [(29, 1032, 18.683214392), (30, 1046, 12.816005618)] {
            for (p, q) in [(from, to), (to, from)] {
                let way = nav.route_nodes(p, q).unwrap();
                near(way.length_m, distance, 1e-6);
                near(
                    ticks(&scene, &way.points, WALK_SPEED_MPS).1,
                    distance * GAIT_CADENCE,
                    1e-7,
                );
                assert_eq!(way.points.last(), Some(&nav.node_point(q)));
            }
        }
    }
}

#[test]
fn tam_rud_actual_offices_lane_targets_and_the_return_home() {
    let nav = nav();
    let rounds: serde_json::Value = serde_json::from_str(ROUNDS).unwrap();
    let homes: serde_json::Value = serde_json::from_str(HOMES).unwrap();
    let tam = ActorId::from_raw("et7rd");
    let fraction = lane_fraction(&tam);
    let home = &homes["homes"][tam.as_str()];
    assert_eq!(home["building"], "omb_f0455");
    let home = home["door_node"].as_u64().unwrap() as usize;
    assert_eq!(home, 2418);
    let orders = rounds["routes"][tam.as_str()]["legs"].as_array().unwrap();
    let times = ["kindling", "dayspring", "high_wick", "waning", "lamplight"];
    let targets = [482, 540, 539, 482, home];
    let lengths = [
        642.602748815,
        1169.517653831,
        564.750339945,
        1000.013144846,
        642.602748815,
    ];
    let mut start = home;
    let mut plans = Vec::new();
    assert_eq!(orders.len(), targets.len());
    for (i, order) in orders.iter().enumerate() {
        assert_eq!(order["from"], times[i]);
        let target = match order["at"].as_str().unwrap() {
            "home" => home,
            name => nav.place(name).unwrap().node,
        };
        assert_eq!(target, targets[i]);
        let route = nav.route_nodes(start, target).unwrap();
        near(route.length_m, lengths[i], 1e-6);
        if i == 1 || i == 3 {
            let mut ids = [482, 31, 30, 29, 445];
            if i == 3 {
                ids.reverse();
            }
            let corridor: Vec<_> = route
                .nodes
                .iter()
                .copied()
                .filter(|k| ids.contains(k))
                .collect();
            assert_eq!(corridor, ids);
        }
        let lane = nav.offset_route(&route, fraction);
        assert_eq!(lane.last(), Some(&nav.node_point(target)));
        assert!(lane.iter().zip(&route.points).any(|(a, b)| a != b));
        plans.push((route, lane));
        start = target;
    }
    assert_eq!(start, home);
    // Compare planned legs separately from unimpeded movement. A change of
    // office can pre-empt a trip. A saved path is not a record of footsteps.
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = terrain_mesh(terrain, [-365., 355.], [-470., 350.], 12., &[]);
        let view = delivery(&mesh);
        let scene = survey(&view);
        for (route, lane) in &plans {
            let mut current = city_node(&scene, route.nodes[0]);
            for &waypoint in &lane[1..] {
                let target = marked(&scene, waypoint);
                let walk = travel(current, target, Travel::Street);
                current = scene.check(walk).unwrap();
                assert_eq!(current, target);
            }
            assert_eq!(current, city_node(&scene, *route.nodes.last().unwrap()));
        }
    }
}

#[test]
fn the_4576_side_lane_and_bertrans_offset_are_sampled_where_they_land() {
    let nav = nav();
    let route = nav.route_nodes(482, 445).unwrap();
    let back = nav.route_nodes(445, 482).unwrap();
    assert_eq!(route.nodes.len(), 61);
    let at = route.nodes.iter().position(|&id| id == 4576).unwrap();
    let centre = route.points[at];
    let right = nav.offset_route(&route, 0.4)[at];
    near(right.x, -337.335, 1e-8);
    near(right.z, centre.z, 1e-8);
    let out = nav.node_point(4591);
    let end = nav.node_point(4590);
    let d = (end - out).normalize().cross(Vec3::Y);
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = terrain_mesh(terrain, [-341., -208.], [-100., -5.], 2., &[]);
        let view = delivery(&mesh);
        let scene = survey(&view);
        for trip in [&route, &back] {
            let (time, gait) = ticks(&scene, &trip.points, WALK_SPEED_MPS);
            assert_eq!(time, 2220);
            near(gait, 230.64813397 * GAIT_CADENCE, 1e-7);
        }
        let offset = marked(&scene, right);
        let expected = match profile {
            Profile::A => -0.04268,
            Profile::B => -0.08388,
            Profile::Flat => 0.,
        };
        let raw = |p: Vec3| terrain.sample(xz(p).to_array()).unwrap()[0];
        near(raw(right) - raw(centre), expected, 2e-5);
        near(offset.at.y - marked(&scene, centre).at.y, expected, 0.008);

        // Only the measured absolute lateral displacement is a fixture.
        // Check both sides. A reload preserves the sub-leg point, not just
        // the next graph node. This does not read or manufacture a save.
        for side in [-1.681, 1.681] {
            let a = marked(&scene, out + d * side);
            let b = marked(&scene, end + d * side);
            let mid = marked(&scene, out.lerp(end, 0.47) + d * side);
            near(
                mid.distance_xz(&marked(&scene, out.lerp(end, 0.47))),
                1.681,
                1e-10,
            );
            assert_eq!(scene.check(travel(a, mid, Travel::Street)), Ok(mid));
            let rebound = scene.pose(mid.support, xz(mid.at).to_array()).unwrap();
            assert_eq!(rebound, mid);
            let step = travel(rebound, b, Travel::Street);
            let next = travel(a, b, Travel::Street);
            assert_eq!(scene.check(step), scene.check(next));
            assert_eq!(scene.check(step), Ok(b));
            let grade = (b.at.y - a.at.y) / a.distance_xz(&b);
            let estimated = match profile {
                Profile::A => -0.065,
                Profile::B => -0.1059,
                Profile::Flat => 0.,
            };
            near(grade, estimated, 0.005);
        }
    }
}

#[test]
fn all_eleven_procession_marks_keep_exact_intent_pace_and_turnaround() {
    use procession::{BEARERS, PILGRIM, QUEUE, WAIT, WATCH, doors, pace, square};
    let nav = nav();
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = terrain_mesh(terrain, [-5., 6.], [27., 135.], 1., &[]);
        let view = delivery(&mesh);
        let scene = survey(&view);
        let mut marks = vec![WATCH, WAIT, QUEUE];
        for (i, name) in BEARERS.iter().enumerate() {
            let actor = ActorId::from_raw(*name);
            let line = [square(i), doors(i)];
            marks.extend(line);
            for (p, q, speed) in [
                (square(i), doors(i), Some(1.4)),
                (doors(i), square(i), None),
            ] {
                let from = marked(&scene, p);
                let goal = marked(&scene, q);
                let approach = scene.local(from, goal, LocalPathBudget::VISIT).unwrap();
                near(approach.route.length_m, 21.65, 1e-10);
                assert_eq!(approach.poses.last(), Some(&goal));
                let walk = approach.route.into_movement(0.375);
                assert_eq!(walk.path.last(), Some(&q));
                assert_eq!(walk.gait_phase, 0.375);
                assert_eq!(pace(&actor, &walk), speed);
                let (time, _) = ticks(&scene, &[p, q], speed.unwrap_or(WALK_SPEED_MPS));
                assert_eq!(time, if speed.is_some() { 310 } else { 207 });
                if speed.is_some() && profile != Profile::Flat {
                    let mut changed = walk;
                    *changed.path.last_mut().unwrap() = goal.at;
                    assert_eq!(pace(&actor, &changed), None);
                }
            }
        }
        assert_eq!(marks.len(), 11);
        for mark in marks {
            let goal = marked(&scene, mark);
            let rest = scene.check(travel(goal, goal, Travel::Local)).unwrap();
            assert_eq!(rest, goal);
            for offset in [0.079, 0.081] {
                let p = marked(&scene, mark + Vec3::X * offset);
                assert!(same_layer(&p, &goal));
                assert_eq!(p.distance_xz(&goal) <= 0.08, offset < 0.08);
            }
        }
        let pilgrim = ActorId::from_raw(PILGRIM);
        let queue = marked(&scene, QUEUE);
        let wait = marked(&scene, WAIT);
        let local = scene.local(queue, wait, LocalPathBudget::VISIT).unwrap();
        assert_eq!(pace(&pilgrim, &local.route.into_movement(0.)), Some(1.4));
        let start = city_node(&scene, 467);
        let mid = marked(&scene, nav.node_point(467).lerp(QUEUE, 0.5));
        let gap = mid.at.y - 0.5 * (start.at.y + queue.at.y);
        if profile == Profile::Flat {
            near(gap, 0., 1e-10);
        } else {
            assert!(gap > 0.1);
        }
        assert_eq!(scene.check(travel(start, mid, Travel::Local)), Ok(mid));
        assert_eq!(scene.check(travel(mid, queue, Travel::Local)), Ok(queue));
        let runner = Vec3::new(0.125, WALK_Y, 30.);
        let (door, route) = nav.street_connector(runner).unwrap();
        assert_eq!(door, 466);
        assert!(route.length_m > LocalPathBudget::VISIT.max_distance_m);
        let goal = city_node(&scene, door);
        assert_eq!(
            scene.check(travel(marked(&scene, runner), goal, Travel::Local)),
            Ok(goal)
        );
    }
}

#[test]
fn lowmarket_bends_pause_side_lanes_and_the_real_tallage_turn() {
    // Measured bend marks from the Stone Gate road, in plan order. These
    // are point and walker checks. Wheel, drawbar and load envelopes are
    // separate host checks and cannot be inferred from a walker's box.
    let gate = nav().node_xz(20);
    let stand = [-214., 68.];
    let out = [
        gate,
        [232., 99.5],
        [215., 113.],
        [103., 111.],
        [74., 99.5],
        [66., 105.],
        [-183., 98.5],
        [-199., 95.5],
        [-212., 83.],
        stand,
    ];
    let mut back = vec![
        stand,
        [-212.625, 68.25],
        [-211., 67.5],
        [-209.25, 67.75],
        [-207.75, 69.],
        [-207.375, 70.75],
        [-207.75, 72.5],
        [-209., 74.625],
    ];
    back.extend(out[..out.len() - 1].iter().rev().copied());
    let tallage = nav().place("The Tallage").unwrap().node;
    assert_eq!(tallage, 479);
    for profile in PROFILES {
        let terrain = Terrain::new(profile).unwrap();
        let mesh = terrain_mesh(terrain, [-218., 351.], [63., 118.], 3., &[]);
        let view = delivery(&mesh);
        let scene = survey(&view);
        let point = |p| scene.pose(ROAD, p).unwrap();
        assert_ne!(stand, nav().node_xz(tallage));
        assert!(point(stand).distance_xz(&city_node(&scene, tallage)) < 6.);
        for (marks, expected) in [(&out[..], 587.89104823), (&back[..], 594.60684408)] {
            let mut distance = 0.;
            for pair in marks.windows(2) {
                let (p, q) = (point(pair[0]), point(pair[1]));
                let report = scene.inspect(travel(p, q, Travel::Street)).unwrap();
                assert_eq!(report.pose, q);
                distance += p.distance_xz(&q);
            }
            near(distance, expected, 1e-6);
        }
        for i in [2, 5] {
            let (a, b) = (DVec2::from_array(out[i]), DVec2::from_array(out[i + 1]));
            let right = (b - a).normalize().perp();
            for side in [0., 0.96, -1.14] {
                let at = |t| point((a.lerp(b, t) + side * right).to_array());
                let (start, mid, end) = (at(0.), at(0.5), at(1.));
                let gap = mid.at.y - 0.5 * (start.at.y + end.at.y);
                if profile == Profile::Flat {
                    near(gap, 0., 1e-10);
                } else if i == 5 {
                    assert!(gap > 4.);
                }
                for (p, q) in [(start, end), (end, start)] {
                    let report = scene.inspect(travel(p, q, Travel::Street)).unwrap();
                    assert!(report.crossings.len() > 20);
                    assert_eq!(scene.check(travel(p, mid, Travel::Street)), Ok(mid));
                    assert_eq!(scene.check(travel(mid, q, Travel::Street)), Ok(q));
                }
            }
        }
        let fixed = [block(61, [-52., -2., 99.], [-51.995, 25., 105.])];
        let stopped = Survey {
            fixed: &fixed,
            ..scene
        };
        let long = travel(point(out[5]), point(out[6]), Travel::Street);
        assert!(matches!(
            stopped.check(long),
            Err(Block::Obstacle { solid: 61, .. })
        ));
    }
}
