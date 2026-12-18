//! Full-town acceptance and optional private inputs for the hidden drive.
//! Only the player travels by command. The seller, dog and stock all come
//! from the live Lowmarket.

use super::FoodFocus;
use crate::smart_actors::{
    bridge::{BridgeCommand, BridgeEvent, BridgeHandle, BridgeInbox},
    local_engine::{self, EngineGuard, LocalEngine, SaveSettings},
    model::{Position, item_id_from_sim},
};
use cathedral_sim as sim;
use sim::{ActorId, ItemMatcher, Vec3};
use std::path::{Path, PathBuf};

fn private_directory() -> Option<PathBuf> {
    let parent = PathBuf::from(std::env::var_os("CATHEDRAL_97_EVIDENCE_DIR")?);
    assert_eq!(parent.canonicalize().unwrap(), parent);
    assert!(parent.starts_with("/tmp") && parent != Path::new("/tmp"));
    let dir = parent.join(format!("sillhund-97-{}", std::process::id()));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).unwrap();
    Some(dir)
}

struct Market {
    engine: LocalEngine,
    handle: BridgeHandle,
    inbox: BridgeInbox,
    _guard: EngineGuard,
    now: f64,
    seq: u64,
    published: Option<sim::DogView>,
}

impl Market {
    fn open(dir: Option<&Path>) -> Self {
        let mut config: crate::config::AppConfig =
            ron::from_str(include_str!("../../../default_config.ron")).unwrap();
        config.smart_actors.fake_backend = true;
        config.smart_actors.tts_backend = "off".into();
        config.smart_actors.clock.start_day = 5;
        config.smart_actors.clock.start_office = "high_wick".into();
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
        let mut market = Self {
            engine,
            handle,
            inbox,
            _guard: guard,
            now: 0.0,
            seq: 0,
            published: None,
        };
        market.step(0.0);
        let round = market.engine.round().unwrap();
        let keepers: Vec<_> = round
            .sources()
            .iter()
            .map(|w| w.keeper.as_ref().unwrap().as_str())
            .collect();
        assert_eq!(
            keepers,
            [
                "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
            ]
        );
        let world = market.engine.world().unwrap();
        assert!(!world.inquiries.is_empty());
        assert_eq!(
            world.current_time.unwrap(),
            sim::WorldTime::at_office(5, sim::Office::HighWick)
        );
        market
    }

    fn step(&mut self, seconds: f64) {
        self.now += seconds;
        self.engine.pump(self.now);
        while let Some(event) = self.inbox.try_recv() {
            match event {
                BridgeEvent::Disconnected(reason) | BridgeEvent::Saved(Err(reason)) => {
                    panic!("{reason}")
                }
                BridgeEvent::Message(message) => match *message {
                    sim::EngineMessage::Dogs { dogs } => {
                        assert_eq!(dogs.len(), 10);
                        self.published = dogs.into_iter().find(|d| d.name == "Pip");
                    }
                    sim::EngineMessage::Speech { event_id, .. } => self
                        .handle
                        .try_send(BridgeCommand::SpeechPresented {
                            speech_event_id: event_id.0,
                        })
                        .unwrap(),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn pip(&self) -> &sim::DogView {
        self.published.as_ref().unwrap()
    }

    fn player_at(&mut self, at: Vec3, yaw: f32) {
        self.seq += 1;
        self.handle
            .try_send(BridgeCommand::SpatialUpdate {
                position_m: Position::new(at.x as f32, at.y as f32, at.z as f32).unwrap(),
                spatial_seq: self.seq,
                facing_yaw: yaw,
            })
            .unwrap();
        self.step(0.0);
    }

    // Wait for a keeper in trading range with real, uncommitted fish.
    // Pick a clear sight line from Pip's actual position through the rim
    // for the two stops. No simulated foot or counter is moved to set it up.
    fn opportunity(&self) -> Option<(ActorId, Vec3, Vec3, f64)> {
        let world = self.engine.world()?;
        let nav = world.nav.as_deref()?;
        let (seller, pitch) = self
            .engine
            .round()?
            .stalls()
            .iter()
            .filter(|s| s.site == "Maren's Green")
            .find_map(|s| {
                let id = s.vendor.as_ref()?;
                let vendor = &world.characters[id];
                (world.is_present(id)
                    && vendor.position_m().distance(s.pitch) <= sim::STALL_PITCH_REACH_M
                    && vendor
                        .state
                        .you_sell
                        .iter()
                        .any(|line| line.name == "herring" && line.price_sparks == 1)
                    && world.uncommitted_held_quantity(id, &ItemMatcher::new("herring")) > 0)
                    .then(|| (id.clone(), s.pitch))
            })?;
        let pip = world.dogs.iter().find(|d| d.name == "Pip")?;
        let delta = pip.position_m - pip.base;
        let inside = pip.leash_m.powi(2) - delta.length_squared();
        if inside < 0.0 {
            return None;
        }
        // Prefer a first stop within buying distance of the counter.
        let board = pitch - pip.position_m;
        (0..32).find_map(|n| {
            let a = board.x.atan2(board.z) + std::f64::consts::TAU * f64::from(n) / 32.0;
            let dir = Vec3::new(a.sin(), 0.0, a.cos());
            let along = delta.dot(dir);
            let rim = (along * along + inside).sqrt() - along;
            (rim >= 14.0
                && nav.segment_walkable_exact(pip.position_m, pip.position_m + dir * (rim + 3.0)))
            .then(|| (seller.clone(), pitch, dir, rim))
        })
    }

    fn wait_for_sit(&mut self, at: Vec3) {
        for _ in 0..40 {
            self.step(0.2);
            if self.pip().food == Some(FoodFocus::Sit) {
                assert_eq!(self.pip().speed, 0.0);
                assert!((self.pip().position_m.distance(at) - 3.0).abs() < 0.011);
                return;
            }
        }
        panic!("no late arrival at {at:?}, got {:?}", self.pip());
    }

    fn capture(&mut self, slot: &str) {
        self.handle
            .try_send(BridgeCommand::Save {
                slot: slot.into(),
                host: cathedral_backends::save::HostSave {
                    pitch: -0.40,
                    flying: false,
                },
            })
            .unwrap();
        self.step(0.0);
    }
}

#[test]
fn a_real_sale_two_stops_and_the_last_herring_in_the_shipped_town() {
    const FIRST_STOP_M: f64 = 5.25;
    let output = private_directory();
    let mut town = Market::open(output.as_deref());
    let (seller, pitch, dir, rim) = (0..900)
        .find_map(|_| {
            town.step(0.4);
            town.opportunity()
        })
        .expect("a staffed Green fish counter and an open stretch of the square");
    let player = ActorId::from_raw("player");
    let fish = ItemMatcher::new("herring");
    let yaw = dir.x.atan2(dir.z) as f32;
    let from = town.pip().position_m;
    let first = from + dir * FIRST_STOP_M;
    let at_counter = first.distance(pitch) < sim::STALL_ARRIVE_RADIUS_M - 0.01;
    town.player_at(if at_counter { first } else { pitch }, yaw);
    assert_eq!(town.pip().food, None);
    let world = town.engine.world_mut().unwrap();
    assert!(world.characters[&player].position_m().distance(pitch) < sim::STALL_ARRIVE_RADIUS_M);
    assert_eq!(world.held_quantity(&player, &fish), 0);
    // The visitor starts without a purse. Fund just the one catalog sale.
    world
        .settle_wallet_exact(&player, 1, "herring-fare")
        .unwrap();
    let stock = world.held_quantity(&seller, &fish);
    let purse = world.wallet_sparks(&seller);
    let sale = world
        .market_sale(
            &player,
            &seller,
            &[sim::MarketRequestLine {
                matcher: fish.clone(),
                quantity: 1,
            }],
            1,
            "herring-stall",
        )
        .unwrap();
    assert_eq!(sale.total_sparks, 1);
    assert_eq!(world.wallet_sparks(&player), 0);
    assert_eq!(world.wallet_sparks(&seller), purse + 1);
    assert_eq!(world.held_quantity(&seller, &fish), stock - 1);
    assert_eq!(world.held_quantity(&player, &fish), 1);
    println!(
        "SILLHUND_97_SALE={seller} pitch={pitch:?} first_stop_at_counter={at_counter} time={:.2}",
        town.now
    );

    if !at_counter {
        town.player_at(first, yaw);
    }
    town.step(0.15);
    assert_eq!(town.pip().food, Some(FoodFocus::Notice));
    assert_eq!(town.pip().position_m, from);
    town.wait_for_sit(first);
    if output.is_some() {
        town.capture("carried");
    }

    let mut distance = FIRST_STOP_M;
    while distance < rim - 0.75 {
        // Leave at least a full step for the last leg, outside the
        // planted head-tracking tolerance.
        let stop = if rim - 0.75 - distance < 5.5 {
            rim - 0.75
        } else {
            distance + 5.0
        };
        let before = town.pip().position_m;
        while distance < stop {
            distance = (distance + 0.4).min(stop);
            town.player_at(from + dir * distance, yaw);
            town.step(0.05);
        }
        assert!(town.pip().position_m.distance(before) < 0.6);
        town.wait_for_sit(from + dir * stop);
    }
    if output.is_some() {
        town.capture("rim");
    }
    let planted = town.pip().position_m;
    town.player_at(from + dir * (rim + 1.5), yaw);
    town.step(0.4);
    assert_eq!(town.pip().food, Some(FoodFocus::WatchAtEdge));
    assert_eq!(town.pip().position_m, planted);
    town.handle
        .try_send(BridgeCommand::PlayerEat {
            request_id: "last_herring".into(),
            item_id: item_id_from_sim(&sale.lines[0].destination_item_id),
        })
        .unwrap();
    town.step(0.1);
    town.step(0.1);
    assert_eq!(
        town.engine.world().unwrap().held_quantity(&player, &fish),
        0
    );
    assert_eq!(town.pip().food, None);
    drop(town); // Join the private writer before advertising its output.
    if let Some(dir) = output {
        for slot in ["carried", "rim"] {
            let save = cathedral_backends::save::read_slot(&dir, slot).unwrap();
            let label = save.checkpoint.label;
            assert_eq!((label.day, label.office), (5, sim::Office::HighWick));
        }
        println!("SILLHUND_97_FIXTURES={}", dir.display());
    }
}
