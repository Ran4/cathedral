use super::*;

const P87: Vec3 = Vec3::new(35.150001525878906, 5.101999759674072, -166.89999389648438);
const P88: Vec3 = Vec3::new(33.25, 7.357000350952148, -171.16799926757812);
const Z_BITS: u32 = 0xc32b_2b02;

fn player() -> Field {
    Field::new(Role::Player, "player", 0)
}

fn bellfoot(
    point: Point<'_>,
    lookup: Lookup<Binding<u32>>,
    lift: f64,
) -> Result<Sample<u32>, Fault> {
    if point.field.role != Role::Player {
        return ordinary(point, lookup, lift);
    }
    // Independent measured full-footprint contacts, not a reconstruction
    // of the controller. Physical step indices are zero-based.
    let (id, layer, top) = match (point.at.z as f32).to_bits() {
        0xc326_e666 => (87, Layer::Deck, 4.20_f32),
        0xc32b_2b01 | Z_BITS => (10, Layer::Stair, 6.455),
        0xc32b_2b03 => (11, Layer::Stair, 6.66),
        _ => return Err(Fault::MissingSupport),
    };
    let rest = (top + lift as f32) + SKINNED_HALF_Y;
    let max = if id == 10 && lift == 0.0 {
        f32::from_bits(rest.to_bits() + 1)
    } else {
        rest
    };
    Ok(Sample {
        surface: Surface { id, layer },
        height: Height::Contact {
            rest,
            min: rest,
            max,
        },
    })
}

#[test]
fn p87_deck_and_p88_step_ten_survive_flat_a_b_and_two_reads() {
    let nav = &map().0;
    assert!(!nav.is_walkable(P87.x, P87.z));
    assert!(nav.is_walkable(P88.x, P88.z));
    assert_eq!((P88.z as f32).to_bits(), Z_BITS);
    // Flat and two local rigid translations using the raw plateau levels.
    // These are comparison cases, not a decision on the finished deck.
    for (lift, deck_y, stair_y) in [
        (0.0, P87.y, P88.y),
        (14.35, 19.45199966430664, 21.707000732421875),
        (17.10, 22.20199966430664, 24.457000732421875),
    ] {
        let scene = Survey {
            lift,
            sample: bellfoot,
            ..Default::default()
        };
        for (at, yaw, pitch, id, layer, expected) in [
            (
                P87,
                0.9948376417160034,
                -0.29670596,
                87,
                Layer::Deck,
                deck_y,
            ),
            (
                P88,
                f64::from(std::f32::consts::PI),
                -0.4886922,
                10,
                Layer::Stair,
                stair_y,
            ),
        ] {
            let pose = HostPose {
                pitch,
                flying: false,
            };
            let mut world = with_player(at, yaw);
            let (marks, report) = scene.upgrade(&mut world, pose).unwrap();
            assert_eq!(report.mode, Mode::UpgradeV8);
            let actor = &world.characters["player"];
            assert_eq!(actor.position_m(), Vec3::new(at.x, expected, at.z));
            assert_eq!(actor.facing_yaw().to_bits(), yaw.to_bits());
            assert_eq!(
                marks.tracks[&player()].start,
                Binding::On(Surface { id, layer })
            );
            scene.reread(&mut world, pose, &marks);
            scene.reread(&mut world, pose, &marks);
        }
    }
}

#[test]
fn p88_tangent_and_adjacent_floats_do_not_snap_to_centre_or_higher_step() {
    let z = f32::from_bits(Z_BITS);
    let tangent = -171.52_f32 + (0.35_f32 + 0.002);
    assert_eq!(tangent.to_bits(), Z_BITS);
    assert!(z > -171.20 && z < -170.88); // centre is on step 9
    let scene = Survey {
        lift: 14.35,
        sample: bellfoot,
        ..Default::default()
    };
    let mut at = P88;
    at.z = f64::from(f32::from_bits(Z_BITS - 1));
    let mut upper_z = with_player(at, 0.0);
    let (marks, _) = scene.upgrade(&mut upper_z, WALKING).unwrap();
    assert_eq!(
        marks.tracks[&player()].start,
        Binding::On(Surface {
            id: 10,
            layer: Layer::Stair
        })
    );
    at.z = f64::from(f32::from_bits(Z_BITS + 1));
    assert!(at.z < P88.z);
    let mut lower_z = with_player(at, 0.0);
    fault(
        scene.upgrade(&mut lower_z, WALKING),
        Side::Frozen,
        player(),
        None,
        Fault::WrongHeight,
    );
    assert_eq!(lower_z.characters["player"].position_m(), at);
    at.y = f64::from(6.66_f32 + SKINNED_HALF_Y);
    let (marks, _) = scene.upgrade(&mut with_player(at, 0.0), WALKING).unwrap();
    assert_eq!(
        marks.tracks[&player()].start,
        Binding::On(Surface {
            id: 11,
            layer: Layer::Stair
        })
    );
}

#[test]
fn tallage_conflicting_contact_and_missing_support_are_distinct() {
    let edge = (26.16_f32 - 0.03) - (0.35 + 0.002);
    let z = f32::from_bits(0x41ce_3959);
    assert!(z > edge && z <= edge + 1e-6);
    let at = Vec3::new(-180.55, f64::from(SKINNED_HALF_Y), f64::from(z));
    let scene = Survey {
        sample: |point, lookup, lift| {
            let hit = ordinary(point, lookup, lift)?;
            if point.field.role != Role::Player {
                return Sample::unique([hit, hit]);
            }
            let step = Sample {
                surface: Surface {
                    id: 2,
                    layer: Layer::Stair,
                },
                ..hit
            };
            Sample::unique([hit, step])
        },
        ..Default::default()
    };
    fault(
        scene.upgrade(&mut with_player(at, 0.0), WALKING),
        Side::Frozen,
        player(),
        None,
        Fault::AmbiguousSupport,
    );
    let missing = Survey {
        sample: |p, l, h| {
            if p.field.role == Role::Player {
                Sample::unique([])
            } else {
                ordinary(p, l, h)
            }
        },
        ..scene
    };
    fault(
        missing.upgrade(&mut with_player(at, 0.0), WALKING),
        Side::Frozen,
        player(),
        None,
        Fault::MissingSupport,
    );
}

#[test]
fn flying_keeps_world_xyz_and_look_or_refuses_the_exact_volume() {
    let scene = Survey {
        lift: 16.4,
        sample: |point, lookup, lift| {
            assert_ne!(
                point.field.role,
                Role::Player,
                "flight must never ask for a floor"
            );
            ordinary(point, lookup, lift)
        },
        check: |side, point, binding| {
            if point.field.role == Role::Player {
                assert_eq!(binding, Binding::Flying);
                if side == Side::Target && point.at.y < 11.95 + f64::from(SKINNED_HALF_Y) {
                    return Err(Fault::BlockedVolume {
                        obstacle: "street".into(),
                    });
                }
            }
            Ok(())
        },
        ..Default::default()
    };
    // Two actual flying poses, 58_bv34_f362 and 58_bv34_f075.
    let at = Vec3::new(28.12599754333496, 27.818998336791992, 116.10700225830078);
    let yaw = 0.34234634041786194;
    let mut world = with_player(at, yaw);
    let pose = HostPose {
        flying: true,
        pitch: 0.40866885,
    };
    let (marks, _) = scene.upgrade(&mut world, pose).unwrap();
    assert_eq!(marks.tracks[&player()].start, Binding::Flying);
    assert_eq!(world.characters["player"].position_m(), at);
    assert_eq!(world.characters["player"].facing_yaw(), yaw);
    scene.reread(&mut world, pose, &marks);
    let low = Vec3::new(-16.610000610351562, 1.0099999904632568, 252.6580047607422);
    let mut world = with_player(low, 3.5796353816986084);
    let original = world.clone();
    fault(
        scene.upgrade(
            &mut world,
            HostPose {
                flying: true,
                pitch: 0.27106708,
            },
        ),
        Side::Target,
        player(),
        None,
        Fault::BlockedVolume {
            obstacle: "street".into(),
        },
    );
    assert_eq!(world, original);
}

#[test]
fn non_flying_air_needs_a_unique_free_interval_and_preserves_clearance() {
    let scene = Survey {
        sample: |p, lookup, lift| {
            if p.field.role != Role::Player {
                return ordinary(p, lookup, lift);
            }
            let rest = 4.0 + lift as f32;
            Ok(Sample {
                surface: Surface {
                    id: 21,
                    layer: Layer::Deck,
                },
                height: Height::Air {
                    rest,
                    above: rest + 0.01,
                    below: rest + 4.0,
                },
            })
        },
        ..Default::default()
    };
    let at = Vec3::new(35.15, 5.375, -166.9);
    let mut world = with_player(at, -1.0);
    let (marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(
        world.characters["player"].position_m(),
        Vec3::new(at.x, 8.375, at.z)
    );
    assert_eq!(
        marks.tracks[&player()].start,
        Binding::Air(Surface {
            id: 21,
            layer: Layer::Deck
        })
    );
    scene.reread(&mut world, WALKING, &marks);
    fault(
        scene.apply(
            &mut world,
            &mut Round::new(),
            HostPose {
                flying: true,
                ..WALKING
            },
            Some(&marks),
        ),
        Side::Target,
        player(),
        None,
        Fault::StaleBinding,
    );
    let blocked = Survey {
        sample: |p, lookup, lift| {
            if p.field.role != Role::Player {
                return ordinary(p, lookup, lift);
            }
            let rest = 4.0 + lift as f32;
            Ok(Sample {
                surface: STREET,
                height: Height::Air {
                    rest,
                    above: rest,
                    below: 8.375,
                },
            })
        },
        ..scene
    };
    fault(
        blocked.upgrade(&mut with_player(at, 0.0), WALKING),
        Side::Target,
        player(),
        None,
        Fault::BlockedInterval,
    );
    let ambiguous = Survey {
        sample: |p, lookup, lift| {
            if p.field.role != Role::Player {
                return ordinary(p, lookup, lift);
            }
            if matches!(lookup, Lookup::Map(_)) {
                return Err(Fault::AmbiguousSupport);
            }
            Ok(Sample {
                surface: STREET,
                height: Height::Air {
                    rest: 4.0,
                    above: 4.0,
                    below: 9.0,
                },
            })
        },
        ..blocked
    };
    fault(
        ambiguous.upgrade(&mut with_player(at, 0.0), WALKING),
        Side::Target,
        player(),
        None,
        Fault::AmbiguousSupport,
    );
}

#[test]
fn street_under_roof_and_roof_top_are_distinct_at_identical_xz() {
    // Two connected spaces in an analytical test scene. Moving the street
    // alone must not lift a body through the roof's underside.
    let scene = Survey {
        sample: |p, lookup, lift| {
            if p.field.role != Role::Player {
                return ordinary(p, lookup, lift);
            }
            let roof = Surface {
                id: 8,
                layer: Layer::Roof,
            };
            let surface = match lookup {
                Lookup::Frozen if p.at.y == f64::from(7.0 + SKINNED_HALF_Y) => roof,
                Lookup::Frozen => STREET,
                Lookup::Map(Binding::On(s)) | Lookup::Stored(Binding::On(s)) => s,
                _ => return Err(Fault::MissingSupport),
            };
            let floor = if surface == roof { 7.0 } else { lift as f32 };
            Ok(Sample {
                surface,
                height: contact(floor + SKINNED_HALF_Y),
            })
        },
        check: |_, p, binding| {
            if p.field.role == Role::Player
                && binding == Binding::On(STREET)
                && p.at.y + f64::from(SKINNED_HALF_Y) > 6.5
            {
                return Err(Fault::BlockedVolume {
                    obstacle: "roof underside".into(),
                });
            }
            Ok(())
        },
        ..Default::default()
    };
    for (old, new, layer) in [(0.0, 3.0, Layer::Street), (7.0, 7.0, Layer::Roof)] {
        let mut world = with_player(Vec3::new(1.0, f64::from(old + SKINNED_HALF_Y), 2.0), 0.0);
        let (marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
        let Binding::On(surface) = marks.tracks[&player()].start else {
            panic!()
        };
        assert_eq!(surface.layer, layer);
        assert_eq!(
            world.characters["player"].position_m().y,
            f64::from(new + SKINNED_HALF_Y)
        );
        scene.reread(&mut world, WALKING, &marks);
    }
    let blocked = Survey { lift: 5.0, ..scene };
    let mut world = with_player(Vec3::new(1.0, f64::from(SKINNED_HALF_Y), 2.0), 0.0);
    fault(
        blocked.upgrade(&mut world, WALKING),
        Side::Target,
        player(),
        None,
        Fault::BlockedVolume {
            obstacle: "roof underside".into(),
        },
    );
}

#[test]
fn cut_virtual_margin_is_replaced_once_by_final_contact() {
    let old = 0.01_f32 + 0.25 + 0.90;
    let mut world = with_player(Vec3::new(0.0, f64::from(old), 0.0), 0.0);
    let scene = Survey {
        sample: |p, lookup, lift| {
            if p.field.role != Role::Player {
                return ordinary(p, lookup, lift);
            }
            let rest = if lookup == Lookup::Frozen {
                0.01_f32 + 0.25 + 0.90
            } else {
                3.25 + SKINNED_HALF_Y
            };
            Ok(Sample {
                surface: Surface {
                    id: 4538,
                    layer: Layer::Street,
                },
                height: contact(rest),
            })
        },
        ..Default::default()
    };
    let (marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(
        world.characters["player"].position_m().y,
        f64::from(3.25 + SKINNED_HALF_Y)
    );
    scene.reread(&mut world, WALKING, &marks);
}

#[test]
fn identical_granne_poses_do_not_infer_flight_clearance_from_ground_contact() {
    // 63_granne_mark and 63_granne_flyg share XYZ, yaw and pitch.
    let at = Vec3::new(-16.610000610351562, 0.9019999504089355, 252.6580047607422);
    let original = with_player(at, 3.5796353816986084);
    let mut walking = original.clone();
    let mut flying = original.clone();
    let ground = HostPose {
        pitch: 0.27106708,
        flying: false,
    };
    let flight = HostPose {
        flying: true,
        ..ground
    };
    let mut scene = Survey {
        lift: 0.0,
        ..Default::default()
    };
    let (on, _) = scene.upgrade(&mut walking, ground).unwrap();
    let (air, _) = scene.upgrade(&mut flying, flight).unwrap();
    assert_eq!(on.tracks[&player()].start, Binding::On(STREET));
    assert_eq!(air.tracks[&player()].start, Binding::Flying);
    assert_eq!(walking, original);
    assert_eq!(flying, original);
    fault(
        scene.apply(&mut flying, &mut Round::new(), flight, Some(&on)),
        Side::Target,
        player(),
        None,
        Fault::StaleBinding,
    );

    scene.check = |side, point, binding| {
        if binding == Binding::Flying && side == Side::Frozen {
            assert_eq!(point.field, &player());
            return Err(Fault::MissingVolume);
        }
        Ok(())
    };
    scene.reread(&mut walking, ground, &on);
    let mut legacy = original.clone();
    fault(
        scene.upgrade(&mut legacy, flight),
        Side::Frozen,
        player(),
        None,
        Fault::MissingVolume,
    );
    scene.check = |_, _, binding| match binding {
        Binding::Flying => Err(Fault::AmbiguousVolume),
        _ => Ok(()),
    };
    fault(
        scene.apply(&mut flying, &mut Round::new(), flight, Some(&air)),
        Side::Target,
        player(),
        None,
        Fault::AmbiguousVolume,
    );
    assert_eq!(legacy, original);
    assert_eq!(flying, original);
}
