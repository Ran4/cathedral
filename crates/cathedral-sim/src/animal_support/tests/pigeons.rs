use super::*;

const BELL: Xz = [24.5, -177.];

#[test]
fn moving_landing_never_tows_the_climb_or_reuses_the_start_floor() {
    let lift = Height {
        y: 1.75,
        rise: 0.80,
    };
    for (a, b, c, delta) in [
        (16.2808932140, 16.1704664444, 15.96889384, -0.2015726044),
        (
            19.2298973673,
            19.0720579559,
            18.7837193587,
            -0.2883385972529,
        ),
    ] {
        let start = hit(STREET, [-1.2, 127.68], a);
        let early = hit(STREET, [-1.2, 130.0296], b);
        let final_goal = hit(STREET, [-1.1786551539, 133.4981409525], c);
        near(c - b, delta, 1e-10);
        let h = |end, t| pigeon_height(start, end, 10, t, lift).unwrap();
        assert_eq!(h(early, 0.10), Height { y: a, rise: 0. });
        for t in [0.19, 0.5, 0.849, 0.85] {
            assert_eq!(h(early, t), h(final_goal, t));
            near(h(final_goal, t).y, a + 1.75, 1e-12);
            near(h(final_goal, t).rise, 0.80, 1e-12);
        }
        near(
            h(final_goal, (0.85 + 3.63) / 2.).y,
            (a + c) * 0.5 + 1.75,
            1e-12,
        );
        let end = 3.45 + 0.018 * 10.;
        assert_eq!(h(final_goal, end), Height { y: c, rise: 0. });
        let last = pigeon_height(start, final_goal, 11, end, lift).unwrap();
        assert!(last.y > c);
        assert_eq!(
            pigeon_height(start, final_goal, 11, 3.45 + 0.018 * 11., lift)
                .unwrap()
                .y,
            c
        );
    }
}
const SPOTS: [Xz; 12] = [
    [0.65, 1.38],
    [-0.49, 1.09],
    [-1.68, 0.83],
    [1.62, 0.61],
    [0.28, 0.38],
    [-0.91, 0.12],
    [0.93, -0.26],
    [-1.84, -0.46],
    [-0.22, -0.63],
    [1.85, -0.97],
    [-1.2, -1.32],
    [0.34, -1.57],
];

fn player(at: Xz, y: f64, speed: f64) -> Player<u32> {
    Player {
        key: KEY,
        body: located(STREET, at, y, 0.902),
        grounded: true,
        flying: false,
        velocity: [0., -speed],
    }
}

#[test]
fn actual_flush_heights_and_only_the_eleven_departing_at_bellstand() {
    for (heights, cue, level) in [
        ([0.; 12], 0.25, 0.),
        (
            [
                16.1525827464,
                16.1675123814,
                16.1807729060,
                16.1933997412,
                16.2042136920,
                16.2165901762,
                16.2352471364,
                16.2437164095,
                16.2516880966,
                16.2672159554,
                16.2808932140,
                16.2911158082,
            ],
            16.4737456886,
            14.35,
        ),
        (
            [
                19.0465934342,
                19.0678851583,
                19.0867573667,
                19.1050264615,
                19.1204219061,
                19.1380273828,
                19.1648204553,
                19.1767214294,
                19.1882420211,
                19.2105334738,
                19.2298973673,
                19.2445979305,
            ],
            19.3982936989,
            17.1,
        ),
    ] {
        let readings: [_; 12] =
            std::array::from_fn(|i| hit(STREET, [SPOTS[i][0], 129. + SPOTS[i][1]], heights[i]));
        let starts = readings.map(|h| {
            let site = Site::Ground(mark(STREET, h.at.xz));
            let pose = place(&pose(site, &[]), &Readings(&readings), &mut []).unwrap();
            assert_eq!(pose.stats.point_queries, 1);
            pose.root.at
        });
        let voice = sound_origin(&starts, 0.25).unwrap();
        near(voice.world_y, cue, 1e-9);
        near(voice.xz[0], -0.0558333333, 1e-9);
        near(voice.xz[1], 128.9333333333, 1e-9);
        let all = SPOTS.map(|[x, z]| WorldPoint::new([BELL[0] + x, BELL[1] + z], level));
        let own = sound_origin(&all[1..], 0.25).unwrap();
        near(own.xz[0], 24.38, 1e-12);
        near(own.xz[1], -177.1981818182, 1e-9);
        near(own.world_y, level + 0.25, 1e-12);
        assert_ne!(own, sound_origin(&all, 0.25).unwrap());
    }
    assert!(sound_origin(&[], 0.25).is_err());
}

#[test]
fn walk_sprint_and_altitude_are_relative_to_an_accessible_layer() {
    for level in [0., 14.35, 17.1] {
        let bird = hit(STREET, [24.78, -176.62], level);
        let approach = |d, speed| player([24.78, -176.62 + d], level, speed);
        let check = |p| pigeon(bird, false, p, Passage::Shared, None).unwrap();
        assert!(!check(approach(1.21, 8.)).unwrap().step_aside);
        assert!(check(approach(1.19, 8.)).unwrap().step_aside);
        assert!(!check(approach(1.19, 9.)).unwrap().flush);
        assert!(check(approach(1.69, 12.)).unwrap().flush);
        assert!(!check(approach(1.71, 12.)).unwrap().flush);
        assert!(!check(approach(1.19, -12.)).unwrap().flush);
        let p = approach(1.19, 12.);
        assert!(
            !pigeon(bird, true, p, Passage::Shared, None)
                .unwrap()
                .unwrap()
                .flush
        );
        assert!(
            check(Player {
                grounded: false,
                ..p
            })
            .is_none()
        );
        assert!(check(Player { flying: true, ..p }).is_none());
        let bridge = located(ABOVE, p.body.at.xz, level + 6., 0.902);
        assert!(check(Player { body: bridge, ..p }).is_none());
        for h in [0.799, 0.8, 1.099, 1.1] {
            let at = Player {
                body: located(STREET, p.body.at.xz, level, h),
                ..p
            };
            assert_eq!(check(at).is_some(), (0.8..1.1).contains(&h));
        }
    }
}

#[test]
fn a_previous_frame_cannot_sweep_from_another_load_or_another_floor() {
    let bird = hit(STREET, [0.65, 130.38], 16.1525827464);
    let p = player([0.65, 129.4], 16.20, 12.);
    let prev = player([0.65, 130.6], 16.14, 12.);
    let swept = |old| {
        pigeon(
            bird,
            false,
            p,
            Passage::Shared,
            Some((old, Passage::Shared)),
        )
        .unwrap()
        .unwrap()
    };
    assert!(swept(prev).flush);
    assert!(
        !swept(Player {
            key: SampleKey { load: 4, ..KEY },
            ..prev
        })
        .flush
    );
    assert!(
        !swept(Player {
            body: located(ABOVE, prev.body.at.xz, 25., 0.902),
            ..prev
        })
        .flush
    );
    assert!(!swept(player([0.65, 132.4], 16., 12.)).flush);
}

#[test]
fn own_offer_visible_grips_and_nearest_in_space_from_the_birds_head() {
    for level in [0., 14.35, 17.1] {
        let bird = hit(STREET, [25.15, -175.62], level);
        let p = player(bird.at.xz, level, 0.);
        let own = p.offered_loaf().unwrap().unwrap();
        near(own.at.world_y, level + 1.252, 1e-12);
        assert!(
            Player { flying: true, ..p }
                .offered_loaf()
                .unwrap()
                .is_none()
        );
        let low = located(STREET, [25.65, -175.62], level, 0.24);
        let bridge = located(ABOVE, bird.at.xz, level + 5., 0.24);
        let far = located(STREET, [24.5, -171.79], level, 0.5);
        let choose = |a: &[Located<u32>]| {
            let items: Vec<_> = a.iter().map(|&p| (p, Passage::Shared)).collect();
            nearest_loaf(bird, BELL, &items).unwrap()
        };
        assert_eq!(choose(&[own, bridge, low, low]), Some(2));
        assert_eq!(choose(&[bridge, far]), None);
        for h in [0.049, 0.05, 2.2, 2.201] {
            assert_eq!(
                choose(&[located(STREET, BELL, level, h)]).is_some(),
                (0.05..=2.2).contains(&h)
            );
        }
    }
}

#[test]
fn bold_foot_keeps_its_authored_lift_through_build_scale() {
    let mut scene = Yard::default();
    scene.patch(STREET, [20., -180.], [28., -170.], |_| 14.35);
    let feet = [
        Foot {
            joint_y: 0.005,
            sole_y: 0.005 - 0.0045,
            ..foot(0, [-0.026, 0.])
        },
        Foot {
            phase: Phase::Raised { lift_local: 0.029 },
            joint_y: 0.005,
            sole_y: 0.005 - 0.022 - 0.004,
            ..foot(1, [0.026, 0.])
        },
    ];
    let input = PoseInput {
        scale: 1.14,
        ..pose(Site::Ground(mark(STREET, [25.15, -175.62])), &feet)
    };
    let mut out = [None; 2];
    place(&input, &scene, &mut out).unwrap();
    let [a, b] = out.map(Option::unwrap);
    assert!(a.lock.is_some() && b.lock.is_none());
    near(b.joint.world_y - a.joint.world_y, 0.029 * 1.14, 1e-12);
    let measured = b.measure(b.sole, b.bearing).unwrap();
    near(measured.gap_m, 0.008 * 1.14, 1e-12);
    assert_eq!(measured.error_m, 0.);
}
