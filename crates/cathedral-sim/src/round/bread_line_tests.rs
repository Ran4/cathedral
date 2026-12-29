//! The committed square, market clock and movers, including on-stage avoidance.

use super::*;
use crate::{Engine, EngineConfig, EngineMessage, MOVEMENT_TICK_SECONDS as DT};
use std::sync::Arc;

const BOARD: Vec3 = Vec3::new(-13.875, WALK_Y, 249.875);
const KEEPER: Vec3 = Vec3::new(-14.625, WALK_Y, 249.875);
const FRONT: Vec3 = Vec3::new(-13.125, WALK_Y, 249.875);

fn averil() -> ActorId {
    ActorId::from_raw("davqn")
}

fn faces_board(actor: &Character) {
    let toward = (BOARD - actor.position_m()).normalize();
    let yaw = actor.facing_yaw();
    assert!(!actor.is_walking(), "{} is still walking", actor.id());
    assert!(
        toward.dot(Vec3::new(-yaw.sin(), 0.0, -yaw.cos())) > 0.99999,
        "{} faces {yaw} from {:?}",
        actor.id(),
        actor.position_m()
    );
}

struct Market {
    nav: Arc<NavData>,
    clock: WorldClock,
    world: World,
    round: Round,
    stall: usize,
    buyers: Vec<ActorId>,
}

impl Market {
    fn new(office: Office, count: usize) -> Self {
        let nav = Arc::new(nav().with_rooms(crate::rooms::ROOMS_JSON).unwrap());
        let clock = clock_on(office, 2);
        let mut world = base_world();
        world.nav = Some(nav.clone());
        world.add_character(person("davqn", KEEPER, Some("baker"), Significance::Minor));
        // Reverse lexical order. The first pair can set out for the same
        // free place, but the one who gets there first keeps it.
        let mut buyers = Vec::new();
        for i in 0..count {
            let id = ActorId::from_raw(format!("q{:04}", count - i));
            let start = FRONT + Vec3::new(0.9 * i as f64, 0.0, -1.25);
            world.add_character(person(
                id.as_str(),
                start,
                Some("mason"),
                Significance::Minor,
            ));
            buyers.push(id);
        }
        let mut round = Round::new();
        round.seed(&mut world, &nav, 0.0, &clock);
        let stall = round
            .stalls
            .iter()
            .position(|s| s.name == "The Wickmarket bread stall")
            .unwrap();
        assert_eq!(round.stalls[stall].pitch, BOARD);
        assert_eq!(round.stalls[stall].vendor, Some(averil()));
        assert_eq!(round.stalls[stall].join_point(), Some(FRONT));
        assert_eq!(
            round.stalls.iter().filter(|s| s.is_bread_board()).count(),
            1
        );
        world
            .add_stock(&averil(), &stock("loaf", 8), "morning")
            .unwrap();
        world
            .characters
            .get_mut(&averil())
            .unwrap()
            .state
            .needs
            .hunger = HUNGER_MAX;
        for (i, id) in buyers.iter().enumerate() {
            set_wallet(&mut world, id, 6);
            world.characters.get_mut(id).unwrap().state.needs.hunger = 0.0;
            round.people.get_mut(id).unwrap().next_decision = i as f64 * 0.6;
        }
        Self {
            nav,
            clock,
            world,
            round,
            stall,
            buyers,
        }
    }

    fn board(&self) -> &FoodStall {
        &self.round.stalls[self.stall]
    }

    fn step(&mut self, n: usize) {
        let now = n as f64 * DT;
        self.world.step_movement(DT, &self.nav, Some(BOARD));
        self.round
            .face_bread_line(&mut self.world, self.clock.at(now), &mut BTreeSet::new());
        tick(
            &mut self.round,
            &mut self.world,
            &self.nav,
            &self.clock,
            now,
            &player(),
            &BTreeSet::new(),
        );
    }

    fn check_line(&self, expected: &[ActorId]) {
        assert_eq!(self.board().queue, expected);
        faces_board(&self.world.characters[&averil()]);
        for (index, id) in expected.iter().enumerate() {
            let actor = &self.world.characters[id];
            let aside = index != 0 && index + 1 == expected.len();
            let place =
                FRONT + Vec3::new(index as f64 * 0.90, 0.0, if aside { -0.38 } else { 0.0 });
            let at = actor.position_m();
            assert!(
                place.distance(at) < 0.08,
                "{id} in slot {index}, expected {place}, got {at}"
            );
            assert!(self.nav.segment_walkable_exact(BOARD, at));
            faces_board(actor);
        }
    }
}

#[test]
fn five_hungry_walkers_buy_in_order_and_step_up_every_four_seconds() {
    let mut m = Market::new(Office::Dayspring, 5);
    let start_sparks = m.world.wallet_sparks(&averil());
    for n in 0..=80 {
        m.step(n);
    }
    m.check_line(&m.buyers);
    let first_due = m.board().serving.as_ref().unwrap().1;
    let mut sold = 0;
    let mut first_sale = None;
    for n in 81..=270 {
        let now = n as f64 * DT;
        let before = m.world.characters[&m.buyers[1]].position_m();
        m.step(n);
        let after = m.world.characters[&m.buyers[1]].position_m();
        assert!(before.distance(after) <= (WALK_SPEED_MPS + crate::AVOID_PUSH_MPS) * DT + 1e-8);
        if m.board().queue.len() < 5 - sold {
            let due = first_due + sold as f64 * 4.0;
            assert!(
                now >= due && now <= due + 0.11,
                "sale {sold} at {now}, due {due}"
            );
            first_sale.get_or_insert(now);
            assert_eq!(m.world.wallet_sparks(&m.buyers[sold]), 4);
            sold += 1;
            assert_eq!(m.board().queue, m.buyers[sold..]);
            assert_eq!(
                m.world.wallet_sparks(&averil()),
                start_sparks + 2 * sold as u32
            );
            assert_eq!(
                m.world.held_quantity(&averil(), &ItemMatcher::new("loaf")),
                8 - sold as u32
            );
            assert!(m.world.characters[&m.buyers[sold]].is_walking());
            assert!(m.world.characters[&m.buyers[sold - 1]].is_walking());
        }
        if first_sale.is_some_and(|at| (now - at - 1.25).abs() < 0.01) {
            m.check_line(&m.buyers[1..]);
            let eater = &m.buyers[0];
            assert!(m.world.characters[eater].position_m().distance(FRONT) > 1.2);
            assert_eq!(m.world.held_quantity(eater, &ItemMatcher::new("loaf")), 1);
        }
    }
    assert_eq!(sold, 3);
    assert_eq!(
        m.world
            .held_quantity(&m.buyers[0], &ItemMatcher::new("loaf")),
        0
    );
    assert!(m.world.characters[&m.buyers[0]].needs().hunger > HUNGER_HUNGRY);
    m.world.assert_invariants();
}

#[test]
fn simultaneous_approaches_find_the_new_back_and_a_fresh_walk_releases_the_head() {
    let mut m = Market::new(Office::HighWick, 4);
    for buyer in &m.buyers {
        m.round.people.get_mut(buyer).unwrap().next_decision = 0.0;
    }
    m.step(0);
    for buyer in &m.buyers {
        let walk = m.world.characters[buyer].state.movement.as_ref().unwrap();
        assert_eq!(walk.path.last(), Some(&FRONT));
    }
    for n in 1..=80 {
        m.step(n);
    }
    let order = m.board().queue.clone();
    assert_eq!(order.len(), 4);
    assert_eq!(
        order.iter().collect::<BTreeSet<_>>(),
        m.buyers.iter().collect::<BTreeSet<_>>()
    );
    m.check_line(&order);

    // Let the new intent own the walk through the original sale deadline.
    let departing = &order[0];
    let point = FRONT - Vec3::Z * 10.0;
    m.round.people.get_mut(departing).unwrap().next_decision = 20.0;
    m.world.characters.get_mut(departing).unwrap().state.intent = Some(TravelIntent {
        target: IntentTarget::Place {
            place_id: PlaceId::from_raw("pl_test"),
            name: "Other side of the square".into(),
            point,
        },
        budget_seconds: 60.0,
        deadline: None,
    });
    for n in 81..=105 {
        m.step(n);
    }
    m.check_line(&order[1..]);
    let walk = m.world.characters[departing]
        .state
        .movement
        .as_ref()
        .unwrap();
    assert_eq!(walk.path.last(), Some(&point));
    assert!(m.round.people[departing].food.is_none());
    assert_eq!(m.world.wallet_sparks(departing), 6);
    assert_eq!(m.board().serving.as_ref().unwrap().0, order[1]);
}

#[test]
fn high_wick_gift_frees_the_middle_and_the_lone_head_does_not_peek() {
    let mut m = Market::new(Office::HighWick, 3);
    for n in 0..=55 {
        m.step(n);
    }
    m.check_line(&m.buyers);
    let deadline = m.board().serving.clone();
    m.world
        .add_stock(&m.buyers[1], &stock("loaf", 1), "gift")
        .unwrap();
    for n in 56..=80 {
        m.step(n);
    }
    m.check_line(&[m.buyers[0].clone(), m.buyers[2].clone()]);
    assert_eq!(m.board().serving, deadline);
    assert_eq!(m.world.wallet_sparks(&m.buyers[1]), 6);
    for n in 81..=125 {
        m.step(n);
    }
    m.check_line(&m.buyers[2..]);
}

#[test]
fn the_keeper_walks_the_last_stride_and_a_departure_closes_the_board() {
    let mut m = Market::new(Office::Dayspring, 1);
    m.world
        .characters
        .get_mut(&averil())
        .unwrap()
        .state
        .position_m = BOARD + Vec3::Z * 4.0;
    m.round.people.get_mut(&averil()).unwrap().next_decision = 0.0;
    assert!(!m.board().staffed(&m.world));
    assert_eq!(
        nearest_open_stall(
            &m.round,
            &m.world,
            &m.buyers[0],
            FRONT,
            Office::Dayspring,
            Weekday::Highmarket,
            false
        ),
        None
    );
    m.step(0);
    assert_eq!(
        m.world.characters[&averil()]
            .state
            .movement
            .as_ref()
            .unwrap()
            .path
            .last(),
        Some(&KEEPER)
    );
    for n in 1..=200 {
        m.step(n);
    }
    assert!(m.board().staffed(&m.world));
    faces_board(&m.world.characters[&averil()]);
    let evening = at_office(Office::Lamplight, Weekday::Highmarket);
    let (choice, _) = decide(&m.round, &m.world, &m.nav, &averil(), 0, evening);
    assert!(
        matches!(choice, Decision::Travel(at) if at == m.round.worksites["Ansel Quern's common oven"])
    );

    let mut m = Market::new(Office::Dayspring, 4);
    let approaching = m.buyers[3].clone();
    m.world
        .characters
        .get_mut(&approaching)
        .unwrap()
        .state
        .position_m = FRONT - Vec3::Z * 10.0;
    for n in 0..=60 {
        m.step(n);
    }
    assert!(m.board().serving.is_some());
    assert!(matches!(
        m.round.people[&approaching].food.as_ref().map(|e| &e.phase),
        Some(FoodPhase::Approaching)
    ));
    set_route(&mut m.world, &averil(), vec![KEEPER - Vec3::X * 5.0]);
    m.step(61);
    assert!(m.board().queue.is_empty() && m.board().serving.is_none());
    assert!(m.round.people[&approaching].food.is_none());
    assert_eq!(
        m.world.held_quantity(&averil(), &ItemMatcher::new("loaf")),
        8
    );
}

#[test]
fn an_overdue_sale_waits_for_the_actual_buyer_at_the_board() {
    let mut m = Market::new(Office::Dayspring, 2);
    for n in 0..=80 {
        m.step(n);
    }
    let buyer = m.buyers[0].clone();
    let serving = m.board().serving.clone().unwrap();
    // A resumed world can contain a FIFO predating the standing places.
    // Start the buyer inside the old 3 m radius, away from the new spot.
    m.world.characters.get_mut(&buyer).unwrap().state.position_m = FRONT - Vec3::Z * 2.8;
    for n in 81..=100 {
        m.step(n);
    }
    assert!(serving.1 < 5.0);
    assert_eq!(m.board().serving, Some(serving));
    assert_eq!(m.world.wallet_sparks(&buyer), 6);
    assert!(m.world.characters[&buyer].is_walking());
    for n in 101..=135 {
        m.step(n);
    }
    assert_eq!(m.world.wallet_sparks(&buyer), 4);
    m.check_line(&m.buyers[1..]);
}

#[test]
fn a_blocked_step_between_clear_places_turns_the_line() {
    // Both endpoints of the first shuffle are clear. A quarter-metre
    // obstacle between them means the northbound run cannot be used.
    let nav = crate::nav::local_tests::surface(&[(20, 25)]);
    let pitch = Vec3::new(5.125, WALK_Y, 5.125);
    let first = pitch + Vec3::X * 0.75;
    let second = first + Vec3::X * 0.90;
    assert!(nav.is_walkable(first.x, first.z) && nav.is_walkable(second.x, second.z));
    assert!(!nav.segment_walkable_exact(first, second));
    let (_, mut round, _, _, _) = bread_stall_world();
    round.stalls[0].pitch = pitch;
    round.stalls[0].queue.clear();
    round.lay_bread_line(&nav);
    let stall = &mut round.stalls[0];
    assert_eq!(stall.join_point(), Some(pitch - Vec3::Z * 0.75));
    for i in 0..5 {
        let target = stall.join_point().expect("five reachable places");
        assert!(nav.segment_walkable_exact(pitch, target));
        stall.queue.push(ActorId::from_raw(format!("q{i:04}")));
    }
    assert_eq!(stall.join_point(), None, "no sixth place outside the map");
    // If even the first stride is blocked the board must stay unavailable.
    stall.queue.clear();
    round.lay_bread_line(&crate::nav::local_tests::surface(&[(20, 20)]));
    assert_eq!(round.stalls[0].join_point(), None);
}

#[test]
fn stationary_turns_reach_the_hot_channel_and_the_line_survives_restore() {
    let mut observer = person("player", BOARD + Vec3::Z * 5.0, None, Significance::Minor).sheet;
    observer.control = Control::Player;
    let customer = ActorId::from_raw("q1001");
    let seed = crate::WorldSeed {
        items: vec![],
        characters: vec![
            person("davqn", KEEPER, Some("baker"), Significance::Minor).sheet,
            person(customer.as_str(), FRONT, Some("mason"), Significance::Minor).sheet,
            observer,
        ],
    };
    let config = EngineConfig {
        fake_mode: true,
        nav: Some(Arc::new(nav())),
        clock: clock_on(Office::HighWick, 2),
        ..Default::default()
    };
    let prompts = || {
        crate::PromptEnv::new(
            include_str!("../../../../assets/prompts/turn.j2"),
            include_str!("../../../../assets/prompts/night.j2"),
            include_str!("../../../../assets/prompts/strings.toml"),
        )
        .unwrap()
    };
    let catalog = || SoundCatalog::from_toml_str(CATALOG).unwrap();
    let mut engine = Engine::new(
        config.clone(),
        &seed,
        crate::AreaMap::default(),
        catalog(),
        prompts(),
        Box::new(crate::FakeCognition::new()),
        Box::new(crate::NullTranscription),
        Box::new(crate::NullTts),
        Box::new(crate::NullSight),
        Default::default(),
        (BOARD + Vec3::Z * 5.0, 0.0),
        0,
        0.0,
    )
    .unwrap();
    let world = engine.world_mut();
    world
        .add_stock(&averil(), &stock("loaf", 3), "morning")
        .unwrap();
    world
        .characters
        .get_mut(&averil())
        .unwrap()
        .state
        .needs
        .hunger = HUNGER_MAX;
    world
        .characters
        .get_mut(&customer)
        .unwrap()
        .state
        .needs
        .hunger = 0.0;
    let mut samples = BTreeMap::new();
    let mut now = 0.0;
    while now < 7.0 && !(samples.contains_key(&averil()) && samples.contains_key(&customer)) {
        for message in engine.poll(now, Vec::new()) {
            if let EngineMessage::Movement { moved } = message {
                for sample in moved {
                    samples.insert(sample.actor_id.clone(), sample);
                }
            }
        }
        now += 0.1;
    }
    for id in [&averil(), &customer] {
        let actor = &engine.world().characters[id];
        faces_board(actor);
        assert_eq!(samples[id].position_m, actor.position_m());
        assert_eq!(samples[id].facing_yaw, actor.facing_yaw());
        assert_eq!(samples[id].speed, 0.0);
    }
    let stall = engine
        .round()
        .stalls
        .iter()
        .position(|s| s.bread_line.is_some())
        .unwrap();
    let serving = engine.round().stalls[stall].serving.clone().unwrap();
    assert_eq!(serving.0, customer);
    // An in-memory JSON round trip drops derived geometry just like a slot.
    let bytes = serde_json::to_vec(&engine.checkpoint(now)).unwrap();
    let mut restored = Engine::restore(
        serde_json::from_slice(&bytes).unwrap(),
        config,
        crate::AreaMap::default(),
        catalog(),
        prompts(),
        Box::new(crate::FakeCognition::new()),
        Box::new(crate::NullTranscription),
        Box::new(crate::NullTts),
        Box::new(crate::NullSight),
        Default::default(),
    )
    .unwrap();
    assert_eq!(restored.round().stalls[stall], engine.round().stalls[stall]);
    restored.poll(serving.1 + DT, Vec::new());
    assert!(restored.round().stalls[stall].queue.is_empty());
    assert_eq!(
        restored
            .world()
            .held_quantity(&customer, &ItemMatcher::new("loaf")),
        1
    );
    assert!(restored.world().characters[&customer].is_walking());
}

/// She goes to the board as others go to their post. Only a bell can call her away from somebody
/// who speaks to her on the way.
#[test]
fn a_keeper_who_is_spoken_to_on_the_way_stays_and_answers() {
    let mut m = Market::new(Office::Dayspring, 0);
    let on_the_way = KEEPER + Vec3::new(4.0, 0.0, 0.0);
    let talk = BTreeSet::from([averil()]);
    let state = &mut m.world.characters.get_mut(&averil()).unwrap().state;
    state.position_m = on_the_way;
    state.movement = None;
    let turns = |m: &mut Market, from: usize, talk: &BTreeSet<ActorId>| {
        for n in from..from + 400 {
            m.world.step_movement(DT, &m.nav, Some(BOARD));
            tick(
                &mut m.round,
                &mut m.world,
                &m.nav,
                &m.clock,
                n as f64 * DT,
                &player(),
                talk,
            );
        }
        m.world.characters[&averil()].position_m()
    };
    assert_eq!(turns(&mut m, 0, &talk), on_the_way);
    let inbox = &m.world.characters[&averil()].state.inbox;
    assert!(inbox.is_empty(), "{inbox:?}");
    // Control: once they have spoken she goes on.
    let there = turns(&mut m, 400, &BTreeSet::new());
    assert!(there.distance(KEEPER) < 0.1, "{there}");
}
