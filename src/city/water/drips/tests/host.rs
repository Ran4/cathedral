//! Exercise the real Bevy host, including the movement slices, water queue
//! and thirst ladder. Never move a drawer or edit a phase to set up a photo.

use super::*;
use crate::smart_actors::{
    bridge::{BridgeCommand, BridgeEvent, BridgeHandle, BridgeInbox},
    local_engine::{self, SaveSettings},
    model::Position,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const STEP: Duration = Duration::from_millis(400);

fn street(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let plan = city::plan::load();
    commands.insert_resource(CobbleRoadNetwork::from_roads(&plan.roads));
    commands.insert_resource(city::cut_margin_profile(&plan));
    spawn(&mut commands, &mut meshes, &plan, &Handle::default());
}

fn opening(round: &sim::Round) {
    // All nine ordinary keepers. Dropping even one citizen from a small
    // fixture can pin the very person we meant to follow to the curb.
    let actual: Vec<_> = round
        .sources()
        .iter()
        .map(|s| (s.name.as_str(), s.keeper.as_ref().unwrap().as_str()))
        .collect();
    assert_eq!(
        actual,
        [
            ("Ford Well", "p002k"),
            ("Chain Well", "p0085"),
            ("Bitter Well", "p008a"),
            ("Three-Curb", "p006n"),
            ("Lodge Well", "p002b"),
            ("Slate Cistern", "p006f"),
            ("Tenter Cistern", "p002c"),
            ("Reed Cistern", "p0035"),
            ("Step Cistern", "p0066"),
        ]
    );
}

// Opt in only under a private temporary parent. SaveSettings never sees
// the game's slot directory, even when running from the compiled root.
fn evidence() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_83_EVIDENCE_DIR")?);
    assert!(parent.is_absolute() && parent.starts_with("/tmp"));
    let parent = parent.canonicalize().unwrap();
    assert!(parent.starts_with("/tmp") && parent != Path::new("/tmp"));
    let dir = parent.join(format!("drips-83-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).unwrap();
    Some(dir)
}

fn capture(handle: &BridgeHandle, dir: Option<&Path>, slot: &str) {
    if dir.is_some() {
        handle
            .try_send(BridgeCommand::Save {
                slot: slot.into(),
                host: default(),
            })
            .unwrap();
    }
}

struct Return {
    actor: ActorId,
    goal: sim::Vec3,
    points: Vec<[f32; 2]>,
    walked: f32,
    marks: Vec<f32>,
    on_road: usize,
    near_home: Option<usize>,
}

impl Return {
    fn record(&mut self, to: Vec2, trails: &Trails, roads: &CobbleRoadNetwork) {
        let from = Vec2::from_array(*self.points.last().unwrap());
        self.points.push(to.to_array());
        let delta = to - from;
        let length = delta.length();
        let direction = delta.normalize_or_zero();
        assert!(length <= 1.5, "unexpected jump of {length} m");
        // Project only this frame's marks on this segment. Other drawers
        // can be on the street in the same frame.
        let mut fresh: Vec<_> = trails
            .drops
            .marks
            .iter()
            .rev()
            .take_while(|d| Some(d.born) == trails.hour)
            .filter(|d| d.along.abs_diff_eq(direction, 0.0001))
            .collect();
        fresh.reverse();
        for mark in fresh {
            let from_start = mark.at.xz() - from;
            let along = from_start.dot(direction);
            let across = -from_start.dot(direction.perp());
            if !(-0.001..=length + 0.001).contains(&along) || !(0.229..0.361).contains(&across) {
                continue;
            }
            self.marks.push(self.walked + along);
            if self.marks.len() == 1 {
                assert!(
                    (mark.at.y - 0.064).abs() < 0.0001,
                    "missed apron at {:?}",
                    mark.at
                );
            }
            if roads.contains(mark.at.xz()) && (mark.at.y - 0.028).abs() < 0.0001 {
                self.on_road += 1;
            }
        }
        self.walked += length;
        if let Some(Some(walk)) = trails.walkers.get(&self.actor) {
            assert!((walk.metres - self.walked).abs() < 0.001);
        }
    }

    fn verify(&self, slot: &str, dir: Option<&Path>) {
        let gaps: Vec<_> = self.marks.windows(2).map(|p| p[1] - p[0]).collect();
        assert!(self.marks.len() >= 5, "too few marks to measure a walk");
        assert!(
            gaps.iter().all(|d| (0.311..1.623).contains(d)),
            "broken line {gaps:?}"
        );
        assert!((self.marks[0] - 0.28).abs() < 0.002);
        assert!(
            gaps[..4].iter().all(|d| (0.312..0.368).contains(d)),
            "{gaps:?}"
        );
        assert!(
            gaps.iter()
                .rev()
                .take(2)
                .all(|d| (1.378..1.622).contains(d)),
            "{gaps:?}"
        );
        assert!(self.walked - self.marks.last().unwrap() < 1.63);
        println!(
            "DRIPS_83_RETURN={slot} actor={} metres={:.2} marks={} cobbles={}",
            self.actor,
            self.walked,
            self.marks.len(),
            self.on_road
        );
        if let Some(dir) = dir {
            // The common binary will replay the walk. These measured
            // positions just aim its camera and never drive an actor.
            let trace = serde_json::json!({
                "actor": self.actor.as_str(), "points": self.points,
                "near_home": self.near_home, "period": STEP.as_secs_f64()
            });
            std::fs::write(dir.join(format!("{slot}.json")), trace.to_string()).unwrap();
        }
    }
}

fn launch(office: Office, dir: Option<&Path>) -> (App, Entity) {
    let mut config: crate::config::AppConfig = ron::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/default_config.ron"
    )))
    .unwrap();
    config.smart_actors.fake_backend = true;
    config.smart_actors.tts_backend = "off".into();
    config.smart_actors.clock.start_office = office.label().into();
    config.weather.mode = "clear".into();
    let (handle, inbox, guard, engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: dir.unwrap_or(Path::new("/dev/null")).to_owned(),
            boot_slot: None,
        },
    );
    assert!(matches!(
        inbox.try_recv(),
        Some(BridgeEvent::ProcessStarted)
    ));
    handle
        .try_send(BridgeCommand::Hello {
            position_m: Position::new(0.0, 0.91, 95.0).unwrap(),
            spatial_seq: 0,
        })
        .unwrap();

    let mut app = App::new();
    app.insert_non_send(engine)
        .insert_resource(inbox)
        .insert_resource(handle)
        .insert_resource(guard)
        .init_resource::<Time>()
        .init_resource::<Assets<Mesh>>()
        .add_message::<WorldLoaded>()
        .add_systems(Startup, street)
        .add_systems(
            PostUpdate,
            (local_engine::pump_local_engine, follow).chain(),
        );
    let eye = app
        .world_mut()
        .spawn((PlayerCamera, GlobalTransform::IDENTITY))
        .id();
    app.update();
    let engine = app.world().non_send::<LocalEngine>();
    let round = engine.round().unwrap();
    opening(round);
    let world = engine.world().unwrap();
    let time = world.current_time.unwrap();
    assert_eq!((time.day, time.office), (2, office));
    assert!((time.fraction - office.start_fraction()).abs() < 1e-10);
    (app, eye)
}

fn pump(app: &mut App) {
    app.world_mut().resource_mut::<Time>().advance_by(STEP);
    app.update();
    let inbox = app.world().resource::<BridgeInbox>();
    let handle = app.world().resource::<BridgeHandle>();
    while let Some(event) = inbox.try_recv() {
        match event {
            BridgeEvent::Disconnected(reason) | BridgeEvent::Saved(Err(reason)) => {
                panic!("{reason}")
            }
            BridgeEvent::Message(message) => {
                if let sim::EngineMessage::Speech { event_id, .. } = *message {
                    handle
                        .try_send(BridgeCommand::SpeechPresented {
                            speech_event_id: event_id.0,
                        })
                        .unwrap();
                }
            }
            _ => {}
        }
    }
}

fn draw(app: &mut App, office: Office, well: &str, slot: &str) -> Return {
    let engine = app.world().non_send::<LocalEngine>();
    let (world, round) = (engine.world().unwrap(), engine.round().unwrap());
    let drawers: Vec<_> = world
        .characters
        .keys()
        .filter(|id| round.errand_debug(id).is_some_and(|e| e.well.is_some()))
        .cloned()
        .collect();
    let mut approaching = BTreeSet::new();
    let mut drawing = BTreeMap::new();
    for tick in 1..=900 {
        pump(app);
        let ecs = app.world();
        let engine = ecs.non_send::<LocalEngine>();
        let (world, round) = (engine.world().unwrap(), engine.round().unwrap());
        let trails = &ecs.resource::<Drips>().trails;
        let pails = &ecs.resource::<Pails>().0;
        let now = ecs.resource::<Time>().elapsed_secs_f64();

        for id in &drawers {
            let Some(errand) = round.errand_debug(id) else {
                continue;
            };
            let c = &world.characters[id];
            let has_pail = errand.phase == RoundPhase::Returning
                && c.is_walking()
                && errand.well.as_deref().is_some_and(|s| WELLS.contains(&s));
            assert_eq!(pails.contains(id), has_pail, "unexpected hand for {id}");
            if errand.well.as_deref() != Some(well) {
                continue;
            }
            match errand.phase {
                RoundPhase::Approaching => {
                    approaching.insert(id.clone());
                }
                RoundPhase::Drawing => {
                    assert!(round.queue_at(well).unwrap().contains(id));
                    assert!(c.state.needs.thirst < sim::THIRST_MAX);
                    drawing.entry(id.clone()).or_insert(now);
                }
                RoundPhase::Returning if has_pail && approaching.contains(id) => {
                    let Some(began) = drawing.remove(id) else {
                        continue;
                    };
                    assert!(
                        (sim::WATER_DRAW_SECONDS
                            ..=sim::WATER_DRAW_SECONDS + STEP.as_secs_f64() + 0.001)
                            .contains(&(now - began))
                    );
                    assert_eq!(c.state.needs.thirst, sim::THIRST_MAX);
                    let goal = *c.state.movement.as_ref().unwrap().path.last().unwrap();
                    if goal.distance(c.position_m()) < 24.0 {
                        continue;
                    }
                    if office == Office::HighWick
                        && world.places.home_of(id).is_none_or(|h| h.point != goal)
                    {
                        continue;
                    }
                    assert_eq!(trails.walkers[id].as_ref().unwrap().metres, 0.0);
                    println!(
                        "DRIPS_83_DRAW={slot} actor={id} start={began:.2} return={now:.2} tick={tick}"
                    );
                    return Return {
                        actor: id.clone(),
                        goal,
                        points: vec![vec3_from_sim(c.position_m()).xz().to_array()],
                        walked: 0.0,
                        marks: Vec::new(),
                        on_road: 0,
                        near_home: None,
                    };
                }
                _ => {}
            }
        }
    }
    panic!("no draw from {well} at {office:?}, approaches {approaching:?}");
}

fn vertices(ecs: &World) -> usize {
    ecs.resource::<Assets<Mesh>>()
        .get(&ecs.resource::<Drips>().mesh)
        .unwrap()
        .count_vertices()
}

fn run(office: Office, well: &str, slot: &str, dir: Option<&Path>) -> usize {
    let (mut app, eye) = launch(office, dir);
    let mut trip = draw(&mut app, office, well, slot);
    capture(app.world().resource::<BridgeHandle>(), dir, slot);
    // Inspect the apron on departure and the door on delivery. Only the
    // renderer moves here. The player stays at the true opening position.
    let camera = |p| GlobalTransform::from_translation(vec3_from_sim(p) + Vec3::Y);
    let mut at_door = false;
    let curb = app
        .world()
        .non_send::<LocalEngine>()
        .world()
        .unwrap()
        .characters[&trip.actor]
        .position_m();
    app.world_mut().entity_mut(eye).insert(camera(curb));
    for _ in 0..900 {
        pump(&mut app);
        let ecs = app.world();
        let engine = ecs.non_send::<LocalEngine>();
        let (world, round) = (engine.world().unwrap(), engine.round().unwrap());
        let trails = &ecs.resource::<Drips>().trails;
        let pails = &ecs.resource::<Pails>().0;
        let handle = ecs.resource::<BridgeHandle>();
        assert!(trails.walkers.len() <= MAX_WALKS && trails.drops.marks.len() <= MAX_DROPS);
        let c = &world.characters[&trip.actor];
        trip.record(
            vec3_from_sim(c.position_m()).xz(),
            trails,
            ecs.resource::<CobbleRoadNetwork>(),
        );
        let id = &trip.actor;

        if round.errand_debug(id).unwrap().phase != RoundPhase::Returning {
            assert!(!pails.contains(id) && !trails.walkers.contains_key(id));
            assert!(
                c.position_m().distance(trip.goal) < 0.5,
                "did not reach destination {id}"
            );
            let door = vec3_from_sim(trip.goal).xz();
            assert!(
                trails
                    .drops
                    .marks
                    .iter()
                    .any(|d| d.at.xz().distance(door) < 1.8)
            );
            if office == Office::HighWick {
                assert!(trip.near_home.is_some());
            }
            trip.verify(slot, dir);
            assert!(vertices(ecs) > IDLE_BATCH_VERTICES);
            handle
                .try_send(BridgeCommand::SetWeatherOverride {
                    kind: sim::WeatherKind::Rain,
                    intensity: Some(1.0),
                })
                .unwrap();
            pump(&mut app);
            assert!(
                app.world()
                    .resource::<Drips>()
                    .trails
                    .drops
                    .marks
                    .is_empty()
            );
            assert_eq!(vertices(app.world()), IDLE_BATCH_VERTICES);
            return trip.on_road;
        }
        assert!(pails.contains(id));
        if office == Office::HighWick && trip.near_home.is_none() {
            let path = &c.state.movement.as_ref().unwrap().path;
            let remaining: f64 = std::iter::once(c.position_m())
                .chain(path.iter().copied())
                .zip(path.iter().copied())
                .map(|(from, to)| from.distance(to))
                .sum();
            if remaining <= 17.0 {
                // A loaded walk keeps the pail but paints no invented
                // history on its first observation away from the well.
                let mut loaded = Trails::default();
                loaded.observe(world, round, |_| panic!("backfill after a load"));
                assert!(!loaded.walkers[id].as_ref().unwrap().from_curb);
                assert!(loaded.drops.marks.is_empty());
                // The save is captured after the following pump.
                trip.near_home = Some(trip.points.len());
                capture(handle, dir, "home");
            }
        }
        if !at_door && trip.walked > 5.0 {
            assert!(vertices(ecs) > IDLE_BATCH_VERTICES);
            app.world_mut().entity_mut(eye).insert(camera(trip.goal));
            at_door = true;
        }
    }
    panic!(
        "no delivery from {well} for {} after {:.1} metres",
        trip.actor, trip.walked
    );
}

#[test]
fn the_shipped_host_draws_at_both_wells_and_follows_water_all_the_way_home() {
    let output = evidence();
    let ford = run(Office::Dayspring, "Ford Well", "ford", output.as_deref());
    let chain = run(Office::HighWick, "Chain Well", "chain", output.as_deref());
    assert!(ford + chain > 0, "walks never crossed the rendered road");
    if let Some(dir) = output {
        for (slot, office) in [
            ("ford", Office::Dayspring),
            ("chain", Office::HighWick),
            ("home", Office::HighWick),
        ] {
            let cp = cathedral_backends::save::read_slot(&dir, slot)
                .unwrap()
                .checkpoint;
            assert_eq!((cp.label.day, cp.label.office), (2, office));
            assert!(cp.now > 0.0);
        }
        println!("DRIPS_83_FIXTURES={}", dir.display());
    }
}
