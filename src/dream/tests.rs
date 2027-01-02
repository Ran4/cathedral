//! The dream in the town that it is dreamt over, in both cities.

use super::*;
use crate::{
    city::{built_level, built_terraces, laid_floors},
    ground::{City, Ground},
    lantern::{Lantern, LanternOrder, LanternPlugin, is_seen_for_tests},
    weather::PrecipitationOcclusionMap,
};
use bevy::{
    audio::{AudioSink, AudioSinkPlayback},
    ecs::system::RunSystemOnce,
    input::{ButtonState, InputPlugin, keyboard::Key},
    time::TimeUpdateStrategy,
};
use cathedral_backends::save::Dreams;
use std::time::Duration;

mod film;

const STEP: Duration = Duration::from_millis(33);

/// The town, and somebody in it who can sleep.
fn town(climbs: bool) -> App {
    town_with(climbs, |app| {
        PrecipitationOcclusionMap::install(app);
        app.insert_resource(SmoothedWeather::default());
    })
}

fn town_with(climbs: bool, more: impl FnOnce(&mut App)) -> App {
    let mut app = if climbs {
        built_terraces()
    } else {
        built_level()
    };
    if climbs {
        let view = app.world().resource::<View>();
        let ground = Ground::on(view.feet()).with_floors(laid_floors(view));
        app.insert_resource(City::Terraces).insert_resource(ground);
    }
    app.register_required_components::<Mesh3d, Visibility>();
    more(&mut app);
    if !app.is_plugin_added::<TransformPlugin>() {
        app.add_plugins(TransformPlugin);
    }
    app.add_plugins(DreamPlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .init_asset::<AudioSource>()
        .add_plugins(InputPlugin);
    let bed = Transform::from_xyz(-229.0, 5.0, -329.0).with_rotation(Quat::from_rotation_y(0.4));
    app.world_mut()
        .spawn((PlayerController::default(), bed))
        .with_children(|player| {
            player.spawn((
                PlayerCamera,
                Camera3d::default(),
                Projection::Perspective(default()),
                ArtStyle::Limewash,
                Tonemapping::Reinhard,
                Transform::from_xyz(0.0, 0.65, 0.0),
            ));
        });
    app.update();
    app
}

fn eyes(app: &mut App) -> (Transform, ArtStyle, Tonemapping) {
    let mut camera = app
        .world_mut()
        .query_filtered::<(&Transform, &ArtStyle, &Tonemapping), With<PlayerCamera>>();
    let (pose, style, tone) = camera.single(app.world()).unwrap();
    (*pose, *style, *tone)
}

/// Dreams with a raven that flies by itself, and tells how and after how long it woke.
fn night(app: &mut App, goal: Goal, mut sees: impl FnMut(&Night)) -> (Woke, f32) {
    app.world_mut().write_message(FallAsleep);
    let began = std::time::Instant::now();
    app.update();
    let took = began.elapsed().as_secs_f32();
    let all = app.world_mut().query_filtered::<(), With<Dreamt>>();
    let all = { all }.iter(app.world()).count();
    println!("{goal:?}: {all} things of the dream put there in {took:.2} s");
    app.world_mut().write_message(DreamPoke::Fly(goal));
    let mut seconds = 0.0;
    loop {
        app.update();
        seconds += STEP.as_secs_f32();
        if let Some(night) = app.world().resource::<Dream>().night.as_deref() {
            sees(night);
        } else {
            break;
        }
        assert!(seconds < 240.0, "nobody wakes");
    }
    let woke = app.world().resource::<Messages<Woke>>();
    let why = woke.iter_current_update_messages().last();
    (*why.expect("it says why it woke"), seconds)
}

/// What the dream changed is as it was.
fn is_awake(app: &mut App, before: (Transform, ArtStyle, Tonemapping)) {
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(eyes(app), before);
    let world = app.world_mut();
    assert!(!world.contains_resource::<DreamHour>());
    assert!(!world.contains_resource::<DreamtRavens>());
    assert_eq!(world.query::<&Dreamt>().iter(world).count(), 0);
    assert_eq!(world.query::<&PutAway>().iter(world).count(), 0);
    assert_eq!(world.query::<&Cover>().iter(world).count(), 0);
    let weather = world.resource::<SmoothedWeather>();
    assert_eq!(
        weather.visibility_m,
        SmoothedWeather::default().visibility_m
    );
    let mut tower = world.query::<(&Name, &Visibility)>();
    let stands = tower
        .iter(world)
        .filter(|(name, _)| name.starts_with("Lanthorn north tower ["));
    let stands: Vec<_> = stands.map(|(_, shows)| *shows).collect();
    assert!(!stands.is_empty());
    assert!(stands.iter().all(|shows| *shows == Visibility::Inherited));
}

/// The list of the church's heights in `air` against the church that is drawn: over every square
/// metre the two agree, or the raven would fly through its roof or sit beside it in the air.
fn the_church_is_as_high_as_it_is_drawn(app: &mut App) {
    let world = app.world_mut();
    let floor = world
        .run_system_once(|air: Air| air.church())
        .expect("the air");
    let mut drawn = world.query::<(&Name, &Mesh3d, &GlobalTransform)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut high = bevy::platform::collections::HashMap::<IVec2, f32>::default();
    for (name, mesh, place) in drawn.iter(world) {
        let tower = name.starts_with("Lanthorn scaffold") || name.starts_with("Lanthorn north");
        if !name.starts_with("Lanthorn") || tower {
            continue;
        }
        let Some(mesh) = meshes.get(&mesh.0) else {
            continue;
        };
        for triangle in mesh.triangles().unwrap() {
            let corners = triangle
                .vertices
                .map(|corner| place.transform_point(corner));
            let long = corners[0].distance(corners[1]) + corners[0].distance(corners[2]);
            let steps = (long * 1.5).ceil().clamp(1.0, 120.0) as u32;
            for a in 0..=steps {
                for b in 0..=steps - a {
                    let [u, v] = [a, b].map(|n| n as f32 / steps as f32);
                    let at =
                        corners[0] + (corners[1] - corners[0]) * u + (corners[2] - corners[0]) * v;
                    let top = high.entry(at.xz().floor().as_ivec2()).or_insert(-99.0);
                    *top = top.max(at.y - floor);
                }
            }
        }
    }
    let mut wrong = [0; 2];
    let mut all = 0;
    for (cell, top) in &high {
        if *top < 17.0 {
            continue;
        }
        all += 1;
        let told = air::church(cell.as_vec2() + 0.5).unwrap_or(0.0);
        if told > top + 3.0 {
            wrong[0] += 1;
        }
        if told < top - 3.0 {
            wrong[1] += 1;
        }
    }
    println!(
        "church: {all} m² over 17 m, {} told too high, {} too low",
        wrong[0], wrong[1]
    );
    if std::env::var_os("DREAM_CHURCH").is_some() {
        // Only where they differ: how high it is drawn, and how high it is told.
        for z in (-110..90).step_by(2) {
            let cells = (0..72).step_by(2).map(|x| {
                let at = ivec2(x, z);
                let told = air::church(at.as_vec2() + 0.5).unwrap_or(0.0);
                let seen = high.get(&at).copied().unwrap_or(0.0).max(0.0);
                if (told - seen).abs() < 3.0 {
                    "   .   ".to_owned()
                } else {
                    format!("{seen:3.0}/{told:<3.0}")
                }
            });
            println!("{z:4} {}", cells.collect::<String>());
        }
    }
    assert!(wrong[0] + wrong[1] < all / 10, "{wrong:?} of {all}");
}

/// Tells the raven all of the city at once, as the dark does when it falls asleep.
fn know_the_city(app: &mut App) {
    let world = app.world_mut();
    world.insert_resource(Shell::default());
    let began = std::time::Instant::now();
    let mut frames = 0;
    let lay = world.register_system(shell::lay);
    while !world.resource::<Shell>().is_laid() {
        world.run_system(lay).unwrap();
        frames += 1;
    }
    let took = began.elapsed().as_secs_f32();
    println!("the city is laid in {frames} frames, {took:.2} s");
    let dark = DARK_S / STEP.as_secs_f32();
    assert!((frames as f32) < dark, "the eyes wait for the city");
}

/// Everywhere in the city a raven dives at something that is drawn, and never comes out on the other
/// side of it. Where it can sit it has its feet on what is drawn.
fn nothing_is_flown_through(app: &mut App) {
    fn crosses([a, b, c]: [Vec3; 3], from: Vec3, to: Vec3) -> Option<f32> {
        let way = to - from;
        let (one, other) = (b - a, c - a);
        let side = way.cross(other);
        let whole = one.dot(side);
        let u = (from - a).dot(side) / whole;
        let back = (from - a).cross(one);
        let v = way.dot(back) / whole;
        let share = other.dot(back) / whole;
        let hit = u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&share);
        hit.then_some(share)
    }
    let world = app.world_mut();
    world
        .run_system_once(|air: Air, shell: Res<Shell>, meshes: Res<Assets<Mesh>>| {
            let up = Vec3::Y * air.church();
            let tower = Tower::new(&[], &[]);
            let sky = air.with(&tower, |_| 0.0);
            let faces: Vec<[Vec3; 3]> = shell.faces(&meshes).collect();
            // Which faces come near each block of eight metres.
            let mut by_place = bevy::platform::collections::HashMap::<IVec3, Vec<u32>>::default();
            let block = |at: Vec3| (at / 8.0).floor().as_ivec3();
            let mut wide = Vec::new();
            for (n, [a, b, c]) in faces.iter().enumerate() {
                let [low, high] = [a.min(*b).min(*c), a.max(*b).max(*c)].map(block);
                if (high - low).max_element() > 40 {
                    wide.push(n as u32);
                    continue;
                }
                for x in low.x..=high.x {
                    for y in low.y..=high.y {
                        for z in low.z..=high.z {
                            by_place.entry(ivec3(x, y, z)).or_default().push(n as u32);
                        }
                    }
                }
            }
            let first = |from: Vec3, to: Vec3| {
                let steps = (from.distance(to) / 4.0).ceil().max(1.0);
                let mut near: Vec<u32> = (0..=steps as u32)
                    .flat_map(|n| by_place.get(&block(from.lerp(to, n as f32 / steps))))
                    .flatten()
                    .chain(&wide)
                    .copied()
                    .collect();
                near.sort_unstable();
                near.dedup();
                let hits = near.into_iter();
                let hits = hits.filter_map(|n| crosses(faces[n as usize], from, to));
                hits.reduce(f32::min)
            };
            let chance =
                |n: usize, of: f32| ((n as f32 * 12.9898 + of).sin() * 43_758.547).rem_euclid(1.0);
            let (mut dives, mut churches, mut sat, mut stood) = (0, 0, 0, 0);
            let mut through = Vec::new();
            for n in 0..40_000 {
                // Most of them at the cathedral.
                let face =
                    faces[(f64::from(chance(n, 1.0)) * faces.len() as f64) as usize % faces.len()];
                let goal = (face[0] + face[1] + face[2]) / 3.0;
                let at_the_church = goal.x.abs() < 72.0 && (-110.0..84.0).contains(&goal.z);
                if dives > 1_500 || !at_the_church && n % 8 != 0 {
                    continue;
                }
                let (round, pitch) = (chance(n, 2.0) * TAU, -0.15 - 1.3 * chance(n, 3.0));
                let look = Quat::from_euler(EulerRot::YXZ, round, pitch, 0.0) * Vec3::NEG_Z;
                let from = goal - look * 14.0;
                // From where it sees what it dives at.
                if first(from, goal - look * 0.05).is_some()
                    || sky.is_solid(from)
                    || goal.distance(air::ROSE + up) < 10.0
                {
                    continue;
                }
                dives += 1;
                churches += u32::from(at_the_church);
                let mut bird = Raven::aloft(from, round, pitch);
                let fast = 6.0 + 30.0 * chance(n, 4.0);
                bird.throw(look * fast);
                for _ in 0..90 {
                    let before = bird.at;
                    let met = bird.step(Wish::default(), &sky, 1.0 / 60.0);
                    // On to a beam it hops.
                    if let Some(share) = first(before, bird.at).filter(|_| met != Met::Perch) {
                        through.push((before.lerp(bird.at, share), fast));
                        break;
                    }
                    if met == Met::Perch {
                        air.stand(&mut bird, &meshes);
                        sat += 1;
                        let feet = bird.feet();
                        let near = Vec3::Y * 0.03;
                        stood += u32::from(first(feet + near, feet - near).is_some());
                        break;
                    }
                }
            }
            println!(
                "{dives} dives, {churches} of them at the cathedral, and {} faces: {} through, \
                 {sat} sit and {stood} of them on a face",
                faces.len(),
                through.len()
            );
            assert!(dives > 1_000, "{dives}");
            assert!(
                through.is_empty(),
                "{:.1?}",
                &through[..through.len().min(12)]
            );
            // Nine in ten of them. Which dives these are hangs on how many faces the city has, and by
            // another 1,500 it was from 88 to 90 in a hundred.
            assert!(stood * 20 > sat * 17, "{stood} of {sat}");
        })
        .unwrap();
}

fn a_whole_dream(climbs: bool) {
    let mut app = town(climbs);
    the_church_is_as_high_as_it_is_drawn(&mut app);
    know_the_city(&mut app);
    nothing_is_flown_through(&mut app);
    let before = eyes(&mut app);

    // Nothing stands in the way of the flock but the glass.
    app.world_mut()
        .run_system_once(|air: Air| {
            let up = Vec3::Y * air.church();
            let tower = Tower::new(&[], &[]);
            let sky = air.with(&tower, |_| 0.0);
            let seats = [(); BIRDS].map(|()| ROOST + up + Vec3::Y * 0.1);
            let flock = Flock::new(seats, air::ROSE + up, air.church(), |at| air.ground(at));
            let mut far = 3.0;
            while far < flock.length() - 1.0 {
                let (at, _) = flock.along(far);
                for out in [
                    Vec3::ZERO,
                    Vec3::X,
                    Vec3::Z,
                    Vec3::NEG_X,
                    Vec3::NEG_Z,
                    Vec3::NEG_Y,
                ] {
                    let near = at + out * if far > flock.length() - 9.0 { 0.0 } else { 3.0 };
                    if sky.is_solid(near) {
                        let roof = air::church(near.xz());
                        let under = air.under(near);
                        panic!("{near} is in the way, after {far} m: {roof:?}, {under}");
                    }
                }
                far += 1.5;
            }
        })
        .unwrap();

    // With the flock: into the glass after the last of them, and down.
    let mut lowest = f32::INFINITY;
    let mut pitch = 0.0;
    let (why, seconds) = night(&mut app, Goal::Flock, |night| {
        if let Stage::Falls(..) = night.stage {
            assert!(night.flock.is_over());
            lowest = lowest.min(night.raven.at.y - night.church);
            pitch = night.raven.pitch;
        }
    });
    println!("flock: {why:?} after {seconds:.0} s, {lowest:.1} over the floor, looks {pitch:.2}");
    assert_eq!(why, Woke::Fell);
    assert!(seconds < LASTS_S, "{seconds}");
    assert!(pitch < -1.2, "it looks at the ground");
    assert!(
        lowest < 4.0,
        "it lands on the square, and not on a ledge: {lowest}"
    );
    is_awake(&mut app, before);

    // The tower: four wedges, and down it comes, long before the bell.
    let (mut fell, mut off) = (None, 0);
    let mut time = 0.0;
    let (why, seconds) = night(&mut app, Goal::Shores, |night| {
        time = night.time;
        if night.tower.has_fallen() && fell.is_none() {
            fell = Some(night.time);
        }
        off = night.tower.shores_left();
    });
    let fell = fell.expect("the tower stands");
    println!("tower: falls after {fell:.0} s, {why:?} after {seconds:.0} s, {off} shores left");
    assert_eq!(why, Woke::Morning);
    assert!(fell < 130.0, "{fell}");
    assert!(seconds > LASTS_S && seconds < LASTS_S + 15.0);
    is_awake(&mut app, before);

    // Home to the window.
    let (why, seconds) = night(&mut app, Goal::Window, |_| ());
    println!("window: {why:?} after {seconds:.0} s");
    assert_eq!(why, Woke::Window);
    is_awake(&mut app, before);

    // All three things in the first dream.
    assert_eq!(steals(&mut app, 0..1)[0].len(), 3);
    is_awake(&mut app, before);
}

/// One dream after another, in which the raven steals all that glimmers. Tells for each how many
/// seconds had gone when it laid each thing in the nest.
fn steals(app: &mut App, dreams: std::ops::Range<u32>) -> Vec<Vec<f32>> {
    dreams
        .map(|dreams| {
            app.insert_resource(Brought(Dreams {
                had: dreams,
                ..default()
            }));
            let (mut laid, mut last) = (Vec::new(), None);
            let (why, _) = night(app, Goal::Nest, |night| {
                let now = night.hoard.things.map(|thing| thing.place);
                let there = now.iter().filter(|place| **place == Place::Nest).count();
                if there > laid.len() {
                    laid.push(night.time);
                }
                if night.time < LASTS_S - 0.5 {
                    last = Some((night.raven.at, night.hoard.things.map(|thing| thing.at)));
                }
            });
            assert_eq!(why, Woke::Morning);
            let brought = app.world().resource::<Brought>().0;
            assert_eq!(brought.had, dreams + 1);
            assert_eq!(brought.nest.count_ones() as usize, laid.len());
            println!("nest {dreams}: laid at {laid:.0?} s; at last {last:.0?}");
            laid
        })
        .collect()
}

#[test]
fn a_raven_dreams_over_the_city_that_climbs() {
    a_whole_dream(true);
}

/// The lids fall to in a bed, and the dream has the dark before the night does.
#[test]
fn a_sleeper_dreams_in_the_dark_before_the_night() {
    let mut app = town(true);
    let at = |app: &mut App, day: i64, hour: f64| {
        let fraction = hour / 24.0;
        app.insert_resource(WorldClockState {
            present: true,
            day,
            fraction,
            ..default()
        });
        app.insert_resource(Sleep::in_the_dark());
        app.update();
    };
    let dreams = |app: &App| app.world().resource::<Dream>().night.is_some();
    let sleep = |app: &App| app.world().resource::<Sleep>().clone();

    // Not in the middle of the day.
    at(&mut app, 3, 13.0);
    app.update();
    assert!(!sleep(&app).is_held() && !dreams(&app));

    // On the first night, and Esc ends it: one starts up, and is not in the dark any more.
    at(&mut app, 3, 23.0);
    assert!(sleep(&app).is_held());
    app.update();
    assert!(dreams(&app));
    for _ in 0..30 {
        app.update();
    }
    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::Escape,
        logical_key: Key::Escape,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    for _ in 0..30 {
        app.update();
    }
    assert!(!dreams(&app) && !sleep(&app).is_held() && !sleep(&app).is_dark());

    // To bed again after midnight, and it is the same night.
    at(&mut app, 4, 1.0);
    app.update();
    assert!(!sleep(&app).is_held() && !dreams(&app));

    // When the bell has struck in the dream the night begins.
    app.insert_resource(Brought::default());
    at(&mut app, 4, 22.0);
    app.update();
    let mut dream = app.world_mut().resource_mut::<Dream>();
    dream.night.as_deref_mut().unwrap().stage = Stage::Ends(Woke::Morning, BELL_S);
    app.update();
    app.update();
    assert!(!dreams(&app) && !sleep(&app).is_held() && sleep(&app).is_dark());
}

/// The ears shut with the eyes, and the dream has a silence of its own. The town is not heard in
/// between, nor behind the dream.
#[test]
fn the_town_is_silent_from_the_lids_till_the_morning() {
    // In the game the ears are there before the dream is, and so they are here.
    let mut app = town_with(true, |app| {
        PrecipitationOcclusionMap::install(app);
        app.insert_resource(SmoothedWeather::default())
            .init_resource::<Sleep>()
            .add_systems(Last, crate::sleep::shut_the_ears);
    });
    let (mixer, _out) = rodio::mixer::mixer(
        rodio::ChannelCount::new(2).unwrap(),
        rodio::SampleRate::new(44_100).unwrap(),
    );
    let player = rodio::Player::connect_new(&mixer);
    let crowd = app.world_mut().spawn(AudioSink::new(player)).id();
    let is_silent = |app: &App| app.world().get::<AudioSink>(crowd).unwrap().is_muted();
    let dreams = |app: &App| app.world().resource::<Dream>().night.is_some();
    let at = |hour: f64| WorldClockState {
        present: true,
        day: 3,
        fraction: hour / 24.0,
        ..default()
    };
    // The eyes are shut, and a night with a dream comes.
    app.insert_resource(at(13.0))
        .insert_resource(Sleep::in_the_dark());
    app.update();
    assert!(is_silent(&app) && !dreams(&app));
    app.insert_resource(at(23.0));
    let heard = |app: &mut App, frames: u32| {
        let heard = (0..frames).filter(|_| {
            app.update();
            !is_silent(app)
        });
        heard.collect::<Vec<_>>()
    };
    assert_eq!(heard(&mut app, 30), [0; 0]);
    assert!(dreams(&app));
    // The bell strikes in the dream, and the night goes by.
    let mut dream = app.world_mut().resource_mut::<Dream>();
    dream.night.as_deref_mut().unwrap().stage = Stage::Ends(Woke::Morning, BELL_S);
    assert_eq!(heard(&mut app, 3), [0; 0]);
    assert!(!dreams(&app) && app.world().resource::<Sleep>().is_dark());
    app.insert_resource(Sleep::in_bed());
    app.update();
    assert!(!is_silent(&app));
}

/// When the bell has struck it is over, and nothing that the raven flies into wakes the sleeper in
/// the middle of the night.
#[test]
fn no_raven_dies_after_the_bell() {
    let mut app = town(true);
    app.world_mut().write_message(FallAsleep);
    let stage = |app: &App| {
        let dream = app.world().resource::<Dream>();
        dream.night.as_deref().map(|night| night.stage)
    };
    while stage(&app) != Some(Stage::Aloft) {
        app.update();
    }
    let mut dream = app.world_mut().resource_mut::<Dream>();
    let night = dream.night.as_deref_mut().unwrap();
    night.stage = Stage::Ends(Woke::Morning, 0.0);
    let before = air::ROSE + Vec3::Y * (night.church + 0.5) + Vec3::Z * 4.0;
    app.world_mut().write_message(DreamPoke::Put {
        at: before,
        yaw: 0.0,
        pitch: 0.0,
    });
    let mut why = None;
    for _ in 0..300 {
        app.update();
        let woke = app.world().resource::<Messages<Woke>>();
        why = woke.iter_current_update_messages().last().copied();
        if why.is_some() {
            break;
        }
    }
    assert_eq!(why, Some(Woke::Morning));
}

/// The one who sleeps had the map before them and a lantern that burns.
#[test]
fn a_raven_has_neither_the_map_nor_the_lantern() {
    let mut app = town_with(true, |app| {
        app.init_resource::<MapState>()
            .init_asset::<Font>()
            .init_asset::<StandardMaterial>()
            .add_systems(Update, crate::map::toggle_map)
            .add_plugins(LanternPlugin);
    });
    let frames = |app: &mut App, n: u32| (0..n).for_each(|_| app.update());
    let map = |app: &App| app.world().resource::<MapState>().open;
    let lantern = |app: &App| {
        let lit = app.world().resource::<Lantern>().is_lit();
        (lit, is_seen_for_tests(app.world()))
    };
    app.world_mut().write_message(LanternOrder::Lit);
    frames(&mut app, 30);
    assert_eq!(lantern(&app), (true, true));
    app.world_mut().resource_mut::<MapState>().open = true;
    frames(&mut app, 2);
    assert!(map(&app));

    app.world_mut().write_message(FallAsleep);
    frames(&mut app, 2);
    assert!(!map(&app));
    for key in [KeyCode::KeyM, KeyCode::KeyQ] {
        app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Space,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        frames(&mut app, 30);
        assert!(!map(&app));
        assert_eq!(lantern(&app), (true, false));
    }

    // It burns as it did when one wakes.
    let mut dream = app.world_mut().resource_mut::<Dream>();
    dream.night.as_deref_mut().unwrap().stage = Stage::Ends(Woke::Called, CALLED_S);
    frames(&mut app, 3);
    assert!(app.world().resource::<Dream>().night.is_none());
    assert_eq!(lantern(&app), (true, true));
}

mod slow {
    use super::*;

    #[test]
    #[ignore = "slow: builds the other city"]
    fn a_raven_dreams_over_the_level_city() {
        a_whole_dream(false);
    }

    /// Wherever they lie, there is a way down to them, and time enough.
    #[test]
    #[ignore = "slow: twelve whole dreams"]
    fn everything_that_glimmers_can_be_brought_home() {
        for climbs in [true, false] {
            let mut app = town(climbs);
            for laid in steals(&mut app, 0..12) {
                assert_eq!(laid.len(), 3);
            }
        }
    }

    /// From the tower over the roofs to the market, down on a roof there, and off again.
    #[test]
    #[ignore = "slow: builds the city"]
    fn it_flies_to_the_wickmarket_and_lands_there() {
        let mut app = town(true);
        know_the_city(&mut app);
        app.world_mut()
            .run_system_once(|air: Air| {
                let up = Vec3::Y * air.church();
                let tower = Tower::new(&[], &[]);
                let sky = air.with(&tower, |_| 0.0);
                let mut bird = Raven::on(ROOST + up, PI, 0.0);
                let market = vec2(-17.4, 246.8);
                let over = market.extend(air.ground(market) + 16.0).xzy();
                let (dt, mut seconds) = (1.0 / 60.0, 0.0);
                while bird.at.distance(over) > 12.0 {
                    bird.step(flock::after(&bird, over, dt), &sky, dt);
                    seconds += dt;
                    assert!(seconds < 40.0, "{}", bird.at);
                }
                let there = seconds;
                let down = market.extend(air.ground(market)).xzy();
                while !bird.sits {
                    let wish = Wish {
                        beat: bird.speed < 5.0,
                        brake: bird.speed > 7.0,
                        ..flock::after(&bird, down, dt)
                    };
                    bird.step(wish, &sky, dt);
                    seconds += dt;
                    assert!(seconds < 70.0, "{}", bird.at);
                }
                println!(
                    "there after {there:.0} s, sits at {} after {seconds:.0}",
                    bird.feet()
                );
                assert!(bird.feet().distance(down) < 12.0);
            })
            .unwrap();
    }
}
