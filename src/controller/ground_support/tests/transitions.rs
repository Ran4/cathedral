use super::*;

fn joined(kind: EdgeKind, rise: f64, reverse: bool, base: f64) -> StreetSurface {
    let seam = kind == EdgeKind::Seam;
    let shared = [[0., -4.], [0., 4.]];
    let east = [shared[1], [-6., 4.], [-6., -4.], shared[0]];
    let west = [shared[0], [6., -4.], [6., 4.], shared[1]];
    let edges = [
        edge(1, &shared, kind),
        edge(2, &east, EdgeKind::Limit),
        edge(3, &west, EdgeKind::Limit),
        edge(4, &shared, kind),
    ];
    let a = [EdgeRef::forward(1), EdgeRef::forward(2)];
    let b = [
        EdgeRef::reversed(if seam { 1 } else { 4 }),
        EdgeRef::forward(3),
    ];
    let links = [
        Link {
            id: LinkId(8),
            from: ROAD,
            from_edge: EdgeRef::forward(1),
            to: DECK,
            to_edge: EdgeRef::forward(4),
        },
        Link {
            id: LinkId(9),
            from: DECK,
            from_edge: EdgeRef::forward(4),
            to: ROAD,
            to_edge: EdgeRef::forward(1),
        },
    ];
    let right = if seam {
        patch(2, ROAD, &b, 0.625)
    } else {
        Patch {
            profile: Profile::Level {
                world_y: base + rise,
            },
            ..patch(2, DECK, &b, 0.625)
        }
    };
    StreetSurface::build(
        &StreetInput {
            patches: &[patch(1, ROAD, &a, 2.), right],
            edges: if seam { &edges[..3] } else { &edges },
            links: if seam {
                &[]
            } else if reverse {
                &links
            } else {
                &links[..1]
            },
            pads: &[],
        },
        |q| Some(if seam { slope(q) } else { [base, 0., 0.] }),
    )
    .unwrap()
}

#[test]
fn oblique_downhill_seam_is_reversible_and_invariant_to_splitting() {
    let f = Fixture::new(
        joined(EdgeKind::Seam, 0., false, 0.),
        CollisionWorld::default(),
    );
    let scene = f.scene();
    let a = vec2(4., -2.5);
    let b = vec2(-4., 2.5);
    let start = Pose::on(&scene, a, ROAD);
    let direct = start.to(&scene, b);
    let mut next = start;
    let mut scratch = Scratch::default();
    let mut switched = 0;
    for k in 1..=160 {
        let q = a.lerp(b, k as f32 / 160.);
        let out = next.walk(&scene, q - next.at.xz(), &mut scratch);
        let at = out.movement.position;
        let foot = out
            .footing
            .unwrap_or_else(|| panic!("lost seam at {q:?} tick {k} {out:?}"));
        assert_eq!(at.xz(), q);
        assert!(at.y < next.at.y && out.movement.contacts.ground);
        assert_eq!(foot.support, ROAD);
        assert!(foot.via.is_none() && out.hit.is_none(), "{next:?} {out:?}");
        switched += usize::from(next.foot.bearing != foot.bearing);
        let analytic = slope(q.as_dvec2().to_array())[0] + 0.06 * f64::from(expansion().x);
        near(at.y, analytic as f32 + expansion().y, 0.000002);
        near(
            at.y,
            footprint::oracle(&f.street, ROAD, q).unwrap(),
            0.000001,
        );
        next = Pose { at, foot };
    }
    assert!(switched > 5);
    assert_eq!(next.at, direct.at);
    assert_eq!(next.to(&scene, a).at, start.at);
    assert_eq!(start.to(&scene, a).at, start.at);
}

#[test]
fn speed_friction_and_rest_survive_the_new_vertical_motion() {
    let f = Fixture::new(
        tile(&rectangle([-8., -8.], [8., 8.]), 1., slope),
        CollisionWorld::default(),
    );
    let scene = f.scene();
    for running in [false, true] {
        let speed = if running {
            controller::RUN_SPEED
        } else {
            controller::WALK_SPEED
        };
        let direction = vec2(-0.8, 0.6);
        let mut player = controller::PlayerController {
            grounded: true,
            velocity: centre(direction * speed, 0.),
            yaw: 0.,
            ..Default::default()
        };
        let mut pose = Pose::on(&scene, vec2(2., -1.), ROAD);
        let mut scratch = Scratch::default();
        let mut braking = pose.at.xz();
        for tick in 0..260 {
            let input = controller::ControllerInput {
                movement: if tick < 40 {
                    vec2(direction.x, -direction.y)
                } else {
                    Vec2::ZERO
                },
                running,
                ..Default::default()
            };
            if tick == 40 {
                braking = pose.at.xz();
            }
            controller::update_walking_velocity(&mut player, &input, DT);
            let d = player.velocity * DT;
            let out = checked(
                &scene,
                Motion {
                    at: pose.at,
                    delta: d,
                    mode: Mode::Walk(pose.foot),
                },
                &mut scratch,
            );
            let result = out.movement;
            assert_eq!(result.position.xz(), (pose.at + d).xz(), "{tick} {out:?}");
            result.contacts.clip_velocity(&mut player.velocity);
            player.grounded = result.contacts.ground;
            assert!(player.grounded && player.velocity.y == 0., "{tick} {out:?}");
            if tick < 40 {
                near(player.horizontal_speed(), speed, 0.00001);
                assert!(result.position.y < pose.at.y + GRAVITY_STEP);
            }
            pose = Pose {
                at: result.position,
                foot: out.footing.unwrap(),
            };
        }
        near((pose.at.xz() - braking).length(), 14. * speed * DT, 0.00003);
        assert!(player.horizontal_speed() < 0.00001);
        assert_eq!(pose.at, pose.to(&scene, pose.at.xz()).at);
    }
}

#[test]
fn named_steps_need_a_swept_opening_a_direction_and_free_headroom() {
    for base in [-7., 0., 6., 17.] {
        for (kind, rise, pass) in [
            (EdgeKind::Stair, 0.175, true),
            (EdgeKind::Stair, 0.22, true),
            (EdgeKind::Threshold, 0.205, true),
            (EdgeKind::Stair, 0.221, false),
            (EdgeKind::Threshold, 0.328, false),
        ] {
            let f = Fixture::new(joined(kind, rise, false, base), CollisionWorld::default());
            let scene = f.scene();
            let a = Pose::on(&scene, vec2(-0.41, 0.1), ROAD);
            let out = a.walk(&scene, vec2(0.10, 0.), &mut Scratch::default());
            let foot = out.footing.unwrap();
            if pass {
                assert_eq!(foot.support, DECK);
                assert_eq!(foot.via, Some(LinkId(8)));
                near(out.movement.position.y - a.at.y, rise as f32, 0.000003);
                let top = Pose {
                    at: out.movement.position,
                    foot,
                }
                .to(&scene, vec2(0.7, 0.1));
                assert_eq!(top.foot.via, None);
                let back = top.walk(&scene, vec2(-1., 0.), &mut Scratch::default());
                assert_eq!(back.footing.unwrap().support, DECK);
                assert!(matches!(
                    back.hit,
                    Some(Contact {
                        source: Source::Edge(_),
                        ..
                    })
                ));
                near(back.movement.position.x, expansion().x, 0.000001);
            } else {
                assert_eq!(foot.support, ROAD);
                assert!(out.movement.contacts.blocked_x);
                near(out.movement.position.x, -expansion().x, 0.000001);
            }
        }
        let mut low = CollisionWorld::default();
        low.add_box(
            vec3(-1., base as f32 + 1.94, -1.),
            vec3(1., base as f32 + 2.2, 1.),
        );
        let lintel = Fixture::new(joined(EdgeKind::Threshold, 0.175, true, base), low);
        let scene = lintel.scene();
        let start = Pose::on(&scene, vec2(-0.41, 0.), ROAD);
        let out = start.walk(&scene, vec2(0.1, 0.), &mut Scratch::default());
        assert_eq!(out.footing.unwrap().support, ROAD);
        near(out.movement.position.x, -expansion().x, 0.000001);
    }
}

#[test]
fn coplanar_one_way_link_does_not_imply_return_or_vertical_teleportation() {
    let f = Fixture::new(
        joined(EdgeKind::Ramp, 0., false, 4.),
        CollisionWorld::default(),
    );
    let scene = f.scene();
    let a = Pose::on(&scene, vec2(-0.8, 0.2), ROAD);
    let b = a.to(&scene, vec2(0.8, 0.2));
    assert_eq!(b.foot.support, DECK);
    let back = b.walk(&scene, vec2(-1.6, 0.), &mut Scratch::default());
    near(back.movement.position.x, expansion().x, 0.000001);
    assert_eq!(back.footing.unwrap().support, DECK);
    let up = checked(
        &scene,
        Motion {
            at: b.at,
            mode: Mode::Walk(b.foot),
            delta: Vec3::Y * 3.,
        },
        &mut Scratch::default(),
    );
    assert_eq!(up.movement.position, b.at);
    let at = centre(Vec2::ZERO, b.at.y);
    assert!(matches!(
        probe(&scene, at, None, &mut Scratch::default()),
        Err(Fault::Ambiguous(..))
    ));
    assert_eq!(Pose::at(&scene, at, ROAD).foot.support, ROAD);
    assert_eq!(Pose::at(&scene, at, DECK).foot.support, DECK);
}

#[test]
fn a_thin_wall_is_swept_and_the_slide_resamples_the_sloping_street() {
    let ring = rectangle([-8., -8.], [8., 8.]);
    let mut world = CollisionWorld::default();
    world.add_box(vec3(-0.02, 0., -2.), vec3(0.02, 9., 2.));
    let mut f = Fixture::new(tile(&ring, 0.75, slope), world);
    f.bind(Collider::Box(0), 11, None);
    let scene = f.scene();
    let start = Pose::on(&scene, vec2(-1., -1.), ROAD);
    let out = start.walk(&scene, vec2(2., 2.), &mut Scratch::default());
    let end = out.movement.position;
    near(end.x, -0.02 - expansion().x, 0.000001);
    near(end.z, 1., 0.000001);
    near(
        end.y,
        footprint::oracle(&f.street, ROAD, end.xz()).unwrap(),
        0.000001,
    );
    let hit = out.hit.unwrap();
    near(hit.time, 0.314, 0.000002);
    assert_eq!(
        hit.source,
        Source::Solid(Collider::Box(0), Some(SolidId(11)))
    );
    assert!(out.movement.contacts.blocked_x && out.movement.contacts.ground);
    let mut velocity = vec3(8., -1., 2.);
    out.movement.contacts.clip_velocity(&mut velocity);
    assert_eq!(velocity, vec3(0., 0., 2.));
}

#[test]
fn rotating_a_prism_preserves_its_oblique_slide_and_legacy_tie_order() {
    let mut world = CollisionWorld::default();
    world.add_convex_prism(&[[-1., 0.], [0., -1.], [1., 0.], [0., 1.]], 0., 3.);
    let mut f = Fixture::new(plane(0.), world);
    f.bind(Collider::Prism(0), 45, None);
    let scene = f.scene();
    let start = Pose::on(&scene, vec2(-2.4, -0.8), ROAD);
    let d = vec3(4.8, 0., 0.);
    let old = legacy(&scene, start.at, d, false);
    let out = start.walk(&scene, d.xz(), &mut Scratch::default());
    let c = out.hit.unwrap();
    assert_eq!(
        c.source,
        Source::Solid(Collider::Prism(0), Some(SolidId(45)))
    );
    assert!(c.normal.x < -0.7 && c.normal.z < -0.7);
    assert!(
        out.movement.position.distance(old.position) < 0.00001,
        "{out:?} {old:?}"
    );
    assert!(out.movement.position.z < -1.8);
}

#[test]
fn invalid_bindings_have_faults_and_no_flat_recovery() {
    let mut f = Fixture::new(plane(4.), CollisionWorld::default());
    assert!(matches!(
        f.bindings.bind(
            Collider::Box(0),
            Owner {
                id: SolidId(1),
                support: Some(ROAD)
            }
        ),
        Err(Fault::UnknownCollider(_))
    ));
    let pose = Pose::on(&f.scene(), Vec2::ZERO, ROAD);
    let stale = Footing {
        bearing: Face::Triangle(u32::MAX),
        ..pose.foot
    };
    let motion = Motion {
        at: pose.at,
        mode: Mode::Walk(stale),
        delta: Vec3::X,
    };
    assert!(matches!(
        solve(&f.scene(), motion, &mut Scratch::default()),
        Err(Fault::UnknownFooting(_))
    ));
    assert!(matches!(
        solve(
            &f.scene(),
            Motion {
                delta: Vec3::NAN,
                ..motion
            },
            &mut Scratch::default()
        ),
        Err(Fault::NonFinite)
    ));
    f.world.add_box(vec3(1., 0., 1.), vec3(2., 8., 2.));
    assert!(matches!(
        solve(&f.scene(), motion, &mut Scratch::default()),
        Err(Fault::StaleWorld)
    ));
}

#[test]
fn the_rear_edge_exactly_tangent_at_tick_end_hands_over_with_direction() {
    let f = Fixture::new(
        joined(EdgeKind::Ramp, 0., true, 0.),
        CollisionWorld::default(),
    );
    let scene = f.scene();
    for (from, to, sign) in [(ROAD, DECK, 1.), (DECK, ROAD, -1.)] {
        let start = Pose::on(&scene, vec2(0., 0.25), from);
        let end = start.to(&scene, vec2(sign * expansion().x, 0.25));
        assert_eq!(end.foot.support, to);
        assert!(end.foot.via.is_none());
        assert_eq!(end.to(&scene, end.at.xz()).foot, end.foot);
    }
}

#[test]
fn the_street_grade_mark_is_diagnostic_and_the_tether_still_precedes_the_wall() {
    let mut world = CollisionWorld::default();
    world.add_box(vec3(0., 3., -4.), vec3(0.01, 12., 4.));
    let f = Fixture::new(
        tile(&rectangle([-8., -8.], [8., 8.]), 1., |[x, _]| {
            [6. + 0.18 * x, 0.18, 0.]
        }),
        world,
    );
    let scene = f.scene();
    let start = Pose::on(&scene, vec2(-2., 0.), ROAD);
    let mut scratch = Scratch::default();
    let delta =
        controller::tethered_delta(start.at, vec3(5., GRAVITY_STEP, 0.), Some((start.at, 1.)));
    let out = checked(
        &scene,
        Motion {
            at: start.at,
            mode: Mode::Walk(start.foot),
            delta,
        },
        &mut scratch,
    );
    assert!(out.hit.is_none() && out.movement.contacts.ground);
    assert_eq!(out.movement.position.xz(), (start.at + delta).xz());
    assert!(scratch.stats.street_over_012 && !scratch.stats.ramp_over_016);
    let pulled =
        controller::tethered_delta(start.at, Vec3::ZERO, Some((start.at + Vec3::X * 6., 1.)));
    let out = checked(
        &scene,
        Motion {
            at: start.at,
            mode: Mode::Walk(start.foot),
            delta: pulled,
        },
        &mut scratch,
    );
    near(out.movement.position.x, -expansion().x, 0.000001);
    assert!(out.movement.contacts.blocked_x);
}

#[test]
fn a_link_later_in_the_sweep_cannot_authorize_an_unrelated_earlier_riser() {
    let mut world = CollisionWorld::default();
    world.add_box(vec3(0., 0., -2.), vec3(4., 0.175, 2.));
    let mut f = Fixture::new(plane(0.), world);
    f.bind(Collider::Box(0), 100, Some(DECK));
    for (x, allowed) in [(0.8, false), (0., true)] {
        f.bindings
            .connect(&[Passage {
                id: LinkId(1),
                from: ROAD,
                to: DECK,
                kind: EdgeKind::Stair,
                a: vec2(x, 1.),
                b: vec2(x, -1.),
            }])
            .unwrap();
        let scene = f.scene();
        let start = Pose::on(&scene, vec2(-1., 0.25), ROAD);
        let out = start.walk(&scene, Vec2::X * 2., &mut Scratch::default());
        assert_eq!(
            out.footing.unwrap().support,
            if allowed { DECK } else { ROAD }
        );
        near(
            out.movement.position.x,
            if allowed { 1. } else { -expansion().x },
            0.000001,
        );
    }
}
