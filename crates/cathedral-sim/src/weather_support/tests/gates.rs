use super::*;

/// River Gate's 7 × 82 m stone box and four-sided slate cone. These tests
/// isolate the overhead structure, without towers, leaves or adjacent roofs.
fn river_gate(lift: f64) -> Shape {
    let (x, z) = (-353.5, -94.5);
    let mut shape = Shape::default();
    let stone = bounds(x - 3.5, x + 3.5, z - 41., z + 41.);
    shape.plate(stone, lift + 8.5, Receiver::Part(1), STONE, Roles::SOFFIT);
    shape.plate(stone, lift + 15.5, Receiver::Part(1), STONE, Roles::TOP);
    let base = lift + 16.1;
    let rim = [
        [x - 5.04, base, z],
        [x, base, z + 59.04],
        [x + 5.04, base, z],
        [x, base, z - 59.04],
    ];
    shape.quad(rim, Receiver::Part(2), SLATE, Roles::SOFFIT);
    shape
        .vertices
        .push([x as f32, (lift + 19.3) as f32, z as f32]);
    for i in 0..4 {
        shape.triangles.push(Triangle {
            corners: [8 + i, 8 + (i + 1) % 4, 12],
            receiver: Receiver::Part(2),
            patch: 6,
            material: SLATE,
            roles: Roles::TOP,
            edges: [None; 3],
        });
    }
    shape
}

#[test]
fn river_28_to_4524_separates_stone_slate_and_open_cartway() {
    let area = bounds(-360., -340., -156., -30.);
    for lift in [0., 0.8] {
        let gate = river_gate(lift);
        let road = Shape::floor(area, 0.024 + lift);
        let fixed = [gate.mesh(70), road.mesh(1)];
        let city = input(area, &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        // All three previously returned Stone, 13 m, sheltered_listener.
        for (p, top, under, material) in [
            ([-353.375, -94.625], 19.213859853, Some(8.5), SLATE),
            ([-349.875, -94.425], 16.994347658, Some(16.1), SLATE),
            ([-346.375, -94.225], 0.024, None, ROAD),
        ] {
            let rain = vertical(&index, &frame, p);
            close(rain.point[1], lift + top, 2e-5);
            assert_eq!(rain.material, material);
            let listener = index
                .cover_at(&frame, eye(p, GROUND, 0.024 + lift))
                .unwrap();
            assert_eq!(
                listener.underside.map(|h| h.point[1]),
                under.map(|y| f32_y(lift + y))
            );
            assert_eq!(listener.rain.map(|h| h.material), under.map(|_| SLATE));
            let wet = index.wet_surface(&frame, GROUND, p).unwrap();
            assert_eq!(wet.blocker, listener.rain);
            assert_eq!(wet.surface.material, ROAD);
        }
        let p = [-353.375, -94.625];
        assert!(matches!(
            index.fall(&frame, sky(p, 10., 8.)).unwrap(),
            Fall::Occluded(Hit {
                material: SLATE,
                ..
            })
        ));
        let along = |s: f64| {
            [
                -353.375 + s * 3.5 / 3.5_f64.hypot(0.2),
                -94.625 + s * 0.2 / 3.5_f64.hypot(0.2),
            ]
        };
        for (s, m) in [(4.909, SLATE), (4.911, ROAD), (4.909, SLATE)] {
            assert_eq!(vertical(&index, &frame, along(s)).material, m);
        }
    }
}

#[test]
fn river_waiting_spot_has_a_dry_centre_and_an_exposed_corner() {
    let area = bounds(-365., -340., -160., -30.);
    let gate = river_gate(0.);
    let road = Shape::floor(area, 0.);
    let fixed = [road.mesh(1), gate.mesh(2)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let mut scratch = WaitingScratch::default();
    let p = [-349.375, -101.625];
    let wet = index.wet_surface(&frame, GROUND, p).unwrap();
    assert_eq!(wet.blocker.unwrap().material, SLATE);
    let result = index
        .waiting_cover(&frame, body(p, GROUND, 0.), DOWN, &mut scratch)
        .unwrap();
    let [x, _, z] = result.leak.unwrap();
    assert!((x + 353.5).abs() / 5.04 + (z + 94.5).abs() / 59.04 > 1.);
    assert_eq!(vertical(&index, &frame, [x, z]).material, ROAD);
    assert!(result.unsupported.is_none());
    let under = index
        .waiting_cover(
            &frame,
            body([-353.375, -94.625], GROUND, 0.),
            DOWN,
            &mut scratch,
        )
        .unwrap();
    assert!(under.leak.is_none() && under.unsupported.is_none());
}

#[test]
fn omb_f0082_overstates_rain_cover_and_omb_f0087_understates_it() {
    // Measured ridge/eave corners on the two actual roof planes facing the
    // street, away from the narrow ridge cap. The test answers below come
    // from a separate cut along the eaves at ±20 mm from the projection.
    let cases = [
        (
            [
                [-322.67108154, 6.33006668, -111.02693939],
                [-323.36901855, 6.33006668, -98.46474457],
                [-317.56542969, 10.76799774, -98.14231873],
                [-316.86752319, 10.76799774, -110.70452118],
            ],
            [-318.562785095, -98.217758320],
            [-318.565003899, -98.177819906],
            [-317.625, -97.625],
            10.004482422,
            9.60,
        ),
        (
            [
                [-272.48248291, 6.33311939, -95.58659363],
                [-284.31445313, 6.33311939, -96.12442017],
                [-284.03927612, 10.92646980, -102.17827606],
                [-272.20730591, 10.92646980, -101.64044952],
            ],
            [-279.396539359, -95.920892332],
            [-279.398355675, -95.880933591],
            [-278.375, -95.625],
            6.348278544,
            0.72,
        ),
    ];
    let area = bounds(-330., -270., -114., -90.);
    for (points, inside, outside, door, y, old_impact) in cases {
        let mut shape = Shape::floor(area, 0.024);
        shape.quad(points, Receiver::Part(2), TILE, Roles::SHEET);
        let fixed = [shape.mesh(2)];
        let city = input(area, &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        let cell = |p: Xz| p.map(|v| (v / 2.).floor());
        assert_eq!(cell(inside), cell(outside));
        let in_hit = vertical(&index, &frame, inside);
        assert_eq!(in_hit.material, TILE);
        close(in_hit.point[1], y, 6e-5);
        for p in [outside, door] {
            assert_eq!(vertical(&index, &frame, p).material, ROAD);
        }
        let old_blocks = old_impact > 0.72;
        let disputed = if old_blocks { outside } else { inside };
        let wet = index.wet_surface(&frame, GROUND, disputed).unwrap();
        assert_ne!(wet.blocker.is_some(), old_blocks);
        // A 20 mm margin cannot cover both shoulders. Occupancy of the
        // narrow strip against the house remains the movement owner's call.
        let mut scratch = WaitingScratch::default();
        let result = index
            .waiting_cover(&frame, body(inside, GROUND, 0.024), DOWN, &mut scratch)
            .unwrap();
        assert!(result.leak.is_some());
    }
}

#[test]
fn same_weather_cell_cannot_supply_a_constant_height_near_station_39() {
    // Frozen H samples at station 39.413482 and the 2 m cell centre.
    // The local plane is a supplied two-point cut, not a terrain model.
    let p = [-314.0230263157895, -92.42434210526316];
    let centre = [-315., -93.];
    for drop_mm in [65.756360932, 106.750451933] {
        let slope = drop_mm * 0.001 / (p[0] - centre[0]);
        let value = |x: f64| 2. + slope * (x - centre[0]);
        let area = bounds(-316., -314., -94., -92.);
        let mut shape = Shape::default();
        shape.quad(
            [
                [-316., value(-316.), -94.],
                [-316., value(-316.), -92.],
                [-314., value(-314.), -92.],
                [-314., value(-314.), -94.],
            ],
            Receiver::Support(GROUND),
            ROAD,
            Roles::TOP,
        );
        let fixed = [shape.mesh(1)];
        let city = input(area, &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        let h = |p| vertical(&index, &frame, p).point[1];
        close((h(p) - h(centre)) * 1000., drop_mm, 0.0003);
    }
}

#[test]
fn rain_from_gate_to_cut_and_back_uses_each_supplied_height_once() {
    // Measured nodes, with a linear strip between them only for this test.
    // The final street may profile the intervening sections differently.
    let route = [
        [-353.375, -94.625],
        [-335.875, -93.625],
        [-290.375, -91.125],
        [-213.375, -87.625],
    ];
    for heights in [
        [0.; 4],
        [0.8, 0.811986256, 2.799990200, 5.3],
        [0.8, 0.819243196, 4.049983844, 8.1],
    ] {
        let gate = river_gate(heights[0]);
        let mut road = Shape::default();
        for i in 0..3 {
            let at = |j: usize, dz: f64| [route[j][0], heights[j] + 0.024, route[j][1] + dz];
            road.quad(
                [at(i, -1.), at(i, 1.), at(i + 1, 1.), at(i + 1, -1.)],
                Receiver::Support(GROUND),
                ROAD,
                Roles::TOP,
            );
        }
        let fixed = [road.mesh(1), gate.mesh(2)];
        let city = input(bounds(-362., -210., -105., -80.), &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        for i in (0..4).chain((0..4).rev()) {
            let p = route[i];
            let y = heights[i] + 0.024;
            let surface = index.wet_surface(&frame, GROUND, p).unwrap();
            assert_eq!(surface.surface.point[1], f32_y(y));
            assert_eq!(surface.blocker.is_some(), i == 0);
            let impact = vertical(&index, &frame, p);
            if i == 0 {
                assert_eq!(impact.material, SLATE);
            } else {
                assert_eq!(impact.material, ROAD);
                close(impact.point[1] + 0.025, y + 0.025, 5e-7);
                assert!(
                    index
                        .cover_at(&frame, eye(p, GROUND, y))
                        .unwrap()
                        .rain
                        .is_none()
                );
            }
        }
    }
}
