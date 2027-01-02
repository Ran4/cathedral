//! The room above the Ox (`features/implemented/eget_rum.md`): what one press does at the
//! keeper's side, the first week in the hand and on the slate, the key and its
//! door, the rent falling due, paying ahead, and giving the room up, what one
//! sets down there, and what the neighbours come to know of the lodger. Every
//! rule is played in both cities, which have the room in the same place.

mod prompt_support;
mod streets;

use std::sync::{Arc, LazyLock};

use cathedral_sim::{
    ActorId, Character, CharacterSheet, Control, EconomicClass, ItemId, NavData, Office, Presence,
    Vec3, WALK_Y, World, WorldClock, apply_action, arrears,
    callers::{self, NAN, PIKE},
    custody::Station,
    ids::PlaceId,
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

/// In the public room, where the two deal. Nothing here asks where the pot is.
const BY_THE_POT: Vec3 = Vec3::new(-233.8, WALK_Y, -330.9);
const BEFORE_IT: Vec3 = Vec3::new(-231.8, WALK_Y, -330.9);
/// Out in the street, east of the house.
const OUTSIDE: Vec3 = Vec3::new(-228.0, WALK_Y, -345.0);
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
        let Chance { act, line, .. } = tenancy::chance(&self.world).expect("at his side");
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
    ox.stand(OUTSIDE);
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
        ox.stand(OUTSIDE);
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
    ox.stand(OUTSIDE);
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
    // The Snuffing goes on over midnight, and it is the same bell.
    assert_eq!(meet(&mut ox, 7, 23.5).len(), 1);
    assert_eq!(meet(&mut ox, 8, 0.5), [], "greeted half an hour ago");
    assert_eq!(meet(&mut ox, 8, 2.5).len(), 1, "the Watch has rung");
    // Through the wall nobody greets anybody, nor in their sleep.
    ox.place(jonet, node("ox_jonet_bed"));
    assert_eq!(meet(&mut ox, 8, 8.0), []);
    ox.stand(node("ox_pell_in"));
    assert_eq!(meet(&mut ox, 9, 2.5), []);
}

/// Rohese begins with the hour that she heard the stair.
#[test]
fn whoever_begins_with_the_hour_begins_with_a_capital() {
    let (mut ox, all) = full_house();
    let corridor = node("ox_before_dunn");
    for (k, who) in all.iter().enumerate() {
        let others = OFF_DOWN_THE_CUT + Vec3::new(4.0 * k as f64, 0.0, 0.0);
        ox.place(who, if k == 2 { corridor } else { others });
    }
    ox.stand(corridor);
    let tenancy = ox.world.tenancy.as_mut().unwrap();
    tenancy.neighbours.homecomings.push(neighbours::Homecoming {
        at: 7.0 + 2.25 / 24.0,
        heard: vec![all[2].clone()],
        told: Vec::new(),
    });
    ox.clock_at(7, 8.0);
    ox.world.drain_events();
    neighbours::tick(&mut ox.world);
    let said = ox.said();
    assert_eq!(
        said[0].1,
        "Two in the morning. Are you in trouble, or in love?"
    );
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
    // Gude and Lise share a room, and it is whoever is awake in there that answers.
    ox.stand(node("ox_before_mere"));
    let words = open(&mut ox, "ox_mere_door").unwrap_err();
    assert!(words.contains("Gude Mere says through the door"), "{words}");
    ox.place(&all[1], node("ox_mere_in"));
    let words = open(&mut ox, "ox_mere_door").unwrap_err();
    assert_eq!(words, "“Who is it?” Lise Mere does not open");
    // Gude knows who it is, and sleeps.
    let met = |ox: &mut Ox, who: &ActorId| {
        let tenancy = ox.world.tenancy.as_mut().unwrap();
        let known = neighbours::Known::met(3);
        tenancy.neighbours.known.insert(who.clone(), known);
    };
    met(&mut ox, &all[0]);
    let words = open(&mut ox, "ox_mere_door").unwrap_err();
    assert_eq!(words, "“Who is it?” Lise Mere does not open");
    met(&mut ox, &all[1]);
    open(&mut ox, "ox_mere_door").unwrap();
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

// ---------------------------------------------------- when the rent does not come

/// Somewhere in the street, where the lock may be turned behind one's back.
const IN_THE_STREET: Vec3 = OFF_DOWN_THE_CUT;
/// Minutes, in fractions of a day.
const MINUTE: f64 = 1.0 / 1440.0;

impl Ox {
    /// The room taken on the slate on day 3, and nothing paid: rent day is the
    /// tenth, at Lamplight.
    fn behind() -> (Self, [ActorId; 4]) {
        let (mut ox, all) = full_house();
        let tenancy = ox.world.tenancy.as_mut().unwrap();
        let lease = tenancy.lease.as_mut().unwrap();
        (lease.owed, lease.ahead) = (lease.rent, 0);
        let purse = ox.purse();
        let you = ox.you.clone();
        let sparks = ox.sparks();
        ox.world
            .consume_item_quantity(&you, &purse, sparks)
            .expect("spent");
        ox.stand(IN_THE_STREET);
        (ox, all)
    }

    fn stage(&self) -> arrears::Stage {
        let now = self.world.current_time.unwrap().game_days();
        arrears::stage(self.lease(), now)
    }

    fn earn(&mut self, sparks: u32) {
        let you = self.you.clone();
        let key = format!("test:{sparks}:{}", self.world.items.len());
        self.world.credit_sparks(&you, sparks, &key).expect("paid");
    }

    fn told(&self) -> String {
        let notice = &self.world.tenancy.as_ref().unwrap().notice;
        notice
            .as_ref()
            .map_or(String::new(), |(_, line)| line.clone())
    }

    fn open(&mut self) -> Result<String, String> {
        let you = self.you.clone();
        operate_door(&mut self.world, &you, DOOR, DoorOp::Open).map_err(|no| no.message)
    }

    /// What Bertran has said since this was last asked.
    fn bertran(&mut self) -> String {
        let host = self.host.clone();
        let said = self.said().into_iter().filter(|(who, _)| *who == host);
        said.map(|(_, words)| words).collect()
    }
}

#[test]
fn he_says_next_week_then_he_knocks_and_then_it_stands_on_the_door() {
    use arrears::Stage;
    let (mut ox, _) = Ox::behind();
    let host = ox.host.clone();
    ox.at(10, 0.74);
    assert_eq!(ox.stage(), Stage::Square);
    ox.at(10, 0.76);
    assert_eq!((ox.stage(), ox.lease().owed), (Stage::Owing, 24));
    assert_eq!(ox.bertran(), "");

    // He says so once, when they meet.
    ox.stand(BEFORE_IT);
    ox.at(10, 0.77);
    assert!(ox.bertran().contains("Next week, next week"));
    ox.at(10, 0.78);
    assert_eq!(ox.bertran(), "");

    // At noon he goes up, to whoever is at home.
    ox.stand(at(17.2, 0.91, 24.4));
    ox.at(11, 0.49);
    assert_eq!(ox.stage(), Stage::Owing);
    let feet = |ox: &Ox| {
        let mut ways = NAV.rooms().nodes.iter();
        let door = ways.find(|node| node.id == "ox_before_chamber").unwrap().at;
        let up = ox.world.tenancy.as_ref().unwrap().lease.as_ref().unwrap();
        (format!("{:?}", up.arrears).contains("visit: Some"), door)
    };
    assert!(!feet(&ox).0);
    ox.at(11, 0.51);
    assert!(feet(&ox).0);
    assert_eq!((ox.stage(), ox.heard("door_knock")), (Stage::Calling, 0));
    let door = feet(&ox).1;
    ox.place(&host, door);
    ox.at(11, 0.515);
    assert_eq!(ox.heard("door_knock"), 1);
    assert!(ox.told().contains("It's about the week"), "{}", ox.told());
    // Whoever sleeps through noon is woken by it.
    let roused = format!("{:?}", ox.world.rouse);
    assert!(roused.contains("It's only Bertran"), "{roused}");
    ox.at(11, 0.515 + 9.0 * MINUTE);
    assert_eq!(ox.heard("door_knock"), 1);
    assert!(ox.told().contains("I can hear you in there"));
    ox.at(11, 0.515 + 21.0 * MINUTE);
    assert!(ox.told().contains("Next week, then"));
    assert!(!feet(&ox).0);
    ox.at(11, 0.6);
    assert!(!feet(&ox).0, "he comes up once");
    ox.place(&host, BY_THE_POT);

    // On the second day it is there in chalk.
    assert_eq!(arrears::chalked(&ox.world), None);
    ox.at(12, 0.76);
    assert_eq!(ox.stage(), Stage::Sour);
    let chalked = arrears::chalked(&ox.world);
    assert_eq!(chalked.as_deref(), Some("24 OWED\nPLEASE\nBERTRAN"));
}

#[test]
fn whoever_opens_to_him_can_pay_him_at_the_door() {
    let (mut ox, _) = Ox::behind();
    let host = ox.host.clone();
    ox.stand(node("ox_chamber_in"));
    ox.at(11, 0.51);
    ox.place(&host, node("ox_before_chamber"));
    ox.at(11, 0.515);
    assert!(tenancy::chance(&ox.world).is_none(), "the door is shut");
    ox.open().expect("from within");
    ox.at(11, 0.516);
    assert!(ox.bertran().contains("I don't like to ask"));
    ox.earn(24);
    ox.press(LodgingAct::Pay);
    ox.at(11, 0.517);
    assert_eq!(ox.stage(), arrears::Stage::Square);
    assert_eq!(ox.lease().arrears, arrears::Arrears::default());
    assert!(ox.bertran().contains("That's us square"));
}

#[test]
fn who_is_out_hears_of_it_from_a_neighbour() {
    let (mut ox, all) = Ox::behind();
    ox.at(11, 0.55);
    for who in &all {
        let percepts = format!("{:?}", ox.world.characters[who].state);
        assert!(percepts.contains("late with the rent"), "{who}");
    }
    ox.world.drain_events();
    ox.place(&all[0], node("ox_before_mere"));
    ox.stand(node("ox_before_pell"));
    neighbours::tick(&mut ox.world);
    let said = ox.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].1.contains("Bertran was up asking for you"));
    // One of them is enough.
    ox.place(&all[2], node("ox_before_dunn"));
    ox.stand(node("ox_before_dunn"));
    neighbours::tick(&mut ox.world);
    assert!(
        !ox.said()
            .iter()
            .any(|(_, words)| words.contains("You owe him"))
    );
}

#[test]
fn the_lock_is_turned_on_nobody_who_is_at_home_and_what_is_in_there_stays_theirs() {
    use arrears::Stage;
    let (mut ox, _) = Ox::behind();
    let cup = ox.have("cup", 1);
    let bread = ox.have("bread", 1);
    ox.stand(at(17.2, 0.91, 24.4));
    ox.set(&cup, "ox_floor", at(17.4, 0.0, 24.8), 0.08)
        .expect("there is room");
    ox.at(13, 0.76);
    assert_eq!(ox.stage(), Stage::Sour, "not while one is in there");
    ox.stand(node("ox_before_chamber"));
    ox.at(13, 0.77);
    assert_eq!(
        ox.stage(),
        Stage::Sour,
        "nor behind one's back in the corridor"
    );
    let old = ox.keys()[0].clone();
    ox.stand(IN_THE_STREET);
    ox.at(13, 0.78);
    assert_eq!((ox.stage(), ox.lease().owed), (Stage::Out, 28));
    assert!(ox.keys().is_empty());
    assert!(!tenancy::is_home(&ox.world) && tenancy::is_let(&ox.world));

    ox.stand(node("ox_before_chamber"));
    let no = ox.open().unwrap_err();
    assert!(no.contains("your key does not turn in it"), "{no}");
    assert_eq!(
        arrears::chalked(&ox.world).as_deref(),
        Some("LOCK CHANGED\nASK BERTRAN")
    );
    // No rent runs on a room that one may not use.
    ox.at(18, 0.5);
    assert_eq!(ox.lease().owed, 28);

    // An hour for one's things.
    ox.stand(BEFORE_IT);
    ox.at(18, 0.501);
    assert!(ox.bertran().contains("I've had the lock turned"));
    let (act, line) = ox.chance();
    assert_eq!(
        (act, line.as_str()),
        (None, "you owe 28 sparks for the room above")
    );
    let aside = tenancy::chance(&ox.world).unwrap().aside;
    assert_eq!(
        aside,
        Some((LodgingAct::Fetch, "ask for your things".into()))
    );
    tenancy::act(&mut ox.world, LodgingAct::Fetch).expect("he is no thief");
    assert!(arrears::is_fetching(&ox.world));
    assert!(tenancy::act(&mut ox.world, LodgingAct::Fetch).is_err());
    ox.stand(node("ox_before_chamber"));
    ox.at(18, 0.51);
    ox.open().expect("it is open to them");
    ox.stand(at(17.2, 0.91, 24.4));
    let you = ox.you.clone();
    keepsakes::take_up(&mut ox.world, &you, &cup).expect("their own");
    let no = ox
        .set(&bread, "ox_floor", at(17.4, 0.0, 24.8), 0.08)
        .unwrap_err();
    assert!(no.contains("a room of your own"), "{no}");
    // The hour is over, and nobody is locked in.
    ox.at(18, 0.56);
    assert_ne!(ox.world.door_states[DOOR], DoorState::Locked);
    ox.stand(node("ox_before_chamber"));
    ox.at(18, 0.561);
    assert_eq!(ox.world.door_states[DOOR], DoorState::Locked);
    assert!(ox.open().is_err());

    // And it is theirs again when the slate is clean, with one key and not two.
    ox.earn(10);
    ox.stand(BEFORE_IT);
    ox.at(18, 0.57);
    assert_eq!(
        ox.chance().1,
        "pay 10 of the 28 sparks you owe for the room"
    );
    ox.press(LodgingAct::Pay);
    assert_eq!(ox.stage(), Stage::Out);
    ox.earn(20);
    assert_eq!(
        ox.chance().1,
        "pay the 18 sparks you owe, lock and all, for a new key"
    );
    ox.press(LodgingAct::Pay);
    assert_eq!((ox.stage(), ox.lease().due), (Stage::Square, 25.75));
    assert_eq!((ox.sparks(), ox.keys().len()), (2, 1));
    assert!(!ox.world.characters[&ox.you].holds().contains(&old));
    assert!(ox.bertran().contains("Don't make me do that again"));
    ox.stand(node("ox_before_chamber"));
    ox.open().expect("the new key turns");

    // The second time within a month he wants two weeks in the hand.
    ox.at(25, 0.76);
    ox.stand(IN_THE_STREET);
    ox.at(28, 0.76);
    assert_eq!((ox.stage(), ox.lease().owed), (Stage::Out, 16));
    ox.stand(BEFORE_IT);
    ox.bertran();
    ox.earn(6);
    ox.press(LodgingAct::Pay);
    let said = ox.bertran();
    assert!(said.contains("8 still on the slate"), "{said}");
    assert!(said.contains("two weeks in the hand"), "{said}");
    ox.earn(8);
    ox.press(LodgingAct::Pay);
    let said = ox.bertran();
    assert!(!said.contains("0 still on the slate"), "{said}");
    assert!(
        said.contains("Two weeks in the hand, 24 sparks"),
        "the slate is clean and there is no key yet: {said}"
    );
    let (act, line) = ox.chance();
    assert_eq!(act, None);
    assert!(
        line.contains("two weeks in the hand for a new key, 24 sparks"),
        "{line}"
    );
    ox.earn(24);
    assert_eq!(
        ox.chance().1,
        "pay 24 sparks for a new key, two weeks ahead and all"
    );
    ox.press(LodgingAct::Pay);
    assert_eq!((ox.stage(), ox.lease().ahead), (Stage::Square, 24));
}

#[test]
fn the_days_stand_still_while_the_law_has_the_lodger() {
    use arrears::Stage;
    let (mut ox, _) = Ox::behind();
    ox.at(11, 0.25);
    let you = ox.you.clone();
    let cell = Station {
        place_id: PlaceId::from_raw("stone_house"),
        name: "The Stone House".into(),
        point: IN_THE_STREET,
        stone_house: true,
    };
    ox.world.custody.seed_inmate(you.clone(), cell);
    ox.at(11, 0.26);
    ox.at(15, 0.9);
    assert_eq!(ox.stage(), Stage::Owing);
    ox.world.custody.release(&you);
    ox.at(15, 0.91);
    assert_eq!(ox.stage(), Stage::Owing);
    // Half a day of the debt had gone, and the rest of it runs from midnight.
    ox.at(16, 0.24);
    assert_eq!(ox.stage(), Stage::Owing);
    ox.at(16, 0.27);
    assert_eq!(ox.stage(), Stage::Calling);
}

// ------------------------------------------------------------- Bertran's slate

const MOORINGS: Vec3 = Vec3::new(-150.0, WALK_Y, -345.0);

/// The keeper, the player, and those who owe him, a street away from him and
/// from each other, with `purse` sparks each.
fn owing(purse: u32) -> Ox {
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
    for (k, (who, name)) in [
        ("g4ewt", "Ewart Alder"),
        ("g7tbn", "Tobin Alder"),
        ("g8rnn", "Renn of the Slip"),
        ("g3ans", "Ansel of Harne"),
        ("p0039", "Jonet Galt"),
        ("hrnsk", "Renn Skell"),
        ("gw4ld", "Wyn Alder"),
    ]
    .into_iter()
    .enumerate()
    {
        let at = MOORINGS + Vec3::new(k as f64 * 30.0, 0.0, 0.0);
        let id = add(&mut world, who, name, at, Control::Llm);
        world
            .credit_sparks(&id, purse, &format!("test:{who}"))
            .expect("sparks in hand");
    }
    assert!(tenancy::install(&mut world));
    Ox { world, you, host }
}

impl Ox {
    fn act(&mut self, act: LodgingAct) -> Result<String, String> {
        tenancy::act(&mut self.world, act).map_err(|no| no.message)
    }

    fn aside(&self) -> Option<String> {
        let (act, line) = tenancy::chance(&self.world)?.aside?;
        assert_eq!(act, LodgingAct::AskSlate);
        Some(line)
    }

    /// To the side of `who`.
    fn go_to(&mut self, who: &str) {
        let at = self.world.characters[who].position_m();
        self.stand(at + Vec3::new(0.0, 0.0, 1.5));
    }

    /// What `who` has said since anybody last listened.
    fn says(&mut self, who: &str) -> String {
        let said = self.said().into_iter();
        let words = said.filter(|(speaker, _)| speaker.as_str() == who);
        words.map(|(_, words)| words).collect::<Vec<_>>().join("|")
    }

    fn purse_of(&self, who: &str) -> u32 {
        self.world.spendable_sparks(&ActorId::from_raw(who))
    }

    fn journal(&self) -> String {
        tenancy::account(&self.world).join("\n")
    }

    /// Bertran sends the player until they are after `who`.
    fn sent_after(&mut self, name: &str) {
        self.stand(BEFORE_IT);
        for _ in 0..8 {
            if self.journal().contains(&format!("{name} owes Bertran")) {
                return;
            }
            if self.aside().is_none() {
                // Three at a time. Forget those, as this test does not need them.
                let tenancy = self.world.tenancy.as_mut().unwrap();
                let all = serde_json::to_value(&tenancy.slate).unwrap();
                let mut one = all.clone();
                let errands = all["errands"].as_array().unwrap();
                for errand in errands {
                    one["owing"][errand["who"].as_str().unwrap()] = json!(0);
                }
                one["errands"] = json!([]);
                tenancy.slate = serde_json::from_value(one).unwrap();
            }
            self.act(LodgingAct::AskSlate).expect("somebody owes him");
        }
        panic!("he never speaks of {name}");
    }
}

#[test]
fn he_sends_the_player_to_three_at_a_time_the_longest_tab_first() {
    let mut ox = owing(20);
    assert_eq!(ox.aside().as_deref(), Some("ask who owes him for ale"));
    let done = ox.act(LodgingAct::AskSlate).unwrap();
    assert_eq!(done, "Renn of the Slip owes Bertran 11 sparks");
    let words = ox.says(HOST);
    assert!(words.contains("a third of it's yours"), "{words}");
    assert!(words.contains("Renn of the Slip, 11 sparks."), "{words}");
    assert_eq!(ox.aside().as_deref(), Some("ask who else owes him"));
    ox.act(LodgingAct::AskSlate).unwrap();
    ox.act(LodgingAct::AskSlate).unwrap();
    let words = ox.says(HOST);
    assert!(words.contains("Renn Skell, 10 sparks. He stands at the Harne Gate."));
    assert!(words.contains("Ewart Alder, 9 sparks."), "{words}");
    assert_eq!(ox.aside(), None);
    assert!(ox.act(LodgingAct::AskSlate).is_err());
    assert_eq!(ox.journal().lines().count(), 3);
    assert!(
        ox.journal()
            .starts_with("Renn of the Slip owes Bertran 11 sparks: a salvage picker in the Cut;")
    );
    // The room is another matter, and P is for that here.
    assert_eq!(ox.chance().0, Some(LodgingAct::Ask));
    // Nobody hears of it but those who are asked, and he.
    let told = |who: &str| tenancy::briefing(&ox.world, &ActorId::from_raw(who));
    assert_eq!(told("g8rnn"), None, "the player is not by");
    let words = told(HOST).unwrap();
    assert!(
        words.contains("is after Renn of the Slip, 11 sparks; Renn Skell, 10 sparks;"),
        "{words}"
    );
}

#[test]
fn of_every_three_sparks_that_come_back_one_is_the_players() {
    let mut ox = owing(20);
    ox.sent_after("Ansel of Harne");
    ox.said();
    ox.go_to("g3ans");
    let ansel = ActorId::from_raw("g3ans");
    let words = tenancy::briefing(&ox.world, &ansel).unwrap();
    assert!(words.starts_with("You owe Bertran of the Ox 6 sparks for ale"));
    let (act, line) = ox.chance();
    assert_eq!(act, Some(LodgingAct::Collect));
    assert_eq!(
        line,
        "ask Ansel of Harne for the 6 sparks that Bertran is owed"
    );
    let done = ox.act(LodgingAct::Collect).unwrap();
    assert_eq!(done, "Ansel of Harne pays you 6 sparks for Bertran");
    assert!(ox.says("g3ans").contains("say my name quieter"));
    // Four were put by for it, and two are out of the purse.
    assert_eq!((ox.sparks(), ox.purse_of("g3ans")), (6, 18));
    assert!(tenancy::chance(&ox.world).is_none(), "it is paid");
    assert_eq!(tenancy::briefing(&ox.world, &ansel), None);
    assert!(
        ox.journal()
            .ends_with("Of the 6 sparks you have collected for Bertran, 4 are his.")
    );

    ox.stand(BEFORE_IT);
    let (act, line) = ox.chance();
    assert_eq!(act, Some(LodgingAct::HandOver));
    assert_eq!(line, "give Bertran the 4 sparks you collected, and keep 2");
    let before = ox.purse_of(HOST);
    assert_eq!(
        ox.press(LodgingAct::HandOver),
        "you give Bertran 4 sparks, and keep 2"
    );
    assert!(ox.says(HOST).contains("From Ansel of Harne?"));
    assert_eq!((ox.sparks(), ox.purse_of(HOST)), (2, before + 4));
    assert_eq!(ox.chance().0, Some(LodgingAct::Ask));
}

/// What is his may be held out to him in the hand as well.
#[test]
fn his_share_held_out_is_his_share() {
    let mut ox = owing(20);
    ox.sent_after("Ansel of Harne");
    ox.go_to("g3ans");
    ox.act(LodgingAct::Collect).unwrap();
    ox.stand(BEFORE_IT);
    let purse = ox.purse();
    assert!(ox.hold_out(&purse, 3).is_empty(), "that is not it");
    apply_action(
        &mut ox.world,
        &ox.you.clone(),
        "retract_offer",
        &json!({"item_id": purse.as_str()}),
    )
    .expect("taken back");
    let log = ox.hold_out(&purse, 4);
    assert_eq!(log, ["[lodging] you give Bertran 4 sparks, and keep 2"]);
    assert_eq!(ox.sparks(), 2);
}

#[test]
fn ewart_pays_in_drink_and_looks_at_whoever_asks_him_sober() {
    let mut ox = owing(20);
    ox.sent_after("Ewart Alder");
    ox.said();
    ox.go_to("g4ewt");
    ox.act(LodgingAct::Collect).unwrap();
    assert_eq!(ox.says("g4ewt"), "Not now.");
    assert_eq!(
        ox.chance(),
        (None, "Ewart Alder will not hear of it sober".into())
    );
    assert!(ox.act(LodgingAct::Collect).is_err());
    ox.clock_at(3, 18.5);
    ox.act(LodgingAct::Collect).unwrap();
    assert!(ox.says("g4ewt").contains("Take the yard"));
    assert_eq!(ox.sparks(), 9);
}

#[test]
fn tobin_pays_where_his_mother_does_not_hear_it() {
    let mut ox = owing(20);
    ox.sent_after("Tobin Alder");
    ox.said();
    let (wyn, tobin) = (ActorId::from_raw("gw4ld"), ActorId::from_raw("g7tbn"));
    let at = ox.world.characters[&tobin].position_m();
    let home = ox.world.characters[&wyn].position_m();
    ox.place(&wyn, at + Vec3::new(8.0, 0.0, 0.0));
    ox.go_to("g7tbn");
    ox.act(LodgingAct::Collect).unwrap();
    assert_eq!(
        (ox.says("g7tbn").as_str(), ox.sparks()),
        ("Not here. Please.", 0)
    );
    ox.place(&wyn, home);
    ox.act(LodgingAct::Collect).unwrap();
    assert!(ox.says("g7tbn").contains("not say it to my mother"));
    assert_eq!(ox.sparks(), 4);
}

#[test]
fn renn_says_tomorrow_and_pays_whoever_comes_back() {
    let mut ox = owing(20);
    ox.sent_after("Renn of the Slip");
    ox.said();
    ox.go_to("g8rnn");
    ox.act(LodgingAct::Collect).unwrap();
    assert!(ox.says("g8rnn").contains("Friend, tomorrow"));
    assert_eq!(
        ox.chance(),
        (None, "Renn of the Slip has asked for time".into())
    );
    ox.at(3, 0.5);
    ox.act(LodgingAct::Collect).unwrap();
    assert!(ox.says("g8rnn").starts_with("You came back."));
    assert_eq!(ox.sparks(), 11);
}

#[test]
fn jonet_pays_whoever_stays_to_the_end_of_her_story() {
    let mut ox = owing(20);
    ox.sent_after("Jonet Galt");
    ox.said();
    ox.go_to("p0039");
    let start = 0.4;
    let line = 7.01 / 3600.0;
    ox.at(3, start);
    assert_eq!(ox.act(LodgingAct::Collect).unwrap(), "hear Jonet Galt out");
    assert_eq!(ox.chance(), (None, "hear Jonet Galt out".into()));
    assert!(ox.says("p0039").contains("home round by the bridge"));
    ox.at(3, start + line);
    assert!(ox.says("p0039").contains("four pairs of shoes"));
    // They walk off before the end.
    ox.stand(BEFORE_IT);
    let log = ox.at(3, start + 1.5 * line);
    assert!(log.is_empty(), "she has not come to the next line: {log:?}");
    let log = ox.at(3, start + 2.0 * line);
    assert_eq!(log, ["[lodging] Jonet Galt was not heard out"]);
    assert_eq!(ox.sparks(), 0);
    ox.go_to("p0039");
    assert_eq!(ox.chance().1, "Jonet Galt has asked for time");

    // The second time it is another one, and it is paid for.
    let start = 0.5;
    ox.at(3, start);
    ox.act(LodgingAct::Collect).unwrap();
    assert!(ox.says("p0039").contains("lent a neighbour a kettle"));
    ox.at(3, start + line);
    let log = ox.at(3, start + 2.0 * line);
    assert_eq!(log, ["[lodging] Jonet Galt pays you 8 sparks for Bertran"]);
    assert!(
        ox.says("p0039")
            .ends_with("Bertran can't live on broth, can he? Here.")
    );
    assert_eq!(
        (ox.sparks(), ox.told().as_str()),
        (8, "Jonet Galt pays you 8 sparks for Bertran")
    );
}

#[test]
fn young_skell_tosses_for_it_once_a_day_and_pays_by_the_third() {
    let mut ox = owing(20);
    ox.sent_after("Renn Skell");
    ox.said();
    ox.go_to("hrnsk");
    let mut days = 0;
    while ox.sparks() == 0 {
        days += 1;
        assert!(days <= 3, "nobody has such bad luck");
        ox.at(2 + days, 0.5);
        ox.act(LodgingAct::Collect).unwrap();
        let words = ox.says("hrnsk");
        assert!(words.starts_with("Heads it's yours"), "{words}");
        assert_eq!(words.contains("Tails!"), ox.sparks() == 0, "{words}");
    }
    assert!(ox.sparks() >= 10);
}

/// Nobody gives more than they have, and two sparks are theirs to eat by. By the
/// next day they have put something by again.
#[test]
fn a_thin_purse_pays_in_parts() {
    let mut ox = owing(2);
    ox.at(3, 0.5);
    ox.sent_after("Ansel of Harne");
    ox.said();
    ox.go_to("g3ans");
    let done = ox.act(LodgingAct::Collect).unwrap();
    assert_eq!(
        done,
        "Ansel of Harne pays you 4 sparks for Bertran; 2 still to come"
    );
    assert!(
        ox.says("g3ans")
            .ends_with("The rest when I've walked some more.")
    );
    assert_eq!(ox.purse_of("g3ans"), 2);
    assert_eq!(
        ox.chance(),
        (None, "Ansel of Harne has asked for time".into())
    );
    ox.at(4, 0.26);
    let done = ox.act(LodgingAct::Collect).unwrap();
    assert!(
        done.starts_with("Ansel of Harne pays you 2 sparks"),
        "{done}"
    );
    assert_eq!((ox.sparks(), ox.purse_of("g3ans")), (6, 2));
}

#[test]
fn an_empty_purse_pays_nothing_and_says_so() {
    let mut ox = owing(2);
    ox.sent_after("Ansel of Harne");
    let tenancy = ox.world.tenancy.as_mut().unwrap();
    let mut slate = serde_json::to_value(&tenancy.slate).unwrap();
    slate["put_by"] = json!({});
    tenancy.slate = serde_json::from_value(slate).unwrap();
    ox.said();
    ox.go_to("g3ans");
    let words = ox.act(LodgingAct::Collect).unwrap();
    assert_eq!(words, "Ansel of Harne has nothing to pay with today");
    assert!(ox.says("g3ans").contains("There's nothing in it"));
    assert_eq!((ox.sparks(), ox.purse_of("g3ans")), (0, 2));
    assert!(ox.act(LodgingAct::Collect).is_err(), "not before tomorrow");
}

#[test]
fn whoever_the_law_holds_pays_nothing() {
    let mut ox = owing(20);
    ox.sent_after("Ansel of Harne");
    ox.said();
    ox.go_to("g3ans");
    let ansel = ActorId::from_raw("g3ans");
    let cell = Station {
        place_id: PlaceId::from_raw("stone_house"),
        name: "The Stone House".into(),
        point: ox.world.characters[&ansel].position_m(),
        stone_house: true,
    };
    ox.world.custody.seed_inmate(ansel.clone(), cell);
    ox.act(LodgingAct::Collect).unwrap();
    assert!(ox.says("g3ans").starts_with("Look where I am"));
    assert_eq!(ox.sparks(), 0);
}

/// With a model they decide for themselves, and the verb moves the sparks.
#[test]
fn whoever_is_asked_may_pay_of_themselves() {
    let mut ox = owing(20);
    let ansel = ActorId::from_raw("g3ans");
    let pay = |ox: &mut Ox, who: &ActorId, n: u32| {
        apply_action(&mut ox.world, who, "pay_tab", &json!({"sparks": n})).map_err(|no| no.message)
    };
    ox.go_to("g3ans");
    assert!(pay(&mut ox, &ansel, 2).is_err(), "nobody has been sent");
    ox.sent_after("Ansel of Harne");
    let no = pay(&mut ox, &ansel, 2).unwrap_err();
    assert!(no.contains("out of your reach"), "{no}");
    ox.go_to("g3ans");
    assert!(cathedral_sim::slate::may_pay(&ox.world, &ansel));
    let no = pay(&mut ox, &ansel, 7).unwrap_err();
    assert!(no.contains("at most 6 sparks"), "{no}");
    assert!(pay(&mut ox, &ansel, 0).is_err());
    pay(&mut ox, &ansel, 2).expect("it is theirs to pay");
    assert_eq!(ox.sparks(), 2);
    assert_eq!(
        ox.told(),
        "Ansel of Harne pays you 2 sparks for Bertran; 4 still to come"
    );
    let host = ox.host.clone();
    assert!(pay(&mut ox, &host, 1).is_err());
}

#[test]
fn what_is_kept_from_him_is_missed_and_then_known() {
    let mut ox = owing(20);
    ox.sent_after("Ansel of Harne");
    ox.go_to("g3ans");
    ox.act(LodgingAct::Collect).unwrap();
    ox.said();
    ox.stand(BEFORE_IT);
    ox.at(4, 0.5);
    assert_eq!(ox.says(HOST), "");
    ox.at(5, 0.5);
    let words = ox.says(HOST);
    assert!(
        words.starts_with("Ansel of Harne says you've had it off them"),
        "{words}"
    );
    ox.at(6, 0.1);
    assert_eq!(ox.says(HOST), "", "he says it once");
    ox.at(7, 0.5);
    assert!(ox.told().contains("you kept what you collected"));
    ox.at(7, 0.51);
    assert!(ox.says(HOST).contains("I'd have given you half"));
    let gossip: Vec<_> = ox.world.knowledge.facts().collect();
    assert!(
        gossip
            .iter()
            .any(|(_, fact)| fact.said.contains("has kept the lot"))
    );
    // He sends them to nobody, and there is no third in it any more.
    assert_eq!(ox.aside(), None);
    assert_eq!(ox.chance().1, "give Bertran the 6 sparks you collected");
    ox.press(LodgingAct::HandOver);
    assert!(ox.says(HOST).contains("leave the slate to me a while"));
    assert_eq!((ox.sparks(), ox.aside()), (0, None));
    ox.at(14, 0.6);
    assert!(ox.aside().is_some());
}

/// Whoever has spent it has to earn it again.
#[test]
fn sparks_that_are_gone_cannot_be_given() {
    let mut ox = owing(20);
    ox.sent_after("Ansel of Harne");
    ox.go_to("g3ans");
    ox.act(LodgingAct::Collect).unwrap();
    let (purse, you) = (ox.purse(), ox.you.clone());
    ox.world.consume_item_quantity(&you, &purse, 3).unwrap();
    ox.stand(BEFORE_IT);
    assert_eq!(ox.chance().0, Some(LodgingAct::Ask), "there is the room");
    assert!(ox.act(LodgingAct::HandOver).is_err());
    ox.take();
    assert_eq!(ox.chance().1, "pay 3 of the 12 sparks you owe for the room");
}

/// Four tabs in a week are to come to the rent, and the slate never runs dry
/// for good, or over.
#[test]
fn the_slate_fills_up_again_of_an_evening() {
    let mut ox = owing(40);
    let sum = |ox: &Ox| {
        let slate = serde_json::to_value(&ox.world.tenancy.as_ref().unwrap().slate).unwrap();
        let owing = slate["owing"].as_object().unwrap().clone();
        let all: Vec<u64> = owing.values().map(|n| n.as_u64().unwrap()).collect();
        assert!(all.iter().all(|n| *n <= 12));
        all.iter().sum::<u64>()
    };
    ox.at(3, 0.5);
    assert_eq!(sum(&ox), 48);
    let mut weeks = Vec::new();
    for week in 0..8 {
        // All of it is collected at the beginning of the week.
        let tenancy = ox.world.tenancy.as_mut().unwrap();
        let mut slate = serde_json::to_value(&tenancy.slate).unwrap();
        for (_, n) in slate["owing"].as_object_mut().unwrap() {
            *n = json!(0);
        }
        tenancy.slate = serde_json::from_value(slate).unwrap();
        for day in 0..7 {
            ox.at(4 + week * 7 + day, 0.9);
        }
        weeks.push(sum(&ox));
    }
    let mean = weeks.iter().sum::<u64>() as f64 / 8.0;
    println!("chalked up in a week: {weeks:?}, {mean}");
    assert!((30.0..54.0).contains(&mean), "{weeks:?}");
}

// ------------------------------------------------------- who comes about the room

/// Seven seconds, in which one line is said.
const LINE: f64 = 7.01 / 3600.0;

/// The house with everybody in it, the rent paid for weeks ahead, and the two
/// who may come about the room, far off.
fn with_callers() -> Ox {
    let (mut ox, _) = full_house();
    let tenancy = ox.world.tenancy.as_mut().unwrap();
    tenancy.lease.as_mut().unwrap().ahead = 48;
    // By his pot there is room to stand before him.
    let host = ox.host.clone();
    ox.place(&host, cathedral_sim::round::ox_room::LANE);
    add(&mut ox.world, NAN, "Nan", MOORINGS, Control::Llm);
    add(
        &mut ox.world,
        PIKE,
        "Clemence Pike",
        OFF_DOWN_THE_CUT,
        Control::Llm,
    );
    ox.hour(3, 12.0);
    ox
}

impl Ox {
    /// The clock at `hour` of `day`, and what comes of it.
    fn hour(&mut self, day: i64, hour: f64) -> Vec<String> {
        self.clock_at(day, hour);
        tenancy::tick(&mut self.world)
    }

    fn called(&self, who: &str) -> Option<Vec3> {
        callers::called(&self.world, &ActorId::from_raw(who))
    }

    /// `who` has walked to where they are called.
    fn arrives(&mut self, who: &str) -> Vec3 {
        let at = self.called(who).expect("they are on their way");
        self.place(&ActorId::from_raw(who), at);
        at
    }

    /// Everything that is said from `hour` of `day` on, line by line.
    fn listen(&mut self, day: i64, hour: f64) -> Vec<(String, String)> {
        let mut said = Vec::new();
        for k in 0..8 {
            self.hour(day, hour + LINE * 24.0 * f64::from(k));
            let now = self.said().into_iter();
            said.extend(now.map(|(who, words)| (who.as_str().to_string(), words)));
        }
        said
    }

    /// Clemence Pike has asked on day 16, and Bertran has told the lodger of it.
    fn asked_about() -> Self {
        let mut ox = with_callers();
        ox.hour(14, 12.0);
        ox.hour(15, 12.5);
        assert_eq!(ox.called(PIKE), None);
        ox.hour(16, 10.1);
        ox.stand(IN_THE_STREET);
        ox.arrives(PIKE);
        let said = ox.listen(16, 12.0);
        let words: Vec<&str> = said.iter().map(|(who, _)| who.as_str()).collect();
        assert_eq!(words, [PIKE, HOST, PIKE], "{said:?}");
        assert!(said[1].1.contains("It's my mother's room"));
        assert_eq!(ox.called(PIKE), None, "she goes again");
        ox.place(&ActorId::from_raw(PIKE), OFF_DOWN_THE_CUT);
        ox.go_to(HOST);
        ox.hour(16, 15.0);
        assert!(
            ox.says(HOST)
                .contains("Are you family? Or do I buy the thing?")
        );
        ox
    }

    /// She comes back on day 17 and hears the answer.
    fn answered(&mut self) -> String {
        self.hour(17, 10.1);
        self.arrives(PIKE);
        let said = self.listen(17, 12.0);
        let said: Vec<String> = said.into_iter().map(|(_, words)| words).collect();
        assert_eq!(self.called(PIKE), None);
        said.join("|")
    }
}

#[test]
fn nan_comes_up_on_the_first_bellday_to_have_a_look() {
    let mut ox = with_callers();
    ox.stand(node("ox_chamber_floor"));
    ox.hour(6, 5.5);
    assert_eq!(ox.called(NAN), None, "not on a Seventh");
    let log = ox.hour(7, 5.5);
    assert_eq!(log, ["[lodging] Nan sets out for the red door"]);
    assert_eq!(ox.called(NAN), Some(node("ox_before_chamber")));
    let door = ox.arrives(NAN);
    ox.hour(7, 6.5);
    assert!(!ox.told().contains("old woman"), "she lets people sleep");
    ox.hour(7, 7.1);
    assert!(
        ox.told().contains("an old woman says through it"),
        "{}",
        ox.told()
    );
    assert!(ox.world.rouse.is_some());
    ox.said();

    // The door is opened, and she has her say.
    ox.world.door_states.insert(DOOR.into(), DoorState::Open);
    ox.stand(door + (node("ox_turn") - door) * 0.4);
    let had = ox.world.characters[&ox.you].holds().len();
    let said = ox.listen(7, 7.3);
    let said: Vec<String> = said.into_iter().map(|(_, words)| words).collect();
    assert_eq!(said.len(), 4, "{said:?}");
    assert!(said[0].starts_with("So you're the one."));
    assert!(said[1].starts_with("You pay him, I hear."));
    assert!(said[2].starts_with("There's nothing of yours in it."));
    assert!(said[3].starts_with("Here. Two candles."));
    let holds = ox.world.characters[&ox.you].holds();
    assert_eq!(holds.len(), had + 1);
    let gift = holds.iter().map(|item| &ox.world.items[item]);
    assert!(
        gift.into_iter()
            .any(|item| item.kind.as_str() == "candle" && item.quantity == 2)
    );

    // She stays a little for an answer, and has the washing if she is asked.
    assert!(ox.called(NAN).is_some());
    let (act, line) = ox.chance();
    assert_eq!(act, Some(LodgingAct::Washing));
    assert_eq!(
        line,
        "let Nan do your washing, a spark a week with the rent"
    );
    ox.press(LodgingAct::Washing);
    assert!(ox.says(NAN).contains("never asked one of mine for a spark"));
    assert_eq!(ox.lease().rent, 13);
    assert!(callers::is_washed(&ox.world));
    ox.hour(7, 8.5);
    assert_eq!(ox.called(NAN), None, "and goes home");
    let nan = ActorId::from_raw(NAN);
    let words = tenancy::briefing(&ox.world, &nan).unwrap();
    assert!(words.contains("You do their washing"), "{words}");

    // She never comes up for that again, and the washing may be left.
    ox.hour(14, 5.5);
    assert_eq!(ox.called(NAN), None);
    ox.press(LodgingAct::Washing);
    assert_eq!(ox.lease().rent, 12);
    assert!(!callers::is_washed(&ox.world));
}

#[test]
fn nan_goes_home_at_ten_and_tries_on_three_belldays() {
    let mut ox = with_callers();
    ox.stand(IN_THE_STREET);
    for bellday in [7, 14, 21] {
        ox.hour(bellday, 5.5);
        ox.arrives(NAN);
        ox.hour(bellday, 9.9);
        assert!(ox.called(NAN).is_some());
        ox.hour(bellday, 10.1);
        assert_eq!(ox.called(NAN), None, "on day {bellday}");
    }
    ox.hour(28, 5.5);
    assert_eq!(ox.called(NAN), None);
    assert!(!ox.told().contains("old woman"), "nobody was at home");
}

/// With the clean linen comes word of the rent, once, and not when it is paid.
#[test]
fn nan_leaves_word_of_the_rent_before_bertran_says_a_thing() {
    let mut ox = with_callers();
    ox.hour(7, 5.5);
    let door = ox.arrives(NAN);
    ox.stand(door + (node("ox_turn") - door) * 0.4);
    ox.listen(7, 7.3);
    ox.press(LodgingAct::Washing);
    ox.stand(node("ox_chamber_floor"));
    ox.hour(9, 12.0);
    assert!(!ox.told().contains("Nan has left word"), "it is paid");
    ox.world
        .tenancy
        .as_mut()
        .unwrap()
        .lease
        .as_mut()
        .unwrap()
        .ahead = 3;
    ox.hour(9, 12.1);
    assert_eq!(
        ox.told(),
        "Nan has left word with the clean linen: 10 sparks by Fourth at Lamplight, day 10"
    );
    let count = |ox: &Ox| {
        ox.world
            .tenancy
            .as_ref()
            .unwrap()
            .notice
            .as_ref()
            .unwrap()
            .0
    };
    let before = count(&ox);
    ox.hour(9, 13.0);
    assert_eq!(count(&ox), before);
}

#[test]
fn a_licence_costs_a_spark_a_week_and_hangs_by_the_door() {
    let mut ox = Ox::asked_about();
    let (act, line) = ox.chance();
    assert_eq!(act, Some(LodgingAct::Family));
    assert!(line.starts_with("say that you are family"));
    let aside = tenancy::chance(&ox.world).unwrap().aside.unwrap();
    assert_eq!(aside.1, "let him buy the licence, a spark a week");
    ox.act(LodgingAct::Licence).unwrap();
    assert!(ox.says(HOST).starts_with("Honest, then."));
    assert!(ox.act(LodgingAct::Family).is_err(), "said is said");
    assert!(!callers::is_licensed(&ox.world));
    let said = ox.answered();
    assert!(said.contains("this goes up by the door"), "{said}");
    assert!(callers::is_licensed(&ox.world));
    assert_eq!((ox.lease().rent, ox.lease().owed), (13, 0));
    assert!(ox.told().contains("13 sparks a week from now on"));
    assert!(ox.paper().contains("a licence for the bed"));
    // And that is the end of it.
    ox.hour(18, 10.1);
    assert_eq!(ox.called(PIKE), None);
}

/// Whoever says nothing has said that it is a let bed.
#[test]
fn bertran_is_no_good_at_lying_of_his_own_accord() {
    let mut ox = Ox::asked_about();
    assert!(ox.answered().contains("It's a lodger. It's a let bed."));
    assert_eq!(ox.lease().rent, 13);
}

#[test]
fn a_family_is_who_those_upstairs_say_it_is() {
    // Nobody has met the lodger on the stair.
    let mut ox = Ox::asked_about();
    ox.act(LodgingAct::Family).unwrap();
    assert!(ox.says(HOST).contains("She always asks upstairs"));
    let said = ox.answered();
    assert!(said.contains("a let bed with a lie on top of it"), "{said}");
    assert_eq!((ox.lease().rent, ox.lease().owed), (13, 4));
    assert!(ox.told().contains("a fine of 4 on the slate"));

    // Two of them have.
    let mut ox = Ox::asked_about();
    for one in [0, 2] {
        let who = ActorId::from_raw(NEIGHBOURS[one].id);
        let known = json!({"days": 1, "day": 12, "greeted": null});
        let tenancy = ox.world.tenancy.as_mut().unwrap();
        let mut all = serde_json::to_value(&tenancy.neighbours).unwrap();
        let shape = serde_json::to_value(neighbours::Known::default()).unwrap();
        let mut one = shape.as_object().unwrap().clone();
        for (key, value) in known.as_object().unwrap() {
            if !value.is_null() {
                one.insert(key.clone(), value.clone());
            }
        }
        all["known"][who.as_str()] = json!(one);
        tenancy.neighbours = serde_json::from_value(all).unwrap();
    }
    ox.act(LodgingAct::Family).unwrap();
    assert!(ox.answered().contains("Family, then."));
    assert_eq!((ox.lease().rent, ox.lease().owed), (12, 0));
    assert!(!callers::is_licensed(&ox.world));
    assert!(ox.told().contains("written you down as family"));
}

#[test]
fn nan_has_a_word_with_clemence_pike() {
    let mut ox = Ox::asked_about();
    let nan = ActorId::from_raw(NAN);
    // She has never seen the lodger.
    ox.go_to(NAN);
    assert_eq!(ox.chance().0, Some(LodgingAct::TellNan));
    assert_eq!(
        ox.act(LodgingAct::TellNan).unwrap(),
        "Nan will not hear of it"
    );
    assert!(ox.says(NAN).starts_with("And who are you, then?"));
    // Now she has, and they owe him money.
    let set = |ox: &mut Ox, been: bool, late: Option<f64>| {
        let tenancy = ox.world.tenancy.as_mut().unwrap();
        let mut all = serde_json::to_value(&tenancy.callers).unwrap();
        all["nan"]["been"] = json!(been);
        tenancy.callers = serde_json::from_value(all).unwrap();
        tenancy.lease.as_mut().unwrap().late = late;
    };
    set(&mut ox, true, Some(16.5));
    ox.act(LodgingAct::TellNan).unwrap();
    assert!(ox.says(NAN).starts_with("You owe my son money"));
    set(&mut ox, true, None);
    assert_eq!(
        ox.act(LodgingAct::TellNan).unwrap(),
        "Nan will have a word with Clemence Pike"
    );
    assert!(ox.says(NAN).contains("You leave Clemence Pike to me"));
    assert_eq!(ox.called(NAN), None, "not before the other one goes");

    ox.hour(17, 10.1);
    let hers = ox.arrives(PIKE);
    ox.hour(17, 12.0);
    assert!(ox.said().is_empty(), "she waits for Nan to get there");
    let at = ox.called(NAN).expect("she goes down to the pot");
    assert!(at.distance(hers) > 0.9, "not in the same place");
    ox.place(&nan, at);
    ox.go_to(HOST);
    let said = ox.listen(17, 12.5);
    let who: Vec<&str> = said.iter().map(|(who, _)| who.as_str()).collect();
    assert_eq!(who, [PIKE, NAN, PIKE]);
    assert!(
        said[1]
            .1
            .contains("I washed your sheets the year you opened")
    );
    assert_eq!((ox.lease().rent, ox.called(NAN)), (12, None));
    assert!(ox.told().starts_with("Nan has had a word"));
}

/// The room is given up, and nobody comes about it any more.
#[test]
fn nobody_comes_about_an_empty_room() {
    let mut ox = Ox::asked_about();
    ox.world.tenancy.as_mut().unwrap().lease = None;
    ox.hour(17, 10.1);
    assert_eq!(ox.called(PIKE), None);
    assert!(!callers::is_licensed(&ox.world));
    assert_ne!(ox.chance().0, Some(LodgingAct::Family));
    for who in [NAN, PIKE] {
        assert_eq!(tenancy::briefing(&ox.world, &ActorId::from_raw(who)), None);
    }
}

/// What a scripted run stages goes on as if the days had gone by.
#[test]
fn a_scripted_run_has_the_room_as_it_is_after_days() {
    use tenancy::{Staged, stage};
    let mut ox = Ox::with(0);
    ox.place(&ox.you.clone(), OFF_DOWN_THE_CUT);
    assert!(stage(&mut ox.world, Staged::Linen).is_err(), "not let");
    stage(&mut ox.world, Staged::Let).expect("let from afar");
    assert!(stage(&mut ox.world, Staged::Let).is_err(), "let already");
    assert_eq!((ox.keys().len(), ox.lease().owed), (1, RENT));

    stage(&mut ox.world, Staged::Linen).expect("washed");
    stage(&mut ox.world, Staged::Licence).expect("licensed");
    assert!(callers::is_washed(&ox.world) && callers::is_licensed(&ox.world));
    assert_eq!(ox.lease().rent, RENT + 1);
    stage(&mut ox.world, Staged::Licence).expect("no second one");
    assert_eq!(ox.lease().rent, RENT + 1);

    ox.at(3, 0.5);
    stage(&mut ox.world, Staged::Late(2.5)).expect("late");
    ox.at(3, 0.5);
    assert_eq!(ox.lease().late, Some(1.0));
    assert!(arrears::chalked(&ox.world).is_some_and(|line| line.contains("25 OWED")));
    stage(&mut ox.world, Staged::Late(3.5)).expect("later");
    for minute in 0..3 {
        ox.at(3, 0.5 + f64::from(minute) / 1440.0);
    }
    assert!(arrears::chalked(&ox.world).is_some_and(|line| line.contains("LOCK CHANGED")));
    assert_eq!(ox.keys().len(), 0, "the key fits no more");
    ox.world.assert_invariants();
}
