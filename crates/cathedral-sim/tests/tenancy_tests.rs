//! The room above the Ox (`features/eget_rum.md`): what one press does at the
//! keeper's side, the first week in the hand and on the slate, the key and its
//! door, the rent falling due, paying ahead, and giving the room up. Every
//! rule is played in both cities, which have the room in the same place.

mod prompt_support;
mod streets;

use std::sync::{Arc, LazyLock};

use cathedral_sim::{
    ActorId, Character, CharacterSheet, Control, EconomicClass, ItemId, NavData, Office, Presence,
    Vec3, WALK_Y, World, WorldClock, apply_action,
    rooms::{DOOR_REACH_M, DoorOp, DoorState, ROOMS_JSON, operate_door},
    tenancy::{self, Chance, DOOR, HOST, LodgingAct, RENT},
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
