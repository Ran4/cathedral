//! Agreements (`M7_orders_enforcement_agreements.md`, acceptance 5, and M10):
//! taken up with its other party in earshot, an agreement puts the payer's
//! sparks by, so nothing else can spend them, or pays them there and then.
//! When its office rings it is decided once: kept, and the sparks paid over,
//! or broken, and the wronged party told, and their word of it goes round the
//! ward where the agreement says what it is. Some wait unoffered until their
//! payer knows something, some are between two of the cast, some withhold
//! matters under inquiry from the player, and some carry the payer's
//! admission and what they own to doing. A favour pays nothing: its payer carries one thing for the
//! player, once.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, LazyLock},
};

use cathedral_sim::{
    ActionErrorCode, ActorId, Character, CharacterSheet, Control, EconomicClass, FactId, ItemId,
    ItemKind, LoreProfile, NavData, Office, PlaceId, PlanningWard, Presence, Significance,
    StockSpec, Vec3, World, WorldClock, WorldTime,
    agreements::{self, AgreementState},
    apply_action,
    custody::Station,
    inquiry::{self, Support},
    knowledge::{self, FactView, Telling},
    rooms::ROOMS_JSON,
    things::{self, Errand},
};
use serde_json::{Value, json};

mod prompt_support;
mod streets;

use streets::streets;

/// The committed nav and its rooms layer, for the dev building's furniture.
static NAV: LazyLock<Arc<NavData>> = LazyLock::new(|| {
    Arc::new(
        streets()
            .with_rooms(ROOMS_JSON)
            .expect("the rooms layer attaches"),
    )
});

/// Before the dev hall's shelf, 0.7 m from where one stands to use it.
const BY_THE_SHELF: Vec3 = Vec3::new(182.85, 4.06, -456.3);
/// A step along the dev hall from there.
const IN_THE_HALL: Vec3 = Vec3::new(181.5, 4.06, -456.3);

// ------------------------------------------------------------------- fixtures

fn actor(id: &str) -> ActorId {
    ActorId::from_raw(id)
}

/// Somebody called `id` in capitals at the origin, where everybody hears
/// everybody, serving the law when `occupation` is a law trade.
fn body(id: &str, control: Control, occupation: Option<&str>) -> Character {
    let lore = occupation.map(|occupation_id| LoreProfile {
        significance: Significance::Minor,
        planning_ward: PlanningWard::Fabric,
        age: 40,
        gender: "f".into(),
        occupation_id: Some(occupation_id.into()),
        occupation_display: None,
        title: None,
        rank: None,
        faction_role: None,
        illegal_activity: None,
        district: "Bell-and-Sluice streets".into(),
        father: None,
        mother: None,
        children: Vec::new(),
        circumstances: Vec::new(),
        conditions: Vec::new(),
        home: None,
        home_point_m: None,
        core_character_description: String::new(),
        extended_character_description: String::new(),
        curiosity: None,
        generated: false,
        generated_routine: None,
    });
    Character::from_sheet(CharacterSheet {
        pockets: Vec::new(),
        frontbutt: None,
        id: actor(id),
        name: id.to_uppercase(),
        control,
        back_story: "test".into(),
        location_description: "test".into(),
        appearance: Default::default(),
        voice_key: None,
        position_m: Vec3::new(0.0, 0.0, 0.0),
        facing_yaw: 0.0,
        holds: Vec::new(),
        goal: "None".into(),
        memories: Vec::new(),
        knows: BTreeSet::new(),
        lore,
        presence: Presence::InCity,
        presence_epoch: 0,
        economic_class: EconomicClass::Resident,
    })
}

/// The shipped clock read at `game_days`, on a day that began at the Watch.
fn time(game_days: f64) -> WorldTime {
    let watch = Office::Watch.start_fraction();
    WorldClock::new(3600.0, Office::Watch, 0, 0.05).at((game_days - watch) * 3600.0)
}

/// The player, a payer with a purse of five sparks, a bencher of the law and
/// a witness of the cart, all at the origin, at Dayspring of day 0.
fn bare_world() -> World {
    let mut world = World::new();
    world.add_character(body("player", Control::Player, None));
    world.add_character(body("payer", Control::Llm, None));
    world.add_character(body("rev", Control::Llm, Some("civic_officer")));
    world.add_character(body("wit", Control::Llm, None));
    world
        .credit_sparks(&actor("payer"), 5, "test:purse")
        .expect("a purse");
    world.current_time = Some(time(0.3));
    world
}

/// A matter of a cart, and three agreements: the payer's debt to the player,
/// due at High Wick; the payer's two sparks for the player's silence about
/// the cart until the Waning; and a spark the payer owes the witness.
fn pack() -> Value {
    json!({
        "schema_version": 1,
        "facts": [{
            "id": "test.cart",
            "topic": "talk",
            "said": "the cart went from the ford",
            "seeded": ["wit"],
            "decays": false,
            "source": "authored"
        }],
        "inquiries": [{
            "id": "test_cart", "title": "The cart", "reviewer": "rev",
            "review_office": "high_wick", "facts": ["test.cart"], "sources_needed": 1,
            "finding": "It was taken."
        }],
        "agreements": [
            {"id": "debt", "payer": "payer", "payee": "player", "sparks": 3,
             "purpose": "a sack carried from the ford",
             "terms": "three sparks at High Wick for a sack carried from the ford",
             "office": "high_wick",
             "if_broken": "promised three sparks for a sack and paid none of them"},
            {"id": "hush", "payer": "payer", "payee": "player", "sparks": 2,
             "purpose": "silence about the cart",
             "terms": "two sparks at the Waning, and nothing about the cart lodged before then",
             "office": "waning", "withhold": ["test_cart"],
             "if_broken": "took two sparks to keep quiet about the cart, and lodged it all the same"},
            {"id": "between", "payer": "payer", "payee": "wit", "sparks": 1,
             "purpose": "a wheel mended",
             "terms": "a spark at High Wick for the wheel",
             "office": "high_wick",
             "if_broken": "never paid for the wheel she had mended"}
        ]
    })
}

fn world() -> World {
    world_with(|_| {})
}

/// [`pack`] with a fourth row, a favour: the witness carries one thing the
/// player holds out to her up to the dev hall's shelf, once, by the end of
/// the Waning.
fn favour_pack() -> Value {
    let mut pack = pack();
    pack["agreements"]
        .as_array_mut()
        .expect("rows")
        .push(json!({
            "id": "favour", "payer": "wit", "payee": "player", "sparks": 0,
            "purpose": "a word put about for the cart",
            "terms": "one thing carried up to the shelf by the end of the Waning, once",
            "office": "waning", "carry": "dev_shelf"
        }));
    pack
}

/// [`bare_world`] in the dev building, the witness before its shelf with a
/// round the city walks when `walks`, and the player a step from her, with
/// [`favour_pack`] installed after `edit`; or the refusal, from a world left
/// as it was.
fn favour_world(walks: bool, edit: impl FnOnce(&mut Value)) -> Result<World, String> {
    let mut world = bare_world();
    world.nav = Some(Arc::clone(&NAV));
    world.door_states = NAV.rooms().initial_states();
    stand(&mut world, "wit", BY_THE_SHELF);
    stand(&mut world, "player", IN_THE_HALL);
    if walks {
        world
            .characters
            .get_mut(&actor("wit"))
            .expect("in the world")
            .state
            .daily_round = vec!["at the hall from the Kindling".into()];
    }
    let before = world.clone();
    let mut pack = favour_pack();
    edit(&mut pack);
    match inquiry::install(&mut world, &pack.to_string()) {
        Ok(()) => Ok(world),
        Err(error) => {
            assert_eq!(world, before, "a refused pack leaves the world alone");
            Err(error)
        }
    }
}

/// One thing of `kind` called `display`, `quantity` of it, put in the
/// player's hands and held out to the witness. Returns its id.
fn hold_out(world: &mut World, kind: &str, display: &str, quantity: u32) -> ItemId {
    let player = actor("player");
    let stock = StockSpec {
        kind: ItemKind::from_raw(kind),
        metadata: BTreeMap::from([("display".to_string(), display.to_string())]),
        quantity,
    };
    let item = world
        .add_stock(&player, &stock, &format!("test:{display}"))
        .expect("in the player's hands");
    let offer = json!({"item_id": item.as_str(), "target": "wit"});
    apply_action(world, &player, "offer_item", &offer).expect("held out within reach");
    item
}

/// [`bare_world`] with [`pack`] installed after `edit`.
fn world_with(edit: impl FnOnce(&mut Value)) -> World {
    let mut world = bare_world();
    let mut pack = pack();
    edit(&mut pack);
    inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");
    world
}

/// The refusal of [`pack`] after `edit`, from a world left as it was.
fn refused(edit: impl FnOnce(&mut Value)) -> String {
    let mut world = bare_world();
    let before = world.clone();
    let mut pack = pack();
    edit(&mut pack);
    let error = inquiry::install(&mut world, &pack.to_string()).expect_err("refused");
    assert_eq!(world, before, "a refused pack leaves the world alone");
    error
}

/// Stand `id` at `at`.
fn stand(world: &mut World, id: &str, at: Vec3) {
    world
        .characters
        .get_mut(&actor(id))
        .expect("in the world")
        .state
        .position_m = at;
}

/// What `id` holds in sparks, and how many of them are free.
fn purse(world: &World, id: &str) -> (u32, u32) {
    (
        world.wallet_sparks(&actor(id)),
        world.spendable_sparks(&actor(id)),
    )
}

// ---------------------------------------------------------------------- tests

/// Taken up, the debt puts three of the payer's five sparks by. Nothing else
/// may spend them: no offer, no purchase or fee, no hand-over and no pocket.
#[test]
fn accepting_reserves_the_sparks_and_nothing_else_can_spend_them() {
    let mut world = world();
    let payer = actor("payer");
    assert_eq!(
        agreements::accept(&mut world, "debt").expect("the payer is in earshot"),
        "A stranger (id payer) agrees; 3 sparks put by until High Wick"
    );
    let debt = &world.agreements[0];
    let stack = debt.reserved[0].0.clone();
    assert_eq!(debt.state, AgreementState::Accepted);
    assert_eq!(debt.due, Some(0.5), "the next High Wick");
    assert_eq!(debt.reserved, [(stack.clone(), 3)]);
    assert_eq!(world.agreed_quantity(&stack), 3);
    assert_eq!(purse(&world, "payer"), (5, 2));
    assert_eq!(
        world.characters[&payer].inbox(),
        [
            "A stranger (id player) agrees with you: three sparks at High Wick for a sack carried \
          from the ford; you have 3 sparks put by for it until High Wick"
        ]
    );
    assert_eq!(
        agreements::accept(&mut world, "debt")
            .expect_err("made")
            .message,
        "that agreement has already been made"
    );

    let offer = json!({"item_id": stack.as_str(), "quantity": 3});
    let error = apply_action(&mut world, &payer, "offer_item", &offer).expect_err("put by");
    assert_eq!(error.code, ActionErrorCode::ItemCommitted);
    assert!(world.debit_sparks(&payer, 3).is_err(), "no purchase or fee");
    assert!(
        world
            .transfer_item_quantity(&payer, &actor("wit"), &stack, 3, "test:give")
            .is_err(),
        "no hand-over"
    );
    world
        .debit_sparks(&payer, 2)
        .expect("the two free ones spend");
    let pocket = json!({"item_id": stack.as_str(), "slot": "mouth"});
    let error = apply_action(&mut world, &payer, "pocket_item", &pocket).expect_err("put by");
    assert_eq!(error.code, ActionErrorCode::ItemCommitted);
    assert_eq!(purse(&world, "payer"), (3, 0));
    world
        .check_invariants()
        .expect("the put-by sparks are counted");
}

/// V36: with four sparks, the debt's three are put by and the hush's two
/// cannot be. The refusal says so and changes nothing.
#[test]
fn two_agreements_cannot_reserve_the_same_sparks() {
    let mut world = world();
    world.debit_sparks(&actor("payer"), 1).expect("one spent");
    agreements::accept(&mut world, "debt").expect("three of four");
    let before = world.clone();
    let error = agreements::accept(&mut world, "hush").expect_err("one left");
    assert_eq!(error.code, ActionErrorCode::InvalidAction);
    assert_eq!(
        error.message,
        "A stranger (id payer) has not got 2 sparks to put by"
    );
    assert_eq!(world, before, "a refusal changes nothing");
    assert_eq!(world.agreements[1].state, AgreementState::Offered);
    assert_eq!(purse(&world, "payer"), (4, 1));
    world.check_invariants().expect("three put by, one free");
}

/// At High Wick the debt is kept: the three sparks change hands, both are
/// told, and no later office pays them again. The hush, never taken up, is
/// never decided.
#[test]
fn a_kept_agreement_pays_exactly_once() {
    let mut world = world();
    let payer = actor("payer");
    agreements::accept(&mut world, "debt").expect("the payer is in earshot");
    assert!(
        agreements::tick(&mut world).is_empty(),
        "High Wick has not rung"
    );

    world.current_time = Some(time(0.51));
    assert_eq!(agreements::tick(&mut world), ["[agreement] debt kept"]);
    let debt = &world.agreements[0];
    assert_eq!(debt.state, AgreementState::Kept);
    assert!(debt.reserved.is_empty());
    assert_eq!(debt.ended.as_deref(), Some("paid at High Wick"));
    assert_eq!(purse(&world, "payer"), (2, 2));
    assert_eq!(purse(&world, "player"), (3, 3));
    assert!(
        world.characters[&payer].inbox().contains(
            &"you pay a stranger (id player) 3 sparks at High Wick, as you agreed, for a sack \
              carried from the ford"
                .to_string()
        )
    );

    for later in [0.51, 0.7, 1.51, 9.0] {
        world.current_time = Some(time(later));
        assert!(agreements::tick(&mut world).is_empty(), "paid once");
    }
    assert_eq!(purse(&world, "player"), (3, 3));
    assert_eq!(purse(&world, "payer"), (2, 2));
    assert_eq!(world.agreements[1].state, AgreementState::Offered);
    assert!(world.notices.is_empty(), "nothing broken");
    world.check_invariants().expect("paid whole");
}

/// The player takes the hush and lodges the cart anyway, which breaches it.
/// At the Waning the hush is broken by the player: the two sparks stay the
/// payer's, free again, and the payer's word goes round in the agreement's
/// own words, about the player by name if the payer knows them and "a
/// stranger" if not, and never by id.
#[test]
fn lodging_the_withheld_matter_breaks_it_and_raises_the_stated_word() {
    for (knows, about) in [(false, "a stranger"), (true, "PLAYER")] {
        let mut world = world();
        let (payer, player) = (actor("payer"), actor("player"));
        if knows {
            world
                .characters
                .get_mut(&payer)
                .expect("in the world")
                .state
                .knows
                .insert(player.clone());
        }
        agreements::accept(&mut world, "hush").expect("the payer is in earshot");
        assert_eq!(purse(&world, "payer"), (5, 3));
        inquiry::ask(&mut world, &actor("wit"), "test_cart").expect("she saw it");
        inquiry::lodge(
            &mut world,
            "test_cart",
            &[(FactId::from_raw("test.cart"), actor("wit"))],
        )
        .expect("the bencher takes it");
        assert_eq!(
            world.agreements[1].breached.as_deref(),
            Some("an account of a withheld matter was lodged")
        );

        world.current_time = Some(time(0.63));
        assert_eq!(
            agreements::tick(&mut world),
            [
                "[agreement] hush broken: an account of a withheld matter was lodged before the \
                 Waning"
            ]
        );
        let hush = &world.agreements[1];
        assert_eq!(hush.state, AgreementState::Broken);
        assert!(hush.reserved.is_empty());
        assert_eq!(
            purse(&world, "payer"),
            (5, 5),
            "nothing paid, nothing put by"
        );
        assert_eq!(purse(&world, "player"), (0, 0));

        let [notice] = world.notices.live() else {
            panic!("one word: {:?}", world.notices.live());
        };
        assert_eq!(notice.about, about);
        assert_eq!(
            notice.deed,
            "took two sparks to keep quiet about the cart, and lodged it all the same"
        );
        assert_eq!(
            (&notice.raised_by, &notice.accused, &notice.wronged),
            (&payer, &Some(player.clone()), &Some(payer.clone()))
        );
        assert!(!notice.line().contains("(id"), "{}", notice.line());
        let word = format!("word in the ward: {}", notice.line());
        for carrier in [&payer, &actor("rev")] {
            assert!(
                world.characters[carrier].inbox().contains(&word),
                "{carrier} carries it"
            );
        }

        world.current_time = Some(time(1.7));
        assert!(agreements::tick(&mut world).is_empty(), "broken once");
        assert_eq!(world.notices.live().len(), 1);
        world.check_invariants().expect("nothing is put by");
    }
}

/// The other side of the hush: an account lodged before the player took it up
/// does not break it, and nothing lodged since is a hush kept. At the Waning
/// the two sparks are paid over once, and nobody's word goes round.
#[test]
fn a_hush_kept_pays_and_what_was_lodged_before_it_does_not_break_it() {
    let mut world = world();
    inquiry::ask(&mut world, &actor("wit"), "test_cart").expect("she saw it");
    inquiry::lodge(
        &mut world,
        "test_cart",
        &[(FactId::from_raw("test.cart"), actor("wit"))],
    )
    .expect("the bencher takes it");
    agreements::accept(&mut world, "hush").expect("the payer is in earshot");
    assert_eq!(
        world.agreements[1].breached, None,
        "breached only from the taking up"
    );

    world.current_time = Some(time(0.63));
    assert_eq!(agreements::tick(&mut world), ["[agreement] hush kept"]);
    assert_eq!(world.agreements[1].state, AgreementState::Kept);
    assert_eq!(purse(&world, "payer"), (3, 3));
    assert_eq!(purse(&world, "player"), (2, 2));
    assert!(world.notices.is_empty(), "nothing broken, nothing said");

    world.current_time = Some(time(1.7));
    assert!(agreements::tick(&mut world).is_empty(), "paid once");
    assert_eq!(purse(&world, "player"), (2, 2));
    world.check_invariants().expect("paid whole");
}

/// An agreement row names two different people of this world, pays
/// something, falls due at an office, waits only on facts there are,
/// withholds only inquiries there are and only from the player, and says
/// what the wronged party will say if it says anything. A payer who admits a
/// fact on agreeing is one of the cast, was not there for it already, and
/// admits a fact a matter turns on.
#[test]
fn an_agreement_row_needs_real_parties() {
    let world = world();
    let ids: Vec<&str> = world.agreements.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["debt", "hush", "between"]);
    assert!(world.agreements.iter().all(|row| {
        row.state == AgreementState::Offered
            && row.due.is_none()
            && row.reserved.is_empty()
            && row.breached.is_none()
    }));
    let between = &world.agreements[2];
    assert_eq!(
        (
            between.payer.as_str(),
            between.payee.as_str(),
            between.office
        ),
        ("payer", "wit", Office::HighWick)
    );
    assert_eq!(world.agreements[1].withhold, ["test_cart"]);

    for (row, field, value, expected) in [
        (
            1,
            "id",
            json!("debt"),
            "agreements[1].id 'debt' is already an agreement",
        ),
        (
            0,
            "payer",
            json!("nobody"),
            "agreements[0].payer 'nobody' is not a person in this world",
        ),
        (
            0,
            "payee",
            json!("nobody"),
            "agreements[0].payee 'nobody' is not a person in this world",
        ),
        (
            0,
            "payee",
            json!("payer"),
            "agreements[0] of 'debt' has 'payer' pay themself",
        ),
        (0, "sparks", json!(0), "agreements[0].sparks of 'debt' is 0"),
        (
            0,
            "office",
            json!("dusk"),
            "agreements[0].office 'dusk' is not an office",
        ),
        (
            0,
            "offered_when",
            json!(["test.cart", "test.nothing"]),
            "agreements[0].offered_when 'test.nothing' is not a fact of this pack or this world",
        ),
        (
            1,
            "withhold",
            json!(["test_cart", "nothing"]),
            "agreements[1].withhold 'nothing' is no inquiry of this pack or this world",
        ),
        (
            2,
            "withhold",
            json!(["test_cart"]),
            "agreements[2].withhold of 'between' needs the player as its payee",
        ),
        (
            2,
            "upfront",
            json!(true),
            "agreements[2].upfront of 'between' needs the player as its payee",
        ),
        (
            0,
            "admits",
            json!("test.nothing"),
            "agreements[0].admits 'test.nothing' of 'debt' is not a fact of this pack or this \
             world",
        ),
        (
            1,
            "if_broken",
            json!(" "),
            "agreements[1].if_broken of 'hush' is empty",
        ),
    ] {
        let error = refused(|pack| pack["agreements"][row][field] = value);
        assert!(error.starts_with(expected), "{row}.{field}: {error}");
    }

    // An admission is the payer's own account, of something a matter turns
    // on, that they were not already there for.
    let error = refused(|pack| {
        pack["agreements"][0]["payer"] = json!("player");
        pack["agreements"][0]["payee"] = json!("payer");
        pack["agreements"][0]["admits"] = json!("test.cart");
    });
    let expected = "agreements[0].admits 'test.cart' of 'debt' needs one of the cast to pay";
    assert!(error.starts_with(expected), "{error}");
    let error = refused(|pack| {
        pack["facts"].as_array_mut().expect("facts").push(json!({
            "id": "test.wheel", "topic": "talk", "said": "the wheel was mended",
            "seeded": ["wit"], "decays": false, "source": "authored"
        }));
        pack["agreements"][0]["admits"] = json!("test.wheel");
    });
    assert!(
        error.starts_with("agreements[0].admits 'test.wheel' of 'debt' is listed by no inquiry"),
        "{error}"
    );
    let error = refused(|pack| {
        pack["agreements"][2]["payer"] = json!("wit");
        pack["agreements"][2]["payee"] = json!("payer");
        pack["agreements"][2]["admits"] = json!("test.cart");
    });
    assert!(
        error.starts_with("agreements[2].admits 'test.cart' of 'between' is seeded to 'wit'"),
        "{error}"
    );

    // One witness and a payer who admits it are the two sources a matter may
    // need; without the admission the matter has one to trace to.
    let error = refused(|pack| pack["inquiries"][0]["sources_needed"] = json!(2));
    assert!(
        error.starts_with("inquiries[0].sources_needed 2 must be between 1 and 1"),
        "{error}"
    );
    let world = world_with(|pack| {
        pack["inquiries"][0]["sources_needed"] = json!(2);
        pack["agreements"][0]["admits"] = json!("test.cart");
    });
    assert_eq!(world.inquiries[0].sources_needed, 2);
    assert_eq!(
        world.agreements[0].admits,
        Some(FactId::from_raw("test.cart"))
    );

    let mut world = world;
    let again = json!({
        "schema_version": 1,
        "facts": [],
        "agreements": [pack()["agreements"][0].clone()]
    });
    let error = inquiry::install(&mut world, &again.to_string()).expect_err("already offered");
    assert!(
        error.starts_with("agreements[0].id 'debt' is already an agreement"),
        "{error}"
    );
}

/// An agreement that waits on a fact is not on offer until its payer holds
/// it: taking it up is refused as if there were no such agreement. The poll
/// that finds them holding it offers it, once, and it is taken up as any
/// other.
#[test]
fn an_agreement_waits_unoffered_until_its_payer_knows() {
    let mut world = world_with(|pack| {
        pack["agreements"][0]["offered_when"] = json!(["test.cart"]);
    });
    let payer = actor("payer");
    assert_eq!(world.agreements[0].state, AgreementState::Unoffered);
    assert_eq!(
        world.agreements[0].offered_when,
        [FactId::from_raw("test.cart")]
    );
    let before = world.clone();
    let error = agreements::accept(&mut world, "debt").expect_err("not offered");
    assert_eq!(
        (error.code, error.message.as_str()),
        (ActionErrorCode::InvalidAction, "there is no such agreement")
    );
    assert!(
        agreements::tick(&mut world).is_empty(),
        "the payer knows nothing yet"
    );
    assert_eq!(
        world, before,
        "neither the refusal nor the poll changed anything"
    );

    let key = world
        .knowledge
        .key_of(&FactId::from_raw("test.cart"))
        .expect("the pack's fact");
    let telling = Telling {
        hops: 1,
        from: Some(actor("wit")),
        heat: 1.0,
        view: FactView::default(),
    };
    knowledge::learn(&mut world, &payer, key, telling, None);
    assert_eq!(agreements::tick(&mut world), ["[agreement] debt offered"]);
    assert_eq!(world.agreements[0].state, AgreementState::Offered);
    assert!(agreements::tick(&mut world).is_empty(), "offered once");
    assert_eq!(
        agreements::accept(&mut world, "debt").expect("on offer now"),
        "A stranger (id payer) agrees; 3 sparks put by until High Wick"
    );
}

/// Two of the cast agree between themselves, with the player to bring them
/// to it: the payer must be in earshot, since their sparks are put by, and
/// the payee need not be. Both are told, and at High Wick the payer pays the
/// payee once.
#[test]
fn an_agreement_between_two_of_the_cast_is_taken_up_beside_its_payer() {
    let mut world = world();
    let (payer, wit) = (actor("payer"), actor("wit"));
    stand(&mut world, "wit", Vec3::new(60.0, 0.0, 0.0));
    stand(&mut world, "payer", Vec3::new(-60.0, 0.0, 0.0));
    let before = world.clone();
    let error = agreements::accept(&mut world, "between").expect_err("out of earshot");
    assert_eq!(
        (error.code, error.message.as_str()),
        (
            ActionErrorCode::OutOfRange,
            "A stranger (id payer) is not here to agree with"
        )
    );
    assert_eq!(world, before, "a refusal changes nothing");

    stand(&mut world, "payer", Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(
        agreements::accept(&mut world, "between").expect("the payer is in earshot"),
        "A stranger (id payer) agrees to pay a stranger (id wit) 1 spark at High Wick"
    );
    let between = &world.agreements[2];
    assert_eq!(
        (between.state, between.due),
        (AgreementState::Accepted, Some(0.5))
    );
    assert_eq!(purse(&world, "payer"), (5, 4));
    assert_eq!(
        world.characters[&payer].inbox(),
        [
            "you agree before a stranger (id player) to pay a stranger (id wit) 1 spark at High \
          Wick: a spark at High Wick for the wheel"
        ]
    );
    assert_eq!(
        world.characters[&wit].inbox(),
        ["A stranger (id payer) agrees to pay you 1 spark at High Wick, for a wheel mended"]
    );

    world.current_time = Some(time(0.51));
    assert_eq!(agreements::tick(&mut world), ["[agreement] between kept"]);
    world.current_time = Some(time(1.51));
    assert!(agreements::tick(&mut world).is_empty(), "paid once");
    assert_eq!(purse(&world, "payer"), (4, 4));
    assert_eq!(purse(&world, "wit"), (1, 1));
    assert_eq!(purse(&world, "player"), (0, 0));
    world.check_invariants().expect("paid whole");
}

/// An upfront agreement pays on agreeing, and nothing stays put by. At its
/// office it is kept and pays nothing again.
#[test]
fn an_upfront_agreement_pays_once_on_agreeing() {
    let mut world = world_with(|pack| pack["agreements"][0]["upfront"] = json!(true));
    let payer = actor("payer");
    assert_eq!(
        agreements::accept(&mut world, "debt").expect("the payer is in earshot"),
        "A stranger (id payer) agrees and pays you 3 sparks; it stands until High Wick"
    );
    let debt = &world.agreements[0];
    assert_eq!(
        (debt.state, debt.due),
        (AgreementState::Accepted, Some(0.5))
    );
    assert!(debt.reserved.is_empty(), "paid, so nothing is put by");
    assert_eq!(purse(&world, "payer"), (2, 2));
    assert_eq!(purse(&world, "player"), (3, 3));
    assert_eq!(
        world.characters[&payer].inbox(),
        [
            "A stranger (id player) agrees with you: three sparks at High Wick for a sack carried \
          from the ford; you have paid them 3 sparks for it, and it stands until High Wick"
        ]
    );

    world.current_time = Some(time(0.51));
    assert_eq!(agreements::tick(&mut world), ["[agreement] debt kept"]);
    let debt = &world.agreements[0];
    assert_eq!(debt.state, AgreementState::Kept);
    assert_eq!(
        debt.ended.as_deref(),
        Some("paid when it was made, and kept until High Wick")
    );
    for later in [0.7, 1.51, 9.0] {
        world.current_time = Some(time(later));
        assert!(agreements::tick(&mut world).is_empty(), "decided once");
    }
    assert_eq!(purse(&world, "payer"), (2, 2), "paid once");
    assert_eq!(purse(&world, "player"), (3, 3));
    world.check_invariants().expect("paid whole");
}

/// A matter whose bundle was lodged before the opening awaits a review the
/// next day. A hush withholding it, taken up now, falls due at that review
/// and not at the next ringing of its office, and what was lodged before it
/// was taken up does not breach it. A lodge in between does, and the review
/// and the hush's breaking come on one poll.
#[test]
fn a_withholding_agreement_falls_due_no_sooner_than_its_matters_pending_review() {
    let mut world = bare_world();
    world.add_character(body("kin", Control::Llm, None));
    let mut pack = pack();
    pack["facts"][0]["seeded"] = json!(["wit", "kin"]);
    pack["inquiries"][0]["lodged"] = json!([{"fact": "test.cart", "speaker": "wit"}]);
    pack["inquiries"][0]["review_after"] = json!("waning");
    pack["agreements"][1]["office"] = json!("high_wick");
    inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");
    let review = world.inquiries[0].review_due;
    assert_eq!(review, Some(1.5), "High Wick after the coming Waning");

    assert_eq!(
        agreements::accept(&mut world, "hush").expect("the payer is in earshot"),
        "A stranger (id payer) agrees; 2 sparks put by until High Wick, day 1"
    );
    let hush = &world.agreements[1];
    assert_eq!((hush.due, hush.breached.as_deref()), (review, None));

    inquiry::ask(&mut world, &actor("kin"), "test_cart").expect("kin saw it");
    inquiry::lodge(
        &mut world,
        "test_cart",
        &[(FactId::from_raw("test.cart"), actor("kin"))],
    )
    .expect("the bencher takes it");
    assert_eq!(
        world.inquiries[0].review_due, review,
        "the review keeps its day"
    );

    for early in [0.51, 0.7, 1.49] {
        world.current_time = Some(time(early));
        assert!(
            inquiry::hold_reviews(&mut world).is_empty(),
            "{early}: not yet reviewed"
        );
        assert!(
            agreements::tick(&mut world).is_empty(),
            "{early}: not yet due"
        );
    }
    world.current_time = Some(time(1.51));
    assert_eq!(inquiry::hold_reviews(&mut world).len(), 1, "the review");
    assert_eq!(
        agreements::tick(&mut world),
        [
            "[agreement] hush broken: an account of a withheld matter was lodged before High \
             Wick"
        ]
    );
    assert_eq!(purse(&world, "payer"), (5, 5));
}

/// What breaches a hush is the player lodging an account of a matter it
/// withholds, or telling one to anybody but its payer. A witness giving
/// their account, telling the payer and a refused lodge do not, and nothing
/// breaches an agreement that withholds nothing.
#[test]
fn a_lodge_or_a_telling_of_a_withheld_account_breaches_and_nothing_else_does() {
    let mut world = world();
    let cart = FactId::from_raw("test.cart");
    agreements::accept(&mut world, "hush").expect("the payer is in earshot");
    agreements::accept(&mut world, "debt").expect("the payer is in earshot");
    let breached = |world: &World| {
        let row = |id: &str| world.agreements.iter().find(|row| row.id == id).expect(id);
        (row("hush").breached.clone(), row("debt").breached.clone())
    };

    inquiry::ask(&mut world, &actor("wit"), "test_cart").expect("she saw it");
    assert_eq!(breached(&world), (None, None), "a witness's own account");
    inquiry::tell(&mut world, &actor("payer"), &[(cart.clone(), actor("wit"))])
        .expect("the payer had not heard it");
    assert_eq!(breached(&world), (None, None), "told to the payer");
    let mut refused = world.clone();
    assert!(
        inquiry::lodge(&mut refused, "test_cart", &[(cart.clone(), actor("rev"))]).is_err(),
        "the bencher gave no account"
    );
    assert_eq!(breached(&refused), (None, None), "a refused lodge");

    let mut lodged = world.clone();
    inquiry::lodge(&mut lodged, "test_cart", &[(cart.clone(), actor("wit"))])
        .expect("the bencher takes it");
    assert_eq!(
        breached(&lodged),
        (
            Some("an account of a withheld matter was lodged".to_string()),
            None
        )
    );

    inquiry::tell(&mut world, &actor("rev"), &[(cart, actor("wit"))]).expect("told the bencher");
    assert_eq!(
        breached(&world),
        (
            Some("an account of a withheld matter was told".to_string()),
            None
        )
    );
    world.current_time = Some(time(0.63));
    assert_eq!(
        agreements::tick(&mut world),
        [
            "[agreement] debt kept",
            "[agreement] hush broken: an account of a withheld matter was told before the Waning"
        ]
    );
}

/// An agreement that says nothing of what the wronged party will say raises
/// no word in the ward when it is broken: only they are told.
#[test]
fn a_broken_agreement_with_no_if_broken_raises_no_notice() {
    let mut world = world_with(|pack| {
        pack["agreements"][1]
            .as_object_mut()
            .expect("a row")
            .remove("if_broken");
    });
    let payer = actor("payer");
    assert_eq!(world.agreements[1].if_broken, None);
    agreements::accept(&mut world, "hush").expect("the payer is in earshot");
    inquiry::ask(&mut world, &actor("wit"), "test_cart").expect("she saw it");
    inquiry::lodge(
        &mut world,
        "test_cart",
        &[(FactId::from_raw("test.cart"), actor("wit"))],
    )
    .expect("the bencher takes it");

    world.current_time = Some(time(0.63));
    let ended = "an account of a withheld matter was lodged before the Waning";
    assert_eq!(
        agreements::tick(&mut world),
        [format!("[agreement] hush broken: {ended}")]
    );
    assert!(world.notices.is_empty(), "nobody's word goes round");
    assert!(
        world.characters[&payer].inbox().contains(&format!(
            "A stranger (id player) broke the agreement with you: two sparks at the Waning, and \
             nothing about the cart lodged before then; {ended}"
        )),
        "{:?}",
        world.characters[&payer].inbox()
    );
    assert_eq!(purse(&world, "payer"), (5, 5));
}

/// A payer who admits a fact on agreeing holds it from then on as one who
/// was there, and their account, given to the player there and then, rests
/// on their own eyes: a source. Had the player told it them first, they hold
/// it as the player told it, and their account rests on nobody's: no source.
#[test]
fn an_admission_on_agreeing_rests_on_the_payer_unless_the_player_told_them() {
    let cart = FactId::from_raw("test.cart");
    let payer = actor("payer");
    for told in [false, true] {
        let mut world = world_with(|pack| pack["agreements"][0]["admits"] = json!("test.cart"));
        if told {
            inquiry::ask(&mut world, &actor("wit"), "test_cart").expect("she saw it");
            inquiry::tell(&mut world, &payer, &[(cart.clone(), actor("wit"))])
                .expect("the payer had not heard it");
        }
        let reply = agreements::accept(&mut world, "debt").expect("the payer is in earshot");
        let held = knowledge::holds(&world, &payer, &cart).expect("the payer holds it");
        let account = world.knowledge.player_learned[&cart]
            .accounts
            .iter()
            .find(|account| account.speaker == payer)
            .expect("the payer's account")
            .clone();
        assert_eq!(
            reply,
            format!(
                "A stranger (id payer) agrees; 3 sparks put by until High Wick; A stranger (id \
                 payer) tells you: \"{}\"",
                account.word
            )
        );
        let time = world.current_time.expect("a clock");
        inquiry::lodge(&mut world, "test_cart", &[(cart.clone(), payer.clone())])
            .expect("the bencher takes it");
        let finding = inquiry::evaluate(&world.inquiries[0], time);
        if told {
            assert_eq!((held.hops, held.from.as_ref()), (2, Some(&actor("player"))));
            assert_eq!(account.origin, None);
            assert_eq!(
                finding.sources, 0,
                "the admission rests on the player's telling"
            );
        } else {
            assert_eq!((held.hops, held.from), (0, None));
            assert_eq!(account.origin, Some(payer.clone()));
            assert_eq!(finding.sources, 1, "the payer's own eyes");
            assert!(finding.missing.is_empty());
        }
    }
}

/// A payer who owns to a deed on agreeing holds it from then on in their own
/// words, installed the first time anybody owns to it, and gives the player
/// their account of it beside their admission: with the witness's, the matter
/// that turns on both is found. Had the player told them the admitted fact
/// first, they give that back as told and own to nothing, and the matter is
/// short of a source and of an account of the deed. What is owned to is the
/// cast's account of a fact a matter turns on that nobody holds yet.
#[test]
fn a_payer_owns_to_the_deed_unless_told_the_detail_first() {
    let (cart, took) = (FactId::from_raw("test.cart"), FactId::from_raw("test.took"));
    let payer = actor("payer");
    let owning = |pack: &mut Value| {
        let agreement = &mut pack["agreements"][0];
        agreement["admits"] = json!("test.cart");
        agreement["owns"] = json!({"fact": "test.took",
            "said": "{subject} took the cart from the ford",
            "own": "I took the cart from the ford myself"});
        let matter = &mut pack["inquiries"][0];
        matter["facts"] = json!(["test.cart", "test.took"]);
        matter["sources_needed"] = json!(2);
        matter["every_fact"] = json!(true);
    };
    for told in [false, true] {
        let mut world = world_with(owning);
        assert_eq!(world.knowledge.key_of(&took), None, "nobody holds it yet");
        inquiry::ask(&mut world, &actor("wit"), "test_cart").expect("she saw it");
        if told {
            inquiry::tell(&mut world, &payer, &[(cart.clone(), actor("wit"))])
                .expect("the payer had not heard it");
        }
        let reply = agreements::accept(&mut world, "debt").expect("the payer is in earshot");
        let time = world.current_time.expect("a clock");
        let mut picks = vec![(cart.clone(), actor("wit")), (cart.clone(), payer.clone())];
        if told {
            assert_eq!(world.knowledge.key_of(&took), None, "owned to nothing");
            assert!(!reply.contains("took the cart"), "{reply}");
        } else {
            let held = knowledge::holds(&world, &payer, &took).expect("in their own words");
            assert_eq!((held.hops, held.from), (0, None));
            let fact = world.knowledge.fact_by_id(&took).expect("installed");
            assert_eq!(fact.subject, [payer.clone()]);
            assert!(fact.own.contains_key(&payer) && !fact.decays);
            let account = world.knowledge.player_learned[&took]
                .accounts
                .iter()
                .find(|account| account.speaker == payer)
                .expect("the payer's account of the deed")
                .clone();
            assert_eq!(account.origin, Some(payer.clone()));
            assert!(
                account.word.ends_with(" took the cart from the ford"),
                "{}",
                account.word
            );
            assert!(
                reply.ends_with(&format!("\" and \"{}\"", account.word)),
                "{reply}"
            );
            picks.push((took.clone(), payer.clone()));
        }
        inquiry::lodge(&mut world, "test_cart", &picks).expect("the bencher takes them");
        let finding = inquiry::evaluate(&world.inquiries[0], time);
        let expected = if told {
            (1, vec![Support::IndependentSource, Support::Unaccounted(1)])
        } else {
            (2, Vec::new())
        };
        assert_eq!((finding.sources, finding.missing), expected, "told: {told}");
    }

    let error = refused(|pack| {
        owning(pack);
        pack["inquiries"][0]["facts"] = json!(["test.cart"]);
        pack["inquiries"][0]["sources_needed"] = json!(1);
    });
    assert!(
        error.starts_with("agreements[0].owns 'test.took' of 'debt' is listed by no inquiry"),
        "{error}"
    );
    let error = refused(|pack| {
        owning(pack);
        pack["agreements"][0]["admits"] = Value::Null;
        pack["agreements"][0]["payer"] = json!("player");
        pack["agreements"][0]["payee"] = json!("payer");
    });
    assert!(
        error.starts_with("agreements[0].owns 'test.took' of 'debt' needs one of the cast"),
        "{error}"
    );
    let error = refused(|pack| {
        owning(pack);
        pack["agreements"][0]["owns"]["own"] = json!(" ");
    });
    assert!(error.ends_with("has an empty own line: its payer owns to it in their own words"));
}

/// A favour pays no sparks: its payer carries one thing the player holds out
/// to them to a piece of furniture, once. Its payer is somebody whose round
/// the city walks, and its piece is nobody's or theirs. Called in, the payer
/// must be free to carry it, and the thing one whole thing that does not
/// stack and that nobody keeps; they take it, and the favour is decided once
/// their errand with it is over: kept with the thing in the piece, or broken
/// by them, the thing still in their hands, when the office ends first. It is
/// never called in twice.
#[test]
fn a_favour_carries_one_held_out_thing_once() {
    let refused = |walks: bool, edit: &dyn Fn(&mut Value)| {
        favour_world(walks, |pack| edit(pack)).expect_err("refused")
    };
    let error = refused(false, &|_: &mut Value| {});
    assert_eq!(
        error,
        "agreements[3].payer 'wit' of 'favour' is nobody whose round the city walks: a favour \
         is carried on an errand"
    );
    let favour = |field: &'static str, value: Value| {
        move |pack: &mut Value| pack["agreements"][3][field] = value.clone()
    };
    for (edit, expected) in [
        (
            favour("sparks", json!(1)),
            "agreements[3].sparks of 'favour' is 1",
        ),
        (
            favour("payee", json!("payer")),
            "agreements[3].carry of 'favour' needs the player",
        ),
        (
            favour("upfront", json!(true)),
            "agreements[3].carry of 'favour' makes it a favour",
        ),
        (
            favour("carry", json!("dev_sofa")),
            "agreements[3].carry 'dev_sofa' is not a piece of furniture in this world",
        ),
    ] {
        let error = refused(true, &edit);
        assert!(error.starts_with(expected), "{error}");
    }
    let error = refused(true, &|pack: &mut Value| {
        pack["owners"] = json!([{"furniture": "dev_shelf", "owner": "rev", "leave_hours": 1}]);
    });
    assert!(
        error.starts_with("agreements[3].carry 'dev_shelf' of 'favour' is rev's"),
        "{error}"
    );

    let mut world = favour_world(true, |_| {}).expect("the favour installs");
    let (player, wit) = (actor("player"), actor("wit"));
    let row = &world.agreements[3];
    assert_eq!(
        (
            row.state,
            row.sparks,
            row.carry.as_deref(),
            row.carried.as_ref()
        ),
        (AgreementState::Offered, 0, Some("dev_shelf"), None)
    );
    let call_in = |world: &mut World| agreements::accept(world, "favour");
    let refusal = |world: &mut World| {
        let before = world.clone();
        let error = call_in(world).expect_err("refused");
        assert_eq!(*world, before, "a refusal changes nothing");
        error.message
    };
    assert_eq!(
        refusal(&mut world),
        "hold out to a stranger (id wit) the thing to carry first"
    );
    let apples = hold_out(&mut world, "apple", "apple", 2);
    assert_eq!(
        refusal(&mut world),
        "a favour carries one whole thing that does not stack, not the 2 apples"
    );
    // No favour carries apples, so while the favour stands they are hers to
    // take or turn down as anything held out to her is, and her sheet offers
    // them.
    let offered = |world: &World, item: &ItemId| {
        let sheet = cathedral_sim::render_prompt(world, &wit, None, &prompt_support::prompt_env())
            .expect("her sheet renders");
        sheet.contains(&format!(
            "accept_offered_item {{\"item_id\": \"{}\"}}",
            item.as_str()
        ))
    };
    assert!(offered(&world, &apples));
    for verb in ["accept_offered_item", "decline_offer"] {
        let mut taking = world.clone();
        apply_action(
            &mut taking,
            &wit,
            verb,
            &json!({"item_id": apples.as_str()}),
        )
        .unwrap_or_else(|error| panic!("{verb}: {}", error.message));
        assert!(!taking.offers.contains_key(&apples), "{verb}");
    }
    apply_action(
        &mut world,
        &player,
        "retract_offer",
        &json!({"item_id": apples.as_str()}),
    )
    .expect("taken back");
    let letter = hold_out(&mut world, "letter", "letter to the hall", 1);
    world.things.keepers.insert(letter.clone(), actor("rev"));
    assert_eq!(
        refusal(&mut world),
        "the letter to the hall is not yours to send: it goes back to a stranger (id rev)"
    );
    apply_action(
        &mut world,
        &player,
        "retract_offer",
        &json!({"item_id": letter.as_str()}),
    )
    .expect("taken back");
    // Cheeses held out beside the mallet are still hers to take; the call-in
    // passes them over for the one thing a favour carries, though they are
    // the first thing held out to her in the offers' order.
    let cheeses = hold_out(&mut world, "cheese", "cheese", 3);
    let mallet = hold_out(&mut world, "tool", "mallet", 1);
    assert_eq!(
        world.offers.keys().collect::<Vec<_>>(),
        [&cheeses, &mallet],
        "the cheeses come first"
    );
    // Held out to her while the favour stands, the mallet is not hers to take
    // or turn down by herself, and her sheet does not offer it: she takes it
    // when it is called in.
    for verb in ["accept_offered_item", "decline_offer"] {
        let before = world.clone();
        let error = apply_action(&mut world, &wit, verb, &json!({"item_id": mallet.as_str()}))
            .expect_err("held for the favour");
        assert_eq!(
            error.message,
            "that is held out to you for the favour you owe, and you take it when it is called in",
            "{verb}"
        );
        assert_eq!(world, before, "{verb} changes nothing");
    }
    assert!(!offered(&world, &mallet) && offered(&world, &cheeses));
    let yard = Station {
        place_id: PlaceId::from_raw("pl_yard"),
        name: "the yard".into(),
        point: BY_THE_SHELF,
        stone_house: false,
    };
    let mut held = world.clone();
    held.custody.seed_inmate(wit.clone(), yard);
    assert_eq!(
        refusal(&mut held),
        "A stranger (id wit) is held, and can carry nothing anywhere"
    );

    // Called in: the mallet goes into her hands, to be carried to the shelf
    // by the end of the Waning.
    let now = world.current_time.expect("a clock").game_days();
    let ends = Office::Waning.start_fraction() + Office::Waning.span_days();
    assert_eq!(
        call_in(&mut world).expect("held out within reach"),
        "A stranger (id wit) takes the mallet to carry to the shelf by the end of the Waning"
    );
    assert!(world.characters[&wit].holds().contains(&mallet));
    assert!(!world.characters[&player].holds().contains(&mallet));
    assert_eq!(
        world.offers.keys().collect::<Vec<_>>(),
        [&cheeses],
        "the cheeses still held out"
    );
    apply_action(
        &mut world,
        &player,
        "retract_offer",
        &json!({"item_id": cheeses.as_str()}),
    )
    .expect("taken back");
    assert_eq!(
        world.things.errands,
        [Errand {
            actor: wit.clone(),
            item: mallet.clone(),
            from: "dev_shelf".into(),
            to: "dev_shelf".into(),
            warned: None,
            watched: None,
            due: now,
            ends,
        }]
    );
    let row = &world.agreements[3];
    assert_eq!(
        (row.state, row.carried.as_ref(), row.due),
        (AgreementState::Accepted, Some(&mallet), Some(ends))
    );
    assert!(
        world.characters[&wit].inbox().iter().any(|line| line
            == "A stranger (id player) calls in your favour: one thing carried up to the shelf \
                by the end of the Waning, once; you have the mallet to carry to the shelf by the \
                end of the Waning"),
        "{:?}",
        world.characters[&wit].inbox()
    );
    let lapsing = world.clone();
    assert_eq!(
        refusal(&mut world),
        "that favour has been called in already"
    );
    assert!(agreements::tick(&mut world).is_empty(), "still carrying");

    // Her errand's last move: the mallet on the shelf, and the errand done.
    things::put(&mut world, &wit, &mallet, "dev_shelf").expect("the shelf is nobody's");
    world.things.errands.clear();
    assert_eq!(agreements::tick(&mut world), ["[agreement] favour kept"]);
    let row = &world.agreements[3];
    assert_eq!(
        (row.state, row.ended.as_deref()),
        (AgreementState::Kept, Some("carried to the shelf"))
    );
    assert_eq!(
        world.things.placed.get(&mallet).map(String::as_str),
        Some("dev_shelf")
    );
    for later in [0.7, 1.7] {
        world.current_time = Some(time(later));
        assert!(agreements::tick(&mut world).is_empty(), "decided once");
    }
    assert_eq!(
        refusal(&mut world),
        "that favour has been called in already"
    );

    // The Waning ends with the mallet still in her hands: she keeps it, and
    // the favour is broken by her, once.
    let mut world = lapsing;
    world.current_time = Some(time(ends + 0.001));
    let lapsed = things::tick(&mut world);
    assert!(
        lapsed
            .iter()
            .any(|line| line.starts_with("[things] wit's errand lapsed unfinished")),
        "{lapsed:?}"
    );
    assert_eq!(
        agreements::tick(&mut world),
        ["[agreement] favour broken: the mallet did not reach the shelf"]
    );
    assert_eq!(world.agreements[3].state, AgreementState::Broken);
    assert!(
        world.characters[&wit].holds().contains(&mallet),
        "still hers to hold"
    );
    assert!(!world.things.placed.contains_key(&mallet));
    assert!(agreements::tick(&mut world).is_empty(), "decided once");
    assert_eq!(
        refusal(&mut world),
        "that favour has been called in already"
    );
    world.check_invariants().expect("one mallet, in one place");
}
