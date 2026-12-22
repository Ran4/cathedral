use super::*;

fn tallage() -> Fixture {
    let mut world = CollisionWorld::default();
    world.add_box(vec3(-203., -1.2, 15.), vec3(-159., 0., 60.));
    for (min, max) in crate::city::tallage::tallage_solids() {
        world.add_box(min, max);
    }
    let mut f = Fixture::new(StreetSurface::default(), world);
    for i in 0..f.world.boxes.len() {
        f.bind(
            Collider::Box(i),
            i as u32,
            Some(if i == 0 { ROAD } else { DECK }),
        );
    }
    f.bindings
        .connect(&[
            Passage {
                id: LinkId(1),
                from: ROAD,
                to: DECK,
                kind: EdgeKind::Threshold,
                a: vec2(-196.3, 35.6),
                b: vec2(-196.3, 34.4),
            },
            Passage {
                id: LinkId(2),
                from: ROAD,
                to: DECK,
                kind: EdgeKind::Stair,
                a: vec2(-181.3, 26.13),
                b: vec2(-179.8, 26.13),
            },
        ])
        .unwrap();
    f
}

#[test]
fn court_full_footprint_and_the_legacy_parallel_boundary() {
    let f = tallage();
    let scene = f.scene();
    let q = vec2(-180.55, 26.45);
    let at = centre(q, 0.175 * 3. + expansion().y);
    let s = probe(&scene, at, Some(DECK), &mut Scratch::default())
        .unwrap()
        .unwrap();
    near(s.ground_y, 0.525, 0.000001);
    near(s.ceiling.unwrap().0, 2.60, 0.000002);
    near(
        s.ceiling.unwrap().0 - s.body_y - expansion().y,
        0.271,
        0.000002,
    );
    let centre_top = f
        .world
        .boxes
        .iter()
        .filter(|b| {
            b.min.x < q.x && q.x < b.max.x && b.min.z < q.y && q.y < b.max.z && b.max.y < at.y
        })
        .map(|b| b.max.y)
        .max_by(f32::total_cmp)
        .unwrap();
    near(centre_top, 0.35, 0.000001);

    for (bits, strict, parallel) in [
        (0x41ce3957, false, false),
        (0x41ce3958, false, false),
        (0x41ce3959, true, false),
        (0x41ce395a, true, true),
    ] {
        let q = vec2(-180.55, f32::from_bits(bits));
        let ground = centre(q, expansion().y);
        let standing = probe(&scene, ground, None, &mut Scratch::default());
        assert_eq!(
            matches!(standing, Err(Fault::Occupied(_))),
            strict,
            "{bits:x}"
        );
        let at = ground + Vec3::Y * 0.25;
        let delta = Vec3::NEG_Y * 0.125;
        let old = legacy(&scene, at, delta, false);
        assert_eq!(
            old.contacts.ground, parallel,
            "old parallel test at {bits:x}"
        );
        let new = airborne(&scene, at, delta, Mode::Fall(Some(ROAD)));
        assert_eq!(
            new.movement.contacts.ground, strict,
            "first real cap at {bits:x}"
        );
        if strict {
            near(new.movement.position.y, 0.175 + expansion().y, 0.000001);
            let recovered = airborne(&scene, ground, Vec3::ZERO, Mode::Fly);
            assert_eq!(
                recovered.movement.position,
                legacy(&scene, ground, Vec3::ZERO, false).position
            );
            // From both inside positions the shortest push reaches the
            // tangent along -Z. The extra 1 µm exceeds half an f32 step
            // (0.953674 µm) here, so the final addition rounds one step out.
            let tangent = f32::from_bits(0x41ce3958);
            let push = (tangent - q.y) - controller::SWEEP_EPSILON;
            let expected = q.y + push;
            assert_eq!(expected.to_bits(), 0x41ce3957, "{bits:x}");
            assert_eq!(
                recovered.movement.position.z.to_bits(),
                expected.to_bits(),
                "{bits:x}"
            );
        }
    }
}

#[test]
fn both_stairs_climb_the_real_treads_and_descend_by_gravity() {
    let f = tallage();
    let scene = f.scene();
    for (q, foot, top, support) in [
        (vec2(-180.55, 25.), 0., vec2(-180.55, 31.9), ROAD),
        (vec2(-189.75, 42.2), 0.175, vec2(-189.75, 35.8), DECK),
    ] {
        let start = Pose::at(&scene, centre(q, foot + expansion().y), support);
        let (up, air) = walk_leg(&scene, start, top, controller::WALK_SPEED);
        assert_eq!(air, 0);
        near(up.at.y, 3.325 + expansion().y, 0.000002);
        // Deliberate slow descent under the falling court roof. This is a
        // physical drop off each tread, not a new snap-down movement mode.
        let (back, air) = walk_leg(&scene, up, q, 2.);
        assert!(air > 0);
        assert_eq!(back.at, start.at);
        assert_eq!(back.foot.support, start.foot.support);
    }
}

#[test]
fn shop_leaf_one_ulp_behind_the_floor_blocks_entry_and_reopens() {
    let mut f = tallage();
    let (_, (_, barrier, transform)) = crate::city::dev_house::door_leaves()
        .into_iter()
        .find(|(_, (door, _, _))| door.0 == "tallage_shop_door")
        .unwrap();
    assert!(barrier.active);
    let active = [SolidBox {
        min: transform.translation - barrier.half_size,
        max: transform.translation + barrier.half_size,
    }];
    let door_x = active[0].min.x - expansion().x;
    assert_eq!(door_x.to_bits(), 0xc344a6e9);
    assert_eq!((-196.3 - expansion().x).to_bits(), 0xc344a6ea);
    f.bind(Collider::Active(0), 10001, None);
    let closed = Scene {
        active: &active,
        ..f.scene()
    };
    let street = Pose::on(&closed, vec2(-196.7, 35.), ROAD);
    let d = vec3(0.10, GRAVITY_STEP, 0.);
    let old = legacy(&closed, street.at, d, true);
    let shut = street.walk(&closed, d.xz(), &mut Scratch::default());
    assert_eq!(shut.movement.position.x, door_x);
    assert_eq!(old.position, shut.movement.position);
    assert!(matches!(
        shut.hit,
        Some(Contact {
            source: Source::Solid(Collider::Active(0), Some(SolidId(10001))),
            ..
        })
    ));
    assert!(shut.movement.contacts.blocked_x);
    let here = Pose::at(&closed, shut.movement.position, DECK);
    let blocked = here.walk(&closed, Vec2::X * 0.05, &mut Scratch::default());
    assert_eq!(blocked.movement.position, here.at);
    f.bindings.clear_active();
    let open = f.scene();
    let (inside, air) = walk_leg(
        &open,
        Pose::on(&open, vec2(-198.2, 35.), ROAD),
        vec2(-195.4, 35.),
        controller::WALK_SPEED,
    );
    assert_eq!(air, 0);
    near(inside.at.y, 0.175 + expansion().y, 0.000001);
    let (back, _) = walk_leg(&open, inside, vec2(-198.2, 35.), controller::WALK_SPEED);
    assert_eq!(back.foot.support, ROAD);
}

#[test]
fn first_court_pair_keeps_two_obstacles_a_single_tread_and_a_named_approach() {
    // Identify the physical pair by its local extents. Export contours
    // 292/293 are not indices into the controller's collider vectors.
    let mut pair = CollisionWorld::default();
    for (lo, hi) in crate::city::tallage::tallage_solids() {
        if lo.x == -181.3
            && hi.x == -179.8
            && hi.z == 26.16_f32 + 0.28
            && hi.y <= 0.175
            && lo.z >= 26.12
        {
            pair.add_box(lo, hi);
        }
    }
    assert_eq!(pair.boxes.len(), 2);
    let stem = pair.boxes[0];
    let nose = pair.boxes[1];
    near(stem.min.z - nose.min.z, 0.030, 0.000002);
    near(nose.max.y - nose.min.y, 0.040, 0.000001);
    let mut isolated = Fixture::new(StreetSurface::default(), pair);
    isolated.bind(Collider::Box(0), 90, Some(DECK));
    isolated.bind(Collider::Box(1), 91, Some(DECK));
    let scene = isolated.scene();
    for (z, expected, bottom) in [(25.79, 1, 0.135), (25.82, 0, 0.)] {
        let below = vec3(-180.55, -1.5, z);
        let hit = airborne(&scene, below, Vec3::Y * 2., Mode::Fly);
        assert!(hit.movement.contacts.ceiling);
        assert_eq!(
            hit.hit.unwrap().source,
            Source::Solid(Collider::Box(expected), Some(SolidId(90 + expected as u32)))
        );
        near(hit.movement.position.y, bottom - expansion().y, 0.000001);
    }
    let mut world = isolated.world;
    let approach = SupportId(80);
    world.add_box(vec3(-181.3, -1., 25.2), vec3(-179.8, 0., nose.min.z));
    world.add_box(vec3(-181.3, -1., 24.), vec3(-179.8, 0., 25.2));
    let mut f = Fixture::new(StreetSurface::default(), world);
    for (i, s) in [DECK, DECK, approach, ROAD].into_iter().enumerate() {
        f.bind(Collider::Box(i), 90 + i as u32, Some(s));
    }
    let join = |id, from, to, z, inward, kind| {
        let (a, b) = if inward {
            (-181.3, -179.8)
        } else {
            (-179.8, -181.3)
        };
        Passage {
            id: LinkId(id),
            from,
            to,
            kind,
            a: vec2(a, z),
            b: vec2(b, z),
        }
    };
    f.bindings
        .connect(&[
            join(1, ROAD, approach, 25.2, true, EdgeKind::Threshold),
            join(2, approach, ROAD, 25.2, false, EdgeKind::Threshold),
            join(3, approach, DECK, nose.min.z, true, EdgeKind::Stair),
            join(4, DECK, approach, nose.min.z, false, EdgeKind::Stair),
        ])
        .unwrap();
    let scene = f.scene();
    let street = Pose::on(&scene, vec2(-180.55, 24.7), ROAD);
    let pad = street.to(&scene, vec2(-180.55, 25.62));
    assert_eq!(pad.foot.support, approach);
    let step = pad.to(&scene, vec2(-180.55, 25.9));
    assert_eq!(step.foot.support, DECK);
    assert_eq!(step.foot.bearing, Face::SolidTop(SolidId(91)));
    assert_eq!(step.foot.via, Some(LinkId(3)));
    let (returned, air) = walk_leg(&scene, step, pad.at.xz(), 2.);
    assert!(air > 0);
    assert_eq!(returned.foot.support, approach);
    assert_eq!(returned.to(&scene, street.at.xz()).foot.support, ROAD);
}
