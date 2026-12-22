use super::*;

#[test]
fn plane_foot_and_bearing_are_different_quantities_in_both_directions() {
    // Independent analytic maximum is the uphill corner of the foot square.
    let mut tiles = Tiles::default();
    tiles.rect(1, Mask::Authored, [-8., 8.], [-8., 8.], |x, z| {
        3. + 0.04 * x - 0.02 * z
    });
    let nav = grid(&[]);
    let scene = tiles.scene(&nav);
    let a = scene.pose(1, [-5., 2.]).unwrap();
    let b = scene.pose(1, [5., -2.]).unwrap();
    for (from, to, y) in [(a, b, 3.24), (b, a, 2.76)] {
        let report = scene.inspect(leg(from, to, Kind::Local)).unwrap();
        near(report.pose.at.y, y + 0.91, 4e-7);
        near(report.foot_y, y, 4e-7);
        near(report.bearing_y, y + 0.021, 4e-7);
        near(report.peak_bearing_y, 3.261, 4e-7);
        near(report.max_rise_m, 0.021, 4e-7);
        assert!(report.overhead.is_none());
        assert_eq!(report.pose, to);
    }
    let mut walk = leg(a, b, Kind::Local);
    walk.to.at.y = -432.;
    assert_eq!(scene.check(walk), Ok(b));
}

#[test]
fn crest_under_a_roof_and_crest_before_a_roof_are_not_equivalent() {
    let nav = grid(&[]);
    let tiles = Tiles::strip(&[(0., 0.), (4., 0.4), (8., 0.)], [0., 10.]);
    let roof = [block(20, [3.98, 2.18, 3.99], [4.02, 2.25, 4.01])];
    let near_start = [block(30, [1.4, 2.1, 3.99], [1.5, 2.25, 4.01])];
    let mut scene = tiles.scene(&nav);
    let walk = street(&scene, [1., 4.], [7., 4.]);
    scene.fixed = &roof;
    for p in [walk.from, walk.to] {
        assert_eq!(scene.check(leg(p, p, Kind::Street)), Ok(p));
    }
    for test in [walk, leg(walk.to, walk.from, Kind::Street)] {
        let Err(Block::Obstacle {
            solid: 20,
            fraction,
            at,
            ..
        }) = scene.check(test)
        else {
            panic!("the middle of the walk lacks headroom")
        };
        assert!((0.4..0.5).contains(&fraction));
        assert!((at.x - 4.).abs() <= 0.373);
    }
    scene.fixed = &near_start;
    let survey = scene.inspect(walk).unwrap();
    near(survey.peak_bearing_y, 0.4, 1e-7);
    near(survey.max_rise_m, 0.035, 1e-7);
    let margin = survey.overhead.unwrap();
    assert_eq!(margin.solid, 30);
    // Last overlap at centre x=1.852. Highest bearing at x=2.202.
    near(margin.gap_m, 2.1 - (0.2202 + 1.804), 1e-7);
    near(margin.fraction, 0.852 / 6., 1e-8);
}

#[test]
fn the_high_corner_requires_room_even_when_the_centre_would_pass() {
    let nav = grid(&[]);
    let mut tiles = Tiles::default();
    tiles.rect(1, Mask::Street, [0., 10.], [0., 10.], |_, z| 10. + 0.1 * z);
    let clear = [block(31, [4.99, 12.25, 4.35], [5.01, 12.6, 4.36])];
    let tight = [block(32, [4.99, 12.22, 4.35], [5.01, 12.6, 4.36])];
    let mut scene = tiles.scene(&nav);
    let walk = street(&scene, [1., 4.], [9., 4.]);
    scene.fixed = &clear;
    let survey = scene.inspect(walk).unwrap();
    near(survey.foot_y, 10.4, 1e-10);
    near(survey.max_rise_m, 0.035, 1e-10);
    near(
        survey.overhead.unwrap().gap_m,
        12.25 - (10.435 + 1.804),
        1e-10,
    );
    scene.fixed = &tight;
    let Err(Block::Obstacle { solid: 32, top, .. }) = scene.check(walk) else {
        panic!()
    };
    assert!(top > 12.22);
}

#[test]
fn one_deck_blocks_its_underside_and_carries_on_top_at_any_altitude() {
    let nav = grid(&[]);
    for h in [-6., 0., 16.] {
        let mut tiles = Tiles::level(h);
        tiles.rect(2, Mask::Authored, [0., 10.], [0., 10.], |_, _| h + 2.);
        let y = f64::from(h);
        let slab = [block(27, [0., y + 1.81, 0.], [10., y + 2., 10.])];
        let scene = Scene {
            fixed: &slab,
            ..tiles.scene(&nav)
        };
        let under = street(&scene, [2., 3.], [7., 3.]);
        assert!(matches!(
            scene.check(under),
            Err(Block::Obstacle { solid: 27, .. })
        ));
        let top = leg(
            scene.pose(2, [2., 3.]).unwrap(),
            scene.pose(2, [7., 3.]).unwrap(),
            Kind::Local,
        );
        let upper = scene.inspect(top).unwrap();
        assert_eq!(upper.pose, top.to);
        near(upper.bearing_y, y + 2., 1e-12);
        assert_eq!(upper.overhead, None);
    }
}

#[test]
fn prism_winding_input_order_skin_and_an_extremely_short_overlap() {
    let nav = grid(&[]);
    let tiles = Tiles::level(8.);
    let mut scene = tiles.scene(&nav);
    let walk = street(&scene, [1., 4.], [9., 4.]);
    let mut polygon = [[3., 4.351999], [3.1, 4.6], [2.9, 4.6]];
    let a = Solid::prism(25, &polygon, 7., 9.).unwrap();
    polygon.reverse();
    let b = Solid::prism(15, &polygon, 7., 9.).unwrap();
    let later = block(2, [8., 8., 3.], [8.00001, 9., 5.]);
    let thin = [a, later, b];
    scene.fixed = &thin;
    let Err(Block::Obstacle {
        solid,
        fraction,
        at,
        ..
    }) = scene.check(walk)
    else {
        panic!()
    };
    assert_eq!(solid, 15);
    near(at.x, 3. - 0.352 - 0.1 * 0.000001 / 0.248001, 1e-9);
    near(fraction, (at.x - 1.) / 8., 1e-12);
    let reverse = leg(walk.to, walk.from, Kind::Street);
    assert!(matches!(
        scene.check(reverse),
        Err(Block::Obstacle { solid: 2, .. })
    ));
    assert!(matches!(
        Solid::prism(4, &[[1., 1.], [2., 2.], [3., 1.], [2., 1.5]], 0., 1.),
        Err(Block::BadSolid(4))
    ));
    assert!(matches!(
        Solid::from_box(12, Vec3::ZERO, Vec3::new(1., f64::NAN, 1.)),
        Err(Block::BadSolid(12))
    ));
}

fn steps(rise: f32, tread: Option<u32>) -> Tiles {
    let mut tiles = Tiles::default();
    let a = tiles.rect(1, Mask::Street, [0., 5.], [0., 10.], |_, _| 0.);
    let b = tiles.rect(2, Mask::Authored, [5., 10.], [0., 10.], |_, _| rise);
    tiles.step(a.right, b.left, tread);
    tiles
}

#[test]
fn the_actual_step_can_carry_but_cannot_clear_a_door_or_adjacent_wall() {
    let nav = grid(&[]);
    let rise = f64::from(0.175_f32);
    let tiles = steps(0.175, Some(99));
    let fixed = [block(99, [5., -1., 0.], [10., rise, 10.])];
    let wrong = [block(99, [0., -1., 0.], [5., rise, 10.])];
    let high = [block(99, [5., -1., 0.], [10., 1.5, 10.])];
    let door = [block(100, [4.99, 0., 0.], [5.01, 2.4, 10.])];
    let beam = [block(101, [4.5, 1.96, 3.8], [4.56, 2., 4.2])];
    let mut scene = Scene {
        fixed: &fixed,
        ..tiles.scene(&nav)
    };
    let p = scene.pose(1, [4., 4.]).unwrap();
    let q = scene.pose(2, [6., 4.]).unwrap();
    let up = leg(p, q, Kind::Link(11));
    let down = leg(q, p, Kind::Link(12));
    for walk in [up, down] {
        let report = scene.inspect(walk).unwrap();
        assert_eq!(report.pose, walk.to);
        near(report.max_rise_m, rise, 1e-12);
        scene.active = &door;
        assert!(matches!(
            scene.check(walk),
            Err(Block::Obstacle { solid: 100, .. })
        ));
        scene.active = &[];
    }
    let before = scene.pose(1, [4.8, 4.]).unwrap();
    let survey = scene.inspect(leg(p, before, Kind::Local)).unwrap();
    assert_eq!(survey.pose.at.y, WALK_Y);
    near(survey.bearing_y, rise, 1e-12);
    for obstacles in [&wrong, &high] {
        scene.fixed = obstacles;
        assert!(matches!(
            scene.check(up),
            Err(Block::Obstacle { solid: 99, .. })
        ));
    }
    scene.fixed = &fixed;
    scene.active = &fixed; // even reusing the supporting id cannot open an active box
    assert!(matches!(
        scene.check(up),
        Err(Block::Obstacle { solid: 99, .. })
    ));
    scene.active = &beam;
    assert!(matches!(
        scene.check(up),
        Err(Block::Obstacle { solid: 101, .. })
    ));
    let unbound = steps(0.175, None);
    let scene = Scene {
        fixed: &fixed,
        ..unbound.scene(&nav)
    };
    assert!(matches!(
        scene.check(up),
        Err(Block::Obstacle { solid: 99, .. })
    ));
}

#[test]
fn step_limit_uses_the_delivered_rise_and_never_opens_a_cut_ledge() {
    let nav = grid(&[]);
    let limit = 0.22_f32;
    for rise in [0.175, limit, f32::from_bits(limit.to_bits() + 1), 0.25] {
        let tiles = steps(rise, None);
        let scene = tiles.scene(&nav);
        let p = scene.pose(1, [4.95, 4.]).unwrap();
        let q = scene.pose(2, [5.05, 4.]).unwrap();
        for walk in [leg(p, q, Kind::Link(11)), leg(q, p, Kind::Link(12))] {
            if f64::from(rise) <= 0.22 {
                assert_eq!(scene.check(walk), Ok(walk.to));
            } else {
                assert!(matches!(scene.check(walk), Err(Block::Boundary { .. })));
            }
        }
        let along = scene.pose(1, [4.95, 4.1]).unwrap();
        assert_eq!(scene.check(leg(p, along, Kind::Local)), Ok(along));
    }
}

#[test]
fn separation_reprojects_and_rechecks_incoming_sideways_and_remaining_travel() {
    let nav = grid(&[]);
    for base in [-3., 0.081, 15.] {
        let mut tiles = Tiles::default();
        tiles.rect(1, Mask::Street, [0., 10.], [0., 10.], |_, z| base + z * 0.1);
        let y = f64::from(base);
        let incoming = [block(17, [0.81, y, 2.58], [0.859, y + 2., 2.62])];
        let ahead = [block(18, [1.6, y, 2.56], [1.7, y + 2., 2.62])];
        let mut scene = tiles.scene(&nav);
        let step = street(&scene, [1.125, 2.2], [1.22, 2.2]);
        let next = street(&scene, [1.22, 2.2], [2., 2.2]);
        let candidate = [1.22, 2.245];
        let moved = scene.shove(step, candidate, Some(next)).unwrap();
        assert_eq!(xz(moved.at).to_array(), candidate);
        near(moved.at.y - step.to.at.y, 0.0045, 1e-7);
        scene.active = &incoming;
        assert_eq!(scene.check(step), Ok(step.to));
        assert_eq!(scene.check(leg(step.to, moved, Kind::Local)), Ok(moved));
        assert!(matches!(
            scene.shove(step, candidate, None),
            Err(Block::Obstacle { solid: 17, .. })
        ));
        scene.active = &ahead;
        assert_eq!(scene.check(next), Ok(next.to));
        assert_eq!(scene.shove(step, candidate, None), Ok(moved));
        assert!(matches!(
            scene.shove(step, candidate, Some(next)),
            Err(Block::Obstacle { solid: 18, .. })
        ));
    }
}

#[test]
fn a_tangent_higher_tread_is_not_yet_carrying() {
    // These are sim coordinates in f64. Controller f32 contact has its
    // separate oracle and must not be reconstructed from a rounded sim pose.
    let tiles = steps(0.175, None);
    let nav = grid(&[]);
    let scene = tiles.scene(&nav);
    let contact = 5.0_f64 - 0.35;
    for d in [-1_i64, 0, 1] {
        let x = f64::from_bits(contact.to_bits().wrapping_add_signed(d));
        let p = scene.pose(1, [x, 4.]).unwrap();
        let report = scene.inspect(leg(p, p, Kind::Street)).unwrap();
        let expected = if x + 0.35 > 5. { 0.175 } else { 0. };
        near(report.bearing_y, expected, 1e-8);
        assert_eq!(report.pose.at.y, WALK_Y);
    }
}

#[test]
fn report_the_first_stop_even_when_a_mask_and_a_solid_share_a_triangle() {
    let nav = grid(&[(12, 12)]);
    let tiles = Tiles::level(5.);
    let fixed = [block(11, [4., 4., 3.], [4.01, 8., 3.25])];
    let scene = Scene {
        fixed: &fixed,
        ..tiles.scene(&nav)
    };
    let walk = street(&scene, [1.125, 3.125], [5.125, 3.125]);
    let Err(Block::Masked { fraction, at, .. }) = scene.check(walk) else {
        panic!()
    };
    near(at.x, 3., 1e-8);
    near(fraction, 1.875 / 4., 1e-8);
    let Err(Block::Obstacle {
        solid, at, worst, ..
    }) = scene.check(leg(walk.to, walk.from, Kind::Street))
    else {
        panic!()
    };
    assert_eq!(solid, 11);
    near(at.x, 4.362, 1e-10);
    near(worst.gap_m, 4. - (5. + 1.812), 1e-9);
}
