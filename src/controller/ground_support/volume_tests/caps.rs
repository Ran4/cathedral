use super::*;

// Frozen f32 XZ footprints, conservative box lids and walk corners. A for
// 485/486, Stone 369, Wool 653 and overhang 695. B for 617/618. The base
// is held at zero in these local upper-wall controls.
#[derive(Clone, Copy)]
struct Wall {
    id: u32,
    lo: [f32; 2],
    hi: [f32; 2],
    lid: f32,
    top: [[f32; 3]; 4],
}

impl Wall {
    fn cap(self, i: usize) -> Cap {
        Cap {
            collider: Collider::Box(i),
            solid: SolidId(self.id),
            top: self.top,
            bottom: self.top.map(|[x, y, z]| [x, y - 0.24, z]),
        }
    }
}

const W485: Wall = Wall {
    id: 485,
    lo: [-63.22094, -469.07706],
    hi: [-51.23722, -464.76566],
    lid: 21.34143,
    top: [
        [-53.271748, 21.08143, -464.64752],
        [-61.095467, 20.641546, -464.4961],
        [-61.186417, 20.641546, -469.1952],
        [-53.362698, 21.08143, -469.34662],
    ],
};
const W486: Wall = Wall {
    id: 486,
    lo: [-71.04466, -468.92563],
    hi: [-59.060944, -464.61423],
    lid: 20.901546,
    top: [
        [-61.095467, 20.641546, -464.4961],
        [-68.91918, 20.205885, -464.34467],
        [-69.01014, 20.205885, -469.04376],
        [-61.186417, 20.641546, -469.1952],
    ],
};
const W617: Wall = Wall {
    id: 617,
    lo: [-326.71158, 337.42],
    hi: [-314.68317, 341.58],
    lid: 20.999142,
    top: [
        [-324.6316, 19.95592, 337.15],
        [-316.76315, 20.739141, 337.15],
        [-316.76315, 20.739141, 341.85],
        [-324.6316, 19.95592, 341.85],
    ],
};
const W618: Wall = Wall {
    id: 618,
    lo: [-318.84314, 337.42],
    hi: [-306.81476, 341.58],
    lid: 21.761328,
    top: [
        [-316.76315, 20.739141, 337.15],
        [-308.89474, 21.501328, 337.15],
        [-308.89474, 21.501328, 341.85],
        [-316.76315, 20.739141, 341.85],
    ],
};
const W369: Wall = Wall {
    id: 369,
    lo: [351.0142, 81.00696],
    hi: [355.58, 93.08],
    lid: 25.5,
    top: [
        [351.15308, 25.24, 91.12035],
        [350.74725, 25.24, 83.20731],
        [355.4411, 25.24, 82.966606],
        [355.84692, 25.24, 90.87965],
    ],
};
const W653: Wall = Wall {
    id: 653,
    lo: [-43.448425, 337.42],
    hi: [-31.42, 341.58],
    lid: 22.9,
    top: [
        [-41.368427, 22.64, 337.15],
        [-33.5, 22.64, 337.15],
        [-33.5, 22.64, 341.85],
        [-41.368427, 22.64, 341.85],
    ],
};
const W695: Wall = Wall {
    id: 695,
    lo: [306.69275, 337.42],
    hi: [318.76178, 341.58],
    lid: 25.278162,
    top: [
        [308.77274, 25.018162, 337.15],
        [316.6818, 24.766283, 337.15],
        [316.6818, 24.766283, 341.85],
        [308.77274, 25.018162, 341.85],
    ],
};

fn walls(data: &[Wall], support: Option<SupportId>, clipped: bool) -> Host {
    let mut world = CollisionWorld::default();
    for wall in data {
        world.add_box(
            vec3(wall.lo[0], 0., wall.lo[1]),
            vec3(wall.hi[0], wall.lid, wall.hi[1]),
        );
    }
    let mut h = Host::new(StreetSurface::default(), world);
    let mut caps = Vec::new();
    for (i, &w) in data.iter().enumerate() {
        h.bind(Collider::Box(i), w.id, support);
        caps.push(w.cap(i));
    }
    if clipped {
        h.bindings.set_caps(&h.world, &caps).unwrap();
    }
    h
}

fn source(i: usize, id: u32) -> Source {
    Source::Solid(Collider::Box(i), Some(SolidId(id)))
}

#[test]
fn different_first_obstacles_on_real_a_and_b_falls() {
    for (data, q, start, rest, hit_t, early) in [
        (
            [W485, W486],
            vec2(-63.572, -466.8),
            24.243431,
            21.428148,
            0.70382077,
            0.8152828,
        ),
        (
            [W618, W617],
            vec2(-319.19, 339.5),
            24.663328,
            21.434612,
            0.80717917,
            1.2287159,
        ),
    ] {
        let at = centre(q, start);
        let raw = walls(&data, Some(WALL), false);
        let old = go(&raw.scene(), at, -Vec3::Y * 4., Mode::Fall(None));
        let high = old.hit.unwrap();
        assert_eq!(high.source, source(0, data[0].id));
        near(high.time, 0.5, 0.000002);

        let h = walls(&data, Some(WALL), true);
        let scene = h.scene();
        let mut scratch = Scratch::default();
        let Location::Air { column: c, fall_m } = locate(&scene, at, None, &mut scratch).unwrap()
        else {
            panic!()
        };
        near(c.standing.body_y, rest, 0.000003);
        near(fall_m as f32, 4. * hit_t, 0.000003);
        let out = go(&scene, at, -Vec3::Y * 4., Mode::Fall(None));
        let hit = out.hit.unwrap();
        assert_eq!(hit.source, source(1, data[1].id));
        near(hit.time, hit_t, 0.000002);
        near(
            old.movement.position.y - out.movement.position.y,
            early,
            0.000004,
        );
        assert_eq!(
            out.footing.unwrap().bearing,
            Face::SolidTop(SolidId(data[1].id))
        );
        assert_eq!(out.movement.position.y, c.standing.body_y);
        assert_eq!(
            contact(&scene, out.movement.position, None)
                .standing
                .footing,
            out.footing.unwrap()
        );
        clearance(&scene, out.movement.position, &mut scratch).unwrap();
        assert!(
            matches!(clearance(&scene,centre(q,c.standing.body_y.next_down()),&mut scratch),
            Err(Fault::Occupied(s)) if s == hit.source)
        );
    }
}

#[test]
fn exposed_ends_at_stone_and_wool_stop_falls_but_grant_no_walk() {
    for (wall, q, bits) in [
        (W369, vec2(355.45, 92.75), 0x41cf374c),
        (W653, vec2(-31.72, 337.525), 0x41ba6a7f),
    ] {
        // Even a walk assignment on the adjacent visible stone cannot
        // spread to the extended side footprint.
        let h = walls(&[wall], Some(WALL), true);
        let scene = h.scene();
        let mut scratch = Scratch::default();
        let rest = f32::from_bits(bits);
        let at = centre(q, rest + 3.);
        assert!(matches!(
            column(&scene, q, WALL, &mut scratch),
            Err(Fault::MissingSupport)
        ));
        assert!(matches!(
            locate(&scene, at, None, &mut scratch),
            Err(Fault::UnboundTop(Collider::Box(0)))
        ));
        let out = go(&scene, at, -Vec3::Y * 5., Mode::Fall(None));
        assert_eq!(out.hit.unwrap().source, source(0, wall.id));
        assert!(out.footing.is_none() && !out.movement.contacts.ground);
        assert_eq!(out.movement.position.y, rest);
        clearance(&scene, out.movement.position, &mut scratch).unwrap();
        assert_eq!(
            clearance(&scene, centre(q, rest.next_down()), &mut scratch),
            Err(Fault::Occupied(source(0, wall.id)))
        );
    }
}

#[test]
fn overhang_outside_the_box_index_has_a_top_an_underside_and_a_free_space() {
    let q = vec2(f32::from_bits(0x439c5d18), f32::from_bits(0x43ab0d0e));
    assert!(q.y > W695.hi[1] + expansion().z);
    let raw = walls(&[W695], Some(WALL), false);
    let at = centre(q, 27.805431);
    assert!(
        go(&raw.scene(), at, -Vec3::Y * 4., Mode::Fall(None))
            .hit
            .is_none()
    );

    let h = walls(&[W695], Some(WALL), true);
    let scene = h.scene();
    let mut scratch = Scratch::default();
    let out = go(&scene, at, -Vec3::Y * 4., Mode::Fall(None));
    let hit = out.hit.unwrap();
    assert_eq!(hit.source, source(0, 695));
    near(hit.time, 0.5, 0.000002);
    near(out.movement.position.y, 25.805431, 0.000002);
    assert_eq!(
        column(&scene, q, WALL, &mut scratch)
            .unwrap()
            .standing
            .body_y,
        out.movement.position.y
    );
    // Opposite edges of the square control these two limits.
    let ceiling = 23.739012_f32;
    clearance(&scene, centre(q, ceiling), &mut scratch).unwrap();
    assert_eq!(
        clearance(&scene, centre(q, ceiling.next_up()), &mut scratch),
        Err(Fault::Occupied(hit.source))
    );
    let under = go(&scene, centre(q, ceiling - 1.), Vec3::Y, Mode::Fly);
    assert_eq!(under.hit.unwrap().source, source(0, 695));
    assert_eq!(under.movement.position.y, ceiling);
    let low = go(&scene, centre(q, 10.), -Vec3::Z, Mode::Fly);
    assert_eq!(low.hit.unwrap().source, source(0, 695));
    assert_eq!(low.movement.position.z, W695.hi[1] + expansion().z);
}

#[test]
fn gate_recovery_does_not_restore_either_high_lid() {
    let q = vec2(-319.19, 339.5);
    let mut h = walls(&[W618, W617], Some(WALL), true);
    h.bind(Collider::Active(0), 1002, None);
    let mut scratch = Scratch::default();
    let top = column(&h.scene(), q, WALL, &mut scratch).unwrap().standing;
    let at = centre(q, top.body_y);
    // Both old lids overlap this legal pose. The narrow end of 618 would
    // displace X first. The fitted walk is constant along this Z motion.
    assert!(at.y < W617.lid + expansion().y && at.y < W618.lid + expansion().y);
    let gate = [SolidBox {
        min: at - vec3(1., 1., 1.),
        max: at + vec3(1., 1., -0.302),
    }];
    let shut = Scene {
        active: &gate,
        ..h.scene()
    };
    let blocked = Source::Solid(Collider::Active(0), Some(SolidId(1002)));
    assert_eq!(
        clearance(&shut, at, &mut scratch),
        Err(Fault::Occupied(blocked))
    );
    assert!(
        matches!(probe(&shut,at,Some(WALL),&mut scratch),Err(Fault::Occupied(s)) if s == blocked)
    );
    for mode in [Mode::Walk(top.footing), Mode::Fly] {
        let out = go(&shut, at, Vec3::ZERO, mode);
        let got = out.movement.position;
        assert_eq!((got.x, got.y), (at.x, at.y));
        near(got.z - at.z, 0.05, 0.00004);
        assert_eq!(out.footing.is_some(), matches!(mode, Mode::Walk(_)));
        clearance(&shut, got, &mut scratch).unwrap();
    }
}

#[test]
fn recovery_within_the_overhang_uses_the_real_underside() {
    let h = walls(&[W695], None, true);
    let scene = h.scene();
    let q = vec2(f32::from_bits(0x439c5d18), f32::from_bits(0x43ab0d0e));
    let at = centre(q, 23.749012);
    let mut scratch = Scratch::default();
    assert_eq!(
        clearance(&scene, at, &mut scratch),
        Err(Fault::Occupied(source(0, 695)))
    );
    let out = go(&scene, at, Vec3::ZERO, Mode::Fly);
    assert_eq!(out.movement.position.xz(), q);
    near(out.movement.position.y, 23.739012, 0.000003);
    clearance(&scene, out.movement.position, &mut scratch).unwrap();
}

#[test]
fn flat_control_clip_keeps_sides_and_original_lower_face_without_walk_permission() {
    let wall = Wall {
        lid: 14.5,
        top: W695.top.map(|[x, _, z]| [x, 14.24, z]),
        ..W695
    };
    let h = walls(&[wall], None, true);
    let scene = h.scene();
    let q = vec2(312., 339.5);
    let mut scratch = Scratch::default();
    let at = centre(q, 17.);
    for mode in [Mode::Fly, Mode::Fall(None)] {
        let down = go(&scene, at, -Vec3::Y * 4., mode);
        let hit = down.hit.unwrap();
        assert_eq!(hit.source, source(0, 695));
        near(
            (wall.lid + expansion().y) - down.movement.position.y,
            0.26,
            0.000002,
        );
        assert!(down.footing.is_none());
    }
    let up = go(&scene, centre(q, -2.), Vec3::Y * 5., Mode::Fly);
    assert_eq!(up.movement.position.y, -expansion().y);
    assert_eq!(up.hit.unwrap().source, source(0, 695));
    let from = vec3(q.x, 6., 345.);
    let side = go(&scene, from, -Vec3::Z * 7., Mode::Fly);
    assert_eq!(side.movement.position.z, wall.hi[1] + expansion().z);
    assert_eq!(side.hit.unwrap().source, source(0, 695));
    assert!(matches!(
        column(&scene, q, WALL, &mut scratch),
        Err(Fault::MissingSupport)
    ));
}

#[test]
fn checked_id_and_atomic_cap_replacement_cannot_rebind_another_wall() {
    for raw in [0, 695, u32::MAX] {
        let key = SolidId(raw);
        assert_eq!(SolidId::try_from(u64::from(key)).unwrap(), key);
    }
    assert!(SolidId::try_from(u64::from(u32::MAX) + 1).is_err());
    let mut h = walls(&[W695], Some(WALL), true);
    let cap = W695.cap(0);
    let q = vec2(312.7273, 342.102);
    let mut scratch = Scratch::default();
    let before = column(&h.scene(), q, WALL, &mut scratch).unwrap().standing;
    let mut bad = cap;
    bad.top[0][0] = bad.top[0][0].next_up();
    let mut flat = cap;
    flat.top[2][1] = flat.bottom[2][1];
    let mut nan = cap;
    nan.bottom[1][1] = f32::NAN;
    for invalid in [
        bad,
        flat,
        nan,
        Cap {
            solid: SolidId(694),
            ..cap
        },
        Cap {
            collider: Collider::Active(0),
            ..cap
        },
    ] {
        assert!(matches!(
            h.bindings.set_caps(&h.world, &[invalid]),
            Err(Fault::InvalidCap(_))
        ));
    }
    assert_eq!(
        h.bindings.set_caps(&h.world, &[cap, cap]),
        Err(Fault::DuplicateBinding(Collider::Box(0)))
    );
    assert_eq!(
        h.bindings.set_caps(&CollisionWorld::default(), &[cap]),
        Err(Fault::StaleWorld)
    );
    assert_eq!(
        column(&h.scene(), q, WALL, &mut scratch)
            .unwrap()
            .standing
            .body_y,
        before.body_y
    );
    h.bindings.set_caps(&h.world, &[]).unwrap();
    assert!(matches!(
        column(&h.scene(), q, WALL, &mut scratch),
        Err(Fault::MissingSupport)
    ));
}

const INCLINE: Wall = Wall {
    id: 700,
    lo: [-2., -0.8],
    hi: [2., 0.8],
    lid: 9.5,
    top: [
        [-2., 8., -1.25],
        [2., 9., -1.25],
        [2., 9., 1.25],
        [-2., 8., 1.25],
    ],
};

#[test]
fn assigned_walk_tracks_the_whole_foot_across_the_actual_mesh_diagonal() {
    let h = walls(&[INCLINE], Some(WALL), true);
    let scene = h.scene();
    let mut scratch = Scratch::default();
    let mut q = vec2(-1.5, 0.5);
    for dest in [vec2(0., 0.), vec2(1.5, -0.5), vec2(-1.5, 0.5)] {
        let start = column(&scene, q, WALL, &mut scratch).unwrap().standing;
        let walk = go(
            &scene,
            centre(q, start.body_y),
            centre(dest - q, -0.003),
            Mode::Walk(start.footing),
        );
        assert!(walk.hit.is_none(), "{walk:?}");
        assert_eq!(walk.footing, Some(start.footing));
        let p = walk.movement.position;
        assert_eq!(p.xz(), dest);
        near(
            p.y,
            8.5 + 0.25 * (dest.x + expansion().x) + expansion().y,
            0.000002,
        );
        clearance(&scene, p, &mut scratch).unwrap();
        q = dest;
    }
}

#[test]
fn horizontal_flight_hits_the_inclined_top_and_underside_mid_leg() {
    let h = walls(&[INCLINE], None, true);
    let scene = h.scene();
    let e = expansion();
    // Above the body and below the projecting rim. In each case contact
    // occurs when the leading edge, not the centre, passes X=0.
    for (at, d, sign) in [
        (vec3(-1.5, 8.5 + e.y, 0.), 3., 1.),
        (vec3(1.5, 8.5 - 0.24 - e.y, 1.35), -3., -1.),
    ] {
        let flight = go(&scene, at, Vec3::X * d, Mode::Fly);
        let hit = flight.hit.unwrap();
        assert_eq!(hit.source, source(0, 700));
        near(hit.time, (1.5 - e.x) / 3., 0.000003);
        assert!(hit.normal.y * sign > 0.95 && hit.normal.x * sign < -0.24);
        assert!(flight.footing.is_none());
    }
}

#[test]
fn oblique_side_projection_clamps_footprint_and_both_end_heights() {
    // Axis (6,8), horizontal normal (-0.8,0.6), width 4.70. These foot
    // positions all miss the walk, so only the clipped box can obstruct.
    let wall = Wall {
        id: 701,
        lo: [-5.08, -6.08],
        hi: [5.08, 6.08],
        lid: 9.5,
        top: [
            [-1.12, 8.24, -5.41],
            [4.88, 9.24, 2.59],
            [1.12, 9.24, 5.41],
            [-4.88, 8.24, -2.59],
        ],
    };
    let h = walls(&[wall], Some(WALL), true);
    let scene = h.scene();
    let mut scratch = Scratch::default();
    let r = expansion().x;
    for (q, expected) in [
        (vec2(3.5, -2.625), 8.5 + 0.14 * r),
        (vec2(5.28, -2.6), 8.5 + 0.06 * 5.08 + 0.08 * (-2.6 + r)),
        (vec2(-5.11, -3.5), 8.),
        (vec2(5.1, 3.55), 9.),
    ] {
        let down = go(&scene, centre(q, 12.), -Vec3::Y * 6., Mode::Fall(None));
        assert_eq!(down.hit.unwrap().source, source(0, 701));
        assert!(down.footing.is_none(), "{q:?}");
        let got = down.movement.position;
        near(got.y, expected + expansion().y, 0.000002);
        clearance(&scene, got, &mut scratch).unwrap();
        assert_eq!(
            clearance(&scene, centre(q, got.y.next_down()), &mut scratch),
            Err(Fault::Occupied(source(0, 701)))
        );
    }
}

#[test]
fn matching_caps_do_not_authorise_a_support_change() {
    let a = Wall {
        id: 710,
        lo: [-2., -0.8],
        hi: [0., 0.8],
        lid: 10.26,
        top: [
            [-2., 10., -1.],
            [0., 10., -1.],
            [0., 10., 1.],
            [-2., 10., 1.],
        ],
    };
    let b = Wall {
        id: 711,
        lo: [0., -0.8],
        hi: [2., 0.8],
        lid: 10.26,
        top: [[0., 10., -1.], [2., 10., -1.], [2., 10., 1.], [0., 10., 1.]],
    };
    let mut world = CollisionWorld::default();
    for wall in [a, b] {
        world.add_box(
            vec3(wall.lo[0], 0., wall.lo[1]),
            vec3(wall.hi[0], wall.lid, wall.hi[1]),
        );
    }
    let mut h = Host::new(StreetSurface::default(), world);
    h.bind(Collider::Box(0), 710, Some(ROAD));
    h.bind(Collider::Box(1), 711, Some(WALL));
    h.bindings
        .set_caps(&h.world, &[a.cap(0), b.cap(1)])
        .unwrap();
    let left = vec3(-1., 10. + expansion().y, 0.);
    let right = vec3(1., left.y, 0.);
    let foot = contact(&h.scene(), left, None).standing.footing;
    let before = go(&h.scene(), left, right - left, Mode::Walk(foot));
    assert_eq!(before.hit.unwrap().source, source(1, 711));
    assert_eq!(before.footing.unwrap().support, ROAD);
    assert!(before.movement.position.x < expansion().x);
    h.bindings
        .connect(&[Passage {
            id: LinkId(101),
            from: ROAD,
            to: WALL,
            kind: EdgeKind::Ramp,
            a: vec2(0., 1.),
            b: vec2(0., -1.),
        }])
        .unwrap();
    let pass = go(&h.scene(), left, right - left, Mode::Walk(foot));
    assert_eq!(pass.movement.position, right);
    assert_eq!(pass.footing.unwrap().support, WALL);
    let backwards = go(
        &h.scene(),
        right,
        left - right,
        Mode::Walk(pass.footing.unwrap()),
    );
    assert_eq!(backwards.hit.unwrap().source, source(0, 710));
    assert_eq!(backwards.footing.unwrap().support, WALL);
    assert!(backwards.movement.position.x > -expansion().x);
}
