use super::*;

fn tile(origin: Vec2, y: f64, slope: f64) -> StreetSurface {
    let [x, z] = origin.as_dvec2().to_array();
    let ring = [
        [x - 2., z - 2.],
        [x + 2., z - 2.],
        [x + 2., z + 2.],
        [x - 2., z + 2.],
        [x - 2., z - 2.],
    ];
    StreetSurface::build(
        &StreetInput {
            patches: &[Patch {
                id: 1,
                support: ROAD,
                outer: &[EdgeRef::forward(1)],
                holes: &[],
                profile: Profile::Ground,
                spacing_m: 0.75,
            }],
            edges: &[Boundary {
                id: 1,
                xz: &ring,
                kind: EdgeKind::Limit,
            }],
            ..Default::default()
        },
        |[qx, _]| Some([y + (qx - x) * slope, slope, 0.]),
    )
    .unwrap()
}

#[test]
fn same_flight_xyz_below_a_and_b_needs_an_explicit_opening() {
    // 58_bv34_f075. Both raw profiles are constant across the footprint.
    let at = vec3(-16.61, 1.01, 252.658);
    let mut scratch = Scratch::default();
    for y in [11.95, 14.15] {
        let mut h = Host::new(tile(at.xz(), y, 0.), CollisionWorld::default());
        let scene = h.scene();
        assert!(probe(&scene, at, None, &mut scratch).unwrap().is_none());
        assert!(matches!(
            clearance(&scene, at, &mut scratch),
            Err(Fault::UnknownUnderside(_))
        ));
        h.bindings.classify(|_| Below::Solid);
        let mass = h.scene();
        assert!(matches!(
            clearance(&mass, at, &mut scratch),
            Err(Fault::Occupied(Source::Surface(_)))
        ));
        assert!(matches!(
            solve(
                &mass,
                Motion {
                    at,
                    delta: Vec3::Y,
                    mode: Mode::Fly
                },
                &mut scratch
            ),
            Err(Fault::Occupied(Source::Surface(_)))
        ));
        assert!(matches!(
            locate(&mass, at, None, &mut scratch),
            Err(Fault::Occupied(_))
        ));
        let from = at - Vec3::X * 3.;
        let wall = go(&mass, from, Vec3::X * 3., Mode::Fly);
        assert!(
            matches!(wall.hit,Some(Contact{source:Source::Surface(_),normal,..}) if normal.x < -0.99)
        );
        near(
            wall.movement.position.x,
            at.x - 2. - expansion().x,
            0.000006,
        );
        clearance(&mass, wall.movement.position, &mut scratch).unwrap();

        h.bindings.classify(|_| Below::Open);
        let open = h.scene();
        clearance(&open, at, &mut scratch).unwrap();
        assert!(matches!(
            locate(&open, at, None, &mut scratch),
            Err(Fault::MissingSupport)
        ));
        let pass = go(&open, from, Vec3::X * 3., Mode::Fly);
        assert!(pass.hit.is_none() && pass.footing.is_none());
        near(pass.movement.position.x, at.x, 0.000002);
        let up = go(&open, at, Vec3::Y * 20., Mode::Fly);
        assert_eq!(up.movement.position.y, y as f32 - expansion().y);
        assert_eq!(up.hit.unwrap().normal, Vec3::NEG_Y);
    }
    let flat = Host::new(tile(at.xz(), 0., 0.), CollisionWorld::default());
    clearance(&flat.scene(), at, &mut scratch).unwrap();
}

#[test]
fn mass_occupies_even_one_bit_at_the_corner_only() {
    // XZ triangle clipping widens the delivered f32 coordinates to f64.
    // Choose a zero border so that tangency itself is exactly representable.
    let mut h = Host::new(tile(vec2(2., 2.), 12., 0.), CollisionWorld::default());
    h.bindings.classify(|_| Below::Solid);
    let scene = h.scene();
    let mut scratch = Scratch::default();
    let edge = -expansion().x;
    let inside = edge.next_up();
    for x in [edge.next_down(), edge] {
        clearance(&scene, vec3(x, 1., inside), &mut scratch).unwrap();
    }
    assert!(matches!(
        clearance(&scene, vec3(inside, 1., inside), &mut scratch),
        Err(Fault::Occupied(Source::Surface(_)))
    ));
    // The full solid extends down past both the old ground and zero.
    assert!(matches!(
        clearance(&scene, vec3(inside, -25., inside), &mut scratch),
        Err(Fault::Occupied(Source::Surface(_)))
    ));
}

#[test]
fn real_open_underside_has_a_body_limit_and_both_sides_of_the_limit_are_strict() {
    for base in [-12., 0., 16.4] {
        let mut world = CollisionWorld::default();
        world.add_box(vec3(-2., base - 0.2, -2.), vec3(2., base, 2.));
        let mut h = Host::new(tile(Vec2::ZERO, f64::from(base) + 4., -0.125), world);
        h.bind(Collider::Box(0), 100, Some(DECK));
        h.bindings.classify(|_| Below::Open);
        let scene = h.scene();
        let mut scratch = Scratch::default();
        let bottom = column(&scene, Vec2::ZERO, DECK, &mut scratch).unwrap();
        let ceiling = bottom.below.unwrap();
        near(
            ceiling,
            base + 4. - 0.125 * expansion().x - expansion().y,
            0.000003,
        );
        let flight = centre(Vec2::ZERO, ceiling.next_down());
        let Location::Air {
            column: air,
            fall_m,
        } = locate(&scene, flight, Some(DECK), &mut scratch).unwrap()
        else {
            panic!()
        };
        assert_eq!(air.below, Some(ceiling));
        assert_eq!(
            fall_m,
            f64::from(flight.y) - f64::from(bottom.standing.body_y)
        );
        clearance(&scene, centre(Vec2::ZERO, ceiling), &mut scratch).unwrap();
        assert!(matches!(
            clearance(&scene, centre(Vec2::ZERO, ceiling.next_up()), &mut scratch),
            Err(Fault::Occupied(Source::Surface(_)))
        ));
        let upper = column(&scene, Vec2::ZERO, ROAD, &mut scratch).unwrap();
        assert!(upper.below.is_none());
        assert!(upper.standing.body_y > base + 4. + expansion().y);

        h.bindings.classify(|_| Below::Solid);
        assert!(matches!(
            column(&h.scene(), Vec2::ZERO, DECK, &mut scratch),
            Err(Fault::Occupied(Source::Surface(_)))
        ));
    }
}

#[test]
fn ilse_centre_only_lift_penetrates_even_when_the_centre_ray_is_clear() {
    // Analytical controls matching the measured centre and high end under
    // 642_ilse_samtal_b. These are not a claim about a final city mesh.
    let q = vec2(15.743891, 199.90707);
    let mut scratch = Scratch::default();
    for (mid, high, centre_y, miss) in [
        (14.079636716462135, 14.10859778450133, 14.981638, 0.02896023),
        (16.466462856923567, 16.50060493758387, 17.368464, 0.03414154),
    ] {
        let slope = (high - mid) / f64::from(expansion().x);
        let mut h = Host::new(tile(q, mid, slope), CollisionWorld::default());
        h.bindings.classify(|_| Below::Solid);
        let scene = h.scene();
        let point = scene
            .street
            .point_on(ROAD, q.as_dvec2().to_array())
            .unwrap();
        near(point.world_y as f32, mid as f32, 0.000002);
        let body = column(&scene, q, ROAD, &mut scratch).unwrap().standing;
        near(body.body_y - centre_y, miss, 0.000004);
        assert!(matches!(
            clearance(&scene, centre(q, centre_y), &mut scratch),
            Err(Fault::Occupied(_))
        ));
        clearance(&scene, centre(q, body.body_y), &mut scratch).unwrap();
    }
}

#[test]
fn same_xz_named_layers_have_one_mass_and_a_separate_open_underside() {
    let lower = [[-4., -4.], [4., -4.], [4., 4.], [-4., 4.], [-4., -4.]];
    let upper = [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.], [-2., -2.]];
    for y in [-12., 0.8, 16.4] {
        let surface = StreetSurface::build(
            &StreetInput {
                patches: &[
                    Patch {
                        id: 1,
                        support: ROAD,
                        outer: &[EdgeRef::forward(1)],
                        holes: &[],
                        profile: Profile::Ground,
                        spacing_m: 1.,
                    },
                    Patch {
                        id: 2,
                        support: DECK,
                        outer: &[EdgeRef::forward(2)],
                        holes: &[],
                        profile: Profile::Level { world_y: y + 4. },
                        spacing_m: 0.8,
                    },
                ],
                edges: &[
                    Boundary {
                        id: 1,
                        xz: &lower,
                        kind: EdgeKind::Limit,
                    },
                    Boundary {
                        id: 2,
                        xz: &upper,
                        kind: EdgeKind::Limit,
                    },
                ],
                ..Default::default()
            },
            |_| Some([y, 0., 0.]),
        )
        .unwrap();
        let mut h = Host::new(surface, CollisionWorld::default());
        h.bindings.classify(|id| {
            if h.street.triangles()[id as usize].support == ROAD {
                Below::Solid
            } else {
                Below::Open
            }
        });
        let scene = h.scene();
        let mut scratch = Scratch::default();
        for support in [ROAD, DECK] {
            let at = vec2(-1., 0.5);
            let start = column(&scene, at, support, &mut scratch).unwrap();
            let pos = centre(at, start.standing.body_y);
            let walk = go(
                &scene,
                pos,
                vec3(2., -0.002, -1.),
                Mode::Walk(start.standing.footing),
            );
            assert_eq!(walk.movement.position, pos + vec3(2., 0., -1.));
            assert_eq!(walk.footing.unwrap().support, support);
            let other = if support == ROAD { DECK } else { ROAD };
            assert!(
                matches!(locate(&scene,walk.movement.position,Some(other),&mut scratch),
                Err(Fault::WrongSupport{expected,found}) if expected == other && found==support)
            );
        }
        let below = vec3(0., y as f32 - 5., 0.);
        assert!(
            matches!(clearance(&scene,below,&mut scratch),Err(Fault::Occupied(Source::Surface(id))) if scene.street.triangles()[id as usize].support==ROAD)
        );
        let air = vec3(0., y as f32 + 2., 0.);
        clearance(&scene, air, &mut scratch).unwrap();
        let Location::Air {
            column: interval, ..
        } = locate(&scene, air, None, &mut scratch).unwrap()
        else {
            panic!()
        };
        assert_eq!(interval.standing.footing.support, ROAD);
        assert_eq!(interval.below, Some((y + 4.) as f32 - expansion().y));
    }
}

const RIVER_X: f32 = -353.5;

// The controller's active River blocker. The independently animated oak
// beam and its sound are not a second collision box or a second lift.
fn river_blocker(y: f32) -> SolidBox {
    let at = vec3(RIVER_X, y + 3.6, -94.5);
    let half = vec3(0.52, 3.6, 16.5);
    SolidBox {
        min: at - half,
        max: at + half,
    }
}

#[test]
fn river_fixed_ticks_retain_changing_faces_and_release_the_active_gate_both_ways() {
    use crate::controller::{self, ControllerInput, PlayerController};
    use bevy::time::{Fixed, Time};
    // Isolate N and the fitted River station shared by A and B. The host
    // tests the complete corridor and the timing of the physical mechanism.
    for y in [0., 0.8] {
        let q = vec2(RIVER_X, -94.625);
        let mut h = Host::new(tile(q, f64::from(y), 0.), CollisionWorld::default());
        h.bindings.classify(|_| Below::Solid);
        for sign in [1., -1.] {
            let mut clock = Time::<Fixed>::from_hz(controller::FIXED_HZ);
            let mut player = PlayerController {
                grounded: true,
                yaw: 0.,
                ..Default::default()
            };
            let input = ControllerInput {
                movement: vec2(sign, 0.),
                ..Default::default()
            };
            let mut scratch = Scratch::default();
            let start = q - Vec2::X * (1.375 * sign);
            let initial = column(&h.scene(), start, ROAD, &mut scratch)
                .unwrap()
                .standing;
            let mut foot = initial.footing;
            let mut at = centre(start, initial.body_y);
            let mut changed = false;
            let mut stopped = false;
            let mut crossed = false;
            for tick in 0..96 {
                clock.advance_by(clock.timestep());
                let dt = clock.delta_secs();
                controller::update_walking_velocity(&mut player, &input, dt);
                let delta = controller::tethered_delta(at, player.velocity * dt, None);
                h.bindings.clear_active();
                let active = (!stopped).then(|| river_blocker(y));
                if active.is_some() {
                    h.bind(Collider::Active(0), 1002, None);
                }
                let scene = Scene {
                    active: active.as_slice(),
                    ..h.scene()
                };
                let out = solve(
                    &scene,
                    Motion {
                        at,
                        delta,
                        mode: Mode::Walk(foot),
                    },
                    &mut scratch,
                )
                .unwrap();
                out.movement.contacts.clip_velocity(&mut player.velocity);
                player.grounded = out.movement.contacts.ground;
                assert!(player.grounded && player.velocity.y == 0., "{tick} {out:?}");
                player.coyote_remaining = controller::COYOTE_SECONDS;
                at = out.movement.position;
                let next = out.footing.unwrap();
                assert_eq!(next.support, ROAD);
                changed |= next.bearing != foot.bearing;
                foot = next;
                assert_eq!(at.y, initial.body_y);
                clearance(&scene, at, &mut scratch).unwrap();
                assert_eq!(contact(&scene, at, Some(ROAD)).standing.body_y, at.y);
                if let Some(hit) = out.hit {
                    assert!(!stopped);
                    assert_eq!(
                        hit.source,
                        Source::Solid(Collider::Active(0), Some(SolidId(1002)))
                    );
                    assert_eq!(player.velocity.x, 0.);
                    let edge = if sign > 0. {
                        river_blocker(y).min.x - expansion().x
                    } else {
                        river_blocker(y).max.x + expansion().x
                    };
                    assert_eq!(at.x, edge);
                    stopped = true;
                }
                if (at.x - RIVER_X) * sign >= 1.375 {
                    crossed = true;
                    break;
                }
            }
            assert!(stopped && crossed && changed, "{at:?} {sign} {foot:?}");
        }
    }
}

#[test]
fn river_side_hidden_from_centre_ray_distinguishes_tangent_and_one_bit_inside() {
    // Isolate the edge of the active box from the flank for this control.
    let gate = [river_blocker(0.8)];
    let edge = gate[0].min.z - expansion().z;
    let q = vec2(RIVER_X, edge);
    let mut h = Host::new(tile(q, 0.8, 0.), CollisionWorld::default());
    h.bindings.classify(|_| Below::Solid);
    h.bind(Collider::Active(0), 1002, None);
    let scene = Scene {
        active: &gate,
        ..h.scene()
    };
    let mut scratch = Scratch::default();
    let source = Source::Solid(Collider::Active(0), Some(SolidId(1002)));
    for z in [edge.next_down(), edge, edge.next_up()] {
        assert!(z < gate[0].min.z);
        let start = vec2(RIVER_X - 1.375, z);
        let s = column(&scene, start, ROAD, &mut scratch).unwrap().standing;
        let at = centre(start, s.body_y);
        let out = go(&scene, at, vec3(2.75, -0.002, 0.), Mode::Walk(s.footing));
        let in_door = vec3(RIVER_X, at.y, z);
        if z > edge {
            assert_eq!(out.hit.unwrap().source, source);
            assert_eq!(out.movement.position.x, gate[0].min.x - expansion().x);
            assert_eq!(
                clearance(&scene, in_door, &mut scratch),
                Err(Fault::Occupied(source))
            );
        } else {
            assert!(out.hit.is_none() && out.movement.position.x == RIVER_X + 1.375);
            clearance(&scene, in_door, &mut scratch).unwrap();
        }
    }
}
