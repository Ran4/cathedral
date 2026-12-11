//! Agreements (`M7_orders_enforcement_agreements.md`, acceptance 5): taken up
//! with its other party in earshot, an agreement puts the payer's sparks by,
//! so nothing else can spend them. When its office rings it is decided once:
//! kept, and the sparks paid over, or broken, and the wronged party's word of
//! it goes round the ward.

use std::collections::BTreeSet;

use cathedral_sim::{
    ActionErrorCode, ActorId, Character, CharacterSheet, Control, EconomicClass, FactId,
    LoreProfile, Office, PlanningWard, Presence, Significance, Vec3, World, WorldClock,
    WorldTime, apply_action,
    agreements::{self, AgreementState},
    inquiry,
};
use serde_json::{Value, json};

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
             "office": "waning", "withhold": "test_cart",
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
    let mut world = bare_world();
    inquiry::install(&mut world, &pack().to_string()).expect("the pack installs");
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
        ["A stranger (id player) agrees with you: three sparks at High Wick for a sack carried \
          from the ford; you have 3 sparks put by for it until High Wick"]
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
    world.debit_sparks(&payer, 2).expect("the two free ones spend");
    let pocket = json!({"item_id": stack.as_str(), "slot": "mouth"});
    let error = apply_action(&mut world, &payer, "pocket_item", &pocket).expect_err("put by");
    assert_eq!(error.code, ActionErrorCode::ItemCommitted);
    assert_eq!(purse(&world, "payer"), (3, 0));
    world.check_invariants().expect("the put-by sparks are counted");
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
    assert!(agreements::tick(&mut world).is_empty(), "High Wick has not rung");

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

/// The player takes the hush and lodges the cart anyway. At the Waning the
/// hush is broken by the player: the two sparks stay the payer's, free again,
/// and the payer's word goes round in the agreement's own words, about the
/// player by name if the payer knows them and "a stranger" if not, and never
/// by id.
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

        world.current_time = Some(time(0.63));
        assert_eq!(
            agreements::tick(&mut world),
            ["[agreement] hush broken: the withheld matter was lodged before the Waning"]
        );
        let hush = &world.agreements[1];
        assert_eq!(hush.state, AgreementState::Broken);
        assert!(hush.reserved.is_empty());
        assert_eq!(purse(&world, "payer"), (5, 5), "nothing paid, nothing put by");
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
    assert_eq!(world.agreements[1].lodged, 1, "counted from the taking up");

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
/// something, falls due at an office, withholds only an inquiry there is and
/// only from the player, and says what the wronged party will say. Two of the
/// cast may agree between themselves, and only the player takes one up.
#[test]
fn an_agreement_row_needs_real_parties() {
    let mut world = world();
    let ids: Vec<&str> = world.agreements.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["debt", "hush", "between"]);
    assert!(world.agreements.iter().all(|row| {
        row.state == AgreementState::Offered && row.due.is_none() && row.reserved.is_empty()
    }));
    let between = &world.agreements[2];
    assert_eq!(
        (between.payer.as_str(), between.payee.as_str(), between.office),
        ("payer", "wit", Office::HighWick)
    );
    assert_eq!(
        agreements::accept(&mut world, "between")
            .expect_err("between two of the cast")
            .message,
        "that agreement is not yours to make"
    );

    for (row, field, value, expected) in [
        (1, "id", json!("debt"), "agreements[1].id 'debt' is already an agreement"),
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
        (0, "payee", json!("payer"), "agreements[0] of 'debt' has 'payer' pay themself"),
        (0, "sparks", json!(0), "agreements[0].sparks of 'debt' is 0"),
        (0, "office", json!("dusk"), "agreements[0].office 'dusk' is not an office"),
        (
            1,
            "withhold",
            json!("nothing"),
            "agreements[1].withhold 'nothing' is no inquiry of this pack or this world",
        ),
        (
            2,
            "withhold",
            json!("test_cart"),
            "agreements[2].withhold of 'between' needs the player as its payee",
        ),
        (1, "if_broken", json!(" "), "agreements[1].if_broken of 'hush' is empty"),
    ] {
        let error = refused(|pack| pack["agreements"][row][field] = value);
        assert!(error.starts_with(expected), "{row}.{field}: {error}");
    }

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
