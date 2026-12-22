use super::*;

/// A local pair of treads. Dimensions and heights enter the collision and
/// display queries through the same f32 vertices.
fn levels(
    x: f64,
    z: f64,
    y: [f64; 2],
    towards_positive_z: bool,
    kind: JoinKind,
) -> (Scene, Crossing<Support, Link>) {
    let z = f64::from(z as f32);
    let mut scene = Scene::default();
    let (slot, other, sign) = if towards_positive_z {
        scene.rect(ROAD, [x - 1.0, z - 1.0], [x + 1.0, z], |_, _| y[0]);
        scene.rect(UPPER, [x - 1.0, z], [x + 1.0, z + 1.0], |_, _| y[1]);
        (
            Slot {
                triangle: 0,
                edge: 1,
            },
            Slot {
                triangle: 3,
                edge: 2,
            },
            1.0,
        )
    } else {
        scene.rect(ROAD, [x - 1.0, z], [x + 1.0, z + 1.0], |_, _| y[0]);
        scene.rect(UPPER, [x - 1.0, z - 1.0], [x + 1.0, z], |_, _| y[1]);
        (
            Slot {
                triangle: 1,
                edge: 2,
            },
            Slot {
                triangle: 2,
                edge: 1,
            },
            -1.0,
        )
    };
    scene.links.push((
        slot,
        Exit {
            link: UP,
            other,
            kind,
        },
    ));
    let crossing = Crossing {
        from: ROAD,
        to: UPPER,
        link: UP,
        slot,
        before: [x, z - sign * 0.2],
        after: [x, z + sign * 0.2],
        body_clear: true,
    };
    (scene, crossing)
}

fn on(support: Support, crossing: Crossing<Support, Link>) -> Binding<Support, Link> {
    Binding::Street {
        support,
        crossing: Some(crossing),
    }
}

#[test]
fn trailing_plant_keeps_departure_layer_without_opening_the_reverse_direction() {
    let (mut scene, crossing) = levels(0.0, 0.0, [0.0, 0.095], false, JoinKind::Threshold);
    let mut input = street(0.0, 0.2);
    input.binding = on(ROAD, crossing);
    let mut stance = stand(1.0, 1.0);
    stance.feet[1].support = UPPER;
    stance.feet[1].ankle.z = -0.26;
    let before = plan(&scene, &input, &stance, 0.49).unwrap();
    input.xz[1] = -0.04;
    input.binding = on(UPPER, crossing);
    for (foot, solved) in stance.feet.iter_mut().zip(before.targets) {
        foot.previous = solved.lock;
        foot.ankle.z += 0.24;
    }
    let after = plan(&scene, &input, &stance, 0.51).unwrap();
    for (first, last) in before.targets.into_iter().zip(after.targets) {
        same(first.ground.world, last.ground.world);
        assert_eq!(first.lock, last.lock);
    }
    assert!(after.drop.min > 0.095);

    let reverse = Crossing {
        from: UPPER,
        to: ROAD,
        link: DOWN,
        slot: scene.links[0].1.other,
        before: crossing.after,
        after: crossing.before,
        body_clear: true,
    };
    input.binding = on(UPPER, reverse);
    let fault = resolve(&input, &scene).unwrap_err();
    assert_eq!(fault.reason, Fault::BlockedCrossing);
    assert_eq!(fault.link, Some(DOWN));
    scene.links.push((
        reverse.slot,
        Exit {
            link: DOWN,
            other: crossing.slot,
            kind: JoinKind::Threshold,
        },
    ));
    resolve(&input, &scene).unwrap();
}

#[test]
fn no_vertical_hop_wrong_link_missed_slot_or_unswept_body() {
    let (scene, allowed) = levels(0.0, 0.0, [0.0, 0.22], false, JoinKind::Stair);
    let mut input = street(0.0, 0.05);
    input.binding = on(ROAD, allowed);
    resolve(&input, &scene).unwrap();
    for denied in [
        Crossing {
            before: [0.0, 0.0],
            after: [0.0, 0.0],
            ..allowed
        },
        Crossing {
            before: [-0.1, 0.0],
            after: [0.1, 0.0],
            ..allowed
        },
        Crossing {
            before: allowed.after,
            after: allowed.before,
            ..allowed
        },
        Crossing {
            before: [1.1, 0.1],
            after: [1.1, -0.1],
            ..allowed
        },
        Crossing {
            link: DOWN,
            ..allowed
        },
        Crossing {
            body_clear: false,
            ..allowed
        },
        Crossing {
            slot: Slot {
                triangle: 1,
                edge: 3,
            },
            ..allowed
        },
        Crossing {
            to: ROAD,
            ..allowed
        },
    ] {
        input.binding = on(ROAD, denied);
        assert_eq!(
            resolve(&input, &scene).unwrap_err().reason,
            Fault::BlockedCrossing
        );
    }
    for (kind, height) in [
        (JoinKind::Stair, 0.221),
        (JoinKind::Threshold, 0.25),
        (JoinKind::Ramp, 0.001),
    ] {
        let (scene, crossing) = levels(0.0, 0.0, [0.0, height], false, kind);
        input.binding = on(ROAD, crossing);
        assert_eq!(
            resolve(&input, &scene).unwrap_err().reason,
            Fault::BlockedCrossing
        );
    }
}

#[test]
fn permission_elsewhere_on_the_same_decks_cannot_move_a_foot_between_them() {
    let (mut scene, crossing) = levels(0.0, 0.0, [0.0, 0.1], false, JoinKind::Stair);
    scene.rect(ROAD, [2.0, -1.0], [4.0, 1.0], |_, _| 0.0);
    scene.rect(UPPER, [2.0, -1.0], [4.0, 1.0], |_, _| 4.2);
    let mut input = street(3.0, 0.05);
    input.binding = on(ROAD, crossing);
    for z in [0.0, -0.16] {
        let mut stance = stand(1.0, 1.0);
        stance.feet[0].support = UPPER;
        stance.feet[0].ankle.z = z;
        let err = plan(&scene, &input, &stance, 0.0).unwrap_err();
        assert_eq!(err.part, Part::Left);
        assert_eq!(err.reason, Fault::BlockedCrossing);
    }
}

#[test]
fn p88_one_f32_neighbour_changes_whole_body_but_neither_centre_nor_toe() {
    let edge = -168.0_f32 - 0.32 * 10.0;
    let top = |i: f32| f64::from(4.2_f32 + 0.205 * (i + 1.0));
    let (scene, crossing) = levels(
        33.25,
        f64::from(edge),
        [top(9.0), top(10.0)],
        false,
        JoinKind::Stair,
    );
    let mut stance = stand(1.0, 0.96);
    stance.feet[0].support = UPPER;
    stance.feet[0].load = Load::Plant {
        id: 1,
        pitch: -0.08,
    };
    stance.feet[1].ankle.z = 0.20;
    for (bits, carrying) in [(0xc32b2b01, 10.0), (0xc32b2b02, 10.0), (0xc32b2b03, 11.0)] {
        let z = f64::from(f32::from_bits(bits));
        let mut input = street(33.25, z);
        input.binding = on(ROAD, crossing);
        input.bearing = Some(Bearing {
            support: carrying as Support,
            world_y: top(carrying),
        });
        let root = resolve(&input, &scene).unwrap();
        close(root.world().y, 6.25 + 0.91, 1.0e-12);
        close(
            root.bearing_above_point().unwrap(),
            top(carrying) - 6.25,
            1.0e-12,
        );
        let feet = plan(&scene, &input, &stance, 0.75).unwrap();
        let [toe, rear] = feet.targets;
        close(toe.ground.world.z, z - 0.168 * 0.96, 1.0e-10);
        close(toe.ground.world.y, top(10.0), 1.0e-12);
        close(toe.gap, 0.0, 1.0e-10);
        assert!(toe.max_gap > 0.205);
        close(rear.ground.world.y, top(9.0), 1.0e-12);
        let material = forward(
            &stance,
            0,
            &toe,
            feet.drop.nearest(),
            DVec3::new(0.0, -0.08, -0.168),
        );
        same(material, toe.local);
    }
    let mut input = street(33.25, f64::from(f32::from_bits(0xc32b2b02)));
    input.binding = on(ROAD, crossing);
    let err = plan(&scene, &input, &stand(1.0, 0.96), 0.0).unwrap_err();
    let Fault::Riser { penetration_m } = err.reason else {
        panic!("{err:?}");
    };
    close(penetration_m, 0.205, 1.0e-6);
}

#[test]
fn tallage_uses_tread_not_graph_grade_and_swings_over_the_nose() {
    let (scene, crossing) = levels(-180.55, 26.41, [0.175, 0.350], true, JoinKind::Stair);
    let mut input = street(-180.55, 26.30);
    input.sim.y = 0.2625 + 0.91;
    input.binding = on(ROAD, crossing);
    input.yaw = PI;
    let mut stance = stand(1.0, 1.05);
    stance.feet[0].load = Load::Swing { clearance: 0.020 };
    stance.feet[1].ankle.z = 0.08;
    let root = resolve(&input, &scene).unwrap();
    close(root.world().y, 0.175 + 0.91, 1.0e-7);
    let feet = plan(&scene, &input, &stance, 0.27).unwrap();
    let swing = feet.targets[0];
    assert!(swing.lock.is_none());
    close(swing.gap, 0.195, 2.0e-7);
    close(swing.min_gap, 0.020, 1.0e-8);
    assert_eq!(swing.ground.support, ROAD);
    assert_eq!(swing.limiting.support, UPPER);
    let toe = forward(
        &stance,
        0,
        &swing,
        feet.drop.nearest(),
        DVec3::new(0.0, -0.08, -0.168),
    );
    close(root.world().y + toe.y, 0.35 + 0.02, 2.0e-7);
    close(root.world().z - toe.z, 26.4764, 1.0e-7);
    input.binding = Binding::Street {
        support: ROAD,
        crossing: None,
    };
    assert!(matches!(
        plan(&scene, &input, &stance, 0.27).unwrap_err().reason,
        Fault::Uncovered { .. }
    ));
}

#[test]
fn cut_quarter_metre_rise_is_a_slope_with_shared_endpoints_not_an_extra_step() {
    // West opening at Z 152.9. Only the local ramp and road are supplied.
    let x = f64::from(-218.35_f32);
    let top = f64::from(-220.175_f32);
    let z = 152.9;
    let mut scene = Scene::default();
    scene.rect(ROAD, [x, z - 1.5], [x + 1.5, z + 1.5], |_, _| 0.0);
    scene.rect(UPPER, [top, z - 1.5], [x, z + 1.5], |u, _| {
        0.25 * (x - u) / (x - top)
    });
    let slot = Slot {
        triangle: 0,
        edge: 0,
    };
    let other = Slot {
        triangle: 3,
        edge: 1,
    };
    scene.links.push((
        slot,
        Exit {
            link: UP,
            other,
            kind: JoinKind::Ramp,
        },
    ));
    let crossing = Crossing {
        from: ROAD,
        to: UPPER,
        link: UP,
        slot,
        before: [x + 0.1, z],
        after: [x - 0.1, z],
        body_clear: true,
    };
    for (u, support, expected) in [
        (x + 0.05, ROAD, 0.0),
        ((x + top) * 0.5, UPPER, 0.125),
        (top, UPPER, 0.25),
    ] {
        let mut input = street(u, z);
        input.yaw = PI / 2.0;
        input.binding = on(support, crossing);
        let root = resolve(&input, &scene).unwrap();
        close(root.world().y, expected + 0.91, 1.0e-10);
        if support == ROAD {
            let feet = plan(&scene, &input, &stand(1.0, 1.0), 0.0).unwrap();
            close(
                feet.targets[0].gap,
                0.25 * (0.168 - 0.05) / (x - top),
                1.0e-8,
            );
        }
    }
}

#[test]
fn one_named_passage_can_have_distinct_body_and_sole_slots_but_no_unlinked_sliver() {
    let mut scene = Scene::default();
    for (x0, x1) in [(-1.0, -0.06), (-0.06, -0.02), (-0.02, 1.0)] {
        let start = scene.faces.len() as u32;
        scene.rect(ROAD, [x0, 0.0], [x1, 1.0], |_, _| 0.0);
        scene.rect(UPPER, [x0, -1.0], [x1, 0.0], |_, _| 0.175);
        let source = Slot {
            triangle: start + 1,
            edge: 2,
        };
        let other = Slot {
            triangle: start + 2,
            edge: 1,
        };
        scene.links.push((
            source,
            Exit {
                link: UP,
                other,
                kind: JoinKind::Stair,
            },
        ));
    }
    let mut input = street(0.0, 0.07);
    input.binding = on(
        ROAD,
        Crossing {
            from: ROAD,
            to: UPPER,
            link: UP,
            slot: scene.links[2].0,
            before: [0.0, 0.10],
            after: [0.0, -0.10],
            body_clear: true,
        },
    );
    let mut stance = stand(1.0, 1.0);
    // The leg crosses the first slot and the envelope spans the first two.
    stance.feet[0].support = UPPER;
    stance.feet[0].ankle.z = -0.10;
    stance.feet[1].ankle.z = 0.13;
    let feet = plan(&scene, &input, &stance, 0.25).unwrap();
    let left = feet.targets[0];
    close(left.min_gap, 0.0, 1.0e-10);
    close(left.max_gap, 0.175, 1.0e-7);
    assert_eq!(left.ground.support, UPPER);
    scene.links[1].1.link = DOWN;
    let err = plan(&scene, &input, &stance, 0.25).unwrap_err();
    assert_eq!(err.part, Part::Left);
    assert_eq!(err.reason, Fault::BlockedCrossing);
    scene.links.remove(1);
    let closed = plan(&scene, &input, &stance, 0.25).unwrap_err();
    assert_eq!(closed.reason, Fault::BlockedCrossing);
}

#[test]
fn tilted_turnshoe_cap_can_reach_a_riser_before_the_end_of_the_sole() {
    // At 0.57 rad down, the last ring is 36 mm tall. Its bottom is
    // 8 mm short of the step but its top already projects past the nose.
    let (scene, crossing) = levels(0.0, 0.0, [0.0, 0.175], false, JoinKind::Stair);
    let mut input = street(0.0, 0.20);
    input.binding = on(ROAD, crossing);
    let mut stance = stand(1.0, 1.0);
    let angle = 0.57_f64;
    let toe = DVec3::new(0.0, -0.08, -0.168);
    let end = DVec3::new(-0.093, -0.91 + 0.005, 0.008 - input.xz[1]);
    let foot = &mut stance.feet[0];
    foot.rotation = DQuat::from_rotation_x(-angle);
    foot.ankle = end - foot.rotation * toe;
    foot.load = Load::Swing { clearance: 0.01 };
    let feet = plan(&scene, &input, &stance, 0.17).unwrap();
    let swing = feet.targets[0];
    assert_eq!(swing.ground.support, ROAD);
    assert_eq!(swing.limiting.support, UPPER);
    close(swing.limiting.world.z, 0.0, 1.0e-10);
    let contact = toe + DVec3::Y * (0.008 / angle.sin());
    let corrected = forward(&stance, 0, &swing, feet.drop.nearest(), contact);
    close(corrected.y + 0.91, 0.185, 1.0e-7);
    close(corrected.z + input.xz[1], 0.0, 1.0e-7);
    let top = forward(
        &stance,
        0,
        &swing,
        feet.drop.nearest(),
        toe + DVec3::Y * 0.036,
    );
    assert!(top.z + input.xz[1] < 0.0 && top.y + 0.91 > 0.185);
    // Declare the same material point planted. A planted foot must not be
    // raised through the riser or silently rebound to the next tread.
    stance.feet[0].load = Load::Plant {
        id: 15,
        pitch: -angle,
    };
    let err = plan(&scene, &input, &stance, 0.17).unwrap_err();
    assert!(matches!(err.reason, Fault::Riser { .. }));
}
