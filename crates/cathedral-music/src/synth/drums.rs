//! Skins, jingles and hands.

use crate::arrange::Event;
use crate::dsp::{Biquad, Noise, SR, ease};
use std::f32::consts::TAU;

/// How a round skin rings: times its lowest note.
const SKIN: [(f32, f32, f32); 5] = [
    (1.0, 1.0, 1.0),
    (1.59, 0.55, 0.62),
    (2.14, 0.34, 0.45),
    (2.30, 0.26, 0.40),
    (2.92, 0.16, 0.30),
];

fn skin(out: &mut [f32], at: f32, low: f32, rings: f32, loud: f32) {
    let first = (at * SR) as usize;
    let count = (rings * 5.0 * SR) as usize;
    let mut phases = [0.0_f32; 5];
    for i in 0..count.min(out.len().saturating_sub(first)) {
        let t = i as f32 / SR;
        // Struck hard it is stretched, and comes down to its own note.
        let bend = 1.0 + 0.11 * loud * (-t / 0.022).exp();
        let mut sum = 0.0;
        for (phase, (ratio, gain, long)) in phases.iter_mut().zip(SKIN) {
            *phase += TAU * low * ratio * bend / SR;
            sum += phase.sin() * gain * (-t / (rings * long)).exp();
        }
        out[first + i] += loud * sum * ease(t / 0.0016);
    }
}

/// A small drum hung from the wrist, with one gut string across the skin that
/// buzzes at every stroke.
pub(super) fn tabor(out: &mut [f32], hits: &[Event]) {
    let mut noise = Noise(0x5d2f_8a31);
    for hit in hits {
        let hard = hit.loud.clamp(0.0, 1.1);
        // The soft strokes fall nearer the rim, and sound higher.
        let low = if hard > 0.6 { 118.0 } else { 141.0 };
        skin(out, hit.at, low, 0.085 + 0.05 * hard, 0.62 * hard);
        let first = (hit.at * SR) as usize;
        let mut buzz = [Biquad::band(1900.0, 0.9), Biquad::high(700.0, 0.7)];
        let mut stick = Biquad::band(950.0, 1.2);
        for i in 0..(0.2 * SR) as usize {
            let Some(slot) = out.get_mut(first + i) else {
                break;
            };
            let t = i as f32 / SR;
            let white = noise.next();
            // The gut leaves the skin and falls back on it as it swings.
            let rattle = 0.55 + 0.45 * (TAU * low * t).sin();
            let gut = buzz.iter_mut().fold(white, |x, f| f.run(x));
            *slot += hard
                * (0.5 * gut * rattle * (-t / 0.055).exp()
                    + 1.1 * stick.run(white) * (-t / 0.005).exp());
        }
    }
}

/// A hoop with a thin skin and loose brass plates.
pub(super) fn timbrel(out: &mut [f32], shakes: &[Event]) {
    const PLATES: [(f32, f32); 6] = [
        (4630.0, 1.0),
        (5870.0, 0.8),
        (6940.0, 0.9),
        (8230.0, 0.6),
        (9710.0, 0.5),
        (11350.0, 0.35),
    ];
    let mut noise = Noise(0x62b9_3cd7);
    for shake in shakes {
        skin(out, shake.at, 262.0, 0.035, 0.30 * shake.loud);
        for strike in 0..5 {
            let later = 0.006 * strike as f32 + 0.004 * (noise.next() + 1.0);
            let hard = shake.loud * (1.0 - 0.15 * strike as f32) * 0.17;
            let first = ((shake.at + later) * SR) as usize;
            let bend = 1.0 + 0.03 * noise.next();
            for i in 0..(0.22 * SR) as usize {
                let Some(slot) = out.get_mut(first + i) else {
                    break;
                };
                let t = i as f32 / SR;
                let ring: f32 = PLATES
                    .iter()
                    .map(|&(f, g)| g * (TAU * f * bend * t).sin())
                    .sum();
                *slot += hard
                    * (ring * (-t / 0.045).exp() + 0.9 * noise.next() * (-t / 0.012).exp());
            }
        }
    }
}

/// Single claps at `(seconds, strength, a number from -1 to 1 that tells one
/// pair of hands from another)`.
pub(super) fn hands(out: &mut [f32], claps: &[(f32, f32, f32)], seed: u32) {
    let mut noise = Noise(seed | 1);
    for &(at, loud, whose) in claps {
        let mut palm = [
            Biquad::band(1080.0 + 330.0 * whose, 1.5),
            Biquad::band(2250.0 + 500.0 * whose, 1.3),
        ];
        let first = (at.max(0.0) * SR) as usize;
        for i in 0..(0.07 * SR) as usize {
            let Some(slot) = out.get_mut(first + i) else {
                break;
            };
            let t = i as f32 / SR;
            let white = noise.next();
            let env = ease(t / 0.0008) * (0.8 * (-t / 0.0065).exp() + 0.2 * (-t / 0.022).exp());
            *slot += loud * env * (palm[0].run(white) + 0.7 * palm[1].run(white));
        }
    }
}

/// The room claps along: nine pairs of hands, none quite with another.
pub(super) fn claps(out: &mut [f32], beats: &[Event]) {
    let mut noise = Noise(0x0c4e_71fb);
    let mut all = Vec::new();
    for beat in beats {
        for person in 0..9 {
            let whose = (person as f32 * 2.399).sin();
            let at = beat.at + 0.022 * noise.next() + 0.008 * whose;
            all.push((at, beat.loud * (0.5 + 0.25 * noise.next()), whose));
        }
    }
    hands(out, &all, 0x2f6e_2b1d);
}
