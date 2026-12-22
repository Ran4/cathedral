use super::*;

const BERTRAN: Vec3 = Vec3::new(-249.83671616890533, WALK_Y, -90.96517666516755);
const FIRST: Vec3 = Vec3::new(-251.79866562790767, WALK_Y, -91.05435618603128);

fn body(id: &str) -> Field {
    Field::new(Role::Body, id, 0)
}

fn bertran() -> Character {
    let nav = &map().0;
    let mut actor = character("p001b", "Bertran Rasp", BERTRAN);
    let route = nav.route_nodes(4591, 485).unwrap();
    assert_eq!(&route.nodes[..2], &[4591, 4590]);
    let mut path = nav.offset_route(&route, crate::world::lane_fraction(actor.id()));
    path.remove(0); // 4591 was passed before the capture
    assert_eq!(path.len(), 135);
    assert!(path[0].distance(FIRST) < 1e-8);
    assert_eq!(path[134], Vec3::new(-182.875, WALK_Y, 181.125));
    // Order-sensitive moments of all 135 remaining targets, measured in
    // gang_fore and independently present at offsets 13/12 in P87/P88.
    let moments = path
        .iter()
        .enumerate()
        .fold(Vec3::ZERO, |v, (i, p)| v + *p * (i + 1) as f64);
    assert!((moments.x + 2414142.3073264183).abs() < 1e-6);
    assert!((moments.z - 1096982.8960651527).abs() < 1e-6);
    actor.state.movement = Some(walk(path));
    actor.state.facing_yaw = 1.525373047373319;
    actor
}

fn clear_street(leg: Leg<'_, u32, u32>) -> Result<Passage<u32, u32>, Fault> {
    if !map().0.segment_walkable_exact(leg.from.at, leg.to.at) {
        return Err(Fault::BlockedLeg {
            obstacle: "street mask".into(),
        });
    }
    Ok(Passage::Street)
}

#[test]
fn bertran_keeps_all_135_targets_lane_speed_and_phase_on_final_samples() {
    let nav = &map().0;
    let tangent = (nav.node_point(4590) - nav.node_point(4591)).normalize();
    let right = Vec3::new(-tangent.z, 0.0, tangent.x);
    assert!(((BERTRAN - nav.node_point(4591)).dot(right) - 1.6810901629372195).abs() < 1e-9);
    assert!((BERTRAN.distance(FIRST) - 1.9639752204702237).abs() < 1e-9);
    let actor = bertran();
    let original = actor.state.movement.as_ref().unwrap();
    // Two measured raw samples per profile, the rest a separate analytical
    // surface. This deliberately distinguishes actual XZ from the centreline.
    for (lift, y, next) in [
        (0.0, WALK_Y, WALK_Y),
        (3.739571165073652, 4.6495711650736515, 4.523415569978273),
        (5.587659652667477, 6.497659652667477, 6.291790422249137),
    ] {
        let scene = Survey {
            lift,
            sample: |p, lookup, lift| {
                let mut hit = ordinary(p, lookup, lift)?;
                if p.field.role == Role::Body && lift != 0.0 {
                    let floor = match p.waypoint {
                        None if p.at.x == BERTRAN.x && p.at.z == BERTRAN.z => lift,
                        Some(0) if lift < 5.0 => 3.6134155699782733,
                        Some(0) => 5.381790422249137,
                        _ => lift + 0.01 * p.at.x - 0.02 * p.at.z,
                    };
                    hit.height = Height::Walk { floor };
                }
                Ok(hit)
            },
            passage: clear_street,
            ..Default::default()
        };
        let mut world = street_world();
        world.add_character(actor.clone());
        let (marks, report) = scene.upgrade(&mut world, WALKING).unwrap();
        assert_eq!(report.legs, 135);
        assert_eq!(marks.tracks[&body("p001b")].steps.len(), 135);
        let after = &world.characters["p001b"];
        assert_eq!(after.position_m(), Vec3::new(BERTRAN.x, y, BERTRAN.z));
        assert_eq!(after.facing_yaw(), actor.facing_yaw());
        let mut expected = original.clone();
        for (i, waypoint) in expected.path.iter_mut().enumerate() {
            waypoint.y = if i == 0 {
                next
            } else if lift == 0.0 {
                WALK_Y
            } else {
                (lift + 0.01 * waypoint.x - 0.02 * waypoint.z) + WALK_Y
            };
        }
        assert_eq!(after.state.movement.as_ref(), Some(&expected));
        scene.reread(&mut world, WALKING, &marks);
    }
}

#[test]
fn late_block_or_truncated_bindings_cannot_replace_the_queue() {
    let mut world = street_world();
    world.add_character(bertran());
    let original = world.clone();
    let scene = Survey {
        passage: |leg| {
            if leg.side == Side::Target && leg.end.waypoint == Some(134) {
                return Err(Fault::BlockedLeg {
                    obstacle: "last gate".into(),
                });
            }
            clear_street(leg)
        },
        ..Default::default()
    };
    fault(
        scene.upgrade(&mut world, WALKING),
        Side::Target,
        body("p001b"),
        Some(134),
        Fault::BlockedLeg {
            obstacle: "last gate".into(),
        },
    );
    assert_eq!(world, original);
    let scene = Survey::default();
    let (mut marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
    marks.tracks.get_mut(&body("p001b")).unwrap().steps.pop();
    fault(
        scene.apply(&mut world, &mut Round::new(), WALKING, Some(&marks)),
        Side::Target,
        body("p001b"),
        None,
        Fault::StaleBinding,
    );
}

#[test]
fn marked_routes_sweep_both_directions_even_if_both_ends_are_high_or_low() {
    let nav = &map().0;
    let a = nav.node_point(31);
    let b = nav.node_point(8221);
    assert!(nav.is_walkable(a.x, a.z) && nav.is_walkable(b.x, b.z));
    assert!(!nav.segment_walkable_exact(a, b));
    let court = nav.node_point(nav.baked_node_count() + 38);
    assert_eq!(court, Vec3::new(-180.55, WALK_Y, 25.0));
    assert!(!nav.segment_walkable_exact(court, nav.node_point(7828)));
    assert!(nav.segment_walkable_exact(court, nav.node_point(6833)));
    for lift in [5.3, -5.3, 0.079, 0.081] {
        let scene = Survey {
            lift,
            passage: clear_street,
            ..Default::default()
        };
        for (from, to) in [(a, b), (b, a)] {
            let mut world = street_world();
            let mut actor = character("et7rd", "Tam Rud", from);
            actor.state.movement = Some(walk(vec![from]));
            world.add_character(actor);
            let (marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
            let changed = Vec3::new(to.x, lift + WALK_Y, to.z);
            assert_eq!(crate::off_plane(changed), lift > 0.08);
            world
                .characters
                .get_mut("et7rd")
                .unwrap()
                .state
                .movement
                .as_mut()
                .unwrap()
                .path[0] = changed;
            fault(
                scene.apply(&mut world, &mut Round::new(), WALKING, Some(&marks)),
                Side::Target,
                body("et7rd"),
                Some(0),
                Fault::BlockedLeg {
                    obstacle: "street mask".into(),
                },
            );
        }
    }
}

#[test]
fn zero_leg_wait_patrol_and_independent_intent_survive() {
    let at = Vec3::new(161.125, WALK_Y, 43.125);
    let mut gile = character("b3glc", "Gile Crake", at);
    gile.state.movement = Some(walk(vec![at]));
    let mut renna = character(
        "p005g",
        "Renna Quern",
        Vec3::new(27.68636632244809, WALK_Y, -341.66139322395105),
    );
    let mut movement = walk(vec![Vec3::new(69.875, WALK_Y, -281.625)]);
    // Exercise additional saved fields independently of the real zero leg.
    movement.patrol = Some(crate::Patrol {
        a: "A".into(),
        b: "B".into(),
        heading_to_b: false,
    });
    movement.choke_wait = 2.75;
    renna.state.movement = Some(movement.clone());
    renna.state.intent = Some(crate::TravelIntent {
        target: crate::IntentTarget::Person {
            actor_id: gile.id().clone(),
            last_seen: Vec3::new(-8.625, WALK_Y, -343.375),
            visible: false,
        },
        budget_seconds: 24.0,
        deadline: Some(93.5),
    });
    let mut world = street_world();
    world.add_character(gile);
    world.add_character(renna);
    let scene = Survey::default();
    let (marks, report) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(report.legs, 2);
    let gile = &world.characters["b3glc"];
    assert_eq!(
        gile.state.movement.as_ref().unwrap().path,
        vec![gile.position_m()]
    );
    assert!(gile.state.intent.is_none());
    let renna = &world.characters["p005g"];
    movement.path[0].y = WALK_Y + 3.0;
    assert_eq!(renna.state.movement.as_ref(), Some(&movement));
    let intent = renna.state.intent.as_ref().unwrap();
    assert_eq!((intent.budget_seconds, intent.deadline), (24.0, Some(93.5)));
    let crate::IntentTarget::Person { last_seen, .. } = &intent.target else {
        panic!()
    };
    assert_eq!(*last_seen, Vec3::new(-8.625, WALK_Y + 3.0, -343.375));
    scene.reread(&mut world, WALKING, &marks);
}

#[test]
fn bertran_same_waypoint_distinguishes_volume_and_passage_without_partial_lift() {
    // The branch to 1046 crosses this saved leg 76 mm before target 9.
    // The intersection alone says nothing about a change of support.
    fn reject(side: Side, point: Point<'_>, error: Fault) -> Result<(), Fault> {
        if side == Side::Target && point.waypoint == Some(9) {
            assert_eq!(point.field, &body("p001b"));
            let target = Vec3::new(-286.44866562790764, WALK_Y + 3.0, -92.62935618603129);
            assert!(point.at.distance(target) < 1e-8);
            return Err(error);
        }
        Ok(())
    }

    let mut old = street_world();
    old.add_character(bertran());
    let mut lifted = old.clone();
    let mut scene = Survey {
        passage: clear_street,
        ..Default::default()
    };
    let (marks, report) = scene.upgrade(&mut lifted, WALKING).unwrap();
    assert_eq!(report.legs, 135);
    assert_eq!(marks.tracks[&body("p001b")].steps[9].via, Via::Street);
    let verify = |scene: &Survey, expected: Fault| {
        for (original, saved) in [(&old, None), (&lifted, Some(&marks))] {
            let mut candidate = original.clone();
            let mut round = Round::new();
            fault(
                scene.apply(&mut candidate, &mut round, WALKING, saved),
                Side::Target,
                body("p001b"),
                Some(9),
                expected.clone(),
            );
            assert_eq!(&candidate, original);
            assert_eq!(round, Round::default());
        }
    };
    scene.check = |s, p, _| reject(s, p, Fault::MissingVolume);
    verify(&scene, Fault::MissingVolume);
    scene.check = |s, p, _| reject(s, p, Fault::AmbiguousVolume);
    verify(&scene, Fault::AmbiguousVolume);

    scene.check = Survey::default().check;
    scene.passage = |leg| {
        let via = clear_street(leg)?;
        reject(leg.side, leg.end, Fault::MissingPassage)?;
        Ok(via)
    };
    verify(&scene, Fault::MissingPassage);
    scene.passage = |leg| {
        let via = clear_street(leg)?;
        reject(leg.side, leg.end, Fault::AmbiguousPassage)?;
        Ok(via)
    };
    verify(&scene, Fault::AmbiguousPassage);
}
