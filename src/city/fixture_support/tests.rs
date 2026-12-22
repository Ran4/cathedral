use super::*;

mod places;

const STREET: u32 = 7;
const GALLERY: u32 = 8;
const HOST: FixtureKey = FixtureKey { owner: 27, part: 2 };
const KEY: FixtureKey = FixtureKey { owner: 27, part: 3 };
const OTHER: FixtureKey = FixtureKey { owner: 35, part: 2 };

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
}

fn local(xz: Xz, local_y: f64) -> LocalPoint {
    LocalPoint { xz, local_y }
}

fn world(xz: Xz, world_y: f64) -> WorldPoint {
    WorldPoint { xz, world_y }
}

fn outlet(id: u32, role: Role, xz: Xz, y: f64) -> Outlet {
    Outlet {
        id,
        role,
        at: local(xz, y),
    }
}

fn hosted<'a>(dy: f64) -> FixtureInput<'a, u32> {
    FixtureInput {
        key: KEY,
        mount: Mount::Host {
            source: HOST,
            local_ref_y: 0.0,
            world_ref_y: dy,
        },
        allowed_hosts: &[HOST],
        checks: &[],
        outlets: &[],
    }
}

fn on<'a>(xz: Xz) -> FixtureInput<'a, u32> {
    FixtureInput {
        mount: Mount::On {
            support: STREET,
            xz,
            local_ref_y: 0.0,
        },
        allowed_hosts: &[],
        ..hosted(0.0)
    }
}

fn foot(id: u32, footprint: Footprint<'_>, local_y: f64, tolerance: f64) -> Check<'_, u32> {
    Check {
        id,
        local_y,
        against: Against::Surface {
            support: STREET,
            footprint,
        },
        rule: Rule::Contact {
            min: -tolerance,
            max: tolerance,
        },
    }
}

fn hit(support: u32, xz: Xz, y: f64) -> Hit<u32> {
    Hit {
        support,
        triangle: 9,
        at: world(xz, y),
        normal: [0., 1., 0.],
    }
}

/// Fixed sites do not need a floor under the emitter or hanging sign.
struct NoQueries;

impl Surface<u32> for NoQueries {
    fn point_on(&self, _: u32, _: Xz) -> Option<Hit<u32>> {
        panic!("unexpected point query")
    }
    fn visit_bounds(&self, _: u32, _: Xz, _: Xz, _: &mut dyn FnMut(Triangle<u32>)) {
        panic!("unexpected bounds query")
    }
}

/// Hand-supplied answers, deliberately independent of the clipping code.
/// Each test specifies all the candidate faces for a single search region.
#[derive(Default)]
struct Patch {
    hits: Vec<Hit<u32>>,
    faces: Vec<Triangle<u32>>,
}

impl Patch {
    fn street(rows: &[(Xz, f64)]) -> Self {
        Self {
            hits: rows.iter().map(|&(xz, y)| hit(STREET, xz, y)).collect(),
            ..Self::default()
        }
    }

    fn face(&mut self, vertices: [[f32; 3]; 3]) {
        self.faces.push(Triangle {
            id: self.faces.len() as u32,
            support: STREET,
            vertices,
        });
    }

    /// Heights walk the rectangle from the low corner in +Z, then +X.
    fn rect(&mut self, [x, z]: [f32; 2], [u, v]: [f32; 2], y: [f32; 4]) {
        let a = [x, y[0], z];
        let b = [x, y[1], v];
        let c = [u, y[2], v];
        let d = [u, y[3], z];
        self.face([a, b, c]);
        self.face([a, c, d]);
    }
}

impl Surface<u32> for Patch {
    fn point_on(&self, support: u32, xz: Xz) -> Option<Hit<u32>> {
        self.hits
            .iter()
            .find(|h| h.support == support && h.at.xz == xz)
            .copied()
    }

    fn visit_bounds(&self, support: u32, lo: Xz, hi: Xz, visit: &mut dyn FnMut(Triangle<u32>)) {
        assert!(lo[0] < hi[0] && lo[1] < hi[1]);
        for &face in &self.faces {
            if face.support == support {
                visit(face);
            }
        }
    }
}

fn conflict(err: FixtureFault<u32>) -> Box<Conflict<u32>> {
    assert_eq!(err.key, KEY);
    match err.reason {
        Fault::Conflict(details) => details,
        why => panic!("expected a measured conflict, got {why:?}"),
    }
}

#[test]
fn measured_planes_use_final_vertices_and_preserve_vertical_axis() {
    // H = 3 and H = 3 + .04x - .02z. H(5,-2) = 3.24, over the sole
    // H(4,-1) = 3.18 and H(6,-3) = 3.30. Delivery rounds the vertices.
    let at = [5., -2.];
    let len = 1.002_f64.sqrt();
    for (heights, centre, normal, spread) in [
        ([3.; 4], 3.0, [0., 1., 0.], 0.0),
        (
            [2.84, 2.52, 3.16, 3.48],
            3.24,
            [-0.04 / len, 1. / len, 0.02 / len],
            0.06,
        ),
    ] {
        let mut patch = Patch::street(&[(at, centre)]);
        patch.hits[0].normal = normal;
        patch.rect([-8., -8.], [8., 8.], heights);
        let mut sole = [[4., -3.], [4., -1.], [6., -1.], [6., -3.]];
        for _ in 0..2 {
            let checks = [foot(21, Footprint::Convex(&sole), 0., 0.061)];
            let result = fit(
                &FixtureInput {
                    checks: &checks,
                    ..on(at)
                },
                &patch,
            )
            .unwrap();
            assert_eq!(result.reference, Reference::On(patch.hits[0]));
            close(result.frame.dy(), centre);
            let distances = result.measurements[0];
            assert!((distances.min.gap + spread).abs() < 2e-7);
            assert!((distances.max.gap - spread).abs() < 2e-7);
            let hand = result.frame.place(local([6., -3.], 1.08)).unwrap();
            close(hand.world_y, centre + 1.08);
            assert_eq!(hand.xz, [6., -3.]);
            assert_eq!(result.stats.point_queries, 1);
            assert_eq!(result.stats.bounds_queries, 1);
            assert_eq!(result.stats.candidates, 2);
            assert_eq!(result.stats.clipped_faces, 1);
            assert!(result.stats.scratch_bytes >= 14 * std::mem::size_of::<Xz>());
            sole.reverse();
        }
    }
}

#[test]
fn seam_uses_both_adjacent_f32_strips_in_either_order() {
    // The thin sole straddles the delivered P88 Z coordinate by one
    // representable value on either side. Its centre alone misses both ends.
    let z = f32::from_bits(0xc32b_2b02);
    let lo = f32::from_bits(z.to_bits() + 1);
    let hi = f32::from_bits(z.to_bits() - 1);
    let mut patch = Patch::default();
    patch.rect([0., lo], [1., z], [1., 2., 2., 1.]);
    patch.rect([0., z], [1., hi], [2., 3., 3., 2.]);
    let mut ring = [
        [0.25, lo as f64],
        [0.75, lo as f64],
        [0.75, hi as f64],
        [0.25, hi as f64],
    ];
    for _ in 0..2 {
        let checks = [foot(1, Footprint::Convex(&ring), 0., 1.)];
        let result = fit(
            &FixtureInput {
                checks: &checks,
                ..hosted(2.)
            },
            &patch,
        )
        .unwrap();
        let m = result.measurements[0];
        assert_eq!(m.min.at, world([0.25, hi as f64], 3.));
        assert_eq!(m.max.at, world([0.25, lo as f64], 1.));
        assert_eq!((m.min.gap, m.max.gap), (-1., 1.));
        assert_eq!(result.stats.clipped_faces, 4);
        patch.faces.reverse();
        ring.reverse();
    }
}

#[test]
fn high_point_inside_a_foot_and_ridge_crossing_its_edge_both_count() {
    let ring = [[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]];
    let checks = [foot(1, Footprint::Convex(&ring), 0., 0.1)];
    let fixture = FixtureInput {
        checks: &checks,
        ..hosted(3.)
    };
    let mut peak = Patch::default();
    let corners = [[-1., 3., -1.], [-1., 3., 1.], [1., 3., 1.], [1., 3., -1.]];
    for i in 0..4 {
        peak.face([corners[i], corners[(i + 1) % 4], [0.25, 3.5, 0.5]]);
    }
    let failure = conflict(fit(&fixture, &peak).unwrap_err());
    let m = failure.measurements[0];
    close(m.min.at.xz[0], 0.25);
    close(m.min.at.xz[1], 0.5);
    close(m.min.at.world_y, 3.5);
    close(m.min.gap, -0.5);
    close(m.max.gap, 0.);
    assert!(!failure.has_common_height());

    let mut ridge = Patch::default();
    ridge.rect([-2., -2.], [0., 2.], [1., 1., 5., 3.]);
    ridge.rect([0., -2.], [2., 2.], [3., 5., 1., 1.]);
    let failure = conflict(fit(&fixture, &ridge).unwrap_err());
    assert_eq!(failure.measurements[0].min.at, world([0., 1.], 4.5));
    assert_eq!(
        failure.measurements[0].min.source,
        Source::Face {
            support: STREET,
            triangle: 1
        }
    );
}

#[test]
fn area_rejects_an_interior_hole_and_double_delivery_but_ignores_tangency() {
    let ring = [[0., 0.], [4., 0.], [4., 4.], [0., 4.]];
    let checks = [foot(11, Footprint::Convex(&ring), 0., 0.)];
    let fixture = FixtureInput {
        checks: &checks,
        ..hosted(0.)
    };
    let mut patch = Patch::default();
    for (lo, hi) in [
        ([0., 0.], [1., 4.]),
        ([3., 0.], [4., 4.]),
        ([1., 0.], [3., 1.]),
        ([1., 3.], [3., 4.]),
    ] {
        patch.rect(lo, hi, [0.; 4]);
    }
    let bad = |mesh: &Patch, area| {
        let err = fit(&fixture, mesh).unwrap_err();
        assert_eq!(err.part, Part::Check(11));
        let Fault::Coverage {
            support,
            xz,
            expected,
            covered,
        } = err.reason
        else {
            panic!("expected an area discrepancy");
        };
        assert_eq!((support, xz), (STREET, [0., 0.]));
        close(expected, 16.);
        close(covered, area);
    };
    bad(&patch, 12.);
    patch.rect([1., 1.], [3., 3.], [0.; 4]);
    patch.face([[4., 0., 0.], [4., 0., 4.], [5., 8., 2.]]);
    let ok = fit(&fixture, &patch).unwrap();
    assert_eq!((ok.stats.clipped_faces, ok.stats.candidates), (10, 11));
    patch.rect([1., 1.], [3., 3.], [0.; 4]);
    bad(&patch, 20.);
}

#[test]
fn an_explicit_support_survives_reloads_and_cannot_fall_back_to_another_floor() {
    let xz = [178.5, -453.3];
    for y in [-7.0, 0.079, 0.081, 0.11, 8.741766428, 11.972931311] {
        let mut patch = Patch::street(&[(xz, y)]);
        patch.hits.push(hit(GALLERY, xz, y + 3.15));
        let input = FixtureInput {
            mount: Mount::On {
                support: GALLERY,
                xz,
                local_ref_y: 3.15,
            },
            ..on(xz)
        };
        let upper = fit(&input, &patch).unwrap();
        close(upper.frame.dy(), y);
        close(
            upper.frame.place(local(xz, 4.06)).unwrap().world_y,
            y + 4.06,
        );
        assert_eq!(fit(&input, &patch).unwrap(), upper);
        let lower = fit(&on(xz), &patch).unwrap();
        close(
            lower.frame.place(local(xz, 0.91)).unwrap().world_y,
            y + 0.91,
        );
        assert_eq!(lower.stats.point_queries, 1);
        assert_eq!(
            (lower.stats.output_bytes, lower.stats.scratch_bytes),
            (0, 0)
        );
        patch.hits.remove(0);
        let err = fit(&on(xz), &patch).unwrap_err();
        assert_eq!(err.part, Part::Mount);
        assert_eq!(
            err.reason,
            Fault::MissingSupport {
                support: STREET,
                xz
            }
        );
        let checks = [foot(3, Footprint::Point(xz), 0., 0.)];
        let err = fit(
            &FixtureInput {
                checks: &checks,
                ..input
            },
            &patch,
        )
        .unwrap_err();
        assert_eq!(err.part, Part::Check(3));
        assert_eq!(
            err.reason,
            Fault::MissingSupport {
                support: STREET,
                xz
            }
        );
    }
}

#[test]
fn wrong_host_or_missing_permission_is_distinct_from_a_bad_contact() {
    let mut input = hosted(3.);
    input.allowed_hosts = &[OTHER];
    assert_eq!(
        fit(&input, &NoQueries).unwrap_err().reason,
        Fault::UnapprovedHost(HOST)
    );
    let mut checks = [Check {
        id: 8,
        local_y: 0.25,
        against: Against::Fixed {
            source: OTHER,
            at: world([1., 1.], 3.25),
        },
        rule: Rule::Contact { min: 0., max: 0. },
    }];
    let err = fit(
        &FixtureInput {
            checks: &checks,
            ..hosted(3.)
        },
        &NoQueries,
    )
    .unwrap_err();
    assert_eq!(err.part, Part::Check(8));
    assert_eq!(err.reason, Fault::UnapprovedHost(OTHER));

    let allowed = [HOST, OTHER];
    let input = FixtureInput {
        allowed_hosts: &allowed,
        ..hosted(3.)
    };
    let result = fit(
        &FixtureInput {
            checks: &checks,
            ..input
        },
        &NoQueries,
    )
    .unwrap();
    assert_eq!(result.measurements[0].min.source, Source::Fixed(OTHER));
    assert_eq!(result.min_clearance, None);
    checks[0].local_y = 0.0;
    let issue = conflict(
        fit(
            &FixtureInput {
                checks: &checks,
                ..input
            },
            &NoQueries,
        )
        .unwrap_err(),
    );
    assert!(issue.has_common_height());
    close(issue.dy, 3.);
    close(issue.lower.unwrap().dy, 3.25);
    close(issue.measurements[0].min.gap, -0.25);
}

#[test]
fn simultaneous_floor_and_soffit_keep_independent_limits_and_obstacle_ids() {
    let xz = [-205.875, 67.625];
    let patch = Patch::street(&[(xz, 7.6)]);
    let mut checks = [
        Check {
            rule: Rule::Above { required: 1.804 },
            ..foot(6, Footprint::Point(xz), 2., 0.)
        },
        Check {
            id: 7,
            local_y: 3.47,
            against: Against::Fixed {
                source: OTHER,
                at: world(xz, 7.6 + 4.075),
            },
            rule: Rule::Below { required: 0.6 },
        },
    ];
    let ok = fit(
        &FixtureInput {
            checks: &checks,
            ..hosted(7.6)
        },
        &patch,
    )
    .unwrap();
    close(ok.min_clearance.unwrap(), 0.605);
    checks[1].rule = Rule::Below { required: 0.85 };
    let issue = conflict(
        fit(
            &FixtureInput {
                checks: &checks,
                ..hosted(7.6)
            },
            &patch,
        )
        .unwrap_err(),
    );
    assert_eq!(issue.first_rule, checks[1].rule);
    assert_eq!(issue.lower.unwrap().check, 6);
    assert_eq!(issue.upper.unwrap().check, 7);
    assert_eq!(issue.measurements[1].min.source, Source::Fixed(OTHER));
    close(issue.measurements[1].min.gap, 0.605);
    assert!(!issue.has_common_height());
}

#[test]
fn invalid_local_data_do_not_turn_into_valid_world_poses() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        assert!(matches!(
            fit(&hosted(v), &NoQueries).unwrap_err().reason,
            Fault::InvalidHeight(_)
        ));
        assert!(matches!(
            fit(&on([2., v]), &NoQueries).unwrap_err().reason,
            Fault::InvalidPoint(_)
        ));
        let outlets = [outlet(17, Role::Sound, [1., 2.], v)];
        let err = fit(
            &FixtureInput {
                outlets: &outlets,
                ..hosted(1.)
            },
            &NoQueries,
        )
        .unwrap_err();
        assert_eq!(err.part, Part::Outlet(17));
        assert!(matches!(err.reason, Fault::InvalidHeight(_)));
        let frame = fit(&hosted(1.), &NoQueries).unwrap().frame;
        assert!(frame.place(local([v, 0.], 0.)).is_none());
        assert!(frame.place(local([0., 0.], v)).is_none());
    }
    for rule in [
        Rule::Above { required: -0.1 },
        Rule::Below { required: f64::NAN },
        Rule::Contact { min: 1., max: -1. },
    ] {
        let checks = [Check {
            rule,
            ..foot(2, Footprint::Point([0., 0.]), 0., 0.)
        }];
        let err = fit(
            &FixtureInput {
                checks: &checks,
                ..hosted(0.)
            },
            &NoQueries,
        )
        .unwrap_err();
        assert!(matches!(err.reason, Fault::InvalidRule(_)));
    }
}

#[test]
fn invalid_ring_and_invalid_delivered_triangle_report_the_check() {
    let bad = |ring: &[Xz], patch: &Patch| {
        let checks = [foot(77, Footprint::Convex(ring), 0., 0.)];
        let err = fit(
            &FixtureInput {
                checks: &checks,
                ..hosted(0.)
            },
            patch,
        )
        .unwrap_err();
        assert_eq!(err.part, Part::Check(77));
        err.reason
    };
    let a = [0., 0.];
    let b = [0., 1.];
    let c = [1., 1.];
    let d = [1., 0.];
    for ring in [
        &[][..],
        &[a, b],
        &[a, b, d, c],
        &[a, b, c, d, a],
        &[a, b, [0.2, 0.45], c, d],
        &[a, b, [f64::NAN, 1.]],
    ] {
        assert!(matches!(
            bad(ring, &Patch::default()),
            Fault::InvalidFootprint { .. }
        ));
    }
    let ring = [a, b, c, d];
    assert_eq!(
        bad(&ring, &Patch::default()),
        Fault::MissingSupport {
            support: STREET,
            xz: a
        }
    );
    for last in [[0., 1., 2.], [1., f32::NAN, 1.], [-1., 0., 0.]] {
        let mut patch = Patch::default();
        patch.face([[0., 0., 0.], [0., 0., 1.], last]);
        assert_eq!(
            bad(&ring, &patch),
            Fault::InvalidTriangle {
                support: STREET,
                triangle: 0
            }
        );
    }
}

#[test]
fn adapter_cannot_substitute_a_nearby_point_or_a_different_layer() {
    struct Substitution(Hit<u32>);
    impl Surface<u32> for Substitution {
        fn point_on(&self, _: u32, _: Xz) -> Option<Hit<u32>> {
            Some(self.0)
        }
        fn visit_bounds(&self, _: u32, _: Xz, _: Xz, visit: &mut dyn FnMut(Triangle<u32>)) {
            visit(Triangle {
                support: self.0.support,
                id: 9,
                vertices: [[0.; 3]; 3],
            });
        }
    }
    let at = [273.375, 209.80357143]; // 5786
    let nearby = [273.375, 209.83928571]; // 5792, on a separate branch
    let correct = hit(STREET, at, 13.932207969);
    for wrong in [
        hit(STREET, nearby, 13.932379158),
        hit(STREET, at, f64::NAN),
        Hit {
            normal: [0., -1., 0.],
            ..correct
        },
        Hit {
            normal: [0., 1., f64::NAN],
            ..correct
        },
    ] {
        let err = fit(&on(at), &Substitution(wrong)).unwrap_err();
        assert!(matches!(err.reason, Fault::InvalidHit { .. }));
    }
    let wrong = Substitution(hit(GALLERY, at, 13.932207969));
    let expected = Fault::WrongSupport {
        expected: STREET,
        actual: GALLERY,
        triangle: 9,
    };
    assert_eq!(fit(&on(at), &wrong).unwrap_err().reason, expected);
    let ring = [[0., 0.], [1., 0.], [0., 1.]];
    let checks = [foot(4, Footprint::Convex(&ring), 0., 0.)];
    let err = fit(
        &FixtureInput {
            checks: &checks,
            ..hosted(0.)
        },
        &wrong,
    )
    .unwrap_err();
    assert_eq!(err.reason, expected);
}

#[test]
fn coincident_roles_are_legal_but_duplicate_ids_are_not() {
    let point = [1., 3.];
    let mut outlets = [
        outlet(1, Role::Flame, point, 0.865),
        outlet(2, Role::Sound, point, 0.865),
    ];
    let ok = fit(
        &FixtureInput {
            outlets: &outlets,
            ..hosted(0.8)
        },
        &NoQueries,
    )
    .unwrap();
    assert_eq!(ok.outlet(1).unwrap().at, ok.outlet(2).unwrap().at);
    assert!(ok.outlet(0).is_none());
    outlets[1].id = 1;
    let err = fit(
        &FixtureInput {
            outlets: &outlets,
            ..hosted(0.8)
        },
        &NoQueries,
    )
    .unwrap_err();
    assert_eq!(
        (err.part, err.reason),
        (Part::Outlet(1), Fault::DuplicateId)
    );
    let checks = [foot(7, Footprint::Point(point), 0., 0.); 2];
    let err = fit(
        &FixtureInput {
            checks: &checks,
            ..hosted(0.)
        },
        &Patch::street(&[(point, 0.)]),
    )
    .unwrap_err();
    assert_eq!((err.part, err.reason), (Part::Check(7), Fault::DuplicateId));
}

#[test]
fn the_exact_step_band_accepts_the_boundary_and_rejects_both_neighbours() {
    let point = [1., 0.];
    let patch = Patch::street(&[(point, 3.)]);
    let checks = [Check {
        rule: Rule::Contact {
            min: 0.095,
            max: 0.095,
        },
        ..foot(0, Footprint::Point(point), 0., 0.)
    }];
    let at = 3.0_f64 + 0.095;
    let input = |dy| FixtureInput {
        checks: &checks,
        ..hosted(dy)
    };
    let correct = fit(&input(at), &patch).unwrap();
    close(correct.measurements[0].min.gap, 0.095);
    for bits in [at.to_bits() - 1, at.to_bits() + 1] {
        let issue = conflict(fit(&input(f64::from_bits(bits)), &patch).unwrap_err());
        assert_eq!(issue.lower.unwrap().dy, at);
        assert_eq!(issue.upper.unwrap().dy, at);
        assert!(issue.has_common_height());
    }
}

#[test]
fn a_new_revision_cannot_reuse_an_old_face_or_accumulate_its_height() {
    let xz = [-323.375, -98.375]; // corner between 1041 and 1040
    let outlets = [outlet(11, Role::Look, xz, 1.46)];
    let input = FixtureInput {
        outlets: &outlets,
        ..on(xz)
    };
    let mut surface = Patch::default();
    for (triangle, ground) in [(23, 1.242579848), (71, 1.514088735), (23, 1.242579848)] {
        let mut here = hit(STREET, xz, ground);
        here.triangle = triangle;
        surface.hits.push(here);
        let fresh = fit(&input, &surface).unwrap();
        assert_eq!(fresh.reference, Reference::On(here));
        assert_eq!(fresh.outlet(11).unwrap().at, world(xz, ground + 1.46));
        surface.hits.clear();
        assert!(matches!(
            fit(&input, &surface).unwrap_err().reason,
            Fault::MissingSupport { .. }
        ));
    }
}
