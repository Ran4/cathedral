//! #34. Follow both walks from the opening Highmarket. No post, route,
//! gauge, weather, position or clock changes after the town opens.
use super::*;
use cathedral_sim::{
    HEARTH_REFILL_PER_GAME_SECOND, HUNGER_DECAY_PER_GAME_SECOND, HUNGER_FAMISHED, HUNGER_HUNGRY,
    HUNGER_MAX, WALK_SPEED_MPS, WALK_Y,
    round::pie_basket::{ASHE, Basket, COVER_M, Corner, IDONEA, Stage},
};

fn opening() -> EngineConfig {
    let mut setup = config_with_case(Office::Dayspring);
    setup.clock = WorldClock::new(3600., Office::Dayspring, OPENING_DAY, 0.05);
    setup.weather.seed = 7553;
    setup
}

fn basket(city: &City) -> Option<Basket> {
    city.engine.round().pie_basket(city.engine.world())
}

fn gap(city: &City) -> f64 {
    city.position_of(IDONEA).distance(city.position_of(ASHE))
}

// An opt-in pair of real instants for the hidden camera. This never even
// resolves the host's default saves directory.
fn private_dir() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_34_EVIDENCE_DIR")?);
    assert!(parent.starts_with("/tmp") && parent != PathBuf::from("/tmp"));
    assert_eq!(parent.canonicalize().unwrap(), parent);
    let dir = parent.join(format!("pies-34-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir).unwrap();
    println!("PIES_34_FIXTURES={}", dir.display());
    Some(dir)
}

fn record(dir: &Option<PathBuf>, slot: &str, city: &City) {
    if let Some(dir) = dir {
        let game = SaveGame {
            checkpoint: city.engine.checkpoint(city.now),
            host: HostSave::default(),
        };
        save::write_slot(dir, slot, &game).unwrap();
        println!("#34 {slot} {:.2}s, {:.2} m apart", city.now, gap(city));
    }
}

fn street(city: &City) {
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
    assert!(
        round
            .stalls()
            .iter()
            .all(|s| s.vendor.as_ref().is_none_or(|v| v.as_str() != IDONEA))
    );
    for (name, who) in [
        ("The Coswald's Yard stall", "p0014"),
        ("The Wickmarket bread stall", "davqn"),
    ] {
        let stall = round.stalls().iter().find(|s| s.name == name).unwrap();
        assert_eq!(stall.vendor.as_ref().map(ActorId::as_str), Some(who));
    }
    let id = ActorId::from_raw(IDONEA);
    for office in [Office::Dayspring, Office::Waning] {
        for day in [0, 7] {
            let lead = &round.leads_of(&id, WorldTime::at_office(day, office))[0];
            assert_eq!(lead.label, "The Lanthorn");
        }
        for day in [1, 2, 5] {
            let lead = &round.leads_of(&id, WorldTime::at_office(day, office))[0];
            assert_eq!(lead.label, "The Wickmarket");
            let corner = if office == Office::Dayspring {
                Corner::NorthRow
            } else {
                Corner::Stall
            };
            assert_eq!(lead.at, corner.at());
        }
    }
    for (office, label) in [
        (Office::Dayspring, "The Wickmarket"),
        (Office::HighWick, "The Gradine"),
        (Office::Waning, "The Wickmarket"),
    ] {
        let time = WorldTime::at_office(OPENING_DAY, office);
        assert_eq!(
            round.leads_of(&ActorId::from_raw(ASHE), time)[0].label,
            label
        );
    }
    assert_eq!(
        round.leads_of(&id, WorldTime::at_office(OPENING_DAY, Office::Lamplight))[0].label,
        "their home"
    );
}

fn trace(city: &City) {
    let s = (clock(city).fraction * 86400.) as u32;
    let [a, b] = [IDONEA, ASHE].map(|id| city.position_of(id));
    println!(
        "#34 {:02}:{:02}:{:02} {:?} Idonea ({:.2},{:.2}) Ashe ({:.2},{:.2}) {:.2} m",
        s / 3600,
        s / 60 % 60,
        s % 60,
        basket(city),
        a.x,
        a.z,
        b.x,
        b.z,
        a.distance(b)
    );
}

/// From an open pitch through the last step, glance and fresh display.
/// Measure the threshold on the poll where the cloth first moves.
fn encounter(city: &mut City, from: Corner, to: Corner, dir: &Option<PathBuf>) {
    let office = clock(city).office;
    let morning = office == Office::Dayspring;
    let mut sales = 0.;
    let mut approach = None;
    let mut walked = [0.; 2];
    let mut previous = gap(city);
    let mut cover = None;
    let mut walking = None;
    let mut look = None;
    let mut turned = false;
    let mut restored: Option<City> = None;
    let mut last = None;
    let mut closed_hands = None;
    while clock(city).office == office {
        let [before, guard] = [IDONEA, ASHE].map(|id| city.position_of(id));
        let messages = city.step(vec![]);
        let now = city.now;
        let display = basket(city);
        if last != display {
            trace(city);
            last = display;
        }
        let world = city.engine.world();
        let seller = &world.characters[IDONEA];
        let here = seller.position_m();
        let there = world.characters[ASHE].position_m();
        for (total, stride) in walked
            .iter_mut()
            .zip([before.distance(here), guard.distance(there)])
        {
            // Allow the ordinary on-stage sideways separation near the
            // player. A jump to a new route or a gate is never a stride.
            assert!(stride < 1.35, "jumped {stride} m at {now}");
            *total += stride;
        }
        let d = gap(city);
        if let Some(copy) = &mut restored {
            copy.step(vec![]);
            assert_eq!(basket(copy), display);
            for id in [ASHE, IDONEA] {
                assert!(copy.position_of(id).distance(city.position_of(id)) < 1e-6);
            }
        }
        if let Some(held) = &closed_hands {
            assert_eq!(seller.holds(), held);
        }
        if let Some(Basket { corner, stage }) = display {
            assert!(seller.state.you_sell.is_empty());
            assert!(
                seller
                    .holds()
                    .iter()
                    .all(|item| world.items[item].kind.as_str() == "spark")
            );
            match stage {
                Stage::Selling if look.is_none() => {
                    sales += city.step_seconds;
                    assert_eq!(corner, from);
                    assert!(!seller.is_walking() && d > COVER_M);
                    if morning && approach.is_none() && d <= 41. && d < previous {
                        assert!(d > 39.);
                        record(dir, "market34", city);
                        approach = Some(now);
                    }
                }
                Stage::Covering if cover.is_none() => {
                    assert_eq!(corner, from);
                    assert!(
                        sales > 0. && previous > COVER_M && d <= COVER_M,
                        "previous={previous}, now={d}"
                    );
                    assert!(previous - d <= city.step_seconds * WALK_SPEED_MPS + 1e-5);
                    assert!(world.characters[ASHE].speed() > 0. && here == before);
                    assert!(here.distance(from.at()) < 0.13);
                    println!(
                        "#34 {office:?} sold for {sales:.1}s before Ashe, walked {:.1} m and {:.1} m",
                        walked[0], walked[1]
                    );
                    if morning {
                        assert!(walked[0] > 140. && walked[1] > 650.);
                    } else {
                        assert!(walked[1] > 70.);
                    }
                    closed_hands = Some(seller.holds().to_vec());
                    cover = Some(now);
                }
                Stage::Covering => assert!(!seller.is_walking()),
                Stage::Walking => {
                    assert_eq!(corner, to);
                    let route = seller.state.movement.as_ref().unwrap();
                    assert!(route.exact_local && route.path.last() == Some(&to.at()));
                    assert!(assets().nav.segment_walkable_exact(before, here));
                    if walking.is_none() {
                        assert!(now - cover.unwrap() >= 1.);
                        walking = Some(now);
                        if morning {
                            let lead =
                                cover.unwrap() - approach.expect("open pitch before Ashe arrives");
                            if let Some(dir) = dir {
                                std::fs::write(dir.join("lead"), format!("{lead:.2}\n")).unwrap();
                            }
                            record(dir, "walk34", city);
                        }
                    } else if morning && restored.is_none() && here.distance(from.at()) > 2. {
                        let mut copy = City::restore_under(
                            serde_json::from_slice(&city.capture()).unwrap(),
                            city.spatial_seq,
                            opening(),
                        )
                        .unwrap();
                        assert_eq!(basket(&copy), display);
                        copy.step_seconds = city.step_seconds;
                        restored = Some(copy);
                    }
                }
                Stage::LookingBack => {
                    assert_eq!(corner, to);
                    assert!(!seller.is_walking() && here.distance(to.at()) < 0.13);
                    let since = *look.get_or_insert(now);
                    assert!(
                        since - walking.unwrap() >= from.at().distance(to.at()) / WALK_SPEED_MPS
                    );
                    let (sin, cos) = seller.facing_yaw().sin_cos();
                    let bearing = (there - here).normalize();
                    let facing = bearing.dot(Vec3::new(-sin, 0., -cos));
                    turned |= facing > 0.98 && messages.iter().any(|message| matches!(message,
                        EngineMessage::Movement { moved } if moved.iter().any(|m| m.actor_id.as_str()==IDONEA && m.speed == 0.)));
                }
                Stage::Selling => {
                    assert_eq!(corner, to);
                    assert!(turned && now - look.unwrap() >= 2.5 && d >= 26.);
                    assert!(!morning || restored.is_some());
                    return;
                }
            }
        } else {
            assert!(cover.is_none(), "lost the basket during the crossing");
        }
        previous = d;
    }
    trace(city);
    panic!(
        "{office:?}: no complete encounter, sales={sales}, cover={cover:?}, walk={walking:?}, look={look:?}"
    );
}

// A single open frame between two dodges is not a livelihood. Count only
// time actually standing with the pies on display after each encounter.
fn sell_until_bell(city: &mut City) {
    let office = clock(city).office;
    let (mut total, mut run, mut longest) = (0., 0., 0_f64);
    while clock(city).office == office {
        if basket(city).is_some_and(|b| b.stage == Stage::Selling) {
            assert!(!city.engine.world().characters[IDONEA].is_walking());
            assert!(gap(city) > COVER_M);
            total += city.step_seconds;
            run += city.step_seconds;
            longest = longest.max(run);
        } else {
            run = 0.;
        }
        city.step(vec![]);
    }
    println!("#34 {office:?} after Ashe: sold {total:.1}s, longest uninterrupted {longest:.1}s");
    // At 3,600 seconds per day these are one game hour and 24 minutes.
    assert!(total >= 150. && longest >= 60.);
}

fn dinner_and_return(city: &mut City, home: Vec3) {
    assert_eq!(clock(city).office, Office::HighWick);
    let id = ActorId::from_raw(IDONEA);
    let nav = &assets().nav;
    let gradine = nav.node_point(nav.place("The Gradine").unwrap().node);
    let market = nav.node_point(nav.place("The Wickmarket").unwrap().node);
    let mut at_gradine = false;
    let mut heading_home = false;
    let mut full = false;
    let mut back = false;
    let mut minutes = 0.;
    let mut hunger = city.engine.world().characters[IDONEA].needs().hunger;
    let water = city.engine.world().characters[IDONEA].needs().thirst;
    while clock(city).office == Office::HighWick {
        let before = clock(city).game_days();
        city.step(vec![]);
        let tick = (clock(city).game_days() - before) * 86400.;
        if clock(city).office == Office::HighWick {
            assert!(basket(city).is_none());
            at_gradine |= city.position_of(ASHE).distance(gradine) < 16.;
        }
        let seller = &city.engine.world().characters[IDONEA];
        let at = seller.position_m();
        let duty = city.engine.round().errand_debug(&id).unwrap();
        assert!(duty.well.is_none() && seller.needs().thirst == water);
        if duty.walk_target == Some(home) && !heading_home {
            trace(city);
            println!("#34 dinner walk, hunger {hunger:.2}");
            assert!((HUNGER_FAMISHED..HUNGER_HUNGRY).contains(&hunger));
            heading_home = true;
        }
        if at.distance(home) <= 5. && !full {
            assert!(heading_home);
            let net = HEARTH_REFILL_PER_GAME_SECOND - HUNGER_DECAY_PER_GAME_SECOND;
            let expected = (hunger + net * tick).min(HUNGER_MAX);
            assert!((seller.needs().hunger - expected).abs() < 1e-5);
            minutes += tick / 60.;
            if seller.needs().hunger == HUNGER_MAX {
                trace(city);
                println!("#34 full meal after {minutes:.2} game minutes at home");
                full = true;
            }
        }
        hunger = seller.needs().hunger;
        if full && !back && at.distance(market) <= 16. {
            trace(city);
            println!("#34 back at work before the Waning, hunger {hunger:.2}");
            back = true;
        }
    }
    assert!(at_gradine && back && minutes > 10.);
    assert_eq!(clock(city).office, Office::Waning);
}

#[test]
fn both_approaches_and_the_walk_home_from_the_shipped_highmarket() {
    let mut city = City::build(opening(), &assets().seed, Vec3::new(0., WALK_Y, 95.));
    city.step(vec![]);
    city.step_seconds = WALK_STEP;
    street(&city);
    let dir = private_dir();
    for id in [IDONEA, ASHE] {
        let start = assets()
            .seed
            .character(&ActorId::from_raw(id))
            .unwrap()
            .position_m;
        assert!(city.position_of(id).distance(start) < 20.);
    }
    assert!(gap(&city) > 650. && basket(&city).is_none());
    trace(&city);
    encounter(&mut city, Corner::NorthRow, Corner::Mouth, &dir);
    sell_until_bell(&mut city);
    let home = city
        .engine
        .world()
        .places
        .home_of(&ActorId::from_raw(IDONEA))
        .unwrap()
        .point;
    dinner_and_return(&mut city, home);
    trace(&city);
    encounter(&mut city, Corner::Stall, Corner::NorthRow, &None);
    sell_until_bell(&mut city);
    city.step_until(2000, "Idonea walks home", none, |city, _| {
        if clock(city).office != Office::Lamplight {
            return false;
        }
        assert!(basket(city).is_none());
        city.position_of(IDONEA).distance(home) < 5.
    });
    trace(&city);
}
