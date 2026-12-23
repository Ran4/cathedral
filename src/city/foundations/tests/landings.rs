use super::*;
use street::{
    Boundary, EdgeKind, EdgeRef, Link, Margin, Profile, StreetInput, StreetSurface, TriangleEdge,
};

const SIDE: TriangleEdge = TriangleEdge {
    kind: EdgeKind::Interior,
    boundary: None,
    other: None,
    link: None,
};

fn fan(h: f32, tip: f32, support: SupportId) -> ([Vertex; 5], [Triangle; 4]) {
    let v = [
        [0., h, 0.],
        [0., h, 2.],
        [2., h, 2.],
        [2., h, 0.],
        [1., tip, 1.],
    ];
    let t = [0, 1, 2, 3].map(|i| Triangle {
        support,
        patch: 4,
        corners: [i, (i + 1) % 4, 4],
        edges: [SIDE; 3],
    });
    (v, t)
}

fn view<'a>(v: &'a [Vertex], t: &'a [Triangle]) -> SurfaceView<'a> {
    SurfaceView {
        vertices: v,
        triangles: t,
        nearby: None,
        boundaries: &[],
        assignments: &[],
        obstacles: &[],
    }
}

#[test]
fn whole_pad_is_checked_including_a_tent_a_hole_and_a_matching_duplicate() {
    for h in [-9., 0., 14.] {
        let a = site(1, ROAD, &SQUARE, Level::Local(0.));
        let p = plan(
            &HouseInput {
                accesses: &[a],
                datum: Datum::Fixed(h),
                ..house()
            },
            flat(h),
        )
        .unwrap();
        let (mut v, t) = fan(h as f32, h as f32, ROAD);
        assert_eq!(fit(&p, &view(&v, &t)).unwrap().checked_triangles, 4);
        let missing = fit(&p, &view(&v, &t[1..])).unwrap_err();
        assert_eq!(
            (missing.fault, missing.comparison),
            (Fault::Uncovered, Some([4., 3.]))
        );
        let duplicate = fit(&p, &view(&v, &[t[0], t[1], t[2], t[2]])).unwrap_err();
        assert_eq!(duplicate.fault, Fault::Overlap);
        let mut mesh = view(&v, &t);
        mesh.nearby = Some(&[1, 2, 3, 7]);
        assert_eq!(fit(&p, &mesh).unwrap_err().fault, Fault::InvalidTriangle);
        let (_, other) = fan(h as f32, h as f32, COURT);
        assert_eq!(
            fit(&p, &view(&v, &other)).unwrap_err().fault,
            Fault::Uncovered
        );
        let both: Vec<_> = t.into_iter().chain(other).collect();
        assert_eq!(fit(&p, &view(&v, &both)).unwrap().checked_triangles, 4);
        v[4][1] = (h as f32).next_up();
        let e = fit(&p, &view(&v, &t)).unwrap_err();
        assert_eq!(
            (e.fault, e.xz, e.access),
            (Fault::NotLevel, Some([1., 1.]), Some(1))
        );
    }
}

#[test]
fn a_rising_street_under_a_beam_uses_the_highest_point_inside_the_clipped_span() {
    let small = [[0.25, 0.5], [0.25, 1.5], [0.75, 1.5], [0.75, 0.5]];
    let span = Span {
        support: ROAD,
        solid: 28,
        outline: &small,
        underside: LevelRef::House(2.2),
        required: 1.9,
    };
    let p = plan(
        &HouseInput {
            spans: &[span],
            ..house()
        },
        flat(10.),
    )
    .unwrap();
    let (mut v, t) = fan(0., 0.4, ROAD);
    let f = fit(&p, &view(&v, &t)).unwrap();
    // The highest support at x=0.75 is 0.30. The 0.40 tip is outside the beam.
    close(f.min_clearance.unwrap(), 1.90, 1e-7);
    v[4][1] = 0.5;
    let e = fit(&p, &view(&v, &t)).unwrap_err();
    assert_eq!(
        (e.fault, e.solid, e.support),
        (Fault::Obstructed, Some(28), Some(ROAD))
    );
    assert_eq!(e.triangle, Some(0));
    close(e.xz.unwrap()[0], 0.75, 1e-12);
}

#[test]
fn the_vertical_interval_of_a_stop_is_checked_at_high_and_low_world_levels() {
    for h in [-13., 3., 15.] {
        let a = Access {
            stop: Some(Stop {
                node: 3,
                xz: [1., 1.],
            }),
            ..site(2, ROAD, &SQUARE, Level::Local(0.))
        };
        let p = plan(
            &HouseInput {
                accesses: &[a],
                datum: Datum::Fixed(h),
                ..house()
            },
            flat(0.),
        )
        .unwrap();
        let (v, t) = fan(h as f32, h as f32, ROAD);
        let corner = [[1.35, 1.35], [1.35, 2.], [2., 2.], [2., 1.35]];
        let check = |lo| {
            fit(
                &p,
                &SurfaceView {
                    obstacles: &[Obstacle {
                        solid: 68,
                        outline: &corner,
                        world_y: [lo, h + 3.],
                    }],
                    ..view(&v, &t)
                },
            )
        };
        assert!(check(h + 1.804).is_ok());
        let e = check(h + 1.8).unwrap_err();
        assert_eq!(
            (e.fault, e.access, e.solid),
            (Fault::Obstructed, Some(2), Some(68))
        );
    }
}

#[test]
fn raised_ground_and_an_actual_wall_chain_seat_a_door_without_two_lifts() {
    let d = StreetDoor {
        local_rise: 0.25,
        ..door()
    };
    let p = plan(&wall_house(&[entrance(d)]), plane).unwrap();
    let wall = &p.boundaries[0];
    let pad = &p.pads[0];
    // Raised by as much everywhere. Its feet are far away.
    let margin = Margin::new(0.25, 1., &[[[-20.; 2], [20.; 2]]], &[]).unwrap();
    let s = StreetSurface::build(
        &StreetInput {
            edges: &[
                Boundary {
                    id: A.id,
                    kind: EdgeKind::Wall,
                    xz: &wall.xz,
                },
                Boundary {
                    id: 99,
                    kind: EdgeKind::Limit,
                    xz: &[[2., 0.], [2., -3.], [-2., -3.], [-2., 0.]],
                },
            ],
            patches: &[patch(
                1,
                ROAD,
                &[EdgeRef::forward(A.id), EdgeRef::forward(99)],
                Profile::Raised { margin: &margin },
            )],
            pads: &[locked(pad)],
            links: &[],
        },
        plane,
    )
    .unwrap();
    let foot = s.point_on(ROAD, pad.stop.unwrap().xz).unwrap().world_y;
    close(foot, p.datum_y + 0.25, 2e-7);
    close(pad.door.unwrap().sill_y - foot, 0.095, 3e-7);
    let f = finish(&p, &s, &[]).unwrap();
    let c = s.boundary(ROAD, A.id).unwrap();
    assert!(f.checked_triangles < s.triangles().len());
    assert_eq!(f.faces.len(), c.parts.len());
    for (face, ids) in f.faces.iter().zip(c.corners.windows(2)) {
        assert_eq!(
            face.foot,
            [s.vertices()[ids[0] as usize], s.vertices()[ids[1] as usize]]
        );
    }
    let obstacle = |solid| Obstacle {
        solid,
        outline: &SQUARE,
        world_y: [3., 6.],
    };
    assert!(finish(&p, &s, &[obstacle(HOUSE)]).is_ok());
    let e = finish(&p, &s, &[obstacle(480)]).unwrap_err();
    assert_eq!(
        (e.fault, e.access, e.solid),
        (Fault::Obstructed, Some(1), Some(480))
    );
    let mut vertices = s.vertices().to_vec();
    let mid = c
        .corners
        .iter()
        .copied()
        .find(|&i| vertices[i as usize][0].abs() < 0.7)
        .unwrap();
    vertices[mid as usize][1] = (pad.world_y as f32).next_up();
    let owners: Vec<_> = f
        .faces
        .iter()
        .map(|face| Assignment {
            slot: face.slot,
            owner: Owner::House(HOUSE),
        })
        .collect();
    let e = fit(
        &p,
        &SurfaceView {
            vertices: &vertices,
            triangles: s.triangles(),
            nearby: Some(&[]),
            boundaries: &[c],
            assignments: &owners,
            obstacles: &[],
        },
    )
    .unwrap_err();
    assert_eq!(
        (e.fault, e.access, e.boundary),
        (Fault::NotLevel, Some(1), Some(A))
    );
    assert_eq!(e.xz, Some(geometry::xz(vertices[mid as usize])));
}

#[test]
fn a_landing_ends_at_the_house_across_the_lane_but_keeps_its_stone_and_stop() {
    let original = plan(&wall_house(&[entrance(door())]), flat(0.)).unwrap();
    let full = original.pads[0].outline.clone();
    assert_eq!(geometry::len(geometry::sub(full[2], full[1])), 1.2);
    let front = |z: f64| [[-3., z], [3., z], [3., z - 3.], [-3., z - 3.]];
    let trimmed = |ring: &[Xz]| {
        let mut p = original.clone();
        p.end_landings_at(ring).map(|cut| (cut, p))
    };

    let across = front(-1.);
    let mut turned = across;
    turned.reverse();
    let (cut, p) = trimmed(&across).unwrap();
    assert!(cut);
    assert_eq!(trimmed(&turned).unwrap().1, p);
    let pad = &p.pads[0];
    assert_eq!(pad.outline[..2], full[..2]);
    assert_eq!(pad.outline.len(), 4);
    for q in &pad.outline[2..] {
        close(q[1], -1., 1e-12);
    }
    assert_eq!(pad.world_y, original.pads[0].world_y);
    // Everything else stays, and a second look finds nothing more to cut.
    let mut again = p.clone();
    assert!(!again.end_landings_at(&across).unwrap());
    again.pads[0].outline.clone_from(&full);
    assert_eq!(again, original);

    // A slanting wall takes only a corner, 0.3 m along both sides.
    let slanting = [[1.2, -0.5], [0.2, -1.5], [2.2, -3.5], [3.2, -2.5]];
    let (_, p) = trimmed(&slanting).unwrap();
    let rest = &p.pads[0].outline;
    assert_eq!((rest.len(), &rest[..2]), (5, &full[..2]));
    let lost = geometry::area(&full).abs() - geometry::area(rest).abs();
    close(lost, 0.045, 1e-9);

    // Touching or standing further away changes nothing.
    for z in [-1.2, -1.5] {
        let (cut, p) = trimmed(&front(z)).unwrap();
        assert!(!cut);
        assert_eq!(p, original);
    }
    // Control: a house over the stop leaves no landing to stand on.
    let e = trimmed(&front(-0.7)).unwrap_err();
    assert_eq!(
        (e.fault, e.access, e.edge),
        (Fault::Obstructed, Some(1), Some(0))
    );
}

#[test]
fn an_empty_delivery_does_not_cover_even_a_microscopic_patch() {
    let tiny = [[0., 0.], [0., 0.000001], [0.000001, 0.]];
    let a = site(1, ROAD, &tiny, Level::Local(0.));
    let p = plan(
        &HouseInput {
            accesses: &[a],
            ..house()
        },
        flat(0.),
    )
    .unwrap();
    assert_eq!(
        fit(&p, &view(&[], &[])).unwrap_err().fault,
        Fault::Uncovered
    );
}

fn crossing_surface(kind: EdgeKind, from: f64, rise: f64, return_allowed: bool) -> StreetSurface {
    let a = EdgeRef::forward(A.id);
    let b = EdgeRef::reversed(B.id);
    let links = [
        Link {
            id: LinkId(8),
            from: ROAD,
            from_edge: a,
            to: COURT,
            to_edge: b,
        },
        Link {
            id: LinkId(9),
            from: COURT,
            from_edge: b,
            to: ROAD,
            to_edge: a,
        },
    ];
    StreetSurface::build(
        &StreetInput {
            edges: &[
                Boundary {
                    id: A.id,
                    kind,
                    xz: &[[2., 2.], [2., 0.]],
                },
                Boundary {
                    id: 99,
                    kind: EdgeKind::Limit,
                    xz: &[[2., 0.], [0., 0.], [0., 2.], [2., 2.]],
                },
                Boundary {
                    id: B.id,
                    kind,
                    xz: &[[2., 0.], [2., 2.]],
                },
                Boundary {
                    id: 98,
                    kind: EdgeKind::Limit,
                    xz: &[[2., 2.], [4., 2.], [4., 0.], [2., 0.]],
                },
            ],
            patches: &[
                patch(
                    1,
                    ROAD,
                    &[a, EdgeRef::forward(99)],
                    Profile::Level { world_y: from },
                ),
                patch(
                    2,
                    COURT,
                    &[EdgeRef::forward(B.id), EdgeRef::forward(98)],
                    Profile::Level {
                        world_y: from + rise,
                    },
                ),
            ],
            links: if return_allowed { &links } else { &links[..1] },
            pads: &[],
        },
        |_| None,
    )
    .unwrap()
}

#[test]
fn one_way_is_not_a_return_and_a_shared_edge_elsewhere_does_not_authorise_this_landing() {
    let out = Crossing {
        id: LinkId(8),
        from: A,
        to: B,
    };
    let back = Crossing {
        id: LinkId(9),
        from: B,
        to: A,
    };
    for y in [-12., 0., 18.] {
        let with_links = |crossings: &[Crossing], outline: &[Xz]| {
            let a = Access {
                crossings,
                ..site(4, ROAD, outline, Level::Local(0.))
            };
            plan(
                &HouseInput {
                    accesses: &[a],
                    datum: Datum::Fixed(y),
                    ..house()
                },
                flat(0.),
            )
            .unwrap()
        };
        let one = with_links(&[out], &SQUARE);
        let both = with_links(&[out, back], &SQUARE);
        let remote = with_links(&[out], &[[0., 0.], [0., 1.], [1., 1.], [1., 0.]]);
        let s = crossing_surface(EdgeKind::Threshold, y, 0.095, false);
        assert!(finish(&one, &s, &[]).is_ok());
        let e = finish(&both, &s, &[]).unwrap_err();
        assert_eq!(
            (e.fault, e.boundary, e.access),
            (Fault::MissingLink, Some(B), Some(4))
        );
        assert_eq!(
            finish(&remote, &s, &[]).unwrap_err().fault,
            Fault::MissingLink
        );
        for (kind, rise) in [(EdgeKind::Ramp, 0.), (EdgeKind::Stair, 0.175)] {
            let paired = crossing_surface(kind, y, rise, true);
            assert!(finish(&both, &paired, &[]).is_ok());
        }
        let cut = crossing_surface(EdgeKind::Stair, y, 0.25, true);
        assert_eq!(
            finish(&both, &cut, &[]).unwrap_err().fault,
            Fault::MissingLink
        );
    }
}

#[test]
fn a_diagonal_wall_has_rounded_splits_but_no_open_contact_or_relaxed_height() {
    let core = [[-317., -98.], [-315., -97.89], [-315., -99.], [-317., -99.]];
    let a = site(5, ROAD, &core, Level::Local(0.));
    let p = plan(
        &HouseInput {
            accesses: &[a],
            datum: Datum::Fixed(2.),
            ..house()
        },
        flat(0.),
    )
    .unwrap();
    let v = [
        [-317., 2., -98.],
        [-316., 2., -97.945],
        [-315., 2., -97.89],
        [-315., 2., -99.],
        [-317., 2., -99.],
    ];
    let t = [[0, 1, 4], [1, 3, 4], [1, 2, 3]].map(|corners| Triangle {
        corners,
        support: ROAD,
        patch: 4,
        edges: [SIDE; 3],
    });
    assert_eq!(fit(&p, &view(&v, &t)).unwrap().checked_triangles, 3);
    let mut shifted = v;
    shifted[1][1] = 2_f32.next_down();
    assert_eq!(
        fit(&p, &view(&shifted, &t)).unwrap_err().fault,
        Fault::NotLevel
    );
    shifted[1] = [-316., 2., -97.946];
    assert_eq!(
        fit(&p, &view(&shifted, &t)).unwrap_err().fault,
        Fault::Uncovered
    );
}
