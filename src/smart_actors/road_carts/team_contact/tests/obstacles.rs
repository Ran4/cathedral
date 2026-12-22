use super::*;
use std::f64::consts::{FRAC_PI_2, PI};

pub(super) fn plank(x: f64, z: f64, side: f64, inward: f64, length: f64) -> Motion {
    let n = (length / 1.15).ceil();
    let pitch = length / n;
    let hinge = DVec3::new(x, 0., z);
    let at = |angle: f64| {
        let q = DQuat::from_rotation_y(angle * inward * side);
        let point = |u, v| xz(hinge + q * DVec3::new(u, 0., v * side)).to_array();
        let a = length - pitch + 0.0125;
        let b = length - 0.0125;
        Envelope::upright(
            Part::Probe(20),
            [
                point(-0.23, a),
                point(0.23, a),
                point(0.23, b),
                point(-0.23, b),
            ],
            [0., 7.2],
            Extent::Cuboid,
        )
        .unwrap()
    };
    Motion::between(at(0.), at(FRAC_PI_2)).about([hinge; 2])
}

#[test]
fn stone_first_image_has_two_shaft_conflicts_and_a_clear_open_pose() {
    let team = place(&straight(STONE, [-1., 0.], 0.), &Floor::flat());
    near(team.bed.origin.x, 349.675, 1e-9);
    near(team.horse.origin.x, 346.245, 1e-9);
    near(team.axles[1].right.x + 0.52, 351.195, 1e-9);
    for (z, side, i) in [(82.5, 1., 1), (106.5, -1., 0)] {
        let blade = plank(346.5, z, side, -1., 11.92);
        let shaft = volume(&team, Part::Shaft(i));
        assert_eq!(check(shaft, blade.from).clearance, Clearance::Possible);
        assert_eq!(check(shaft, blade.to).clearance, Clearance::Clear);
        assert_eq!(
            check(volume(&team, Part::Bed), blade.from).clearance,
            Clearance::Clear
        );
    }
    let barrier = box_at(9, [346.5, 3.6, 94.5], [0.52, 3.6, 12.]);
    assert_eq!(
        check(volume(&team, Part::Horse), barrier).clearance,
        Clearance::Possible
    );
    near(
        check(
            box_at(3, [345.575, 0.91, 93.665], [0.35, 0.90, 0.35]),
            barrier,
        )
        .gap_m,
        0.055,
        1e-9,
    );
}

#[test]
fn returning_carter_is_only_in_the_middle_of_the_leaves_arc() {
    // First 6 m circle on DS and TS. The real gate can be open at return.
    let open = plank(346.5, 106.5, -1., -1., 11.92);
    let close = Motion::between(open.to, open.from).about(open.pivot);
    for (lead, crew) in [
        ([340.641, 95.058], [340.78700476, 96.00985072]),
        ([340.63041905, 94.87994946], [340.74794189, 95.83338236]),
    ] {
        let person = |p: Xz| box_at(4, [p[0], 0.91, p[1]], [0.35, 0.90, 0.35]);
        for blade in [open, close] {
            let obstacle = Obstacle {
                id: 1065,
                motion: blade,
            };
            for at in [blade.from, blade.to] {
                assert_eq!(check(person(crew), at).clearance, Clearance::Clear);
            }
            let hit = sweep(Motion::fixed(person(crew)), obstacle).unwrap();
            assert_eq!(hit.clearance, Clearance::Overlap);
            assert!(hit.at > 0. && hit.at < 1.);
            assert_eq!(
                sweep(Motion::fixed(person(lead)), obstacle)
                    .unwrap()
                    .clearance,
                Clearance::Clear
            );
        }
    }
}

#[test]
fn two_sided_reserve_has_its_own_centre_and_never_uses_leader_holds() {
    // End positions are comparisons with T4B's straight reserve, not
    // destinations. The independent barrier dominates the outside edge.
    for (x, z, hinge, side, sign, length, inside, outside, limits) in [
        (
            -353.5,
            -94.625,
            -111.,
            1.,
            1.,
            16.42,
            -343.375_f64,
            -357.375,
            [-359.020_f64, -342.256737],
        ),
        (
            346.5,
            94.625,
            106.5,
            -1.,
            -1.,
            11.92,
            336.625,
            350.625,
            [352.020, 336.219296],
        ),
    ] {
        let blade = plank(x, hinge, side, sign, length);
        let barrier = box_at(2, [x, 3.6, z], [0.52, 3.6, 17.]);
        let reserve = |at| box_at(44, [at, 1.9, z], [5., 1.9, 1.2]);
        let outside_limit = limits[0];
        let inside_limit = limits[1];
        for (center, guard) in [(inside, inside_limit), (outside, outside_limit)] {
            let away = (guard - center).signum();
            let probe = Motion::fixed(reserve(center));
            assert_ne!(
                sweep(
                    probe,
                    Obstacle {
                        id: 1,
                        motion: blade
                    }
                )
                .unwrap()
                .clearance,
                Clearance::Clear
            );
            let safe = reserve(guard + away * 0.02);
            let retreat = Motion::between(safe, reserve(guard + away * 2.));
            for motion in [retreat, Motion::between(retreat.to, retreat.from)] {
                assert_eq!(
                    sweep(
                        motion,
                        Obstacle {
                            id: 1,
                            motion: blade
                        }
                    )
                    .unwrap()
                    .clearance,
                    Clearance::Clear
                );
                assert_eq!(
                    sweep(motion, obstacle(2, barrier)).unwrap().clearance,
                    Clearance::Clear
                );
            }
        }
        let external = reserve(outside_limit + sign * 0.01);
        near(check(external, barrier).gap_m, -0.01, 1e-8);
        let internal = reserve(inside_limit - sign * 0.02);
        let hit = sweep(
            Motion::fixed(internal),
            Obstacle {
                id: 1,
                motion: blade,
            },
        )
        .unwrap();
        assert_ne!(hit.clearance, Clearance::Clear);
    }
    let reserve = box_at(44, [-352.92, 1.9, -94.625], [5., 1.9, 1.2]);
    for (y, expected) in [(3.25, -0.79), (7.82, 3.78)] {
        let beam = box_at(22, [-352.92, y, -94.5], [0.31, 0.24, 17.4]);
        near(check(reserve, beam).lift_m.unwrap(), expected, 1e-8);
    }
}

#[test]
fn cut_turn_hits_the_post_between_the_hubs() {
    let floor = Floor::flat();
    let team = place(&cut(14.75), &floor);
    // Inscribed square in the 55 mm radius post, hence a positive witness.
    let post = box_at(0, [-206.84682541, 1.55, 71.40317459], [0.035, 1.55, 0.035]);
    let local = post.frame.relative_to(team.bed).origin;
    near(local.x, -0.753, 0.001);
    near(local.z, -0.492, 0.001);
    assert_eq!(
        check(volume(&team, Part::Bed), post).clearance,
        Clearance::Overlap
    );
    for i in 0..4 {
        assert_eq!(
            check(volume(&team, Part::Hub(i)), post).clearance,
            Clearance::Clear
        );
    }
    let real_stop = place(&cut(0.), &floor);
    let nominal = place(&straight([-214., 68.], [-2., -15.], 0.), &floor);
    assert!(real_stop.bed.origin.distance(nominal.bed.origin) > 1.5);
    let mut previous = real_stop;
    let mut blocked = 0;
    for i in 1..=111 {
        let line = cut(i as f64 * 0.20);
        let p = attempt(&input(&line, Some(&previous)), &floor).unwrap();
        assert!((2.95..=3.431).contains(&p.bed.origin.distance(p.horse.origin)));
        p.visit_motion(&previous, |motion| {
            if motion.from.part == Part::Bed
                && sweep(motion, obstacle(0, post)).unwrap().clearance == Clearance::Overlap
            {
                blocked += 1;
            }
        });
        previous = p;
    }
    assert!(blocked >= 12);
}

#[test]
fn crane_mast_and_hoisted_stone_are_distinct_hazards() {
    let floor = Floor::flat();
    let mut mast = box_at(1, [244.5, 4.5, 99.4], [0.375, 4.5, 0.375]);
    mast.frame.rotation = DQuat::from_rotation_y(-0.2);
    let team = place(&trace(ST, [-1., 0.], 105.), &floor);
    assert_eq!(
        check(volume(&team, Part::Bed), mast).clearance,
        Clearance::Overlap
    );
    for i in 0..4 {
        assert_eq!(
            check(volume(&team, Part::Hub(i)), mast).clearance,
            Clearance::Clear
        );
    }
    // Same plan, different crane poses. Winding 0 has twist zero.
    let low = place(&trace(ST, [-1., 0.], 103.12126), &floor);
    let hub = volume(&low, Part::Hub(2));
    let stone = |lift, twist| {
        let mut e = box_at(
            2,
            [248.03088506, 0.055 + lift + 0.36, 100.60550848],
            [0.625, 0.36, 0.405],
        );
        e.frame.rotation = DQuat::from_rotation_y(-0.2 + twist);
        e.extent = Extent::Bound;
        e
    };
    assert_eq!(check(hub, stone(0., 0.)).clearance, Clearance::Clear);
    assert_eq!(
        check(hub, stone(PI * 0.1, -0.32)).clearance,
        Clearance::Possible
    );
    assert_eq!(check(hub, stone(PI, -0.32)).clearance, Clearance::Clear);
    // At the same crane on the actual return line the exposed hub
    // changes sides. The return ends at the gate node, not STONE.
    let mut ts = vec![[-214., 68.]];
    ts.extend_from_slice(&CUT[1..CUT.len() - 1]);
    ts.extend(ST[1..ST.len() - 1].iter().rev().copied());
    ts.push([346.625, 94.625]);
    let home = place(&trace(&ts, [1., 0.], 497.07301724), &floor);
    close(home.bed.origin, DVec3::new(243.63427589, 0., 99.00519437));
    assert_eq!(
        check(volume(&home, Part::Bed), mast).clearance,
        Clearance::Overlap
    );
    for i in 0..4 {
        assert_eq!(
            check(volume(&home, Part::Hub(i)), mast).clearance,
            Clearance::Clear
        );
    }
    let returning = place(&trace(&ts, [1., 0.], 502.10295674), &floor);
    let hub = volume(&returning, Part::Hub(3));
    assert_eq!(check(hub, stone(0., 0.)).clearance, Clearance::Clear);
    assert_eq!(
        check(hub, stone(0.1 * PI, -0.32)).clearance,
        Clearance::Possible
    );
    assert_eq!(check(hub, stone(PI, -0.32)).clearance, Clearance::Clear);
    let carter = box_at(3, [240.84083712, 0.91, 98.20288765], [0.35, 0.90, 0.35]);
    let operator = box_at(4, [240.70860315, 0.91, 98.07025945], [0.35, 0.90, 0.35]);
    assert_eq!(check(carter, operator).clearance, Clearance::Overlap);
}

#[test]
fn tally_lantern_separates_the_active_load_from_the_high_probe() {
    let team = place(&trace(ST, [-1., 0.], 583.80), &Floor::plane(7.6, 0., 0.));
    let lamp = box_at(8, [-213.5, 7.6 + 3.315 + 0.08, 73.85], [0.085, 0.08, 0.085]);
    let bed = volume(&team, Part::Bed);
    near(check(bed, lamp).lift_m.unwrap(), 3.315 - 0.79, 1e-8);
    for cargo in team.load_bounds.into_iter().flatten() {
        assert_eq!(check(cargo, lamp).clearance, Clearance::Clear);
        assert!(cargo.bounds()[1].y <= 7.6 + 1.651 + 1e-9);
    }
    let high = box_at(10, [-213.5, 7.6 + 1.9, 73.85], [1.2, 1.9, 5.]);
    near(check(high, lamp).lift_m.unwrap(), -0.485, 1e-8);
    assert_eq!(check(high, lamp).clearance, Clearance::Overlap);
    assert!(check(volume(&team, Part::Head), lamp).lift_m.is_none());
    // The head went under earlier. The top of the drawn street is 24 mm
    // above the building datum in this independent reference section.
    let road = Floor::plane(7.624, 0., 0.);
    for phase in [0., 0.125, 0.5, 0.875] {
        let line = trace(ST, [-1., 0.], 580.11588625);
        let mut f = input(&line, None);
        f.gait = Gait {
            phase,
            walk: 1.,
            clock_s: 2.,
        };
        let passing = attempt(&f, &road).unwrap();
        let head = check(volume(&passing, Part::Head), lamp);
        assert_eq!(head.clearance, Clearance::Clear);
        assert!(head.lift_m.unwrap() > 1.);
    }
    let home = place(&cut(0.), &road);
    near(
        check(volume(&home, Part::Bed), lamp).lift_m.unwrap(),
        3.291 - 0.79,
        1e-8,
    );
}

#[test]
fn malt_beam_clips_the_tilted_top_to_the_actual_overhang() {
    // Joist 17, indexed from zero. Each row gives measured origin, unit
    // normal, direction sign, house datum and an independent clipped gap.
    for (origin, n, dir, p0, gap) in [
        (
            [140.89333957, 15.28963119, 111.67666678],
            [0.0143692862, 0.9997732406, 0.0157159456],
            -1.,
            15.68531329,
            0.143979,
        ),
        (
            [140.83834939, 15.47146506, 111.67568481],
            [0.0292725414, 0.9995351997, 0.0085148568],
            -1.,
            15.68531329,
            -0.108494,
        ),
        (
            [140.83813695, 15.47147124, 111.67568102],
            [0.0292718678, 0.9995352202, 0.0085147718],
            1.,
            15.68531329,
            -0.108497,
        ),
        (
            [130.74015265, 16.05448065, 111.49535987],
            [0.0584704701, 0.9981319346, 0.0177156794],
            -1.,
            15.94833144,
            0.014924,
        ),
    ] {
        let normal = DVec3::from(n).normalize();
        let tangent = DVec3::new(112., 0., 2.) * dir;
        let forward = tangent - DVec3::Y * normal.dot(tangent) / normal.y;
        let frame = Frame {
            origin: origin.into(),
            rotation: track::look(forward, normal).unwrap(),
        };
        let mut beam = box_at(
            17,
            [149.24576761, p0 + 3.70, 112.62091566],
            [13.35, 0.075, 0.09],
        );
        beam.frame.rotation = DQuat::from_rotation_y(-5_f64.to_radians());
        let probe = Envelope {
            part: Part::Probe(44),
            frame: Frame {
                origin: frame.point(DVec3::Y * 1.9),
                rotation: frame.rotation,
            },
            half: DVec3::new(1.2, 1.9, 5.),
            extent: Extent::Cuboid,
        };
        near(check(probe, beam).lift_m.unwrap(), gap, 0.00001);
        if p0 > 15.9 {
            assert!(probe.bounds()[1].y > beam.bounds()[0].y + 0.5);
            assert_eq!(check(probe, beam).clearance, Clearance::Clear);
        }
        for e in volumes::load(frame, LOADED).into_iter().flatten() {
            assert_eq!(check(e, beam).clearance, Clearance::Clear);
        }
    }
}

#[test]
fn turning_corner_and_uncertain_motion_do_not_disappear_between_endpoints() {
    let arm = |angle| {
        let mut v = box_at(1, [0., 1., 0.], [0.1, 0.1, 0.1]);
        v.frame.rotation = DQuat::from_rotation_y(angle);
        v.frame.origin += v.frame.rotation * DVec3::X * 5.;
        v
    };
    let pivot = DVec3::Y;
    let spin = Motion::between(arm(-0.75), arm(0.75)).about([pivot; 2]);
    let pole = box_at(2, [5., 1., 0.], [0.04, 0.5, 0.04]);
    assert_eq!(check(spin.from, pole).clearance, Clearance::Clear);
    assert_eq!(check(spin.to, pole).clearance, Clearance::Clear);
    assert!(spin.bounds().unwrap()[1].x > 5.);
    assert_eq!(
        sweep(spin, obstacle(2, pole)).unwrap().clearance,
        Clearance::Overlap
    );
    let mut uncertain = spin;
    uncertain.deviation_m = 0.1;
    assert_eq!(
        sweep(uncertain, obstacle(2, pole)).unwrap().clearance,
        Clearance::Possible
    );
    uncertain.deviation_m = f64::NAN;
    assert_eq!(
        sweep(uncertain, obstacle(2, pole)).unwrap_err(),
        SweepFault::InvalidMotion
    );
    assert_eq!(
        sweep(Motion::between(arm(0.), arm(PI)), obstacle(2, pole)).unwrap_err(),
        SweepFault::AmbiguousTurn
    );
}
#[test]
fn purchase_at_rest_checks_the_newly_visible_bale() {
    let path = straight([0., 0.], [0., -1.], 0.);
    let floor = Floor::flat();
    let mut f = input(&path, None);
    f.load = &[];
    let empty = attempt(&f, &floor).unwrap();
    let mut next = input(&path, Some(&empty));
    next.load = &[CartLoadKind::WoolBales];
    let full = attempt(&next, &floor).unwrap();
    let probe = obstacle(19, box_at(4, [0.45, 1.15, 5.05], [0.02; 3]));
    let mut found = None;
    full.visit_motion(&empty, |m| {
        if m.from.part == Part::Load(CartLoadKind::WoolBales, 0) {
            assert_eq!(m.from.extent, Extent::Bound);
            found = Some(sweep(m, probe).unwrap());
        }
    });
    let encounter = found.unwrap();
    assert_eq!(encounter.clearance, Clearance::Overlap);
    assert_eq!(encounter.at, 1.);
}
