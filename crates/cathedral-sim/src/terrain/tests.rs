use super::*;

const BOTH: [Profile; 2] = [Profile::Flat, Profile::City];
/// Between the controls of the small nets in these tests.
const SPACING: f64 = 5.0;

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
    for profile in BOTH {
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
fn derivatives_at_knots() {
    // At knots the active stencil changes. Compare against one-sided
    // height readings from both cells. All four squares round each of these read
    // the same net.
    let step = 0.0001;
    let t = Terrain::new(Profile::City).unwrap();
    for xz in [
        [-391.0, -105.0],
        [-160.0, 96.0],
        [200.0, -300.0],
        [-250.0, 150.0],
    ] {
        let knot = |k: usize| (xz[k] - city::ORIGIN[k]).rem_euclid(city::SPACING);
        assert_eq!([knot(0), knot(1)], [0.0; 2]);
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
                    (estimate - g).abs() < 5e-6,
                    "{xz:?} axis {axis} {estimate} vs {g}"
                );
            }
            let central = (right[0] - left[0]) / (2.0 * step);
            assert!((central - g).abs() < 1e-9, "{xz:?} axis {axis}");
            for i in [1, 2] {
                let before = (at[i] - left[i]) / step;
                let after = (right[i] - at[i]) / step;
                assert!(
                    (before - after).abs() < 5e-6,
                    "{xz:?} derivative {i} axis {axis}"
                );
            }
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
    let models = BOTH.map(|profile| Terrain::new(profile).unwrap());
    let saved = models.map(|model| points.map(|p| bits(&model, p)));
    for (i, p) in points.into_iter().enumerate().rev() {
        for (j, model) in models.iter().enumerate().rev() {
            assert_eq!(bits(model, p), saved[j][i]);
        }
    }
}
