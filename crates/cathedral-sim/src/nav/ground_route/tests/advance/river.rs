//! Exact plan anchors and deliberately extruded XZ witnesses. Fixture ids
//! and extents here do not assign collision behaviour to visual props.
use super::*;

pub(super) const N1040: Xz = [-323.375, -98.625];
pub(super) const N1041: Xz = [-322.875, -98.375];
pub(super) const N8353: Xz = [-320.25, -98.];
pub(super) const DOOR: Xz = [-317.625, -97.625];
pub(super) const N4580: Xz = [-321.275, -96.825];
pub(super) const SHORT: Xz = [-323.180908203125, -98.38819885253906];
pub(super) const P: Xz = [-323.2421875, -98.5];
pub(super) const K: Xz = [-323.16796875, -98.390625];
pub(super) const D1: Xz = [-318.625, -97.75];
pub(super) const D2: Xz = [-318.5, -97.75];
pub(super) const U: Xz = [-321.28395204854894, -96.86584372150456];

pub(super) fn house() -> Solid {
    Solid::prism(854, &footprints()[854], -20., 50.).unwrap()
}

pub(super) fn stone() -> Solid {
    Solid::prism(
        10320,
        &[
            [-318.2926025390625, -98.12261962890625],
            [-318.2659912109375, -98.60188293457031],
            [-316.8182373046875, -98.52145385742188],
            [-316.8448486328125, -98.04219055175781],
        ],
        -20.,
        50.,
    )
    .unwrap()
}

pub(super) fn wood_site() -> Solid {
    // All four corners of the proposed mounting area at s -2.43, d +0.45.
    Solid::prism(
        10321,
        &[
            [-315.72491455078125, -97.559326171875],
            [-315.691650390625, -98.15840148925781],
            [-314.5733947753906, -98.09627532958984],
            [-314.6066589355469, -97.49720001220703],
        ],
        -20.,
        50.,
    )
    .unwrap()
}

fn both_ways(scene: &Survey<'_>, points: &[Xz], length: f64) {
    for way in [points.to_vec(), points.iter().rev().copied().collect()] {
        let start = scene.pose(ROAD, way[0]).unwrap();
        let goal = scene.pose(ROAD, *way.last().unwrap()).unwrap();
        let legs: Vec<_> = way
            .windows(2)
            .map(|p| {
                travel(
                    scene.pose(ROAD, p[0]).unwrap(),
                    scene.pose(ROAD, p[1]).unwrap(),
                    Travel::Street,
                )
            })
            .collect();
        let done = scene.advance(start, goal, &legs, 10.).unwrap();
        assert_eq!(done.pose, goal);
        assert!(done.reached);
        assert_eq!(done.passed_knots, way.len() - 2);
        near(done.walked_m, length, 1e-8);
        near(done.unused_m, 10. - length, 1e-8);
        assert_eq!(done.remaining_m, 0.);
        // Restart on the last piece, just beyond the final internal turn.
        let last = *legs.last().unwrap();
        let budget = done.walked_m - 0.05;
        let s = scene.advance(start, goal, &legs, budget).unwrap();
        assert!(!s.reached);
        assert_eq!(s.passed_knots, done.passed_knots);
        let at = xz(s.pose.at).to_array();
        let y = scene.surface.point_on(ROAD, at).unwrap().world_y;
        assert_eq!(s.pose.at.y, y + WALK_Y);
        near(s.remaining_m, 0.05, 1e-10);
        let rest = [Journey {
            from: s.pose,
            ..last
        }];
        let resumed = scene.advance(s.pose, goal, &rest, 0.10).unwrap();
        assert_eq!(resumed.pose, goal);
        near(s.walked_m + resumed.walked_m, length, 1e-8);
    }
}

#[test]
fn short_corner_1040_1041_and_both_alternatives_preserve_each_endpoint() {
    assert_eq!(nav().node_xz(1040), N1040);
    assert_eq!(nav().node_xz(1041), N1041);
    let walls = [house()];
    for profile in PROFILES {
        let mesh = terrain_mesh(
            Terrain::new(profile).unwrap(),
            [-326., -320.],
            [-101., -96.],
            1.,
            &[],
        );
        let view = delivery(&mesh);
        let scene = Survey {
            fixed: &walls,
            ..survey(&view)
        };
        for (u, v, entry) in [(1040, 1041, 0.246980969), (1041, 1040, 0.028257944)] {
            let from = city_node(&scene, u);
            let to = city_node(&scene, v);
            let straight = [travel(from, to, Travel::Street)];
            let Err(StepBlock::Stopped {
                progress,
                reason: Block::Obstacle { solid: 854, at, .. },
            }) = scene.advance(from, to, &straight, 1.)
            else {
                panic!("missed 854 on {u} to {v}")
            };
            assert_eq!(progress.pose, from);
            assert_eq!(progress.walked_m, 0.);
            near(xz(at).distance(xz(from.at)), entry, 1e-7);
        }
        both_ways(&scene, &[N1040, SHORT, N1041], 0.612373166);
        both_ways(&scene, &[N1040, P, K, N1041], 0.607948866);
        both_ways(&scene, &[N1040, [-323.375, -98.375], N1041], 0.75);
    }
}

#[test]
fn straight_1041_8353_rechecks_a_lateral_move_and_its_continuation() {
    assert_eq!(nav().node_xz(8353), N8353);
    let fixed = [house()];
    for profile in PROFILES {
        let mesh = terrain_mesh(
            Terrain::new(profile).unwrap(),
            [-326., -318.],
            [-101., -96.],
            1.,
            &[],
        );
        let view = delivery(&mesh);
        let scene = Survey {
            fixed: &fixed,
            ..survey(&view)
        };
        both_ways(&scene, &[N1041, N8353], 2.651650429);
        let bend = scene.pose(ROAD, SHORT).unwrap();
        let knot = city_node(&scene, 1041);
        let other = city_node(&scene, 8353);
        for (a, b) in [(bend, other), (other, bend)] {
            let from = xz(knot.at) + (xz(a.at) - xz(knot.at)).normalize() * 0.05;
            let walk = travel(
                scene.pose(ROAD, from.to_array()).unwrap(),
                knot,
                Travel::Street,
            );
            let next = travel(knot, b, Travel::Street);
            let ok = scene.advance(walk.from, knot, &[walk], 0.1).unwrap();
            assert_eq!(ok.pose, knot);
            let side = |dz| scene.shove(walk, [N1041[0], N1041[1] + dz], Some(next));
            assert_eq!(side(-0.005).unwrap().support, ROAD);
            for dz in [-0.015, -0.045] {
                assert!(matches!(side(dz), Err(Block::Obstacle { solid: 854, .. })));
            }
            assert_eq!(ok.pose, city_node(&scene, 1041));
        }
    }
}

#[test]
fn both_stone_turns_keep_8353_and_the_real_door_1032() {
    assert_eq!(nav().node_xz(1032), DOOR);
    assert_eq!(nav().door("omb_f0082").unwrap().node, 1032);
    let fixed = [house(), stone(), wood_site()];
    for profile in PROFILES {
        let mesh = terrain_mesh(
            Terrain::new(profile).unwrap(),
            [-323., -314.],
            [-101., -95.],
            1.,
            &[],
        );
        let view = delivery(&mesh);
        let scene = Survey {
            fixed: &fixed,
            ..survey(&view)
        };
        for (u, v) in [(8353, 1032), (1032, 8353)] {
            let a = city_node(&scene, u);
            let b = city_node(&scene, v);
            assert!(matches!(
                scene.advance(a, b, &[travel(a, b, Travel::Street)], 3.),
                Err(StepBlock::Stopped {
                    reason: Block::Obstacle { solid: 10320, .. },
                    ..
                })
            ));
        }
        both_ways(&scene, &[N8353, D1, D2, DOOR], 2.653001781);
    }
}

#[test]
fn approach_4580_1032_is_separate_from_8353_and_the_shifted_post() {
    assert_eq!(nav().node_xz(4580), N4580);
    assert!(nav().adjacency()[1032].iter().any(|e| e.to == 4580));
    assert!(nav().adjacency()[1032].iter().any(|e| e.to == 8353));
    let fixed = [house(), stone(), wood_site()];
    for profile in PROFILES {
        let mesh = terrain_mesh(
            Terrain::new(profile).unwrap(),
            [-323., -314.],
            [-101., -95.],
            1.,
            &[],
        );
        let view = delivery(&mesh);
        let scene = Survey {
            fixed: &fixed,
            ..survey(&view)
        };
        both_ways(&scene, &[N4580, DOOR], 3.736642878);
        let start = city_node(&scene, 1032);
        let shifted = scene.pose(ROAD, U).unwrap();
        let centred = city_node(&scene, 4580);
        near(shifted.distance_xz(&centred), 0.041813, 1e-6);
        for wrong in [centred, city_node(&scene, 8353)] {
            let path = [travel(start, wrong, Travel::Street)];
            assert!(matches!(
                scene.advance(start, shifted, &path, 5.),
                Err(StepBlock::Plan { .. })
            ));
        }
    }
}

#[test]
fn closing_at_the_second_stone_turn_keeps_both_turns_and_no_part_of_the_hit() {
    let tiles = Tiles::level(6.);
    let fixed = [house(), stone()];
    let open = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    for (points, edge, far) in [
        ([N8353, D1, D2, DOOR], D2[0] + 0.352, D2[0] + 0.40),
        ([DOOR, D2, D1, N8353], D1[0] - 0.40, D1[0] - 0.352),
    ] {
        let path = line(&open, &points);
        let start = path[0].from;
        let goal = path[2].to;
        let before = step(&open, &path, 3.).unwrap();
        assert!(before.reached);
        let gate = [block(810, [edge, 6., -99.], [far, 8., -97.])];
        let scene = Scene {
            active: &gate,
            ..open
        };
        let Err(Stop::Stopped {
            progress,
            reason:
                Block::Obstacle {
                    solid: 810,
                    fraction,
                    ..
                },
        }) = scene.advance(start, goal, &path, 3.)
        else {
            panic!("passed closed gate")
        };
        near(fraction, 0., 1e-10);
        assert_eq!(progress.pose, path[1].to);
        assert_eq!(progress.passed_knots, 2);
        assert!(!progress.reached);
        near(progress.unused_m + progress.walked_m, 3., 1e-12);
        near(
            progress.remaining_m,
            progress.pose.distance_xz(&goal),
            1e-12,
        );
        let again = step(&open, &path[progress.passed_knots..], progress.unused_m).unwrap();
        assert!(again.reached);
        near(progress.walked_m + again.walked_m, before.walked_m, 1e-12);
    }
}

#[test]
fn the_85_mm_step_round_k_cannot_be_displayed_as_a_chord() {
    let tiles = Tiles::level(6.);
    let fixed = [house()];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let a = [-323.19183256027935, -98.42579272041165];
    let b = [-323.1255290658012, -98.38836155017606];
    for (from, to) in [(a, b), (b, a)] {
        let path = line(&scene, &[from, K, to]);
        let s = step(&scene, &path, 0.086).unwrap();
        near(s.walked_m, 0.085, 1e-12);
        assert_eq!(s.passed_knots, 1);
        assert_eq!(path[s.passed_knots - 1].to, scene.pose(1, K).unwrap());
        assert_eq!(s.pose, path[1].to);
        assert!(matches!(
            step(&scene, &line(&scene, &[from, to]), 0.086),
            Err(Stop::Stopped {
                reason: Block::Obstacle { solid: 854, .. },
                ..
            })
        ));
    }
}
