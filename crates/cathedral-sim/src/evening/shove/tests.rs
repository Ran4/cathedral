use super::{board::*, *};

fn ends(speed: f64, way: f64, other: Option<[f64; 2]>) -> [Option<Lies>; 2] {
    let stroke = Stroke {
        speed,
        way,
        other,
        wood: 1.0,
    };
    Glide::of(&stroke).ends()
}

/// The same stroke is the same glide, a harder one goes further, and the coin slows down all the way.
#[test]
fn a_coin_glides_further_the_harder_it_is_shoved() {
    let mut before = START_X;
    let mut beds = std::collections::BTreeSet::new();
    for strength in 0..STRENGTHS {
        let stroke = Stroke {
            speed: speed_of(strength),
            way: 0.0,
            other: None,
            wood: 1.0,
        };
        let glide = Glide::of(&stroke);
        assert_eq!(glide, Glide::of(&stroke));
        let end = glide.ends()[0].unwrap();
        assert!(end.at[0] < before || end.over, "{strength}: {end:?}");
        if !end.over {
            let on = before - end.at[0];
            assert!(
                strength == 0 || (0.015..0.075).contains(&on),
                "{strength}: {on}"
            );
        }
        before = end.at[0];
        if let Worth::Bed(bed) = worth(end) {
            beds.insert(bed);
        }
        let steps: Vec<f64> = glide
            .steps
            .iter()
            .map(|[coin, _]| coin.unwrap().at[0])
            .collect();
        let went = |k: usize| steps[k - 1] - steps[k];
        assert!((2..steps.len() - 1).all(|k| end.over || went(k) <= went(k - 1) + 1e-12));
        assert!((1.4..4.0).contains(&glide.seconds()), "{}", glide.seconds());
        assert_eq!(glide.at(1e9), glide.ends());
        assert_eq!(glide.at(-1.0)[0].unwrap().at, [START_X, 0.0]);
        if strength % 6 == 0 {
            println!(
                "{strength:2}: {:.3} m/s, {:.2} s, {end:?}, {:?}",
                stroke.speed,
                glide.seconds(),
                worth(end)
            );
        }
    }
    // From too little to too much, and every bed between them.
    assert_eq!(beds.len(), usize::from(BEDS), "{beds:?}");
    assert_eq!(
        worth(ends(speed_of(0), 0.0, None)[0].unwrap()),
        Worth::Short
    );
    assert_eq!(
        worth(ends(speed_of(STRENGTHS - 1), 0.0, None)[0].unwrap()),
        Worth::Over
    );
}

#[test]
fn a_bed_is_worth_what_is_between_its_lines() {
    let lies = |x: f64| {
        worth(Lies {
            at: [x, 0.0],
            over: false,
        })
    };
    for bed in 1..=BEDS {
        assert_eq!(lies(middle_of(bed)), Worth::Bed(bed));
        assert_eq!(lies(middle_of(bed) + 0.5 * BED_M), Worth::OnALine);
        assert_eq!(
            lies(middle_of(bed) + 0.5 * BED_M - RADIUS_M),
            Worth::Bed(bed)
        );
    }
    assert_eq!(lies(0.0), Worth::Short);
    assert_eq!(lies(FAR_LINE_X), Worth::OnALine);
    assert_eq!(lies(FAR_LINE_X - RADIUS_M), Worth::Over);
    assert_eq!(
        worth(Lies {
            at: [middle_of(5), 0.0],
            over: true
        }),
        Worth::Over
    );
}

/// Aside it goes into the gutter, over ale it stops sooner, and a coin that lies in the way is knocked on.
#[test]
fn what_lies_on_the_board_is_felt() {
    let hard = speed_of(34);
    let straight = ends(hard, 0.0, None)[0].unwrap();
    let aside = ends(hard, 0.14, None)[0].unwrap();
    assert!(aside.over && aside.at[1] > HALF_M, "{aside:?}");
    // The tallow from the lamp at the middle of the board.
    let over_tallow = ends(hard, 0.028, None)[0].unwrap();
    assert!(
        over_tallow.at[0] > straight.at[0] + 0.05,
        "{over_tallow:?} {straight:?}"
    );
    let [own, other] = ends(hard, 0.0, Some([-0.9, 0.006]));
    let (own, other) = (own.unwrap(), other.unwrap());
    assert!(own.at[0] > straight.at[0] + 0.1, "{own:?}");
    assert!(other.at[0] < -1.0 || other.over, "{other:?}");
    let missed = ends(hard, 0.0, Some([-0.9, 0.1]));
    assert_eq!(missed[0], Some(straight));
    assert_eq!(missed[1].unwrap().at, [-0.9, 0.1]);
}

/// Whoever knows how far gets there.
#[test]
fn a_speed_can_be_found_for_every_bed() {
    for bed in 1..=BEDS {
        for way in [0.0, 0.03, -0.03] {
            let speed = speed_to(middle_of(bed), way, 1.03);
            let stroke = Stroke {
                speed,
                way,
                other: None,
                wood: 1.03,
            };
            let end = Glide::of(&stroke).ends()[0].unwrap();
            assert_eq!(worth(end), Worth::Bed(bed), "{end:?}");
        }
    }
}

/// From the place at the head of the board one aims with one's eyes.
#[test]
fn the_coin_goes_where_one_looks() {
    let head = GAMES_STANDS[0];
    assert!(is_at_the_head(head.at, head.yaw()));
    assert!(from_the_head(head.at) < 0.1, "{}", from_the_head(head.at));
    assert!(
        aim(head.at, head.yaw()).abs() < 0.002,
        "{}",
        aim(head.at, head.yaw())
    );
    // To the left is to the left.
    let left = aim(head.at, head.yaw() + 0.04);
    assert!((0.03..0.07).contains(&left), "{left}");
    for stand in &GAMES_STANDS[1..] {
        assert!(!is_at_the_head(stand.at, stand.yaw()));
    }
    assert!(!is_at_the_head(head.at, head.yaw() + 2.0));
    let back = on_the_board(in_the_city([0.4, -0.2]));
    assert!((back[0] - 0.4).abs() < 1e-5 && (back[1] + 0.2).abs() < 1e-5);
}

/// How good those who come are at it: nobody always gets what they want, and nobody takes all night.
#[test]
fn everybody_comes_to_thirty_one_in_their_own_time() {
    let world = World::default();
    let clock = crate::clock::WorldClock::new(3_600.0, crate::clock::Office::Lamplight, 3, 0.0);
    let guests = [
        "gw4ld", "fw7ub", "g2rhs", "p000q", "p000t", "p000e", "eatan", "g4ewt", "g8rnn",
    ];
    let mut all = Vec::new();
    for who in guests {
        let who = ActorId::from_raw(who);
        let mut took = Vec::new();
        for night in 0..12 {
            let moment = Moment {
                player: ActorId::from_raw("player"),
                time: clock.at(1.0 + 3_600.0 * f64::from(night)),
                now: 0.0,
                talks: None,
            };
            let (mut world, mut points, mut strokes) = (World::default(), 0, 0);
            while points < OUT {
                strokes += 1;
                let (speed, way) = their_stroke(&world, &moment, &who, points);
                stroke(&mut world, &moment, Side::Them, speed, way);
                if let Worth::Bed(bed) = worth(world.evening.shove.coins[1].unwrap())
                    && points + bed <= OUT
                {
                    points += bed;
                }
                assert!(strokes < 80, "{who} on night {night}");
            }
            took.push(strokes);
        }
        let mean = f64::from(took.iter().sum::<i32>()) / took.len() as f64;
        println!(
            "{who}: {:.1} cm, {mean:.1} strokes, {took:?}",
            their_hand(&world, &who) * 100.0
        );
        all.push(mean);
    }
    let mean = all.iter().sum::<f64>() / all.len() as f64;
    println!("{mean:.1} strokes a game");
    assert!((6.0..14.0).contains(&mean), "{mean}");
}
