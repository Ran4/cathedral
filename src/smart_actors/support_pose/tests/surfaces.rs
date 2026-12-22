use super::*;

#[test]
fn sample_after_last_xz_change_keeps_sim_point_and_body_bearing_distinct() {
    let scene = Scene::plane(3.0, 0.04, -0.02);
    let mut input = street(5.0, -2.0);
    input.sim = DVec3::new(4.895, 4.1458, -2.0);
    input.bearing = Some(Bearing {
        support: ROAD,
        world_y: 3.26112,
    });
    let root = resolve(&input, &scene).unwrap();
    let floor = root.floor().unwrap();
    assert_eq!(root.input().sim, input.sim);
    assert_eq!(root.input().bearing, input.bearing);
    assert_eq!(floor.support, ROAD);
    assert_eq!(xz(root.world()).to_array(), input.xz);
    close(floor.world.y, 3.24, 2.0e-7);
    close(root.world().y, 4.15, 2.0e-7);
    close(root.bearing_above_point().unwrap(), 0.02112, 2.0e-7);
    same(floor.normal, DVec3::new(-0.04, 1.0, 0.02).normalize());
    assert_eq!(scene.points.get(), 1);
}

#[test]
fn named_deck_over_an_underpass_never_uses_nearest_height_or_body_top() {
    let mut scene = Scene::flat(2.0);
    scene.rect(UPPER, [-8.0; 2], [8.0; 2], |_, _| 6.25);
    for (support, height, other) in [(ROAD, 2.0, UPPER), (UPPER, 6.25, ROAD)] {
        let mut input = street(0.0, 0.0);
        input.sim.y = if support == UPPER { 2.91 } else { 7.16 };
        input.binding = Binding::Street {
            support,
            crossing: None,
        };
        let mut stance = stand(1.0, 1.0);
        for f in &mut stance.feet {
            f.support = support;
        }
        let root = resolve(&input, &scene).unwrap();
        close(root.world().y, height + 0.91, 1.0e-12);
        let feet = plan(&scene, &input, &stance, 0.0).unwrap();
        for f in feet.targets {
            assert_eq!(f.ground.support, support);
            close(f.ground.world.y, height, 1.0e-12);
        }
        stance.feet[1].support = other;
        let err = plan(&scene, &input, &stance, 0.0).unwrap_err();
        assert_eq!(err.part, Part::Right);
        assert_eq!(err.reason, Fault::WrongSupport);
        assert_eq!(err.support, Some(other));
    }
}

#[test]
fn unknown_surface_invalid_input_and_a_different_revision_have_separate_errors() {
    let mut scene = Scene::flat(3.0);
    let input = street(1.0, 0.0);
    let root = resolve(&input, &scene).unwrap();
    let mut invalid = input;
    invalid.sim.y = f64::NAN;
    assert_eq!(
        resolve(&invalid, &scene).unwrap_err().reason,
        Fault::InvalidInput
    );
    invalid = input;
    invalid.xz[1] = f64::INFINITY;
    assert_eq!(
        resolve(&invalid, &scene).unwrap_err().reason,
        Fault::InvalidInput
    );
    for absent in [
        street(8.00001, 0.0),
        RootInput {
            binding: Binding::Street {
                support: UPPER,
                crossing: None,
            },
            ..input
        },
    ] {
        let err = resolve(&absent, &scene).unwrap_err();
        assert_eq!(err.part, Part::Root);
        assert_eq!(err.reason, Fault::MissingSurface);
        assert_eq!(err.xz, absent.xz);
    }
    let pose = PoseInput {
        root: &root,
        phase: 0.0,
        stance: None,
    };
    assert_eq!(
        place(&pose, &scene).unwrap_err().reason,
        Fault::InvalidInput
    );
    scene.revision += 1;
    assert_eq!(
        place(&pose, &scene).unwrap_err().reason,
        Fault::WrongRevision
    );
    scene.faces[1].corners.swap(1, 2);
    assert_eq!(
        resolve(&input, &scene).unwrap_err().reason,
        Fault::BadTriangle(1)
    );
}

#[test]
fn internal_seam_uses_both_triangles_once_and_keeps_a_continuous_plane() {
    let scene = Scene::plane(3.0, 0.0625, -0.03125);
    let input = street(0.0, 0.0);
    let stance = stand(1.0, 1.0);
    let root = resolve(&input, &scene).unwrap();
    assert_eq!(root.floor().unwrap().triangle, 0);
    let feet = plan(&scene, &input, &stance, 0.42).unwrap();
    assert!(scene.visits.get() >= 1);
    assert_eq!(scene.candidates.get(), scene.visits.get() * 2);
    for target in feet.targets {
        close(target.gap, 0.0, 1.0e-10);
        close(target.max_gap, 0.0, 1.0e-10);
    }
}

#[test]
fn a_hole_between_good_corners_cannot_be_filled_from_an_overlapping_deck() {
    let mut scene = Scene::default();
    let (a, b, c, d) = (-0.082, -0.070, -0.125, -0.108);
    for (lo, hi) in [
        ([-1.0, -1.0], [a, 1.0]),
        ([b, -1.0], [1.0, 1.0]),
        ([a, -1.0], [b, c]),
        ([a, d], [b, 1.0]),
    ] {
        scene.rect(ROAD, lo, hi, |_, _| 3.0);
    }
    scene.rect(UPPER, [-1.0; 2], [1.0; 2], |_, _| 7.0);
    for x in [-0.138, -0.048] {
        for z in [-0.168, 0.058] {
            assert!(scene.point_on(ROAD, [x, z]).is_some());
        }
    }
    assert!(scene.point_on(ROAD, [-0.093, 0.0]).is_some());
    let err = plan(&scene, &street(0.0, 0.0), &stand(1.0, 1.0), 0.0).unwrap_err();
    assert_eq!(err.part, Part::Left);
    let Fault::Uncovered { area_m2 } = err.reason else {
        panic!("{err:?}");
    };
    close(area_m2, (b - a) * (d - c), 3.0e-10);
    let centre = resolve(&street(-0.075, -0.11), &scene).unwrap_err();
    assert_eq!(centre.reason, Fault::MissingSurface);
}

#[test]
fn an_outer_edge_cannot_slide_the_foot_onto_the_last_valid_xz() {
    let scene = Scene::flat(0.0);
    let stance = stand(1.0, 1.0);
    let input = street(-7.88, 2.0);
    let fault = plan(&scene, &input, &stance, 0.0).unwrap_err();
    assert_eq!(fault.part, Part::Left);
    assert!(matches!(fault.reason, Fault::Uncovered { .. }));
    close(fault.xz[0], -7.973, 1.0e-12);
    let beyond = plan(&scene, &street(-7.95, 2.0), &stance, 0.0).unwrap_err();
    assert_eq!(beyond.reason, Fault::MissingSurface);
}

#[test]
fn a_ridge_entirely_between_heel_and_toe_is_a_real_contact() {
    let mut scene = Scene::default();
    for (a, b, ha, hb) in [
        (-1.0, -0.125, 0.0, 0.0),
        (-0.125, -0.09375, 0.0, 0.015625),
        (-0.09375, -0.0625, 0.015625, 0.0),
        (-0.0625, 1.0, 0.0, 0.0),
    ] {
        scene.rect(ROAD, [-1.0, a], [1.0, b], |_, z| {
            ha + (hb - ha) * (z - a) / (b - a)
        });
    }
    let stance = stand(1.0, 1.0);
    let feet = plan(&scene, &street(0.0, 0.0), &stance, 0.0).unwrap();
    for (i, f) in feet.targets.iter().enumerate() {
        close(f.gap, 0.015625, 1.0e-12);
        close(f.min_gap, 0.0, 1.0e-12);
        close(f.limiting.world.z, -0.09375, 1.0e-12);
        close(f.limiting.world.y, 0.015625, 1.0e-12);
        let point = forward(
            &stance,
            i,
            f,
            feet.drop.nearest(),
            DVec3::new(0.0, -0.08, -0.09375),
        );
        close(point.y + 0.91, 0.015625, 1.0e-7);
    }
}

#[test]
fn crowd_cost_counts_root_and_near_foot_lookups_separately() {
    let scene = Scene::flat(3.0);
    let stance = stand(1.0, 0.96);
    for i in 0..514 {
        let input = street(2.0 + f64::from(i) * 0.001, -2.0);
        let root = resolve(&input, &scene).unwrap();
        // Existing 64 close + half of 90 ordinary middle-distance bodies.
        if i < 64 + 45 {
            let pose = PoseInput {
                root: &root,
                phase: 0.75,
                stance: Some(&stance),
            };
            assert!(place(&pose, &scene).unwrap().feet.is_some());
        }
    }
    assert_eq!(scene.points.get(), 514 + 2 * 109);
    assert_eq!(scene.visits.get(), 0);
    assert_eq!(scene.candidates.get(), 0);
    println!(
        "T5B sizes (u32 ids) root={} lock={} pose={}",
        std::mem::size_of::<RootPose<u32, u32>>(),
        std::mem::size_of::<FootLock<u32>>(),
        std::mem::size_of::<DisplayPose<u32>>()
    );
}

#[test]
fn duplicate_coverage_on_a_seam_is_not_a_second_layer() {
    let mut scene = Scene::flat(2.0);
    scene.rect(ROAD, [-8.0; 2], [8.0; 2], |_, _| 2.0);
    let err = plan(&scene, &street(0.0, 0.0), &stand(1.0, 1.0), 0.0).unwrap_err();
    let Fault::Overlap { area_m2 } = err.reason else {
        panic!("{err:?}");
    };
    close(area_m2, 0.09 * 0.226, 1.0e-10);
}
