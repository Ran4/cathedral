use super::*;

// Rank zero in each of the three working yards, before any lift.
type Route = [(f64, Xyz); 6];
const COSWALD: Route = [
    (0., [40.45, 54.01, 80.95]),
    (1.2, [44.45, 51.21, 87.95]),
    (8., [115., 31., 99.]),
    (15., [201., 20., 104.]),
    (18., [227., 7.5, 98.]),
    (20., [229.05, 0.012, 89.4]),
];
const SHAMBLES: Route = [
    (0., [27.7, 54.01, 80.95]),
    (1.2, [23.7, 51.21, 87.95]),
    (12., [-91., 31., 143.5]),
    (26., [-246., 26., 202.]),
    (30., [-282., 9., 215.]),
    (32., [-296.2, 0.024, 219.]),
];
const MAREN: Route = [
    (0., [27.7, 54.01, 80.95]),
    (1.2, [23.7, 51.21, 87.95]),
    (7., [-39., 34., 84.]),
    (36., [-205., 28., -200.]),
    (40., [-218., 9., -243.]),
    (42., [-218.45, 0.024, -257.8]),
];
const COS_A: [f64; 6] = [16.4, 16.4, 15.830552, 14.2037963093, 14.2, 14.2000020268];
const COS_B: [f64; 6] = [
    19.4,
    19.4,
    17.2051308889,
    12.158292352,
    12.15,
    12.1499977115,
];

fn lifted(route: Route, heights: [f64; 6]) -> [(f64, WorldPoint); 6] {
    std::array::from_fn(|i| {
        let (t, [x, y, z]) = route[i];
        (t, WorldPoint::new([x, z], y + heights[i]))
    })
}

#[test]
fn all_six_knots_keep_time_xz_and_shared_velocities_both_ways() {
    for (route, a, b) in [
        (COSWALD, COS_A, COS_B),
        (
            SHAMBLES,
            [
                16.4,
                16.4,
                14.215620244,
                6.3378183342,
                4.9230564444,
                4.4352056414,
            ],
            [
                19.4,
                19.4,
                16.9885471149,
                11.598776432,
                9.5739957778,
                8.6464858025,
            ],
        ),
        (
            MAREN,
            [16.4, 16.4, 16.4, 3.5608333333, 2.8, 2.8],
            [19.4, 19.4, 19.4, 5.4571944444, 3.8, 3.8],
        ),
    ] {
        let local = route[5].1[1] - route[4].1[1];
        let flat = raven_path(lifted(route, [0.; 6]), local).unwrap();
        for levels in [[0.; 6], a, b] {
            let line = lifted(route, levels);
            let curves = raven_path(line, local).unwrap();
            near(curves.iter().map(Curve::duration_s).sum(), line[5].0, 1e-12);
            for (i, c) in curves.iter().enumerate() {
                let from = c.sample(0.).unwrap();
                let to = c.sample(1.).unwrap();
                assert_eq!((from.at, to.at), (line[i].1, line[i + 1].1));
                if i > 0 {
                    let before = curves[i - 1].sample(1.).unwrap();
                    for k in 0..3 {
                        near(from.velocity[k], before.velocity[k], 1e-12);
                    }
                }
                for t in [0., 0.17, 0.5, 0.82, 1.] {
                    let forward = c.sample(t).unwrap();
                    let back = c.reversed().sample(1. - t).unwrap();
                    assert_eq!(forward.at.xz, flat[i].sample(t).unwrap().at.xz);
                    for k in 0..3 {
                        near(forward.at.xyz()[k], back.at.xyz()[k], 1e-12);
                        near(forward.velocity[k], -back.velocity[k], 1e-12);
                    }
                }
            }
        }
    }
}

#[test]
fn coswald_endpoints_alone_bury_the_approach_for_several_seconds() {
    let area = rectangle([185., 75.], [242., 115.]);
    let mut scratch = Scratch::default();
    for (levels, first, duration, depth) in [
        (COS_A, 16.333594, 3.45630, 6.75002),
        (COS_B, 16.750932, 2.98552, 4.76270),
    ] {
        // A constant local top over the approach, compared against an
        // independent 20 ms survey on raw H. No endpoint-only sampling.
        let scene = Yard {
            volumes: vec![earth(146, &area, levels[4])],
            ..Yard::default()
        };
        let ends = [levels[0], 0., 0., 0., 0., levels[5]];
        let bad = raven_path(lifted(COSWALD, ends), -7.488).unwrap();
        let mut under = 0.;
        let mut low = 0_f64;
        for i in [3, 4] {
            let input = Flight {
                index: i,
                ..flight(bad[i], BIRD)
            };
            let f = in_air(&input, &scene, &mut scratch).unwrap_err();
            let Problem::Blocked {
                worst, occupied, ..
            } = f.problem
            else {
                panic!("{f:?}")
            };
            if i == 3 {
                near(15. + f.fraction * 3., first, 0.005);
            }
            under += occupied * input.curve.duration_s();
            low = low.min(worst.gap_m);
        }
        near(under, duration, 0.005);
        near(low, -depth, 0.001);
        let full = raven_path(lifted(COSWALD, levels), -7.488).unwrap();
        for i in [3, 4] {
            for c in [full[i], full[i].reversed()] {
                let report = in_air(&flight(c, BIRD), &scene, &mut scratch)
                    .unwrap()
                    .report;
                assert!(report.closest.unwrap().gap_m > 0.011);
            }
        }
    }
}

#[test]
fn own_perch_paving_hop_and_nest_voice_are_separate_world_points() {
    let mut line = lifted(COSWALD, COS_A);
    let mut scene = Yard::default();
    let seat = fixture(10, Kind::Rail, line[0].1);
    let mut voice = fixture(10, Kind::Sound, WorldPoint::new([34., 75.], 46. + 16.4));
    voice.key.outlet = 2;
    near(
        seat.at.world_y - voice.sound(voice.key).unwrap().world_y,
        8.01,
        1e-12,
    );
    assert_eq!(voice.sound(seat.key), Err(Problem::WrongAnchor));
    scene.patch(STREET, [225., 87.], [232., 94.], |[_, z]| {
        14.212 + 0.02 * (z - 89.4)
    });
    let target = Site::Ground(mark(STREET, line[5].1.xz));
    line[5].1 = target.resolve(&scene).unwrap().at;
    let curves = raven_path(line, -7.488).unwrap();
    let mut scratch = Scratch::default();
    for (curve, end) in [
        (curves[0].reversed(), Site::Fixed(seat)),
        (curves[4], target),
    ] {
        let input = Flight {
            ends: [End::Free, End::Supported(end)],
            fraction: 1.,
            ..flight(curve, BIRD)
        };
        let air = in_air(&input, &scene, &mut scratch).unwrap();
        assert_eq!(air.ends[1].unwrap().at, air.sample.at);
    }
    let from = line[5].1;
    let inward = super::super::geometry::unit([0.65, 2.2]).unwrap();
    let xz = super::super::geometry::add(from.xz, inward, 0.35);
    let finish = Site::Ground(mark(STREET, xz));
    let to = finish.resolve(&scene).unwrap().at;
    assert!(to.world_y > from.world_y);
    let hop = Curve::arc(from, to, 0.13, 0.30).unwrap();
    let mut input = Flight {
        ends: [End::Supported(target), End::Supported(finish)],
        ..flight(hop, BIRD)
    };
    let air = in_air(&input, &scene, &mut scratch).unwrap();
    near(
        air.sample.at.world_y,
        (from.world_y + to.world_y) * 0.5 + 0.13,
        1e-12,
    );
    input.ends[1] = End::Supported(target);
    assert_eq!(
        in_air(&input, &scene, &mut scratch).unwrap_err().problem,
        Problem::WrongAnchor
    );
    input.ends[1] = End::Supported(finish);
    input.curve = Curve::arc(from, WorldPoint::new(xz, 0.012), 0.13, 0.30).unwrap();
    let f = in_air(&input, &scene, &mut scratch).unwrap_err();
    assert_eq!((f.fraction, f.problem), (1., Problem::InconsistentHeight));
}
