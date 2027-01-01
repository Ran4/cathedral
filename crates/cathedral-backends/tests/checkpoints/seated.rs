//! #5. Keep the whole town, its real occupations, market, wells and needs.
//! A walk begins at the shipped spawn even when a camera will see its end.
use super::*;
use cathedral_sim::{
    HEARTH_REFILL_PER_GAME_SECOND, HUNGER_DECAY_PER_GAME_SECOND, HUNGER_FAMISHED, HUNGER_HUNGRY,
    HUNGER_MAX, RoundPhase, THIRST_DECAY_PER_GAME_SECOND, THIRST_PARCHED, WALK_Y,
    character::RoundEdit,
    round::seated::{WORKERS, Work},
};

const STATION: Vec3 = Vec3::new(-171., WALK_Y, 27.);
const OVEN: Vec3 = Vec3::new(-95.875, WALK_Y, 324.875);

fn opening(case: bool) -> City {
    let mut setup = if case {
        config_with_case(Office::Dayspring)
    } else {
        config(Office::Dayspring)
    };
    setup.clock = WorldClock::new(3600., Office::Dayspring, OPENING_DAY, 0.05);
    setup.weather.seed = 7553;
    let mut city = City::build(setup, &assets().seed, Vec3::new(0., WALK_Y, 95.));
    city.step(vec![EngineCommand::SetWeatherOverride {
        kind: WeatherKind::Clear,
        intensity: None,
    }]);
    city.step_seconds = WALK_STEP;
    let round = city.engine.round();
    assert_eq!(
        (city.engine.world().characters.len(), round.enrolled()),
        (520, 514)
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
    // Both openings bind stalls before installing any case. On Highmarket
    // Coswald's Yard takes Gude first, leaving Ede to keep the badge stall.
    assert_eq!(clock(&city).weekday, cathedral_sim::Weekday::Highmarket);
    for (name, who) in [
        ("The Hungry Ox pot", "g5brt"),
        ("The Coswald's Yard stall", "p0014"),
        ("The Gradine badge stall", "p0012"),
    ] {
        let stall = round.stalls().iter().find(|s| s.name == name).unwrap();
        assert_eq!(
            stall.vendor.as_ref().map(ActorId::as_str),
            Some(who),
            "{name}, case={case}"
        );
    }
    city
}

fn seated(city: &City, job: Work) -> Option<Vec3> {
    city.engine.round().seated_work(city.engine.world(), job)
}

// Keep the full checkpoint, including her feet, source and water. Only
// the saved Dayspring workplace differs from the present town.
fn old_lanthorn_stop(city: &City) -> City {
    let job = Work::Needlework;
    let nav = &assets().nav;
    let wall = nav.node_point(nav.place("The Lanthorn").unwrap().node);
    assert_ne!(wall, job.pitch());
    let mut saved = serde_json::to_value(city.engine.checkpoint(city.now)).unwrap();
    let leg = saved["state"]["round"]["people"][job.who()]["legs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|leg| leg["from"] == "dayspring" && leg["doing"] == "work")
        .unwrap();
    assert_eq!(leg["at"], serde_json::to_value(job.pitch()).unwrap());
    leg["at"] = serde_json::to_value(wall).unwrap();
    resume_walk(&(serde_json::to_vec(&saved).unwrap(), city.spatial_seq))
}

/// The distances are those of the level city.
#[test]
fn needlework_chooses_the_walk_back_through_the_west_doors_only_on_her_work_leg() {
    on_level_ground(the_walk_back_through_the_west_doors)
}

fn the_walk_back_through_the_west_doors() {
    let mut city = opening(true);
    let job = Work::Needlework;
    let id = ActorId::from_raw(job.who());
    let start = city.position_of(job.who());
    let nav = &assets().nav;
    let curb = |name| nav.node_point(nav.place(name).unwrap().node);
    let chain = curb("Chain Well");
    let three = curb("Three-Curb");
    let ford = curb("Ford Well");
    let walk = |from, to| nav.connected_route(from, to, 0.).unwrap().length_m;
    let trip = |well| walk(start, well) + walk(well, job.pitch());
    assert!(start.distance(chain) < start.distance(three));
    assert!(job.pitch().distance(ford) < job.pitch().distance(three));
    // Nearer as the crow flies, and more than a hundred metres farther to walk.
    assert!(trip(three) + 100. < trip(chain));
    assert!(walk(ford, job.pitch()) > 3. * walk(three, job.pitch()));

    // The same real opening and the same nine keepers, but with the old
    // Lanthorn waypoint. A saved round outside the nave keeps its old choice.
    let mut old = old_lanthorn_stop(&city);
    let errand = |c: &City| c.engine.round().errand_debug(&id).unwrap();
    for (c, well) in [(&mut old, chain), (&mut city, three)] {
        assert_eq!(c.position_of(job.who()), start);
        c.step_until(40, "the first water trip", none, |c, _| {
            errand(c).phase == RoundPhase::Approaching
        });
        assert_eq!(errand(c).walk_target, Some(well));
    }
    assert_eq!(clock(&old), clock(&city));
    let needs = |c: &City| c.engine.world().characters[&id].needs();
    assert_eq!(needs(&old), needs(&city));
    city.step_until(300, "a real draw at Three-Curb", none, |c, _| {
        errand(c).phase == RoundPhase::Drawing
    });
    assert!(city.engine.round().is_drawing_at("Three-Curb"));
    // At the curb, or beside whoever is there already.
    assert!(city.position_of(job.who()).distance(three) < 2.7);
    assert!(needs(&city).thirst < cathedral_sim::THIRST_THIRSTY);
    city.step_until(20, "carrying the water to work", none, |c, _| {
        errand(c).phase == RoundPhase::Returning
    });
    assert_eq!(needs(&city).thirst, cathedral_sim::THIRST_MAX);
    let delivery = city.engine.world().characters[&id]
        .state
        .movement
        .as_ref()
        .unwrap();
    assert_eq!(delivery.path.last(), Some(&job.pitch()));
    let through_the_doors = |p: &Vec3| p.x.abs() <= 3.0 && (80.0..81.5).contains(&p.z);
    assert!(delivery.path.iter().any(through_the_doors));
    city.step_until(400, "stitching after delivery", none, |c, _| {
        seated(c, job) == Some(job.pitch())
    });
    assert!(needs(&city).thirst < cathedral_sim::THIRST_MAX);
    assert_eq!(clock(&city).office, Office::Dayspring);
}

// Private in-memory copies of the ordinary opening. A later draw may
// cross noon, so neither person's dinner depends on who gets home first.
type SavedCity = (Vec<u8>, i64);

fn resume_walk((bytes, seq): &SavedCity) -> City {
    let mut city = City::restored(bytes, *seq).unwrap();
    city.step_seconds = WALK_STEP;
    city
}

fn before_dinner(job: Work) -> (City, ActorId, Vec3) {
    static NOON: OnceLock<SavedCity> = OnceLock::new();
    static MARLE: OnceLock<SavedCity> = OnceLock::new();
    static PIKE: OnceLock<SavedCity> = OnceLock::new();
    let noon = NOON.get_or_init(|| {
        let mut city = opening(true);
        city.step_until(2000, "the dinner bell", none, |c, _| {
            clock(c).office == Office::HighWick
        });
        (city.capture(), city.spatial_seq)
    });
    let snapshot = match job {
        Work::Needlework => &MARLE,
        Work::Badges => &PIKE,
        _ => unreachable!(),
    };
    let id = ActorId::from_raw(job.who());
    let saved = snapshot.get_or_init(|| {
        let mut city = resume_walk(noon);
        let home = city.engine.world().places.home_of(&id).unwrap().point;
        // Leave enough road to slow the clock before the hearth crossing
        // in the urgent thirst test. Neither feet nor gauges are edited.
        city.step_until(1125, "last stretch home", none, |c, _| {
            let actor = &c.engine.world().characters[&id];
            let Some(walk) = &actor.state.movement else {
                return false;
            };
            if walk.path.last() != Some(&home) || actor.position_m().distance(home) >= 37. {
                return false;
            }
            (34.0..37.0).contains(&remaining_walk(c, &id))
        });
        assert_eq!(clock(&city).office, Office::HighWick);
        (city.capture(), city.spatial_seq)
    });
    let city = resume_walk(saved);
    let home = city.engine.world().places.home_of(&id).unwrap().point;
    assert_eq!(
        city.engine.round().errand_debug(&id).unwrap().walk_target,
        Some(home)
    );
    assert!(city.position_of(job.who()).distance(home) > 5.);
    (city, id, home)
}

fn remaining_walk(city: &City, id: &ActorId) -> f64 {
    let actor = &city.engine.world().characters[id];
    let path = &actor.state.movement.as_ref().unwrap().path;
    std::iter::once(actor.position_m())
        .chain(path.iter().copied())
        .zip(path)
        .map(|(a, b)| a.distance(*b))
        .sum()
}

fn meal_trace(city: &City, id: &ActorId, home: Vec3, event: &str) {
    let actor = &city.engine.world().characters[id];
    let (h, m) = clock(city).hour_minute();
    let errand = city.engine.round().errand_debug(id).unwrap();
    println!(
        "#5 meal {} {event} {h:02}:{m:02} {:.2}s at {:?}, home {home:?}, {:.2} m, \
         {errand:?}, walking {}, water {:.2}, hunger {:.2}",
        id.as_str(),
        city.now,
        actor.position_m(),
        actor.position_m().distance(home),
        actor.is_walking(),
        actor.needs().thirst,
        actor.needs().hunger
    );
}

// Branch from the real, stationary meal, independently of the assertions
// about the turn in the street or the other worker's dinner.
fn at_dinner(job: Work) -> (City, ActorId, Vec3) {
    let (mut city, id, home) = before_dinner(job);
    city.step_until(400, "eating at the door", none, |c, _| {
        let actor = &c.engine.world().characters[&id];
        actor.position_m() == home && !actor.is_walking() && actor.needs().hunger >= HUNGER_HUNGRY
    });
    meal_trace(&city, &id, home, "eating");
    assert!(city.engine.world().characters[&id].needs().hunger < HUNGER_MAX);
    (city, id, home)
}

fn finish_at_hearth(city: &mut City, id: &ActorId, home: Vec3, speed: f64) {
    let held = city.engine.world().characters[id].holds().to_vec();
    let start = clock(city).game_days();
    let water = city.engine.world().characters[id].needs().thirst;
    let mut hunger = city.engine.world().characters[id].needs().hunger;
    let net = HEARTH_REFILL_PER_GAME_SECOND - HUNGER_DECAY_PER_GAME_SECOND;
    let expected_seconds = (HUNGER_MAX - hunger) / net;
    let tick = city.step_seconds * 24. * speed;
    city.step_until(140, "finishing the actual meal", none, |c, _| {
        let actor = &c.engine.world().characters[id];
        assert_eq!(actor.position_m(), home, "{id:?} at {speed}x");
        assert_eq!(actor.holds(), held.as_slice());
        let expected = (hunger + net * tick).min(HUNGER_MAX);
        hunger = actor.needs().hunger;
        assert!(
            (hunger - expected).abs() < 1e-5,
            "{id:?} at {speed}x, hunger {hunger}, expected {expected}"
        );
        hunger == HUNGER_MAX
    });
    let elapsed = (clock(city).game_days() - start) * 86400.;
    assert!((elapsed - expected_seconds).abs() <= tick + 1e-5);
    let spent = water - city.engine.world().characters[id].needs().thirst;
    let expected = if id.as_str() == Work::Needlework.who() {
        elapsed * THIRST_DECAY_PER_GAME_SECOND
    } else {
        0.
    };
    assert!(
        (spent - expected).abs() < 1e-5,
        "{id:?} at {speed}x, spent {spent} water, expected {expected}"
    );
    let (h, m) = clock(city).hour_minute();
    println!(
        "#5 {} finished at {h:02}:{m:02} after {:.1} more game minutes at {speed}x, \
         water used {spent:.2}",
        id.as_str(),
        elapsed / 60.
    );
}

fn walk_home_and_eat(job: Work) {
    let (mut city, id, home) = before_dinner(job);
    city.step_until(400, "first taste of dinner", none, |c, _| {
        let actor = &c.engine.world().characters[&id];
        actor.position_m().distance(home) <= 5. && actor.needs().hunger > 0.
    });
    meal_trace(&city, &id, home, "first crossing");
    let actor = &city.engine.world().characters[&id];
    assert!(actor.is_walking());
    let held = actor.holds().to_vec();
    let mut hunger = actor.needs().hunger;
    assert!(hunger < HUNGER_FAMISHED);
    let started = clock(&city).game_days();
    let tick = city.step_seconds * 24.;
    let mut outside = 0;
    let mut arrived = false;
    city.step_until(
        60,
        "still eating past the hungry threshold",
        none,
        |c, _| {
            let actor = &c.engine.world().characters[&id];
            let errand = c.engine.round().errand_debug(&id).unwrap();
            let inside = actor.position_m().distance(home) <= 5.;
            if !inside {
                if outside == 0 {
                    meal_trace(c, &id, home, "outside again");
                    assert!(hunger > HUNGER_FAMISHED);
                }
                outside += 1;
                assert!(actor.needs().thirst >= THIRST_PARCHED);
                assert!(actor.needs().thirst < cathedral_sim::THIRST_THIRSTY);
            }
            if actor.is_walking() {
                assert!(!arrived);
                assert_eq!(errand.phase, RoundPhase::Travelling, "{errand:?}");
                assert_eq!(errand.walk_target, Some(home), "{errand:?}");
                assert!(!errand.for_intent);
            } else {
                if !arrived {
                    meal_trace(c, &id, home, "at the door");
                    arrived = true;
                }
                assert_eq!(actor.position_m(), home);
                assert_eq!(errand.phase, RoundPhase::Idle);
            }
            // Every poll outside the circle costs hunger. Only the time
            // inside it earns the normal hearth rate, even before arrival.
            let gain = if inside {
                HEARTH_REFILL_PER_GAME_SECOND * tick
            } else {
                0.
            };
            let expected = (hunger - HUNGER_DECAY_PER_GAME_SECOND * tick).max(0.) + gain;
            hunger = actor.needs().hunger;
            assert!(
                (hunger - expected).abs() < 1e-5,
                "{job:?} at {:?}, hunger {hunger}, expected {expected}",
                actor.position_m()
            );
            assert_eq!(actor.holds(), held.as_slice());
            hunger >= HUNGER_HUNGRY
        },
    );
    assert!(arrived && !city.engine.world().characters[&id].is_walking());
    // In the city that climbs the way home comes to the door without a bend.
    if job == Work::Needlework && !assets().nav.is_terraced() {
        assert!(
            outside > 0,
            "missed the bend between the crossing and the door"
        );
    }
    finish_at_hearth(&mut city, &id, home, 1.);
    let elapsed = (clock(&city).game_days() - started) * 1440.;
    let away = f64::from(outside) * tick / 60.;
    let minutes = elapsed - away;
    println!(
        "#5 dinner {} total {minutes:.2} game minutes at the hearth, \
         {away:.2} outside, {elapsed:.2} elapsed",
        id.as_str()
    );
    assert!((20.0..21.0).contains(&minutes), "{job:?}: {minutes}");
}

fn fast_meal(job: Work) {
    let (mut city, id, home) = at_dinner(job);
    city.step_seconds = STEP;
    faster(&mut city);
    finish_at_hearth(&mut city, &id, home, 60.);
}

fn interrupt_meal(job: Work) {
    let (mut city, id, home) = at_dinner(job);
    let post = city
        .engine
        .world()
        .places
        .named("The Tallage")
        .unwrap()
        .clone();
    cathedral_sim::apply_action(
        city.engine.world_mut(),
        &id,
        "go_to",
        &serde_json::json!({"place_id": post.id}),
    )
    .unwrap();
    city.step_until(20, "a real go_to interrupts dinner", none, |c, _| {
        let errand = c.engine.round().errand_debug(&id).unwrap();
        errand.for_intent && errand.walk_target == Some(post.point)
    });
    meal_trace(&city, &id, home, "leaving for the Tallage");
    let actor = &city.engine.world().characters[&id];
    assert!(actor.is_walking());
    assert!(actor.needs().hunger < HUNGER_MAX);
}

fn end_work(job: Work) {
    let (mut city, id, home) = at_dinner(job);
    city.step_seconds = STEP;
    faster(&mut city);
    city.step_until(260, "the bell on the fast clock", none, |c, _| {
        clock(c).office == Office::Lamplight
    });
    meal_trace(&city, &id, home, "Lamplight");
    assert_eq!(city.engine.round().leads_of(&id, clock(&city))[0].at, home);
    assert_eq!(seated(&city, job), None);
}

mod marle {
    use super::*;
    use cathedral_sim::{
        THIRST_MAX, THIRST_THIRSTY, WALK_SPEED_MPS, WATER_DRAW_SECONDS, WELL_QUEUE_SHORT,
    };

    // Past the normal top-up threshold, after a real delivery. Both the
    // changed leg and the fast clock start with these exact same reserves.
    fn sewing_with_water() -> &'static SavedCity {
        static SEWING: OnceLock<SavedCity> = OnceLock::new();
        SEWING.get_or_init(|| {
            let mut city = opening(true);
            let job = Work::Needlework;
            city.step_until(800, "sewing below the top-up threshold", none, |c, _| {
                let water = c.engine.world().characters[job.who()].needs().thirst;
                (160.0..170.0).contains(&water) && seated(c, job) == Some(job.pitch())
            });
            assert_eq!(clock(&city).office, Office::Dayspring);
            (city.capture(), city.spatial_seq)
        })
    }

    #[test]
    fn saved_stitches_leave_time_for_a_real_draw_and_delivery() {
        let job = Work::Needlework;
        let id = ActorId::from_raw(job.who());
        let mut city = resume_walk(sewing_with_water());
        let errand = |c: &City| c.engine.round().errand_debug(&id).unwrap();
        let water = |c: &City| c.engine.world().characters[&id].needs().thirst;
        assert_eq!(seated(&city, job), Some(job.pitch()));
        assert_eq!(errand(&city).phase, RoundPhase::Idle);
        assert!(water(&city) < THIRST_THIRSTY);
        let start = city.now;
        let reserve = water(&city);
        city.step_until(610, "walking to draw before parched", none, |c, _| {
            let spent = (c.now - start) * 24. * THIRST_DECAY_PER_GAME_SECOND;
            assert!((reserve - spent - water(c)).abs() < 1e-5);
            if errand(c).phase == RoundPhase::Approaching {
                return true;
            }
            assert_eq!(seated(c, job), Some(job.pitch()));
            false
        });
        let extra = (city.now - start) * 24. / 60.;
        assert!(extra >= 40., "only {extra:.2} minutes more sewing");
        assert_eq!(errand(&city).well.as_deref(), Some("Three-Curb"));
        assert_eq!(seated(&city, job), None);
        // Check the route actually issued, independently of the estimate.
        let metres = remaining_walk(&city, &id);
        let turns = (WELL_QUEUE_SHORT + 1) as f64 * WATER_DRAW_SECONDS;
        let needed = (metres / WALK_SPEED_MPS + turns) * 24. * THIRST_DECAY_PER_GAME_SECOND;
        println!(
            "#5 sewing {extra:.2} more minutes, {metres:.1} m to Three-Curb, \
             water {:.2}, need {needed:.2} above {THIRST_PARCHED}",
            water(&city)
        );
        assert!(water(&city) > THIRST_PARCHED + needed);
        let mut walking = resume_walk(&(city.capture(), city.spatial_seq));
        assert_eq!(errand(&walking), errand(&city));
        assert_eq!(
            walking.engine.world().characters[&id].state.movement,
            city.engine.world().characters[&id].state.movement
        );
        walking.step_until(350, "drawing before parched", none, |c, _| {
            assert!(water(c) > THIRST_PARCHED);
            assert_eq!(seated(c, job), None);
            errand(c).phase == RoundPhase::Drawing
        });
        walking.step_until(20, "taking a full vessel to the nave", none, |c, _| {
            assert!(water(c) > THIRST_PARCHED);
            errand(c).phase == RoundPhase::Returning
        });
        assert_eq!(water(&walking), THIRST_MAX);
        walking.step_until(400, "sewing after the next delivery", none, |c, _| {
            seated(c, job) == Some(job.pitch())
        });
        assert!(water(&walking) < THIRST_MAX);
    }

    #[test]
    fn saved_queue_and_return_finish_before_more_stitching() {
        let job = Work::Needlework;
        let id = ActorId::from_raw(job.who());
        let errand = |c: &City| c.engine.round().errand_debug(&id).unwrap();
        let mut city = opening(true);
        city.step_until(300, "Marle at the front of Three-Curb", none, |c, _| {
            errand(c).phase == RoundPhase::Drawing
        });
        let snapshot = (city.capture(), city.spatial_seq);
        let mut drawing = resume_walk(&snapshot);
        // In this opening the empty curb starts serving on the arrival
        // poll. Also restore the instant just before service in memory,
        // keeping the actual queue, keeper, source, needs and feet.
        let mut saved: Value = serde_json::from_slice(&snapshot.0).unwrap();
        let round = &mut saved["state"]["round"];
        let index = round["people"][job.who()]["source"].as_u64().unwrap() as usize;
        assert_eq!(round["sources"][index]["serving"][0], job.who());
        round["sources"][index]["serving"] = Value::Null;
        round["people"][job.who()]["phase"] = Value::String("Queued".into());
        let mut queued = resume_walk(&(serde_json::to_vec(&saved).unwrap(), snapshot.1));
        assert_eq!(errand(&queued).phase, RoundPhase::Queued);
        assert_eq!(errand(&queued).ahead_in_queue, Some(0));
        queued.step(Vec::new());
        for c in [&mut drawing, &mut queued] {
            assert_eq!(errand(c).phase, RoundPhase::Drawing);
            let queue = c.engine.round().queue_at("Three-Curb").unwrap();
            assert_eq!(queue.first(), Some(&id));
            let start = c.now;
            c.step_until(20, "the keeper fills her vessel", none, |c, _| {
                assert_eq!(seated(c, job), None);
                let water = c.engine.world().characters[&id].needs().thirst;
                if errand(c).phase == RoundPhase::Returning {
                    assert_eq!(water, THIRST_MAX);
                    return true;
                }
                assert!(water < THIRST_PARCHED);
                false
            });
            let elapsed = c.now - start;
            assert!((WATER_DRAW_SECONDS..=WATER_DRAW_SECONDS + WALK_STEP).contains(&elapsed));
            assert!(
                !c.engine
                    .round()
                    .queue_at("Three-Curb")
                    .unwrap()
                    .contains(&id)
            );
            let actor = &c.engine.world().characters[&id];
            let walk = actor.state.movement.as_ref().unwrap();
            assert_eq!(walk.path.last(), Some(&job.pitch()));
        }
        let mut delivery = resume_walk(&(drawing.capture(), drawing.spatial_seq));
        assert_eq!(errand(&delivery).phase, RoundPhase::Returning);
        delivery.step_until(400, "arrival with the saved vessel", none, |c, _| {
            let water = c.engine.world().characters[&id].needs().thirst;
            let spent = (c.now - drawing.now) * 24. * THIRST_DECAY_PER_GAME_SECOND;
            assert!((THIRST_MAX - spent - water).abs() < 1e-5);
            seated(c, job) == Some(job.pitch())
        });
        assert_eq!(delivery.position_of(job.who()), job.pitch());
    }

    #[test]
    fn old_leg_and_fast_clock_keep_the_ordinary_top_up() {
        let job = Work::Needlework;
        let id = ActorId::from_raw(job.who());
        let mut city = resume_walk(sewing_with_water());
        let mut old = old_lanthorn_stop(&city);
        assert_eq!(old.position_of(job.who()), job.pitch());
        assert_eq!(seated(&old, job), None);
        assert_eq!(seated(&city, job), Some(job.pitch()));
        let ordinary = |c: &City, _: &[EngineMessage]| {
            let water = c.engine.world().characters[&id].needs().thirst;
            assert!((THIRST_PARCHED..THIRST_THIRSTY).contains(&water));
            c.engine.round().errand_debug(&id).unwrap().phase == RoundPhase::Approaching
        };
        old.step_until(20, "ordinary draw on the old leg", none, ordinary);

        // Switch just before her next genuine decision. A whole decision
        // interval at 60x can spend the vessel and exercise urgency instead.
        let next = round_entry(&city, &format!("/people/{}/next_decision", job.who()))
            .unwrap()
            .as_f64()
            .unwrap();
        assert!(next > city.now && next - city.now <= cathedral_sim::LADDER_DECISION_MAX_SECONDS);
        city.step_seconds = STEP;
        while city.now + 3. * STEP < next {
            city.step(Vec::new());
        }
        assert_eq!(seated(&city, job), Some(job.pitch()));
        city.step_seconds = ((next - city.now) / 2.).min(STEP);
        faster(&mut city);
        city.step_seconds = STEP;
        let start = clock(&city).game_days();
        let now = city.now;
        city.step_until(5, "ordinary draw at 60x", none, ordinary);
        let elapsed = (clock(&city).game_days() - start) * 86_400.;
        assert!((elapsed - (city.now - now) * 24. * 60.).abs() < 1e-5);
        assert_eq!(seated(&city, job), None);
        assert_eq!(
            city.engine
                .round()
                .errand_debug(&id)
                .unwrap()
                .well
                .as_deref(),
            Some("Three-Curb")
        );
    }

    #[test]
    fn dinner_at_home() {
        walk_home_and_eat(Work::Needlework);
    }

    on_level_ground![dinner_at_home];

    #[test]
    fn dinner_at_60x() {
        fast_meal(Work::Needlework);
    }

    #[test]
    fn go_to_interrupts_dinner() {
        interrupt_meal(Work::Needlework);
    }

    #[test]
    fn lamplight_ends_work_at_60x() {
        end_work(Work::Needlework);
    }

    #[test]
    fn urgent_thirst_interrupts_dinner() {
        let (mut city, id, home) = before_dinner(Work::Needlework);
        // Consume water by the clock on the approach. Slow down before
        // the first crossing and become parched at the actual door.
        city.step_seconds = STEP;
        faster(&mut city);
        city.step_until(120, "using the vessel on the walk", none, |c, _| {
            c.engine.world().characters[&id].needs().thirst <= 50.
        });
        slower(&mut city);
        meal_trace(&city, &id, home, "back to 1x");
        assert!(city.position_of(id.as_str()).distance(home) > 5.);
        assert!(city.engine.world().characters[&id].needs().thirst >= THIRST_PARCHED);
        city.step_seconds = WALK_STEP;
        let mut dining = false;
        let mut parched = false;
        city.step_until(110, "urgent water interrupts dinner", none, |c, _| {
            let actor = &c.engine.world().characters[&id];
            let needs = actor.needs();
            let errand = c.engine.round().errand_debug(&id).unwrap();
            if !parched && needs.thirst < THIRST_PARCHED {
                meal_trace(c, &id, home, "parched");
                parched = true;
            }
            if errand.phase == RoundPhase::Approaching {
                meal_trace(c, &id, home, "off for water");
                assert!(dining, "left before eating at the door");
                assert!(
                    needs.thirst < THIRST_PARCHED,
                    "routine draw at {:.2}",
                    needs.thirst
                );
                assert!(needs.hunger < HUNGER_MAX, "already finished dinner");
                assert!(actor.is_walking(), "no route to the well");
                assert!(
                    c.engine.round().sources().iter().any(|well| {
                        well.keeper.is_some()
                            && Some(well.draw_point) == errand.walk_target
                            && Some(well.name.as_str()) == errand.well.as_deref()
                    }),
                    "missing staffed destination for {errand:?}"
                );
                return true;
            }
            if !dining && actor.position_m() == home && !actor.is_walking() {
                meal_trace(c, &id, home, "eating at the door");
                assert!(needs.hunger > HUNGER_FAMISHED, "has not eaten yet");
                assert!(needs.thirst >= THIRST_PARCHED, "already parched on arrival");
                dining = true;
            }
            false
        });
    }
}

mod pike {
    use super::*;

    #[test]
    fn dinner_at_home() {
        walk_home_and_eat(Work::Badges);
    }

    #[test]
    fn dinner_at_60x() {
        fast_meal(Work::Badges);
    }

    #[test]
    fn go_to_interrupts_dinner() {
        interrupt_meal(Work::Badges);
    }

    #[test]
    fn lamplight_ends_work_at_60x() {
        end_work(Work::Badges);
    }
}

#[test]
fn crakes_old_yard_leg_does_not_give_him_a_stool_on_restore() {
    let mut city = opening(true);
    let job = Work::Stone;
    let id = ActorId::from_raw(job.who());
    city.step_until(1800, "Crake settles at the tracing floor", none, |c, _| {
        seated(c, job) == Some(job.pitch())
            && c.engine.round().errand_debug(&id).unwrap().phase == RoundPhase::Idle
    });
    let now = clock(&city);
    assert_eq!(now.office, Office::Dayspring);

    // Before #5 the mason's Dayspring and Kindling work used the same
    // workplace node. Kindling still does. Even the place name is the same.
    let dawn = WorldTime::at_office(now.day, Office::Kindling);
    let yard = city.engine.round().leads_of(&id, dawn).remove(0);
    assert_eq!(yard.label, "Coswald's Yard");
    assert_ne!(yard.at, job.pitch());

    // Both copies lack the derived appearance fields, as in #7's old save.
    let mut saved = serde_json::to_value(city.engine.checkpoint(city.now)).unwrap();
    let look = saved["state"]["world"]["characters"][job.who()]["sheet"]["appearance"]
        .as_object_mut()
        .unwrap();
    look.remove("limp");
    look.remove("face_age");

    // Restore two in-memory copies before another tick. Only the active
    // work point differs. Nobody moves to make the negative case pass.
    let restore = |data: &Value| {
        City::restored(&serde_json::to_vec(data).unwrap(), city.spatial_seq).unwrap()
    };
    assert_eq!(seated(&restore(&saved), job), Some(job.pitch()));
    let work = saved["state"]["round"]["people"][job.who()]["legs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|leg| leg["from"] == "dayspring" && leg["doing"] == "work")
        .unwrap();
    assert_eq!(work["label"], yard.label);
    assert_eq!(work["at"], serde_json::to_value(job.pitch()).unwrap());
    work["at"] = serde_json::to_value(yard.at).unwrap();
    let old = restore(&saved);
    assert_eq!(clock(&old), now);
    assert_eq!(old.engine.round().leads_of(&id, now)[0], yard);
    let before = &city.engine.world().characters[&id];
    let after = &old.engine.world().characters[&id];
    assert_eq!(after.appearance(), before.appearance());
    assert_eq!(after.position_m(), before.position_m());
    assert_eq!(after.facing_yaw(), before.facing_yaw());
    assert_eq!(after.state.movement, before.state.movement);
    assert_eq!(seated(&old, job), None);

    let writer = ActorId::from_raw(WRITER);
    assert_eq!(old.engine.round().leads_of(&writer, now)[0].at, STATION);
    let [_, foil, _, _] = the_case_things(old.engine.world());
    assert!(holding(&old, WRITER, &foil));
}

#[test]
fn the_actual_week_keeps_prayers_rehearsals_the_oven_and_the_case() {
    use Office::*;
    let city = opening(true);
    let world = city.engine.world();
    let round = city.engine.round();
    let lead = |job: Work, day, office| {
        let id = world.characters[job.who()].id();
        round
            .leads_of(id, WorldTime::at_office(day, office))
            .remove(0)
    };
    let door = world
        .places
        .home_of(world.characters["danqn"].id())
        .unwrap();
    assert_eq!(door.point, OVEN);
    assert_eq!(assets().nav.node_point(3497), OVEN);
    assert!((1.2..1.6).contains(&Work::Oven.pitch().distance(OVEN)));
    assert_eq!(lead(Work::Oven, 2, Office::Lamplight).at, OVEN);
    assert_eq!(lead(Work::Oven, 2, Office::Watch).at, OVEN);
    assert_eq!(lead(Work::Needlework, 2, Kindling).label, "The Lanthorn");
    assert_ne!(
        lead(Work::Needlework, 2, Kindling).at,
        Work::Needlework.pitch()
    );
    for day in 0..7 {
        for job in WORKERS {
            if matches!(
                job,
                Work::Stone | Work::Badges | Work::Wax | Work::Needlework
            ) {
                let home = world
                    .places
                    .home_of(world.characters[job.who()].id())
                    .unwrap();
                assert_eq!(lead(job, day, Lamplight).at, home.point);
            }
            for office in [Dayspring, HighWick, Waning] {
                let stop = lead(job, day, office);
                if job == Work::Wax && office == Waning && matches!(day, 3 | 6) {
                    assert_eq!(stop.label, "The Great Rose and eye");
                } else if day == 0 && job == Work::Stone && office == HighWick {
                    assert_eq!(stop.label, "their home");
                } else if day == 0
                    && matches!(
                        job,
                        Work::Stone | Work::Badges | Work::Letter | Work::Oakum | Work::Rushlights
                    )
                {
                    assert_eq!(stop.label, "The Lanthorn");
                    if job == Work::Badges {
                        let dunstan = world.characters["amt4p"].id();
                        assert_eq!(
                            stop.at,
                            round.leads_of(dunstan, WorldTime::at_office(day, office))[0].at
                        );
                    }
                } else {
                    let expected = match job {
                        Work::Oven => OVEN,
                        Work::Letter => STATION,
                        _ => job.pitch(),
                    };
                    assert_eq!(stop.at, expected, "{job:?} day {day} {office:?}");
                }
            }
        }
    }
    // A seat and the outstretched foot need walkable paving too.
    for job in WORKERS {
        let at = job.pitch();
        let yaw = job.yaw(at);
        let forward = Vec3::new(-yaw.sin(), 0., -yaw.cos());
        assert!(
            assets()
                .nav
                .segment_walkable_exact(at - forward * 0.38, at + forward * 0.65),
            "{job:?} at {at:?}"
        );
    }
    for job in [Work::Needlework, Work::Wax] {
        let (door, route) = assets().nav.street_connector(job.pitch()).unwrap();
        assert_eq!(
            door,
            assets().nav.place("The Great Rose and eye").unwrap().node
        );
        assert!(route.length_m > 50.);
    }
}

// Only the integrated hidden drive requests a new directory. No test
// reads the player's save path, and an existing directory is never reused.
fn private_dir() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_5_EVIDENCE_DIR")?);
    assert!(parent.starts_with("/tmp") && parent != PathBuf::from("/tmp"));
    assert_eq!(parent.canonicalize().unwrap(), parent);
    let dir = parent.join(format!("seated-5-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir).unwrap();
    println!("SEATED_5_FIXTURES={}", dir.display());
    Some(dir)
}

fn record(dir: &Option<PathBuf>, slot: &str, city: &City, first: Option<Box<Checkpoint>>) {
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: first.map_or_else(|| city.engine.checkpoint(city.now), |cp| *cp),
            host: HostSave::default(),
        };
        println!("#5 {slot} {:.2}s", game.checkpoint.now);
        save::write_slot(dir, slot, &game).unwrap();
    }
}

// Export the *beginning* of a continuous six-second pose. The camera
// needs that time after loading. Don't write a slot for a brief pause.
#[derive(Default)]
struct Sitting {
    polls: usize,
    first: Option<Box<Checkpoint>>,
}

impl Sitting {
    fn observe(&mut self, city: &City, dir: &Option<PathBuf>, slot: &str) -> bool {
        self.polls += 1;
        if self.polls == 1 && dir.is_some() {
            self.first = Some(Box::new(city.engine.checkpoint(city.now)));
        }
        if self.polls < 16 {
            return false;
        }
        record(dir, slot, city, self.first.take());
        true
    }
}

fn witness(city: &City) {
    let mut visit = City::restored(&city.capture(), city.spatial_seq).unwrap();
    assert_eq!(seated(&visit, Work::Letter), Some(STATION));
    let world = visit.engine.world();
    let lower = world.places.named("the lower beam").unwrap().point;
    assert!(lower.distance(STATION) < 4.2 && world.hears_between(lower, STATION));
    let [_, foil, _, _] = the_case_things(world);
    let text = world.things.texts[&foil].body.clone();
    assert!(holding(&visit, WRITER, &foil));
    ask(&mut visit, WRITER, "alibi.cleared");
    let learned = &visit.engine.world().knowledge.player_learned;
    assert!(
        learned[&FactId::from_raw("alibi.cry_board")]
            .accounts
            .iter()
            .any(|a| a.speaker.as_str() == WRITER)
    );
    let mut papers = BTreeMap::new();
    shown(&ask(&mut visit, WRITER, "alibi.recovered"), &mut papers);
    assert_eq!(papers.get(&foil), Some(&text));
    assert!(holding(&visit, PLAYER, &foil) && !holding(&visit, WRITER, &foil));
    give_back(&mut visit, &foil, WRITER);
    assert!(visit.position_of(WRITER).distance(STATION) <= 0.12);
}

// A trade vessel returns to the post. Reaching it is no guarantee of
// staying there. Count only the time the renderer can actually seat them.
#[derive(Default)]
struct Shift {
    seated: usize,
    walking: usize,
    current: usize,
    longest: usize,
    parched: usize,
    empty: usize,
    draws: usize,
    ate: bool,
    longest_after_dinner: usize,
    waning_at_work: usize,
    last_hunger: Option<f64>,
    previous: Option<(Office, RoundPhase, Option<Vec3>, bool, bool)>,
}

impl Shift {
    fn observe(&mut self, city: &City, job: Work, down: bool) {
        let who = job.who();
        let actor = &city.engine.world().characters[who];
        self.walking += usize::from(actor.is_walking());
        if down {
            self.seated += 1;
            self.current += 1;
            self.longest = self.longest.max(self.current);
        } else {
            self.current = 0;
        }
        if !matches!(job, Work::Needlework | Work::Badges) {
            return;
        }
        let needs = actor.needs();
        self.parched += usize::from(needs.thirst < THIRST_PARCHED);
        self.empty += usize::from(needs.thirst == 0.);
        let eating = self.last_hunger.is_some_and(|last| needs.hunger > last);
        if eating && needs.hunger == HUNGER_MAX {
            let home = city.engine.world().places.home_of(actor.id()).unwrap();
            assert!(actor.position_m().distance(home.point) <= 5.);
            if !self.ate {
                assert_eq!(
                    actor.position_m(),
                    home.point,
                    "{who} finished away from home"
                );
                meal_trace(city, actor.id(), home.point, "full");
                self.ate = true;
            }
        }
        if self.ate {
            self.longest_after_dinner = self.longest_after_dinner.max(self.current);
            self.waning_at_work += usize::from(down && clock(city).office == Office::Waning);
        }
        self.last_hunger = Some(needs.hunger);
        let errand = city.engine.round().errand_debug(actor.id()).unwrap();
        if errand.phase == RoundPhase::Returning
            && matches!(self.previous, Some((_, RoundPhase::Drawing, ..)))
        {
            assert_eq!(needs.thirst, cathedral_sim::THIRST_MAX);
            self.draws += 1;
        }
        let target = actor
            .state
            .movement
            .as_ref()
            .and_then(|m| m.path.last())
            .copied();
        let event = (clock(city).office, errand.phase, target, eating, down);
        if self.previous != Some(event) {
            let (h, m) = clock(city).hour_minute();
            println!(
                "#5 errand {who} {h:02}:{m:02} {:.2}s at {:?} {:?} {:?} to {target:?} \
                 water {:.1} hunger {:.1} eating {eating} seated {down}",
                city.now,
                actor.position_m(),
                errand.phase,
                errand.well,
                needs.thirst,
                needs.hunger
            );
            self.previous = Some(event);
        }
    }
}

#[test]
fn eight_real_walks_both_writer_posts_and_getting_up() {
    let dir = private_dir();
    let mut city = opening(true);
    let mut last = WORKERS.map(|job| city.position_of(job.who()));
    let mut walked = [0.; 8];
    let mut still = WORKERS.map(|_| Sitting::default());
    let mut seen = [false; 8];
    let mut shifts = WORKERS.map(|_| Shift::default());
    let remaining =
        |city: &City| (ringing(OPENING_DAY, Office::Lamplight) - clock(city).game_days()) * 3600.;
    // Follow every step from Dayspring to Lamplight, including the meal
    // and all well trips. Capture the bell without accelerating the day.
    let mut polls = 0;
    let mut bell = None;
    while clock(&city).office != Office::Lamplight {
        polls += 1;
        assert!(polls <= 4200, "clock stalled at {:?}", clock(&city));
        for (i, job) in WORKERS.into_iter().enumerate() {
            let who = job.who();
            let at = city.position_of(who);
            let step = at.distance(last[i]);
            assert!(step < 1.8, "{who} jumped {step:.2} m at {:.2}", city.now);
            walked[i] += step;
            last[i] = at;
            let seat = seated(&city, job);
            shifts[i].observe(&city, job, seat.is_some());
            if seen[i] {
                continue;
            }
            let Some(seat) = seat else {
                still[i] = Sitting::default();
                continue;
            };
            assert_eq!(
                seat,
                if job == Work::Letter {
                    STATION
                } else {
                    job.pitch()
                }
            );
            let actor = &city.engine.world().characters[who];
            assert!(!actor.is_walking() && actor.is_settled() && at.distance(seat) <= 0.12);
            assert!(
                city.engine
                    .round()
                    .home_rest(city.engine.world(), actor.id())
                    .is_none()
            );
            if still[i].observe(&city, &dir, who) {
                assert!(walked[i] > 4., "{who} has to walk to work");
                println!("#5 {who} at {at:?} after {:.1} m", walked[i]);
                if job == Work::Letter {
                    witness(&city);
                }
                seen[i] = true;
            }
        }
        if bell.is_none() && remaining(&city) <= 6. {
            assert_eq!(clock(&city).office, Office::Waning);
            bell = [
                Work::Stone,
                Work::Badges,
                Work::Wax,
                Work::Needlework,
                Work::Oven,
                Work::Letter,
                Work::Oakum,
                Work::Rushlights,
            ]
            .into_iter()
            .find(|&job| seated(&city, job).is_some());
            let leaving = bell.expect("still at work before the bell");
            record(&dir, "bell", &city, None);
            if let Some(dir) = &dir {
                std::fs::write(dir.join("worker"), leaving.who()).unwrap();
            }
        }
        city.step(Vec::new());
    }
    assert!(bell.is_some());
    assert!(WORKERS.into_iter().all(|job| seated(&city, job).is_none()));
    let minutes = |n: usize| n as f64 * WALK_STEP * 24. / 60.;
    assert!((minutes(polls) - 660.).abs() < 0.01);
    for (i, shift) in shifts.iter().enumerate() {
        println!(
            "#5 shift {} walked {:.1} m in {:.1} game minutes, seated {:.1} of {:.1} ({:.1}%), longest {:.1}",
            WORKERS[i].who(),
            walked[i],
            minutes(shift.walking),
            minutes(shift.seated),
            minutes(polls),
            100. * shift.seated as f64 / polls as f64,
            minutes(shift.longest)
        );
        if WORKERS[i] == Work::Needlework {
            println!(
                "#5 water em3rl parched {:.1} game minutes, empty {:.1}, ate {}",
                minutes(shift.parched),
                minutes(shift.empty),
                shift.ate
            );
            println!(
                "#5 needlework 1x {:.2} minutes, {} draws, parched {:.2}, empty {:.2}. \
                 Run 06 had 130.72 minutes, 5 draws, parched 3.52, empty 0.00",
                minutes(shift.seated),
                shift.draws,
                minutes(shift.parched),
                minutes(shift.empty)
            );
        }
        if matches!(WORKERS[i], Work::Needlework | Work::Badges) {
            println!(
                "#5 after dinner {} longest {:.1} game minutes",
                WORKERS[i].who(),
                minutes(shift.longest_after_dinner)
            );
            println!(
                "#5 Waning {} seated {:.1} game minutes after dinner",
                WORKERS[i].who(),
                minutes(shift.waning_at_work)
            );
        }
    }
    // Collect evidence for both towns even if a worker never settled.
    check_bridge(&dir);
    for (i, job) in WORKERS.into_iter().enumerate() {
        let a = &city.engine.world().characters[job.who()];
        assert!(
            seen[i],
            "{job:?} stopped at {:?}, walked {:.1}, {:?}, time {:?}",
            a.position_m(),
            walked[i],
            city.engine.round().errand_debug(a.id()),
            clock(&city)
        );
        if matches!(job, Work::Needlework | Work::Badges) {
            let shift = &shifts[i];
            assert!(shift.ate, "{job:?} missed dinner at home");
            assert!(
                shift.waning_at_work > 0,
                "{job:?} missed work during the Waning"
            );
            let uninterrupted = if job == Work::Badges { 90. } else { 30. };
            assert!(
                minutes(shift.longest_after_dinner) >= uninterrupted,
                "{job:?} only sat {:.1} game minutes in a stretch after dinner",
                minutes(shift.longest_after_dinner)
            );
        }
        if job == Work::Needlework {
            // A six-second window is enough to photograph. Look for real
            // work over the day, including an unbroken half-hour of sewing.
            let shift = &shifts[i];
            assert!(
                minutes(shift.seated) >= 120. && minutes(shift.longest) >= 30.,
                "Betriss sat for {:.1} game minutes, longest {:.1}",
                minutes(shift.seated),
                minutes(shift.longest)
            );
            // Same opening at 1x on 207af44. Her first draw already cost
            // 3.52 parched minutes before she ever reached the nave.
            assert!(shift.draws >= 2, "only {} real draws", shift.draws);
            assert!(
                minutes(shift.seated) > 130.72 + 1e-6,
                "no gain over 06 at {:.2} minutes",
                minutes(shift.seated)
            );
            // In the city that climbs it is twice as far to that first draw, and she is
            // parched for a quarter of an hour. She is so for a little before the third, too.
            let climbs = assets().nav.is_terraced();
            let parched = if climbs { 19.52 } else { 3.52 };
            assert!(
                minutes(shift.parched) <= parched + 1e-6,
                "worse than 06 at {:.2} parched minutes",
                minutes(shift.parched)
            );
            assert_eq!(shift.empty, 0, "empty vessel during the shift");
        }
    }
}

fn check_bridge(dir: &Option<PathBuf>) {
    // A second full town. This is the writer's actual unposted round.
    let mut town = opening(false);
    let id = ActorId::from_raw(WRITER);
    assert!(
        !town
            .engine
            .world()
            .things
            .methods
            .iter()
            .any(|method| { method.fact == FactId::from_raw("alibi.packet_genuine") })
    );
    for office in [Office::Dayspring, Office::HighWick, Office::Waning] {
        let lead = &town
            .engine
            .round()
            .leads_of(&id, WorldTime::at_office(OPENING_DAY, office))[0];
        assert_eq!(lead.label, "The Tally Bridge");
        assert_eq!(lead.at, Work::Letter.pitch());
    }
    let from = town.position_of(WRITER);
    let mut steady = Sitting::default();
    town.step_until(2200, "the unposted writer at the bridge", none, |c, _| {
        if seated(c, Work::Letter).is_some() {
            steady.observe(c, dir, "bridge")
        } else {
            steady = Sitting::default();
            false
        }
    });
    assert!(town.position_of(WRITER).distance(from) > 100.);
    // A new assignment at the same hour outranks even a completely
    // settled pose. Exercise the normal edit queue on the unposted copy.
    let replacement = town
        .engine
        .world()
        .places
        .named("The Tallage")
        .unwrap()
        .clone();
    let leg = if clock(&town).office == Office::Waning {
        3
    } else {
        1
    };
    town.engine
        .world_mut()
        .characters
        .get_mut(&id)
        .unwrap()
        .state
        .round_edit = Some(RoundEdit {
        leg,
        place_id: replacement.id,
        also: vec![],
        leash_m: None,
    });
    town.step_until(20, "an edited work leg", none, |c, _| {
        c.engine.round().leads_of(&id, clock(c))[0].at == replacement.point
    });
    assert!(seated(&town, Work::Letter).is_none());
    town.step_until(60, "the writer leaves", none, |c, _| {
        c.position_of(WRITER).distance(Work::Letter.pitch()) > 1.
    });
}

on_level_ground![eight_real_walks_both_writer_posts_and_getting_up];
