use super::{
    dances::{Foot, TUNES, of},
    *,
};

fn who(id: &str) -> ActorId {
    ActorId::from_raw(id)
}

fn notes(tune: Tune) -> cathedral_music::Performance {
    let notes = cathedral_music::Tune::from_id(&tune.id()).expect("its notes");
    cathedral_music::Performance::new(notes, cathedral_music::Company::Band)
}

/// The left foot comes down when a bar begins, and where the people in the room clap in The Butchers'
/// Ox everybody in the ring stamps.
#[test]
fn the_feet_go_by_the_notes() {
    for tune in TUNES {
        let (dance, notes) = (of(tune).unwrap(), notes(tune));
        let feet = [Foot::Left, Foot::Right].map(|foot| dance.landings(foot));
        let down = |at: f64| feet.iter().any(|foot| foot.iter().any(|one| (one.at - at).abs() < 0.003));
        for (k, bar) in notes.bars.iter().enumerate() {
            assert!(down(f64::from(*bar)), "{}: bar {k} at {bar}", tune.title());
        }
        let last = feet.iter().flat_map(|foot| foot.iter()).map(|one| one.at).fold(0.0, f64::max);
        assert!(last < tune.seconds(), "{}: {last}", tune.title());
        assert!(dance.stamps().is_sorted() && dance.stamps().len() >= 12, "{}", tune.title());
    }
    let (ox, clapped) = (of(Tune::TheButchersOx).unwrap(), notes(Tune::TheButchersOx));
    let room = clapped.parts.iter().find(|(who, _)| *who == cathedral_music::Player::Guest(0));
    let claps: Vec<f64> = room.unwrap().1.iter().map(|clap| f64::from(clap.at)).collect();
    assert_eq!(claps.len(), ox.stamps().len());
    for (clap, stamp) in claps.iter().zip(ox.stamps()) {
        assert!((clap - stamp).abs() < 0.03, "{clap} and {stamp}");
    }
}

/// A foot that is down stays where it is, nobody does the splits, and the middle of the body is never
/// far from either foot and never jerks.
#[test]
fn nobody_slides_or_falls_over() {
    for tune in TUNES {
        let dance = of(tune).unwrap();
        let (mut was, mut t) = (dance.at(0.0), 0.0);
        let (mut widest, mut fastest): (f64, f64) = (0.0, 0.0);
        while t < tune.seconds() {
            t += 0.005;
            let now = dance.at(t);
            for (foot, sole) in now.feet.iter().enumerate() {
                let before = was.feet[foot];
                let moved = (sole.side - before.side).hypot(sole.inward - before.inward);
                assert!(moved < 0.05, "{} {t}: {moved}", tune.title());
                if sole.up == 0.0 && before.up == 0.0 {
                    assert!(moved < 1e-9, "{} {t}: slides {moved}", tune.title());
                }
                let off = (sole.side - now.side).abs().max((sole.inward - now.inward).abs());
                assert!(off < 0.42, "{} {t}: {off}", tune.title());
            }
            let feet = now.feet;
            widest = widest.max((feet[0].side - feet[1].side).abs());
            let speed = (now.side - was.side).hypot(now.inward - was.inward) / 0.005;
            assert!((speed - now.goes.hypot(0.0)).abs() < 1.5);
            fastest = fastest.max(speed);
            was = now;
        }
        println!("RING {}: {:.1} m, a step of {widest:.2} m, {fastest:.2} m/s", tune.title(), was.side);
        assert!(widest < 0.6 && fastest < 1.6, "{}", tune.title());
        assert!(was.inward.abs() < 1e-9 && was.side > 5.0, "{}: {was:?}", tune.title());
    }
}

fn set(count: usize) -> Set {
    let mut set = Set::new(vec![Tune::TheButchersOx], 0.0);
    set.phase = Phase::Hands;
    for stand in DANCE_STANDS.iter().take(count).rev() {
        set.enter(&who(&format!("d{}", set.people.len())), stand.at, 0.0);
    }
    set
}

fn places(set: &Set, now: f64) -> Vec<Vec3> {
    let (turn, out) = set.now_at(now);
    set.people.iter().map(|one| spot(turn + one.off, out + one.out).at).collect()
}

/// How far each of them is from the next to the left.
fn gaps(at: &[Vec3]) -> Vec<f64> {
    (0..at.len()).map(|k| at[k].distance(at[(k + 1) % at.len()])).collect()
}

/// The ring draws together when they take hands, opens for whoever comes and closes after whoever goes,
/// and nobody is thrown about by it.
#[test]
fn the_ring_opens_and_closes() {
    for count in 3..=9 {
        let mut set = set(count);
        let mut was = places(&set, 0.0);
        for stand in &was {
            let near = DANCE_STANDS.iter().map(|spot| spot.at.distance(*stand));
            assert!(near.fold(f64::INFINITY, f64::min) < 1e-9, "they begin where they stand");
        }
        let run = |set: &mut Set, was: &mut Vec<Vec3>, what: &str| {
            for step in 0..120 {
                set.settle(TICK_S);
                let now = places(set, 0.0);
                for (a, b) in was.iter().zip(&now) {
                    assert!(a.distance(*b) < 2.0 * TICK_S, "{count} {what} {step}: {}", a.distance(*b));
                }
                *was = now;
            }
            let gaps = gaps(was);
            let even = gaps.iter().all(|gap| (gap - gaps[0]).abs() < 0.03);
            assert!(even && (0.9..1.9).contains(&gaps[0]), "{count} {what}: {gaps:?}");
        };
        run(&mut set, &mut was, "take hands");
        // Somebody steps in between two of them.
        let between = (was[0] + was[1]) * 0.5;
        set.enter(&who("new"), between, 0.0);
        let order: Vec<&str> = set.people.iter().map(|one| one.who.as_str()).collect();
        let at = order.iter().position(|who| *who == "new").unwrap();
        assert_eq!(at, 1, "{order:?}");
        was = places(&set, 0.0);
        run(&mut set, &mut was, "one more");
        let gone = set.people[2].who.clone();
        set.leave(&gone);
        was.remove(2);
        run(&mut set, &mut was, "one less");
        // And at last each of them has a stand of their own.
        set.phase = Phase::Parting;
        for _ in 0..120 {
            set.settle(TICK_S);
        }
        let at = places(&set, 0.0);
        let mut stands: Vec<usize> = at
            .iter()
            .map(|at| {
                let near = DANCE_STANDS.iter().position(|spot| spot.at.distance(*at) < 0.1);
                near.unwrap_or_else(|| panic!("{count}: nobody stands at {at:?}"))
            })
            .collect();
        stands.sort();
        stands.dedup();
        assert_eq!(stands.len(), at.len());
    }
}

/// They look at the middle, and go to their left.
#[test]
fn they_go_to_the_left() {
    let hands = spot(0.3, 1.5);
    let to = middle() - hands.at;
    let ahead = [-hands.yaw().sin(), -hands.yaw().cos()];
    let length = to.x.hypot(to.z);
    assert!((ahead[0] * to.x + ahead[1] * to.z) / length > 0.9999);
    // Seen from above, to the left of somebody who looks along -z is -x.
    let left = [-hands.yaw().cos(), hands.yaw().sin()];
    let goes = spot(0.31, 1.5).at - hands.at;
    assert!(left[0] * goes.x + left[1] * goes.z > 0.0);
    for stand in DANCE_STANDS {
        let (angle, out) = polar(stand.at);
        assert!((out - WIDE_M).abs() < 0.01, "{out}");
        let turned = spot(angle, out).yaw() - stand.yaw();
        assert!(turned.cos() > 0.999, "{turned}");
    }
}

/// Each evening has every dance twice, and not always in the same order.
#[test]
fn every_dance_comes_back() {
    let mut first = BTreeSet::new();
    for night in 0..30 {
        let all: Vec<Tune> = (0..SETS_H.len()).flat_map(|nth| tunes(night, nth)).collect();
        for tune in TUNES {
            assert_eq!(all.iter().filter(|one| **one == tune).count(), 2, "{all:?}");
        }
        assert!(all.chunks(2).all(|two| two[0] != two[1]));
        first.insert(all[0].id());
    }
    assert_eq!(first.len(), 3);
}

/// What is saved reads back the same, in the middle of a dance.
#[test]
fn a_ring_is_saved_as_it_is() {
    let mut set = set(6);
    (set.plays, set.phase) = (Some((Tune::TheDryRace, 12.3)), Phase::Dancing);
    for _ in 0..7 {
        set.settle(TICK_S);
    }
    let ring = Ring {
        night: Some(3),
        set: Some(set),
        clock: 20.0 / 3.0,
        ..Ring::default()
    };
    let text = serde_json::to_string(&ring).unwrap();
    assert_eq!(serde_json::from_str::<Ring>(&text).unwrap(), ring);
}
