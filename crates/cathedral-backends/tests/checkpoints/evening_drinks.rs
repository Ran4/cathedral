//! What there is to drink of an evening at the Hungry Ox, with the shipped cast, in both cities: who
//! brings it, what it costs, the rounds, and what is left of it after a save.
use super::evening::{before_the_bell, until};
use super::*;
use cathedral_sim::{
    evening::{
        EveningAct, EveningView, Key, ale,
        drinks::{Act, Drink, LADLE, SIPS},
        seats::{self, Number, PLACES, Room, seat},
    },
    slate,
    tenancy::{HOST, LodgingAct},
};

/// Where whoever draws the ale stands.
const CASKS: Vec3 = Vec3::new(-229.625, cathedral_sim::WALK_Y, -333.375);

/// An evening, and what the game has been told of it.
struct Night {
    city: City,
    view: EveningView,
    told: Vec<String>,
}

fn player() -> ActorId {
    ActorId::from_raw(PLAYER)
}

impl Night {
    /// At so many hours of it, with the player in the far corner of the city.
    fn at(hour: f64) -> Self {
        let mut city = before_the_bell(FAR_CORNER);
        until(&mut city, hour);
        Self::of(city)
    }

    fn of(mut city: City) -> Self {
        city.step_seconds = STEP * 4.0;
        Self {
            city,
            view: EveningView::default(),
            told: Vec::new(),
        }
    }

    fn take(&mut self, said: &[EngineMessage]) {
        for message in said {
            match message {
                EngineMessage::Evening(view) => {
                    let before = self.view.notice.as_ref().map_or(0, |(count, _)| *count);
                    self.view = (**view).clone();
                    if let Some((count, line)) = &self.view.notice
                        && *count > before
                    {
                        self.told.push(line.clone());
                    }
                }
                EngineMessage::Diagnostic(line) if line.starts_with("[evening]") => {
                    println!("  {line}");
                }
                _ => {}
            }
        }
    }

    fn step(&mut self, commands: Vec<EngineCommand>) {
        let said = self.city.step(commands);
        self.take(&said);
    }

    /// Let it run until `so`, or for so many seconds at most. Returns how many it took.
    fn wait(&mut self, most: f64, what: &str, so: impl Fn(&Self) -> bool) -> f64 {
        let began = self.city.now;
        while !so(self) {
            let gone = self.city.now - began;
            assert!(gone < most, "{what}: {:?} {:?}", self.view, self.told);
            self.step(Vec::new());
        }
        self.city.now - began
    }

    fn for_seconds(&mut self, seconds: f64) {
        let until = self.city.now + seconds;
        while self.city.now < until {
            self.step(Vec::new());
        }
    }

    fn line(&self, key: Key) -> Option<&str> {
        let chance = self.view.chances.iter().find(|chance| chance.key == key)?;
        Some(&chance.line)
    }

    /// The player is at `at`, and looks at `to`.
    fn stand(&mut self, at: Vec3, to: Vec3) {
        self.city.spatial_seq += 1;
        let yaw = (at.x - to.x).atan2(at.z - to.z);
        let updates = vec![SpatialActorUpdate::new(player(), at, Some(yaw))];
        let spatial_seq = self.city.spatial_seq;
        self.step(vec![EngineCommand::SpatialUpdate {
            spatial_seq,
            updates,
        }]);
    }

    /// Press a key that does something here.
    fn press(&mut self, key: Key) {
        let chance = self.view.chances.iter().find(|chance| chance.key == key);
        let act = chance.and_then(|chance| chance.act);
        let act = act.unwrap_or_else(|| panic!("{key:?} does nothing: {:?}", self.view.chances));
        self.press_act(act);
    }

    fn press_act(&mut self, act: EveningAct) {
        let at = self.city.position_of(PLAYER);
        let said = self.city.press(act, at);
        assert!(succeeded(&said, "evening"), "{act:?}: {said:?}");
        self.take(&said);
    }

    fn stage(&mut self, words: &str) {
        self.step(vec![EngineCommand::DebugEvening(words.into())]);
    }

    /// The player sits down on the first free seat of those.
    fn sit(&mut self, mut seats: std::ops::Range<Number>) -> Number {
        let world = self.city.engine.world();
        let free = seats.find(|&k| seats::taken_by(world, k).is_none());
        let free = free.expect("there is a seat free");
        let spot = seat(free);
        self.stand(spot.at, spot.seat.unwrap().at);
        self.press_act(EveningAct::Seats(seats::Act::Sit(free)));
        assert_eq!(self.view.seats.player, Some((free, spot)));
        free
    }

    /// Have that in mind, by the wheel.
    fn mean(&mut self, drink: Drink) {
        for _ in 0..4 {
            if self
                .line(Key::H)
                .is_some_and(|line| line.starts_with(&format!("ask for {},", drink.name())))
            {
                return;
            }
            self.press(Key::Up);
        }
        panic!("there is no {drink:?}: {:?}", self.view.chances);
    }

    fn full(&self) -> bool {
        self.view.drinks.mug.is_some_and(|mug| mug.left == SIPS)
    }

    fn drink_up(&mut self) {
        while self.view.drinks.mug.is_some_and(|mug| mug.left > 0) {
            let line = self.line(Key::E).map(str::to_string);
            assert!(
                line.as_ref().is_some_and(|line| line.starts_with("drink")),
                "{line:?}"
            );
            self.press(Key::E);
        }
    }

    fn slate(&self) -> u32 {
        slate::yours(self.city.engine.world())
    }

    fn felt(&self) -> f64 {
        ale::felt(self.city.engine.world(), &player())
    }

    fn pay(&mut self, sparks: u32) {
        let world = self.city.engine.world_mut();
        world.credit_sparks(&player(), sparks, "a_test").unwrap();
    }
}

/// From the long table: H asks for a pot, somebody of the house brings it, it goes on the slate, E
/// empties it pull by pull, and it can be felt.
#[test]
fn a_pot_is_brought_to_the_table_and_drunk() {
    let mut night = Night::at(2.0);
    let sits = night.sit(0..9);
    assert_eq!(
        night.line(Key::H),
        Some("ask for ale, 1 spark on the slate")
    );
    assert_eq!(night.line(Key::E), None);
    night.press(Key::H);
    assert_eq!(night.line(Key::H), Some("your ale is on its way"));
    let took = night.wait(60.0, "a pot of ale", Night::full);
    println!("DRINKS: {took:.0} s, and {:?}", night.told);
    assert!(took > 5.0, "it was there in {took:.1} s");
    let mug = night.view.drinks.mug.unwrap();
    assert_eq!((mug.drink, mug.at), (Drink::Ale, Some(sits)));
    assert_eq!(night.slate(), 1);
    assert!(night.told.last().unwrap().contains("chalks up 1 spark"));
    // Whoever brought it goes back to their own.
    night.for_seconds(1.0);
    assert!(night.view.drinks.brings.is_none());
    let before = night.felt();
    night.press(Key::E);
    assert_eq!(night.view.drinks.mug.unwrap().left, SIPS - 1);
    let thirst = |night: &Night| {
        night.city.engine.world().characters[&player()]
            .needs()
            .thirst
    };
    night.drink_up();
    assert!(thirst(&night) > 0.0);
    let felt = night.felt() - before;
    assert!((0.13..=0.16).contains(&felt), "{felt}");
    // An empty pot is nothing to drink from, and the next is asked for.
    assert_eq!(night.line(Key::E), None);
    assert!(night.line(Key::H).unwrap().starts_with("ask for ale"));
    // Of two pots of small ale one is paid for.
    for slate in [2, 2, 3] {
        night.mean(Drink::Small);
        night.press(Key::H);
        night.wait(60.0, "small ale", Night::full);
        assert_eq!(night.slate(), slate, "{:?}", night.told);
        night.drink_up();
    }
}

/// The player stands the table a round, and one of them stands the next. Whoever is drunk to drinks.
#[test]
fn a_round_comes_back_and_a_pot_is_lifted_in_return() {
    let mut night = Night::at(2.0);
    night.sit(0..9);
    night.wait(120.0, "company", |night| night.view.drinks.pots.len() >= 3);
    night.pay(20);
    night.step(Vec::new());
    night.press(Key::Down);
    let line = night.line(Key::H).unwrap().to_string();
    println!("DRINKS: {line}");
    assert!(line.starts_with("stand the table a round, "), "{line}");
    let cost: u32 = line.split(' ').rev().nth(1).unwrap().parse().unwrap();
    let pots = night.view.drinks.pots.len() as u32;
    assert!((2..=2 * pots + 1).contains(&cost), "{line} for {pots}");
    night.press(Key::H);
    assert_eq!(night.line(Key::H), Some("the round is on its way"));
    night.wait(60.0, "the round", Night::full);
    let full = |night: &Night| {
        night
            .view
            .drinks
            .pots
            .iter()
            .all(|(_, pot)| pot.left >= SIPS - 1)
    };
    assert!(full(&night), "{:?}", night.view.drinks);
    let world = night.city.engine.world();
    let paid = 20 - world.spendable_sparks(&player());
    println!("DRINKS: {paid} paid, {:?}", night.told);
    assert!(
        paid.abs_diff(cost) <= 3 && night.slate() == 0,
        "{paid}, {cost}"
    );
    assert!(world.spendable_sparks(&ActorId::from_raw(HOST)) >= paid);
    // They lift their pots when it has come.
    night.wait(5.0, "they lift their pots", |night| {
        night.view.drinks.pots.iter().all(|(_, pot)| pot.toasts > 0)
    });
    // The player looks at one of them, and the line has changed.
    let (who, pot) = night.view.drinks.pots[0].clone();
    let at = night.city.position_of(PLAYER);
    let theirs = pot.at.and_then(|k| seat(k).seat).unwrap().at;
    night.stand(at, theirs);
    let line = night.line(Key::E).unwrap().to_string();
    println!("DRINKS: {line}");
    assert!(line.starts_with("drink to "), "{line}");
    let toasts = |night: &Night| {
        let mut pots = night.view.drinks.pots.iter();
        pots.find(|(other, _)| *other == who).unwrap().1.toasts
    };
    let before = toasts(&night);
    night.press(Key::E);
    assert_eq!(toasts(&night), before + 1);
    assert_eq!(night.view.drinks.mug.unwrap().toasts, 1);
    // One of them stands the next, and the player has the same again.
    let took = night.wait(600.0, "they stand one", |night| {
        night
            .told
            .iter()
            .any(|line| line.ends_with("stands the table a round"))
    });
    println!(
        "DRINKS: {took:.0} s until somebody stands the next: {:?}",
        night.told
    );
    night.wait(60.0, "their round", |night| night.full() && full(night));
    assert_eq!(night.slate(), 0);
    let left = night.city.engine.world().spendable_sparks(&player());
    assert_eq!(left, 20 - paid, "the player paid for it");
}

/// Small ale all evening: whoever stands a round, the player gets what they have in mind, and is as
/// sober as they came.
#[test]
fn one_can_drink_small_ale_all_evening() {
    let mut night = Night::at(2.0);
    night.sit(0..9);
    night.wait(120.0, "company", |night| night.view.drinks.pots.len() >= 2);
    night.mean(Drink::Small);
    night.pay(200);
    let mut pots = 0;
    let mut rounds = 0;
    while hours(&night) < 7.0 {
        night.for_seconds(5.0);
        let mug = night.view.drinks.mug;
        if mug.is_some_and(|mug| mug.left > 0) {
            assert_eq!(mug.unwrap().drink, Drink::Small);
            night.press(Key::E);
            continue;
        }
        let Some(line) = night.line(Key::H).map(str::to_string) else {
            continue;
        };
        if line.starts_with("ask for small ale") {
            pots += 1;
            if pots % 3 == 1
                && night.view.chances.iter().any(|it| {
                    it.key == Key::Down && it.act == Some(EveningAct::Drinks(Act::ForAll))
                })
            {
                night.press(Key::Down);
                rounds += 1;
            }
            night.press(Key::H);
        }
    }
    let theirs = night
        .told
        .iter()
        .filter(|line| line.ends_with("stands the table a round"));
    let theirs = theirs.count();
    println!(
        "DRINKS: {pots} pots, {rounds} rounds, {theirs} of theirs, {} on the slate",
        night.slate()
    );
    assert!(
        pots >= 12 && rounds > 3 && theirs > 1,
        "{pots} {rounds} {theirs}"
    );
    assert!(night.felt() < 0.2, "{}", night.felt());
    // And those at the table are merry, and no worse.
    let world = night.city.engine.world();
    for (who, _) in &night.view.drinks.pots {
        let felt = ale::felt(world, who);
        println!(
            "DRINKS: {who} {felt:.2}, {:?}",
            world.characters[who].name()
        );
        assert!(felt < 0.75, "{who} {felt}");
        assert!(felt == 0.0 || ale::is_grown(world, who));
    }
}

fn hours(night: &Night) -> f64 {
    let time = night.city.engine.world().current_time.unwrap();
    cathedral_sim::evening::hours(time).unwrap_or(8.0)
}

/// Wherever one can sit in the house somebody comes with the pot, and goes back again.
#[test]
fn every_table_of_the_house_is_served() {
    let mut night = Night::at(2.0);
    let mut longest = 0.0_f64;
    for place in PLACES.iter().filter(|place| !place.name.is_empty()) {
        let world = night.city.engine.world();
        // Those of the house have the two seats at the table by the door.
        if (place.first..place.end).all(|k| seats::taken_by(world, k).is_some()) {
            println!("DRINKS: nobody else sits {}", place.name);
            continue;
        }
        let sits = night.sit(place.first..place.end);
        night.wait(1.0, "an empty table", |night| {
            night.view.drinks.mug.is_none_or(|mug| mug.left == 0)
        });
        night.press(Key::H);
        let took = night.wait(75.0, place.name, |night| {
            night
                .view
                .drinks
                .mug
                .is_some_and(|mug| mug.at == Some(sits) && mug.left == SIPS)
        });
        println!(
            "DRINKS: {took:.0} s to seat {sits} {} of {:?}",
            place.name, place.room
        );
        longest = longest.max(took);
        night.drink_up();
        night.press(Key::P);
    }
    assert!(longest < 60.0);
    // Nobody is kept after that, and the two of them stand where they stood.
    night.for_seconds(40.0);
    for (who, at) in [
        ("p001e", [-233.625, -331.875]),
        ("p001g", [-227.875, -330.125]),
    ] {
        let now = night.city.position_of(who);
        let far = (now.x - at[0]).hypot(now.z - at[1]);
        assert!(far < 0.5, "{who} is {far:.1} m off");
    }
}

/// On their feet the player gets it over the cask, walks about with it, sits down with it, and gives the
/// pot back when they go.
#[test]
fn a_pot_goes_along_in_the_hand() {
    let mut night = Night::at(2.0);
    let at = CASKS + Vec3::new(0.5, 0.0, 1.5);
    night.stand(at, CASKS);
    assert_eq!(
        night.line(Key::H),
        Some("ask for ale, 1 spark on the slate")
    );
    night.press(Key::H);
    let took = night.wait(30.0, "a pot over the cask", Night::full);
    println!("DRINKS: {took:.0} s over the cask");
    assert_eq!(night.view.drinks.mug.unwrap().at, None);
    assert_eq!(night.line(Key::E), Some("drink"));
    night.press(Key::E);
    let sits = night.sit(0..9);
    night.for_seconds(1.0);
    let mug = night.view.drinks.mug.unwrap();
    assert_eq!((mug.at, mug.left), (Some(sits), SIPS - 1));
    night.press(Key::P);
    night.for_seconds(1.0);
    assert_eq!(night.view.drinks.mug.unwrap().at, None);
    // Before a free seat E sits down, and out on the floor it drinks. An empty one is taken from them,
    // and a full one is not carried out into the city.
    assert_eq!(night.line(Key::E), Some("sit down at the long table"));
    night.stand(at, CASKS);
    night.drink_up();
    night.wait(20.0, "the empty pot", |night| {
        night.view.drinks.mug.is_none()
    });
    night.stage("drinks mead");
    assert!(night.full());
    night.stand(FAR_CORNER, CASKS);
    night.for_seconds(1.0);
    assert!(night.view.drinks.mug.is_none());
    assert_eq!(
        night.told.last().unwrap(),
        "you give the house its pot back"
    );
}

/// Hot spiced wine is Renna Tapster's, and nothing that one has on a slate.
#[test]
fn hot_spiced_wine_is_only_rennas() {
    let mut night = Night::at(1.0);
    night.sit(0..9);
    for _ in 0..8 {
        assert!(!night.line(Key::H).unwrap().contains("wine"));
        night.press(Key::Up);
    }
    night.press(Key::P);
    let renna = night.city.position_of(LADLE);
    night.stand(renna + Vec3::new(1.2, 0.0, 0.0), renna);
    assert_eq!(
        night.line(Key::H),
        Some("a cup of hot spiced wine, 4 sparks in the hand")
    );
    night.pay(5);
    night.step(Vec::new());
    assert_eq!(
        night.line(Key::H),
        Some("ask for a cup of hot spiced wine, 4 sparks")
    );
    night.press(Key::H);
    let world = night.city.engine.world();
    assert_eq!(world.spendable_sparks(&player()), 1);
    assert_eq!(night.view.drinks.mug.unwrap().drink, Drink::Wine);
    night.drink_up();
    assert!(night.felt() > 0.15);
}

/// What is on the slate is paid at Bertran's side, and he never asks for it.
#[test]
fn the_slate_is_paid_at_bertrans_side() {
    let mut night = Night::at(1.0);
    night.sit(0..9);
    for _ in 0..2 {
        night.mean(Drink::Mead);
        night.press(Key::H);
        night.wait(60.0, "mead", Night::full);
        night.drink_up();
    }
    assert_eq!(night.slate(), 4);
    let world = night.city.engine.world();
    let said = cathedral_sim::tenancy::account(world).join(" ");
    assert!(said.contains("You have drunk for 4 sparks"), "{said}");
    night.press(Key::P);
    night.pay(3);
    for left in [1, 0] {
        let position_m = night.city.position_of(HOST) + Vec3::new(0.9, 0.0, 0.0);
        night.city.spatial_seq += 1;
        let command = EngineCommand::PlayerLodging {
            request_id: "pays".into(),
            act: LodgingAct::PayTab,
            position_m,
            spatial_seq: night.city.spatial_seq,
        };
        let said = night.city.step(vec![command]);
        assert!(succeeded(&said, "pays"), "{said:?}");
        assert_eq!(night.slate(), left);
        night.pay(1);
    }
}

/// After the last round there is one pot more for each, and then no more.
#[test]
fn nobody_is_served_after_the_last_round() {
    let mut night = Night::at(2.0);
    night.sit(0..9);
    night.wait(120.0, "company", |night| night.view.drinks.pots.len() >= 2);
    night.stage("drinks last");
    night.press(Key::H);
    night.wait(90.0, "the last pot", Night::full);
    night.drink_up();
    night.wait(90.0, "the casks are shut", |night| {
        night.line(Key::H) == Some("the casks are shut for the night")
    });
    // Nobody comes round any more.
    night.for_seconds(400.0);
    assert!(
        night.view.drinks.pots.iter().all(|(_, pot)| pot.left == 0),
        "{:?}",
        night.view.drinks
    );
}

/// A save while the pot is on its way: the loaded evening brings it as the other does.
#[test]
fn a_pot_on_its_way_comes_after_a_save() {
    let mut night = Night::at(2.0);
    night.sit(0..9);
    night.wait(120.0, "company", |night| night.view.drinks.pots.len() >= 2);
    night.press(Key::H);
    night.wait(40.0, "it is on its way", |night| {
        night.view.drinks.brings.is_some()
    });
    let saved = night.city.capture();
    let again = City::restored(&saved, night.city.spatial_seq).expect("restores");
    assert!(again.engine.world().evening == night.city.engine.world().evening);
    let mut again = Night::of(again);
    let took = [&mut night, &mut again].map(|night| {
        let took = night.wait(40.0, "the pot", Night::full);
        assert_eq!(night.slate(), 1);
        took
    });
    assert!((took[0] - took[1]).abs() < 1.0, "{took:?}");
}

/// What those at the table and those who wait on it are told, and may do about it.
#[test]
fn the_prompts_say_what_there_is() {
    let mut night = Night::at(2.0);
    night.sit(0..9);
    night.wait(120.0, "company", |night| night.view.drinks.pots.len() >= 2);
    night.press(Key::H);
    night.wait(60.0, "a pot of ale", Night::full);
    let world = night.city.engine.world();
    for (who, _) in &night.view.drinks.pots {
        let brief = cathedral_sim::evening::briefing(world, who).unwrap();
        let may = cathedral_sim::evening::offers(world, who);
        println!("DRINKS: {who}: {brief}\n  {may:?}");
        assert!(
            brief.contains("drinks ale") && !may.is_empty(),
            "{brief} {may:?}"
        );
    }
    let waits = ActorId::from_raw("p001g");
    night.drink_up();
    night.press(Key::P);
    let at = night.city.position_of("p001g");
    night.stand(at + Vec3::new(0.5, 0.0, 1.0), at);
    assert_eq!(night.line(Key::H), None);
    night.sit(0..9);
    let world = night.city.engine.world();
    let brief = cathedral_sim::evening::briefing(world, &waits).unwrap();
    println!(
        "DRINKS: p001g: {brief}\n  {:?}",
        cathedral_sim::evening::offers(world, &waits)
    );
    assert!(brief.contains("two pots for a spark"), "{brief}");
    let args = serde_json::json!({"what": "bring_cider"});
    let world = night.city.engine.world_mut();
    cathedral_sim::actions::apply_action(world, &waits, "join_in", &args).expect("she brings it");
    night.wait(40.0, "cider", |night| {
        night
            .view
            .drinks
            .mug
            .is_some_and(|mug| mug.drink == Drink::Cider)
    });
    assert_eq!(seats::place_of(0).unwrap().room, Room::Taproom);
}

on_level_ground![
    a_pot_is_brought_to_the_table_and_drunk,
    a_round_comes_back_and_a_pot_is_lifted_in_return,
    every_table_of_the_house_is_served,
    hot_spiced_wine_is_only_rennas,
    the_slate_is_paid_at_bertrans_side
];
