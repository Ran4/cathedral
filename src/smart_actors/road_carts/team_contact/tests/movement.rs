use super::*;
use bevy::prelude::Vec3;

#[test]
fn flat_entry_half_metre_roll_and_real_stop_preserve_the_host_rig() {
    let floor = Floor::flat();
    let first = straight([10., 20.], [0., -1.], 0.);
    let start = place(&first, &floor);
    close(start.bed.origin, DVec3::new(10., 0., 25.55));
    close(start.horse.origin, DVec3::new(10., 0., 22.12));
    let moved = straight([10., 19.48], [0., -1.], 0.52);
    let mut next = input(&moved, Some(&start));
    next.gait = Gait {
        phase: 0.52 / 1.64,
        walk: 1.,
        clock_s: 0.25,
    };
    let p = attempt(&next, &floor).unwrap();
    for a in p.roll {
        near(a, -1., 1e-10);
    }
    for (i, wheel) in p.wheels_local().into_iter().enumerate() {
        let hub = p.bed.transform().transform_point(wheel.translation);
        assert!(hub.distance(p.wheels[i].hub.as_vec3()) < 1e-5);
        let top = wheel.rotation * Vec3::Y;
        near(top.y as f64, 1_f64.cos(), 1e-6);
        near(top.z as f64, -1_f64.sin(), 1e-6);
    }
    for w in p.wheels {
        near(w.rolled_m, 0.52, 1e-9);
        near(w.slip_m, 0., 1e-9);
    }
    let mut at_rest = input(&moved, Some(&p));
    at_rest.gait = Gait {
        phase: p.gait.phase,
        walk: 0.,
        clock_s: 4.25,
    };
    at_rest.dt_s = 4.;
    at_rest.load = &[CartLoadKind::ClothBolts];
    let halt = attempt(&at_rest, &floor).unwrap();
    assert_eq!(halt.roll, p.roll);
    assert_eq!(halt.bed, p.bed);
    assert_eq!(halt.horse, p.horse);
    assert_eq!(
        halt.load_bounds.map(|v| v.is_some()),
        [false, false, false, true]
    );
    for w in halt.wheels {
        near(w.rolled_m, 0., 0.);
    }
    for l in halt.legs {
        assert!(l.planted);
        near(l.joints[2].origin.y, 0., 1e-10);
    }
    let mut sold = input(&moved, Some(&halt));
    sold.load = &[];
    sold.gait = Gait {
        clock_s: 5.,
        ..halt.gait
    };
    let empty = attempt(&sold, &floor).unwrap();
    assert_eq!(empty.bed, p.bed);
    assert_eq!(empty.roll, p.roll);
    assert!(empty.load_bounds.iter().all(Option::is_none));
    assert_ne!(
        volume(&empty, Part::Head).frame,
        volume(&halt, Part::Head).frame
    );
    let mut changed = 0;
    empty.visit_motion(&halt, |m| {
        if matches!(m.from.part, Part::Load(..)) {
            changed += 1;
            assert_eq!(m.to.extent, Extent::Bound);
        }
    });
    assert_eq!(changed, 1);
}

#[test]
fn wheels_turn_last_and_the_drawbar_remains_pinned_at_both_ends() {
    let path = [[0., 0.], [0., -8.], [6., -8.]];
    let floor = Floor::plane(3., 0.04, -0.02);
    let mut old = place(&trace(&path, [0., -1.], 8.), &floor);
    let mut lateral: f64 = 0.;
    let mut travel = [0.; 2];
    for i in 81..=140 {
        let line = trace(&path, [0., -1.], i as f64 / 10.);
        let p = attempt(&input(&line, Some(&old)), &floor).unwrap();
        let bar = p.drawbar_local();
        let shafts = p.shafts_local();
        let tree = shafts.transform_point(Vec3::new(0., 0.76, 1.34));
        assert!(bar.transform_point(Vec3::NEG_Z * 0.5).distance(tree) < 0.0001);
        assert!(
            bar.transform_point(Vec3::Z * 0.5)
                .distance(Vec3::new(0., 0.68, -1.34))
                < 0.0001
        );
        close((p.shafts[0][0] + p.shafts[1][0]) * 0.5, p.tree);
        near(p.shafts[0][1].distance(p.shafts[1][1]), 0.95, 1e-8);
        for (j, w) in p.wheels.iter().enumerate() {
            lateral = lateral.max(w.sideways_m.abs());
            travel[j % 2] += w.rolled_m * 0.5;
            let turn = p.roll[j % 2] - old.roll[j % 2];
            near((turn + (w.rolled_m - w.slip_m) / 0.52).sin(), 0., 1e-8);
        }
        if i == 115 {
            assert!(p.horse.origin.x > 1.3);
            near(p.bed.origin.x, 0., 1e-9);
            assert!(p.bed.forward().dot(DVec3::NEG_Z) > 0.99);
        }
        old = p;
    }
    assert!(lateral > 0.02);
    assert!(travel[0] > travel[1] + 1.);
}

#[test]
fn ground_arc_is_separate_from_xz_time_and_from_supplied_phase() {
    let floor = Floor::plane(10., 0., -0.18);
    let p = place(&straight([0., 0.], [0., -1.], 0.), &floor);
    let path = straight([0., -0.42], [0., -1.], 0.42);
    let mut f = input(&path, Some(&p));
    f.dt_s = 0.2;
    f.gait = Gait {
        phase: 0.127,
        walk: 0.66,
        clock_s: 111.,
    };
    let q = attempt(&f, &floor).unwrap();
    assert_eq!(q.gait, f.gait);
    near(q.s_m, 0.42, 0.);
    near(xz(q.bed.origin - p.bed.origin).length(), 0.42, 1e-12);
    for w in q.wheels {
        near(w.rolled_m, 0.42 * 1.0_f64.hypot(0.18), 1e-8);
    }
}

fn check_bones(team: &Pose) {
    for (i, l) in team.legs.iter().enumerate() {
        let (a, b) = if i < 2 { (0.59, 0.46) } else { (0.608, 0.483) };
        let [upper, lower, hoof] = l.joints;
        close(upper.point(DVec3::NEG_Y * a), lower.origin);
        close(
            lower.point(DVec3::NEG_Y * b),
            hoof.point(DVec3::new(0., 0.164, 0.035)),
        );
        let joints = team.legs_local()[i];
        let sole = team
            .horse
            .transform()
            .transform_point(joints[2].translation);
        assert!(sole.distance(hoof.origin.as_vec3()) < 0.0001);
    }
}

#[test]
fn four_beat_walk_holds_stance_and_lifts_only_on_return() {
    let floor = Floor::flat();
    let mut prev = None;
    let mut strikes = Vec::new();
    let mut max_lift: f64 = 0.;
    for i in 0..=160 {
        let s = i as f64 * 0.025;
        let line = straight([0., -s], [0., -1.], s);
        let mut f = input(&line, prev.as_ref());
        f.gait = Gait {
            phase: (s / 1.64).fract(),
            walk: 1.,
            clock_s: i as f64 / 84.,
        };
        let p = attempt(&f, &floor).unwrap();
        assert!(p.legs.iter().filter(|l| l.planted).count() >= 2);
        for (j, l) in p.legs.iter().enumerate() {
            near(l.joints[2].origin.y, l.lift_m, 1e-10);
            max_lift = max_lift.max(l.lift_m);
            if let Some(old) = prev.as_ref()
                && l.planted
            {
                if old.legs[j].planted {
                    close(l.joints[2].origin, old.legs[j].joints[2].origin);
                } else {
                    strikes.push(j);
                }
            }
        }
        check_bones(&p);
        prev = Some(p);
    }
    assert!(max_lift > 0.147 && max_lift <= 0.148);
    assert!(strikes.len() >= 8);
    for pair in strikes.windows(2) {
        assert_eq!(pair[1], [3, 2, 0, 1][pair[0]]);
    }
}

#[test]
fn stone_second_bend_has_stance_lock_and_no_stretched_bones() {
    let floor = Floor::plane(11., 0.012, -0.021);
    for offset in [0., 0.125, 0.25, 0.375] {
        let mut prev: Option<Pose> = None;
        let mut phase = offset;
        let mut locked = 0;
        for i in 0..=160 {
            let line = trace(SL, [-1., 0.], 29. + i as f64 * 0.05);
            let mut f = input(&line, prev.as_ref());
            // The horse advances by the midpoint's travel through the bend.
            let (front, back) = (SL[1], SL[2]);
            let tangent = (DVec2::from(back) - DVec2::from(front)).normalize();
            let after = (DVec2::from(SL[3]) - DVec2::from(back)).normalize();
            let elbow = DVec2::from(front).distance(STONE.into())
                + DVec2::from(front).distance(back.into());
            let station = line.last().unwrap().s_m - elbow;
            let point = |s: f64| DVec2::from(back) + if s < 0. { tangent * s } else { after * s };
            let now = (point(station - 0.92) + point(station - 3.32)) * 0.5;
            if let Some(p) = &prev {
                phase = (phase + now.distance(xz(p.horse.origin)) / 1.64).fract();
            }
            f.gait = Gait {
                phase,
                walk: 1.,
                clock_s: i as f64 / 42.,
            };
            let team = attempt(&f, &floor).unwrap();
            check_bones(&team);
            if let Some(p) = &prev {
                for (a, b) in p.legs.iter().zip(team.legs) {
                    if a.planted && b.planted {
                        locked += 1;
                        near(b.drift_m, 0., 1e-9);
                        close(a.joints[2].origin, b.joints[2].origin);
                    }
                }
            }
            prev = Some(team);
        }
        assert!(locked > 250);
    }
}

#[test]
fn river_28_to_31_and_back_include_support_before_entry_and_after_exit() {
    let route = [
        [-353.375, -94.625],
        [-335.875, -93.625],
        [-290.375, -91.125],
        [-213.375, -87.625],
    ];
    // These are analytic comparison strips through measured node heights,
    // not a terrain implementation. Host tests use every final triangle.
    for heights in [
        [0.; 4],
        [0.8, 0.811986, 2.799990, 5.3],
        [0.8, 0.819243, 4.049984, 8.1],
    ] {
        let mut floor = Floor::default();
        for j in 0..3 {
            let x0 = route[j][0];
            let x1 = route[j + 1][0];
            floor.rect(
                1,
                [x0, x1],
                [-110., -80.],
                |x, _| if x == x0 { heights[j] } else { heights[j + 1] },
                [Edge::Shared; 4],
            );
        }
        let start = straight(route[0], [1., 0.], 0.);
        assert_eq!(
            attempt(&input(&start, None), &floor).unwrap_err().reason,
            Reason::MissingPoint
        );
        floor.rect(
            1,
            [-380., route[0][0]],
            [-110., -80.],
            |_, _| heights[0],
            [Edge::Shared; 4],
        );
        floor.rect(
            1,
            [route[3][0], -195.],
            [-110., -80.],
            |_, _| heights[3],
            [Edge::Shared; 4],
        );
        for reverse in [false, true] {
            let mut points = route.to_vec();
            if reverse {
                points.reverse();
            }
            let dx = if reverse { -1. } else { 1. };
            let last = points[3];
            points.push([last[0] + dx * 8., last[1]]);
            for s in [
                0., 1., 4.55, 6.55, 17.53, 22.08, 23.1, 40., 63.1, 68.65, 79., 123., 140.17668,
                147.9,
            ] {
                let p = place(&trace(&points, [dx, 0.], s), &floor);
                assert!(p.bed.forward().x * dx > 0.99);
                for axle in p.axles {
                    near(axle.left.distance(axle.right), 2.2, 1e-8);
                }
                for w in p.wheels {
                    assert!(w.residual_m.abs() < 0.003);
                    assert!(w.contact.gap_m.abs() < 0.005);
                }
            }
        }
    }
}
#[test]
fn wool_gate_needs_road_beyond_the_old_walk_mask_from_the_first_frame() {
    let path = [
        [-24.375, 337.725],
        [-24.375, 323.5],
        [-22., 318.],
        [-16., 315.5],
    ];
    let mut city = Floor::default();
    city.rect(
        1,
        [-35., -10.],
        [310., 339.5],
        |_, _| 8.4,
        [Edge::Shared; 4],
    );
    let first = trace(&path, [0., -1.], 0.);
    let err = attempt(&input(&first, None), &city).unwrap_err();
    assert_eq!(err.part, Part::Tyre(0));
    assert_eq!(err.reason, Reason::MissingPoint);
    // Filling in an explicit outer support is the host's decision. A
    // valid leader alone must not make the unsupported rig appear.
    city.rect(
        1,
        [-35., -10.],
        [339.5, 350.],
        |_, _| 8.4,
        [Edge::Shared; 4],
    );
    let team = place(&first, &city);
    near(team.axles[0].left.z, 342.275, 1e-8);
    near(team.axles[1].right.z, 344.275, 1e-8);
    let at_turn = place(&trace(&path, [0., -1.], 19.5), &city);
    assert!(at_turn.bed.forward().x > 0.1);
}

#[test]
fn drapers_bends_and_stone_return_keep_measured_xz_through_crossfall() {
    // Measured horizontal samples around the LD turn, the DW crossfall
    // extreme and the first DS gate stop. Use the local B tangent planes.
    for (line, s, bed, gradient) in [
        (
            &[[238.5, 146.5], [221.5, 142.5], [191., 156.5]][..],
            17.0_f64.hypot(4.) + 5.07,
            [221.98403302, 142.77795270],
            [-0.01117669, -0.00867146],
        ),
        (
            &[[2., 282.5], [-1., 290.], [-9.5, 293.5]][..],
            3.0_f64.hypot(7.5) + 6.555,
            [-1.92890612, 290.38249075],
            [-0.00702293, -0.08600686],
        ),
        (
            &[[268., 104.5], [300., 98.], [346.625, 94.625]][..],
            32.0_f64.hypot(6.5) + 46.625_f64.hypot(3.375) - 6.,
            [335.10514111, 95.45887719],
            [0., 0.],
        ),
    ] {
        let path = trace(line, [1., 0.], s);
        let tilted = place(&path, &Floor::plane(12., gradient[0], gradient[1]));
        let flat = place(&path, &Floor::flat());
        near(xz(tilted.bed.origin).distance(bed.into()), 0., 0.002);
        near(
            xz(tilted.bed.origin).distance(xz(flat.bed.origin)),
            0.,
            1e-9,
        );
        near(
            xz(tilted.bed.forward())
                .normalize()
                .distance(xz(flat.bed.forward())),
            0.,
            1e-9,
        );
        if bed[0] < 0. {
            assert!(tilted.axles[1].right.y - tilted.axles[1].left.y > 0.17);
        }
    }
}

#[test]
fn long_stone_tallage_straight_does_not_inherit_the_endpoint_chord() {
    let bearing = DVec2::new(-249., -6.5).normalize();
    let at = DVec2::new(-69.81455, 101.45464);
    let fraction = (66. - at.x) / 249.;
    let chord = 16.34110489 + (7.70761452 - 16.34110489) * fraction;
    let floor = Floor::plane(
        16.03507424 - 0.03461524 * at.x - 0.0018198 * at.y,
        0.03461524,
        0.0018198,
    );
    for sign in [-1., 1.] {
        let dir = bearing * sign;
        let team = place(
            &straight((at + 5.55 * dir).to_array(), dir.to_array(), 0.),
            &floor,
        );
        near(team.bed.origin.y - chord, 4.40302, 0.0001);
        for w in team.wheels {
            near(w.residual_m, 0., 1e-8);
        }
    }
}
