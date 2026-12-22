use super::*;

mod city;
mod g2t;
mod margin;

const STREET: SupportId = SupportId(3);
const HIGH: SupportId = SupportId(11);
const OUTER: [Xz; 5] = [[-8., -8.], [8., -8.], [8., 8.], [-8., 8.], [-8., -8.]];
const ONE: [EdgeRef; 1] = [EdgeRef::forward(1)];

fn border(id: u32, xz: &[Xz], kind: EdgeKind) -> Boundary<'_> {
    Boundary { id, xz, kind }
}
fn ground(id: u32, outer: &[EdgeRef], spacing_m: f64) -> Patch<'_> {
    Patch {
        id,
        support: STREET,
        outer,
        holes: &[],
        profile: Profile::Ground,
        spacing_m,
    }
}
fn slope([x, z]: Xz) -> Option<[f64; 3]> {
    Some([3. + 0.04 * x - 0.02 * z, 0.04, -0.02])
}
fn close(a: f64, b: f64, e: f64) {
    assert!((a - b).abs() <= e, "{a} differs from {b} by more than {e}");
}
fn point(mesh: &StreetSurface, xz: Xz) -> SurfaceHit {
    mesh.point_on(STREET, xz)
        .unwrap_or_else(|| panic!("no street at {xz:?}"))
}
fn single(
    polygon: &[Xz],
    spacing: f64,
    sample: impl Fn(Xz) -> Option<[f64; 3]>,
) -> Result<StreetSurface, SurfaceError> {
    StreetSurface::build(
        &StreetInput {
            patches: &[ground(11, &ONE, spacing)],
            edges: &[border(1, polygon, EdgeKind::Limit)],
            ..Default::default()
        },
        sample,
    )
}

/// Independently inspect every oriented pair, chain and centroid after f32 delivery.
fn certify(mesh: &StreetSurface) {
    for (i, t) in mesh.triangles().iter().enumerate() {
        let q = t
            .corners
            .map(|j| mesh.vertices()[j as usize].map(f64::from));
        let [a, b, c] = q;
        let up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        assert!(up > 0.0);
        let xz = [(a[0] + b[0] + c[0]) / 3., (a[2] + b[2] + c[2]) / 3.];
        let hit = mesh.point_on(t.support, xz).unwrap();
        assert_eq!(hit.triangle, i as u32);
        close(hit.world_y, (a[1] + b[1] + c[1]) / 3., 1e-8);
        for (k, e) in t.edges.iter().enumerate() {
            let slot = EdgeSlot {
                triangle: i as u32,
                edge: k as u8,
            };
            if let Some(other) = e.other {
                let partner = mesh.edge(other).unwrap();
                assert_eq!(partner.other, Some(slot));
                let o = &mesh.triangles()[other.triangle as usize];
                if t.support == o.support {
                    let j = other.edge as usize;
                    assert_eq!(t.corners[k], o.corners[(j + 1) % 3]);
                    assert_eq!(t.corners[(k + 1) % 3], o.corners[j]);
                    assert!(e.link.is_none());
                }
            } else {
                assert!(!matches!(e.kind, EdgeKind::Interior | EdgeKind::Seam));
                assert!(e.link.is_none());
            }
        }
    }
    for chain in mesh.boundaries() {
        assert_eq!(chain.corners.len(), chain.parts.len() + 1);
        let mut segment = 0;
        let mut t = 0.;
        for (k, part) in chain.parts.iter().enumerate() {
            if part.segment != segment {
                assert_eq!(t, 1.);
                t = 0.;
                segment += 1;
            }
            assert_eq!(part.segment, segment);
            assert_eq!(part.t0, t);
            assert!(part.t1 > t && part.t1 <= 1.);
            t = part.t1;
            let [a, b] = [chain.corners[k], chain.corners[k + 1]];
            for (slot, u, v) in [(part.forward, a, b), (part.reverse, b, a)] {
                if let Some(s) = slot {
                    let edge = mesh.edge(s).unwrap();
                    assert_eq!(edge.boundary, Some(chain.id));
                    assert_eq!(edge.kind, chain.kind);
                    let tri = mesh.triangles()[s.triangle as usize];
                    assert_eq!(tri.support, chain.support);
                    assert_eq!(tri.corners[s.edge as usize], u);
                    assert_eq!(tri.corners[(s.edge as usize + 1) % 3], v);
                }
            }
        }
        assert_eq!(t, 1.);
    }
}

#[test]
fn flat_and_signed_plane_include_the_border_without_extrapolation() {
    let flat = single(&OUTER, 1., |_| Some([3., 0., 0.])).unwrap();
    let real = single(&OUTER, 1., slope).unwrap();
    assert_eq!(flat.triangles(), real.triangles());
    assert_eq!(real.stats().vertices, 17 * 17);
    assert_eq!(real.stats().height_samples, 17 * 17);
    assert_eq!(real.stats().triangles, 2 * 16 * 16);
    certify(&real);
    assert_eq!(point(&flat, [5., -2.]).world_y, 3.);
    let hit = point(&real, [5., -2.]);
    close(hit.world_y, 3.24, 2e-7);
    close(hit.gradient[0], 0.04, 5e-7);
    close(hit.gradient[1], -0.02, 5e-7);
    let [x, y, z] = hit.normal();
    assert!(x < 0. && y > 0. && z > 0.);
    close(x * x + y * y + z * z, 1., 1e-14);
    for p in OUTER {
        assert!(real.point_on(STREET, p).is_some());
    }
    for p in [
        [8.0000001, -5.],
        [0., -8.0001],
        [f64::NAN, 0.],
        [0., f64::INFINITY],
    ] {
        assert!(real.point_on(STREET, p).is_none());
    }
    assert!(real.point_on(HIGH, [0., 0.]).is_none());
    assert!(real.hit_on(u32::MAX, [0., 0.]).is_none());
}

fn joined(
    order: bool,
    pads: &[Pad<'_>],
    right_profile: Profile<'_>,
) -> Result<StreetSurface, SurfaceError> {
    let mut edges = [
        border(1, &[[0., -4.], [0., 4.]], EdgeKind::Seam),
        border(
            2,
            &[[0., 4.], [-8., 4.], [-8., -4.], [0., -4.]],
            EdgeKind::Wall,
        ),
        border(
            3,
            &[[0., -4.], [9., -4.], [9., 4.], [0., 4.]],
            EdgeKind::Limit,
        ),
    ];
    let left = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let right = [EdgeRef::reversed(1), EdgeRef::forward(3)];
    let mut patches = [
        ground(9, &left, 2.),
        Patch {
            profile: right_profile,
            ..ground(1, &right, 0.625)
        },
    ];
    if order {
        edges.reverse();
        patches.reverse();
    }
    StreetSurface::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            pads,
            links: &[],
        },
        slope,
    )
}

#[test]
fn reversed_seam_merges_both_resolutions_and_keeps_one_exact_height() {
    let a = joined(false, &[], Profile::Ground).unwrap();
    let b = joined(true, &[], Profile::Ground).unwrap();
    assert_eq!(a.vertices(), b.vertices());
    assert_eq!(a.triangles(), b.triangles());
    assert!(a.boundaries().eq(b.boundaries()));
    let seam = a.boundary(STREET, 1).unwrap();
    // Four intervals and thirteen, with just the endpoints in common.
    assert_eq!(seam.parts.len(), 16);
    for (i, part) in seam.parts.iter().enumerate() {
        let x = a.vertices()[seam.corners[i] as usize];
        let y = a.vertices()[seam.corners[i + 1] as usize];
        let q = [0., (x[2] as f64 + y[2] as f64) * 0.5];
        let (u, v) = (part.forward.unwrap(), part.reverse.unwrap());
        assert_eq!(a.edge(u).unwrap().other, Some(v));
        let h = a.hit_on(u.triangle, q).unwrap();
        let k = a.hit_on(v.triangle, q).unwrap();
        assert_eq!(h.world_y.to_bits(), k.world_y.to_bits());
        assert_eq!(point(&a, q).triangle, u.triangle.min(v.triangle));
    }
    certify(&a);
    let err = joined(false, &[], Profile::Level { world_y: 1. }).unwrap_err();
    assert_eq!(err.kind, ErrorKind::ConflictingHeight);
    assert_eq!(err.boundary, Some(1));
}

#[test]
fn shared_pad_is_planar_across_the_join_and_blends_only_once() {
    let p = Pad {
        id: 51,
        support: STREET,
        xz: &[[-1.5, -1.], [2., -1.], [2., 1.], [-1.5, 1.]],
        world_y: 3.125,
        blend_m: 2.,
    };
    let mesh = joined(false, &[p], Profile::Ground).unwrap();
    for x in [-1.4, -0.2, 0., 0.5, 1.99] {
        for z in [-0.95, 0.1, 0.9] {
            let hit = point(&mesh, [x, z]);
            assert_eq!(hit.world_y, 3.125);
            assert_eq!(hit.gradient, [0., 0.]);
        }
    }
    certify(&mesh);
    let conflict = Pad {
        id: 52,
        world_y: 3.25,
        ..p
    };
    let err = joined(false, &[conflict, p], Profile::Ground).unwrap_err();
    assert_eq!(err.kind, ErrorKind::ConflictingHeight);
    assert_eq!(err.pad, Some(52));
}

#[test]
fn courtyard_concavity_hole_and_independent_overhead_level() {
    let outer = [
        [-8., -8.],
        [8., -8.],
        [8., 0.],
        [4., 0.],
        [4., 8.],
        [-8., 8.],
        [-8., -8.],
    ];
    let water = [[-2., -2.], [-2., 2.], [2., 2.], [2., -2.], [-2., -2.]];
    let deck = [[-3., -3.], [3., -3.], [3., 3.], [-3., 3.], [-3., -3.]];
    let holes: &[&[EdgeRef]] = &[&[EdgeRef::forward(2)]];
    let deck_ring = [EdgeRef::forward(3)];
    let patches = [
        Patch {
            holes,
            ..ground(1, &ONE, 1.5)
        },
        Patch {
            profile: Profile::Level { world_y: 4.25 },
            support: HIGH,
            ..ground(2, &deck_ring, 1.1)
        },
    ];
    let edges = [
        border(1, &outer, EdgeKind::Limit),
        border(2, &water, EdgeKind::Water),
        border(3, &deck, EdgeKind::Wall),
    ];
    let mesh = StreetSurface::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            ..Default::default()
        },
        |[x, z]| {
            assert!(x.abs() >= 2. || z.abs() >= 2.);
            Some([-0.75, 0., 0.])
        },
    )
    .unwrap();
    assert!(mesh.point_on(STREET, [0., 0.]).is_none());
    assert!(mesh.point_on(STREET, [6., 1.]).is_none());
    assert_eq!(point(&mesh, [2., 1.]).world_y, -0.75);
    assert_eq!(point(&mesh, [2.5, 1.]).world_y, -0.75);
    assert_eq!(mesh.point_on(HIGH, [2.5, 1.]).unwrap().world_y, 4.25);
    assert_eq!(mesh.point_on(HIGH, [0., 0.]).unwrap().world_y, 4.25);
    assert!(mesh.point_on(HIGH, [3.2, 0.]).is_none());
    let mut area = 0.;
    for f in mesh.triangles().iter().filter(|t| t.support == STREET) {
        let [a, b, c] = f
            .corners
            .map(|i| geometry::plan(mesh.vertices()[i as usize]));
        area -= geometry::orient(a, b, c) * 0.5;
    }
    close(area, 208., 1e-8);
    certify(&mesh);
}

fn transition(
    kind: EdgeKind,
    up: f64,
    doubled: bool,
    unknown: bool,
) -> Result<StreetSurface, SurfaceError> {
    let edges = [
        border(1, &[[0., -1.], [0., 1.]], kind),
        border(
            2,
            &[[0., 1.], [-2., 1.], [-2., -1.], [0., -1.]],
            EdgeKind::Limit,
        ),
        border(3, &[[0., 1.], [0., -1.]], kind),
        border(
            4,
            &[[0., -1.], [2., -1.], [2., 1.], [0., 1.]],
            EdgeKind::Limit,
        ),
    ];
    let left = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let right = [EdgeRef::forward(3), EdgeRef::forward(4)];
    let patches = [
        ground(9, &left, 1.),
        Patch {
            support: HIGH,
            profile: Profile::Level { world_y: up },
            ..ground(10, &right, 0.75)
        },
    ];
    let to_edge = EdgeRef::reversed(if unknown { 1000 } else { 3 });
    let links = [
        Link {
            id: LinkId(8),
            from: STREET,
            from_edge: EdgeRef::forward(1),
            to: HIGH,
            to_edge,
        },
        Link {
            id: LinkId(3),
            from: HIGH,
            from_edge: to_edge,
            to: STREET,
            to_edge: EdgeRef::forward(1),
        },
    ];
    StreetSurface::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            pads: &[],
            links: if doubled { &links } else { &links[..1] },
        },
        |_| Some([0.; 3]),
    )
}

#[test]
fn partner_is_reciprocal_permission_is_directed_and_step_is_measurable() {
    for (kind, rise) in [
        (EdgeKind::Stair, 0.175),
        (EdgeKind::Threshold, 0.095),
        (EdgeKind::Ramp, 0.),
    ] {
        let mesh = transition(kind, rise, false, false).unwrap();
        let chain = mesh.boundary(STREET, 1).unwrap();
        assert_eq!(chain.parts.len(), 4);
        for part in &chain.parts {
            let from = part.forward.or(part.reverse).unwrap();
            let e = mesh.edge(from).unwrap();
            let to = e.other.unwrap();
            let back = mesh.edge(to).unwrap();
            assert_eq!(e.link, Some(LinkId(8)));
            assert_eq!(back.link, None);
            assert_eq!(back.other, Some(from));
            assert_eq!(mesh.link(e.link.unwrap()).unwrap().to, HIGH);
            let q = [0., -1. + part.t0 + part.t1];
            let dy = mesh.hit_on(to.triangle, q).unwrap().world_y
                - mesh.hit_on(from.triangle, q).unwrap().world_y;
            close(dy, rise, 2e-7);
        }
        certify(&mesh);
    }
    let both = transition(EdgeKind::Threshold, 0.095, true, false).unwrap();
    assert_eq!(both.links()[0].id, LinkId(3));
    for part in &both.boundary(HIGH, 3).unwrap().parts {
        assert_eq!(
            both.edge(part.forward.or(part.reverse).unwrap())
                .unwrap()
                .link,
            Some(LinkId(3))
        );
    }
    // Topology preserves the full rise. A body owner can reject an over-high
    // step without a fabricated intermediate support at the edge.
    let excessive = transition(EdgeKind::Stair, 0.25, false, false).unwrap();
    assert!(
        excessive.point_on(HIGH, [0., 0.]).unwrap().world_y - point(&excessive, [0., 0.]).world_y
            > 0.22
    );
    assert!(excessive.point_on(STREET, [0.001, 0.]).is_none());
    for kind in [
        EdgeKind::Drop,
        EdgeKind::Water,
        EdgeKind::Wall,
        EdgeKind::Hole,
        EdgeKind::Limit,
    ] {
        assert_eq!(
            transition(kind, 0.25, false, false).unwrap_err().kind,
            ErrorKind::InvalidLink
        );
    }
    assert_eq!(
        transition(EdgeKind::Ramp, 0.25, false, false)
            .unwrap_err()
            .kind,
        ErrorKind::ConflictingHeight
    );
    assert_eq!(
        transition(EdgeKind::Stair, 0.175, false, true)
            .unwrap_err()
            .kind,
        ErrorKind::InvalidLink
    );
}

#[test]
fn malformed_domain_precision_and_nonfinite_data_fail_at_source() {
    let missing = single(&OUTER, 1., |q| if q == [0., 0.] { None } else { slope(q) }).unwrap_err();
    assert_eq!(missing.kind, ErrorKind::MissingHeight);
    assert_eq!(
        (missing.patch, missing.support, missing.xz),
        (Some(11), Some(STREET), Some([0., 0.]))
    );
    assert_eq!(
        single(&OUTER, 1., |_| Some([1., 0., f64::NAN]))
            .unwrap_err()
            .kind,
        ErrorKind::NonFinite
    );
    assert_eq!(
        single(&OUTER, 0., slope).unwrap_err().kind,
        ErrorKind::InvalidSpacing
    );
    assert_eq!(
        single(&OUTER, 1e-15, slope).unwrap_err().kind,
        ErrorKind::Capacity
    );
    assert_eq!(
        single(&OUTER[..4], 1., slope).unwrap_err().kind,
        ErrorKind::OpenRing
    );
    let cross = [[0., 0.], [4., 4.], [4., 0.], [0., 4.], [0., 0.]];
    assert_eq!(
        single(&cross, 1., slope).unwrap_err().kind,
        ErrorKind::InvalidRing
    );
    let narrow = [[-340., 0.], [-340. + 1e-7, 0.], [-340., 1.], [-340., 0.]];
    assert_eq!(
        single(&narrow, 1., slope).unwrap_err().kind,
        ErrorKind::PrecisionLoss
    );
    let mut bad = OUTER;
    bad[1][0] = f64::INFINITY;
    assert_eq!(
        single(&bad, 1., slope).unwrap_err().kind,
        ErrorKind::NonFinite
    );
}

#[test]
fn conflicting_territory_and_unregistered_contacts_are_rejected() {
    let overlap = [[7., -1.], [9., -1.], [9., 1.], [7., 1.], [7., -1.]];
    let inside = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.], [-1., -1.]];
    let tee = [[8., -1.], [9., -1.], [9., 1.], [8., 1.], [8., -1.]];
    let two = [EdgeRef::forward(2)];
    let patches = [ground(1, &ONE, 2.), ground(2, &two, 1.)];
    for (ring, want) in [
        (&overlap, ErrorKind::Overlap),
        (&inside, ErrorKind::Overlap),
        (&tee, ErrorKind::UnsharedEdge),
    ] {
        let edges = [
            border(1, &OUTER, EdgeKind::Limit),
            border(2, ring, EdgeKind::Limit),
        ];
        let err = StreetSurface::build(
            &StreetInput {
                patches: &patches,
                edges: &edges,
                ..Default::default()
            },
            slope,
        )
        .unwrap_err();
        assert_eq!(err.kind, want);
    }
    let bad_hole = Patch {
        holes: &[&two],
        ..patches[0]
    };
    let edges = [
        border(1, &OUTER, EdgeKind::Limit),
        border(2, &overlap, EdgeKind::Hole),
    ];
    let err = StreetSurface::build(
        &StreetInput {
            patches: &[bad_hole],
            edges: &edges,
            ..Default::default()
        },
        slope,
    )
    .unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidHole);
    let edge = border(1, &OUTER, EdgeKind::Seam);
    assert_eq!(
        StreetSurface::build(
            &StreetInput {
                patches: &patches[..1],
                edges: &[edge],
                ..Default::default()
            },
            slope
        )
        .unwrap_err()
        .kind,
        ErrorKind::UnsharedEdge
    );
}

// Analytic independent fixtures through the control heights. The real terrain
// object, full obstruction sweep and navigation decisions belong to the host.
fn sample_pilot([x, z]: Xz, h: [f64; 5]) -> Option<[f64; 3]> {
    fn ramp(q: f64, a: f64, b: f64) -> (f64, f64) {
        let t = ((q - a) / (b - a)).clamp(0., 1.);
        (t * t * (3. - 2. * t), 6. * t * (1. - t) / (b - a))
    }
    let (a, ax) = ramp(x, -336., -290.5);
    let (b, bx) = ramp(x, -274., -218.5);
    let (c, cx) = ramp(x, -327., -334.);
    let (d, dx) = ramp(x, -222., -216.);
    let (arm, az) = ramp(z, -88., -10.125);
    let (cut, bz) = ramp(z, -87.625, -63.125);
    Some([
        h[0] + (h[1] - h[0]) * a
            + (h[2] - h[1]) * b
            + (h[3] - h[0]) * c * arm
            + (h[4] - h[2]) * d * cut,
        (h[1] - h[0]) * ax
            + (h[2] - h[1]) * bx
            + (h[3] - h[0]) * cx * arm
            + (h[4] - h[2]) * dx * cut,
        (h[3] - h[0]) * c * az + (h[4] - h[2]) * d * bz,
    ])
}

fn pilot(h: [f64; 5], spacing: f64) -> StreetSurface {
    pilot_with(h, spacing, approach::Selection::Standard)
}

fn pilot_with(h: [f64; 5], spacing: f64, selection: approach::Selection) -> StreetSurface {
    // Measured XZ at the two frontages, 1.45 m across and 1.25 m out.
    let f82 = [
        [-316.82379881, -98.42160829],
        [-318.27156632, -98.50203982],
        [-318.34090384, -97.25396438],
        [-316.89313633, -97.17353285],
    ];
    let f87 = [
        [-277.64925228, -96.37201863],
        [-279.09775666, -96.43785973],
        [-279.15451624, -95.18914906],
        [-277.70601185, -95.12330795],
    ];
    let pads = [
        Pad {
            id: 1032,
            support: STREET,
            xz: &f82,
            world_y: sample_pilot([-317.625, -97.625], h).unwrap()[0],
            blend_m: 2.0,
        },
        Pad {
            id: 1046,
            support: STREET,
            xz: &f87,
            world_y: sample_pilot([-278.375, -95.625], h).unwrap()[0],
            blend_m: 2.0,
        },
    ];
    let axis = |x: f64| -91. + (x + 290.5) / if x < -290.5 { 18. } else { 22. };
    let side = |x: f64, s: f64| {
        [
            x,
            axis(x) + s * 4.25 * 1_f64.hypot(if x < -290.5 { 1. / 18. } else { 1. / 22. }),
        ]
    };
    let low = |x| side(x, -1.);
    let high = |x| side(x, 1.);
    let end = -218.35;
    let south = [low(-354.), low(-338.)];
    let arm0 = [low(-338.), low(-334.)];
    let front = [
        low(-334.),
        low(-326.),
        f82[1],
        f82[0],
        low(-309.),
        low(-290.5),
        low(-284.),
        f87[1],
        f87[0],
        low(-271.),
        low(end),
    ];
    let cut = [low(end), high(end)];
    let back = [high(end), high(-290.5), high(-334.)];
    let arm1 = [high(-334.), high(-338.)];
    let port = [high(-338.), high(-354.), low(-354.)];
    let east = [low(-338.), [-338., -154.5], [-334., -154.5], low(-334.)];
    let west = [high(-334.), [-334., -9.5], [-338., -9.5], high(-338.)];
    let channel = [
        low(end),
        [end, -100.],
        [-208.65, -100.],
        [-208.65, -62.],
        [end, -62.],
        high(end),
    ];
    let edges = [
        border(1, &south, EdgeKind::Limit),
        border(2, &arm0, EdgeKind::Seam),
        border(3, &front, EdgeKind::Wall),
        border(4, &cut, EdgeKind::Seam),
        border(5, &back, EdgeKind::Limit),
        border(6, &arm1, EdgeKind::Seam),
        border(7, &port, EdgeKind::Limit),
        border(8, &east, EdgeKind::Limit),
        border(9, &west, EdgeKind::Limit),
        border(10, &channel, EdgeKind::Limit),
    ];
    let street = [1, 2, 3, 4, 5, 6, 7].map(EdgeRef::forward);
    let east_refs = [EdgeRef::reversed(2), EdgeRef::forward(8)];
    let west_refs = [EdgeRef::reversed(6), EdgeRef::forward(9)];
    let cut_refs = [EdgeRef::reversed(4), EdgeRef::forward(10)];
    let centre = [
        (-354., 0.),
        (-331., 0.),
        (-322., 0.051),
        (-302., 0.051),
        (-295., 0.),
        (-290.5, 0.),
        (-286., 0.),
        (-279., 0.051),
        (-233.2, 0.051),
        (-225.2, 0.),
        (end, 0.),
    ]
    .map(|(x, crown_m)| Station {
        xz: [x, axis(x)],
        half_width_m: 4.25,
        crown_m,
    });
    let patches = [
        Patch {
            profile: Profile::Street { centre: &centre },
            ..ground(28, &street, spacing)
        },
        ground(444, &east_refs, spacing * 1.5),
        ground(445, &west_refs, spacing * 1.5),
        ground(31, &cut_refs, spacing),
    ];
    build::build(
        &StreetInput {
            patches: &patches,
            edges: &edges,
            pads: &pads,
            links: &[],
        },
        |q| sample_pilot(q, h),
        selection,
    )
    .unwrap()
}

#[test]
fn river_gate_cartway_cut_home_pads_and_tam_rud_both_directions() {
    // 37 existing graph edges on 28–31. The scheduled common part is
    // 482–31–30–29–445 (7 + 20 + 12 + 21 edges).
    let p28 = [-353.375, -94.625];
    let p29 = [-335.875, -93.625];
    let p30 = [-290.375, -91.125];
    let p31 = [-213.375, -87.625];
    let p482 = [-213.375, -63.125];
    let p445 = [-335.875, -10.125];
    let legs = [
        (p28, p29, 5),
        (p29, p30, 12),
        (p30, p31, 20),
        (p31, p482, 7),
        (p29, p445, 21),
    ];
    let mut along = 0.;
    let mut tam = 0.;
    for (i, &(p, q, _)) in legs.iter().enumerate() {
        let len = geometry::length(geometry::sub(p, q));
        if i < 3 {
            along += len;
        }
        if i > 0 {
            tam += len;
        }
    }
    close(along, 140.17668211, 1e-7);
    close(tam, 230.64813397, 1e-7);
    for heights in [
        [0.; 5],
        [0.8, 2.8, 5.3, 1.458844, 5.501367],
        [0.8, 4.05, 8.1, 2.769029, 8.280973],
    ] {
        let mesh = pilot(heights, 1.);
        certify(&mesh);
        for (i, &p) in [p28, p30, p31, p445, p482].iter().enumerate() {
            close(point(&mesh, p).world_y, heights[i], 0.002);
        }
        for p in [[-317.625, -97.625], [-278.375, -95.625]] {
            let y = sample_pilot(p, heights).unwrap()[0];
            for x in [-0.352, 0., 0.352] {
                for z in [-0.352, 0., 0.352] {
                    let hit = point(&mesh, [p[0] + x, p[1] + z]);
                    close(hit.world_y, y, 1e-6);
                    assert_eq!(hit.gradient, [0., 0.]);
                }
            }
        }
        for (a, b, edges) in legs {
            for (p, q) in [(a, b), (b, a)] {
                for i in 0..=edges * 16 {
                    let p = geometry::lerp(p, q, i as f64 / (edges * 16) as f64);
                    let hit = point(&mesh, p);
                    assert!(hit.world_y.is_finite());
                    assert!(hit.normal()[1] > 0.95);
                }
            }
        }
        assert!(mesh.point_on(STREET, [-224., -94.]).is_none());
        assert_eq!(mesh.stats().height_samples, mesh.vertices().len());
        assert_eq!(mesh.stats().patches, 4);
    }
    let coarse = pilot([0.; 5], 2.);
    let dense = pilot([0.; 5], 1.);
    assert!(coarse.stats().triangles < dense.stats().triangles);
    assert!(dense.stats().triangles < 12_000);
    assert!(dense.stats().index_entries < dense.stats().triangles * 4);
    // Flat reference with the local crown: one application, including at the join.
    close(point(&dense, [-313., -92.25]).world_y, 0.051, 2e-6);
    close(point(&dense, p29).world_y, 0., 1e-10);
    eprintln!(
        "river pilot coarse {:?}, fine {:?}",
        coarse.stats(),
        dense.stats()
    );
}

#[test]
fn cut_break_152_9_has_two_open_ends_and_no_side_link_to_463() {
    const RAMP: SupportId = SupportId(7);
    let toe = [[-218.35, 151.4], [-218.35, 154.4]];
    let lip = [[-220.175, 151.4], [-220.175, 154.4]];
    let lane = [toe[1], [-217., 154.4], [-217., 151.4], toe[0]];
    let margin = [
        lip[1],
        [-218.65, 154.4],
        [-218.65, 156.5],
        [-221.75, 156.5],
        [-221.75, 151.4],
        lip[0],
    ];
    let upper_side = [toe[1], lip[1]];
    let lower_side = [lip[0], toe[0]];
    let edges = [
        border(1, &toe, EdgeKind::Ramp),
        border(2, &lane, EdgeKind::Limit),
        border(3, &toe, EdgeKind::Ramp),
        border(4, &upper_side, EdgeKind::Drop),
        border(5, &lip, EdgeKind::Ramp),
        border(6, &lower_side, EdgeKind::Drop),
        border(7, &lip, EdgeKind::Ramp),
        border(8, &margin, EdgeKind::Drop),
    ];
    let run = [
        EdgeRef::forward(3),
        EdgeRef::forward(4),
        EdgeRef::reversed(5),
        EdgeRef::forward(6),
    ];
    let bank = [EdgeRef::forward(7), EdgeRef::forward(8)];
    let road = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let patches = [
        ground(20, &road, 0.7),
        Patch {
            support: RAMP,
            profile: Profile::Ramp {
                from: toe[0],
                to: lip[0],
                from_m: 0.,
                to_m: 0.25,
            },
            ..ground(21, &run, 0.25)
        },
        Patch {
            support: HIGH,
            profile: Profile::Offset { rise_m: 0.25 },
            ..ground(22, &bank, 0.45)
        },
    ];
    let links = [
        (1, STREET, 1, RAMP, 3),
        (2, RAMP, 3, STREET, 1),
        (3, RAMP, 5, HIGH, 7),
        (4, HIGH, 7, RAMP, 5),
    ]
    .map(|(i, from, a, to, b)| Link {
        id: LinkId(i),
        from,
        from_edge: EdgeRef::forward(a),
        to,
        to_edge: EdgeRef::forward(b),
    });
    for [base, gx, gz] in [[0., 0., 0.], [7.3, 0.0145, -0.0039], [11.52, 0.013, 0.0247]] {
        let h = |[x, z]: Xz| base + gx * (x + 218.375) + gz * (z - 153.875);
        let mesh = StreetSurface::build(
            &StreetInput {
                patches: &patches,
                edges: &edges,
                pads: &[],
                links: &links,
            },
            |p| Some([h(p), gx, gz]),
        )
        .unwrap();
        certify(&mesh);
        for p in [[-218.375, 153.875], [-218.875, 153.875]] {
            let at = mesh.point_on(RAMP, p).unwrap();
            close(at.world_y, h(p) + 0.25 * (-218.35 - p[0]) / 1.825, 3e-6);
            close(at.gradient[0], gx - 0.25 / 1.825, 3e-5);
            assert!(mesh.point_on(STREET, p).is_none());
        }
        for p in [
            [-220.575, 153.975],
            [-220.575, 154.8125],
            [-219.625, 155.875],
        ] {
            close(mesh.point_on(HIGH, p).unwrap().world_y, h(p) + 0.25, 2e-6);
        }
        for id in [3, 4, 5, 6] {
            for part in &mesh.boundary(RAMP, id).unwrap().parts {
                let edge = mesh.edge(part.forward.or(part.reverse).unwrap()).unwrap();
                assert_eq!(edge.link.is_some(), id == 3 || id == 5);
                assert_eq!(edge.other.is_some(), id == 3 || id == 5);
            }
        }
        // Edge index 4538 in the saved graph crosses the closed side,
        // even though the graph endpoints have legitimate individual support.
        assert!(mesh.point_on(RAMP, [-219.1, 154.475]).is_none());
    }
}

#[test]
fn rectangle_search_visits_each_intersecting_bounds_once() {
    let mesh = single(&OUTER, 0.8, slope).unwrap();
    for (lo, hi) in [
        ([-0.352, -0.352], [0.352, 0.352]),
        ([0., -4.], [0., 4.]),
        ([-1e6, -1e6], [1e6, 1e6]),
    ] {
        let mut ids = Vec::new();
        mesh.visit_bounds(STREET, lo, hi, |i| ids.push(i));
        ids.sort_unstable();
        let mut expected = Vec::new();
        for (i, t) in mesh.triangles().iter().enumerate() {
            let points = t
                .corners
                .map(|c| geometry::plan(mesh.vertices()[c as usize]));
            if (0..2).all(|k| {
                points.iter().any(|q| q[k] >= lo[k]) && points.iter().any(|q| q[k] <= hi[k])
            }) {
                expected.push(i as u32);
            }
        }
        assert_eq!(ids, expected);
    }
    mesh.visit_bounds(HIGH, [-8., -8.], [8., 8.], |_| panic!("wrong layer"));
    mesh.visit_bounds(STREET, [0., f64::NAN], [1., 2.], |_| {
        panic!("invalid bounds")
    });
    assert!(mesh.stats().buffer_bytes >= mesh.vertices().len() * 12);
    assert!(mesh.stats().max_cell_triangles < mesh.triangles().len());
}

#[test]
fn adjacent_arms_at_555_are_one_surface_even_without_a_graph_shortcut() {
    let ring = [
        [139., -51.],
        [144., -51.],
        [144., -48.5],
        [139., -48.5],
        [139., -51.],
    ];
    let a = [142.4375, -50.375];
    let b = [142.725, -50.175];
    let delta = geometry::sub(b, a);
    let d = geometry::length(delta);
    close(d, 0.35022, 1e-4);
    let grade = (14.779454 - 14.800091) / d;
    let g = delta.map(|v| grade * v / d);
    let mesh = single(&ring, 0.5, |q| {
        Some([
            14.800091 + geometry::dot(g, geometry::sub(q, a)),
            g[0],
            g[1],
        ])
    })
    .unwrap();
    let start = point(&mesh, a).world_y;
    for i in 1..=16 {
        let t = i as f64 / 16.;
        close(
            point(&mesh, geometry::lerp(a, b, t)).world_y - start,
            t * grade * d,
            1e-6,
        );
    }
    assert!(grade.abs() < 0.06);
}

// Keep the original suite intact so that the host can select this comparison
// separately. All fixtures are local analytic fields at measured frontage XZ.
mod g2 {
    use super::*;
    use geometry::{dot, length, lerp, sub};

    fn maximum(mesh: &StreetSurface, support: SupportId) -> f64 {
        mesh.triangles()
            .iter()
            .enumerate()
            .filter(|(_, tri)| tri.support == support)
            .map(|(i, tri)| {
                let [a, b, c] = tri
                    .corners
                    .map(|k| geometry::plan(mesh.vertices()[k as usize]));
                let centre = lerp(lerp(a, b, 0.5), c, 1. / 3.);
                length(mesh.hit_on(i as u32, centre).unwrap().gradient)
            })
            .fold(0., f64::max)
    }

    fn flat_box(pads: &[Pad<'_>], grade: f64, spacing: f64) -> StreetSurface {
        let ring = [[-4., -1.], [4., -1.], [4., 1.], [-4., 1.], [-4., -1.]];
        build::build(
            &StreetInput {
                patches: &[ground(1, &ONE, spacing)],
                edges: &[border(1, &ring, EdgeKind::Limit)],
                pads,
                links: &[],
            },
            |[x, _]| Some([-3. + grade * x, grade, 0.]),
            approach::Selection::OriginalG2,
        )
        .unwrap()
    }

    #[test]
    fn signed_approach_preserves_the_existing_rise_without_overshoot() {
        let mut pad = Pad {
            id: 1,
            support: STREET,
            xz: &[[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]],
            world_y: -3.,
            blend_m: 2.,
        };
        for grade in [-0.06, 0.06] {
            let mesh = flat_box(&[pad], grade, 0.25);
            // 18 cm over the two free metres. A direct blend into the
            // rising ground instead reaches 14.25% on the last 25 cm.
            close(maximum(&mesh, STREET), 0.09, 2e-6);
            for s in [-1., 1.] {
                for (x, rise) in [
                    (0.8, 0.),
                    (1., 0.),
                    (1.5, 0.75),
                    (2., 1.5),
                    (3., 3.),
                    (3.9, 3.9),
                ] {
                    close(
                        point(&mesh, [s * x, 0.37]).world_y,
                        -3. + s * grade * rise,
                        3e-7,
                    );
                }
            }
            certify(&mesh);
        }
        // Opposing gradients and gradients steeper than the remaining gap
        // must never push a sample beyond either of the two supplied levels.
        pad.world_y = -2.9;
        let mesh = flat_box(&[pad], 0.04, 0.25);
        close(point(&mesh, [2., 0.]).world_y, -2.91, 3e-7);
        close(point(&mesh, [2.75, 0.]).world_y, -2.89, 3e-7);
        let same = flat_box(&[pad], 0., 0.25);
        close(point(&same, [2., 0.]).world_y, -2.95, 3e-7);
    }

    #[test]
    fn neighbouring_aprons_do_not_pull_a_locked_corner_off_its_level() {
        let a = Pad {
            id: 1,
            support: STREET,
            xz: &[[-2., -1.], [0., -1.], [0., 1.], [-2., 1.]],
            world_y: -3.,
            blend_m: 2.,
        };
        let b = Pad {
            id: 2,
            xz: &[[1., -1.], [2., -1.], [2., 1.], [1., 1.]],
            world_y: -2.90,
            ..a
        };
        let mesh = flat_box(&[a, b], 0., 0.0625);
        let rev = flat_box(&[b, a], 0., 0.0625);
        assert_eq!(mesh.vertices(), rev.vertices());
        assert_eq!(mesh.triangles(), rev.triangles());
        close(point(&mesh, [0., 0.]).world_y, -3., 1e-7);
        close(point(&mesh, [1., 0.]).world_y, -2.90, 1e-7);
        let x = 0.0625;
        let left = (2. - x) / x;
        let right = (1. + x) / (1. - x);
        close(
            point(&mesh, [x, 0.]).world_y,
            -3. + 0.10 * right / (1. + left + right),
            3e-7,
        );
        assert!(point(&mesh, [1. - x, 0.]).world_y > -2.91);
    }

    #[test]
    fn concave_apron_has_no_arbitrary_gradient_at_the_bisector() {
        let mut polygon = [
            [-1., -1.],
            [1., -1.],
            [1., 0.],
            [0., 0.],
            [0., 1.],
            [-1., 1.],
        ];
        let build = |xz: &[Xz]| {
            flat_box(
                &[Pad {
                    id: 1,
                    support: STREET,
                    xz,
                    world_y: -3.,
                    blend_m: 2.,
                }],
                0.06,
                0.25,
            )
        };
        let mesh = build(&polygon);
        polygon.reverse();
        let reversed = build(&polygon);
        // The inner corner has two equally close projections here.
        // A 3 cm gap at one quarter of the transition gives 7.5 mm.
        for surface in [&mesh, &reversed] {
            close(point(surface, [0.5, 0.5]).world_y, -2.9925, 3e-7);
            close(point(surface, [0.5, -0.5]).world_y, -3., 1e-7);
        }
    }

    #[derive(Clone, Copy)]
    struct Frontage {
        id: u32,
        stop: Xz,
        wall: [Xz; 2],
        depth: [f64; 2],
        // Regional tangent planes at the 30 cm sample. No terrain import.
        probe: Xz,
        a: [f64; 3],
        b: [f64; 3],
        trial: [f64; 2],
    }

    const PILOT: [Frontage; 3] = [
        Frontage {
            id: 1032,
            stop: [-317.625, -97.625],
            wall: [
                [-312.29327392578125, -98.16991424560547],
                [-322.8020935058594, -98.75373840332031],
            ],
            depth: [1.210840681; 2],
            probe: [-317.5643005371094, -98.16228485107422],
            a: [1.591646681, 0.063962987, 0.003865412],
            b: [2.080295874, 0.103879493, 0.006060224],
            trial: [1.64; 2],
        },
        Frontage {
            id: 1043,
            stop: [-313.625, -74.125],
            wall: [
                [-309.603515625, -74.59212493896484],
                [-317.4491271972656, -75.02798461914062],
            ],
            depth: [1.060487368, 1.20],
            probe: [-313.5429382324219, -74.5105209350586],
            a: [1.807511846, 0.063722567, -0.008831001],
            b: [2.453370267, 0.104407668, -0.010881616],
            // Surface limits only. Neither meets the foundation minimum.
            trial: [1.852548652, 1.846144398],
        },
        Frontage {
            id: 1046,
            stop: [-278.375, -95.625],
            wall: [
                [-272.7771911621094, -96.15055847167969],
                [-283.9698181152344, -96.65931701660156],
            ],
            depth: [1.146852186, 1.20],
            probe: [-278.3871154785156, -96.1052474975586],
            a: [2.8, 0., 0.],
            b: [4.05, 0., 0.],
            trial: [2.8; 2],
        },
    ];

    #[derive(Clone, Copy, Debug)]
    enum Field {
        N,
        A,
        B,
        Crossfall,
        Saddle,
    }
    fn moved(q: Xz, d: Xz, step: f64) -> Xz {
        [q[0] + step * d[0], q[1] + step * d[1]]
    }

    // Two patches meet at the edge of the road (or yard at 1043).
    // The upper support overlaps both the door and the foot in plan.
    fn frontage(
        f: Frontage,
        w: usize,
        field: Field,
        pitch: f64,
        forced: Option<(f64, f64)>,
    ) -> (StreetSurface, f64) {
        frontage_with(f, w, field, pitch, forced, approach::Selection::OriginalG2)
    }

    fn frontage_with(
        f: Frontage,
        w: usize,
        field: Field,
        pitch: f64,
        forced: Option<(f64, f64)>,
        selection: approach::Selection,
    ) -> (StreetSurface, f64) {
        let [a, b] = f.wall;
        let delta = sub(b, a);
        let d = delta.map(|v| v / length(delta));
        let out = [d[1], -d[0]];
        let mid = lerp(a, b, 0.5);
        let half = [1.450000048, 1.6][w] * 0.5;
        let p = moved(mid, d, -half);
        let q = moved(mid, d, half);
        let pad = [p, q, moved(q, out, f.depth[w]), moved(p, out, f.depth[w])];

        let sample = |xz: Xz| -> [f64; 3] {
            match field {
                Field::N => [0.; 3],
                Field::A | Field::B => {
                    let [y, gx, gz] = if matches!(field, Field::A) { f.a } else { f.b };
                    [y + dot([gx, gz], sub(xz, f.probe)), gx, gz]
                }
                Field::Crossfall | Field::Saddle => {
                    let s = dot(d, sub(xz, mid));
                    let t = dot(out, sub(xz, mid));
                    let (y, g, h) = if matches!(field, Field::Crossfall) {
                        (2. + 0.01 * s + 0.055 * t, 0.01, 0.055)
                    } else {
                        (2. + 0.015 * s * (t - 1.6), 0.015 * (t - 1.6), 0.015 * s)
                    };
                    let [gx, gz] = moved(d.map(|v| v * g), out, h);
                    [y, gx, gz]
                }
            }
        };
        let reference = if matches!(field, Field::A) {
            f.trial[w]
        } else {
            sample(f.probe)[0]
        };
        let (level, blend_m) = forced.unwrap_or((reference, 2.));
        let apron = Pad {
            id: f.id,
            support: STREET,
            xz: &pad,
            world_y: level,
            blend_m,
        };
        let (den, start, knot) = if f.id == 1032 {
            (18., -331., -322.)
        } else {
            (22., -286., -279.)
        };
        let axis = |x: f64| -91. + (x + 290.5) / den;
        let yard = f.id == 1043;
        let seam = [b, a].map(|[x, z]| {
            [
                x,
                if yard {
                    z + 1.7 / out[1]
                } else {
                    axis(x) - 4.25 * 1_f64.hypot(1. / den)
                },
            ]
        });
        let front = [seam[1], a, p, q, b, seam[0]];
        let mut back = vec![seam[0]];
        if yard {
            back.extend([b, a].map(|[x, z]| [x, z + 5.95 / out[1]]));
        } else {
            back.extend([b[0], knot, a[0]].map(|x| [x, axis(x)]));
        }
        back.push(seam[1]);
        // Use the same crown function on both sides, including at H=0.
        // On the wall side the width clips the rise to zero.
        let centre = [start, knot, a[0] + 1.].map(|x| Station {
            xz: [x, axis(x)],
            half_width_m: 4.25,
            crown_m: if x == start { 0. } else { 0.051 },
        });
        let profile = if !yard && matches!(field, Field::N | Field::A | Field::B) {
            Profile::Street { centre: &centre }
        } else {
            Profile::Ground
        };
        let [x, z] = f.stop;
        let upper = [
            [x - 0.75, z - 0.75],
            [x + 0.75, z - 0.75],
            [x + 0.75, z + 0.75],
            [x - 0.75, z + 0.75],
            [x - 0.75, z - 0.75],
        ];
        let inner = [EdgeRef::forward(1), EdgeRef::forward(2)];
        let outer = [EdgeRef::reversed(2), EdgeRef::forward(3)];
        let deck = [EdgeRef::forward(4)];
        let mesh = build::build(
            &StreetInput {
                patches: &[
                    Patch {
                        profile,
                        ..ground(1, &inner, pitch)
                    },
                    Patch {
                        profile,
                        ..ground(2, &outer, pitch * 1.5)
                    },
                    Patch {
                        profile: Profile::Level {
                            world_y: level + 4.25,
                        },
                        support: HIGH,
                        ..ground(3, &deck, 2.)
                    },
                ],
                edges: &[
                    border(1, &front, EdgeKind::Wall),
                    border(2, &seam, EdgeKind::Seam),
                    border(3, &back, EdgeKind::Limit),
                    border(4, &upper, EdgeKind::Drop),
                ],
                pads: &[apron],
                links: &[],
            },
            |q| Some(sample(q)),
            selection,
        )
        .unwrap();
        (mesh, level)
    }

    #[test]
    fn measured_frontages_and_an_independent_upper_floor() {
        for f in PILOT {
            for w in 0..2 {
                for (field, limit) in [(Field::N, 0.03), (Field::A, 0.13), (Field::B, 0.17)] {
                    let (mesh, y) = frontage(f, w, field, 0.5, None);
                    certify(&mesh);
                    assert!(mesh.links().is_empty());
                    assert_eq!(mesh.stats().height_samples + 4, mesh.vertices().len());
                    let join = mesh.boundary(STREET, 2).unwrap();
                    assert!(join.parts.len() > 30);
                    assert!(
                        join.parts
                            .iter()
                            .all(|p| p.forward.is_some() && p.reverse.is_some())
                    );
                    for dx in [-0.352, 0., 0.352] {
                        for dz in [-0.352, 0., 0.352] {
                            let q = [f.stop[0] + dx, f.stop[1] + dz];
                            close(point(&mesh, q).world_y, y, 2e-6);
                            close(mesh.point_on(HIGH, q).unwrap().world_y, y + 4.25, 1e-6);
                        }
                    }
                    let grade = maximum(&mesh, STREET);
                    eprintln!(
                        "G2 door {} width {} {field:?} |grad|={grade:.6} {:?}",
                        f.id,
                        [1.45, 1.60][w],
                        mesh.stats()
                    );
                    assert!(grade < limit);
                    if f.id == 1032 && matches!(field, Field::A) {
                        assert!(grade > 0.11);
                    }
                }
            }
        }
    }

    #[test]
    fn crossfall_and_saddle_keep_short_seam_intervals() {
        for f in PILOT {
            for w in 0..2 {
                for pitch in [1., 0.5, 0.25] {
                    let (crossfall, _) = frontage(f, w, Field::Crossfall, pitch, None);
                    let (saddle, _) = frontage(f, w, Field::Saddle, pitch, None);
                    assert_eq!(crossfall.triangles(), saddle.triangles());
                    let join = saddle.boundary(STREET, 2).unwrap();
                    let mut shortest = f64::INFINITY;
                    for (ids, part) in join.corners.windows(2).zip(&join.parts) {
                        let corner = |i: u32| geometry::plan(saddle.vertices()[i as usize]);
                        let a = corner(ids[0]);
                        let b = corner(ids[1]);
                        shortest = shortest.min(length(sub(a, b)));
                        let q = lerp(a, b, 0.5);
                        let hit = |s: EdgeSlot| saddle.hit_on(s.triangle, q).unwrap().world_y;
                        close(hit(part.forward.unwrap()), hit(part.reverse.unwrap()), 1e-9);
                    }
                    assert!(shortest > 0.);
                    if f.id == 1043 && w == 0 && pitch == 0.25 {
                        assert!((0.001..0.0013).contains(&shortest));
                    }
                    assert!(maximum(&crossfall, STREET) < 0.10);
                    assert!(maximum(&saddle, STREET) < 0.115);
                }
            }
        }
    }

    #[test]
    fn short_approach_to_the_forced_foundation_at_1043_remains_steep() {
        // On the B tangent plane this adverse case grows from about 54%
        // with a direct blend to about 60%. Report, do not move the core.
        let f = PILOT[1];
        let (mesh, y) = frontage(f, 1, Field::B, 0.25, Some((2.719188704, 1.)));
        close(point(&mesh, f.stop).world_y, y, 2e-7);
        let peak = maximum(&mesh, STREET);
        assert!((0.59..0.61).contains(&peak));
        eprintln!(
            "G2 door 1043 short approach |grad|={peak:.6} {:?}",
            mesh.stats()
        );
    }

    pub(super) fn forced_courtyard(selection: approach::Selection) -> f64 {
        let f = PILOT[1];
        let (mesh, y) = frontage_with(f, 1, Field::B, 0.25, Some((2.719188704, 1.)), selection);
        close(point(&mesh, f.stop).world_y, y, 2e-7);
        close(mesh.point_on(HIGH, f.stop).unwrap().world_y, y + 4.25, 1e-6);
        maximum(&mesh, STREET)
    }

    #[test]
    fn both_door_visits_and_the_return_to_the_cartway_are_continuous() {
        // The intermediate nodes of each of these eight runs are collinear
        // and equally spaced. This is a player walk, distinct from Tam Rud.
        let p29 = [-335.875, -93.625];
        let p30 = [-290.375, -91.125];
        let runs = [
            (p29, 5),
            (PILOT[0].stop, 5),
            (p29, 5),
            (p30, 12),
            (PILOT[2].stop, 4),
            (p30, 4),
            ([-213.375, -87.625], 20),
            ([-213.375, -63.125], 7),
        ];
        for h in [
            [0.; 5],
            [0.8, 2.8, 5.3, 1.458844, 5.501367],
            [0.8, 4.05, 8.1, 2.769029, 8.280973],
        ] {
            let mesh = pilot_with(h, 1., approach::Selection::OriginalG2);
            let mut last = [-353.375, -94.625];
            let mut edges = 0;
            let mut metres = 0.;
            for (end, count) in runs {
                let v = sub(end, last);
                let d = length(v);
                let tangent = v.map(|q| q / d);
                let right = [-tangent[1], tangent[0]];
                for i in 0..=count * 32 {
                    let t = i as f64 / (count * 32) as f64;
                    let hit = point(&mesh, lerp(last, end, t));
                    let back = point(&mesh, lerp(end, last, 1. - t));
                    close(hit.world_y, back.world_y, 1e-8);
                    assert!(dot(hit.gradient, tangent).abs() < 0.25);
                    assert!(dot(hit.gradient, right).abs() < 0.25);
                }
                last = end;
                edges += count;
                metres += d;
            }
            assert_eq!(edges, 62);
            close(metres, 227.675122132, 1e-8);
        }
    }
}
