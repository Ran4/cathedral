//! The pipe: three holes and one hand, and all its notes are overblown.

use crate::arrange::Event;
use crate::dsp::{Biquad, Noise, SR, Wave, ease, hz, turn};
use std::f32::consts::TAU;

pub(super) fn pipe(out: &mut [f32], blown: &[Event]) {
    let mut noise = Noise(0x1b56_c4e9);
    for (index, note) in blown.iter().enumerate() {
        let f = hz(note.midi as f32);
        let wave = Wave::new(f, |n, _| match n {
            1 => 1.0,
            2 => 0.17,
            3 => 0.10,
            4 => 0.025,
            5 => 0.012,
            _ => 0.0,
        });
        let joined = blown
            .get(index + 1)
            .is_some_and(|n| n.at - (note.at + note.len) < 0.03 && n.midi != note.midi);
        let after = index
            .checked_sub(1)
            .map(|i| blown[i])
            .is_some_and(|b| note.at - (b.at + b.len) < 0.03 && b.midi != note.midi);
        let fall = if joined { 0.022 } else { 0.06 };
        let length = if joined { note.len } else { note.len * 0.9 };
        let rise = if after { 0.016 } else { 0.03 };
        let grace = note.grace.map(|g| hz(g as f32) / f);
        let mut breath = [Biquad::band(f, 3.0), Biquad::band(2.6 * f, 1.6)];
        let first = (note.at * SR) as usize;
        let count = ((length + fall) * SR) as usize;
        let (mut phase, mut chirp) = (0.0, 0.0);
        for i in 0..count.min(out.len().saturating_sub(first)) {
            let t = i as f32 / SR;
            let on = ease(t / rise) * ease((length + fall - t) / fall);
            let waver = (TAU * 4.9 * t + index as f32).sin() * ease((t - 0.18) / 0.25);
            // The breath comes a little flat and pushes the note up.
            let low = if after { 0.0 } else { -0.018 * (1.0 - ease(t / 0.05)) };
            let touch = match grace {
                Some(ratio) if t < 0.034 => ratio,
                _ => 1.0,
            };
            let place = turn(&mut phase, f * touch * (1.0 + 0.004 * waver + low));
            let white = noise.next();
            let air = breath[0].run(white) + 0.6 * breath[1].run(white);
            let start = if after { 0.25 } else { 1.0 } * (-t / 0.018).exp();
            let squeak = (TAU * turn(&mut chirp, 2.02 * f)).sin() * start;
            out[first + i] += note.loud
                * on
                * ((1.0 + 0.07 * waver) * wave.at(place) + 0.16 * air * (1.0 + 2.5 * start)
                    + 0.16 * squeak);
        }
    }
}
