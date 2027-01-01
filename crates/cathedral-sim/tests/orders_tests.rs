//! Orders (`M7_orders_enforcement_agreements.md`): a full finding that names a
//! subject gives an order to its reviewer alone, and the order and a later
//! finding's recall pass from one officer of the law to the next by word of
//! mouth. Having had it is what lets an officer carry the word and seize on it.
//! A summons that hardens at its bell carries a cried order every officer
//! holds. An officer who has an order searches where the law knows to look
//! for its subject, and takes them to the Stone House on finding them.

mod prompt_support;
mod streets;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, LazyLock},
};

use cathedral_sim::{
    ActionError, ActionErrorCode, ActorId, Capabilities, Character, CharacterSheet, Control,
    EconomicClass, Engine, EngineConfig, EngineMessage, FactId, FakeCognition, HEARING_RADIUS_M,
    HUNGER_MAX, IntentTarget, LoreProfile, NavData, NullSight, NullTranscription, NullTts, Office,
    PlaceRegistry, PlanningWard, Presence, Significance, THIRST_MAX, TtsBackendKind, Vec3, WALK_Y,
    World, WorldClock, WorldSeed, WorldTime, apply_action,
    custody::{
        Confinement, STATION_HOLD_SECONDS, STONE_HOUSE_HOLD_SECONDS, nearest_station, stone_house,
    },
    inquiry::{self, Inquiry, Lodged, Wanted},
    knowledge::FactView,
    marks::{MarkAnchor, MarkKind},
    notices::{self, Rung},
    off_plane,
    orders::{self, Lead, Order, OrderState, SEIZING_WORDS},
    rooms::{DoorState, ROOMS_JSON},
    round::Round,
};
use prompt_support::{compact, prompt_env, sheet};
use serde_json::{Value, json};
use streets::streets;

// ------------------------------------------------------------------- fixtures

fn actor(id: &str) -> ActorId {
    ActorId::from_raw(id)
}

/// A lore sheet that says only what somebody does for a living.
fn lore(occupation_id: &str) -> LoreProfile {
    LoreProfile {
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
    }
}

/// Somebody called `id` in capitals standing at `at`, serving the law when
/// `occupation` is one of `notices::LAW_OCCUPATIONS`.
fn body(id: &str, at: Vec3, occupation: Option<&str>) -> Character {
    let lore = occupation.map(lore);
    Character::from_sheet(CharacterSheet {
        pockets: Vec::new(),
        frontbutt: None,
        id: actor(id),
        name: id.to_uppercase(),
        control: Control::Llm,
        back_story: "test".into(),
        location_description: "test".into(),
        appearance: Default::default(),
        voice_key: None,
        position_m: at,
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

/// On the street at `x` metres along it.
fn street(x: f64) -> Vec3 {
    Vec3::new(x, 0.0, 0.0)
}

fn place(world: &mut World, id: &str, at: Vec3) {
    world
        .characters
        .get_mut(&actor(id))
        .expect("in the world")
        .state
        .position_m = at;
}

/// The shipped clock, opening at the Watch of day 0.
fn at(now_seconds: f64) -> WorldTime {
    WorldClock::new(3600.0, Office::Watch, 0, 0.05).at(now_seconds)
}

/// Six nodes ten metres apart, with the Stone House underfoot at the origin
/// and the toll-house ten metres up: `seize` prices the escort's walk and
/// picks a station.
fn street_world() -> World {
    let (w, h) = (60usize, 10usize);
    let bitset = vec![0xFF_u8; (w * h).div_ceil(8)];
    let nav = format!(
        r#"{{
          "schema_version": 1,
          "grid": {{"x0": -5.0, "z0": -5.0, "cell_m": 1.0, "w": {w}, "h": {h},
                    "agent_radius_m": 0.35, "bitset_file": "x.bin",
                    "bitset_bits": {bits}, "bitset_sha256": ""}},
          "nodes": [[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [30.0, 0.0], [40.0, 0.0], [50.0, 0.0]],
          "edges": [[0, 1, 2.0], [1, 2, 2.0], [2, 3, 2.0], [3, 4, 2.0], [4, 5, 2.0]],
          "places": [{{"name": "a", "node": 0, "kind": "place"}}],
          "sites": [],
          "doors": [],
          "reference": {{"forecourt": 0}}
        }}"#,
        bits = w * h
    );
    let nav = Arc::new(NavData::from_parts(&nav, &bitset).expect("the street validates"));
    let places = r#"{
        "schema_version": 1,
        "places": [
            {"id": "pl_toll", "name": "Tallage toll-house", "node": 1, "kind": "major", "ward": "wick"},
            {"id": "pl_ston", "name": "The Stone House", "node": 0, "kind": "landmark", "ward": "reed"}
        ],
        "wards": []
    }"#;
    let mut world = World::new();
    world.places = PlaceRegistry::from_json(places, &nav).expect("the stations load");
    world.nav = Some(nav);
    world.current_time = Some(at(0.0));
    world
}

/// The game days of the world's clock.
fn today(world: &World) -> f64 {
    world.current_time.expect("a clock").game_days()
}

/// An inquiry reviewed by `reviewer` whose finding orders `subject` taken,
/// with one first-hand account lodged and its review due now: holding it
/// gives the full finding.
fn ordering(id: &str, reviewer: &str, subject: &str) -> Inquiry {
    let fact = FactId::from_raw("test.cart");
    Inquiry {
        id: id.into(),
        title: format!("The matter of {id}"),
        reviewer: actor(reviewer),
        review_office: Office::HighWick,
        facts: vec![fact.clone()],
        sources_needed: 1,
        every_fact: false,
        full_finding: "The cart was taken.".into(),
        order: Some(Wanted {
            subject: actor(subject),
            about: "a carter in a red hood".into(),
            deed: "took a cart from the ford".into(),
        }),
        recalls: None,
        search: None,
        word: None,
        lodged: vec![Lodged {
            fact,
            speaker: actor("wit"),
            origin: Some(actor("wit")),
            view: FactView::default(),
        }],
        review_due: Some(0.0),
        finding: None,
    }
}

/// [`ordering`], for a finding that orders nobody and recalls `target`'s order.
fn recalling(id: &str, reviewer: &str, target: &str) -> Inquiry {
    Inquiry {
        order: None,
        recalls: Some(target.into()),
        full_finding: "The cart was never taken.".into(),
        ..ordering(id, reviewer, "nobody")
    }
}

/// The live notice whose order the inquiry `id` gave.
fn order_of<'w>(world: &'w World, id: &str) -> &'w notices::WardNotice {
    world
        .notices
        .live()
        .iter()
        .find(|notice| {
            notice
                .order
                .as_ref()
                .is_some_and(|order| order.inquiry.as_deref() == Some(id))
        })
        .expect("the finding gave its order")
}

fn bit(world: &World, id: &str, who: &str) -> Option<bool> {
    order_of(world, id)
        .order
        .as_ref()?
        .received
        .get(&actor(who))
        .copied()
}

fn told(world: &World, who: &str, words: &str) -> bool {
    world.characters[&actor(who)]
        .inbox()
        .iter()
        .any(|line| line.contains(words))
}

/// A word said in the same turn, then the hand.
fn say_and_seize(world: &mut World, officer: &str, target: &str) -> Result<String, ActionError> {
    apply_action(
        world,
        &actor(officer),
        "say",
        &json!({"text": "Stand still. You are coming with me."}),
    )
    .expect("an officer may always speak");
    apply_action(world, &actor(officer), "seize", &json!({"person": target}))
}

// --------------------------------------------------------------- issue

/// A full finding gives one order, raised as a ward notice against its
/// subject, and only the reviewer has it: another officer of the law carries
/// no word of it and has no warrant from it. A second review gives no second
/// order.
#[test]
fn a_full_finding_issues_one_order_only_its_reviewer_holds() {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("subj", street(10.0), None));
    world.add_character(body("srgnt", street(50.0), Some("bailiff_and_gaoler")));
    world.inquiries.push(ordering("test_cart", "rev", "subj"));

    let lines = inquiry::hold_reviews(&mut world);
    let issued = "[orders] notice 1 ISSUED — on the finding on The matter of test_cart";
    assert!(lines.iter().any(|line| line == issued), "{lines:?}");
    let notice = order_of(&world, "test_cart");
    assert_eq!(
        (notice.accused.as_ref(), &notice.raised_by),
        (Some(&actor("subj")), &actor("rev"))
    );
    let order = notice.order.as_ref().expect("an order");
    assert_eq!(order.received, BTreeMap::from([(actor("rev"), false)]));
    assert_eq!(order.state(), OrderState::Issued);
    assert_eq!(notice.rung(), Rung::Warranted);
    assert!(
        notice
            .line()
            .ends_with("; a finding orders them taken to the Stone House"),
        "{}",
        notice.line()
    );
    assert!(told(
        &world,
        "rev",
        "your finding orders it: a carter in a red hood"
    ));

    assert!(orders::holds(&world, notice, &actor("rev")));
    assert!(!orders::holds(&world, notice, &actor("srgnt")));
    assert!(notices::warrant_against(&world, &actor("subj"), &actor("srgnt")).is_none());
    let env = prompt_env();
    let words = |who: &str| {
        sheet(&world, who, &env)["word_in_the_ward"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(words("rev").len(), 1, "the reviewer carries the order");
    assert!(
        words("srgnt").is_empty(),
        "a sergeant who has not had it does not"
    );
    assert!(!told(&world, "srgnt", "a carter in a red hood"));

    world.inquiries[0].review_due = Some(0.0);
    let again = inquiry::hold_reviews(&mut world);
    assert!(
        again.iter().all(|line| !line.starts_with("[orders]")),
        "{again:?}"
    );
    assert_eq!(world.notices.live().len(), 1, "one order for one inquiry");

    // Face to face, only the law who have it are told the subject is within
    // reach: a sergeant who never had it stands beside them and hears nothing.
    place(&mut world, "srgnt", street(12.0));
    notices::confront(&mut world);
    assert!(told(&world, "rev", "within reach of you right now"));
    assert!(!told(&world, "srgnt", "within reach of you right now"));
    assert!(!told(&world, "srgnt", "a carter in a red hood"));

    // Nor is it a ward's night talk: the Minors' prompt carries the ward's
    // words, and not the order.
    world.notices.raise(
        "a boy in a blue cap".into(),
        "took a spark".into(),
        None,
        None,
        None,
        actor("rev"),
        None,
        None,
        None,
    );
    let ward = cathedral_sim::prompt::render_ward_prompt(&world, PlanningWard::Fabric, &env)
        .expect("the ward prompt renders");
    assert!(
        ward.contains("a boy in a blue cap — took a spark"),
        "{ward}"
    );
    assert!(!ward.contains("a carter in a red hood"), "{ward}");
}

/// A ward already carrying as many warrants as it can hold still takes a
/// finding's order, as one too many: a full finding always gives it, and a
/// second review of the matter still gives no second.
#[test]
fn a_full_ward_still_gets_a_findings_order() {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("subj", street(50.0), None));
    for _ in 0..notices::NOTICES_MAX_LIVE {
        let id = world
            .notices
            .raise(
                "a boy in a blue cap".into(),
                "took a spark".into(),
                None,
                None,
                Some(0.0),
                actor("rev"),
                None,
                None,
                None,
            )
            .expect("room on the ward");
        world
            .notices
            .summon(id, actor("rev"), Office::Watch, Some(0.0));
    }
    world.notices.issue_warrants(today(&world));
    assert!(
        world
            .notices
            .live()
            .iter()
            .all(|notice| notice.rung() == Rung::Warranted),
        "the ward carries as many warrants as it can hold"
    );
    world.inquiries.push(ordering("test_cart", "rev", "subj"));

    let lines = inquiry::hold_reviews(&mut world);
    let issued = format!(
        "[orders] notice {} ISSUED — on the finding on The matter of test_cart",
        notices::NOTICES_MAX_LIVE + 1
    );
    assert!(lines.contains(&issued), "{lines:?}");
    assert_eq!(world.notices.live().len(), notices::NOTICES_MAX_LIVE + 1);
    let notice = order_of(&world, "test_cart");
    assert_eq!(notice.accused.as_ref(), Some(&actor("subj")));
    assert!(orders::holds(&world, notice, &actor("rev")));
    assert!(told(
        &world,
        "rev",
        "your finding orders it: a carter in a red hood"
    ));
    assert!(!told(&world, "rev", "as many warrants"));

    world.inquiries[0].review_due = Some(0.0);
    let again = inquiry::hold_reviews(&mut world);
    assert!(
        again.iter().all(|line| !line.starts_with("[orders]")),
        "{again:?}"
    );
    assert_eq!(world.notices.live().len(), notices::NOTICES_MAX_LIVE + 1);
}

/// D07, the finding corrected before its order goes out: a recall whose
/// review comes first, or in the same poll whatever its place in the pack,
/// stops the order being given at all, and nobody is ever sent.
#[test]
fn a_recall_found_first_or_alongside_gives_no_order() {
    let corrected = |due: Option<f64>| {
        let mut world = street_world();
        world.add_character(body("rev", street(0.0), Some("civic_officer")));
        world.add_character(body("keeper", street(2.0), Some("civic_officer")));
        world.add_character(body("srgnt", street(1.0), Some("bailiff_and_gaoler")));
        world.add_character(body("subj", street(50.0), None));
        world
            .inquiries
            .push(recalling("test_found", "keeper", "test_cart"));
        world.inquiries.push(Inquiry {
            review_due: due,
            ..ordering("test_cart", "rev", "subj")
        });
        world
    };
    let refused = "[orders] the finding on 'test_cart' gives no order: the finding on The matter of \
         test_found recalls it";

    // Both reviewed in the one poll, the recall listed first.
    let mut world = corrected(Some(0.0));
    let lines = inquiry::hold_reviews(&mut world);
    assert!(lines.iter().any(|line| line == refused), "{lines:?}");
    assert!(world.notices.is_empty(), "no order");

    // The recall reviewed a bell before the order's own review.
    let mut world = corrected(None);
    inquiry::hold_reviews(&mut world);
    assert!(world.notices.is_empty());
    world.inquiries[1].review_due = Some(today(&world));
    let lines = inquiry::hold_reviews(&mut world);
    assert!(lines.iter().any(|line| line == refused), "{lines:?}");
    for n in 1..=4_u32 {
        poll_orders(&mut world, f64::from(n));
    }
    assert!(world.notices.is_empty(), "nobody is sent after them");
    assert!(!told(&world, "srgnt", "a carter in a red hood"));
}

// --------------------------------------------------------------- relay

static ROOMS_NAV: LazyLock<Arc<NavData>> = LazyLock::new(|| {
    Arc::new(
        streets()
            .with_rooms(ROOMS_JSON)
            .expect("the rooms layer attaches"),
    )
});

/// The dev building's upper hall, and the inner chamber behind its door.
const HALL_POST: Vec3 = Vec3::new(180.5, 4.06, -456.0);
const HALL_A: Vec3 = Vec3::new(178.5, 4.06, -454.8);
const HALL_B: Vec3 = Vec3::new(183.0, 4.06, -454.8);
const INNER_POST: Vec3 = Vec3::new(180.5, 4.06, -460.0);
const INNER_WEST: Vec3 = Vec3::new(178.0, 4.06, -460.5);
/// Out on the street, thirty metres and more from anybody upstairs, and
/// further still from each other.
const FAR_OFF: Vec3 = Vec3::new(150.0, WALK_Y, -456.0);
const ELSEWHERE: Vec3 = Vec3::new(120.0, WALK_Y, -400.0);

/// The order travels a mouth a poll, never through a shut door and never to
/// its subject, however near they stand. A recall travels the same way: an
/// officer who had the order has it recalled, one who never had it learns
/// only that it is recalled, and a recall is never unheard.
#[test]
fn an_order_and_its_recall_travel_by_earshot_and_never_revert() {
    let mut world = World::new();
    world.nav = Some(Arc::clone(&ROOMS_NAV));
    world.door_states = ROOMS_NAV.rooms().initial_states();
    world
        .door_states
        .insert("dev_door_c".into(), DoorState::Closed);
    world.current_time = Some(at(0.0));
    world.add_character(body("rev", HALL_POST, Some("civic_officer")));
    world.add_character(body("near", HALL_A, Some("bailiff_and_gaoler")));
    // The subject serves the law too, and stands among them.
    world.add_character(body("subj", HALL_B, Some("watchman_and_keeper")));
    world.add_character(body("baker", HALL_POST, Some("baker")));
    world.add_character(body("inner", INNER_POST, Some("militia_and_soldier")));
    world.add_character(body("keeper", FAR_OFF, Some("bailiff_and_gaoler")));
    world.add_character(body("late", ELSEWHERE, Some("watchman_and_keeper")));
    world.inquiries.push(ordering("test_cart", "rev", "subj"));
    inquiry::hold_reviews(&mut world);
    let gd = today(&world);

    let lines = orders::relay(&mut world, gd);
    assert_eq!(lines, ["[orders] notice 1 RECEIVED — by word of mouth"]);
    assert_eq!(bit(&world, "test_cart", "near"), Some(false));
    assert!(told(
        &world,
        "near",
        "an order reaches you: a carter in a red hood is to be found and taken to the Stone House \
         — took a cart from the ford"
    ));
    let order = order_of(&world, "test_cart")
        .order
        .as_ref()
        .expect("an order");
    assert_eq!(order.state(), OrderState::Received);
    assert!(INNER_POST.distance(HALL_POST) < cathedral_sim::HEARING_RADIUS_M);
    assert_eq!(
        bit(&world, "test_cart", "inner"),
        None,
        "a shut door between them"
    );
    assert_eq!(
        bit(&world, "test_cart", "baker"),
        None,
        "the baker is no officer"
    );
    assert_eq!(bit(&world, "test_cart", "keeper"), None, "out of earshot");
    assert_eq!(bit(&world, "test_cart", "subj"), None, "never its subject");
    assert!(
        orders::relay(&mut world, gd).is_empty(),
        "nothing new to say"
    );

    world
        .door_states
        .insert("dev_door_c".into(), DoorState::Open);
    assert!(
        orders::relay(&mut world, gd).is_empty(),
        "received is logged once"
    );
    assert_eq!(
        bit(&world, "test_cart", "inner"),
        Some(false),
        "through the open door"
    );
    assert!(told(&world, "inner", "an order reaches you"));
    world
        .door_states
        .insert("dev_door_c".into(), DoorState::Closed);

    // The keeper's finding recalls it, far from everybody who has it.
    world
        .inquiries
        .push(recalling("test_found", "keeper", "test_cart"));
    let lines = inquiry::hold_reviews(&mut world);
    let recalled =
        "[orders] notice 1 RECEIVED — recalled by the finding on The matter of test_found";
    assert!(lines.iter().any(|line| line == recalled), "{lines:?}");
    assert_eq!(bit(&world, "test_cart", "keeper"), Some(true));
    assert!(
        order_of(&world, "test_cart")
            .order
            .as_ref()
            .unwrap()
            .recalled()
    );
    orders::relay(&mut world, gd);
    assert_eq!(
        bit(&world, "test_cart", "near"),
        Some(false),
        "not yet heard"
    );

    // In the hall the recall reaches the two who are there, not the officer
    // behind the shut door and not the subject.
    place(&mut world, "keeper", HALL_POST);
    orders::relay(&mut world, gd);
    assert_eq!(bit(&world, "test_cart", "near"), Some(true));
    assert_eq!(bit(&world, "test_cart", "rev"), Some(true));
    assert!(told(
        &world,
        "near",
        "word reaches you that the order against a carter in a red hood is recalled"
    ));
    assert_eq!(bit(&world, "test_cart", "inner"), Some(false));
    assert_eq!(bit(&world, "test_cart", "subj"), None);

    // Carried behind the door, the recall reaches the one who still has the
    // order, and somebody who never had it hears only that it is recalled.
    // Neither the order nor anybody's ignorance of the recall takes it back.
    place(&mut world, "keeper", FAR_OFF);
    place(&mut world, "near", INNER_WEST);
    place(&mut world, "late", INNER_WEST);
    orders::relay(&mut world, gd);
    assert_eq!(bit(&world, "test_cart", "inner"), Some(true));
    assert_eq!(
        bit(&world, "test_cart", "near"),
        Some(true),
        "never reverts"
    );
    assert_eq!(bit(&world, "test_cart", "late"), Some(true));
    assert!(told(&world, "late", "is recalled"));
    assert!(!told(&world, "late", "an order reaches you"));
    let notice = order_of(&world, "test_cart");
    for who in ["rev", "near", "inner", "late", "keeper"] {
        assert!(
            !orders::holds(&world, notice, &actor(who)),
            "{who} holds nothing"
        );
        assert!(
            !notices::carries(&world, &actor(who), notice.id),
            "{who} carries nothing"
        );
    }
}

// --------------------------------------------------------------- seize

/// The warrant door asks whether the seizer has the order: with two orders
/// against one man, an officer who never had either is refused, and one who
/// has the second takes him on it, to the Stone House.
#[test]
fn seize_on_a_finding_order_needs_the_order_in_hand() {
    let mut world = street_world();
    world.add_character(body("rev1", street(50.0), Some("civic_officer")));
    world.add_character(body("rev2", street(0.0), Some("civic_officer")));
    world.add_character(body("tamrd", street(1.0), None));
    world.add_character(body("srgnt", street(0.5), Some("bailiff_and_gaoler")));
    world.add_character(body("wrdn", street(25.0), Some("bailiff_and_gaoler")));
    world.add_character(body("keeper", street(45.0), Some("bailiff_and_gaoler")));
    world.inquiries.push(ordering("first", "rev1", "tamrd"));
    world.inquiries.push(ordering("second", "rev2", "tamrd"));
    inquiry::hold_reviews(&mut world);
    let (first, second) = (order_of(&world, "first").id, order_of(&world, "second").id);
    let gd = today(&world);
    orders::relay(&mut world, gd);

    let warrant = |world: &World, seizer: &str| {
        notices::warrant_against(world, &actor("tamrd"), &actor(seizer)).map(|notice| notice.id)
    };
    assert_eq!(warrant(&world, "keeper"), Some(first));
    assert_eq!(warrant(&world, "srgnt"), Some(second));
    assert_eq!(warrant(&world, "wrdn"), None);

    place(&mut world, "wrdn", street(1.5));
    let refused = say_and_seize(&mut world, "wrdn", "tamrd").expect_err("no order in hand");
    assert_eq!(refused.code, ActionErrorCode::NoWarrant);
    assert!(!world.custody.holds(&actor("tamrd")));

    say_and_seize(&mut world, "srgnt", "tamrd").expect("the second order is in his hand");
    let record = world.custody.get(&actor("tamrd")).expect("taken");
    assert_eq!(record.notice_id, Some(second));
    assert!(record.station.stone_house, "an order goes to the gaol");
}

// --------------------------------------------------------------- discharge

/// Once its order is discharged a finding's word asks nothing of anybody:
/// nobody carries it, it stands against nobody, the ward chalks no door for
/// it and it warrants no seizure. Only the one whose finding it is may take it
/// off the ward's tongues, and no gift answers it.
#[test]
fn a_discharged_finding_order_is_answered() {
    let mut world = street_world();
    world
        .places
        .add_home(&actor("tamrd"), "Tam Rud", Vec3::new(10.0, 0.91, 0.0));
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("srgnt", street(0.5), Some("bailiff_and_gaoler")));
    world.add_character(body("tamrd", street(1.0), None));
    world.inquiries.push(ordering("test_cart", "rev", "tamrd"));
    inquiry::hold_reviews(&mut world);
    let gd = today(&world);
    orders::relay(&mut world, gd);
    let id = order_of(&world, "test_cart").id;
    let cross = |world: &World| {
        world
            .marks
            .find(MarkKind::ChalkCross, &MarkAnchor::Household(actor("tamrd")))
            .map(|(id, _)| id)
    };

    // Live, it is on the sergeant's tongue and on the subject's door.
    assert!(notices::carries(&world, &actor("srgnt"), id));
    notices::chalk_the_debtors(&mut world, gd + 3.0);
    let chalked = cross(&world).expect("the ward chalks a live order's subject");
    assert!(notices::restitution_candidates(&world, &actor("tamrd"), &actor("srgnt")).is_empty());
    let refused = apply_action(
        &mut world,
        &actor("srgnt"),
        "settle_notice",
        &json!({"notice_id": id}),
    )
    .expect_err("the sergeant's is not the finding");
    assert!(
        refused.message.contains("only the one whose finding it is"),
        "{refused}"
    );

    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .push(OrderState::Discharged, gd, "the review came".into());
    let notice = world.notices.get(id).expect("the word stays on the ward");
    assert!(notice.answered());
    assert_eq!(notice.rung(), Rung::Word);
    assert!(notices::carrier_ids(&world, id, &actor("nobody")).is_empty());
    assert!(world.notices.against(&actor("tamrd")).is_empty());
    assert!(notices::warrant_against(&world, &actor("tamrd"), &actor("srgnt")).is_none());
    world.marks.remove(chalked);
    notices::chalk_the_debtors(&mut world, gd + 4.0);
    assert!(cross(&world).is_none(), "no door is chalked for it");

    assert!(
        apply_action(
            &mut world,
            &actor("srgnt"),
            "settle_notice",
            &json!({"notice_id": id}),
        )
        .is_err()
    );
    apply_action(
        &mut world,
        &actor("rev"),
        "settle_notice",
        &json!({"notice_id": id}),
    )
    .expect("the finding's own reviewer may end it");
    assert!(world.notices.get(id).is_none());
}

// --------------------------------------------------------------- cried

/// A summons that hardens at its bell carries a cried order: every officer of
/// the law holds it, and nobody else. It is the notice's one order, so the
/// bell never warrants it again, not even once its pursuit is discharged; and
/// discharged, it is no warrant for the verb either. The word itself still
/// stands against its subject, on the HUD and on their door, until it dies
/// down or is answered.
#[test]
fn a_hardened_summons_carries_a_cried_order_and_is_never_rewarranted() {
    let mut world = street_world();
    world
        .places
        .add_home(&actor("tamrd"), "Tam Rud", Vec3::new(10.0, 0.91, 0.0));
    world.add_character(body("srgnt", street(0.0), Some("bailiff_and_gaoler")));
    world.add_character(body("wrdn", street(40.0), Some("revenue_worker")));
    world.add_character(body("tamrd", street(1.0), None));
    world.add_character(body("gossp", street(2.0), Some("baker")));
    apply_action(
        &mut world,
        &actor("srgnt"),
        "raise_notice",
        &json!({
            "about": "a stranger in a grey hood",
            "deed": "took a boy's spark",
            "accused": "tamrd"
        }),
    )
    .expect("the law may put a wrong to the ward");
    let id = world.notices.live()[0].id;
    apply_action(
        &mut world,
        &actor("srgnt"),
        "summon",
        &json!({"notice_id": id}),
    )
    .expect("the law may summon on its own word");
    world.current_time = Some(at(500.0));
    let gd = today(&world);
    assert_eq!(world.notices.issue_warrants(gd), [id]);

    let notice = world.notices.get(id).expect("live");
    let order = notice.order.as_ref().expect("a cried order");
    assert_eq!(order.inquiry, None);
    assert!(order.received.is_empty());
    let states: Vec<OrderState> = order.log.iter().map(|(state, ..)| *state).collect();
    assert_eq!(states, [OrderState::Issued, OrderState::Received]);
    assert_eq!(order.log[1].2, "cried at the bell");
    assert!(
        notice
            .line()
            .ends_with("; a warrant stands, and any who serve the law may take them")
    );
    for (who, holds) in [
        ("srgnt", true),
        ("wrdn", true),
        ("gossp", false),
        ("tamrd", false),
    ] {
        assert_eq!(orders::holds(&world, notice, &actor(who)), holds, "{who}");
    }
    assert!(
        world.notices.issue_warrants(gd + 1.0).is_empty(),
        "warranted once"
    );

    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .push(OrderState::Discharged, gd, "let go".into());
    assert!(
        world.notices.issue_warrants(gd + 2.0).is_empty(),
        "and never again"
    );
    // Discharged, the warrant is over: not even the verb takes them on it.
    let notice = world.notices.get(id).expect("live");
    assert!(notice.answered());
    assert_eq!(notice.rung(), Rung::Summoned);
    assert!(
        notice.line().ends_with("; its warrant is discharged"),
        "{}",
        notice.line()
    );
    assert!(notices::warrant_against(&world, &actor("tamrd"), &actor("wrdn")).is_none());
    let against: Vec<(u64, Rung)> = world
        .notices
        .against(&actor("tamrd"))
        .into_iter()
        .map(|notice| (notice.id, notice.rung()))
        .collect();
    assert_eq!(against, [(id, Rung::Summoned)], "still a word against him");
    notices::chalk_the_debtors(&mut world, gd + 3.0);
    assert!(
        world
            .marks
            .find(MarkKind::ChalkCross, &MarkAnchor::Household(actor("tamrd")))
            .is_some(),
        "and still chalked on his door"
    );
    let summoned = apply_action(
        &mut world,
        &actor("srgnt"),
        "summon",
        &json!({"notice_id": id}),
    )
    .expect_err("past summoning");
    assert!(summoned.message.contains("past summoning"), "{summoned}");
}

// --------------------------------------------------------------- install

fn install_world() -> World {
    let mut world = World::new();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("keeper", street(0.0), Some("bailiff_and_gaoler")));
    world.add_character(body("baker", street(0.0), Some("baker")));
    world.add_character(body("subj", street(0.0), None));
    world.add_character(body("wit", street(0.0), None));
    world
}

fn fact(id: &str) -> Value {
    json!({
        "id": id,
        "topic": "talk",
        "said": "the cart went from the ford",
        "seeded": ["wit"],
        "decays": false,
        "source": "authored"
    })
}

fn order_pack() -> Value {
    json!({
        "schema_version": 1,
        "facts": [fact("test.cart"), fact("test.found")],
        "inquiries": [
            {"id": "test_cart", "title": "The cart", "reviewer": "rev",
             "review_office": "high_wick", "facts": ["test.cart"], "sources_needed": 1,
             "finding": "It was taken.",
             "order": {"subject": "subj", "about": "a carter", "deed": "took a cart"}},
            {"id": "test_found", "title": "The cart found", "reviewer": "keeper",
             "review_office": "waning", "facts": ["test.found"], "sources_needed": 1,
             "finding": "It was never taken.", "recalls": "test_cart"}
        ]
    })
}

/// The refusal of [`order_pack`] after `edit`, from a world left as it was.
fn refused(edit: impl FnOnce(&mut Value)) -> String {
    let mut world = install_world();
    let before = world.clone();
    let mut pack = order_pack();
    edit(&mut pack);
    let error = inquiry::install(&mut world, &pack.to_string()).expect_err("refused");
    assert_eq!(world, before, "a refused pack leaves the world alone");
    error
}

/// Only the law gives an order or recalls one, an order names somebody of
/// this world other than its reviewer in words it can go about in, and a
/// recall names an inquiry that gives an order.
#[test]
fn an_order_row_needs_a_law_reviewer_and_a_known_subject() {
    let mut world = install_world();
    inquiry::install(&mut world, &order_pack().to_string()).expect("the pack installs");
    assert_eq!(
        world.inquiries[0].order,
        Some(Wanted {
            subject: actor("subj"),
            about: "a carter".into(),
            deed: "took a cart".into(),
        })
    );
    assert_eq!(world.inquiries[1].recalls.as_deref(), Some("test_cart"));

    for (edit, expected) in [
        (
            json!(["/inquiries/0/reviewer", "baker"]),
            "inquiries[0].reviewer 'baker' of 'test_cart' does not serve the law",
        ),
        (
            json!(["/inquiries/1/reviewer", "baker"]),
            "inquiries[1].reviewer 'baker' of 'test_found' does not serve the law",
        ),
        (
            json!(["/inquiries/0/order/subject", "nobody"]),
            "inquiries[0].order.subject 'nobody' is not a person in this world",
        ),
        (
            json!(["/inquiries/0/order/subject", "rev"]),
            "inquiries[0].order.subject 'rev' is the reviewer of 'test_cart'",
        ),
        (
            json!(["/inquiries/0/order/about", " "]),
            "inquiries[0].order of 'test_cart' needs an about and a deed",
        ),
        (
            json!(["/inquiries/0/order/deed", ""]),
            "inquiries[0].order of 'test_cart' needs an about and a deed",
        ),
        (
            json!(["/inquiries/1/recalls", "test_found"]),
            "inquiries[1].recalls of 'test_found' names itself",
        ),
        (
            json!(["/inquiries/1/recalls", "nothing"]),
            "inquiries[1].recalls 'nothing' is no inquiry of this pack or this world that gives \
             an order",
        ),
    ] {
        let (pointer, value) = (edit[0].as_str().unwrap(), edit[1].clone());
        let error = refused(|pack| *pack.pointer_mut(pointer).expect("in the pack") = value);
        assert!(error.starts_with(expected), "{pointer}: {error}");
    }
    let error = refused(|pack| {
        pack["inquiries"][0]
            .as_object_mut()
            .expect("an inquiry")
            .remove("order");
    });
    assert!(
        error.contains("recalls 'test_cart' is no inquiry of this pack or this world"),
        "{error}"
    );

    // A recall may name an order a pack already in the world gave.
    let mut world = install_world();
    let mut first = order_pack();
    first["facts"] = json!([fact("test.cart")]);
    first["inquiries"].as_array_mut().expect("inquiries").pop();
    inquiry::install(&mut world, &first.to_string()).expect("the order's pack installs");
    let second = json!({
        "schema_version": 1,
        "facts": [fact("test.found")],
        "inquiries": [order_pack()["inquiries"][1].clone()]
    });
    inquiry::install(&mut world, &second.to_string()).expect("the recall's pack installs");
    assert_eq!(world.inquiries[1].recalls.as_deref(), Some("test_cart"));
}

// --------------------------------------------------------------- pursuit

/// The demo cast's parts in a pursuit: a bencher who reviews, a gaoler who
/// goes out after an order, and a scholar whose day the round spends at the
/// Lanthorn, the order's subject.
const BENCHER: &str = "k0fb1";
const GAOLER: &str = "sv3n1";
const SCHOLAR: &str = "cb947";

/// The demo cast on the committed nav and its rooms layer at the Dayspring
/// bell of the shipped clock, given their parts, with no cognition to take a
/// turn. What the law knows of the scholar is her day and her home.
fn pursuit_engine() -> Engine {
    let seed = WorldSeed::from_json_str(&prompt_support::demo_seed()).expect("the demo seed loads");
    pursuit_engine_from(seed, Office::Dayspring)
}

/// [`pursuit_engine`] over `seed`, opening at `office`'s bell.
fn pursuit_engine_from(mut seed: WorldSeed, office: Office) -> Engine {
    for sheet in &mut seed.characters {
        let occupation = match sheet.id.as_str() {
            BENCHER => "civic_officer",
            GAOLER => "bailiff_and_gaoler",
            SCHOLAR => "scholar",
            _ => continue,
        };
        sheet.lore = Some(lore(occupation));
    }
    Engine::new(
        EngineConfig {
            clock: WorldClock::new(3600.0, office, 0, 0.0),
            nav: Some(Arc::clone(&ROOMS_NAV)),
            ..EngineConfig::default()
        },
        &seed,
        prompt_support::areas(),
        prompt_support::catalog(),
        prompt_env(),
        Box::new(FakeCognition::default()),
        Box::new(NullTranscription),
        Box::new(NullTts),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (Vec3::new(0.0, WALK_Y, 95.0), 0.0),
        0,
        0.0,
    )
    .expect("the demo seed has a player")
}

/// Stand the scholar where the law will look for her first, feed the two who
/// walk, and lodge with the bencher a matter whose finding orders the scholar
/// taken and is reviewed at the next poll. Its review office, the Kindling,
/// is most of a day off. Returns the places the law knows to look.
fn stage_the_order(engine: &mut Engine) -> Vec<Lead> {
    let time = engine.world().current_time.expect("a clock");
    let leads = engine.round().leads_of(&actor(SCHOLAR), time);
    let first = leads.first().expect("the round knows where her day is").at;
    let world = engine.world_mut();
    for who in [SCHOLAR, GAOLER] {
        let needs = &mut world
            .characters
            .get_mut(&actor(who))
            .expect("in the seed")
            .state
            .needs;
        needs.hunger = HUNGER_MAX;
        needs.thirst = THIRST_MAX;
    }
    let scholar = &mut world
        .characters
        .get_mut(&actor(SCHOLAR))
        .expect("in the seed")
        .state;
    scholar.position_m = first;
    scholar.movement = None;
    world.inquiries.push(Inquiry {
        review_office: Office::Kindling,
        ..ordering("test_cart", BENCHER, SCHOLAR)
    });
    leads
}

/// The order the matter gave.
fn the_order(engine: &Engine) -> Order {
    order_of(engine.world(), "test_cart")
        .order
        .clone()
        .expect("an order")
}

/// Each state the order has been in, in turn.
fn states(order: &Order) -> Vec<OrderState> {
    let mut states: Vec<OrderState> = order.log.iter().map(|(state, ..)| *state).collect();
    states.dedup();
    states
}

/// The last `n` steps of the order's log.
fn last_steps(order: &Order, n: usize) -> Vec<(OrderState, String)> {
    let from = order.log.len().saturating_sub(n);
    order.log[from..]
        .iter()
        .map(|(state, _, note)| (*state, note.clone()))
        .collect()
}

fn step(state: OrderState, note: &str) -> (OrderState, String) {
    (state, note.to_string())
}

/// Poll a quarter second at a time until `done` holds of the engine and the
/// `[orders]` lines of that poll, for at most `limit` seconds.
fn poll_until(
    engine: &mut Engine,
    now: &mut f64,
    limit: f64,
    what: &str,
    mut done: impl FnMut(&Engine, &[String]) -> bool,
) {
    let until = *now + limit;
    let mut said: Vec<String> = Vec::new();
    loop {
        *now += 0.25;
        assert!(
            *now <= until,
            "{what} within {limit} s; the orders said {said:#?}"
        );
        let lines: Vec<String> = engine
            .poll(*now, Vec::new())
            .into_iter()
            .filter_map(|message| match message {
                EngineMessage::Diagnostic(line) if line.starts_with("[orders]") => Some(line),
                _ => None,
            })
            .collect();
        if done(engine, &lines) {
            return;
        }
        said.extend(lines);
    }
}

/// Acceptance 1: a finding against somebody across the city is carried out
/// by the ordinary law. The gaoler who has the order looks for the scholar
/// where her day is known to be, finds her there, says so and takes her to
/// the Stone House. She is kept past the gaol's own six minutes, until the
/// review she is held for, and the order is discharged when it comes.
#[test]
fn a_finding_order_is_searched_seized_escorted_committed_and_discharged_at_the_review() {
    let mut engine = pursuit_engine();
    let scholar = actor(SCHOLAR);
    let leads = stage_the_order(&mut engine);
    let labels: Vec<&str> = leads.iter().map(|lead| lead.label.as_str()).collect();
    assert_eq!(
        labels,
        ["The Lanthorn", "their home"],
        "where her day has her, then home"
    );
    let gaoler_at = engine.world().characters[&actor(GAOLER)].position_m();
    assert!(gaoler_at.distance(leads[0].at) > 3.0 * HEARING_RADIUS_M);

    let mut now = 0.0;
    poll_until(
        &mut engine,
        &mut now,
        600.0,
        "the seizure",
        |engine, lines| {
            let seized = lines.iter().any(|line| line.contains(" SEIZED — "));
            if seized {
                // Nobody is taken in silence: she heard the words before the hand.
                let inbox = engine.world().characters[&actor(SCHOLAR)].inbox();
                let said = inbox.iter().position(|line| line.contains(SEIZING_WORDS));
                let taken = inbox
                    .iter()
                    .position(|line| line.contains("has taken you in charge for The Stone House"));
                assert!(
                    matches!((said, taken), (Some(said), Some(taken)) if said < taken),
                    "{inbox:#?}"
                );
            }
            seized
        },
    );
    poll_until(
        &mut engine,
        &mut now,
        600.0,
        "the commitment",
        |engine, _| engine.world().custody.is_confined(&actor(SCHOLAR)),
    );
    let held_until = the_order(&engine)
        .held_until
        .expect("held until the review");
    let record = engine.world().custody.get(&scholar).expect("committed");
    let committed_at = engine.world().current_time.expect("a clock");
    assert_eq!(record.sentence_office, Some(Office::Kindling));
    assert_eq!(
        record.sentence_due_game_days,
        Some(committed_at.next_ringing(Office::Kindling)),
        "held until the Kindling next rings"
    );
    assert!(held_until > committed_at.next_bell().1, "not the next bell");
    assert_eq!(record.sentence_due_game_days, Some(held_until));

    // The gaol's ceiling passes a finding's hold by.
    now += STONE_HOUSE_HOLD_SECONDS + 1.0;
    engine.poll(now, Vec::new());
    assert!(engine.world().custody.is_confined(&scholar));
    assert_eq!(the_order(&engine).state(), OrderState::Committed);

    // Nobody walks from here, so half a minute a poll to the review.
    while the_order(&engine).state() != OrderState::Discharged {
        assert!(today(engine.world()) < held_until + 0.1, "never discharged");
        now += 30.0;
        engine.poll(now, Vec::new());
    }
    assert!(today(engine.world()) >= held_until);
    assert!(!engine.world().custody.holds(&scholar));
    let order = the_order(&engine);
    assert_eq!(
        states(&order),
        [
            OrderState::Issued,
            OrderState::Received,
            OrderState::Assigned,
            OrderState::Searching,
            OrderState::Encountered,
            OrderState::Seized,
            OrderState::Escorting,
            OrderState::Committed,
            OrderState::Discharged,
        ],
        "{:#?}",
        order.log
    );
    assert_eq!(
        last_steps(&order, 1),
        [step(OrderState::Discharged, "the review came")]
    );
}

/// The pawnshop keeper's assistant, whose own round has her up in the pledge
/// loft over the shop at High Wick.
const TENANT: &str = "p004s";

/// Acceptance 4 of the Tallage district (M8): an order against somebody at
/// work upstairs in the pawnshop. The gaoler goes up to the loft where her
/// day has her, by the court stair and through the comparison room and the
/// service door, takes her there, and leads her down to the street and on to
/// the Stone House.
#[test]
fn an_order_is_served_up_in_the_pawnshop_loft_and_she_is_led_down() {
    let mut seed =
        WorldSeed::from_json_str(&prompt_support::demo_seed()).expect("the demo seed loads");
    let mut tenant = seed
        .character(&actor(SCHOLAR))
        .expect("in the demo seed")
        .clone();
    tenant.id = actor(TENANT);
    tenant.name = TENANT.to_uppercase();
    tenant.holds.clear();
    tenant.pockets.clear();
    tenant.lore = Some(lore("money_dealer"));
    seed.characters.push(tenant);
    let mut engine = pursuit_engine_from(seed, Office::HighWick);

    let time = engine.world().current_time.expect("a clock");
    let leads = engine.round().leads_of(&actor(TENANT), time);
    assert_eq!(leads[0].label, "the pledge loft", "where her day has her");
    let loft = leads[0].at;
    let rooms = ROOMS_NAV.rooms();
    let house = rooms.space_of(loft).expect("the loft is in a room");
    // The bencher and the gaoler out in Gaunt Passage, by the court, so the
    // walk up is over well inside High Wick.
    let gaunt = ROOMS_NAV.place("Gaunt Passage").expect("a place").node;
    let gaunt = ROOMS_NAV.node_point(gaunt);
    let beside = gaunt + Vec3::new(1.0, 0.0, 0.0);
    let world = engine.world_mut();
    for (who, at) in [(TENANT, loft), (GAOLER, gaunt), (BENCHER, beside)] {
        let state = &mut world
            .characters
            .get_mut(&actor(who))
            .expect("in the seed")
            .state;
        state.position_m = at;
        state.movement = None;
        state.needs.hunger = HUNGER_MAX;
        state.needs.thirst = THIRST_MAX;
    }
    world.inquiries.push(Inquiry {
        review_office: Office::Kindling,
        ..ordering("test_cart", BENCHER, TENANT)
    });

    let mut now = 0.0;
    poll_until(&mut engine, &mut now, 300.0, "the seizure", |_, lines| {
        lines.iter().any(|line| line.contains(" SEIZED — "))
    });
    let world = engine.world();
    let (gaoler, tenant) = (
        world.characters[&actor(GAOLER)].position_m(),
        world.characters[&actor(TENANT)].position_m(),
    );
    assert!(
        tenant.distance(loft) <= 0.05,
        "taken where she works, not at {tenant:?}"
    );
    assert!(
        rooms.space_of(gaoler) == Some(house) && gaoler.y > 4.0,
        "the gaoler is up in the loft with her, not at {gaoler:?}"
    );

    poll_until(&mut engine, &mut now, 120.0, "the street", |engine, _| {
        let world = engine.world();
        assert!(
            world.custody.holds(&actor(TENANT)),
            "let go on the way down"
        );
        let p = world.characters[&actor(TENANT)].position_m();
        !off_plane(p) && rooms.space_of(p).is_none()
    });
    poll_until(
        &mut engine,
        &mut now,
        900.0,
        "the commitment",
        |engine, _| engine.world().custody.is_confined(&actor(TENANT)),
    );
    let order = the_order(&engine);
    assert_eq!(
        states(&order),
        [
            OrderState::Issued,
            OrderState::Received,
            OrderState::Assigned,
            OrderState::Searching,
            OrderState::Encountered,
            OrderState::Seized,
            OrderState::Escorting,
            OrderState::Committed,
        ],
        "{:#?}",
        order.log
    );
}

/// D07, the subject absent: the gaoler goes to each place the law knows to
/// look, she is at none of them, and with nowhere left the order waits for
/// the next bell. Nobody is sent after her again before it rings, and the
/// gaoler is as it does.
#[test]
fn every_lead_failing_waits_for_the_next_bell() {
    let mut engine = pursuit_engine();
    let leads = stage_the_order(&mut engine);
    // Beyond the walls, so in none of the places the law knows to look.
    let scholar = &mut engine
        .world_mut()
        .characters
        .get_mut(&actor(SCHOLAR))
        .expect("in the seed")
        .state;
    scholar.presence = Presence::BeyondTheWalls;
    scholar.movement = None;

    // Her day and her home are each some seven hundred metres of street on.
    let mut now = 0.0;
    poll_until(
        &mut engine,
        &mut now,
        1500.0,
        "the search's end",
        |engine, _| the_order(engine).state() == OrderState::Suspended,
    );
    let suspended = the_order(&engine);
    let (bell, due) = engine.world().current_time.expect("a clock").next_bell();
    for lead in &leads {
        let not_at = format!("not at {}", lead.label);
        assert!(
            suspended
                .log
                .iter()
                .any(|(state, _, note)| *state == OrderState::Searching && *note == not_at),
            "{:#?}",
            suspended.log
        );
        let told_so = format!("a carter in a red hood is {not_at}");
        assert!(told(engine.world(), GAOLER, &told_so), "{told_so}");
    }
    assert_eq!(
        last_steps(&suspended, 1),
        [step(
            OrderState::Suspended,
            &format!(
                "not found where the law knows to look; again at {}",
                bell.label()
            )
        )]
    );
    assert_eq!((&suspended.officer, suspended.retry_at), (&None, Some(due)));
    assert!(told(engine.world(), GAOLER, "you are stood down"));

    loop {
        now += 0.4;
        engine.poll(now, Vec::new());
        let order = the_order(&engine);
        if today(engine.world()) < due {
            assert_eq!(
                order.log,
                suspended.log,
                "nobody is sent before {}",
                bell.label()
            );
            continue;
        }
        let time = engine.world().current_time.expect("a clock");
        let first = engine.round().leads_of(&actor(SCHOLAR), time)[0]
            .label
            .clone();
        // Where the gaoler waited can be the first of the places, which is then over at once.
        let since = last_steps(&order, order.log.len() - suspended.log.len());
        assert_eq!(
            since[..2],
            [
                step(OrderState::Assigned, "sent after them"),
                step(OrderState::Searching, &first),
            ]
        );
        assert_eq!(order.officer, Some(actor(GAOLER)));
        break;
    }
}

/// D07, stale information: the first place the law has for the scholar is a
/// square she is nowhere near. The gaoler goes there, finds nobody, and goes
/// on to the next place, where she is.
#[test]
fn a_lead_without_them_is_passed_over_for_the_next() {
    let mut engine = pursuit_engine();
    stage_the_order(&mut engine);
    let mut now = 0.25;
    engine.poll(now, Vec::new());
    assert_eq!(
        last_steps(&the_order(&engine), 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "The Lanthorn"),
        ]
    );
    let gradine = engine
        .world()
        .places
        .named("The Gradine")
        .expect("a square of the city")
        .point;
    let id = order_of(engine.world(), "test_cart").id;
    engine
        .world_mut()
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .leads
        .insert(
            0,
            Lead {
                label: "the Gradine".into(),
                at: gradine,
            },
        );

    poll_until(
        &mut engine,
        &mut now,
        600.0,
        "the encounter",
        |engine, _| the_order(engine).state() == OrderState::Encountered,
    );
    let order = the_order(&engine);
    assert_eq!(
        last_steps(&order, 4)[..3],
        [
            step(OrderState::Searching, "The Lanthorn"),
            step(OrderState::Searching, "not at the Gradine"),
            step(OrderState::Searching, "The Lanthorn"),
        ],
        "{:#?}",
        order.log
    );
    assert!(told(
        engine.world(),
        GAOLER,
        "a carter in a red hood is not at the Gradine"
    ));
}

// --------------------------------------------------------------- D07 on the street

/// The street with the reviewer at its near end, over the gaol, a sergeant
/// beside him to hear the order, and its subject at the far end, out of
/// anybody's earshot. The matter is found, and the law knows to look for
/// the subject at the ford and then at the mill.
fn street_order() -> World {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("srgnt", street(1.0), Some("bailiff_and_gaoler")));
    world.add_character(body("subj", street(50.0), None));
    world.inquiries.push(ordering("test_cart", "rev", "subj"));
    inquiry::hold_reviews(&mut world);
    let id = order_of(&world, "test_cart").id;
    let lead = |label: &str, x: f64| Lead {
        label: label.into(),
        at: street(x),
    };
    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .leads = vec![lead("the ford", 30.0), lead("the mill", 40.0)];
    world
}

/// The order the street's matter gave.
fn street_order_of(world: &World) -> Order {
    order_of(world, "test_cart")
        .order
        .clone()
        .expect("an order")
}

/// One poll of the orders at `now` engine seconds. Nobody has a round, so
/// the law knows no more places to look than the order carries.
fn poll_orders(world: &mut World, now: f64) {
    orders::tick(world, &Round::new(), now);
}

/// `officer` has `prisoner` in charge for the nearest posting, on another
/// matter than the order.
fn escort(world: &mut World, prisoner: &str, officer: &str) {
    let at = world.characters[&actor(prisoner)].position_m();
    let station = nearest_station(&world.places, at).expect("a posting on the street");
    world
        .custody
        .seize(actor(prisoner), actor(officer), None, station, 0.0);
}

/// Bring the subject, in the sergeant's charge, to the gaol, where they are
/// held until `held_until`, as the engine's arrival stamps it.
fn commit_at_the_gaol(world: &mut World, held_until: f64) {
    place(world, "subj", street(0.0));
    place(world, "srgnt", street(0.5));
    world
        .custody
        .commit(&actor("subj"), 1.0)
        .expect("in charge");
    let record = world.custody.get_mut(&actor("subj")).expect("held");
    record.sentence_office = Some(Office::HighWick);
    record.sentence_due_game_days = Some(held_until);
}

/// D07, the journey interrupted: a walk that runs out of time gives up its
/// place for the next, and an escort that comes apart goes back to looking
/// from where it did.
#[test]
fn a_lapsed_walk_and_a_parted_escort_go_back_to_searching() {
    let mut world = street_order();
    poll_orders(&mut world, 0.25);
    assert_eq!(
        last_steps(&street_order_of(&world), 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the ford"),
        ]
    );
    let due = street_order_of(&world).lead_due.expect("due at the ford");
    poll_orders(&mut world, due - 1.0);
    assert_eq!(
        street_order_of(&world).leads[0].label,
        "the ford",
        "still on his way"
    );

    // He never gets there.
    poll_orders(&mut world, due + 1.0);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Searching, "never reached the ford"),
            step(OrderState::Searching, "the mill"),
        ]
    );
    assert_eq!(order.officer, Some(actor("srgnt")));
    assert!(told(&world, "srgnt", "you never reached the ford"));
    assert!(told(
        &world,
        "srgnt",
        "you are sent to look for a carter in a red hood at the mill"
    ));

    // He comes upon the subject on the way and takes them; then the escort
    // comes apart and they are off, out of his earshot.
    place(&mut world, "srgnt", street(49.0));
    poll_orders(&mut world, due + 2.0);
    assert_eq!(street_order_of(&world).state(), OrderState::Escorting);
    world
        .custody
        .release(&actor("subj"))
        .expect("in his charge");
    place(&mut world, "subj", street(22.0));
    poll_orders(&mut world, due + 3.0);
    let (bell, again) = world.current_time.expect("a clock").next_bell();
    assert_eq!(
        last_steps(&street_order_of(&world), 2),
        [
            step(OrderState::Escorting, "to The Stone House"),
            step(
                OrderState::Suspended,
                &format!("the escort came apart; again at {}", bell.label())
            ),
        ]
    );

    // At the bell he goes back to where they parted, and they are long gone.
    let later = (1..)
        .map(|n| at(f64::from(n) * 10.0))
        .find(|time| time.game_days() >= again)
        .expect("the bell rings");
    world.current_time = Some(later);
    poll_orders(&mut world, due + 100.0);
    assert_eq!(
        last_steps(&street_order_of(&world), 4),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "where they parted"),
            step(OrderState::Searching, "not at where they parted"),
            step(
                OrderState::Suspended,
                &format!(
                    "not found where the law knows to look; again at {}",
                    later.next_bell().0.label()
                )
            ),
        ]
    );
}

/// Q7: every warrant is pursued. A summons hardened at its bell into a cried
/// order is gone after as a finding's order is: the bailiff, who holds it as
/// every officer of the law does, is sent to where the law knows to look,
/// takes the accused on coming upon them and brings them to the Stone House.
/// Once the gaol has kept them their time and let them go, the order is
/// discharged as served.
#[test]
fn a_cried_order_is_pursued_taken_and_discharged_when_their_time_is_served() {
    let mut world = street_world();
    world.add_character(body("srgnt", street(0.0), Some("bailiff_and_gaoler")));
    world.add_character(body("tamrd", street(1.0), None));
    apply_action(
        &mut world,
        &actor("srgnt"),
        "raise_notice",
        &json!({
            "about": "a stranger in a grey hood",
            "deed": "took a boy's spark",
            "accused": "tamrd"
        }),
    )
    .expect("the law may put a wrong to the ward");
    let id = world.notices.live()[0].id;
    apply_action(
        &mut world,
        &actor("srgnt"),
        "summon",
        &json!({"notice_id": id}),
    )
    .expect("the law may summon on its own word");
    world.current_time = Some(at(500.0));
    assert_eq!(world.notices.issue_warrants(today(&world)), [id]);
    let cried = |world: &World| {
        world
            .notices
            .get(id)
            .and_then(|notice| notice.order.clone())
            .expect("a cried order")
    };
    assert_eq!(cried(&world).inquiry, None);

    // He is off up the street, and the law knows to look for him at the mill.
    place(&mut world, "tamrd", street(50.0));
    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .leads = vec![Lead {
        label: "the mill".into(),
        at: street(40.0),
    }];
    poll_orders(&mut world, 0.25);
    let order = cried(&world);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the mill"),
        ]
    );
    assert_eq!(order.officer, Some(actor("srgnt")));

    // He comes upon him, and takes him for the gaol.
    place(&mut world, "srgnt", street(49.0));
    poll_orders(&mut world, 0.5);
    let order = cried(&world);
    assert_eq!(order.state(), OrderState::Escorting, "{:#?}", order.log);
    assert!(
        world
            .custody
            .get(&actor("tamrd"))
            .expect("in charge")
            .station
            .stone_house
    );

    // Brought there, and kept until the next bell, as the engine stamps it.
    place(&mut world, "tamrd", street(0.0));
    place(&mut world, "srgnt", street(0.5));
    world
        .custody
        .commit(&actor("tamrd"), 1.0)
        .expect("in charge");
    let (bell, due) = world.current_time.expect("a clock").next_bell();
    let record = world.custody.get_mut(&actor("tamrd")).expect("held");
    record.sentence_office = Some(bell);
    record.sentence_due_game_days = Some(due);
    poll_orders(&mut world, 1.0);
    let order = cried(&world);
    assert_eq!(order.state(), OrderState::Committed);
    assert_eq!(order.held_until, Some(due));

    // The bell comes, and the engine's custody clock lets him go.
    let later = (1..)
        .map(|n| at(500.0 + f64::from(n) * 10.0))
        .find(|time| time.game_days() >= due)
        .expect("the bell rings");
    world.current_time = Some(later);
    world.custody.release(&actor("tamrd")).expect("held");
    poll_orders(&mut world, 1000.0);
    assert_eq!(
        last_steps(&cried(&world), 1),
        [step(OrderState::Discharged, "their time is served")]
    );
}

/// An order carried out is over: once the subject has been held until the
/// review and let go, the officer who took them can stand beside them and
/// take them neither on the order nor by his own hand.
#[test]
fn an_executed_order_never_rearrests() {
    let mut world = street_order();
    poll_orders(&mut world, 0.25);
    place(&mut world, "srgnt", street(49.0));
    poll_orders(&mut world, 0.5);
    assert_eq!(street_order_of(&world).state(), OrderState::Escorting);
    let gd = today(&world);
    commit_at_the_gaol(&mut world, gd + 0.25);
    poll_orders(&mut world, 1.0);
    let order = street_order_of(&world);
    assert_eq!(order.state(), OrderState::Committed);
    assert_eq!(order.held_until, Some(gd + 0.25));

    // The review comes, and the engine's custody clock lets them go.
    world.current_time = Some(at(1000.0));
    assert!(today(&world) >= gd + 0.25);
    world.custody.release(&actor("subj")).expect("held");
    poll_orders(&mut world, 1000.0);
    let done = street_order_of(&world);
    assert_eq!(
        last_steps(&done, 1),
        [step(OrderState::Discharged, "the review came")]
    );

    place(&mut world, "subj", street(1.0));
    for n in 1..=20_u32 {
        poll_orders(&mut world, 1000.0 + f64::from(n));
    }
    assert_eq!(street_order_of(&world).log, done.log, "never pursued again");
    assert!(!world.custody.holds(&actor("subj")));
    let refused = say_and_seize(&mut world, "srgnt", "subj").expect_err("no warrant stands");
    assert_eq!(refused.code, ActionErrorCode::NoWarrant);
}

/// D07, a competing duty: the sergeant sent after the subject takes somebody
/// else in charge. He is called away from the order and it goes to the
/// watchman, who has it too; with both escorting it waits for whichever is
/// free first.
#[test]
fn an_escort_elsewhere_hands_the_order_back() {
    let mut world = street_order();
    world.add_character(body("wtch", street(0.5), Some("watchman_and_keeper")));
    world.add_character(body("thief", street(3.0), None));
    world.add_character(body("drunk", street(3.5), None));
    poll_orders(&mut world, 0.25);
    assert_eq!(
        street_order_of(&world).officer,
        Some(actor("srgnt")),
        "nearer the ford"
    );

    escort(&mut world, "thief", "srgnt");
    poll_orders(&mut world, 0.5);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 3),
        [
            step(OrderState::Suspended, "called away"),
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the ford"),
        ]
    );
    assert_eq!(order.officer, Some(actor("wtch")));
    assert!(told(
        &world,
        "srgnt",
        "you are called away from the order against a carter in a red hood"
    ));

    escort(&mut world, "drunk", "wtch");
    poll_orders(&mut world, 0.75);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Suspended, "called away"),
            step(OrderState::Suspended, "every officer who has it is busy"),
        ]
    );
    assert_eq!(order.officer, None);

    world
        .custody
        .release(&actor("thief"))
        .expect("in his charge");
    poll_orders(&mut world, 1.0);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the ford"),
        ]
    );
    assert_eq!(order.officer, Some(actor("srgnt")));
}

/// D07, no officer available: the one pursuer who has the order is already
/// escorting somebody, and later the city holds as many as it can. Each
/// time the order says why it waits, and goes out again once it can.
#[test]
fn no_free_officer_or_a_full_city_suspends_with_the_reason() {
    let mut world = street_order();
    world.add_character(body("thief", street(3.0), None));
    escort(&mut world, "thief", "srgnt");
    poll_orders(&mut world, 0.25);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Received, "by word of mouth"),
            step(OrderState::Suspended, "every officer who has it is busy"),
        ]
    );
    assert_eq!(order.officer, None);
    world
        .custody
        .release(&actor("thief"))
        .expect("in his charge");
    poll_orders(&mut world, 0.5);
    assert_eq!(
        last_steps(&street_order_of(&world), 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the ford"),
        ]
    );

    for (n, who) in ["p1", "p2", "p3", "p4"].into_iter().enumerate() {
        world.add_character(body(who, street(5.0 + n as f64), None));
        escort(&mut world, who, "rev");
    }
    assert!(!world.custody.has_room());
    poll_orders(&mut world, 0.75);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 1),
        [step(
            OrderState::Suspended,
            "the law holds as many as it can"
        )]
    );
    assert_eq!(order.officer, None);
    assert!(told(
        &world,
        "srgnt",
        "you are stood down from the order against a carter in a red hood: the law holds as \
         many as it can"
    ));

    world.custody.release(&actor("p1")).expect("held");
    poll_orders(&mut world, 1.0);
    assert_eq!(
        last_steps(&street_order_of(&world), 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the ford"),
        ]
    );
}

/// D07, the finding corrected: the recall reaches the sergeant out after the
/// subject, and he is stood down with nobody sent in his place. The watchman,
/// who had the order and has not heard, still goes after the subject when he
/// comes upon them, until the recall reaches him too; then nobody here has
/// the order and it is over.
#[test]
fn a_recall_stands_down_the_near_guard_while_a_distant_one_acts_on_it() {
    let mut world = street_order();
    world.add_character(body("wtch", street(0.5), Some("watchman_and_keeper")));
    poll_orders(&mut world, 0.25);
    assert_eq!(street_order_of(&world).officer, Some(actor("srgnt")));
    assert_eq!(bit(&world, "test_cart", "wtch"), Some(false));
    place(&mut world, "wtch", street(28.0));

    world.add_character(body("keeper", street(2.0), Some("civic_officer")));
    world
        .inquiries
        .push(recalling("test_found", "keeper", "test_cart"));
    inquiry::hold_reviews(&mut world);
    poll_orders(&mut world, 0.5);
    assert_eq!(bit(&world, "test_cart", "srgnt"), Some(true));
    assert_eq!(
        bit(&world, "test_cart", "wtch"),
        Some(false),
        "out of earshot"
    );
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 1),
        [step(
            OrderState::Suspended,
            "stood down: the order is recalled"
        )]
    );
    assert_eq!(order.officer, None);
    assert!(told(
        &world,
        "srgnt",
        "you are stood down: the order against a carter in a red hood is recalled"
    ));
    for n in 1..=4_u32 {
        poll_orders(&mut world, 0.5 + f64::from(n));
    }
    assert_eq!(
        street_order_of(&world).log,
        order.log,
        "nobody is sent in his place"
    );

    place(&mut world, "subj", street(38.0));
    poll_orders(&mut world, 5.0);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 1),
        [step(OrderState::Encountered, "seen near the streets")]
    );
    assert_eq!(order.officer, Some(actor("wtch")));
    assert!(told(
        &world,
        "wtch",
        "you have found a carter in a red hood"
    ));
    assert!(
        world.characters[&actor("wtch")].state.intent.is_some(),
        "he goes after them"
    );

    place(&mut world, "keeper", street(30.0));
    poll_orders(&mut world, 5.25);
    assert_eq!(
        last_steps(&street_order_of(&world), 2),
        [
            step(OrderState::Suspended, "stood down: the order is recalled"),
            step(OrderState::Discharged, "recalled"),
        ]
    );
    assert!(told(
        &world,
        "wtch",
        "you are stood down: the order against a carter in a red hood is recalled"
    ));
    assert!(
        world.characters[&actor("wtch")].state.intent.is_none(),
        "and his chase is called off with him"
    );
    assert!(!world.custody.holds(&actor("subj")));
}

/// D07, the finding corrected after the order is carried out: the sergeant,
/// who never heard the recall, takes the subject on it and they are held in
/// the gaol. Neither he beside the cell nor the recall out of earshot frees
/// them; the recall coming within earshot does, and the order is over.
#[test]
fn a_recall_reaching_a_held_subject_frees_them() {
    let mut world = street_order();
    poll_orders(&mut world, 0.25);
    world.add_character(body("keeper", street(25.0), Some("civic_officer")));
    world
        .inquiries
        .push(recalling("test_found", "keeper", "test_cart"));
    inquiry::hold_reviews(&mut world);
    assert!(street_order_of(&world).recalled());

    place(&mut world, "srgnt", street(49.0));
    poll_orders(&mut world, 0.5);
    assert_eq!(street_order_of(&world).state(), OrderState::Escorting);
    assert_eq!(bit(&world, "test_cart", "srgnt"), Some(false));
    let gd = today(&world);
    commit_at_the_gaol(&mut world, gd + 0.5);
    for n in 1..=4_u32 {
        poll_orders(&mut world, f64::from(n));
    }
    assert_eq!(street_order_of(&world).state(), OrderState::Committed);
    assert!(world.custody.is_confined(&actor("subj")));

    place(&mut world, "keeper", street(10.0));
    poll_orders(&mut world, 5.0);
    assert!(!world.custody.holds(&actor("subj")), "let go");
    assert_eq!(
        last_steps(&street_order_of(&world), 1),
        [step(OrderState::Discharged, "recalled")]
    );
    assert!(told(
        &world,
        "subj",
        "lets you go: the order against you is recalled"
    ));
    assert!(told(
        &world,
        "srgnt",
        "go: the order against them is recalled"
    ));
}

/// D07, already held: somebody else has the subject in charge on another
/// matter. The order waits, its officer stood down; standing beside them, he
/// does not take them from the other officer. When that hold ends, the order
/// takes them.
#[test]
fn a_subject_held_for_another_matter_waits_until_released() {
    let mut world = street_order();
    world.add_character(body("wrdn", street(49.5), Some("civic_officer")));
    poll_orders(&mut world, 0.25);
    assert_eq!(street_order_of(&world).officer, Some(actor("srgnt")));

    escort(&mut world, "subj", "wrdn");
    poll_orders(&mut world, 0.5);
    let held = "already held at Tallage toll-house for another matter";
    let order = street_order_of(&world);
    assert_eq!(last_steps(&order, 1), [step(OrderState::Suspended, held)]);
    assert_eq!(order.officer, None);
    assert!(told(
        &world,
        "srgnt",
        "you are stood down: a carter in a red hood is already held at Tallage toll-house for \
         another matter"
    ));

    place(&mut world, "srgnt", street(49.0));
    for n in 1..=4_u32 {
        poll_orders(&mut world, 0.5 + f64::from(n));
    }
    assert_eq!(street_order_of(&world).log, order.log);
    let record = world.custody.get(&actor("subj")).expect("still held");
    assert_eq!(
        (record.officer.clone(), record.notice_id),
        (Some(actor("wrdn")), None)
    );

    world.custody.release(&actor("subj")).expect("held");
    poll_orders(&mut world, 5.0);
    assert_eq!(
        last_steps(&street_order_of(&world), 3),
        [
            step(OrderState::Encountered, "seen near the streets"),
            step(OrderState::Seized, "taken in charge"),
            step(OrderState::Escorting, "to The Stone House"),
        ]
    );
    let record = world
        .custody
        .get(&actor("subj"))
        .expect("taken on the order");
    assert_eq!(
        (record.officer.clone(), record.notice_id),
        (Some(actor("srgnt")), Some(order_of(&world, "test_cart").id))
    );
}

/// Struggling free is a way out: when the escort comes apart within the
/// officer's reach, he does not take the subject again on the next poll. He
/// is stood down until the next bell, and neither searches nor reports a
/// place they may be standing in; at that bell he may take them.
#[test]
fn one_who_breaks_free_is_not_retaken_before_the_next_bell() {
    let mut world = street_order();
    poll_orders(&mut world, 0.25);
    place(&mut world, "srgnt", street(49.0));
    poll_orders(&mut world, 0.5);
    assert_eq!(street_order_of(&world).state(), OrderState::Escorting);

    // They tear free at his side, and stay there.
    world
        .custody
        .release(&actor("subj"))
        .expect("in his charge");
    for n in 1..=8_u32 {
        poll_orders(&mut world, 0.5 + f64::from(n) * 0.25);
    }
    assert!(
        !world.custody.holds(&actor("subj")),
        "not taken again at once"
    );
    let (bell, due) = world.current_time.expect("a clock").next_bell();
    let order = street_order_of(&world);
    assert_eq!(order.retry_at, Some(due));
    assert_eq!(order.officer, None);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Escorting, "to The Stone House"),
            step(
                OrderState::Suspended,
                &format!("the escort came apart; again at {}", bell.label())
            ),
        ]
    );
    assert_eq!(order.leads[0].label, "where they parted");
    assert!(told(
        &world,
        "srgnt",
        &format!(
            "the order against a carter in a red hood waits for {}; then the search starts \
             again where you parted",
            bell.label()
        )
    ));
    assert!(!told(&world, "srgnt", "is not at"), "she is at his side");

    let later = (1..)
        .map(|n| at(f64::from(n) * 10.0))
        .find(|time| time.game_days() >= due)
        .expect("the bell rings");
    world.current_time = Some(later);
    poll_orders(&mut world, 100.0);
    assert_eq!(
        last_steps(&street_order_of(&world), 2),
        [
            step(OrderState::Seized, "taken in charge"),
            step(OrderState::Escorting, "to The Stone House"),
        ]
    );
}

/// D07's last sighting: the sergeant who comes upon the subject keeps the
/// encounter for as long as he is after them, however often they step in and
/// out of his earshot, and only finding them buys him a turn. When his chase
/// ends without them, he searches from where they were seen.
#[test]
fn a_chase_at_the_edge_of_earshot_is_one_encounter_until_it_ends() {
    let mut world = street_order();
    let (_, nudged) = orders::tick(&mut world, &Round::new(), 0.25);
    assert!(nudged.is_empty(), "being sent is read on his next turn");
    assert!(told(
        &world,
        "srgnt",
        "you are sent to look for a carter in a red hood at the ford"
    ));

    place(&mut world, "srgnt", street(28.0));
    place(&mut world, "subj", street(38.0));
    let (_, nudged) = orders::tick(&mut world, &Round::new(), 0.5);
    assert_eq!(nudged, [actor("srgnt")], "finding them is worth a turn");
    let found = street_order_of(&world);
    assert_eq!(
        last_steps(&found, 1),
        [step(OrderState::Encountered, "seen near the streets")]
    );

    for (n, x) in [49.0, 46.0, 49.5, 47.0, 49.0].into_iter().enumerate() {
        place(&mut world, "subj", street(x));
        poll_orders(&mut world, 1.0 + n as f64 * 0.25);
    }
    let order = street_order_of(&world);
    assert_eq!(
        order.log, found.log,
        "one encounter, however the gap swings"
    );
    assert_eq!(order.leads[0].at, street(47.0), "where he last had them");

    // His walk after them ends at the spot, and they are not there.
    world
        .characters
        .get_mut(&actor("srgnt"))
        .expect("in the world")
        .state
        .intent = None;
    poll_orders(&mut world, 3.0);
    assert_eq!(
        last_steps(&street_order_of(&world), 1),
        [step(OrderState::Searching, "where they were seen")]
    );
    assert!(told(
        &world,
        "srgnt",
        "you have lost sight of a carter in a red hood; you look where they were seen"
    ));
}

/// D07's one chase: while the officer who came upon the subject walks after
/// them out of his earshot, another who has the order and sees them leaves
/// the chase to him, so only one of them walks after them. Once he is taken
/// up with somebody else, the one who sees them takes it over, and his own
/// walk after them is called off.
#[test]
fn one_officer_walks_after_the_subject_at_a_time() {
    let following = |world: &World, who: &str| {
        world.characters[&actor(who)]
            .state
            .intent
            .as_ref()
            .is_some_and(|intent| {
                matches!(
                    &intent.target,
                    IntentTarget::Person { actor_id, .. } if *actor_id == actor("subj")
                )
            })
    };
    let mut world = street_order();
    world.add_character(body("wtch", street(0.5), Some("watchman_and_keeper")));
    world.add_character(body("thief", street(3.0), None));
    poll_orders(&mut world, 0.25);
    assert_eq!(street_order_of(&world).officer, Some(actor("srgnt")));

    place(&mut world, "srgnt", street(28.0));
    place(&mut world, "subj", street(38.0));
    poll_orders(&mut world, 0.5);
    let found = street_order_of(&world);
    assert_eq!(found.state(), OrderState::Encountered);
    assert!(following(&world, "srgnt"));

    // Out of the sergeant's earshot, and in the watchman's.
    place(&mut world, "subj", street(49.0));
    place(&mut world, "wtch", street(35.0));
    poll_orders(&mut world, 0.75);
    let order = street_order_of(&world);
    assert_eq!(order.officer, Some(actor("srgnt")), "still his chase");
    assert_eq!(order.log, found.log);
    assert!(following(&world, "srgnt"));
    assert!(!following(&world, "wtch"), "nobody else walks after them");

    place(&mut world, "thief", street(28.5));
    escort(&mut world, "thief", "srgnt");
    poll_orders(&mut world, 1.0);
    assert_eq!(street_order_of(&world).officer, Some(actor("wtch")));
    assert!(following(&world, "wtch"));
    assert!(
        !following(&world, "srgnt"),
        "the sergeant's chase is called off"
    );
}

/// D07's report: a holder who sees the subject but has somebody else in
/// charge cannot go after them, so he tells the watchman out searching where
/// he saw them, once the watchman is in earshot to be told, and the watchman
/// is sent there. Word of a sighting goes by mouth, like the order: out of
/// earshot it reaches nobody. And it is a sighting, not their live position:
/// the spot stays where it was said as they move on.
#[test]
fn a_busy_holder_who_sees_the_subject_reports_where() {
    let mut world = street_order();
    world.add_character(body("wtch", street(0.5), Some("watchman_and_keeper")));
    world.add_character(body("thief", street(3.0), None));
    escort(&mut world, "thief", "srgnt");
    poll_orders(&mut world, 0.25);
    assert_eq!(street_order_of(&world).officer, Some(actor("wtch")));

    place(&mut world, "srgnt", street(45.0));
    place(&mut world, "thief", street(45.5));
    poll_orders(&mut world, 0.5);
    let order = street_order_of(&world);
    assert_eq!(
        order.leads[0].label, "the ford",
        "44 m off, the watchman hears nothing"
    );
    assert!(!told(&world, "wtch", "reported near"));

    place(&mut world, "wtch", street(28.0));
    poll_orders(&mut world, 0.75);
    let order = street_order_of(&world);
    let reported = "reported near the streets";
    assert_eq!(
        last_steps(&order, 1),
        [step(OrderState::Searching, reported)]
    );
    assert_eq!(
        order.leads[0],
        Lead {
            label: reported.into(),
            at: street(50.0),
        }
    );
    assert_eq!(order.officer, Some(actor("wtch")));
    assert!(told(
        &world,
        "wtch",
        "you are sent to look for a carter in a red hood at reported near the streets"
    ));

    place(&mut world, "subj", street(53.0));
    poll_orders(&mut world, 1.0);
    let moved = street_order_of(&world);
    assert_eq!(
        moved.leads[0].at,
        street(50.0),
        "where he said, not where they are"
    );
    assert_eq!(moved.log, order.log);
}

/// A chase reported on while the officer's sight of the subject comes and
/// goes keeps one sighting and one report at the front of the leads, the
/// latest of each: the places the law knows behind them are not buried under
/// spots he has already passed.
#[test]
fn a_flickering_chase_keeps_one_sighting_and_one_report() {
    let mut world = street_order();
    world.add_character(body("wtch", street(0.5), Some("watchman_and_keeper")));
    world.add_character(body("thief", street(3.0), None));
    escort(&mut world, "thief", "srgnt");
    poll_orders(&mut world, 0.25);
    assert_eq!(street_order_of(&world).officer, Some(actor("wtch")));

    // The sergeant, in the watchman's earshot, can tell him.
    place(&mut world, "srgnt", street(38.0));
    place(&mut world, "thief", street(38.5));
    place(&mut world, "wtch", street(20.0));
    for n in 0..10_u32 {
        // In and out of the watchman's earshot, always in the sergeant's.
        let x = if n % 2 == 0 { 39.0 } else { 41.0 };
        place(&mut world, "subj", street(x));
        poll_orders(&mut world, 0.5 + f64::from(n) * 0.25);
    }
    let order = street_order_of(&world);
    assert_eq!(order.state(), OrderState::Encountered);
    let labels: Vec<&str> = order.leads.iter().map(|lead| lead.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "reported near the streets",
            "where they were seen",
            "the ford",
            "the mill"
        ]
    );
    assert_eq!(order.leads[0].at, street(41.0));
    assert_eq!(order.leads[1].at, street(39.0));
}

/// D07, nowhere known to look: nobody knows the subject's day or home, so
/// the order says so and waits, and the sergeant who has it comes upon them
/// all the same when they pass.
#[test]
fn an_order_with_nowhere_to_look_waits_for_a_sighting() {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("srgnt", street(1.0), Some("bailiff_and_gaoler")));
    world.add_character(body("subj", street(50.0), None));
    world.inquiries.push(ordering("test_cart", "rev", "subj"));
    inquiry::hold_reviews(&mut world);
    poll_orders(&mut world, 0.25);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Received, "by word of mouth"),
            step(OrderState::Suspended, "no known place to look"),
        ]
    );
    assert_eq!(order.officer, None);

    place(&mut world, "subj", street(15.0));
    poll_orders(&mut world, 0.5);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 1),
        [step(OrderState::Encountered, "seen near the streets")]
    );
    assert_eq!(order.officer, Some(actor("srgnt")));
}

/// D07, no officer available, when the only one who has the order leaves the
/// city: it is not left under way with nobody on it, but suspended, called
/// away, until somebody who has it can go.
#[test]
fn an_officer_who_leaves_suspends_an_order_nobody_else_has() {
    let mut world = street_order();
    poll_orders(&mut world, 0.25);
    assert_eq!(street_order_of(&world).officer, Some(actor("srgnt")));
    world
        .characters
        .get_mut(&actor("srgnt"))
        .expect("in the world")
        .state
        .presence = Presence::BeyondTheWalls;
    poll_orders(&mut world, 0.5);
    let order = street_order_of(&world);
    assert_eq!(
        last_steps(&order, 1),
        [step(OrderState::Suspended, "called away")]
    );
    assert_eq!(order.officer, None);
    poll_orders(&mut world, 0.75);
    assert_eq!(street_order_of(&world).log, order.log);
}

/// D07's competing duty at a post: the sergeant keeping somebody committed in
/// the gaol is not sent after the order, though he is nearer the first place
/// to look; the watchman is. Nor does the sergeant leave the cell when the
/// subject walks by in his earshot: he tells the watchman, in his, where he
/// saw them, and the watchman is sent there.
#[test]
fn a_keeper_at_his_post_is_not_sent() {
    let mut world = street_order();
    world.add_character(body("wtch", street(-4.5), Some("watchman_and_keeper")));
    world.add_character(body("inmate", street(0.5), None));
    let gaol = stone_house(&world.places).expect("the street has a gaol");
    world.custody.seed_inmate(actor("inmate"), gaol);
    poll_orders(&mut world, 0.25);
    let order = street_order_of(&world);
    assert_eq!(order.officer, Some(actor("wtch")));
    assert!(!told(&world, "srgnt", "you are sent to look"));

    place(&mut world, "subj", street(20.0));
    poll_orders(&mut world, 0.5);
    let order = street_order_of(&world);
    assert_eq!(order.officer, Some(actor("wtch")));
    let reported = "reported near the streets";
    assert_eq!(
        last_steps(&order, 1),
        [step(OrderState::Searching, reported)]
    );
    assert!(!told(&world, "srgnt", "you have found"));
    assert!(world.characters[&actor("srgnt")].state.intent.is_none());
}

/// A reviewer who goes out after people carries out his own order: nobody
/// else has it, and he is sent where the law knows to look, finds the
/// subject and takes them in his own charge, held on his own finding.
#[test]
fn an_issuer_who_pursues_carries_out_his_own_order() {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("bailiff_and_gaoler")));
    world.add_character(body("subj", street(50.0), None));
    world.inquiries.push(ordering("test_cart", "rev", "subj"));
    inquiry::hold_reviews(&mut world);
    let id = order_of(&world, "test_cart").id;
    let ford = Lead {
        label: "the ford".into(),
        at: street(30.0),
    };
    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .leads = vec![ford];

    poll_orders(&mut world, 0.25);
    let order = street_order_of(&world);
    assert_eq!(order.officer, Some(actor("rev")));
    assert_eq!(
        last_steps(&order, 2),
        [
            step(OrderState::Assigned, "sent after them"),
            step(OrderState::Searching, "the ford"),
        ]
    );
    assert!(told(
        &world,
        "rev",
        "you are sent to look for a carter in a red hood at the ford"
    ));

    place(&mut world, "rev", street(49.0));
    poll_orders(&mut world, 0.5);
    let record = world.custody.get(&actor("subj")).expect("taken");
    assert_eq!(
        (record.officer.as_ref(), record.notice_id),
        (Some(&actor("rev")), Some(id))
    );
    assert_eq!(
        orders::grounds(&world, record),
        Some((actor("rev"), Office::HighWick))
    );
    assert_eq!(street_order_of(&world).state(), OrderState::Escorting);
}

/// Taking a standing finding's word off the ward's tongues is its issuer
/// recalling the order. The word stays, with every step of its record, and a
/// prisoner held on it stays held on the finding, which no keeper may undo,
/// until the recall reaches them; then they are let go and the order is over.
#[test]
fn the_issuer_settling_a_standing_order_recalls_it() {
    let mut world = street_order();
    poll_orders(&mut world, 0.25);
    place(&mut world, "srgnt", street(49.0));
    poll_orders(&mut world, 0.5);
    let gd = today(&world);
    commit_at_the_gaol(&mut world, gd + 0.5);
    poll_orders(&mut world, 1.0);
    assert_eq!(street_order_of(&world).state(), OrderState::Committed);
    let id = order_of(&world, "test_cart").id;

    place(&mut world, "rev", street(30.0));
    apply_action(
        &mut world,
        &actor("rev"),
        "settle_notice",
        &json!({"notice_id": id}),
    )
    .expect("his own finding");
    assert!(
        world.notices.get(id).is_some(),
        "the word and its record stay"
    );
    assert_eq!(bit(&world, "test_cart", "rev"), Some(true));
    assert_eq!(
        last_steps(&street_order_of(&world), 1),
        [step(OrderState::Committed, "recalled by its issuer")]
    );
    poll_orders(&mut world, 2.0);
    let record = world.custody.get(&actor("subj")).expect("still held");
    assert_eq!(
        orders::grounds(&world, record),
        Some((actor("rev"), Office::HighWick))
    );
    let refused = apply_action(
        &mut world,
        &actor("srgnt"),
        "release",
        &json!({"person": "subj"}),
    )
    .expect_err("held on a finding");
    assert!(refused.message.contains("only its issuer"), "{refused}");

    place(&mut world, "rev", street(5.0));
    poll_orders(&mut world, 3.0);
    assert!(!world.custody.holds(&actor("subj")), "let go");
    assert_eq!(
        last_steps(&street_order_of(&world), 1),
        [step(OrderState::Discharged, "recalled")]
    );
}

/// A matter gives its order once. More accounts lodged after its full
/// finding are reviewed, and the finding is found again; but once the order
/// is carried out and its word has died down on the ward, no second order
/// goes out against somebody who has already answered the first.
#[test]
fn a_matter_reviewed_again_gives_no_second_order() {
    let mut world = street_order();
    let id = order_of(&world, "test_cart").id;
    let gd = today(&world);
    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .push(OrderState::Discharged, gd, "the review came".into());
    world
        .notices
        .expire(gd + notices::NOTICE_LIFE_GAME_DAYS + 1.0);
    assert!(world.notices.is_empty(), "the word has died down");

    world.inquiries[0].lodged.push(Lodged {
        fact: FactId::from_raw("test.cart"),
        speaker: actor("wit2"),
        origin: Some(actor("wit2")),
        view: FactView::default(),
    });
    world.inquiries[0].review_due = Some(0.0);
    let again = inquiry::hold_reviews(&mut world);
    assert!(
        again
            .iter()
            .any(|line| line.starts_with("[inquiry] review of 'test_cart'")),
        "{again:?}"
    );
    assert!(
        world.inquiries[0]
            .finding
            .as_ref()
            .is_some_and(|finding| finding.missing.is_empty()),
        "found again"
    );
    assert!(
        again.iter().all(|line| !line.starts_with("[orders]")),
        "{again:?}"
    );
    assert!(world.notices.is_empty(), "no second order");
}

/// A matter whose first review wants another account gives no order then,
/// and gives it at the review that finds it full: the once-only guard reads a
/// full finding, not any finding.
#[test]
fn a_matter_found_short_then_full_gives_its_order_at_the_full_review() {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("subj", street(50.0), None));
    let mut short = ordering("test_cart", "rev", "subj");
    let account = short.lodged.pop().expect("one account");
    world.inquiries.push(short);
    let first = inquiry::hold_reviews(&mut world);
    assert!(
        first.iter().all(|line| !line.starts_with("[orders]")),
        "{first:?}"
    );
    assert!(
        world.inquiries[0]
            .finding
            .as_ref()
            .is_some_and(|finding| !finding.missing.is_empty()),
        "found short"
    );
    assert!(world.notices.is_empty(), "no order on a short finding");

    world.inquiries[0].lodged.push(account);
    world.inquiries[0].review_due = Some(0.0);
    let full = inquiry::hold_reviews(&mut world);
    let issued = "[orders] notice 1 ISSUED — on the finding on The matter of test_cart";
    assert!(full.iter().any(|line| line == issued), "{full:?}");
    assert_eq!(world.notices.live().len(), 1);
    assert_eq!(street_order_of(&world).state(), OrderState::Issued);
}

/// A finding's order stands until it is discharged: twenty days of the
/// ward's talk end an ordinary word, not an order still to be carried out.
/// Discharged, it dies down like any word.
#[test]
fn a_standing_order_outlives_the_wards_talk() {
    let mut world = street_order();
    let id = order_of(&world, "test_cart").id;
    let gd = today(&world);
    world.notices.raise(
        "a boy in a blue cap".into(),
        "took a spark".into(),
        None,
        None,
        Some(gd),
        actor("rev"),
        None,
        None,
        None,
    );
    let gone = gd + notices::NOTICE_LIFE_GAME_DAYS + 1.0;
    world.notices.expire(gone);
    assert_eq!(
        world
            .notices
            .live()
            .iter()
            .map(|notice| notice.id)
            .collect::<Vec<_>>(),
        [id],
        "the word died down, the order did not"
    );

    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the order")
        .push(OrderState::Discharged, gd, "recalled".into());
    world.notices.expire(gone);
    assert!(world.notices.is_empty());
}

// --------------------------------------------------------------- held matters

/// A matter found before the world began: `reviewer`'s own account of
/// finding `subject` beside the cart the day before, lodged with him then,
/// whose order has held them at the toll-house since that day's Waning, and
/// holds them until `office` rings today, its review.
fn held_pack(reviewer: &str, subject: &str, office: &str) -> Value {
    json!({
        "schema_version": 1,
        "days_from_opening": true,
        "facts": [{
            "id": "test.found",
            "topic": "law",
            "said": "{subject} was found beside the overturned cart {day}",
            "subject": [subject],
            "seeded": [reviewer],
            "day": -1,
            "decays": false,
            "source": "authored"
        }],
        "inquiries": [{
            "id": "test_held",
            "title": "The cart overturned at the ford",
            "reviewer": reviewer,
            "review_office": office,
            "facts": ["test.found"],
            "sources_needed": 1,
            "finding": "They were found beside the cart, and are held to the hold's own date.",
            "order": {
                "subject": subject,
                "about": "a carter in a red hood",
                "deed": "was found beside an overturned cart"
            },
            "lodged": [{"fact": "test.found", "speaker": reviewer}],
            "held": {
                "at": "Tallage toll-house",
                "since": {"day": -1, "office": "waning"},
                "until": {"day": 0, "office": office}
            }
        }]
    })
}

/// [`street_world`] at the Watch, with the reviewer at the gaol end of the
/// street, in earshot of the toll-house ten metres up, the subject at the far
/// end, and another officer of the law out of earshot of both.
fn held_street() -> World {
    let mut world = street_world();
    world.add_character(body("rev", street(0.0), Some("civic_officer")));
    world.add_character(body("subj", street(45.0), None));
    world.add_character(body("keeper", street(50.0), Some("civic_officer")));
    world
}

/// The order the held matter gave.
fn held_order(world: &World) -> Order {
    order_of(world, "test_held")
        .order
        .clone()
        .expect("an order")
}

/// A hold the world begins with is a finding's: read before the opening from
/// what was lodged, its order given and carried out then, its subject
/// committed at the toll-house, grounded on the finding and out of the count
/// of the law's arrests. Its reviewer beside the cell, who has heard no
/// recall, keeps them; a recall out of earshot does not reach them, and in
/// earshot it lets them go long before their date.
#[test]
fn a_held_matter_is_freed_by_a_recall_heard_in_earshot() {
    let mut world = held_street();
    let pack = held_pack("rev", "subj", "high_wick");
    inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");
    let subj = actor("subj");
    let record = world
        .custody
        .get(&subj)
        .expect("held from the opening")
        .clone();
    let toll = world
        .places
        .named("Tallage toll-house")
        .expect("a station")
        .point;
    assert_eq!(
        (
            record.state,
            record.station.name.as_str(),
            record.authored,
            record.officer.as_ref()
        ),
        (Confinement::Committed, "Tallage toll-house", true, None)
    );
    assert_eq!(world.characters[&subj].position_m(), toll);
    assert_eq!(
        orders::grounds(&world, &record),
        Some((actor("rev"), Office::HighWick))
    );
    assert_eq!(world.custody.arrest_count(), 0, "off the cap");
    assert_eq!(
        (record.sentence_office, record.sentence_due_game_days),
        (Some(Office::HighWick), Some(0.5))
    );

    let since = WorldTime::at_office(-1, Office::Waning);
    let notice = order_of(&world, "test_held");
    assert_eq!(record.notice_id, Some(notice.id));
    assert_eq!(
        (
            notice.raised_game_days,
            notice.since.as_deref(),
            notice.rung()
        ),
        (
            Some(since.game_days()),
            Some("Seventh's the Waning"),
            Rung::Warranted
        )
    );
    let order = held_order(&world);
    assert_eq!(
        order.log,
        [
            (
                OrderState::Issued,
                since.game_days(),
                "on the finding on The cart overturned at the ford".to_string()
            ),
            (
                OrderState::Committed,
                since.game_days(),
                "held at Tallage toll-house until High Wick, day 0".to_string()
            ),
        ]
    );
    assert_eq!(order.held_until, Some(0.5));
    assert_eq!(order.received, BTreeMap::from([(actor("rev"), false)]));
    let matter = &world.inquiries[0];
    assert_eq!(matter.review_due, None, "its review is its date");
    let finding = matter.finding.as_ref().expect("found before the opening");
    assert_eq!((finding.held, finding.sources), (since, 1));
    assert!(finding.missing.is_empty());

    for n in 1..=3_u32 {
        poll_orders(&mut world, f64::from(n));
    }
    assert!(
        world.custody.is_confined(&subj),
        "its own reviewer keeps them"
    );
    assert_eq!(held_order(&world).log, order.log);

    world
        .inquiries
        .push(recalling("test_found", "keeper", "test_held"));
    inquiry::hold_reviews(&mut world);
    assert!(held_order(&world).recalled());
    poll_orders(&mut world, 4.0);
    assert!(
        world.custody.is_confined(&subj),
        "the recall is out of earshot"
    );

    place(&mut world, "keeper", street(25.0));
    poll_orders(&mut world, 5.0);
    assert!(!world.custody.holds(&subj), "let go");
    assert!(today(&world) < 0.5, "long before the date");
    assert_eq!(
        last_steps(&held_order(&world), 1),
        [step(OrderState::Discharged, "recalled")]
    );
    assert!(told(
        &world,
        "subj",
        "lets you go: the order against you is recalled"
    ));
}

/// A held matter on the demo cast at the Dayspring bell, its subject held at
/// the toll-house until the Waning. The toll-house's own four minutes pass
/// it by; the Waning frees them on the hold's own date, and the order is
/// discharged as a hold that ran out, not as a review that never sat. A hold
/// taken in the run still ends as its review's (the M7 pins above).
#[test]
fn a_held_matter_seats_its_subject_until_its_own_date() {
    let mut engine = pursuit_engine();
    let scholar = actor(SCHOLAR);
    let pack = held_pack(BENCHER, SCHOLAR, "waning");
    inquiry::install(engine.world_mut(), &pack.to_string()).expect("the pack installs");
    let world = engine.world();
    let record = world.custody.get(&scholar).expect("held from the opening");
    let toll = world
        .places
        .named("Tallage toll-house")
        .expect("the toll-house")
        .point;
    assert_eq!(
        (record.state, record.authored),
        (Confinement::Committed, true)
    );
    assert_eq!(world.characters[&scholar].position_m(), toll);
    assert!(world.characters[&scholar].state.movement.is_none());
    assert_eq!(
        orders::grounds(world, record),
        Some((actor(BENCHER), Office::Waning))
    );
    assert!(world.custody.has_room() && world.custody.arrest_count() == 0);
    let until = Office::Waning.start_fraction();
    assert_eq!(record.sentence_due_game_days, Some(until));

    let mut now = 0.0;
    while now <= STATION_HOLD_SECONDS {
        now += 30.0;
        engine.poll(now, Vec::new());
    }
    assert!(engine.world().custody.is_confined(&scholar));
    assert_eq!(held_order(engine.world()).state(), OrderState::Committed);

    // Nobody walks from here, so half a minute a poll to the Waning.
    while held_order(engine.world()).state() != OrderState::Discharged {
        let world = engine.world();
        assert!(today(world) < until + 0.1, "never discharged");
        assert!(
            world.custody.holds(&scholar) || today(world) >= until,
            "let go before the date"
        );
        now += 30.0;
        engine.poll(now, Vec::new());
    }
    let world = engine.world();
    assert!(today(world) >= until);
    assert!(!world.custody.holds(&scholar));
    assert_eq!(
        last_steps(&held_order(world), 1),
        [step(OrderState::Discharged, "the hold ran out")]
    );
    let freed = "you are out of the law's hands: the term you were held for has run";
    let inbox = world.characters[&scholar].inbox();
    assert!(inbox.iter().any(|line| line == freed), "{inbox:#?}");
}

/// The demo cast's held matter, its subject held at the toll-house until the
/// Waning with the gaoler standing surety for her. When the hold runs out on
/// its own date the order is discharged as any such hold is, and the two are
/// each told the terms once, the scholar naming the gaoler she knows and the
/// gaoler, who does not know her, a stranger. Nobody holds her again.
#[test]
fn a_hold_that_runs_out_on_surety_tells_subject_and_sponsor() {
    let mut engine = pursuit_engine();
    let (scholar, gaoler) = (actor(SCHOLAR), actor(GAOLER));
    let terms = "to keep to the Lanthorn until the cart is settled, and to come when sent for";
    let mut pack = held_pack(BENCHER, SCHOLAR, "waning");
    pack["inquiries"][0]["held"]["surety"] = json!({"by": GAOLER, "terms": terms});
    inquiry::install(engine.world_mut(), &pack.to_string()).expect("the pack installs");
    engine
        .world_mut()
        .characters
        .get_mut(&gaoler)
        .expect("in the seed")
        .state
        .knows
        .remove(&scholar);
    assert_eq!(
        held_order(engine.world()).surety,
        Some((gaoler.clone(), terms.to_string()))
    );

    let until = Office::Waning.start_fraction();
    let mut now = 0.0;
    while held_order(engine.world()).state() != OrderState::Discharged {
        assert!(today(engine.world()) < until + 0.1, "never discharged");
        now += 30.0;
        engine.poll(now, Vec::new());
    }
    assert_eq!(
        last_steps(&held_order(engine.world()), 1),
        [step(OrderState::Discharged, "the hold ran out")]
    );
    let told = |who: &ActorId, line: String| {
        let inbox = engine.world().characters[who].inbox();
        assert_eq!(
            inbox.iter().filter(|said| **said == line).count(),
            1,
            "{who}: {inbox:#?}"
        );
    };
    told(
        &scholar,
        format!("the hold has run out, and Sven stands surety for you: {terms}"),
    );
    told(
        &gaoler,
        format!(
            "the hold on a stranger (id {SCHOLAR}) has run out, and you stand surety for them: \
             {terms}"
        ),
    );
    for _ in 0..10 {
        now += 30.0;
        engine.poll(now, Vec::new());
    }
    let world = engine.world();
    assert!(!world.custody.holds(&scholar), "a surety holds nobody");
    assert_eq!(held_order(world).state(), OrderState::Discharged);
}

/// Every check of a held matter refuses the pack before anything is touched.
#[test]
fn a_held_matter_the_world_cannot_seat_is_refused_and_changes_nothing() {
    let refused = |world: World, edit: &dyn Fn(&mut Value)| {
        let mut world = world;
        let before = world.clone();
        let mut pack = held_pack("rev", "subj", "high_wick");
        edit(&mut pack);
        let error = inquiry::install(&mut world, &pack.to_string()).expect_err("refused");
        assert!(world == before, "a refused pack leaves the world alone");
        error
    };
    let set = |pointer: &'static str, value: Value| {
        move |pack: &mut Value| *pack.pointer_mut(pointer).expect("in the pack") = value.clone()
    };
    let unordered = |pack: &mut Value| {
        let matter = pack["inquiries"][0].as_object_mut().expect("an inquiry");
        matter.remove("order");
    };
    assert_eq!(
        refused(held_street(), &unordered),
        "inquiries[0].held of 'test_held' needs an order: a hold is taken on one"
    );
    let error = refused(held_street(), &set("/inquiries/0/lodged", json!([])));
    assert_eq!(
        error,
        "inquiries[0].held of 'test_held' is held on a finding, and what was lodged finds: Not \
         established. no accounts read, from no sources. Still wanting: an account that traces \
         back to someone who was there."
    );
    assert_eq!(
        refused(
            held_street(),
            &set("/inquiries/0/held/until/office", "waning".into())
        ),
        "inquiries[0].held.until of 'test_held' falls at the Waning, and a hold on a finding \
         lasts until its review at High Wick"
    );
    assert_eq!(
        refused(held_street(), &set("/inquiries/0/held/since/day", 0.into())),
        "inquiries[0].held of 'test_held' runs from the Waning, day 0 to High Wick, day 0, and \
         the world opens at the Watch, day 0: a hold the world begins with has begun and not yet \
         ended"
    );
    assert_eq!(
        refused(
            held_street(),
            &set("/inquiries/0/held/until/day", (-1).into())
        ),
        "inquiries[0].held of 'test_held' runs from the Waning, day -1 to High Wick, day -1, and \
         the world opens at the Watch, day 0: a hold the world begins with has begun and not yet \
         ended"
    );
    assert_eq!(
        refused(
            held_street(),
            &set("/inquiries/0/held/since/office", "dusk".into())
        ),
        "inquiries[0].held.since.office 'dusk' is not an office: try watch, kindling, dayspring, \
         high_wick, waning, lamplight or snuffing"
    );
    for elsewhere in ["Coswald's Yard", "The River Gate"] {
        assert_eq!(
            refused(
                held_street(),
                &set("/inquiries/0/held/at", elsewhere.into())
            ),
            format!("inquiries[0].held.at '{elsewhere}' is not a station of this world")
        );
    }
    assert_eq!(
        refused(held_street(), &|pack| {
            pack["inquiries"][0]["review_after"] = "lamplight".into();
        }),
        "inquiries[0].review_after of 'test_held' dates a review, and a held matter's was held at \
         its since"
    );
    let error = refused(held_street(), &|pack| {
        pack["inquiries"][0]["held"]["for"] = "ever".into();
    });
    assert!(
        error.starts_with("does not parse: unknown field `for`"),
        "{error}"
    );

    // Somebody else stands surety, on terms that name nobody.
    let surety = |by: &'static str, terms: &'static str| {
        move |pack: &mut Value| {
            pack["inquiries"][0]["held"]["surety"] = json!({"by": by, "terms": terms});
        }
    };
    let terms = "to keep to the ford until the cart is settled";
    assert_eq!(
        refused(held_street(), &surety("nobody", terms)),
        "inquiries[0].held.surety.by 'nobody' is not a person in this world"
    );
    assert_eq!(
        refused(held_street(), &surety("subj", terms)),
        "inquiries[0].held.surety.by 'subj' of 'test_held' is the one held: a surety answers \
         for somebody else"
    );
    assert_eq!(
        refused(held_street(), &surety("keeper", " ")),
        "inquiries[0].held.surety.terms of 'test_held' is empty: a surety stands on terms"
    );
    assert_eq!(
        refused(
            held_street(),
            &surety("keeper", "to report to REV at the toll-house")
        ),
        "inquiries[0].held.surety.terms of 'test_held' names REV: each of the two hears them \
         with the other named as they know them"
    );

    // Somebody the law holds already, by another hand or by the same pack.
    let mut seized = held_street();
    escort(&mut seized, "subj", "keeper");
    assert_eq!(
        refused(seized, &|_| {}),
        "inquiries[0].held of 'test_held' would hold 'subj', who is held already"
    );
    let twice = |pack: &mut Value| {
        let mut again = pack["inquiries"][0].clone();
        again["id"] = "test_held_again".into();
        pack["inquiries"]
            .as_array_mut()
            .expect("inquiries")
            .push(again);
    };
    assert_eq!(
        refused(held_street(), &twice),
        "inquiries[1].held of 'test_held_again' would hold 'subj', who is held already"
    );

    // A hold is dated by the clock.
    let mut clockless = held_street();
    clockless.current_time = None;
    assert_eq!(
        refused(clockless.clone(), &|_| {}),
        "days_from_opening needs a clock to count from"
    );
    assert_eq!(
        refused(clockless, &set("/days_from_opening", false.into())),
        "inquiries[0].held of 'test_held' needs a clock to date it by"
    );
}

/// Word of a held matter's order reaches the law as what it is: its subject
/// held on a finding, not somebody to be found and taken to the Stone House.
/// The ward's own line for the word says the same.
#[test]
fn a_held_order_reaches_new_listeners_as_held() {
    let mut world = held_street();
    world.add_character(body("srgnt", street(5.0), Some("bailiff_and_gaoler")));
    let pack = held_pack("rev", "subj", "high_wick");
    inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");

    let gd = today(&world);
    let lines = orders::relay(&mut world, gd);
    assert!(
        lines.is_empty(),
        "nothing to log of an order carried out: {lines:?}"
    );
    assert_eq!(bit(&world, "test_held", "srgnt"), Some(false));
    assert!(told(
        &world,
        "srgnt",
        "word reaches you: a carter in a red hood is held on a finding — was found beside an \
         overturned cart"
    ));
    assert!(!told(&world, "srgnt", "an order reaches you"));
    assert_eq!(held_order(&world).state(), OrderState::Committed);
    let line = order_of(&world, "test_held").line();
    assert!(line.ends_with("; held on a finding"), "{line}");
}

/// A prisoner held on a finding is told the day of the review that frees
/// them when it is not today's, and the bell over their roof only in the
/// Stone House, which is the one station that has it overhead.
#[test]
fn a_held_prisoners_sheet_names_the_day_and_no_roof_at_a_station() {
    let env = prompt_env();
    let held = |at: &str, until_day: i64| {
        let mut world = held_street();
        let mut pack = held_pack("rev", "subj", "high_wick");
        pack["inquiries"][0]["held"]["at"] = at.into();
        pack["inquiries"][0]["held"]["until"]["day"] = until_day.into();
        inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");
        let line = sheet(&world, "subj", &env)["you_are_held"]
            .as_str()
            .expect("held")
            .to_string();
        compact(&line)
    };
    assert_eq!(
        held("Tallage toll-house", 1),
        "you are held at Tallage toll-house. You are held on a finding until High Wick, day 1; \
         only the one whose finding it is may let you go sooner. You were told you go at High \
         Wick, day 1"
    );
    assert_eq!(
        held("Tallage toll-house", 0),
        "you are held at Tallage toll-house. You are held on a finding until High Wick; only the \
         one whose finding it is may let you go sooner. You were told you go at High Wick"
    );
    assert!(
        held("The Stone House", 1).ends_with(
            "You were told you go at High Wick, day 1; the bell rings over this very roof"
        ),
        "{}",
        held("The Stone House", 1)
    );
}

/// Nobody keeps a hold on a finding by standing at its post: the law at the
/// toll-house is no keeper of the prisoner held there on a finding and is
/// offered no fee for them, while its issuer in earshot keeps them, and the
/// same officer still keeps a prisoner held there on no finding.
#[test]
fn the_law_at_the_post_does_not_keep_a_grounded_hold() {
    let mut world = held_street();
    let pack = held_pack("rev", "subj", "high_wick");
    inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");
    let toll = world
        .places
        .named("Tallage toll-house")
        .expect("a station")
        .point;
    place(&mut world, "keeper", toll);
    let (keeper, subj) = (actor("keeper"), actor("subj"));
    assert!(cathedral_sim::custody::kept_by(&world, &keeper).is_empty());
    assert!(!cathedral_sim::custody::keeps(&world, &keeper, &subj));
    assert_eq!(
        cathedral_sim::custody::kept_by(&world, &actor("rev")),
        [subj]
    );
    let env = prompt_env();
    let prompt = cathedral_sim::prompt::render_prompt(&world, &keeper, None, &env)
        .expect("the keeper renders");
    assert!(!prompt.contains("you_have_in_charge"), "{prompt}");
    assert!(!prompt.contains("The gaol fee is posted"), "{prompt}");

    world.add_character(body("inmate", toll, None));
    let station = cathedral_sim::custody::station_named(&world.places, "Tallage toll-house")
        .expect("a station");
    world.custody.seed_inmate(actor("inmate"), station);
    assert_eq!(
        cathedral_sim::custody::kept_by(&world, &keeper),
        [actor("inmate")]
    );
}
