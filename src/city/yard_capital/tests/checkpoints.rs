//! Start the complete shipped town. The usual test restores in memory.
//! An integrated drive can request six private, verified slots as well.
use super::*;
use cathedral_backends::{save, world_data::load_world_seed};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::Arc,
};

fn private_output() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("CATHEDRAL_81_EVIDENCE_DIR")?);
    let parent = path.canonicalize().unwrap();
    assert_eq!(path, parent);
    assert!(parent.starts_with("/tmp") && parent != Path::new("/tmp"));
    let fresh = parent.join(format!("capital-81-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&fresh).unwrap();
    Some(fresh)
}

fn poll(engine: &mut sim::Engine) -> WorldClockState {
    engine
        .poll(0., vec![])
        .into_iter()
        .find_map(|msg| match msg {
            sim::EngineMessage::Clock {
                day,
                day_fraction,
                office,
                weekday,
                brightness,
                scale,
                seconds_per_day,
            } => Some(WorldClockState {
                present: true,
                day,
                fraction: day_fraction,
                office,
                weekday,
                brightness,
                scale,
                seconds_per_day,
            }),
            _ => None,
        })
        .expect("first poll must publish the clock")
}

fn keepers(engine: &sim::Engine) -> Vec<sim::ActorId> {
    let wells = engine.round().sources();
    let ids: Vec<_> = wells.iter().map(|w| w.keeper.clone().unwrap()).collect();
    assert_eq!(ids.len(), 9);
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), 9);
    assert!(wells.iter().any(|w| w.name == "Lodge Well"));
    ids
}

#[test]
fn full_town_restores_each_cut_on_first_poll_with_the_same_nine_keepers() {
    use Cut::*;
    let output = private_output();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let assets = root.join("assets");
    let read = |file: &str| std::fs::read_to_string(assets.join(file)).unwrap();
    let seed = load_world_seed(&assets, &root.join("lore")).unwrap();
    let nav = sim::NavData::from_parts(
        include_str!("../../../../assets/world/navigation.json"),
        include_bytes!("../../../../assets/world/navigation.bin"),
    )
    .unwrap()
    .with_rooms(sim::rooms::ROOMS_JSON)
    .unwrap();
    let areas = sim::AreaMap::from_json_str(&read("world/areas.json")).unwrap();
    let catalog = sim::SoundCatalog::from_toml_str(&read("sounds/catalog.toml")).unwrap();
    let prompts = || {
        sim::PromptEnv::new(
            &read("prompts/turn.j2"),
            &read("prompts/night.j2"),
            &read("prompts/strings.toml"),
        )
        .unwrap()
    };
    let defaults: crate::config::AppConfig =
        ron::from_str(include_str!("../../../../default_config.ron")).unwrap();
    let actors = defaults.smart_actors;
    let noon = |day| {
        sim::WorldClock::new(
            actors.clock.seconds_per_day,
            sim::Office::HighWick,
            day,
            actors.clock.night_brightness,
        )
    };
    let host = sim::EngineConfig {
        fake_mode: true,
        sounds_enabled: actors.sounds.enabled,
        view_cone_degrees: f64::from(actors.sounds.view_cone_degrees),
        sound_cooldown_seconds: f64::from(actors.sounds.min_seconds_between_player_sounds),
        idle_mode: actors.idle_cognition.mode(),
        stage: actors.idle_cognition.stage(),
        idle_requires_news: actors.idle_cognition.require_news,
        idle_curiosity: actors.idle_cognition.curiosity(),
        night_office: actors.night_office.config(),
        marks_enabled: actors.marks.enabled,
        mark_kinds: sim::marks::MarkKindSwitches {
            cross: actors.marks.cross,
            tally: actors.marks.tally,
            ward_sign: actors.marks.ward_sign,
        },
        marks_decay_scale: actors.marks.decay_scale,
        nav: Some(Arc::new(nav)),
        shelters: Arc::new(sim::ShelterMap::from_json_str(&read("world/shelters.json")).unwrap()),
        knowledge_enabled: actors.knowledge.enabled,
        case_packs: actors
            .knowledge
            .case_packs
            .iter()
            .map(|p| read(p))
            .collect(),
        clock: noon(7),
        ring_the_offices: actors.clock.ring_the_offices,
        weather: sim::WeatherConfig {
            enabled: defaults.weather.enabled,
            seed: defaults.weather.seed,
            frequency: defaults.weather.frequency,
            mode: sim::WeatherMode::Forced(sim::WeatherKind::Clear),
        },
        ..default()
    };
    let capabilities =
        sim::Capabilities::new(true, false, false, false, false, sim::TtsBackendKind::Off);
    let spawn = (
        sim::Vec3::new(0., sim::WALK_Y, 95.),
        seed.character(&host.player_id).unwrap().facing_yaw,
    );
    let mut opening = None;
    let mut app = bench();
    for (day, expected) in [
        (2, Drum),
        (3, Bell),
        (4, Blanks),
        (5, Lobes),
        (6, Capital),
        (7, Capital),
        (8, Block),
    ] {
        let mut engine = sim::Engine::new(
            sim::EngineConfig {
                clock: noon(day),
                ..host.clone()
            },
            &seed,
            areas.clone(),
            catalog.clone(),
            prompts(),
            Box::new(sim::FakeCognition::new()),
            Box::new(sim::NullTranscription),
            Box::new(sim::NullTts),
            Box::new(sim::NullSight),
            capabilities,
            spawn,
            0,
            0.,
        )
        .unwrap();
        let start = poll(&mut engine);
        assert_eq!(
            (start.day, start.fraction, start.office),
            (day, 0.5, sim::Office::HighWick)
        );
        let posts = keepers(&engine);
        assert_eq!(*opening.get_or_insert_with(|| posts.clone()), posts);
        let mut checkpoint = engine.checkpoint(0.);
        checkpoint.verify(&host, &areas).unwrap();
        if day != 7
            && let Some(dir) = &output
        {
            let slot = start.weekday.label().to_ascii_lowercase();
            save::write_slot(
                dir,
                &slot,
                &save::SaveGame {
                    checkpoint,
                    host: default(),
                },
            )
            .unwrap();
            checkpoint = save::read_slot(dir, &slot).unwrap().checkpoint;
            println!("\nCAPITAL_81_SLOT={slot} day={day} time=12:00:00 office=high_wick now=0");
        }

        // Load into the drive's Bellday host. It must not choose the host's
        // weekday, wait for the next office or replay the intervening cuts.
        let mut restored = sim::Engine::restore(
            checkpoint,
            host.clone(),
            areas.clone(),
            catalog.clone(),
            prompts(),
            Box::new(sim::FakeCognition::new()),
            Box::new(sim::NullTranscription),
            Box::new(sim::NullTts),
            Box::new(sim::NullSight),
            capabilities,
        )
        .unwrap();
        let clock = poll(&mut restored);
        assert_eq!(
            (clock.day, clock.weekday, clock.fraction),
            (day, start.weekday, 0.5)
        );
        assert_eq!((clock.scale, clock.seconds_per_day), (1., 3600.));
        assert_eq!(keepers(&restored), posts);
        app.insert_resource(clock);
        assert_eq!(visible(&mut app).unwrap().0, expected);
    }
    if let Some(dir) = output {
        println!("CAPITAL_81_FIXTURES={}", dir.display());
    }
}
