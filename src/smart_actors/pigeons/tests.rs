use super::*;
use crate::{
    controller::{CollisionWorld, ControllerPlugin, TeleportPlayer},
    ground::{City, Ground},
    map::MapState,
    mesh_batch::IDLE_BATCH_VERTICES,
    smart_actors::{
        ConfigMenuState, actors, body,
        custody::PlayerCustodyState,
        hands,
        model::{ActorId, MovementInbox, OfferSnapshot, WorldSnapshot},
    },
};
use bevy::{
    asset::AssetPlugin,
    camera::{CameraProjection, visibility::VisibilityPlugin},
    ecs::system::SystemState,
    input::mouse::AccumulatedMouseMotion,
    mesh::skinning::SkinnedMeshInverseBindposes,
    time::TimeUpdateStrategy,
    transform::TransformPlugin,
    window::{CursorOptions, PrimaryWindow},
};
use std::{f32::consts::TAU, path::Path, time::Duration};

fn at(p: Vec2, y: f32) -> Vec3 {
    vec3(p.x, y, p.y)
}

#[test]
fn one_circuit_over_clear_stone_then_every_flier_lands_behind_the_runner() {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let map =
        cathedral_sim::AreaMap::from_json_str(include_str!("../../../assets/world/areas.json"))
            .unwrap();
    for centre in [BELLSTAND, GRADINE] {
        for heading in [Vec2::NEG_Y, Vec2::X, vec2(-0.6, 0.8)] {
            let mut flock = Flock::new(centre);
            let name = format!("The {}", flock.site());
            let mut runner = centre - heading * 1.5;
            let mut sounds = 0;
            let mut turns = [0.; 12];
            let mut high = 0;
            // Keep running until just through the flock, then stop to watch.
            for tick in 1..=380 {
                let before = runner;
                let velocity = if tick < 30 { heading * 12. } else { Vec2::ZERO };
                runner += velocity * 0.01;
                let old = flock.birds;
                let feet = Feet::new(Some(before), runner, velocity);
                if let Some(cue) = flock.step(Some(feet), None, 0.01) {
                    assert_eq!(tick, 1);
                    assert!(cue.distance(at(centre, 0.25)) < 0.35);
                    sounds += 1;
                }
                high = high.max(flock.birds.iter().filter(|b| b.height > 1.5).count());
                for (i, bird) in flock.birds.iter().enumerate() {
                    let p = at(bird.at, bird.height + 0.1).as_dvec3();
                    assert_eq!(map.containing_area(p).unwrap().label, name);
                    assert!(nav.is_walkable(p.x, p.z), "{name} {p}");
                    assert!(bird.facing.is_normalized());
                    assert!(bird.at.distance(old[i].at) < 0.26);
                    if bird.bold {
                        assert_eq!((bird.height, bird.spread), (0., 0.));
                    } else {
                        // Only the middle of the flight runs on the circle.
                        let t = (tick as f32 * 0.01 - motion::STAGGER_S * i as f32) / motion::AIR_S;
                        if (0.16..=0.84).contains(&t) {
                            turns[i] += (old[i].at - centre).angle_to(bird.at - centre);
                        }
                    }
                }
            }
            assert_eq!(sounds, 1);
            assert_eq!(high, if centre == BELLSTAND { 11 } else { 12 });
            assert!(!flock.airborne());
            for (i, bird) in flock.birds.iter().enumerate().filter(|(_, b)| !b.bold) {
                assert!((turns[i] - TAU).abs() < 0.08, "angle {}", turns[i]);
                assert!((bird.at - runner).dot(heading) < -0.5);
                assert_eq!((bird.height, bird.spread), (0., 0.));
            }
        }
    }
}

#[test]
fn only_an_approaching_run_flushes_the_flock_and_a_later_pass_can_flush_it_again() {
    let mut group = Flock::new(GRADINE);
    // Teleport across the flock, run away from its outermost bird, stop.
    // Sweeping the whole teleport would have triggered a false takeoff.
    let edge = GRADINE + vec2(2.4, -0.97);
    let leaving = Feet::new(Some(GRADINE - Vec2::X * 5.), edge, Vec2::X * 12.);
    assert!(group.step(Some(leaving), None, 0.1).is_none());
    let idle = Feet::new(Some(edge), edge, Vec2::ZERO);
    assert!(group.step(Some(idle), None, 0.1).is_none());

    let pass = Feet::new(Some(GRADINE - Vec2::X * 1.2), GRADINE, Vec2::X * 12.);
    assert!(group.step(Some(pass), None, 0.1).is_some());
    for _ in 0..36 {
        assert!(group.step(None, None, 0.1).is_none());
    }
    assert!(!group.airborne());
    let landed = group.birds;
    for _ in 0..30 {
        assert!(group.step(None, None, 0.1).is_none());
        for (bird, spot) in group.birds.iter().zip(landed) {
            assert!(bird.at.distance(spot.at) <= 0.251);
        }
    }
    let back = Feet::new(Some(GRADINE), GRADINE - Vec2::X * 1.2, Vec2::NEG_X * 12.);
    assert!(group.step(Some(back), None, 0.1).is_some());
}

#[test]
fn walkers_part_the_flock_at_shoe_range_and_the_bold_bird_prefers_bread() {
    let mut group = Flock::new(BELLSTAND);
    // Number four is still pecking during both steps. A bird already
    // out on a foraging walk could move without the walker approaching.
    let home = group.birds[4].at;
    let approaching = |gap: f32| {
        let p = home + Vec2::Y * gap;
        Feet::new(None, p, Vec2::NEG_Y * 8.)
    };
    assert!(group.step(Some(approaching(1.21)), None, 0.05).is_none());
    assert_eq!(group.birds[4].at, home);
    assert!(group.step(Some(approaching(1.19)), None, 0.05).is_none());
    assert!(group.birds[4].at.distance(home) > 0.04);
    let loaf = BELLSTAND + vec2(3.2, 1.);
    let start = group.birds[0].at;
    for _ in 0..110 {
        group.step(None, Some(loaf), 0.05);
    }
    let bold = group.birds[0];
    assert!(bold.at.distance(start) > 1.6 && bold.looking_up);
    assert!((bold.at.distance(loaf) - 0.72).abs() < 0.01);
    let run = Feet::new(None, BELLSTAND, Vec2::X * 12.);
    let second = BELLSTAND - Vec2::X * 2.;
    assert!(group.step(Some(run), Some(second), 0.05).is_some());
    for _ in 0..36 {
        group.step(None, Some(second), 0.05);
    }
    assert!(group.airborne() && group.birds[0].height == 0.);
    assert!(group.birds[0].at.distance(second) < bold.at.distance(second) - 0.7);
    group.step(None, None, 0.05);
    assert!(!group.birds[0].looking_up);
}

// Real input collection, acceleration, grounding, fixed steps and camera.
// A Window component only. No winit, renderer, audio device or game session.
fn pavement() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ControllerPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerCustodyState>()
        .init_resource::<ConfigMenuState>()
        .init_resource::<MapState>()
        .init_resource::<InteractionState>()
        .init_resource::<WorldMirror>()
        .add_message::<WorldLoaded>()
        .add_message::<HandoverFeedback>()
        .insert_resource(WorldClockState {
            present: true,
            day: 2,
            ..default()
        })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            visible: false,
            ..default()
        },
        CursorOptions::default(),
    ));
    app.world_mut()
        .resource_mut::<CollisionWorld>()
        .add_box(vec3(-40., -1.2, -210.), vec3(60., 0., 160.));
    install(&mut app);
    app.update();
    app
}

fn stand(app: &mut App, centre: Vec2, fly: bool) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release_all();
    app.world_mut().write_message(TeleportPlayer {
        position: at(centre + vec2(0., 3.4), 0.91),
        yaw_degrees: 0.,
        pitch_degrees: -22.,
        fly,
    });
    app.update();
}

fn visible(app: &mut App) -> Vec<Vec2> {
    let world = app.world_mut();
    let mut query = world.query::<(&Flock, &Mesh3d)>();
    let meshes = world.resource::<Assets<Mesh>>();
    assert_eq!(query.iter(world).count(), 2);
    query
        .iter(world)
        .filter(|(_, handle)| meshes.get(&handle.0).unwrap().count_vertices() > IDLE_BATCH_VERTICES)
        .map(|(f, _)| f.centre)
        .collect()
}

#[test]
fn the_controller_walks_silently_then_shift_w_launches_only_the_local_batch() {
    let mut app = pavement();
    for centre in [BELLSTAND, GRADINE] {
        stand(&mut app, centre, true);
        let view = GlobalTransform::from(
            Transform::from_translation(at(centre + vec2(0., 4.), 1.56))
                .looking_at(at(centre, 0.2), Vec3::Y),
        );
        let frustum = PerspectiveProjection::default().compute_frustum(&view);
        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<PlayerCamera>>()
            .single(world)
            .unwrap();
        world.entity_mut(camera).insert((view, frustum));
        for office in Office::ALL {
            app.world_mut().resource_mut::<WorldClockState>().office = office;
            app.update();
            let open = matches!(
                office,
                Office::Dayspring | Office::HighWick | Office::Waning
            );
            assert_eq!(visible(&mut app), if open { vec![centre] } else { vec![] });
        }
        app.world_mut().resource_mut::<WorldClockState>().office = Office::HighWick;
        for (flying, running) in [(true, true), (false, false), (false, true)] {
            stand(&mut app, centre, flying);
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyW);
            if running {
                keys.press(KeyCode::ShiftLeft);
            }
            let mut flushes = 0;
            let mut peak: f32 = 0.;
            for _ in 0..5 {
                app.update();
                let world = app.world_mut();
                let player = world.query::<&PlayerController>().single(world).unwrap();
                peak = peak.max(player.horizontal_speed());
                for cue in world.resource_mut::<Messages<SoundscapeCue>>().drain() {
                    let SoundscapeCue::PigeonFlush { position } = cue else {
                        panic!("{cue:?}")
                    };
                    assert!(position.xz().distance(centre) < 0.6);
                    flushes += 1;
                }
            }
            let world = app.world_mut();
            let mut groups = world.query::<&Flock>();
            let local = groups.iter(world).find(|f| f.centre == centre).unwrap();
            assert_eq!(flushes, usize::from(running && !flying));
            assert_eq!(local.airborne(), running && !flying);
            assert!(
                groups
                    .iter(world)
                    .filter(|f| f.centre != centre)
                    .all(|f| !f.airborne())
            );
            if !flying {
                assert!((peak - if running { 12. } else { 8. }).abs() < 0.01);
                if !running {
                    let initial = Flock::new(centre);
                    assert!(
                        local
                            .birds
                            .iter()
                            .zip(initial.birds)
                            .any(|(b, first)| b.at.distance(first.at) > 0.26)
                    );
                }
            }
            world.write_message(WorldLoaded);
            stand(&mut app, centre, true);
            let world = app.world_mut();
            assert!(groups.iter(world).all(|f| !f.airborne()));
        }
    }
}

// Keep the entire authored cast in the world. The render test only needs
// five views. No schedule, journey or substitute keepers are seeded here.
const CHILDREN: [(&str, &str); 4] = [
    ("p0081", "lf001"),
    ("p005p", "lf002"),
    ("p00as", "lf003"),
    ("p00av", "lf004"),
];

fn hand_app() -> (App, WorldSnapshot) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let town = cathedral_sim::build_world(&seed, Default::default());
    let public = town.public_snapshot(&cathedral_sim::ActorId::from_raw("player"));
    let mut snapshot = WorldSnapshot::from(&public);
    snapshot
        .actors
        .retain(|a| a.id.0 == "player" || CHILDREN.iter().any(|&(id, _)| a.id.0 == id));
    assert_eq!(snapshot.actors.len(), 5);
    // The mirror enforces single ownership. Keep the matching stacks in
    // this small projection, including the player's ordinary possessions.
    snapshot
        .items
        .retain(|item| snapshot.actors.iter().any(|a| a.holds.contains(&item.id)));
    assert!(snapshot.offers.is_empty());
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(snapshot.clone()).unwrap();

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        VisibilityPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .insert_resource(mirror)
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        75,
    )))
    .init_resource::<MovementInbox>()
    .init_resource::<InteractionState>()
    .init_resource::<body::ReflexState>()
    .init_resource::<hands::GripHolds>()
    .add_message::<HandoverFeedback>()
    .add_systems(
        Startup,
        (body::setup_body_assets, hands::setup_item_prop_assets),
    )
    .add_systems(
        Update,
        (
            actors::reconcile_actor_views,
            hands::apply_handover_feedback,
            hands::reconcile_hand_props,
            hands::animate_handover_flights,
            body::animate_body_pose,
        )
            .chain(),
    );
    app.world_mut().spawn((
        PlayerCamera,
        Transform::from_translation(at(BELLSTAND, 1.56)),
    ));
    for _ in 0..4 {
        app.update();
    }
    (app, snapshot)
}

#[test]
fn the_four_authored_loaves_follow_the_child_grips_and_hidden_hands_lose_the_bird() {
    let (mut app, snapshot) = hand_app();
    let world = app.world_mut();
    let mut hands = SystemState::<Hands>::new(world);
    let mut props = world.query::<(&HeldProp, &ChildOf, &GlobalTransform)>();
    let mut bodies = world.query_filtered::<(Entity, &ActorId), With<actors::ActorView>>();
    assert_eq!(hands.get_mut(world).unwrap().nearest(BELLSTAND, None), None);
    for (who, loaf) in CHILDREN {
        let world = app.world_mut();
        let (root, _) = bodies.iter(world).find(|(_, id)| id.0 == who).unwrap();
        // Bring only the rendered root close. The mirror still has the
        // child's real distant spawn. Guessing from that position must fail.
        let mut actor = world.entity_mut(root);
        actor.get_mut::<Transform>().unwrap().translation = at(BELLSTAND + Vec2::X * 2., 0.91);
        app.update();
        let world = app.world_mut();
        let (prop, parent, grip) = props
            .iter(world)
            .find(|(p, _, _)| p.item_id.0 == loaf)
            .unwrap();
        let anchor = world.get::<body::HandAnchor>(parent.parent()).unwrap();
        assert_eq!(anchor.actor.0, who);
        assert_eq!(anchor.side, body::BodySide::Left);
        assert_eq!(prop.visual_key, "loaf");
        let target = grip.translation().xz();
        assert_eq!(
            hands.get_mut(world).unwrap().nearest(BELLSTAND, None),
            Some(target)
        );
        world.entity_mut(root).insert(Visibility::Hidden);
        app.update();
        assert_eq!(
            hands
                .get_mut(app.world_mut())
                .unwrap()
                .nearest(BELLSTAND, None),
            None
        );
    }
    let mirror = app.world().resource::<WorldMirror>();
    for original in snapshot.actors {
        assert_eq!(mirror.actor(&original.id), Some(&original));
    }
}

#[test]
fn nearest_offer_wins_then_the_player_must_catch_select_and_show_the_loaf() {
    let (mut app, mut snapshot) = hand_app();
    let player = snapshot.player_id.clone();
    let child = ActorId("p0081".into());
    let loaf = ItemId("lf001".into());
    let here = at(BELLSTAND + Vec2::X * 1.4, 0.91);
    let mut hands = SystemState::<Hands>::new(app.world_mut());
    let nearest = |app: &mut App, hands: &mut SystemState<Hands>| {
        hands
            .get_mut(app.world_mut())
            .unwrap()
            .nearest(BELLSTAND, Some(here))
    };
    let publish = |app: &mut App, s: &WorldSnapshot| {
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(s.clone())
            .unwrap();
        app.update();
    };
    for (who, x) in [("p0081", 2.), ("p005p", -4.)] {
        let actor = snapshot.actors.iter_mut().find(|a| a.id.0 == who).unwrap();
        actor.position_m = at(BELLSTAND + Vec2::X * x, 0.91).try_into().unwrap();
    }
    snapshot.offers.push(OfferSnapshot {
        item_id: loaf.clone(),
        giver_id: child.clone(),
        target_id: Some(player.clone()),
        created_seq: 1,
    });
    publish(&mut app, &snapshot);
    let world = app.world_mut();
    let mut props = world.query::<(&HeldProp, &GlobalTransform)>();
    let (prop, grip) = props.iter(world).find(|(p, _)| p.item_id == loaf).unwrap();
    assert_eq!(prop.side, body::BodySide::Right);
    let offered = grip.translation().xz();
    assert_eq!(nearest(&mut app, &mut hands), Some(offered));

    snapshot.offers.clear();
    snapshot
        .actors
        .iter_mut()
        .find(|a| a.id == child)
        .unwrap()
        .holds
        .retain(|id| id != &loaf);
    snapshot
        .actors
        .iter_mut()
        .find(|a| a.id == player)
        .unwrap()
        .holds
        .push(loaf.clone());
    app.world_mut()
        .resource_mut::<InteractionState>()
        .selected_item = Some(loaf.clone());
    app.world_mut().write_message(HandoverFeedback::Accepted {
        giver: child.clone(),
        recipient: player.clone(),
        item: loaf.clone(),
    });
    publish(&mut app, &snapshot);
    // The other child's open hand wins while the loaf is in transit.
    assert!(nearest(&mut app, &mut hands).unwrap().x < BELLSTAND.x);
    for _ in 0..6 {
        app.update();
    }
    assert_eq!(nearest(&mut app, &mut hands), Some(here.xz()));
    app.world_mut()
        .resource_mut::<InteractionState>()
        .selected_item = None;
    assert!(nearest(&mut app, &mut hands).unwrap().x < BELLSTAND.x);
    snapshot.offers.push(OfferSnapshot {
        item_id: loaf.clone(),
        giver_id: player.clone(),
        target_id: Some(child),
        created_seq: 2,
    });
    publish(&mut app, &snapshot);
    assert_eq!(nearest(&mut app, &mut hands), Some(here.xz()));
    snapshot.offers.clear();
    app.world_mut()
        .resource_mut::<InteractionState>()
        .selected_item = Some(loaf.clone());
    snapshot
        .actors
        .iter_mut()
        .find(|a| a.id == player)
        .unwrap()
        .pockets
        .push((cathedral_sim::BodySlot::Mouth, loaf.clone()));
    publish(&mut app, &snapshot);
    assert!(nearest(&mut app, &mut hands).unwrap().x < BELLSTAND.x);
    snapshot
        .items
        .iter_mut()
        .find(|i| i.id == loaf)
        .unwrap()
        .quantity = 2;
    publish(&mut app, &snapshot);
    assert_eq!(nearest(&mut app, &mut hands), Some(here.xz()));
}

#[test]
fn toes_and_peck_clear_the_flags_and_both_barred_wings_open() {
    let bounds = |bird: &Bird| {
        let mut batch = BatchScratch::default();
        model::draw(&mut batch, bird, Vec3::ZERO, true);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for (&p, &n) in batch.positions.iter().zip(&batch.normals) {
            let at = Vec3::from_array(p);
            assert!(at.is_finite() && Vec3::from_array(n).is_normalized());
            lo = lo.min(at);
            hi = hi.max(at);
        }
        assert!(
            batch
                .indices
                .iter()
                .all(|&i| (i as usize) < batch.positions.len())
        );
        (lo, hi)
    };
    let flock = Flock::new(BELLSTAND);
    for mut bird in flock.birds {
        bird.facing = Vec2::X;
        for dip in [0., 0.5, 1.] {
            bird.peck = dip;
            let (lo, hi) = bounds(&bird);
            assert!((-0.002..0.004).contains(&lo.y), "foot at {}", lo.y);
            assert!(hi.z - lo.z < 0.24);
        }
        if !bird.bold {
            bird.peck = 0.;
            bird.spread = 1.;
            let (lo, hi) = bounds(&bird);
            assert!(lo.z < -0.36 && hi.z > 0.36);
            bird.beat = 1.;
            let (_, high) = bounds(&bird);
            bird.beat = -1.;
            let (low, _) = bounds(&bird);
            assert!(high.y - low.y > 0.5);
        }
    }
}

/// The Gradine lies at 30 m in the city that climbs. A host that has not said so takes
/// the same runner for somebody in the air.
#[test]
fn a_flock_high_up_on_its_square_is_flushed_and_heard_there() {
    let ground = Ground::of(City::Terraces);
    let up = ground.y(GRADINE);
    assert!(up > 25., "{up}");
    for (told, flushes) in [(true, 1), (false, 0)] {
        let mut app = pavement();
        app.world_mut()
            .resource_mut::<CollisionWorld>()
            .add_box(vec3(-40., up - 1., 100.), vec3(40., up, 160.));
        if told {
            app.insert_resource(ground.clone());
        }
        app.world_mut().resource_mut::<WorldClockState>().office = Office::HighWick;
        app.world_mut().write_message(TeleportPlayer {
            position: at(GRADINE + vec2(0., 3.4), up + 0.91),
            yaw_degrees: 0.,
            pitch_degrees: -22.,
            fly: false,
        });
        app.update();
        let view = GlobalTransform::from(
            Transform::from_translation(at(GRADINE + vec2(0., 4.), up + 1.56))
                .looking_at(at(GRADINE, up + 0.2), Vec3::Y),
        );
        let frustum = PerspectiveProjection::default().compute_frustum(&view);
        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<PlayerCamera>>()
            .single(world)
            .unwrap();
        world.entity_mut(camera).insert((view, frustum));
        app.update();
        if told {
            assert_eq!(visible(&mut app), [GRADINE]);
            let low = lowest(&mut app, GRADINE) - up;
            assert!((-0.02..0.05).contains(&low), "toes at {low:.3}");
        }
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ShiftLeft);
        let mut heard = Vec::new();
        for _ in 0..5 {
            app.update();
            let mut cues = app.world_mut().resource_mut::<Messages<SoundscapeCue>>();
            heard.extend(cues.drain());
        }
        assert_eq!(heard.len(), flushes, "told: {told}");
        for cue in heard {
            let SoundscapeCue::PigeonFlush { position } = cue else {
                panic!("{cue:?}")
            };
            assert!((position.y - up - 0.25).abs() < 0.05, "{position}");
        }
    }
}

/// The lowest vertex of a flock as it is drawn.
fn lowest(app: &mut App, centre: Vec2) -> f32 {
    let world = app.world_mut();
    let mut query = world.query::<(&Flock, &Mesh3d)>();
    let (_, handle) = query.iter(world).find(|(f, _)| f.centre == centre).unwrap();
    let mesh = world.resource::<Assets<Mesh>>().get(&handle.0).unwrap();
    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let points = points.as_float3().unwrap();
    points.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min)
}
