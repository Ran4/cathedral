use super::{
    board::{LINES, MEN, Match, Outcome, Place, Point, Point::*, Pos, Refusal, Side, Turn},
    street::{GAMES, Picture, TURNS},
    *,
};
use crate::clock::{Office, Weekday, WorldClock};

const STRINGS: &str = include_str!("../../../../assets/prompts/strings.toml");

fn strings() -> MerelsStrings {
    toml::from_str::<crate::prompt::PromptStrings>(STRINGS)
        .expect("the strings load")
        .merels
}

/// Another reading of the rules, that shares no code with [`board`]: the men
/// as letters on a strip of twenty-four, and every question answered by going
/// through the strokes one by one.
#[derive(Clone)]
struct Referee {
    board: [char; 24],
    hand: [u8; 2],
}

const MARK: [char; 2] = ['w', 'r'];

impl Referee {
    fn of(pos: &Pos) -> Self {
        Self {
            board: Point::ALL.map(|point| match pos.at(point) {
                Some(Side::White) => 'w',
                Some(Side::Red) => 'r',
                None => '.',
            }),
            hand: [pos.in_hand(Side::White), pos.in_hand(Side::Red)],
        }
    }

    fn milled(&self, point: usize) -> bool {
        LINES.iter().any(|line| {
            line.iter().any(|&p| p as usize == point)
                && line
                    .iter()
                    .all(|&p| self.board[p as usize] == self.board[point])
        })
    }

    fn beside(a: usize, b: usize) -> bool {
        LINES.iter().any(|&[p, q, r]| {
            [[p, q], [q, p], [q, r], [r, q]].contains(&[Point::ALL[a], Point::ALL[b]])
        })
    }

    /// Every turn there is, tried one after the other.
    fn turns(&self, side: usize) -> Vec<Turn> {
        let (me, other) = (MARK[side], MARK[1 - side]);
        let men = self.board.iter().filter(|&&man| man == me).count();
        let mut found = Vec::new();
        for from in (0..24).map(Some).chain([None]) {
            for to in 0..24 {
                if self.board[to] != '.' {
                    continue;
                }
                let mut next = self.clone();
                match from {
                    None if self.hand[side] > 0 => next.hand[side] -= 1,
                    Some(from)
                        if self.hand[side] == 0
                            && self.board[from] == me
                            && (men == 3 || Self::beside(from, to)) =>
                    {
                        next.board[from] = '.'
                    }
                    _ => continue,
                }
                next.board[to] = me;
                let theirs = |loose: bool| {
                    (0..24)
                        .filter(|&p| next.board[p] == other && !(loose && next.milled(p)))
                        .collect::<Vec<_>>()
                };
                let takes = match (next.milled(to), theirs(true)) {
                    (false, _) => vec![None],
                    (true, loose) if !loose.is_empty() => loose.into_iter().map(Some).collect(),
                    (true, _) => theirs(false).into_iter().map(Some).collect(),
                };
                found.extend(takes.into_iter().map(|take| Turn {
                    from: from.map(|p: usize| Point::ALL[p]),
                    to: Point::ALL[to],
                    take: take.map(|p| Point::ALL[p]),
                }));
            }
        }
        found
    }
}

fn sorted(mut turns: Vec<Turn>) -> Vec<Turn> {
    let place = |p: Option<Point>| p.map_or(99, |p| p as usize);
    turns.sort_by_key(|turn| (place(turn.from), turn.to as usize, place(turn.take)));
    turns
}

/// A position laid by hand, for the cases that take long to come to.
fn laid(white: &[Point], red: &[Point], turn: Side) -> Match {
    let mut game = Match::default();
    game.lay_out(white, red, turn);
    game
}

#[test]
fn every_point_lies_on_two_strokes_and_has_a_name_of_its_own() {
    for point in Point::ALL {
        assert_eq!(LINES.iter().filter(|line| line.contains(&point)).count(), 2);
        assert_eq!(Point::ALL[point as usize], point);
    }
    for [a, b, c] in LINES {
        let [a, b, c] = [a, b, c].map(Point::offset_m);
        for axis in 0..2 {
            assert!((a[axis] + c[axis] - 2. * b[axis]).abs() < 1e-12);
        }
    }
    let names: BTreeSet<String> = Point::ALL.map(Point::in_words).into();
    assert_eq!(names.len(), 24);
    assert_eq!(C4.in_words(), "the inner square's side towards the Cut");
}

/// Whole games, the one who answers against itself and against somebody who
/// plays anything that is allowed. Every turn that the code offers is one that
/// the referee allows, and the code offers all that there are.
#[test]
fn whole_games_are_played_by_the_rules_and_by_all_of_them() {
    let mut ends = BTreeMap::new();
    for round in 0..24_u64 {
        let mut game = Match::default();
        for i in 0..400 {
            if let Some(outcome) = game.outcome() {
                *ends.entry(format!("{outcome:?}")).or_insert(0) += 1;
                break;
            }
            let side = game.turn();
            assert_eq!(side, [Side::White, Side::Red][i % 2]);
            let turns = game.pos().turns(side);
            assert_eq!(
                sorted(turns.clone()),
                sorted(Referee::of(game.pos()).turns(side as usize)),
                "{round} {i} {:?}",
                game.pos()
            );
            let depth = if side == Side::Red {
                1 + (round % 3) as u8
            } else {
                1
            };
            let turn = if side == Side::White && round % 2 == 0 {
                turns[salt(&ActorId::from_raw("white"), &game) as usize % turns.len()]
            } else {
                mind::choose(&game, side, depth, round).expect("there is a turn")
            };
            assert!(turns.contains(&turn), "{turn:?}");
            game.play(side, turn).expect("it was offered");
            let men = |side| game.men().iter().skip(side as usize).step_by(2);
            for side in [Side::White, Side::Red] {
                let on = men(side).filter(|man| matches!(man, Place::On(_))).count();
                let hand = men(side).filter(|man| **man == Place::Hand).count();
                assert_eq!(on, usize::from(game.pos().on_board(side)));
                assert_eq!(hand, usize::from(game.pos().in_hand(side)));
            }
        }
    }
    let won = |side| {
        ends.get(&format!("{:?}", Outcome::Won(side)))
            .copied()
            .unwrap_or(0)
    };
    // Whoever thinks beats whoever does not.
    assert!(won(Side::Red) >= 12, "{ends:?}");
}

#[test]
fn the_same_person_plays_the_same_and_another_may_not() {
    let game = Picture { game: 0, stage: 1 }.replay();
    let first = mind::choose(&game, Side::White, 2, 7);
    assert_eq!(first, mind::choose(&game, Side::White, 2, 7));
    let bare = Match::default();
    let different: BTreeSet<_> = (0..20)
        .map(|salt| mind::choose(&bare, Side::White, 1, salt).unwrap().to)
        .collect();
    assert!(different.len() > 3, "{different:?}");
}

/// Who has two in a row does not overlook the third, and whoever can stop it
/// does.
#[test]
fn whoever_answers_closes_a_mill_and_stands_in_the_way_of_one() {
    let mut game = Match::default();
    for (side, to) in [(Side::White, A7), (Side::Red, F4), (Side::White, D7)] {
        game.step(side, None, to).unwrap();
    }
    for depth in 1..=3 {
        for salt in 0..8 {
            let turn = mind::choose(&game, Side::Red, depth, salt).unwrap();
            assert_eq!(turn.to, G7, "depth {depth}, salt {salt}");
        }
    }
    let mut game = Match::default();
    for (side, to) in [
        (Side::White, A7),
        (Side::Red, F4),
        (Side::White, G1),
        (Side::Red, F6),
        (Side::White, C3),
    ] {
        game.step(side, None, to).unwrap();
    }
    for depth in 1..=3 {
        let turn = mind::choose(&game, Side::Red, depth, 0).unwrap();
        assert_eq!((turn.to, turn.take.is_some()), (F2, true));
    }
}

#[test]
fn what_is_no_move_is_refused_and_leaves_the_stone_as_it_was() {
    let refused = |game: &Match, hand: Hand, why: Refusal| {
        let mut after = game.clone();
        let came = match hand {
            Hand::Lay(to) => after.step(Side::White, None, to),
            Hand::Move(from, to) => after.step(Side::White, Some(from), to),
            Hand::Take(point) => after.take(Side::White, point),
            Hand::Sweep => Ok(()),
        };
        assert_eq!(came, Err(why), "{hand:?}");
        assert_eq!(&after, game, "{hand:?}");
    };
    let mut laying = Match::default();
    laying.step(Side::White, None, A7).unwrap();
    refused(&laying, Hand::Lay(D7), Refusal::NotYourTurn);
    laying.step(Side::Red, None, F4).unwrap();
    refused(&laying, Hand::Lay(F4), Refusal::Occupied);
    refused(&laying, Hand::Lay(A7), Refusal::Occupied);
    refused(&laying, Hand::Move(A7, D7), Refusal::StillLaying);
    refused(&laying, Hand::Move(F4, F2), Refusal::NotYourMan);
    refused(&laying, Hand::Take(F4), Refusal::NoMill);
    refused(&laying, Hand::Take(A1), Refusal::NobodyThere);
    refused(&laying, Hand::Take(A7), Refusal::NobodyThere);

    // White has four, and can close the row by the bollard.
    let moving = laid(&[A7, D7, G4, C3], &[F4, F2, F6, B2, C5], Side::White);
    refused(&moving, Hand::Lay(G7), Refusal::NoneToLay);
    refused(&moving, Hand::Move(G4, A1), Refusal::NoLine);
    refused(&moving, Hand::Move(G4, F4), Refusal::Occupied);
    let mut owed = moving.clone();
    owed.step(Side::White, Some(G4), G7).unwrap();
    assert!(owed.owes() && owed.turn() == Side::White);
    refused(&owed, Hand::Move(C3, D3), Refusal::OwesATake);
    refused(&owed, Hand::Take(C3), Refusal::NobodyThere);
    // F6, F4 and F2 stand in a mill, B2 and C5 do not.
    refused(&owed, Hand::Take(F4), Refusal::InAMill);
    owed.take(Side::White, B2).unwrap();
    assert_eq!((owed.turn(), owed.pos().left(Side::Red)), (Side::Red, 4));

    // When all stand in mills, any may be taken.
    let mut all = laid(&[A7, D7, G4, C3], &[F4, F2, F6], Side::White);
    all.step(Side::White, Some(G4), G7).unwrap();
    all.take(Side::White, F4).unwrap();
    assert_eq!(all.outcome(), Some(Outcome::Won(Side::White)));
    refused(&all, Hand::Move(A7, A4), Refusal::Over);
}

#[test]
fn three_may_go_anywhere_and_whoever_is_shut_in_or_down_to_two_has_lost() {
    let mut three = laid(&[A7, D7, C3], &[F4, F2, B2, C5], Side::White);
    three.step(Side::White, Some(C3), G7).unwrap();
    three.take(Side::White, C5).unwrap();
    // Red is down to three now, and may go anywhere too.
    three.step(Side::Red, Some(B2), E3).unwrap();
    assert_eq!(three.outcome(), None);

    // White's four in the corner have nowhere to go.
    let mut shut = laid(&[A7, D7, A4, B4], &[G7, D6, A1, C4, B2, F6], Side::Red);
    shut.step(Side::Red, Some(F6), B6)
        .expect_err("no line goes there");
    shut.step(Side::Red, Some(D6), B6).unwrap();
    // D6 is open now.
    assert_eq!(shut.outcome(), None);
    shut.step(Side::White, Some(D7), D6).unwrap();
    let mut shut = laid(&[A7, D7, A4, B4], &[G7, D6, A1, C4, B2, B6, E3], Side::Red);
    shut.step(Side::Red, Some(E3), E4).unwrap();
    assert_eq!(shut.outcome(), Some(Outcome::Won(Side::Red)));
}

#[test]
fn a_position_that_comes_a_third_time_ends_the_game() {
    let mut game = laid(&[A7, G7, A1, G1], &[C5, E5, C3, E3], Side::White);
    let round = [
        (Side::White, A7, D7),
        (Side::Red, C5, D5),
        (Side::White, D7, A7),
        (Side::Red, D5, C5),
    ];
    for (i, (side, from, to)) in round.iter().cycle().take(8).enumerate() {
        assert_eq!(game.outcome(), None, "{i}");
        game.step(*side, Some(*from), *to).unwrap();
    }
    assert_eq!(game.outcome(), Some(Outcome::Nobody));
}

#[test]
fn the_streets_own_games_go_on_through_the_day_with_the_pebbles_to_move() {
    let mut pictures = Vec::new();
    for game in 0..GAMES.len() {
        for stage in 0..TURNS.len() {
            let lies = Picture { game, stage }.replay();
            assert_eq!((lies.turn(), lies.outcome()), (Side::White, None));
            assert!(!lies.owes());
            // Somebody can go on with it.
            assert!(!lies.pos().turns(Side::White).is_empty());
            let board = Referee::of(lies.pos()).board;
            assert!(!pictures.contains(&board), "{game} {stage}");
            pictures.push(board);
            if stage == 4 {
                let left = [Side::White, Side::Red].map(|side| lies.pos().left(side));
                assert!(left[0] + 2 <= left[1], "white must be behind at dusk");
            }
        }
    }
    assert_eq!(pictures.len(), 18);
    for (days, game) in [(-3, 0), (-2, 1), (-1, 2), (0, 0), (1, 1), (2, 2), (3, 0)] {
        for (seconds, stage) in [
            (-300.0, 0),
            (-0.01, 0),
            (0.0, 1),
            (749.99, 1),
            (750.0, 2),
            (1200.0, 3),
            (1650.0, 4),
            (2100.0, 5),
            (2549.99, 5),
            (2550.0, 5),
            (2850.0, 5),
            (3299.99, 5),
        ] {
            let clock = WorldClock::new(3600.0, Office::Dayspring, 2, 0.05);
            let time = clock.at(3600.0 * f64::from(days) + seconds);
            assert_eq!(Picture::due(time), Picture { game, stage }, "{time:?}");
        }
    }
}

/// The rules that people are given and the rules that the code keeps are the
/// same: what the code refuses, one of the rules forbids.
#[test]
fn every_refusal_has_its_rule_among_those_that_people_know() {
    let strings = strings();
    let all = [
        (Refusal::NotYourTurn, &strings.fair, "One turn each"),
        (Refusal::Over, &strings.end, "Lost:"),
        (Refusal::Occupied, &strings.lay, "any empty point"),
        (
            Refusal::NoneToLay,
            &strings.lay,
            "Over when all 18 are laid",
        ),
        (
            Refusal::StillLaying,
            &strings.slide,
            "not before all 18 are laid",
        ),
        (
            Refusal::NoLine,
            &strings.slide,
            "along a line, to the neighbouring point",
        ),
        (Refusal::NotYourMan, &strings.slide, "1 own man"),
        (
            Refusal::NoMill,
            &strings.apart,
            "No mill closed in this turn: nobody removed",
        ),
        (
            Refusal::InAMill,
            &strings.spare,
            "those that stand in no mill",
        ),
        (
            Refusal::OwesATake,
            &strings.mill,
            "the end of that same turn",
        ),
        (
            Refusal::NobodyThere,
            &strings.mill,
            "1 man of the other side",
        ),
    ];
    for (why, rule, words) in all {
        assert!(strings.rules().contains(&rule.as_str()), "{why:?}");
        assert!(rule.contains(words), "{why:?}: {rule}");
        // The player is never told the rule, only that there is one.
        assert!(!told(why).contains("mill") && !told(why).contains("line"));
    }
    assert!(strings.board.contains("24 points") && Point::ALL.len() == 24);
    assert!(
        strings
            .lay
            .contains("9 white pebbles, 9 red tiles. White first")
            && MEN == 9
    );
    assert!(
        strings
            .hop
            .contains("exactly 3 men left moves 1 of them to any empty point")
    );
    assert!(strings.end.contains("2 men left"));
    assert!(strings.end.contains("3rd time: nobody wins"));
}

// ------------------------------------------------------------ in a small world

fn time(day: i64, office: Office) -> WorldTime {
    WorldTime {
        day,
        fraction: office.start_fraction() + 0.01,
        office,
        weekday: Weekday::of_day(day),
    }
}

fn sheet(id: &str, at: Vec3, control: crate::Control) -> Character {
    let json = serde_json::json!({
        "id": id,
        "name": format!("Somebody {id}"),
        "control": control,
        "back_story": "",
        "location_description": "",
        "position_m": {"x": at.x, "y": at.y, "z": at.z},
    });
    Character::from_sheet(serde_json::from_value(json).expect("a sheet"))
}

fn off(x: f64) -> Vec3 {
    Vec3::new(STONE_XZ[0] + x, 0.91, STONE_XZ[1])
}

/// The player at the stone, a wool carrier within sight of it, and somebody
/// half the city away.
fn small_world() -> (World, ActorId) {
    let mut world = World::new();
    world.add_character(sheet("player", off(1.0), crate::Control::Player));
    world.add_character(sheet("p000r", off(8.0), crate::Control::Llm));
    world.add_character(sheet("far1d", off(300.0), crate::Control::Llm));
    world.current_time = Some(time(2, Office::HighWick));
    (world, ActorId::from_raw("player"))
}

fn put(world: &mut World, id: &str, at: Vec3) {
    let id = ActorId::from_raw(id);
    world.characters.get_mut(&id).unwrap().state.position_m = at;
}

fn lines(world: &World, id: &str, said: &[&str]) -> Vec<String> {
    let actor = &world.characters[&ActorId::from_raw(id)];
    sheet_lines(world, actor, said, &[], &strings())
}

#[test]
fn the_street_turns_its_picture_only_behind_the_players_back() {
    let (mut world, player) = small_world();
    let mut round = Round::new();
    let mut shown = |world: &mut World, at: f64, office: Office| {
        put(world, "player", off(at));
        world.current_time = Some(time(2, office));
        assert_eq!(tick(world, &mut round, &player, 0.0), None);
        world.merels.shown.unwrap().stage
    };
    // The first look is at what lies there, however near one is.
    assert_eq!(shown(&mut world, 1.0, Office::Dayspring), 1);
    assert_eq!(shown(&mut world, 1.0, Office::HighWick), 1);
    assert_eq!(shown(&mut world, 14.999, Office::HighWick), 1);
    assert_eq!(shown(&mut world, 15.0, Office::HighWick), 1);
    assert_eq!(shown(&mut world, 15.001, Office::HighWick), 2);
    assert_eq!(shown(&mut world, 1.0, Office::Lamplight), 2);
    assert_eq!(shown(&mut world, 40.0, Office::Lamplight), 4);
}

#[test]
fn the_player_goes_on_with_what_lies_there_and_can_sweep_it() {
    let (mut world, player) = small_world();
    tick(&mut world, &mut Round::new(), &player, 0.0);
    let before = world.merels.view().unwrap();
    assert_eq!(before.now, Now::Pebbles);

    // A try that is none changes nothing, and does not take the game over.
    let taken = before.men.iter().find_map(|man| match man {
        Place::On(point) => Some(*point),
        _ => None,
    });
    let came = play(&mut world, &player, Hand::Lay(taken.unwrap()), 0.0);
    assert!(came.said.is_err());
    assert_eq!(world.merels.view().unwrap(), before);
    assert!(!world.merels.is_the_players());

    // Nobody reaches it from afar.
    put(&mut world, "player", off(2.1));
    let came = play(&mut world, &player, Hand::Sweep, 0.0);
    assert_eq!(came.said.unwrap_err().code, ActionErrorCode::OutOfRange);

    put(&mut world, "player", off(1.0));
    let advised = mind::choose(&world.merels.lying().unwrap(), Side::White, 1, 0).unwrap();
    let hand = match advised.from {
        Some(from) => Hand::Move(from, advised.to),
        None => Hand::Lay(advised.to),
    };
    play(&mut world, &player, hand, 0.0).said.unwrap();
    assert!(world.merels.is_the_players());
    let after = world.merels.view().unwrap();
    let moved = after.men.iter().zip(&before.men).filter(|(a, b)| a != b);
    assert_eq!(moved.count(), 1);

    play(&mut world, &player, Hand::Sweep, 0.0).said.unwrap();
    let bare = world.merels.view().unwrap();
    assert_eq!((bare.men, bare.now), ([Place::Hand; 18], Now::Pebbles));

    // Nobody touches it for two days, and the street has its stone back.
    put(&mut world, "player", off(40.0));
    world.current_time = Some(time(3, Office::HighWick));
    tick(&mut world, &mut Round::new(), &player, 0.0);
    assert!(world.merels.is_the_players());
    world.current_time = Some(time(4, Office::HighWick));
    tick(&mut world, &mut Round::new(), &player, 0.0);
    assert!(!world.merels.is_the_players());
}

#[test]
fn only_whoever_is_at_the_stone_or_hears_of_the_game_has_its_rules() {
    let (mut world, player) = small_world();
    assert!(lines(&world, "p000r", &[]).is_empty(), "no clock has run");
    tick(&mut world, &mut Round::new(), &player, 0.0);
    let here = lines(&world, "p000r", &[]);
    assert!(!here.is_empty(), "the player stands at the stone");
    assert!(lines(&world, "far1d", &[]).is_empty());
    let asked = ["Somebody said to you: \"How does the game with the pebbles go?\""];
    let there = lines(&world, "far1d", &asked);
    // The rules are the same word for word, and only whoever sees the stone
    // knows how the men stand.
    assert_eq!(here[..9], strings().rules());
    assert_eq!(there[..9], strings().rules());
    assert!(
        here.iter()
            .any(|line| line.starts_with("On the stone now."))
    );
    assert!(
        !there
            .iter()
            .any(|line| line.starts_with("On the stone now."))
    );
    assert!(here.contains(&strings().regular) && !there.contains(&strings().regular));

    put(&mut world, "player", off(6.0));
    assert!(lines(&world, "p000r", &[]).is_empty(), "the player went on");
    let passing = ["Somebody said to you: \"Whose turn is it?\""];
    assert!(!lines(&world, "p000r", &passing).is_empty(), "by the stone");
    assert!(lines(&world, "far1d", &passing).is_empty(), "not elsewhere");
    // What one remembers having done is not talk of it.
    let did = ["You made a move with the red tiles on the board game."];
    assert!(lines(&world, "far1d", &did).is_empty());
}

#[test]
fn whoever_sees_a_move_that_is_none_is_told_why_and_not_too_often() {
    let (mut world, player) = small_world();
    play(&mut world, &player, Hand::Sweep, 0.0).said.unwrap();
    play(&mut world, &player, Hand::Lay(A7), 0.0).said.unwrap();
    let came = play(&mut world, &player, Hand::Lay(D7), 1.0);
    let carrier = ActorId::from_raw("p000r");
    assert_eq!(came.onlooker.as_ref(), Some(&carrier));
    let inbox = world.characters[&carrier].inbox().to_vec();
    assert_eq!(inbox.len(), 1);
    assert!(
        inbox[0].contains("before the tiles had answered"),
        "{inbox:?}"
    );
    // What they saw is all they are given, and no rule to go with it: which
    // one it broke, and how to say so, is for them to find.
    let line = lines(&world, "p000r", &[]).pop().unwrap();
    assert!(
        line.starts_with("Just now ") && line.ends_with("had answered. It did not count."),
        "{line}"
    );
    // Again at once: they have said what they had to say.
    assert_eq!(play(&mut world, &player, Hand::Lay(D7), 2.0).onlooker, None);
    assert!(
        play(&mut world, &player, Hand::Lay(D7), 40.0)
            .onlooker
            .is_some()
    );
    // A hand that slipped is not worth a word.
    world
        .merels
        .game
        .as_mut()
        .unwrap()
        .game
        .play(
            Side::Red,
            Turn {
                from: None,
                to: F4,
                take: None,
            },
        )
        .unwrap();
    let came = play(&mut world, &player, Hand::Lay(F4), 90.0);
    assert!(came.said.is_err() && came.onlooker.is_none());
}

/// What they see is enough to find out by themselves what was wrong: how far a
/// man went, and which tiles are free to take for a mill.
#[test]
fn whoever_sees_the_stone_has_what_they_need_to_explain_it() {
    let (mut world, player) = small_world();
    // The street's second score, with a mill to close at A1 and the tiles on
    // F2, F4 and F6 in another.
    world.current_time = Some(time(3, Office::Waning));
    tick(&mut world, &mut Round::new(), &player, 0.0);
    let has = |world: &World, words: &str| {
        let lines = lines(world, "p000r", &[]);
        assert!(
            lines.iter().any(|line| line.contains(words)),
            "{words}: {lines:?}"
        );
    };
    has(
        &world,
        "This game is in the second part, moving. It is the pebbles' turn.",
    );
    assert!(
        play(&mut world, &player, Hand::Move(D7, G4), 0.0)
            .said
            .is_err()
    );
    has(
        &world,
        "which is not the next point on any line from there. It did not count.",
    );

    play(&mut world, &player, Hand::Move(D1, A1), 0.0)
        .said
        .unwrap();
    let free = [G1, D2, E4, D3].map(Point::in_words).join("; ");
    let mut given = lines(&world, "p000r", &[]);
    given.retain(|line| line.contains("Free to take: "));
    assert!(
        given[0].ends_with(&format!("Free to take: {free}.")),
        "{given:?}"
    );
    assert!(play(&mut world, &player, Hand::Take(F6), 0.0).said.is_err());
    has(
        &world,
        "which stands in a mill, though others do not. It did not count.",
    );
}
