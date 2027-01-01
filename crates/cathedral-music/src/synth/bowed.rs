//! Strings under a bow, and under the wheel of a hurdy-gurdy.

use crate::arrange::Event;
use crate::dsp::{Biquad, Noise, SR, Wave, ease, filter, hz, turn};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// A string that sticks to the bow and slips makes a saw. Pressed lightly it
/// loses its top, so every pitch has a bright turn and a dull one.
struct String2 {
    bright: Wave,
    dull: Wave,
}

fn string(midi: i32, bite: f32) -> String2 {
    let f = hz(midi as f32);
    // No two notes of a real instrument ring alike.
    let uneven = |n: usize| 1.0 + 0.16 * ((n as f32 * 2.7 + midi as f32 * 1.3).sin());
    String2 {
        bright: Wave::new(f, |n, hz| {
            uneven(n) / n as f32 / (1.0 + (hz / (7000.0 * bite)).powi(2))
        }),
        dull: Wave::new(f, |n, hz| {
            uneven(n) / n as f32 / (1.0 + (hz / 1500.0).powi(2))
        }),
    }
}

#[derive(Default)]
struct Strings(HashMap<i32, String2>);

impl Strings {
    fn get(&mut self, midi: i32, bite: f32) -> &String2 {
        self.0.entry(midi).or_insert_with(|| string(midi, bite))
    }
}

/// A wheel for a bow: it never stops, so a key that goes down says so with a
/// click and the same note twice needs a flick of the one above. Two drones
/// sound all the while, and the loose bridge of a third rattles when the wheel
/// is jerked.
pub(super) fn hurdy_gurdy(out: &mut [f32], keys: &[Event], jerks: &[Event], tonic: i32) {
    let Some(last) = keys.last() else { return };
    let mut strings = Strings::default();
    let mut noise = Noise(0x77d1_052b);
    let starts = (keys[0].at - 0.55).max(0.02);
    let stops = last.at + last.len;
    let whole = |t: f32| ease((t - starts) / 0.5) * ease((stops + 0.45 - t) / 0.55);
    // The wheel is never quite round.
    let round = |t: f32| {
        1.0 + 0.10 * (TAU * 1.85 * t).sin() + 0.06 * (TAU * 3.7 * t + 0.8).sin()
            + 0.035 * (TAU * 9.25 * t + 0.3).sin()
    };
    let mut jerked = vec![0.0_f32; out.len()];
    for jerk in jerks {
        let first = (jerk.at * SR) as usize;
        for i in 0..(0.13 * SR) as usize {
            let t = i as f32 / SR;
            if let Some(slot) = jerked.get_mut(first + i) {
                let env = ease(t / 0.008) * ease((0.125 - t) / 0.075);
                *slot = slot.max(env * jerk.loud);
            }
        }
    }

    // The two strings of the air, a hair apart.
    for midi in keys
        .iter()
        .flat_map(|k| [Some(k.midi), k.grace])
        .flatten()
        .chain([tonic - 12, tonic - 5, tonic])
    {
        strings.get(midi, 1.4);
    }
    let mut phases = [0.0, 0.4];
    let mut pitch = hz(keys[0].midi as f32);
    let mut index = 0;
    let mut strength = 1.0;
    let mut click = 0.0_f32;
    let (from, to) = ((starts * SR) as usize, ((stops + 0.5) * SR) as usize);
    let mut drones = [0.2, 0.7, 0.45];
    for (i, slot) in out.iter_mut().enumerate().take(to).skip(from) {
        let t = i as f32 / SR;
        while keys.get(index + 1).is_some_and(|k| k.at <= t) {
            index += 1;
            click = 1.0;
        }
        let key = &keys[index];
        let within = t - key.at;
        let midi = match key.grace {
            Some(grace) if (0.0..0.05).contains(&within) => grace,
            _ => key.midi,
        };
        // The key stops the string at once.
        pitch += 0.012 * (hz(midi as f32) - pitch);
        strength += 0.002 * (key.loud - strength);
        let wave = &strings.0[&midi];
        let push = jerked[i];
        let turn_round = round(t);
        let all = whole(t) * (turn_round + 0.25 * push);
        let mut air = 0.0;
        for (phase, apart) in phases.iter_mut().zip([0.9991, 1.0009]) {
            air += wave.bright.at(turn(phase, pitch * apart * (1.0 + 0.0012 * turn_round)));
        }
        let mut under = 0.0;
        for ((phase, midi), gain) in drones
            .iter_mut()
            .zip([tonic - 12, tonic - 5, tonic])
            .zip([0.34, 0.26, 0.10])
        {
            let wave = &strings.0[&midi];
            let place = turn(phase, hz(midi as f32));
            under += gain * (0.3 * wave.dull.at(place) + 0.7 * wave.bright.at(place));
        }
        // The loose bridge: the string beats it against the belly once a turn.
        let beat = drones[2];
        let slap = (-beat * 26.0).exp() * (TAU * 9.0 * beat).sin();
        let rattle = push * (2.1 * slap + 0.3 * noise.next() * (-beat * 9.0).exp());
        click *= 0.9965;
        *slot += all * (0.42 * strength * air + 0.62 * under)
            + whole(t) * rattle
            + 0.10 * click * noise.next()
            + 0.05 * all * noise.next() * (0.4 + 0.6 * (1.0 - phases[0]).powi(3));
    }
    filter(
        out,
        &mut [
            Biquad::high(330.0, 0.6),
            Biquad::peak(340.0, 4.0, 4.0),
            Biquad::peak(560.0, 4.0, -4.0),
            Biquad::peak(900.0, 3.0, 9.0),
            Biquad::peak(1250.0, 3.0, 9.0),
            Biquad::peak(1750.0, 4.0, -3.0),
            Biquad::peak(2600.0, 1.6, 9.0),
            Biquad::peak(4200.0, 1.2, 9.0),
            Biquad::peak(6800.0, 1.0, 10.0),
            Biquad::low(10500.0, 0.7),
        ],
    );
}
