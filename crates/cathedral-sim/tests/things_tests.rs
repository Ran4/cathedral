//! Things in places (M6): what lies in the dev building's furniture, and the
//! reach, leave and lock rules a hand takes it out and puts it in under. An
//! item is in one place, a hand or a piece, and keeps its id moving between
//! them; leave is asked of the owner and runs out; a lock wants a key in hand.
//! The player's hand reaches the rules through an engine command, and the
//! engine tells the host what the player can read and what lies in reach.

mod prompt_support;
mod streets;

use std::sync::{Arc, LazyLock};

use cathedral_sim::{
    ActionError, ActionErrorCode, ActorId, Capabilities, CaseExamination, CaseExaminationState,
    Character, CharacterSheet, Control, EconomicClass, Engine, EngineCommand, EngineConfig,
    EngineMessage, FactId, FakeCognition, FurnitureHere, ItemId, ItemKind, NavData, NullSight,
    NullTranscription, NullTts, Office, Paper, Presence, SpatialActorUpdate, StockSpec,
    TtsBackendKind, Vec3, WALK_Y, World, WorldClock, WorldSeed, apply_action,
    inquiry::{self, Finding, Scope, Support},
    knowledge,
    rooms::ROOMS_JSON,
    things::{
        self, End, Errand, FurnitureOp, Grant, Owned, Run, Sighting, Text, Warned, Watch, Watched,
    },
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

/// Before the shelf, 0.7 m from where one stands to use it.
const BY_THE_SHELF: Vec3 = Vec3::new(182.85, 4.06, -456.3);
/// Between the desk and the chest, in reach of both.
const BY_THE_DESK: Vec3 = Vec3::new(176.5, 4.06, -456.0);
/// The hall's own post, 2.55 m from the shelf's place and 4 m from the desk.
const HALL_POST: Vec3 = Vec3::new(180.5, 4.06, -456.0);
/// The yard under the gallery, a floor and a shut door away from the hall.
const BELOW: Vec3 = Vec3::new(181.0, WALK_Y, -453.0);

/// A clock at 07:00 on day 3, the Dayspring bell, running a game minute a
/// second.
fn clock() -> WorldClock {
    WorldClock::new(1440.0, Office::Dayspring, 3, 0.0)
}

/// The dev building on the committed nav, its doors as `rooms.json` hangs
/// them, at 07:00 on day 3.
fn hall_world() -> World {
    let mut world = World::new();
    world.nav = Some(Arc::clone(&NAV));
    world.door_states = NAV.rooms().initial_states();
    world.current_time = Some(clock().at(0.0));
    world
}

/// Somebody called `id` in capitals, standing at `at` and knowing `knows`.
fn add(world: &mut World, id: &str, at: Vec3, control: Control, knows: &[&str]) -> ActorId {
    world.add_character(Character::from_sheet(CharacterSheet {
        pockets: Vec::new(),
        frontbutt: None,
        id: ActorId::from_raw(id),
        name: id.to_uppercase(),
        control,
        back_story: "test".into(),
        location_description: "the dev hall".into(),
        appearance: Default::default(),
        voice_key: None,
        position_m: at,
        facing_yaw: 0.0,
        holds: Vec::new(),
        goal: "None".into(),
        memories: Vec::new(),
        knows: knows
            .iter()
            .map(|known| ActorId::from_raw(*known))
            .collect(),
        lore: None,
        presence: Presence::InCity,
        presence_epoch: 0,
        economic_class: EconomicClass::Resident,
    }));
    ActorId::from_raw(id)
}

fn stock(kind: &str, metadata: &[(&str, &str)], quantity: u32) -> StockSpec {
    StockSpec {
        kind: ItemKind::from_raw(kind),
        metadata: metadata
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect(),
        quantity,
    }
}

fn packet() -> StockSpec {
    stock(
        "sealed_packet",
        &[("display", "packet sealed with a red cross")],
        1,
    )
}

fn place(world: &mut World, who: &ActorId, at: Vec3) {
    world
        .characters
        .get_mut(who)
        .expect("in the world")
        .state
        .position_m = at;
}

fn refused<T: std::fmt::Debug>(result: Result<T, ActionError>) -> (ActionErrorCode, String) {
    let error = result.expect_err("refused");
    (error.code, error.message)
}

/// The chest is OWNER's, searched by leave of an hour; the desk is OWNER's
/// too, never searched by leave, and locked to the pattern "desk".
fn own_the_chest_and_desk(world: &mut World, owner: &ActorId) {
    world.things.owners.insert(
        "dev_chest".into(),
        Owned {
            owner: owner.clone(),
            leave_hours: Some(1.0),
            withdraw_when: Vec::new(),
        },
    );
    world.things.owners.insert(
        "dev_desk".into(),
        Owned {
            owner: owner.clone(),
            leave_hours: None,
            withdraw_when: Vec::new(),
        },
    );
}

/// Acceptance 1 and V30: the packet lies on the shelf under one id, a hand
/// takes it out into first place in the hand, under the same id, and puts it
/// back. Each move is heard in the hall and not in the yard below the shut
/// doors, says what moved, and is the acting NPC's own memory.
#[test]
fn a_thing_is_taken_out_and_put_back_under_one_id() {
    use ActionErrorCode::UnknownItem;

    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_SHELF, Control::Player, &[]);
    let hall = add(&mut world, "hall", HALL_POST, Control::Llm, &[]);
    add(&mut world, "yard", BELOW, Control::Llm, &[]);
    world
        .add_stock(&you, &stock("apple", &[], 2), "test:apples")
        .expect("apples in hand");
    let packet = world
        .place_new("dev_shelf", &packet(), "test:packet")
        .expect("on the shelf");
    own_the_chest_and_desk(&mut world, &hall);
    let deed = world
        .place_new("dev_chest", &stock("deed", &[], 1), "test:deed")
        .expect("in the chest");
    world.assert_invariants();
    assert_eq!(world.owner_of(&packet), None);
    let revision = world.world_revision;

    assert_eq!(
        things::take(&mut world, &you, "dev_shelf", &packet),
        Ok("YOU takes the packet sealed with a red cross from the shelf".into())
    );
    assert_eq!(world.characters[&you].holds()[0], packet, "carried in hand");
    assert!(!world.things.placed.contains_key(&packet));
    assert!(world.world_revision > revision, "the snapshot is owed it");
    let events = world.drain_events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].kind, "take_thing");
    assert_eq!(
        events[0].text.as_deref(),
        Some("the packet sealed with a red cross from the shelf")
    );
    assert_eq!(events[0].item_id, Some(packet.clone()));
    assert_eq!(events[0].recipient_ids, [hall.clone()]);
    assert_eq!(
        refused(things::take(&mut world, &you, "dev_shelf", &packet)),
        (UnknownItem, "it is not in the shelf any more".into())
    );
    // Nor is a thing taken out of another piece by the shelf's open hand: the
    // deed lies in HALL's chest, which wants leave.
    assert_eq!(
        refused(things::take(&mut world, &you, "dev_shelf", &deed)),
        (UnknownItem, "it is not in the shelf any more".into())
    );
    assert_eq!(
        world.things.placed.get(&deed).map(String::as_str),
        Some("dev_chest")
    );
    assert!(world.drain_events().is_empty(), "a refusal moves nothing");

    assert_eq!(
        things::put(&mut world, &you, &packet, "dev_shelf"),
        Ok("YOU puts the packet sealed with a red cross in the shelf".into())
    );
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_shelf")
    );
    assert!(!world.characters[&you].holds().contains(&packet));
    let events = world.drain_events();
    assert_eq!(events[0].kind, "put_thing");
    assert_eq!(
        events[0].text.as_deref(),
        Some("the packet sealed with a red cross in the shelf")
    );
    world.assert_invariants();

    // The hall's own post is within reach of the shelf.
    assert!(things::take(&mut world, &hall, "dev_shelf", &packet).is_ok());
    assert_eq!(world.characters[&hall].holds(), [packet.clone()]);
    assert_eq!(
        world.characters[&hall]
            .recent_history()
            .last()
            .map(String::as_str),
        Some("You take the packet sealed with a red cross from the shelf.")
    );
    assert_eq!(world.drain_events()[0].recipient_ids, [you]);
    world.assert_invariants();
}

/// A stackable thing taken out merges into the same stuff already in hand,
/// which is the id it is held under from then on.
#[test]
fn a_stackable_thing_taken_out_merges_into_the_hand() {
    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_SHELF, Control::Player, &[]);
    let held = world
        .add_stock(&you, &stock("apple", &[], 2), "test:held")
        .expect("apples in hand");
    let lying = world
        .place_new("dev_shelf", &stock("apple", &[], 3), "test:lying")
        .expect("apples on the shelf");
    assert_ne!(held, lying);

    assert_eq!(
        things::take(&mut world, &you, "dev_shelf", &lying),
        Ok("YOU takes the 3 apples from the shelf".into())
    );
    assert_eq!(world.characters[&you].holds(), [held.clone()]);
    assert_eq!(world.items[&held].quantity, 5);
    assert!(!world.items.contains_key(&lying));
    assert!(world.things.placed.is_empty());
    let events = world.drain_events();
    assert_eq!(events[0].item_id, Some(held));
    assert_eq!(events[0].quantity, 3);
    world.assert_invariants();
}

/// Legacy restock provenance never follows goods out of the hand: put down,
/// the stack carries none, and taken out again it still carries none.
#[test]
fn a_thing_put_down_drops_its_legacy_shares() {
    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_SHELF, Control::Player, &[]);
    let apples = world
        .add_legacy_restock(&you, "dev_restock", &stock("apple", &[], 4), "test:restock")
        .expect("conjured apples");
    assert!(!world.legacy_restock_shares(&apples).is_empty());

    things::put(&mut world, &you, &apples, "dev_shelf").expect("put down");
    assert!(world.legacy_restock_shares(&apples).is_empty());
    world.assert_invariants();
    things::take(&mut world, &you, "dev_shelf", &apples).expect("taken out");
    assert!(world.legacy_restock_shares(&apples).is_empty());
    assert_eq!(world.items[&apples].quantity, 4);
    world.assert_invariants();
}

/// Only a whole, free stack goes down: a unit in a pocket or held out in an
/// offer is refused with what would free it, and nothing moves until it is.
#[test]
fn a_pocketed_or_offered_thing_is_not_put_down() {
    use ActionErrorCode::ItemCommitted;

    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_SHELF, Control::Player, &[]);
    let packet = world
        .add_stock(&you, &packet(), "test:packet")
        .expect("in hand");
    let id = json!({"item_id": packet.as_str()});

    apply_action(
        &mut world,
        &you,
        "pocket_item",
        &json!({"item_id": packet.as_str(), "slot": "mouth"}),
    )
    .expect("into the cheek");
    assert_eq!(
        refused(things::put(&mut world, &you, &packet, "dev_shelf")),
        (
            ItemCommitted,
            "the packet sealed with a red cross is in your mouth; take it out first".into()
        )
    );
    apply_action(&mut world, &you, "retrieve_item", &id).expect("out again");

    apply_action(&mut world, &you, "offer_item", &id).expect("held out");
    assert_eq!(
        refused(things::put(&mut world, &you, &packet, "dev_shelf")),
        (
            ItemCommitted,
            "the packet sealed with a red cross is held out in an offer; take the offer back first"
                .into()
        )
    );
    assert!(world.things.placed.is_empty());
    assert!(world.characters[&you].holds().contains(&packet));

    apply_action(&mut world, &you, "retract_offer", &id).expect("taken back");
    things::put(&mut world, &you, &packet, "dev_shelf").expect("put down");
    world.assert_invariants();
}

/// Every item is in exactly one place, and a restored world that says
/// otherwise is refused.
#[test]
fn the_invariants_refuse_a_thing_in_two_places_or_none() {
    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_SHELF, Control::Player, &[]);
    let packet = world
        .add_stock(&you, &packet(), "test:packet")
        .expect("in hand");
    let apples = world
        .place_new("dev_shelf", &stock("apple", &[], 3), "test:apples")
        .expect("on the shelf");
    world.assert_invariants();

    world
        .things
        .placed
        .insert(packet.clone(), "dev_shelf".into());
    assert_eq!(
        world.check_invariants(),
        Err(format!("item {packet} is both held and placed"))
    );
    world.things.placed.remove(&packet);

    let ghost = ItemId::from_raw("ghost");
    world
        .things
        .placed
        .insert(ghost.clone(), "dev_shelf".into());
    assert_eq!(
        world.check_invariants(),
        Err("placed item ghost is missing".into())
    );
    world.things.placed.remove(&ghost);

    world.items.get_mut(&apples).expect("on the shelf").quantity = 0;
    assert_eq!(
        world.check_invariants(),
        Err(format!("item '{apples}' has quantity 0"))
    );
    world.items.get_mut(&apples).expect("on the shelf").quantity = 3;

    world.things.placed.remove(&apples);
    assert_eq!(
        world.check_invariants(),
        Err(format!("item {apples} has no owner"))
    );
}

/// `may_open`, in its order: the piece, the reach, the leave, the lock. Nobody
/// reaches through a wall or a floor; leave covers one piece and runs out; an
/// owner's own piece still wants its key, and leave never opens a lock.
#[test]
fn may_open_asks_reach_then_leave_then_the_lock() {
    use ActionErrorCode::{InvalidAction, NotOwner, OutOfRange, UnknownTarget};

    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_DESK, Control::Player, &["owner"]);
    let owner = add(&mut world, "owner", HALL_POST, Control::Llm, &[]);
    own_the_chest_and_desk(&mut world, &owner);
    let open = |world: &World, who: &ActorId, piece: &str| {
        things::may_open(world, who, piece).map(|piece| piece.id)
    };

    assert_eq!(
        refused(open(&world, &you, "dev_sofa")),
        (UnknownTarget, "there is no furniture dev_sofa".into())
    );
    let out_of_reach = (OutOfRange, "the shelf is out of reach".to_string());
    assert_eq!(refused(open(&world, &you, "dev_shelf")), out_of_reach);
    for (beyond, why) in [
        (Vec3::new(182.85, 4.06, -458.6), "through the inner wall"),
        (Vec3::new(182.85, WALK_Y, -457.0), "from the yard below"),
    ] {
        place(&mut world, &you, beyond);
        assert_eq!(
            refused(open(&world, &you, "dev_shelf")),
            out_of_reach,
            "{why}"
        );
    }
    place(&mut world, &you, BY_THE_SHELF);
    assert_eq!(open(&world, &you, "dev_shelf"), Ok("dev_shelf".into()));

    // Out of reach comes before whose it is.
    assert_eq!(
        refused(open(&world, &you, "dev_chest")),
        (OutOfRange, "the chest is out of reach".into())
    );
    place(&mut world, &you, BY_THE_DESK);
    assert_eq!(
        refused(open(&world, &you, "dev_chest")),
        (NotOwner, "the chest is OWNER's; ask leave".into())
    );
    // Whose it is comes before the lock.
    assert_eq!(
        refused(open(&world, &you, "dev_desk")),
        (NotOwner, "the desk is OWNER's".into())
    );

    things::ask_leave(&mut world, &you, "dev_chest").expect("leave for the chest");
    assert_eq!(open(&world, &you, "dev_chest"), Ok("dev_chest".into()));
    assert_eq!(
        refused(open(&world, &you, "dev_desk")),
        (NotOwner, "your leave covers the chest, not the desk".into())
    );

    world.current_time = Some(clock().at(61.0));
    assert_eq!(
        refused(open(&world, &you, "dev_chest")),
        (
            NotOwner,
            "your leave to search the chest ran out at 08:00 on day 3".into()
        )
    );
    assert_eq!(
        refused(open(&world, &you, "dev_desk")),
        (NotOwner, "the desk is OWNER's".into())
    );

    // The owner's own desk wants its key in hand, not in the mouth.
    place(&mut world, &owner, BY_THE_DESK);
    let no_key = (InvalidAction, "no key you hold fits the desk".to_string());
    assert_eq!(refused(open(&world, &owner, "dev_desk")), no_key);
    assert_eq!(open(&world, &owner, "dev_chest"), Ok("dev_chest".into()));
    let key = world
        .add_stock(&owner, &stock("key", &[("pattern", "desk")], 1), "test:key")
        .expect("the desk key");
    assert_eq!(open(&world, &owner, "dev_desk"), Ok("dev_desk".into()));
    apply_action(
        &mut world,
        &owner,
        "pocket_item",
        &json!({"item_id": key.as_str(), "slot": "mouth"}),
    )
    .expect("into the cheek");
    assert_eq!(
        refused(open(&world, &owner, "dev_desk")),
        (
            InvalidAction,
            "the key that fits the desk is in your mouth; take it out first".into()
        )
    );

    // Leave for the desk itself still opens no lock.
    world.things.grants.push(Grant {
        to: you.clone(),
        scope: "dev_desk".into(),
        until: clock().at(120.0).game_days(),
        withdrawn: false,
    });
    assert_eq!(refused(open(&world, &you, "dev_desk")), no_key);
}

/// Leave is checked when the hand moves, not when it was asked: an hour's
/// leave that runs out between looking and taking refuses the take, and
/// asking again gives a fresh hour.
#[test]
fn leave_is_checked_when_the_hand_moves() {
    use ActionErrorCode::NotOwner;

    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_DESK, Control::Player, &["owner"]);
    let owner = add(&mut world, "owner", HALL_POST, Control::Llm, &[]);
    own_the_chest_and_desk(&mut world, &owner);
    let deed = world
        .place_new("dev_chest", &stock("deed", &[], 1), "test:deed")
        .expect("in the chest");

    things::ask_leave(&mut world, &you, "dev_chest").expect("an hour's leave");
    assert!(things::may_open(&world, &you, "dev_chest").is_ok());
    world.current_time = Some(clock().at(61.0));
    let lapsed = (
        NotOwner,
        "your leave to search the chest ran out at 08:00 on day 3".to_string(),
    );
    assert_eq!(
        refused(things::take(&mut world, &you, "dev_chest", &deed)),
        lapsed
    );
    assert_eq!(
        world.things.placed.get(&deed).map(String::as_str),
        Some("dev_chest")
    );

    assert_eq!(
        things::ask_leave(&mut world, &you, "dev_chest"),
        Ok("OWNER gives you leave to search the chest until 09:01 on day 3".into())
    );
    things::take(&mut world, &you, "dev_chest", &deed).expect("taken in time");
    world.current_time = Some(clock().at(122.0));
    assert_eq!(
        refused(things::put(&mut world, &you, &deed, "dev_chest")),
        (
            NotOwner,
            "your leave to search the chest ran out at 09:01 on day 3".into()
        )
    );
    assert!(world.characters[&you].holds().contains(&deed));
    world.assert_invariants();
}

/// Asking leave: of an owned piece, of its owner in earshot, of an owner who
/// gives it, on a clock. Given, it is dated by the owner's hours, they
/// remember giving it, and asking again replaces it.
#[test]
fn leave_is_asked_of_an_owner_in_earshot() {
    use ActionErrorCode::{InvalidAction, OutOfRange, UnknownTarget};

    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_DESK, Control::Player, &["owner"]);
    let owner = add(&mut world, "owner", BELOW, Control::Llm, &[]);
    own_the_chest_and_desk(&mut world, &owner);
    let ask = |world: &mut World, piece: &str| things::ask_leave(world, &you, piece);

    assert_eq!(
        refused(ask(&mut world, "dev_sofa")),
        (UnknownTarget, "there is no furniture dev_sofa".into())
    );
    assert_eq!(
        refused(ask(&mut world, "dev_shelf")),
        (InvalidAction, "nobody owns the shelf".into())
    );
    assert_eq!(
        refused(ask(&mut world, "dev_chest")),
        (OutOfRange, "OWNER is not here to ask".into()),
        "a floor and a shut door away"
    );
    let never = (
        InvalidAction,
        "OWNER will not have the desk searched".to_string(),
    );
    assert_eq!(
        refused(ask(&mut world, "dev_desk")),
        never,
        "away, an owner who never gives leave is not sought"
    );
    place(&mut world, &owner, HALL_POST);
    assert_eq!(refused(ask(&mut world, "dev_desk")), never);
    world.current_time = None;
    assert_eq!(
        refused(ask(&mut world, "dev_chest")),
        (InvalidAction, "there is no clock to give leave by".into())
    );
    assert!(world.things.grants.is_empty(), "no refusal gave leave");

    world.current_time = Some(clock().at(0.0));
    assert_eq!(
        ask(&mut world, "dev_chest"),
        Ok("OWNER gives you leave to search the chest until 08:00 on day 3".into())
    );
    assert_eq!(
        world.characters[&owner]
            .state
            .inbox
            .last()
            .map(String::as_str),
        Some(
            "A stranger (id you) asked you for leave to search the chest, and you gave it until \
             08:00 on day 3."
        )
    );
    world.current_time = Some(clock().at(30.0));
    assert_eq!(
        ask(&mut world, "dev_chest"),
        Ok("OWNER gives you leave to search the chest until 08:30 on day 3".into())
    );
    assert_eq!(
        world.things.grants,
        [Grant {
            to: you.clone(),
            scope: "dev_chest".into(),
            until: clock().at(30.0).game_days() + 1.0 / 24.0,
            withdrawn: false,
        }]
    );
}

// ------------------------------------------------------------------ the engine

/// Before the chest, nearer to it than to the desk.
const BY_THE_CHEST: Vec3 = Vec3::new(176.6, 4.06, -456.3);

fn player() -> ActorId {
    ActorId::from_raw("player")
}

/// The demo seed's engine on the committed nav and its rooms layer at
/// [`clock`]'s 07:00 on day 3, with no cognition to take a turn, polled once
/// with the player in the yard below the hall. OWNER, whom the player knows,
/// stands at the hall's post and owns the chest and the desk; nobody's round
/// moves them.
fn hall_engine() -> Engine {
    let mut engine = Engine::new(
        EngineConfig {
            clock: clock(),
            nav: Some(Arc::clone(&NAV)),
            ..EngineConfig::default()
        },
        &WorldSeed::from_json_str(&prompt_support::demo_seed()).expect("the demo seed loads"),
        prompt_support::areas(),
        prompt_support::catalog(),
        prompt_support::prompt_env(),
        Box::new(FakeCognition::default()),
        Box::new(NullTranscription),
        Box::new(NullTts),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (BELOW, 0.0),
        0,
        0.0,
    )
    .expect("the demo seed has a player");
    let world = engine.world_mut();
    let owner = add(world, "owner", HALL_POST, Control::Llm, &[]);
    own_the_chest_and_desk(world, &owner);
    world
        .characters
        .get_mut(&player())
        .expect("the demo seed's player")
        .state
        .knows
        .insert(owner);
    engine.poll(0.0, Vec::new());
    engine
}

/// What the engine answered `request_id`: the line, or the refusal.
fn answer(messages: &[EngineMessage], request_id: &str) -> Result<String, String> {
    messages
        .iter()
        .find_map(|message| match message {
            EngineMessage::CommandResult {
                request_id: answered,
                success,
                message,
                ..
            } if answered == request_id => Some(if *success {
                Ok(message.clone())
            } else {
                Err(message.clone())
            }),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{request_id} was never answered"))
}

/// The hand's moves the host was told of: kind, item and what moved where.
fn moves(messages: &[EngineMessage]) -> Vec<(String, Option<ItemId>, Option<String>)> {
    messages
        .iter()
        .filter_map(|message| match message {
            EngineMessage::WorldEvent {
                kind,
                item_id,
                text,
                ..
            } if kind.ends_with("_thing") => Some((kind.clone(), item_id.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

/// The `Things` message among `messages`, if one was sent.
fn things_said(messages: &[EngineMessage]) -> Option<(Vec<Paper>, Option<FurnitureHere>)> {
    messages.iter().find_map(|message| match message {
        EngineMessage::Things { papers, here, .. } => Some((papers.clone(), here.clone())),
        _ => None,
    })
}

/// What the player found at a piece: its id, and the names of what lies in
/// it or the reason they may not look.
fn found(here: &FurnitureHere) -> (&str, Result<Vec<String>, String>) {
    let names = here
        .contents
        .as_ref()
        .map(|items| items.iter().map(|item| item.display_name.clone()).collect());
    (here.id.as_str(), names.map_err(String::clone))
}

/// The player's hand by command: the position comes first, then reach,
/// leave and lock, and every outcome is answered in words. A take or a put is
/// told to the host with what moved where; a refusal moves nothing.
#[test]
fn the_players_hand_takes_puts_and_asks_leave_by_command() {
    let mut engine = hall_engine();
    let packet = engine
        .world_mut()
        .place_new("dev_shelf", &packet(), "test:packet")
        .expect("on the shelf");
    let mut now = 0.0;
    let mut spatial_seq = 0;
    // A game minute a command.
    let mut hand = |engine: &mut Engine, furniture: &str, op: FurnitureOp, at: Vec3| {
        now += 1.0;
        spatial_seq += 1;
        let command = EngineCommand::PlayerFurniture {
            request_id: "hand".into(),
            furniture: furniture.into(),
            op,
            position_m: at,
            spatial_seq,
        };
        let said = engine.poll(now, vec![command]);
        (answer(&said, "hand"), moves(&said))
    };
    let take = FurnitureOp::Take(packet.clone());
    let put = FurnitureOp::Put(packet.clone());

    assert_eq!(
        hand(&mut engine, "dev_shelf", take.clone(), BELOW),
        (Err("the shelf is out of reach".into()), Vec::new())
    );
    assert_eq!(
        hand(&mut engine, "dev_shelf", take, BY_THE_SHELF),
        (
            Ok("Player takes the packet sealed with a red cross from the shelf".into()),
            vec![(
                "take_thing".to_string(),
                Some(packet.clone()),
                Some("the packet sealed with a red cross from the shelf".to_string())
            )]
        ),
        "the command stands the player at the shelf before it reaches"
    );
    assert_eq!(engine.world().characters[&player()].holds()[0], packet);

    assert_eq!(
        hand(&mut engine, "dev_chest", put.clone(), BY_THE_CHEST),
        (Err("the chest is OWNER's; ask leave".into()), Vec::new())
    );
    assert_eq!(
        hand(&mut engine, "dev_desk", FurnitureOp::AskLeave, BY_THE_DESK),
        (
            Err("OWNER will not have the desk searched".into()),
            Vec::new()
        )
    );
    assert_eq!(
        hand(
            &mut engine,
            "dev_chest",
            FurnitureOp::AskLeave,
            BY_THE_CHEST
        ),
        (
            Ok("OWNER gives you leave to search the chest until 08:05 on day 3".into()),
            Vec::new()
        )
    );
    assert_eq!(
        hand(&mut engine, "dev_chest", put, BY_THE_CHEST),
        (
            Ok("Player puts the packet sealed with a red cross in the chest".into()),
            vec![(
                "put_thing".to_string(),
                Some(packet.clone()),
                Some("the packet sealed with a red cross in the chest".to_string())
            )]
        )
    );
    let world = engine.world();
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_chest")
    );
    assert!(!world.characters[&player()].holds().contains(&packet));
    world.assert_invariants();
}

/// The `Things` message: nothing until there is something to say, then the
/// nearest piece in reach with what lies in it, or why the player may not
/// look and whether asking leave could help, and the words of every document
/// they hold. It is sent again only when it changes: a step, a take, leave
/// given and leave run out.
#[test]
fn the_things_message_says_what_the_player_reads_and_reaches() {
    let mut engine = hall_engine();
    let world = engine.world_mut();
    let letter = world
        .place_new(
            "dev_shelf",
            &stock("letter", &[("display", "letter to the hall")], 1),
            "test:letter",
        )
        .expect("on the shelf");
    let words = Text {
        title: "To the hall".into(),
        body: "Keep the packet dry.\n\nAnd the candles.".into(),
    };
    world.things.texts.insert(letter.clone(), words.clone());
    world
        .place_new(
            "dev_chest",
            &stock("deed", &[("display", "deed of the yard")], 1),
            "test:deed",
        )
        .expect("in the chest");
    let mut spatial_seq = 0;
    let mut step = |engine: &mut Engine, now: f64, at: Vec3, op: Option<(&str, FurnitureOp)>| {
        spatial_seq += 1;
        let command = match op {
            None => EngineCommand::SpatialUpdate {
                spatial_seq,
                updates: vec![SpatialActorUpdate::new(player(), at, None)],
            },
            Some((furniture, op)) => EngineCommand::PlayerFurniture {
                request_id: "hand".into(),
                furniture: furniture.into(),
                op,
                position_m: at,
                spatial_seq,
            },
        };
        things_said(&engine.poll(now, vec![command]))
    };
    let paper = Paper {
        item: letter.clone(),
        title: words.title.clone(),
        body: words.body.clone(),
    };

    assert_eq!(
        step(&mut engine, 0.5, BELOW, None),
        None,
        "nothing to read and nothing in reach is never sent"
    );
    let (papers, here) = step(&mut engine, 1.0, BY_THE_SHELF, None).expect("the shelf in reach");
    assert!(papers.is_empty());
    let here = here.expect("a piece in reach");
    assert_eq!(here.name, "the shelf");
    assert_eq!(
        found(&here),
        ("dev_shelf", Ok(vec!["letter to the hall".to_string()]))
    );
    assert!(!here.ask_leave, "nobody owns the shelf");
    assert_eq!(
        step(&mut engine, 1.5, BY_THE_SHELF, None),
        None,
        "unchanged"
    );

    let (papers, here) = step(
        &mut engine,
        2.0,
        BY_THE_SHELF,
        Some(("dev_shelf", FurnitureOp::Take(letter.clone()))),
    )
    .expect("taken");
    assert_eq!(papers, [paper.clone()]);
    assert_eq!(
        found(&here.expect("in reach")),
        ("dev_shelf", Ok(Vec::new()))
    );

    let (papers, here) = step(&mut engine, 2.5, BY_THE_CHEST, None).expect("at the chest");
    assert_eq!(papers, [paper.clone()]);
    let here = here.expect("in reach");
    assert_eq!(
        found(&here),
        ("dev_chest", Err("the chest is OWNER's; ask leave".into()))
    );
    assert!(here.ask_leave, "its owner gives an hour's leave");
    let (_, here) = step(
        &mut engine,
        3.0,
        BY_THE_CHEST,
        Some(("dev_chest", FurnitureOp::AskLeave)),
    )
    .expect("leave given");
    let here = here.expect("in reach");
    assert_eq!(
        found(&here),
        ("dev_chest", Ok(vec!["deed of the yard".to_string()]))
    );
    assert!(!here.ask_leave, "leave in hand");
    let (_, here) = step(&mut engine, 64.0, BY_THE_CHEST, None).expect("leave run out");
    let here = here.expect("in reach");
    assert_eq!(
        found(&here),
        (
            "dev_chest",
            Err("your leave to search the chest ran out at 08:03 on day 3".into())
        )
    );
    assert!(here.ask_leave, "asking again gives it again");

    // The desk is never searched: shut, but asking is no use, so not offered.
    let (_, here) = step(&mut engine, 64.25, BY_THE_DESK, None).expect("at the desk");
    let here = here.expect("in reach");
    assert_eq!(
        found(&here),
        ("dev_desk", Err("the desk is OWNER's".into()))
    );
    assert!(!here.ask_leave);

    assert_eq!(
        step(&mut engine, 64.5, BELOW, None),
        Some((vec![paper], None)),
        "the letter is still in hand, and nothing is in reach"
    );
}

// ------------------------------------------------------------ comparisons

/// OWNER compares a letter and a deed, and a clerk the player has never met
/// matches their seals; each one's finding is a fact of the hall's papers.
fn comparing_pack() -> String {
    json!({
        "schema_version": 1,
        "facts": [{"id": "test.watched", "topic": "talk", "said": "somebody watches the hall",
            "seeded": ["owner"], "decays": false}],
        "inquiries": [{"id": "test_papers", "title": "The hall's papers", "reviewer": "owner",
            "review_office": "snuffing", "facts": ["test.watched", "test.hands", "test.seals"],
            "sources_needed": 1, "finding": "The hall is watched."}],
        "examinations": [
            {"examiner": "owner", "kinds": ["letter", "deed"], "game_minutes": 20,
             "fact": "test.hands", "said": "the letter and the deed are written in one hand"},
            {"examiner": "clerk", "kinds": ["deed", "letter"], "game_minutes": 30,
             "fact": "test.seals", "said": "the deed and the letter were sealed with one matrix"}
        ]
    })
    .to_string()
}

/// The comparisons in the `Case` message among `messages`, if one was sent.
fn comparisons_said(messages: &[EngineMessage]) -> Option<Vec<CaseExamination>> {
    messages.iter().find_map(|message| match message {
        EngineMessage::Case { examinations, .. } => Some(examinations.clone()),
        _ => None,
    })
}

/// Acceptance 5, as the player's record has it. OWNER's comparison is under
/// way, then held, and their account of what they found is among the matter's
/// accounts as one who saw it. The clerk's, begun on the same two papers, is
/// broken off when the player goes down to the yard, and stays on the record
/// with its reason. The clerk is a stranger to the player, and so named.
#[test]
fn the_case_message_lists_each_comparison_under_way_held_or_broken_off() {
    let mut engine = hall_engine();
    let world = engine.world_mut();
    let owner = ActorId::from_raw("owner");
    let clerk = add(
        world,
        "clerk",
        Vec3::new(181.5, 4.06, -456.0),
        Control::Llm,
        &[],
    );
    for who in [&owner, &clerk] {
        world
            .characters
            .get_mut(who)
            .expect("in the hall")
            .state
            .daily_round = vec!["at Dayspring: keep the hall".into()];
    }
    inquiry::install(world, &comparing_pack()).expect("the pack installs");
    for (kind, display) in [
        ("letter", "letter to the hall"),
        ("deed", "deed of the yard"),
    ] {
        world
            .add_stock(
                &player(),
                &stock(kind, &[("display", display)], 1),
                &format!("test:{kind}"),
            )
            .expect("in the player's hands");
    }
    let examine = |examiner: &ActorId| EngineCommand::PlayerExamine {
        request_id: format!("examine {examiner}"),
        examiner: examiner.clone(),
    };
    let row = |examiner: &str, compared: &str, state| CaseExamination {
        examiner: examiner.into(),
        doing: format!("comparing {compared}"),
        did: format!("compared {compared}"),
        state,
    };
    let hands = |state| {
        row(
            "OWNER",
            "the letter to the hall and the deed of the yard",
            state,
        )
    };
    let seals = |state| {
        row(
            "a stranger (id clerk)",
            "the deed of the yard and the letter to the hall",
            state,
        )
    };

    let said = engine.poll(
        1.0,
        vec![
            EngineCommand::SpatialUpdate {
                spatial_seq: 1,
                updates: vec![SpatialActorUpdate::new(player(), BY_THE_SHELF, None)],
            },
            examine(&owner),
        ],
    );
    assert_eq!(
        answer(&said, "examine owner"),
        Ok(
            "OWNER begins to compare the letter to the hall and the deed of the yard; done at \
            about 07:21 on day 3"
                .into()
        )
    );
    let under_way = hands(CaseExaminationState::UnderWay {
        when: "done at about 07:21 on day 3".into(),
    });
    assert_eq!(comparisons_said(&said), Some(vec![under_way]));
    assert_eq!(
        comparisons_said(&engine.poll(10.0, Vec::new())),
        None,
        "unchanged"
    );

    let said = engine.poll(25.0, Vec::new());
    let held = hands(CaseExaminationState::Held {
        at: "07:25 on day 3".into(),
    });
    assert_eq!(comparisons_said(&said), Some(vec![held.clone()]));
    let accounts: Vec<(String, String, String)> = said
        .iter()
        .find_map(|message| match message {
            EngineMessage::Case { inquiries, .. } => Some(&inquiries[0].accounts),
            _ => None,
        })
        .expect("the record was sent")
        .iter()
        .map(|account| {
            (
                account.speaker_name.clone(),
                account.word.clone(),
                account.register.clone(),
            )
        })
        .collect();
    assert_eq!(
        accounts,
        [(
            "OWNER".to_string(),
            "the letter and the deed are written in one hand".to_string(),
            "saw it themselves".to_string()
        )]
    );

    let said = engine.poll(26.0, vec![examine(&clerk)]);
    assert_eq!(
        answer(&said, "examine clerk"),
        Ok(
            "A stranger (id clerk) begins to compare the deed of the yard and the letter to \
            the hall; done at about 07:56 on day 3"
                .into()
        )
    );
    let seals_under_way = seals(CaseExaminationState::UnderWay {
        when: "done at about 07:56 on day 3".into(),
    });
    assert_eq!(
        comparisons_said(&said),
        Some(vec![held.clone(), seals_under_way])
    );
    engine.poll(
        27.0,
        vec![EngineCommand::SpatialUpdate {
            spatial_seq: 2,
            updates: vec![SpatialActorUpdate::new(player(), BELOW, None)],
        }],
    );
    let broken_off = seals(CaseExaminationState::BrokenOff {
        at: "07:28 on day 3".into(),
        why: "you went out of each other's reach".into(),
    });
    assert_eq!(
        comparisons_said(&engine.poll(28.0, Vec::new())),
        Some(vec![held, broken_off.clone()])
    );
    assert_eq!(
        comparisons_said(&engine.poll(70.0, Vec::new())),
        None,
        "past its time, a broken-off comparison stays as it ended"
    );
    let world = engine.world();
    assert!(
        world
            .knowledge
            .key_of(&cathedral_sim::FactId::from_raw("test.seals"))
            .is_none(),
        "and found nothing"
    );
}

// ------------------------------------- named things, and leave on a finding

/// In the hall, more than an arm's reach from its post and in earshot of it.
const ACROSS_THE_HALL: Vec3 = Vec3::new(174.5, 4.06, -456.0);
/// Beside the hall's post, in reach of the shelf.
const BESIDE_THE_POST: Vec3 = Vec3::new(181.5, 4.06, -456.0);

/// OWNER's candle book, which they hold, and the chandler's docket, which
/// CLERK holds and keeps. OWNER compares the two, and what they find is the
/// one point of the book's matter, whose full finding lets the player take the
/// book for two hours; the desk's matter's lets them search OWNER's locked
/// desk.
fn candles_pack() -> String {
    json!({
        "schema_version": 1,
        "facts": [{"id": "test.short", "topic": "talk", "said": "the candles came up short",
            "seeded": ["owner"], "decays": false}],
        "things": [
            {"id": "book", "held_by": "owner", "kind": "ledger", "display": "candle book",
             "title": "Candles in", "text": "Fourteen came up."},
            {"id": "docket", "held_by": "clerk", "keeper": "clerk", "kind": "letter",
             "display": "chandler's docket", "title": "Docket", "text": "Two dozen sent."}
        ],
        "examinations": [{"examiner": "owner", "things": ["book", "docket"], "game_minutes": 20,
            "fact": "test.counted",
            "said": "the candle book enters fourteen where the docket bills two dozen"}],
        "inquiries": [
            {"id": "test_desk", "title": "The candles", "reviewer": "owner",
             "review_office": "snuffing", "facts": ["test.short"], "sources_needed": 1,
             "finding": "The candles came up short.", "search": {"piece": "dev_desk", "hours": 2}},
            {"id": "test_book", "title": "The candle book", "reviewer": "owner",
             "review_office": "snuffing", "facts": ["test.counted"], "sources_needed": 1,
             "finding": "The book enters fewer than were sent.",
             "search": {"thing": "book", "hours": 2}}
        ]
    })
    .to_string()
}

/// CLERK beside OWNER, a round for each, and [`candles_pack`] laid in a world
/// where OWNER already owns the chest and the desk: the book and the docket.
fn lay_candles(world: &mut World) -> (ItemId, ItemId) {
    let owner = ActorId::from_raw("owner");
    let clerk = add(world, "clerk", BESIDE_THE_POST, Control::Llm, &["owner"]);
    for who in [&owner, &clerk] {
        world
            .characters
            .get_mut(who)
            .expect("in the hall")
            .state
            .daily_round = vec!["at Dayspring: keep the hall".into()];
    }
    inquiry::install(world, &candles_pack()).expect("the pack installs");
    let first = |who: &ActorId| world.characters[who].holds()[0].clone();
    (first(&owner), first(&clerk))
}

/// [`hall_world`] with YOU, the player, before the shelf, OWNER at the hall's
/// post, and [`lay_candles`].
fn candles_world() -> (World, ActorId, ItemId, ItemId) {
    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_SHELF, Control::Player, &["owner"]);
    let owner = add(&mut world, "owner", HALL_POST, Control::Llm, &[]);
    own_the_chest_and_desk(&mut world, &owner);
    let (book, docket) = lay_candles(&mut world);
    (world, you, book, docket)
}

/// [`hall_engine`] with [`lay_candles`].
fn candles_engine() -> (Engine, ItemId, ItemId) {
    let mut engine = hall_engine();
    let (book, docket) = lay_candles(engine.world_mut());
    (engine, book, docket)
}

/// `matter`'s review found it in full `minutes` after 07:00 on day 3.
fn found_in_full(world: &mut World, matter: &str, minutes: f64) {
    world
        .inquiries
        .iter_mut()
        .find(|inquiry| inquiry.id == matter)
        .expect("a matter of the pack")
        .finding = Some(Finding {
        held: clock().at(minutes),
        accounts: 1,
        sources: 1,
        missing: Vec::new(),
    });
}

/// The leave on a finding to search `scope`: when it runs out in minutes
/// after 07:00 on day 3, and whether it is live.
fn leave(world: &World, scope: &Scope) -> Option<(i64, bool)> {
    let opening = clock().at(0.0).game_days();
    things::leave_on_finding(world, scope)
        .map(|(until, live)| (((until - opening) * 24.0 * 60.0).round() as i64, live))
}

/// The player standing at `at`.
fn stand(at: Vec3, spatial_seq: i64) -> EngineCommand {
    EngineCommand::SpatialUpdate {
        spatial_seq,
        updates: vec![SpatialActorUpdate::new(player(), at, None)],
    }
}

fn ask_to_compare(examiner: &ActorId) -> EngineCommand {
    EngineCommand::PlayerExamine {
        request_id: "examine".into(),
        examiner: examiner.clone(),
    }
}

/// A comparison of two named things takes each from the player's hands or
/// the examiner's own: OWNER sets the candle book they hold beside the docket
/// the player holds, and the book stays where it was. Held, what OWNER found is
/// their account on the player's record, as one who saw it.
#[test]
fn a_named_comparison_takes_the_examiners_own_thing() {
    let (mut engine, book, docket) = candles_engine();
    let [owner, clerk] = ["owner", "clerk"].map(ActorId::from_raw);
    engine
        .world_mut()
        .transfer_item_quantity(&clerk, &player(), &docket, 1, "test:lent")
        .expect("into the player's hands");

    let said = engine.poll(1.0, vec![stand(BY_THE_SHELF, 1), ask_to_compare(&owner)]);
    assert_eq!(
        answer(&said, "examine"),
        Ok(
            "OWNER begins to compare the candle book and the chandler's docket; done at about \
            07:21 on day 3"
                .into()
        )
    );
    let world = engine.world();
    assert!(matches!(
        &world.things.examinations[0].run,
        Run::Compare { objects, .. } if *objects == [book.clone(), docket.clone()]
    ));

    engine.poll(25.0, Vec::new());
    let world = engine.world();
    assert!(matches!(
        world.things.examinations[0].end,
        Some(End::Held(_))
    ));
    let accounts = &world.knowledge.player_learned[&FactId::from_raw("test.counted")].accounts;
    assert_eq!(
        (
            accounts.len(),
            &accounts[0].speaker,
            accounts[0].origin.as_ref()
        ),
        (1, &owner, Some(&owner))
    );
    assert!(
        world.characters[&owner].holds().contains(&book),
        "the book never moved"
    );
    assert!(world.characters[&player()].holds().contains(&docket));
}

/// A named comparison wants the very things it names: a docket that looks
/// the same is not the one. Under way, the real one held out in an offer
/// breaks it off, the lookalike in hand notwithstanding.
#[test]
fn a_named_comparison_refuses_a_lookalike() {
    let (mut engine, _, docket) = candles_engine();
    let [owner, clerk] = ["owner", "clerk"].map(ActorId::from_raw);
    engine
        .world_mut()
        .add_stock(
            &player(),
            &stock("letter", &[("display", "chandler's docket")], 1),
            "test:lookalike",
        )
        .expect("a docket that looks the same");
    let said = engine.poll(1.0, vec![stand(BY_THE_SHELF, 1), ask_to_compare(&owner)]);
    assert_eq!(
        answer(&said, "examine"),
        Err("OWNER has nothing to compare in what you carry".into())
    );

    let world = engine.world_mut();
    world
        .transfer_item_quantity(&clerk, &player(), &docket, 1, "test:lent")
        .expect("the real one");
    let said = engine.poll(2.0, vec![ask_to_compare(&owner)]);
    assert!(answer(&said, "examine").is_ok(), "{said:?}");
    let offer = json!({"item_id": docket.as_str(), "target": "owner"});
    apply_action(engine.world_mut(), &player(), "offer_item", &offer).expect("held out");
    engine.poll(3.0, Vec::new());
    let end = engine.world().things.examinations[0].end.clone();
    assert!(
        matches!(&end, Some(End::BrokenOff { why, .. })
            if why == "the chandler's docket was no longer in your hands or theirs to compare"),
        "{end:?}"
    );
}

/// A thing its keeper is comparing, held out to them under way, is taken back
/// into their hands before the comparison looks for it, and the comparison
/// goes on: the examiner's hands are one of the two it may lie in.
#[test]
fn a_named_comparison_goes_on_when_the_examiner_takes_back_what_they_keep() {
    let (mut engine, _, docket) = candles_engine();
    let [owner, clerk] = ["owner", "clerk"].map(ActorId::from_raw);
    let world = engine.world_mut();
    world
        .transfer_item_quantity(&clerk, &player(), &docket, 1, "test:lent")
        .expect("into the player's hands");
    world.things.keepers.insert(docket.clone(), owner.clone());
    let said = engine.poll(1.0, vec![stand(BY_THE_SHELF, 1), ask_to_compare(&owner)]);
    assert!(answer(&said, "examine").is_ok(), "{said:?}");
    let offer = json!({"item_id": docket.as_str(), "target": "owner"});
    apply_action(engine.world_mut(), &player(), "offer_item", &offer).expect("held out");

    engine.poll(2.0, Vec::new());
    let world = engine.world();
    assert!(
        world.characters[&owner].holds().contains(&docket),
        "taken back"
    );
    assert!(
        world.things.examinations[0].end.is_none(),
        "{:?}",
        world.things.examinations[0].end
    );
    engine.poll(25.0, Vec::new());
    let end = engine.world().things.examinations[0].end.clone();
    assert!(matches!(end, Some(End::Held(_))), "{end:?}");
}

/// A full finding on the desk's matter gives the player leave to search the
/// desk for the two hours the matter names, from the review that found it:
/// past its owner, who will not have it searched, and never past its lock.
/// Nobody else holds it, a finding still wanting gives none, it runs out, and
/// a later full review dates it again. (A grant on the desk still opens no
/// lock: `may_open_asks_reach_then_leave_then_the_lock`.)
#[test]
fn a_finding_leave_passes_the_owner_not_the_lock_until_it_lapses() {
    use ActionErrorCode::{InvalidAction, NotOwner};

    let (mut world, you, _, _) = candles_world();
    let clerk = ActorId::from_raw("clerk");
    for who in [&you, &clerk] {
        place(&mut world, who, BY_THE_DESK);
    }
    world
        .add_stock(
            &clerk,
            &stock("key", &[("pattern", "desk")], 1),
            "test:clerk",
        )
        .expect("a desk key");
    let desk = Scope::Piece("dev_desk".into());
    let open = |world: &World, who: &ActorId, piece: &str| {
        things::may_open(world, who, piece).map(|piece| piece.id)
    };
    let theirs = (NotOwner, "the desk is OWNER's".to_string());
    assert_eq!(leave(&world, &desk), None);
    assert_eq!(refused(open(&world, &you, "dev_desk")), theirs);

    found_in_full(&mut world, "test_desk", 0.0);
    world.inquiries[0].finding.as_mut().expect("found").missing = vec![Support::IndependentSource];
    assert_eq!(
        leave(&world, &desk),
        None,
        "a finding still wanting gives none"
    );
    assert_eq!(refused(open(&world, &you, "dev_desk")), theirs);

    found_in_full(&mut world, "test_desk", 0.0);
    assert_eq!(leave(&world, &desk), Some((120, true)));
    let no_key = (InvalidAction, "no key you hold fits the desk".to_string());
    assert_eq!(refused(open(&world, &you, "dev_desk")), no_key);
    assert_eq!(
        refused(open(&world, &you, "dev_chest")),
        (NotOwner, "the chest is OWNER's; ask leave".into()),
        "it covers the desk alone"
    );
    assert_eq!(
        refused(open(&world, &clerk, "dev_desk")),
        theirs,
        "it is the player's alone"
    );
    world
        .add_stock(&you, &stock("key", &[("pattern", "desk")], 1), "test:yours")
        .expect("a desk key");
    assert_eq!(open(&world, &you, "dev_desk"), Ok("dev_desk".into()));

    world.current_time = Some(clock().at(121.0));
    assert_eq!(leave(&world, &desk), Some((120, false)));
    assert_eq!(
        refused(open(&world, &you, "dev_desk")),
        (
            NotOwner,
            "your leave on the finding to search the desk ran out at 09:00 on day 3".into()
        )
    );

    found_in_full(&mut world, "test_desk", 90.0);
    assert_eq!(leave(&world, &desk), Some((210, true)));
    assert_eq!(open(&world, &you, "dev_desk"), Ok("dev_desk".into()));
}

/// Asked about the book's matter under the leave its full finding gives, the
/// one holding the book hands it over whole: within arm's reach, and while
/// the leave lasts. A refusal says why and changes nothing. Everyone in
/// earshot sees the book taken, and its holder is told why.
#[test]
fn asked_under_a_leave_the_holder_hands_over_within_reach_only() {
    use ActionErrorCode::{InvalidAction, OutOfRange};

    let (mut world, you, book, _) = candles_world();
    let owner = ActorId::from_raw("owner");
    let nothing = (
        InvalidAction,
        "OWNER has nothing to tell you about that".to_string(),
    );
    assert_eq!(
        refused(inquiry::ask(&mut world, &owner, "test_book")),
        nothing,
        "no finding, no leave"
    );

    found_in_full(&mut world, "test_book", 0.0);
    place(&mut world, &you, ACROSS_THE_HALL);
    let before = world.clone();
    assert_eq!(
        refused(inquiry::ask(&mut world, &owner, "test_book")),
        (
            OutOfRange,
            "OWNER is out of reach to hand you the candle book".into()
        )
    );
    assert!(world == before, "a refused ask changes nothing");

    place(&mut world, &you, BY_THE_SHELF);
    world.drain_events();
    assert_eq!(
        inquiry::ask(&mut world, &owner, "test_book"),
        Ok("OWNER hands you the candle book".into())
    );
    assert!(world.characters[&you].holds().contains(&book));
    assert!(!world.characters[&owner].holds().contains(&book));
    let events = world.drain_events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(
        (
            events[0].kind.as_str(),
            events[0].text.as_deref(),
            events[0].item_id.as_ref()
        ),
        (
            "take_thing",
            Some("the candle book from OWNER"),
            Some(&book)
        )
    );
    assert!(events[0].recipient_ids.contains(&owner));
    assert_eq!(
        world.characters[&owner]
            .state
            .inbox
            .last()
            .map(String::as_str),
        Some(
            "A stranger (id you) took the candle book from your hands, as the finding on \"The \
             candle book\" gives them leave to."
        )
    );
    world.assert_invariants();
    assert_eq!(
        refused(inquiry::ask(&mut world, &owner, "test_book")),
        nothing,
        "it is not theirs to hand over any more"
    );

    world
        .transfer_item_quantity(&you, &owner, &book, 1, "test:back")
        .expect("handed back");
    world.current_time = Some(clock().at(121.0));
    assert_eq!(
        refused(inquiry::ask(&mut world, &owner, "test_book")),
        (
            InvalidAction,
            "your leave on the finding to search the candle book ran out at 09:00 on day 3".into()
        ),
        "the leave has run out, and the refusal says so"
    );
}

/// Under the desk's leave its owner, asked about the matter, gives their
/// account and hands over the key in their hands that fits the desk, and the
/// player opens it; a key in their mouth is not to hand. Their own desk is
/// shut to them from then on.
#[test]
fn asked_under_a_desk_leave_the_owner_hands_over_its_key() {
    let (mut world, you, _, _) = candles_world();
    let owner = ActorId::from_raw("owner");
    let key = world
        .add_stock(&owner, &stock("key", &[("pattern", "desk")], 1), "test:key")
        .expect("the desk key");
    found_in_full(&mut world, "test_desk", 0.0);
    let account = "OWNER tells you: \"the candles came up short\"";

    let id = json!({"item_id": key.as_str()});
    apply_action(
        &mut world,
        &owner,
        "pocket_item",
        &json!({"item_id": key.as_str(), "slot": "mouth"}),
    )
    .expect("into the cheek");
    assert_eq!(
        inquiry::ask(&mut world, &owner, "test_desk"),
        Ok(account.to_string()),
        "an account, and no key out of a mouth"
    );
    apply_action(&mut world, &owner, "retrieve_item", &id).expect("out again");
    assert_eq!(
        inquiry::ask(&mut world, &owner, "test_desk"),
        Ok(format!("{account}, and hands you the wet desk key"))
    );
    assert!(world.characters[&you].holds().contains(&key));

    place(&mut world, &you, BY_THE_DESK);
    assert_eq!(
        things::may_open(&world, &you, "dev_desk").map(|piece| piece.id),
        Ok("dev_desk".into())
    );
    place(&mut world, &owner, BY_THE_DESK);
    assert_eq!(
        refused(things::may_open(&world, &owner, "dev_desk")),
        (
            ActionErrorCode::InvalidAction,
            "no key you hold fits the desk".into()
        )
    );
    world.assert_invariants();
}

/// Carrying their errand's thing to the desk, whoever owns it keeps its key
/// until it is put there, so what they carry is never left in their hands for
/// want of it: asked under the desk's leave, they say so, with their account
/// if they have one. With nothing of the errand's in hand, they hand the key
/// over.
#[test]
fn an_owner_on_an_errand_to_the_desk_keeps_its_key_until_done() {
    let (mut world, you, book, docket) = candles_world();
    let [owner, clerk] = ["owner", "clerk"].map(ActorId::from_raw);
    let key = world
        .add_stock(&owner, &stock("key", &[("pattern", "desk")], 1), "test:key")
        .expect("the desk key");
    found_in_full(&mut world, "test_desk", 0.0);
    let now = world.current_time.expect("a clock").game_days();
    let errand = |actor: &ActorId, item: &ItemId| Errand {
        actor: actor.clone(),
        item: item.clone(),
        from: "dev_shelf".into(),
        to: "dev_desk".into(),
        warned: None,
        watched: None,
        due: now,
        ends: now + 0.1,
    };
    // OWNER holds the book, as if just taken off the shelf.
    world.things.errands.push(errand(&owner, &book));
    assert_eq!(
        inquiry::ask(&mut world, &owner, "test_desk"),
        Ok(
            "OWNER tells you: \"the candles came up short\", but will not give up the key to \
            the desk until done with it"
                .to_string()
        )
    );
    assert!(world.characters[&owner].holds().contains(&key));
    world.things.errands.clear();
    world.things.errands.push(errand(&owner, &docket));
    let handed = inquiry::ask(&mut world, &owner, "test_desk").expect("an account and the key");
    assert!(handed.contains(", and hands you the "), "{handed}");
    assert!(world.characters[&you].holds().contains(&key));

    // Somebody with no account to give says only why the key stays with them.
    world.things.owners.insert(
        "dev_desk".into(),
        Owned {
            owner: clerk.clone(),
            leave_hours: None,
            withdraw_when: Vec::new(),
        },
    );
    world
        .transfer_item_quantity(&you, &clerk, &key, 1, "test:to the clerk")
        .expect("the key to the clerk");
    world.things.errands.clear();
    world.things.errands.push(errand(&clerk, &docket));
    assert_eq!(
        refused(inquiry::ask(&mut world, &clerk, "test_desk")),
        (
            ActionErrorCode::InvalidAction,
            "A stranger (id clerk) will not give up the key to the desk until done with it".into()
        )
    );
    assert!(world.characters[&clerk].holds().contains(&key));
}

/// Asked about the book's matter, CLERK, who keeps the docket its comparison
/// needs, lends it with no finding needed and is told it is to come back;
/// holding it without keeping it lends nothing.
/// Asked about another matter, nobody lends it, and the comparison's own
/// examiner keeps what they keep. Held out to anybody but CLERK it stays held
/// out; to CLERK, it is taken back on the next poll, with no turn spent.
#[test]
fn a_keeper_lends_a_paper_a_matters_comparison_needs_and_takes_it_back() {
    let (mut engine, book, docket) = candles_engine();
    let [owner, clerk] = ["owner", "clerk"].map(ActorId::from_raw);
    let ask = |who: &ActorId, matter: &str| EngineCommand::PlayerAsk {
        request_id: format!("ask {who} {matter}"),
        target_id: who.clone(),
        inquiry_id: matter.into(),
    };
    let said = engine.poll(1.0, vec![stand(BY_THE_SHELF, 1), ask(&clerk, "test_desk")]);
    assert_eq!(
        answer(&said, "ask clerk test_desk"),
        Err("A stranger (id clerk) has nothing to tell you about that".into())
    );
    // Holding the docket is not keeping it: kept by nobody, it is not lent.
    let kept = engine
        .world_mut()
        .things
        .keepers
        .remove(&docket)
        .expect("CLERK keeps the docket");
    let unkept = EngineCommand::PlayerAsk {
        request_id: "ask an unkept docket".into(),
        target_id: clerk.clone(),
        inquiry_id: "test_book".into(),
    };
    let said = engine.poll(1.5, vec![unkept]);
    assert_eq!(
        answer(&said, "ask an unkept docket"),
        Err("A stranger (id clerk) has nothing to tell you about that".into())
    );
    assert!(engine.world().characters[&clerk].holds().contains(&docket));
    engine
        .world_mut()
        .things
        .keepers
        .insert(docket.clone(), kept);
    engine
        .world_mut()
        .things
        .keepers
        .insert(book.clone(), owner.clone());
    let said = engine.poll(2.0, vec![ask(&owner, "test_book")]);
    assert_eq!(
        answer(&said, "ask owner test_book"),
        Err("OWNER has nothing to tell you about that".into())
    );

    let said = engine.poll(3.0, vec![ask(&clerk, "test_book")]);
    assert_eq!(
        answer(&said, "ask clerk test_book"),
        Ok(
            "A stranger (id clerk) lends you the chandler's docket; hold it out to them when you \
            are done"
                .into()
        )
    );
    assert_eq!(
        moves(&said),
        [(
            "take_thing".to_string(),
            Some(docket.clone()),
            Some("the chandler's docket from a stranger (id clerk)".to_string())
        )]
    );
    let world = engine.world();
    assert!(world.characters[&player()].holds().contains(&docket));
    assert_eq!(
        world.characters[&clerk]
            .state
            .inbox
            .last()
            .map(String::as_str),
        Some(
            "You lent a stranger (id player) the chandler's docket, which they need for \"The \
             candle book\". It is yours, and is to come back to you."
        )
    );

    let offer = |target: &ActorId, spatial_seq: i64| EngineCommand::PlayerOffer {
        request_id: format!("offer {target}"),
        item_id: docket.clone(),
        target_id: target.clone(),
        quantity: None,
        position_m: BY_THE_SHELF,
        spatial_seq,
    };
    let took_back = |said: &[EngineMessage]| {
        said.iter()
            .filter(|message| {
                matches!(message, EngineMessage::Diagnostic(line)
                    if line.starts_with("[things] clerk took back"))
            })
            .count()
    };
    let said = engine.poll(4.0, vec![offer(&owner, 2)]);
    assert!(answer(&said, "offer owner").is_ok(), "{said:?}");
    assert_eq!(took_back(&engine.poll(5.0, Vec::new())), 0);
    assert!(
        engine.world().offers.contains_key(&docket),
        "OWNER does not keep it"
    );

    let retract = EngineCommand::PlayerRetract {
        request_id: "retract".into(),
        item_id: docket.clone(),
    };
    engine.poll(6.0, vec![retract, offer(&clerk, 3)]);
    let said = engine.poll(7.0, Vec::new());
    assert!(
        said.iter()
            .any(|message| matches!(message, EngineMessage::Diagnostic(line)
            if *line == format!("[things] clerk took back {docket}"))),
        "{said:?}"
    );
    let world = engine.world();
    assert!(world.characters[&clerk].holds().contains(&docket));
    assert!(world.offers.is_empty());
    world.assert_invariants();
    assert_eq!(took_back(&engine.poll(8.0, Vec::new())), 0, "and once");
}

/// Asked about the desk's matter once the leave its finding gave has run
/// out, the desk's owner still gives their account, says the leave ran out
/// in the words the desk itself would, and keeps the key. Somebody with
/// nothing the leave would have them hand over is asked as before.
#[test]
fn asked_under_a_lapsed_finding_leave_the_owner_says_it_ran_out() {
    let (mut world, you, _, _) = candles_world();
    let [owner, clerk] = ["owner", "clerk"].map(ActorId::from_raw);
    let key = world
        .add_stock(&owner, &stock("key", &[("pattern", "desk")], 1), "test:key")
        .expect("the desk key");
    found_in_full(&mut world, "test_desk", 0.0);
    world.current_time = Some(clock().at(121.0));
    let ran_out = "your leave on the finding to search the desk ran out at 09:00 on day 3";
    place(&mut world, &you, BY_THE_DESK);
    assert_eq!(
        things::may_open(&world, &you, "dev_desk").map_err(|refusal| refusal.message),
        Err(ran_out.to_string()),
        "the desk's own words"
    );
    place(&mut world, &you, BY_THE_SHELF);
    assert_eq!(
        inquiry::ask(&mut world, &owner, "test_desk"),
        Ok(format!(
            "OWNER tells you: \"the candles came up short\", but {ran_out}"
        ))
    );
    assert!(world.characters[&owner].holds().contains(&key));
    assert_eq!(
        refused(inquiry::ask(&mut world, &clerk, "test_desk")),
        (
            ActionErrorCode::InvalidAction,
            "A stranger (id clerk) has nothing to tell you about that".into()
        )
    );
}

/// A kept thing lying in a piece its keeper owns stays there: leave to
/// search the piece lets the player look, not take it out, and the keeper
/// alone takes it. A thing kept by somebody else, or lying in a piece that is
/// not its keeper's, is taken as anything else is.
#[test]
fn a_kept_thing_stays_in_its_keepers_piece() {
    let mut world = hall_world();
    let you = add(&mut world, "you", BY_THE_CHEST, Control::Player, &["owner"]);
    let owner = add(&mut world, "owner", HALL_POST, Control::Llm, &[]);
    let clerk = add(&mut world, "clerk", BESIDE_THE_POST, Control::Llm, &[]);
    own_the_chest_and_desk(&mut world, &owner);
    let lay = |world: &mut World, piece: &str, keeper: &ActorId, n: u32| {
        let tools = stock("tool", &[("display", "carpenter's plane")], 1);
        let item = world
            .place_new(piece, &tools, &format!("test:tool {n}"))
            .expect("laid");
        world.things.keepers.insert(item.clone(), keeper.clone());
        item
    };
    let pledged = lay(&mut world, "dev_chest", &owner, 0);
    let others = lay(&mut world, "dev_chest", &clerk, 1);
    let on_the_shelf = lay(&mut world, "dev_shelf", &owner, 2);
    world.things.grants.push(Grant {
        to: you.clone(),
        scope: "dev_chest".into(),
        until: clock().at(60.0).game_days(),
        withdrawn: false,
    });

    let before = world.clone();
    assert_eq!(
        refused(things::take(&mut world, &you, "dev_chest", &pledged)),
        (
            ActionErrorCode::NotOwner,
            "the carpenter's plane is in OWNER's keeping and stays in the chest".into()
        )
    );
    assert!(world == before, "a refusal moves nothing");
    assert!(things::take(&mut world, &you, "dev_chest", &others).is_ok());
    place(&mut world, &you, BY_THE_SHELF);
    assert!(things::take(&mut world, &you, "dev_shelf", &on_the_shelf).is_ok());

    place(&mut world, &owner, BY_THE_CHEST);
    assert!(things::take(&mut world, &owner, "dev_chest", &pledged).is_ok());
    world.assert_invariants();
}

// ------------------------------------------------------------- watching

/// What the player sees, watching OWNER's errand through to the desk.
const CARRIED: &str = "test.carried";

/// [`hall_world`] with YOU, the player, across the hall, knowing OWNER and
/// CLERK; CLERK beside the desk; and OWNER, who owns the chest and the desk
/// and holds the desk's key, before the shelf on an errand live now: the
/// packet off the shelf and into the desk, or into the chest once OWNER holds
/// the warning, and what the player sees watching it to the desk. Returns the
/// world, the player, OWNER and the packet.
fn watch_world() -> (World, ActorId, ActorId, ItemId) {
    let mut world = hall_world();
    let you = add(
        &mut world,
        "you",
        ACROSS_THE_HALL,
        Control::Player,
        &["owner", "clerk"],
    );
    let owner = add(&mut world, "owner", BY_THE_SHELF, Control::Llm, &[]);
    add(&mut world, "clerk", BY_THE_DESK, Control::Llm, &[]);
    own_the_chest_and_desk(&mut world, &owner);
    world
        .add_stock(&owner, &stock("key", &[("pattern", "desk")], 1), "test:key")
        .expect("the desk key");
    let packet = world
        .place_new("dev_shelf", &packet(), "test:packet")
        .expect("on the shelf");
    let now = world.current_time.expect("a clock").game_days();
    world.things.errands.push(Errand {
        actor: owner.clone(),
        item: packet.clone(),
        from: "dev_shelf".into(),
        to: "dev_desk".into(),
        warned: Some(Warned {
            fact: FactId::from_raw("test.warning"),
            put_in: "dev_chest".into(),
        }),
        watched: Some(Watched {
            fact: FactId::from_raw(CARRIED),
            said: "{subject} carried the packet off the shelf and into the desk {day}".into(),
        }),
        due: now,
        ends: now + 0.1,
    });
    (world, you, owner, packet)
}

/// The world `minutes` game minutes after 07:00 on day 3.
fn at_minute(world: &mut World, minutes: f64) {
    world.current_time = Some(clock().at(minutes));
}

/// Why the last watch was broken off, if it was.
fn broken_off(world: &World) -> Option<String> {
    match &world.things.watch {
        Some(Watch {
            end: Some(End::BrokenOff { why, .. }),
            ..
        }) => Some(why.clone()),
        _ => None,
    }
}

/// [`watch_world`] with the packet taken off the shelf in the player's sight.
fn watching() -> (World, ActorId, ActorId, ItemId) {
    let (mut world, you, owner, packet) = watch_world();
    assert_eq!(things::sighted(&mut world, &owner, Sighting::Seen), None);
    things::errand_act(&mut world, &owner);
    assert!(world.things.watch.is_some(), "begun");
    (world, you, owner, packet)
}

/// A watch begins only with a take made while the last sample has its
/// carrier in sight: not behind a wall, not out of sight, and not with the
/// player's eyes on somebody else. The one to watch is whoever on a live
/// errand stands nearest the player until a watch begins, and its carrier
/// from then on, and a put in the desk holds it with where the thing went.
/// Over, with nobody else's errand still live, it names nobody, and the last
/// sample is forgotten.
#[test]
fn a_watch_starts_only_in_sight_and_holds_to_the_put() {
    let clerk = ActorId::from_raw("clerk");
    for (whom, sighting) in [
        ("owner", Sighting::Walled),
        ("owner", Sighting::Away),
        ("clerk", Sighting::Seen),
    ] {
        let (mut world, _, owner, packet) = watch_world();
        things::sighted(&mut world, &ActorId::from_raw(whom), sighting);
        things::errand_act(&mut world, &owner);
        assert!(
            world.characters[&owner].holds().contains(&packet),
            "taken all the same"
        );
        assert_eq!(world.things.watch, None, "{whom} {sighting:?}");
    }

    let (mut world, _, owner, packet) = watch_world();
    assert_eq!(
        things::watch_target(&world),
        Some(owner.clone()),
        "a live errand"
    );
    // CLERK, nearer the player, has a live errand of their own until 07:01:30.
    let letter = world
        .place_new(
            "dev_shelf",
            &stock("letter", &[("display", "letter")], 1),
            "test:letter",
        )
        .expect("on the shelf");
    let mut theirs = world.things.errands[0].clone();
    (theirs.actor, theirs.item, theirs.watched) = (clerk.clone(), letter, None);
    theirs.ends = clock().at(1.5).game_days();
    world.things.errands.push(theirs);
    assert_eq!(
        things::watch_target(&world),
        Some(clerk.clone()),
        "the nearest"
    );
    let began = world.current_time.expect("a clock");
    things::sighted(&mut world, &owner, Sighting::Seen);
    things::errand_act(&mut world, &owner);
    assert_eq!(
        world.things.watch,
        Some(Watch {
            actor: owner.clone(),
            item: packet.clone(),
            from: "dev_shelf".into(),
            to: None,
            began,
            end: None,
        })
    );
    assert_eq!(
        things::watch_target(&world),
        Some(owner.clone()),
        "the carrier under watch, whoever stands nearer"
    );
    at_minute(&mut world, 1.0);
    assert_eq!(things::tick(&mut world), Vec::<String>::new());
    assert_eq!(things::sighted(&mut world, &owner, Sighting::Seen), None);

    place(&mut world, &owner, BY_THE_DESK);
    at_minute(&mut world, 2.0);
    things::errand_act(&mut world, &owner);
    let watch = world.things.watch.clone().expect("the watch's record");
    assert_eq!(
        (watch.to.as_deref(), watch.end),
        (Some("dev_desk"), Some(End::Held(clock().at(2.0))))
    );
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_desk")
    );
    let lines = things::tick(&mut world);
    assert_eq!(
        lines.len(),
        1,
        "CLERK's errand lapses, and nothing else: {lines:?}"
    );
    assert!(world.things.errands.is_empty());
    assert_eq!(things::watch_target(&world), None);
    assert_eq!(world.things.sight, None, "nobody to watch, no sample kept");
    world.assert_invariants();
}

/// The host's sample of a carrier arriving at the piece comes a poll after the
/// take they made there, so the first sight of them still at the shelf with
/// the packet just taken begins the watch as a take in sight does, and the put
/// in the desk holds it into the player's own account. Seen only once they
/// have left the shelf, they begin nothing.
#[test]
fn a_carrier_first_seen_at_the_piece_with_the_thing_is_watched_from_there() {
    let (mut world, you, owner, packet) = watch_world();
    things::sighted(&mut world, &owner, Sighting::Walled);
    things::errand_act(&mut world, &owner);
    assert!(world.characters[&owner].holds().contains(&packet), "taken");
    assert_eq!(world.things.watch, None, "the take itself unseen");
    at_minute(&mut world, 0.5);
    assert_eq!(things::sighted(&mut world, &owner, Sighting::Seen), None);
    let began = world.current_time.expect("a clock");
    assert_eq!(
        world.things.watch,
        Some(Watch {
            actor: owner.clone(),
            item: packet.clone(),
            from: "dev_shelf".into(),
            to: None,
            began,
            end: None,
        })
    );
    place(&mut world, &owner, BY_THE_DESK);
    at_minute(&mut world, 2.0);
    things::errand_act(&mut world, &owner);
    let watch = world.things.watch.clone().expect("the watch's record");
    assert_eq!(watch.end, Some(End::Held(clock().at(2.0))));
    let carried = FactId::from_raw(CARRIED);
    let accounts = &world.knowledge.player_learned[&carried].accounts;
    assert!(
        accounts.iter().any(|account| account.speaker == you),
        "{accounts:?}"
    );

    let (mut world, _, owner, _) = watch_world();
    things::sighted(&mut world, &owner, Sighting::Away);
    things::errand_act(&mut world, &owner);
    place(&mut world, &owner, BY_THE_DESK);
    assert_eq!(things::sighted(&mut world, &owner, Sighting::Seen), None);
    assert_eq!(world.things.watch, None, "first seen away from the shelf");
}

/// A sample with the carrier behind a wall breaks the watch off at once, in
/// what the player saw, and so does one with them out of sight or with the
/// player's eyes on somebody else; nothing seen afterwards mends it, and the
/// put gives nothing. The thing let out of the carrier's hands, or their
/// errand over with it still in them, breaks it off at the next tick.
#[test]
fn a_wall_a_glance_away_or_a_handoff_breaks_a_watch_at_once() {
    let unverified = "the packet sealed with a red cross was out of sight through that interval, \
                      so its identity is unverified";

    let (mut world, _, owner, _) = watching();
    let why = format!("OWNER passed behind a wall; {unverified}");
    assert_eq!(
        things::sighted(&mut world, &owner, Sighting::Walled),
        Some(format!(
            "[things] the watch on owner was broken off at 07:00 on day 3: {why}"
        ))
    );
    assert_eq!(broken_off(&world), Some(why.clone()));
    assert_eq!(things::sighted(&mut world, &owner, Sighting::Seen), None);
    place(&mut world, &owner, BY_THE_DESK);
    things::errand_act(&mut world, &owner);
    assert_eq!(broken_off(&world), Some(why), "the put holds nothing");
    assert_eq!(world.knowledge.key_of(&FactId::from_raw(CARRIED)), None);

    for (whom, sighting) in [("owner", Sighting::Away), ("clerk", Sighting::Seen)] {
        let (mut world, ..) = watching();
        let line = things::sighted(&mut world, &ActorId::from_raw(whom), sighting);
        assert!(line.is_some(), "{whom} {sighting:?}");
        assert_eq!(
            broken_off(&world),
            Some(format!("you lost sight of OWNER; {unverified}"))
        );
    }

    let (mut world, you, owner, packet) = watching();
    world
        .transfer_item_quantity(&owner, &you, &packet, 1, "test:handed")
        .expect("handed over");
    let why = "OWNER let the packet sealed with a red cross out of their hands; its identity \
               after that is unverified";
    assert_eq!(
        things::tick(&mut world),
        [format!(
            "[things] the watch on owner was broken off at 07:00 on day 3: {why}"
        )]
    );
    assert_eq!(broken_off(&world).as_deref(), Some(why));
    assert_eq!(things::tick(&mut world), Vec::<String>::new(), "once");

    let (mut world, ..) = watching();
    at_minute(&mut world, 200.0);
    let lines = things::tick(&mut world);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with("[things] owner's errand lapsed unfinished"));
    assert_eq!(
        broken_off(&world).as_deref(),
        Some("OWNER never put the packet sealed with a red cross away")
    );
}

/// Held where the errand meant the thing to go, a watch gives the player what
/// they saw as a fact seeded to them alone, and their own account of it on
/// their record, resting on their own eyes: the one source of a matter that
/// lists it, once lodged with its reviewer.
#[test]
fn a_watch_held_gives_the_player_their_own_lodgeable_account() {
    let (mut world, you, owner, _) = watch_world();
    let pack = json!({
        "schema_version": 1,
        "facts": [],
        "inquiries": [{"id": "test_handled", "title": "Where the packet went",
            "reviewer": "clerk", "review_office": "snuffing", "facts": [CARRIED],
            "sources_needed": 1, "finding": "The packet went into the desk."}]
    });
    inquiry::install(&mut world, &pack.to_string()).expect("a matter may list what a watch sees");
    things::sighted(&mut world, &owner, Sighting::Seen);
    things::errand_act(&mut world, &owner);
    place(&mut world, &owner, BY_THE_DESK);
    things::errand_act(&mut world, &owner);

    let carried = FactId::from_raw(CARRIED);
    let fact = world
        .knowledge
        .fact_by_id(&carried)
        .expect("installed at the put");
    assert_eq!(
        (
            fact.seeded.iter().collect::<Vec<_>>(),
            &fact.subject,
            fact.decays
        ),
        (vec![&you], &vec![owner.clone()], false)
    );
    assert!(
        knowledge::holds(&world, &owner, &carried).is_none(),
        "the player's alone"
    );
    let accounts = &world.knowledge.player_learned[&carried].accounts;
    assert_eq!(accounts.len(), 1);
    assert_eq!(
        (
            &accounts[0].speaker,
            accounts[0].origin.as_ref(),
            accounts[0].word.as_str()
        ),
        (
            &you,
            Some(&you),
            "OWNER carried the packet off the shelf and into the desk on day 3"
        )
    );

    assert_eq!(
        inquiry::lodge(&mut world, "test_handled", &[(carried, you.clone())]),
        Ok("CLERK takes 1 account; the review is at the Snuffing".to_string())
    );
    let finding = inquiry::evaluate(&world.inquiries[0], clock().at(1.0));
    assert_eq!((finding.accounts, finding.sources), (1, 1));
    assert!(finding.missing.is_empty(), "the player saw it themselves");
}

/// With no sample of the player's sight there is no watch: the errand runs as
/// it always has and the player is given nothing. A sample taken while
/// nobody is to be watched is forgotten at the next tick, so it begins none
/// later.
#[test]
fn no_samples_no_watch() {
    let (mut world, _, owner, packet) = watch_world();
    things::errand_act(&mut world, &owner);
    place(&mut world, &owner, BY_THE_DESK);
    things::errand_act(&mut world, &owner);
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_desk")
    );
    assert_eq!(world.things.watch, None);
    assert_eq!(world.knowledge.key_of(&FactId::from_raw(CARRIED)), None);
    assert!(world.knowledge.player_learned.is_empty());

    let (mut world, _, owner, packet) = watch_world();
    world.things.errands[0].due = clock().at(30.0).game_days();
    assert_eq!(things::watch_target(&world), None, "not due yet");
    things::sighted(&mut world, &owner, Sighting::Seen);
    things::tick(&mut world);
    assert_eq!(world.things.sight, None);
    at_minute(&mut world, 30.0);
    assert_eq!(things::watch_target(&world), Some(owner.clone()));
    things::errand_act(&mut world, &owner);
    assert!(world.characters[&owner].holds().contains(&packet));
    assert_eq!(world.things.watch, None);
}

/// Warned, the carrier puts the thing in the chest instead: a watch to there
/// is held with where it went, and gives the player nothing, since what the
/// errand says they see is the desk.
#[test]
fn a_warned_put_is_held_with_no_fact() {
    let (mut world, _, owner, packet) = watch_world();
    let warning = json!({"schema_version": 1, "facts": [{"id": "test.warning", "topic": "talk",
        "said": "somebody watches the shelf", "seeded": ["owner"], "decays": false}]});
    inquiry::install(&mut world, &warning.to_string()).expect("the warning installs");
    things::sighted(&mut world, &owner, Sighting::Seen);
    things::errand_act(&mut world, &owner);
    place(&mut world, &owner, BY_THE_CHEST);
    at_minute(&mut world, 1.0);
    things::errand_act(&mut world, &owner);
    assert_eq!(
        world.things.placed.get(&packet).map(String::as_str),
        Some("dev_chest")
    );
    let watch = world.things.watch.clone().expect("the watch's record");
    assert_eq!(
        (watch.to.as_deref(), watch.end),
        (Some("dev_chest"), Some(End::Held(clock().at(1.0))))
    );
    assert_eq!(world.knowledge.key_of(&FactId::from_raw(CARRIED)), None);
    assert!(
        !world
            .knowledge
            .player_learned
            .contains_key(&FactId::from_raw(CARRIED))
    );
}
