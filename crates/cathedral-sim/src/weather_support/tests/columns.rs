use super::*;

/// Two right triangles on the contract plane y = 3 + .04x - .02z.
/// Independent local coordinates give the answer on the rounded corners.
struct StreetCut(Shape);

impl StreetCut {
    fn new() -> Self {
        let mut shape = Shape::default();
        shape.quad(
            [
                [3., 3.2, -4.],
                [3., 3.12, 0.],
                [7., 3.28, 0.],
                [7., 3.36, -4.],
            ],
            Receiver::Support(GROUND),
            ROAD,
            Roles::TOP,
        );
        shape.triangles[0].edges[2] = Some(23);
        shape.triangles[1].edges[0] = Some(23);
        shape.triangles[1].patch = 1;
        Self(shape)
    }
}

impl Street<Level> for StreetCut {
    fn vertices(&self) -> &[[f32; 3]] {
        &self.0.vertices
    }
    fn triangle_count(&self) -> usize {
        2
    }
    fn triangle(&self, id: u32) -> Option<Triangle<Level>> {
        self.0.triangles.get(id as usize).copied()
    }
    fn point_on(&self, s: Level, [x, z]: Xz) -> Option<(u32, f64)> {
        if s != GROUND || !(3. ..=7.).contains(&x) || !(-4. ..=0.).contains(&z) {
            return None;
        }
        let (u, v) = ((x - 3.) / 4., (z + 4.) / 4.);
        let y = |i: usize| f64::from(self.0.vertices[i][1]);
        Some(if u <= v {
            (0, (1. - v) * y(0) + (v - u) * y(1) + u * y(2))
        } else {
            (1, (1. - u) * y(0) + v * y(2) + (u - v) * y(3))
        })
    }
    fn visit_bounds(&self, s: Level, lo: Xz, hi: Xz, visit: &mut dyn FnMut(u32)) {
        assert_eq!(s, GROUND);
        assert!(lo[0] <= hi[0] && lo[1] <= hi[1]);
        if lo[0] <= 7. && hi[0] >= 3. && lo[1] <= 0. && hi[1] >= -4. {
            // Order is deliberately opposite to the exact tie preference.
            visit(1);
            visit(0);
        }
    }
}

#[test]
fn puddle_across_street_seam_uses_actual_corners_in_both_directions() {
    let street = StreetCut::new();
    let mut city = input(bounds(3., 7., -4., 0.), &[]);
    city.street = Some((101, &street));
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let at = |q| index.wet_surface(&frame, GROUND, q).unwrap();
    let centre = at([5., -2.]);
    assert!(centre.blocker.is_none());
    assert_eq!(
        centre.surface.face,
        FaceId {
            source: 101,
            triangle: 0
        }
    );
    assert_eq!(centre.surface.edge, Some(23));
    assert_eq!(centre.surface.patch, 0);
    close(centre.surface.point[1], 3.24, 2e-7);
    let n = centre.surface.normal;
    close(-n[0] / n[1], 0.04, 1e-7);
    close(-n[2] / n[1], -0.02, 1e-7);
    let corners = [[4.1, -2.55], [4.1, -1.45], [5.9, -1.45], [5.9, -2.55]];
    for q in corners.into_iter().chain(corners.into_iter().rev()) {
        let hit = at(q).surface;
        close(hit.point[1], 3. + 0.04 * q[0] - 0.02 * q[1], 2e-7);
        assert_eq!(hit.patch, u32::from(q[0] > 5.));
    }
    let flat_water = centre.surface.point[1] + 0.018;
    close(at(corners[3]).surface.point[1] - flat_water, 0.029, 3e-7);
    assert_eq!(frame.take_cost().street_points, 10);
    for (a, b) in [
        ([5., 6., -2.], [5., 2., -2.]),
        ([5., 2., -2.], [5., 6., -2.]),
    ] {
        let direct = index.trace(&frame, a, b, Ray::Light).unwrap().unwrap();
        assert_eq!(direct.face, centre.surface.face);
        close(direct.point[1], centre.surface.point[1], 1e-12);
    }
    let cost = frame.take_cost();
    assert_eq!((cost.street_bounds, cost.triangles), (2, 4));
    let footprint = bounds(4.65, 5.35, -2.35, -1.65);
    let bearing = Bearing {
        support: GROUND,
        face: BearingFace::Triangle(FaceId {
            source: 101,
            triangle: 1,
        }),
        footprint,
        ground_y: at([5.35, -2.35]).surface.point[1] as f32,
    };
    let actual = index
        .cover_on(&frame, [5., 4.8, -2.], bearing)
        .unwrap()
        .contact
        .unwrap();
    close(actual.point[0], 5.35, 1e-12);
    close(actual.point[2], -2.35, 1e-12);
    close(actual.point[1], 3.261, 2e-7);
}

#[test]
fn water_hole_map_limit_and_missing_required_base_are_distinct() {
    let r = bounds(-8., 8., -8., 8.);
    let mut shape = Shape::floor(bounds(-8., -2., -8., 8.), -1.25);
    shape.plate(
        bounds(0., 2., -8., 8.),
        -3.,
        Receiver::Water(14),
        9,
        Roles::TOP,
    );
    let fixed = [shape.mesh(2)];
    let mut city = input(r, &fixed);
    city.column = &|[x, _]| {
        if x <= -2. {
            Column::Required(GROUND)
        } else if x < 0. {
            Column::Hole
        } else if x <= 2. {
            Column::Water(14)
        } else if x < 3. {
            Column::Outside
        } else {
            Column::Required(GROUND)
        }
    };
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let shoot = |x| index.fall(&frame, sky([x, 0.], 8., -5.));
    assert_eq!(vertical(&index, &frame, [-8., 8.]).point[1], -1.25);
    assert_eq!(vertical(&index, &frame, [-2., 0.]).point[1], -1.25);
    assert_eq!(shoot(-1.).unwrap(), Fall::Hole);
    assert!(matches!(
        shoot(1.).unwrap(),
        Fall::Hit(Hit {
            receiver: Receiver::Water(14),
            ..
        })
    ));
    for x in [-8.00001, 2.5, 8.00001] {
        assert_eq!(shoot(x).unwrap(), Fall::Outside);
    }
    let err = shoot(8.).unwrap_err();
    assert_eq!(
        (err.kind, err.xz, err.support),
        (Fault::MissingBase, Some([8., 0.]), Some(GROUND))
    );
    assert_eq!(
        index.wet_surface(&frame, DECK, [-3., 0.]).unwrap_err().kind,
        Fault::MissingContact
    );
    assert_eq!(
        index
            .wet_surface(&frame, Level(88), [-3., 0.])
            .unwrap_err()
            .kind,
        Fault::UnknownSupport
    );
}

#[test]
fn eave_checks_the_emitter_and_reaches_a_lower_roof_of_the_same_source() {
    let r = bounds(-4., 4., -4., 4.);
    let mut roofs = Shape::default();
    roofs.plate(
        bounds(-2., 1., -2., 2.),
        6.,
        Receiver::Part(1),
        TILE,
        Roles::SHEET,
    );
    roofs.triangles[0].edges[0] = Some(55);
    roofs.plate(
        bounds(-3., -1., -2., 2.),
        2.5,
        Receiver::Part(2),
        CANVAS,
        Roles::SHEET,
    );
    let floor = Shape::floor(r, 0.);
    let fixed = [floor.mesh(1), roofs.mesh(30)];
    let city = input(r, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let mut drop = sky([-2., 0.], 6., 0.);
    drop.origin = Origin::Eave {
        source: 30,
        edge: 55,
    };
    let Fall::Hit(hit) = index.fall(&frame, drop).unwrap() else {
        panic!()
    };
    assert_eq!((hit.material, hit.point[1]), (CANVAS, 2.5));
    close(hit.t, 3.5 / 6., 1e-14);
    assert!(matches!(
        index.fall(&frame, sky([-2., 0.], 5., 4.)).unwrap(),
        Fall::Occluded(Hit { material: TILE, .. })
    ));
    for bad in [
        Drop {
            from: [-1.9, 6., 0.],
            ..drop
        },
        Drop {
            from: [-2., 5.9, 0.],
            ..drop
        },
        Drop {
            origin: Origin::Eave {
                source: 30,
                edge: 56,
            },
            ..drop
        },
    ] {
        assert_eq!(
            index.fall(&frame, bad).unwrap_err().kind,
            Fault::InvalidEave
        );
    }
}

#[test]
fn listener_and_eye_can_straddle_a_soffit_without_changing_support() {
    let r = bounds(-2., 2., -2., 2.);
    let mut s = Shape::floor(r, 0.);
    s.plate(r, 1.4, Receiver::Part(4), TIMBER, Roles::SOFFIT);
    s.plate(r, 2., Receiver::Part(4), TILE, Roles::TOP);
    let fixed = [s.mesh(9)];
    let city = input(r, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let p = eye([0., 0.], GROUND, 0.);
    let low = index
        .cover_at(
            &frame,
            Probe {
                point: [0., 0.902, 0.],
                ..p
            },
        )
        .unwrap();
    let high = index.cover_at(&frame, p).unwrap();
    assert_eq!(low.contact, high.contact);
    assert_eq!(low.underside.unwrap().material, TIMBER);
    assert!(high.underside.is_none());
    assert_eq!(high.rain.unwrap().material, TILE);
    // Previous flag + strict 0.15 listener threshold, retained by the host.
    let legacy = |y: f64| y < high.rain.unwrap().point[1] - 0.15;
    assert!(!legacy(2. - 0.14) && !legacy(2. - 0.15) && legacy(2. - 0.16));
    let wrong = eye([0., 0.], GROUND, 0.72);
    assert_eq!(
        index.cover_at(&frame, wrong).unwrap_err().kind,
        Fault::WrongContact
    );
    let airborne = index
        .cover_at(
            &frame,
            Probe {
                point: [0., 3., 0.],
                contact: None,
            },
        )
        .unwrap();
    assert!(airborne.contact.is_none() && airborne.rain.is_none());
}

#[test]
fn short_wind_streak_shares_one_street_visit_for_both_columns_and_the_ray() {
    let street = StreetCut::new();
    let mut city = input(bounds(3., 7., -4., 0.), &[]);
    city.street = Some((101, &street));
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    for (top, end) in [(7., 5.6), (4., 2.6), (2.6, 1.2)] {
        let drop = Drop {
            from: [4.8, top, -2.1],
            to: [5.2, end, -1.9],
            origin: Origin::Sky,
        };
        let result = index.fall(&frame, drop).unwrap();
        let count = frame.take_cost();
        assert_eq!(
            (count.street_points, count.street_bounds, count.triangles),
            (0, 1, 2)
        );
        assert_eq!((count.columns, count.segments, count.groups), (2, 1, 1));
        if top > 5. {
            assert_eq!(result, Fall::Clear);
        } else if top < 3. {
            assert!(matches!(result, Fall::Occluded(_)));
        } else {
            let Fall::Hit(hit) = result else { panic!() };
            let [x, y, z] = hit.point;
            close(y, 3. + 0.04 * x - 0.02 * z, 2e-7);
            close(x, 4.8 + hit.t * 0.4, 1e-12);
            close(z, -2.1 + hit.t * 0.2, 1e-12);
        }
    }
}

#[test]
fn independent_horizontal_sections_match_each_streak_including_long_diagonals() {
    let area = bounds(-10., 10., -10., 10.);
    let high = bounds(-2.75, 1., -3.25, -0.5);
    let low = bounds(0.25, 2.25, -2., 2.75);
    let mut s = Shape::floor(area, 0.);
    s.plate(low, 3., Receiver::Part(1), TIMBER, Roles::SHEET);
    s.plate(high, 6., Receiver::Part(2), SLATE, Roles::SHEET);
    let fixed = [s.mesh(9)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    for i in -12..=12 {
        for j in -12..=12 {
            let (x, z) = (f64::from(i) / 4., f64::from(j) / 4.);
            for (dx, dz) in [
                (0., 0.),
                (0.375, 0.125),
                (-0.375, -0.125),
                (4.125, -4.375),
                (-4.125, 4.375),
            ] {
                let drop = Drop {
                    from: [x, 8., z],
                    to: [x + dx, -2., z + dz],
                    origin: Origin::Sky,
                };
                // Enumerate the planes by decreasing height. This reference
                // has no spatial bins, triangles or segment routines.
                let (y, mat) = [(6., SLATE, high), (3., TIMBER, low), (0., ROAD, area)]
                    .into_iter()
                    .find_map(|(y, m, r)| {
                        let t = (8. - y) / 10.;
                        let (u, v) = (x + t * dx, z + t * dz);
                        (r.lo[0] <= u && u <= r.hi[0] && r.lo[1] <= v && v <= r.hi[1])
                            .then_some((y, m))
                    })
                    .unwrap();
                let Fall::Hit(hit) = index.fall(&frame, drop).unwrap() else {
                    panic!("{drop:?}")
                };
                assert_eq!(hit.material, mat, "{drop:?}");
                close(hit.point[1], y, 1e-12);
                close(hit.t, (8. - y) / 10., 1e-12);
            }
        }
    }
}

#[test]
fn cut_and_square_keep_their_own_finished_receiver_even_if_both_were_puddle_candidates() {
    let cut = [-213.336822510, -284.428649902];
    let paving = [-226.693618774, -259.938232422];
    let area = bounds(-231., -209., -288., -255.);
    for (h, k) in [(0., 0.), (2.780765678, 2.8), (3.761988853, 3.8)] {
        let mut scene = Shape::floor(bounds(-218.35, -208.65, -288., -280.), h + 0.024);
        scene.plate(
            bounds(-220.8, -218.35, -288., -280.),
            h + 0.25 + 0.030,
            Receiver::Support(DECK),
            STONE,
            Roles::TOP,
        );
        scene.plate(
            bounds(-231., -224., -264., -255.),
            k + 0.012,
            Receiver::Support(GROUND),
            STONE,
            Roles::TOP,
        );
        let fixed = [scene.mesh(91)];
        let mut city = input(area, &fixed);
        city.column = &|[x, z]| {
            if x < -218.35 && z < -280. {
                Column::Required(DECK)
            } else {
                Column::Required(GROUND)
            }
        };
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        let a = index.wet_surface(&frame, GROUND, cut).unwrap().surface;
        let b = index.wet_surface(&frame, GROUND, paving).unwrap().surface;
        let lip = index
            .wet_surface(&frame, DECK, [-219., cut[1]])
            .unwrap()
            .surface;
        assert_eq!((a.material, b.material, lip.material), (ROAD, STONE, STONE));
        close(lip.point[1] - a.point[1], 0.256, 5e-7);
        close(b.point[1], k + 0.012, 2e-7);
        close(0.738 - a.point[1], 0.714 - h, 2e-7);
    }
}

#[test]
fn diagonal_eave_at_world_scale_uses_the_named_edge_and_its_own_height() {
    let area = bounds(-330., -310., -118., -92.);
    let floor = Shape::floor(area, 0.);
    let mut roof = Shape::default();
    roof.quad(
        [
            [-322.67108154, 6.33006668, -111.02693939],
            [-323.36901855, 6.33006668, -98.46474457],
            [-317.56542969, 10.76799774, -98.14231873],
            [-316.86752319, 10.76799774, -110.70452118],
        ],
        Receiver::Part(82),
        TILE,
        Roles::SHEET,
    );
    roof.triangles[0].edges[0] = Some(17);
    let fixed = [floor.mesh(1), roof.mesh(2)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let a = roof.vertices[0].map(f64::from);
    let b = roof.vertices[1].map(f64::from);
    let point: Point = std::array::from_fn(|i| a[i] + 0.37 * (b[i] - a[i]));
    let drop = Drop {
        from: point,
        to: [point[0] - 0.2, -1., point[2]],
        origin: Origin::Eave {
            source: 2,
            edge: 17,
        },
    };
    let Fall::Hit(hit) = index.fall(&frame, drop).unwrap() else {
        panic!()
    };
    assert_eq!(hit.material, ROAD);
    let mut shifted = drop;
    shifted.from[0] -= 0.00001;
    assert_eq!(
        index.fall(&frame, shifted).unwrap_err().kind,
        Fault::InvalidEave
    );
}
