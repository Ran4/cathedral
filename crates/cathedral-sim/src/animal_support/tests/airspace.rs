use super::*;

#[test]
fn wholly_buried_is_blocked_but_the_same_path_under_a_real_deck_is_clear() {
    let area = rectangle([-2., -2.], [2., 2.]);
    let line = Curve::linear(
        WorldPoint::new([-1., 0.], 1.),
        WorldPoint::new([1., 0.], 1.),
        2.,
    )
    .unwrap();
    let input = flight(line, BIRD);
    let mut scene = Yard::default();
    let mut scratch = Scratch::default();
    for depth in [8.179, 10.238] {
        let top = 1.22 + depth;
        scene.volumes = vec![earth(17, &area, top)];
        let f = in_air(&input, &scene, &mut scratch).unwrap_err();
        assert_eq!((f.leg, f.fraction), (Some(4), 0.));
        let Problem::Blocked {
            solid: id,
            worst,
            occupied,
            ..
        } = f.problem
        else {
            panic!("{f:?}")
        };
        assert_eq!((id, worst.part), (17, 1));
        near(worst.gap_m, -depth - 0.22, 1e-12);
        near(occupied, 1., 1e-12);
        scene.volumes = vec![solid(17, &area, top - 0.25, top)];
        let ok = in_air(&input, &scene, &mut scratch).unwrap();
        near(ok.report.closest.unwrap().gap_m, depth - 0.25, 1e-12);
        assert_eq!(ok.report.stats.point_queries, 0);
        assert_eq!(ok.report.stats.part_pairs, 3);
        assert_eq!(ok.report.stats.scratch_bytes, scratch.buffer_bytes());
    }
    scene.known = false;
    assert_eq!(
        in_air(&input, &scene, &mut scratch).unwrap_err().problem,
        Problem::UnknownVolume
    );
}

#[test]
fn a_wingtip_can_meet_a_narrow_beam_between_two_clear_samples() {
    let beam = rectangle([0.38, 0.12], [0.40, 0.13]);
    let mut world = Yard::default();
    world.volumes.push(solid(7, &beam, 1.10, 1.22));
    let line = Curve::linear(
        WorldPoint::new([0., 1.], 1.),
        WorldPoint::new([0., -1.], 1.),
        1.,
    )
    .unwrap();
    let mut scratch = Scratch::default();
    let mut input = flight(
        line,
        Body {
            parts: &BIRD.parts[..1],
            scale: 1.,
        },
    );
    assert!(
        in_air(&input, &world, &mut scratch)
            .unwrap()
            .report
            .closest
            .is_none()
    );
    input.body = BIRD;
    let f = in_air(&input, &world, &mut scratch).unwrap_err();
    assert!(matches!(
        f.problem,
        Problem::Blocked {
            solid: 7,
            part: 3,
            ..
        }
    ));
    near(f.fraction, (1. - 0.13 - 0.05) / 2., 1e-12);
    input.curve = line.reversed();
    let back = in_air(&input, &world, &mut scratch).unwrap_err();
    near(back.fraction, (1. + 0.12 - 0.08) / 2., 1e-12);
    let retained = scratch.buffer_bytes();
    assert_eq!(in_air(&input, &world, &mut scratch).unwrap_err(), back);
    assert_eq!(scratch.buffer_bytes(), retained);
}

#[test]
fn cubic_dip_reports_true_station_depth_and_union_duration() {
    let floor = rectangle([-2., -2.], [2., 2.]);
    let mut world = Yard::default();
    world.volumes = vec![earth(19, &floor, 3.), earth(13, &floor, 3.)];
    // y(t) = 3 + (t - 5/16)^2 - 0.0001. All quarter stations clear.
    let knot = |t: f64| CurvePoint {
        at: WorldPoint::new([t, 0.], 3. + (t - 0.3125).powi(2) - 0.0001),
        velocity: [1., 2. * (t - 0.3125), 0.],
    };
    let curve = Curve::hermite(knot(0.), knot(1.), 1.).unwrap();
    for i in 0..=4 {
        assert!(curve.sample(i as f64 / 4.).unwrap().at.world_y > 3.);
    }
    let input = flight(curve, BIRD);
    let mut scratch = Scratch::default();
    let f = in_air(&input, &world, &mut scratch).unwrap_err();
    let Problem::Blocked {
        solid,
        worst,
        occupied,
        ..
    } = f.problem
    else {
        panic!("{f:?}")
    };
    assert_eq!(solid, 13);
    near(f.fraction, 0.3025, 1e-11);
    near(worst.fraction, 0.3125, 1e-11);
    near(worst.gap_m, -0.0001, 1e-11);
    near(occupied, 0.02, 1e-11);
    world.volumes.reverse();
    assert_eq!(in_air(&input, &world, &mut scratch).unwrap_err(), f);
}

#[test]
fn limiting_point_can_be_inside_a_sloping_triangle_edge() {
    let wedge = [[-1., -1.], [-1., 1.], [1., -1.]];
    let mut world = Yard::default();
    let cap = Plane {
        origin: WorldPoint::new([0., 0.], 3.),
        gradient: [1., 0.],
    };
    world.volumes.push(Solid {
        id: 33,
        footprint: &wedge,
        top: cap,
        lower: Lower::Earth,
    });
    let body = Body {
        parts: &[Part {
            id: 14,
            min: [-0.25, 0., -0.125],
            max: [0.25, 0.1, 0.125],
        }],
        scale: 1.,
    };
    let stationary = |y| {
        let at = WorldPoint::new([0., 0.], y);
        flight(Curve::linear(at, at, 1.).unwrap(), body)
    };
    // Top = 3+x, x+z <= 0. Maximum over the clipped footprint is at
    // (0.125,-0.125), neither a wedge nor a box corner.
    let mut scratch = Scratch::default();
    let gap = |y, scratch: &mut Scratch| {
        in_air(&stationary(y), &world, scratch)
            .unwrap()
            .report
            .closest
            .unwrap()
            .gap_m
    };
    near(gap(3.2, &mut scratch), 0.075, 1e-12);
    assert_eq!(gap(3.125, &mut scratch), 0.);
    let f = in_air(&stationary(3.12), &world, &mut scratch).unwrap_err();
    assert!(matches!(
        f.problem,
        Problem::Blocked {
            solid: 33,
            part: 14,
            ..
        }
    ));
}

#[test]
fn thin_underside_and_headroom_change_on_the_approach() {
    let area = rectangle([-2., -2.], [2., 2.]);
    let bottom = Plane {
        origin: WorldPoint::new([0., 0.], 2.),
        gradient: [-0.5, 0.],
    };
    let mut world = Yard::default();
    world.volumes.push(Solid {
        id: 20,
        footprint: &area,
        top: Plane::level(4.),
        lower: Lower::Underside(bottom),
    });
    let line = Curve::linear(
        WorldPoint::new([-1., 0.], 1.6),
        WorldPoint::new([1., 0.], 1.6),
        1.,
    )
    .unwrap();
    let input = flight(line, BIRD);
    let f = in_air(&input, &world, &mut Scratch::default()).unwrap_err();
    // Right wing reaches x=0.42 ahead of the root. The centre is still clear.
    near(f.fraction, (1. + 2. * (2. - 1.79) - 0.42) / 2., 1e-12);
    assert!(matches!(
        f.problem,
        Problem::Blocked {
            solid: 20,
            part: 3,
            ..
        }
    ));
}

#[test]
fn rotation_covers_intermediate_extrema_and_rejects_bad_shapes() {
    let p = BIRD.parts[2];
    let across = p.yaw_envelope(std::f64::consts::PI).unwrap();
    near(across.max[2], 0.42_f64.hypot(0.08), 1e-12);
    let below = p.yaw_envelope(-std::f64::consts::PI).unwrap();
    near(below.min[2], -0.42_f64.hypot(0.08), 1e-12);
    let pin = rectangle([-0.01, 0.35], [0.01, 0.36]);
    let at = WorldPoint::new([0., 0.], 1.);
    let mut input = flight(Curve::linear(at, at, 0.5).unwrap(), BIRD);
    let mut world = Yard::default();
    world.volumes.push(solid(7, &pin, 1., 1.5));
    let mut scratch = Scratch::default();
    in_air(&input, &world, &mut scratch).unwrap();
    input.turn_rad = std::f64::consts::PI;
    assert!(matches!(
        in_air(&input, &world, &mut scratch).unwrap_err().problem,
        Problem::Blocked { solid: 7, .. }
    ));
    let concave = [[0., 0.], [0.05, 0.01], [0.1, 0.], [0.1, 0.1], [0., 0.1]];
    let malformed = Yard {
        volumes: vec![solid(44, &concave, 1., 2.)],
        ..Yard::default()
    };
    assert_eq!(
        in_air(&input, &malformed, &mut scratch)
            .unwrap_err()
            .problem,
        Problem::InvalidSolid(44)
    );
    assert_eq!(Curve::linear(at, at, 0.), Err(Problem::InvalidCurve));
    assert_eq!(input.curve.sample(f64::NAN), Err(Problem::InvalidCurve));
}
