//! #28. Compare the bread board's reduced round with the whole shipped town.
//! Keep the same clear start, movement slices, decision polls and deadlines.

use cathedral_backends::world_data::load_world_seed;
use cathedral_sim::{
    self as sim, ActorId, EventType, ItemMatcher, NavData, Office, PartyId, Round, World,
    WorldClock, WorldTime, round::tick,
};
use std::{fs, path::Path, sync::Arc};

const STALL: &str = "The Wickmarket bread stall";

// Count committed transfers, independently of the human-readable trace.
// Eating one's own loaf can reduce the pile without a customer or a payment.
#[derive(Debug, Default)]
struct Record {
    dinner: bool,
    delivered: u32,
    grain: u32,
    flour: u32,
    first_day: u32,
    next_morning: u32,
}

impl Record {
    fn observe_sales(&mut self, world: &mut World, time: WorldTime) {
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
                }
                _ => {}
            }
        }
    }
}

fn full_round(level: bool) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let seed = load_world_seed(&root.join("assets"), &root.join("lore")).unwrap();
    let data = root.join("assets/world");
    let streets = if level {
        NavData::from_parts(
            &fs::read_to_string(data.join("navigation.json")).unwrap(),
            &fs::read(data.join("navigation.bin")).unwrap(),
        )
    } else {
        NavData::terraced()
    };
    let nav = streets.and_then(|nav| nav.with_rooms(sim::rooms::ROOMS_JSON));
    let nav = Arc::new(nav.unwrap());
    // As in the board test there is no weather timeline or shelter diversion.
    let mut world = sim::build_world(&seed, Default::default());
    world.nav = Some(nav.clone());
    let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05);
    let mut round = Round::new();
    round.seed(&mut world, &nav, 0.0, &clock);
    let [player, merchant, miller, baker] =
        ["player", "p008s", "e7mil", "davqn"].map(ActorId::from_raw);
    let [grain, flour, bread] = ["grain", "flour", "loaf"].map(ItemMatcher::new);
    let stall = round.stalls().iter().find(|s| s.name == STALL).unwrap();
    let purse = world.wallet_sparks(&miller);
    let step = sim::MOVEMENT_TICK_SECONDS * sim::MAX_MOVEMENT_CATCHUP_SLICES as f64;
    assert_eq!((world.characters.len(), round.enrolled()), (520, 514));
    assert_eq!(stall.vendor.as_ref(), Some(&baker));
    assert_eq!(round.sources().len(), 9);
    for source in round.sources() {
        assert!(source.keeper.is_some(), "unattended {}", source.name);
    }
    for party in ["brede_wool_gate", "lantern_stone_gate"] {
        assert!(
            round.party_state(&PartyId::from_raw(party)).is_some(),
            "missing {party}"
        );
    }
    assert_eq!(world.held_quantity(&miller, &grain), 0);
    assert_eq!(world.held_quantity(&baker, &flour), 0);
    assert_eq!(world.held_quantity(&baker, &bread), 20);

    let home = world.places.home_of(&miller).map(|p| p.point);
    let mut hunger = world.characters[&miller].needs().hunger;
    let mut record = Record::default();
    let mut now = 0.0;
    record.observe_sales(&mut world, clock.at(now));
    let mut sacks = 0;
    let mut fresh = 0;
    let mut opening_purse = 0;
    // Report all four deadlines even if the mill fails on the first afternoon.
    let mut failures = Vec::new();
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
            let time = clock.at(now);
            let actor = &world.characters[&miller];
            // Only count an increase inside Bertran's own hearth radius.
            record.dinner |= time.office == Office::HighWick
                && home.is_some_and(|p| actor.position_m().distance(p) <= 5.0)
                && actor.needs().hunger > hunger;
            hunger = actor.needs().hunger;
            record.observe_sales(&mut world, time);
        }
        let stock = world.held_quantity(&baker, &bread);
        let held = world.held_quantity(&baker, &flour);
        let completed = |who: &ActorId| {
            world
                .completed_transforms()
                .any(|j| &j.receipt.producer == who)
        };
        let mut missing = Vec::new();
        let mut check = |ok: bool, what: &'static str| {
            if !ok {
                missing.push(what);
            }
        };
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
                check(
                    record.next_morning > 0 && stock < fresh,
                    "next morning sale",
                );
                check(
                    world.wallet_sparks(&baker) > opening_purse,
                    "next morning payment",
                );
            }
            _ => unreachable!(),
        }
        if !missing.is_empty() {
            failures.push(format!(
                "day {} {:02}:00 missing {} ({record:?}, bread {stock}, flour {held}, \
                 miller {} sparks, baker {} sparks)",
                2 + hour / 24,
                hour % 24,
                missing.join(", "),
                world.wallet_sparks(&miller),
                world.wallet_sparks(&baker)
            ));
        }
    }
    world.assert_invariants();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn full_city_bread_round() {
        super::full_round(false);
    }

    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn full_level_city_bread_round() {
        super::full_round(true);
    }
}
