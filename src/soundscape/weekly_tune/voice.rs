//! Six original closed-mouth phrases. The two registers sing the same
//! intervals an octave apart, with different resonances and vibrato.

use super::pcm16_wav;
use std::f32::consts::TAU;

pub(super) const RATE: u32 = 22_050;
pub(super) const BREATH_MS: u16 = 110;

// Semitones above B and note lengths in milliseconds. One breath after
// the third note. The lift, descending answer and offbeat leap recur
// every three weeks.
#[rustfmt::skip]
pub(super) const TUNES: [[(i8, u16); 6]; 3] = [
    [(0, 360), (3, 245), (7, 620),  (5, 345), (3, 260), (0, 745)],
    [(7, 490), (5, 265), (2, 430),  (3, 245), (5, 410), (2, 710)],
    [(2, 255), (7, 550), (5, 380),  (9, 435), (7, 245), (2, 765)],
];

#[derive(Clone, Copy)]
pub(super) enum Voice {
    Low,
    High,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A voiced pulse softened by closed lips. Most energy is in the nasal
/// resonance. Keep just a little of the higher buzz above the quiet band.
fn overtones(pitch: f32, voice: Voice) -> [f32; 10] {
    let (nose, throat) = match voice {
        Voice::Low => (270.0, 1040.0),
        Voice::High => (320.0, 1320.0),
    };
    std::array::from_fn(|i| {
        let n = (i + 2) as f32;
        let hz = pitch * n;
        let peak = |centre: f32, width: f32| 1.0 / (1.0 + ((hz - centre) / width).powi(2));
        (0.12 + 0.96 * peak(nose, 85.0) + 0.45 * peak(throat, 150.0) + 0.18 * peak(2450.0, 230.0))
            / n
    })
}

pub(super) fn render(melody: usize, voice: Voice) -> Vec<u8> {
    let (root, vibrato) = match voice {
        Voice::Low => (123.47, 4.65),
        Voice::High => (246.94, 5.25),
    };
    let rate = RATE as f32;
    let count = |ms: u16| usize::from(ms) * RATE as usize / 1000;
    let mut pcm = Vec::with_capacity(3 * RATE as usize);
    let mut seed = 0xe7d2_689b_u32;
    let mut phase = 0.0;
    let mut air = 0.0;
    let mut from = root;
    let mut colour = overtones(root, voice);
    for (note, (steps, ms)) in TUNES[melody].into_iter().enumerate() {
        let first = note % 3 == 0;
        let last = note % 3 == 2;
        let pitch = root * 2.0_f32.powf(f32::from(steps) / 12.0);
        let target = overtones(pitch, voice);
        if first {
            if note != 0 {
                pcm.resize(pcm.len() + count(BREATH_MS), 0.0);
            }
            from = pitch * 0.95;
            colour = target;
        }
        let length = count(ms);
        for i in 0..length {
            let t = i as f32 / rate;
            let left = (length - 1 - i) as f32 / rate;
            let time = pcm.len() as f32 / rate;
            let glide = ease(t / 0.078);
            let attack = if first {
                ease(t / 0.080)
            } else {
                0.74 + 0.26 * glide
            };
            let release = if last {
                ease(left / 0.165)
            } else {
                0.74 + 0.26 * ease(left / 0.045)
            };
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = seed as i32 as f32 / i32::MAX as f32;
            air += 0.24 * (noise - air);
            let drift = (TAU * 0.81 * time).sin();
            let tremor = (TAU * vibrato * time + 0.4 * drift).sin();
            let hz = from + (pitch - from) * glide;
            let bend = 0.004 * drift + 0.008 * tremor * ease(t / 0.24) + 0.005 * air;
            let fall = if last { 0.032 * (1.0 - release) } else { 0.0 };
            phase += TAU * hz * (1.0 + bend - fall) / rate;
            if phase >= TAU {
                phase -= TAU;
            }
            // Generate sin(n * phase) by recurrence. Keep phase continuous
            // and slide the formant weights along with the note.
            let (mut current, cosine) = phase.sin_cos();
            let mut previous = 0.0;
            let mut sample = current;
            for (&a, &b) in colour.iter().zip(&target) {
                let next = 2.0 * cosine * current - previous;
                sample += next * (a + (b - a) * glide);
                previous = current;
                current = next;
            }
            let strength = 0.92 + 0.06 * drift + 0.02 * tremor;
            let breath = air * (0.024 + 0.07 * (1.0 - attack * release));
            pcm.push(0.39 * attack * release * (strength * sample + breath));
        }
        from = pitch;
        colour = target;
    }
    pcm16_wav(&pcm, RATE)
}
