//! #28. Compare the bread board's reduced round with the whole shipped town.
//! Keep the same clear start, movement slices, decision polls and deadlines.

use cathedral_backends::world_data::load_world_seed;
use cathedral_sim::{
    self as sim, ActorId, EventType, ItemMatcher, NavData, Office, PartyId, Round, World,
    WorldClock, WorldTime, round::tick,
};
use std::{fs, path::Path, sync::Arc};

const STALL: &str = "The Wickmarket bread stall";

fn stamp(time: WorldTime, now: f64) -> String {
    // Absorb the clock's floating-point error at the exact office boundaries.
    let s = ((time.fraction * 86_400.0 + 1e-6) as u32).min(86_399);
    format!(
        "#28 d{} {:02}:{:02}:{:02} t={now:.1}",
        time.day,
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

// Count committed transfers, independently of the human-readable trace.
// Eating one's own loaf can reduce the pile without a customer or a payment.
#[derive(Default)]
struct Record {
    dinner: bool,
    delivered: u32,
    grain: u32,
    flour: u32,
    first_day: u32,
    next_morning: u32,
}

impl Record {
    fn observe_sales(&mut self, world: &mut World, time: WorldTime, stamp: &str) {
        for event in world.drain_events() {
            if event.event_type != EventType::WorldEvent || event.kind != "sale" {
                continue;
            }
            let seller = event.actor_id.unwrap();
            let buyer = event.target_id.unwrap();
            match (seller.as_str(), buyer.as_str()) {
                ("rbrde" | "rlant", "p008s") => self.delivered += event.quantity,
                ("p008s", "e7mil") => self.grain += event.quantity,
                ("e7mil", "davqn") => self.flour += event.quantity,
                ("davqn", _) => {
                    if time.day == 2 {
                        self.first_day += event.quantity;
                    } else if time.day == 3 && time.office == Office::Dayspring {
                        self.next_morning += event.quantity;
                    }
                    eprintln!(
                        "{stamp} bread customer {buyer} {}",
                        world.characters[&buyer].name()
                    );
                }
                _ => {}
            }
        }
    }
}

fn full_round() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let seed = load_world_seed(&root.join("assets"), &root.join("lore")).unwrap();
    let data = root.join("assets/world");
    let nav = Arc::new(
        NavData::from_parts(
            &fs::read_to_string(data.join("navigation.json")).unwrap(),
            &fs::read(data.join("navigation.bin")).unwrap(),
        )
        .and_then(|nav| nav.with_rooms(sim::rooms::ROOMS_JSON))
        .unwrap(),
    );
    // As in the board test there is no weather timeline or shelter diversion.
    let mut world = sim::build_world(&seed, Default::default());
    world.nav = Some(nav.clone());
    let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05);
    let mut round = Round::new();
    for message in round.seed(&mut world, &nav, 0.0, &clock) {
        eprintln!("#28 seed {message}");
    }
    let [player, merchant, miller, baker, ansel, idonea] =
        ["player", "p008s", "e7mil", "davqn", "danqn", "p0013"].map(ActorId::from_raw);
    let [grain, flour, bread] = ["grain", "flour", "loaf"].map(ItemMatcher::new);
    let gate = nav.node_point(nav.place("The Wool Gate").unwrap().node);
    let stall = round.stalls().iter().find(|s| s.name == STALL).unwrap();
    let pitch = stall.pitch;
    let purse = world.wallet_sparks(&miller);
    let step = sim::MOVEMENT_TICK_SECONDS * sim::MAX_MOVEMENT_CATCHUP_SLICES as f64;
    eprintln!(
        "#28 actors {} enrolled {} seconds/day {} scale {} step {step} weather {:?}",
        world.characters.len(),
        round.enrolled(),
        clock.seconds_per_day(),
        clock.scale(),
        world.current_weather
    );
    assert_eq!((world.characters.len(), round.enrolled()), (520, 514));
    assert_eq!(stall.vendor.as_ref(), Some(&baker));
    assert_eq!(round.sources().len(), 9);
    for source in round.sources() {
        eprintln!("#28 {} keeper {:?}", source.name, source.keeper);
        assert!(source.keeper.is_some(), "unattended {}", source.name);
    }
    for party in ["brede_wool_gate", "lantern_stone_gate"] {
        let state = round.party_state(&PartyId::from_raw(party)).unwrap();
        eprintln!("#28 {party} {state:?}");
    }
    for stall in round.stalls() {
        eprintln!("#28 {} vendor {:?}", stall.name, stall.vendor);
    }
    assert_eq!(world.held_quantity(&miller, &grain), 0);
    assert_eq!(world.held_quantity(&baker, &flour), 0);
    assert_eq!(world.held_quantity(&baker, &bread), 20);

    let mut previous = [None; 4];
    let mut hunger = [0.0; 4];
    let mut last_queue = Vec::<ActorId>::new();
    let mut observe = |world: &mut World, round: &mut Round, now: f64, record: &mut Record| {
        let time = clock.at(now);
        let at = stamp(time, now);
        let stock = world.held_quantity(&baker, &bread);
        for line in round.drain_food_log() {
            if line.starts_with("transform_")
                || line.starts_with("road_")
                || line.starts_with("cart_load")
                || ["e7mil", "davqn", "p008s"]
                    .iter()
                    .any(|id| line.contains(*id))
            {
                eprintln!("{at} {line}");
            }
        }
        record.observe_sales(world, time, &at);
        let queue = round.stall_queue(STALL).unwrap();
        if queue != last_queue.as_slice() {
            eprintln!("{at} board {stock} queue {queue:?}");
            last_queue = queue.to_vec();
        }
        for (i, who) in [&miller, &baker, &ansel, &idonea].into_iter().enumerate() {
            let actor = &world.characters[who];
            let pos = actor.position_m();
            let home = world.places.home_of(who).map(|p| pos.distance(p.point));
            let inside = home.is_some_and(|m| m <= 5.0);
            let end = actor
                .state
                .movement
                .as_ref()
                .and_then(|m| m.path.last())
                .copied();
            let rising = now > 0.0 && actor.needs().hunger > hunger[i];
            hunger[i] = actor.needs().hunger;
            let job = world.active_transform_job(who);
            let errand = round.errand_debug(who);
            let mill = pos.distance(gate);
            let board = pos.distance(pitch);
            if who == &miller && time.office == Office::HighWick && inside && rising {
                record.dinner = true;
            }
            let event = (
                time.office,
                errand.as_ref().map(|e| (e.phase, e.walk_target)),
                end,
                inside,
                mill <= 6.0,
                board <= sim::STALL_SEEK_RADIUS_M,
                queue.contains(who),
                rising,
                job.map(|j| (j.start_slot, j.progress_work_minutes as u32 / 5)),
                (who == &baker).then_some(stock),
                (who == &miller).then_some((time.fraction * 96.0) as u32),
            );
            if previous[i] != Some(event) {
                previous[i] = Some(event);
                eprintln!(
                    "{at} {who} {:?} at {pos:.2?} speed {:.2} walking {} end {end:.2?} \
                     errand {errand:.2?} home {home:.2?} gate {mill:.2} pitch {board:.2} \
                     hunger {:.2} rising {rising} thirst {:.2} sparks {} grain {} flour {} \
                     loaf {} board {stock} queue {queue:?} work {:?}",
                    time.office,
                    actor.speed(),
                    actor.is_walking(),
                    hunger[i],
                    actor.needs().thirst,
                    world.wallet_sparks(who),
                    world.held_quantity(who, &grain),
                    world.held_quantity(who, &flour),
                    world.held_quantity(who, &bread),
                    job.map(|j| (&j.spec_id, j.progress_work_minutes)),
                );
            }
        }
    };

    let mut record = Record::default();
    let mut now = 0.0;
    observe(&mut world, &mut round, now, &mut record);
    let mut sacks = 0;
    let mut fresh = 0;
    let mut opening_purse = 0;
    // Report all four deadlines even if the mill fails on the first afternoon.
    let mut failures = Vec::new();
    let mut check = |ok: bool, what: &'static str| {
        if !ok {
            failures.push(what);
        }
    };
    for hour in [12_u32, 18, 24 + 7, 24 + 11] {
        let until = f64::from(hour - 7) * clock.seconds_per_day() / 24.0;
        while now < until {
            for _ in 0..sim::MAX_MOVEMENT_CATCHUP_SLICES {
                world.step_movement(sim::MOVEMENT_TICK_SECONDS, &nav, None);
            }
            now += step;
            tick(
                &mut round,
                &mut world,
                &nav,
                &clock,
                now,
                &player,
                &Default::default(),
            );
            observe(&mut world, &mut round, now, &mut record);
        }
        let stock = world.held_quantity(&baker, &bread);
        let held = world.held_quantity(&baker, &flour);
        let completed = |who: &ActorId| {
            world
                .completed_transforms()
                .any(|j| &j.receipt.producer == who)
        };
        eprintln!(
            "{} checkpoint delivery {} grain bought {} dinner {} milled {} flour bought {} \
             flour held {held} baked {} board {stock} sold {} + {} miller {} baker {}",
            stamp(clock.at(now), now),
            record.delivered,
            record.grain,
            record.dinner,
            completed(&miller),
            record.flour,
            completed(&baker),
            record.first_day,
            record.next_morning,
            world.wallet_sparks(&miller),
            world.wallet_sparks(&baker)
        );
        match hour {
            12 => {
                check(
                    record.delivered == 4 && world.held_quantity(&merchant, &grain) == 7,
                    "delivery",
                );
                check(
                    record.grain == 3 && world.held_quantity(&miller, &grain) == 3,
                    "grain purchase",
                );
                check(world.wallet_sparks(&miller) == purse - 9, "grain payment");
                check(stock <= 15 && record.first_day > 0, "morning bread sales");
            }
            18 => {
                sacks = held;
                check(stock == 0, "empty board");
                check(record.dinner, "High Wick meal at home");
                check(completed(&miller), "milling before Lamplight");
                check(sacks > 0 && record.flour == sacks, "flour purchase");
                check(
                    world.wallet_sparks(&miller) == purse - 9 + 5 * sacks,
                    "flour payment",
                );
            }
            31 => {
                fresh = stock;
                opening_purse = world.wallet_sparks(&baker);
                check(completed(&baker) && held < sacks, "overnight baking");
                let listed = round
                    .stalls()
                    .iter()
                    .any(|s| s.name == STALL && s.vendor.as_ref() == Some(&baker));
                check(fresh > 0 && listed, "fresh bread at Dayspring");
            }
            35 => {
                check(record.next_morning > 0 && stock < fresh, "next morning sale");
                check(
                    world.wallet_sparks(&baker) > opening_purse,
                    "next morning payment",
                );
            }
            _ => unreachable!(),
        }
    }
    world.assert_invariants();
    assert!(failures.is_empty(), "bread supply failed at {failures:?}");
}

mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn full_city_bread_round() {
        super::full_round();
    }
}
