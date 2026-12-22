use super::*;

fn paws() -> [Foot<u32>; 4] {
    std::array::from_fn(|i| {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let (origin, at, a, b) = if i < 2 {
            (
                [side * 0.088, 0.445, -0.235],
                [side * 0.088, -0.240],
                0.19_f64.hypot(0.02),
                0.225_f64.hypot(0.025),
            )
        } else {
            (
                [side * 0.090, 0.455, 0.255],
                [side * 0.090, 0.291],
                0.17_f64.hypot(0.07),
                0.255_f64.hypot(0.106),
            )
        };
        Foot {
            joint_y: 0.030,
            sole_y: 0.001,
            reach: Some(Reach {
                origin,
                min: (a - b).abs(),
                max: a + b - 0.0001,
            }),
            ..foot(i as u32, at)
        }
    })
}

#[test]
fn neutral_reach_and_actual_bearing_at_48_a_and_69_b() {
    // Measured point profiles. Independent of the body's neutral pose
    // and of the two-link calculation under test.
    let feet = paws();
    for (root, forward, y, marks, worst, margin) in [
        (
            [-91.875, 220.125],
            [-0.8064049959, 0.5913636636],
            12.0338989739,
            [
                [-92.1205772014, 12.0227872109, 220.1959636396],
                [-92.0164971966, 12.0198367523, 220.3378909189],
                [-91.6935588759, 12.0506571989, 219.8803367243],
                [-91.5871134165, 12.0476166568, 220.0254896235],
            ],
            1,
            -0.0117569938,
        ),
        (
            [-57.419117645, 225.16176471],
            [0.9035018416, 0.4285842067],
            14.8849995491,
            [
                [-57.2399926132, 14.8713694592, 225.3441330817],
                [-57.1645617928, 14.8765504491, 225.1851167575],
                [-57.7206092595, 14.8956781903, 225.1183618716],
                [-57.6434641023, 14.9010657928, 224.9557315401],
            ],
            0,
            -0.0113248914,
        ),
    ] {
        let mut points = vec![hit(STREET, root, y)];
        points.extend(marks.map(|[x, y, z]| hit(STREET, [x, z], y)));
        let input = PoseInput {
            forward,
            ..pose(Site::Ground(mark(STREET, root)), &feet)
        };
        let mut out = [None; 4];
        let placed = place(&input, &Readings(&points), &mut out).unwrap();
        assert_eq!(placed.stats.point_queries, 5);
        let short = placed.shortest.unwrap();
        assert_eq!(short.id, worst);
        near(short.margin_m, margin, 2e-8);
        for (f, [x, y, z]) in out.into_iter().zip(marks) {
            let f = f.unwrap();
            near(f.joint.xz[0], x, 1e-8);
            near(f.joint.xz[1], z, 1e-8);
            near(f.joint.world_y, y + 0.030, 1e-10);
            near(f.sole.world_y, y + 0.001, 1e-10);
            let d = f.measure(f.sole, f.bearing).unwrap();
            near(d.gap_m, 0.001, 1e-12);
            assert_eq!(d.slide_m, 0.);
            assert_eq!(d.error_m, 0.);
        }
    }
}

#[test]
fn hold_is_world_locked_across_root_motion_and_invalidated_by_reload() {
    let world = Yard::flat(0.);
    let mut feet = paws();
    let mut out = [None; 4];
    let input = pose(Site::Ground(mark(STREET, [0., 0.])), &feet);
    let placed = place(&input, &world, &mut out).unwrap();
    near(placed.shortest.unwrap().margin_m, 0.00230424081, 1e-11);
    let first = out;
    for (i, p) in first.iter().enumerate() {
        feet[i].phase = Phase::Hold(p.unwrap().lock.unwrap());
    }
    let mut moved = pose(Site::Ground(mark(STREET, [0.05, 0.02])), &feet);
    moved.key.sequence += 1;
    moved.forward = NORTH;
    let next = place(&moved, &world, &mut out).unwrap();
    assert_eq!(next.stats.point_queries, 1);
    for (now, old) in out.iter().zip(first) {
        let f = now.unwrap();
        assert_eq!(f.joint, old.unwrap().joint);
        assert_ne!(f.local_joint, old.unwrap().local_joint);
        let returned = next.world(f.local_joint).unwrap();
        near(returned.xz[0], f.joint.xz[0], 1e-12);
    }
    for key in [
        SampleKey { load: 8, ..KEY },
        SampleKey { model: 55, ..KEY },
        SampleKey { animal: 10, ..KEY },
        SampleKey {
            sequence: 100,
            ..KEY
        },
    ] {
        moved.key = key;
        let f = place(&moved, &world, &mut out).unwrap_err();
        assert_eq!((f.contact, f.problem), (Some(0), Problem::StaleSample));
        assert_eq!(out, [None; 4]);
    }
}

#[test]
fn slope_normal_slip_and_swing_are_not_a_second_plant() {
    let mut world = Yard::default();
    world.patch(STREET, [-8., -8.], [8., 8.], |[x, z]| {
        3. + 0.04 * x - 0.02 * z
    });
    let mut feet = paws();
    feet[2].phase = Phase::Swing { lift_local: 0.073 };
    let mut input = pose(Site::Ground(mark(STREET, [5., -2.])), &feet);
    input.scale = 0.72;
    let mut out = [None; 4];
    let p = place(&input, &world, &mut out).unwrap();
    near(p.root.at.world_y, 3.24, 2e-7);
    let flight = out[2].unwrap();
    assert!(flight.lock.is_none());
    near(flight.lift_m, 0.073 * 0.72, 1e-12);
    let f = out[0].unwrap();
    near(f.local_normal[0] / f.local_normal[1], -0.04, 1e-7);
    near(f.local_normal[2] / f.local_normal[1], 0.02, 1e-7);
    let actual = WorldPoint::new([f.sole.xz[0] + 0.03, f.sole.xz[1]], f.sole.world_y);
    assert_eq!(f.measure(actual, f.bearing), Err(Problem::InvalidValue));
    let true_floor = world.point_on(STREET, actual.xz).unwrap().into();
    let deviation = f.measure(actual, true_floor).unwrap();
    near(deviation.slide_m, 0.03, 1e-12);
    near(deviation.error_m, -0.0012, 1e-8);
    assert!(deviation.gap_m < 0.);
}
