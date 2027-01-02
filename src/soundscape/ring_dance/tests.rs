use super::*;

/// Frame by frame through a whole dance each foot is heard once, and the stamps as stamps.
#[test]
fn every_step_is_heard_once() {
    for tune in dances::TUNES {
        let dance = dances::of(tune).unwrap();
        let (mut heard, mut stamped) = (0, 0);
        let mut t = -0.5;
        while t < tune.seconds() + 1.0 {
            let next = t + 0.0161;
            if let Some(stamps) = steps(tune, t, next) {
                heard += 1;
                stamped += usize::from(stamps);
            }
            t = next;
        }
        assert_eq!(stamped, dance.stamps().len(), "{tune:?}");
        let both = [dances::Foot::Left, dances::Foot::Right].map(|foot| dance.landings(foot).len());
        // Now and then two of them come in the same frame.
        assert!(heard <= both[0] + both[1] && heard * 10 > 8 * (both[0] + both[1]), "{tune:?}: {heard}");
        assert!(stamped * 4 < heard * 3, "{tune:?}: {stamped} of {heard}");
    }
    assert_eq!(steps(Tune::RainOnTheReeds, 0.0, 100.0), None);
}

/// They begin at once, are as loud as they may be and no louder, and end in silence.
#[test]
fn the_shoes_and_the_laughter_are_clean() {
    let sounds = [
        ("stamp", shoes(SHOES, 1.0, 3)),
        ("step", shoes(SHOES, 0.0, 5)),
        ("own", shoes(1, 1.0, 9)),
        ("laugh", laughter()),
    ];
    for (name, sound) in sounds {
        let most = sound.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
        assert!((0.8..=0.9).contains(&most), "{name}: {most}");
        let loud = |part: &[f32]| (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt();
        let end = &sound[sound.len() - RATE as usize / 200..];
        assert!(loud(end) < 0.01, "{name}: {}", loud(end));
        let begins = &sound[..RATE as usize / 8];
        assert!(loud(begins) > 0.02, "{name}: {}", loud(begins));
        if let Ok(out) = std::env::var("RING_SOUNDS_OUT") {
            let file = std::path::Path::new(&out).join(format!("{name}.wav"));
            std::fs::write(file, pcm16_wav(&sound, RATE)).unwrap();
        }
    }
}
