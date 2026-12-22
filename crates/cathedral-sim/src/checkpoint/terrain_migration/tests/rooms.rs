use super::*;

const SHOP: &str = "tallage_shop_door";
const STEPS: [usize; 11] = [13, 14, 15, 16, 20, 21, 22, 23, 24, 25, 26];

fn node(local: usize) -> Vec3 {
    let nav = &map().0;
    nav.node_point(nav.baked_node_count() + local)
}

fn osanne(reverse: bool) -> World {
    let mut world = street_world();
    let mut points = STEPS.map(node);
    if reverse {
        points.reverse();
    }
    let mut actor = character("p004s", "Osanne Sedge", points[0]);
    actor.state.movement = Some(walk(points[1..].to_vec()));
    world.add_character(actor);
    world.door_states.insert(SHOP.into(), DoorState::Closed);
    world
}

fn tallage(p: Point<'_>, lookup: Lookup<Binding<u32>>, lift: f64) -> Result<Sample<u32>, Fault> {
    if p.field.role != Role::Body {
        return ordinary(p, lookup, lift);
    }
    let local = (13..=26)
        .find(|&i| (node(i).x, node(i).z) == (p.at.x, p.at.z))
        .ok_or(Fault::MissingSupport)?;
    let surface = match local {
        13 => STREET,
        14..=20 => Surface {
            id: 2,
            layer: Layer::Room,
        },
        21..=22 => Surface {
            id: 3,
            layer: Layer::Stair,
        },
        _ => Surface {
            id: 4,
            layer: Layer::Room,
        },
    };
    Ok(Sample {
        surface,
        height: Height::Walk {
            floor: (node(local).y - WALK_Y) + lift,
        },
    })
}

fn upwards(leg: Leg<'_, u32, u32>) -> Result<Passage<u32, u32>, Fault> {
    let from = leg.from.surface.id;
    let to = leg.to.surface.id;
    if from == to {
        return Ok(Passage::Local);
    }
    if from == 1 && leg.end.doors.get(SHOP) == Some(&DoorState::Locked) {
        return Err(Fault::BlockedLeg {
            obstacle: SHOP.into(),
        });
    }
    let base = from.min(to);
    let id = match leg.prior {
        Lookup::Frozen => base,
        Lookup::Map(old) => {
            assert_eq!(old, Via::Link(base));
            100 + base
        }
        Lookup::Stored(_) => 100 + base,
    };
    // These are one-way authorisations. Reversing the route must fail.
    Ok(Passage::Link {
        id,
        from: base,
        to: base + 1,
    })
}

#[test]
fn osanne_and_lise_keep_named_room_heights_and_directed_links() {
    assert_eq!(node(19), Vec3::new(-193.5, 1.085, 44.3));
    assert!(!map().0.is_walkable(node(19).x, node(19).z));
    let scene = Survey {
        lift: 7.6,
        sample: tallage,
        passage: upwards,
        ..Default::default()
    };
    let mut world = osanne(false);
    world.add_character(character("fl5cp", "Lise Copp", node(19)));
    let (mut marks, report) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(report.legs, 10);
    let osanne = &world.characters["p004s"];
    let path = &osanne.state.movement.as_ref().unwrap().path;
    let body = Field::new(Role::Body, "p004s", 0);
    for (i, &local) in STEPS[1..].iter().enumerate() {
        let expected = node(local);
        assert_eq!((path[i].x, path[i].z), (expected.x, expected.z));
        assert!((path[i].y - expected.y - scene.lift).abs() < 1e-12);
    }
    assert_eq!(marks.tracks[&body].steps[0].via, Via::Link(101));
    assert_eq!(marks.tracks[&body].steps[1].via, Via::Local);
    assert_eq!(marks.tracks[&body].steps[4].via, Via::Link(102));
    assert_eq!(marks.tracks[&body].steps[6].via, Via::Link(103));
    assert!((world.characters["fl5cp"].position_m().y - 8.685).abs() < 1e-12);
    scene.reread(&mut world, WALKING, &marks);
    marks.tracks.get_mut(&body).unwrap().steps[4].via = Via::Link(1);
    fault(
        scene.apply(&mut world, &mut Round::new(), WALKING, Some(&marks)),
        Side::Target,
        body,
        Some(4),
        Fault::StaleBinding,
    );
}

#[test]
fn neither_a_reversed_link_nor_a_local_shortcut_allows_a_layer_change() {
    let field = Field::new(Role::Body, "p004s", 0);
    let scene = Survey {
        sample: tallage,
        passage: upwards,
        ..Default::default()
    };
    fault(
        scene.upgrade(&mut osanne(true), WALKING),
        Side::Frozen,
        field.clone(),
        Some(3),
        Fault::WrongDirection,
    );
    let shortcut = Survey {
        passage: |leg| {
            if leg.side == Side::Target {
                Ok(Passage::Local)
            } else {
                upwards(leg)
            }
        },
        ..scene
    };
    fault(
        shortcut.upgrade(&mut osanne(false), WALKING),
        Side::Target,
        field,
        Some(0),
        Fault::WrongDirection,
    );
}

#[test]
fn loaded_door_controls_both_the_body_and_the_ordered_walk() {
    let scene = Survey {
        sample: tallage,
        passage: upwards,
        ..Default::default()
    };
    let mut world = osanne(false);
    world.door_states.insert(SHOP.into(), DoorState::Locked);
    fault(
        scene.upgrade(&mut world, WALKING),
        Side::Frozen,
        Field::new(Role::Body, "p004s", 0),
        Some(0),
        Fault::BlockedLeg {
            obstacle: SHOP.into(),
        },
    );

    let scene = Survey {
        sample: |p, lookup, lift| {
            if p.field.role != Role::Player {
                return ordinary(p, lookup, lift);
            }
            Ok(Sample {
                surface: Surface {
                    id: 2,
                    layer: Layer::Room,
                },
                height: contact((0.175_f32 + lift as f32) + SKINNED_HALF_Y),
            })
        },
        check: |side, point, _| {
            if point.field.role == Role::Player
                && side == Side::Target
                && point.doors.get(SHOP) != Some(&DoorState::Open)
            {
                return Err(Fault::BlockedVolume {
                    obstacle: SHOP.into(),
                });
            }
            Ok(())
        },
        ..Default::default()
    };
    let mut at = node(14);
    at.y = f64::from(0.175_f32 + SKINNED_HALF_Y);
    let mut player = with_player(at, 0.4);
    player.door_states.insert(SHOP.into(), DoorState::Closed);
    fault(
        scene.upgrade(&mut player, WALKING),
        Side::Target,
        Field::new(Role::Player, "player", 0),
        None,
        Fault::BlockedVolume {
            obstacle: SHOP.into(),
        },
    );
    player.door_states.insert(SHOP.into(), DoorState::Open);
    let (marks, _) = scene.upgrade(&mut player, WALKING).unwrap();
    assert_eq!(player.door_states[SHOP], DoorState::Open);
    player.door_states.insert(SHOP.into(), DoorState::Closed);
    fault(
        scene.apply(&mut player, &mut Round::new(), WALKING, Some(&marks)),
        Side::Target,
        Field::new(Role::Player, "player", 0),
        None,
        Fault::BlockedVolume {
            obstacle: SHOP.into(),
        },
    );
}
