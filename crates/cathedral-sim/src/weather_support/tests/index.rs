use super::*;

#[test]
fn old_map_extent_has_one_reference_per_covered_cell_for_one_street_group() {
    // Measurable baseline with just the regional domain, not a city-wide
    // cost claim. The production stats also include host-supplied parts.
    let slab = Shape::floor(bounds(-402.5, 385., -500., 390.), 3.);
    let fixed = [slab.mesh(9)];
    let city = input(bounds(-620., 550., -700., 520.), &fixed);
    let index = prepare(&city).unwrap();
    let stats = index.stats();
    assert_eq!((stats.cells, stats.references), (585 * 610, 176_170));
    assert_eq!(
        (stats.groups, stats.max_cell_groups, stats.fixed_triangles),
        (1, 1, 2)
    );
    assert!(stats.buffer_bytes >= (stats.cells + 1 + stats.references) * 4);
    assert!(stats.buffer_bytes < 8 * 1024 * 1024);
    let frame = Frame::new(&city, 0);
    for p in [[-402.5, -500.], [385., 390.], [-353.375, -94.625]] {
        assert_eq!(vertical(&index, &frame, p).point[1], 3.);
    }
    let count = frame.take_cost();
    assert_eq!((count.columns, count.segments, count.cells), (3, 0, 3));
    assert_eq!((count.groups, count.triangles), (3, 6));
    assert_eq!(frame.take_cost(), QueryCost::default());
}

#[test]
fn neighbour_only_query_and_unique_candidates_across_cells() {
    let area = bounds(-100., 100., -10., 10.);
    let shapes: Vec<_> = (-45..45)
        .map(|i| {
            let x = 2. * f64::from(i);
            Shape::floor(bounds(x, x + 1., 0., 1.), 0.)
        })
        .collect();
    let mut fixed: Vec<_> = shapes
        .iter()
        .enumerate()
        .map(|(i, s)| s.mesh(i as u32))
        .collect();
    let mut sheet = Shape::default();
    sheet.plate(area, 3., Receiver::Part(1), CANVAS, Roles::SHEET);
    fixed.push(sheet.mesh(200));
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let r = index
        .cover_at(&frame, eye([0.25, 0.3], GROUND, 0.))
        .unwrap();
    assert_eq!(r.rain.unwrap().face.source, 200);
    let point = frame.take_cost();
    assert_eq!(
        (point.cells, point.references, point.groups, point.triangles),
        (1, 2, 2, 4)
    );
    let hit = index
        .trace(&frame, [-1., 5., -1.], [2.5, 1., 2.5], Ray::Rain)
        .unwrap()
        .unwrap();
    assert_eq!(hit.face.source, 200);
    let ray = frame.take_cost();
    assert_eq!(
        (ray.segments, ray.cells, ray.groups, ray.triangles),
        (1, 9, 4, 8)
    );
    assert!(ray.references > ray.groups);
    let clear = index
        .trace(&frame, [-85., 10., -9.], [85., 12., 9.], Ray::Light)
        .unwrap();
    assert!(clear.is_none());
    assert!(frame.take_cost().cells < 300);
}

#[test]
fn invalid_sources_indices_supports_and_degenerate_faces_are_rejected() {
    let r = bounds(-2., 2., -2., 2.);
    let floor = Shape::floor(r, 0.);
    let fixed = [floor.mesh(22)];
    let mut city = input(r, &fixed);
    city.supports = &[DECK];
    let err = prepare(&city).unwrap_err();
    assert_eq!(
        (err.kind, err.support, err.source, err.triangle),
        (Fault::UnknownSupport, Some(GROUND), Some(22), Some(0))
    );
    city.supports = &[GROUND, GROUND];
    assert_eq!(prepare(&city).unwrap_err().kind, Fault::DuplicateSupport);
    let duplicates = [floor.mesh(22), floor.mesh(22)];
    assert_eq!(
        prepare(&input(r, &duplicates)).unwrap_err().kind,
        Fault::DuplicateSource
    );
    for bad in [
        bounds(0., 0., 0., 1.),
        bounds(0., 1., 2., 1.),
        bounds(f64::NAN, 1., 0., 2.),
    ] {
        assert_eq!(
            prepare(&input(bad, &fixed)).unwrap_err().kind,
            Fault::BadBounds
        );
    }
    assert_eq!(
        prepare(&input(bounds(-1e9, 1e9, 0., 10.), &fixed))
            .unwrap_err()
            .kind,
        Fault::Capacity
    );
    let mut broken = floor.clone();
    broken.triangles[0].corners[1] = 100;
    assert_eq!(
        prepare(&input(r, &[broken.mesh(1)])).unwrap_err().kind,
        Fault::InvalidIndex
    );
    for corner in [[f32::INFINITY, 0., 2.], [-2., 0., -2.], [-2., 0., -3.]] {
        broken = floor.clone();
        broken.vertices[1] = corner;
        assert_eq!(
            prepare(&input(r, &[broken.mesh(7)])).unwrap_err().kind,
            Fault::InvalidTriangle
        );
    }
}

#[test]
fn conflicting_owners_and_non_finite_queries_are_diagnostic() {
    let r = bounds(-2., 2., -2., 2.);
    let floor = Shape::floor(r, 0.);
    let mut copy = floor.clone();
    copy.triangles[0].material = TIMBER;
    for fixed in [[floor.mesh(2), copy.mesh(5)], [copy.mesh(5), floor.mesh(2)]] {
        let city = input(r, &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        let err = index.wet_surface(&frame, GROUND, [-1., 0.]).unwrap_err();
        assert_eq!(
            (err.kind, err.source, err.other.unwrap().source),
            (Fault::ConflictingFaces, Some(2), 5)
        );
        assert_eq!(err.revision, 43);
        assert_eq!(err.xz, Some([-1., 0.]));
        assert_eq!(
            index
                .wet_surface(&frame, GROUND, [f64::NAN, 0.])
                .unwrap_err()
                .kind,
            Fault::InvalidPoint
        );
        for drop in [
            sky([0., 0.], 1., 1.),
            sky([0., 0.], 0., 1.),
            sky([f64::INFINITY, 0.], 1., 0.),
        ] {
            assert_eq!(
                index.fall(&frame, drop).unwrap_err().kind,
                Fault::InvalidSegment
            );
        }
        let mut bad = body([0., 0.], GROUND, 0.);
        bad.top_y = bad.bottom_y;
        assert_eq!(
            index
                .waiting_cover(&frame, bad, DOWN, &mut WaitingScratch::default())
                .unwrap_err()
                .kind,
            Fault::BadBounds
        );
    }
}

#[test]
fn changed_leaves_are_checked_and_committed_together() {
    let r = bounds(-5., 5., -5., 5.);
    let envelope = bounds(-2., 2., -2., 2.);
    let floor = Shape::floor(r, 0.);
    let mut lid = Shape::default();
    lid.plate(envelope, 5., Receiver::Part(3), TIMBER, Roles::SHEET);
    let empty = Shape::default();
    let fixed = [floor.mesh(1)];
    let slots = [
        Opening {
            envelope,
            initial: lid.mesh(2),
        },
        Opening {
            envelope,
            initial: empty.mesh(3),
        },
    ];
    let mut city = input(r, &fixed);
    city.openings = &slots;
    let mut index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let before = index.stats();
    let mut invalid = lid.clone();
    invalid.vertices[1][0] = -2.01;
    let error = index
        .update(&frame, &[empty.mesh(2), invalid.mesh(3)])
        .unwrap_err();
    assert_eq!(
        (error.kind, error.source),
        (Fault::OutsideEnvelope, Some(3))
    );
    assert_eq!(
        index
            .update(&frame, &[empty.mesh(2), empty.mesh(2)])
            .unwrap_err()
            .kind,
        Fault::DuplicateSource
    );
    assert_eq!(
        index.update(&frame, &[empty.mesh(99)]).unwrap_err().kind,
        Fault::UnknownOpening
    );
    assert_eq!(index.update(&frame, &[]).unwrap().generation, 0);
    assert_eq!(index.stats(), before);
    assert_eq!(vertical(&index, &frame, [0., 0.]).face.source, 2);
    let change = index.update(&frame, &[empty.mesh(2), lid.mesh(3)]).unwrap();
    assert_eq!(
        (change.changed, change.triangles, change.generation),
        (2, 2, 1)
    );
    assert_eq!(index.stats().references, before.references);
    assert_eq!(
        index.update(&frame, &[]).unwrap_err().kind,
        Fault::StaleGeneration
    );
    let now = Frame::new(&city, index.generation());
    assert_eq!(vertical(&index, &now, [0., 0.]).face.source, 3);
    let changed = CoverInput {
        revision: 44,
        ..city
    };
    assert_eq!(
        index
            .fall(&Frame::new(&changed, 1), sky([0., 0.], 8., -1.))
            .unwrap_err()
            .kind,
        Fault::StaleRevision
    );
}
