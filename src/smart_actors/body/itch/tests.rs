use super::*;
use crate::smart_actors::{
    SmartActorSet, WorldClockState, actors,
    bridge::{BridgeCommand, BridgeHandle, BridgeInbox},
    hands,
    local_engine::{self, EngineGuard, SaveSettings},
    model::{ActorSnapshot, Position, WorldSnapshot},
    saving::WorldLoaded,
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use sim::custody::pillory::AUBIN;
use std::{path::PathBuf, time::Duration};

mod priority;

const OSANNE: &str = "p0057";
const SIBLE: &str = "p005f";
const EDE: &str = "p009w";

// The unabridged case, including the people who would otherwise be
// reassigned to the wells. Only the renderer gets a crop.
fn opening(office: &str, extra: u32) -> (BridgeHandle, BridgeInbox, EngineGuard, LocalEngine) {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.smart_actors.extra_ambient_npcs = extra;
    config.smart_actors.clock.start_day = 2;
    config.smart_actors.clock.start_office = office.into();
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
    let (town, round) = (engine.world().unwrap(), engine.round().unwrap());
    assert_eq!(
        (town.characters.len(), round.enrolled()),
        (520 + extra as usize, 514 + extra as usize)
    );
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

fn stage(engine: LocalEngine, keep: impl Fn(&ActorSnapshot) -> bool, focus: &str) -> App {
    let time = engine.world().unwrap().current_time.unwrap();
    let mut view = snapshot(&engine);
    let at = view
        .actors
        .iter()
        .find(|p| p.id.0 == focus)
        .unwrap()
        .position_m;
    view.actors.retain(|p| p.id.0 == "player" || keep(p));
    view.items
        .retain(|i| view.actors.iter().any(|a| a.holds.contains(&i.id)));
    view.offers.clear();
    view.road_carts.clear();
    view.marks.clear();
    view.doors.clear();
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(view).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            25,
        )))
        .insert_resource(mirror)
        .insert_non_send(engine)
        .insert_resource(WorldClockState {
            present: true,
            day: time.day,
            weekday: time.weekday,
            office: time.office,
            fraction: time.fraction,
            ..default()
        })
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .init_resource::<hands::HangmanAle>()
        .add_message::<WorldLoaded>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            Update,
            (
                actors::reconcile_actor_views,
                hands::follow_hangman,
                hands::reconcile_hand_props,
            )
                .chain(),
        )
        .configure_sets(
            PostUpdate,
            SmartActorSet::Present
                .after(SmartActorSet::ReconcileMirror)
                .before(TransformSystems::Propagate),
        )
        .add_systems(PostUpdate, animate_body_pose.in_set(SmartActorSet::Present));
    pillory::install(&mut app);
    app.world_mut().spawn((
        PlayerCamera,
        Transform::from_translation(Vec3::from(at) - Vec3::Z * 2.),
    ));
    app
}

fn root(app: &mut App, id: &str) -> Entity {
    let w = app.world_mut();
    w.query_filtered::<(Entity, &ActorId), With<ActorView>>()
        .iter(w)
        .find(|(_, who)| who.0 == id)
        .unwrap()
        .0
}

fn state(app: &App, e: Entity) -> &BodyPoseState {
    app.world().get::<BodyPoseState>(e).unwrap()
}

fn advance(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

// Skip long stretches of standing, then present the transition itself.
fn seek(app: &mut App, seconds: f64) {
    let dt = Duration::from_secs_f64(seconds) - app.world().resource::<Time>().elapsed();
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(dt.max(Duration::from_millis(25)));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(dt));
    app.update();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        25,
    )));
}

fn begin(app: &mut App, e: Entity, cycle: u32) -> f64 {
    let h = &state(app, e).itch;
    let start = (f64::from(cycle) - f64::from(h.phase)) * h.period();
    seek(app, start - 0.08);
    seek(app, start + 0.02);
    assert_eq!(state(app, e).tier, PoseTier::A);
    start
}

fn point(w: &World, frame: Entity, part: Entity, local: Vec3) -> Vec3 {
    let at = |e| w.get::<GlobalTransform>(e).unwrap();
    at(frame)
        .affine()
        .inverse()
        .transform_point3(at(part).transform_point(local))
}

fn ordinary(app: &App, e: Entity) {
    let w = app.world();
    let rig = w.get::<BodyRig>(e).unwrap();
    let assets = w.resource::<BodyAssets>();
    assert!(!state(app, e).itch.active());
    assert_eq!(
        w.get::<Mesh3d>(rig.left_palm).unwrap().0,
        assets.left_hand_mesh
    );
    assert_eq!(
        w.get::<Mesh3d>(rig.right_palm).unwrap().0,
        assets.right_hand_mesh
    );
}

fn mesh(w: &World, palm: Entity) -> &Mesh {
    w.resource::<Assets<Mesh>>()
        .get(&w.get::<Mesh3d>(palm).unwrap().0)
        .unwrap()
}

fn vertices(hand: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
    let Some(VertexAttributeValues::Float32x3(points)) = hand.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing palm vertices")
    };
    points.iter().copied().map(Vec3::from)
}

#[test]
fn staggered_30s_and_120s_beats_rotate_sites_and_pinches() {
    let (_handle, _events, _guard, engine) = opening("dayspring", 0);
    let town = engine.world().unwrap();
    let butcher = &town.characters["p001z"];
    assert_eq!(
        town.area_map
            .containing_area(butcher.position_m())
            .unwrap()
            .id,
        "shambles"
    );
    let mut groups = [HashSet::new(), HashSet::new()];
    let cast = snapshot(&engine);
    for a in &cast.actors {
        let seed = fnv1a(a.id.0.as_bytes());
        let h = Habit::new(&a.appearance, seed);
        let poor = a.appearance.outfit == OutfitClass::Poor;
        let period = if poor { 30. } else { 120. };
        groups[usize::from(poor)].insert(h.phase.to_bits());
        let mut hits = [0; 3];
        let mut follow = [0; 3];
        // Half an hour at liberty, including the butcher in the Shambles.
        let count = if poor { 60 } else { 15 };
        for i in 1..=count {
            let at = (f64::from(i) - f64::from(h.phase)) * period;
            let beat = h.sample(at + 0.01, 0.025, seed).unwrap();
            assert_eq!(beat.cycle, i);
            assert!(h.sample(at + period * 0.5, 0.025, seed).is_none());
            // Do not catch up on a missed lift, or start with a pinch.
            assert!(h.sample(at + 1.4, 0.025, seed).is_none());
            assert!(h.sample(at + 3.8, 0.025, seed).is_none());
            let site = beat.target as usize;
            hits[site] += 1;
            follow[site] += u32::from(beat.pinch);
        }
        // Linen drawn under the chin leaves no way in at the nape: she takes to her crown instead.
        let mut due = [1; 3];
        if h.wrapped {
            due[Target::Crown as usize] += 1;
            due[Target::Nape as usize] = 0;
        }
        assert_eq!(hits, due.map(|n| n * count / 3));
        assert_eq!(follow, due.map(|n| n * count / 15));
    }
    assert!(groups.iter().all(|phases| phases.len() > 5));
}

// Measure the mounted mesh. The middle of a thumbnail is the outermost of the
// points with a nail painted on them. The fingertip is the lowest one.
fn finger(w: &World, frame: Entity, palm: Entity) -> Vec3 {
    let v = vertices(mesh(w, palm))
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap();
    assert!(v.distance(fingers::TIP) < 0.004);
    point(w, frame, palm, v)
}

fn nails(w: &World, rig: &BodyRig) -> f32 {
    let nail = |palm, side: f32| {
        let hand = mesh(w, palm);
        let Some(VertexAttributeValues::Float32x2(uvs)) = hand.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no thumbnail")
        };
        // On the picture of a finger, `FINGER` in hand.py and `finger` in skin_paint.py.
        let (v, _) = vertices(hand)
            .zip(uvs)
            .filter(|(_, [u, v])| (0.73..0.85).contains(u) && (0.89..0.97).contains(v))
            .max_by(|(a, _), (b, _)| (side * a.x).total_cmp(&(side * b.x)))
            .unwrap();
        assert!(v.distance(fingers::nail(side)) < 0.001);
        point(w, rig.torso, palm, v)
    };
    nail(rig.left_palm, -1.).distance(nail(rig.right_palm, 1.))
}

#[test]
fn stone_house_hood_nape_armpit_and_meeting_thumbnails() {
    let (_handle, events, _guard, mut engine) = opening("dayspring", 0);
    for tick in 1..=220 {
        engine.pump(tick as f64 / 5.);
        while events.try_recv().is_some() {}
    }
    let inmates = [AUBIN, OSANNE, SIBLE];
    for who in inmates {
        let person = &engine.world().unwrap().characters[who];
        assert!(engine.world().unwrap().custody.is_confined(person.id()));
        assert!(idle(&engine, &ActorId(who.into())), "{who}");
    }
    let mut app = stage(engine, |a| inmates.contains(&a.id.0.as_str()), AUBIN);
    advance(&mut app, 45);
    for (who, cycle, site, at) in [
        (AUBIN, 2, Target::Crown, 44.498),
        (OSANNE, 1, Target::Nape, 51.696),
        (SIBLE, 1, Target::Armpit, 57.877),
    ] {
        let e = root(&mut app, who);
        let original = *app.world().get::<Transform>(e).unwrap();
        let start = begin(&mut app, e, cycle);
        assert!((start - at).abs() < 0.01);
        assert_eq!(state(&app, e).itch.started, Some(cycle));
        if who == AUBIN {
            assert_eq!(state(&app, e).itch.gear, Headgear::Hood);
        }
        // Present the lift rather than jumping over the transition out of a clasp.
        advance(&mut app, 43);
        let mut trace = Vec::new();
        let mut forearm = Vec::new();
        for i in 0..=60 {
            seek(&mut app, start + 1.12 + i as f64 / 40.);
            let w = app.world();
            let rig = w.get::<BodyRig>(e).unwrap();
            assert_eq!(w.get::<Transform>(e).unwrap(), &original);
            assert!(!state(&app, e).idle_arms.active());
            for anchor in [rig.left_hand, rig.right_hand] {
                assert_eq!(
                    w.get::<Transform>(anchor).unwrap().translation,
                    Vec3::Y * HAND_ANCHOR_Y
                );
            }
            let pad = finger(w, rig.torso, rig.right_palm);
            forearm.push(point(w, rig.torso, rig.right_forearm, Vec3::NEG_Y * 0.24));
            trace.push(match site {
                Target::Crown => {
                    let p = finger(w, rig.head, rig.right_palm);
                    assert!(
                        (0.035..0.083).contains(&p.x)
                            && (0.100..0.12).contains(&p.y)
                            && (-0.09..-0.032).contains(&p.z),
                        "{p:?}"
                    );
                    p.z
                }
                Target::Nape => {
                    // The bowed head has taken the nape forwards with it.
                    assert!((pad.y - 0.455).abs() < 0.004 && pad.z > 0.010, "{pad:?}");
                    let round = pad.xz() - vec2(0., -0.012);
                    assert!((0.035..0.043).contains(&round.length()), "{pad:?}");
                    // On the skin that comes up out of the collar there, a little outside the
                    // modelled neck.
                    let touch = finger(w, rig.head, rig.right_palm);
                    // Nobody picks the details here, and the middling head has its
                    // vertices too far apart to measure a touch against.
                    let near = heads::HeadForm {
                        detail: heads::Detail::Near,
                        ..*w.get::<heads::HeadForm>(rig.head).unwrap()
                    };
                    let near = w.resource::<BodyAssets>().heads.mesh(near);
                    let near = w.resource::<Assets<Mesh>>().get(&near).unwrap();
                    let skin = vertices(near)
                        .map(|v| v.distance(touch))
                        .fold(f32::MAX, f32::min);
                    assert!(skin < 0.019, "{skin} from the nape at {touch:?}");
                    assert!(point(w, rig.torso, rig.right_palm, Vec3::ZERO).z > 0.105);
                    pad.x
                }
                Target::Armpit => {
                    assert!(pad.distance(vec3(-0.171, 0.277, -0.071)) < 0.026, "{pad:?}");
                    let elbow = point(w, rig.torso, rig.left_forearm, Vec3::ZERO);
                    assert!(elbow.y > SHOULDER_Y && elbow.x < -0.37, "{elbow:?}");
                    pad.y
                }
            });
        }
        let peaks = trace
            .windows(3)
            .filter(|v| v[1] > v[0] && v[1] >= v[2])
            .count();
        let span = trace.iter().copied().reduce(f32::max).unwrap()
            - trace.iter().copied().reduce(f32::min).unwrap();
        assert!(forearm.iter().any(|at| at.distance(forearm[0]) > 0.008));
        assert!(
            (5..=7).contains(&peaks) && span > 0.030,
            "{who} {peaks} {span}"
        );
        if who == AUBIN {
            for (seconds, touching) in [(0.75, false), (1.2, true), (1.74, false)] {
                seek(&mut app, start + 2.62 + seconds);
                let w = app.world();
                let rig = w.get::<BodyRig>(e).unwrap();
                let gap = nails(w, rig);
                assert!(
                    if touching { gap < 0.002 } else { gap > 0.085 },
                    "{seconds} {gap}"
                );
                assert!((w.get::<Transform>(rig.head).unwrap().rotation * Vec3::NEG_Z).y < -0.59);
            }
        }
        seek(&mut app, start + if who == AUBIN { 5.04 } else { 3.28 });
        ordinary(&app, e);
        advance(&mut app, 40);
        assert!(state(&app, e).idle_arms.active());
    }
}

fn camera(app: &mut App, eye: Vec3) {
    let w = app.world_mut();
    w.query_filtered::<&mut Transform, With<PlayerCamera>>()
        .single_mut(w)
        .unwrap()
        .translation = eye;
    advance(app, 2);
}

#[test]
fn ede_under_the_iron_brim_at_her_post_drawer_and_seated_worker() {
    use sim::round::{
        Phase,
        seated::{WORKERS, Work},
    };
    let (_handle, events, _guard, mut engine) = opening("dayspring", 0);
    let station = sim::custody::stone_house(&engine.world().unwrap().places).unwrap();
    let mut drawing = false;
    let mut seat = None;
    // Follow the keeper from her authored starting point. Do not fast
    // forward a post, move a well keeper or strip an inventory.
    for tick in 1..=3000 {
        engine.pump(tick as f64 / 5.);
        while events.try_recv().is_some() {}
        let (town, round) = (engine.world().unwrap(), engine.round().unwrap());
        if !drawing {
            for id in round.sources().iter().flat_map(|s| &s.queue) {
                let actor = &town.characters[id];
                if actor.is_settled()
                    && !actor.is_walking()
                    && round
                        .errand_debug(id)
                        .is_some_and(|job| job.phase == Phase::Drawing)
                {
                    assert!(!idle(&engine, &ActorId(id.as_str().into())));
                    drawing = true;
                }
            }
        }
        let ede = &town.characters[EDE];
        if drawing
            && ede.position_m().distance(station.point) <= 6.
            && idle(&engine, &ActorId(EDE.into()))
        {
            seat = WORKERS
                .into_iter()
                .find(|job| *job != Work::Letter && round.seated_work(town, *job).is_some());
            if seat.is_some() {
                break;
            }
        }
    }
    assert!(drawing, "no stationary drawer at any of the nine wells");
    let worker = seat
        .expect("keeper at her threshold and a seated trade")
        .who();
    let at = engine.world().unwrap().characters[EDE]
        .position_m()
        .as_vec3();
    let mut app = stage(engine, |a| [EDE, worker].contains(&a.id.0.as_str()), EDE);
    seated::install(&mut app);
    advance(&mut app, 45);
    let e = root(&mut app, EDE);
    assert!(
        app.world()
            .get::<Transform>(e)
            .unwrap()
            .translation
            .distance(at)
            < 0.001
    );
    let keeper = state(&app, e);
    assert!(keeper.idle_arms.hands_free && !keeper.carry_target);
    assert_eq!(keeper.itch.gear, Headgear::KettleHelm);
    // Inspect a complete crown beat in the independent presentation clock.
    let start = begin(&mut app, e, 1);
    let mut front = f32::MAX;
    let mut back = f32::MIN;
    for i in 0..=60 {
        seek(&mut app, start + 1.12 + i as f64 / 40.);
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        let helmet = rig.headgear.unwrap();
        assert_eq!(
            w.get::<Mesh3d>(helmet).unwrap().0,
            *w.resource::<BodyAssets>()
                .heads
                .hat(heads::Hat::Kettle, false)
        );
        let rim = vertices(mesh(w, helmet))
            .map(|v| point(w, rig.head, helmet, v).y)
            .reduce(f32::min)
            .unwrap();
        let pad = finger(w, rig.head, rig.right_palm);
        assert!((0.007..0.024).contains(&(rim - pad.y)), "{pad:?} rim {rim}");
        assert!((0.074..0.095).contains(&pad.xz().length()) && pad.x > 0.036 && pad.z < -0.035);
        let wrist = point(w, rig.head, rig.right_palm, Vec3::ZERO);
        assert!(wrist.xz().length() > 0.17 && wrist.y < rim - 0.045);
        assert!(
            vertices(mesh(w, rig.right_palm))
                .all(|v| point(w, rig.head, rig.right_palm, v).y < rim)
        );
        front = front.min(pad.z);
        back = back.max(pad.z);
    }
    assert!(back - front > 0.030);

    let e = root(&mut app, worker);
    let at = app.world().get::<Transform>(e).unwrap().translation;
    camera(&mut app, at - Vec3::Z * 2.);
    advance(&mut app, 45);
    let start = begin(&mut app, e, 4);
    for age in [0.12, 1.5, 2.4, 3.8] {
        seek(&mut app, start + age);
        ordinary(&app, e);
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        assert!(w.get::<seated::Seat>(e).unwrap().active());
        assert!(w.get::<Transform>(rig.pelvis).unwrap().translation.y < -0.18);
    }
}
