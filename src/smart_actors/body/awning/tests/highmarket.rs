//! Run just one town, through the whole Highmarket. Borrow its engine
//! between two polls to inspect the pose. Only the renderer gets a crop.
use super::*;
use crate::{
    controller::{ControllerPlugin, TeleportPlayer},
    map::MapState,
    smart_actors::{
        ConfigMenuState, actors,
        bridge::BridgeCommand,
        custody::PlayerCustodyState,
        hands,
        local_engine::{self, SaveSettings},
        model::{Position, WorldSnapshot},
        sound::PlaySoundEffect,
        speech::PresentSpeech,
    },
};
use bevy::{
    asset::AssetPlugin,
    input::mouse::AccumulatedMouseMotion,
    time::TimeUpdateStrategy,
    window::{CursorOptions, PrimaryWindow},
};
use sim::round::pie_basket::{IDONEA, Stage};
use std::{path::PathBuf, time::Duration};

mod approach;
mod passage;
use approach::View;

// The opt-in fixture for a private drive. Never resolve a player save path.
fn private_dir() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_100_EVIDENCE_DIR")?);
    assert!(parent.starts_with("/tmp") && parent != PathBuf::from("/tmp"));
    assert_eq!(parent.canonicalize().unwrap(), parent);
    let dir = parent.join(format!("awning-100-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir).unwrap();
    Some(dir)
}

fn opening(engine: &LocalEngine) {
    let (town, round) = (engine.world().unwrap(), engine.round().unwrap());
    assert_eq!((town.characters.len(), round.enrolled()), (520, 514));
    assert_eq!(
        round
            .sources()
            .iter()
            .map(|s| s.keeper.as_ref().unwrap().as_str())
            .collect::<Vec<_>>(),
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
        ],
    );
    let time = town.current_time.unwrap();
    assert_eq!((time.day, time.office), (2, Office::Dayspring));
    assert!((time.fraction * 86400. - 7. * 3600.).abs() < 2.);
    let board = round
        .stalls()
        .iter()
        .find(|s| s.name == "The Wickmarket bread stall")
        .unwrap();
    assert_eq!(board.vendor.as_ref().unwrap().as_str(), "davqn");
    assert_eq!(board.pitch, sim::Vec3::new(-13.875, sim::WALK_Y, 249.875));
    let nav = engine.navigation().unwrap();
    let front = board.pitch + sim::Vec3::X * 0.75;
    assert!(nav.segment_walkable_exact(
        board.pitch - sim::Vec3::X * 0.75,
        front + sim::Vec3::X * 3.6
    ));
    assert!(nav.segment_walkable_exact(front - sim::Vec3::Z * 1.5, front + sim::Vec3::Z * 1.5));
}

#[test]
fn the_shipped_highmarket_walks_in_under_real_rain_and_trades_again() {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../../default_config.ron")).unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    assert_eq!(config.weather.mode, "timeline");
    assert_eq!(config.weather.seed, 7553);
    let dir = private_dir();
    let (handle, events, _guard, mut engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: dir.clone().unwrap_or_else(|| "/dev/null".into()),
            boot_slot: None,
        },
    );
    handle
        .try_send(BridgeCommand::Hello {
            position_m: Position::new(0., 0.91, 95.).unwrap(),
            spatial_seq: 0,
        })
        .unwrap();
    engine.pump(0.);
    let mut now = sim::MOVEMENT_TICK_SECONDS;
    engine.pump(now);
    opening(&engine);
    let map = PrecipitationOcclusionMap::default();
    let mut solids = None;
    let mut peak = [0, 0];
    let mut seen = [false; 2];
    let mut selling = [false; 2];
    let mut idonea_dry = false;
    let mut next = [0.; 2];
    // Exactly the longest poll with no skipped movement slices.
    let step = sim::MOVEMENT_TICK_SECONDS * sim::MAX_MOVEMENT_CATCHUP_SLICES as f64;
    loop {
        while events.try_recv().is_some() {}
        let town = engine.world().unwrap();
        let round = engine.round().unwrap();
        let time = town.current_time.unwrap();
        let sky = town.current_weather.unwrap();
        assert!(now < 2100. && time.day == 2);
        if time.office == Office::Lamplight {
            break;
        }
        let pies = round.pie_basket(town);
        if pies.is_some_and(|b| b.stage == Stage::Selling) {
            selling[usize::from(idonea_dry)] = true;
        }
        if round.weather_shelter(town, town.characters[IDONEA].id()) == Some(Roof::Bread.id()) {
            assert!(pies.is_none(), "Idonea was still trading under cover");
            idonea_dry |= Roof::Bread.waiting(town, round, IDONEA);
        }
        if sky.kind == WeatherKind::Downpour && sky.precipitation >= 0.22 {
            for (i, roof) in [Roof::Bread, Roof::Bellfoot].into_iter().enumerate() {
                let (town, round) = (engine.world().unwrap(), engine.round().unwrap());
                let waiting = town
                    .characters
                    .values()
                    .filter(|a| {
                        let p = a.position_m().as_vec3() + Vec3::Y * EYE_OFFSET;
                        roof.under(p, &map, &Ground::default())
                            && roof.waiting(town, round, a.id().as_str())
                    })
                    .count();
                peak[i] = peak[i].max(waiting);
                if seen[i]
                    || waiting < 2
                    || now < next[i]
                    || sky.precipitation < 0.4
                    || (roof == Roof::Bread
                        && (!idonea_dry || (waiting < 3 && time.fraction < 0.5)))
                {
                    continue;
                }
                next[i] = now + 30.;
                let mut app = stage(
                    engine,
                    &map,
                    solids
                        .take()
                        .unwrap_or_else(crate::city::built_collision_world),
                    roof,
                );
                if let Some(view) = View::choose(&mut app, roof) {
                    let seconds = (time.fraction * 86400.) as u32;
                    println!(
                        "#100 {roof:?} day 2 {:02}:{:02}:{:02} {:?} {:.3} {waiting} waiting {view:?}",
                        seconds / 3600,
                        seconds / 60 % 60,
                        seconds % 60,
                        sky.kind,
                        sky.precipitation
                    );
                    inspect(&mut app, roof, view);
                    seen[i] = true;
                    if let Some(dir) = &dir {
                        let slot = if i == 0 { "rain100" } else { "bell100" };
                        std::fs::write(dir.join(slot), view.drive(seconds)).unwrap();
                        // Capture on the next ordinary poll. No extra time,
                        // commands moving actors or changes to the timeline.
                        handle
                            .try_send(BridgeCommand::Save {
                                slot: slot.into(),
                                host: default(),
                            })
                            .unwrap();
                    }
                }
                solids = app.world_mut().remove_resource::<CollisionWorld>();
                engine = app.world_mut().remove_non_send::<LocalEngine>().unwrap();
            }
        }
        now += step;
        engine.pump(now);
    }
    drop(engine); // join the private writer
    println!(
        "#100 actual dry groups (bread, Bellfoot) {peak:?}, walk-in views {seen:?}, sales before and after {selling:?}"
    );
    assert!(idonea_dry && selling == [true, true]);
    assert!(
        seen[0],
        "no real invitation at the Wickmarket, peak {peak:?}"
    );
    if let Some(dir) = dir {
        assert!(dir.join("rain100.save").is_file());
        assert_eq!(dir.join("bell100.save").is_file(), seen[1]);
        println!("AWNING_100_FIXTURES={}", dir.display());
    }
    passage::record_if_requested(&config);
}

fn stage(
    engine: LocalEngine,
    map: &PrecipitationOcclusionMap,
    solids: CollisionWorld,
    roof: Roof,
) -> App {
    let town = engine.world().unwrap();
    let now = town.current_time.unwrap();
    let mut sky = WorldWeatherState::default();
    sky.receive(town.current_weather.unwrap(), 0.);
    let mut view = WorldSnapshot::from(&town.public_snapshot(&sim::ActorId::from_raw("player")));
    view.actors.retain(|p| {
        p.id.0 == "player"
            || Roof::nearby(Vec3::from(p.position_m) + Vec3::Y * EYE_OFFSET) == Some(roof)
    });
    view.items
        .retain(|i| view.actors.iter().any(|a| a.holds.contains(&i.id)));
    view.offers.retain(|offer| {
        view.actors.iter().any(|a| a.id == offer.giver_id)
            && offer
                .target_id
                .as_ref()
                .is_none_or(|id| view.actors.iter().any(|a| a.id == *id))
    });
    view.road_carts.clear();
    view.marks.clear();
    view.doors.clear();
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(view).unwrap();
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        ControllerPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<StandardMaterial>()
    .init_asset::<Image>()
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        25,
    )))
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<ButtonInput<MouseButton>>()
    .init_resource::<AccumulatedMouseMotion>()
    .init_resource::<PlayerCustodyState>()
    .init_resource::<ConfigMenuState>()
    .init_resource::<MapState>()
    .insert_resource(solids)
    .insert_resource(mirror)
    .insert_resource(map.clone())
    .insert_resource(sky)
    .insert_non_send(engine)
    .insert_resource(WorldClockState {
        present: true,
        day: now.day,
        weekday: now.weekday,
        office: now.office,
        fraction: now.fraction,
        ..default()
    })
    .init_resource::<MovementInbox>()
    .init_resource::<ReflexState>()
    .add_message::<PresentSpeech>()
    .add_message::<PlaySoundEffect>()
    .add_message::<WorldLoaded>()
    .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
    .configure_sets(
        PostUpdate,
        (SmartActorSet::ReconcileMirror, SmartActorSet::Present)
            .chain()
            .after(TransformSystems::Propagate),
    )
    .add_systems(
        PostUpdate,
        (actors::reconcile_actor_views, hands::reconcile_hand_props)
            .chain()
            .in_set(SmartActorSet::ReconcileMirror),
    )
    .add_systems(
        PostUpdate,
        (track_reflex_signals, animate_body_pose)
            .chain()
            .in_set(SmartActorSet::Present),
    );
    hands::pie_basket::install(&mut app);
    install(&mut app);
    // Component only. No winit, renderer, audio device or mouse.
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            visible: false,
            ..default()
        },
        CursorOptions::default(),
    ));
    app.update();
    app.world_mut().write_message(TeleportPlayer {
        position: match roof {
            Roof::Bread => vec3(-9., 0.91, 250.),
            Roof::Bellfoot => vec3(36., 0.91, -157.),
        },
        yaw_degrees: 0.,
        pitch_degrees: 0.,
        fly: true,
    });
    advance(&mut app, 24);
    assert!(welcome(&app).invited.is_none());
    app
}

fn welcome(app: &App) -> &Welcome {
    &app.world().resource::<ReflexState>().welcome
}

fn advance(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
    }
}

fn press(app: &mut App, key: KeyCode, frames: usize) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    advance(app, frames);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
}

fn eyes(app: &mut App) -> Vec3 {
    let w = app.world_mut();
    let player = w.query::<&PlayerController>().single(w).unwrap();
    assert!(player.is_grounded() && !player.flying);
    w.query_filtered::<&GlobalTransform, With<PlayerCamera>>()
        .single(w)
        .unwrap()
        .translation()
}

fn pose(app: &App, e: Entity) -> &BodyPoseState {
    app.world().get::<BodyPoseState>(e).unwrap()
}

fn facing(w: &World, e: Entity) -> Vec2 {
    let rig = w.get::<BodyRig>(e).unwrap();
    w.get::<GlobalTransform>(rig.head)
        .unwrap()
        .forward()
        .xz()
        .normalize()
}

fn inspect(app: &mut App, roof: Roof, view: View) {
    let host = view.host;
    let root = *app.world().get::<Transform>(host).unwrap();
    let id = app.world().get::<ActorId>(host).unwrap().clone();
    assert!(!itch::idle(app.world().non_send::<LocalEngine>(), &id));
    assert!(!pose(app, host).carry_target && pose(app, host).idle_arms.hands_free);
    assert!(app.world().get::<hands::pie_basket::Kit>(host).is_none());
    app.world_mut().write_message(TeleportPlayer {
        position: view.start,
        yaw_degrees: view.yaw,
        pitch_degrees: -5.,
        fly: true,
    });
    advance(app, 8);
    assert!(welcome(app).invited.is_none());
    press(app, KeyCode::Quote, 2);
    let open = eyes(app);
    assert!(
        !app.world()
            .resource::<PrecipitationOcclusionMap>()
            .is_sheltered(open)
    );
    assert_eq!(welcome(app).hand.unwrap().0, host);

    // Check the rendered joints, not just the requested gesture. The
    // forearm curls twice above the counter while the feet stay planted.
    let mut wrists = Vec::new();
    for frame in 0..90 {
        advance(app, 1);
        let w = app.world();
        let body = pose(app, host);
        assert!(body.gesture.is_none() && !body.itch.active());
        assert_eq!(*w.get::<Transform>(host).unwrap(), root);
        if (19..=59).contains(&frame) {
            assert!(body.gaze_blend > 0.99 && !body.idle_arms.active());
            assert!(facing(w, host).dot((open - root.translation).xz().normalize()) > 0.97);
            let rig = w.get::<BodyRig>(host).unwrap();
            let joint = |part| w.get::<GlobalTransform>(part).unwrap().translation();
            let wrist = joint(rig.right_palm);
            assert!(wrist.y > joint(rig.head).y - 0.18);
            wrists.push(wrist);
        }
    }
    let span = |from: usize, to: usize| wrists[from].distance(wrists[to]);
    assert!(
        span(3, 15) > 0.13 && span(15, 27) > 0.13 && span(27, 39) > 0.13,
        "missing curls {wrists:?}"
    );
    assert!(welcome(app).hand.is_none());
    assert!(pose(app, host).gaze_blend < 0.01 && pose(app, host).idle_arms.active());
    assert!(welcome(app).joined.is_none());

    // The W key crosses the hem in real fixed steps. Stop, coast and
    // watch the individual heads track the lens, then release it.
    press(app, KeyCode::KeyW, view.frames);
    advance(app, 32);
    let dry = eyes(app);
    assert!(
        roof.under(
            dry,
            app.world().resource::<PrecipitationOcclusionMap>(),
            &Ground::default()
        ),
        "{open:?} -> {dry:?}"
    );
    let joined = welcome(app).joined.unwrap();
    let looking: Vec<_> = welcome(app)
        .heads
        .iter()
        .copied()
        .filter(|&e| pose(app, e).gaze_blend > 0.98)
        .map(|e| {
            let w = app.world();
            let root = w.get::<Transform>(e).unwrap();
            let body = pose(app, e);
            let (yaw, _) = gaze_aim(root, body.rest.pelvis.scale.y, dry).unwrap();
            let expected = (root.rotation * Quat::from_rotation_y(yaw) * Vec3::NEG_Z).xz();
            let direction = facing(w, e);
            assert!(expected.dot(direction) > 0.97, "head missed moving eye");
            (e, direction)
        })
        .collect();
    println!(
        "#100 {} invited from {open:?}, joined {dry:?} at {joined:.2}, {} heads",
        id.0,
        looking.len()
    );
    assert!(looking.len() >= 2);
    advance(app, 88);
    assert!(welcome(app).heads.is_empty());
    assert!(looking.iter().all(|&(e, _)| pose(app, e).gaze_blend < 0.01));
    assert!(
        looking
            .iter()
            .any(|&(e, at)| facing(app.world(), e).distance(at) > 0.10)
    );
    press(app, KeyCode::KeyS, view.frames);
    advance(app, 30);
    let away = eyes(app);
    assert!(
        !app.world()
            .resource::<PrecipitationOcclusionMap>()
            .is_sheltered(away)
    );
    assert_eq!(welcome(app).invited, Some(roof));
    assert_eq!(welcome(app).joined, Some(joined));
    assert!(welcome(app).hand.is_none());
    app.world_mut().write_message(WorldLoaded);
    advance(app, 1);
    assert!(welcome(app).invited.is_none());
}
