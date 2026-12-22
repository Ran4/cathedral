use super::*;

/// A tangent patch at the measured XZ, not a reconstruction of the baked
/// street. The independent ordinates below are N, raw A and raw B in metres.
fn patch(x: f64, z: f64, y: f64, dx: f64, dz: f64) -> Scene {
    let mut scene = Scene::default();
    let (a, b) = (x.floor(), z.floor());
    scene.rect(ROAD, [a - 3.0, b - 3.0], [a + 4.0, b + 4.0], |u, v| {
        y + dx * (u - x) + dz * (v - z)
    });
    scene
}

#[test]
fn bertran_rasp_keeps_the_loaded_right_shoe_across_the_wrapped_display_phase() {
    // Measured point and one extrapolated 20 Hz sample along the same leg.
    let x = -249.836716169;
    let z = -90.965176665;
    let yaw = 1.525373047;
    let step = DQuat::from_rotation_y(yaw) * (DVec3::NEG_Z * 0.105);
    let visual = |p: f64| f64::from(p as f32);
    let phase =
        |distance: f64| f64::from((((73.886575892 + distance * 0.67) as f32) / 0.96_f32).fract());
    close(phase(0.0), 0.965179443, 1.0e-9);
    close(phase(0.105), 0.038467407, 1.0e-9);
    let walk = |d| {
        let mut pose = strides::ordinary(phase(d), 0.96, 0.96);
        pose.feet[0].load = Load::Swing { clearance: 0.0 };
        pose
    };
    let before = walk(0.0);
    let next = walk(0.105);
    // Previous unlocked gait, tracking the same material point through the
    // old chain. This displacement is not attributed to the slope.
    for (offset, expected) in [(0.058, 0.070543540), (-0.168, 0.070781222)] {
        let raw = |stance: &Stance<Support>| {
            let f = stance.feet[1];
            let local = f.ankle + f.rotation * DVec3::new(0.0, -0.08, offset);
            DQuat::from_rotation_y(yaw) * (stance.scale * local)
        };
        close(
            xz(step + raw(&next) - raw(&before)).length(),
            expected,
            1.0e-8,
        );
    }
    for (y, dx, dz, change) in [
        (0.0, 0.0, 0.0, 0.0),
        (3.739571165, 0.064894301, 0.003160187, -0.006818394),
        (5.587659653, 0.105879333, 0.003564333, -0.011117622),
    ] {
        let scene = patch(x, z, y, dx, dz);
        let mut input = street(visual(x), visual(z));
        input.yaw = yaw;
        input.sim = DVec3::new(x, 0.91, z);
        let start = resolve(&input, &scene).unwrap();
        close(start.world().y, y + 0.91, 2.0e-6);
        let first = plan(&scene, &input, &before, phase(0.0)).unwrap();
        let mut second_pose = next;
        second_pose.feet[1].previous = first.targets[1].lock;
        input.xz = [visual(x + step.x), visual(z + step.z)];
        let end = resolve(&input, &scene).unwrap();
        close(end.world().y - start.world().y, change, 1.0e-5);
        let second = plan(&scene, &input, &second_pose, phase(0.105)).unwrap();
        same(
            first.targets[1].ground.world,
            second.targets[1].ground.world,
        );
        assert!(second.targets[0].lock.is_none());
        let target = &second.targets[1];
        let sole = forward(
            &second_pose,
            1,
            target,
            second.drop.nearest(),
            DVec3::NEG_Y * 0.08,
        );
        same(
            end.world() + DQuat::from_rotation_y(yaw) * sole,
            target.ground.world,
        );
    }
}

#[test]
fn tam_rud_cartway_28_to_31_both_headings_and_displaced_positions() {
    // Station, then raw H and gradient at the same station. Tam's ordinary
    // 482 -> 31 -> 30 -> 29 -> 445 and the full cartway are different legs.
    let stations = [
        ([-353.375, -94.625], [0.8, 0.0, 0.0], [0.8, 0.0, 0.0]),
        (
            [-335.875, -93.625],
            [0.811986256, 0.008717277, 0.000032059],
            [0.819243196, 0.013995052, 0.000068078],
        ),
        (
            [-290.375, -91.125],
            [2.799990200, 0.000078399, 0.000000033],
            [4.049983844, 0.000129245, 0.000000041],
        ),
        ([-213.375, -87.625], [5.3, 0.0, 0.0], [8.1, 0.0, 0.0]),
        (
            [-213.375, -63.125],
            [5.501366556, 0.009754865, 0.024702171],
            [8.280973373, 0.011225249, 0.022426388],
        ),
        (
            [-335.875, -10.125],
            [1.458843585, 0.031651322, 0.017870463],
            [2.769028741, 0.061069424, 0.049744725],
        ),
    ];
    for (i, j) in [(0, 1), (1, 2), (2, 3), (4, 3), (1, 5)] {
        for (start, end) in [(i, j), (j, i)] {
            let ([x, z], a, b) = stations[start];
            let t = (DVec2::from_array(stations[end].0) - DVec2::new(x, z)).normalize();
            let right = DVec2::new(-t.y, t.x);
            for [y, dx, dz] in [[0.0; 3], a, b] {
                let scene = patch(x, z, y, dx, dz);
                for side in [0.0, 1.35022658] {
                    let p = DVec2::new(x, z) + right * side;
                    let mut input = street(p.x, p.y);
                    input.sim = DVec3::new(x, y + 0.91, z);
                    input.yaw = (-t.x).atan2(-t.y);
                    let root = resolve(&input, &scene).unwrap();
                    close(
                        root.world().y,
                        y + 0.91 + (dx * right.x + dz * right.y) * side,
                        6.0e-7,
                    );
                    let feet = plan(&scene, &input, &stand(1.0, 0.96), 0.0).unwrap();
                    let left = xz(feet.targets[0].ground.world);
                    let right_foot = xz(feet.targets[1].ground.world);
                    close((right_foot - left).dot(right), 2.0 * 0.093 * 0.96, 1.0e-10);
                }
            }
        }
    }
}

#[test]
fn omb_f0082_turn_keeps_body_yaw_and_root_eye_anchor_in_both_directions() {
    let n1041 = DVec2::new(-322.875, -98.375);
    let n1040 = DVec2::new(-323.375, -98.625);
    let via = DVec2::new(-323.375, -98.375);
    let scene = patch(via.x, via.y, 1.242579848, 0.054667465, 0.002568133);
    for (p, q) in [(n1041, n1040), (n1041, via), (via, n1040)] {
        for (a, b) in [(p, q), (q, p)] {
            let t = (b - a).normalize();
            let mut input = street(a.x, a.y);
            input.yaw = (-t.x).atan2(-t.y);
            let root = resolve(&input, &scene).unwrap();
            let facing = DQuat::from_rotation_y(root.input().yaw) * DVec3::NEG_Z;
            same(facing, DVec3::new(t.x, 0.0, t.y));
            let eyes = root.world() + DVec3::Y * 0.60;
            let stance = stand(1.0, 1.05);
            let pose = PoseInput {
                root: &root,
                phase: 0.50,
                stance: Some(&stance),
            };
            let display = place(&pose, &scene).unwrap();
            same(display.world + DVec3::Y * 0.60, eyes);
            assert_eq!(root.input().yaw, input.yaw);
            assert_eq!(xz(root.world()), a);
        }
    }
}

#[test]
fn clemence_1609_door_uses_the_prepared_world_pose_on_both_passes() {
    // At 0.38 m from the wall the passage is 19/24 of the way up to the
    // stone. On N the two ends of the same shoe differ by 95 mm here.
    let scene = Scene::default();
    for (street_y, stone_y, body_y) in [
        (0.0, 0.095, 0.075208333),
        (11.773242659, 11.861593354, 11.843186959),
        (12.183541350, 12.271851851, 12.253453830),
    ] {
        for sign in [-1.0, 1.0] {
            let mut input = street(90.028664800, 257.977682645);
            input.sim = DVec3::new(90.375, street_y + 0.91, 257.875);
            input.yaw = (-sign * 11.643078864_f64).atan2(sign * 2.540308116);
            let world_y = 0.91 + street_y + (stone_y - street_y) * 19.0 / 24.0;
            input.binding = Binding::Anchored {
                owner: Owner::Door,
                support: ROAD,
                world_y,
            };
            let root = resolve(&input, &scene).unwrap();
            let display = place(
                &PoseInput {
                    root: &root,
                    phase: 0.25,
                    stance: None,
                },
                &scene,
            )
            .unwrap();
            close(display.world.y, body_y + 0.91, 2.0e-9);
            assert!(display.feet.is_none());
            assert_eq!(root.input().binding, input.binding);
        }
    }
    assert_eq!(scene.points.get(), 0);
}

#[test]
fn cobb_walk_wood_tip_then_seated_work_then_new_walk_contact() {
    // Last segment from 6468 into the workshop. The seat faces -96 degrees,
    // a separate owner from this incoming heading and from the stool legs.
    let x = -299.875;
    let z = -227.625;
    let mut walking = street(x, z);
    walking.yaw = (-0.16666667_f64).atan2(-0.66666667);
    let mut stance = stand(1.0, 0.96);
    stance.translation.x = 0.069;
    stance.rotation = DQuat::from_rotation_y(0.48) * DQuat::from_rotation_z(-0.15);
    stance.feet[0].load = Load::Swing { clearance: 0.03 };
    let peg = &mut stance.feet[1];
    peg.sole = Sole::Tip;
    peg.leg = Leg::new(peg.leg.hip, DQuat::IDENTITY, 0.42, 0.47);
    // Right contact at p=0.27 of the 0.84 m peg stride.
    let sole = DVec3::new(0.145, -0.91, 0.05);
    peg.ankle = (stance.rotation.conjugate() * (sole - stance.translation)) / stance.scale;
    for (y, dx, dz) in [
        (0.0, 0.0, 0.0),
        (1.990936151, 0.017188658, -0.001261739),
        (2.848201505, 0.026793829, 0.005442599),
    ] {
        let scene = patch(x, z, y, dx, dz);
        let feet = plan(&scene, &walking, &stance, 0.77).unwrap();
        let wood = feet.targets[1];
        close(wood.ground.world.x, -300.027797444, 1.0e-8);
        close(wood.ground.world.z, -227.638339459, 1.0e-8);
        close(wood.gap, 0.0, 1.0e-10);
        assert!(wood.lock.is_some());
        same(
            forward(&stance, 1, &wood, feet.drop.nearest(), DVec3::ZERO),
            wood.local,
        );

        let count = scene.points.get();
        let mut seated = walking;
        seated.yaw = (-96.0_f64).to_radians();
        // Contrasting fixture datum makes a stray street lift observable.
        let prepared = y + 0.91 + 0.006;
        seated.binding = Binding::Anchored {
            owner: Owner::Seat,
            support: ROAD,
            world_y: prepared,
        };
        let root = resolve(&seated, &scene).unwrap();
        let work = place(
            &PoseInput {
                root: &root,
                phase: 0.77,
                stance: Some(&stance),
            },
            &scene,
        )
        .unwrap();
        assert_eq!(work.world, DVec3::new(x, prepared, z));
        assert!(work.feet.is_none());
        assert_eq!(scene.points.get(), count);
        let mut rising = stance;
        rising.feet[1].load = Load::Plant { id: 21, pitch: 0.0 };
        let back = plan(&scene, &walking, &rising, 0.77).unwrap();
        assert_ne!(back.targets[1].lock, wood.lock);
        same(back.targets[1].ground.world, wood.ground.world);
    }
}

#[test]
fn all_eight_lanthorn_464_displacements_are_sampled_outside_the_old_goal_wall() {
    let places = [
        (-47.82_f32, -5.57_f32),
        (-46.94, -3.58),
        (-45.49, -3.55),
        (-45.38, -5.59),
        (-46.21, -3.10),
        (-46.21, -5.59),
        (-45.38, -4.375),
        (-47.015, -5.59),
    ];
    for y in [0.0, 16.4, 19.4] {
        let mut scene = Scene::default();
        scene.rect(ROAD, [-49.0, -6.0], [-45.0, -2.5], |_, _| y);
        let goal = street(-44.375, -6.625);
        assert_eq!(
            resolve(&goal, &scene).unwrap_err().reason,
            Fault::MissingSurface
        );
        for (x, z) in places {
            let input = RootInput {
                xz: [f64::from(x), f64::from(z)],
                ..goal
            };
            let root = resolve(&input, &scene).unwrap();
            assert_eq!(root.input().sim, goal.sim);
            assert_eq!(xz(root.world()).to_array(), input.xz);
            close(root.world().y, y + 0.91, 1.0e-6);
            let feet = plan(&scene, &input, &stand(1.0, 1.05), 0.0).unwrap();
            for f in feet.targets {
                close(f.gap, 0.0, 1.0e-10);
            }
        }
    }
}

#[test]
fn wall_stocks_wheel_and_free_motion_bypass_even_an_empty_map() {
    let scene = Scene::default();
    let mut input = street(-420.0, 1.55);
    for binding in [
        Binding::Anchored {
            owner: Owner::Wall,
            support: ROAD,
            world_y: 8.1,
        },
        Binding::Anchored {
            owner: Owner::Stocks,
            support: ROAD,
            world_y: 3.7,
        },
        Binding::Anchored {
            owner: Owner::Treadwheel,
            support: UPPER,
            world_y: 12.0,
        },
        Binding::Free { world_y: -0.8 },
    ] {
        input.binding = binding;
        let root = resolve(&input, &scene).unwrap();
        let result = place(
            &PoseInput {
                root: &root,
                phase: 0.13,
                stance: None,
            },
            &scene,
        )
        .unwrap();
        let y = match binding {
            Binding::Anchored { world_y, .. } | Binding::Free { world_y } => world_y,
            Binding::Street { .. } => unreachable!(),
        };
        assert_eq!(result.world, DVec3::new(-420.0, y, 1.55));
        assert!(root.floor().is_none());
        assert!(result.feet.is_none());
        assert!(root.bearing_above_point().is_none());
    }
    assert_eq!(scene.points.get(), 0);
    assert_eq!(scene.visits.get(), 0);
}

#[test]
fn gile_tarn_cane_tip_and_grip_have_their_own_reference_before_the_leg_write() {
    // M2 owns the cane. Use the same point query at its actual XZ, outside
    // the two legs. The existing right-hand eligibility check stays upstream.
    let scene = Scene::plane(3.0, 0.0, -0.10);
    let mut input = street(0.0, 0.0);
    let mut stance = stand(1.0, 0.96);
    let tip = surface::sample(ROAD, DVec2::new(0.38, -0.3992), &scene).unwrap();
    let mut old_tip = None;
    for phase in [0.0, 0.27, 0.54] {
        input.xz[1] = -phase * 0.96;
        let root = resolve(&input, &scene).unwrap();
        let local = tip.world - root.world();
        close(local.z, 0.96 * (phase - 0.27) - 0.14, 1.0e-12);
        close(-0.91 - local.y, 0.1 * local.z, 2.0e-8);
        let shaft = DVec3::new(-0.04 * 0.68, 0.94, (-0.17 - local.z) * 0.68).normalize();
        let handle = tip.world + shaft * 0.94;
        stance.feet[0].load = Load::Plant { id: 1, pitch: 0.0 };
        let feet = plan(&scene, &input, &stance, phase).unwrap();
        assert!(feet.rotations(feet.drop.nearest()).is_some());
        close(handle.distance(tip.world), 0.94, 1.0e-12);
        if let Some(old) = old_tip {
            same(root.world() + local, old);
        }
        old_tip = Some(tip.world);
    }
}
