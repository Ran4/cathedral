use super::*;
use cathedral_sim::street_surface::Margin;

fn fault(surface: &StreetSurface, patches: &[PatchFinish], edges: &[EdgeFinish]) -> MeshFault {
    build(surface, &FinishPlan { patches, edges })
        .err()
        .expect("expected rejection")
}

#[test]
fn assignments_are_total_and_exclusive_even_across_a_reversed_seam() {
    let surface = joined(false);
    let mut edges = openings(&surface);
    let a = finish(10, Mat::Cobbles);
    let b = finish(20, Mat::Ground);
    let patches = [a, b];
    assert_eq!(
        fault(&surface, &[a], &edges),
        MeshFault::MissingPatch(LAND, 20)
    );
    assert_eq!(
        fault(&surface, &[a, b, a], &edges),
        MeshFault::DuplicatePatch(LAND, 10)
    );
    assert_eq!(
        fault(&surface, &[a, b, finish(9, Mat::Ground)], &edges),
        MeshFault::UnknownPatch(LAND, 9)
    );
    let first = edges[0];
    assert_eq!(
        fault(&surface, &patches, &edges[1..]),
        MeshFault::MissingOwner(first.slot)
    );
    edges.push(first);
    assert_eq!(
        fault(&surface, &patches, &edges),
        MeshFault::DuplicateOwner(first.slot)
    );
    edges.pop();
    let seam = surface.boundary(LAND, 1).unwrap().parts[0].reverse.unwrap();
    for bad in [
        seam,
        EdgeSlot {
            triangle: 0,
            edge: 3,
        },
        EdgeSlot {
            triangle: u32::MAX,
            edge: 0,
        },
    ] {
        edges[0].slot = bad;
        assert_eq!(
            fault(&surface, &patches, &edges),
            MeshFault::InvalidSlot(bad)
        );
    }

    edges[0] = first;
    edges[0].solid = Some(42);
    assert_eq!(
        fault(&surface, &patches, &edges),
        MeshFault::ConflictingOwner(first.slot)
    );
    edges[0].solid = None;
    for owner in [EdgeOwner::Fortification, EdgeOwner::House] {
        edges[0].owner = owner;
        assert_eq!(
            fault(&surface, &patches, &edges),
            MeshFault::ConflictingOwner(first.slot)
        );
    }

    // One wall split into multiple parts abutting a tower, a house, and
    // a local opening. Neither reservation should cause a terrain curtain.
    let mut wall = edges
        .iter_mut()
        .filter(|e| surface.edge(e.slot).unwrap().kind == EdgeKind::Wall);
    for (owner, solid) in [(EdgeOwner::Fortification, 73), (EdgeOwner::House, 85)] {
        let entry = wall.next().unwrap();
        entry.owner = owner;
        entry.solid = Some(solid);
    }
    wall.next().unwrap().owner = EdgeOwner::Open;
    let result = build(
        &surface,
        &FinishPlan {
            patches: &patches,
            edges: &edges,
        },
    )
    .unwrap();
    assert_eq!(result.stats.reserved_intervals, 2);
    assert_eq!(result.stats.open_intervals + 2, edges.len());
    assert_eq!(result.stats.side_triangles, 0);
    check_tops(&surface, &patches, &result);
}

#[test]
fn holes_under_a_separate_deck_do_not_grow_caps_or_curtains() {
    let outer = [[-8., -8.], [8., -8.], [8., 8.], [-8., 8.], [-8., -8.]];
    let water = [[-2., -2.], [-2., 2.], [2., 2.], [2., -2.], [-2., -2.]];
    let deck = [[-3., -3.], [3., -3.], [3., 3.], [-3., 3.], [-3., -3.]];
    for kind in [EdgeKind::Water, EdgeKind::Hole] {
        let surface = StreetSurface::build(
            &StreetInput {
                patches: &[
                    Patch {
                        holes: &[&[EdgeRef::forward(2)]],
                        ..patch(1, &[EdgeRef::forward(1)], 2.)
                    },
                    Patch {
                        profile: Profile::Level { world_y: 4.25 },
                        support: UPPER,
                        ..patch(2, &[EdgeRef::forward(3)], 1.)
                    },
                ],
                edges: &[
                    boundary(1, EdgeKind::Limit, &outer),
                    boundary(2, kind, &water),
                    boundary(3, EdgeKind::Wall, &deck),
                ],
                ..Default::default()
            },
            |[x, z]| (x.abs() >= 2. || z.abs() >= 2.).then_some([0.; 3]),
        )
        .unwrap();
        let lower = finish(1, Mat::Ground);
        let roof = PatchFinish {
            support: UPPER,
            owner: TopOwner::External,
            ..finish(2, Mat::Paving)
        };
        let result = draw(&surface, &[lower, roof]);
        assert_eq!(result.groups.len(), 1);
        assert!(result.stats.external_triangles > 0);
        let mesh = &result.groups[&Mat::Ground];
        assert!(vertical(mesh, [0., 0.]).is_empty());
        assert_eq!(surface.point_on(UPPER, [0., 0.]).unwrap().world_y, 4.25);
        assert_eq!(check_hit(&surface, LAND, mesh, [2.5, 0.]), 0.);
        let area: f64 = mesh
            .indices
            .chunks_exact(3)
            .map(|indices| {
                let [a, b, c] = points(mesh, indices).map(|p| Vec3::from_array(p).as_dvec3());
                (b - a).cross(c - a).y * 0.5
            })
            .sum();
        close(area, 256. - 16., 1e-8);
        let mut edges = openings(&surface);
        let e = edges
            .iter_mut()
            .find(|e| surface.edge(e.slot).unwrap().kind == kind)
            .unwrap();
        let slot = e.slot;
        e.owner = EdgeOwner::Face {
            bottom_y: [-1.; 2],
            material: Mat::Fieldstone,
            course_m: 0.,
        };
        assert_eq!(
            fault(&surface, &[lower, roof], &edges),
            MeshFault::ConflictingOwner(slot)
        );

        let both = draw(
            &surface,
            &[
                lower,
                PatchFinish {
                    owner: TopOwner::Terrain,
                    ..roof
                },
            ],
        );
        assert_eq!(
            check_hit(&surface, UPPER, &both.groups[&Mat::Paving], [2.5, 0.]),
            4.25
        );
        assert_eq!(
            check_hit(&surface, LAND, &both.groups[&Mat::Ground], [2.5, 0.]),
            0.
        );
    }
}

fn one_way_step() -> StreetSurface {
    let lower = [[0., -2.], [0., 2.]];
    let upper = [lower[1], lower[0]];
    let left = [lower[1], [-3., 2.], [-3., -2.], lower[0]];
    let right = [upper[1], [3., -2.], [3., 2.], upper[0]];
    // Raised by as much everywhere. Its feet are far away.
    let margin = Margin::new(0.125, 1., &[[[-20.; 2], [20.; 2]]], &[]).unwrap();
    StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(1, &[EdgeRef::forward(1), EdgeRef::forward(2)], 1.),
                Patch {
                    support: UPPER,
                    profile: Profile::Raised { margin: &margin },
                    ..patch(2, &[EdgeRef::forward(3), EdgeRef::forward(4)], 0.5)
                },
            ],
            edges: &[
                boundary(1, EdgeKind::Stair, &lower),
                boundary(2, EdgeKind::Limit, &left),
                boundary(3, EdgeKind::Stair, &upper),
                boundary(4, EdgeKind::Limit, &right),
            ],
            links: &[Link {
                id: LinkId(12),
                from: LAND,
                from_edge: EdgeRef::forward(1),
                to: UPPER,
                to_edge: EdgeRef::reversed(3),
            }],
            pads: &[],
        },
        |[_, z]| Some([1. + z / 16., 0., 1. / 16.]),
    )
    .unwrap()
}

#[test]
fn one_way_step_has_one_outward_riser_with_a_thin_wearing_course() {
    let surface = one_way_step();
    let patches = [
        finish(1, Mat::Ground),
        PatchFinish {
            support: UPPER,
            ..finish(2, Mat::Paving)
        },
    ];
    let chain = surface.boundary(UPPER, 3).unwrap();
    let mut edges = openings(&surface);
    for (i, p) in chain.parts.iter().enumerate() {
        let slot = p.forward.or(p.reverse).unwrap();
        let edge = surface.edge(slot).unwrap();
        assert_eq!(edge.link, None);
        let lower = edge.other.unwrap();
        assert_eq!(surface.edge(lower).unwrap().link, Some(LinkId(12)));
        let record = edges
            .iter_mut()
            .find(|r| r.slot == slot.min(lower))
            .unwrap();
        record.slot = slot;
        let mut v = [chain.corners[i], chain.corners[i + 1]];
        if p.reverse.is_some() {
            v.reverse();
        }
        let bottom_y = v.map(|c| 1. + surface.vertices()[c as usize][2] / 16.);
        record.owner = EdgeOwner::Face {
            bottom_y,
            material: Mat::Fieldstone,
            course_m: 0.03125,
        };
    }
    let result = build(
        &surface,
        &FinishPlan {
            patches: &patches,
            edges: &edges,
        },
    )
    .unwrap();
    check_tops(&surface, &patches, &result);
    assert_eq!(result.stats.face_intervals, chain.parts.len());
    assert_eq!(result.stats.side_triangles, chain.parts.len() * 4);
    let mut side_area = 0.;
    for (&key, mesh) in &result.groups {
        for indices in mesh.indices.chunks_exact(3) {
            let [a, b, c] = points(mesh, indices).map(Vec3::from_array);
            let area = (b - a).cross(c - a);
            if area.y != 0. {
                continue;
            }
            assert!(area.x < 0.);
            side_area += -f64::from(area.x) * 0.5;
            for &i in indices {
                assert_eq!(mesh.normals[i as usize], [-1., 0., 0.]);
                let [x, y, z] = mesh.positions[i as usize];
                assert_eq!(x, 0.);
                let h = y - (1. + z / 16.);
                match key {
                    Mat::Paving => assert!(h == 0.125 || h == 0.09375),
                    Mat::Fieldstone => assert!(h == 0.09375 || h == 0.),
                    _ => panic!("unexpected material {key:?}"),
                }
            }
        }
    }
    close(side_area, 4. * 0.125, 1e-7);
    edges.reverse();
    let reversed = build(
        &surface,
        &FinishPlan {
            patches: &patches,
            edges: &edges,
        },
    )
    .unwrap();
    for (key, mesh) in &result.groups {
        assert_eq!(mesh.positions, reversed.groups[key].positions);
        assert_eq!(mesh.indices, reversed.groups[key].indices);
    }
    let index = edges
        .iter()
        .position(|e| matches!(e.owner, EdgeOwner::Face { .. }))
        .unwrap();
    let high = edges[index].slot;
    let low = surface.edge(high).unwrap().other.unwrap();
    edges.push(EdgeFinish {
        slot: low,
        owner: EdgeOwner::Open,
        solid: None,
    });
    assert_eq!(
        fault(&surface, &patches, &edges),
        MeshFault::DuplicateOwner(low.min(high))
    );
    edges.pop();
    if let EdgeOwner::Face {
        ref mut bottom_y, ..
    } = edges[index].owner
    {
        // The lower edge slopes. Boundary order is significant even when
        // the two plan polylines agree after reversing the reference.
        bottom_y.reverse();
    }
    assert!(
        matches!(fault(&surface,&patches,&edges),MeshFault::BottomMismatch {slot,..} if slot==high)
    );
}

#[test]
fn a_taper_produces_one_triangle_and_rejects_a_buried_or_undefined_upper_end() {
    let surface = square(0., 0.);
    let patches = [finish(12, Mat::Cobbles)];
    let mut edges = openings(&surface);
    let slot = edges[0].slot;
    for (bottom_y, course_m) in [
        ([3., 3.], 0.),
        ([2., 3.1], 0.),
        ([2., f32::NAN], 0.),
        ([1., 2.], -0.01),
        ([1., 2.], f32::INFINITY),
    ] {
        edges[0].owner = EdgeOwner::Face {
            bottom_y,
            material: Mat::Fieldstone,
            course_m,
        };
        assert_eq!(
            fault(&surface, &patches, &edges),
            MeshFault::InvalidFace(slot)
        );
    }
    for bottom_y in [[2., 3.], [3., 2.]] {
        edges[0].owner = EdgeOwner::Face {
            bottom_y,
            material: Mat::Fieldstone,
            course_m: 0.,
        };
        let result = build(
            &surface,
            &FinishPlan {
                patches: &patches,
                edges: &edges,
            },
        )
        .unwrap();
        assert_eq!(result.stats.side_triangles, 1);
        let side = &result.groups[&Mat::Fieldstone];
        assert_eq!(side.positions.len(), 3);
        let [a, b, c] = points(side, &side.indices).map(Vec3::from_array);
        let normal = Vec3::from_array(side.normals[0]);
        assert_eq!(normal.y, 0.);
        assert!((b - a).cross(c - a).dot(normal) > 0.);
        let external = [PatchFinish {
            owner: TopOwner::External,
            ..patches[0]
        }];
        assert_eq!(
            fault(&surface, &external, &edges),
            MeshFault::ConflictingOwner(slot)
        );
    }
}
