//! Gut strings under a quill.

use crate::arrange::Event;
use crate::dsp::{Biquad, Noise, SR, filter, hz};

/// A string is a wave that runs to and fro and loses a little at each end.
fn string(out: &mut [f32], at: f32, rings: f32, f: f32, loud: f32, noise: &mut Noise) {
    // Each turn is the mean of two neighbours, which takes half a sample.
    const SOFT: f32 = 0.34;
    let period = SR / f - SOFT;
    let whole = period.floor() as usize - 1;
    let part = period - whole as f32;
    // An all-pass for what is left of a sample, from one to two.
    let bend = (1.0 - part) / (1.0 + part);
    let mut line = vec![0.0_f32; whole];
    // The quill leaves the string bent, sharper the harder it is. What it does
    // at a seventh of the length takes away every seventh overtone.
    let mut soft = 0.0;
    let dull = 0.22 + 0.30 * loud.clamp(0.0, 1.0);
    let mut burst: Vec<f32> = (0..whole)
        .map(|_| {
            soft += dull * (noise.next() - soft);
            soft
        })
        .collect();
    let mean = burst.iter().sum::<f32>() / whole as f32;
    burst.iter_mut().for_each(|x| *x -= mean);
    let seventh = (whole / 7).max(1);
    for i in 0..whole {
        line[i] = burst[i] - 0.9 * burst[(i + whole - seventh) % whole];
    }
    let t60 = (2.3 * (196.0 / f).sqrt()).min(2.6);
    let keep = 0.001_f32.powf(1.0 / (f * t60));
    let first = (at * SR) as usize;
    let count = ((rings + 0.12) * SR) as usize;
    let (mut before, mut last_in, mut last_out) = (0.0, 0.0, 0.0);
    for i in 0..count.min(out.len().saturating_sub(first)) {
        let t = i as f32 / SR;
        let slot = i % whole;
        let now = line[slot];
        let mean = (1.0 - SOFT) * now + SOFT * before;
        before = now;
        let passed = bend * mean + last_in - bend * last_out;
        last_in = mean;
        last_out = passed;
        // The finger comes down on it again.
        let held = if t > rings { 0.985 } else { 1.0 };
        line[slot] = passed * keep * held;
        out[first + i] += loud * now * (1.0 - ((t - rings) / 0.12).clamp(0.0, 1.0));
    }
}

/// A small lute with its back and neck of one piece, and its strings in pairs.
pub(super) fn gittern(out: &mut [f32], plucked: &[Event]) {
    let mut noise = Noise(0x4c81_f02d);
    for (index, note) in plucked.iter().enumerate() {
        // The string rings until it is wanted again.
        let again = plucked[index + 1..]
            .iter()
            .take(24)
            .find(|n| n.midi == note.midi)
            .map_or(1.9, |n| n.at - note.at);
        let rings = again.clamp(0.08, 1.9);
        let f = hz(note.midi as f32);
        for apart in [0.9988, 1.0012] {
            string(out, note.at, rings, f * apart, note.loud, &mut noise);
        }
    }
    filter(
        out,
        &mut [
            Biquad::high(110.0, 0.7),
            Biquad::peak(230.0, 2.5, 4.0),
            Biquad::peak(410.0, 3.0, 4.0),
            Biquad::peak(850.0, 2.0, 2.0),
            Biquad::peak(2600.0, 1.4, 3.0),
            Biquad::low(7000.0, 0.7),
        ],
    );
}
