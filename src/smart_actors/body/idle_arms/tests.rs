use super::*;
use crate::city::water::drips::Pails;
use crate::smart_actors::{
    WorldClockState, actors,
    bridge::{BridgeCommand, BridgeHandle, BridgeInbox},
    hands::{self, HeldProp},
    local_engine::{self, EngineGuard, LocalEngine, SaveSettings},
    model::{ActorSnapshot, MotionSample, OfferSnapshot, Position, WorldSnapshot},
};
use bevy::{asset::AssetPlugin, time::TimeUpdateStrategy};
use cathedral_sim as sim;
use std::{path::PathBuf, sync::OnceLock, time::Duration};

// Keep the installed case, all nine well keepers and every ordinary
// assignment. Only the renderer gets a cut-down copy, never the round.
fn morning(
    dir: PathBuf,
    day: i64,
    office: &str,
) -> (BridgeHandle, BridgeInbox, EngineGuard, LocalEngine) {
    let mut config: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.smart_actors.clock.start_day = day;
    config.smart_actors.clock.start_office = office.into();
    config.weather.mode = "clear".into();
    let (handle, events, guard, mut engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir,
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
    assert_eq!((town.characters.len(), round.enrolled()), (520, 514));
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

fn opening() -> &'static WorldSnapshot {
    static TOWN: OnceLock<WorldSnapshot> = OnceLock::new();
    TOWN.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("idle-arms-{}", std::process::id()));
        let (_handle, _events, _guard, engine) = morning(dir, 5, "dayspring");
        WorldSnapshot::from(
            &engine
                .world()
                .unwrap()
                .public_snapshot(&sim::ActorId::from_raw("player")),
        )
    })
}

fn walk_second(engine: &mut LocalEngine, events: &BridgeInbox, second: usize) {
    for tick in (second - 1) * 5 + 1..=second * 5 {
        engine.pump(tick as f64 / 5.);
        while events.try_recv().is_some() {}
    }
}

// Co-workers share destination nodes in the Yard and at the Tallage.
// On Bellday before service, their normal idle legs are at separate homes.
// Score each camera window independently. Only the time of the save changes.
fn photo_start(dir: PathBuf) -> usize {
    const FIRST: usize = 180; // 06:12
    const LAST: usize = 248; // 06:39:12, leaving time before Dayspring
    // Seconds after load, bearing from the front, priority.
    let views = [
        ("p009x", 3usize, 7usize, 170_f64, 5),
        (WEIGHER, 5, 10, 8., 5),
        ("p003m", 8, 13, -12., 1),
        ("p003n", 10, 16, 15., 1),
        ("p0009", 12, 18, 165., 2),
        (WEIGHER, 14, 21, 14., 4),
        ("b1sbb", 16, 24, 10., 2),
        ("g3ans", 18, 27, -18., 2),
        ("bd7hb", 20, 29, 22., 1),
        (TOBIN, 22, 38, 7., 6),
    ]
    .map(|(who, first, last, angle, weight)| {
        (
            sim::ActorId::from_raw(who),
            first,
            last,
            angle.to_radians(),
            weight,
        )
    });
    let (_handle, events, _guard, mut engine) = morning(dir, 7, "kindling");
    let mut scores = [0; LAST + 1];
    let last_view = views.iter().map(|view| view.2).max().unwrap();
    for second in 1..=LAST + last_view {
        walk_second(&mut engine, &events, second);
        if second < FIRST {
            continue;
        }
        let town = engine.world().unwrap();
        let nav = engine.navigation().unwrap();
        for (id, first, last, bearing, weight) in &views {
            let actor = &town.characters[id];
            if !town.is_present(id) || !actor.is_settled() || actor.is_walking() {
                continue;
            }
            let p = actor.position_m();
            // Same bearing as drive's frame_view. Leave room both for the
            // camera and for two open elbows without another body in shot.
            let yaw = actor.facing_yaw() + *bearing;
            let eye = p - sim::Vec3::new(yaw.sin(), 0., yaw.cos()) * 1.65;
            let middle = p.lerp(eye, 0.5);
            if !nav.segment_walkable_exact(p, eye)
                || town.characters.iter().any(|(other, person)| {
                    other != id
                        && person.position_m().distance_squared(middle) < 1.5 * 1.5
                        && town.is_present(other)
                })
            {
                continue;
            }
            for delay in *first..=*last {
                if let Some(score) = scores.get_mut(second.saturating_sub(delay)) {
                    *score += *weight;
                }
            }
        }
    }
    (FIRST..=LAST).max_by_key(|&s| scores[s]).unwrap()
}

// Only the optional drive producer writes a save. Keep the shared
// renderer fixture independent of the filesystem and of camera timing.
fn export_bellday() {
    let Some(base) = std::env::var_os("CATHEDRAL_4_EVIDENCE_DIR") else {
        return;
    };
    let base = PathBuf::from(base);
    assert!(base.starts_with("/tmp") && base.canonicalize().unwrap() == base);
    let dir = base.join(format!("idle-4-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let start = photo_start(dir.clone());
    let (handle, events, _guard, mut engine) = morning(dir.clone(), 7, "kindling");
    for second in 1..=start {
        walk_second(&mut engine, &events, second);
    }
    let town = engine.world().unwrap();
    for id in ["p009x", WEIGHER, TOBIN] {
        let person = &town.characters[&sim::ActorId::from_raw(id)];
        let p = person.position_m();
        println!(
            "idle4 +{start}s {id} at {:.2}, {:.2} speed {:.2}",
            p.x,
            p.z,
            person.speed()
        );
    }
    handle
        .try_send(BridgeCommand::Save {
            slot: "idle4".into(),
            host: cathedral_backends::save::HostSave::default(),
        })
        .unwrap();
    engine.pump(start as f64 + 0.01);
    drop(engine); // join the private writer
    assert!(dir.join("idle4.save").is_file());
    println!("IDLE_4_FIXTURES={}", dir.display());
}

fn sheet(id: &str) -> &'static ActorSnapshot {
    opening().actors.iter().find(|a| a.id.0 == id).unwrap()
}

fn habit(id: &str) -> Habit {
    Habit::new(id, &sheet(id).appearance, fnv1a(id.as_bytes()))
}

#[test]
fn the_weigher_the_sergeants_and_the_scaffold_apprentice_have_their_own_habits() {
    use OutfitClass::*;
    for (id, class, pair) in [
        ("fe2tn", Notable, [Hook, Hook]),
        ("p00a3", Watch, [Behind, Hook]),
        ("p009x", Watch, [Behind, Hook]),
        ("p009z", Watch, [Behind, Hook]),
        ("bt4hb", Craftsman, [Sleeves, Sleeves]),
    ] {
        assert_eq!(sheet(id).appearance.outfit, class, "{id}");
        assert_eq!(habit(id).pair, pair, "{id}");
    }
    let mut first = std::collections::HashMap::<_, Vec<Stance>>::new();
    for actor in &opening().actors {
        let id = actor.id.0.as_str();
        let h = Habit::new(id, &actor.appearance, fnv1a(id.as_bytes()));
        assert_eq!(h.pair.contains(&Sleeves), id == TOBIN);
        assert_eq!(h.pair[0] == h.pair[1], [TOBIN, WEIGHER].contains(&id));
        assert!(!h.pair.contains(&Prayer));
        if ![TOBIN, WEIGHER].contains(&id) && !SERGEANTS.contains(&id) {
            let ways = ways(actor.appearance.outfit);
            assert!(h.pair.iter().all(|stance| ways.contains(stance)), "{id}");
            let class = class_index(actor.appearance.outfit);
            first.entry(class).or_default().push(h.pair[0]);
        }
        assert!((53.0..=67.0).contains(&h.period));
        let first = (2.5 - f64::from(h.offset)) * f64::from(h.period);
        let (pose, side, weight) = h.sample(first);
        assert_eq!((pose, weight), (h.pair[0], 1.));
        assert_eq!(
            h.sample(first + f64::from(h.period)),
            (h.pair[1], !side, 1.)
        );
        assert_eq!(h.sample(first + 2. * f64::from(h.period)), (pose, side, 1.));
    }
    // In no class do most of them stand alike.
    assert_eq!(first.len(), 7);
    for (class, first) in first.iter().filter(|(_, first)| first.len() > 20) {
        for stance in first {
            let alike = first.iter().filter(|other| *other == stance).count();
            assert!(
                alike * 2 < first.len(),
                "{alike} of {} in class {class}: {stance:?}",
                first.len()
            );
        }
    }
    // Two merchants copy neither stance, cadence nor leading hand.
    let (a, b) = (habit("p003m"), habit("p003n"));
    assert_ne!(a.pair[0], b.pair[0]);
    assert_ne!(a.left_over, b.left_over);
    assert!((a.period - b.period).abs() > 5.);
    assert_eq!(a.sample(84.5), habit("p003m").sample(84.5));
    export_bellday();
}

pub(in crate::smart_actors::body) fn scene(ids: &[&str]) -> WorldSnapshot {
    let actors: Vec<_> = ids
        .iter()
        .copied()
        .chain(["player"])
        .enumerate()
        .map(|(i, id)| {
            let mut actor = sheet(id).clone();
            actor.position_m = Position::new(1.2 * i as f32, 0.91, 0.).unwrap();
            actor.facing_yaw = 0.;
            actor
        })
        .collect();
    let items = opening()
        .items
        .iter()
        .filter(|item| actors.iter().any(|a| a.holds.contains(&item.id)))
        .cloned()
        .collect();
    WorldSnapshot {
        world_revision: 1,
        player_id: opening().player_id.clone(),
        actors,
        items,
        offers: vec![],
        road_carts: vec![],
        marks: vec![],
        doors: vec![],
    }
}

pub(in crate::smart_actors::body) fn present(snapshot: &WorldSnapshot) -> App {
    let mut mirror = WorldMirror::default();
    mirror.replace_snapshot(snapshot.clone()).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(mirror)
        .init_resource::<MovementInbox>()
        .init_resource::<ReflexState>()
        .add_systems(Startup, (setup_body_assets, hands::setup_item_prop_assets))
        .add_systems(
            Update,
            (
                actors::reconcile_actor_views,
                hands::reconcile_hand_props,
                animate_body_pose,
            )
                .chain(),
        );
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0., 1.6, -3.)));
    frames(&mut app, 26);
    app
}

pub(in crate::smart_actors::body) fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

pub(in crate::smart_actors::body) fn root(app: &mut App, id: &str) -> Entity {
    let w = app.world_mut();
    w.query_filtered::<(Entity, &ActorId), With<ActorView>>()
        .iter(w)
        .find(|(_, who)| who.0 == id)
        .unwrap()
        .0
}

pub(in crate::smart_actors::body) fn point(
    w: &World,
    frame: Entity,
    part: Entity,
    local: Vec3,
) -> Vec3 {
    let at = |e| w.get::<GlobalTransform>(e).unwrap();
    at(frame)
        .affine()
        .inverse()
        .transform_point3(at(part).transform_point(local))
}

fn check_cuffs(w: &World, rig: &BodyRig) {
    let sleeve = &w.resource::<BodyAssets>().long_sleeve;
    for (hand, opposite) in [
        (rig.left_palm, rig.right_forearm),
        (rig.right_palm, rig.left_forearm),
    ] {
        let cuff = w
            .get::<Children>(opposite)
            .unwrap()
            .iter()
            .find(|&e| w.get::<Mesh3d>(e).is_some_and(|mesh| &mesh.0 == sleeve))
            .unwrap();
        assert!(w.get::<ActorOutfit>(cuff).is_some());
        let cloth = |e| {
            let material = w
                .get::<MeshMaterial3d<figures::ClothesMaterial>>(e)
                .unwrap();
            (material.0.clone(), w.get::<MeshTag>(e).unwrap().0)
        };
        assert_eq!(cloth(cuff), cloth(rig.body));
        // A strip of wrist still shows. The distal finger rings pass
        // through the other opening and fit inside the taper.
        let inside = |p| point(w, cuff, hand, p);
        assert!(inside(Vec3::ZERO).y < CUFF - 0.01);
        let mesh = w
            .resource::<Assets<Mesh>>()
            .get(&w.get::<Mesh3d>(hand).unwrap().0)
            .unwrap();
        let Some(VertexAttributeValues::Float32x3(vertices)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing hand geometry")
        };
        let mut seen = 0;
        for &v in vertices.iter().filter(|v| v[1] <= -0.10) {
            let p = inside(Vec3::from_array(v));
            assert!(
                (CUFF + 0.03..0.).contains(&p.y) && p.xz().length() < 0.067,
                "{p:?}"
            );
            seen += 1;
        }
        assert!(seen >= LIMB_SECTORS);
    }
}

#[test]
fn seven_distinct_silhouettes_on_the_moving_rigs_and_only_tobin_has_long_cuffs() {
    // Read propagated skin transforms, not pose constants. Whose stance it is does not matter
    // here, only that they come into it as they do into their own.
    let folk = [
        ("fe2tn", Hook),
        ("fr5as", Low),
        ("p009x", Behind),
        ("p003s", Wrist),
        ("p0017", Cross),
        ("p0002", Loose),
        (TOBIN, Sleeves),
    ];
    let mut ids = folk.map(|(id, _)| id).to_vec();
    ids.push("bd7hb");
    let mut app = present(&scene(&ids));
    for (id, stance) in folk {
        let e = root(&mut app, id);
        let mut state = app.world_mut().get_mut::<BodyPoseState>(e).unwrap();
        let arms = &mut state.idle_arms;
        (arms.pair, arms.stands) = ([stance; 2], [stance; 2]);
        // In the middle of the first of them, and the right hand over.
        (arms.period, arms.offset, arms.left_over) = (60.0, 0.4, false);
    }
    frames(&mut app, 4);
    for (id, stance) in folk {
        let e = root(&mut app, id);
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        let centre = |hand| point(w, rig.torso, hand, Vec3::NEG_Y * 0.08);
        let [l, r] = [rig.left_palm, rig.right_palm].map(centre);
        // No elbow stands out to the side, as if they held on to an aching belly.
        let elbows =
            [rig.left_forearm, rig.right_forearm].map(|arm| point(w, rig.torso, arm, Vec3::ZERO));
        if stance != Sleeves {
            assert!(
                elbows.iter().all(|elbow| elbow.x.abs() < 0.30),
                "{id}: {elbows:?}"
            );
        }
        let assets = w.resource::<BodyAssets>();
        let shut = [(rig.left_palm, 0), (rig.right_palm, 1)]
            .map(|(palm, k)| w.get::<Mesh3d>(palm).unwrap().0 == assets.closed_hands[k]);
        assert_eq!(shut, stance.closes(false), "{id}");
        match stance {
            Hook => {
                let thumb = point(w, rig.pelvis, rig.right_palm, vec3(0.052, -0.065, 0.004));
                assert!(
                    (thumb.y - (PELVIS_WAIST_Y - 0.075)).abs() < 0.025,
                    "{thumb:?}"
                );
                assert!(thumb.z < -0.10 && thumb.x > 0.04, "{thumb:?}");
                assert!(l.x < -0.18 && l.y < -0.22, "{l:?}");
            }
            Low => {
                assert!(l.distance(r) < 0.065 && l.x.abs() < 0.03 && r.x.abs() < 0.03);
                assert!(l.y.max(r.y) < -0.10 && l.z.max(r.z) < -0.18, "{l:?} {r:?}");
            }
            Behind => {
                assert!(l.distance(r) < 0.065 && l.x.abs() < 0.03 && r.x.abs() < 0.03);
                assert!(l.y.max(r.y) < -0.08 && l.z.min(r.z) > 0.16, "{l:?} {r:?}");
            }
            Wrist => {
                // The left hand hangs, and the right one is where that wrist is.
                let wrist = point(w, rig.torso, rig.left_palm, Vec3::ZERO);
                assert!(l.y < -0.18 && r.y > l.y + 0.06, "{l:?} {r:?}");
                assert!(r.distance(wrist) < 0.08, "{r:?} {wrist:?}");
            }
            Cross => {
                // One hand in the crook of the elbow, and one on the other upper arm.
                assert!(l.x > 0.11 && r.x < -0.14 && l.z < -0.12 && r.z < -0.12);
                assert!(l.y > 0.05 && r.y > l.y + 0.08, "{l:?} {r:?}");
                let shoulder = point(w, rig.torso, rig.left_upper_arm, Vec3::ZERO);
                let along = (elbows[0] - shoulder).normalize();
                let off = (r - shoulder).reject_from_normalized(along).length();
                assert!((0.04..0.11).contains(&off), "{off}");
            }
            Loose => {
                assert!(
                    l.x < -0.18 && r.x > 0.18 && l.y.max(r.y) < -0.22,
                    "{l:?} {r:?}"
                );
            }
            Sleeves => check_cuffs(w, rig),
            Prayer => unreachable!("nobody's habit"),
        }
    }
    let father = root(&mut app, "bd7hb");
    let w = app.world();
    let rig = w.get::<BodyRig>(father).unwrap();
    for arm in [rig.left_forearm, rig.right_forearm] {
        assert!(
            !w.get::<Children>(arm)
                .unwrap()
                .iter()
                .any(|e| w.get::<ActorOutfit>(e).is_some())
        );
    }
}

#[test]
fn those_at_prayer_fold_their_empty_hands_and_let_go_afterwards() {
    let mut app = present(&scene(&["p0017", TOBIN]));
    app.init_resource::<AtPrayer>()
        .add_systems(Update, hear_prayers.before(animate_body_pose));
    let e = root(&mut app, "p0017");
    let tobin = root(&mut app, TOBIN);
    let upright = app.world().get::<BodyRig>(e).unwrap().head;
    let upright = app.world().get::<Transform>(upright).unwrap().rotation;
    app.world_mut()
        .resource_mut::<AtPrayer>()
        .0
        .insert(ActorId("p0017".into()));
    frames(&mut app, 60);
    let w = app.world();
    let rig = w.get::<BodyRig>(e).unwrap();
    let pressed = [rig.left_palm, rig.right_palm].map(|palm| rotation(w, palm));
    let elbows = [rig.left_forearm, rig.right_forearm].map(|arm| rotation(w, arm));
    for (hand, side) in [(rig.left_palm, -1.), (rig.right_palm, 1.)] {
        let wrist = point(w, rig.torso, hand, Vec3::ZERO);
        let tips = point(w, rig.torso, hand, Vec3::NEG_Y * 0.15);
        assert!(
            (0.02..0.05).contains(&(side * wrist.x)) && tips.x.abs() < 0.05,
            "{wrist} {tips}"
        );
        assert!(
            tips.y > wrist.y + 0.12 && tips.z < wrist.z - 0.03,
            "{wrist} {tips}"
        );
        assert!(wrist.y > 0.08 && wrist.z < -0.17, "{wrist}");
    }
    // The palms face each other: their thumbs are both towards the breast.
    for (hand, side) in [(rig.left_palm, -1.), (rig.right_palm, 1.)] {
        let thumb = point(w, rig.torso, hand, vec3(side * 0.045, -0.075, 0.));
        let middle = point(w, rig.torso, hand, vec3(0., -0.075, 0.));
        assert!(thumb.z > middle.z + 0.02, "{thumb} {middle}");
    }
    let bowed = w.get::<Transform>(rig.head).unwrap().rotation;
    assert!((bowed * Vec3::NEG_Z).y < (upright * Vec3::NEG_Z).y - 0.12);
    check_cuffs(w, w.get::<BodyRig>(tobin).unwrap());

    // From the other end of the church the same hands are seen, and nobody else's stance.
    let w = app.world_mut();
    let camera = w
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(w)
        .unwrap();
    let step = |app: &mut App, z: f32| {
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .z = z;
        frames(app, 3);
    };
    let folded = |app: &App| {
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        [rig.left_palm, rig.right_palm].map(|palm| rotation(w, palm)) == pressed
            && [rig.left_forearm, rig.right_forearm]
                .into_iter()
                .zip(elbows)
                .all(|(arm, near)| rotation(w, arm).abs_diff_eq(near, 1e-4))
    };
    for z in [-60., -150., -60.] {
        step(&mut app, z);
        assert!(folded(&app), "at {z} m");
        assert!(state(&app, e).at_rest, "laid down once at {z} m");
        free_wrists(&app, tobin);
    }
    // Whoever comes to pray over there folds them without being near.
    app.world_mut().resource_mut::<AtPrayer>().0.clear();
    frames(&mut app, 60);
    free_wrists(&app, e);
    assert!(!folded(&app));
    app.world_mut()
        .resource_mut::<AtPrayer>()
        .0
        .insert(ActorId("p0017".into()));
    frames(&mut app, 60);
    assert!(folded(&app));

    step(&mut app, -3.);
    assert!(folded(&app));
    app.world_mut().resource_mut::<AtPrayer>().0.clear();
    frames(&mut app, 60);
    let arms = &state(&app, e).idle_arms;
    assert!(!arms.praying && arms.prayer == 0. && arms.blend == 1.);
}

/// A sergeant clasps his hands behind him. On their way to a prayer they do not go there first.
#[test]
fn whoever_comes_in_to_pray_brings_the_hands_straight_to_the_breast() {
    let mut app = present(&scene(&["p009x"]));
    app.init_resource::<AtPrayer>()
        .add_systems(Update, hear_prayers.before(animate_body_pose));
    let e = root(&mut app, "p009x");
    let id = ActorId("p009x".into());
    // How far behind the breast the two hands are, taken together.
    let behind = |app: &App| {
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        let [l, r] = [rig.left_palm, rig.right_palm]
            .map(|hand| point(w, rig.torso, hand, Vec3::NEG_Y * 0.08));
        (l.z + r.z) / 2.
    };
    assert!(behind(&app) > 0.15);
    for seq in 1..=6 {
        app.world_mut().resource_mut::<MovementInbox>().0.insert(
            id.clone(),
            MotionSample {
                speed: 1.1,
                gait_phase: seq as f32 * 0.1,
                seq,
                ..default()
            },
        );
        app.update();
    }
    free_wrists(&app, e);
    app.world_mut().resource_mut::<AtPrayer>().0.insert(id);
    app.world_mut().resource_mut::<MovementInbox>().0.clear();
    for frame in 0..40 {
        app.update();
        let z = behind(&app);
        assert!(z < -0.05, "{z} in frame {frame}");
    }
    let arms = &state(&app, e).idle_arms;
    assert_eq!((arms.prayer, arms.blend), (1., 1.));
}

/// The list is of whoever is in the nave of the Lanthorn. A load of wood is put away at its
/// doors, the empty hands fold, and outside the wood is on the shoulder again.
#[test]
fn a_load_is_put_away_in_the_nave_and_the_empty_hands_fold() {
    let mut app = present(&scene(&["p0036"]));
    app.init_resource::<AtPrayer>().add_systems(
        Update,
        (hands::follow_nave, hear_prayers)
            .chain()
            .before(hands::reconcile_hand_props),
    );
    let e = root(&mut app, "p0036");
    let stand = |app: &mut App, z: f32| {
        app.world_mut().resource_mut::<MovementInbox>().0.insert(
            ActorId("p0036".into()),
            MotionSample {
                position: vec3(3., 0.91, z),
                ..default()
            },
        );
        frames(app, 60);
    };
    for _ in 0..2 {
        stand(&mut app, 90.);
        check_load(&mut app, "p0036", "firewood", CarryGrip::Shoulder);
        stand(&mut app, 50.);
        let world = app.world_mut();
        assert_eq!(world.query::<&HeldProp>().iter(world).count(), 0);
        assert_eq!(state(&app, e).idle_arms.prayer_weight(), 1.);
        let rig = app.world().get::<BodyRig>(e).unwrap();
        for palm in [rig.left_palm, rig.right_palm] {
            assert!(rotation(app.world(), palm).angle_between(Quat::IDENTITY) > 0.5);
        }
    }
}

/// He takes his hat off at the door of the church and has his own hair there. She keeps her linen on.
#[test]
fn men_bare_their_heads_in_the_nave_and_women_do_not() {
    let mut people = scene(&["p0036", "p0017"]);
    for (actor, (build, headgear)) in people
        .actors
        .iter_mut()
        .filter(|actor| actor.id.0 != "player")
        .zip([
            (Build::Male, Headgear::Brim),
            (Build::Female, Headgear::Coif),
        ])
    {
        actor.appearance.build = build;
        actor.appearance.headgear = headgear;
    }
    let mut app = present(&people);
    app.init_resource::<AtPrayer>()
        .add_systems(Update, hear_prayers.before(animate_body_pose));
    let folk = ["p0036", "p0017"].map(|id| (id, root(&mut app, id)));
    for praying in [false, true, false, true] {
        let list = folk.iter().map(|(id, _)| ActorId((*id).into()));
        app.world_mut().resource_mut::<AtPrayer>().0 = list.filter(|_| praying).collect();
        frames(&mut app, 2);
        let w = app.world();
        for (id, e) in folk {
            let look = &w
                .resource::<WorldMirror>()
                .actor(&ActorId(id.into()))
                .unwrap()
                .appearance;
            let bare = praying && look.build == Build::Male;
            let rig = w.get::<BodyRig>(e).unwrap();
            let hat = *w.get::<Visibility>(rig.headgear.unwrap()).unwrap();
            assert_eq!(hat == Visibility::Hidden, bare, "{id}");
            let form = *w.get::<heads::HeadForm>(rig.head).unwrap();
            assert_eq!(form.covered, !bare, "{id}");
            // So whoever scratches their head reaches down to the hair.
            assert_eq!(state(&app, e).idle_arms.bareheaded(), bare, "{id}");
            let head = &w.get::<Mesh3d>(rig.head).unwrap().0;
            assert_eq!(*head, w.resource::<BodyAssets>().heads.mesh(form), "{id}");
        }
    }
}

// Skip only the middle of a long hold. The real 50 ms presentation
// updates immediately on either side of each change still run.
fn seek(app: &mut App, seconds: f64) {
    let dt = Duration::from_secs_f64(seconds) - app.world().resource::<Time>().elapsed();
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(dt);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(dt));
    app.update();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )));
}

fn state(app: &App, e: Entity) -> &BodyPoseState {
    app.world().get::<BodyPoseState>(e).unwrap()
}

fn rotation(w: &World, e: Entity) -> Quat {
    w.get::<Transform>(e).unwrap().rotation
}

#[test]
fn hands_come_clear_before_moving_from_back_to_front_and_on_the_return() {
    let mut app = present(&scene(&["p009x", TOBIN]));
    let sergeant = root(&mut app, "p009x");
    let tobin = root(&mut app, TOBIN);
    let h = habit("p009x");
    for cycle in [1., 2.] {
        let boundary = (cycle - f64::from(h.offset)) * f64::from(h.period);
        seek(&mut app, boundary - 1.25);
        let mut previous = None::<Vec3>;
        for i in 0..=50 {
            let w = app.world();
            let rig = w.get::<BodyRig>(sergeant).unwrap();
            let hand = point(w, rig.torso, rig.right_palm, Vec3::NEG_Y * 0.10);
            if let Some(prev) = previous {
                assert!(hand.distance(prev) < 0.14, "{prev:?} to {hand:?}");
            }
            if i == 0 || i == 50 {
                if (i == 0) == (cycle == 1.) {
                    assert!(hand.z > 0.16 && hand.x.abs() < 0.03);
                } else {
                    assert!(hand.z < -0.13 && hand.x > 0.09);
                }
            } else if i == 25 {
                assert!(hand.x > 0.20 && hand.y < -0.26, "{hand:?}");
                assert!(rotation(w, rig.right_palm).angle_between(Quat::IDENTITY) < 1e-4);
            }
            previous = Some(hand);
            app.update();
        }
        // Tobin changes the leading hand at his own pace, never copying
        // the sergeant's beat. Both tucks still fit the actual cuff.
        let w = app.world();
        let rig = w.get::<BodyRig>(tobin).unwrap();
        check_cuffs(w, rig);
        let left = point(w, rig.torso, rig.left_palm, Vec3::ZERO);
        assert_eq!(left.y > 0.09, cycle == 2.);
    }
}

fn free_wrists(app: &App, e: Entity) {
    let w = app.world();
    let rig = w.get::<BodyRig>(e).unwrap();
    assert!(!state(app, e).idle_arms.active());
    for palm in [rig.left_palm, rig.right_palm] {
        assert_eq!(rotation(w, palm), Quat::IDENTITY);
    }
}

fn check_load(app: &mut App, id: &str, key: &str, grip: CarryGrip) -> Entity {
    let e = root(app, id);
    free_wrists(app, e);
    let w = app.world_mut();
    let mut props = w.query::<(Entity, &HeldProp, &ChildOf)>();
    let (prop, held, parent) = props.iter(w).find(|(_, p, _)| p.actor.0 == id).unwrap();
    assert_eq!((held.side, held.visual_key.as_str()), (BodySide::Left, key));
    let rig = w.get::<BodyRig>(e).unwrap();
    let state = w.get::<BodyPoseState>(e).unwrap();
    let (rest, ease) = (&state.rest, state.resting_pose());
    let (upper, fore) = carry_arm(grip);
    assert!(
        rotation(w, rig.left_upper_arm).abs_diff_eq(rest.left_upper_arm.rotation * upper, 1e-5)
    );
    assert!(rotation(w, rig.left_forearm).abs_diff_eq(rest.left_forearm.rotation * fore, 1e-5));
    assert_eq!(
        rotation(w, rig.right_forearm),
        ease.right_forearm.over(&rest.right_forearm).rotation
    );
    if grip == CarryGrip::Shoulder {
        assert_eq!(parent.parent(), rig.torso);
        let at = point(w, prop, rig.left_hand, Vec3::Y * hands::PROP_IN_HAND_Y);
        assert!((at.xy().length() - 0.074).abs() < 0.022 && (at.z + 0.31).abs() < 0.04);
    } else {
        assert_eq!(parent.parent(), rig.left_hand);
    }
    prop
}

#[test]
fn the_brass_catch_and_firewood_keep_their_grips_through_switch_offer_and_release() {
    let mut shot = scene(&["p00a3", "p0036", "p002o", TOBIN]);
    let mut app = present(&shot);
    let mott = root(&mut app, "p00a3");
    let tobin = root(&mut app, TOBIN);
    // The case calls it alibi.catch. The installed item has its own id,
    // which the renderer resolves from Mott's inventory through the mirror.
    let mirror = app.world().resource::<WorldMirror>();
    let item = mirror
        .actor(&sheet("p00a3").id)
        .unwrap()
        .holds
        .iter()
        .filter_map(|id| mirror.item(id))
        .find(|held| held.kind == "catch_half")
        .unwrap()
        .id
        .clone();
    let check_clasp = |app: &mut App, holder: &str| {
        let prop = check_load(app, holder, "catch_half", CarryGrip::Palm);
        assert_eq!(app.world().get::<HeldProp>(prop).unwrap().item_id, item);
        prop
    };
    let clasp = check_clasp(&mut app, "p00a3");
    let wood = check_load(&mut app, "p0036", "firewood", CarryGrip::Shoulder);
    check_load(&mut app, "p002o", "blanket", CarryGrip::Palm);
    // A water errand is a handle grip without an inventory item. Both
    // sleeves stay down but the real left hand must hang outside the hip.
    app.insert_resource(Pails([sim::ActorId::from_raw(TOBIN)].into_iter().collect()));
    frames(&mut app, 8);
    free_wrists(&app, tobin);
    let rig = app.world().get::<BodyRig>(tobin).unwrap();
    assert!(app.world().get::<hands::DrawnPail>(tobin).is_some());
    let handle = point(
        app.world(),
        rig.torso,
        rig.left_hand,
        Vec3::Y * hands::PROP_IN_HAND_Y,
    );
    assert!(handle.x < -0.34 && handle.y < -0.22);
    // At 59 seconds both Mott and Osanne have crossed their first
    // boundary. Neither the joints nor the prop entities should change.
    seek(&mut app, 59.);
    assert_eq!(check_clasp(&mut app, "p00a3"), clasp);
    assert_eq!(
        check_load(&mut app, "p0036", "firewood", CarryGrip::Shoulder),
        wood
    );
    free_wrists(&app, tobin);
    app.world_mut().resource_mut::<Pails>().0.clear();
    // A renderer snapshot only. Show the catch changing hands, moving
    // to the offering arm, and finally leaving Tobin free to tuck in.
    let replace = |app: &mut App, shot: &mut WorldSnapshot| {
        shot.world_revision += 1;
        app.world_mut()
            .resource_mut::<WorldMirror>()
            .replace_snapshot(shot.clone())
            .unwrap();
        frames(app, 31);
    };
    shot.actors[0].holds.retain(|i| *i != item);
    shot.actors[3].holds.push(item.clone());
    shot.actors[0].position_m = Position::new(3.6, 0.91, -1.5).unwrap();
    replace(&mut app, &mut shot);
    check_clasp(&mut app, TOBIN);
    shot.offers.push(OfferSnapshot {
        item_id: item.clone(),
        giver_id: sheet(TOBIN).id.clone(),
        target_id: Some(sheet("p00a3").id.clone()),
        created_seq: 1,
    });
    replace(&mut app, &mut shot);
    seek(&mut app, 121.);
    free_wrists(&app, tobin);
    let w = app.world_mut();
    let mut props = w.query::<(&HeldProp, &ChildOf)>();
    let (held, parent) = props.iter(w).find(|(p, _)| p.item_id == item).unwrap();
    assert_eq!(held.actor, sheet(TOBIN).id);
    assert_eq!(held.side, BodySide::Right);
    let rig = w.get::<BodyRig>(tobin).unwrap();
    assert_eq!(parent.parent(), rig.right_hand);
    assert!(point(w, rig.torso, rig.right_hand, Vec3::ZERO).z < -0.30);
    let free = w.get::<BodyRig>(mott).unwrap();
    for palm in [free.left_palm, free.right_palm] {
        assert!(point(w, free.torso, palm, Vec3::NEG_Y * 0.08).z > 0.16);
    }
    shot.offers.clear();
    shot.actors[3].holds.retain(|i| *i != item);
    shot.actors[0].holds.push(item.clone());
    replace(&mut app, &mut shot);
    check_clasp(&mut app, "p00a3");
    check_cuffs(app.world(), app.world().get::<BodyRig>(tobin).unwrap());
}

#[test]
fn a_glance_keeps_the_pose_but_a_wave_speech_sale_grip_dance_and_stride_take_the_arms() {
    let mut app = present(&scene(&["fe2tn"]));
    let e = root(&mut app, "fe2tn");
    let now = |app: &App| app.world().resource::<Time>().elapsed_secs_f64();
    let at = vec3(0.7, 0.91, -1.3);
    let t = now(&app);
    app.world_mut()
        .resource_mut::<ReflexState>()
        .note_sound(at, 10., t);
    frames(&mut app, 5);
    assert!(state(&app, e).gaze_blend > 0.1);
    assert_eq!(state(&app, e).idle_arms.blend, 1.);
    let t = now(&app);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .start_gesture(OneShotGesture::Wave, None, t);
    app.update();
    assert!((0.1..0.9).contains(&state(&app, e).idle_arms.blend));
    frames(&mut app, 6);
    free_wrists(&app, e);
    let rig = app.world().get::<BodyRig>(e).unwrap();
    assert!(point(app.world(), rig.torso, rig.right_forearm, Vec3::ZERO).y > SHOULDER_Y);
    let recover = |app: &mut App| {
        free_wrists(app, e);
        let later = now(app) + 5.;
        seek(app, later);
        frames(app, 31);
        assert_eq!(state(app, e).idle_arms.blend, 1.);
    };
    recover(&mut app);

    let id = sheet("fe2tn").id.clone();
    let t = now(&app);
    app.world_mut()
        .resource_mut::<ReflexState>()
        .note_speech(id.clone(), None, "A pound.", t);
    frames(&mut app, 7);
    assert_eq!(state(&app, e).talk_blend, 1.);
    recover(&mut app);

    let t = now(&app);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .pulse_offer(at, t);
    frames(&mut app, 7);
    assert_eq!(state(&app, e).offer_blend, 1.);
    recover(&mut app);

    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .set_grip(Some(at));
    frames(&mut app, 7);
    assert_eq!(state(&app, e).offer_blend, 1.);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .set_grip(None);
    recover(&mut app);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .set_dance(true);
    frames(&mut app, 7);
    assert_eq!(state(&app, e).dance_blend, 1.);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .set_dance(false);
    recover(&mut app);

    for seq in 1..=6 {
        app.world_mut().resource_mut::<MovementInbox>().0.insert(
            id.clone(),
            MotionSample {
                speed: 1.4,
                gait_phase: seq as f32 * 0.1,
                seq,
                ..default()
            },
        );
        app.update();
    }
    assert_eq!(state(&app, e).walk_blend, 1.);
    app.world_mut().resource_mut::<MovementInbox>().0.clear();
    recover(&mut app);
}

#[test]
fn the_stamping_pair_the_ox_and_the_distance_cut_leave_no_twisted_wrists() {
    let [a, b] = sim::round::one_shadow::CHILDREN;
    let [(alder, _), (renn, _)] = sim::round::hungry_ox::REGULARS;
    let mut app = present(&scene(&[a, b, alder, renn, TOBIN]));
    let tobin = root(&mut app, TOBIN);
    app.insert_resource(WorldClockState {
        present: true,
        office: sim::Office::Waning,
        fraction: 17.0 / 24.0,
        brightness: 0.8,
        ..default()
    });
    app.insert_resource(hands::OxDrinkers([true; 2]));
    frames(&mut app, 8);
    for id in [a, b, alder, renn] {
        let e = root(&mut app, id);
        free_wrists(&app, e);
        if id == alder || id == renn {
            assert!(app.world().get::<hands::LadlePot>(e).is_some());
            assert_eq!(state(&app, e).carry_blend, 1.);
        }
    }
    let w = app.world_mut();
    let camera = w
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(w)
        .unwrap();
    for far in [60., 150.] {
        assert!(state(&app, tobin).idle_arms.active());
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .z = far;
        frames(&mut app, 2);
        free_wrists(&app, tobin);
        let rig = app.world().get::<BodyRig>(tobin).unwrap();
        let state = state(&app, tobin);
        let (rest, ease) = (&state.rest, state.resting_pose());
        assert_eq!(
            rotation(app.world(), rig.left_upper_arm),
            ease.left_upper_arm.over(&rest.left_upper_arm).rotation
        );
        assert_eq!(
            rotation(app.world(), rig.right_forearm),
            ease.right_forearm.over(&rest.right_forearm).rotation
        );
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .z = -3.;
        frames(&mut app, 24);
        check_cuffs(app.world(), app.world().get::<BodyRig>(tobin).unwrap());
    }
}
