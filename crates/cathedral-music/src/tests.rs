use super::*;
use std::sync::Arc;

#[test]
fn every_tune_reads_and_lasts_as_long_as_it_should() {
    for tune in Tune::ALL {
        for company in [Company::Band, Company::Alone] {
            let played = arrange::Performance::read(tune, company)
                .unwrap_or_else(|why| panic!("{}: {why}", tune.id()));
            println!("{:32} {company:?} {:5.1} s", tune.id(), played.seconds);
            assert!((40.0..=95.0).contains(&played.seconds), "{}", tune.id());
            for (player, part) in &played.parts {
                assert!(
                    part.iter().all(|e| e.at + e.len < played.seconds),
                    "{player:?} plays past the end of {}",
                    tune.id()
                );
            }
        }
        assert_eq!(Tune::from_id(tune.id()), Some(tune));
    }
}

/// Every stroke that is written for somebody is made by exactly one of the things they have.
#[test]
fn every_stroke_has_its_instrument() {
    let mut heard = std::collections::BTreeSet::new();
    for tune in Tune::ALL {
        for company in [Company::Band, Company::Alone] {
            let played = Performance::new(tune, company);
            for (player, part) in &played.parts {
                for event in part {
                    let of = Instrument::of(*player).iter();
                    let by: Vec<_> = of.filter(|i| i.sounds_at(event.stroke)).collect();
                    assert_eq!(by.len(), 1, "{}: {player:?} {:?}", tune.id(), event.stroke);
                    heard.insert(*by[0]);
                }
            }
        }
    }
    let all = [Company::Band, Company::Alone].map(Company::players);
    let all = all.into_iter().flatten().flat_map(|&p| Instrument::of(p));
    assert_eq!(heard, all.copied().collect());
}

/// Any one of them can be given another sound, which gets its own notes, and the others keep
/// theirs. A recording is laid in where it stands, and a tune that it has not is silent.
#[test]
fn a_sound_can_be_changed_for_another() {
    let played = Performance::new(Tune::WaterKnowsOne, Company::Band);
    let hum = |played: &Performance, strokes: &[Event], out: &mut [f32]| {
        assert!(
            strokes
                .iter()
                .all(|e| e.stroke == Stroke::Sing && e.midi > 0)
        );
        assert_eq!(out.len(), (played.seconds * RATE as f32) as usize);
        out[RATE as usize * 4] = 1.0;
    };
    let plain = render(&played, Player::Singer);
    let other = Instruments::default().with(Instrument::Petronel, Arc::new(hum));
    assert_ne!(other.render(&played, Player::Singer), plain);
    assert_eq!(
        other.render(&played, Player::Fiddle),
        render(&played, Player::Fiddle)
    );

    let at = 5 * RATE as usize;
    let mut take = vec![0.0; at + 3200];
    for (i, x) in take[at..].iter_mut().enumerate() {
        *x = (i as f32 * 0.1).sin();
    }
    let takes = Recorded([(Tune::WaterKnowsOne, take)].into());
    let sung = |tune| {
        let mut played = Performance::new(tune, Company::Alone);
        for (_, part) in &mut played.parts {
            part.retain(|e| e.stroke == Stroke::Sing);
        }
        let voices = Instruments::default().with(Instrument::Colm, Arc::new(takes.clone()));
        voices.render(&played, Player::HurdyGurdy)
    };
    let track = sung(Tune::WaterKnowsOne);
    let loud = |from: usize, to: usize| track[from..to].iter().fold(0.0_f32, |m, x| m.max(x.abs()));
    assert!(
        loud(0, at) == 0.0 && loud(at, at + 3200) > 0.05 && loud(at + 3200, track.len()) == 0.0
    );
    assert!(sung(Tune::ThreeWentInWalking).iter().all(|x| *x == 0.0));
}

/// Nothing is cut off square, and every track dies away before its end.
#[test]
fn every_track_keeps_within_bounds() {
    for (tune, company) in [
        (Tune::DryRace, Company::Band),
        (Tune::Lamplighter, Company::Alone),
    ] {
        let played = Performance::new(tune, company);
        for &player in company.players() {
            let track = render(&played, player);
            let top = track.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
            let end = track[track.len() - RATE as usize / 20..].iter();
            let end = end.fold(0.0_f32, |m, x| m.max(x.abs()));
            assert!(
                top > 0.05 || played.part(player).is_empty(),
                "{} {player:?}",
                tune.id()
            );
            assert!(
                top < 1.0 && end < 0.02,
                "{} {player:?}: {top} {end}",
                tune.id()
            );
        }
    }
}
