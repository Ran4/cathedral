//! "One More Turn", an eight-bar air and two replies. Bake mono WAVs
//! once, off the audio thread. An answering track starts with the bow,
//! with the rest before its entry counted in samples.

use super::{Part, Take, pcm16_wav};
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

fn rebec(take: Take) -> Vec<f32> {
    let unsteady = match take {
        Take::Sharp => 1.0,
        Take::Flat => 0.62,
        Take::SixBars => 0.34,
        Take::SourEnding => 0.15,
        Take::Clean => 0.0,
    };
    let mut pcm = Vec::with_capacity(AIR.len() * BAR);
    let mut seed = 0x49c0_4da1;
    for (bar, notes) in AIR.into_iter().enumerate() {
        for &(step, beats) in notes {
            let beat = pcm.len() % BAR / EIGHTH;
            let (error, broken) = match (bar, beat, take) {
                (3, 0, Take::Sharp) => (2, true),
                (3, 0, Take::Flat) => (-1, true),
                (7, 3, Take::SourEnding) => (-1, false),
                _ => (0, false),
            };
            let hz = 293.665 * 2.0_f32.powf(f32::from(step + error) / 12.0);
            let accent = match beat {
                0 => 1.0,
                3 => 0.93,
                _ => 0.81,
            };
            // The string's stick-slip sawtooth, coloured by the hollow
            // body and a bright nasal bridge resonance. Limit the series
            // even on the early, over-fingered high note.
            let partials: [f32; 12] = std::array::from_fn(|i| {
                let n = (i + 1) as f32;
                let peak = |f: f32, width: f32| 1.0 / (1.0 + ((hz * n - f) / width).powi(2));
                (0.90 + 0.53 * peak(610.0, 190.0) + 1.35 * peak(2250.0, 580.0)) / n
            });
            let mut phase = 0.0;
            let mut last_noise = 0.0;
            let finger = noise(&mut seed) * unsteady * 0.022;
            let length = beats * EIGHTH;
            for i in 0..length {
                let t = i as f32 / RATE as f32;
                let left = (length - 1 - i) as f32 / RATE as f32;
                let attack = ease(t / (0.024 + 0.023 * unsteady));
                let lift = ease(left / if beats == 3 { 0.095 } else { 0.036 });
                let slip = if broken { ease((t - 0.30) / 0.16) } else { 0.0 };
                let vibrato = (TAU * 5.3 * t + beat as f32).sin() * ease(t / 0.16);
                let wobble = (TAU * 3.8 * t).sin() * unsteady;
                let grain = noise(&mut seed);
                let bend = finger + 0.004 * vibrato + 0.009 * wobble - 0.022 * (1.0 - attack)
                    + slip * (0.08 * grain - 0.18);
                phase += TAU * hz * (1.0 + bend) / RATE as f32;
                if phase >= TAU {
                    phase -= TAU;
                }
                // Generate all twelve harmonics from a single sin/cos pair.
                let (mut current, cosine) = phase.sin_cos();
                let mut previous = 0.0;
                let mut string = 0.0;
                for weight in partials {
                    string += current * weight;
                    let next = 2.0 * cosine * current - previous;
                    previous = current;
                    current = next;
                }
                let rasp = (grain - last_noise)
                    * (0.026 + 0.06 * unsteady + 0.16 * (1.0 - attack) + 0.62 * slip);
                last_noise = grain;
                let bow = accent * attack * lift * (0.93 + 0.07 * vibrato + 0.14 * wobble);
                pcm.push(0.76 * bow * (0.41 * (string + rasp)).tanh());
            }
            if broken {
                return pcm;
            }
        }
        if bar == 5 && take == Take::SixBars {
            break;
        }
    }
    pcm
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
    let mut pcm = match part {
        Part::Rebec(take) => rebec(take),
        Part::Cat => cat(),
        Part::Claps => applause(),
    };
    // Two faint early reflections off the facing walls. Work backwards
    // so the taps only ever hear the dry sound.
    let dry = pcm.len();
    pcm.resize(dry + RATE * 47 / 1000, 0.0);
    for i in (0..dry).rev() {
        let sample = pcm[i];
        pcm[i + RATE * 19 / 1000] += 0.115 * sample;
        pcm[i + RATE * 47 / 1000] += 0.064 * sample;
    }
    pcm16_wav(&pcm, RATE as u32)
}
