//! "One More Turn", an eight-bar air and two replies. Bake mono WAVs
//! once, off the audio thread. An answering track starts with the bow,
//! with the rest before its entry counted in samples.

use super::{Part, Take, pcm16_wav};
use cathedral_music::{Event, Slip, Stroke};
use std::f32::consts::TAU;

const RATE: usize = 22_050;
const EIGHTH: usize = RATE / 5;
const BAR: usize = 6 * EIGHTH;

// D Dorian, dotted quarter = 100. Semitones above D4 and eighth notes.
// The A at the end of bar three sets up the difficult jump to high D.
#[rustfmt::skip]
const AIR: [&[(i8, usize)]; 8] = [
    &[(0, 2), (3, 1), (7, 2), (5, 1)],
    &[(3, 2), (0, 1), (2, 3)],
    &[(5, 2), (7, 1), (10, 2), (7, 1)],
    &[(12, 3), (10, 1), (9, 1), (7, 1)],
    &[(0, 2), (3, 1), (7, 2), (5, 1)],
    &[(3, 2), (7, 1), (9, 2), (10, 1)],
    &[(7, 2), (5, 1), (3, 2), (2, 1)],
    &[(-5, 2), (-2, 1), (0, 3)],
];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    *seed as i32 as f32 / i32::MAX as f32
}

/// The air as far as `take` gets with it, for the bow of somebody who is
/// learning it (`cathedral_music::practise`, real strokes of a real beginner).
fn rebec(take: Take) -> Vec<f32> {
    let unsteady = match take {
        Take::Sharp => 1.0,
        Take::Flat => 0.62,
        Take::SixBars => 0.34,
        Take::SourEnding => 0.15,
        Take::Clean => 0.0,
    };
    let bars = if take == Take::SixBars { 6 } else { AIR.len() };
    let mut notes = Vec::new();
    for (bar, line) in AIR.into_iter().enumerate().take(bars) {
        let mut beat = 0;
        for &(step, beats) in line {
            let (error, slip) = match (bar, beat, take) {
                (3, 0, Take::Sharp) => (2, Some(Slip::Sharp)),
                (3, 0, Take::Flat) => (-1, Some(Slip::Flat)),
                (7, 3, Take::SourEnding) => (-1, None),
                _ => (0, None),
            };
            // Whoever is sure of the notes ties the short one to the long one before it.
            let tied = unsteady < 0.3 && beats == 1 && matches!(beat, 2 | 5) && bar != 3;
            notes.push(Event {
                at: (bar * 6 + beat) as f32 * 0.2,
                len: beats as f32 * 0.2,
                stroke: Stroke::Bow { tied },
                midi: 62 + i32::from(step + error),
                loud: match beat {
                    0 => 1.0,
                    3 => 0.93,
                    _ => 0.81,
                },
                grace: None,
                syllable: "",
            });
            if slip.is_some() {
                return cathedral_music::practise(&notes, unsteady, slip);
            }
            beat += beats;
        }
    }
    cathedral_music::practise(&notes, unsteady, None)
}

fn cat() -> Vec<f32> {
    // Come in over the last 200 ms of the scrape, rise above the rebec
    // and close the mouth on a long falling vowel.
    let mut pcm = vec![0.0; 3 * BAR + 2 * EIGHTH];
    let mut phase = 0.0;
    for i in 0..BAR {
        let t = i as f32 / RATE as f32;
        let open = ease(t / 0.23) * ease((1.13 - t) / 0.63);
        let hz = 408.0 + 304.0 * open - 83.0 * t + 12.0 * (TAU * 6.7 * t).sin();
        phase = (phase + hz * TAU / RATE as f32) % TAU;
        let call = phase.sin()
            + (0.31 + 0.48 * open) * (2.0 * phase).sin()
            + 0.30 * open * (3.0 * phase).sin()
            + 0.16 * (4.0 * phase).sin();
        pcm.push(0.36 * ease(t / 0.065) * ease((1.19 - t) / 0.41) * call);
    }
    pcm
}

fn applause() -> Vec<f32> {
    // One pair of hands, unevenly spaced. A sharp palm contact followed
    // by a short hollow thump and the much lighter flutter of the fingers.
    let start = AIR.len() * BAR + 2 * EIGHTH;
    let mut pcm = vec![0.0; start + RATE];
    let mut seed = 0x58ab_2c91;
    for (ms, gain, pitch) in [
        (0, 0.86, 862.0),
        (279, 1.0, 945.0),
        (511, 0.92, 908.0),
        (798, 0.75, 851.0),
    ] {
        let at = start + ms * RATE / 1000;
        let mut low = 0.0;
        for i in 0..RATE / 6 {
            let t = i as f32 / RATE as f32;
            let air = noise(&mut seed);
            low += 0.28 * (air - low);
            let slap = (air - low) * ((-102.0 * t).exp() + 0.47 * (-35.0 * t).exp());
            let palm = ((TAU * pitch * t).sin() + 2.0 * low) * (-67.0 * t).exp();
            let fingers = air * 0.28 * (-155.0 * (t - 0.014).abs()).exp();
            pcm[at + i] = 0.77 * gain * ease(t / 0.001) * (slap + 0.62 * palm + fingers).tanh();
        }
    }
    pcm
}

pub(super) fn render(part: Part) -> Vec<u8> {
    let (mut pcm, rate) = match part {
        Part::Rebec(take) => (rebec(take), cathedral_music::RATE as usize),
        Part::Cat => (cat(), RATE),
        Part::Claps => (applause(), RATE),
    };
    // Two faint early reflections off the facing walls. Work backwards
    // so the taps only ever hear the dry sound.
    let dry = pcm.len();
    pcm.resize(dry + rate * 47 / 1000, 0.0);
    for i in (0..dry).rev() {
        let sample = pcm[i];
        pcm[i + rate * 19 / 1000] += 0.115 * sample;
        pcm[i + rate * 47 / 1000] += 0.064 * sample;
    }
    pcm16_wav(&pcm, rate as u32)
}
