//! Singing. The cords give a buzz at the pitch of the note, the throat shapes
//! it into vowels, and the tongue and the lips make the rest. The vowel falls
//! on the beat and what stands before it comes before the beat.

use crate::arrange::Event;
use crate::dsp::{Biquad, Formant, Noise, SR, Wave, ease, hz, turn};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Who sings.
#[derive(Clone, Copy)]
pub(super) struct Throat {
    /// Of the resonances, one for a grown woman.
    size: f32,
    /// How far up the buzz keeps its strength, in Hz.
    edge: f32,
    breath: f32,
    quiver: f32,
    /// Unsteadiness of an old or an unschooled voice.
    rough: f32,
    /// Of the pitch, and seconds after the beat.
    off: f32,
    late: f32,
    seed: u32,
}

pub(super) const PETRONEL: Throat = Throat {
    size: 0.98,
    edge: 5200.0,
    breath: 0.040,
    quiver: 0.015,
    rough: 0.0022,
    off: 1.0,
    late: 0.0,
    seed: 0x1d4b_90c3,
};

pub(super) const GUDE: Throat = Throat {
    size: 0.93,
    edge: 4200.0,
    breath: 0.055,
    quiver: 0.010,
    rough: 0.0026,
    off: 1.0008,
    late: 0.012,
    seed: 0x58e2_17af,
};

pub(super) const COLM: Throat = Throat {
    size: 0.84,
    edge: 4600.0,
    breath: 0.055,
    quiver: 0.012,
    rough: 0.0040,
    off: 1.0,
    late: 0.0,
    seed: 0x3390_6e1b,
};

/// What the mouth is doing at one instant.
#[derive(Clone, Copy)]
struct Mouth {
    formants: [f32; 3],
    /// The buzz, the breath through the same throat, and the hiss at the teeth.
    voice: f32,
    breath: f32,
    hiss: f32,
    /// Where the hiss is, and how narrow.
    place: f32,
    narrow: f32,
    nose: bool,
}

#[derive(Clone, Copy)]
struct Span {
    from: f32,
    to: f32,
    mouth: Mouth,
    /// Of the formants, in seconds. A burst is sudden and a vowel is not.
    slide: f32,
}

fn vowel(c: char) -> Option<[f32; 3]> {
    Some(match c {
        'i' => [320.0, 2650.0, 3200.0],
        'I' => [440.0, 2250.0, 3000.0],
        'e' => [610.0, 2050.0, 2950.0],
        'a' => [840.0, 1780.0, 2850.0],
        'A' => [860.0, 1240.0, 2800.0],
        'O' => [610.0, 960.0, 2780.0],
        'o' => [500.0, 920.0, 2750.0],
        'U' => [470.0, 1130.0, 2680.0],
        'u' => [370.0, 940.0, 2650.0],
        'V' => [750.0, 1380.0, 2780.0],
        '3' => [510.0, 1520.0, 1950.0],
        '@' => [560.0, 1560.0, 2750.0],
        _ => return None,
    })
}

const SHUT: Mouth = Mouth {
    formants: [330.0, 1500.0, 2600.0],
    voice: 0.0,
    breath: 0.0,
    hiss: 0.0,
    place: 3000.0,
    narrow: 1.0,
    nose: false,
};

/// A consonant, as what the mouth does and for how long. `near` is the vowel it
/// leans on.
fn consonant(c: char, near: [f32; 3]) -> Vec<(f32, Mouth)> {
    let lean = |f2: f32| {
        [
            300.0 + 0.1 * near[0],
            0.65 * f2 + 0.35 * near[1],
            0.5 * (2600.0 + near[2]),
        ]
    };
    let stop = |f2: f32, place: f32, narrow: f32, voiced: bool| {
        let shut = Mouth {
            formants: lean(f2),
            voice: if voiced { 0.10 } else { 0.0 },
            ..SHUT
        };
        let burst = Mouth {
            hiss: if voiced { 0.28 } else { 0.5 },
            place,
            narrow,
            voice: if voiced { 0.3 } else { 0.0 },
            ..shut
        };
        let puff = Mouth {
            breath: 0.34,
            hiss: 0.05,
            place,
            narrow,
            ..shut
        };
        if voiced {
            vec![(0.045, shut), (0.010, burst)]
        } else {
            vec![(0.050, shut), (0.012, burst), (0.026, puff)]
        }
    };
    let hiss = |f2: f32, place: f32, narrow: f32, hiss: f32, voice: f32| Mouth {
        formants: lean(f2),
        hiss,
        place,
        narrow,
        voice,
        ..SHUT
    };
    let hum = |f2: f32, f3: f32| Mouth {
        formants: [285.0, f2, f3],
        voice: 0.50,
        nose: true,
        ..SHUT
    };
    let glide = |formants: [f32; 3], voice: f32| Mouth {
        formants,
        voice,
        ..SHUT
    };
    match c {
        'p' => stop(850.0, 1100.0, 0.7, false),
        'b' => stop(850.0, 800.0, 0.7, true),
        't' => stop(1850.0, 4200.0, 0.9, false),
        'd' => stop(1850.0, 3600.0, 0.9, true),
        'k' => stop(2000.0, 1900.0, 1.3, false),
        'g' => stop(2000.0, 1700.0, 1.3, true),
        'f' => vec![(0.080, hiss(1000.0, 6200.0, 0.5, 0.13, 0.0))],
        'v' => vec![(0.050, hiss(1000.0, 5500.0, 0.5, 0.05, 0.36))],
        'T' => vec![(0.075, hiss(1400.0, 6800.0, 0.6, 0.11, 0.0))],
        'D' => vec![(0.040, hiss(1400.0, 6000.0, 0.6, 0.04, 0.42))],
        's' => vec![(0.090, hiss(1800.0, 7200.0, 1.5, 0.36, 0.0))],
        'z' => vec![(0.065, hiss(1800.0, 6900.0, 1.5, 0.18, 0.28))],
        'S' => vec![(0.095, hiss(1900.0, 3300.0, 1.3, 0.42, 0.0))],
        'C' => vec![
            (0.035, glide(lean(1850.0), 0.0)),
            (0.065, hiss(1900.0, 3500.0, 1.3, 0.42, 0.0)),
        ],
        'J' => vec![
            (0.030, glide(lean(1850.0), 0.1)),
            (0.050, hiss(1900.0, 3300.0, 1.3, 0.22, 0.25)),
        ],
        'm' => vec![(0.070, hum(1050.0, 2300.0))],
        'n' => vec![(0.060, hum(1600.0, 2700.0))],
        'N' => vec![(0.080, hum(2100.0, 2800.0))],
        'l' => vec![(0.060, glide([370.0, 1180.0, 2850.0], 0.62))],
        'r' => vec![(0.060, glide([430.0, 1280.0, 1700.0], 0.66))],
        'w' => vec![(0.060, glide([330.0, 740.0, 2300.0], 0.60))],
        'y' => vec![(0.055, glide([300.0, 2400.0, 3100.0], 0.62))],
        'h' => vec![(
            0.055,
            Mouth {
                formants: near,
                breath: 0.30,
                ..SHUT
            },
        )],
        _ => Vec::new(),
    }
}

/// A syllable taken apart: what comes before the vowel, the vowel, and what
/// shuts it.
struct Syllable {
    onset: Vec<(f32, Mouth)>,
    first: [f32; 3],
    then: Option<[f32; 3]>,
    coda: Vec<(f32, Mouth)>,
}

fn take_apart(text: &str) -> Syllable {
    let chars: Vec<char> = text.chars().collect();
    let from = chars.iter().position(|&c| vowel(c).is_some());
    let from = from.unwrap_or(0);
    let to = chars.iter().rposition(|&c| vowel(c).is_some()).unwrap_or(0);
    let first = chars
        .get(from)
        .and_then(|&c| vowel(c))
        .unwrap_or([500.0; 3]);
    let then = (to > from).then(|| vowel(chars[to])).flatten();
    let all = |letters: &[char], near| -> Vec<(f32, Mouth)> {
        letters.iter().flat_map(|&c| consonant(c, near)).collect()
    };
    Syllable {
        onset: all(&chars[..from], first),
        first,
        then,
        coda: all(chars.get(to + 1..).unwrap_or(&[]), then.unwrap_or(first)),
    }
}

fn length(parts: &[(f32, Mouth)]) -> f32 {
    parts.iter().map(|(t, _)| t).sum()
}

fn lay(spans: &mut Vec<Span>, mut at: f32, parts: &[(f32, Mouth)], squeeze: f32) {
    for &(t, mouth) in parts {
        let to = at + t * squeeze;
        let slide = if mouth.hiss > 0.2 { 0.005 } else { 0.016 };
        spans.push(Span {
            from: at,
            to,
            mouth,
            slide,
        });
        at = to;
    }
}

/// What the mouth does from the first syllable to the last.
fn spans(sung: &[Event]) -> Vec<Span> {
    let syllables: Vec<Syllable> = sung.iter().map(|e| take_apart(e.syllable)).collect();
    // How much of its time the onset of each takes, squeezed in a quick tune.
    let onset = |i: usize| -> (f32, f32) {
        let wanted = length(&syllables[i].onset);
        let room = match i.checked_sub(1) {
            Some(before) => 0.42 * (sung[i].at - sung[before].at),
            None => 0.3,
        };
        let takes = wanted.min(room.max(0.02));
        (takes, if wanted > 0.0 { takes / wanted } else { 1.0 })
    };
    let mut spans = Vec::new();
    for (i, (note, syllable)) in sung.iter().zip(&syllables).enumerate() {
        let (before, squeeze) = onset(i);
        lay(&mut spans, note.at - before, &syllable.onset, squeeze);
        let own_end = note.at + note.len;
        let end = match sung.get(i + 1) {
            Some(next) if next.at - own_end < 0.06 => next.at - onset(i + 1).0,
            _ => note.at + note.len * 0.94,
        };
        let wanted = length(&syllable.coda);
        let takes = wanted.min(0.42 * (end - note.at));
        let shuts = end - takes;
        let open = |formants| Mouth {
            formants,
            voice: 1.0,
            ..SHUT
        };
        let turns = match syllable.then {
            Some(_) => shuts - (0.36 * (shuts - note.at)).min(0.17),
            None => shuts,
        };
        spans.push(Span {
            from: note.at,
            to: turns,
            mouth: open(syllable.first),
            slide: 0.022,
        });
        if let Some(then) = syllable.then {
            spans.push(Span {
                from: turns,
                to: shuts,
                mouth: open(then),
                slide: 0.045,
            });
        }
        if wanted > 0.0 {
            lay(&mut spans, shuts, &syllable.coda, takes / wanted);
        }
    }
    spans
}

/// Samples between two looks at the mouth.
const LOOK: usize = 48;

pub(super) fn sing(out: &mut [f32], sung: &[Event], throat: &Throat) {
    let Some(first) = sung.first() else { return };
    let spans = spans(sung);
    let mut noise = Noise(throat.seed);
    let mut waves: HashMap<i32, Wave> = HashMap::new();
    let mut cords = [Formant::default(); 5];
    // Out in the air the high end carries better than the low.
    let mut air = [
        Biquad::peak(1700.0, 0.8, 5.0),
        Biquad::peak(3100.0, 1.0, 8.0),
    ];
    let mut teeth = Biquad::band(3000.0, 1.0);
    let mut placed = (0.0, 0.0);
    let mut now = SHUT;
    let mut pitch = hz(first.midi as f32) * 0.97;
    let mut shake = 0.0;
    let mut phase = 0.0;
    let (mut span, mut note) = (0, 0);
    let dt = LOOK as f32 / SR;
    let mut loud = 0.0;
    for (index, chunk) in out.chunks_mut(LOOK).enumerate() {
        let t = index as f32 * dt - throat.late;
        while spans.get(span + 1).is_some_and(|s| s.from <= t) {
            span += 1;
        }
        // The pitch moves while the lips are still on their way to the vowel.
        while sung.get(note + 1).is_some_and(|n| n.at - 0.035 <= t) {
            note += 1;
        }
        let (at, sings) = (&spans[span], &sung[note]);
        let inside = (at.from..at.to).contains(&t);
        let wanted = if inside {
            at.mouth
        } else {
            Mouth {
                formants: now.formants,
                ..SHUT
            }
        };
        if !inside && now.voice < 1e-3 && now.breath < 1e-3 && now.hiss < 1e-3 {
            continue;
        }
        let toward =
            |from: f32, to: f32, slide: f32| from + (to - from) * (1.0 - (-dt / slide).exp());
        for (f, to) in now.formants.iter_mut().zip(wanted.formants) {
            *f = toward(*f, to, at.slide);
        }
        let ends = if inside { 0.011 } else { 0.045 };
        now.voice = toward(now.voice, wanted.voice, ends);
        now.breath = toward(now.breath, wanted.breath, 0.008);
        now.hiss = toward(now.hiss, wanted.hiss, 0.006);
        now.nose = wanted.nose;
        loud = toward(loud, sings.loud, 0.04);

        let held = t - sings.at;
        shake = toward(shake, noise.next(), 0.05);
        let quiver =
            throat.quiver * ease((held - 0.14) / 0.28) * (TAU * (5.5 + 0.4 * shake) * t).sin();
        pitch = toward(pitch, hz(sings.midi as f32) * throat.off, 0.026);
        let f = pitch * (1.0 + quiver + throat.rough * 4.0 * shake);

        // A singer opens the mouth for a high note, so that the lowest
        // resonance is never under it.
        let bottom = (now.formants[0] * throat.size).max(1.04 * f);
        let widths = if now.nose {
            [140.0, 260.0, 320.0]
        } else {
            [85.0, 110.0, 160.0]
        };
        cords[0].set(bottom, widths[0]);
        cords[1].set(
            (now.formants[1] * throat.size).max(bottom + 180.0),
            widths[1],
        );
        cords[2].set(now.formants[2] * throat.size, widths[2]);
        cords[3].set(3900.0 * throat.size, 260.0);
        cords[4].set(5000.0 * throat.size, 380.0);
        if now.hiss > 1e-3 && placed != (wanted.place, wanted.narrow) && wanted.hiss > 0.0 {
            placed = (wanted.place, wanted.narrow);
            teeth = Biquad::band(placed.0, placed.1);
        }

        let key = (12.0 * (f / 440.0).log2()).round() as i32;
        let wave = waves.entry(key).or_insert_with(|| {
            let f = 440.0 * 2.0_f32.powf(key as f32 / 12.0);
            Wave::new(f, |n, hz| {
                (n as f32).powf(-1.05) / (1.0 + (hz / throat.edge).powi(2)).sqrt()
            })
        });
        let strength = now.voice * (1.0 + 7.0 * throat.rough * shake);
        for slot in chunk {
            let white = noise.next();
            let place = turn(&mut phase, f * (1.0 + 0.3 * throat.rough * white));
            // Air leaks past the cords while they are apart.
            let leak = throat.breath * now.voice * if place < 0.5 { 1.0 } else { 0.35 };
            let buzz = strength * wave.at(place) + white * (leak + 0.5 * now.breath);
            let sound = cords.iter_mut().fold(buzz, |x, f| f.run(x));
            let sound = air.iter_mut().fold(sound, |x, f| f.run(x));
            *slot += loud * (sound + 1.15 * now.hiss * teeth.run(white));
        }
    }
}

/// Seven guests who know the words, mostly boatmen.
pub(super) fn guests(out: &mut [f32], sung: &[Event]) {
    // (size, edge, pitch, seconds late, an octave up)
    const WHO: [(f32, f32, f32, f32, i32); 7] = [
        (0.83, 1700.0, 1.004, 0.014, 0),
        (0.80, 1500.0, 0.992, 0.041, 0),
        (0.86, 2100.0, 1.009, -0.012, 0),
        (0.82, 1900.0, 0.997, 0.028, 0),
        (0.85, 1400.0, 0.987, 0.055, 0),
        (0.97, 1900.0, 1.005, 0.020, 12),
        (0.94, 1600.0, 0.994, 0.036, 12),
    ];
    for (person, (size, edge, off, late, up)) in WHO.into_iter().enumerate() {
        let theirs: Vec<Event> = sung
            .iter()
            .map(|e| Event {
                midi: e.midi + up,
                loud: e.loud * if up > 0 { 0.5 } else { 1.0 },
                ..*e
            })
            .collect();
        let throat = Throat {
            size,
            edge,
            breath: 0.06,
            quiver: 0.004,
            rough: 0.0045,
            off,
            late,
            seed: 0x2a65_0d17 ^ (person as u32 * 0x0101_7f31 + 1),
        };
        sing(out, &theirs, &throat);
    }
}
