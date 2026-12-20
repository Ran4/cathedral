use super::super::diagnostic::{Candidate, Observation, Scene, Step, inspect};
use super::*;

fn frame<'a>(trail: &'a [Mark], time: f64, obstacles: &'a [Obstacle]) -> Step<'a, u8, u8> {
    Step {
        elapsed_s: time,
        trail,
        gait: Gait::default(),
        load: LOADED,
        scene: Scene {
            complete: true,
            obstacles,
            people: &[],
        },
        deviation_m: 0.,
    }
}
fn candidate<'a>(steps: &'a [Step<'a, u8, u8>], known: f64) -> Candidate<'a, u8, u8> {
    Candidate {
        dimensions: Dimensions::default(),
        initial_roll: [0.; 2],
        known_from_m: Some(known),
        steps,
    }
}

#[test]
fn too_little_history_never_becomes_a_straight_team_or_a_zero_plane() {
    let floor = Floor::flat();
    let mut trace = straight([0., 0.], [0., -1.], 0.);
    trace[0] = knot(-6.54, [0., 6.54]);
    let mut request = input(&trace, None);
    request.origin = Origin::Restored;
    let err = attempt(&request, &floor).unwrap_err();
    assert_eq!(err.reason, Reason::ShortTrail);
    near(err.s_m, -6.55, 1e-10);
    let steps = [frame(&trace, 0., &[])];
    let report = inspect(
        &candidate(&steps, 0.),
        &floor,
        &mut Scratch::default(),
        |_| unreachable!(),
    );
    assert_eq!(report.contact_fault.unwrap().reason, Reason::ShortTrail);
    assert_eq!(report.clearance(), None);
    near(report.missing.initial_bed_m, 6.55, 1e-10);
    assert_eq!(report.poses, 0);
    let empty: [Mark; 0] = [];
    assert_eq!(
        attempt(&input(&empty, None), &floor).unwrap_err().reason,
        Reason::ShortTrail
    );
    let mut bad = straight([0., 0.], [0., -1.], 0.);
    bad[1].support = 2;
    assert_eq!(
        attempt(&input(&bad, None), &floor).unwrap_err().reason,
        Reason::InvalidTrail
    );
    bad[1].xz[0] = f64::NAN;
    assert_eq!(
        attempt(&input(&bad, None), &floor).unwrap_err().reason,
        Reason::InvalidTrail
    );
}

#[test]
fn wrong_world_under_the_old_jump_distance_is_still_wrong() {
    let floor = Floor::flat();
    let leader = straight([0., 0.], [0., -1.], 0.);
    let p = place(&leader, &floor);
    let crossing = straight([0., 0.], [1., 0.], 0.);
    let mut f = input(&crossing, Some(&p));
    f.origin = Origin::Restored;
    assert_eq!(
        attempt(&f, &floor).unwrap_err().reason,
        Reason::HistoryMismatch
    );
    let nearby = straight([0.3, 0.], [0., -1.], 0.);
    f.trail = &nearby;
    assert_eq!(
        attempt(&f, &floor).unwrap_err().reason,
        Reason::HistoryMismatch
    );
    f.trail = &leader;
    let restored = attempt(&f, &floor).unwrap();
    assert_eq!(restored.bed, p.bed);
    assert_eq!(restored.roll, p.roll);
    f.load = &[];
    assert_eq!(
        attempt(&f, &floor).unwrap_err().reason,
        Reason::HistoryMismatch
    );
    f.load = LOADED;
    f.origin = Origin::Follow;
    f.previous = None;
    assert_eq!(
        attempt(&f, &floor).unwrap_err().reason,
        Reason::HistoryMismatch
    );
}

#[test]
fn stone_second_bend_has_both_missing_history_and_a_possible_tower() {
    let s = 33.50770836;
    let path = trace(SL, [-1., 0.], s);
    let end = path.last().unwrap().xz;
    let yaw = (DVec2::from(SL[3]) - DVec2::from(SL[2])).normalize();
    let conjecture = straight(end, yaw.to_array(), s);
    let mut tower = box_at(1, [340.5, 9.5, 118.5], [6., 9.5, 12.]);
    tower.extent = Extent::Bound;
    let obstacles = [obstacle(20, tower)];
    let floor = Floor::plane(11., 0., 0.);
    for (line, hub, expected) in [
        (path.as_slice(), 332.15022517, Clearance::Clear),
        (conjecture.as_slice(), 334.60051132, Clearance::Possible),
    ] {
        let steps = [frame(line, 0., &obstacles)];
        let result = inspect(
            &candidate(&steps, s),
            &floor,
            &mut Scratch::default(),
            |at| {
                near(at.hubs[2].x, hub, 1e-6);
                near(at.leader_xz[0], 329.41818811, 1e-6);
            },
        );
        near(result.missing.remaining_bed_m, 6.55, 1e-10);
        assert_eq!(result.clearance(), Some(expected));
        assert_eq!(result.worst.unwrap().encounter.obstacle, 20);
        assert!(result.contact_fault.is_none());
        assert_eq!(result.pairs, 38);
    }
}

#[test]
fn no_clearance_claim_for_absent_coverage_or_an_interrupted_trial() {
    let path = straight([0., 0.], [0., -1.], 0.);
    let floor = Floor::flat();
    let mut steps = [frame(&path, 0., &[])];
    steps[0].scene.complete = false;
    let mut scratch = Scratch::default();
    let r = inspect(&candidate(&steps, 0.), &floor, &mut scratch, |_| {});
    assert_eq!(r.first_incomplete, Some(0));
    assert_eq!(r.clearance(), None);
    // Keep an earlier witness even when a later segment is missing.
    let obstacle = [obstacle(7, box_at(7, [0., 0.68, 5.55], [0.2; 3]))];
    let broken = [
        frame(&path, 0., &obstacle),
        frame(&path[1..], 0.2, &obstacle),
    ];
    let r = inspect(&candidate(&broken, 0.), &floor, &mut scratch, |_| {});
    assert_eq!(r.first_incomplete, Some(1));
    assert_eq!(r.clearance(), Some(Clearance::Overlap));
    assert_eq!(r.contact_fault.unwrap().reason, Reason::ShortTrail);
    assert_eq!(r.worst.unwrap().step, 0);
}

#[test]
fn stationary_crew_and_moving_gate_are_checked_even_with_unknown_v8_history() {
    let line = straight([340.63041905, 94.87994946], [558., -32.], 588.606844);
    let person = box_at(13, [340.74794189, 0.91, 95.83338236], [0.35, 0.9, 0.35]);
    let people = [obstacle(13, person)];
    // The thin blade crosses the carter only during this interval.
    let mut shut = box_at(2, [346.5, 3.6, 95.1218], [0.23, 3.6, 0.5293]);
    let hinge = DVec3::new(346.5, 0., 106.5);
    let mut open = shut;
    open.frame.rotation = DQuat::from_rotation_y(std::f64::consts::FRAC_PI_2);
    open.frame.origin = hinge + open.frame.rotation * (shut.frame.origin - hinge);
    let start = [obstacle(25, open)];
    let moving = [Obstacle {
        id: 25,
        motion: Motion::between(open, shut).about([hinge; 2]),
    }];
    let mut steps = [frame(&line, 0., &start), frame(&line, 5.512, &moving)];
    for f in &mut steps {
        f.scene.people = &people;
    }
    let mut scratch = Scratch::default();
    let r = inspect(
        &candidate(&steps, line[1].s_m),
        &Floor::flat(),
        &mut scratch,
        |at| {
            assert_eq!(at.roll, [0.; 2]);
        },
    );
    let worst = r.worst.unwrap();
    assert_eq!(worst.step, 1);
    assert_eq!(worst.encounter.part, person.part);
    assert_eq!(worst.encounter.obstacle, 25);
    assert_eq!(r.clearance(), Some(Clearance::Overlap));
    assert!(worst.elapsed_s > 0. && worst.elapsed_s < 5.512);
    near(r.missing.remaining_bed_m, 6.55, 1e-9);
    shut.frame.origin.x = f64::NAN;
    let invalid = [obstacle(26, shut)];
    let incomplete = [frame(&line, 0., &invalid)];
    let r = inspect(
        &candidate(&incomplete, line[1].s_m),
        &Floor::flat(),
        &mut scratch,
        |_| {},
    );
    assert_eq!(r.sweep_fault, Some(SweepFault::InvalidBox));
    assert_eq!(r.clearance(), None);
}

fn mirrored(side: f64) -> Vec<Observation> {
    // Measured SL s=69. Same suffix, bearing, total length and displayed
    // gait on both trials. The proposed previous avoidance is different.
    let q = DVec2::new(305.78366013, 148.47058824);
    let t = (DVec2::from(SL[3]) - DVec2::from(SL[2])).normalize();
    let points = [
        q - 8. * t,
        q - 7.65 * t,
        q - 5.55 * t + side * 0.135 * t.perp(),
        q - 3.45 * t,
        q,
    ];
    let mut knots = Vec::new();
    let mut s = 0.;
    let mut next = q;
    for &p in points.iter().rev() {
        s -= p.distance(next);
        knots.push(knot(s, p.to_array()));
        next = p;
    }
    knots.reverse();
    for i in 1..=80 {
        let m = i as f64 / 10.;
        knots.push(knot(m, (q + t * m).to_array()));
    }
    let steps: Vec<_> = (0..=80)
        .map(|i| {
            let mut f = frame(&knots[..=i + 4], i as f64 / 21., &[]);
            f.gait = Gait {
                phase: (i as f64 / 16.4).fract(),
                walk: 1.,
                clock_s: f.elapsed_s,
            };
            f
        })
        .collect();
    let mut trial = candidate(&steps, 0.);
    trial.initial_roll = [side, 0.];
    let mut out = Vec::new();
    let result = inspect(&trial, &Floor::flat(), &mut Scratch::default(), |o| {
        out.push(o)
    });
    assert_eq!(result.poses, 81);
    near(result.missing.initial_horse_m, 3.32, 1e-9);
    near(result.missing.remaining_bed_m, 0., 0.);
    assert_eq!(result.clearance(), Some(Clearance::Clear));
    out
}

#[test]
fn identical_future_does_not_restore_earlier_avoidance_or_wheel_phase() {
    let a = mirrored(-1.);
    let b = mirrored(1.);
    near(a[0].hubs[2].distance(b[0].hubs[2]), 0.142, 0.001);
    for i in 0..4 {
        close(a[0].soles[i], b[0].soles[i]);
        close(a[66].hubs[i], b[66].hubs[i]);
    }
    close(a[80].rear_corners[0], b[80].rear_corners[0]);
    assert!((a[80].roll[0] - b[80].roll[0]).cos() < 0.);
}

// A local surface through the measured stations. Triangle interiors
// interpolate independently of the model that supplied the samples.
fn section(leader: DVec2, t: DVec2, head: f64, ground: [f64; 4]) -> Floor {
    let mut floor = Floor::default();
    // Continue the measured mean grade forward only for the subsequent
    // 0.105 m steps in the suffix experiment.
    let ahead = head + 8. * (head - 0.5 * (ground[0] + ground[1])) / 4.55;
    let heights = [
        (-8., [ahead; 2]),
        (0., [head; 2]),
        (4.55, [ground[0], ground[1]]),
        (6.55, [ground[2], ground[3]]),
        (9., [ground[2], ground[3]]),
    ];
    for pair in heights.windows(2) {
        let at = |i: usize, off: f64| {
            let (s, [l, r]) = pair[i];
            let p = leader - t * s + t.perp() * off;
            [p.x, 0.5 * (l + r) + (r - l) * off / 2.2, p.y]
        };
        floor.quad(
            1,
            [at(0, -2.), at(1, -2.), at(1, 2.), at(0, 2.)],
            [Edge::Shared; 4],
        );
    }
    floor
}

#[test]
fn first_visible_frame_over_malt_reads_four_actual_offsets_in_each_direction() {
    // Independent strips constrained at the measured four wheel stations,
    // with an explicit leader elevation. Order within each direction A,L,B.
    for (x, sign, head, ground, bad_mm) in [
        (
            141.38,
            -1.,
            15.28271671,
            [15.19736185, 15.22850267, 15.16560217, 15.19552322],
            117.115,
        ),
        (
            141.38,
            -1.,
            15.45803153,
            [15.29008600, 15.31461300, 15.22399136, 15.25212060],
            234.040,
        ),
        (
            141.38,
            -1.,
            15.41423709,
            [15.12007104, 15.14386707, 14.99532771, 15.01728977],
            418.909,
        ),
        (
            147.92,
            1.,
            15.18080803,
            [15.26907214, 15.23642063, 15.29960087, 15.26582982],
            -118.793,
        ),
        (
            147.92,
            1.,
            15.23859039,
            [15.40061807, 15.38039265, 15.46580899, 15.44791437],
            -227.219,
        ),
        (
            147.92,
            1.,
            15.00691311,
            [15.30433062, 15.27825807, 15.42859910, 15.40080333],
            -421.686,
        ),
    ] {
        let leader = DVec2::new(x, 113. + (x - 215.) / 56.);
        let t = DVec2::new(112., 2.).normalize() * sign;
        let floor = section(leader, t, head, ground);
        let knots = straight(leader.to_array(), t.to_array(), 0.);
        let mut f = input(&knots, None);
        f.origin = Origin::Revealed;
        f.gait = Gait {
            phase: 0.625,
            walk: 1.,
            clock_s: 25.,
        };
        f.initial_roll = [0.78, -1.23];
        let first = attempt(&f, &floor).unwrap();
        assert_eq!(first.origin, Origin::Revealed);
        near((head - ground[2]) * 1000., bad_mm, 0.001);
        assert_eq!(first.roll, f.initial_roll);
        assert_eq!(first.gait, f.gait);
        for (i, w) in first.wheels.into_iter().enumerate() {
            near(w.contact.anchor.xyz[1], ground[i], 0.0004);
            assert!(w.residual_m.abs() < 0.0015);
            assert!(w.contact.gap_m.abs() < 0.0045);
        }
        assert!((first.horse.origin.y - first.bed.origin.y) * sign < -0.02);
        // The same exposed hubs and rigid frames as approaching from
        // the previous displayed sample, without replaying a flat frame.
        // Do not infer the old wheel angles or the planted feet from XZ.
        let last = straight((leader - t * 0.105).to_array(), t.to_array(), -0.105);
        let mut earlier = input(&last, None);
        earlier.gait = Gait {
            phase: f.gait.phase - 0.105 / 1.64,
            walk: 1.,
            clock_s: 24.95,
        };
        let old = attempt(&earlier, &floor).unwrap();
        let mut continued = input(&knots, Some(&old));
        continued.gait = f.gait;
        let moving = attempt(&continued, &floor).unwrap();
        assert_eq!(first.bed, moving.bed);
        assert_eq!(first.horse, moving.horse);
        for i in 0..4 {
            close(first.wheels[i].hub, moving.wheels[i].hub);
            close(
                first.wheels[i].contact.anchor.xyz.into(),
                moving.wheels[i].contact.anchor.xyz.into(),
            );
        }
        let mut warm = input(&knots, Some(&moving));
        warm.origin = Origin::Restored;
        warm.gait = moving.gait;
        warm.dt_s = 0.;
        let read = attempt(&warm, &floor).unwrap();
        assert_eq!(read.roll, moving.roll);
        for i in 0..4 {
            close(
                read.legs[i].joints[2].origin,
                moving.legs[i].joints[2].origin,
            );
        }
    }
}
#[test]
fn stone_same_datum_at_entry_and_return_keeps_gate_risk_separate_from_v8() {
    // Measured N, A, B heights at the admission and both six-metre
    // return stops. The outer plank turns about the hinge at that datum.
    for y in [0., 11., 7.4] {
        let floor = Floor::plane(y, 0., 0.);
        for (leader, direction, expected) in [
            (STONE, [-1., 0.], Clearance::Possible),
            (
                [340.64065772, 95.05818295],
                [46.625, -3.375],
                Clearance::Clear,
            ),
            (
                [340.63041905, 94.87994946],
                [114.625, -4.875],
                Clearance::Clear,
            ),
        ] {
            let path = straight(leader, direction, 0.);
            let mut opening = [(82.5, 1.), (106.5, -1.)].map(|(z, side)| {
                let mut leaf = obstacles::plank(346.5, z, side, -1., 11.92);
                leaf.from.frame.origin.y += y;
                leaf.to.frame.origin.y += y;
                leaf.pivot = leaf.pivot.map(|p| p + DVec3::Y * y);
                Obstacle {
                    id: (z * 10.) as u64,
                    motion: leaf,
                }
            });
            for _ in 0..2 {
                let initial = opening.map(|o| obstacle(o.id, o.motion.from));
                let steps = [frame(&path, 0., &initial), frame(&path, 5.512, &opening)];
                let r = inspect(
                    &candidate(&steps, 0.),
                    &floor,
                    &mut Scratch::default(),
                    |p| {
                        for hub in p.hubs {
                            near(hub.y, y + 0.52, 1e-8);
                        }
                    },
                );
                near(r.missing.remaining_bed_m, 6.55, 1e-9);
                assert_eq!(r.poses, 2);
                assert_eq!(r.pairs, 2 * 2 * 38);
                assert_eq!(r.clearance(), Some(expected));
                for o in &mut opening {
                    let old = o.motion;
                    o.motion = Motion::between(old.to, old.from).about(old.pivot);
                }
            }
        }
    }
}
#[test]
fn first_instant_on_the_last_hill_cannot_borrow_the_leaders_height() {
    // Leader X = -112, both directions. Each row is a separate set of
    // measurements, in order N, raw A, J79, F90, raw B. No profile option
    // or route selection in the solver. No motion after restoration.
    let leader = DVec2::new(-112., 98.5 + 71. * 6.5 / 249.);
    for (head, down, up, cold) in [
        (0., [0.; 4], [0.; 4], [0., 0.]),
        (
            12.95368895,
            [13.40481258, 13.40180769, 13.59932342, 13.59741121],
            [12.50045954, 12.50731961, 12.30479137, 12.31273494],
            [-645.634, 648.898],
        ),
        (
            12.85389504,
            [13.21537479, 13.21127466, 13.37277781, 13.36983518],
            [12.49055883, 12.49851829, 12.33208458, 12.34105862],
            [-518.883, 521.810],
        ),
        (
            12.92113491,
            [13.33255643, 13.32637508, 13.51129594, 13.50584307],
            [12.50954128, 12.51595707, 12.33021522, 12.33664395],
            [-590.161, 590.920],
        ),
        (
            15.73343323,
            [16.19043015, 16.18783577, 16.38883564, 16.38742822],
            [15.27777451, 15.28452364, 15.08192480, 15.08985158],
            [-655.402, 651.508],
        ),
    ] {
        for (dir, ground, mm) in [(-1., down, cold[0]), (1., up, cold[1])] {
            let t = DVec2::new(249., 6.5).normalize() * dir;
            let surface = section(leader, t, head, ground);
            let line = straight(leader.to_array(), t.to_array(), 0.);
            let mut f = input(&line, None);
            f.origin = Origin::Restored;
            f.dt_s = 0.;
            f.load = &[CartLoadKind::GrainSacks];
            let p = attempt(&f, &surface).unwrap();
            near((head - ground[2]) * 1000., mm, 0.001);
            assert_eq!(p.leader_xz, leader.to_array());
            assert_eq!(p.roll, [0., 0.]);
            assert_eq!(p.load_bounds.iter().flatten().count(), 2);
            for (i, w) in p.wheels.iter().enumerate() {
                near(w.contact.anchor.xyz[1], ground[i], 0.001);
                assert!(w.residual_m.abs() < 0.001);
                assert!(w.contact.gap_m.abs() < 0.0045);
                near(w.rolled_m, 0., 0.);
            }
            if head > 0. {
                assert!(p.bed.forward().y * dir > 0.075);
                assert!((p.horse.origin.y - p.bed.origin.y) * dir > 0.25);
            }
            for l in p.legs {
                assert!(l.planted && l.contact.gap_m == 0.);
            }
            // The identical XZ sequence can also be a *hypothesis*.
            // Neither the four good contacts nor the known leader proves
            // the older path or the rest of the surrounding scene.
            let mut steps = [frame(&line, 0., &[])];
            steps[0].load = f.load;
            steps[0].scene.complete = false;
            let report = inspect(
                &candidate(&steps, 0.),
                &surface,
                &mut Scratch::default(),
                |o| {
                    for (i, hub) in o.hubs.into_iter().enumerate() {
                        close(hub, p.wheels[i].hub);
                    }
                },
            );
            assert_eq!(report.poses, 1);
            near(report.missing.initial_bed_m, 6.55, 1e-10);
            assert_eq!(report.clearance(), None);
            f.trail = &line[1..];
            assert_eq!(
                attempt(&f, &surface).unwrap_err().reason,
                Reason::ShortTrail
            );
        }
    }
}
#[test]
fn lowmarket_cold_rear_at_minus112_and_only_then_the_first_63_new_steps() {
    // At the actual proposed Lowmarket windows the station of the
    // *rear axle*, not the leader, is X=-112. No active save is presumed.
    let rear = DVec2::new(-112., 98.5 + 71. * 6.5 / 249.);
    for (sign, at, head, ground, cold) in [
        (
            -1.,
            [-118.54776942, 100.18248795],
            12.30863631,
            [12.75825136, 12.75255701, 12.95615810, 12.95127167],
            -647.522,
        ),
        (
            1.,
            [-105.45223058, 100.52433936],
            13.59840613,
            [13.14992106, 13.15402273, 12.95127167, 12.95615810],
            647.134,
        ),
    ] {
        let t = DVec2::new(249., 6.5).normalize() * sign;
        let leader = rear + 6.55 * t;
        near(leader.distance(at.into()), 0., 1e-8);
        let floor = section(leader, t, head, ground);
        let mut line = straight(leader.to_array(), t.to_array(), 0.).to_vec();
        let mut f = input(&line, None);
        f.origin = Origin::Restored;
        f.dt_s = 0.;
        let cold_known = attempt(&f, &floor).unwrap();
        assert_eq!(cold_known.origin, Origin::Restored);
        near((head - ground[2]) * 1000., cold, 0.001);
        for w in &cold_known.wheels[2..] {
            assert!(w.residual_m.abs() < 0.001);
        }
        // Diagnostic replay of an explicitly proposed prefix with no
        // attested past. The unmeasured surroundings stay unmeasured.
        for i in 1..=63 {
            let s = i as f64 * 0.105;
            line.push(knot(s, (leader + t * s).to_array()));
        }
        let steps: Vec<_> = (0..=63)
            .map(|i| {
                let mut step = frame(&line[..=i + 1], i as f64 * 0.05, &[]);
                step.scene.complete = false;
                step.gait.phase = (i as f64 * 0.105 / 1.64).fract();
                step.gait.walk = (i as f64 * 0.105 * 3.5).min(1.);
                step.gait.clock_s = step.elapsed_s;
                step
            })
            .collect();
        for (end, remaining) in [
            (0, 6.55),
            (20, 4.45),
            (40, 2.35),
            (60, 0.25),
            (62, 0.04),
            (63, 0.),
        ] {
            let mut n = 0;
            let r = inspect(
                &candidate(&steps[..=end], 0.),
                &floor,
                &mut Scratch::default(),
                |at| {
                    if n == 0 {
                        for i in 0..4 {
                            close(at.hubs[i], cold_known.wheels[i].hub);
                        }
                    }
                    n += 1;
                },
            );
            assert_eq!(r.poses, end + 1);
            assert!(r.contact_fault.is_none());
            assert_eq!(r.clearance(), None);
            near(r.missing.remaining_bed_m, remaining, 1e-10);
        }
    }
}

#[test]
fn a_folded_axle_chord_does_not_inherit_the_leaders_facing() {
    let path = [
        knot(-6.55, [0., 0.]),
        knot(-5.55, [1., 0.]),
        knot(-4.55, [0., 0.]),
        knot(0., [0., -4.55]),
    ];
    let e = attempt(&input(&path, None), &Floor::flat()).unwrap_err();
    assert_eq!((e.reason, e.part), (Reason::FoldedTrail, Part::Bed));
}
#[test]
fn no_axle_trace_keeps_an_independent_companion_witness_at_the_crane() {
    // Measured positions of the carter and operator. The supplied body
    // boxes are conservative. Their overlap says nothing about a hub.
    let carter = box_at(61, [240.84083712, 0.91, 98.20288765], [0.35, 0.9, 0.35]);
    let mut operator = box_at(62, [240.70860315, 0.91, 98.07025945], [0.35, 0.9, 0.35]);
    operator.extent = Extent::Bound;
    let crew = [obstacle(61, carter)];
    let known = [obstacle(62, operator)];
    let mut steps = [frame(&[], 0., &known)];
    steps[0].scene.people = &crew;
    steps[0].scene.complete = false;
    let report = inspect(
        &candidate(&steps, 0.),
        &Floor::flat(),
        &mut Scratch::default(),
        |_| unreachable!(),
    );
    assert_eq!(report.contact_fault.unwrap().reason, Reason::ShortTrail);
    assert_eq!(report.poses, 0);
    assert_eq!(report.clearance(), Some(Clearance::Possible));
    let hit = report.worst.unwrap().encounter;
    assert_eq!((hit.part, hit.obstacle), (Part::Probe(61), 62));
}
