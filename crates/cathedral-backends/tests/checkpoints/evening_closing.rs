//! What the ale does over an evening at the Hungry Ox, and how the house shuts at two, with the
//! shipped cast, in both cities.
use super::evening::{before_the_bell, there, time, until};
use super::*;
use cathedral_sim::{
    character::StatusKind,
    evening::{
        self, EveningAct, EveningView,
        ale::{self, felt},
        closing::Candles,
        seats::{self, Act, seat},
    },
    music::{Company, Tune},
    round::ox_room,
};

fn id(who: &str) -> ActorId {
    ActorId::from_raw(who)
}

fn drinks(city: &mut City, what: &str) -> Vec<EngineMessage> {
    city.step(vec![EngineCommand::DebugEvening(format!("ale {what}"))])
}

fn hour(city: &City) -> Option<f64> {
    evening::hours(time(city))
}

/// Who says what in the messages of a poll.
fn speech(said: &[EngineMessage]) -> impl Iterator<Item = (&ActorId, Option<&ActorId>, &str)> {
    said.iter().filter_map(|message| match message {
        EngineMessage::Speech {
            speaker_id,
            target_id,
            text,
            ..
        } => Some((speaker_id, target_id.as_ref(), text.as_str())),
        _ => None,
    })
}

/// What the game was told last of the evening, if it was told anything in these messages.
fn told(said: &[EngineMessage]) -> Option<&EveningView> {
    let views = said.iter().filter_map(|message| match message {
        EngineMessage::Evening(view) => Some(&**view),
        _ => None,
    });
    views.last()
}

fn sits_at_the_long_table(city: &mut City) -> usize {
    let world = city.engine.world();
    let free = (0..9).find(|&k| seats::taken_by(world, k).is_none());
    let free = free.expect("there is room at the long table");
    let command = city.stand_at(seat(free).at);
    city.step(vec![command]);
    let said = city.press(EveningAct::Seats(Act::Sit(free)), seat(free).at);
    assert!(succeeded(&said, "evening"), "{said:?}");
    free
}

/// Somebody drinks from six in the evening until two: how it is with them by the hour, and when they are
/// sober again. A pot an hour makes merry and no more, small beer never counts, and nobody ever
/// has anything taken from them for it.
#[test]
fn a_whole_evening_of_ale() {
    let nobody = City::new(Office::Lamplight, FAR_CORNER);
    let carried = |city: &City| {
        let player = &city.engine.world().characters[&id(PLAYER)];
        (
            player.holds().len(),
            city.engine.world().custody.is_held(&id(PLAYER)),
        )
    };
    let before = carried(&nobody);
    let sways_from = ale::FELT;
    for (name, pots_an_hour, what, at_midnight, at_two) in [
        (
            "small beer, two an hour",
            2.0,
            "small",
            0.0..0.05,
            0.0..0.05,
        ),
        ("a pot every two hours", 0.5, "pot", 0.1..0.25, 0.0..0.2),
        ("a pot an hour", 1.0, "pot", 0.5..0.75, 0.6..0.9),
        ("three pots in two hours", 1.5, "pot", 0.85..1.01, 0.9..1.01),
    ] {
        let mut city = before_the_bell(FAR_CORNER);
        let player = id(PLAYER);
        let (mut drunk, mut pots) = (Vec::new(), 0.0);
        let (mut first, mut notices) = (None, Vec::new());
        while let Some(now) = hour(&city) {
            let said = if now * pots_an_hour >= pots {
                pots += 1.0;
                drinks(&mut city, what)
            } else {
                city.step(Vec::new())
            };
            if let Some((_, line)) = told(&said).and_then(|view| view.notice.clone())
                && notices.last() != Some(&line)
            {
                notices.push(line);
            }
            let much = felt(city.engine.world(), &player);
            if much >= sways_from && first.is_none() {
                first = Some(now);
            }
            if now >= drunk.len() as f64 {
                drunk.push(much);
            }
        }
        drunk.push(felt(city.engine.world(), &player));
        let mut until_sober = 0.0;
        while felt(city.engine.world(), &player) > 0.0 {
            city.step(Vec::new());
            until_sober += WALK_STEP / 150.0;
        }
        let hours: Vec<String> = drunk.iter().map(|much| format!("{much:.2}")).collect();
        println!(
            "ALE: {name}: 18 to 02 by the hour {}; felt from {:?}; sober {until_sober:.1} hours after that; {notices:?}",
            hours.join(" "),
            first.map(|hour| format!("{:.1}", 18.0 + hour)),
        );
        assert!(
            at_midnight.contains(&drunk[6]),
            "{name}: {} at midnight",
            drunk[6]
        );
        assert!(at_two.contains(&drunk[8]), "{name}: {} at two", drunk[8]);
        assert!(until_sober < 15.0, "{name}: {until_sober}");
        // It costs nothing, and no hand of the law is the heavier for it.
        assert_eq!(carried(&city), before, "{name}");
        let statuses = city.engine.world().characters[&player].statuses();
        assert!(
            !statuses
                .iter()
                .any(|(kind, _)| *kind == StatusKind::Drunkenness)
        );
    }
}

/// Those who sit there drink at their own pace: most are merry at midnight, somebody is drunk at two and
/// nobody lies under the table, they go and sit like it, and they have slept it off by noon. Children get
/// none of it.
#[test]
fn the_guests_get_merry_by_themselves() {
    let mut city = before_the_bell(FAR_CORNER);
    let drunk = |city: &City| -> Vec<(ActorId, f64)> {
        let world = city.engine.world();
        let all = world.characters.keys().filter(|who| felt(world, who) > 0.0);
        all.map(|who| (who.clone(), felt(world, who))).collect()
    };
    let mut most: f64 = 0.0;
    for at in [2.0, 4.0, 6.0, 7.9] {
        until(&mut city, at);
        let all = drunk(&city);
        let shown: Vec<String> = all
            .iter()
            .map(|(who, much)| format!("{who} {much:.2}"))
            .collect();
        println!("ALE: at {:04.1}: {}", (18.0 + at) % 24.0, shown.join(", "));
        for (who, much) in &all {
            let character = &city.engine.world().characters[who];
            assert!(ale::is_grown(city.engine.world(), who), "{who} is a child");
            let shows = character.statuses();
            let shows = shows
                .iter()
                .find(|(kind, _)| *kind == StatusKind::Drunkenness);
            let shows = shows.map_or(0.0, |(_, much)| *much);
            assert_eq!(
                shows > 0.0,
                *much >= ale::FELT + 0.02,
                "{who}: {much} shows as {shows}"
            );
            most = most.max(*much);
        }
    }
    assert!((0.45..0.95).contains(&most), "{most}");
    let late = drunk(&city);
    assert!(
        late.iter().filter(|(_, much)| *much >= ale::FELT).count() >= 2,
        "{late:?}"
    );
    for _ in 0..(10.5 * 150.0 / WALK_STEP) as usize {
        city.step(Vec::new());
    }
    assert!(drunk(&city).is_empty(), "{:?}", drunk(&city));
    for character in city.engine.world().characters.values() {
        let shows = character.statuses();
        assert!(
            !shows
                .iter()
                .any(|(kind, _)| *kind == StatusKind::Drunkenness),
            "{}",
            character.id()
        );
    }
}

/// Whoever is near sees how it is with the player, and is told so once for each step further. Without a
/// model they say something short themselves.
#[test]
fn people_see_it_on_the_player_and_say_something() {
    for model in [true, false] {
        let mut city = before_the_bell(FAR_CORNER);
        until(&mut city, 2.0);
        if !model {
            city.engine.close();
        }
        city.step_seconds = STEP;
        sits_at_the_long_table(&mut city);
        for _ in 0..(50.0 / STEP) as usize {
            city.step(Vec::new());
        }
        let player = id(PLAYER);
        for (much, sees, word) in [
            (0.35, 1, "has been drinking"),
            (0.55, 2, "is drunk"),
            (0.8, 3, "is very drunk"),
        ] {
            drinks(&mut city, &much.to_string());
            let asked = city.cognition.prompts().len();
            let (mut lines, mut words) = (Vec::new(), Vec::new());
            for _ in 0..(20.0 / STEP) as usize {
                let said = city.step(Vec::new());
                lines.extend(said.iter().filter_map(|message| match message {
                    EngineMessage::Diagnostic(line) if line.contains("sees that the player") => {
                        Some(line.clone())
                    }
                    _ => None,
                }));
                let to_player = speech(&said).filter(|(_, to, _)| *to == Some(&player));
                words.extend(to_player.map(|(who, _, text)| format!("{who}: {text}")));
            }
            println!("SEEN: model {model}, {much}: {lines:?} {words:?}");
            assert_eq!(lines.len(), 1, "{lines:?}");
            let company = seats::company(city.engine.world());
            assert!(!company.is_empty());
            for who in company {
                let brief = evening::briefing(city.engine.world(), who).unwrap();
                assert!(brief.contains(word), "{sees}: {brief}");
                assert!(!brief.contains("  "), "{brief}");
            }
            if model {
                let prompts = city.cognition.prompts();
                assert!(
                    prompts[asked..].iter().any(|prompt| prompt.contains(word)),
                    "{much}"
                );
            } else {
                assert!(!words.is_empty(), "nobody says anything at {much}");
            }
        }
    }
}

/// From half past one to a little after two, with the player at the long table.
struct Night {
    /// The hour of each, in the order in which they came.
    cried: Vec<(f64, String)>,
    good_night: Vec<(f64, ActorId, String)>,
    snuffed: Vec<(f64, Candles)>,
    tunes: Vec<(f64, Option<Tune>)>,
    notices: Vec<(f64, String)>,
    log: Vec<String>,
}

fn watch_it_shut(city: &mut City) -> Night {
    let mut night = Night {
        cried: Vec::new(),
        good_night: Vec::new(),
        snuffed: Vec::new(),
        tunes: Vec::new(),
        notices: Vec::new(),
        log: Vec::new(),
    };
    let player = id(PLAYER);
    let mut after = 0;
    while after < (6.0 / city.step_seconds) as usize {
        let said = city.step(Vec::new());
        let now = hour(city).unwrap_or_else(|| {
            after += 1;
            8.0
        });
        for (who, to, text) in speech(&said) {
            if to == Some(&player) {
                night.good_night.push((now, who.clone(), text.into()));
            } else if text.contains("ast round") {
                night.cried.push((now, format!("{who}: {text}")));
            }
        }
        if let Some(view) = told(&said) {
            for candles in Candles::ALL {
                let out = view.closing.is_out(candles);
                if out && !night.snuffed.iter().any(|(_, other)| *other == candles) {
                    night.snuffed.push((now, candles));
                }
            }
            if let Some((_, line)) = &view.notice
                && night.notices.last().is_none_or(|(_, last)| last != line)
            {
                night.notices.push((now, line.clone()));
            }
        }
        let tune = city
            .engine
            .world()
            .music
            .stage(Company::Ox)
            .playing()
            .map(|playing| playing.tune);
        if night.tunes.last().is_none_or(|(_, last)| *last != tune) {
            night.tunes.push((now, tune));
        }
        night
            .log
            .extend(said.iter().filter_map(|message| match message {
                EngineMessage::Diagnostic(line)
                    if line.starts_with("[evening]") || line.starts_with("[music]") =>
                {
                    Some(format!("{now:.3} {line}"))
                }
                _ => None,
            }));
    }
    night
}

fn show(name: &str, night: &Night) {
    println!("SHUT: {name}");
    for line in &night.log {
        println!("  {line}");
    }
    println!("  cried {:?}", night.cried);
    println!("  said to the player {:?}", night.good_night);
    println!("  out {:?}", night.snuffed);
    println!("  tunes {:?}", night.tunes);
    println!("  notices {:?}", night.notices);
}

/// The last round is called at half past one, the band plays its last tune and packs up, the candles go
/// out a group at a time and the ring over the long table last, those who sit with the player take
/// their leave, and at two the keeper shuts the house. With a model and without.
#[test]
fn the_house_shuts_at_two() {
    for model in [true, false] {
        let mut city = before_the_bell(FAR_CORNER);
        until(&mut city, 6.6);
        city.step_seconds = STEP;
        let seat = sits_at_the_long_table(&mut city);
        until(&mut city, 7.45);
        if !model {
            city.engine.close();
        }
        let company: Vec<ActorId> = seats::company(city.engine.world())
            .into_iter()
            .cloned()
            .collect();
        let guests = company.iter().filter(|who| {
            city.engine
                .world()
                .evening
                .place_by(evening::Part::Guests, who)
                .is_some()
        });
        let guests: Vec<ActorId> = guests.cloned().collect();
        println!("SHUT: in seat {seat} with {company:?}, and the guests among them are {guests:?}");
        assert!(!guests.is_empty());
        let night = watch_it_shut(&mut city);
        show(if model { "with a model" } else { "without" }, &night);

        let [(at, cry)] = &night.cried[..] else {
            panic!("the last round is called once");
        };
        assert!((7.5..7.52).contains(at), "{cry} at {at}");
        assert!(cry.starts_with("g5brt"), "{cry}");
        // The last tune, and then none.
        let last = night
            .tunes
            .iter()
            .rev()
            .find_map(|(at, tune)| tune.map(|tune| (*at, tune)));
        let (at, tune) = last.expect("a last tune");
        assert_eq!(tune, Tune::OneMoreTurn, "at {at}");
        assert!((7.5..7.6).contains(&at), "{at}");
        assert!(
            matches!(night.tunes.last(), Some((at, None)) if *at < 7.99),
            "{:?}",
            night.tunes
        );
        // Every group of candles, one after the other.
        let order: Vec<Candles> = night.snuffed.iter().map(|(_, candles)| *candles).collect();
        assert_eq!(order.len(), 5, "{order:?}");
        assert_eq!(order.last(), Some(&Candles::LongTable));
        let times: Vec<f64> = night.snuffed.iter().map(|(at, _)| *at).collect();
        assert!(times[0] > 7.6 && times[4] < 8.0, "{times:?}");
        let by_hand = night
            .log
            .iter()
            .filter(|line| line.contains("puts out the candles"))
            .count();
        assert!(by_hand >= 4, "only {by_hand} by hand");
        // Everybody who sat there with the player says good night, one at a time.
        for who in &guests {
            assert!(
                night
                    .good_night
                    .iter()
                    .any(|(at, speaker, _)| speaker == who && *at > 7.7),
                "{who} says nothing"
            );
        }
        // And they are out of the house, or on the way to the door.
        let world = city.engine.world();
        for (who, _) in world.evening.guests.all() {
            let at = world.characters[who].position_m();
            let still = ox_room::SEATS.iter().any(|spot| spot.at.distance(at) < 0.2);
            assert!(
                !still || world.characters[who].is_walking(),
                "{who} sits there still"
            );
        }
        // The keeper says that the house is shut, and so does the line on the screen.
        let keeper = night
            .good_night
            .iter()
            .any(|(at, who, text)| who.as_str() == "g5brt" && *at >= 8.0 && text.contains("shut"));
        assert!(keeper, "{:?}", night.good_night);
        assert!(
            night
                .notices
                .iter()
                .any(|(_, line)| line.contains("last round"))
        );
        assert!(
            night
                .notices
                .iter()
                .any(|(at, line)| *at >= 8.0 && line.contains("shut for the night"))
        );
    }
}

/// A save in the middle of it goes on from there: nothing is called or put out twice.
#[test]
fn the_last_hour_goes_on_after_a_save() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 7.0);
    city.step_seconds = STEP;
    sits_at_the_long_table(&mut city);
    until(&mut city, 7.8);
    let saved = city.capture();
    let mut again = City::restored(&saved, city.spatial_seq).expect("restores");
    assert!(again.engine.world().evening == city.engine.world().evening);
    let night = watch_it_shut(&mut again);
    show("after a load", &night);
    assert!(night.cried.is_empty(), "{:?}", night.cried);
    assert_eq!(night.snuffed.len(), 5);
    let times: Vec<f64> = night.snuffed.iter().map(|(at, _)| *at).collect();
    assert!(
        times.iter().filter(|at| **at < 7.81).count() >= 2,
        "{times:?}"
    );
    let shut = night
        .notices
        .iter()
        .filter(|(_, line)| line.contains("shut for the night"))
        .count();
    assert_eq!(shut, 1, "{:?}", night.notices);
}

/// With nobody there to see it the house shuts as well, also when an hour is gone in two seconds and a
/// half, and the player is told nothing of it. The candles are lit again at the Kindling.
#[test]
fn the_house_shuts_without_the_player_and_in_a_hurry() {
    for a_day in [3_600.0, 60.0] {
        let clock = WorldClock::new(a_day, Office::Lamplight, 1, 0.1);
        let mut city = City::build(
            EngineConfig {
                clock,
                ..config(Office::Lamplight)
            },
            &assets().seed,
            FAR_CORNER,
        );
        city.step_seconds = if a_day > 100.0 { WALK_STEP } else { STEP };
        until(&mut city, 7.4);
        let night = watch_it_shut(&mut city);
        show(&format!("with {a_day} seconds to a day"), &night);
        assert_eq!(night.snuffed.len(), 5);
        assert!(night.notices.is_empty(), "{:?}", night.notices);
        assert!(night.good_night.is_empty(), "{:?}", night.good_night);
        assert_eq!(there(&city).len(), 0);
        let mut out = true;
        while time(&city).fraction * 24.0 < 5.5 {
            let said = city.step(Vec::new());
            if let Some(view) = told(&said) {
                out = view.closing.is_out(Candles::LongTable);
            }
            let hour = time(&city).fraction * 24.0;
            if (2.5..4.9).contains(&hour) {
                assert!(out, "lit at {hour}");
            }
        }
        assert!(!out, "still dark at half past five");
    }
}

on_level_ground![the_house_shuts_at_two, the_guests_get_merry_by_themselves];
