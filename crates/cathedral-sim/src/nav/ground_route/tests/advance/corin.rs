//! Planar N0-03 v8 observations for Corin Skell (hewsk). Positions and
//! phases below are inputs. Counts along changed lines are predictions.
//! These tests neither open saves nor perform a migration.
use super::river::*;
use super::*;
use crate::{gait::Limp, world::GAIT_CADENCE};

const R81_1: Xz = [-324.19204763581723, -97.2482961505732];
const X32F: Xz = [-323.31196499155294, -98.59348249577646];
const X24M: Xz = [-322.5072883608819, -97.05173439441175];
const C31A: Xz = [-320.73077429429514, -98.06868204204217];
const C1046A: Xz = [-319.53877073184316, -97.89839581883474];
const C1032A: Xz = [-317.6331441053689, -97.7108364678957];
const C1032D: Xz = [-319.98266511022445, -97.33857805165151];
const N1039: Xz = [-323.375, -99.125];
const N1038: Xz = [-323.125, -102.625];

fn saved([x, z]: Xz) -> Pose {
    Pose {
        at: Vec3::new(x, WALK_Y, z),
        support: 1,
    }
}

fn stride(phase: f64) -> f64 {
    Limp::LockedRight.pace(phase) * 0.05
}

// Each entry is one real queue head with its internal knots and expected
// number of 20 Hz ticks. Deliberately keep the original slice immutable.
fn timed(scene: &Scene<'_>, body: Xz, mut phase: f64, heads: &[(&[Xz], usize)]) -> f64 {
    let mut at = saved(body);
    let mut length = 0.;
    for &(points, count) in heads {
        let goal = saved(*points.last().unwrap());
        let mut last = at;
        let mut path: Vec<_> = points
            .iter()
            .map(|&p| {
                let part = leg(last, saved(p), Kind::Street);
                last = part.to;
                part
            })
            .collect();
        let mut next = 0;
        for tick in 1..=count {
            let allowance = stride(phase);
            let result = scene.advance(at, goal, &path[next..], allowance).unwrap();
            assert_eq!(result.reached, tick == count, "{goal:?}, tick {tick}");
            near(result.walked_m + result.unused_m, allowance, 1e-12);
            next += result.passed_knots;
            at = result.pose;
            phase += result.walked_m * GAIT_CADENCE;
            length += result.walked_m;
            if !result.reached {
                assert_eq!(result.unused_m, 0.);
                path[next].from = at;
            }
        }
        assert_eq!(next, points.len() - 1);
        assert_eq!(at, goal);
    }
    length
}

#[test]
fn r81_1_keeps_four_queue_heads_and_never_charges_a_turn_as_a_tick() {
    let tiles = Tiles::level(0.);
    let fixed = [house(), stone(), wood_site()];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let phase = 5.743536972212705;
    let short = timed(
        &scene,
        R81_1,
        phase,
        &[
            (&[N1040], 24),
            (&[SHORT, N1041], 11),
            (&[N8353], 39),
            (&[D1, D2, DOOR], 41),
        ],
    );
    near(short, 7.517925227, 1e-8);
    let pk = timed(
        &scene,
        R81_1,
        phase,
        &[
            (&[N1040], 24),
            (&[P, K, N1041], 10),
            (&[N8353], 39),
            (&[D1, D2, DOOR], 41),
        ],
    );
    near(pk, 7.513500926, 1e-8);
    // Head 1040 still exists despite a geometrically shorter approach.
    let other = line(&scene, &[R81_1, N4580, DOOR]);
    assert!(matches!(
        scene.advance(saved(R81_1), saved(N1040), &other, 1.),
        Err(Stop::Plan { .. })
    ));
}

#[test]
fn x32f_is_70_mm_into_the_old_leg_and_gi3_faces_the_reverse_trip() {
    let tiles = Tiles::level(0.);
    let fixed = [house(), stone(), wood_site()];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    near(saved(X32F).distance_xz(&saved(N1040)), 0.070475282, 1e-9);
    for (a, b, phase, first_hit) in [
        (X32F, N1041, 7.225712727918725, 3),
        (N1041, N1040, 3.5549427491994234, 1),
    ] {
        let mut walk = leg(saved(a), saved(b), Kind::Street);
        let mut gait = phase;
        for _ in 1..first_hit {
            let s = step(&scene, &[walk], stride(gait)).unwrap();
            gait += s.walked_m * GAIT_CADENCE;
            walk.from = s.pose;
        }
        let Err(Stop::Stopped {
            progress,
            reason: Block::Obstacle { solid: 854, .. },
        }) = step(&scene, &[walk], stride(gait))
        else {
            panic!("walked through 854")
        };
        assert_eq!(progress.pose, walk.from);
        assert_eq!(progress.walked_m, 0.);
        assert_eq!(progress.unused_m, stride(gait));
    }
    near(
        timed(
            &scene,
            X32F,
            7.225712727918725,
            &[(&[SHORT, N1041], 8), (&[N8353], 41), (&[D1, D2, DOOR], 40)],
        ),
        5.854396365,
        1e-8,
    );
    near(
        timed(
            &scene,
            N1041,
            3.5549427491994234,
            &[(&[SHORT, N1040], 10), (&[N1039], 8), (&[N1038], 53)],
        ),
        4.621290378,
        1e-8,
    );
    near(
        timed(
            &scene,
            X24M,
            3.5643983001992674,
            &[(&[N1041], 20), (&[N8353], 41), (&[D1, D2, DOOR], 40)],
        ),
        6.678058091,
        1e-8,
    );
}

#[test]
fn x32f_resume_between_p_and_k_keeps_the_goal_phase_and_directed_remainder() {
    let tiles = Tiles::level(0.);
    let fixed = [house()];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let mut path = line(&scene, &[X32F, P, K, N1041]);
    let mut phase = 7.225712727918725;
    let first = step(&scene, &path, stride(phase)).unwrap();
    assert_eq!(first.passed_knots, 0);
    path[0].from = first.pose;
    phase += GAIT_CADENCE * first.walked_m;
    let second = step(&scene, &path, stride(phase)).unwrap();
    phase += GAIT_CADENCE * second.walked_m;
    near(phase, 7.33363851, 1e-9);
    near(second.pose.at.x, -323.217239734725, 1e-10);
    near(second.pose.at.z, -98.46323487222631, 1e-10);
    assert_eq!(second.passed_knots, 1);
    assert!(!second.reached);
    // At 214.05 s the first post is still 1041. Do not replay P.
    let goal = saved(N1041);
    assert!(matches!(
        scene.advance(second.pose, goal, &path, stride(phase)),
        Err(Stop::Plan { .. })
    ));
    path[1].from = second.pose;
    let next = scene
        .advance(second.pose, goal, &path[1..], stride(phase))
        .unwrap();
    near(next.pose.at.x, -323.16968235174903, 1e-10);
    near(next.pose.at.z, -98.39315030784071, 1e-10);
    assert_eq!(next.passed_knots, 0);
    phase += GAIT_CADENCE * next.walked_m;
    near(
        timed(
            &scene,
            xz(next.pose.at).to_array(),
            phase,
            &[(&[K, N1041], 5)],
        ),
        next.remaining_m,
        1e-10,
    );
}

fn old_wood() -> [Solid; 2] {
    // The two old plan hulls are supplied as explicit negative witnesses.
    // The visual logs have no physical collider in the N0 reference.
    let outer = [
        [-320.485595703125, -97.77010345458984],
        [-320.4812927246094, -97.84800720214844],
        [-320.47589111328125, -97.94515228271484],
        [-320.4734802246094, -97.9883804321289],
        [-319.4250793457031, -97.93013763427734],
        [-319.43719482421875, -97.71186065673828],
    ];
    let inner = [
        [-320.46893310546875, -98.06964111328125],
        [-320.4646301269531, -98.14754486083984],
        [-320.459228515625, -98.24468994140625],
        [-320.4568176269531, -98.28791809082031],
        [-319.4084167480469, -98.22967529296875],
        [-319.4205322265625, -98.01139831542969],
    ];
    [
        Solid::prism(810, &inner, 0., 0.732).unwrap(),
        Solid::prism(811, &outer, 0., 0.732).unwrap(),
    ]
}

#[test]
fn c31a_and_c1046a_cannot_walk_out_of_a_newly_solid_start_or_replay_8353() {
    let tiles = Tiles::level(0.);
    let old = old_wood();
    let fixed = [house(), stone(), wood_site()];
    let clear = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    for solid in &old {
        let blocked = Scene {
            active: std::slice::from_ref(solid),
            ..clear
        };
        for (start, head) in [(C31A, N1041), (C1046A, DOOR), (N8353, DOOR)] {
            let path = line(&blocked, &[start, head]);
            assert!(matches!(
                step(&blocked, &path, 1.),
                Err(Stop::Origin(Block::Obstacle { .. }))
            ));
        }
    }
    near(
        timed(
            &clear,
            C31A,
            2.103726063882525,
            &[
                (&[N1041], 33),
                (&[SHORT, N1040], 10),
                (&[N1039], 8),
                (&[N1038], 53),
            ],
        ),
        6.787285431,
        1e-8,
    );
    near(
        timed(&clear, C1046A, 6.114488508169752, &[(&[D1, D2, DOOR], 29)]),
        1.934625487,
        1e-8,
    );
    // R84_2 has also passed 8353. G4607 is already beyond both stone turns.
    near(
        timed(
            &clear,
            [-318.7778375503966, -97.78969107862808],
            6.327911328719595,
            &[(&[D1, D2, DOOR], 18)],
        ),
        1.166790723,
        1e-8,
    );
    near(
        timed(
            &clear,
            [-318.46768012917937, -97.74538287559704],
            7.366167534936439,
            &[(&[DOOR], 14)],
        ),
        0.851235477,
        1e-8,
    );
}

#[test]
fn c1046a_stride_14_has_two_clear_ends_and_a_submillimetre_stone_hit() {
    let tiles = Tiles::level(0.);
    let fixed = [stone()];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let a = [-318.6688387813191, -97.77411982590273];
    let b = [-318.59897623978037, -97.76413946282577];
    let mut entries = 0.;
    for (u, v) in [(a, b), (b, a)] {
        let p = street(&scene, u, v);
        let s = step(&scene, &[leg(p.from, p.from, Kind::Street)], 0.).unwrap();
        assert!(s.reached);
        let Err(Stop::Stopped {
            progress,
            reason: Block::Obstacle {
                solid: 10320, at, ..
            },
        }) = step(&scene, &[p], 0.08)
        else {
            panic!("missed the stone")
        };
        assert_eq!(progress.pose, p.from);
        entries += xz(at).distance(xz(p.from.at));
    }
    near(saved(a).distance_xz(&saved(b)) - entries, 0.000438259, 1e-9);
}

#[test]
fn c1032a_and_c1032d_have_the_same_shifted_head_but_different_starts() {
    let tiles = Tiles::level(0.);
    let fixed = [house(), stone(), wood_site()];
    let open = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let wood = old_wood();
    let old = Scene {
        active: &wood,
        ..open
    };
    let a = line(&open, &[C1032A, U]);
    let d = line(&open, &[C1032D, U]);
    assert!(matches!(
        step(&old, &a, 4.),
        Err(Stop::Stopped {
            reason: Block::Obstacle { solid: 811, .. },
            ..
        })
    ));
    assert!(step(&old, &d, 4.).unwrap().reached);
    assert!(matches!(
        open.advance(saved(C1032D), saved(U), &a, 0.1),
        Err(Stop::Plan { .. })
    ));
    near(
        timed(&open, C1032A, 0.0280148845824622, &[(&[U], 57)]),
        3.74732056,
        1e-8,
    );
    near(
        timed(&open, C1032D, 1.5049741339802665, &[(&[U], 22)]),
        1.384494652,
        1e-8,
    );
    // A straight calculation for the intervening 33 ticks is not the save.
    let mut walk = a[0];
    let mut phase = 0.0280148845824622;
    for _ in 0..33 {
        let s = step(&open, &[walk], stride(phase)).unwrap();
        phase += GAIT_CADENCE * s.walked_m;
        walk.from = s.pose;
    }
    near(phase, 1.5049741339802665, 1e-10);
    near(walk.from.distance_xz(&saved(C1032D)), 0.237351, 1e-6);
}

#[test]
fn r81_7_has_one_real_zero_leg_and_no_implied_next_move() {
    let tiles = Tiles::level(0.);
    let scene = tiles.scene(nav());
    let at = saved(DOOR);
    let wait = leg(at, at, Kind::Local);
    let s = scene.advance(at, at, &[wait], 0.105).unwrap();
    assert!(s.reached);
    assert_eq!(s.pose, at);
    assert_eq!(s.passed_knots, 0);
    assert_eq!((s.walked_m, s.unused_m, s.remaining_m), (0., 0.105, 0.));
    assert!(matches!(
        scene.advance(at, at, &[], 0.105),
        Err(Stop::Plan { .. })
    ));
    let loop_back = line(&scene, &[DOOR, D2, DOOR]);
    assert!(matches!(
        scene.advance(at, at, &loop_back, 0.105),
        Err(Stop::Plan { leg: 0, .. })
    ));
}

#[test]
fn an_incomplete_1041_patch_cannot_supply_a_start_or_the_far_side_of_a_turn() {
    let cropped = Tiles::strip(&[(-322.8021, 1.), (-312., 1.)], [-99., -92.]);
    let scene = cropped.scene(nav());
    for xz in [N1041, N1040, SHORT, P, K, X32F, R81_1] {
        let from = saved(xz);
        let to = scene.pose(1, N8353).unwrap();
        assert!(matches!(
            scene.advance(from, to, &[leg(from, to, Kind::Street)], 0.105),
            Err(Stop::Origin(Block::NoSupport { .. }))
        ));
    }
    // X24M has a valid centre. Only the host can certify the whole supplied
    // extent. This cropped survey is inadequate even on the first frame.
    assert!(scene.pose(1, X24M).is_ok());
    assert!(scene.pose(1, [X24M[0] - 0.35, X24M[1]]).is_err());
    let live = scene.pose(1, C31A).unwrap();
    let target = saved(N1041);
    assert!(matches!(
        scene.advance(live, target, &[leg(live, target, Kind::Street)], 3.),
        Err(Stop::Stopped {
            reason: Block::NoSupport { .. },
            ..
        })
    ));
    // A flat v8 pose must first have an independently accepted migration.
    assert!(matches!(
        scene.advance(saved(C31A), target, &[leg(live, target, Kind::Street)], 0.1),
        Err(Stop::Origin(Block::StaleOrigin { .. }))
    ));
}

#[test]
fn the_three_observed_intervals_past_8353_drop_only_that_post() {
    // Reconstruct the unmodified planar reference, including its original
    // visual-only wood. No inference about unobserved poses is required.
    let tiles = Tiles::level(0.);
    let scene = tiles.scene(nav());
    for (from, mut phase, head, ticks, change, to, expected_phase) in [
        (
            [-319.0446236866873, -97.82900115620293],
            0.9626487197691648,
            N1041,
            26,
            19,
            C31A,
            2.103726063882525,
        ),
        (
            [-320.97292577991726, -98.10327511141672],
            4.842270775139806,
            DOOR,
            34,
            11,
            [-318.7778375503966, -97.78969107862808],
            6.327911328719595,
        ),
        (
            [-322.52459458090567, -98.32494208298651],
            4.093676343830552,
            DOOR,
            45,
            35,
            C1046A,
            6.114488508169752,
        ),
    ] {
        let mut current = saved(from);
        let mut goal = saved(N8353);
        for tick in 1..=ticks {
            let path = [leg(current, goal, Kind::Street)];
            let s = scene.advance(current, goal, &path, stride(phase)).unwrap();
            assert_eq!(s.reached, tick == change);
            if s.reached {
                assert_eq!(s.pose, saved(N8353));
                goal = saved(head);
            }
            current = s.pose;
            phase += s.walked_m * GAIT_CADENCE;
        }
        near(current.distance_xz(&saved(to)), 0., 1e-10);
        near(phase, expected_phase, 1e-10);
        assert_eq!(goal, saved(head));
    }
}

#[test]
fn an_old_partial_leg_can_be_rebound_only_from_a_clear_body_in_either_direction() {
    let tiles = Tiles::level(0.);
    let fixed = [house()];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(nav())
    };
    let station = |s: f64| {
        let a = DVec2::from_array(N1040);
        let b = DVec2::from_array(N1041);
        (a + (b - a).normalize() * s).to_array()
    };
    for s in [0.25, 0.30, 0.53] {
        for goal in [N1040, N1041] {
            let plan = line(&scene, &[station(s), SHORT, goal]);
            assert!(matches!(
                step(&scene, &plan, 1.),
                Err(Stop::Origin(Block::Obstacle { solid: 854, .. }))
            ));
        }
    }
    for (s, near_end, far_end) in [(0.246, N1040, N1041), (0.532, N1041, N1040)] {
        let here = station(s);
        let free = line(&scene, &[here, near_end]);
        assert!(step(&scene, &free, 1.).unwrap().reached);
        let through = line(&scene, &[here, far_end]);
        assert!(matches!(
            step(&scene, &through, 1.),
            Err(Stop::Stopped {
                reason: Block::Obstacle { solid: 854, .. },
                ..
            })
        ));
        let bent = line(&scene, &[here, SHORT, far_end]);
        assert!(step(&scene, &bent, 1.).unwrap().reached);
    }
}
