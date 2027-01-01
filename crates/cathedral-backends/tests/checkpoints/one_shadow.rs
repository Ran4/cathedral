//! #98. Exercise the same city that the player enters. Only the player
//! and the daylight report come from the test. Never place an errand child.
use super::*;
use cathedral_sim::{
    WALK_Y,
    round::{
        Phase,
        one_shadow::{CHILDREN, Game, IMPACT, STALLS, Shadow, Stage},
    },
};

const FEET: Vec3 = Vec3::new(-11.5, WALK_Y, 244.5);

fn city_at(office: Office) -> City {
    let mut config = config_with_case(office);
    config.clock = WorldClock::new(3600.0, office, 2, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, Vec3::new(0.0, WALK_Y, 95.0));
    city.step_seconds = WALK_STEP;
    let round = city.engine.round();
    let keepers: Vec<_> = round
        .sources()
        .iter()
        .map(|s| (s.name.as_str(), s.keeper.as_ref().unwrap().as_str()))
        .collect();
    assert_eq!(
        keepers,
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
    for (i, who) in CHILDREN.into_iter().enumerate() {
        let id = ActorId::from_raw(who);
        let actor = &city.engine.world().characters[&id];
        let name = [
            "The Wickmarket provisions stall",
            "The Wickmarket bread stall",
        ][i];
        let pitch = round
            .stalls()
            .iter()
            .find(|s| s.name == name)
            .unwrap()
            .pitch;
        assert!((1.5..2.0).contains(&pitch.distance(STALLS[i])));
        assert_eq!(actor.name(), ["Nan Skep", "Corin Rook"][i]);
        assert_eq!(actor.appearance().stature_pct, Some([68, 79][i]));
        assert!(
            actor
                .position_m()
                .distance(assets().seed.character(&id).unwrap().position_m)
                < 20.0
        );
        assert!(actor.position_m().distance(FEET) > 400.0);
        assert!(
            round
                .stalls()
                .iter()
                .all(|s| s.vendor.as_ref() != Some(&id))
        );
        assert_eq!(
            round.errand_debug(&id).unwrap().well.as_deref(),
            Some("Step Cistern")
        );
    }
    city
}

fn game(city: &City) -> Option<Game> {
    city.engine.round().shadow_game()
}

fn positions(city: &City) -> [Vec3; 2] {
    CHILDREN.map(|id| city.position_of(id))
}

fn at_stalls(city: &City) -> bool {
    CHILDREN.into_iter().enumerate().all(|(i, who)| {
        let actor = &city.engine.world().characters[who];
        !actor.is_walking() && actor.position_m().distance(STALLS[i]) <= 0.06
    })
}

fn sky(kind: WeatherKind) -> EngineCommand {
    EngineCommand::SetWeatherOverride {
        kind,
        intensity: None,
    }
}

fn look(city: &mut City, at: Vec3, degrees: f64) -> EngineCommand {
    city.spatial_seq += 1;
    EngineCommand::SpatialUpdate {
        spatial_seq: city.spatial_seq,
        updates: vec![SpatialActorUpdate::new(
            ActorId::from_raw(PLAYER),
            at,
            Some(degrees.to_radians()),
        )],
    }
}

// Independent street-side host for the city test. The rendering test
// measures this projection on the composited key and the walking rig.
fn projection(t: WorldTime, feet: Vec3) -> Shadow {
    let (a, b) = 48_f64.to_radians().sin_cos();
    let (c, d) = 23.44_f64.to_radians().sin_cos();
    let (sin, cos) = ((t.fraction - 0.5) * std::f64::consts::TAU).sin_cos();
    let up = a * c + b * d * cos;
    let south = (a * up - c) / b;
    let head = feet + Vec3::new(d * sin, 0.0, 40.0 / 500.0 - south) * (1.60 - 0.012) / up;
    Shadow {
        day: t.day,
        fraction: t.fraction,
        feet,
        head,
    }
}

// Engine::poll runs the round *before* accepting commands. Deliver the
// host frame halfway between rounds, then check the very next 20 Hz tick.
// In particular, a fresh observation on load must precede that first tick.
#[track_caller]
fn player_tick(city: &mut City, commands: Vec<EngineCommand>) {
    let before = game(city);
    let previous_step = city.step_seconds;
    let due = city.now + STEP;
    city.step_seconds = STEP / 2.0;
    city.step(commands);
    assert_eq!(game(city), before, "round advanced before the next tick");
    city.step_seconds = due - city.now;
    city.step(vec![]);
    city.step_seconds = previous_step;
}

#[track_caller]
fn observe(city: &mut City, feet: Vec3) -> Shadow {
    let sample = projection(clock(city), feet);
    player_tick(city, vec![EngineCommand::PlayerShadow(Some(sample))]);
    sample
}

#[track_caller]
fn expect_behind(city: &mut City) {
    let sample = observe(city, FEET);
    let world = city.engine.world();
    let player = &world.characters[PLAYER];
    assert_eq!(
        game(city).map(|g| (g.stage, g.head)),
        Some((Stage::Behind, sample.head)),
        "#98 first round after {sample:?} at {:?}, sky {:?}, player {:?} yaw {:.1}°, \
         children {:?}, jobs {:?}",
        clock(city),
        world.current_weather,
        player.position_m(),
        player.facing_yaw().to_degrees(),
        positions(city),
        CHILDREN.map(|id| city.engine.round().errand_debug(&ActorId::from_raw(id)))
    );
}

fn time_of_day(city: &City) -> f64 {
    clock(city).fraction * 24.0
}

fn walk(city: &mut City, until: f64) -> [f64; 2] {
    let mut metres = [0.0; 2];
    let mut delivered = [false; 2];
    let mut drew = [false; 2];
    while time_of_day(city) < until {
        let prev = positions(city);
        city.step(Vec::new());
        assert_eq!(game(city), None);
        for (i, who) in CHILDREN.into_iter().enumerate() {
            let at = city.position_of(who);
            let d = prev[i].distance(at);
            assert!(
                d <= (2.6 + cathedral_sim::AVOID_PUSH_MPS) * WALK_STEP + 0.001,
                "{who} jumped from {:?} to {at:?}",
                prev[i]
            );
            assert!(
                assets().nav.is_walkable(at.x, at.z),
                "{who} off street at {at:?}"
            );
            metres[i] += d;
            let id = ActorId::from_raw(who);
            let job = city.engine.round().errand_debug(&id).unwrap();
            drew[i] |= job.phase == Phase::Returning;
            let door = city.engine.world().places.home_of(&id).unwrap().point;
            if drew[i] && at.distance(door) < 6.0 {
                delivered[i] = true;
            }
        }
    }
    for (i, who) in CHILDREN.into_iter().enumerate() {
        let id = ActorId::from_raw(who);
        println!(
            "#98 {who} {:.1} m, water returned {}, at {:?}, {:?}, needs {:?}",
            metres[i],
            delivered[i],
            city.position_of(who),
            city.engine.round().errand_debug(&id),
            city.engine.world().characters[who].needs()
        );
    }
    assert_eq!(delivered, [true; 2], "no missed water deliveries");
    metres
}

// Only the verification run opts into a private, pre-encounter checkpoint.
// Never write into a player's save directory.
fn evidence(city: &City) {
    let Some(base) = std::env::var_os("CATHEDRAL_98_EVIDENCE_DIR") else {
        return;
    };
    let base = PathBuf::from(base);
    assert!(base.is_absolute() && base.starts_with("/tmp"));
    std::fs::create_dir_all(&base).unwrap();
    let base = base.canonicalize().unwrap();
    assert!(base.starts_with("/tmp"));
    let dir = base.join(format!("shadow-98-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    save::write_slot(
        &dir,
        "evening",
        &SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        },
    )
    .unwrap();
    let t = clock(city);
    let (h, m) = t.hour_minute();
    println!(
        "#98 {} {h:02}:{m:02} {:.2}s at {:?}, {:?}",
        t.weekday.label(),
        city.now,
        positions(city),
        city.engine.world().current_weather
    );
    println!("SHADOW_98_FIXTURES={}", dir.display());
}

#[test]
fn usual_dayspring_case_keeps_the_water_round_and_goes_home_after_work() {
    // Default clock, day, weather timeline and case. The player never
    // visits the market. The afternoon should still be a real errand.
    let mut city = city_at(Office::Dayspring);
    let metres = walk(&mut city, 17.0 + 1.0 / 3.0);
    assert!(metres.iter().all(|d| *d > 500.0));
    let mut visited = at_stalls(&city);
    while time_of_day(&city) < 18.0 {
        city.step(vec![]);
        visited |= at_stalls(&city);
        assert_eq!(game(&city), None);
    }
    assert!(
        visited,
        "ordinary Highmarket never brought both children to their posts"
    );
    while time_of_day(&city) < 18.25 {
        city.step(vec![]);
        assert_eq!(game(&city), None);
    }
    for (i, at) in positions(&city).into_iter().enumerate() {
        assert!(
            at.distance(STALLS[i]) > 6.0,
            "still at the pitch after the bell"
        );
    }
}

#[test]
fn clear_waning_two_real_walks_one_moving_shadow_and_a_single_count() {
    // Start at dinner so the household meal and water deliveries both
    // run. Hold the sky clear throughout the walk, including the last mile.
    let mut city = city_at(Office::HighWick);
    city.step(vec![sky(WeatherKind::Clear)]);
    // At 17:26 an adult head projects just under four metres. The
    // camera and the two approaches take another few town minutes.
    let metres = walk(&mut city, 17.0 + 26.0 / 60.0);
    while !at_stalls(&city) && time_of_day(&city) < 17.75 {
        city.step(vec![]);
    }
    assert!(metres.iter().all(|d| *d > 450.0));
    assert!(
        at_stalls(&city),
        "missing after walk at {:?}",
        positions(&city)
    );
    assert_eq!(game(&city), None);
    assert_eq!(
        city.engine.world().current_weather.unwrap().kind,
        WeatherKind::Clear
    );
    evidence(&city);

    city.step_seconds = STEP;
    let street = city.position_of(PLAYER);
    let wrong = look(&mut city, street, -104.0);
    city.step(vec![wrong]);
    observe(&mut city, street);
    assert!(game(&city).is_none(), "not the Wickmarket");
    let turn = look(&mut city, FEET, 80.0);
    city.step(vec![turn]);
    observe(&mut city, FEET);
    assert!(game(&city).is_none(), "facing away");
    let turn = look(&mut city, FEET, -104.0);
    player_tick(&mut city, vec![turn, EngineCommand::PlayerShadow(None)]);
    assert!(game(&city).is_none(), "no light");
    let mut stale = projection(clock(&city), FEET);
    stale.day -= 1;
    player_tick(&mut city, vec![EngineCommand::PlayerShadow(Some(stale))]);
    assert!(game(&city).is_none(), "yesterday's sun");
    let mut short = projection(clock(&city), FEET);
    short.head = FEET + Vec3::X * 1.5;
    player_tick(&mut city, vec![EngineCommand::PlayerShadow(Some(short))]);
    assert!(game(&city).is_none(), "short or spurious projection");
    let correction = FEET + Vec3::Z * 0.34;
    expect_behind(&mut city);
    interruptions(&city);

    // The pair have to get behind the new position. No teleport to the
    // target, even on the poll that shortens or replaces either route.
    for _ in 0..5 {
        expect_behind(&mut city);
    }
    let stride = look(&mut city, correction, -104.);
    let shadow = projection(clock(&city), correction);
    player_tick(
        &mut city,
        vec![stride, EngineCommand::PlayerShadow(Some(shadow))],
    );
    assert_eq!(
        game(&city).map(|g| (g.stage, g.head)),
        Some((Stage::Behind, shadow.head)),
        "both children must follow the player's step"
    );
    let mut stages = vec![Stage::Behind];
    let mut count = 0;
    let mut counted_at = 0.;
    let start = city.now;
    let mut previously_counted = false;
    for _ in 0..360 {
        let old = positions(&city);
        observe(&mut city, correction);
        let g = game(&city).expect("children abandoned a reachable shadow");
        let p = positions(&city);
        assert!((0..2).all(|i| p[i].distance(old[i]) <= 0.20));
        if stages.last() != Some(&g.stage) {
            stages.push(g.stage);
            println!(
                "#98 +{:.2}s {:?} children {p:?} head {:?}",
                city.now - start,
                g.stage,
                g.head
            );
            if g.stage == Stage::Chase {
                let along = (g.head - correction).normalize();
                assert!(p.iter().all(|&at| (at - correction).dot(along) < -1.5));
                assert!(p[0].distance(p[1]) > 2.0);
            }
        }
        if g.stage == Stage::Stamp {
            let dir = (g.head - correction).normalize().cross(Vec3::Y);
            assert!((p[0] - g.head).dot(dir) < -0.15 && (p[1] - g.head).dot(dir) > 0.15);
            for (i, &who) in CHILDREN.iter().enumerate() {
                let actor = &city.engine.world().characters[who];
                assert!(!actor.is_walking() && p[i].distance(g.head) < 0.34);
                if g.elapsed >= 0.2 {
                    let (sin, cos) = actor.facing_yaw().sin_cos();
                    let foot = p[i] - Vec3::new(sin, 0., cos) * 0.245;
                    assert!(g.head.distance(foot) < 0.1);
                }
            }
        }
        if g.counted() && !previously_counted {
            count += 1;
            assert_eq!(g.stage, Stage::Stamp);
            assert!(g.elapsed >= IMPACT);
            assert!(g.head.distance(projection(clock(&city), correction).head) < 0.02);
            counted_at = city.now;
            city = City::restored(&city.capture(), city.spatial_seq).unwrap();
            assert!(game(&city).unwrap().counted());
        }
        previously_counted = g.counted();
        if g.stage == Stage::Counted {
            break;
        }
    }
    assert_eq!(
        stages,
        [
            Stage::Behind,
            Stage::Chase,
            Stage::Stamp,
            Stage::Scatter,
            Stage::Counted
        ]
    );
    assert!(counted_at > start && count == 1);
    assert!(
        positions(&city)
            .iter()
            .zip(STALLS)
            .all(|(p, stall)| p.distance(stall) < 0.06)
    );
    for _ in 0..80 {
        observe(&mut city, correction);
        assert_eq!(game(&city).unwrap().stage, Stage::Counted);
    }
    city.step_seconds = WALK_STEP;
    while time_of_day(&city) < 18.1 {
        city.step(vec![]);
    }
    observe(&mut city, correction);
    assert!(game(&city).is_none(), "Lamplight ends the count");
}

fn interruptions(city: &City) {
    let bytes = city.capture();
    let resume = || City::restored(&bytes, city.spatial_seq).unwrap();
    let mut lost = resume();
    lost.step(vec![]);
    assert!(game(&lost).is_none(), "no borrowed light on reload");
    let mut lost = resume();
    expect_behind(&mut lost);
    player_tick(&mut lost, vec![EngineCommand::PlayerShadow(None)]);
    assert!(game(&lost).is_none(), "light lost during the approach");
    let mut lost = resume();
    expect_behind(&mut lost);
    let flee = look(&mut lost, FEET + Vec3::X * 4.0, -104.);
    player_tick(&mut lost, vec![flee]);
    assert!(game(&lost).is_none(), "lost player");
    for _ in 0..120 {
        lost.step(vec![]);
    }
    assert!(at_stalls(&lost));

    let mut rain = resume();
    expect_behind(&mut rain);
    let spot = projection(clock(&rain), FEET);
    player_tick(
        &mut rain,
        vec![
            sky(WeatherKind::Rain),
            EngineCommand::PlayerShadow(Some(spot)),
        ],
    );
    assert!(game(&rain).is_none(), "rain interrupted the approach");
    observe(&mut rain, FEET);
    assert_eq!(
        rain.engine.world().current_weather.unwrap().kind,
        WeatherKind::Rain
    );
    assert!(game(&rain).is_none(), "wet paving with a stale sun report");
    let mut duty = resume();
    for _ in 0..8 {
        expect_behind(&mut duty);
    }
    let id = ActorId::from_raw(CHILDREN[0]);
    let home = duty.engine.world().places.home_of(&id).unwrap().id.clone();
    cathedral_sim::apply_action(
        duty.engine.world_mut(),
        &id,
        "go_to",
        &serde_json::json!({"place_id":home}),
    )
    .unwrap();
    observe(&mut duty, FEET);
    assert!(game(&duty).is_none());
    assert!(duty.engine.world().characters[&id].state.intent.is_some());
    assert!(duty.engine.round().errand_debug(&id).unwrap().walk_target != Some(STALLS[0]));
}

on_level_ground![
    usual_dayspring_case_keeps_the_water_round_and_goes_home_after_work,
    clear_waning_two_real_walks_one_moving_shadow_and_a_single_count,
];
