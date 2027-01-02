use bevy::{
    core_pipeline::blit::BlitPlugin, ecs::system::RunSystemOnce, shader::ShaderLoader,
    time::TimeUpdateStrategy,
};

use super::*;
use crate::fonts::CathedralFontsPlugin;

const FRAME: Duration = Duration::from_millis(50);

/// The picture over a city that waits for nothing any more, but for the cast.
fn game() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .init_resource::<SmartActorHudState>()
        .add_plugins((CathedralFontsPlugin, OpeningPlugin));
    app.world_mut().spawn((
        PlayerCamera,
        Camera::default(),
        AtmosphereEnvironmentMapLight::default(),
    ));
    missing(&app, 0, 0);
    app
}

fn missing(app: &App, surfaces: usize, programs: usize) {
    let counts = &app.world().resource::<Missing>().0;
    counts.surfaces.store(surfaces, Ordering::Release);
    counts.programs.store(programs, Ordering::Release);
}

fn cast(app: &mut App, connection: ConnectionUiState) {
    let mut hud = app.world_mut().resource_mut::<SmartActorHudState>();
    hud.connection = connection;
}

fn frames(app: &mut App, count: u32) {
    for _ in 0..count {
        app.update();
    }
}

fn opening(app: &App) -> Opening {
    *app.world().resource::<Opening>()
}

/// How much of the picture is painted: its ground, and then its words.
fn painted(app: &mut App) -> Vec<f32> {
    let world = app.world_mut();
    let mut parts = world.query::<(&Ink, &BackgroundColor, Option<&TextColor>)>();
    parts
        .iter(world)
        .map(|(_, ground, words)| words.map_or(ground.0, |words| words.0).alpha())
        .collect()
}

#[test]
fn the_picture_stays_until_nothing_is_missing_and_then_it_fades() {
    let mut app = game();
    // The cast is on its way.
    frames(&mut app, 60);
    assert!(opening(&app).is_dark());
    cast(&mut app, ConnectionUiState::Online);
    for (surfaces, programs) in [(1, 0), (0, 1), (usize::MAX, usize::MAX)] {
        missing(&app, surfaces, programs);
        frames(&mut app, 60);
        assert!(opening(&app).is_dark(), "{surfaces} {programs}");
    }
    // Quiet, but not for long enough: a picture was read and asks for its programs.
    missing(&app, 0, 0);
    frames(&mut app, QUIET_FRAMES - 1);
    missing(&app, 0, 7);
    frames(&mut app, 1);
    missing(&app, 0, 0);
    frames(&mut app, QUIET_FRAMES - 1);
    assert!(opening(&app).is_dark());
    assert_eq!(painted(&mut app), [1.0; 4]);

    frames(&mut app, 1);
    assert_eq!(opening(&app), Opening::Fading(1.0));
    let mut before = painted(&mut app);
    assert_eq!(before, [1.0; 4]);
    let mut fading = 0;
    while opening(&app).is_up() {
        frames(&mut app, 1);
        fading += 1;
        let now = painted(&mut app);
        assert!(now.iter().zip(&before).all(|(now, before)| now < before));
        before = now;
    }
    assert_eq!(before, [0.0; 4]);
    let seconds = FRAME.as_secs_f32() * fading as f32;
    assert!((seconds - FADE_SECONDS).abs() < 0.1, "{seconds}");
}

#[test]
fn a_cast_that_cannot_come_is_not_waited_for_and_the_light_of_the_sky_is() {
    for connection in [ConnectionUiState::Disabled, ConnectionUiState::Offline] {
        let mut app = game();
        cast(&mut app, connection);
        frames(&mut app, QUIET_FRAMES);
        assert!(!opening(&app).is_dark(), "{connection:?}");
    }
    let mut app = game();
    cast(&mut app, ConnectionUiState::Online);
    let world = app.world_mut();
    let camera = world
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(world)
        .unwrap();
    world
        .entity_mut(camera)
        .remove::<AtmosphereEnvironmentMapLight>();
    frames(&mut app, 60);
    assert!(opening(&app).is_dark());
}

#[test]
fn what_never_gets_ready_does_not_keep_the_player_out() {
    let mut app = game();
    missing(&app, 3, 1);
    let patience = PATIENCE.as_millis() / FRAME.as_millis();
    frames(&mut app, patience as u32 - 1);
    assert!(opening(&app).is_dark());
    // The first frame may take no time at all.
    frames(&mut app, 2);
    assert!(!opening(&app).is_dark());
    frames(&mut app, 30);
    assert_eq!(opening(&app), Opening::Gone);
}

#[test]
fn in_the_dark_the_camera_takes_in_the_whole_city_and_shows_none_of_it() {
    let mut app = game();
    let eyes = |app: &mut App| {
        let world = app.world_mut();
        let mut cameras = world.query::<(Has<NoCpuCulling>, &ColorGrading, &Camera)>();
        let (everywhere, grading, camera) = cameras.single(world).unwrap();
        let sky = matches!(camera.clear_color, ClearColorConfig::Default);
        (everywhere, grading.global.exposure, sky)
    };
    frames(&mut app, 5);
    assert_eq!(eyes(&mut app), (true, BLACK, false));
    cast(&mut app, ConnectionUiState::Online);
    frames(&mut app, QUIET_FRAMES);
    assert!(!opening(&app).is_dark());
    assert_eq!(eyes(&mut app), (false, 0.0, true));
}

/// The programs of the city are built for a view with a light of the sky or for one without.
#[test]
fn a_view_expects_the_light_of_the_sky_until_it_has_it() {
    type Lights = RenderViewLightProbes<EnvironmentMapLight>;
    let mut world = World::new();
    world.init_resource::<RenderAssets<GpuImage>>();
    let first = world.spawn(Camera3d::default()).id();
    let mut light =
        EnvironmentMapLight::create_render_view_light_probes(None, &RenderAssets::default());
    light
        .main_entity_to_render_light_probe_index
        .insert(first.into(), 0);
    let lit = world.spawn((Camera3d::default(), light)).id();
    let shadow = world.spawn_empty().id();
    world.run_system_once(expect_the_light_of_the_sky).unwrap();
    let lights = |thing: Entity| {
        let lights = world.get::<Lights>(thing)?;
        Some(lights.main_entity_to_render_light_probe_index.len())
    };
    assert_eq!([first, lit, shadow].map(lights), [Some(0), Some(1), None]);
}

/// The path is the renderer's own. If it moved, the title would come late again, and only
/// the first start of a new version would show it.
#[test]
fn what_lays_the_first_frame_on_the_window_is_read_before_it() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Shader>()
        .init_asset_loader::<ShaderLoader>()
        .add_plugins(BlitPlugin);
    let shader = read_early(app.world().resource::<AssetServer>()).0;
    let started = Instant::now();
    while app
        .world()
        .resource::<Assets<Shader>>()
        .get(&shader)
        .is_none()
    {
        assert!(started.elapsed() < Duration::from_secs(20), "{shader:?}");
        std::thread::sleep(Duration::from_millis(5));
        app.update();
    }
}

#[test]
fn a_load_brings_the_picture_back_in_the_same_frame() {
    let mut app = game();
    cast(&mut app, ConnectionUiState::Online);
    frames(&mut app, 60);
    assert_eq!(opening(&app), Opening::Gone);
    let asked = |app: &App| {
        let counts = &app.world().resource::<Missing>().0;
        counts.asked.load(Ordering::Acquire)
    };
    assert!(!asked(&app));

    app.world_mut().write_message(WorldLoaded);
    frames(&mut app, 1);
    assert!(opening(&app).is_dark() && asked(&app));
    assert_eq!(painted(&mut app), [1.0; 4]);
    frames(&mut app, 60);
    assert_eq!(opening(&app), Opening::Gone);
    assert_eq!(painted(&mut app), [0.0; 4]);
}

/// A night's sleep puts a later city in place of this one, and takes the picture away itself while
/// the lids are still shut.
#[test]
fn nothing_of_the_picture_is_left_after_a_night_in_bed() {
    use crate::{
        sleep::{Sleep, SleepPlugin},
        smart_actors::saving::SaveRequest,
    };
    use bevy::input::mouse::AccumulatedMouseScroll;
    use cathedral_sim::{clock::Office, sleep::Waking};
    let mut app = game();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseScroll>()
        .add_message::<SaveRequest>()
        .add_plugins(SleepPlugin);
    cast(&mut app, ConnectionUiState::Online);
    frames(&mut app, 60);
    assert_eq!(painted(&mut app), [0.0; 4]);

    app.insert_resource(Sleep::in_the_dark());
    frames(&mut app, 2);
    app.world_mut().resource_mut::<Sleep>().fell_asleep();
    frames(&mut app, 2);
    let mut sleep = app.world_mut().resource_mut::<Sleep>();
    sleep.woke(Waking::Bell(Office::Dayspring), 0.5);
    app.world_mut().write_message(WorldLoaded);
    frames(&mut app, 1);
    assert_eq!(painted(&mut app), [1.0; 4], "the city is another one");
    // The eyes open.
    frames(&mut app, 120);
    assert_eq!(opening(&app), Opening::Gone);
    assert_eq!(painted(&mut app), [0.0; 4]);
}
