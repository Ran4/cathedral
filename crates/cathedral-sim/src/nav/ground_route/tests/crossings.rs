use super::*;
use crate::nav::off_plane;

#[test]
fn the_same_street_sweep_and_crowd_rule_above_and_below_the_old_cutoff() {
    let nav = grid(&[(12, 12)]);
    for height in [-3.0, 0.0, 0.079, 0.081, 0.11, 0.80, 16.4, 19.4] {
        let mut tiles = Tiles::level(height);
        // Both floor centres can be on the same side of the old cutoff.
        tiles.rect(2, Mask::Authored, [0., 10.], [0., 10.], |_, _| {
            height + 0.05
        });
        let scene = tiles.scene(&nav);
        let a = [1.125, 3.125];
        let b = [5.125, 3.125];
        let walk = street(&scene, a, b);
        assert!(scene.on_street(walk.from).unwrap());
        assert!(same_layer(&walk.from, &walk.to));
        assert_eq!(off_plane(walk.from.at), height > 0.08);
        assert_eq!(
            nav.segment_passable(walk.from.at, walk.to.at),
            height > 0.08
        );
        for kind in [Kind::Street, Kind::Local] {
            for (p, q) in [(walk.from, walk.to), (walk.to, walk.from)] {
                assert!(matches!(
                    scene.check(leg(p, q, kind)),
                    Err(Block::Masked { .. })
                ));
            }
        }
        let deck = scene.pose(2, a).unwrap();
        let other = scene.pose(2, b).unwrap();
        assert!(!same_layer(&walk.from, &deck));
        assert!(!scene.on_street(deck).unwrap());
        assert_eq!(scene.check(leg(deck, other, Kind::Local)), Ok(other));
        assert_eq!(
            scene.check(leg(walk.from, deck, Kind::Local)),
            Err(Block::WrongLayer)
        );
        assert_eq!(
            scene.check(leg(walk.from, deck, Kind::Link(3))),
            Err(Block::WrongLayer)
        );
        assert_eq!(
            scene.local(deck, other, LocalPathBudget::VISIT),
            Err(Block::WrongLayer)
        );
        assert!(scene.check(leg(walk.from, other, Kind::Link(3))).is_err());
    }
}

#[test]
fn blocked_corner_and_last_stride_do_not_disappear_when_elevated() {
    let nav = grid(&[(11, 12)]);
    let tiles = Tiles::level(8.);
    let scene = tiles.scene(&nav);
    // Only the corner at (3,3) touches row 11, column 12.
    for (a, b) in [
        ([2.94, 2.94], [3.01, 3.01]),
        ([2.94, 3.], [3., 3.]),
        ([3., 3.], [3., 3.]),
    ] {
        let step = street(&scene, a, b);
        assert!(matches!(scene.check(step), Err(Block::Masked { .. })));
    }
}

#[test]
fn a_link_needs_both_a_matching_mate_and_direction_including_at_the_terminal() {
    let nav = grid(&[]);
    let mut tiles = Tiles::default();
    let left = tiles.rect(1, Mask::Street, [0., 5.], [0., 10.], |x, _| x * 0.1);
    let right = tiles.rect(2, Mask::Street, [5., 10.], [0., 10.], |_, _| 0.5);
    tiles.portal(left.right, right.left, 17, None);
    let scene = tiles.scene(&nav);
    let p = scene.pose(1, [2., 3.]).unwrap();
    let q = scene.pose(2, [8., 3.]).unwrap();
    let here = scene.pose(1, [5., 3.]).unwrap();
    let there = scene.pose(2, [5., 3.]).unwrap();
    let walk = leg(p, q, Kind::Link(17));
    let report = scene.inspect(walk).unwrap();
    assert_eq!(report.pose, q);
    assert!(report.crossings.contains(&Crossing {
        fraction: 0.5,
        from: left.right,
        to: right.left
    }));
    assert_eq!(scene.check(leg(p, there, walk.kind)), Ok(there));
    assert_eq!(scene.check(leg(here, q, walk.kind)), Ok(q));
    assert_eq!(
        scene.check(leg(here, there, walk.kind)),
        Err(Block::WrongLayer)
    );
    let tangent = scene.pose(2, [5., 7.]).unwrap();
    assert!(matches!(
        scene.check(leg(here, tangent, walk.kind)),
        Err(Block::Boundary { .. })
    ));
    assert!(matches!(
        scene.check(leg(q, p, walk.kind)),
        Err(Block::Boundary { .. })
    ));
    assert!(matches!(
        scene.check(leg(p, q, Kind::Link(99))),
        Err(Block::Boundary { .. })
    ));
    assert_eq!(scene.check(leg(p, q, Kind::Street)), Err(Block::WrongLayer));
    assert_eq!(scene.check(leg(p, here, walk.kind)), Err(Block::WrongLayer));
    tiles.set(right.left, Edge::Boundary);
    assert_eq!(
        tiles.scene(&nav).check(walk),
        Err(Block::BadEdge(left.right))
    );
}

#[test]
fn continuous_portals_never_turn_into_steps_and_unsupported_gaps_never_snap() {
    let nav = grid(&[]);
    let mut tiles = Tiles::default();
    let a = tiles.rect(1, Mask::Street, [0., 4.], [0., 10.], |_, _| 3.);
    let b = tiles.rect(2, Mask::Street, [4., 8.], [0., 10.], |_, _| 3.01);
    tiles.portal(a.right, b.left, 42, Some(43));
    let scene = tiles.scene(&nav);
    let from = scene.pose(1, [1., 5.]).unwrap();
    let to = scene.pose(2, [7., 5.]).unwrap();
    assert_eq!(
        scene.check(leg(from, to, Kind::Link(42))),
        Err(Block::BadEdge(a.right))
    );
    assert!(matches!(
        scene.pose(1, [4.0001, 5.]),
        Err(Block::NoSupport { .. })
    ));
    assert_eq!(scene.pose(1, [f64::NAN, 0.]), Err(Block::NonFinite));
    let mut gap = Tiles::default();
    for span in [[0., 4.], [4.001, 8.]] {
        gap.rect(1, Mask::Street, span, [0., 10.], |_, _| 3.);
    }
    let scene = gap.scene(&nav);
    let walk = street(&scene, [2., 6.], [6., 6.]);
    assert!(matches!(scene.check(walk), Err(Block::Boundary { .. })));
    let mut stale = walk;
    stale.from.at.y += 0.001;
    assert!(matches!(scene.check(stale), Err(Block::StaleOrigin { .. })));
    let mut invalid = walk;
    invalid.to.at.z = f64::INFINITY;
    assert_eq!(scene.check(invalid), Err(Block::NonFinite));
}

#[test]
fn a_vertex_requires_a_real_fan_no_point_bridge_or_teleport() {
    let nav = grid(&[]);
    let mut tiles = Tiles::default();
    let sw = tiles.rect(1, Mask::Street, [0., 5.], [0., 5.], |_, _| -3.);
    let ne = tiles.rect(1, Mask::Street, [5., 10.], [5., 10.], |_, _| -3.);
    let a = [2., 2.];
    let b = [8., 8.];
    let path = street(&tiles.scene(&nav), a, b);
    assert!(matches!(
        tiles.scene(&nav).check(path),
        Err(Block::Boundary { .. })
    ));
    let nw = tiles.rect(1, Mask::Street, [0., 5.], [5., 10.], |_, _| -3.);
    tiles.join(sw.top, nw.bottom);
    tiles.join(nw.right, ne.left);
    let scene = tiles.scene(&nav);
    for (a, b) in [(a, b), (b, a), (a, [5., 5.]), ([5., 5.], b)] {
        let walk = street(&scene, a, b);
        let report = scene.inspect(walk).unwrap();
        assert_eq!(report.pose, walk.to);
        assert!(
            report
                .crossings
                .windows(2)
                .all(|p| p[0].fraction <= p[1].fraction)
        );
        if a != [5., 5.] && b != [5., 5.] {
            assert!(report.crossings.len() >= 2);
            assert!(
                report
                    .crossings
                    .iter()
                    .all(|c| (c.fraction - 0.5).abs() < 1e-12)
            );
        }
    }
}

#[test]
fn exact_local_search_retains_its_points_budget_and_failure_policy() {
    let nav = grid(&[(12, 12), (12, 13)]);
    let tiles = Tiles::strip(&[(0., -5.), (2.5, -4.75), (10., -5.)], [0., 10.]);
    let scene = tiles.scene(&nav);
    let walk = street(&scene, [1.125, 3.125], [5.125, 3.125]);
    let budget = LocalPathBudget::CHANGE_SPOT;
    let original = nav.local_route(walk.from.at, walk.to.at, budget).unwrap();
    assert!(original.expanded_cells > 1);
    let checked = scene.local(walk.from, walk.to, budget).unwrap();
    assert_eq!(checked.route, original);
    assert_eq!(checked.poses[0], walk.from);
    assert_eq!(checked.poses.last(), Some(&walk.to));
    for (point, pose) in original.points.iter().zip(&checked.poses) {
        assert_eq!(xz(*point), xz(pose.at));
        assert_eq!(scene.pose(1, xz(*point).to_array()), Ok(*pose));
    }
    let too_few = LocalPathBudget {
        max_expansions: 1,
        ..budget
    };
    assert_eq!(
        scene.local(walk.from, walk.to, too_few),
        Err(Block::NoLocalRoute)
    );
    let gate = [block(6, [3., -6., 0.], [3.05, 0., 10.])];
    let shut = Scene {
        active: &gate,
        ..scene
    };
    assert!(matches!(
        shut.local(walk.from, walk.to, budget),
        Err(Block::Obstacle { solid: 6, .. })
    ));
}
