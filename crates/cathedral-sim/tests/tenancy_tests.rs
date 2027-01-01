//! The room above the Ox (`features/eget_rum.md`): what one press does at the
//! keeper's side, the first week in the hand and on the slate, the key and its
//! door, the rent falling due, paying ahead, and giving the room up, what one
//! sets down there, and what the neighbours come to know of the lodger. Every
//! rule is played in both cities, which have the room in the same place.

mod prompt_support;
mod streets;

use std::sync::{Arc, LazyLock};

use cathedral_sim::{
    ActorId, Character, CharacterSheet, Control, EconomicClass, ItemId, NavData, Office, Presence,
    Vec3, WALK_Y, World, WorldClock, apply_action,
    keepsakes::{self, Room},
    neighbours::{self, NEIGHBOURS, Terms},
    rooms::{DOOR_REACH_M, DoorOp, DoorState, ROOMS_JSON, operate_door},
    tenancy::{self, Chance, DOOR, HOST, LodgingAct, RENT},
    things,
};
use serde_json::json;
use streets::streets;

static NAV: LazyLock<Arc<NavData>> = LazyLock::new(|| {
    Arc::new(
        streets()
            .with_rooms(ROOMS_JSON)
            .expect("the rooms layer attaches"),
    )
});

/// Some way into the street, where the two deal. Nothing here asks where the
/// pot is.
const BY_THE_POT: Vec3 = Vec3::new(-230.0, WALK_Y, -345.0);
const BEFORE_IT: Vec3 = Vec3::new(-228.0, WALK_Y, -345.0);
const OFF_DOWN_THE_CUT: Vec3 = Vec3::new(-190.0, WALK_Y, -345.0);

/// Dayspring on day 3, a Fourth.
fn clock() -> WorldClock {
    WorldClock::new(1440.0, Office::Dayspring, 3, 0.0)
}

fn add(world: &mut World, id: &str, name: &str, at: Vec3, control: Control) -> ActorId {
    world.add_character(Character::from_sheet(CharacterSheet {
        pockets: Vec::new(),
        frontbutt: None,
        id: ActorId::from_raw(id),
        name: name.into(),
        control,
        back_story: "test".into(),
        location_description: "the Ox".into(),
        appearance: Default::default(),
        voice_key: None,
        position_m: at,
        facing_yaw: 0.0,
        holds: Vec::new(),
        goal: "None".into(),
        memories: Vec::new(),
        knows: Default::default(),
        lore: None,
        presence: Presence::InCity,
        presence_epoch: 0,
        economic_class: EconomicClass::Resident,
    }));
    ActorId::from_raw(id)
}

struct Ox {
    world: World,
    you: ActorId,
    host: ActorId,
}

impl Ox {
    /// The keeper and the player face to face, the player with `sparks`.
    fn with(sparks: u32) -> Self {
        let mut world = World::new();
        world.nav = Some(Arc::clone(&NAV));
        world.door_states = NAV.rooms().initial_states();
        world.current_time = Some(clock().at(0.0));
        let host = add(
            &mut world,
            HOST,
            "Bertran of the Ox",
            BY_THE_POT,
            Control::Llm,
        );
        let you = add(&mut world, "player", "You", BEFORE_IT, Control::Player);
        if sparks > 0 {
            world
                .credit_sparks(&you, sparks, "test:purse")
                .expect("sparks in hand");
        }
        assert!(tenancy::install(&mut world), "the room is to let");
        Ox { world, you, host }
    }

    fn chance(&self) -> (Option<LodgingAct>, String) {
        let Chance { act, line } = tenancy::chance(&self.world).expect("at his side");
        (act, line)
    }

    /// Press the key, which is to do `act`.
    fn press(&mut self, act: LodgingAct) -> String {
        assert_eq!(self.chance().0, Some(act));
        tenancy::act(&mut self.world, act).expect("it is offered")
    }

    fn take(&mut self) {
        self.press(LodgingAct::Ask);
        let act = self.chance().0.expect("a room to take");
        self.press(act);
    }

    fn sparks(&self) -> u32 {
        self.world.spendable_sparks(&self.you)
    }

    /// The clock at `fraction` of day `day`, and what falls due by then.
    fn at(&mut self, day: i64, fraction: f64) -> Vec<String> {
        let mut time = self.world.current_time.expect("a clock");
        time.day = day;
        time.fraction = fraction;
        self.world.current_time = Some(time);
        tenancy::tick(&mut self.world)
    }

    fn keys(&self) -> Vec<ItemId> {
        let pattern = tenancy::pattern(&self.world).expect("the door has a lock");
        self.world
            .fitting_keys(&self.you, &pattern)
            .cloned()
            .collect()
    }

    fn lease(&self) -> &tenancy::Lease {
        let tenancy = self.world.tenancy.as_ref().expect("installed");
        tenancy.lease.as_ref().expect("the room is let")
    }

    fn paper(&self) -> String {
        let tenancy = self.world.tenancy.as_ref().expect("installed");
        let paper = tenancy.paper.as_ref().expect("a reckoning in hand");
        self.world.things.texts[paper].body.clone()
    }

    fn place(&mut self, who: &ActorId, at: Vec3) {
        self.world
            .characters
            .get_mut(who)
            .expect("in the world")
            .state
            .position_m = at;
    }

    /// Hold `quantity` of `item` out to the keeper, and let him look at it.
    fn hold_out(&mut self, item: &ItemId, quantity: u32) -> Vec<String> {
        let args = json!({"item_id": item.as_str(), "target": HOST, "quantity": quantity});
        apply_action(&mut self.world, &self.you, "offer_item", &args).expect("held out");
        tenancy::tick(&mut self.world)
    }

    fn purse(&self) -> ItemId {
        self.world.characters[&self.you]
            .holds()
            .iter()
            .find(|id| self.world.items[*id].kind.as_str() == "spark")
            .expect("sparks in hand")
            .clone()
    }
}

/// The node of `rooms.json` called `id`.
fn node(id: &str) -> Vec3 {
    let rooms = NAV.rooms();
    rooms
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("rooms.json has no node {id}"))
        .at
}

#[test]
fn asking_names_the_price_and_taking_it_puts_the_key_in_the_hand() {
    let mut ox = Ox::with(20);
    assert!(ox.keys().is_empty());
    assert_eq!(
        ox.chance(),
        (
            Some(LodgingAct::Ask),
            "ask about the room above the taproom".into()
        )
    );
    ox.press(LodgingAct::Ask);
    assert_eq!(
        ox.chance(),
        (
            Some(LodgingAct::Take),
            "take the room above for 12 sparks a week".into()
        )
    );
    ox.press(LodgingAct::Take);
    assert_eq!(ox.sparks(), 20 - RENT);
    assert_eq!(ox.world.spendable_sparks(&ox.host), RENT);
    assert_eq!(ox.keys().len(), 1);
    assert_eq!((ox.lease().owed, ox.lease().ahead), (0, 0));
    assert_eq!(ox.lease().due, 10.75, "a week on, at Lamplight");
    assert!(
        ox.paper()
            .contains("Paid up to Fourth at Lamplight, day 10."),
        "{}",
        ox.paper()
    );
    assert!(tenancy::is_let(&ox.world));
    ox.world.assert_invariants();
    // The keeper has said it himself, each time.
    let said: Vec<_> = ox
        .world
        .drain_events()
        .into_iter()
        .filter(|event| event.kind == "say" && event.actor_id.as_ref() == Some(&ox.host))
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
}

#[test]
fn whoever_has_nothing_gets_the_first_week_on_the_slate() {
    let mut ox = Ox::with(0);
    ox.press(LodgingAct::Ask);
    ox.press(LodgingAct::TakeOnSlate);
    assert_eq!((ox.lease().owed, ox.lease().late), (RENT, None));
    assert_eq!(
        ox.chance(),
        (None, "you owe 12 sparks for the room above".into())
    );
    // It is nobody's fault before rent day, and both weeks are asked for then.
    ox.at(10, 0.74);
    assert_eq!((ox.lease().owed, ox.lease().late), (RENT, None));
    let lines = ox.at(10, 0.75);
    assert_eq!(lines, ["[lodging] rent day: 24 sparks on the slate"]);
    assert_eq!((ox.lease().owed, ox.lease().late), (24, Some(10.75)));
    assert_eq!(ox.lease().due, 17.75);
    assert!(ox.at(10, 0.8).is_empty(), "once");
}

#[test]
fn sparks_put_by_for_somebody_else_do_not_pay_the_rent() {
    let mut ox = Ox::with(15);
    let other = add(
        &mut ox.world,
        "other",
        "Other",
        OFF_DOWN_THE_CUT,
        Control::Llm,
    );
    ox.place(&other, BY_THE_POT);
    let args = json!({"item_id": ox.purse().as_str(), "target": "other", "quantity": 10});
    apply_action(&mut ox.world, &ox.you, "offer_item", &args).expect("held out");
    ox.press(LodgingAct::Ask);
    assert_eq!(ox.chance().0, Some(LodgingAct::TakeOnSlate));
}

#[test]
fn a_part_of_what_is_owed_buys_days() {
    let mut ox = Ox::with(0);
    ox.take();
    ox.at(12, 0.75);
    assert_eq!((ox.lease().owed, ox.lease().late), (24, Some(10.75)));
    ox.world
        .credit_sparks(&ox.you, 3, "test:wages")
        .expect("wages");
    assert_eq!(ox.chance().1, "pay 3 of the 24 sparks you owe for the room");
    ox.press(LodgingAct::Pay);
    assert_eq!(ox.lease().owed, 21);
    // Three sparks of twelve are a quarter of a week.
    assert_eq!(ox.lease().late, Some(12.5));
    ox.world
        .credit_sparks(&ox.you, 21, "test:more")
        .expect("wages");
    ox.press(LodgingAct::Pay);
    assert_eq!((ox.lease().owed, ox.lease().late), (0, None));
    assert_eq!(ox.sparks(), 0);
}

#[test]
fn four_weeks_may_be_paid_ahead_and_no_more() {
    let mut ox = Ox::with(200);
    ox.take();
    for _ in 0..4 {
        ox.press(LodgingAct::PayAhead);
    }
    assert_eq!(tenancy::chance(&ox.world), None);
    assert_eq!(ox.lease().ahead, 4 * RENT);
    assert!(ox.paper().contains("day 38."), "{}", ox.paper());
    // They are used up one a week, and only then is anything owed.
    for week in 1..=4 {
        ox.at(3 + 7 * week, 0.75);
        assert_eq!((ox.lease().owed, ox.lease().late), (0, None), "week {week}");
    }
    ox.at(38, 0.75);
    assert_eq!((ox.lease().owed, ox.lease().ahead), (RENT, 0));
}

#[test]
fn the_key_opens_the_red_door_and_nobody_is_locked_in() {
    let mut ox = Ox::with(20);
    let (before, within) = (node("ox_before_chamber"), node("ox_chamber_in"));
    let you = ox.you.clone();
    let door = NAV
        .rooms()
        .thresholds
        .iter()
        .find(|door| door.id == DOOR)
        .expect("the red door");
    assert!(door.is_near(before, DOOR_REACH_M) && door.is_near(within, DOOR_REACH_M));

    ox.place(&you, before);
    let refused = operate_door(&mut ox.world, &you, DOOR, DoorOp::Open).expect_err("locked");
    assert_eq!(refused.message, "the red door is locked");

    ox.place(&you, BEFORE_IT);
    ox.take();
    ox.place(&you, before);
    assert_eq!(
        operate_door(&mut ox.world, &you, DOOR, DoorOp::Open),
        Ok("You unlocks and opens the red door".into())
    );
    ox.place(&you, within);
    operate_door(&mut ox.world, &you, DOOR, DoorOp::Close).expect("shut behind you");
    operate_door(&mut ox.world, &you, DOOR, DoorOp::Lock).expect("and locked");
    // The key is gone, and the bolt still turns from within.
    let key = ox.keys()[0].clone();
    ox.world.consume_item_quantity(&you, &key, 1).expect("lost");
    assert!(ox.keys().is_empty());
    operate_door(&mut ox.world, &you, DOOR, DoorOp::Open).expect("nobody is locked in");
    operate_door(&mut ox.world, &you, DOOR, DoorOp::Close).expect("shut");
    operate_door(&mut ox.world, &you, DOOR, DoorOp::Lock).expect("bolted");
    ox.place(&you, before);
    assert!(operate_door(&mut ox.world, &you, DOOR, DoorOp::Open).is_err());
    assert_eq!(ox.world.door_states[DOOR], DoorState::Locked);

    // He has another cut, for four sparks.
    ox.place(&you, BEFORE_IT);
    let sparks = ox.sparks();
    ox.press(LodgingAct::NewKey);
    assert_eq!(ox.sparks(), sparks - tenancy::KEY);
    ox.place(&you, before);
    operate_door(&mut ox.world, &you, DOOR, DoorOp::Open).expect("the new key fits");
}

#[test]
fn the_key_held_out_gives_the_room_up_and_what_was_ahead_comes_back() {
    let mut ox = Ox::with(40);
    ox.take();
    ox.press(LodgingAct::PayAhead);
    assert_eq!(ox.sparks(), 16);
    let key = ox.keys()[0].clone();
    let lines = ox.hold_out(&key, 1);
    assert_eq!(lines, ["[lodging] player gave back the key"]);
    assert!(!tenancy::is_let(&ox.world));
    assert_eq!(ox.sparks(), 28, "the week ahead is paid out again");
    assert!(ox.keys().is_empty());
    assert!(ox.paper().contains("Given up."), "{}", ox.paper());
    assert_eq!(ox.world.door_states[DOOR], DoorState::Locked);
    ox.world.assert_invariants();
    // It can be had again.
    ox.take();
    assert!(tenancy::is_let(&ox.world));
}

#[test]
fn a_debt_outlives_the_lease_and_is_paid_before_another() {
    let mut ox = Ox::with(0);
    ox.take();
    let key = ox.keys()[0].clone();
    ox.hold_out(&key, 1);
    assert_eq!(tenancy::owed(&ox.world), RENT);
    assert_eq!(ox.chance().0, None);
    ox.world
        .credit_sparks(&ox.you, 12, "test:wages")
        .expect("wages");
    ox.press(LodgingAct::Pay);
    assert_eq!(tenancy::owed(&ox.world), 0);
    assert_eq!(ox.chance().0, Some(LodgingAct::Ask));
}

#[test]
fn sparks_held_out_are_rent_and_take_the_room_once_it_has_a_price() {
    let mut ox = Ox::with(30);
    let purse = ox.purse();
    assert!(
        ox.hold_out(&purse, 12).is_empty(),
        "nobody has named a price"
    );
    let args = json!({"item_id": purse.as_str()});
    apply_action(&mut ox.world, &ox.you, "retract_offer", &args).expect("taken back");

    // He has come down to ten, in his own words.
    apply_action(&mut ox.world, &ox.host, "let_room", &json!({"sparks": 10})).expect("a price");
    assert_eq!(ox.chance().1, "take the room above for 10 sparks a week");
    ox.hold_out(&purse, 10);
    assert_eq!((ox.lease().rent, ox.lease().owed, ox.sparks()), (10, 0, 20));
    ox.at(10, 0.75);
    assert_eq!(ox.lease().owed, 10);
    // What is over goes to the next week.
    let purse = ox.purse();
    ox.hold_out(&purse, 13);
    assert_eq!((ox.lease().owed, ox.lease().ahead), (0, 3));
    ox.at(17, 0.75);
    assert_eq!((ox.lease().owed, ox.lease().ahead), (7, 0));
}

#[test]
fn only_the_keeper_names_a_price_and_only_within_reason() {
    let mut ox = Ox::with(0);
    let other = add(&mut ox.world, "other", "Other", BY_THE_POT, Control::Llm);
    let price = |world: &mut World, who: &ActorId, sparks: u32| {
        apply_action(world, who, "let_room", &json!({"sparks": sparks}))
    };
    assert!(price(&mut ox.world, &other, 12).is_err());
    assert!(price(&mut ox.world, &ox.host, 7).is_err());
    assert!(price(&mut ox.world, &ox.host, 17).is_err());
    price(&mut ox.world, &ox.host, 8).expect("the least he takes");
    assert!(tenancy::may_let(&ox.world, &ox.host));
    assert!(!tenancy::may_let(&ox.world, &other));
    assert_eq!(tenancy::briefing(&ox.world, &other), None);
    // A price is good for a day.
    ox.at(4, 0.4);
    assert_eq!(ox.chance().0, Some(LodgingAct::Ask));
    ox.take();
    assert!(price(&mut ox.world, &ox.host, 8).is_err(), "it is let");
    assert!(!tenancy::may_let(&ox.world, &ox.host));
    let told = tenancy::briefing(&ox.world, &ox.host).expect("he has a lodger");
    assert!(told.contains("12 sparks a week"), "{told}");
}

#[test]
fn there_is_nothing_to_press_away_from_him_or_in_the_laws_hands() {
    let mut ox = Ox::with(20);
    let you = ox.you.clone();
    ox.place(&you, OFF_DOWN_THE_CUT);
    assert_eq!(tenancy::chance(&ox.world), None);
    assert!(tenancy::act(&mut ox.world, LodgingAct::Ask).is_err());
    ox.place(&you, BEFORE_IT);
    assert!(
        tenancy::act(&mut ox.world, LodgingAct::Take).is_err(),
        "no price has been named"
    );
    // A world without the keeper, or without the house, has no room to let.
    let mut empty = World::new();
    add(&mut empty, "player", "You", BEFORE_IT, Control::Player);
    assert!(!tenancy::install(&mut empty));
}

// ---------------------------------------------------- what stands in the room

/// A place of the house, in the plan.
fn at(u: f64, height: f64, v: f64) -> Vec3 {
    let table = NAV.rooms().surface("ox_table").expect("a table");
    let house = table.frame.expect("the house stands askew");
    house.place(Vec3::new(u, 3.9 + height, v))
}

impl Ox {
    /// In the room, which is theirs, out on the floor of it.
    fn at_home() -> Self {
        let mut ox = Self::with(40);
        ox.take();
        ox.stand(at(17.2, 0.91, 24.4));
        ox
    }

    fn stand(&mut self, at: Vec3) {
        let you = self.world.characters.get_mut(&self.you).unwrap();
        you.state.position_m = at;
    }

    fn have(&mut self, kind: &str, quantity: u32) -> ItemId {
        let id = ItemId::from_raw(format!("test_{kind}"));
        let stack = serde_json::from_value(json!({
            "id": id.as_str(), "kind": kind, "quantity": quantity
        }));
        self.world.items.insert(id.clone(), stack.expect("a stack"));
        let you = self.world.characters.get_mut(&self.you).unwrap();
        you.state.holds.push(id.clone());
        id
    }

    fn set(
        &mut self,
        item: &ItemId,
        on: &str,
        place: Vec3,
        breadth: f64,
    ) -> Result<String, String> {
        let you = self.you.clone();
        keepsakes::set_down(&mut self.world, &you, item, on, (place, 0.5, breadth))
            .map_err(|refused| refused.message)
    }

    fn hours_later(&mut self, hours: f64) {
        let mut time = self.world.current_time.unwrap();
        time.fraction += hours / 24.0;
        assert!(time.fraction < 1.0);
        self.world.current_time = Some(time);
    }
}

#[test]
fn a_thing_stays_where_the_lodger_puts_it_until_they_take_it_up() {
    let mut ox = Ox::at_home();
    assert_eq!(keepsakes::view(&ox.world), Room::default());
    let loaf = ox.have("loaf", 1);
    let place = at(19.1, 0.2, 24.0);
    let said = ox.set(&loaf, "ox_table", place, 0.12);
    assert_eq!(said.as_deref(), Ok("you put the loaf on the table"));
    ox.world.check_invariants().unwrap();
    let room = keepsakes::view(&ox.world);
    let [lies] = &room.things[..] else {
        panic!("{room:?}");
    };
    assert_eq!(
        (lies.name.as_str(), lies.visual_key.as_str()),
        ("the loaf", "loaf")
    );
    // On the top of it, whatever height the host took it for.
    assert!((lies.at.y - 3.9 - 0.74).abs() < 1e-9);
    assert!((lies.at.x - place.x).abs() < 1e-9 && (lies.at.z - place.z).abs() < 1e-9);

    // Nothing else goes where it lies, and it can be had only from within the room.
    let apple = ox.have("apple", 3);
    let near = ox.set(&apple, "ox_table", at(19.1, 0.74, 24.1), 0.05);
    assert_eq!(near, Err("the loaf is in the way".into()));
    let beside = ox.set(&apple, "ox_table", at(19.1, 0.74, 24.25), 0.05);
    assert_eq!(beside.as_deref(), Ok("you put the 3 apples on the table"));
    let you = ox.you.clone();
    ox.stand(at(16.2, 0.91, 20.35));
    assert!(keepsakes::take_up(&mut ox.world, &you, &loaf).is_err());
    ox.stand(at(17.2, 0.91, 24.4));
    let said = keepsakes::take_up(&mut ox.world, &you, &loaf);
    assert_eq!(said.expect("in reach"), "you take up the loaf");
    assert!(ox.world.characters[&you].holds().contains(&loaf));
    ox.world.check_invariants().unwrap();
    assert_eq!(keepsakes::view(&ox.world).things.len(), 1);
}

#[test]
fn a_thing_goes_only_where_it_lies_well_and_where_the_room_is_ones_own() {
    let mut ox = Ox::at_home();
    let loaf = ox.have("loaf", 1);
    for (on, place, why) in [
        // Half over the edge, in the bed's place, in the swing of the door, under the table.
        (
            "ox_table",
            at(18.83, 0.74, 24.0),
            "it does not lie well there on the table",
        ),
        (
            "ox_floor",
            at(16.0, 0.0, 25.5),
            "it does not lie well there on the floor",
        ),
        (
            "ox_floor",
            at(16.2, 0.0, 21.8),
            "it does not lie well there on the floor",
        ),
        (
            "ox_floor",
            at(19.0, 0.0, 24.0),
            "it does not lie well there on the floor",
        ),
        ("ox_cellar", at(17.0, 0.0, 24.0), "nothing stands there"),
        (
            "ox_floor",
            Vec3::new(f64::NAN, 3.9, 0.0),
            "that is no place",
        ),
    ] {
        let said = ox.set(&loaf, on, place, 0.12);
        assert_eq!(said, Err(why.into()), "{on} {place:?}");
    }
    // A pail is too wide for the shelf, and a knife is not.
    let pail = ox.have("bucket", 1);
    assert!(
        ox.set(&pail, "ox_shelf", at(18.4, 1.42, 27.42), 0.2)
            .is_err()
    );
    ox.stand(at(18.4, 0.91, 25.6));
    assert!(
        ox.set(&loaf, "ox_shelf", at(18.4, 1.42, 27.42), 0.09)
            .is_ok()
    );
    ox.stand(at(17.2, 0.91, 24.4));
    assert!(ox.set(&pail, "ox_floor", at(17.6, 0.0, 23.4), 0.2).is_ok());
    // What is held out to somebody, or rides in a pocket, is not in the hand.
    let apple = ox.have("apple", 1);
    let offer = json!({"item_id": apple.as_str()});
    apply_action(&mut ox.world, &ox.you.clone(), "offer_item", &offer).expect("held out");
    let said = ox.set(&apple, "ox_floor", at(17.0, 0.0, 24.9), 0.05);
    assert!(said.unwrap_err().contains("held out"));
    // And nobody furnishes a room that is not theirs.
    let mut stranger = Ox::with(0);
    stranger.stand(at(17.2, 0.91, 24.4));
    let loaf = stranger.have("loaf", 1);
    let said = stranger.set(&loaf, "ox_floor", at(17.6, 0.0, 23.4), 0.1);
    assert_eq!(
        said,
        Err("you put things down in a room of your own".into())
    );
}

#[test]
fn the_room_holds_no_more_than_forty_things() {
    let mut ox = Ox::at_home();
    let mut set = 0;
    'room: for row in 0..12 {
        for column in 0..12 {
            let (u, v) = (
                16.9 + f64::from(column) * 0.12,
                22.4 + f64::from(row) * 0.12,
            );
            let id = ItemId::from_raw(format!("test_{row}_{column}"));
            let cup = json!({"id": id.as_str(), "kind": "cup", "quantity": 1});
            ox.world
                .items
                .insert(id.clone(), serde_json::from_value(cup).unwrap());
            let you = ox.world.characters.get_mut(&ox.you).unwrap();
            you.state.holds.push(id.clone());
            match ox.set(&id, "ox_floor", at(u, 0.0, v), 0.05) {
                Ok(_) => set += 1,
                Err(why) => {
                    assert_eq!(why, "the room is full of your things");
                    break 'room;
                }
            }
        }
    }
    assert_eq!(set, keepsakes::MOST);
    ox.world.check_invariants().unwrap();
}

#[test]
fn candles_burn_until_they_are_put_out_or_gone() {
    let mut ox = Ox::at_home();
    let you = ox.you.clone();
    let candle = ox.have("candle", 1);
    ox.stand(at(18.2, 0.91, 23.0));
    ox.set(&candle, "ox_sill", at(19.64, 0.62, 22.5), 0.05)
        .unwrap();
    let said = keepsakes::light(&mut ox.world, &you, None).unwrap();
    assert_eq!(said, "you light the candle by the window");
    let said = keepsakes::light(&mut ox.world, &you, Some(&candle)).unwrap();
    assert!(said.starts_with("you light the "), "{said}");
    let room = keepsakes::view(&ox.world);
    assert!(room.candle && room.things[0].lit && room.things[0].burns);
    let said = keepsakes::light(&mut ox.world, &you, None).unwrap();
    assert_eq!(said, "you put out the candle by the window");
    assert!(!keepsakes::view(&ox.world).candle);
    // The other burns for six hours.
    ox.hours_later(5.9);
    tenancy::tick(&mut ox.world);
    keepsakes::tick(&mut ox.world);
    assert!(keepsakes::is_lit(&ox.world));
    ox.hours_later(0.2);
    keepsakes::tick(&mut ox.world);
    assert!(!keepsakes::is_lit(&ox.world));
    // One takes it along unlit, and a loaf is no candle.
    keepsakes::light(&mut ox.world, &you, Some(&candle)).unwrap();
    keepsakes::take_up(&mut ox.world, &you, &candle).unwrap();
    assert!(!keepsakes::is_lit(&ox.world));
    let loaf = ox.have("loaf", 1);
    ox.set(&loaf, "ox_floor", at(17.6, 0.0, 23.4), 0.1).unwrap();
    assert!(keepsakes::light(&mut ox.world, &you, Some(&loaf)).is_err());
}

#[test]
fn who_gives_the_room_up_gets_their_things_back() {
    let mut ox = Ox::at_home();
    let you = ox.you.clone();
    let loaf = ox.have("loaf", 2);
    ox.stand(at(18.2, 0.91, 23.0));
    ox.set(&loaf, "ox_sill", at(19.64, 0.62, 22.5), 0.1)
        .unwrap();
    let blanket = ox.have("blanket", 1);
    ox.stand(at(16.1, 0.91, 23.25));
    things::put(&mut ox.world, &you, &blanket, "ox_chest").expect("their chest");
    ox.stand(BEFORE_IT);
    let pattern = tenancy::pattern(&ox.world).unwrap();
    let key = ox.world.fitting_keys(&you, &pattern).next().cloned();
    let key = key.expect("their key");
    let offer = json!({"item_id": key.as_str(), "target": HOST});
    apply_action(&mut ox.world, &you, "offer_item", &offer).expect("held out to him");
    tenancy::tick(&mut ox.world);
    assert!(!tenancy::is_let(&ox.world));
    for item in [&loaf, &blanket] {
        assert!(ox.world.characters[&you].holds().contains(item));
    }
    assert_eq!(keepsakes::view(&ox.world), Room::default());
    ox.world.check_invariants().unwrap();
    let (_, told) = ox.world.tenancy.as_ref().unwrap().notice.clone().unwrap();
    assert!(
        told.ends_with("your things are carried down to you"),
        "{told}"
    );
}

// ------------------------------------------------------------ the neighbours

/// Everybody's beds, and the lodger with a key in the taproom at 22:00 on day 3.
fn full_house() -> (Ox, [ActorId; 4]) {
    let mut ox = Ox::with(40);
    ox.take();
    ox.world.sound_catalog = prompt_support::catalog();
    ox.world.sounds_enabled = true;
    let names = ["Gude Mere", "Lise Mere", "Rohese Dunn", "Jonet Pell"];
    let beds = [
        "ox_gude_bed",
        "ox_lise_bed",
        "ox_rohese_bed",
        "ox_jonet_bed",
    ];
    let all = [0, 1, 2, 3].map(|k| {
        let at = node(beds[k]);
        add(&mut ox.world, NEIGHBOURS[k].id, names[k], at, Control::Llm)
    });
    ox.world.drain_events();
    (ox, all)
}

impl Ox {
    /// The player walks along these nodes, a stride between two looks.
    fn walk(&mut self, way: &[Vec3]) {
        let you = self.you.clone();
        for &to in way {
            loop {
                let at = self.world.characters[&you].position_m();
                let left = at.distance(to);
                if left < 1e-6 {
                    break;
                }
                self.stand(at + (to - at) * (0.25 / left).min(1.0));
                neighbours::tick(&mut self.world);
            }
        }
    }

    /// The clock at `hour` of day `day`, and nothing else.
    fn clock_at(&mut self, day: i64, hour: f64) {
        let at = WorldClock::new(1440.0, Office::Watch, 0, 0.0);
        let hours = (day as f64 * 24.0 + hour - 2.0) * 60.0;
        self.world.current_time = Some(at.at(hours));
    }

    fn heard(&mut self, sound: &str) -> usize {
        let events = self.world.drain_events();
        let you = &self.you;
        let heard = events.iter().filter(|event| {
            event.sound_id.as_deref() == Some(sound) && event.recipient_ids.contains(you)
        });
        heard.count()
    }

    fn said(&mut self) -> Vec<(ActorId, String)> {
        let events = self.world.drain_events();
        let said = events.into_iter().filter_map(|event| {
            let text = event.text?;
            Some((event.actor_id?, text))
        });
        said.collect()
    }
}

/// From the taproom up to the corridor.
fn up() -> [Vec3; 5] {
    [
        "ox_foot",
        "ox_stair_door",
        "ox_stair_low",
        "ox_stair_top",
        "ox_before_mere",
    ]
    .map(node)
}

fn down() -> [Vec3; 5] {
    let mut way = up();
    way.reverse();
    way
}

#[test]
fn the_third_step_creaks_under_whoever_goes_over_it() {
    let (mut ox, all) = full_house();
    ox.clock_at(4, 13.0);
    ox.stand(node("ox_foot"));
    neighbours::tick(&mut ox.world);
    assert_eq!(ox.heard("stair_creak"), 0);
    ox.walk(&up());
    assert_eq!(ox.heard("stair_creak"), 1, "once on the way up");
    ox.walk(&down());
    assert_eq!(ox.heard("stair_creak"), 1, "and once down");
    // Somebody else, while the lodger is in the corridor.
    ox.stand(node("ox_before_chamber"));
    for at in down() {
        ox.place(&all[3], at);
        neighbours::tick(&mut ox.world);
    }
    assert_eq!(ox.heard("stair_creak"), 0, "no step is so long");
    let (low, mid) = (node("ox_stair_low"), node("ox_stair_mid"));
    for k in 0..=12 {
        ox.place(&all[3], low + (mid - low) * (f64::from(k) / 12.0));
        neighbours::tick(&mut ox.world);
    }
    assert_eq!(ox.heard("stair_creak"), 1, "Jonet goes up");
    // Nobody who is set down upstairs has gone over it.
    ox.stand(BEFORE_IT);
    neighbours::tick(&mut ox.world);
    ox.stand(node("ox_chamber_floor"));
    neighbours::tick(&mut ox.world);
    assert_eq!(ox.heard("stair_creak"), 0);
}

#[test]
fn who_comes_in_late_is_heard_and_who_sat_downstairs_is_not() {
    let (mut ox, all) = full_house();
    let nights = |ox: &Ox| {
        let tenancy = ox.world.tenancy.as_ref().unwrap();
        tenancy.neighbours.homecomings.clone()
    };
    // In the taproom since 20:00, and up the stair at 23:30.
    ox.clock_at(3, 20.0);
    ox.stand(BEFORE_IT);
    neighbours::tick(&mut ox.world);
    ox.stand(node("ox_foot"));
    neighbours::tick(&mut ox.world);
    ox.clock_at(3, 23.5);
    ox.walk(&up());
    assert_eq!(nights(&ox), []);
    // Out in the street, and in at 02:15 for ten nights.
    let mut woken = [0; 4];
    for day in 5..15 {
        ox.clock_at(day, 2.25);
        ox.stand(BEFORE_IT);
        neighbours::tick(&mut ox.world);
        ox.walk(&up());
        // Once more down to the taproom and up: that is no homecoming.
        ox.walk(&down());
        ox.clock_at(day, 2.5);
        ox.walk(&up());
        let nights = nights(&ox);
        let last = nights.last().unwrap();
        assert!((last.at - (day as f64 + 2.25 / 24.0)).abs() < 1e-6);
        assert!(nights.len() <= neighbours::REMEMBERED);
        for (k, who) in all.iter().enumerate() {
            woken[k] += usize::from(last.heard.contains(who));
        }
    }
    assert_eq!(
        woken,
        [5, 3, 6, 9],
        "Jonet sleeps lightly and Lise does not"
    );
    assert_eq!(nights(&ox).len(), neighbours::REMEMBERED);
    // By day nobody thinks twice about it.
    ox.clock_at(15, 12.0);
    ox.stand(BEFORE_IT);
    neighbours::tick(&mut ox.world);
    let before = nights(&ox);
    ox.walk(&up());
    assert_eq!(nights(&ox), before);
}

#[test]
fn they_greet_the_lodger_a_little_warmer_every_day() {
    let (mut ox, all) = full_house();
    let jonet = &all[3];
    let terms = |ox: &Ox| {
        let known = &ox.world.tenancy.as_ref().unwrap().neighbours.known;
        known.get(jonet).map(|known| known.terms())
    };
    let corridor = node("ox_before_pell");
    for who in &all[..3] {
        ox.place(who, OFF_DOWN_THE_CUT);
    }
    ox.place(jonet, corridor);
    ox.stand(corridor + (node("ox_before_dunn") - corridor) * 0.4);
    let meet = |ox: &mut Ox, day: i64, hour: f64| {
        ox.clock_at(day, hour);
        for _ in 0..5 {
            neighbours::tick(&mut ox.world);
        }
        ox.said()
    };
    assert_eq!(meet(&mut ox, 4, 8.0), [], "a nod, and no word");
    assert_eq!(terms(&ox), Some(Terms::Face));
    assert_eq!(meet(&mut ox, 4, 9.0), [], "once between two bells");
    let noon = meet(&mut ox, 4, 12.5);
    assert_eq!(noon.len(), 1, "{noon:?}");
    assert_eq!(noon[0].0, *jonet);
    assert_eq!(terms(&ox), Some(Terms::Face), "a day is a day");
    meet(&mut ox, 5, 8.0);
    assert_eq!(terms(&ox), Some(Terms::Face));
    meet(&mut ox, 6, 8.0);
    assert_eq!(terms(&ox), Some(Terms::Neighbour));
    // The morning after a night that they heard of.
    let tenancy = ox.world.tenancy.as_mut().unwrap();
    tenancy.neighbours.homecomings.push(neighbours::Homecoming {
        at: 7.0 + 2.25 / 24.0,
        heard: vec![jonet.clone()],
        told: Vec::new(),
    });
    assert_eq!(meet(&mut ox, 7, 4.0).len(), 1, "a word in the night");
    let late = meet(&mut ox, 7, 8.0);
    assert!(late[0].1.contains("at two in the morning"), "{late:?}");
    let noon = meet(&mut ox, 7, 12.5);
    assert!(!noon[0].1.contains("in the morning"), "said once: {noon:?}");
    // Through the wall nobody greets anybody, nor in their sleep.
    ox.place(jonet, node("ox_jonet_bed"));
    assert_eq!(meet(&mut ox, 8, 8.0), []);
    ox.stand(node("ox_pell_in"));
    assert_eq!(meet(&mut ox, 9, 2.5), []);
}

#[test]
fn one_knocks_at_a_neighbours_door() {
    let (mut ox, all) = full_house();
    let you = ox.you.clone();
    let open = |ox: &mut Ox, door: &str| {
        let done = operate_door(&mut ox.world, &you, door, DoorOp::Open);
        done.map_err(|error| error.message)
    };
    ox.clock_at(4, 2.5);
    ox.stand(node("ox_before_pell"));
    let words = open(&mut ox, "ox_pell_door").unwrap_err();
    assert!(words.contains("I know what hour it is"), "{words}");
    assert_eq!(ox.heard("door_knock"), 1);
    // Awake, and it is a stranger.
    ox.clock_at(4, 8.0);
    ox.place(&all[3], node("ox_pell_in"));
    let words = open(&mut ox, "ox_pell_door").unwrap_err();
    assert_eq!(words, "“Who is it?” Jonet Pell does not open");
    // By now they know who it is.
    let known = neighbours::Known::met(3);
    let tenancy = ox.world.tenancy.as_mut().unwrap();
    tenancy.neighbours.known.insert(all[3].clone(), known);
    open(&mut ox, "ox_pell_door").unwrap();
    // Nobody is in, and the door has no lock, but one does not go in.
    ox.stand(node("ox_before_dunn"));
    ox.place(&all[2], BY_THE_POT);
    let words = open(&mut ox, "ox_dunn_door").unwrap_err();
    assert_eq!(words, "you knock, and nobody answers");
    // Whoever is in there all the same may go out.
    ox.stand(node("ox_dunn_in"));
    open(&mut ox, "ox_dunn_door").unwrap();
}

#[test]
fn the_neighbours_have_the_lodger_on_their_minds_and_nobody_else_has() {
    let (mut ox, all) = full_house();
    let told = |ox: &Ox, who: &ActorId| tenancy::briefing(&ox.world, who);
    let other = add(
        &mut ox.world,
        "zz001",
        "Somebody",
        OFF_DOWN_THE_CUT,
        Control::Llm,
    );
    assert_eq!(told(&ox, &other), None);
    let words = told(&ox, &all[2]).expect("Rohese lives there");
    assert!(words.contains("behind the green door"), "{words}");
    assert!(words.ends_with("You have not met on the stair yet."));
    let tenancy = ox.world.tenancy.as_mut().unwrap();
    tenancy.neighbours.homecomings.push(neighbours::Homecoming {
        at: 4.0 + 1.5 / 24.0,
        heard: vec![all[2].clone(), ox.host.clone()],
        told: Vec::new(),
    });
    let words = told(&ox, &all[2]).unwrap();
    assert!(
        words.contains("come up the stair late: at one in the morning on day 4"),
        "{words}"
    );
    assert!(!told(&ox, &all[0]).unwrap().contains("late"));
    assert!(told(&ox, &ox.host).unwrap().contains("late: at one"));
    // With nobody behind the red door there is nothing to say of it.
    ox.world.tenancy.as_mut().unwrap().lease = None;
    assert_eq!(told(&ox, &all[2]), None);
}
