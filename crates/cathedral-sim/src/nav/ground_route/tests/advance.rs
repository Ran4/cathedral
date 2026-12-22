//! A slice ends at the *current* queue head. No world or checkpoint edits.
use super::*;

mod corin;
mod river;

type Xz = [f64; 2];
type Step = Advance<u32>;
type Stop = StepBlock<u32>;

fn line(scene: &Scene<'_>, points: &[Xz]) -> Vec<Leg> {
    points
        .windows(2)
        .map(|p| street(scene, p[0], p[1]))
        .collect()
}

fn step(scene: &Scene<'_>, legs: &[Leg], budget: f64) -> Result<Step, Stop> {
    scene.advance(legs[0].from, legs.last().unwrap().to, legs, budget)
}

// Three 1/32 m pieces and a final 11/32 m. Enough bends in one tick
// to distinguish arclength, chord, triangle crossings and waypoint pops.
const TURNS: [Xz; 5] = [
    [1.125, 2.125],
    [1.15625, 2.125],
    [1.15625, 2.15625],
    [1.1875, 2.15625],
    [1.1875, 2.5],
];

#[test]
fn an_exact_knot_spends_one_budget_and_never_takes_the_next_target() {
    let nav = grid(&[]);
    let tiles = Tiles::level(8.);
    let scene = tiles.scene(&nav);
    let path = line(&scene, &TURNS);
    let mut budget = 0.;
    for i in 0..path.len() {
        let s = step(&scene, &path, budget).unwrap();
        assert_eq!(s.pose, path[i].from);
        assert_eq!(s.passed_knots, i);
        assert!(!s.reached);
        assert_eq!(
            (s.walked_m, s.unused_m, s.remaining_m),
            (budget, 0., 0.4375 - budget)
        );
        budget += 0.03125;
    }
    let head = path[2].to;
    let done = step(&scene, &path[..3], 0.125).unwrap();
    assert_eq!(done.pose, head);
    assert!(done.reached);
    assert_eq!(done.passed_knots, 2);
    assert_eq!(
        (done.walked_m, done.unused_m, done.remaining_m),
        (0.09375, 0.03125, 0.)
    );
    assert!(matches!(
        scene.advance(path[0].from, head, &path, 0.125),
        Err(Stop::Plan {
            reason: Block::NoLocalRoute,
            ..
        })
    ));
}

#[test]
fn three_turns_in_one_tick_then_resume_from_the_checked_pose() {
    let nav = grid(&[]);
    let tiles = Tiles::level(-2.);
    let scene = tiles.scene(&nav);
    let mut path = line(&scene, &TURNS);
    path[1].kind = Kind::Local;
    let s = step(&scene, &path, 0.105).unwrap();
    assert_eq!(s.passed_knots, 3);
    assert!(!s.reached);
    assert_eq!((s.walked_m, s.unused_m), (0.105, 0.));
    near(s.remaining_m, 0.3325, 1e-14);
    near(s.pose.at.z, 2.1675, 1e-14);
    assert!(s.pose.distance_xz(&path[0].from) < s.walked_m);
    let tail = &mut path[s.passed_knots..];
    let goal = tail[0].to;
    assert!(matches!(
        scene.advance(s.pose, goal, tail, 1.),
        Err(Stop::Plan { .. })
    ));
    tail[0].from = s.pose;
    let end = scene.advance(s.pose, goal, tail, 1.).unwrap();
    assert_eq!(end.pose, goal);
    assert!(end.reached);
    assert_eq!(end.passed_knots, 0);
    near(s.walked_m + end.walked_m, 0.4375, 1e-14);
}

#[test]
fn a_new_barrier_returns_only_the_safe_prefix_even_when_retrying() {
    let nav = grid(&[]);
    let tiles = Tiles::level(5.);
    let open = tiles.scene(&nav);
    let path = line(&open, &TURNS);
    let leaf = [block(708, [0.5, 5., 2.53], [3., 8., 2.57])];
    let closed = Scene {
        active: &leaf,
        ..open
    };
    let Err(Stop::Stopped {
        progress,
        reason: Block::Obstacle { solid: 708, at, .. },
    }) = step(&closed, &path, 0.125)
    else {
        panic!("missed the active leaf")
    };
    let mut expected = step(&open, &path, 0.09375).unwrap();
    expected.unused_m = 0.03125;
    assert_eq!(progress, expected);
    assert_eq!(progress.pose, path[3].from);
    assert_eq!(progress.passed_knots, 3);
    assert_eq!(progress.remaining_m, 0.34375);
    assert!(!progress.reached);
    assert!(at.z > progress.pose.at.z);
    let rest = &path[progress.passed_knots..];
    let Err(Stop::Stopped {
        progress: again, ..
    }) = step(&closed, rest, progress.unused_m)
    else {
        panic!("retry crossed leaf")
    };
    assert_eq!(again.walked_m, 0.);
    assert_eq!(again.unused_m, progress.unused_m);
    assert_eq!(again.passed_knots, 0);
    assert_eq!(again.pose, progress.pose);
    let after = step(&open, rest, again.unused_m).unwrap();
    assert_eq!(after.pose, step(&open, &path, 0.125).unwrap().pose);
    assert_eq!(progress.walked_m + again.walked_m + after.walked_m, 0.125);
    let closing = [block(709, [1.1, 5., 2.1], [1.2, 8., 2.2])];
    let sealed = Scene {
        active: &closing,
        ..open
    };
    assert!(matches!(
        step(&sealed, rest, 0.),
        Err(Stop::Origin(Block::Obstacle { solid: 709, .. }))
    ));
}

#[test]
fn a_high_or_low_blocked_cell_keeps_the_last_knot_and_the_entire_balance() {
    let nav = grid(&[(12, 12)]);
    for height in [-3., 0., 0.081, 15.6, 18.6] {
        let tiles = Tiles::level(height);
        let scene = tiles.scene(&nav);
        for mut points in [
            [[1.125, 3.125], [2.875, 3.125], [5.125, 3.125]],
            [[5.125, 3.125], [3.375, 3.125], [1.125, 3.125]],
        ] {
            let path = line(&scene, &points);
            let Err(Stop::Stopped {
                progress,
                reason: Block::Masked { .. },
            }) = step(&scene, &path, 4.5)
            else {
                panic!("missed a blocked cell")
            };
            assert_eq!(progress.pose, path[0].to);
            assert_eq!(progress.passed_knots, 1);
            assert_eq!(
                (progress.walked_m, progress.unused_m, progress.remaining_m),
                (1.75, 2.75, 2.25)
            );
            // No movement and no way out from inside the same blocked cell.
            points[0] = [3.125, 3.125];
            assert!(matches!(
                step(&scene, &line(&scene, &points), 0.),
                Err(Stop::Origin(Block::Masked { .. }))
            ));
        }
    }
}

#[test]
fn stale_nonfinite_or_missing_starts_cannot_be_projected_before_the_zero_leg() {
    let nav = grid(&[]);
    let tiles = Tiles::strip(&[(0., 0.), (5., 0.), (10., 1.)], [0., 10.]);
    let scene = tiles.scene(&nav);
    let path = line(&scene, &TURNS);
    let a = path[0].from;
    let end = path.last().unwrap().to;
    for y in [WALK_Y.next_up(), f64::from(WALK_Y as f32), WALK_Y + 0.001] {
        let mut bad = a;
        bad.at.y = y;
        assert!(matches!(
            scene.advance(bad, end, &path, 0.),
            Err(Stop::Origin(Block::StaleOrigin { actual, .. })) if actual == bad.at
        ));
    }
    let mut missing = a;
    missing.at.y = f64::NAN;
    assert_eq!(
        scene.advance(missing, end, &path, 1.),
        Err(Stop::Origin(Block::NonFinite))
    );
    missing = a;
    missing.support = 13;
    assert!(matches!(
        scene.advance(missing, end, &path, 0.1),
        Err(Stop::Origin(Block::NoSupport { .. }))
    ));
}

#[test]
fn malformed_budget_direction_join_and_goal_are_rejected_before_spending() {
    let nav = grid(&[]);
    let tiles = Tiles::level(9.);
    let scene = tiles.scene(&nav);
    let path = line(&scene, &TURNS);
    let start = path[0].from;
    let goal = path.last().unwrap().to;
    for metres in [-0.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            step(&scene, &path, metres),
            Err(Stop::Budget { pose: start })
        );
    }
    for (a, b, legs) in [
        (goal, start, path.as_slice()),
        (start, goal, &[][..]),
        (start, goal, &path[1..]),
        (start, goal, &path[..3]),
    ] {
        assert!(matches!(
            scene.advance(a, b, legs, 0.5),
            Err(Stop::Plan { pose, unused_m, .. }) if pose == a && unused_m == 0.5
        ));
    }
    let mut wrong = path.clone();
    wrong[2].from.at.z += 0.001;
    assert!(matches!(
        step(&scene, &wrong, 1.),
        Err(Stop::Plan {
            leg: 2,
            reason: Block::NoLocalRoute,
            ..
        })
    ));
    wrong[2].from.at.z = f64::NAN;
    assert!(matches!(
        step(&scene, &wrong, 1.),
        Err(Stop::Plan {
            leg: 2,
            reason: Block::NonFinite,
            ..
        })
    ));
}

#[test]
fn a_street_step_never_splices_in_a_link_a_deck_or_a_reverse_crossing() {
    let nav = grid(&[]);
    let mut tiles = Tiles::default();
    let left = tiles.rect(1, Mask::Street, [0., 5.], [0., 10.], |_, _| 6.);
    let right = tiles.rect(2, Mask::Street, [5., 10.], [0., 10.], |_, _| 6.);
    tiles.portal(left.right, right.left, 17, None);
    tiles.rect(3, Mask::Authored, [0., 10.], [0., 10.], |_, _| 6.);
    let scene = tiles.scene(&nav);
    let a = scene.pose(1, [2., 3.]).unwrap();
    let b = scene.pose(2, [8., 3.]).unwrap();
    let loft = scene.pose(3, [2., 3.]).unwrap();
    let across = leg(a, b, Kind::Link(17));
    assert_eq!(scene.check(across), Ok(b));
    let back = leg(b, a, Kind::Link(17));
    assert!(matches!(scene.check(back), Err(Block::Boundary { .. })));
    for walk in [
        across,
        back,
        leg(a, b, Kind::Street),
        leg(a, loft, Kind::Local),
        leg(a, a, Kind::Link(17)),
    ] {
        assert!(matches!(
            step(&scene, &[walk], 0.1),
            Err(Stop::Plan {
                reason: Block::WrongLayer,
                ..
            })
        ));
    }
    assert!(matches!(
        step(&scene, &[leg(loft, loft, Kind::Local)], 0.),
        Err(Stop::Origin(Block::WrongLayer))
    ));
}

#[test]
fn a_partial_step_reads_the_actual_seam_height_in_both_directions() {
    let nav = grid(&[]);
    let tiles = Tiles::strip(
        &[(0., 5.), (2., 5.), (4., 5.25), (6., 5.), (8., 5.)],
        [0., 10.],
    );
    let scene = tiles.scene(&nav);
    for (a, b) in [([1., 3.], [7., 3.]), ([7., 3.], [1., 3.])] {
        let s = step(&scene, &[street(&scene, a, b)], 3.).unwrap();
        assert_eq!(s.pose, scene.pose(1, [4., 3.]).unwrap());
        assert_eq!(s.pose.at.y, 5.25 + WALK_Y);
        assert_eq!(s.remaining_m, 3.);
        assert_eq!(s.passed_knots, 0);
        assert!(!s.reached);
    }
}

#[test]
fn rounding_does_not_charge_a_stationary_body_or_repeat_a_reached_knot() {
    let nav = grid(&[]);
    let tiles = Tiles::level(5.);
    let scene = tiles.scene(&nav);
    let path = line(&scene, &TURNS);
    let tiny = f64::EPSILON / 16.;
    let held = step(&scene, &path, tiny).unwrap();
    assert_eq!(held.pose, path[0].from);
    assert_eq!(
        (held.walked_m, held.unused_m, held.passed_knots),
        (0., tiny, 0)
    );
    // The representable coordinate at 1.125 + this allowance is 1.15625.
    let just_short = 0.03125_f64.next_down();
    let at = step(&scene, &path, just_short).unwrap();
    assert_eq!(at.pose, path[0].to);
    assert_eq!(at.passed_knots, 1);
    assert_eq!(
        (at.walked_m, at.unused_m, at.remaining_m),
        (just_short, 0., 0.40625)
    );
    assert_eq!(
        step(&scene, &path[1..], at.remaining_m).unwrap().pose,
        path[3].to
    );
}

#[test]
fn a_stale_bound_point_does_not_become_a_partial_step_or_an_arrival() {
    let nav = grid(&[]);
    let tiles = Tiles::level(5.);
    let scene = tiles.scene(&nav);
    let mut path = line(&scene, &TURNS);
    path[3].to.at.y = WALK_Y;
    for allowance in [0.105, 0.4375] {
        let Err(Stop::Stopped {
            progress,
            reason: Block::StaleOrigin { actual, expected },
        }) = step(&scene, &path, allowance)
        else {
            panic!("credited stale destination")
        };
        assert_eq!(actual, path[3].to.at);
        assert_eq!(expected.y, 5. + WALK_Y);
        assert_eq!(progress.pose, path[2].to);
        assert_eq!(progress.passed_knots, 3);
        assert_eq!(progress.walked_m, 0.09375);
        assert_eq!(progress.unused_m, allowance - 0.09375);
        assert_eq!(progress.remaining_m, 0.34375);
        assert!(!progress.reached);
    }
}
