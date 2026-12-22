use super::bracken::DOG;
use super::*;

fn link_world(y: f64, kind: Join) -> Yard<'static> {
    let mut scene = Yard::default();
    scene.patch(STREET, [-3., -1.], [-1., 1.], |_| 0.);
    scene.patch(ABOVE, [-1., -1.], [1., 1.], |_| y);
    scene.patch(STREET, [1., -1.], [3., 1.], |_| 0.);
    scene.links = vec![
        (44, STREET, ABOVE, [-1., 0.], kind),
        (45, ABOVE, STREET, [1., 0.], kind),
    ];
    scene
}

const CHAIN: [Crossing<u32, u32>; 2] = [
    Crossing {
        fraction: 0.25,
        link: 44,
        to: ABOVE,
    },
    Crossing {
        fraction: 0.75,
        link: 45,
        to: STREET,
    },
];

#[test]
fn one_target_two_links_and_a_trailing_foot_with_no_new_tick() {
    let scene = link_world(0.125, Join::Stair);
    let legs = [Leg {
        crossings: &CHAIN,
        ..leg(73, [2., 0.])
    }];
    let mut t = track([-2., 0.], &legs);
    let mut scratch = Scratch::default();
    t.limits = Limits {
        rise_m: 0.12,
        drop_m: 0.14,
    };
    let f = sweep(t, &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!(f.problem, Problem::StepOutOfReach { change_m: 0.125 });
    assert_eq!((f.leg, f.fraction, f.crossing), (Some(73), 0.25, Some(0)));
    t.limits = Limits {
        rise_m: 0.14,
        drop_m: 0.12,
    };
    let f = sweep(t, &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!(f.problem, Problem::StepOutOfReach { change_m: -0.125 });
    assert_eq!(f.crossing, Some(1));
    t.limits.drop_m = 0.14;
    let checked = sweep(t, &DOG, &scene, &mut scratch).unwrap();
    assert_eq!(checked.report.stats.links, 2);
    assert_eq!(checked.report.stats.masks, 3);
    assert_eq!(checked.plan_m, 4.);
    let at = |fraction, side| {
        on_path(
            &checked,
            PathSample {
                key: KEY,
                index: 73,
                fraction,
                side,
            },
            &scene,
        )
        .unwrap()
    };
    let before = at(0.25, Side::Before);
    let after = at(0.25, Side::After);
    assert_eq!(
        (before.passed, before.hit.support, before.hit.at.world_y),
        (0, STREET, 0.)
    );
    assert_eq!(
        (after.passed, after.hit.support, after.hit.at.world_y),
        (1, ABOVE, 0.125)
    );
    assert_eq!(at(0.75, Side::After).passed, 2);
    let held = Foot {
        on: Footing::Across {
            local: [-0.20, 0.],
            transition: checked.transition(73, 0).unwrap(),
        },
        ..foot(0, [0., 0.])
    };
    let body = Site::Ground(mark(ABOVE, [-0.95, 0.]));
    let feet = [held, foot(1, [0.05, 0.])];
    let mut out = [None; 2];
    let posed = place(&pose(body, &feet), &scene, &mut out).unwrap();
    assert_eq!(posed.root.at.world_y, 0.125);
    assert_eq!(out[0].unwrap().local_joint[1], -0.125);
    assert_eq!(out[1].unwrap().local_joint[1], 0.);
    assert!(checked.transition(73, 2).is_none());
    let wrong = PoseInput {
        key: SampleKey {
            sequence: 102,
            ..KEY
        },
        ..pose(body, &feet)
    };
    assert_eq!(
        place(&wrong, &scene, &mut out).unwrap_err().problem,
        Problem::StaleSample
    );
}

#[test]
fn cut_4097_to_788_resumes_inside_the_ramp_only_with_the_remaining_link() {
    // Measured XZ of the Cut approach. Explicit test heights on the
    // actual f32 boundaries, not an added graph edge.
    let start = nav().node_xz(4097);
    let goal = nav().node_xz(788);
    let (a, b) = (-218.35000610351562, -220.1750030517578);
    let mut scene = Yard::default();
    scene.street_mask = true;
    scene.patch(STREET, [a, -48.], [-212., -44.], |_| 1.);
    scene.patch(
        ABOVE,
        [b, -48.],
        [a, -44.],
        |[x, _]| if x == a { 1. } else { 1.25 },
    );
    scene.patch(STREET, [-225., -48.], [b, -44.], |_| 1.25);
    let first = (a - start[0]) / (goal[0] - start[0]);
    let last = (b - start[0]) / (goal[0] - start[0]);
    let link_at = |from: Xz, t| super::super::geometry::mix(from, goal, t);
    scene.links = vec![
        (201, STREET, ABOVE, link_at(start, first), Join::Ramp),
        (202, ABOVE, STREET, link_at(start, last), Join::Ramp),
    ];
    let both = [
        Crossing {
            fraction: first,
            link: 201,
            to: ABOVE,
        },
        Crossing {
            fraction: last,
            link: 202,
            to: STREET,
        },
    ];
    let forward = super::super::geometry::sub(goal, start);
    let legs = [Leg {
        index: 3,
        to: mark(STREET, goal),
        forward,
        crossings: &both,
    }];
    let mut scratch = Scratch::default();
    let full = sweep(
        Track {
            forward,
            ..track(start, &legs)
        },
        &DOG,
        &scene,
        &mut scratch,
    )
    .unwrap();
    near(full.plan_m, 11.03294945, 1e-8);
    let current = on_path(
        &full,
        PathSample {
            key: KEY,
            index: 3,
            fraction: (first + last) * 0.5,
            side: Side::After,
        },
        &scene,
    )
    .unwrap();
    assert_eq!((current.passed, current.hit.support), (1, ABOVE));
    near(current.hit.at.world_y, 1.125, 1e-12);
    let at = current.hit.at.xz;
    near(at[0], -219.26250457763672, 1e-12);
    near(at[1], -46.27100498108333, 1e-12);
    let fraction = (b - at[0]) / (goal[0] - at[0]);
    scene.links = vec![(202, ABOVE, STREET, link_at(at, fraction), Join::Ramp)];
    let remaining = [Crossing {
        fraction,
        link: 202,
        to: STREET,
    }];
    let tail = [Leg {
        index: 3,
        to: mark(STREET, goal),
        forward,
        crossings: &remaining,
    }];
    let resumed = Track {
        key: SampleKey {
            load: KEY.load + 1,
            ..KEY
        },
        start: mark(ABOVE, at),
        forward,
        legs: &tail,
        limits: Limits::default(),
    };
    let ok = sweep(resumed, &DOG, &scene, &mut scratch).unwrap();
    assert_eq!(ok.report.stats.links, 1);
    near(ok.plan_m, 5.127809414, 1e-8);
    assert_eq!(ok.end, full.end);
    let stale = [
        Crossing {
            fraction: 0.,
            ..both[0]
        },
        remaining[0],
    ];
    let repeated = [Leg {
        crossings: &stale,
        ..tail[0]
    }];
    let replay = Track {
        legs: &repeated,
        ..resumed
    };
    let err = sweep(replay, &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!(
        (err.leg, err.crossing, err.problem),
        (Some(3), Some(0), Problem::InvalidLink)
    );
}

#[test]
fn physical_mates_do_not_grant_return_and_no_hidden_layer_switch() {
    let mut scene = link_world(0., Join::Ramp);
    let mut scratch = Scratch::default();
    let straight = [leg(0, [2., 0.])];
    let f = sweep(track([-2., 0.], &straight), &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!(f.problem, Problem::MissingSupport);
    assert_eq!(f.fraction, 0.25);
    let legs = [Leg {
        crossings: &CHAIN,
        ..leg(0, [2., 0.])
    }];
    let t = track([-2., 0.], &legs);
    sweep(t, &DOG, &scene, &mut scratch).unwrap();
    let back = [Leg {
        to: mark(STREET, [-2., 0.]),
        forward: [-1., 0.],
        ..legs[0]
    }];
    let f = sweep(track([2., 0.], &back), &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!(f.problem, Problem::InvalidLink);
    scene.links.pop();
    let f = sweep(t, &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!((f.problem, f.crossing), (Problem::InvalidLink, Some(1)));
    let step = link_world(0.125, Join::Ramp);
    assert_eq!(
        sweep(t, &DOG, &step, &mut scratch).unwrap_err().problem,
        Problem::InconsistentHeight
    );
}

#[test]
fn a_trailing_stance_survives_the_next_publication_without_replaying_a_link() {
    let scene = link_world(0., Join::Ramp);
    let legs = [Leg {
        crossings: &CHAIN,
        ..leg(0, [2., 0.])
    }];
    let ok = sweep(
        track([-2., 0.], &legs),
        &DOG,
        &scene,
        &mut Scratch::default(),
    )
    .unwrap();
    let mut out = [None; 1];
    let root = |s, x| Site::Ground(mark(s, [x, 0.]));
    let mut paw = foot(0, [-0.2, 0.]);
    place(&pose(root(STREET, -1.05), &[paw]), &scene, &mut out).unwrap();
    let original = out[0].unwrap();
    paw.phase = Phase::Hold(original.lock.unwrap());
    paw.on = Footing::Across {
        local: [-0.2, 0.],
        transition: ok.transition(0, 0).unwrap(),
    };
    place(&pose(root(ABOVE, -0.95), &[paw]), &scene, &mut out).unwrap();
    paw.phase = Phase::Hold(out[0].unwrap().lock.unwrap());
    paw.on = Footing::Retained;
    let later = SampleKey {
        sequence: KEY.sequence + 1,
        ..KEY
    };
    let feet = [paw];
    let input = PoseInput {
        key: later,
        ..pose(root(ABOVE, -0.9), &feet)
    };
    let p = place(&input, &scene, &mut out).unwrap();
    assert_eq!(p.stats.point_queries, 1);
    assert_eq!(out[0].unwrap().sole, original.sole);
    let returned = PoseInput {
        root: root(STREET, 1.05),
        ..input
    };
    assert_eq!(
        place(&returned, &scene, &mut out).unwrap_err().problem,
        Problem::InvalidContact
    );
    paw.phase = Phase::Plant;
    assert_eq!(
        place(&pose(root(ABOVE, -0.9), &[paw]), &scene, &mut out)
            .unwrap_err()
            .problem,
        Problem::InvalidContact
    );
}

#[test]
fn same_xz_is_a_pause_never_a_transfer_between_floors() {
    let mut scene = Yard::flat(-0.25);
    scene.patch(ABOVE, [-8., -8.], [8., 8.], |_| 9.);
    scene
        .links
        .push((44, STREET, ABOVE, [0., 0.], Join::Threshold));
    let mut scratch = Scratch::default();
    let pause = [leg(6, [0., 0.])];
    let ok = sweep(track([0., 0.], &pause), &DOG, &scene, &mut scratch).unwrap();
    assert_eq!(ok.plan_m, 0.);
    assert_eq!(ok.end.at.world_y, -0.25);
    assert_eq!(
        sweep(track([0., 0.], &[]), &DOG, &scene, &mut scratch)
            .unwrap()
            .end,
        ok.end
    );
    let jump = [Leg {
        crossings: &CHAIN[..1],
        to: mark(ABOVE, [0., 0.]),
        ..pause[0]
    }];
    assert_eq!(
        sweep(track([0., 0.], &jump), &DOG, &scene, &mut scratch)
            .unwrap_err()
            .problem,
        Problem::InvalidLink
    );
    let broken = [leg(6, [1., 0.]), leg(8, [2., 0.])];
    assert_eq!(
        sweep(track([0., 0.], &broken), &DOG, &scene, &mut scratch)
            .unwrap_err()
            .problem,
        Problem::InvalidSequence
    );
}

#[test]
fn a_rise_between_endpoints_is_not_a_height_chord_or_a_free_seam() {
    let mut scene = Yard::default();
    scene.patch(STREET, [-2., -1.], [0., 1.], |[x, _]| 0.5 + x * 0.25);
    scene.patch(STREET, [0., -1.], [2., 1.], |[x, _]| 0.5 - x * 0.25);
    let legs = [leg(0, [2., 0.])];
    let track = track([-2., 0.], &legs);
    let mut scratch = Scratch::default();
    let checked = sweep(track, &DOG, &scene, &mut scratch).unwrap();
    let sample = PathSample {
        key: KEY,
        index: 0,
        fraction: 0.5,
        side: Side::After,
    };
    assert_eq!(
        on_path(&checked, sample, &scene).unwrap().hit.at.world_y,
        0.5
    );
    for key in [
        SampleKey { animal: 8, ..KEY },
        SampleKey { load: 9, ..KEY },
        SampleKey { sequence: 0, ..KEY },
    ] {
        assert_eq!(
            on_path(&checked, PathSample { key, ..sample }, &scene)
                .unwrap_err()
                .problem,
            Problem::StaleSample
        );
    }
    scene.seam = false;
    assert!(matches!(
        sweep(track, &DOG, &scene, &mut scratch)
            .unwrap_err()
            .problem,
        Problem::BrokenSeam { .. }
    ));
    scene.seam = true;
    scene.patch(STREET, [-0.125, -1.], [0.125, 1.], |_| 2.);
    assert_eq!(
        sweep(track, &DOG, &scene, &mut scratch)
            .unwrap_err()
            .problem,
        Problem::InconsistentHeight
    );
}

#[test]
fn belly_ears_and_active_obstacles_use_animal_dimensions_including_the_sides() {
    let across = rectangle([-0.02, -0.5], [0.02, 0.5]);
    let tip = rectangle([-0.01, 0.115], [0.01, 0.117]);
    let mut world = Yard::flat(0.);
    // The dog's back fits where a resident would not.
    world.volumes.push(solid(8, &across, 0.81, 1.7));
    let legs = [leg(0, [2., 0.])];
    let t = track([-2., 0.], &legs);
    let mut scratch = Scratch::default();
    let ok = sweep(t, &DOG, &world, &mut scratch).unwrap();
    near(ok.report.closest.unwrap().gap_m, 0.01, 1e-12);
    world.volumes.push(solid(31, &tip, 0.48, 0.55));
    let fail = sweep(t, &DOG, &world, &mut scratch).unwrap_err();
    assert!(matches!(
        fail.problem,
        Problem::Blocked {
            solid: 31,
            part: 1,
            ..
        }
    ));
    near(fail.fraction, (2. - 0.01 - 0.470) / 4., 1e-12);
    world.volumes.pop();
    world.volumes.push(solid(12, &across, 0.79, 1.));
    assert!(matches!(
        sweep(t, &DOG, &world, &mut scratch).unwrap_err().problem,
        Problem::Blocked {
            solid: 12,
            part: 2,
            ..
        }
    ));
}

#[test]
fn turning_nose_hits_an_inside_post_but_misses_the_far_box_corner() {
    let outside = rectangle([0.54, -0.56], [0.56, -0.54]);
    let inside = rectangle([0.40, -0.42], [0.42, -0.40]);
    let mut scene = Yard::flat(0.);
    scene.volumes.push(solid(52, &outside, 0.70, 0.75));
    let legs = [leg(2, [0., 0.])];
    let t = Track {
        forward: EAST,
        ..track([0., 0.], &legs)
    };
    let mut scratch = Scratch::default();
    let turned = sweep(t, &DOG, &scene, &mut scratch).unwrap();
    assert_eq!(turned.plan_m, 0.);
    assert!(turned.report.stats.solid_queries > 2);
    scene.volumes.push(solid(53, &inside, 0.70, 0.75));
    let f = sweep(t, &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!(f.fraction, 0.);
    assert!(matches!(
        f.problem,
        Problem::Blocked {
            solid: 53,
            part: 2,
            ..
        }
    ));
}

#[test]
fn current_pose_requires_known_volume_and_non_degenerate_geometry() {
    let mut world = Yard::flat(0.);
    let mut scratch = Scratch::default();
    let t = track([0., 0.], &[]);
    world.known = false;
    let err = sweep(t, &DOG, &world, &mut scratch).unwrap_err();
    assert_eq!((err.leg, err.problem), (None, Problem::UnknownVolume));
    let bad = Body {
        parts: &[],
        scale: 1.,
    };
    assert_eq!(
        sweep(t, &bad, &world, &mut scratch).unwrap_err().problem,
        Problem::InvalidBody
    );
    let face = Triangle {
        support: STREET,
        id: 458,
        vertices: [[0.; 3]; 3],
    };
    assert_eq!(face.plane(), Err(Problem::InvalidTriangle(458)));
    let backwards = Triangle {
        vertices: [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.]],
        ..face
    };
    assert_eq!(backwards.plane(), Err(Problem::InvalidTriangle(458)));
}
