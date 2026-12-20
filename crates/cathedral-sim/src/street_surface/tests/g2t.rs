//! Named comparisons only. No configuration or state survives a build.
use super::*;

mod river;
use river::{Field, RIVER, SIDE, STOP, river as build_river};

const CORE: [Xz; 4] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
const TARGET: Pad<'static> = Pad {
    id: 1032,
    support: STREET,
    xz: &CORE,
    world_y: 0.,
    blend_m: 2.,
};

fn identical(a: &StreetSurface, b: &StreetSurface) {
    assert_eq!(a.stats(), b.stats());
    assert!(
        a.vertices()
            .iter()
            .zip(b.vertices())
            .all(|(&p, &q)| p.map(f32::to_bits) == q.map(f32::to_bits))
    );
    assert!(a.triangles() == b.triangles());
    assert!(a.boundaries().eq(b.boundaries()));
    assert_eq!(a.links(), b.links());
}

#[test]
fn unknown_support_boundary_instead_of_pad_and_duplicate_key_fail_before_sampling() {
    let bad = |support, id, pads: &[Pad<'_>]| {
        let input = StreetInput {
            patches: &[ground(1, &ONE, 1.)],
            edges: &[border(1, &OUTER, EdgeKind::Limit)],
            pads,
            links: &[],
        };
        let err = StreetSurface::build_with_approach(
            &input,
            |_| panic!("sampled a rejected key"),
            support,
            id,
            Approach::G2t,
        )
        .unwrap_err();
        assert_eq!((err.support, err.pad), (Some(support), Some(id)));
        err.kind
    };
    assert_eq!(bad(HIGH, 1032, &[TARGET]), ErrorKind::InvalidPad);
    assert_eq!(bad(STREET, 20322, &[TARGET]), ErrorKind::InvalidPad);
    assert_eq!(bad(STREET, 1032, &[]), ErrorKind::InvalidPad);
    assert_eq!(bad(STREET, 1032, &[TARGET, TARGET]), ErrorKind::DuplicateId);
}

#[test]
fn clamp_is_applied_before_fading_and_the_default_ignores_the_gradient() {
    let mut reversed = CORE;
    reversed.reverse();
    for sign in [-1., 1.] {
        let height = |[x, _]: Xz| Some([sign * (0.5 * x - 0.875), sign * 0.5, 0.]);
        for polygon in [&CORE, &reversed] {
            let input = StreetInput {
                patches: &[ground(1, &ONE, 0.5)],
                edges: &[border(1, &OUTER, EdgeKind::Limit)],
                pads: &[Pad {
                    xz: polygon,
                    ..TARGET
                }],
                links: &[],
            };
            let old = StreetSurface::build(&input, height).unwrap();
            let at = |mode| {
                StreetSurface::build_with_approach(&input, height, STREET, 1032, mode).unwrap()
            };
            let g2 = at(Approach::G2);
            let faded = at(Approach::G2t);
            // At distance 1 the available rise is 1/8, the raw advance 1/2.
            // Scaling before clamping would give 1/8 again.
            for (s, expected) in [(&old, 0.0625), (&g2, 0.125), (&faded, 0.09375)] {
                assert_eq!(point(s, [2., 0.]).world_y, sign * expected);
                assert_eq!(point(s, [1., 0.]).world_y, 0.);
                assert_eq!(point(s, [3., 0.]).world_y, sign * 0.625);
            }
            identical(
                &old,
                &StreetSurface::build(&input, |p| Some([height(p).unwrap()[0], -2., 1.])).unwrap(),
            );
        }
    }
}

#[test]
fn ordinary_overlapping_blends_remain_available_but_cannot_be_chosen_in_isolation() {
    let other = Pad {
        id: 1046,
        world_y: 1.5,
        xz: &[[2., -1.], [3., -1.], [3., 1.], [2., 1.]],
        ..TARGET
    };
    for pads in [[TARGET, other], [other, TARGET]] {
        let input = StreetInput {
            patches: &[ground(1, &ONE, 0.25)],
            edges: &[border(1, &OUTER, EdgeKind::Limit)],
            pads: &pads,
            links: &[],
        };
        let s = StreetSurface::build(&input, |_| Some([0.; 3])).unwrap();
        // Direct c866674 weights 7/8 and 5/8, normalized by 12/8.
        assert_eq!(point(&s, [1.25, 0.]).world_y, 0.625);
        for mode in [Approach::G2, Approach::G2t] {
            let err = StreetSurface::build_with_approach(&input, slope, STREET, TARGET.id, mode)
                .unwrap_err();
            assert_eq!(err.kind, ErrorKind::InvalidPad);
            assert_eq!((err.support, err.pad), (Some(STREET), Some(TARGET.id)));
        }
    }
}

#[test]
fn long_openings_and_thin_holes_do_not_leak_the_new_height() {
    // All four corners are clear of the blend. The two long sides are not.
    let gap = [[-6., 1.25], [6., 1.25], [6., 1.5], [-6., 1.5], [-6., 1.25]];
    for kind in [
        EdgeKind::Threshold,
        EdgeKind::Ramp,
        EdgeKind::Stair,
        EdgeKind::Wall,
        EdgeKind::Hole,
    ] {
        let hole = [EdgeRef::forward(2)];
        let input = StreetInput {
            patches: &[Patch {
                holes: &[&hole],
                ..ground(1, &ONE, 1.)
            }],
            edges: &[border(1, &OUTER, EdgeKind::Limit), border(2, &gap, kind)],
            pads: &[TARGET],
            links: &[],
        };
        let before = StreetSurface::build(&input, slope).unwrap();
        assert!(before.point_on(STREET, [0., 1.375]).is_none());
        let err = StreetSurface::build_with_approach(&input, slope, STREET, 1032, Approach::G2t)
            .unwrap_err();
        assert_eq!(
            (err.kind, err.boundary, err.pad),
            (ErrorKind::InvalidPad, Some(2), Some(1032))
        );
        identical(&before, &StreetSurface::build(&input, slope).unwrap());
    }
}

#[test]
fn a_single_corner_does_not_authorise_a_wall_or_its_return_in_either_winding() {
    let turn = [[-8., -1.], [-1., -1.], [-1., -8.]];
    let outer = [turn[2], [8., -8.], [8., 8.], [-8., 8.], turn[0]];
    let mut reversed = CORE;
    reversed.reverse();
    let mut back = turn;
    back.reverse();
    for (polygon, line, reverse) in [(&CORE, &turn, false), (&reversed, &back, true)] {
        let ring = [EdgeRef { id: 1, reverse }, EdgeRef::forward(2)];
        let input = StreetInput {
            patches: &[ground(1, &ring, 1.)],
            edges: &[
                border(1, line, EdgeKind::Wall),
                border(2, &outer, EdgeKind::Limit),
            ],
            pads: &[Pad {
                xz: polygon,
                ..TARGET
            }],
            links: &[],
        };
        let err =
            StreetSurface::build_with_approach(&input, slope, STREET, TARGET.id, Approach::G2t)
                .unwrap_err();
        assert_eq!(
            (err.kind, err.boundary, err.xz),
            (ErrorKind::InvalidPad, Some(1), Some(turn[0]))
        );
    }
}

#[test]
fn another_floor_a_remote_pad_and_the_closed_direction_of_a_link_stay_unchanged() {
    let end = [OUTER[1], OUTER[2]];
    let rest = [OUTER[2], OUTER[3], OUTER[0], OUTER[1]];
    let stair = [OUTER[1], [10., -8.], [10., 8.], OUTER[2]];
    // Separate control patch centred on Tally 484. Its outline is a test box.
    let tally = [
        [-217.375, 69.625],
        [-209.375, 69.625],
        [-209.375, 77.625],
        [-217.375, 77.625],
        [-217.375, 69.625],
    ];
    let back = SupportId(42);
    let edges = [
        border(1, &rest, EdgeKind::Limit),
        border(2, &end, EdgeKind::Threshold),
        border(3, &stair, EdgeKind::Limit),
        border(4, &end, EdgeKind::Threshold),
        border(5, &OUTER, EdgeKind::Drop),
        border(6, &tally, EdgeKind::Limit),
    ];
    let f = EdgeRef::forward;
    let main = [f(1), f(2)];
    let landing = [f(3), EdgeRef::reversed(4)];
    let upper = [f(5)];
    let remote = [f(6)];
    let patches = [
        ground(1, &main, 1.),
        Patch {
            support: back,
            ..ground(2, &landing, 0.75)
        },
        Patch {
            support: HIGH,
            profile: Profile::Offset { rise_m: 4. },
            ..ground(3, &upper, 1.)
        },
        ground(484, &remote, 1.),
    ];
    let link = Link {
        id: LinkId(47),
        from: STREET,
        from_edge: f(2),
        to: back,
        to_edge: f(4),
    };
    let pads = [
        Pad {
            world_y: 3.,
            ..TARGET
        },
        Pad {
            id: 110,
            support: HIGH,
            world_y: 7.,
            ..TARGET
        },
        Pad {
            id: 484,
            world_y: 7.60,
            xz: &[
                [-214.375, 72.625],
                [-212.375, 72.625],
                [-212.375, 74.625],
                [-214.375, 74.625],
            ],
            ..TARGET
        },
    ];
    let input = StreetInput {
        patches: &patches,
        edges: &edges,
        pads: &pads,
        links: &[link],
    };
    let grade = |[x, z]: Xz| {
        let gz = (7.60 - 3. - 0.02 * 213.375) / 73.625;
        Some([3. - 0.02 * x + gz * z, -0.02, gz])
    };
    let s = StreetSurface::build(&input, grade).unwrap();
    let t = StreetSurface::build_with_approach(&input, grade, STREET, 1032, Approach::G2t).unwrap();
    assert_ne!(point(&s, [2., 0.]).world_y, point(&t, [2., 0.]).world_y);
    assert_eq!(point(&t, [-213.375, 73.625]).world_y, f64::from(7.60_f32));
    assert_eq!(s.triangles().len(), t.triangles().len());
    assert_eq!(s.links(), t.links());
    assert_eq!(s.boundary(STREET, 2), t.boundary(STREET, 2));
    assert_eq!(s.boundary(back, 4), t.boundary(back, 4));
    for part in &t.boundary(back, 4).unwrap().parts {
        let slot = part.forward.or(part.reverse).unwrap();
        let other = t.edge(slot).unwrap();
        assert_eq!(other.link, None);
        assert_eq!(t.edge(other.other.unwrap()).unwrap().link, Some(link.id));
    }
    for (a, b) in s.triangles().iter().zip(t.triangles()) {
        if a.patch != 1 {
            assert_eq!(a, b);
            for &id in &a.corners {
                assert_eq!(s.vertices()[id as usize], t.vertices()[id as usize]);
            }
        }
    }
    certify(&t);
}

#[test]
fn forced_1043_still_worse_than_ordinary_with_one_metre_of_run() {
    use approach::Selection;
    let old = g2::forced_courtyard(Selection::Standard);
    let g2 = g2::forced_courtyard(Selection::One(STREET, 1043, Approach::G2));
    let faded = g2::forced_courtyard(Selection::One(STREET, 1043, Approach::G2t));
    eprintln!("1043 B short: ordinary={old:.6} G2={g2:.6} G2t={faded:.6}");
    assert!((0.53..0.55).contains(&old));
    assert!((0.59..0.61).contains(&g2));
    assert!(old < faded && faded < 0.56);
}

// Clip the delivered triangles to the complete 03 footprint. This is a
// static measurement, with no simulation, movement policy or floor search.
fn foot(s: &StreetSurface, at: Xz) -> [f64; 2] {
    let h = f64::from(0.35_f32 + 0.002);
    let lo = at.map(|v| v - h);
    let hi = at.map(|v| v + h);
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut area = 0.;
    s.visit_bounds(RIVER, lo, hi, |id| {
        let face = s.triangles()[id as usize];
        let mut polygon = face
            .corners
            .map(|i| s.vertices()[i as usize].map(f64::from))
            .to_vec();
        for (axis, limit, sign) in [
            (0, lo[0], 1.),
            (0, hi[0], -1.),
            (2, lo[1], 1.),
            (2, hi[1], -1.),
        ] {
            let Some(mut start) = polygon.last().copied() else {
                return;
            };
            let mut clipped = Vec::new();
            for end in polygon {
                let inside = sign * (start[axis] - limit) >= 0.;
                let keep = sign * (end[axis] - limit) >= 0.;
                if inside != keep {
                    let t = (limit - start[axis]) / (end[axis] - start[axis]);
                    clipped.push(std::array::from_fn(|i| geometry::mix(start[i], end[i], t)));
                }
                if keep {
                    clipped.push(end);
                }
                start = end;
            }
            polygon = clipped;
        }
        let xz = |p: [f64; 3]| [p[0], p[2]];
        let part = polygon
            .windows(2)
            .map(|p| geometry::orient(xz(polygon[0]), xz(p[0]), xz(p[1])))
            .sum::<f64>()
            .abs()
            * 0.5;
        if part > 0. {
            area += part;
            for [_, y, _] in polygon {
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    });
    close(area, 4. * h * h, 1e-10);
    [min_y, max_y]
}

fn middle(s: &StreetSurface, p: Xz) -> f64 {
    s.point_on(RIVER, p).unwrap().world_y
}

fn body(y: f64) -> f32 {
    (y + f64::from(0.9_f32 + 0.002)) as f32
}

// Constant f32 displacements from 03. The two legs have different origins
// and are not assumed to be exact reversals of one another.
fn walk(tick: u32) -> Xz {
    let (a, t) = match tick {
        802..=863 => (
            [-322.52490234375, -96.54975891113281],
            f64::from(tick - 802),
        ),
        1289..=1349 => (
            [-318.54986572265625, -97.4209976196289],
            -f64::from(tick - 1289),
        ),
        _ => panic!("outside the two recorded windows"),
    };
    [a[0] + t * 0.06512451171875, a[1] - t * 0.01427459716796875]
}

// Maximum centre and body grades in percent over full, consecutive ticks.
fn grades(s: &StreetSurface, range: std::ops::RangeInclusive<u32>, side: f64) -> [f64; 2] {
    let mut peak = [0_f64; 2];
    let row = |t| {
        let [x, z] = walk(t);
        // Player right looking from 29 to 1032 is (-tz,tx).
        let p = [x + 0.2140959214070074 * side, z + 0.9768126414194712 * side]
            .map(|v| (v as f32) as f64);
        (p, [middle(s, p), f64::from(body(foot(s, p)[1]))])
    };
    let mut prev = row(*range.start());
    for tick in range.skip(1) {
        let next = row(tick);
        let d = geometry::length(geometry::sub(next.0, prev.0));
        for (i, value) in peak.iter_mut().enumerate() {
            *value = (*value).max(100. * (next.1[i] - prev.1[i]).abs() / d);
        }
        prev = next;
    }
    peak
}

// The eye in the trace uses the preceding fixed pose.
fn eye_step(s: &StreetSurface, tick: u32) -> f64 {
    let eye = |t| body(foot(s, walk(t))[1]) + 0.65_f32;
    1000. * f64::from(eye(tick - 1) - eye(tick - 2))
}

#[test]
fn standard_03_identity_and_the_shared_material_seam_survive_a_local_comparison() {
    let before = build_river(Field::A, 2., None);
    let longer = build_river(Field::A, 2.6, None);
    let g2 = build_river(Field::A, 2.6, Some(Approach::G2));
    let faded = build_river(Field::A, 2.6, Some(Approach::G2t));
    for (s, n, t) in [
        (&before, 3196, 5930),
        (&longer, 3196, 5930),
        (&g2, 3210, 5958),
        (&faded, 3210, 5958),
    ] {
        let m = s.stats();
        assert_eq!(
            (
                m.vertices,
                m.height_samples,
                m.triangles,
                m.boundary_parts,
                m.columns
            ),
            (n, n, t, 722, 296)
        );
        for (id, count) in [(36, 135), (37, 123)] {
            let chain = s.boundary(RIVER, id).unwrap();
            assert_eq!(chain.parts.len(), count);
            assert!(
                chain
                    .parts
                    .iter()
                    .all(|p| p.forward.is_some() && p.reverse.is_some())
            );
        }
        assert_eq!(middle(s, [-317.625, -97.625]), f64::from(1.64_f32));
        assert_eq!(middle(s, [-278.375, -95.625]), f64::from(2.8_f32));
        assert!(s.point_on(RIVER, [-317., -100.]).is_none());
    }
    certify(&faded);
    // Geometry is identical between the two explicit choices.
    assert!(g2.triangles() == faded.triangles());
    assert!(g2.boundaries().eq(faded.boundaries()));
    let mut changed = 0;
    for (&a, &b) in g2.vertices().iter().zip(faded.vertices()) {
        assert_eq!(geometry::plan(a), geometry::plan(b));
        if a != b {
            changed += 1;
            assert!((-321.0..-314.1).contains(&a[0]) && (-101.2..-94.5).contains(&a[2]));
        }
    }
    assert!(changed > 0);
    // Old indices need not match new ones. Compare the delivered stations.
    for a in before.boundaries() {
        let b = faded.boundary(a.support, a.id).unwrap();
        assert_eq!(a.corners.len(), b.corners.len());
        for (&i, &j) in a.corners.iter().zip(&b.corners) {
            let p = before.vertices()[i as usize];
            let q = faded.vertices()[j as usize];
            assert_eq!(geometry::plan(p), geometry::plan(q));
            if p != q {
                assert!(matches!(a.id, 36 | 20322));
            }
        }
    }
    let at = walk(836);
    close(middle(&before, at), 1.4254340126705261, 1e-12);
    assert_eq!(
        body(foot(&before, at)[1]).to_bits(),
        2.3794994_f32.to_bits()
    );
    close(grades(&longer, 802..=863, 0.)[1], 12.87313, 0.001);
    identical(&before, &build_river(Field::A, 2., None));
}

#[test]
fn reversing_the_seam_and_wall_keeps_delivered_xyz_and_paired_slots() {
    let a = build_river(Field::A, 2.6, Some(Approach::G2t));
    let b = river::ordered(Field::A, 2.6, Some(Approach::G2t), true);
    // Trace indices can change when a polyline is supplied backwards.
    let faces = |s: &StreetSurface| {
        let mut values: Vec<_> = s
            .triangles()
            .iter()
            .map(|t| {
                let mut xyz = t
                    .corners
                    .map(|i| s.vertices()[i as usize].map(f32::to_bits));
                xyz.sort_unstable();
                (t.support, t.patch, xyz)
            })
            .collect();
        values.sort_unstable();
        values
    };
    assert!(faces(&a) == faces(&b));
    for id in [36, 20322] {
        let first = a.boundary(RIVER, id).unwrap();
        let second = b.boundary(RIVER, id).unwrap();
        assert_eq!(first.parts.len(), second.parts.len());
        for (&i, &j) in first.corners.iter().zip(second.corners.iter().rev()) {
            assert_eq!(a.vertices()[i as usize], b.vertices()[j as usize]);
        }
        for (u, v) in first.parts.iter().zip(second.parts.iter().rev()) {
            assert_eq!(u.forward.is_some(), v.reverse.is_some());
            assert_eq!(u.reverse.is_some(), v.forward.is_some());
        }
    }
    certify(&b);
}

#[test]
fn real_approach_and_departure_keep_the_ledge_and_expose_the_worse_b_eye_step() {
    use Approach::{G2, G2t};
    use Field::{A, B, N};
    for (field, mode, centre, up, down, last, first) in [
        (A, None, 13.81055, 13.50037, 13.50037, 3.84808, -3.68309),
        (A, Some(G2), 10.34511, 10.20753, 10.19680, 5.86176, -5.61047),
        (
            A,
            Some(G2t),
            11.26403,
            11.14160,
            11.14160,
            3.59154,
            -3.43752,
        ),
        (B, None, 18.65288, 17.80024, 17.80024, 3.93009, -3.76129),
        (B, Some(G2), 13.26396, 13.26364, 13.26400, 7.73001, -7.39861),
        (
            B,
            Some(G2t),
            15.32058,
            15.09888,
            15.09888,
            4.04787,
            -3.87430,
        ),
        (N, None, 0., 0., 0., 0., 0.),
        (N, Some(G2), 0., 0., 0., 0., 0.),
        (N, Some(G2t), 0., 0., 0., 0., 0.),
    ] {
        let s = build_river(field, if mode.is_none() { 2. } else { 2.6 }, mode);
        let enter = grades(&s, 802..=863, 0.);
        let leave = grades(&s, 1289..=1349, 0.);
        eprintln!(
            "1032 {field:?} {mode:?} grades {enter:?} / {leave:?} eye {:.5} / {:.5} mm {:?}",
            eye_step(&s, 862),
            eye_step(&s, 1293),
            s.stats()
        );
        close(enter[0], centre, 0.001);
        close(enter[1], up, 0.001);
        close(leave[1], down, 0.001);
        close(eye_step(&s, 862), last, 0.001);
        close(eye_step(&s, 1293), first, 0.001);
        for tick in [863, 864, 1291, 1292] {
            assert_eq!(eye_step(&s, tick), 0.);
        }
        let [y, other] = field.levels().map(|v| f64::from(v as f32));
        assert_eq!(foot(&s, walk(861))[1], y);
        assert_eq!(foot(&s, STOP)[1], y);
        assert_eq!(foot(&s, [-278.375, -95.625]), [other; 2]);
    }
}

#[test]
fn side_link_8353_reaches_the_same_core_in_both_directions() {
    let end = [-317.625, -97.625];
    let step = geometry::length(geometry::sub(end, SIDE)) / 64.;
    for (field, old, g2, faded) in [
        (Field::A, 14.10146, 10.19194, 11.48289),
        (Field::B, 19.07058, 13.44333, 15.64864),
    ] {
        for (mode, peak) in [
            (None, old),
            (Some(Approach::G2), g2),
            (Some(Approach::G2t), faded),
        ] {
            let s = build_river(field, if mode.is_none() { 2. } else { 2.6 }, mode);
            let mut previous = foot(&s, SIDE)[1];
            let mut steepest = 0_f64;
            for i in 1..=64 {
                let t = f64::from(i) / 64.;
                let p = foot(&s, geometry::lerp(SIDE, end, t));
                assert_eq!(p, foot(&s, geometry::lerp(end, SIDE, 1. - t)));
                steepest = steepest.max(100. * (p[1] - previous).abs() / step);
                previous = p[1];
            }
            close(steepest, peak, 0.001);
            assert_eq!(previous, f64::from(field.levels()[0] as f32));
        }
    }
}

#[test]
fn stops_both_flanks_and_8353_measure_the_whole_foot_separately_from_4580() {
    for (field, raw, shift, lift, span, facade, left, right) in [
        (
            Field::A,
            1.4244778080833331,
            31.80998,
            10.32693,
            0.18330,
            12.13229,
            11.26426,
            11.36260,
        ),
        (
            Field::B,
            1.8088996179166665,
            31.97344,
            9.80839,
            0.13021,
            30.82515,
            15.32059,
            15.34741,
        ),
    ] {
        let old = build_river(field, 2., None);
        let s = build_river(field, 2.6, Some(Approach::G2t));
        close(field.sample(SIDE)[0], raw, 1e-12);
        close(1000. * (middle(&s, SIDE) - raw), shift, 0.001);
        let main = [-321.275, -96.825]; // 4580
        assert_eq!(middle(&old, main), middle(&s, main));
        close(
            1000. * (foot(&s, main)[1] - foot(&old, main)[1]),
            lift,
            0.001,
        );
        let touch = foot(&s, STOP);
        close(1000. * (touch[1] - touch[0]), span, 0.001);
        let next = [
            STOP[0] + 0.75 * 0.9984603487446009,
            STOP[1] + 0.75 * 0.055470099917072996,
        ];
        close(1000. * (foot(&s, next)[1] - touch[1]), facade, 0.001);
        close(grades(&s, 815..=863, -0.704)[1], left, 0.001);
        close(grades(&s, 815..=863, 0.704)[1], right, 0.001);
        for _ in 0..8 {
            assert_eq!(foot(&s, STOP), touch);
            assert_eq!(middle(&s, STOP), touch[1]);
        }
    }
}
