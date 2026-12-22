use super::*;

#[test]
fn hidden_rows_keep_claims_and_reversed_coincident_segments_keep_their_source() {
    let outer = rect(0., 0., 10., 10.);
    let cover = rect(0.5, 0.5, 6., 5.);
    let mut reversed = tile("last", Mat::Paving, cover);
    reversed.xz.reverse();
    let shapes = [
        tile("hidden", Mat::Limestone, rect(1., 1., 3., 4.)),
        tile("earlier", Mat::Yard, cover),
        reversed,
        tile("touching", Mat::Cobbles, rect(10., 3., 15., 4.)),
        tile("distant", Mat::Cobbles, rect(300., 4., 301., 5.)),
    ];
    let split = single(&outer, &shapes, &[2, 0, 1, 4, 3]).unwrap();
    assert_eq!(split.stats.candidates, 4);
    assert_eq!(
        split
            .claims
            .iter()
            .map(|c| (c.row, c.wins))
            .collect::<Vec<_>>(),
        [(0, false), (1, false), (2, true)]
    );
    assert_eq!(
        (split.patches.len(), split.stats.seams, split.stats.holes),
        (2, 4, 1)
    );
    assert!(split.stats.hidden_intervals >= 4);
    for e in split.edges.iter().filter(|e| e.kind == EdgeKind::Seam) {
        assert_eq!(e.parts.len(), 2);
        assert_eq!(e.parts[0].source, Src::Outline(1));
        assert_eq!(e.parts[1].source, Src::Outline(2));
        assert_ne!(e.parts[0].reverse, e.parts[1].reverse);
    }
    let sums = areas(&split);
    assert_eq!(sums[&Mat::Paving], 24.75);
    assert_eq!(sums[&Mat::Ground], 75.25);
}

#[test]
fn equal_stone_merges_across_ribbons_but_retains_a_step() {
    let outer = rect(0., 0., 8., 4.);
    let mut shapes = [
        tile("west", Mat::Limestone, rect(-1., -1., 4., 5.)),
        tile("east", Mat::Limestone, rect(4., -1., 9., 5.)),
    ];
    let plain = single(&outer, &shapes, &[0, 1]).unwrap();
    assert_eq!((plain.patches.len(), plain.stats.seams), (1, 0));
    for (part, row) in shapes.iter_mut().enumerate() {
        row.source = FinishSource::Stair { fixture: 7, part };
    }
    let step = single(&outer, &shapes, &[0, 1]).unwrap();
    assert_eq!((step.patches.len(), step.stats.seams), (2, 1));
    assert_eq!(areas(&plain), areas(&step));
    assert_eq!(
        step.edges
            .iter()
            .find(|e| e.kind == EdgeKind::Seam)
            .unwrap()
            .parts
            .len(),
        2
    );
}

#[test]
fn a_ribbon_crossing_water_stops_at_both_banks_and_leaves_the_deck_alone() {
    let outer = rect(0., 0., 10., 10.);
    let pond = rect(3., 3., 7., 7.);
    let deck = rect(2., 2., 8., 8.);
    let edges = [
        edge(1, EdgeKind::Limit, &outer),
        edge(2, EdgeKind::Water, &pond),
        edge(3, EdgeKind::Drop, &deck),
    ];
    let a = [EdgeRef::reversed(1)];
    let b = [EdgeRef::forward(3)];
    let hole = [EdgeRef::forward(2)];
    let holes: &[&[EdgeRef]] = &[&hole];
    let parents = [
        Patch {
            holes,
            ..patch(1, &a)
        },
        Patch {
            support: DECK,
            profile: Profile::Level { world_y: 4.25 },
            ..patch(3, &b)
        },
    ];
    let input = StreetInput {
        edges: &edges,
        patches: &parents,
        ..Default::default()
    };
    let shapes = [tile("street", Mat::Cobbles, rect(4., -1., 6., 11.))];
    let upper = PatchFinish {
        support: DECK,
        owner: TopOwner::External,
        material: Mat::Yard,
        ..base(3)
    };
    let split = partition(&input, &shapes, &[(base(1), &[0]), (upper, &[])]).unwrap();
    assert_eq!(split.boundaries[&(DECK, 3)].len(), 4);
    assert_eq!(split.boundaries[&(LAND, 2)].len(), 8);
    assert!(split.links.is_empty());
    assert_eq!(at(&split, LAND, [5., 5.]), None);
    assert_eq!(at(&split, LAND, [5., 2.5]), Some(Mat::Cobbles));
    assert_eq!(at(&split, DECK, [5., 5.]), Some(Mat::Yard));
    let sums = areas(&split);
    assert_eq!(
        (sums[&Mat::Ground], sums[&Mat::Cobbles], sums[&Mat::Yard]),
        (72., 12., 36.)
    );
    let surface = deliver(&split, &input);
    assert!(surface.point_on(LAND, [5., 5.]).is_none());
    assert_eq!(surface.point_on(DECK, [5., 5.]).unwrap().world_y, 4.25);
}

#[test]
fn separate_island_inside_hole_has_no_implicit_access_or_base_below() {
    let outer = rect(0., 0., 10., 10.);
    let pond = rect(2., 2., 8., 8.);
    let island = rect(3., 3., 7., 7.);
    let edges = [
        edge(1, EdgeKind::Limit, &outer),
        edge(2, EdgeKind::Hole, &pond),
        edge(3, EdgeKind::Limit, &island),
    ];
    let a = [EdgeRef::forward(1)];
    let b = [EdgeRef::forward(3)];
    let hole = [EdgeRef::forward(2)];
    let holes: &[&[EdgeRef]] = &[&hole];
    let parents = [
        Patch {
            holes,
            ..patch(1, &a)
        },
        patch(3, &b),
    ];
    let input = StreetInput {
        edges: &edges,
        patches: &parents,
        ..Default::default()
    };
    let shapes = [tile("entirely in hole", Mat::Paving, rect(3., 3., 7., 7.))];
    let split = partition(&input, &shapes, &[(base(1), &[0]), (base(3), &[0])]).unwrap();
    assert_eq!(
        split.claims,
        [SplitClaim {
            support: LAND,
            patch: 3,
            row: 0,
            wins: true
        }]
    );
    assert!(split.links.is_empty());
    assert_eq!(split.stats.holes, 1);
    assert_eq!(areas(&split)[&Mat::Ground], 64.);
    let surface = deliver(&split, &input);
    assert!(surface.point_on(LAND, [2.5, 4.]).is_none());
    assert!(surface.point_on(LAND, [5., 5.]).is_some());
}

#[test]
fn outside_tangency_claims_nothing_and_a_pinched_inside_ring_is_localised() {
    let outer = rect(0., 0., 10., 10.);
    let mut touching = FinishOutline {
        source: FinishSource::Wagon,
        material: Mat::Cobbles,
        xz: vec![[0., 5.], [-2., 4.], [-3., 5.], [-2., 6.]],
    };
    let outside = single(&outer, std::slice::from_ref(&touching), &[0]).unwrap();
    assert!(outside.claims.is_empty());
    assert_eq!(areas(&outside)[&Mat::Ground], 100.);
    for p in &mut touching.xz {
        p[0] = -p[0];
    }
    let err = single(&outer, &[touching], &[0]).unwrap_err();
    assert_eq!(err.kind, Fault::PinchedRing);
    assert_eq!((err.patch, err.xz), (Some(31), Some([0., 5.])));
}

#[test]
fn incomplete_or_ambiguous_finish_selection_is_rejected() {
    let outer = rect(0., 0., 10., 10.);
    let ring = [EdgeRef::forward(1)];
    let input = StreetInput {
        patches: &[patch(1, &ring)],
        edges: &[edge(1, EdgeKind::Limit, &outer)],
        ..Default::default()
    };
    let shapes = [tile("road", Mat::Cobbles, outer)];
    let fail = |rows: &[(PatchFinish, &[usize])]| partition(&input, &shapes, rows).unwrap_err();
    assert_eq!(fail(&[]).kind, Fault::MissingSelection);
    assert_eq!(
        fail(&[(base(1), &[]), (base(1), &[0])]).kind,
        Fault::DuplicateId
    );
    assert_eq!(fail(&[(base(1), &[0, 0])]).kind, Fault::InvalidSelection);
    assert_eq!(fail(&[(base(1), &[11])]).source, Some(Src::Outline(11)));
    assert_eq!(fail(&[(base(1), &[]), (base(999), &[])]).patch, Some(999));
    let external = PatchFinish {
        owner: TopOwner::External,
        ..base(1)
    };
    assert_eq!(fail(&[(external, &[0])]).kind, Fault::InvalidSelection);
    let broken = FinishOutline {
        source: FinishSource::Wagon,
        material: Mat::Cobbles,
        xz: vec![[0., 0.], [8., 8.], [0., 8.], [8., 0.]],
    };
    let err = single(&outer, &[broken], &[0]).unwrap_err();
    assert_eq!(err.kind, Fault::InvalidOutline);
    assert_eq!(
        (err.source, err.xz),
        (Some(Src::Outline(0)), Some([4., 4.]))
    );
}

#[test]
fn doubled_divider_t_junction_overlap_and_open_boundary_have_no_fallback() {
    let square = rect(0., 0., 4., 4.);
    let a = [EdgeRef::forward(1)];
    let b = [EdgeRef::forward(2)];
    let pair = |other: &[Xz]| {
        partition(
            &StreetInput {
                patches: &[patch(1, &a), patch(2, &b)],
                edges: &[
                    edge(1, EdgeKind::Limit, &square),
                    edge(2, EdgeKind::Limit, other),
                ],
                ..Default::default()
            },
            &[],
            &[(base(1), &[]), (base(2), &[])],
        )
        .unwrap_err()
    };
    assert_eq!(pair(&rect(4., 0., 8., 4.)).kind, Fault::UnsharedEdge);
    assert_eq!(
        pair(&[[4., 2.], [6., 0.], [6., 4.], [4., 2.]]).kind,
        Fault::UnsharedEdge
    );
    assert_eq!(pair(&rect(2., -1., 7., 3.)).kind, Fault::Overlap);
    assert_eq!(pair(&rect(1., 1., 2., 2.)).kind, Fault::Overlap);
    assert_eq!(pair(&square[..4]).kind, Fault::OpenRing);
    let input = StreetInput {
        patches: &[patch(1, &a)],
        edges: &[edge(1, EdgeKind::Seam, &square)],
        ..Default::default()
    };
    assert_eq!(
        partition(&input, &[], &[(base(1), &[])]).unwrap_err().kind,
        Fault::UnsharedEdge
    );
}

#[test]
fn hole_touch_and_broken_pad_identify_the_first_host_and_segment() {
    let outer = rect(0., 0., 8., 8.);
    let touching = rect(2., 2., 8., 5.);
    let ring = [EdgeRef::forward(1)];
    let h = [EdgeRef::forward(2)];
    let holes: &[&[EdgeRef]] = &[&h];
    let input = StreetInput {
        patches: &[Patch {
            holes,
            ..patch(7, &ring)
        }],
        edges: &[
            edge(1, EdgeKind::Limit, &outer),
            edge(2, EdgeKind::Hole, &touching),
        ],
        ..Default::default()
    };
    let err = partition(&input, &[], &[(base(7), &[])]).unwrap_err();
    assert_eq!(
        (err.kind, err.patch, err.source),
        (Fault::InvalidHole, Some(7), Some(Src::Boundary(2)))
    );
    assert_eq!(err.xz, Some([8., 2.]));
    let crossed = [[1., 1.], [5., 5.], [1., 5.], [5., 1.]];
    let bad = StreetInput {
        patches: &[patch(7, &ring)],
        edges: &input.edges[..1],
        pads: &[Pad {
            id: 1057,
            support: LAND,
            xz: &crossed,
            world_y: 1.,
            blend_m: 2.,
        }],
        links: &[],
    };
    let err = partition(&bad, &[], &[(base(7), &[])]).unwrap_err();
    assert_eq!(
        (err.kind, err.patch, err.source),
        (Fault::InvalidGuide, Some(7), Some(Src::Pad(1057)))
    );
    assert_eq!((err.segment, err.xz), (Some(0), Some([3., 3.])));
}

#[test]
fn local_boxes_bound_work_when_many_disjoint_parents_use_the_same_support() {
    const N: usize = 128;
    let x = |i| (i as f64) * 16.;
    let blocks: Vec<_> = (0..N).map(|i| rect(x(i), 0., x(i) + 10., 10.)).collect();
    let edges: Vec<_> = blocks
        .iter()
        .enumerate()
        .map(|(i, b)| edge(i as u32, EdgeKind::Limit, b))
        .collect();
    let refs: Vec<_> = (0..N).map(|i| [EdgeRef::forward(i as u32)]).collect();
    let patches: Vec<_> = refs
        .iter()
        .enumerate()
        .map(|(i, r)| patch(i as u32, r))
        .collect();
    let shapes: Vec<_> = (0..N)
        .map(|i| tile("local", Mat::Yard, rect(x(i) + 2., 2., x(i) + 8., 8.)))
        .collect();
    let rows: Vec<_> = (0..N).map(|i| [i]).collect();
    let selected: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| (base(i as u32), r.as_slice()))
        .collect();
    let input = StreetInput {
        edges: &edges,
        patches: &patches,
        ..Default::default()
    };
    let split = partition(&input, &shapes, &selected).unwrap();
    assert_eq!(split.stats.parents, N);
    assert_eq!(split.stats.parent_pairs, 0);
    assert_eq!(split.stats.candidates, N);
    assert_eq!(split.stats.max_local_segments, 8);
    assert_eq!(split.stats.max_local_intervals, 8);
    assert_eq!(split.stats.segment_pairs, 0);
    assert_eq!(split.stats.edge_pairs, [8 * N; 2]);
    assert_eq!(split.stats.seams, N * 4);
    assert_eq!(split.edges.len(), N * 8);
    assert!(split.stats.buffer_bytes >= split.edges.len() * size_of::<SplitEdge>());
    close(areas(&split).values().sum(), N as f64 * 100.);
}
