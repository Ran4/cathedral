//! Prompt rendering (`tests/test_prompt_scheduler.py::PromptTests` 1-8, plus the
//! drain/restore contracts the scheduler tests pin from the outside).

mod prompt_support;

use cathedral_sim::{
    ActorId, Control, IntentTarget, Item, ItemId, LoreProfile, Movement, PlaceId, TravelIntent,
    Vec3, apply_action,
    prompt::{render_prompt, render_prompt_and_drain},
};
use prompt_support::{actor, compact, md_section, prompt_env, seed_world, sheet};
use serde_json::json;

/// 1. `test_metric_people_have_distance_and_perspective_name`
#[test]
fn metric_people_have_distance_and_perspective_name() {
    let env = prompt_env();
    let world = seed_world();
    let rendered = sheet(&world, "sv3n1", &env);

    let people = rendered["you_see"]["people"].as_array().unwrap();
    let ids: Vec<&str> = people.iter().map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["cb947", "k0fb1", "player"]);

    assert_eq!(people[0]["name"], "Conny");
    assert!(
        people[1]["name"].as_str().unwrap().contains("stranger"),
        "{}",
        people[1]["name"]
    );
    // round(sqrt(1.8² + 2.0²), 1)
    assert_eq!(people[0]["distance_m"], json!(2.7));

    assert_eq!(
        rendered["you_are"]["position_m"],
        json!({"x": -1.8, "y": 0.91, "z": 114.0})
    );
    assert_eq!(rendered["you_are"]["location_description"], "The Gradine");
}

/// `how` is offered only where a voice can do something with it. Everybody else
/// keeps the prompt they had, to the byte.
#[test]
fn the_prompt_offers_a_voice_to_say_it_in_only_when_one_can_be_heard() {
    let env = prompt_env();
    let mut world = seed_world();
    let plain = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    assert!(!plain.contains("\"how\""));

    world.voice_directions = true;
    let directed = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    assert!(directed.contains("\"how\": \"whispering\", \"text\":"));
    assert!(directed.contains("ordinary one: whispering, tired, shouting\n"));
    let added: Vec<&str> = directed
        .lines()
        .filter(|line| !plain.lines().any(|before| before == *line))
        .collect();
    assert_eq!(added.len(), 9, "{added:#?}");
    assert_eq!(directed.lines().count(), plain.lines().count() + 10);
}

/// The clock reaches the model through the sheet, not as a percept
/// (`features/implemented/movement/01_the_clock.md` §7): a field when the world has a clock,
/// and absent — keeping the frozen fixtures byte-identical — when it does not.
#[test]
fn the_sheet_carries_the_hour_only_when_the_world_has_a_clock() {
    use cathedral_sim::{Office, WorldClock};

    let env = prompt_env();
    let mut world = seed_world();

    // No clock (the golden fixtures' case): the hour and the day are omitted
    // entirely.
    let before = sheet(&world, "sv3n1", &env);
    assert!(
        before["you_are"].get("the_hour").is_none(),
        "the hour must be absent without a clock"
    );
    assert!(
        before["you_are"].get("the_day").is_none(),
        "the day must be absent without a clock"
    );

    // With a clock, the office renders as a phrase between location and position,
    // and the weekday follows it — day 0 is a Bellday, and without the day a
    // worker walked to the service cannot know why.
    world.current_time = Some(WorldClock::new(3600.0, Office::Lamplight, 0, 0.05).at(0.0));
    let after = sheet(&world, "sv3n1", &env);
    let the_hour = after["you_are"]["the_hour"].as_str().unwrap();
    assert!(the_hour.starts_with("Lamplight"), "was: {the_hour}");
    assert!(the_hour.contains("lamps are being lit"), "was: {the_hour}");
    let the_day = after["you_are"]["the_day"].as_str().unwrap();
    assert!(the_day.starts_with("Bellday"), "was: {the_day}");
    assert!(the_day.contains("holy day"), "was: {the_day}");
    // Nothing else about `you_are` changed.
    assert_eq!(
        after["you_are"]["location_description"],
        before["you_are"]["location_description"]
    );
    assert_eq!(
        after["you_are"]["position_m"],
        before["you_are"]["position_m"]
    );
}

/// Everybody knows that the gates are shut from the curfew until sunrise, and whoever is by one of the two that have a
/// grate knows how one gets in there. By day neither costs a word, nor does the grate anywhere else.
#[test]
fn the_sheet_tells_of_the_shut_gates_and_of_the_grate_right_by_it() {
    use cathedral_sim::{Office, WorldClock};

    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");
    // In the street within the Wool Gate, in the vault of the Harne Gate, and by the leaves of the Stone Gate.
    let places = [
        (Vec3::new(-24.0, 0.905, 336.0), true),
        (Vec3::new(11.0, 0.905, -466.0), true),
        (Vec3::new(340.0, 0.905, 95.0), false),
        (Vec3::new(-20.0, 0.905, 114.0), false),
    ];
    for (at, grate) in places {
        world.characters.get_mut(&sven).unwrap().state.position_m = at;
        world.current_time = None;
        assert!(sheet(&world, "sv3n1", &env)["you_are"].get("the_gate").is_none());
        for office in Office::ALL {
            world.current_time = Some(WorldClock::new(3600.0, office, 0, 0.05).at(0.0));
            let shut = matches!(office, Office::Snuffing | Office::Watch | Office::Kindling);
            assert_eq!(office.gates_are_shut(), shut);
            let sheet = sheet(&world, "sv3n1", &env);
            let hour = sheet["you_are"]["the_hour"].as_str().unwrap();
            assert_eq!(hour.contains("shut"), shut, "{hour}");
            let gate = sheet["you_are"].get("the_gate");
            assert_eq!(gate.is_some(), shut && grate, "{at:?} {office:?}");
            let prompt = render_prompt(&world, &sven, None, &env).unwrap();
            let told = prompt.matches("The watch up in the tower lifts it").count();
            assert_eq!(told, usize::from(shut && grate), "{at:?} {office:?}");
        }
    }
}

#[test]
fn the_sheet_carries_weather_only_with_clock_and_weather_context() {
    use cathedral_sim::{Office, PrecipitationKind, WeatherKind, WeatherSample, WorldClock};

    let env = prompt_env();
    let mut world = seed_world();
    let mut rain = WeatherSample::CLEAR;
    rain.kind = WeatherKind::Rain;
    rain.precipitation_kind = PrecipitationKind::Rain;
    rain.precipitation = 0.58;
    rain.surface_wetness = 0.72;
    world.current_weather = Some(rain);

    let without_clock = sheet(&world, "sv3n1", &env);
    assert!(
        without_clock["you_are"].get("weather").is_none(),
        "weather is omitted from timeless fixture worlds"
    );

    world.current_time = Some(WorldClock::new(3600.0, Office::HighWick, 0, 0.05).at(0.0));
    let with_context = sheet(&world, "sv3n1", &env);
    let phrase = with_context["you_are"]["weather"].as_str().unwrap();
    assert!(phrase.contains("steady rain"), "was: {phrase}");
    assert!(phrase.contains("streets are wet"), "was: {phrase}");
    assert!(phrase.contains("exposed"), "was: {phrase}");
    assert!(
        !phrase.contains("0.58"),
        "numeric internals stay out of prompts"
    );

    world.current_weather = None;
    let without_weather = sheet(&world, "sv3n1", &env);
    assert!(without_weather["you_are"].get("weather").is_none());
}

/// The sheet names the current walk's destination, so "where are you going?"
/// during a round-laid walk is answered from state instead of confabulated —
/// the Bellday bug: the feet went to the service, the mouth said "the Cloth
/// Ward".
#[test]
fn the_sheet_says_where_the_current_walk_is_going() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    // Standing (the golden fixtures' case): no walk line at all.
    let standing = sheet(&world, "sv3n1", &env);
    assert!(
        standing["you_are"].get("on_your_way").is_none(),
        "no walk line while standing"
    );

    // A walk that ends at the actor's own go_to target is named by the intent.
    {
        let state = &mut world.characters.get_mut(&sven).unwrap().state;
        state.movement = Some(Movement {
            path: vec![Vec3::new(41.0, 0.91, 117.0)],
            speed: 1.4,
            gait_phase: 0.0,
            patrol: None,
            exact_local: false,
            choke_wait: 0.0,
        });
        state.intent = Some(TravelIntent {
            target: IntentTarget::Place {
                place_id: PlaceId::from_raw("pl_x9k2"),
                name: "the Chandlery".into(),
                point: Vec3::new(40.0, 0.0, 118.0),
            },
            budget_seconds: 60.0,
            deadline: None,
        });
    }
    let walking = sheet(&world, "sv3n1", &env);
    assert_eq!(
        walking["you_are"]["on_your_way"],
        "You are on your way to the Chandlery."
    );
    let prompt = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        prompt.contains("You are on your way to the Chandlery."),
        "the markdown carries the walk line"
    );

    // A walk the round laid somewhere else is named by its own endpoint, not
    // by the still-pending intent — the actor must never claim to be walking
    // where their feet are not going.
    {
        let state = &mut world.characters.get_mut(&sven).unwrap().state;
        state.movement.as_mut().unwrap().path = vec![Vec3::new(-306.0, 0.91, 90.0)];
    }
    let elsewhere = sheet(&world, "sv3n1", &env);
    let line = elsewhere["you_are"]["on_your_way"].as_str().unwrap();
    assert!(!line.contains("Chandlery"), "was: {line}");
    assert!(line.contains("Tallage"), "was: {line}");
}

/// Sven works at a forge that stands open. The areas have only the street before it, and the
/// forge is his: anybody else who stands there is told what the areas say.
#[test]
fn the_sheet_names_the_open_house_that_somebody_works_in() {
    let env = prompt_env();
    let mut world = seed_world();
    let bench = Vec3::new(-95.875, 0.91, 146.875);
    let [sven, conny] = ["sv3n1", "cb947"].map(actor);

    let state = &mut world.characters.get_mut(&sven).unwrap().state;
    state.movement = Some(Movement {
        path: vec![bench],
        speed: 1.4,
        gait_phase: 0.0,
        patrol: None,
        exact_local: false,
        choke_wait: 0.0,
    });
    let walking = sheet(&world, "sv3n1", &env);
    assert_eq!(
        walking["you_are"]["on_your_way"],
        "You are on your way to Cinder Row."
    );

    for id in [&sven, &conny] {
        let state = &mut world.characters.get_mut(id).unwrap().state;
        (state.position_m, state.movement) = (bench, None);
    }
    let place = |id| sheet(&world, id, &env)["you_are"]["location_description"].clone();
    assert_eq!(place("sv3n1"), "The forge on Cinder Row");
    assert_ne!(place("cb947"), "The forge on Cinder Row");
}

/// `your_round` renders the actor's own timetable when the round seeded one,
/// together with the turn prompt's explainer paragraph — and neither exists
/// in a round-less world, keeping the golden fixtures byte-identical.
#[test]
fn the_sheet_carries_the_daily_round_when_the_round_seeded_one() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    let before = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(!before.contains("**your_round**"));
    assert!(!before.contains("your_round is your standing daily routine"));

    world.characters.get_mut(&sven).unwrap().state.daily_round = vec![
        "at Dayspring: work at The Wickmarket".to_string(),
        "at Dayspring, on Bellday only: prayers at The Lanthorn".to_string(),
    ];
    let after = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        after.contains(
            "**your_round** (your standing day, leg by leg; each begins when its bell rings):"
        ),
        "the section renders with its note"
    );
    // Numbered from 1 since M6: `set_round {"leg": 2, …}` names a leg, and the
    // sheet is the only place the model can read one off.
    assert!(after.contains("- leg 1 — at Dayspring: work at The Wickmarket"));
    assert!(after.contains("- leg 2 — at Dayspring, on Bellday only: prayers at The Lanthorn"));
    assert!(
        after.contains("your_round is your standing daily routine"),
        "the turn prompt explains how to read the round"
    );
}

/// law_and_order.md M3: the ward's word reaches a carrier's sheet with its
/// explainer, and the `raise_notice` verb (with the law paragraph) is listed
/// only for the law cast — every other sheet keeps its exact bytes, which is
/// what keeps the golden fixtures frozen.
#[test]
fn the_sheet_carries_the_wards_word_and_only_the_law_gets_the_verb() {
    use cathedral_sim::{PlanningWard, Significance};

    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    let before = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(!before.contains("**word_in_the_ward**"));
    assert!(!before.contains("raise_notice"));

    world.notices.raise(
        "an outland stranger in a grey hood".into(),
        "took a boy's spark".into(),
        Some("the tenter-frames".into()),
        Some("Highmarket's Dayspring".into()),
        None,
        actor("k0fb1"),
        None,
        None,
        None,
    );
    // Sven has no lore, so the carry roll is certain (`CURIOSITY_WITHOUT_LORE`)
    // — but he is no law officer, so the verb stays off his sheet.
    let after = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        after.contains(
            "**word_in_the_ward** (what the ward is saying; hearsay and descriptions, not proof):"
        ),
        "the section renders with its note"
    );
    // Numbered like the round's legs since M3.5: `settle_notice` names a
    // notice by its number, and the sheet is where it is read off.
    assert!(after.contains(
        "- notice 1 — an outland stranger in a grey hood — took a boy's spark, \
         at the tenter-frames; the word since Highmarket's Dayspring"
    ));
    assert!(
        after.contains("word_in_the_ward is what the ward is saying"),
        "the turn prompt explains how to weigh the word"
    );
    assert!(
        !after.contains("raise_notice"),
        "the verb is the law's alone"
    );
    assert!(
        !after.contains("settle_notice"),
        "a mere carrier can neither raise nor settle"
    );

    // A law occupation brings the verb and its paragraph.
    world.characters.get_mut(&sven).unwrap().sheet.lore = Some(LoreProfile {
        significance: Significance::Minor,
        planning_ward: PlanningWard::Fabric,
        age: 40,
        gender: "m".into(),
        occupation_id: Some("bailiff_and_gaoler".into()),
        occupation_display: Some("Court sergeant and gaoler".into()),
        title: Some("Bench sergeant".into()),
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
    let law = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        law.contains("raise_notice {\"about\""),
        "the verb line is listed"
    );
    assert!(law.contains("You serve the city's law"), "and explained");
    assert!(
        law.contains("settle_notice {\"notice_id\": 3}"),
        "M3.5: the law may also end a word"
    );
    assert!(
        law.contains("Nothing else settles a word except your saying so"),
        "and is told that no transfer does it for them"
    );
}

/// law_and_order.md M3.5: `settle_notice` reaches exactly one person outside
/// the law cast — whoever a live notice names as wronged. It is their spark to
/// forgive, so they get the verb, its own short paragraph, and (through
/// `notices::carries`) the notice itself however taciturn they are.
#[test]
fn the_wronged_party_holds_the_settle_verb_without_serving_the_law() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    world.notices.raise(
        "an outland stranger in a grey hood".into(),
        "took a boy's spark".into(),
        None,
        None,
        None,
        actor("cb947"),
        Some(actor("k0fb1")),
        Some(sven.clone()),
        None,
    );

    let wronged = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        wronged.contains("settle_notice {\"notice_id\": 3}"),
        "the wronged may end their own word"
    );
    assert!(
        wronged.contains("names a wrong done to you, and you may end it"),
        "with the paragraph written for them, not the law's"
    );
    assert!(
        !wronged.contains("raise_notice"),
        "raising the ward is still the law's alone"
    );
    assert!(
        !wronged.contains("You serve the city's law"),
        "and the law paragraph stays off their sheet"
    );

    // The bystander two doors down is neither: no verb, no paragraph.
    let bystander = render_prompt(&world, &actor("cb947"), None, &env).unwrap();
    assert!(!bystander.contains("settle_notice"));
}

/// law_and_order.md M3.5: the sheet keeps only the newest `NOTICES_SHEET_MAX`
/// notices a reader carries — but never at the cost of the one naming *them* as
/// wronged. `settle_notice` takes a number and this section is where that number
/// is read off, so a cap that could bury their own word would hand the one
/// person entitled to forgive the wrong a verb they can only guess the argument
/// for.
#[test]
fn the_wronged_partys_own_notice_keeps_its_seat_past_the_sheet_cap() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    // Eight words on the ward's tongues, the third of them the wrong done to
    // Sven. He has no lore, so his carry roll is certain and he carries them all.
    for index in 1..=8 {
        world.notices.raise(
            format!("an outland stranger, the {index} of them"),
            "took a boy's spark".into(),
            None,
            None,
            None,
            actor("cb947"),
            Some(actor("k0fb1")),
            (index == 3).then(|| sven.clone()),
            None,
        );
    }

    let rendered = sheet(&world, "sv3n1", &env);
    let ids: Vec<u64> = rendered["word_in_the_ward"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line["notice_id"].as_u64().unwrap())
        .collect();
    // Still newest first and still four: notice 3 takes its seat from the oldest
    // of the newcomers it would otherwise have been evicted by.
    assert_eq!(ids, [8, 7, 6, 3]);

    let wronged = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        wronged.contains("- notice 3 — an outland stranger, the 3 of them"),
        "the number the verb takes is on the sheet"
    );
    assert!(
        wronged.contains("settle_notice"),
        "and the verb is still offered to them"
    );
}

/// movement M6: the Night Office's ward mood reaches the turn sheet of the
/// Minors it was bought for, with its explainer — and nobody else's, which is
/// what keeps the golden fixtures frozen.
#[test]
fn the_turn_sheet_carries_the_ward_mood_for_a_minor_of_that_ward() {
    use cathedral_sim::{PlanningWard, Significance};

    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    world
        .ward_moods
        .insert(PlanningWard::Fabric, "The rain has not let up.".into());
    // Sven has no lore at all, so he belongs to no ward and carries nothing.
    let no_lore = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(!no_lore.contains("**the_ward_says**"));
    assert!(!no_lore.contains("the_ward_says is the mood"));

    let mut profile = LoreProfile {
        significance: Significance::Major,
        planning_ward: PlanningWard::Fabric,
        age: 40,
        gender: "m".into(),
        occupation_id: Some("mason".into()),
        occupation_display: Some("Mason".into()),
        title: None,
        rank: None,
        faction_role: None,
        illegal_activity: None,
        district: "Fabric".into(),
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
    };
    // A Major of that ward reflects for themselves, so the batch is not theirs.
    world.characters.get_mut(&sven).unwrap().sheet.lore = Some(profile.clone());
    let major = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(!major.contains("**the_ward_says**"));

    profile.significance = Significance::Minor;
    world.characters.get_mut(&sven).unwrap().sheet.lore = Some(profile.clone());
    let minor = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        minor.contains(
            "**the_ward_says** (how your ward feels this morning; you share it, you did not \
             decide it) — The rain has not let up."
        ),
        "the section renders with its note"
    );
    assert!(
        minor.contains("the_ward_says is the mood of your own ward"),
        "the turn prompt explains how to hold a mood"
    );

    // A Minor of another ward hears nothing of it.
    profile.planning_ward = PlanningWard::Reed;
    world.characters.get_mut(&sven).unwrap().sheet.lore = Some(profile);
    assert!(
        !render_prompt(&world, &sven, None, &env)
            .unwrap()
            .contains("**the_ward_says**")
    );
}

/// extra_pockets.md M1/M4: the body-pocket verbs are documented conditionally —
/// an actor with empty pockets and nothing palmable in hand pays zero extra
/// tokens — the frontbutt is named only to a body that has one, and a pocketed
/// unit marks its own `you_hold` line.
#[test]
fn the_body_pocket_verbs_render_only_for_a_body_that_could_use_them() {
    let env = prompt_env();
    let mut world = seed_world();

    // Conny's hands are empty and his pockets with them: nothing renders.
    let empty_handed = render_prompt(&world, &actor("cb947"), None, &env).unwrap();
    assert!(!empty_handed.contains("pocket_item"));
    assert!(!empty_handed.contains("ride out of sight"));

    // Sven holds a herring, which is palmable — so he is told he can hide it.
    let sven = actor("sv3n1");
    let holder = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(
        holder.contains("pocket_item {\"item_id\": \"c0prs\", \"slot\": \"mouth\"}"),
        "the verb line is listed"
    );
    assert!(
        holder.contains("A small item can also ride out of sight in a body pocket"),
        "and explained"
    );
    assert!(holder.contains("slots: mouth, butt"));
    assert!(
        !holder.contains("frontbutt"),
        "a body without one is never told of it"
    );
    for verb in [
        "retrieve_item {",
        "swallow {",
        "spit {",
        "gargle {",
        "expel {}",
    ] {
        assert!(holder.contains(verb), "missing {verb}");
    }

    // Authored availability (the cast is hand-written, so this is data).
    world.characters.get_mut(&sven).unwrap().sheet.frontbutt = Some(true);
    let with_frontbutt = render_prompt(&world, &sven, None, &env).unwrap();
    assert!(with_frontbutt.contains("slots: mouth, butt, frontbutt"));

    // The owner's own sheet is the only place a pocketed unit shows at all.
    apply_action(
        &mut world,
        &sven,
        "pocket_item",
        &json!({"item_id": "fzbn9", "slot": "mouth"}),
    )
    .unwrap();
    let pocketed = render_prompt(&world, &sven, None, &env).unwrap();
    assert_eq!(
        md_section(&pocketed, "you_hold").unwrap(),
        ["fzbn9 wet herring (in your mouth)"]
    );
    // Nobody else's sheet mentions it — that is the entire point.
    let watcher = render_prompt(&world, &actor("cb947"), None, &env).unwrap();
    assert!(!watcher.contains("in your mouth"));
}

#[test]
fn a_moved_character_gets_a_freshly_resolved_prompt_location() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    // Seed prose is retained for backwards-compatible data loading, but it is
    // no longer authoritative when an area map is present.
    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .sheet
        .location_description = "an intentionally stale seed description".to_string();

    assert_eq!(
        sheet(&world, "sv3n1", &env)["you_are"]["location_description"],
        "The Gradine"
    );
    world.characters.get_mut(&sven).unwrap().state.position_m = Vec3::new(0.0, 0.91, 60.0);
    assert_eq!(
        sheet(&world, "sv3n1", &env)["you_are"]["location_description"],
        "Inside the Lanthorn (Great Church of Saint Ambrelle)"
    );
}

/// 2. `test_player_starts_visible_can_leave_range_and_never_gets_a_prompt`
#[test]
fn player_starts_visible_can_leave_range_and_never_gets_a_prompt() {
    let env = prompt_env();
    let mut world = seed_world();
    let player = actor("player");

    let visible = |world: &cathedral_sim::World| -> bool {
        sheet(world, "sv3n1", &env)["you_see"]["people"]
            .as_array()
            .unwrap()
            .iter()
            .any(|person| person["id"] == "player")
    };

    assert!(visible(&world));
    world.characters.get_mut(&player).unwrap().state.position_m = Vec3::new(0.0, 0.91, 68.0);
    assert!(!visible(&world));
    world.characters.get_mut(&player).unwrap().state.position_m = Vec3::new(-2.0, 0.91, 113.0);
    assert!(visible(&world));

    // The human is never renderable, at any distance.
    let error = render_prompt(&world, &player, None, &env).unwrap_err();
    assert_eq!(
        error.message,
        "the human-controlled player must never receive an LLM prompt"
    );
}

/// 3. `test_offered_to_you_is_actionable_only_within_four_metres`
#[test]
fn offered_to_you_is_actionable_only_within_four_metres() {
    let env = prompt_env();
    let mut world = seed_world();

    apply_action(
        &mut world,
        &actor("k0fb1"),
        "offer_item",
        &json!({"item_id": "c0prs", "target": "sv3n1"}),
    )
    .unwrap();

    assert!(sheet(&world, "sv3n1", &env).get("offered_to_you").is_some());

    world
        .characters
        .get_mut(&actor("sv3n1"))
        .unwrap()
        .state
        .position_m = Vec3::new(-20.0, 0.91, 114.0);

    // Out of the 4 m interaction radius: the KEY disappears, it is not empty.
    assert!(sheet(&world, "sv3n1", &env).get("offered_to_you").is_none());
    // The giver's own section is not distance-filtered at all.
    assert!(sheet(&world, "k0fb1", &env).get("you_offer").is_some());
}

/// 4. `test_render_and_drain_moves_old_events_to_prompt`
#[test]
fn render_and_drain_moves_old_events_to_prompt() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");
    {
        let state = &mut world.characters.get_mut(&sven).unwrap().state;
        state.inbox = vec!["first".into(), "second".into()];
        state.pending_history = vec!["first".into(), "second".into()];
        state.recent_history = vec![r#"You said aloud: "earlier""#.into()];
    }

    let (prompt, presented) = render_prompt_and_drain(&mut world, &sven, &env).unwrap();

    assert_eq!(
        md_section(&prompt, "since_your_last_turn").unwrap(),
        ["first", "second"]
    );
    assert_eq!(
        md_section(&prompt, "recent_history").unwrap(),
        [r#"You said aloud: "earlier""#]
    );
    assert_eq!(presented, ["first", "second"]);

    let sven_character = &world.characters[&sven];
    assert!(sven_character.inbox().is_empty());
    assert!(sven_character.pending_history().is_empty());
    // Graduation waits for the turn to complete, so a failed turn can re-present
    // the same lines as new instead of duplicating them into recent_history.
    assert_eq!(
        sven_character.recent_history(),
        [r#"You said aloud: "earlier""#]
    );

    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .absorb_presented_history(&presented);
    assert_eq!(
        world.characters[&sven].recent_history(),
        [r#"You said aloud: "earlier""#, "first", "second"]
    );
}

/// 5. `test_failed_prompt_render_restores_drained_events`
#[test]
fn failed_prompt_render_restores_drained_events() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");
    {
        let character = world.characters.get_mut(&sven).unwrap();
        character.state.inbox = vec!["must survive".into()];
        character.state.pending_history = vec!["must survive".into()];
        character.sheet.control = Control::Player;
    }

    let error = render_prompt_and_drain(&mut world, &sven, &env).unwrap_err();
    assert_eq!(
        error.message,
        "the human-controlled player must never receive an LLM prompt"
    );

    let character = &world.characters[&sven];
    assert_eq!(character.inbox(), ["must survive"]);
    assert_eq!(character.pending_history(), ["must survive"]);
    assert!(character.recent_history().is_empty());
}

/// The restore is a PREPEND: anything that arrived while the render failed stays
/// behind the lines it never got to present (`prompt.py:257-260`).
#[test]
fn a_failed_render_restores_by_prepending() {
    let env = prompt_env();
    let mut world = seed_world();
    let ghost = ActorId::from_raw("nobody");
    assert!(render_prompt_and_drain(&mut world, &ghost, &env).is_err());

    // With a real actor: drain, fail, and observe ordering against a line that
    // landed after the drain. The only in-Rust render failure is the control
    // check, so flip it mid-flight by seeding a player-controlled actor.
    let sven = actor("sv3n1");
    {
        let character = world.characters.get_mut(&sven).unwrap();
        character.state.inbox = vec!["old".into()];
        character.state.pending_history = vec!["old".into()];
        character.sheet.control = Control::Player;
    }
    assert!(render_prompt_and_drain(&mut world, &sven, &env).is_err());
    let character = world.characters.get_mut(&sven).unwrap();
    character.sheet.control = Control::Llm;
    character.notify_percept("new");

    assert_eq!(world.characters[&sven].inbox(), ["old", "new"]);
    assert_eq!(world.characters[&sven].pending_history(), ["old", "new"]);
}

/// 6. `test_prompt_distinguishes_hearing_from_a_conversational_turn`
#[test]
fn prompt_distinguishes_hearing_from_a_conversational_turn() {
    let env = prompt_env();
    let world = seed_world();
    let rendered = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    let compacted = compact(&rendered);

    for sentence in [
        "Speech in your history is what you could hear, not necessarily speech addressed to you.",
        "whether the speaker is talking to you, to the group, or to somebody else",
        "Do not answer merely to announce that you are not the named person.",
        r#"Questions to "anyone", "everyone", or the group are open to relevant answers."#,
    ] {
        assert!(compacted.contains(sentence), "missing: {sentence}");
    }
}

#[test]
fn prompt_treats_player_speech_as_noisy_stt_without_correcting_the_player() {
    let env = prompt_env();
    let world = seed_world();
    let compacted = compact(&render_prompt(&world, &actor("sv3n1"), None, &env).unwrap());

    for sentence in [
        "Speech from the player (id player) comes from imperfect automatic speech-to-text",
        "silently infer the player's likely meaning",
        r#"if the transcript says "pill rack" but the context clearly supports "peel rack""#,
        "Do not correct or lecture the player about a likely transcription error",
        "If two materially different meanings remain plausible, ask one short, natural clarification question.",
    ] {
        assert!(compacted.contains(sentence), "missing: {sentence}");
    }
}

/// 7. `test_prompt_gives_contrastive_audience_examples_and_general_wait_rule`
#[test]
fn prompt_gives_contrastive_audience_examples_and_general_wait_rule() {
    let env = prompt_env();
    let world = seed_world();
    let compacted = compact(&render_prompt(&world, &actor("sv3n1"), None, &env).unwrap());

    for sentence in [
        r#"if Ilse hears "Sven, do you have fish?", Ilse normally uses `wait {}` alone."#,
        r#"If Sven hears "Sven, do you have fish?", Sven answers if he can."#,
        "If Ilse is alone with the speaker and hears them ask for Sven",
        r#"After "Does anyone have fish?", answer only if you have a relevant answer"#,
        "nothing useful and socially appropriate for you to do, even if you just overheard something new.",
    ] {
        assert!(compacted.contains(sentence), "missing: {sentence}");
    }
}

/// 8. `test_wait_rule_sound_exemption_tracks_sounds_enabled` — extended per
///    prompt.md §8: the make_sound example line tracks the flag too, and the
///    placeholder tokens never survive into either variant.
#[test]
fn wait_rule_sound_exemption_and_example_track_sounds_enabled() {
    let env = prompt_env();
    let mut world = seed_world();

    let rendered = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    let compacted = compact(&rendered);
    assert!(compacted.contains("is a social act, not background"));
    assert!(!compacted.contains("__SOUND_WAIT_EXEMPTION__"));
    assert!(!compacted.contains("__MAKE_SOUND_EXAMPLE__"));
    // The catalog's emittable ids, in catalog order.
    assert_eq!(
        rendered
            .lines()
            .find(|line| line.starts_with("make_sound ")),
        Some(
            r#"make_sound {"sound": "fart"}                         # Deliberately make a bodily noise everyone within earshot perceives; sounds: fart, gulp, spit, soft_report"#
        )
    );

    world.sounds_enabled = false;
    let rendered = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    let compacted = compact(&rendered);
    assert!(!compacted.contains("is a social act"));
    assert!(!compacted.contains("__SOUND_WAIT_EXEMPTION__"));
    assert!(!compacted.contains("__MAKE_SOUND_EXAMPLE__"));
    assert!(!rendered.contains("make_sound"));
    // Removing the placeholder must leave the next example line intact.
    assert!(rendered.contains("eat {\"item_id\": \"fzbn9\"}"));
    assert!(rendered.contains("\nset_goal {\"goal\": \"Eat fish\"}\n"));
}

/// The markers FakeCognition parses must keep their shape (R4): a renderer
/// drift that lost either would break the flagship offline e2e silently.
#[test]
fn the_sheet_carries_the_markers_the_fake_cognition_reads() {
    let env = prompt_env();
    let world = seed_world();
    let rendered = render_prompt(&world, &actor("k0fb1"), None, &env).unwrap();
    assert_eq!(cathedral_sim::fake::sheet_name(&rendered), Some("Ilse"));
    assert!(md_section(&rendered, "since_your_last_turn").is_some());
    assert_eq!(rendered.matches("**you** — ").count(), 1);
    assert_eq!(rendered.matches("**since_your_last_turn**").count(), 1);
}

/// 11/12 (SchedulerTests, re-hosted): the prompt snapshots the inbox at drain
/// time, and a failed turn re-queues the drained percepts as new — one line is
/// never in `since_your_last_turn` and `recent_history` at once, and graduates
/// exactly once.
#[test]
fn a_failed_turn_requeues_percepts_without_duplication() {
    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");
    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .notify_percept(r#"Conny said to you: "Fresh fish!""#);

    // Turn 1 drains…
    let (prompt, presented) = render_prompt_and_drain(&mut world, &sven, &env).unwrap();
    assert_eq!(
        md_section(&prompt, "since_your_last_turn").unwrap(),
        [r#"Conny said to you: "Fresh fish!""#]
    );
    // The empty-history sentinel renders inline, not as a bullet.
    assert!(
        prompt.contains("**recent_history** — nothing yet"),
        "{prompt}"
    );

    // …an event arrives while the completion is in flight…
    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .notify_percept("[You heard a big fart!]");

    // …and the provider fails: the scheduler pushes both lists back onto the
    // FRONT (scheduler.py:228-229), which is what the caller must do.
    {
        let state = &mut world.characters.get_mut(&sven).unwrap().state;
        let mut inbox = presented.clone();
        inbox.append(&mut state.inbox);
        state.inbox = inbox;
        let mut pending = presented.clone();
        pending.append(&mut state.pending_history);
        state.pending_history = pending;
    }

    // The retry shows the percept as new again, and NOT in recent_history.
    let (retry, presented) = render_prompt_and_drain(&mut world, &sven, &env).unwrap();
    assert_eq!(
        md_section(&retry, "since_your_last_turn").unwrap(),
        [
            r#"Conny said to you: "Fresh fish!""#,
            "[You heard a big fart!]"
        ]
    );
    assert!(
        retry.contains("**recent_history** — nothing yet"),
        "{retry}"
    );

    // After the successful retry each line graduates exactly once.
    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .absorb_presented_history(&presented);
    let character = &world.characters[&sven];
    assert_eq!(
        character.recent_history(),
        [
            r#"Conny said to you: "Fresh fish!""#,
            "[You heard a big fart!]"
        ]
    );
    assert!(character.pending_history().is_empty());
    assert!(character.inbox().is_empty());
}

/// A `you_hold` id that no longer resolves is skipped, and the key stays `[]`
/// rather than disappearing (unlike `you_offer`).
#[test]
fn you_hold_is_always_present_and_skips_dangling_ids() {
    let env = prompt_env();
    let mut world = seed_world();
    assert_eq!(sheet(&world, "cb947", &env)["you_hold"], json!([]));

    world
        .characters
        .get_mut(&actor("cb947"))
        .unwrap()
        .state
        .holds = vec![ItemId::from_raw("ghost")];
    assert_eq!(sheet(&world, "cb947", &env)["you_hold"], json!([]));
}

#[test]
fn lore_profiles_are_structured_but_extended_lore_is_not_paid_every_turn() {
    let env = prompt_env();
    let mut world = seed_world();
    world
        .characters
        .get_mut(&actor("sv3n1"))
        .unwrap()
        .sheet
        .lore = Some(LoreProfile {
        significance: cathedral_sim::Significance::Major,
        planning_ward: cathedral_sim::PlanningWard::Cinder,
        age: 19,
        gender: "m".into(),
        occupation_id: Some("smith".into()),
        occupation_display: Some("Smith".into()),
        title: Some("Blacksmith".into()),
        rank: Some("apprentice".into()),
        faction_role: None,
        illegal_activity: None,
        district: "Cinder Row".into(),
        father: None,
        mother: None,
        children: vec![actor("k0fb1")],
        circumstances: vec!["recent_migrant".into()],
        conditions: vec!["singed eyebrows".into()],
        home: Some("a house in the Cinder Ward, off Cinder Row".into()),
        home_point_m: None,
        core_character_description: "The prompt uses back_story for this.".into(),
        extended_character_description: "SECRET EXTENDED DETAIL".into(),
        curiosity: None,
        generated: false,
        generated_routine: None,
    });

    let rendered = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    let sheet = sheet(&world, "sv3n1", &env);
    assert_eq!(sheet["lore_profile"]["age"], 19);
    assert_eq!(sheet["lore_profile"]["occupation"], "Smith");
    assert_eq!(sheet["lore_profile"]["rank"], "apprentice");
    assert!(sheet["lore_profile"].get("significance").is_none());
    assert!(sheet["lore_profile"].get("planning_ward").is_none());
    // The internal occupation id never reaches the model's data.
    assert!(sheet["lore_profile"].get("occupation_id").is_none());
    assert_eq!(
        sheet["lore_profile"]["circumstances"],
        json!(["recent_migrant"])
    );
    assert_eq!(
        sheet["lore_profile"]["children"][0],
        json!({"id": "k0fb1", "name": "Ilse"})
    );
    assert_eq!(
        sheet["lore_profile"]["conditions"],
        json!(["singed eyebrows"])
    );
    // …and the markdown folds it into the `**you**` line — the baked home
    // included, so "Where do you live?" is grounded (see `homes.rs`).
    assert!(
        rendered.contains(
            "**you** — Sven, 19, male — Blacksmith (Smith, apprentice) of Cinder Row. \
             Home: a house in the Cinder Ward, off Cinder Row. \
             Family: children: Ilse (id k0fb1). Circumstances: recent_migrant. \
             Conditions: singed eyebrows."
        ),
        "{rendered}"
    );
    assert!(!rendered.contains("SECRET EXTENDED DETAIL"));
}

/// The `Home:` sentence carries the wayfinding handle the seed mints for the
/// actor's own door — `(go_to pl_…)` — and it is the same handle
/// `places_you_know` lists as their house, so walking home is one `go_to`
/// straight off the `**you**` line.
#[test]
fn the_home_line_carries_its_wayfinding_handle_when_registered() {
    use cathedral_sim::PlaceRegistry;

    let env = prompt_env();
    let mut world = seed_world();

    let mut registry = PlaceRegistry::default();
    let home_id = registry.add_home(&actor("sv3n1"), "Sven", Vec3::new(1.0, 0.91, 2.0));
    world.places = registry;
    {
        let sven = world.characters.get_mut(&actor("sv3n1")).unwrap();
        sven.state.places_known.insert(home_id.clone());
        sven.sheet.lore = Some(LoreProfile {
            significance: cathedral_sim::Significance::Major,
            planning_ward: cathedral_sim::PlanningWard::Cinder,
            age: 19,
            gender: "m".into(),
            occupation_id: Some("smith".into()),
            occupation_display: Some("Smith".into()),
            title: Some("Blacksmith".into()),
            rank: None,
            faction_role: None,
            illegal_activity: None,
            district: "Cinder Row".into(),
            father: None,
            mother: None,
            children: Vec::new(),
            circumstances: Vec::new(),
            conditions: Vec::new(),
            home: Some("a house in the Cinder Ward, off Cinder Row".into()),
            home_point_m: None,
            core_character_description: String::new(),
            extended_character_description: String::new(),
            curiosity: None,
            generated: false,
            generated_routine: None,
        });
    }

    let rendered = render_prompt(&world, &actor("sv3n1"), None, &env).unwrap();
    assert!(
        rendered.contains(&format!(
            "Home: a house in the Cinder Ward, off Cinder Row (go_to {home_id})."
        )),
        "{rendered}"
    );
    assert!(
        rendered.contains(&format!("{home_id} — Sven's house")),
        "the Home handle must be the places_you_know house entry: {rendered}"
    );
}

/// M5: `places_you_know` renders the actor's held handles — sorted by name so
/// the list reads the same turn after turn — and an empty set renders as an
/// empty list, never an omitted key.
#[test]
fn places_you_know_renders_the_held_handles_sorted_by_name() {
    use cathedral_sim::{NavData, PlaceRegistry};

    let env = prompt_env();
    let mut world = seed_world();
    assert_eq!(
        sheet(&world, "sv3n1", &env)["places_you_know"],
        json!([]),
        "no registry, no handles: an honest empty list"
    );

    // A compact graph and registry — the line nav from the module tests.
    let (w, h) = (60usize, 10usize);
    let bitset = vec![0xFF_u8; (w * h).div_ceil(8)];
    let nav_json = format!(
        r#"{{
          "schema_version": 1,
          "grid": {{"x0": -5.0, "z0": -5.0, "cell_m": 1.0, "w": {w}, "h": {h},
                    "agent_radius_m": 0.35, "bitset_file": "x.bin",
                    "bitset_bits": {bits}, "bitset_sha256": ""}},
          "nodes": [[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [30.0, 0.0]],
          "edges": [[0, 1, 2.0], [1, 2, 2.0], [2, 3, 2.0]],
          "places": [{{"name": "a", "node": 0, "kind": "place"}},
                     {{"name": "b", "node": 3, "kind": "place"}}],
          "sites": [],
          "doors": [],
          "reference": {{"forecourt": 0}}
        }}"#,
        bits = w * h
    );
    let nav = NavData::from_parts(&nav_json, &bitset).unwrap();
    let registry_json = r#"{
        "schema_version": 1,
        "places": [
            {"id": "pl_zz01", "name": "The Wickmarket", "node": 0, "kind": "major", "ward": "wick"},
            {"id": "pl_aa01", "name": "Ford Well", "node": 3, "kind": "landmark", "ward": "fabric"}
        ],
        "wards": [
            {"id": "pl_mm01", "ward": "reed", "name": "Reed Ward", "node": 1}
        ]
    }"#;
    world.places = PlaceRegistry::from_json(registry_json, &nav).unwrap();
    {
        let sven = world.characters.get_mut(&actor("sv3n1")).unwrap();
        for id in ["pl_zz01", "pl_aa01", "pl_mm01", "pl_gone"] {
            sven.state
                .places_known
                .insert(cathedral_sim::PlaceId::from_raw(id));
        }
    }

    let rendered = sheet(&world, "sv3n1", &env);
    assert_eq!(
        rendered["places_you_know"],
        json!([
            {"place_id": "pl_aa01", "name": "Ford Well"},
            {"place_id": "pl_mm01", "name": "Reed Ward"},
            {"place_id": "pl_zz01", "name": "The Wickmarket"}
        ]),
        "sorted by name, dangling handles skipped, place_id (not id) as the key"
    );
    // Nobody else's sheet gains a handle from Sven's knowledge.
    assert_eq!(sheet(&world, "cb947", &env)["places_you_know"], json!([]));
}

/// M5: every `you_see` person carries `moving` — `!is_settled()`, the novelty
/// gate's own threshold — and the offer sections stay `moving`-free.
#[test]
fn you_see_people_carry_the_moving_flag() {
    use cathedral_sim::Movement;

    let env = prompt_env();
    let mut world = seed_world();
    // Conny walks; Ilse stands.
    world
        .characters
        .get_mut(&actor("cb947"))
        .unwrap()
        .state
        .movement = Some(Movement {
        path: vec![Vec3::new(50.0, 0.91, 0.0)],
        speed: 1.8,
        gait_phase: 0.0,
        patrol: None,
        exact_local: false,
        choke_wait: 0.0,
    });

    let rendered = sheet(&world, "sv3n1", &env);
    let people = rendered["you_see"]["people"].as_array().unwrap();
    let moving: Vec<(&str, bool)> = people
        .iter()
        .map(|p| (p["id"].as_str().unwrap(), p["moving"].as_bool().unwrap()))
        .collect();
    assert_eq!(
        moving,
        [("cb947", true), ("k0fb1", false), ("player", false)],
        "a man crossing the square is moving; the ones who stand are not"
    );

    // The offer sections reuse the person shape but never the flag.
    apply_action(
        &mut world,
        &actor("sv3n1"),
        "offer_item",
        &json!({"item_id": "fzbn9", "target": "cb947"}),
    )
    .unwrap();
    let rendered = sheet(&world, "sv3n1", &env);
    let to = &rendered["you_offer"][0]["to"];
    assert!(
        to.get("moving").is_none(),
        "no moving flag in you_offer: {to}"
    );
}

/// The whole hunger loop closes on the sheet (`features/food_and_items/03_hunger.md`
/// §5): a famished actor's `Conditions:` line computes `famished`; after eating a
/// loaf the satiety lifts the gauge and the *next* sheet simply stops saying it —
/// no memory hygiene, the sheet is the truth. The authored `travel-worn`
/// condition rides through untouched.
#[test]
fn the_hunger_condition_computes_and_clears_when_the_actor_eats() {
    use cathedral_sim::{HUNGER_FAMISHED, HUNGER_HUNGRY};

    let env = prompt_env();
    let mut world = seed_world();
    let id = actor("sv3n1");

    // A lore-bearing actor with one authored bodily condition — the computed
    // drive word is appended after it, never in place of it.
    world.characters.get_mut(&id).unwrap().sheet.lore = Some(LoreProfile {
        significance: cathedral_sim::Significance::Major,
        planning_ward: cathedral_sim::PlanningWard::Cinder,
        age: 31,
        gender: "f".into(),
        occupation_id: Some("pilgrim".into()),
        occupation_display: Some("Pilgrim".into()),
        title: None,
        rank: None,
        faction_role: None,
        illegal_activity: None,
        district: "The Gradine".into(),
        father: None,
        mother: None,
        children: Vec::new(),
        circumstances: Vec::new(),
        conditions: vec!["travel-worn".into()],
        home: None,
        home_point_m: None,
        core_character_description: String::new(),
        extended_character_description: String::new(),
        curiosity: None,
        generated: false,
        generated_routine: None,
    });

    // Seed hungry: below FAMISHED, the sheet computes `famished` after the
    // authored condition.
    world.characters.get_mut(&id).unwrap().state.needs.hunger = HUNGER_FAMISHED - 5.0;
    let before = sheet(&world, "sv3n1", &env);
    assert_eq!(
        before["lore_profile"]["conditions"],
        json!(["travel-worn", "famished"]),
        "a famished actor's sheet computes the word after the authored condition"
    );

    // Give the actor a loaf and eat it — satiety 150 lifts the gauge clear
    // of both thresholds.
    let loaf = ItemId::from_raw("ld001");
    world.add_item(Item::new(loaf.clone(), "loaf"));
    world
        .characters
        .get_mut(&id)
        .unwrap()
        .state
        .holds
        .push(loaf.clone());
    apply_action(&mut world, &id, "eat", &json!({ "item_id": "ld001" })).unwrap();

    assert!(
        world.characters[&id].needs().hunger >= HUNGER_HUNGRY,
        "a loaf's satiety carries the gauge above HUNGER_HUNGRY"
    );
    let after = sheet(&world, "sv3n1", &env);
    assert_eq!(
        after["lore_profile"]["conditions"],
        json!(["travel-worn"]),
        "the fed actor's sheet drops the hunger word with no memory hygiene"
    );
}

/// A bound vendor's `you_sell` price list renders between `you_hold` and
/// `you_see`, priced off the catalog: plural `sparks` above one, singular
/// `spark` at exactly one — matching the purchase percept's `for 1 spark`
/// (`features/food_and_items/05_the_llm_seam.md` §3). An unbound actor never
/// shows the section at all, which is what keeps the frozen fixtures stable.
#[test]
fn a_bound_vendor_lists_you_sell_prices_off_the_catalog() {
    use cathedral_sim::VendorListing;

    let env = prompt_env();
    let mut world = seed_world();
    let id = actor("sv3n1");

    // Unbound: no section.
    let before = render_prompt(&world, &id, None, &env).unwrap();
    assert!(
        !before.contains("**you_sell**"),
        "an unbound actor has no price list"
    );
    assert_eq!(md_section(&before, "you_sell"), None);

    // The round binds a vendor by writing the catalog-priced listings onto the
    // sheet; the herring at one spark pins the singular unit word.
    world.characters.get_mut(&id).unwrap().state.you_sell = vec![
        VendorListing {
            name: "herring".into(),
            price_sparks: 1,
        },
        VendorListing {
            name: "loaf".into(),
            price_sparks: 2,
        },
    ];
    let after = render_prompt(&world, &id, None, &env).unwrap();
    assert!(
        after.contains("**you_sell** (your stall's prices):"),
        "the section renders with its note"
    );
    assert_eq!(
        md_section(&after, "you_sell"),
        Some(vec![
            "herring, 1 spark".to_string(),
            "loaf, 2 sparks".to_string(),
        ]),
        "prices come off the catalog, singular only at one spark"
    );

    // It sits between you_hold and you_see, where a vendor reads their board.
    let hold_at = after.find("**you_hold**").unwrap();
    let sell_at = after.find("**you_sell**").unwrap();
    let see_at = after.find("**you_see**").unwrap();
    assert!(
        hold_at < sell_at && sell_at < see_at,
        "you_sell is between you_hold and you_see"
    );
}

/// §8: a carriage status is body language the host reads off the snapshot,
/// never something the mind reads back off its sheet. Setting one must leave
/// both the rendered markdown and the structured sheet untouched — the reason
/// the golden fixtures stay byte-identical.
#[test]
fn carriage_statuses_never_enter_the_prompt() {
    use cathedral_sim::StatusKind;

    let env = prompt_env();
    let mut world = seed_world();
    let sven = actor("sv3n1");

    let before = render_prompt(&world, &sven, None, &env).unwrap();
    let before_sheet = sheet(&world, "sv3n1", &env);

    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .state
        .statuses
        .insert(StatusKind::Drunkenness, 0.8);
    world
        .characters
        .get_mut(&sven)
        .unwrap()
        .state
        .statuses
        .insert(StatusKind::Weariness, 0.6);

    let after = render_prompt(&world, &sven, None, &env).unwrap();
    assert_eq!(after, before, "a status changed the rendered prompt");
    assert_eq!(
        sheet(&world, "sv3n1", &env),
        before_sheet,
        "a status changed the structured sheet"
    );
    let lower = after.to_lowercase();
    assert!(
        !lower.contains("drunkenness"),
        "the prompt leaked drunkenness"
    );
    assert!(!lower.contains("weariness"), "the prompt leaked weariness");
}
