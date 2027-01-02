//! The player sleeps in the room above the Ox (`features/implemented/eget_rum.md`, R3): the whole night is
//! lived through by the shipped cast, in both cities, and told in one piece in the morning.
use super::*;
use cathedral_sim::{
    Lodging, apply_action, arrears,
    callers::{self, NAN, PIKE},
    neighbours::{self, NEIGHBOURS},
    rooms::DoorState,
    round::ox_staff::PLACES,
    sleep::{BED, STEP_SECONDS, Waking},
    tenancy::{HOST, LodgingAct},
};

const NIGHT: Office = Office::Snuffing;

/// The node of `rooms.json` called `id`.
fn node(city: &City, id: &str) -> Vec3 {
    let nav = city.engine.world().nav.as_deref().expect("streets");
    let mut nodes = nav.rooms().nodes.iter();
    nodes.find(|node| node.id == id).expect("a node").at
}

/// Where one stands to lie down: out on the floor from the bed, a body's breadth from its edge.
fn by_the_bed(city: &City) -> Vec3 {
    let nav = city.engine.world().nav.as_deref().expect("streets");
    let bed = nav.rooms().surface(BED).expect("a bed");
    let floor = node(city, "ox_chamber_floor").y;
    let at = Vec3::new(bed.max.x + 0.35, floor, (bed.min.z + bed.max.z) * 0.5);
    bed.frame.expect("the house stands askew").place(at)
}

impl City {
    /// At `start` of the first evening, with the room taken on the slate, and the player by the bed.
    fn lodged(start: Office) -> Self {
        Self::lodged_as(config(start))
    }

    /// The same on a working day, for nobody is at their post on the first, which is Bellday.
    fn lodged_on_a_workday() -> Self {
        let clock = WorldClock::new(3_600.0, Office::Dayspring, 1, 0.1);
        Self::lodged_as(EngineConfig {
            clock,
            ..config(Office::Dayspring)
        })
    }

    fn lodged_as(config: EngineConfig) -> Self {
        let mut city = City::build(config, &assets().seed, FAR_CORNER);
        city.step(Vec::new());
        for act in [LodgingAct::Ask, LodgingAct::TakeOnSlate] {
            city.deal(HOST, act);
        }
        let bed = by_the_bed(&city);
        let command = city.stand_at(bed);
        city.step(vec![command]);
        city
    }

    /// Press the key that does `act`, a step from `who`.
    fn deal(&mut self, who: &str, act: LodgingAct) -> Vec<EngineMessage> {
        let position_m = self.position_of(who) + Vec3::new(0.9, 0.0, 0.0);
        self.spatial_seq += 1;
        let command = EngineCommand::PlayerLodging {
            request_id: format!("{act:?}"),
            act,
            position_m,
            spatial_seq: self.spatial_seq,
        };
        let said = self.step(vec![command]);
        assert!(succeeded(&said, &format!("{act:?}")), "{act:?}: {said:?}");
        said
    }

    fn sleep(&mut self, until: Office, at: Vec3) -> Vec<EngineMessage> {
        self.spatial_seq += 1;
        let command = EngineCommand::PlayerSleep {
            request_id: "sleep".into(),
            until,
            position_m: at,
            spatial_seq: self.spatial_seq,
        };
        self.step(vec![command])
    }

    fn time(&self) -> WorldTime {
        self.engine.world().current_time.expect("a clock")
    }

    /// Poll as the host does behind the dark picture until the player wakes, and what was said
    /// in that last poll. In all the others nothing is said that the player could see or hear.
    fn through_the_night(&mut self, limit: usize) -> (usize, Vec<EngineMessage>) {
        self.step_seconds = STEP_SECONDS;
        for polls in 1..limit {
            let said = self.step(Vec::new());
            if said.iter().any(|m| matches!(m, EngineMessage::Woke { .. })) {
                self.step_seconds = STEP;
                return (polls, said);
            }
            let loud = said.iter().find(|m| {
                !matches!(
                    m,
                    EngineMessage::Clock { .. }
                        | EngineMessage::Diagnostic(_)
                        | EngineMessage::Status(_)
                        | EngineMessage::PromptExchange { .. }
                )
            });
            assert!(loud.is_none(), "{loud:?}");
        }
        panic!("the player sleeps on and on");
    }
}

fn woken(said: &[EngineMessage]) -> (&Waking, f64) {
    said.iter()
        .find_map(|message| match message {
            EngineMessage::Woke { by, slept } => Some((by, *slept)),
            _ => None,
        })
        .expect("the player wakes")
}

#[test]
fn a_night_in_bed_is_lived_through_and_told_in_the_morning() {
    let mut city = City::lodged(NIGHT);
    let bed = by_the_bed(&city);
    let asked = city.cognition.prompts().len();
    let said = city.sleep(Office::Dayspring, bed);
    assert!(succeeded(&said, "sleep"), "{said:?}");
    let started = Instant::now();
    let (polls, mut said) = city.through_the_night(4_000);
    let took = started.elapsed().as_secs_f64();
    println!(
        "NIGHT: {polls} polls in {took:.1} s, {:.2} ms a poll",
        took * 1e3 / polls as f64
    );
    let (by, slept) = woken(&said);
    assert_eq!(*by, Waking::Bell(Office::Dayspring));
    assert!((slept - 10.0 / 24.0).abs() < 0.002, "{slept}");
    let time = city.time();
    assert_eq!((time.day, time.office), (1, Office::Dayspring));
    assert!(time.fraction < 7.02 / 24.0);

    // The morning is told whole, as it is after a load.
    said.extend(city.step(Vec::new()));
    let told = said.iter().find_map(|message| match message {
        EngineMessage::Ready { snapshot, .. } => Some(snapshot),
        _ => None,
    });
    let told = told.expect("everything anew");
    assert!(told.actors.len() > 400);
    for actor in &told.actors {
        let at = city.position_of(actor.id.as_str());
        assert!(actor.position_m.distance(at) < 0.5, "{}", actor.id);
    }
    for hot in [
        |m: &EngineMessage| matches!(m, EngineMessage::Lamps { .. }),
        |m: &EngineMessage| matches!(m, EngineMessage::Dogs { .. }),
        |m: &EngineMessage| matches!(m, EngineMessage::Lodging(l) if l.is_let),
    ] {
        said.extend(city.step(Vec::new()));
        assert!(said.iter().any(hot));
    }

    // Nobody was asked for a turn, but for those who thought the day over.
    let prompts = city.cognition.prompts();
    let night = reflections(&said).len();
    assert!(
        prompts.len() > asked && city.engine.night().totals().0 > 0,
        "{night} reflections"
    );
    let exchanged = prompts.len() - asked;
    let (reflected, _) = city.engine.night().totals();
    assert!(
        exchanged as u64 <= reflected + 1,
        "{exchanged} of {reflected}"
    );
}

/// Gude, Lise, Rohese and Jonet go up to their beds over the Ox in the night, by the stair and
/// through their own doors, and are down in the taproom again in the morning.
#[test]
fn the_neighbours_sleep_over_the_ox_and_come_down_again() {
    let mut city = City::lodged(NIGHT);
    let bed = by_the_bed(&city);
    let abed = |city: &City| {
        let who = neighbours::sleepers(city.engine.world());
        who.map(|(k, _)| k).collect::<Vec<_>>()
    };
    assert!(abed(&city).is_empty());
    city.sleep(Office::Dayspring, bed);
    city.step_seconds = STEP_SECONDS;
    while city.time().fraction > 0.5 || city.time().fraction < 4.0 / 24.0 {
        city.step(Vec::new());
    }
    assert_eq!(abed(&city), [0, 1, 2, 3], "at four in the morning");
    for (k, one) in NEIGHBOURS.iter().enumerate() {
        let at = city.position_of(one.id);
        let rooms = city.engine.world().nav.as_deref().unwrap().rooms();
        let space = rooms
            .space_of(at)
            .map(|space| rooms.spaces[space].id.as_str());
        assert_eq!(space, Some(["ox_mere", "ox_mere", "ox_dunn", "ox_pell"][k]));
        let door = city.engine.world().door_states.get(one.door);
        assert_ne!(door, Some(&DoorState::Open), "{} is left open", one.door);
    }
    while city.time().fraction < 7.5 / 24.0 {
        city.step(Vec::new());
    }
    assert!(abed(&city).is_empty(), "at half past seven");
    // Out of the door and about the town, and not on the last step of the stair.
    let foot = node(&city, "ox_foot");
    for one in &NEIGHBOURS {
        let at = city.position_of(one.id);
        let nav = city.engine.world().nav.as_deref().unwrap();
        // One of them has the dough in the kitchen below.
        let kneads = PLACES
            .iter()
            .any(|place| place.who == one.id && place.at.distance(at) < 0.5);
        let out = at.y < 0.92 && nav.is_walkable(at.x, at.z) && at.distance(foot) > 4.0;
        assert!(out || kneads, "{} is at {at:?}", one.id);
    }
    let known = &city.engine.world().tenancy.as_ref().unwrap().neighbours;
    assert!(known.homecomings.is_empty());
}

/// What the night still owed is thought over in the morning, up to High Wick and no longer.
#[test]
fn a_night_that_took_seconds_is_thought_over_in_the_morning() {
    let mut city = City::lodged(Office::Lamplight);
    let bed = by_the_bed(&city);
    // The evening goes at sixty times, so that the curfew and its bedtimes come while the player
    // is awake, and the night at its own pace.
    city.step(vec![
        EngineCommand::CycleTimeScale,
        EngineCommand::CycleTimeScale,
    ]);
    while city.time().office == Office::Lamplight {
        city.now += STEP;
        city.engine.poll(city.now, Vec::new());
    }
    city.sleep(Office::Kindling, bed);
    // The model is slow, and its first answer is not there before the morning.
    while city.time().office != Office::Dayspring {
        city.now += STEP_SECONDS;
        city.engine.poll(city.now, Vec::new());
    }
    let (reflected, dropped) = city.engine.night().totals();
    assert_eq!((reflected, dropped), (0, 0));
    // One is out, and the rest wait for it.
    let owed = city.engine.night().owed() as u64 + 1;
    assert!(owed > 10, "{owed}");
    // Out of everybody's way, who would have to be answered first.
    city.step_seconds = STEP_SECONDS;
    let away = city.stand_at(FAR_CORNER);
    city.step(vec![away]);
    while city.time().office == Office::Dayspring {
        city.step(Vec::new());
    }
    let (reflected, dropped) = city.engine.night().totals();
    println!("NIGHT: {reflected} thought it over in the morning, {dropped} did not");
    assert!(
        reflected >= owed && dropped == 0,
        "{reflected} of {owed}, {dropped}"
    );
}

#[test]
fn a_word_the_law_and_their_own_will_wake_the_sleeper_before_the_bell() {
    let mut city = City::lodged(NIGHT);
    let bed = by_the_bed(&city);
    // The clock is at ten times by the T key, and a night goes at its own pace.
    city.step(vec![EngineCommand::CycleTimeScale]);
    let asleep = |city: &mut City| {
        city.step_seconds = STEP_SECONDS;
        let said = city.sleep(Office::Dayspring, bed);
        assert!(succeeded(&said, "sleep"), "{said:?}");
        for _ in 0..25 {
            let said = city.step(Vec::new());
            assert!(!said.iter().any(|m| matches!(m, EngineMessage::Woke { .. })));
        }
    };
    let line = |said: &[EngineMessage]| {
        let (by, slept) = woken(said);
        assert!((0.0028..0.0032).contains(&slept), "{slept}");
        match by {
            Waking::Roused(line) => line.clone(),
            by => format!("{by:?}"),
        }
    };
    asleep(&mut city);
    let said = city.step(vec![EngineCommand::PlayerWake]);
    assert_eq!(line(&said), "Themselves");

    asleep(&mut city);
    let bertran = ActorId::from_raw(HOST);
    let world = city.engine.world_mut();
    let body = world.characters.get_mut(&bertran).expect("Bertran");
    body.state.position_m = bed + Vec3::new(0.3, 0.0, 0.3);
    let words = serde_json::json!({"text": "Wake up, there is smoke.", "target": PLAYER});
    apply_action(world, &bertran, "say", &words).expect("said");
    let said = city.step(Vec::new());
    assert!(line(&said).contains("there is smoke"), "{said:?}");

    asleep(&mut city);
    let (officer, target) = ("Ede Clove".to_string(), None);
    let said = city.step(vec![EngineCommand::DebugSeize { officer, target }]);
    assert_eq!(line(&said), "the law is at your bed");
    let refused = city.sleep(Office::Dayspring, bed);
    assert!(!succeeded(&refused, "sleep"), "held");
}

#[test]
fn one_sleeps_only_in_ones_own_bed() {
    let mut city = City::lodged(NIGHT);
    let bed = by_the_bed(&city);
    let door = node(&city, "ox_chamber_in");
    assert!(!succeeded(&city.sleep(Office::Dayspring, door), "sleep"));
    city.engine.world_mut().tenancy.as_mut().unwrap().lease = None;
    assert!(!succeeded(&city.sleep(Office::Dayspring, bed), "sleep"));
}

// ---------------------------------------------------- when the rent does not come

/// The rent came due at Lamplight the day before, and nothing came of it. At noon Bertran leaves
/// his pot, goes up the stair, knocks at the red door and waits, and is at his pot again an hour
/// later. When three days have gone the lock is turned, and the house talks of it.
#[test]
fn bertran_goes_up_about_the_rent_and_has_the_lock_turned() {
    let mut city = City::lodged_on_a_workday();
    let door = node(&city, "ox_before_chamber");
    let lease = |city: &mut City, days: f64| {
        let now = city.time().game_days();
        let tenancy = city.engine.world_mut().tenancy.as_mut().unwrap();
        let lease = tenancy.lease.as_mut().unwrap();
        match lease.late {
            None => lease.due = now - days,
            Some(_) => lease.late = Some(now - days),
        }
    };
    lease(&mut city, 13.0 / 24.0);
    city.step_seconds = STEP_SECONDS;
    let told = |said: &[EngineMessage], words: &str| {
        said.iter().any(|m| {
            matches!(m, EngineMessage::Lodging(Lodging { notice: Some((_, line)), .. })
                if line.contains(words))
        })
    };
    let until = |city: &mut City, words: &str, hour: f64| {
        while city.time().fraction < hour / 24.0 {
            let said = city.step(Vec::new());
            if told(&said, words) {
                return city.time().fraction * 24.0;
            }
        }
        panic!("nothing of {words:?} by {hour}");
    };
    until(&mut city, "rent day: you owe 24 sparks", 8.0);
    let knocked = until(&mut city, "It's only Bertran", 14.0);
    assert!((12.0..13.0).contains(&knocked), "at {knocked}");
    let at = city.position_of(HOST);
    assert!(at.distance(door) < 1.3, "{at:?}");
    until(&mut city, "I can hear you in there", 14.0);
    until(&mut city, "Next week, then", 14.0);
    while city.time().fraction < 15.0 / 24.0 {
        city.step(Vec::new());
    }
    let down = city.position_of(HOST);
    let lane = cathedral_sim::round::ox_room::LANE;
    assert!(
        down.y < 2.0 && down.distance(lane) < 4.0,
        "{down:?} {lane:?}"
    );

    // Somewhere else in the city three days later, which the clock need not live through.
    let away = city.stand_at(FAR_CORNER);
    city.step(vec![away]);
    lease(&mut city, arrears::TURNED);
    let said = city.step(Vec::new());
    let chalked = said.iter().any(|m| {
        matches!(m, EngineMessage::Lodging(Lodging { chalked: Some(words), is_home: false, .. })
            if words.contains("LOCK CHANGED"))
    });
    assert!(chalked, "{said:?}");
    let world = city.engine.world();
    let word = world
        .knowledge
        .facts()
        .map(|(_, fact)| fact)
        .find(|fact| fact.said.contains("had the lock turned on the lodger"));
    assert!(word.is_some_and(|word| word.claimant().is_some_and(|who| who.as_str() == HOST)));
}

const ON_THE_SLATE: [&str; 6] = ["g4ewt", "g7tbn", "g8rnn", "g3ans", "p0039", "hrnsk"];

#[test]
fn those_who_owe_bertran_are_where_he_says() {
    let mut city = City::lodged_on_a_workday();
    city.step_seconds = STEP_SECONDS;
    let sparks = |city: &City, who: &str| {
        let world = city.engine.world();
        world.spendable_sparks(&ActorId::from_raw(who))
    };
    let until = |city: &mut City, hour: f64| {
        while city.time().fraction < hour / 24.0 {
            city.step(Vec::new());
        }
    };
    let near = |city: &City, who: &str, place: &str| {
        let world = city.engine.world();
        let place = world.places.named(place).expect("a place").point;
        world.characters[who].position_m().distance(place)
    };
    for who in ON_THE_SLATE {
        assert!(sparks(&city, who) >= 2, "{who} has nothing to pay with");
    }
    until(&mut city, 10.0);
    assert!(near(&city, "hrnsk", "The Harne Gate") < 20.0);
    for _ in 0..3 {
        city.deal(HOST, LodgingAct::AskSlate);
    }
    let yours = ActorId::from_raw("player");
    let before = city.engine.world().spendable_sparks(&yours);
    city.deal("g8rnn", LodgingAct::Collect);
    assert_eq!(sparks(&city, "player"), before, "tomorrow, he says");
    until(&mut city, 15.0);
    city.deal("g8rnn", LodgingAct::Collect);
    let paid = sparks(&city, "player") - before;
    assert!(paid > 0, "nobody comes back");

    // Before the Ox at Lamplight, in drink.
    until(&mut city, 20.25);
    city.deal("g4ewt", LodgingAct::Collect);
    let held = sparks(&city, "player") - before;
    assert!(held > paid);
    let his = sparks(&city, HOST);
    city.deal(HOST, LodgingAct::HandOver);
    assert_eq!(sparks(&city, "player"), before + held / 3);
    assert_eq!(sparks(&city, HOST), his + held - held / 3);
}

// ------------------------------------------------------- who comes about the room

/// Change what the two who come about the room know of it.
fn with_callers(city: &mut City, change: impl FnOnce(&mut serde_json::Value)) {
    let tenancy = city.engine.world_mut().tenancy.as_mut().unwrap();
    let mut callers = serde_json::to_value(&tenancy.callers).unwrap();
    change(&mut callers);
    tenancy.callers = serde_json::from_value(callers).unwrap();
}

fn of_callers(city: &City, who: &str, what: &str) -> serde_json::Value {
    let tenancy = city.engine.world().tenancy.as_ref().unwrap();
    serde_json::to_value(&tenancy.callers).unwrap()[who][what].clone()
}

/// The first Bellday morning Nan walks from her house in the dark and up the stair, waits at the
/// red door until it is day, knocks, and says what she thinks of it all to whoever comes out.
#[test]
fn nan_comes_up_on_bellday_morning() {
    let clock = WorldClock::new(3_600.0, NIGHT, 6, 0.1);
    let mut city = City::lodged_as(EngineConfig {
        clock,
        ..config(NIGHT)
    });
    let door = node(&city, "ox_before_chamber");
    city.step_seconds = STEP_SECONDS;
    let told = |said: &[EngineMessage], words: &str| {
        said.iter().any(|m| {
            matches!(m, EngineMessage::Lodging(Lodging { notice: Some((_, line)), .. })
                if line.contains(words))
        })
    };
    loop {
        let said = city.step(Vec::new());
        let hour = city.time().fraction * 24.0;
        if told(&said, "I've not come up all those stairs") {
            assert!((7.0..7.1).contains(&hour), "she is there only at {hour}");
            break;
        }
        assert!(
            !(7.1..21.0).contains(&hour),
            "no Nan by {hour}: {:?}",
            city.position_of(NAN)
        );
    }
    assert!(city.position_of(NAN).distance(door) < 1.3);
    let out = node(&city, "ox_turn").lerp(door, 0.6);
    let command = city.stand_at(out);
    city.step(vec![command]);
    while city.time().fraction < 7.4 / 24.0 {
        city.step(Vec::new());
    }
    assert_eq!(
        of_callers(&city, "nan", "been"),
        true,
        "she goes away without a word"
    );
    // And she is home again, or in the cathedral, half an hour after she has gone.
    while city.time().fraction < 10.5 / 24.0 {
        city.step(Vec::new());
    }
    assert!(city.position_of(NAN).distance(door) > 30.0);
}

fn pikes(city: &City, what: &str) -> serde_json::Value {
    of_callers(city, "pike", what)
}

/// Poll until `done`, which it is by five in the afternoon of `day`.
fn until(city: &mut City, what: &str, day: i64, done: impl Fn(&City) -> bool) {
    while !done(city) {
        let time = city.time();
        let late = time.day > day || time.day == day && time.fraction > 17.0 / 24.0;
        assert!(!late, "{what}: {:?}", city.position_of(PIKE));
        city.step(Vec::new());
    }
}

/// Clemence Pike hears of the room, comes to Bertran at his pot within the day, and wants a name
/// and a reason. The lodger lets him buy the licence.
fn asked_by_pike() -> City {
    let mut city = City::lodged_on_a_workday();
    with_callers(&mut city, |callers| {
        callers["pike"]["heard"] = 1.0.into();
        callers["pike"]["day"] = 1.into();
    });
    city.step_seconds = STEP_SECONDS;
    until(&mut city, "asks", 1, |city| pikes(city, "asked") == true);
    assert!(city.position_of(PIKE).distance(city.position_of(HOST)) < 2.6);
    let beside = city.position_of(HOST) + Vec3::new(1.2, 0.0, 0.0);
    let command = city.stand_at(beside);
    city.step(vec![command]);
    until(&mut city, "tells", 1, |city| pikes(city, "told") == true);
    city.deal(HOST, LodgingAct::Licence);
    city
}

#[test]
fn clemence_pike_comes_to_the_pot_for_a_name() {
    asked_by_pike();
}

/// The day after she comes for the answer.
fn clemence_pike_comes_back_for_the_answer() {
    let mut city = asked_by_pike();
    let away = city.stand_at(FAR_CORNER);
    city.step(vec![away]);
    until(&mut city, "comes back", 2, |city| {
        !pikes(city, "outcome").is_null()
    });
    assert!(callers::is_licensed(city.engine.world()));
}

on_level_ground!(
    a_night_in_bed_is_lived_through_and_told_in_the_morning,
    the_neighbours_sleep_over_the_ox_and_come_down_again,
    bertran_goes_up_about_the_rent_and_has_the_lock_turned,
    those_who_owe_bertran_are_where_he_says,
    nan_comes_up_on_bellday_morning,
    clemence_pike_comes_back_for_the_answer,
);
