//! Start where a new game starts. No mover, keeper, need or meal is staged.
use super::*;
use cathedral_sim::{
    AVOID_PUSH_MPS, WALK_SPEED_MPS, WALK_Y, Weekday,
    round::one_shadow::{CHILDREN, STALLS},
};

const TILMAN: &str = "ar5tl";
const WICK: &str = "The Wickmarket";
const BOOTH: Vec3 = Vec3::new(-22.45, WALK_Y, 271.25);

fn town() -> City {
    let mut config = config_with_case(Office::Dayspring);
    config.clock = WorldClock::new(3600., Office::Dayspring, 2, 0.05);
    config.weather.seed = 7553;
    let mut city = City::build(config, &assets().seed, Vec3::new(0., WALK_Y, 95.));
    city.step_seconds = WALK_STEP;
    let round = city.engine.round();
    let keepers: Vec<_> = round
        .sources()
        .iter()
        .map(|w| (w.name.as_str(), w.keeper.as_ref().unwrap().as_str()))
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
    let rue = &city.engine.world().characters[TILMAN];
    assert_eq!(rue.name(), "Tilman Rue");
    assert!(
        rue.position_m()
            .distance(assets().seed.character(rue.id()).unwrap().position_m)
            < 20.
    );
    assert!(rue.position_m().distance(BOOTH) > 500.);
    assert!(round.errand_debug(rue.id()).unwrap().well.is_none());
    for id in CHILDREN.map(ActorId::from_raw) {
        assert_eq!(
            round.errand_debug(&id).unwrap().well.as_deref(),
            Some("Step Cistern")
        );
        assert_eq!(
            round.leads_of(&id, WorldTime::at_office(2, Office::Waning))[0].label,
            WICK
        );
    }
    city
}

#[test]
fn only_rue_draws_market_duty_and_only_on_highmarket_afternoon() {
    let city = town();
    let world = city.engine.world();
    let round = city.engine.round();
    let mut clerks: Vec<_> = world
        .characters
        .values()
        .filter(|c| {
            c.lore()
                .is_some_and(|l| l.occupation_id.as_deref() == Some("custody_clerk"))
        })
        .map(|c| c.id().as_str())
        .collect();
    clerks.sort_unstable();
    assert_eq!(clerks, ["a7pcr", TILMAN, "az2sm"]);
    for day in 0..=9 {
        for office in Office::ALL {
            let time = WorldTime::at_office(day, office);
            for &who in &clerks {
                let post = &round.leads_of(&ActorId::from_raw(who), time)[0].label;
                if who != TILMAN {
                    assert_ne!(post, WICK, "{who} at {time:?}");
                    continue;
                }
                let expected = match (time.weekday, office) {
                    (_, Office::Watch | Office::Lamplight | Office::Snuffing)
                    | (Weekday::Highmarket, Office::HighWick) => "their home",
                    (Weekday::Highmarket, Office::Waning) => WICK,
                    _ => "The Tallage",
                };
                assert_eq!(post, expected, "{who} at {time:?}");
            }
        }
    }
}

// Opt in only for the shared hidden run. The slot is a photograph of the
// unmodified walk just after Rue reaches the turn onto West Approach.
fn passage(city: &City) {
    let Some(base) = std::env::var_os("CATHEDRAL_74_EVIDENCE_DIR") else {
        return;
    };
    let base = PathBuf::from(base).canonicalize().unwrap();
    assert!(base.starts_with("/tmp"));
    let dir = base.join(format!("puppets-74-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    save::write_slot(
        &dir,
        "passage",
        &SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        },
    )
    .unwrap();
    println!("PUPPET_74_FIXTURES={}", dir.display());
}

/// Rue comes past on the way from home: in the level city from the south, once. In the one that
/// climbs it is from the north, on to the end of the Approach and back.
#[test]
fn dayspring_to_market_rue_walks_in_front_then_clears_the_booth() {
    let mut city = town();
    let climbs = assets().nav.is_terraced();
    let mut walked = 0.;
    let mut nearest = f64::INFINITY;
    let mut turn = None;
    let mut entered = None;
    let mut passed = 0;
    let wick = assets()
        .nav
        .node_point(assets().nav.place(WICK).unwrap().node);
    let mut delivered = [false; 2];
    let mut at_work = [false; 2];
    let mut carrying = [false; 2];
    let home = city
        .engine
        .world()
        .places
        .home_of(&ActorId::from_raw(TILMAN))
        .unwrap()
        .point;
    let mut dinner_gain = 0.0_f64;
    let mut satiety = city.engine.world().characters[TILMAN].needs().hunger;
    let mut departure = None;
    let children = CHILDREN.map(ActorId::from_raw);
    let doors = children
        .each_ref()
        .map(|id| city.engine.world().places.home_of(id).unwrap().point);
    let mut previous = city.position_of(TILMAN);
    let afternoon_end = ringing(2, Office::Lamplight);
    while clock(&city).game_days() < afternoon_end {
        assert!(city.now < 1651., "the ordinary town clock stopped");
        city.step(vec![]);
        let time = clock(&city);
        let world = city.engine.world();
        let rue = &world.characters[TILMAN];
        let at = rue.position_m();
        let stride = previous.distance(at);
        assert!(
            stride <= (WALK_SPEED_MPS + AVOID_PUSH_MPS) * WALK_STEP + 0.01,
            "Rue jumped from {previous:?} to {at:?} at {time:?}"
        );
        assert!(
            assets().nav.is_walkable(at.x, at.z),
            "off the street at {at:?}"
        );
        walked += stride;
        previous = at;
        // A clerk sent straight from the Tallage at noon turns back
        // hungry. Measure the ordinary meal at Rue's own hearth.
        if time.office == Office::HighWick && at.distance(home) <= 5. {
            dinner_gain += (rue.needs().hunger - satiety).max(0.);
        }
        satiety = rue.needs().hunger;
        for (i, id) in children.iter().enumerate() {
            let child = &world.characters[id];
            carrying[i] |= city.engine.round().errand_debug(id).unwrap().phase
                == cathedral_sim::round::Phase::Returning;
            delivered[i] |= carrying[i] && child.position_m().distance(doors[i]) < 6.;
            at_work[i] |= time.office == Office::Waning
                && child.position_m().distance(STALLS[i]) <= 0.06
                && !child.is_walking();
        }
        if !matches!(time.office, Office::HighWick | Office::Waning) {
            continue;
        }
        assert_eq!(time.weekday, Weekday::Highmarket);
        if time.office == Office::Waning && departure.is_none() {
            let job = city.engine.round().errand_debug(rue.id()).unwrap();
            if job.walk_target.is_some() && !job.for_intent && at.distance(home) < 20. {
                let (h, m) = time.hour_minute();
                println!(
                    "#74 {h:02}:{m:02} leaves for market at {at:?}, dinner +{dinner_gain:.1}, needs {:?}",
                    rue.needs()
                );
                assert!(dinner_gain > 0. && satiety > cathedral_sim::HUNGER_HUNGRY);
                assert!(
                    job.well.is_none()
                        && cathedral_sim::orders::lead_point(world, rue.id()).is_none()
                );
                assert!(!world.custody.holds(rue.id()) && !world.custody.is_escorting(rue.id()));
                departure = Some(walked);
            }
        }
        // Check the whole passing crowd, including approaches to the bread
        // counter. The temporary façade is deliberately outside their lanes.
        for person in world
            .characters
            .values()
            .filter(|c| world.is_present(c.id()))
        {
            let offset = person.position_m() - BOOTH;
            assert!(
                offset.x.abs() > 0.80 || offset.z.abs() > 1.35 || offset.y.abs() > 1.5,
                "{} in the booth at {time:?}",
                person.name()
            );
        }
        let approach = if climbs { 281.0 } else { 289.0 }..293.0;
        if turn.is_none() && (-21.0..-13.0).contains(&at.x) && approach.contains(&at.z) {
            let job = city.engine.round().errand_debug(rue.id()).unwrap();
            assert!(!job.for_intent, "{job:?}");
            assert_eq!(job.walk_target == Some(wick), !climbs, "{job:?}");
            let left = (afternoon_end - time.game_days()) * 3600.;
            println!("#74 West Approach at {at:?}, {left:.2} s to Lamplight, satiety {satiety:.1}");
            passage(&city);
            turn = Some(city.now);
        }
        let distance = at.distance(BOOTH);
        nearest = nearest.min(distance);
        if distance <= 7. && entered.is_none() {
            let southwards = at.z < BOOTH.z;
            assert_eq!(southwards, climbs && passed == 0);
            assert!(rue.is_walking() && turn.is_some() != southwards);
            assert!(world.is_present(rue.id()));
            let from_dinner = walked - departure.expect("a normal market leg after dinner");
            assert!(from_dinner > 600., "{from_dinner:.1}");
            entered = Some((city.now, southwards));
            let (h, m) = time.hour_minute();
            println!(
                "#74 Highmarket {h:02}:{m:02}, {walked:.1} m on foot, {from_dinner:.1} m since dinner, enters at {at:?}"
            );
        }
        if let Some((start, southwards)) = entered
            && distance > 8.
            && (at.z > BOOTH.z) == southwards
        {
            assert!(city.now - start > 1.);
            println!(
                "#74 clears at {at:?}, minimum {nearest:.2} m, {:.1} s in view, {:.1} s from turn",
                city.now - start,
                city.now - turn.unwrap_or(city.now)
            );
            entered = None;
            passed += 1;
        }
    }
    assert_eq!(clock(&city).office, Office::Lamplight);
    assert_eq!(
        passed,
        if climbs { 2 } else { 1 },
        "Closest approach {nearest:.2} m, walked {walked:.1} m, ended at {previous:?}, dinner +{dinner_gain:.1}, departure {departure:?}"
    );
    assert_eq!(delivered, [true; 2], "water came home");
    assert_eq!(
        at_work, [true; 2],
        "both children reached their separate pitches"
    );
}

on_level_ground![dayspring_to_market_rue_walks_in_front_then_clears_the_booth];
