use super::*;

#[test]
fn forward_kinematics_on_both_grades_crossfalls_builds_and_a_rolled_pelvis() {
    for grade in [0.0, 0.05, -0.05, 0.10, -0.10] {
        for (dx, dz) in [(0.0, grade), (grade, 0.0)] {
            let scene = Scene::plane(3.0, dx, dz);
            for (height, hip) in [(1.0, 1.05), (1.0, 0.96), (0.96, 0.96), (0.5, 1.05)] {
                let mut stance = stand(height, hip);
                stance.rotation = DQuat::from_rotation_y(0.48) * DQuat::from_rotation_z(-0.09);
                stance.translation.x = -0.02 * height;
                for yaw in [0.0, PI, 1.525373047] {
                    let mut input = street(1.0, -2.0);
                    input.yaw = yaw;
                    let root = resolve(&input, &scene).unwrap();
                    let turn = DQuat::from_rotation_y(yaw);
                    let feet = plan(&scene, &input, &stance, 0.25).unwrap();
                    for (i, f) in feet.targets.iter().enumerate() {
                        same(f.ground.world, root.world() + turn * f.local);
                        same(turn * f.normal, DVec3::new(-dx, 1.0, -dz).normalize());
                        assert!(f.lock.is_some());
                        close(f.gap, 0.0, 1.0e-8);
                        close(f.max_gap, 0.0, 1.0e-8);
                        for (x, z) in [
                            (0.0, 0.058),
                            (0.0, -0.168),
                            (0.045, -0.018),
                            (-0.045, -0.018),
                        ] {
                            let p = forward(
                                &stance,
                                i,
                                f,
                                feet.drop.nearest(),
                                DVec3::new(x, -0.08, z),
                            );
                            let world = root.world() + turn * p;
                            close(world.y, 3.0 + dx * world.x + dz * world.z, 3.0e-7);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_planted_pair_resists_turning_and_idle_sway_until_each_side_releases() {
    let scene = Scene::plane(2.0, 0.0625, -0.03125);
    let mut stance = stand(0.96, 0.96);
    let mut input = street(-2.0, -1.0);
    let first = plan(&scene, &input, &stance, 0.965179443).unwrap();
    for (f, t) in stance.feet.iter_mut().zip(first.targets) {
        f.previous = t.lock;
    }
    for i in 0..8 {
        // Includes a wrapped visual phase and a final stationary repeat.
        let t = f64::from(i.min(6)) / 6.0;
        input.xz[0] = -2.0 - 0.105 * t;
        input.yaw = 0.39 * t;
        stance.translation.x = 0.022 * t;
        let next = plan(&scene, &input, &stance, (0.965179443 + 0.07 * t).fract()).unwrap();
        let root = resolve(&input, &scene).unwrap();
        for (index, f) in next.targets.iter().enumerate() {
            let before = first.targets[index];
            assert_eq!(before.lock, f.lock);
            same(before.ground.world, f.ground.world);
            let material = DVec3::new(0.0, -0.08, -0.168);
            let start = forward(
                &stand(0.96, 0.96),
                index,
                &before,
                first.drop.nearest(),
                material,
            );
            let end = forward(&stance, index, f, next.drop.nearest(), material);
            let initial = resolve(&street(-2.0, -1.0), &scene).unwrap();
            same(
                initial.world() + start,
                root.world() + DQuat::from_rotation_y(input.yaw) * end,
            );
        }
    }
    stance.feet[0].load = Load::Swing { clearance: 0.03 };
    let release = plan(&scene, &input, &stance, 0.08).unwrap();
    assert!(release.targets[0].lock.is_none());
    assert_eq!(release.targets[1].lock, first.targets[1].lock);
    assert!(release.targets[0].gap >= 0.03 - 1.0e-10);
    stance.feet[0].load = Load::Plant { id: 3, pitch: 0.0 };
    let fresh = plan(&scene, &input, &stance, 0.25).unwrap();
    assert_ne!(fresh.targets[0].lock, first.targets[0].lock);
    assert_eq!(fresh.targets[1].lock, first.targets[1].lock);
}

#[test]
fn release_preserves_swing_height_and_only_lifts_a_penetrating_shoe() {
    let scene = Scene::flat(2.5);
    let mut stance = stand(1.0, 0.96);
    for foot in &mut stance.feet {
        foot.load = Load::Swing { clearance: 0.015 };
    }
    stance.feet[0].ankle.y += 0.11;
    stance.feet[1].ankle.y -= 0.027;
    let feet = plan(&scene, &street(0.0, 0.0), &stance, 0.369).unwrap();
    for (i, expected) in [0.11, 0.015].into_iter().enumerate() {
        let target = &feet.targets[i];
        assert!(target.lock.is_none());
        close(target.gap, expected, 1.0e-12);
        let point = forward(&stance, i, target, feet.drop.nearest(), DVec3::NEG_Y * 0.08);
        close(point.y, expected - 0.91, 1.0e-7);
    }
}

#[test]
fn a_skipped_stride_requires_a_new_plant_instead_of_sliding_an_unreachable_lock() {
    let scene = Scene::flat(0.0);
    let mut stance = stand(1.0, 1.0);
    let first = plan(&scene, &street(0.0, 0.0), &stance, 0.2).unwrap();
    stance.feet[0].previous = first.targets[0].lock;
    let later = street(0.0, -0.84);
    let fault = plan(&scene, &later, &stance, 0.7628).unwrap_err();
    let Fault::OutOfReach {
        across_m,
        maximum_m,
    } = fault.reason
    else {
        panic!("{fault:?}");
    };
    close(across_m, 0.84, 1.0e-12);
    close(maximum_m, 0.81, 1.0e-12);
    assert_eq!(fault.part, Part::Left);
    stance.feet[0].load = Load::Plant { id: 8, pitch: 0.0 };
    let new = plan(&scene, &later, &stance, 0.7628).unwrap();
    close(new.targets[0].ground.world.z, -0.84, 1.0e-12);
}

#[test]
fn locked_knee_cannot_borrow_the_other_knees_reach_or_change_at_hand_time() {
    let scene = Scene::plane(3.0, 0.10, 0.0);
    let input = street(0.0, 0.0);
    let mut stance = stand(1.0, 1.05);
    stance.feet[0].leg.min_reach = stance.feet[0].leg.max_reach;
    let feet = plan(&scene, &input, &stance, 0.35).unwrap();
    let d = feet.drop.nearest();
    assert!(d > 0.009);
    assert!(feet.rotations(d).is_some());
    assert!(feet.rotations(0.0).is_none());
    assert_eq!(feet.drop.min, feet.drop.max);
    assert!(feet.targets[0].rotations(0.0).is_none());
    assert!(feet.targets[0].rotations(d + 0.001).is_none());
    let corrected = feet.targets[0].rotations(d).unwrap();
    same(corrected.shin * DVec3::NEG_Y, DVec3::NEG_Y);
    let point = forward(&stance, 0, &feet.targets[0], d, DVec3::NEG_Y * 0.08);
    same(point, feet.targets[0].local);
    stance.feet[1].leg.min_reach = stance.feet[1].leg.max_reach;
    let err = plan(&scene, &input, &stance, 0.37).unwrap_err();
    let Fault::IncompatibleLegs { left, right } = err.reason else {
        panic!("{err:?}");
    };
    assert!(left.min > right.max);
    assert!(left.intersection(right).is_none());
}

#[test]
fn invalid_scales_measurements_phase_and_stale_locks_are_explicit() {
    let mut scene = Scene::flat(0.0);
    let input = street(0.0, 0.0);
    let base = stand(1.0, 1.05);
    let invalid = |stance: &Stance<Support>, phase| {
        assert_eq!(
            plan(&scene, &input, stance, phase).unwrap_err().reason,
            Fault::InvalidInput
        );
    };
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut stance = base;
        stance.scale.z = bad;
        invalid(&stance, 0.0);
    }
    invalid(&base, f64::NAN);
    let mut bad = base;
    bad.feet[0].leg.lower = -0.39;
    invalid(&bad, 0.0);
    bad = base;
    bad.feet[1].load = Load::Swing { clearance: -0.01 };
    invalid(&bad, 0.0);
    bad = base;
    bad.feet[0].ankle.z = f64::NAN;
    invalid(&bad, 0.0);
    bad = base;
    bad.feet[0].rotation = DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0);
    invalid(&bad, 0.0);
    let first = plan(&scene, &input, &base, 0.0).unwrap();
    bad = base;
    bad.feet[0].previous = first.targets[1].lock;
    bad.feet[0].load = base.feet[1].load;
    assert_eq!(
        plan(&scene, &input, &bad, 0.0).unwrap_err().reason,
        Fault::StaleLock
    );
    scene.revision += 1;
    bad = base;
    bad.feet[0].previous = first.targets[0].lock;
    assert_eq!(
        plan(&scene, &input, &bad, 0.0).unwrap_err().reason,
        Fault::StaleLock
    );
    let cold = plan(&scene, &input, &base, 0.0).unwrap();
    same(cold.targets[0].ground.world, first.targets[0].ground.world);
    assert_ne!(cold.targets[0].lock, first.targets[0].lock);
}

/// Reconstruct the existing ordinary gait, including the rest splay. The shin
/// first rotates boot AND ankle. Using the old Z again at the thigh gives an
/// incorrect phase table even on a flat street.
pub(super) fn ordinary(phase: f64, stature: f64, width: f64) -> Stance<Support> {
    let mut stance = stand(stature, width);
    for (i, f) in stance.feet.iter_mut().enumerate() {
        let sign = if i == 0 { -1.0 } else { 1.0 };
        let thigh = DQuat::from_rotation_z(sign * 0.025)
            * DQuat::from_rotation_x(-sign * 0.47 * (phase * TAU).sin());
        let cycle = phase * TAU + if i == 0 { 0.0 } else { PI };
        let shin = DQuat::from_rotation_x(-0.62 * (cycle + 0.6).cos().max(0.0));
        f.leg.thigh = thigh;
        f.rotation = thigh * shin;
        f.ankle = f.leg.hip + thigh * (DVec3::NEG_Y * 0.42 + shin * (DVec3::NEG_Y * 0.39));
    }
    stance
}

#[test]
fn clemence_phase_quarter_separates_old_heel_gap_from_pitch_of_the_street() {
    let mut stance = ordinary(0.25, 1.0, 1.05);
    stance.feet[0].load = Load::Plant { id: 1, pitch: 0.38 };
    stance.feet[1].load = Load::Swing { clearance: 0.0 };
    let heel = DVec3::new(0.0, -0.08, 0.058);
    let toe = DVec3::new(0.0, -0.08, -0.168);
    let left = stance.feet[0];
    let right = stance.feet[1];
    let original_heel = stance.scale * (left.ankle + left.rotation * heel);
    let original_toe = stance.scale * (right.ankle + right.rotation * toe);
    close(0.91 + left.ankle.y, 0.16806, 0.00001);
    close(0.91 + right.ankle.y, 0.24970, 0.00001);
    close(0.91 + original_heel.y, 0.070492982, 1.0e-9);
    close(0.91 + original_toe.y, 0.072338380, 1.0e-9);
    for (slope, gap, toe_gap, required) in [
        (0.0, 0.070492982, 0.072338380, 0.076796286),
        (0.1, 0.033600409, 0.116361977, 0.032685905),
        (-0.1, 0.107385554, 0.028314782, 0.121993704),
    ] {
        let scene = Scene::plane(0.0, 0.0, -slope);
        let feet = plan(&scene, &street(0.0, 0.0), &stance, 0.25).unwrap();
        let [plant, swing] = feet.targets;
        close(plant.flat_gap, 0.070492982, 1.0e-9);
        close(plant.terrain_delta, slope * original_heel.z, 2.0e-9);
        close(plant.flat_gap + plant.terrain_delta, gap, 2.0e-9);
        close(
            0.91 + original_toe.y + slope * original_toe.z,
            toe_gap,
            2.0e-9,
        );
        close(plant.gap, 0.0, 1.0e-10);
        assert!(plant.lock.is_some() && swing.lock.is_none());
        let d = feet.drop.nearest();
        close(d, required, 1.0e-8);
        same(forward(&stance, 0, &plant, d, heel), plant.local);
        same(forward(&stance, 1, &swing, d, toe), original_toe);
    }
}

#[test]
fn heel_to_flat_to_toe_matches_independent_vertical_reach_bounds() {
    // Measured example, not a second walk clock. The contact schedule and
    // step length here are fixture inputs. The other leg remains in swing.
    let stride = 0.5 / 0.67;
    let ease = |x: f64| {
        let u = x.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    for (width, slope, max_mm) in [
        (1.05, 0.0, 23.895512),
        (1.05, 0.05, 27.882750),
        (1.05, -0.05, 38.846941),
        (1.05, 0.1, 51.647250),
        (1.05, -0.1, 54.127542),
        (0.96, 0.0, 33.078048),
        (0.96, 0.05, 49.356588),
        (0.96, -0.05, 48.195232),
        (0.96, 0.1, 73.495403),
        (0.96, -0.1, 63.590958),
    ] {
        let scene = Scene::plane(0.0, 0.0, -slope);
        let mut stance = stand(1.0, width);
        let back = width * (width * slope).atan().cos();
        stance.feet[0].ankle.z = (-stride * 0.4 + back * 0.058) / width - 0.058;
        stance.feet[1].ankle.y += 0.12;
        stance.feet[1].load = Load::Swing { clearance: 0.02 };
        let mut maximum = f64::NEG_INFINITY;
        for i in 0..=120 {
            let u = f64::from(i) / 120.0;
            let input = street(0.0, -stride * u);
            let pitch = 0.38 * ease(1.0 - u / 0.27) - 0.57 * ease((u - 0.60) / 0.40);
            stance.feet[0].load = Load::Plant { id: 11, pitch };
            let feet = plan(&scene, &input, &stance, 0.25 + 0.5 * u).unwrap();
            let contact = feet.targets[0];
            stance.feet[0].previous = contact.lock;
            let z = if pitch > 0.0 {
                0.058
            } else if pitch < 0.0 {
                -0.168
            } else {
                0.0
            };
            close(contact.ground.world.z, -stride * 0.4 + z * back, 1.0e-9);
            close(contact.gap, 0.0, 1.0e-9);
            maximum = maximum.max(feet.drop.min);
            let sole = forward(
                &stance,
                0,
                &contact,
                feet.drop.nearest(),
                DVec3::new(0.0, -0.08, z),
            );
            same(sole, contact.local);
        }
        close(1000.0 * maximum, max_mm, 0.0001);
    }
}

#[test]
fn a_planned_landing_preserves_the_original_gap_and_can_be_rebound_after_a_cold_load() {
    let scene = Scene::flat(2.0);
    let mut input = street(1.0, 1.0);
    input.yaw = 0.67;
    let yaw = DQuat::from_rotation_y(input.yaw);
    let mut stance = ordinary(0.25, 1.0, 1.05);
    stance.feet[0].load = Load::Plant { id: 1, pitch: 0.38 };
    stance.feet[1].load = Load::Swing { clearance: 0.0 };
    let heel = DVec3::new(0.0, -0.08, 0.058);
    let f = stance.feet[0];
    let x = (stance.scale * (f.ankle + f.rotation * heel)).x;
    let z = -0.4 * 0.5 / 0.67 + 1.05 * 0.058;
    stance.feet[0].plant_xz = Some([x, z]);
    let first = plan(&scene, &input, &stance, 0.25).unwrap();
    let left = first.targets[0];
    close(left.flat_gap, 0.070492982, 1.0e-9);
    close(first.drop.nearest(), 0.024159383, 1.0e-8);
    let expected = DVec3::new(1.0, 2.0, 1.0) + yaw * DVec3::new(x, 0.0, z);
    same(left.ground.world, expected);
    assert!(DVec2::from_array(left.original_xz).distance(xz(expected)) > 0.13);

    let step = yaw * (DVec3::NEG_Z * 0.105);
    input.xz = [1.0 + step.x, 1.0 + step.z];
    stance.feet[0].previous = left.lock;
    // The old proposal would now slide 105 mm. A live plant ignores it.
    let warm = plan(&scene, &input, &stance, 0.32035).unwrap();
    same(warm.targets[0].ground.world, expected);
    // Cold restore requires a known target, not a guessed previous stride.
    stance.feet[0].previous = None;
    stance.feet[0].plant_xz = Some([x, z + 0.105]);
    let cold = plan(&scene, &input, &stance, 0.32035).unwrap();
    same(cold.targets[0].ground.world, expected);
    same(cold.targets[0].local, warm.targets[0].local);
    close(cold.drop.nearest(), warm.drop.nearest(), 1.0e-10);
}
