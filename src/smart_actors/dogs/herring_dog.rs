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
        config.smart_actors.clock.start_office = "dayspring".into();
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
        let opened = world.current_time.unwrap();
        assert_eq!((opened.day, opened.office), (5, sim::Office::Dayspring));
        assert!((opened.fraction - 7.0 / 24.0).abs() < 1e-10);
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

    fn green(&self) -> &sim::Dog {
        self.engine
            .world()
            .unwrap()
            .dogs
            .iter()
            .find(|d| d.name == "Pip")
            .unwrap()
    }

    fn position(&self) -> Vec3 {
        self.engine.world().unwrap().characters["player"].position_m()
    }

    // The trade and the encounter are independent. Watch the live counter
    // from opening, including the seller's long inbound market walk.
    fn counter(&mut self, fish: &ItemMatcher) -> (ActorId, Vec3) {
        let mut nearest = f64::INFINITY;
        let mut listed = 0;
        let mut staffed = 0_usize;
        let mut stocked = 0_usize;
        for _ in 0..2250 {
            self.step(0.4);
            let world = self.engine.world().unwrap();
            for stall in self
                .engine
                .round()
                .unwrap()
                .stalls()
                .iter()
                .filter(|s| s.site == "Maren's Green")
            {
                let Some(id) = &stall.vendor else { continue };
                let vendor = &world.characters[id];
                if !world.is_present(id)
                    || !vendor
                        .state
                        .you_sell
                        .iter()
                        .any(|l| l.name == "herring" && l.price_sparks == 1)
                {
                    continue;
                }
                let d = vendor.position_m().distance(stall.pitch);
                let free = world.uncommitted_held_quantity(id, fish);
                listed += 1;
                nearest = nearest.min(d);
                staffed += usize::from(d <= sim::STALL_PITCH_REACH_M);
                stocked += usize::from(free > 0);
                if d <= sim::STALL_PITCH_REACH_M && free > 0 {
                    let pip = self.green();
                    println!(
                        "SILLHUND_97_COUNTER at={:.2}s seller={id} distance={d:.3}m stock={free} pip_to_counter={:.3}m pip_to_home={:.3}m leash={:.1}m",
                        self.now,
                        pip.position_m.distance(stall.pitch),
                        pip.position_m.distance(pip.base),
                        pip.leash_m
                    );
                    return (id.clone(), stall.pitch);
                }
            }
        }
        panic!(
            "no Green herring sale by {:.2}s, nearest listed vendor {nearest:.2} m, samples listed={listed} staffed={staffed} stocked={stocked}",
            self.now
        );
    }

    // After the transaction every step belongs to the player. Walk at
    // 8 m/s on the baked surface, facing Pip even while backing away.
    fn walk(&mut self, to: Vec3, facing: Option<f32>) {
        let from = self.position();
        let length = from.distance(to);
        assert!(
            self.engine
                .world()
                .unwrap()
                .nav
                .as_ref()
                .unwrap()
                .segment_walkable_exact(from, to),
            "blocked player walk from {from:?} to {to:?}"
        );
        let yaw = facing.unwrap_or_else(|| (from.x - to.x).atan2(from.z - to.z) as f32);
        for i in 1..=(length / 0.4).ceil() as usize {
            let t = (i as f64 * 0.4 / length).min(1.0);
            self.player_at(from.lerp(to, t), yaw);
            self.step(0.05);
        }
        assert!(self.position().distance(to) < 0.001);
    }

    fn leave_square(&mut self) {
        // Before the warehouse. The fish tables and the hall hide every other edge of his circle
        // from most of it.
        let pip = self.green();
        let to_the_warehouse = Vec3::new(-14.7, 0.0, -8.5).normalize();
        let outside = pip.base + to_the_warehouse * (pip.leash_m + 3.0);
        let nav = self.engine.world().unwrap().nav.as_ref().unwrap();
        let route = nav
            .local_route(self.position(), outside, sim::nav::LocalPathBudget::VISIT)
            .expect("paved way over the square");
        for step in route.points.into_iter().skip(1) {
            self.walk(step, None);
        }
    }

    // Come back from the edge on a clear line when Pip has just stopped
    // on his own. A drift can take the long road outside the home circle.
    fn wait_for_lane(&mut self) -> (Vec3, Vec3, f64) {
        let outside = self.position();
        let mut inside = 0;
        let mut clear = 0;
        let mut moving = false;
        while self.now < 1100.0 {
            let previous = (self.pip().position_m, self.pip().facing_yaw);
            self.step(0.4);
            let world = self.engine.world().unwrap();
            if world.current_time.unwrap().office != sim::Office::HighWick
                || self.pip().food.is_some()
            {
                moving = false;
                continue;
            }
            let pip = self.green();
            let here = pip.position_m;
            if previous != (here, pip.facing_yaw) || pip.speed != 0.0 {
                moving = true;
                continue;
            }
            if !moving {
                continue;
            }
            moving = false;
            let delta = here - pip.base;
            if delta.length() >= pip.leash_m {
                continue;
            }
            inside += 1;
            if !world
                .nav
                .as_ref()
                .unwrap()
                .segment_walkable_exact(here, outside)
            {
                continue;
            }
            clear += 1;
            let dir = (outside - here).normalize();
            let along = delta.dot(dir);
            let rim = (along * along + pip.leash_m.powi(2) - delta.length_squared()).sqrt() - along;
            if (14.0..=28.0).contains(&rim) {
                println!(
                    "SILLHUND_97_LANE at={:.2}s pip={here:?} rim={rim:.3}m inside_stops={inside} clear_stops={clear}",
                    self.now
                );
                return (here, dir, rim);
            }
        }
        panic!("no High Wick lane, {inside} stops inside the leash, {clear} clear");
    }

    fn wait_for_sit(&mut self, at: Vec3) {
        let stopped = self.now;
        let lag = self.pip().position_m.distance(at);
        assert!(lag > 3.15, "already at the new stop, gap {lag:.3} m");
        for _ in 0..40 {
            self.step(0.2);
            if self.pip().food == Some(FoodFocus::Sit) {
                assert!(self.now - stopped >= 0.35);
                assert_eq!(self.pip().speed, 0.0);
                let gap = self.pip().position_m.distance(at);
                assert!((gap - 3.0).abs() < 0.011);
                println!(
                    "SILLHUND_97_STOP at={stopped:.2}s initial_gap={lag:.3}m seated_after={:.2}s final_gap={gap:.3}m",
                    self.now - stopped
                );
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
                    ..Default::default()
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
    let player = ActorId::from_raw("player");
    let fish = ItemMatcher::new("herring");
    let (seller, pitch) = town.counter(&fish);
    town.player_at(pitch, 0.0);
    assert_eq!(town.pip().food, None);
    let world = town.engine.world_mut().unwrap();
    assert!(world.characters[&player].position_m().distance(pitch) < sim::STALL_ARRIVE_RADIUS_M);
    assert!(world.characters[&seller].position_m().distance(pitch) <= sim::STALL_PITCH_REACH_M);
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
    let bought = &sale.lines[0].destination_item_id;
    let sold_at = town.now;
    println!(
        "SILLHUND_97_RECEIPT item={bought} seller_sparks={purse}->{} herring={stock}->{}",
        world.wallet_sparks(&seller),
        stock - 1
    );

    town.leave_square();
    let (from, dir, rim) = town.wait_for_lane();
    let first = from + dir * FIRST_STOP_M;
    let yaw = dir.x.atan2(dir.z) as f32;
    let at_counter = first.distance(pitch) < sim::STALL_ARRIVE_RADIUS_M;
    println!(
        "SILLHUND_97_SALE={seller} pitch={pitch:?} first_stop_at_counter={at_counter} time={sold_at:.2}"
    );
    assert_eq!(town.pip().food, None);
    assert!(
        town.engine.world().unwrap().characters[&player]
            .holds()
            .contains(bought)
    );
    town.walk(first, Some(yaw));
    assert_eq!(town.pip().food, Some(FoodFocus::Notice));
    assert_eq!(town.pip().position_m, from);
    println!(
        "SILLHUND_97_NOTICE at={:.2}s item={bought} gap={:.3}m",
        town.now,
        town.pip().position_m.distance(town.position())
    );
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
        distance = stop;
        town.walk(from + dir * stop, Some(yaw));
        assert!(town.pip().position_m.distance(before) < 0.6);
        assert_eq!(town.pip().food, Some(FoodFocus::Follow));
        town.wait_for_sit(from + dir * stop);
    }
    assert!(
        town.engine.world().unwrap().characters[&player]
            .holds()
            .contains(bought)
    );
    assert!(
        ((town.position() + dir * 0.75).distance(town.green().base) - town.green().leash_m).abs()
            < 0.001
    );
    if output.is_some() {
        town.capture("rim");
    }
    let seated = town.pip().position_m;
    town.walk(from + dir * (rim + 1.5), Some(yaw));
    let planted = town.pip().position_m;
    // One 0.4 m player stride was still inside the circle.
    assert!(planted.distance(seated) < 0.02);
    town.step(0.4);
    assert_eq!(town.pip().food, Some(FoodFocus::WatchAtEdge));
    assert_eq!(town.pip().position_m, planted);
    let home = town.green().base;
    assert!(town.position().distance(home) > town.green().leash_m);
    assert!(planted.distance(home) <= town.green().leash_m);
    println!(
        "SILLHUND_97_WATCH at={:.2}s player_to_home={:.3}m pip_to_home={:.3}m leash={:.1}m",
        town.now,
        town.position().distance(home),
        planted.distance(home),
        town.green().leash_m
    );
    town.handle
        .try_send(BridgeCommand::PlayerEat {
            request_id: "last_herring".into(),
            item_id: item_id_from_sim(bought),
        })
        .unwrap();
    town.step(0.1);
    town.step(0.1);
    assert_eq!(
        town.engine.world().unwrap().held_quantity(&player, &fish),
        0
    );
    assert_eq!(town.pip().food, None);
    println!(
        "SILLHUND_97_EAT at={:.2}s item={bought} remaining=0 focus=None",
        town.now
    );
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
