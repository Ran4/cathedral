use super::*;
use crate::smart_actors::model::{WorldSnapshot, item_id_from_sim};
use cathedral_sim as sim;
use sim::{ItemMatcher, WorldClock, round::tick};
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

const PITCH: sim::Vec3 = sim::Vec3::new(-13.875, sim::WALK_Y, 249.875);

fn nav() -> Arc<sim::NavData> {
    static NAV: OnceLock<Arc<sim::NavData>> = OnceLock::new();
    NAV.get_or_init(|| {
        Arc::new(
            sim::NavData::from_parts(
                include_str!("../../../assets/world/navigation.json"),
                include_bytes!("../../../assets/world/navigation.bin"),
            )
            .unwrap()
            .with_rooms(sim::rooms::ROOMS_JSON)
            .unwrap(),
        )
    })
    .clone()
}

// Keep the real baker, her father, the miller and one worker. Nobody else
// can buy, keep a competing stall or take the worker off to mind a well.
fn seed() -> sim::WorldSeed {
    seed_with(&[AVERIL, "danqn", "e7mil", "b0nll", "player"])
}

fn seed_with(actors: &[&str]) -> sim::WorldSeed {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    seed.characters.retain(|c| actors.contains(&c.id.as_str()));
    seed.items
        .retain(|item| seed.characters.iter().any(|c| c.holds.contains(&item.id)));
    seed
}

fn id(name: &str) -> sim::ActorId {
    sim::ActorId::from_raw(name)
}

fn market(office: Office) -> (sim::World, Round, WorldClock) {
    let mut world = sim::build_world(&seed(), default());
    let mut round = Round::new();
    let nav = nav();
    world.nav = Some(nav.clone());
    let clock = WorldClock::new(1440.0, office, 3, 0.05);
    round.seed(&mut world, &nav, 0.0, &clock);
    (world, round, clock)
}

fn loaf_id(world: &sim::World) -> sim::ItemId {
    world.characters[&id(AVERIL)]
        .holds()
        .iter()
        .find(|item| world.items[*item].kind.as_str() == "loaf")
        .unwrap()
        .clone()
}

fn mirror(world: &sim::World) -> WorldMirror {
    let mut mirror = WorldMirror::default();
    mirror
        .replace_snapshot(WorldSnapshot::from(&world.public_snapshot(&id("player"))))
        .unwrap();
    mirror
}

fn board(stall: &FoodStall, mirror: &WorldMirror, office: Office) -> BreadBoard {
    let clock = WorldClockState {
        present: true,
        office,
        ..default()
    };
    BreadBoard::read(stall, mirror, &clock, &ActorId(AVERIL.into()))
}

fn buy(world: &mut sim::World, buyer: &str, seller: &str, kind: &str, quantity: u32) -> u32 {
    let line = sim::MarketRequestLine {
        matcher: ItemMatcher::new(kind),
        quantity,
    };
    let receipt = world
        .market_sale(&id(buyer), &id(seller), &[line], u32::MAX, "bread-board")
        .unwrap();
    assert_eq!(receipt.lines[0].quantity, quantity);
    receipt.total_sparks
}

#[test]
fn the_first_buyer_and_averils_own_meal_reduce_the_mirrored_pile() {
    let mut seed = seed();
    let (baker, buyer) = (id(AVERIL), id("b0nll"));
    for c in &mut seed.characters {
        if c.id == baker {
            c.position_m = PITCH - sim::Vec3::X * 0.75;
        } else if c.id == buyer {
            c.position_m = PITCH + sim::Vec3::X * 0.75;
        }
    }
    let config = sim::EngineConfig {
        fake_mode: true,
        nav: Some(nav()),
        clock: WorldClock::new(3600.0, Office::Dayspring, 2, 0.05),
        weather: sim::WeatherConfig {
            mode: sim::WeatherMode::Forced(sim::WeatherKind::Clear),
            ..default()
        },
        ..default()
    };
    let prompts = || {
        sim::PromptEnv::new(
            include_str!("../../../assets/prompts/turn.j2"),
            include_str!("../../../assets/prompts/night.j2"),
            include_str!("../../../assets/prompts/strings.toml"),
        )
        .unwrap()
    };
    let sounds = || {
        sim::SoundCatalog::from_toml_str(include_str!("../../../assets/sounds/catalog.toml"))
            .unwrap()
    };
    let mut engine = sim::Engine::new(
        config.clone(),
        &seed,
        default(),
        sounds(),
        prompts(),
        Box::new(sim::FakeCognition::new()),
        Box::new(sim::NullTranscription),
        Box::new(sim::NullTts),
        Box::new(sim::NullSight),
        default(),
        (PITCH + sim::Vec3::Z * 5.0, 0.0),
        0,
        0.0,
    )
    .unwrap();
    let world = engine.world_mut();
    world.characters.get_mut(&baker).unwrap().state.needs.hunger = sim::HUNGER_MAX;
    world.characters.get_mut(&buyer).unwrap().state.needs.hunger = 0.0;
    let purse = world.wallet_sparks(&buyer);
    assert_eq!(world.wallet_sparks(&baker), 24);
    assert_eq!(world.held_quantity(&baker, &ItemMatcher::new("flour")), 0);

    // Feed the renderer the actual published snapshots, including the sale.
    let mut view = WorldMirror::default();
    let mut queued = false;
    let mut now = 0.0;
    while now < 15.0 {
        for event in engine.poll(now, vec![]) {
            match event {
                sim::EngineMessage::Ready { snapshot, .. }
                | sim::EngineMessage::Snapshot(snapshot) => {
                    view.replace_snapshot(WorldSnapshot::from(&snapshot))
                        .unwrap();
                }
                _ => {}
            }
        }
        let stall = bread_stall(engine.round()).unwrap();
        let shown = board(stall, &view, Office::Dayspring).shown;
        if engine.world().wallet_sparks(&buyer) < purse {
            assert!(queued && stall.queue.is_empty());
            assert_eq!(shown, 19);
            break;
        }
        queued |= stall.queue.first() == Some(&buyer);
        assert_eq!(shown, 20);
        now += 0.1;
    }
    let world = engine.world_mut();
    assert_eq!(world.wallet_sparks(&buyer), purse - 2);
    assert_eq!(world.wallet_sparks(&baker), 26);
    assert_eq!(world.held_quantity(&buyer, &ItemMatcher::new("loaf")), 1);
    let loaf = loaf_id(world);
    sim::apply_action(world, &baker, "eat", &serde_json::json!({"item_id": loaf})).unwrap();
    assert_eq!(
        board(
            bread_stall(engine.round()).unwrap(),
            &mirror(engine.world()),
            Office::HighWick
        )
        .shown,
        18
    );

    // Neither a partly depleted nor an empty saved board receives the
    // starting stack again. The checkpoint never visits a save directory.
    for left in [18, 0] {
        if left == 0 {
            let world = engine.world_mut();
            world
                .settle_wallet_exact(&buyer, 36, "last-customer")
                .unwrap();
            assert_eq!(buy(world, "b0nll", AVERIL, "loaf", 18), 36);
        }
        let bytes = serde_json::to_vec(&engine.checkpoint(now)).unwrap();
        engine = sim::Engine::restore(
            serde_json::from_slice(&bytes).unwrap(),
            config.clone(),
            default(),
            sounds(),
            prompts(),
            Box::new(sim::FakeCognition::new()),
            Box::new(sim::NullTranscription),
            Box::new(sim::NullTts),
            Box::new(sim::NullSight),
            default(),
        )
        .unwrap();
        let world = engine.world();
        world.assert_invariants();
        assert_eq!(world.held_quantity(&baker, &ItemMatcher::new("loaf")), left);
        assert_eq!(
            board(
                bread_stall(engine.round()).unwrap(),
                &mirror(world),
                Office::Waning
            )
            .shown,
            left as usize
        );
    }
}

#[test]
fn the_shipped_round_carries_grain_through_the_mill_to_tomorrows_board() {
    // Both cart parties bind the arriving_grain_carts counter group. Keep
    // the city's actual well keepers too. With eight dry wells and no Slate
    // buyer, the last loaf stays on sale until Bertran joins the wrong queue.
    // The remaining customers retain their doors, spawns, needs and money.
    let seed = seed_with(&[
        "player", "rbrde", "cbred", "dbred", "rlant", "clant", "p008s", "e7mil", AVERIL, "danqn",
        "p002b", "p002c", "p002k", "p0035", "p0066", "p006f", "p006n", "p0085", "p008a", "e2rhs",
        "p009e", "dewvl", "p002t", "p0029", "dnnsl", "p003n", "p0016", "dgskl", "c3wnk", "p004v",
        "p006t", "p002v", "p0010", "p002s", "p008t", "p008z", "p0097", "p0098", "dv8ll", "p000y",
        "p0013", "p001p",
    ]);
    let (player, miller, baker) = (id("player"), id("e7mil"), id(AVERIL));
    let (grain, flour, bread) = (
        ItemMatcher::new("grain"),
        ItemMatcher::new("flour"),
        ItemMatcher::new("loaf"),
    );
    let mut world = sim::build_world(&seed, default());
    let nav = nav();
    world.nav = Some(nav.clone());
    let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05);
    let mut round = Round::new();
    round.seed(&mut world, &nav, 0.0, &clock);
    for source in round.sources() {
        assert!(source.keeper.is_some(), "unattended {}", source.name);
    }
    assert_eq!(world.held_quantity(&miller, &grain), 0);
    assert_eq!(world.held_quantity(&baker, &flour), 0);
    assert_eq!(world.held_quantity(&baker, &bread), 20);
    let miller_purse = world.wallet_sparks(&miller);

    // Trace the existing polls, including the last sale and any lost counter
    // binding. Only the diagnostic --trace-food buffer is drained.
    let mill = nav.place("The Wool Gate").map(|p| nav.node_point(p.node));
    let (ansel, idonea) = (id("danqn"), id("p0013"));
    for source in round.sources() {
        eprintln!("#28 {} keeper {:?}", source.name, source.keeper);
    }
    let mut previous = [None; 4];
    let mut last_hunger = [0.0; 4];
    let mut observe = |world: &sim::World, round: &mut Round, now: f64| {
        let time = clock.at(now);
        let seconds = (time.fraction * 86_400.0).floor() as u32;
        let stamp = format!(
            "#28 d{} {:02}:{:02}:{:02} t={now:.1}",
            time.day,
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        );
        for line in round.drain_food_log() {
            eprintln!("{stamp} {line}");
        }
        let stock = world.held_quantity(&baker, &bread);
        let queue = round.stall_queue(STALL).unwrap_or_default();
        for (i, who) in [&miller, &baker, &ansel, &idonea].into_iter().enumerate() {
            let Some(actor) = world.characters.get(who) else {
                continue;
            };
            let at = actor.position_m();
            let home = world.places.home_of(who).map(|p| at.distance(p.point));
            let gate = mill.map(|p| at.distance(p));
            let pitch = at.distance(PITCH);
            let errand = round.errand_debug(who);
            let end = actor
                .state
                .movement
                .as_ref()
                .and_then(|m| m.path.last())
                .copied();
            let hunger = actor.needs().hunger;
            let feeding = now > 0.0 && hunger > last_hunger[i];
            last_hunger[i] = hunger;
            let job = world.active_transform_job(who);
            let event = (
                time.office,
                errand.as_ref().map(|e| (e.phase, e.walk_target)),
                end,
                home.is_some_and(|d| d <= 5.0),
                gate.is_some_and(|d| d <= 6.0),
                pitch <= sim::STALL_SEEK_RADIUS_M,
                queue.contains(who),
                feeding,
                job.map(|j| (j.start_slot, j.progress_work_minutes as u32 / 5)),
                (who == &baker).then_some(stock),
                (who == &miller).then_some(seconds / 900),
            );
            if previous[i] != Some(event) {
                previous[i] = Some(event);
                eprintln!(
                    "{stamp} {who} {:?} at {at:.2?} speed {:.2} walking {} end {end:.2?} \
                     errand {errand:.2?} home {home:.2?} gate {gate:.2?} pitch {pitch:.2} \
                     hunger {hunger:.2} rising {feeding} thirst {:.2} sparks {} grain {} flour {} \
                     loaf {} board {stock} queue {queue:?} work {:?}",
                    time.office,
                    actor.speed(),
                    actor.is_walking(),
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
    observe(&world, &mut round, 0.0);

    // Poll as in the two-day headless trace. Never skip a movement slice
    // or place the miller at his post by hand.
    let mut now = 0.0;
    let mut walk_until = |world: &mut sim::World, round: &mut Round, hour: u32| {
        let until = f64::from(hour - 7) * clock.seconds_per_day() / 24.0;
        while now < until {
            for _ in 0..sim::MAX_MOVEMENT_CATCHUP_SLICES {
                world.step_movement(sim::MOVEMENT_TICK_SECONDS, &nav, None);
            }
            now += sim::MOVEMENT_TICK_SECONDS * sim::MAX_MOVEMENT_CATCHUP_SLICES as f64;
            tick(round, world, &nav, &clock, now, &player, &default());
            observe(world, round, now);
        }
    };
    walk_until(&mut world, &mut round, 12);
    // Six at Seven Lofts, plus four bought from Brede, less Bertran's three.
    assert_eq!(world.held_quantity(&id("p008s"), &grain), 7);
    assert_eq!(world.held_quantity(&miller, &grain), 3);
    assert_eq!(world.wallet_sparks(&miller), miller_purse - 9);
    assert!(world.held_quantity(&baker, &bread) <= 15);

    // Without dinner Bertran walks through the mill without stopping.
    // A counter visit alone cannot produce a sack.
    walk_until(&mut world, &mut round, 18);
    let sacks = world.held_quantity(&baker, &flour);
    assert_eq!(world.held_quantity(&baker, &bread), 0);
    assert!(
        world
            .completed_transforms()
            .any(|job| job.receipt.producer == miller),
        "Bertran must finish milling before the end of the Waning"
    );
    assert!(sacks > 0, "Averil must buy flour before the counter closes");
    assert_eq!(world.wallet_sparks(&miller), miller_purse - 9 + 5 * sacks);

    walk_until(&mut world, &mut round, 24 + 7);
    assert!(
        world
            .completed_transforms()
            .any(|job| job.receipt.producer == baker)
    );
    assert!(world.held_quantity(&baker, &flour) < sacks);
    let stall = bread_stall(&round).unwrap();
    let fresh = board(stall, &mirror(&world), Office::Dayspring).shown;
    assert!(fresh > 0);
    let purse = world.wallet_sparks(&baker);
    walk_until(&mut world, &mut round, 24 + 11);
    assert!(world.wallet_sparks(&baker) > purse);
    assert!(world.held_quantity(&baker, &bread) < fresh as u32);
    world.assert_invariants();
}

#[test]
fn only_a_finished_batch_replenishes_the_board() {
    let (mut world, mut round, clock) = market(Office::Watch);
    let nav = nav();
    let baker = id(AVERIL);
    let oven = world.places.home_of(&id("danqn")).unwrap().point;
    let actor = world.characters.get_mut(&baker).unwrap();
    actor.state.position_m = oven;
    actor.state.needs.hunger = sim::HUNGER_MAX;
    // As in the oven drive, Bertran has flour for sale. Only the ordinary
    // production pass may turn it into bread.
    let flour = sim::StockSpec {
        kind: "flour".into(),
        quantity: 1,
        metadata: default(),
    };
    world.add_stock(&id("e7mil"), &flour, "miller").unwrap();
    assert_eq!(buy(&mut world, AVERIL, "e7mil", "flour", 1), 5);
    assert_eq!(world.wallet_sparks(&baker), 19);
    let step = |round: &mut Round, world: &mut sim::World, now| {
        tick(round, world, &nav, &clock, now, &id("player"), &default());
    };
    step(&mut round, &mut world, 0.0);
    assert!(world.active_transform_job(&baker).is_none());
    world
        .settle_wallet_exact(&id("b0nll"), 40, "customer")
        .unwrap();
    assert_eq!(buy(&mut world, "b0nll", AVERIL, "loaf", 4), 8);
    step(&mut round, &mut world, 0.1);
    assert!(
        world.active_transform_job(&baker).is_none(),
        "16 + 5 exceeds the target"
    );
    assert_eq!(buy(&mut world, "b0nll", AVERIL, "loaf", 16), 32);
    step(&mut round, &mut world, 0.2);
    let job = world.active_transform_job(&baker).unwrap();
    assert_eq!(job.spec_id, "bake_loaves");
    assert_eq!(job.outputs[0].quantity, 5);
    assert_eq!(
        board(
            bread_stall(&round).unwrap(),
            &mirror(&world),
            Office::Dayspring
        )
        .shown,
        0
    );
    step(&mut round, &mut world, 46.0);
    assert!(world.active_transform_job(&baker).is_none());
    assert_eq!(world.held_quantity(&baker, &flour.matcher()), 0);
    assert_eq!(world.held_quantity(&baker, &ItemMatcher::new("loaf")), 5);
    let view = mirror(&world);
    let stall = bread_stall(&round).unwrap();
    assert_eq!(board(stall, &view, Office::Watch).shown, 0);
    assert_eq!(board(stall, &view, Office::Dayspring).shown, 5);
    world.assert_invariants();
}

#[test]
fn each_visible_loaf_tracks_one_unit_even_across_a_new_stack() {
    let (mut world, round, _) = market(Office::Dayspring);
    let stall = bread_stall(&round).unwrap();
    let baker = id(AVERIL);
    let original = loaf_id(&world);
    let mut app = App::new();
    app.init_resource::<BreadBoard>()
        .add_systems(Update, lay_out);
    let mut meshes = Assets::default();
    spawn(
        &mut app.world_mut().commands(),
        &mut meshes,
        default(),
        default(),
    );
    app.world_mut().flush();

    let mut view = WorldMirror::default();
    let mut slots = std::collections::BTreeMap::new();
    for left in (0..=20).rev().chain([0, 5, 5, 25]) {
        let held = world.held_quantity(&baker, &ItemMatcher::new("loaf"));
        if left < held {
            world.consume_item_quantity(&baker, &original, 1).unwrap();
        } else if left > held {
            let batch = sim::StockSpec {
                kind: "loaf".into(),
                quantity: left - held,
                metadata: default(),
            };
            world.add_stock(&baker, &batch, "new-bread").unwrap();
            assert_ne!(loaf_id(&world), original);
        }
        // A replaced world can have the same revision as the previous one.
        let mut snapshot = WorldSnapshot::from(&world.public_snapshot(&id("player")));
        snapshot.world_revision = 7;
        view.replace_snapshot(snapshot).unwrap();
        let state = board(stall, &view, Office::HighWick);
        assert_eq!(state.held, left);
        app.world_mut()
            .resource_mut::<BreadBoard>()
            .set_if_neq(state);
        app.update();
        let ecs = app.world_mut();
        let (table, visibility) = ecs
            .query_filtered::<(&Transform, &Visibility), With<Trestle>>()
            .single(ecs)
            .unwrap();
        assert_eq!(*visibility, Visibility::Inherited);
        assert_eq!(*table, trestle_pose(vec3_from_sim(PITCH).with_y(0.0)));
        let mut shown = 0;
        for (entity, loaf, visible, pose, mesh) in ecs
            .query::<(Entity, &Loaf, &Visibility, &Transform, &Mesh3d)>()
            .iter(ecs)
        {
            let slot = (entity, *pose, mesh.0.id());
            assert_eq!(slots.entry(loaf.0).or_insert(slot), &slot);
            assert_eq!(*visible == Visibility::Inherited, loaf.0 < left as usize);
            shown += u32::from(*visible == Visibility::Inherited);
        }
        assert_eq!(shown, left.min(20));
        assert_eq!(slots.len(), 20);
        assert!(slots.values().all(|slot| slot.2 == slots[&0].2));
    }
}

#[test]
fn only_averils_plain_bread_belongs_on_this_board() {
    let (world, round, _) = market(Office::Dayspring);
    let mut other_stall = bread_stall(&round).unwrap().clone();
    let start = mirror(&world);
    let open = board(&other_stall, &start, Office::Dayspring);
    let averil = ActorId(AVERIL.into());
    let plain = start.item(&item_id_from_sim(&loaf_id(&world))).unwrap();
    assert!(open.displays(&averil, plain));
    assert!(!open.displays(&ActorId("danqn".into()), plain));
    let mut wet = plain.clone();
    wet.metadata.insert("condition".into(), "wet".into());
    assert!(!open.displays(&averil, &wet));
    other_stall.vendor = Some(id("danqn"));
    assert_eq!(board(&other_stall, &start, Office::Dayspring).shown, 0);
}

#[test]
fn the_starter_is_not_a_daily_or_market_day_restock() {
    let (mut world, mut round, clock) = market(Office::Dayspring);
    let baker = id(AVERIL);
    let item = loaf_id(&world);
    world.consume_item_quantity(&baker, &item, 20).unwrap();
    let nav = nav();
    // Cross seven Kindlings, including Lowmarket, Bellday and Highmarket.
    for n in 1..=7 {
        let now = f64::from(n) * 1440.0;
        tick(
            &mut round,
            &mut world,
            &nav,
            &clock,
            now,
            &id("player"),
            &default(),
        );
        let stall = bread_stall(&round).unwrap();
        assert_eq!(stall.vendor.as_ref(), Some(&baker));
        assert_eq!(world.held_quantity(&baker, &ItemMatcher::new("loaf")), 0);
        assert_eq!(board(stall, &mirror(&world), clock.at(now).office).shown, 0);
    }
    world.assert_invariants();
}

#[test]
fn the_board_stays_beside_averil_and_off_the_return_walks() {
    let pitch = vec3_from_sim(PITCH).with_y(0.0);
    let table = trestle_pose(pitch);
    let clearance = |offset: Vec2| {
        let p = pitch + Vec3::new(offset.x, 0.0, offset.y);
        let local = table.rotation.inverse() * (p - table.translation);
        (local.xz().abs() - Vec2::new(0.67, 0.31))
            .max(Vec2::ZERO)
            .length()
    };
    assert!(clearance(Vec2::ZERO) < 1.1);
    assert!(clearance(Vec2::new(-0.75, 0.0)) < 1.1);

    // Recorded XZ segments relative to the pitch. The first customer walks
    // straight back across it. The others passed closest to the new corners
    // in the two-day round and the separate 20 Hz morning rush.
    for (actor, from, to, margin) in [
        ("p009e", [0.755, 1.505], [-0.765, -1.495], 0.43),
        ("p0079", [0.025, 1.075], [-0.705, 0.655], 0.10),
        ("p0029", [-0.915, 3.055], [-0.505, 2.315], 0.10),
        ("p003t", [-0.575, 0.885], [-0.485, 0.835], 0.10),
    ] {
        let (a, b) = (Vec2::from_array(from), Vec2::from_array(to));
        let steps = (a.distance(b) * 100.0).ceil() as u32;
        for i in 0..=steps {
            let at = a.lerp(b, i as f32 / steps as f32);
            assert!(clearance(at) > margin, "{actor} at {at:?}");
        }
    }
}

#[test]
fn the_pyramid_has_support_and_the_counter_clears_the_line_and_stands() {
    use wood_and_bread::{TOP, loaf, place, trestle};
    let nav = nav();
    let table = trestle_pose(vec3_from_sim(PITCH).with_y(0.0));
    let front = PITCH + sim::Vec3::X * 0.75;
    assert!(nav.segment_walkable_exact(PITCH - sim::Vec3::X * 0.75, front));
    assert!(nav.segment_walkable_exact(front - sim::Vec3::Z * 1.5, front + sim::Vec3::Z * 1.5));
    for f in crate::city::plan::load()
        .fixtures
        .iter()
        .filter(|f| f.kind == "stall")
    {
        let gap = Vec2::from_array(f.position).distance(table.translation.xz())
            - 0.5 * Vec2::from_array(f.size).length();
        assert!(gap > 0.76);
    }
    // Allow a 35 cm body and the line's final 8 cm of separation movement.
    let buyer = vec3_from_sim(front);
    for [x, y, z] in trestle().positions {
        assert!(x.abs() <= 0.67 && z.abs() <= 0.31);
        let point = table.transform_point(Vec3::new(x, y, z));
        assert!(point.x + 0.35 + 0.08 < buyer.x);
        assert!(point.z - 0.35 - 0.08 > buyer.z);
    }
    let mesh = loaf();
    for tri in mesh.indices.chunks_exact(3) {
        let [a, b, c] =
            [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
        let normal: Vec3 = tri
            .iter()
            .map(|&i| Vec3::from_array(mesh.normals[i as usize]))
            .sum();
        assert!(
            (b - a).cross(c - a).dot(normal) > 0.0,
            "back-facing crust at {a:?}"
        );
    }
    for i in 0..20 {
        let pose = place(i);
        for &p in &mesh.positions {
            let point = pose.transform_point(Vec3::from_array(p));
            assert!(point.x.abs() < 0.67 && point.z.abs() < 0.3075 && point.y >= TOP);
        }
        if pose.translation.y > TOP {
            let supports = (0..i)
                .filter(|&j| {
                    let d = pose.translation - place(j).translation;
                    d.y > 0.0 && d.y < 0.10 && d.x.abs() < 0.14 && d.z.abs() < 0.10
                })
                .count();
            assert_eq!(supports, 4, "loaf {i}");
        }
    }
}
