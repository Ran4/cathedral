use super::*;
use crate::{
    city::home_doors::tests::{NAV, threshold},
    controller::{CollisionWorld, PlayerController},
    smart_actors::{
        SmartActorRuntime, WorldClockState, actors, body,
        bridge::BridgeHandle,
        config_menu::ConfigMenuState,
        hud::SmartActorHudState,
        interaction::{self, InteractionState, PlayerSpatialState},
        inventory_ui::{InventoryUiState, PlayerThings},
        journal_ui::JournalUiState,
        model::{
            ItemId, ItemSnapshot, MotionSample, MovementInbox, OfferSnapshot, Position,
            WorldSnapshot,
        },
        targeting::{self, ActorFocus, WatchSight},
    },
};
use bevy::{
    asset::AssetPlugin,
    camera::{ComputedCameraValues, RenderTargetInfo},
    time::TimeUpdateStrategy,
};
use cathedral_sim::things::Sighting;
use std::{path::Path, time::Duration};

const STEP: f32 = 0.05;

fn present(mut view: DoorwayView, mut doors: ResMut<HomeDoors>) {
    view.present(&mut doors, &NAV, None, STEP, |_| NAV.node_point(939));
}

fn at_door(settled: bool) -> Passage {
    let point = NAV.node_point(939);
    Passage::arrive(
        threshold(939),
        HomeRest::AtDoor,
        &NAV,
        point,
        &Transform::from_translation(point.as_vec3()),
        settled,
    )
    .unwrap()
}

// Renderer only. No simulated journey or scheduler is run with a partial
// population. The checkpoints suite follows the actual 520-person city.
// Use the shipped rig, joints, anchors, movement channel and night lighting.
fn render_app(
    id: &ActorId,
) -> (
    App,
    crossbeam_channel::Receiver<crate::smart_actors::bridge::BridgeCommand>,
) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let town = cathedral_sim::build_world(&seed, default());
    let mut scene =
        WorldSnapshot::from(&town.public_snapshot(&cathedral_sim::ActorId::from_raw("player")));
    scene.actors.retain(|a| a.id == *id || a.id.0 == "player");
    scene
        .items
        .retain(|item| scene.actors.iter().any(|a| a.holds.contains(&item.id)));
    scene.offers.clear();
    scene.road_carts.clear();
    scene.world_revision = 1;
    let at = NAV.node_point(939).as_vec3();
    let porter = scene.actors.iter_mut().find(|a| a.id == *id).unwrap();
    porter.position_m = Position::new(at.x, at.y, at.z).unwrap();
    // Keep an outstanding offer in the mirror while its giver goes
    // indoors. Neither the item nor the offer should be consumed.
    let loaf = ItemId("door_loaf".into());
    porter.holds.push(loaf.clone());
    scene.items.push(ItemSnapshot {
        id: loaf.clone(),
        kind: "loaf".into(),
        name: "loaf".into(),
        display_plural: "loaves".into(),
        visual_key: "loaf".into(),
        quantity: 1,
        metadata: default(),
    });
    scene.offers.push(OfferSnapshot {
        item_id: loaf,
        giver_id: id.clone(),
        target_id: Some(scene.player_id.clone()),
        created_seq: 1,
    });
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(scene).unwrap();
    let mut inbox = MovementInbox::default();
    inbox.0.insert(
        id.clone(),
        MotionSample {
            position: at,
            speed: 1.4,
            ..default()
        },
    );
    let mut runtime = SmartActorRuntime::starting(true);
    runtime.ready = true;
    runtime.connected = true;
    runtime.observe_llm_status("thinking", Some(id));
    let (send, receive) = crossbeam_channel::unbounded();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(inbox)
        .insert_resource(mirror)
        .insert_resource(runtime)
        .insert_resource(WorldClockState {
            present: true,
            brightness: 0.05,
            ..default()
        })
        .insert_resource(BridgeHandle::new(send, default()))
        .insert_resource(PlayerThings {
            watch: Some(id.clone()),
            ..default()
        })
        .init_resource::<PlayerSpatialState>()
        .init_resource::<JournalUiState>()
        .init_resource::<InventoryUiState>()
        .init_resource::<ConfigMenuState>()
        .init_resource::<HomeDoors>()
        .init_resource::<CollisionWorld>()
        .init_resource::<ActorFocus>()
        .init_resource::<SmartActorHudState>()
        .init_resource::<InteractionState>()
        .init_resource::<WatchSight>()
        .init_resource::<body::ReflexState>()
        .add_message::<WorldLoaded>()
        .add_message::<Contact>()
        .add_systems(Startup, body::setup_body_assets)
        .add_systems(
            PostUpdate,
            (
                restore,
                actors::reconcile_actor_views,
                actors::drive_npc_bodies,
                present,
                body::animate_body_pose,
                actors::position_actor_name_labels,
                actors::update_thinking_indicators,
                targeting::update_actor_focus,
                interaction::reconcile_interaction_state,
                targeting::report_watch_sight,
            )
                .chain()
                .after(TransformSystems::Propagate),
        );
    body::lanterns::install(&mut app);
    let player = at + threshold(939).out * 2.8;
    app.world_mut().spawn((
        PlayerController::default(),
        Transform::from_translation(player),
    ));
    app.world_mut().spawn((
        PlayerCamera,
        Transform::from_translation(player + Vec3::Y * 0.65).looking_at(at, Vec3::Y),
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(1920, 1080),
                    scale_factor: 1.,
                }),
                clip_from_view: Mat4::perspective_infinite_reverse_rh(1.2, 16. / 9., 0.1),
                ..default()
            },
            ..default()
        },
    ));
    for _ in 0..5 {
        app.world_mut()
            .resource_mut::<MovementInbox>()
            .0
            .get_mut(id)
            .unwrap()
            .seq += 1;
        app.update();
    }
    (app, receive)
}

fn only<T: Component>(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<T>>()
        .single(app.world())
        .unwrap()
}

fn visible(app: &mut App, root: Entity, id: &ActorId, outside: bool) {
    let label = only::<actors::ActorNameLabel>(app);
    let dots = only::<actors::ThinkingIndicator>(app);
    let world = app.world();
    for entity in [root, label, dots] {
        assert_eq!(
            world.get::<Visibility>(entity) != Some(&Visibility::Hidden),
            outside
        );
    }
    let focus = world.resource::<ActorFocus>();
    assert_eq!(world.resource::<WorldMirror>().offers().len(), 1);
    assert_eq!(
        world.resource::<InteractionState>().active_offer.is_some(),
        outside
    );
    assert_eq!(
        !world.resource::<SmartActorHudState>().offer_card.is_empty(),
        outside
    );
    assert_eq!(
        focus.actor.as_ref().map(|a| &a.actor_id),
        outside.then_some(id)
    );
    assert_eq!(
        focus.item.as_ref().map(|a| &a.actor_id),
        outside.then_some(id)
    );
    let expected = if outside {
        Sighting::Seen
    } else {
        Sighting::Walled
    };
    assert_eq!(
        world.resource::<WatchSight>().0,
        Some((id.clone(), expected))
    );
}

#[test]
fn the_same_rig_steps_inside_loses_its_label_light_and_focus_then_walks_out() {
    let id = ActorId("p000v".into());
    let (mut app, _watch) = render_app(&id);
    let root = only::<ActorView>(&mut app);
    let thigh = app.world().get::<body::BodyRig>(root).unwrap().left_thigh;
    let lamp = only::<PointLight>(&mut app);
    visible(&mut app, root, &id, true);
    let door = threshold(939);
    let leaf = app.world_mut().spawn((HomeLeaf, door.pose(0.))).id();
    let stature = app
        .world()
        .resource::<WorldMirror>()
        .actor(&id)
        .unwrap()
        .appearance
        .stature();
    let locks = app.world().resource::<WorldMirror>().doors().clone();
    app.world_mut().resource_mut::<HomeDoors>().visits.insert(
        id.clone(),
        Visit {
            actor: root,
            leaf,
            walk: at_door(false),
            original: None,
            stature,
        },
    );
    let mut legs = Vec::new();
    let mut steps = 0;
    let mut latches = 0;
    let mut crossed = [false; 2];
    let mut high_step = false;
    for frame in 0..160 {
        if frame == 70 {
            visible(&mut app, root, &id, false);
            assert!(app.world().get::<PointLight>(lamp).is_none());
            assert_eq!(app.world().get::<Transform>(leaf), Some(&door.pose(0.)));
            assert_eq!(latches, 1);
            app.world_mut().resource_mut::<JournalUiState>().open = true;
        }
        if frame == 71 {
            assert_eq!(
                app.world().resource::<WatchSight>().0,
                Some((id.clone(), Sighting::Away))
            );
            app.world_mut().resource_mut::<JournalUiState>().open = false;
        }
        if frame == 90 {
            visible(&mut app, root, &id, false);
            let mut doors = app.world_mut().resource_mut::<HomeDoors>();
            doors
                .visits
                .get_mut(&id)
                .unwrap()
                .walk
                .leave(&NAV, NAV.node_point(939));
        }
        app.update();
        let world = app.world();
        let doors = world.resource::<HomeDoors>();
        let puppet = world.get::<Transform>(root).unwrap();
        let front = (puppet.translation - door.sill).dot(door.out);
        if !doors.hidden(&id) && front < -0.05 {
            crossed[usize::from(frame >= 90)] = true;
            assert!(doors.moving[&leaf].1.amount >= 0.88);
            high_step |= puppet.translation.y > 0.99;
            legs.push(world.get::<Transform>(thigh).unwrap().rotation);
        }
        if (55..90).contains(&frame) {
            assert!(doors.hidden(&id));
            assert!(
                !world
                    .entity(leaf)
                    .get_ref::<Transform>()
                    .unwrap()
                    .is_changed()
            );
        }
        for sound in app.world_mut().resource_mut::<Messages<Contact>>().drain() {
            match sound {
                Contact::Step { at, .. } => {
                    steps += 1;
                    assert!(at.y < 0.18 && at.xz().distance(door.sill.xz()) < 1.);
                }
                Contact::Latch { at } => {
                    assert_eq!(at, door.latch());
                    latches += 1;
                }
            }
        }
    }
    assert_eq!(crossed, [true; 2]);
    assert!(high_step && legs.windows(2).any(|p| p[0].angle_between(p[1]) > 0.015));
    assert!(steps >= 2);
    assert_eq!(latches, 2);
    visible(&mut app, root, &id, true);
    assert_eq!(
        app.world().get::<Transform>(root).unwrap().translation,
        NAV.node_point(939).as_vec3()
    );
    assert_eq!(app.world().resource::<WorldMirror>().doors(), &locks);
    assert!(app.world().resource::<HomeDoors>().visits.is_empty());
}

#[test]
fn sleeping_housemates_share_the_swing_but_only_the_leader_emerges_and_the_latch_falls_once() {
    let mut app = App::new();
    app.init_resource::<HomeDoors>()
        .add_message::<Contact>()
        .add_systems(Update, (restore, present).chain());
    let leaf = app
        .world_mut()
        .spawn((HomeLeaf, threshold(939).pose(0.)))
        .id();
    let ids = ["first", "second"].map(|s| ActorId(s.to_string()));
    for id in ids.iter().rev() {
        let actor = app
            .world_mut()
            .spawn((
                ActorView,
                id.clone(),
                Transform::from_translation(NAV.node_point(939).as_vec3()),
                Visibility::Inherited,
            ))
            .id();
        app.world_mut().resource_mut::<HomeDoors>().visits.insert(
            id.clone(),
            Visit {
                actor,
                leaf,
                walk: at_door(true),
                original: None,
                stature: 1.,
            },
        );
    }
    app.update();
    let mut homes = app.world_mut().resource_mut::<HomeDoors>();
    assert!(homes.moving.is_empty());
    for id in &ids {
        assert!(homes.hidden(id));
        homes
            .visits
            .get_mut(id)
            .unwrap()
            .walk
            .leave(&NAV, NAV.node_point(939));
    }
    let mut latch = 0;
    let mut split = false;
    let mut previous = 0.;
    for frame in 0..100 {
        app.update();
        let homes = app.world().resource::<HomeDoors>();
        if !homes.hidden(&ids[0]) && homes.hidden(&ids[1]) {
            split = true;
        }
        assert!(!homes.hidden(&ids[0]) || homes.hidden(&ids[1]));
        let amount = homes.moving.get(&leaf).map_or(0., |(_, s)| s.amount);
        if homes.visits.values().any(|v| v.walk.stage == Stage::Exit) {
            assert!(
                amount >= previous,
                "shut between two people at frame {frame}"
            );
        }
        previous = amount;
        for contact in app.world_mut().resource_mut::<Messages<Contact>>().drain() {
            if matches!(contact, Contact::Latch { .. }) {
                latch += 1;
            }
        }
    }
    assert!(split && app.world().resource::<HomeDoors>().visits.is_empty());
    assert_eq!(latch, 1);
    assert_eq!(
        app.world().get::<Transform>(leaf),
        Some(&threshold(939).pose(0.))
    );
}

#[test]
fn reverse_a_crossing_or_abandon_an_unopened_door_without_an_extra_latch() {
    let point = NAV.node_point(939);
    let door = threshold(939);
    let mut visit = at_door(false);
    visit.advance(&NAV, point, 0., STEP);
    visit.advance(&NAV, point, 0.8, STEP);
    assert_eq!(visit.position, point.as_vec3().xz());
    visit.leave(&NAV, point);
    assert!(!visit.needs_leaf());
    let mut visit = at_door(false);
    for _ in 0..14 {
        visit.advance(&NAV, point, 1., STEP);
    }
    assert!((visit.position - door.sill.xz()).dot(door.out.xz()) < 0.);
    visit.leave(&NAV, point);
    for _ in 0..25 {
        visit.advance(&NAV, point, 1., STEP);
        assert!(!visit.hidden);
    }
    assert_eq!(visit.stage, Stage::Done);
    assert_eq!(visit.position, point.as_vec3().xz());
    let mut swing = Swing::default();
    let id = ActorId("p000v".into());
    swing.waiting.push_back(id.clone());
    assert!(!swing.advance(1.));
    swing.waiting.clear();
    assert!(!swing.advance(0.2));
    swing.waiting.push_back(id);
    assert!(!swing.advance(0.5));
    swing.waiting.clear();
    assert!(swing.advance(1.));
    assert!(!swing.advance(1.));
}

#[test]
fn all_baked_frontages_join_their_own_door_without_cutting_a_corner() {
    let mut count = 0;
    let mut corners = 0;
    let mut distant = 0;
    for (patch, p) in NAV.resident_places().patches.iter().enumerate() {
        let Some(home) = p.home_building.as_deref() else {
            continue;
        };
        let node = NAV.door(home).unwrap().node;
        let end = NAV.node_point(node);
        for spot in &p.spots {
            let at = spot.position();
            let mut path = passage::connector(&NAV, at, node, Some(patch)).unwrap();
            assert_eq!(path[0], at.as_vec3().xz());
            assert_eq!(path.back(), Some(&end.as_vec3().xz()));
            let mut length = 0.;
            for segment in path.make_contiguous().windows(2) {
                let point = |p: Vec2| Point::new(p.x as f64, cathedral_sim::WALK_Y, p.y as f64);
                assert!(
                    NAV.segment_walkable_exact(point(segment[0]), point(segment[1])),
                    "{}",
                    spot.id
                );
                length += segment[0].distance(segment[1]);
            }
            assert!(length <= 30.001);
            corners += usize::from(path.len() > 2);
            distant += usize::from(at.distance(end) > 20.);
            count += 1;
        }
    }
    assert_eq!((count, distant), (7087, 29));
    assert!(corners > 0);
}
