use super::*;

#[test]
fn petronels_two_metre_record_and_nine_individual_door_approaches() {
    // Measured on 29-30. Feeding spatial length to the existing two
    // metre trail gate would drop a valid leader sample on both slopes.
    let a = [-317.90210926566283, -92.63747853108038];
    let b = [-315.90512140629204, -92.52775392342264];
    for (x, y, length) in [
        (0., 0., 2.),
        (1.5847297502, 1.7151736974, 2.00425),
        (2.0682858163, 2.2799516843, 2.01117),
    ] {
        let r = relation(
            located(STREET, a, x, 0.91),
            located(STREET, b, y, 0.91),
            Passage::Shared,
        )
        .unwrap();
        near(r.plan_m, 2., 1e-12);
        near(r.spatial_m, length, 1e-5);
        if y > x {
            assert!(r.spatial_m > 2.);
        }
    }
    let mut scene = Yard::default();
    scene.street_mask = true;
    scene.patch(STREET, [-355., -105.], [-90., 65.], |_| 0.);
    let mut scratch = Scratch::default();
    for (node, from, scale, length) in [
        (1032, [-317.72, -95.9], 1., 1.7276139615),
        (1043, [-313.74, -72.08], 0.89, 2.048230944),
        (3862, [-339.88, 35.1], 0.96, 1.5052076269),
        (2151, [-279.12, 53.61], 0.92, 1.505074749),
        (2402, [-251.72, 18.51], 0.98, 1.2050933574),
        (777, [-231.625, 2.], 0.86, 1.625),
        (2403, [-183.8, 2.16], 0.94, 1.5056061902),
        (3553, [-108.17, 13.85], 0.9, 1.5025478362),
        (3784, [-116.3, 33.04], 0.99, 1.4959445177),
    ] {
        let to = nav().node_xz(node);
        let forward = super::super::geometry::sub(to, from);
        let legs = [Leg {
            forward,
            ..leg(0, to)
        }];
        let body = Body {
            parts: &[Part {
                id: 1,
                min: [-0.23, 0.131, -0.39],
                max: [0.23, 0.643, 0.45],
            }],
            scale,
        };
        let checked = sweep(
            Track {
                forward,
                ..track(from, &legs)
            },
            &body,
            &scene,
            &mut scratch,
        )
        .unwrap();
        near(checked.plan_m, length, 1e-9);
        assert_eq!(checked.end.at.xz, to);
        assert_eq!(checked.report.stats.masks, 1);
    }
}

#[test]
fn four_hooves_at_3862_and_one_sound_at_the_transformed_snout() {
    let door = nav().node_xz(3862);
    let forward = [0.9998620609739106, 0.0166090043351139];
    let scale = 0.96;
    let hooves = [
        [-0.116, -0.228],
        [0.116, -0.228],
        [-0.116, 0.265],
        [0.116, 0.265],
    ];
    let at = [
        [-338.1543006134, 35.0172907398],
        [-338.1579997708, 35.2399800180],
        [-338.6275153296, 35.0094300302],
        [-338.6312144870, 35.2321193084],
    ];
    let feet: [_; 4] = std::array::from_fn(|i| {
        let [x, z] = hooves[i];
        Foot {
            joint_y: 0.067,
            reach: Some(Reach {
                origin: [x, 0.335, z],
                min: 0.158 - 0.135,
                max: 0.158 + 0.135,
            }),
            ..foot(i as u32, [x, z])
        }
    });
    let input = PoseInput {
        forward,
        scale,
        ..pose(Site::Ground(mark(STREET, door)), &feet)
    };
    for (ground, y, margin, nose) in [
        (0., [0.; 4], 0.024, 0.3744),
        (
            1.9968437638,
            [2.0071939078, 2.0091205707, 1.9827593490, 1.9846519379],
            0.0099155851,
            2.3712437638,
        ),
        (
            3.9559354475,
            [3.9748621115, 3.9776612019, 3.9308882463, 3.9336430282],
            -0.0010472012,
            4.3303354475,
        ),
    ] {
        let mut points = vec![hit(STREET, door, ground)];
        for i in 0..4 {
            points.push(hit(STREET, at[i], y[i]));
        }
        let mut out = [None; 4];
        let posed = place(&input, &Readings(&points), &mut out).unwrap();
        near(posed.shortest.unwrap().margin_m, margin, 1e-9);
        let sound = posed.world([0., 0.39, -0.56]).unwrap();
        near(sound.xz[0], -337.837474156, 1e-9);
        near(sound.xz[1], 35.1339290007, 1e-9);
        near(sound.world_y, nose, 1e-10);
        assert_eq!(posed.stats.point_queries, 5);
    }
}

#[test]
fn eight_colonies_keep_their_voices_separate_from_actual_rat_steps() {
    for (i, (xz, a, b)) in [
        ([-294., 220.], 4.516734, 8.821667),
        ([-214., -255.], 2.8, 3.8),
        ([-296., -229.], 2.059885, 2.942933),
        ([-275., -330.], 1.898167, 2.582),
        ([-213.5, -400.], 1.602570, 2.101728),
        ([-155., 17.], 9.078088, 11.930233),
        ([252., 234.], 14.359623, 10.536598),
        ([-14., 249.], 11.95, 14.15),
    ]
    .into_iter()
    .enumerate()
    {
        for y in [0., a, b] {
            let sound = fixture(i as u32, Kind::Sound, WorldPoint::new(xz, y));
            assert_eq!(sound.sound(sound.key).unwrap().xz, xz);
            assert!(Site::<u32>::Fixed(sound).resolve(&Readings(&[])).is_err());
        }
    }
    assert!(!nav().is_walkable(-155., 17.));
    let rat = nav().node_xz(522);
    assert_eq!(rat, [-158.375, 15.125]);
    assert!(nav().is_walkable(rat[0], rat[1]));
    for (y, actor) in [
        (0., 0.),
        (1.6025698056, 1.6060784077),
        (2.1017276944, 2.1040887327),
    ] {
        let at = located(STREET, [-213.5, -400.], y, 0.);
        let near = |floor, dz, h| {
            relation(
                at,
                located(floor, [-213.5, -400. + dz], actor, h),
                Passage::Shared,
            )
            .unwrap()
        };
        assert!(near(STREET, 1.7, 0.902).rat_near(true));
        assert!(near(STREET, 2.5, 2.5).rat_near(true));
        assert!(!near(STREET, 2.501, 0.902).rat_near(true));
        assert!(!near(STREET, 1.7, 2.501).rat_near(true));
        assert!(!near(ABOVE, 1.7, 0.902).rat_near(true));
        assert!(!near(STREET, 1.7, 0.902).rat_near(false));
    }
}

#[test]
fn small_feet_grooming_and_tail_tip_follow_their_own_contact_phase() {
    let mut scene = Yard::default();
    scene.patch(STREET, [-160., 12.], [-156., 17.], |[x, _]| {
        8.768782 + 0.096 * (x + 158.375)
    });
    let on = Site::Ground(mark(STREET, nav().node_xz(522)));
    // Rig +X along the rat and +Z sideways, in its existing local units.
    let feet = [
        Foot {
            phase: Phase::Raised { lift_local: 0.020 },
            ..foot(0, [0.05, 0.031])
        },
        Foot {
            phase: Phase::Swing { lift_local: 0.014 },
            ..foot(1, [0.05, -0.031])
        },
        foot(2, [-0.075, 0.037]),
        foot(3, [-0.075, -0.037]),
        Foot {
            joint_y: 0.0011,
            sole_y: 0.00055,
            ..foot(4, [-0.147 - 0.28 * 0.9, 0.])
        },
    ];
    let mut out = [None; 5];
    let p = place(&pose(on, &feet), &scene, &mut out).unwrap();
    let [a, b, c, d, tail] = out.map(Option::unwrap);
    assert!(a.lock.is_none() && b.lock.is_none() && c.lock.is_some() && d.lock.is_some());
    near(a.lift_m, 0.020, 1e-12);
    near(b.lift_m, 0.014, 1e-12);
    assert!(tail.joint.world_y < p.root.at.world_y - 0.03);
    near(
        tail.measure(tail.sole, tail.bearing).unwrap().gap_m,
        0.00055,
        1e-12,
    );
    let bad = [feet[0], feet[0]];
    let err = place(&pose(on, &bad), &scene, &mut out).unwrap_err();
    assert_eq!(err.problem, Problem::InvalidContact);
    assert_eq!(out, [None; 5]);
}
