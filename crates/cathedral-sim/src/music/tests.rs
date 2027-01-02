use super::*;

const STEP: f64 = 0.05;

fn four() -> Vec<ActorId> {
    Company::Ox.members().iter().map(|who| ActorId::from_raw(*who)).collect()
}

/// An evening at the Ox with all of them there.
fn evening() -> Stage {
    Stage {
        there: four(),
        ..Stage::default()
    }
}

/// Plays on from `now` for so many seconds, with so many of the four who can play.
fn play(stage: &mut Stage, now: &mut f64, seconds: f64, ready: usize, floor: bool) -> Vec<String> {
    let until = *now + seconds;
    let mut lines = Vec::new();
    while *now < until {
        *now += STEP;
        lines.extend(stage.step(Company::Ox, *now, 3, ready, ready == 4, floor));
    }
    lines
}

fn ask(stage: &mut Stage, tune: Option<Tune>) {
    let by = ActorId::from_raw(SINGER);
    stage.asked = Some(Asked { tune, by });
}

/// The game finds the notes by the same name, and this ends a tune when its sound does.
#[test]
fn the_tunes_are_those_that_have_notes() {
    assert_eq!(Tune::ALL.len(), cathedral_music::Tune::ALL.len());
    for tune in Tune::ALL {
        let notes = cathedral_music::Tune::from_id(&tune.id()).expect("its notes");
        for company in [cathedral_music::Company::Band, cathedral_music::Company::Alone] {
            let long = cathedral_music::Performance::new(notes, company).seconds;
            let off = (f64::from(long) - tune.seconds()).abs();
            assert!(off < 0.1, "{}: {long}", tune.title());
        }
        // A save has the same word for it.
        assert_eq!(serde_json::to_value(tune).unwrap(), Value::from(tune.id()));
    }
}

#[test]
fn a_tune_goes_by_its_name_however_it_is_written() {
    for tune in Tune::ALL {
        assert_eq!(Tune::named(tune.title()), Some(tune));
        assert_eq!(Tune::named(&tune.id()), Some(tune));
    }
    assert_eq!(Tune::named("dry race"), Some(Tune::TheDryRace));
    assert_eq!(Tune::named("The Butchers’ Ox!"), Some(Tune::TheButchersOx));
    assert_eq!(Tune::named("the river knows one"), None);
    assert_eq!(Tune::named(""), None);
}

#[test]
fn they_play_one_after_another_and_rest_between() {
    let (mut stage, mut now) = (evening(), 100.0);
    let mut heard: Vec<Playing> = Vec::new();
    while heard.len() < 40 {
        let before = stage.coming();
        play(&mut stage, &mut now, STEP, 4, false);
        if let Some(playing) = stage.playing.as_ref()
            && heard.last() != Some(playing)
        {
            // The game could make the sound of it beforehand, but for the very first.
            assert!(heard.is_empty() || before == Some(playing.tune));
            heard.push(playing.clone());
        }
    }
    for pair in heard.windows(2) {
        let rest = pair[1].began - pair[0].until();
        assert!((19.9..45.2).contains(&rest), "{rest}");
    }
    for four in heard.windows(LATELY + 1) {
        let again = |k: usize| four[..k].iter().any(|one| one.tune == four[k].tune);
        assert!(!again(LATELY), "{four:?}");
    }
    let times = |tune| heard.iter().filter(|playing| playing.tune == tune).count();
    let times = Tune::ALL.map(times);
    for (tune, times) in Tune::ALL.iter().zip(times) {
        // What is for the feet they play only for the ring.
        assert_eq!(times < 2, tune.is_for_the_feet(), "{}: {times}", tune.title());
    }
    assert!(times[0] >= 7, "the song of the house: {times:?}");
}

/// The first two to come do not begin before the others are there, but they do not wait for ever.
#[test]
fn they_wait_for_one_another() {
    let (mut stage, mut now) = (Stage::default(), 0.0);
    play(&mut stage, &mut now, 50.0, 0, false);
    stage.there = four()[..2].to_vec();
    play(&mut stage, &mut now, SETTLES_SECONDS + WAIT_SECONDS - 1.0, 2, false);
    assert!(stage.playing.is_none());
    let mut all_here = (stage.clone(), now);
    play(&mut stage, &mut now, 2.0, 2, false);
    assert!(stage.playing.is_some());

    all_here.0.there = four();
    play(&mut all_here.0, &mut all_here.1, 0.1, 4, false);
    assert!(all_here.0.playing.is_some());
}

#[test]
fn a_tune_that_nobody_plays_breaks_off() {
    let (mut stage, mut now) = (evening(), 100.0);
    play(&mut stage, &mut now, 5.0, 4, false);
    assert!(stage.playing.is_some());
    // One of them talks, and then all of them are pushed for a moment.
    play(&mut stage, &mut now, 10.0, 3, false);
    play(&mut stage, &mut now, PUSHED_SECONDS - 0.2, 0, false);
    play(&mut stage, &mut now, 1.0, 1, false);
    assert!(stage.playing.as_ref().is_some_and(|playing| playing.cut.is_none()));
    play(&mut stage, &mut now, PUSHED_SECONDS + DIES_AWAY_SECONDS + 0.2, 0, false);
    assert!(stage.playing.is_none() && stage.lately.is_empty());
    // And they are at it again as soon as they can be.
    play(&mut stage, &mut now, 1.0, 4, false);
    assert!(stage.playing.is_some());
}

/// Within ten seconds, also when somebody still speaks and when the city was saved and loaded
/// in between.
#[test]
fn what_they_are_asked_for_comes_at_once() {
    for (floor, rests, saved) in [(false, false, false), (true, false, true), (true, true, false)] {
        let (mut stage, mut now) = (evening(), 100.0);
        play(&mut stage, &mut now, 30.0, 4, false);
        let first = stage.playing.clone().unwrap().tune;
        if rests {
            play(&mut stage, &mut now, first.seconds() - 25.0, 4, false);
            assert!(stage.playing.is_none());
        }
        let wanted = Tune::ALL.into_iter().find(|tune| *tune != first).unwrap();
        ask(&mut stage, Some(wanted));
        let asked = now;
        play(&mut stage, &mut now, 1.0, 4, floor);
        assert!(stage.playing.as_ref().is_none_or(|playing| playing.cut.is_some()));
        if saved {
            let text = serde_json::to_string(&stage).unwrap();
            assert_eq!(serde_json::from_str::<Stage>(&text).unwrap(), stage);
        }
        play(&mut stage, &mut now, 9.0, 4, floor);
        let playing = stage.playing.as_ref().expect("a tune");
        assert_eq!(playing.tune, wanted);
        let wait = playing.began - asked;
        let soon = if floor { 8.0..10.0 } else { 2.0..3.0 };
        assert!(soon.contains(&wait), "{wait}");
        // It is the last one that they have played, and then they go on as before.
        play(&mut stage, &mut now, wanted.seconds() + 46.0, 4, false);
        assert!(stage.playing.is_some_and(|playing| playing.tune != wanted));
    }
}

#[test]
fn they_are_quiet_for_a_while_if_they_agree_to_it() {
    let (mut stage, mut now) = (evening(), 100.0);
    play(&mut stage, &mut now, 30.0, 4, false);
    ask(&mut stage, None);
    play(&mut stage, &mut now, 2.0, 4, false);
    assert!(stage.playing.is_none());
    play(&mut stage, &mut now, QUIET_SECONDS - 5.0, 4, false);
    assert!(stage.playing.is_none());
    play(&mut stage, &mut now, 5.0, 4, false);
    assert!(stage.playing.is_some());

    // Unless somebody asks for a tune before that.
    ask(&mut stage, None);
    play(&mut stage, &mut now, 20.0, 4, false);
    ask(&mut stage, Some(Tune::OneMoreTurn));
    play(&mut stage, &mut now, 5.0, 4, false);
    assert_eq!(stage.playing.unwrap().tune, Tune::OneMoreTurn);
}

/// What was asked of them in the evening is forgotten in the morning.
#[test]
fn whoever_goes_home_takes_no_tune_along() {
    let (mut stage, mut now) = (evening(), 100.0);
    play(&mut stage, &mut now, 5.0, 4, false);
    ask(&mut stage, Some(Tune::TheDryRace));
    stage.there.clear();
    play(&mut stage, &mut now, 30.0, 0, false);
    assert!(stage.playing.is_none() && stage.promised.is_none() && stage.plays_on.is_none());
}
