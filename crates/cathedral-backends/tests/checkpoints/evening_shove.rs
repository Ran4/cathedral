//! Shoving the coin at the long board of the Hungry Ox, with the shipped cast, in both cities.
use super::*;
use cathedral_sim::evening::{
    EveningView,
    shove::{
        AT_THE_LINE, Act, OUT, Phase, Side, View, at_the_line,
        board::{Glide, STRENGTHS, Stroke, Worth, speed_of, worth},
    },
};

/// The city, with the last that the game was told of the evening.
struct Board {
    city: City,
    view: EveningView,
}

impl Board {
    /// The player stands at the head of the long board and looks along it, when the guests have sat down.
    fn new() -> Self {
        let mut city = before_the_bell(FAR_CORNER);
        until(&mut city, 2.0);
        city.step_seconds = STEP;
        let mut board = Self {
            city,
            view: EveningView::default(),
        };
        board.to_the_head();
        board
    }

    fn step(&mut self, commands: Vec<EngineCommand>) -> bool {
        let said = self.city.step(commands);
        for message in &said {
            if let EngineMessage::Evening(view) = message {
                self.view = (**view).clone();
            }
        }
        succeeded(&said, "evening")
    }

    fn to_the_head(&mut self) {
        let head = GAMES_STANDS[0];
        self.city.spatial_seq += 1;
        let player = ActorId::from_raw(PLAYER);
        let update = SpatialActorUpdate::new(player, head.at, Some(head.yaw()));
        self.step(vec![EngineCommand::SpatialUpdate {
            spatial_seq: self.city.spatial_seq,
            updates: vec![update],
        }]);
    }

    fn press(&mut self, act: Act) -> bool {
        self.city.spatial_seq += 1;
        self.step(vec![EngineCommand::PlayerEvening {
            request_id: "evening".into(),
            act: EveningAct::Shove(act),
            position_m: GAMES_STANDS[0].at,
            spatial_seq: self.city.spatial_seq,
        }])
    }

    fn shove(&self) -> &View {
        &self.view.shove
    }

    fn phase(&self) -> Option<Phase> {
        self.shove().with.as_ref().map(|(_, phase)| *phase)
    }

    /// Until the game has come so far. It gives how long that took.
    fn until(&mut self, phase: Phase) -> f64 {
        let began = self.city.now;
        while self.phase() != Some(phase) {
            self.step(Vec::new());
            assert!(
                self.city.now - began < 90.0,
                "{phase:?}: {:?}",
                self.shove()
            );
        }
        self.city.now - began
    }

    /// A player who knows the board tries for what is best, or for what is left.
    fn tries(&mut self) {
        let view = self.shove();
        let left = OUT - view.points.unwrap_or_default()[0];
        let other = view.coins[1].filter(|coin| !coin.over).map(|coin| coin.at);
        let wood = view.made.map_or(1.0, |made| made.stroke.wood);
        let best = (0..STRENGTHS).max_by_key(|&strength| {
            let stroke = Stroke {
                speed: speed_of(strength),
                way: 0.0,
                other,
                wood,
            };
            match worth(Glide::of(&stroke).ends()[0].unwrap()) {
                Worth::Bed(bed) if bed <= left => bed,
                _ => 0,
            }
        });
        let best = best.unwrap();
        while let Some(now) = self.shove().hand.filter(|now| *now != best) {
            let act = if now < best { Act::Harder } else { Act::Softer };
            assert!(self.press(act));
        }
        assert!(self.press(Act::Shove(Some(0.0))));
    }
}

/// One of the guests gets up and comes over, they shove by turns until somebody has 31, the loser is told of
/// the next round, and after a while the guest goes back to the table.
#[test]
fn a_game_at_the_long_board() {
    let mut board = Board::new();
    for chance in &board.view.chances {
        println!("SHOVE: {:?}: {}", chance.key, chance.line);
    }
    assert_eq!(board.shove().hand, Some(STRENGTHS / 2));
    // One for the exercise, and then with somebody.
    assert!(board.press(Act::Shove(None)));
    assert!(!board.press(Act::Shove(None)), "the first has not stopped");
    for _ in 0..(5.0 / STEP) as usize {
        board.step(Vec::new());
    }
    assert!(board.press(Act::Ask));
    let took = board.until(Phase::Players);
    let (with, _) = board.shove().with.clone().unwrap();
    println!("SHOVE: {with} was at the board after {took:.1} s");
    let world = board.city.engine.world();
    assert!(evening::ale::is_grown(world, &with));
    assert!(evening::is_there(world, &with));
    // They have stepped up to the line, and look over the board.
    let who = &world.characters[&with];
    assert!(
        who.position_m().distance(AT_THE_LINE.at) < 0.04,
        "{:?}",
        who.position_m()
    );
    assert!((who.facing_yaw() - AT_THE_LINE.yaw()).cos() > 0.99);
    assert_eq!(at_the_line(world), Some((&with, false)));
    let brief = evening::briefing(world, &with).expect("they know what they do");
    println!("SHOVE: {brief}");
    assert!(brief.contains("never for money"));
    let seat = world.evening.place_by(evening::Part::Guests, &with);
    let began = board.city.now;
    let mut strokes = [0, 0];
    let winner = loop {
        if let Some(Phase::Won(side)) = board.phase() {
            break side;
        }
        let before = board.shove().made.map(|made| made.count);
        if board.shove().hand.is_some() {
            board.tries();
            assert_eq!(board.shove().made.unwrap().by, Side::Player);
            let lines = board.view.chances.iter().map(|chance| chance.line.as_str());
            println!("SHOVE: {}", lines.collect::<Vec<_>>().join(" | "));
        } else {
            board.step(Vec::new());
        }
        let after = board.shove();
        if after.made.map(|made| made.count) != before {
            let theirs = after.made.unwrap().by == Side::Them;
            strokes[usize::from(theirs)] += 1;
        }
        let points = after.points.expect("they play");
        assert!(points.iter().all(|points| *points <= OUT), "{points:?}");
        assert!(board.city.now - began < 600.0, "{after:?}");
    };
    let points = board.shove().points.unwrap();
    println!(
        "SHOVE: {winner:?} has won, {points:?}, after {strokes:?} strokes and {:.0} s",
        board.city.now - began
    );
    assert!(points.contains(&OUT));
    let (_, told) = board.view.notice.clone().expect("the player is told");
    println!("SHOVE: {told}");
    assert!(told.contains("The next round is on"), "{told}");
    // Another one, and then the player says no more.
    assert!(board.press(Act::Ask));
    assert_eq!(board.shove().points, Some([0, 0]));
    let away = board.city.stand_at(seats::seat(0).at);
    board.step(vec![away]);
    let began = board.city.now;
    while board.phase().is_some() {
        board.step(Vec::new());
        assert!(board.city.now - began < 60.0, "they wait for ever");
    }
    let world = board.city.engine.world();
    assert_eq!(world.evening.place(&with), seat, "back to their table");
    let began = board.city.now;
    while !evening::is_there(board.city.engine.world(), &with) {
        board.step(Vec::new());
        assert!(board.city.now - began < 60.0, "they never sit down again");
    }
}

/// In the middle of a stroke the city is saved, and the loaded one has the same coins, and the same end.
#[test]
fn a_game_goes_on_after_a_save() {
    let mut board = Board::new();
    assert!(board.press(Act::Ask));
    board.until(Phase::Players);
    board.tries();
    board.step(Vec::new());
    let saved = board.city.capture();
    let mut city = City::restored(&saved, board.city.spatial_seq).expect("restores");
    city.step_seconds = STEP;
    assert!(city.engine.world().evening == board.city.engine.world().evening);
    let mut again = Board {
        city,
        view: EveningView::default(),
    };
    for board in [&mut board, &mut again] {
        board.to_the_head();
        board.until(Phase::DrawsBack);
        board.until(Phase::Players);
    }
    assert_eq!(board.shove().points, again.shove().points);
    assert_eq!(board.shove().coins, again.shove().coins);
}

/// Whoever sits near the player can offer to play. Ede Rook sees to it that nobody is cheated, and the young
/// ones do not play.
#[test]
fn a_guest_can_offer_to_play() {
    let mut city = before_the_bell(FAR_CORNER);
    until(&mut city, 2.0);
    let guests = there(&city).into_iter();
    let (own, guests): (Vec<_>, Vec<_>) =
        guests.partition(|(who, _)| OF_THE_HOUSE.contains(&who.as_str()));
    for (who, spot) in guests.iter().chain(&own) {
        let plays = |city: &City| {
            let offers = evening::offers(city.engine.world(), who);
            offers.iter().any(|offer| offer.what == "shove_the_coin")
        };
        let far = city.stand_at(FAR_CORNER);
        city.step(vec![far]);
        assert!(!plays(&city), "the player is nowhere near {who}");
        let near = city.stand_at(spot.at + Vec3::new(0.4, 0.0, 0.0));
        city.step(vec![near]);
        let of_the_house = own.iter().any(|(other, _)| other == who);
        assert_eq!(plays(&city), !of_the_house, "{who}");
    }
}

on_level_ground![
    a_game_at_the_long_board,
    a_game_goes_on_after_a_save,
    a_guest_can_offer_to_play
];
