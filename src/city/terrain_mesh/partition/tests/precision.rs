use super::*;

// T1B X sweep, wall #3. The two X coordinates round alike. The two
// stations in the entrance still have distinct Z. At the outer cut the
// very same X coordinates would collapse to a single delivered vertex.
const CASES: [(u32, Xz, Xz, f64); 2] = [
    (
        1057,
        [-286.1882042076469, -77.98297773926558],
        [-286.1882019009436, -77.98302848563492],
        -115.125,
    ),
    (
        3937,
        [-274.92383868122687, -116.9799556822568],
        [-274.9238281046579, -116.98008753386584],
        -124.75,
    ),
];

#[test]
fn same_f32_x_at_the_jamb_is_distinct_until_both_coordinates_collapse() {
    for (id, a, b, z) in CASES {
        assert_eq!(a[0] as f32, b[0] as f32);
        assert_ne!(a[1] as f32, b[1] as f32);
        let ring = [a, b, [b[0] + 1., b[1]], [a[0] + 1., a[1]], a];
        let split = single(&ring, &[], &[]).unwrap();
        assert_eq!(ends(&split, split.boundaries[&(LAND, 31)][0]), [a, b]);
        let p = [a[0], z];
        let q = [b[0], z];
        let bad = [
            [a[0] - 1., z],
            p,
            q,
            [a[0] + 1., z],
            [a[0] + 1., z + 1.],
            [a[0] - 1., z + 1.],
            [a[0] - 1., z],
        ];
        let r = [EdgeRef::forward(id)];
        let err = partition(
            &StreetInput {
                patches: &[patch(id, &r)],
                edges: &[edge(id, EdgeKind::Limit, &bad)],
                ..Default::default()
            },
            &[],
            &[(base(id), &[])],
        )
        .unwrap_err();
        assert_eq!(err.kind, Fault::PrecisionLoss);
        assert_eq!(
            (err.support, err.patch, err.source, err.segment),
            (Some(LAND), Some(id), Some(Src::Boundary(id)), Some(1))
        );
        assert_eq!((err.xz, err.other_xz), (Some(p), Some(q)));
    }
}

#[test]
fn an_intersection_created_during_clipping_may_not_disappear_in_delivery() {
    for (_, a, b, z) in CASES {
        let outer = rect(a[0] - 1., z, a[0] + 1., z + 1.);
        let thin = tile("visible", Mat::Limestone, rect(a[0], z - 1., b[0], z + 2.));
        let err = single(&outer, &[thin], &[0]).unwrap_err();
        assert_eq!(err.kind, Fault::PrecisionLoss);
        assert_eq!(
            (err.patch, err.source, err.segment),
            (Some(31), Some(Src::Boundary(31)), Some(0))
        );
        assert_eq!((err.xz, err.other_xz), (Some([a[0], z]), Some([b[0], z])));
    }
}

#[test]
fn rounding_must_not_close_a_gap_even_when_all_four_endpoints_are_distinct() {
    let outer = rect(-288., 0., -286., 4.);
    let neighbour = rect(-285.999998, 1., -283., 3.);
    let a = [EdgeRef::forward(1)];
    let b = [EdgeRef::forward(2)];
    let input = StreetInput {
        patches: &[patch(1, &a), patch(2, &b)],
        edges: &[
            edge(1, EdgeKind::Limit, &outer),
            edge(2, EdgeKind::Limit, &neighbour),
        ],
        ..Default::default()
    };
    let err = partition(&input, &[], &[(base(2), &[]), (base(1), &[])]).unwrap_err();
    assert_eq!(err.kind, Fault::PrecisionLoss);
    assert_eq!(
        (err.support, err.patch, err.source),
        (Some(LAND), Some(1), Some(Src::Boundary(1)))
    );
    assert_eq!(err.xz, Some([-286., 1.]));
}

fn station_copy(id: u32, wall: &[Xz], feet: [Xz; 2]) {
    let mut pad = wall[1..wall.len() - 1].to_vec();
    pad.extend(feet);
    // Check the specimen really has alternating turns at delivery precision.
    let mut turns = BTreeSet::new();
    for w in wall[1..wall.len() - 1].windows(3) {
        let [a, b, c] = [w[0], w[1], w[2]].map(|p| p.map(|v| v as f32 as f64));
        let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        turns.insert(cross.is_sign_negative());
    }
    assert_eq!(turns.len(), 2);
    let p = wall[0];
    let q = wall[wall.len() - 1];
    let rest = [q, [p[0] - 3., q[1]], [p[0] - 3., p[1]], p];
    let ring = [EdgeRef::forward(3), EdgeRef::forward(4)];
    let input = StreetInput {
        patches: &[patch(id, &ring)],
        edges: &[
            edge(3, EdgeKind::Wall, wall),
            edge(4, EdgeKind::Limit, &rest),
        ],
        pads: &[Pad {
            id,
            support: LAND,
            xz: &pad,
            world_y: 1.,
            blend_m: 2.,
        }],
        links: &[],
    };
    let split = partition(&input, &[], &[(base(id), &[])]).unwrap();
    let chain = &split.boundaries[&(LAND, 3)];
    assert_eq!(chain.len(), wall.len() - 1);
    assert_eq!(split.patches.len(), 1);
    for (i, &r) in chain.iter().enumerate() {
        let e = &split.edges[r.id as usize];
        assert_eq!(ends(&split, r), [wall[i], wall[i + 1]]);
        let part = e.parts[0];
        assert_eq!(
            (part.source, part.segment, part.t0, part.t1),
            (Src::Boundary(3), i as u32, 0., 1.)
        );
        if i > 0 && i < chain.len() - 1 {
            assert_eq!(e.parts.len(), 2);
            let guide = e.parts[1];
            assert_eq!((guide.source, guide.segment), (Src::Pad(id), i as u32 - 1));
            assert_eq!((guide.t0, guide.t1, guide.reverse), (0., 1., part.reverse));
        }
    }
}

#[test]
fn borrowed_stone_and_jamb_stations_1057_and_3937_need_no_convexity_filter() {
    station_copy(
        1057,
        &[
            [-286.4996032714844, -71.1323471069336],
            [-286.22112316963916, -77.25877630259494],
            [-286.2188527368487, -77.30872473927755],
            [-286.15755106503855, -78.65733223199227],
            [-286.1552806322481, -78.70728066867488],
            [-285.8768005371094, -84.83370971679688],
        ],
        [
            [-287.2143747127024, -78.75542235414436],
            [-287.2802172500935, -77.30691798806441],
        ],
    );
    station_copy(
        3937,
        &[
            [-275.43975830078125, -110.54830169677734],
            [-274.9877951937945, -116.1826490023743],
            [-274.98179828109437, -116.25740884093611],
            [-274.9778003370701, -116.30724876103709],
            [-274.8698558722457, -117.6529263066946],
            [-274.8658579282215, -117.70276622679557],
            [-274.8598610155213, -117.77752606535738],
            [-274.40789794921875, -123.41187286376953],
        ],
        [
            [-276.0560188127586, -117.87347669906232],
            [-276.18395299103184, -116.27859963607925],
        ],
    );
}
