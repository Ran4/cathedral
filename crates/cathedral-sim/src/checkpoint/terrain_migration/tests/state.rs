use super::*;
use crate::{Item, ItemId, world::NeedleClaim};

const TRAVELLERS: [(&str, &str, f64, f64); 5] = [
    ("rbrde", "Hugh Crake of Brede", -427.0, 24.5),
    ("cbred", "Colin Barley", -428.4, 23.8),
    ("dbred", "Douce Fenn", -429.8, 23.8),
    ("rlant", "Mabile Skell of Ostrelle", 427.0, 84.0),
    ("clant", "Clement Rode", 428.4, 84.0),
];

fn travellers() -> World {
    let mut world = street_world();
    for (id, name, x, z) in TRAVELLERS {
        let mut traveller = character(id, name, Vec3::new(x, WALK_Y, z));
        // Real v8 sheets still say InCity. Only the current state is dormant.
        traveller.state.presence = Presence::BeyondTheWalls;
        traveller.state.economic_class = EconomicClass::RoadParty;
        world.add_character(traveller);
    }
    world
}

fn road_scene() -> Survey {
    let mut scene = Survey::default();
    scene.private.visit =
        |_, _, _, _| Ok(TRAVELLERS.iter().map(|t| ActorId::from_raw(t.0)).collect());
    scene.sample = |p, lookup, lift| {
        assert!(p.at.x.abs() < 400.0, "queried a dormant position");
        let mut hit = ordinary(p, lookup, lift)?;
        if p.field.role == Role::Body {
            hit.surface = Surface {
                id: 20,
                layer: Layer::Gate,
            };
        }
        Ok(hit)
    };
    scene
}

#[test]
fn all_five_dormant_travellers_keep_state_sheet_and_epoch_without_ground() {
    let mut world = travellers();
    let before = world.clone();
    let scene = road_scene();
    let (marks, report) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(report.dormant, 5);
    for (id, ..) in TRAVELLERS {
        assert_eq!(world.characters[id], before.characters[id]);
        assert_eq!(
            marks.tracks[&Field::new(Role::Dormant, id, 0)].start,
            Binding::Dormant
        );
        assert_eq!(
            marks.tracks[&Field::new(Role::RoadOrigin, id, 0)].start,
            Binding::Dormant
        );
    }
    scene.reread(&mut world, WALKING, &marks);
}

#[test]
fn active_wool_gate_party_needs_clear_loaded_volume_and_preserves_cargo() {
    let mut world = travellers();
    let members = ["rbrde", "cbred", "dbred"].map(ActorId::from_raw);
    let entries = BTreeMap::from([
        (members[0].clone(), Vec3::new(-24.375, WALK_Y, 337.725)),
        (members[1].clone(), Vec3::new(-23.415, WALK_Y, 339.175)),
        (members[2].clone(), Vec3::new(-25.515, WALK_Y, 339.175)),
    ]);
    world
        .transition_presence(&members, Presence::InCity, &entries)
        .unwrap();
    for (key, kind) in [("grain1", "grain"), ("wool1", "wool")] {
        let item = ItemId::from_raw(key);
        world.add_item(Item::stack(item.clone(), kind, 4));
        world
            .characters
            .get_mut("rbrde")
            .unwrap()
            .state
            .holds
            .push(item);
    }
    world.characters.get_mut("rbrde").unwrap().state.movement =
        Some(walk(vec![Vec3::new(-24.375, WALK_Y, 336.0)]));
    let before = world.clone();
    let blocked = Survey {
        check: |side, point, _| {
            if side == Side::Target
                && point.field.role == Role::Body
                && point.field.owner == "rbrde"
            {
                return Err(Fault::BlockedVolume {
                    obstacle: "Wool Gate / loaded cart".into(),
                });
            }
            Ok(())
        },
        ..road_scene()
    };
    fault(
        blocked.upgrade(&mut world, WALKING),
        Side::Target,
        Field::new(Role::Body, "rbrde", 0),
        None,
        Fault::BlockedVolume {
            obstacle: "Wool Gate / loaded cart".into(),
        },
    );
    assert_eq!(world, before);
    let scene = road_scene();
    let (marks, report) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!((report.dormant, report.legs), (2, 1));
    for id in members {
        let actor = &world.characters[&id];
        let old = &before.characters[&id];
        assert_eq!(actor.sheet, old.sheet);
        assert_eq!(actor.state.presence, Presence::InCity);
        assert_eq!(actor.state.presence_epoch, old.state.presence_epoch);
        assert_eq!(actor.state.holds, old.state.holds);
        assert_eq!(actor.position_m(), entries[&id] + Vec3::Y * 3.0);
    }
    assert_eq!(world.items, before.items);
    assert_eq!(world.world_revision, before.world_revision);
    assert_eq!(world.spatial_sequence, before.spatial_sequence);
    scene.reread(&mut world, WALKING, &marks);
}

#[test]
fn stone_turn_refuses_a_straight_trail_even_with_a_visible_leader_and_load() {
    let mut world = travellers();
    let mut round = Round::new();
    let clock = crate::WorldClock::new(3600.0, crate::Office::Dayspring, 1, 0.05);
    round.seed(&mut world, &map().0, 0.0, &clock);
    let carts = round.road_carts(&world);
    assert_eq!(carts.len(), 1);
    assert_eq!(carts[0].party_id.as_str(), "lantern_stone_gate");
    assert_eq!(carts[0].leader_id.as_str(), "rlant");
    assert!(carts[0].load.contains(&crate::CartLoadKind::GrainSacks));
    // T6B's second turn, two metres after the bend. The remaining queue
    // and heading do not prove the preceding axle track.
    let leader = &mut world.characters.get_mut("rlant").unwrap().state;
    leader.position_m = Vec3::new(329.418188, WALK_Y, 121.992071);
    let next = Vec3::new(270.5, WALK_Y, 188.0);
    let delta = next - leader.position_m;
    leader.facing_yaw = (-delta.x).atan2(-delta.z);
    leader.movement = Some(walk(vec![next]));
    let original = world.clone();
    let scene = Survey {
        cart: |cart| {
            assert_eq!(cart.side, Side::Frozen);
            assert_eq!(cart.mode, Mode::UpgradeV8);
            assert!(cart.leader.is_none());
            assert_eq!(cart.team.leader_id.as_str(), "rlant");
            Err(Fault::MissingCartHistory {
                possible_obstacle: Some("left rear hub / tower".into()),
            })
        },
        ..road_scene()
    };
    fault(
        scene.apply(&mut world, &mut round, WALKING, None),
        Side::Frozen,
        Field::new(Role::Cart, "lantern_stone_gate", 0),
        None,
        Fault::MissingCartHistory {
            possible_obstacle: Some("left rear hub / tower".into()),
        },
    );
    assert_eq!(world, original);
    assert_eq!(round.road_carts(&world), carts);
}

#[test]
fn needle_direction_copy_on_write_doors_fixed_aldith_and_dogs_are_distinct() {
    let mut world = street_world();
    let holder = ActorId::from_raw("p006p");
    let at = Vec3::new(142.0, WALK_Y, -64.4);
    assert!(!map().0.is_walkable(at.x, at.z));
    world.add_character(character("aq7ld", "Aldith", at));
    world.add_character(character("p006p", "Osanne Rud", map().0.node_point(31)));
    world.needle_claim = Some(NeedleClaim {
        holder: holder.clone(),
        dir: Vec3::new(-0.6660157693088703, 0.0, -0.7459376616258988),
    });
    let home = Vec3::new(10.0, WALK_Y, 18.0);
    world.household_doors = Arc::new(BTreeMap::from([(holder.clone(), home)]));
    world.dogs = crate::dogs::seed_pack(&map().0);
    assert_eq!(world.dogs.len(), 10);
    let mut scene = Survey {
        sample: |p, lookup, lift| {
            let mut sample = ordinary(p, lookup, lift)?;
            if p.field.role == Role::Body && p.field.owner == "aq7ld" {
                sample.surface = Surface {
                    id: 14,
                    layer: Layer::Fixed,
                };
            }
            Ok(sample)
        },
        ..Default::default()
    };
    // seed_pack has no drift paths before the first movement tick.
    scene.private.dog_path = |_| &mut [];
    let original = world.clone();
    let (marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(world.needle_claim, original.needle_claim);
    assert_eq!(world.roster, original.roster);
    assert_eq!(original.household_doors[&holder], home);
    assert_eq!(world.household_doors[&holder], home + Vec3::Y * 3.0);
    assert_eq!(world.characters["aq7ld"].position_m(), at + Vec3::Y * 3.0);
    assert_eq!(
        marks.tracks[&Field::new(Role::Body, "aq7ld", 0)].start,
        Binding::On(Surface {
            id: 14,
            layer: Layer::Fixed
        })
    );
    for (old, new) in original.dogs.iter().zip(&world.dogs) {
        let mut expected = old.clone();
        expected.base.y += 3.0;
        expected.position_m.y += 3.0;
        assert_eq!(*new, expected);
    }
    scene.reread(&mut world, WALKING, &marks);
}

#[test]
fn stable_ids_rebind_reordered_spots_and_reject_missing_duplicate_or_stale_slots() {
    let patch = &map().0.resident_places().patches[0];
    let a = patch.spots[0].id.as_str();
    let b = patch.spots[1].id.as_str();
    let table = IndexTable::new([a, b], [b, a]).unwrap();
    assert_eq!(table.resolve(Side::Frozen, 0).unwrap().target.slot, 1);
    assert_eq!(table.resolve(Side::Target, 1).unwrap().target.slot, 1);
    assert!(matches!(
        table.resolve(Side::Frozen, 2),
        Err(Fault::MissingIndex)
    ));
    assert!(matches!(
        IndexTable::new([a, a], [b, a]),
        Err(Fault::AmbiguousIndex)
    ));
    assert!(matches!(
        IndexTable::new([a, b], [a, a]),
        Err(Fault::AmbiguousIndex)
    ));
    assert!(matches!(
        IndexTable::new([a], [b]).unwrap().resolve(Side::Frozen, 0),
        Err(Fault::MissingIndex)
    ));

    let mut scene = Survey::default();
    scene.index = |side, _, slot| {
        let spots = &map().0.resident_places().patches[0].spots;
        let ids = [spots[0].id.as_str(), spots[1].id.as_str()];
        IndexTable::new(ids, ids.into_iter().rev())?.resolve(side, slot)
    };
    scene.private.visit = |_, _, _, f| {
        let mut slot = 0;
        f.index(
            Field::new(Role::Index(IndexKind::PreferredSpot), "p005g", 0),
            &mut slot,
        )?;
        assert_eq!(slot, if f.applying() { 1 } else { 0 });
        Ok(BTreeSet::new())
    };
    let mut world = street_world();
    let (mut marks, report) = scene.upgrade(&mut world, WALKING).unwrap();
    assert_eq!(report.changed_indices, 1);
    let key = Field::new(Role::Index(IndexKind::PreferredSpot), "p005g", 0);
    assert_eq!(
        marks.indices[&key],
        LocalIndex {
            stable_id: a.into(),
            slot: 1
        }
    );
    scene.private.visit = |_, _, _, f| {
        let mut slot = 1;
        f.index(
            Field::new(Role::Index(IndexKind::PreferredSpot), "p005g", 0),
            &mut slot,
        )?;
        assert_eq!(slot, 1);
        assert!(!f.applying());
        Ok(BTreeSet::new())
    };
    scene.reread(&mut world, WALKING, &marks);
    marks.indices.get_mut(&key).unwrap().stable_id = b.into();
    fault(
        scene.apply(&mut world, &mut Round::new(), WALKING, Some(&marks)),
        Side::Target,
        key,
        None,
        Fault::StaleBinding,
    );
}

#[test]
fn harne_shelter_pair_rebinds_slot_before_shelter_and_keeps_owner() {
    let (nav, _, shelters) = map();
    let spots = &nav.resident_places().shelter_spots;
    let sites = shelters.shelters();
    let spot_ids = spots.iter().map(|s| s.spot.id.as_str());
    let site_ids = sites.iter().map(|s| s.id.as_str());
    let positions = IndexTable::new(spot_ids.clone(), spot_ids.rev()).unwrap();
    let owners = IndexTable::new(site_ids.clone(), site_ids.rev()).unwrap();
    // Actual first patch in all three measured v8 snapshots.
    for (slot, shelter) in [(19, 26), (22, 26), (25, 26)] {
        assert_eq!(spots[slot].shelter, "harne_gate_vault");
        assert_eq!(spots[slot].shelter, sites[shelter].id);
        let new_slot = positions.resolve(Side::Frozen, slot).unwrap().target;
        let new_site = owners.resolve(Side::Frozen, shelter).unwrap().target;
        assert_eq!(new_slot.stable_id, spots[slot].spot.id);
        assert_eq!(new_site.stable_id, spots[slot].shelter);
        assert_eq!(
            positions
                .resolve(Side::Target, new_slot.slot)
                .unwrap()
                .target,
            new_slot
        );
        assert_eq!(
            owners.resolve(Side::Target, new_site.slot).unwrap().target,
            new_site
        );
    }
    assert_ne!(spots[26].shelter, sites[19].id);
}

#[test]
fn invalid_source_duplicate_or_omitted_fields_and_postflight_failure_never_succeed() {
    let scene = Survey::default();
    let mut world = street_world();
    world
        .characters
        .get_mut("player")
        .unwrap()
        .state
        .holds
        .push(ItemId::from_raw("absent"));
    assert!(matches!(
        scene.upgrade(&mut world, WALKING),
        Err(MigrationError::InvalidState(_))
    ));
    assert!(matches!(
        scene.upgrade(
            &mut street_world(),
            HostPose {
                pitch: f32::NAN,
                ..WALKING
            }
        ),
        Err(MigrationError::InvalidState(_))
    ));
    let mut duplicate = Survey::default();
    duplicate.private.visit = |_, _, _, visitor| {
        let mut point = Vec3::ZERO;
        let field = Field::new(Role::Lamp, "tally", 0);
        visitor.point(field.clone(), &mut point)?;
        visitor.point(field, &mut point)?;
        Ok(BTreeSet::new())
    };
    assert_eq!(
        duplicate.upgrade(&mut street_world(), WALKING).unwrap_err(),
        MigrationError::IncompleteFields
    );
    let mut world = street_world();
    let (mut marks, _) = scene.upgrade(&mut world, WALKING).unwrap();
    marks.tracks.insert(
        Field::new(Role::Lamp, "tally", 0),
        Track {
            start: Binding::On(STREET),
            steps: vec![],
        },
    );
    assert_eq!(
        scene
            .apply(&mut world, &mut Round::new(), WALKING, Some(&marks))
            .unwrap_err(),
        MigrationError::IncompleteFields
    );

    let scene = Survey {
        audit: |side, _, _, _| {
            if side == Side::Target {
                Err(MigrationError::InvalidState("Bellfoot area missing".into()))
            } else {
                Ok(())
            }
        },
        ..scene
    };
    let live = street_world();
    let original = live.clone();
    assert!(matches!(
        scene.upgrade(&mut live.clone(), WALKING),
        Err(MigrationError::InvalidState(_))
    ));
    assert_eq!(live, original);
}

#[test]
fn stone_cart_missing_or_ambiguous_trail_never_replaces_the_loaded_world() {
    let mut world = travellers();
    let mut round = Round::new();
    let clock = crate::WorldClock::new(3600.0, crate::Office::Dayspring, 1, 0.05);
    round.seed(&mut world, &map().0, 0.0, &clock);
    let home = ActorId::from_raw("player");
    let door = map().0.node_point(31);
    world.household_doors = Arc::new(BTreeMap::from([(home.clone(), door)]));
    let before = (world.clone(), round.clone());
    let key = Field::new(Role::Cart, "lantern_stone_gate", 0);
    let mut scene = road_scene();
    fault(
        scene.apply(&mut world, &mut round, WALKING, None),
        Side::Frozen,
        key.clone(),
        None,
        Fault::MissingCartHistory {
            possible_obstacle: None,
        },
    );
    assert_eq!(world, before.0);
    assert_eq!(round, before.1);

    // Independent source evidence, but competing final trails for one load.
    // The target check runs after the detached copy-on-write edits.
    scene.cart = |cart| {
        assert_eq!(cart.team.leader_id.as_str(), "rlant");
        assert!(cart.team.load.contains(&crate::CartLoadKind::GrainSacks));
        if cart.side == Side::Frozen {
            return Ok(());
        }
        assert!(cart.leader.is_some());
        assert_eq!(cart.world.characters["rlant"].position_m().y, WALK_Y + 3.0);
        Err(Fault::AmbiguousCartHistory {
            possible_obstacle: None,
        })
    };
    let (mut candidate, mut jobs) = before.clone();
    fault(
        scene.apply(&mut candidate, &mut jobs, WALKING, None),
        Side::Target,
        key,
        None,
        Fault::AmbiguousCartHistory {
            possible_obstacle: None,
        },
    );
    assert_eq!(candidate.household_doors[&home], door + Vec3::Y * 3.0);
    assert_eq!(world.household_doors[&home], door);
    assert_eq!(world, before.0);
    assert_eq!(round, before.1);
    assert_eq!(jobs.road_carts(&candidate), round.road_carts(&world));
}
