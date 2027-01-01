use super::*;

fn scores() -> impl Iterator<Item = (Tune, Company, Score)> {
    let all = Tune::ALL.into_iter().flat_map(|tune| Company::ALL.map(|company| (tune, company)));
    all.map(|(tune, company)| (tune, company, Score::new(tune, company)))
}

/// Every hand goes from note to note without a jump, and never further than it can.
#[test]
fn no_hand_jumps_from_one_note_to_the_next() {
    const STEP: f32 = 1.0 / 60.0;
    for (tune, company, score) in scores() {
        let long = score.notes.seconds;
        assert!((f64::from(long) - tune.seconds()).abs() < 0.1, "{tune:?}");
        let look = |t: f32| {
            let [over, rests] = score.quill(t);
            let whole = [score.bow(t), score.bow_rests(t), score.stick(t), score.drum_rests(t)];
            let more = [over, rests, score.tap(t), score.sings(t), score.sway(t)];
            [whole.as_slice(), &more].concat()
        };
        let mut before = look(-1.0);
        let mut far = vec![0.0_f32; before.len()];
        for k in -60..((long + 1.0) / STEP) as i32 {
            let now = look(k as f32 * STEP);
            for (what, (a, b)) in before.iter().zip(&now).enumerate() {
                assert!(b.abs() <= 1.1, "{tune:?} {company:?} {what}: {b}");
                // The stick and the quill are quick. So is no bow.
                let most = [0.45, 0.06, 0.55, 0.06, 0.55, 0.06, 0.55, 0.06, 0.15][what];
                assert!((a - b).abs() < most, "{tune:?} {company:?} {what}: {a} to {b}");
                far[what] += (a - b).abs();
            }
            before = now;
        }
        // Whoever has notes moves with them. She may sing from one end to the other.
        let hands = [
            (0, &score.bowed, 4.0),
            (2, &score.drum, 4.0),
            (4, &score.plucked, 4.0),
            (6, &score.shakes, 4.0),
            (7, &score.sung, 1.9),
        ];
        for (what, strokes, least) in hands {
            let plays = !strokes.0.is_empty();
            assert!(far[what] > least || !plays, "{tune:?}: {what} moves {}", far[what]);
        }
    }
}

/// The stick is down when the drum is heard, and the hand when the timbrel rings, and up in between.
#[test]
fn what_strikes_is_down_on_every_beat() {
    for (tune, _, score) in scores().filter(|(_, company, _)| *company == Company::Ox) {
        let hands: [(&Strokes, &dyn Fn(f32) -> f32); 2] =
            [(&score.drum, &|t| score.stick(t)), (&score.shakes, &|t| score.tap(t))];
        for (strokes, high) in hands {
            // The two slow ones have hardly any.
            let slow = matches!(tune, Tune::RainOnTheReeds | Tune::ThreeNotesForTheLamplighter);
            if !slow {
                assert!(strokes.0.len() > 20, "{tune:?}: {}", strokes.0.len());
            }
            for pair in strokes.0.windows(2) {
                assert!(high(pair[0].at) < 0.05, "{tune:?} at {}", pair[0].at);
                // Two at almost the same time are one stroke of the arm.
                if pair[1].at - pair[0].at < 0.15 {
                    continue;
                }
                let between = high((pair[0].at + pair[1].at) / 2.0);
                assert!(between > 0.1, "{tune:?} after {}: {between}", pair[0].at);
            }
        }
    }
}

/// The crank stops where the next tune begins with it, also when this one is broken off.
#[test]
fn the_wheel_goes_round_whole() {
    let score = Arc::new(Score::new(Tune::RainOnTheReeds, Company::Wheel));
    let whole = |t: f32| {
        let round = score.crank(t) / std::f32::consts::TAU;
        (round - round.round()).abs() < 0.01
    };
    assert!(whole(score.notes.seconds + 5.0));
    let mut piece = Piece {
        tune: Tune::RainOnTheReeds,
        began: 100.0,
        since: 100.0,
        cut: None,
        score: score.clone(),
    };
    assert!(!piece.is_on(98.0) && piece.is_on(99.5) && piece.is_on(130.0));
    piece.cut = Some(130.3);
    assert!(!piece.is_on(130.5));
    let (_, stopped) = piece.at(190.0);
    assert!((30.3..31.3).contains(&stopped) && whole(stopped), "{stopped}");
}

/// Each of the voices of the guests has somebody of its own, as long as there are enough of them.
/// Whoever had one keeps it in the next tune, and nobody has two.
#[test]
fn the_voices_go_to_those_who_are_there() {
    let here = |men: &[&str], others: &[&str]| -> Vec<(ActorId, bool)> {
        let of = |ids: &[&str], man| ids.iter().map(|id| (ActorId((*id).into()), man)).collect::<Vec<_>>();
        [of(men, true), of(others, false)].concat()
    };
    let who = |guests: &Guests| -> Vec<String> {
        guests.iter().map(|id| id.as_ref().map_or(String::new(), |id| id.0.to_string())).collect()
    };
    let none = Guests::default();
    let few = give_voices(&none, &here(&["a", "b"], &["p", "q", "r", "s", "t", "u"]));
    assert_eq!(who(&few), ["a", "b", "", "", "p", "r", "t"]);
    let more = give_voices(&few, &here(&["c", "b", "d"], &["r", "u"]));
    assert_eq!(who(&more), ["c", "b", "d", "", "u", "r", ""]);
    assert_eq!(who(&give_voices(&more, &[])), [""; 7]);
}
