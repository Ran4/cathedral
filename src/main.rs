mod art_style;
mod city;
mod config;
mod controller;
mod dream;
mod drive;
mod evening;
mod fonts;
mod ground;
mod lantern;
mod map;
mod materials;
mod mesh_batch;
mod nav_overlay;
mod opening;
mod perf;
mod scene;
mod screenshot;
mod session_log;
mod sleep;
mod slope;
mod smart_actors;
mod soundscape;
mod start;
#[cfg(test)]
mod terrain_trial;
mod ui;
mod weather;

use bevy::app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, MonitorSelection, WindowMode, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use city::CityPlugin;
use config::{PersistedConfig, load_config};
use controller::ControllerPlugin;
use fonts::CathedralFontsPlugin;
use lantern::LanternPlugin;
use map::MapPlugin;
use nav_overlay::NavDebugPlugin;
use scene::CathedralPlugin;
use screenshot::CathedralScreenshotPlugin;
use smart_actors::SmartActorsPlugin;
use soundscape::SoundscapePlugin;
use ui::HudPlugin;
use weather::WeatherPlugin;

fn main() {
    game().run();
}

/// The whole game, ready to run. The private picture host in
/// [`terrain_trial`] starts this same app from the test binary, so what it
/// photographs is what a player would get.
fn game() -> App {
    start::begin();
    // The session directory must exist before anything logs, screenshots, or
    // starts the actor engine; all three consume this process-wide state.
    session_log::init();
    // The speech workers are subprocesses and write to their own stderr. Route
    // it into `logs.jsonl` under the worker's own source name (`stt` / `tts`),
    // so a session log still accounts for every line the run produced.
    cathedral_backends::set_log_sink(std::sync::Arc::new(|source: &str, line: &str| {
        eprintln!("[smart actors/{source}] {line}");
        session_log::log_line(source, "INFO", line);
    }));
    let mut config = load_config();
    // Perf/CI runs force the deterministic offline engine without editing the
    // player's config.ron.
    if std::env::var_os("CATHEDRAL_FAKE_BACKEND").is_some() {
        config.smart_actors.fake_backend = true;
    }
    // Ablation levers for perf attribution runs: kill a whole subsystem
    // without touching config.ron.
    if std::env::var_os("CATHEDRAL_NO_ACTORS").is_some() {
        config.smart_actors.enabled = false;
    }
    if std::env::var_os("CATHEDRAL_NO_WEATHER").is_some() {
        config.weather.enabled = false;
    }
    if std::env::var_os("CATHEDRAL_NO_VOICE_DIRECTIONS").is_some() {
        config.smart_actors.voice_directions = false;
    }
    if std::env::var_os("CATHEDRAL_NO_MARKS").is_some() {
        config.smart_actors.marks.enabled = false;
    }
    if std::env::var_os("CATHEDRAL_NO_KNOWLEDGE").is_some() {
        config.smart_actors.knowledge.enabled = false;
    }
    if std::env::var_os("CATHEDRAL_NO_VERMIN").is_some() {
        config.vermin.enabled = false;
    }
    // The crowd knob, for one run. A value that will not parse is worth a word
    // rather than a silent fallback to config.ron: the whole point of typing it
    // on the command line is that you are watching what it does.
    if let Some(value) = std::env::var_os("CATHEDRAL_EXTRA_NPCS") {
        match value.to_string_lossy().trim().parse::<u32>() {
            Ok(count) => config.smart_actors.extra_ambient_npcs = count,
            Err(error) => eprintln!(
                "CATHEDRAL_EXTRA_NPCS={} is not a count ({error}); using config.ron",
                value.to_string_lossy()
            ),
        }
    }
    let (mut smart_actors, persisted) = for_this_run(
        &config,
        std::env::var("CATHEDRAL_CASE_PACKS").ok().as_deref(),
    );
    let city = ground::City::for_this_run(
        &config.city,
        std::env::var("CATHEDRAL_CITY").ok().as_deref(),
    );
    // Nothing before the city needs the ground it stands on, and the card and the window take a while.
    let hill = (city == ground::City::Terraces).then(|| std::thread::spawn(lay_the_ground));
    let weather = config.weather.clone();
    let vermin = config.vermin.clone();
    let drive = drive::DrivePlugin::from_env();
    // A headless run renders, drives and screenshots exactly as usual — the
    // window is simply never mapped, so nothing appears on screen and nothing
    // takes the keyboard focus away from whatever the player is doing.
    let headless = std::env::var_os("CATHEDRAL_HEADLESS").is_some();
    // A run you cannot see is one you almost certainly do not want to hear
    // either; `CATHEDRAL_HEADLESS_AUDIO=1` keeps the sound for the runs that are
    // *about* it. Nobody hears a muted run, so it buys no speech.
    let muted = headless && std::env::var_os("CATHEDRAL_HEADLESS_AUDIO").is_none();
    let paid_voices = smart_actors.tts_backend.trim().eq_ignore_ascii_case("cloud");
    if muted && paid_voices && !smart_actors.fake_backend {
        smart_actors.tts_backend = "off".into();
    }
    // Drive scripts always run windowed and small: fast, WM-friendly, and
    // independent of whatever config.ron says.
    let (resolution, mode) = if drive.is_some() || headless {
        // CATHEDRAL_DRIVE_RES=1920x1080 measures at play resolution; the
        // default stays small and WM-friendly.
        let resolution = std::env::var("CATHEDRAL_DRIVE_RES")
            .ok()
            .and_then(|value| {
                let (w, h) = value.split_once(['x', 'X'])?;
                Some(WindowResolution::new(w.parse().ok()?, h.parse().ok()?))
            })
            .unwrap_or_else(|| WindowResolution::new(1280, 720));
        (resolution, WindowMode::Windowed)
    } else {
        (
            WindowResolution::new(config.width, config.height),
            window_mode(config.fullscreen),
        )
    };
    let mut app = App::new();
    let mut plugins = DefaultPlugins
        .set(thread_pools())
        .set(LogPlugin {
            // Mirror the console log stream into the session's
            // `logs.jsonl` (see `session_log`).
            custom_layer: session_log::custom_layer,
            ..default()
        })
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: config.title,
                resolution,
                // A drive window should keep the size it asked for:
                // screenshots get compared frame to frame, and a tiling WM will
                // happily stretch a resizable window to whatever cell it has
                // free, changing aspect and FOV between runs. Asking for a
                // fixed size is a hint, not a guarantee — some WMs still pick
                // the size — but it does stop it varying run to run.
                resizable: config.resizable && drive.is_none() && !headless,
                // An unmapped window still renders and still fills a swapchain,
                // so `shot` captures the real frame.
                visible: !headless,
                mode,
                ..default()
            }),
            primary_cursor_options: Some(CursorOptions {
                visible: false,
                // Left `Locked` even headless, deliberately: chat, the
                // interaction prompt and mouse-look all read this as "gameplay
                // owns the input", so releasing it would make a headless run
                // answer `Enter` and `E` differently from the windowed one it
                // stands in for. X refuses to confine the pointer to an
                // unmapped window anyway — hence the one harmless "not
                // viewable" line at startup, and hence `mouse_look`'s own guard.
                grab_mode: CursorGrabMode::Locked,
                ..default()
            }),
            ..default()
        });
    // The test harness need not call from the process's main thread, which is
    // where winit otherwise insists on living.
    #[cfg(test)]
    {
        plugins = plugins.set(bevy::winit::WinitPlugin {
            run_on_any_thread: true,
        });
    }
    // The city keeps its own ambience going for as long as it lives. The
    // codebase already supports running without the audio output (that is how
    // the headless tests run), so a muted run drops the plugin outright rather
    // than chase every fade that re-sets a sink's volume.
    if muted {
        plugins = plugins.disable::<bevy::audio::AudioPlugin>();
    }
    app
        // The procedural atmosphere normally fills the background. This warm,
        // hazy blue is also a useful fallback on GPUs without atmosphere
        // compute-shader support.
        .insert_resource(ClearColor(Color::srgb(0.52, 0.67, 0.76)))
        .add_plugins(plugins)
        .insert_resource(persisted)
        .insert_resource(city)
        .insert_resource(ground::Ground::default())
        .insert_resource(vermin);
    start::done("card");
    if let Some(hill) = hill {
        let (view, land) = hill
            .join()
            .unwrap_or_else(|fault| std::panic::resume_unwind(fault));
        app.insert_resource(land);
        view.stand(&mut app);
    }
    if muted {
        // `AudioPlugin` is what registers this asset type, and the sound-effect
        // path asks the asset server for one whether or not anything can play
        // it — an unregistered handle allocation is a panic, not a no-op. The
        // headless test harness registers it by hand for the same reason
        // (`smart_actors::tests`); a muted run is that same app with a window.
        app.init_asset::<bevy::audio::AudioSource>();
    }
    if headless {
        // An unmapped window is never focused, and the default unfocused mode
        // throttles the app to a reactive 60 Hz. A headless run stands in for a
        // played one, so let it tick like the window it cannot show.
        app.insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        });
    }
    app.add_plugins((
        CathedralFontsPlugin,
        (opening::OpeningPlugin, sleep::SleepPlugin, evening::EveningPlugin),
        ControllerPlugin,
        art_style::ArtStylePlugin,
        CathedralPlugin,
        SoundscapePlugin,
        CityPlugin,
        HudPlugin,
        CathedralScreenshotPlugin,
        NavDebugPlugin,
        MapPlugin,
        LanternPlugin,
        WeatherPlugin::new(weather.clone()),
        perf::PerfPlugin,
        materials::PicturesPlugin,
    ))
    .add_plugins(dream::DreamPlugin)
    // `CATHEDRAL_LOAD=<slot>` starts from a save. Read here, in the real
    // game's startup only, so no test ever boots from the developer's slot.
    .add_plugins(
        SmartActorsPlugin::with_weather(smart_actors, weather)
            .booting_from(std::env::var("CATHEDRAL_LOAD").ok())
            .opening_on(&smart_actors::first_scene::FIRST_SCENE),
    );
    if let Some(drive) = drive {
        app.add_plugins(drive);
    }
    start::done("plugins");
    app
}

/// The city that climbs, and what everybody in it stands on.
fn lay_the_ground() -> (city::terrain_trial::View, ground::Ground) {
    let view = city::terrain_trial::View::terraces();
    let land = ground::Ground::on(view.feet()).with_floors(city::laid_floors(&view));
    let land = land.with_slopes(city::wall_slopes(&view));
    start::done("ground");
    (view, land)
}

/// The actors plugin's settings for this run, beside the configuration a
/// backend switch writes back to `config.ron`.
///
/// `case_packs` is `CATHEDRAL_CASE_PACKS`: comma-separated paths under
/// `assets/`, in place of whatever config.ron lists. It goes into the plugin's
/// copy alone, so a pack laid on for one run is not in the file after the next
/// change of voice or transcription backend rewrites it.
fn for_this_run(
    config: &config::AppConfig,
    case_packs: Option<&str>,
) -> (smart_actors::SmartActorsConfig, PersistedConfig) {
    let mut smart_actors = config.smart_actors.clone();
    if let Some(packs) = case_packs {
        smart_actors.knowledge.case_packs = packs
            .split(',')
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .collect();
    }
    (smart_actors, PersistedConfig(config.clone()))
}

/// How many threads the ECS scheduler gets, and how many build the programs that draw the city.
///
/// Bevy's default takes the whole machine — here 12 compute threads plus 4
/// async-compute and 4 IO, on 20 cores. That is the right answer on an idle
/// machine and the wrong one on a shared desktop: a frame is not finished until
/// its *slowest* system is, so every extra worker is another chance that one of
/// them is sitting on a run queue behind somebody's compiler when the frame
/// wants to end. Fewer, busier threads finish a frame later on average and much
/// more predictably, and predictability is what stutter is about.
///
/// `CATHEDRAL_THREADS=<n>` overrides it; 0 leaves it at Bevy's own default. The
/// measured curve is in `features/implemented/performance_improvements/`.
///
/// The async-compute threads are another matter. They build the programs of the card, behind
/// the opening picture, and have next to nothing to do in a frame. The first run of a new
/// version has some ten seconds of work for them, a program at a time for each thread, and so
/// there are as many of them as Bevy gives the scheduler, whatever `CATHEDRAL_THREADS` says. For
/// measuring only, `CATHEDRAL_FOUR_BUILDERS=1` leaves them at the four that Bevy has.
fn thread_pools() -> TaskPoolPlugin {
    let asked = std::env::var("CATHEDRAL_THREADS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|threads| *threads > 0);
    let four = std::env::var_os("CATHEDRAL_FOUR_BUILDERS").is_some();
    let [compute, builders] = threads(bevy::tasks::available_parallelism(), asked, four);
    // `TaskPoolThreadAssignmentPolicy` has no `Default` in Bevy 0.19 (the two
    // callbacks are `Option<Arc<dyn Fn…>>`), so every field is named. IO is
    // capped at 4 and is not where a frame's systems run.
    let exactly = |threads| TaskPoolThreadAssignmentPolicy {
        min_threads: threads,
        max_threads: threads,
        percent: 1.0,
        on_thread_spawn: None,
        on_thread_destroy: None,
    };
    let mut options = TaskPoolOptions::default();
    options.compute = exactly(compute);
    options.async_compute = exactly(builders);
    TaskPoolPlugin {
        task_pool_options: options,
    }
}

/// The threads of the scheduler and those that build programs. Bevy gives a quarter of the cores,
/// and no more than four, to each of the two smaller pools, and what is left to the scheduler.
fn threads(cores: usize, asked: Option<usize>, four: bool) -> [usize; 2] {
    let quarter = ((cores as f32 * 0.25).round() as usize).clamp(1, 4);
    let left = cores.saturating_sub(2 * quarter).max(1);
    let builders = if four { quarter } else { quarter.max(left) };
    [asked.unwrap_or(left), builders]
}

fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    } else {
        WindowMode::Windowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use config::AppConfig;

    /// The scheduler has as many threads as Bevy gives it, also when more of them build programs.
    #[test]
    fn as_many_threads_build_programs_as_run_the_game() {
        for (cores, asked, four, wanted) in [
            (20, None, false, [12, 12]),
            (20, None, true, [12, 4]),
            (20, Some(6), false, [6, 12]),
            (8, None, false, [4, 4]),
            (8, None, true, [4, 2]),
            (4, None, false, [2, 2]),
            (1, None, false, [1, 1]),
        ] {
            let found = threads(cores, asked, four);
            assert_eq!(found, wanted, "{cores} {asked:?} {four}");
        }
    }

    #[test]
    fn default_window_mode_is_fullscreen() {
        assert!(matches!(
            window_mode(AppConfig::default().fullscreen),
            WindowMode::BorderlessFullscreen(_)
        ));
    }

    /// A pack laid on for one run reaches the plugin and stays out of what a
    /// backend switch saves, and with no override the file's own list stands.
    #[test]
    fn a_one_run_case_pack_reaches_the_plugin_and_not_config_ron() {
        let mut config = AppConfig::default();
        config.smart_actors.knowledge.case_packs = vec!["world/kept.json".to_string()];

        let (actors, persisted) = for_this_run(&config, Some("world/dev_cases.json, ,b.json"));
        assert_eq!(
            actors.knowledge.case_packs,
            ["world/dev_cases.json", "b.json"]
        );
        assert_eq!(
            persisted.0.smart_actors.knowledge.case_packs,
            ["world/kept.json"]
        );

        let (actors, _) = for_this_run(&config, None);
        assert_eq!(actors.knowledge.case_packs, ["world/kept.json"]);
    }

    /// An empty `CATHEDRAL_CASE_PACKS=` opens the city without the shipped
    /// case for one run, and leaves what a backend switch saves alone.
    #[test]
    fn an_empty_case_pack_override_opens_the_city_without_the_case() {
        let config = AppConfig::default();
        assert_eq!(
            config.smart_actors.knowledge.case_packs,
            ["world/alibi_in_stone.json"]
        );

        let (actors, persisted) = for_this_run(&config, Some(""));
        assert!(actors.knowledge.case_packs.is_empty());
        assert_eq!(
            persisted.0.smart_actors.knowledge.case_packs,
            ["world/alibi_in_stone.json"]
        );
    }
}
