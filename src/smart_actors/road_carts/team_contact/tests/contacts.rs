use super::*;

#[test]
fn shared_plane_is_applied_once_in_both_directions() {
    let floor = Floor::plane(3., 0.04, -0.02);
    for t in [[0., -1.], [0., 1.], [1., 0.], [-1., 0.]] {
        let leader = DVec2::new(5., -2.) + DVec2::from(t) * 5.55;
        let team = place(&straight(leader.to_array(), t, 0.), &floor);
        near(team.bed.origin.y, 3.24, 1e-8);
        let normal = DVec3::new(-0.04, 1., 0.02).normalize();
        close(team.bed.up(), normal);
        close(team.horse.up(), normal);
        near(
            xz(team.bed.forward()).normalize().distance(t.into()),
            0.,
            1e-9,
        );
        let expected = 3. + 0.04 * team.horse.origin.x - 0.02 * team.horse.origin.z;
        near(team.horse.origin.y, expected, 1e-7);
        for w in team.wheels {
            near(w.residual_m, 0., 1e-7);
            near(w.contact.gap_m, 0., 1e-7);
            close(w.hub - normal * 0.52, w.contact.anchor.xyz.into());
        }
        for leg in team.legs {
            assert!(leg.planted);
            close(leg.joints[2].up(), normal);
            near(leg.joints[2].origin.y, leg.contact.anchor.xyz[1], 1e-7);
        }
        for axle in team.axles {
            close(axle.right - axle.left, team.bed.right() * 2.2);
        }
        assert!((8..=64).contains(&team.metrics.points.saturating_sub(8)));
        assert_eq!(team.metrics.visits, 8);
        assert!(team.metrics.peak_faces <= 2);
    }
}

#[test]
fn diagonal_twist_is_four_signed_errors_and_two_intact_axles() {
    let mut floor = Floor::default();
    for x in [[-8., -1.1], [-1.1, 1.1], [1.1, 8.]] {
        for z in [[-4., 4.55], [4.55, 6.55], [6.55, 9.]] {
            floor.rect(
                1,
                x,
                z,
                |a, b| 3. + 0.02 * a.clamp(-1.1, 1.1) * (b - 5.55).clamp(-1., 1.),
                [Edge::Shared; 4],
            );
        }
    }
    let trace = straight([0., 0.], [0., -1.], 0.);
    let p = place(&trace, &floor);
    near(p.bed.origin.y, 3., 1e-9);
    for (i, w) in p.wheels.iter().enumerate() {
        near(w.residual_m, [-0.022, 0.022, 0.022, -0.022][i], 1e-8);
        near(w.hub.y, 3.52, 1e-9);
        close(
            w.hub,
            p.axles[i / 2].left + p.bed.right() * (2.2 * (i % 2) as f64),
        );
    }
    floor.faces.reverse();
    let reversed = place(&trace, &floor);
    for (a, b) in p.wheels.iter().zip(reversed.wheels) {
        near(a.contact.gap_m, b.contact.gap_m, 1e-12);
        assert_eq!(a.contact.limiting.triangle, b.contact.limiting.triangle);
    }
}

#[test]
fn tread_and_sole_see_a_crease_between_samples() {
    let mut floor = Floor::default();
    // Two narrow ridges. Neither a wheel centre nor the hoof origin
    // touches one. Both lie between the face vertices of the moving mesh.
    let points = [
        (-3., 0.),
        (1.59, 0.),
        (1.60, 0.012),
        (1.61, 0.),
        (4.58, 0.),
        (4.59, 0.018),
        (4.60, 0.),
        (9., 0.),
    ];
    for window in points.windows(2) {
        let (a, low) = window[0];
        let (b, high) = window[1];
        floor.rect(
            1,
            [-5., 5.],
            [a, b],
            |_, z| if z == a { low } else { high },
            [Edge::Shared; 4],
        );
    }
    let t = place(&straight([0., 0.], [0., -1.], 0.), &floor);
    for w in &t.wheels[..2] {
        near(w.residual_m, 0., 1e-9);
        // Chord from the bottom sector to the next sector of a 32-gon.
        let sag = 0.04 * (std::f64::consts::PI / 32.).tan();
        near(w.contact.gap_m, sag - 0.018, 1e-8);
        near(w.contact.limiting.xyz[2], 4.59, 1e-8);
    }
    for l in &t.legs[..2] {
        near(l.contact.anchor.xyz[1], 0., 1e-9);
        near(l.contact.limiting.xyz[1], 0.012, 1e-8);
        near(l.joints[2].origin.y, 0.012, 1e-8);
    }
    assert!(t.metrics.clipped > 0);
}

#[test]
fn projected_hole_edge_blocks_tread_or_sole_despite_free_centre() {
    for (x, part) in [(-1.08, Part::Tyre(0)), (-0.16, Part::Hoof(0))] {
        let mut f = Floor::default();
        let mut left = [Edge::Shared; 4];
        let mut right = left;
        left[2] = Edge::Closed;
        right[0] = Edge::Closed;
        f.rect(1, [-5., x], [-4., 10.], |_, _| 0., left);
        f.rect(1, [x + 0.002, 5.], [-4., 10.], |_, _| 0., right);
        let trail = straight([0., 0.], [0., -1.], 0.);
        let err = attempt(&input(&trail, None), &f).unwrap_err();
        assert_eq!(err.part, part);
        assert_eq!(err.reason, Reason::Boundary);
        assert!(err.triangle.is_some() && err.edge.is_some());
    }
}

#[test]
fn overlapping_decks_do_not_steal_a_contact() {
    let mut floor = Floor::plane(3., 0., 0.);
    floor.rect(2, [-60., 60.], [-60., 60.], |_, _| 13., [Edge::Shared; 4]);
    for (support, h) in [(1, 3.), (2, 13.)] {
        let mut trail = straight([0., 0.], [0., -1.], 0.);
        for k in &mut trail {
            k.support = support;
        }
        let team = place(&trail, &floor);
        for w in team.wheels {
            assert_eq!(w.contact.limiting.support, support);
            near(w.hub.y, h + 0.52, 1e-9);
        }
        for l in team.legs {
            assert_eq!(l.contact.anchor.support, support);
            near(l.joints[2].origin.y, h, 1e-9);
        }
    }
}

fn ramp() -> Floor {
    let mut f = Floor {
        portal: Some(Crossing {
            from: 1,
            to: 2,
            link: 7,
        }),
        ..Floor::default()
    };
    let mut old = [Edge::Shared; 4];
    let mut new = old;
    old[2] = Edge::Portal {
        outgoing: Some(7),
        incoming: None,
    };
    new[0] = Edge::Portal {
        outgoing: None,
        incoming: Some(7),
    };
    f.rect(1, [-10., 0.], [-4., 4.], |_, _| 3., old);
    f.rect(2, [0., 16.], [-4., 4.], |x, _| 3. + 0.04 * x, new);
    f
}

fn on_ramp(x: f64) -> [Mark; 3] {
    [
        knot(-8., [-8., 0.]),
        Mark {
            s_m: 0.,
            xz: [0., 0.],
            support: 2,
            incoming: Some(7),
        },
        Mark {
            s_m: x,
            xz: [x, 0.],
            support: 2,
            incoming: None,
        },
    ]
}

#[test]
fn front_pair_crosses_the_approved_seam_before_the_rear_pair() {
    let floor = ramp();
    let old = place(&on_ramp(4.50), &floor);
    assert_eq!(old.wheels.map(|w| w.contact.anchor.support), [1; 4]);
    assert_eq!(old.legs.map(|l| l.contact.anchor.support), [2; 4]);
    let new = attempt(&input(&on_ramp(4.62), Some(&old)), &floor).unwrap();
    assert_eq!(new.wheels.map(|w| w.contact.anchor.support), [2, 2, 1, 1]);
    let mut wrong = ramp();
    wrong.portal.as_mut().unwrap().link = 8;
    let err = attempt(&input(&on_ramp(4.62), Some(&old)), &wrong).unwrap_err();
    assert_eq!(err.reason, Reason::MissingLink);
    assert_eq!(err.part, Part::Tyre(0));
    // Crossing back onto the lower side requires independent permission.
    let reverse = [
        Mark {
            s_m: -8.,
            xz: [8., 0.],
            support: 2,
            incoming: None,
        },
        Mark {
            s_m: 0.,
            xz: [0., 0.],
            support: 1,
            incoming: Some(7),
        },
        knot(4.50, [-4.50, 0.]),
    ];
    let wrong_way = place(&reverse, &floor);
    let mut later = reverse;
    later[2] = knot(4.62, [-4.62, 0.]);
    let err = attempt(&input(&later, Some(&wrong_way)), &floor).unwrap_err();
    assert_eq!(err.reason, Reason::MissingLink);
}

#[test]
fn absence_denial_and_inconsistent_surface_are_not_zero_height() {
    let trail = straight([0., 0.], [0., -1.], 0.);
    let frame = input(&trail, None);
    assert_eq!(
        attempt(&frame, &Floor::default()).unwrap_err().reason,
        Reason::MissingPoint
    );
    let mut floor = Floor::flat();
    floor.hide_faces = true;
    assert_eq!(
        attempt(&frame, &floor).unwrap_err().reason,
        Reason::MissingFace
    );
    floor.hide_faces = false;
    floor.wrong_y = true;
    let err = attempt(&frame, &floor).unwrap_err();
    assert_eq!(err.reason, Reason::InvalidHit);
    near(err.expected_y.unwrap(), 0., 1e-9);
    near(err.actual_y.unwrap(), 0.91, 1e-9);
    floor.wrong_y = false;
    floor.block = Some(Part::Hoof(3));
    let err = attempt(&frame, &floor).unwrap_err();
    assert_eq!(err.reason, Reason::Denied);
    assert_eq!(
        (err.part, err.link, err.edge),
        (Part::Hoof(3), Some(19), Some(2))
    );
    floor.block = None;
    // Keep a valid point source, but supply a degenerate *additional*
    // candidate whose bounding rectangle overlaps the contact.
    let mut broken = floor.faces[0];
    broken.triangle = 77;
    broken.xyz[1] = broken.xyz[0];
    floor.faces.push(broken);
    assert_eq!(
        attempt(&frame, &floor).unwrap_err().reason,
        Reason::InvalidFace
    );
}
#[test]
fn narrow_slot_between_samples_reaches_the_side_of_a_moving_tyre() {
    // At both instants the entire wheel is beyond the slot. The hub's
    // path at x=-1.10 also misses it. The outer tread does not.
    let mut floor = Floor::default();
    floor.rect(1, [-5., 5.], [-5., 3.88], |_, _| 0., [Edge::Shared; 4]);
    floor.rect(1, [-5., 5.], [3.92, 9.], |_, _| 0., [Edge::Shared; 4]);
    let mut left = [Edge::Shared; 4];
    let mut right = left;
    left[2] = Edge::Closed;
    right[0] = Edge::Closed;
    floor.rect(1, [-5., -1.08], [3.88, 3.92], |_, _| 0., left);
    floor.rect(1, [-1.06, 5.], [3.88, 3.92], |_, _| 0., right);
    let p = place(&straight([0., 0.], [0., -1.], 0.), &floor);
    let next = straight([0., -1.3], [0., -1.], 1.3);
    let q = place(&next, &floor);
    near(q.wheels[0].contact.gap_m, 0., 1e-10);
    let err = attempt(&input(&next, Some(&p)), &floor).unwrap_err();
    assert_eq!((err.reason, err.part), (Reason::Boundary, Part::Tyre(0)));
}

#[test]
fn cost_counters_reset_on_failure_and_reuse() {
    let path = straight([2., -3.], [0., -1.], 0.);
    let f = input(&path, None);
    let mut scratch = Scratch::default();
    let p = pose(&f, &Floor::flat(), &mut scratch).unwrap();
    assert_eq!(p.metrics.points, 16);
    assert_eq!(p.metrics.passages, p.metrics.points);
    assert_eq!(p.metrics.fit_rounds, 2);
    assert_eq!(p.metrics.visits, 8);
    assert!(pose(&f, &Floor::default(), &mut scratch).is_err());
    assert_eq!(scratch.stats.points, 1);
    assert_eq!(scratch.stats.visits, 0);
    let again = pose(&f, &Floor::flat(), &mut scratch).unwrap();
    assert_eq!(p.metrics, again.metrics);
    println!(
        "T6B flat {:?}, scratch {} B, pose(u32) {} B, 128 knots(u32,u32) {} B",
        p.metrics,
        std::mem::size_of::<Scratch>(),
        std::mem::size_of::<TeamPose<u32>>(),
        std::mem::size_of::<[Knot<u32, u32>; 128]>()
    );
}
#[test]
fn a_drop_beneath_the_forward_hoof_cannot_stretch_the_leg() {
    // All four carriage and all four shoulder-plane samples are flat.
    // The full-length step reaches a lower tread beyond them.
    let mut floor = Floor::default();
    let stations = [
        (-3., 0.),
        (0.70, 0.),
        (0.75, -0.35),
        (1.25, -0.35),
        (1.30, 0.),
        (9., 0.),
    ];
    for pair in stations.windows(2) {
        let ((a, x), (b, y)) = (pair[0], pair[1]);
        floor.rect(
            1,
            [-4., 4.],
            [a, b],
            |_, z| if z == a { x } else { y },
            [Edge::Shared; 4],
        );
    }
    let path = straight([0., 0.], [0., -1.], 0.);
    let mut f = input(&path, None);
    f.gait = Gait {
        phase: 0.25,
        walk: 1.,
        clock_s: 0.,
    };
    let e = attempt(&f, &floor).unwrap_err();
    assert_eq!((e.reason, e.part), (Reason::UnreachableFoot, Part::Hoof(0)));
    near(e.xz[1], 1.0262, 1e-8);
    assert_eq!(e.support, Some(1));
}
