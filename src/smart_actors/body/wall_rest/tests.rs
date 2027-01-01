use super::*;
use crate::{
    city::wall_rest::tests::STREET,
    controller::PlayerController,
    ground::Ground,
    smart_actors::{
        actors,
        bridge::{BridgeCommand, BridgeEvent, BridgeHandle, BridgeInbox},
        hands,
        local_engine::{self, EngineGuard, SaveSettings},
        model::{self, Position, WorldSnapshot},
        targeting::{self, ActorFocus},
    },
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use std::{path::PathBuf, sync::LazyLock, time::Duration};

mod street;

// Use the installed case, ordinary clock, full economy and all the keepers.
// Only the renderer gets a crop. No route is assigned by these tests.
fn start(extra: u32) -> (BridgeHandle, BridgeInbox, EngineGuard, LocalEngine) {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    assert_eq!(config.smart_actors.extra_ambient_npcs, 0);
    config.smart_actors.extra_ambient_npcs = extra;
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.smart_actors.clock.start_office = "waning".into();
    config.weather.mode = "clear".into();
    let (handle, events, guard, mut engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: PathBuf::from("/dev/null"),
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
    let town = engine.world().unwrap();
    let round = engine.round().unwrap();
    assert_eq!(town.characters.len(), 520 + extra as usize);
    assert_eq!(round.enrolled(), 514 + extra as usize);
    assert_eq!(
        round
            .sources()
            .iter()
            .map(|s| s.keeper.as_ref().unwrap().as_str())
            .collect::<Vec<_>>(),
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
        ]
    );
    assert_eq!(
        town.characters
            .values()
            .filter(|c| c.state.resident.is_some())
            .count(),
        extra as usize
    );
    (handle, events, guard, engine)
}

fn snapshot(engine: &LocalEngine) -> WorldSnapshot {
    WorldSnapshot::from(
        &engine
            .world()
            .unwrap()
            .public_snapshot(&sim::ActorId::from_raw("player")),
    )
}

static OPENING: LazyLock<WorldSnapshot> = LazyLock::new(|| {
    let (_handle, _events, _guard, engine) = start(1_000);
    snapshot(&engine)
});

fn yard(mut view: WorldSnapshot) -> WorldMirror {
    let map = &STREET.0;
    view.actors.retain(|a| {
        matches!(
            a.id.0.as_str(),
            "player" | "g6cbb" | "eatan" | "fg4br" | "p002d" | "b0nll"
        ) || a
            .resident
            .as_ref()
            .and_then(|r| r.spot.as_ref())
            .is_some_and(|s| map.0.contains_key(s))
    });
    view.items
        .retain(|i| view.actors.iter().any(|a| a.holds.contains(&i.id)));
    view.offers.clear();
    view.road_carts.clear();
    view.marks.clear();
    view.doors.clear();
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(view).unwrap();
    mirror
}

fn stage(mirror: WorldMirror) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(mirror)
        .insert_resource(STREET.0.clone())
        .insert_resource(WorldClockState {
            present: true,
            day: 2,
            weekday: sim::Weekday::Highmarket,
            office: Office::Waning,
            fraction: 15. / 24.,
            ..default()
        })
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .init_resource::<CollisionWorld>()
        .init_resource::<ActorFocus>()
        .add_message::<WorldLoaded>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            PostUpdate,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                actors::drive_npc_bodies,
                prepare,
                animate_body_pose,
            )
                .chain()
                .before(TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            targeting::update_actor_focus.after(TransformSystems::Propagate),
        );
    app.world_mut().spawn((PlayerCamera, Transform::default()));
    app.world_mut()
        .spawn((PlayerController::default(), Transform::default()));
    app.update();
    app
}

fn camera(app: &mut App, place: Place, distance: f32, side: f32) -> Vec3 {
    let pos = place.wall.point + place.wall.out * distance + place.wall.out.perp() * side;
    let aim = place.wall.point + place.wall.out * 0.2;
    let eye = vec3(pos.x, 1.56, pos.y);
    let w = app.world_mut();
    *w.query_filtered::<&mut Transform, With<PlayerCamera>>()
        .single_mut(w)
        .unwrap() = Transform::from_translation(eye).looking_at(vec3(aim.x, 1., aim.y), Vec3::Y);
    let feet = eye.with_y(0.91);
    w.query_filtered::<&mut Transform, With<PlayerController>>()
        .single_mut(w)
        .unwrap()
        .translation = feet;
    feet
}

fn advance(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

fn root(app: &mut App, id: &ActorId) -> Entity {
    let w = app.world_mut();
    w.query_filtered::<(Entity, &ActorId), With<ActorView>>()
        .iter(w)
        .find(|(_, who)| *who == id)
        .unwrap()
        .0
}

fn phase(app: &App, e: Entity) -> f32 {
    app.world()
        .get::<Idler>(e)
        .unwrap()
        .pose()
        .map_or(0., |f| f.progress)
}

fn selected(mirror: &WorldMirror) -> Vec<(ActorId, Place)> {
    let mut group = Neighbours::default();
    group.choose(mirror, &STREET.0);
    let mut all: Vec<_> = group.0.into_iter().collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn zero_extra_keeps_the_authored_cast_the_seats_the_peg_the_stick_and_the_wheel() {
    let (_handle, _events, _guard, engine) = start(0);
    let before = snapshot(&engine);
    let mirror = yard(before.clone());
    assert!(selected(&mirror).is_empty());
    let mut app = stage(mirror);
    app.insert_non_send(engine);
    advance(&mut app, 4);
    let w = app.world_mut();
    assert_eq!(w.query::<&Idler>().iter(w).count(), 0);
    let e = |id: &str| ActorId(id.into());
    for id in ["g6cbb", "fg4br"] {
        let worker = root(&mut app, &e(id));
        assert!(app.world().get::<seated::Seat>(worker).is_some());
    }
    for id in ["g6cbb", "p002d", "eatan"] {
        let walker = root(&mut app, &e(id));
        let state = app.world().get::<BodyPoseState>(walker).unwrap();
        assert!(state.limp.is_some());
        assert_eq!(state.uses_stick(), id == "eatan");
    }
    let miller = root(&mut app, &e("b0nll"));
    assert!(app.world().get::<Wheelman>(miller).is_some());
    assert_eq!(snapshot(app.world().non_send::<LocalEngine>()), before);
}

// Measure the actual propagated vertices, including both ends of each
// leather sole. Rechecking on both approaches catches head or hat clipping.
fn vertices(w: &World, part: Entity) -> impl Iterator<Item = Vec3> + '_ {
    let transform = w.get::<GlobalTransform>(part).unwrap();
    let mesh = w
        .resource::<Assets<Mesh>>()
        .get(&w.get::<Mesh3d>(part).unwrap().0)
        .unwrap();
    let Some(VertexAttributeValues::Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("mesh has no vertices")
    };
    vertices
        .iter()
        .map(|&v| transform.transform_point(Vec3::from_array(v)))
}

fn contact(w: &World, e: Entity) {
    let rig = w.get::<BodyRig>(e).unwrap();
    let f = w.get::<Idler>(e).unwrap().pose().unwrap();
    let gap = |p: Vec3| (p.xz() - f.wall.point).dot(f.wall.out);
    for (name, height) in [(true, NAME_ANCHOR_Y), (false, SPEECH_ANCHOR_Y)] {
        let anchor = w
            .get::<Children>(e)
            .unwrap()
            .iter()
            .find(|&child| {
                if name {
                    w.get::<NameAnchor>(child).is_some()
                } else {
                    w.get::<SpeechAnchor>(child).is_some()
                }
            })
            .unwrap();
        let position = w.get::<GlobalTransform>(anchor).unwrap().translation();
        assert!(position.distance(f.eyes.translation + Vec3::Y * height) < 0.001);
    }
    let worn = figures::worn(w, e);
    let part = |of: figures::Piece| -> Vec<Vec3> {
        worn.iter()
            .filter(|(piece, _)| *piece == of)
            .map(|&(_, p)| p)
            .collect()
    };
    let nearest = |points: Vec<Vec3>| points.into_iter().map(gap).fold(f32::INFINITY, f32::min);
    // Whoever wraps herself in linen has it between her back and the wall.
    let linen = rig.headgear.map_or(vec![], |hat| heads::worn(w, hat));
    let back = part(figures::Piece::Trunk).into_iter().chain(
        linen
            .iter()
            .filter(|(share, _)| *share > 0.98)
            .map(|&(_, p)| p),
    );
    let back = nearest(back.collect());
    assert!(back.abs() < 0.001, "the back is {back} m off the wall");
    let linen = nearest(linen.into_iter().map(|(_, p)| p).collect());
    assert!(linen >= -0.002, "the hat cuts through by {} m", -linen);
    for of in [
        figures::Piece::LeftArm,
        figures::Piece::RightArm,
        figures::Piece::Skirt,
    ] {
        let clear = nearest(part(of));
        assert!(clear >= -0.002, "{of:?} cuts through by {} m", -clear);
    }
    let clear = nearest(vertices(w, rig.head).collect());
    assert!(clear >= -0.002, "the head cuts through by {} m", -clear);
    // The left boot belongs to the left leg, the right one to the shin that a peg replaces.
    let boots = [figures::Piece::LeftLeg, figures::Piece::RightShin];
    for (i, foot) in rig.feet.into_iter().enumerate() {
        let up = i == usize::from(f.right);
        let points = part(boots[i]);
        assert!(
            points
                .iter()
                .all(|&v| v.y >= f.wall.ground - 0.001 && gap(v) >= -0.001)
        );
        let touching: Vec<_> = points
            .iter()
            .filter(|&&v| {
                if up {
                    gap(v) < 0.001
                } else {
                    v.y - f.wall.ground < 0.001
                }
            })
            .collect();
        // A heel and a toe must both touch. The planted sole inherits
        // the build's hip scale, while a vertical one scales by stature.
        let ankle = w.get::<GlobalTransform>(foot).unwrap().translation();
        let scale = w.get::<Transform>(rig.pelvis).unwrap().scale;
        for end in [-0.058, 0.168] {
            assert!(touching.iter().any(|p| {
                let delta = **p - ankle;
                let along = if up {
                    -delta.y / scale.y
                } else {
                    delta.xz().dot(f.wall.out) / scale.z
                };
                (along - end).abs() < 0.001
            }));
        }
        if up {
            assert!(touching.iter().all(|v| v.y - f.wall.ground > 0.24));
        }
    }
    let torso = w
        .get::<GlobalTransform>(rig.torso)
        .unwrap()
        .affine()
        .inverse();
    for (hand, sign) in [(rig.left_palm, 1.), (rig.right_palm, -1.)] {
        let wrist = torso.transform_point3(w.get::<GlobalTransform>(hand).unwrap().translation());
        assert!(
            wrist.x * sign > 0.045 && wrist.z < -0.15 && wrist.y > 0.06,
            "{wrist:?}"
        );
    }
    // The head hangs forward, and the end of its neck is still down in the collar.
    let id = w.get::<ActorId>(e).unwrap();
    let look = &w.resource::<WorldMirror>().actor(id).unwrap().appearance;
    let head = w.get::<GlobalTransform>(rig.head).unwrap();
    for p in heads::edge_of_the_neck(face_index(look)) {
        let p = torso.transform_point3(head.transform_point(p));
        assert!(p.y < 0.432, "the neck is out of the collar at {p}");
    }
}

/// The yard as it is, and all of it fourteen metres up: people use the walls in both.
#[test]
fn a_yard_high_up_has_its_idlers_too() {
    for up in [0., 14.] {
        let land = Ground::on(move |_| up);
        let mut view = OPENING.clone();
        for actor in &mut view.actors {
            let at = Vec3::from(actor.position_m) + Vec3::Y * up;
            actor.position_m = Position::try_from_vec3(at).unwrap();
        }
        let mirror = yard(view);
        let in_the_street = |(_, place): &(ActorId, Place)| land.tread(place.at).is_none();
        let (id, place) = selected(&mirror).into_iter().find(in_the_street).unwrap();
        let mut app = stage(mirror);
        app.insert_resource(land.clone());
        let mut map = app.world_mut().resource_mut::<Frontages>();
        for wall in map.0.values_mut().filter_map(|spot| spot.wall.as_mut()) {
            wall.ground += up;
        }
        camera(&mut app, place, 2.8, 0.);
        let w = app.world_mut();
        let mut eye = w.query_filtered::<&mut Transform, With<PlayerCamera>>();
        eye.single_mut(w).unwrap().translation.y += up;
        advance(&mut app, 34);
        let e = root(&mut app, &id);
        assert_eq!(phase(&app, e), 1., "{id:?} {up} m up");
    }
}

#[test]
fn actual_mesh_contacts_on_both_builds_while_the_head_tracks_across_the_lane() {
    let mirror = yard(OPENING.clone());
    let group = selected(&mirror);
    let mut app = stage(mirror);
    let mut builds = [false; 2];
    for (id, place) in group {
        let e = root(&mut app, &id);
        let unposed = *app.world().get::<Transform>(e).unwrap();
        let mut yaws = vec![];
        for side in [-2., 2.] {
            camera(&mut app, place, 2.8, side);
            advance(&mut app, 34);
            assert_eq!(phase(&app, e), 1., "{id:?}");
            let w = app.world();
            let actor = w.resource::<WorldMirror>().actor(&id).unwrap();
            builds[usize::from(actor.appearance.build == Build::Female)] = true;
            assert_eq!(*w.get::<Transform>(e).unwrap(), unposed);
            assert_eq!(unposed.translation, Vec3::from(actor.position_m));
            let state = w.get::<BodyPoseState>(e).unwrap();
            assert!(state.gaze_blend > 0.99);
            yaws.push(state.gaze_yaw);
            contact(w, e);
            let rig = w.get::<BodyRig>(e).unwrap();
            let target = w.get::<ActorTarget>(e).unwrap();
            let center = w
                .get::<GlobalTransform>(e)
                .unwrap()
                .transform_point(target.center);
            assert!(
                center.distance(w.get::<GlobalTransform>(rig.pelvis).unwrap().translation())
                    < 0.001
            );
        }
        assert!(yaws[0] > 0.45 && yaws[1] < -0.45, "{id:?} {yaws:?}");
    }
    assert!(builds.into_iter().all(|b| b));
}
