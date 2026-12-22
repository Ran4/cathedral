use super::*;

const ALL: [Profile; 4] = [Profile::Flat, Profile::A, Profile::B, Profile::City];

fn check(terrain: &Terrain, xz: [f64; 2], expected: [f64; 3]) {
    let actual = terrain.sample(xz).unwrap();
    // Independent design readings rounded to twelve decimal places.
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(
            (a - e).abs() <= 1e-12,
            "{terrain:?} {xz:?} expected {expected:?}, got {actual:?}"
        );
    }
}

#[test]
fn flat_reference() {
    let flat = Terrain::new(Profile::Flat).unwrap();
    for xz in [
        [-353.375, -94.625],
        [-317.625, -97.625],
        [0.125, 78.0],
        [385.0, 390.0],
    ] {
        assert_eq!(flat.sample(xz), Some([0.0; 3]));
    }
}

#[test]
fn closed_domain_and_missing_ground() {
    for profile in ALL {
        let t = Terrain::new(profile).unwrap();
        for x in [-402.5, 385.0] {
            for z in [-500.0, 390.0] {
                assert!(t.sample([x, z]).unwrap().into_iter().all(f64::is_finite));
            }
        }
        // Exactly one representable step outside each boundary. In each
        // case the bit pattern moves away from zero.
        for [x, z] in [
            [-402.5_f64, 0.0_f64],
            [385.0, 0.0],
            [0.0, -500.0],
            [0.0, 390.0],
        ] {
            let outer = [x, z].map(|v| {
                if v == 0.0 {
                    v
                } else {
                    f64::from_bits(v.to_bits() + 1)
                }
            });
            assert_eq!(t.sample(outer), None, "{profile:?} {outer:?}");
        }
        for v in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::MAX,
            f64::MIN,
        ] {
            assert_eq!(t.sample([v, 0.0]), None);
            assert_eq!(t.sample([0.0, v]), None);
        }
        // Deck 05 and dormant travellers beyond the walls are outside H.
        for xz in [[-419.6, -85.5], [-429.8, 0.0], [428.4, 0.0]] {
            assert_eq!(t.sample(xz), None);
        }
    }
}

#[test]
fn planes_signed_offsets_and_stencil_limits() {
    let origin = [-15.0; 2];
    let domain = [-8.0, 8.0];
    assert!(covers(domain, origin[0], SPACING, 7));
    assert!(!covers(domain, origin[0], SPACING, 6));
    assert!(!covers([-10.01, 8.0], origin[0], SPACING, 7));
    assert!(!covers([-8.0, 10.0], origin[0], SPACING, 7));

    // H = 3 + 0.04 X - 0.02 Z. Linear precision of the production
    // evaluator means control values on this plane reproduce the plane.
    let plane: [[i16; 7]; 7] = std::array::from_fn(|i| {
        std::array::from_fn(|j| 3000 + (i as i16 - 3) * 200 - (j as i16 - 3) * 100)
    });
    let flat = [[3000; 7]; 7];
    for xz in [
        [-8.0, -8.0],
        [8.0, 8.0],
        [0.0, 0.0],
        [5.0, -2.0],
        [-5.0, 2.0],
        [0.125, -7.75],
    ] {
        assert_eq!(evaluate(&flat, origin, SPACING, xz), [3.0, 0.0, 0.0]);
        let [h, dx, dz] = evaluate(&plane, origin, SPACING, xz);
        assert!((h - (3.0 + 0.04 * xz[0] - 0.02 * xz[1])).abs() < 1e-13);
        assert!((dx - 0.04).abs() < 1e-13);
        assert!((dz + 0.02).abs() < 1e-13);
        for sign in [-1.0, 1.0] {
            let [tx, tz] = [0.6 * sign, 0.8 * sign];
            assert!((tx * dx + tz * dz - sign * 0.008).abs() < 1e-13);
            assert!((-tz * dx + tx * dz + sign * 0.044).abs() < 1e-13);
        }
    }
    assert!((evaluate(&plane, origin, SPACING, [5.0, -2.0])[0] - 3.24).abs() < 1e-13);
    // Height alone cannot flag a different walk layer or door policy.
    for mm in [-110_i16, 0, 79, 81, 110, 990, 991] {
        let pad = [[mm; 7]; 7];
        assert_eq!(
            evaluate(&pad, origin, SPACING, [4.1, -3.2]),
            [f64::from(mm) / 1000.0, 0.0, 0.0]
        );
    }
}

#[test]
fn frozen_control_nets() {
    // FNV-1a over the original X-major little-endian millimetres. This
    // also covers controls away from the named streets and test points.
    fn fingerprint(controls: &Grid) -> u64 {
        controls
            .iter()
            .flatten()
            .flat_map(|mm| mm.to_le_bytes())
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            })
    }
    assert_eq!(fingerprint(&controls::A), 0xbd7c_11fb_22e0_80e0);
    assert_eq!(fingerprint(&controls::B), 0xd05f_633a_6fa0_fe3f);
}

// Fixed readings on the df0dfb0 plan. Retain the graph positions, including
// the offset of 0.125 m from the drawn River Cartway. Do not snap node 30 to
// the level doorway at 1046.
fn route_readings(profile: Profile) {
    let terrain = Terrain::new(profile).unwrap();
    let expected = |xz, a, b| {
        let value = match profile {
            Profile::A => a,
            Profile::B => b,
            Profile::Flat | Profile::City => unreachable!(),
        };
        check(&terrain, xz, value);
    };

    // Node 28
    expected([-353.375, -94.625], [0.8, 0.0, 0.0], [0.8, 0.0, 0.0]);
    // Node 29
    expected(
        [-335.875, -93.625],
        [0.811986255591, 0.008717276793, 0.000032059033],
        [0.819243196279, 0.013995051839, 0.00006807792],
    );
    // Node 30
    expected(
        [-290.375, -91.125],
        [2.799990200063, 0.000078399492, 0.000000033047],
        [4.049983844407, 0.00012924474, 0.000000040799],
    );
    // Node 31
    expected([-213.375, -87.625], [5.3, 0.0, 0.0], [8.1, 0.0, 0.0]);
    // Node 1032
    expected(
        [-317.625, -97.625],
        [1.589769356522, 0.064017127584, 0.003606701549],
        [2.077140773908, 0.103948578935, 0.005676020614],
    );
    // Node 1046
    expected([-278.375, -95.625], [2.8, 0.0, 0.0], [4.05, 0.0, 0.0]);
    // Node 482
    expected(
        [-213.375, -63.125],
        [5.501366555864, 0.00975486499, 0.02470217137],
        [8.280973373462, 0.011225248739, 0.022426388403],
    );
    // Node 445
    expected(
        [-335.875, -10.125],
        [1.458843584741, 0.031651321505, 0.017870462531],
        [2.769028741236, 0.061069424175, 0.049744724927],
    );
    // Node 5
    expected(
        [-213.375, 4.875],
        [7.43621825748, 0.010396745751, 0.016100667544],
        [10.23119165118, 0.010378303987, 0.016797155804],
    );
    // Bellstand, nodes 120 and 121
    expected(
        [-153.875, -150.625],
        [7.930175627524, 0.074620563822, 0.013311550907],
        [10.522960246285, 0.070729053752, 0.012612279712],
    );
    expected(
        [-97.875, -143.625],
        [12.417038668848, 0.067958595583, 0.022232946047],
        [15.023538395058, 0.072545721951, 0.022292944034],
    );
    // Node 301
    expected(
        [297.625, -245.125],
        [7.498189026619, -0.029559230691, 0.00956411892],
        [17.629115383443, -0.005303235404, -0.004039152737],
    );
    // Node 304
    expected(
        [129.625, -294.125],
        [11.822604857969, -0.013132461731, 0.010830640246],
        [11.807923348651, 0.024751293694, 0.012078973124],
    );
    // Node 467
    expected(
        [0.125, 131.125],
        [16.111142099291, 0.000570597104, -0.056521379265],
        [18.987265585055, 0.000855055997, -0.080892744168],
    );
    // Node 1312
    expected(
        [-74.625, 141.125],
        [15.13459223032, 0.044930469453, -0.033062069978],
        [17.869524784077, 0.041586232063, -0.04164059255],
    );
    // Node 1806
    expected(
        [229.875, -264.625],
        [9.682044445139, -0.030503334966, 0.008202960156],
        [15.936534549131, 0.044029103743, -0.003994924748],
    );
    // Node 3816
    expected(
        [-101.625, 94.375],
        [13.95630475733, 0.096069211528, -0.000864035608],
        [16.757395909209, 0.099039124308, -0.001192960034],
    );
    // Node 5331
    expected(
        [-105.04166667, 95.625],
        [13.624672984363, 0.098068752764, 0.001416734013],
        [16.416397367233, 0.10036038634, 0.001140438494],
    );
    // B ridge
    expected(
        [293.0, -254.0],
        [7.557602474667, -0.033743872, 0.011604650667],
        [17.656284503111, 0.000420112, -0.000083290667],
    );
    // R uphill
    expected(
        [-112.173345839, 100.348888562],
        [12.936481979865, 0.099136954824, 0.004865606168],
        [15.716070445884, 0.100023308295, 0.004778272925],
    );
    // Weighing pan near Tally
    expected(
        [-173.1, 31.0],
        [7.672663644304, 0.02944836048, -0.000475611675],
        [10.475635898469, 0.03063395632, -0.000479083045],
    );
    // Beam end by the cart turn
    expected(
        [-160.55, 95.46],
        [8.576066487842, 0.076158140287, 0.023067211959],
        [11.390977658975, 0.075757910018, 0.024879636006],
    );
    // Node 767
    expected(
        [-159.125, 73.625],
        [8.467415505327, 0.081650987346, 0.001592405274],
        [11.277781100086, 0.082254256227, 0.001055768681],
    );
    // Shed gap
    expected(
        [-385.6, -104.5],
        [0.380214464, 0.01719168, 0.0],
        [0.380214464, 0.01719168, 0.0],
    );
    // West edge
    expected(
        [385.0, 390.0],
        [6.898055555556, -0.0313, -0.0199],
        [6.063361111111, -0.021483333333, -0.009283333333],
    );
    // East edge
    expected(
        [385.0, -500.0],
        [3.443277777778, -0.0228, 0.0001],
        [8.456833333333, -0.0262, 0.0403],
    );
}

#[test]
fn profile_a_route_readings() {
    route_readings(Profile::A);
}

#[test]
fn profile_b_route_readings() {
    route_readings(Profile::B);
}

#[test]
fn level_approaches_and_separate_landings() {
    let a = Terrain::new(Profile::A).unwrap();
    let b = Terrain::new(Profile::B).unwrap();
    let pad = |xz, ha, hb| {
        assert_eq!(a.sample(xz), Some([ha, 0.0, 0.0]), "A {xz:?}");
        assert_eq!(b.sample(xz), Some([hb, 0.0, 0.0]), "B {xz:?}");
    };

    for xz in [
        [-198.2, 35.0],     // Copp shop
        [-180.55, 25.0],    // yard
        [-180.55, 26.16],   // first tread
        [-188.875, 47.375], // delivery 679
        [-213.375, 73.625], // Tally 484
    ] {
        pad(xz, 7.6, 10.4);
    }
    // Ground under the Bellfoot portico and the Gradine gallery.
    pad([37.5, -174.4], 14.35, 17.1);
    pad([-12.0, 160.0], 15.35, 17.9);
    pad([-402.5, -104.5], 0.355, 0.355);
    pad([-272.375, -290.625], 2.15, 3.05); // Alder 526
    pad([-246.5, -255.6], 2.8, 3.8); // Eel E06
    pad([-213.375, -448.625], 1.6, 2.1); // Sluice 403
    pad([-24.375, 339.375], 8.4, 10.1); // Wool
    pad([346.625, 94.625], 11.0, 7.4); // Stone
    pad([10.625, -465.625], 8.0, 5.5); // Harne
    pad([-317.0, -375.0], 1.25, 1.45); // Reed tower

    // The control net keeps the flat approach through Z = 120, including
    // the required Z = 116 and the narrower doorway further along the axis.
    for i in 0..=168 {
        let z = 78.0 + f64::from(i) * 0.25;
        for x in [-3.0, 0.125, 1.55, 3.0] {
            pad([x, z], 16.4, 19.4);
        }
    }
    for xz in [
        [1.55, 81.85],
        [-50.0, -110.0],
        [50.0, 116.0],
        [-73.0, -1.0],
        [73.0, -45.0],
    ] {
        pad(xz, 16.4, 19.4);
    }
}

#[test]
fn derivatives_at_knots_and_district_edges() {
    // At knots the active stencil changes. Compare against one-sided
    // height readings from both cells, also where a level pad ends.
    let step = 0.0001;
    for profile in [Profile::A, Profile::B] {
        let t = Terrain::new(profile).unwrap();
        for xz in [
            [-390.0, -105.0],
            [-315.0, -95.0],
            [-290.0, -90.0],
            [-215.0, -85.0],
            [-160.0, 95.0],
            [-110.0, 100.0],
            [-50.0, 100.0],
            [0.0, 120.0],
            [295.0, -255.0],
        ] {
            let at = t.sample(xz).unwrap();
            for axis in 0..2 {
                let mut lo = xz;
                let mut hi = xz;
                lo[axis] -= step;
                hi[axis] += step;
                let left = t.sample(lo).unwrap();
                let right = t.sample(hi).unwrap();
                let g = at[axis + 1];
                for estimate in [(at[0] - left[0]) / step, (right[0] - at[0]) / step] {
                    assert!(
                        (estimate - g).abs() < 2e-6,
                        "{profile:?} {xz:?} axis {axis} {estimate} vs {g}"
                    );
                }
                let central = (right[0] - left[0]) / (2.0 * step);
                assert!((central - g).abs() < 1e-9, "{profile:?} {xz:?} axis {axis}");
                for i in [1, 2] {
                    let before = (at[i] - left[i]) / step;
                    let after = (right[i] - at[i]) / step;
                    assert!(
                        (before - after).abs() < 2e-6,
                        "{profile:?} {xz:?} derivative {i} axis {axis}"
                    );
                }
            }
        }
    }
}

#[test]
fn bellfoot_turn_right_and_return() {
    // P at station 323.212517 m. Facing -Z, the D key moves towards +X.
    let p = [-97.525423729, -143.648305085];
    let [tx, tz] = [0.954479978, -0.298274993];
    for (profile, expected) in [(Profile::A, 0.041404358), (Profile::B, 0.042858513)] {
        let terrain = Terrain::new(profile).unwrap();
        let [h, dx, dz] = terrain.sample(p).unwrap();
        for sign in [1.0, -1.0] {
            let [rx, rz] = [-tz * sign, tx * sign];
            let right = rx * dx + rz * dz;
            assert!((right - sign * expected).abs() < 1e-9);
            let q = [p[0] + 0.1 * rx, p[1] + 0.1 * rz];
            let change = terrain.sample(q).unwrap()[0] - h;
            assert!((change - 0.1 * right).abs() < 0.00002);
        }
    }
}

#[test]
fn repeated_queries_are_bitwise_order_independent() {
    let points = [
        [-353.375, -94.625],
        [-317.625, -97.625],
        [-215.0, -85.0],
        [0.125, 95.125],
        [293.0, -254.0],
        [-419.6, -85.5],
    ];
    let bits = |terrain: &Terrain, point| terrain.sample(point).map(|p| p.map(f64::to_bits));
    let models = ALL.map(|profile| Terrain::new(profile).unwrap());
    let saved = models.map(|model| points.map(|p| bits(&model, p)));
    for (i, p) in points.into_iter().enumerate().rev() {
        for (j, model) in models.iter().enumerate().rev() {
            assert_eq!(bits(model, p), saved[j][i]);
        }
    }
}
