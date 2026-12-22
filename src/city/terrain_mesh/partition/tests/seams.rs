use super::*;

#[test]
fn near_vertical_shared_segment_orders_stations_by_z_when_x_repeats() {
    let a = [256., 4.];
    let b = [f64::from_bits(256_f64.to_bits() + 1), 0.];
    let line = [a, b];
    let right = [b, [260., 0.], [260., 4.], a];
    let left = [a, [252., 4.], [252., 0.], b];
    let r = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let l = [EdgeRef::reversed(1), EdgeRef::forward(3)];
    let input = StreetInput {
        patches: &[patch(1, &r), patch(2, &l)],
        edges: &[
            edge(1, EdgeKind::Seam, &line),
            edge(2, EdgeKind::Limit, &right),
            edge(3, EdgeKind::Limit, &left),
        ],
        ..Default::default()
    };
    let shape = tile("across", Mat::Paving, rect(255., 1., 261., 3.));
    let split = partition(&input, &[shape], &[(base(1), &[0]), (base(2), &[])]).unwrap();
    let chain = &split.boundaries[&(LAND, 1)];
    assert_eq!(chain.len(), 3);
    assert_eq!(split.stats.propagated_cuts, 2);
    let pts = [a, [a[0], 3.], [b[0], 1.], b];
    for (r, ps) in chain.iter().zip(pts.windows(2)) {
        assert_eq!(ends(&split, *r), [ps[0], ps[1]]);
    }
    assert_eq!(
        chain.iter().map(|r| r.reverse).collect::<Vec<_>>(),
        [true, false, true]
    );
    close(areas(&split).values().sum(), 32.);
}

#[test]
fn cut_03_joint_62_keeps_the_axis_on_both_dry_sides() {
    let (w, e, m, z) = (-218.35000610351562, -208.64999389648438, -213.375, -53.125);
    let joint = [[e, z], [w, z]];
    let old = [[w, z], [w, -62.125], [e, -62.125], [e, z]];
    let new = [[e, z], [e, -45.0], [w, -45.0], [w, z]];
    let edges = [
        edge(62, EdgeKind::Seam, &joint),
        edge(63, EdgeKind::Limit, &old),
        edge(64, EdgeKind::Limit, &new),
    ];
    let a = [EdgeRef::forward(62), EdgeRef::forward(63)];
    let b = [EdgeRef::reversed(62), EdgeRef::forward(64)];
    let centre = [-62.125, z].map(|v| Station {
        xz: [m, v],
        half_width_m: 4.7,
        crown_m: 0.0,
    });
    let patches = [
        Patch {
            profile: Profile::Street { centre: &centre },
            ..patch(31, &a)
        },
        Patch {
            spacing_m: 2.0,
            ..patch(482, &b)
        },
    ];
    let input = StreetInput {
        edges: &edges,
        patches: &patches,
        ..Default::default()
    };
    let dry = |id| PatchFinish {
        material: Mat::DryCut,
        ..base(id)
    };
    let split = partition(&input, &[], &[(dry(482), &[]), (dry(31), &[])]).unwrap();
    let chain = &split.boundaries[&(LAND, 62)];
    assert_eq!(chain.len(), 2);
    assert_eq!(ends(&split, chain[0]), [[e, z], [m, z]]);
    assert_eq!(ends(&split, chain[1]), [[m, z], [w, z]]);
    assert!(chain.iter().all(|r| r.reverse));
    assert_eq!(split.patches.len(), 2);
    assert_eq!(split.stats.propagated_cuts, 1);
    assert!(split.links.is_empty());
    close(areas(&split)[&Mat::DryCut], (e - w) * 17.125);
    let surface = deliver(&split, &input);
    for r in chain {
        let delivered = surface.boundary(LAND, 10000 + r.id).unwrap();
        assert_eq!(delivered.kind, EdgeKind::Seam);
        for part in &delivered.parts {
            assert!(part.forward.is_some() && part.reverse.is_some());
        }
    }
}

#[test]
fn neighbour_only_crossings_split_source_intervals_in_both_directions() {
    let common = [[8., 0.], [0., 0.]];
    let lower = [[0., 0.], [0., -2.], [8., -2.], [8., 0.]];
    let upper = [[8., 0.], [8., 2.], [0., 2.], [0., 0.]];
    let mut edges = [
        edge(1, EdgeKind::Seam, &common),
        edge(2, EdgeKind::Limit, &lower),
        edge(3, EdgeKind::Limit, &upper),
    ];
    let a = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let b = [EdgeRef::reversed(1), EdgeRef::forward(3)];
    let mut parents = [patch(4, &a), patch(5, &b)];
    let shapes = [
        tile("below", Mat::Paving, rect(1., -3., 3., 1.)),
        tile("above", Mat::Cobbles, rect(4., -1., 6., 3.)),
    ];
    let run =
        |parents: &[Patch<'_>], edges: &[Boundary<'_>], selection: &[(PatchFinish, &[usize])]| {
            partition(
                &StreetInput {
                    patches: parents,
                    edges,
                    ..Default::default()
                },
                &shapes,
                selection,
            )
            .unwrap()
        };
    let split = run(&parents, &edges, &[(base(4), &[0]), (base(5), &[1])]);
    parents.reverse();
    edges.reverse();
    assert_eq!(
        split,
        run(&parents, &edges, &[(base(5), &[1]), (base(4), &[0])])
    );
    assert_eq!(split.stats.propagated_cuts, 4);
    let chain = &split.boundaries[&(LAND, 1)];
    let x = [8., 6., 4., 3., 1., 0.];
    assert_eq!(chain.len(), x.len() - 1);
    for (r, span) in chain.iter().zip(x.windows(2)) {
        assert_eq!(ends(&split, *r), [[span[0], 0.], [span[1], 0.]]);
        let source = split.edges[r.id as usize].parts[0];
        assert_eq!(source.source, Src::Boundary(1));
        assert!(source.reverse && r.reverse);
        assert_eq!(
            (source.t0, source.t1),
            (1. - span[0] / 8., 1. - span[1] / 8.)
        );
    }
    let sums = areas(&split);
    assert_eq!(sums[&Mat::Ground], 24.);
    assert_eq!(sums[&Mat::Cobbles], 4.);
    assert_eq!(sums[&Mat::Paving], 4.);
}

fn transition(
    back: bool,
    bad_direction: bool,
    duplicate: bool,
) -> Result<(FinishSplit, StreetSurface)> {
    let from = [[0., -2.], [0., 0.], [0., 2.]];
    let to = [[0., 2.], [0., 0.], [0., -2.]];
    let west = [[0., 2.], [-2., 2.], [-2., -2.], [0., -2.]];
    let east = [[0., -2.], [2., -2.], [2., 2.], [0., 2.]];
    let edges = [
        edge(1, EdgeKind::Threshold, &from),
        edge(2, EdgeKind::Limit, &west),
        edge(3, EdgeKind::Threshold, &to),
        edge(4, EdgeKind::Limit, &east),
    ];
    let a = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let b = [EdgeRef::forward(3), EdgeRef::forward(4)];
    let patches = [
        patch(5, &a),
        Patch {
            support: DECK,
            profile: Profile::Level { world_y: 0.095 },
            ..patch(6, &b)
        },
    ];
    let first = Link {
        id: LinkId(8),
        from: LAND,
        from_edge: EdgeRef::forward(1),
        to: DECK,
        to_edge: EdgeRef {
            id: 3,
            reverse: !bad_direction,
        },
    };
    let second = if duplicate {
        Link {
            id: LinkId(9),
            ..first
        }
    } else {
        Link {
            id: LinkId(3),
            from: DECK,
            from_edge: first.to_edge,
            to: LAND,
            to_edge: first.from_edge,
        }
    };
    let links = [first, second];
    let input = StreetInput {
        edges: &edges,
        patches: &patches,
        pads: &[],
        links: if back { &links } else { &links[..1] },
    };
    let shapes = [
        tile("below", Mat::Paving, rect(-3., -4., 1., -1.)),
        tile("above", Mat::Cobbles, rect(-1., 1., 3., 4.)),
    ];
    let split = partition(
        &input,
        &shapes,
        &[
            (base(5), &[0]),
            (
                PatchFinish {
                    support: DECK,
                    ..base(6)
                },
                &[1],
            ),
        ],
    )?;
    let surface = deliver(&split, &input);
    Ok((split, surface))
}

#[test]
fn one_way_and_return_links_share_geometry_but_keep_their_own_permission() {
    for back in [false, true] {
        let (split, surface) = transition(back, false, false).unwrap();
        assert_eq!(split.stats.propagated_cuts, 2);
        assert_eq!(split.links.len(), if back { 8 } else { 4 });
        assert_eq!(surface.links().len(), split.links.len());
        let outbound: Vec<_> = split
            .links
            .iter()
            .filter(|l| l.parent == LinkId(8))
            .collect();
        assert_eq!(outbound.len(), 4);
        for (i, pair) in outbound.into_iter().enumerate() {
            let z = i as f64 - 2.;
            assert_eq!(ends(&split, pair.from), [[0., z], [0., z + 1.]]);
            assert_eq!(ends(&split, pair.from), ends(&split, pair.to));
            assert_ne!(pair.from.id, pair.to.id);
            let target = &split.edges[pair.to.id as usize].parts[0];
            assert_eq!(target.source, Src::Boundary(3));
            assert!(target.reverse);
            assert_eq!(target.segment, 1 - i as u32 / 2);
            let chain = surface.boundary(LAND, pair.from.id + 10000).unwrap();
            assert!(!chain.parts.is_empty());
            for part in &chain.parts {
                let slot = part.forward.or(part.reverse).unwrap();
                let first = surface.edge(slot).unwrap();
                let other = surface.edge(first.other.unwrap()).unwrap();
                assert_eq!(other.other, Some(slot));
                assert!(first.link.is_some());
                assert_eq!(other.link.is_some(), back);
            }
        }
        close(areas(&split).values().sum(), 16.);
    }
}

#[test]
fn wrong_direction_and_two_outbound_permissions_stop_at_the_link() {
    for (reversed, duplicate, id) in [(true, false, 8), (false, true, 9)] {
        let e = transition(duplicate, reversed, duplicate).err().unwrap();
        assert_eq!(e.kind, Fault::InvalidLink);
        assert_eq!(e.source, Some(Src::Link(LinkId(id))));
        assert_eq!((e.support, e.patch), (Some(LAND), Some(5)));
        assert_eq!(e.xz, Some([0., -2.]));
    }
}
