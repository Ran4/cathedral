use bevy::time::TimeUpdateStrategy;
use cathedral_sim::clock::Weekday;

use super::*;
use crate::fonts::CathedralFontsPlugin;

const FRAME: f32 = 0.05;

/// A player by the bed in the level city, with the lids hung, and nobody to answer what is asked.
/// The mouse and the engine are played by the test.
fn room() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME,
        )))
        .init_resource::<Asked>()
        .add_plugins(CathedralFontsPlugin)
        .init_resource::<Sleep>()
        .add_message::<SleepRequest>()
        .add_message::<SaveRequest>()
        .add_systems(Startup, hang_the_lids)
        .add_systems(
            Update,
            (go_on, lay_the_head, draw_the_lids, note_what_is_asked).chain(),
        );
    let stands = pillow().eye + Vec3::new(0.0, 0.1, 0.0) + level_out() * 0.9;
    app.world_mut().spawn((
        PlayerController::default(),
        Transform::from_translation(stands.with_y(3.9 + 0.91)),
    ));
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0.0, EYE_OFFSET, 0.0)));
    app.update();
    app
}

/// From the pillow out on the floor.
fn level_out() -> Vec3 {
    let pillow = pillow();
    (pillow.sight - pillow.eye).with_y(0.0).normalize()
}

#[derive(Resource, Default)]
struct Asked {
    of_the_engine: Vec<SleepRequest>,
    slots: Vec<String>,
}

fn note_what_is_asked(
    mut asked: ResMut<Asked>,
    mut asks: MessageReader<SleepRequest>,
    mut saves: MessageReader<SaveRequest>,
) {
    asked.of_the_engine.extend(asks.read().copied());
    asked
        .slots
        .extend(saves.read().map(|save| save.slot.clone()));
}

fn at(day: i64, hour: f64, office: Office) -> WorldTime {
    WorldTime {
        day,
        fraction: hour / 24.0,
        office,
        weekday: Weekday::ALL[0],
    }
}

fn sleep(app: &mut App) -> Mut<'_, Sleep> {
    app.world_mut().resource_mut::<Sleep>()
}

fn seconds(app: &mut App, seconds: f32) {
    for _ in 0..(seconds / FRAME).ceil() as u32 {
        app.update();
    }
}

fn eye(app: &mut App) -> (Vec3, Vec3) {
    let world = app.world_mut();
    let mut players = world.query_filtered::<&Transform, With<PlayerController>>();
    let body = *players.single(world).unwrap();
    let mut cameras = world.query_filtered::<&Transform, With<PlayerCamera>>();
    let eye = body * *cameras.single(world).unwrap();
    (eye.translation, *eye.forward())
}

/// How high each lid is, in percent.
fn lids(app: &mut App) -> [f32; 2] {
    let world = app.world_mut();
    let mut parts = world.query::<(&Part, &Node)>();
    [Part::Upper, Part::Lower].map(|lid| {
        let (_, node) = parts.iter(world).find(|(part, _)| **part == lid).unwrap();
        let Val::Percent(height) = node.height else {
            panic!("{:?}", node.height);
        };
        height
    })
}

fn fall_asleep(app: &mut App) {
    sleep(app).stage = Stage::Lying;
    seconds(app, LIE_DOWN_SECONDS + 0.2);
    sleep(app).stage = Stage::Falling(1.0);
    for _ in 0..200 {
        app.update();
        if sleep(app).is_dark() {
            return;
        }
    }
    panic!("awake all night");
}

#[test]
fn heavy_eyes_fall_to_come_up_once_more_and_shut() {
    let way: Vec<f32> = (0..=100).map(|i| heavy(i as f32 / 100.0)).collect();
    assert_eq!((way[0], way[100]), (0.0, 1.0));
    assert!(way.iter().all(|lids| (0.0..=1.0).contains(lids)));
    let steps = way.windows(2).map(|w| w[1] - w[0]);
    let steps: Vec<f32> = steps.filter(|step| *step != 0.0).collect();
    let turns = steps.windows(2).filter(|w| w[0] * w[1] < 0.0);
    assert_eq!(turns.count(), 2);
    // Never so much at once that it looks like a blink of the game.
    let most = way
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    assert!(most < 0.05, "{most}");
}

#[test]
fn the_head_goes_down_on_the_pillow_and_up_again() {
    let mut app = room();
    let (stood, looked) = eye(&mut app);
    assert!((stood.y - 3.9 - 0.91 - EYE_OFFSET).abs() < 1e-4);
    sleep(&mut app).stage = Stage::Lying;
    let mut before = stood;
    for _ in 0..(LIE_DOWN_SECONDS / FRAME) as u32 + 2 {
        app.update();
        let (now, _) = eye(&mut app);
        assert!(
            now.distance(before) < 0.15,
            "a jump of {}",
            now.distance(before)
        );
        before = now;
    }
    let pillow = pillow();
    let (lies, looks) = eye(&mut app);
    assert!(lies.distance(pillow.eye) < 1e-3, "{lies}");
    assert!(looks.dot((pillow.sight - pillow.eye).normalize()) > 0.9999);
    // The mouse turns the head, but not through the headboard.
    let world = app.world_mut();
    let mut players = world.query::<&mut PlayerController>();
    let mut controller = players.single_mut(world).unwrap();
    let ahead = [controller.yaw(), controller.pitch()];
    controller.face(ahead[0] + 2.4, ahead[1] - 1.4);
    app.update();
    let mut players = app.world_mut().query::<&PlayerController>();
    let controller = players.single(app.world()).unwrap();
    // It looked that much past the sight, where the last frame of lying down had it.
    assert!((turn(ahead[0], controller.yaw()) - TURN[0]).abs() < 0.01);
    assert!((controller.pitch() - ahead[1] + TURN[1]).abs() < 0.01);

    sleep(&mut app).stage = Stage::Rising;
    seconds(&mut app, GET_UP_SECONDS + 0.2);
    assert!(sleep(&mut app).is_up());
    let (stands, _) = eye(&mut app);
    assert!(stands.distance(stood) < 1e-3, "{stands} {looked}");
}

#[test]
fn whoever_is_taken_from_the_bed_is_on_their_feet() {
    let mut app = room();
    sleep(&mut app).stage = Stage::Lying;
    seconds(&mut app, 2.0);
    let world = app.world_mut();
    let mut players = world.query_filtered::<&mut Transform, With<PlayerController>>();
    players.single_mut(world).unwrap().translation = Vec3::new(40.0, 0.91, -207.0);
    seconds(&mut app, 0.1);
    assert!(sleep(&mut app).is_up());
    let (stands, _) = eye(&mut app);
    assert!(stands.distance(Vec3::new(40.0, 0.91 + EYE_OFFSET, -207.0)) < 1e-3);
}

#[test]
fn the_engine_is_asked_in_the_dark_and_the_lids_cover_everything() {
    let mut app = room();
    fall_asleep(&mut app);
    // One frame of the dark is anybody's who wants it.
    assert!(app.world().resource::<Asked>().of_the_engine.is_empty());
    seconds(&mut app, 0.1);
    let asked = &app.world().resource::<Asked>().of_the_engine;
    assert_eq!(*asked, [SleepRequest::Until(Office::Dayspring)]);
    let [upper, lower] = lids(&mut app);
    // The soft edge of each, a fifth of it, lies over the other.
    assert!(upper * 0.78 + lower * 0.78 > 101.0, "{upper} {lower}");

    // It will not have it: the eyes open again, and there is no morning to save.
    sleep(&mut app).refused();
    seconds(&mut app, START_UP_SECONDS + 0.2);
    assert!(sleep(&mut app).looks_about());
    assert_eq!(lids(&mut app), [0.0; 2]);
    assert!(app.world().resource::<Asked>().slots.is_empty());
}

#[test]
fn a_dream_has_the_dark_for_as_long_as_it_wants() {
    let mut app = room();
    // Not with open eyes.
    sleep(&mut app).hold();
    assert!(!sleep(&mut app).is_held());
    fall_asleep(&mut app);
    sleep(&mut app).hold();
    seconds(&mut app, 5.0);
    assert!(sleep(&mut app).is_held() && sleep(&mut app).is_dark());
    assert!(app.world().resource::<Asked>().of_the_engine.is_empty());
    // Nothing of ours is in its way.
    let world = app.world_mut();
    let mut parts = world.query::<(&Part, &Visibility)>();
    let whole = parts.iter(world).find(|(part, _)| **part == Part::Whole);
    assert_eq!(whole.unwrap().1, Visibility::Hidden);
    sleep(&mut app).let_go();
    seconds(&mut app, 0.1);
    let asked = &app.world().resource::<Asked>().of_the_engine;
    assert_eq!(*asked, [SleepRequest::Until(Office::Dayspring)]);
}

#[test]
fn the_morning_is_saved_and_told_on_the_pillow() {
    let mut app = room();
    fall_asleep(&mut app);
    seconds(&mut app, 0.1);
    sleep(&mut app).fell_asleep();
    let hour = |office: Office, fraction: f64| Hour {
        day: 1,
        fraction,
        office,
    };
    sleep(&mut app).keeps(hour(Office::Snuffing, 0.99), 10.0);
    assert!(sleep(&mut app).strokes.is_empty());
    sleep(&mut app).keeps(hour(Office::Watch, 0.01), 20.0);
    let strokes = sleep(&mut app).strokes.clone();
    assert_eq!(strokes.len(), Office::Watch.ordinal() as usize);
    assert_eq!(strokes[0], 20.0);
    let words = |app: &mut App| words(&sleep(app), at(1, 7.0, Office::Dayspring), true);
    assert_eq!(words(&mut app), ["00:14", Office::Watch.label()]);

    // A key, and then the engine says that it is over.
    sleep(&mut app).called = true;
    app.update();
    let asked = &app.world().resource::<Asked>().of_the_engine;
    assert_eq!(asked.last(), Some(&SleepRequest::Wake));
    sleep(&mut app).woke(Waking::Themselves, 3.0 / 24.0);
    // The city comes back behind the lids, however long that takes.
    app.insert_resource(Opening::default());
    seconds(&mut app, 3.0);
    assert_eq!(sleep(&mut app).lids(), 1.0);
    assert!(app.world().resource::<Asked>().slots.is_empty());
    app.insert_resource(Opening::Fading(1.0));
    seconds(&mut app, WAKE_SECONDS + 0.2);
    assert_eq!(*app.world().resource::<Opening>(), Opening::Gone);
    assert_eq!(app.world().resource::<Asked>().slots, [SLOT]);
    assert!(sleep(&mut app).looks_about());
    let [_, rest] = words(&mut app);
    let lines: Vec<&str> = rest.lines().collect();
    assert_eq!(lines[0], "You wake in the dark, after 3 hours.");
    assert_eq!(lines[1], "Your door is not locked.");
}

#[test]
fn the_bells_go_by_one_by_one_and_stop_at_both_ends() {
    let mut sleep = Sleep::default();
    let now = at(2, 22.0, Office::Snuffing);
    sleep.until = usual_bell(now);
    assert_eq!(sleep.until, Office::Dayspring);
    let mut passed = vec![sleep.until];
    for _ in 0..12 {
        sleep.step_bell(now, 1);
        passed.push(sleep.until);
    }
    passed.dedup();
    let away: Vec<f64> = passed.iter().map(|b| now.next_ringing(*b)).collect();
    assert!(away.is_sorted(), "{passed:?}");
    assert!(*away.last().unwrap() - now.game_days() <= 1.0);
    for _ in 0..12 {
        sleep.step_bell(now, -1);
    }
    let soonest = now.next_ringing(sleep.until);
    assert!(Office::ALL.iter().all(|b| now.next_ringing(*b) >= soonest));
}

/// The bell that has just rung does so again after a whole day. Nobody is offered that on the pillow.
#[test]
fn whoever_a_bell_has_woken_is_offered_the_next_one() {
    for (rings, hour) in [(Office::Dayspring, 7.0), (Office::Lamplight, 18.0)] {
        let mut sleep = Sleep::in_the_dark();
        sleep.until = rings;
        sleep.fell_asleep();
        sleep.woke(Waking::Bell(rings), 0.4);
        let now = at(3, hour + 0.01, rings);
        assert_eq!(sleep.until, usual_bell(now));
        assert!(now.next_ringing(sleep.until) - now.game_days() < 0.6);
    }
    // A key in the night changes nothing.
    let mut sleep = Sleep::in_the_dark();
    sleep.until = Office::HighWick;
    sleep.fell_asleep();
    sleep.woke(Waking::Themselves, 0.1);
    assert_eq!(sleep.until, Office::HighWick);
}
