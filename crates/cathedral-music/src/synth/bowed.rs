//! Strings under a bow, and under the wheel of a hurdy-gurdy.

use crate::arrange::{Event, Stroke};
use crate::dsp::{Biquad, Noise, SR, Wave, ease, filter, hz, turn};
use std::collections::HashMap;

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

/// The air, or a pair of long notes, and the open strings that the flat bridge
/// lets the bow touch at the same time.
pub(super) fn fiddle(out: &mut [f32], bowed: &[Event], open: &[Event]) {
    let mut strings = Strings::default();
    let mut noise = Noise(0x3a7c_19e5);
    let mut hair = vec![0.0; out.len()];
    for (index, note) in bowed.iter().enumerate() {
        let next = bowed[index + 1..]
            .iter()
            .find(|n| n.at > note.at + 0.02)
            .filter(|n| n.at < note.at + note.len + 0.08);
        let tied_on = next.is_some_and(|n| n.stroke == Stroke::Bow { tied: true });
        let tied = note.stroke == Stroke::Bow { tied: true };
        let f = hz(note.midi as f32);
        let grace = note.grace.map(|g| hz(g as f32) / f);
        let wave = strings.get(note.midi, 1.0);
        let (rise, fall) = (
            if tied { 0.014 } else { 0.034 },
            if tied_on { 0.016 } else { 0.07 },
        );
        // A bow that turns lets go a little before the next stroke.
        let length = if tied_on { note.len + 0.008 } else { note.len * 0.97 };
        let first = (note.at * SR) as usize;
        let count = ((length + fall) * SR) as usize;
        let mut phase = 0.31;
        let wander = noise.next();
        let (mut arm, mut slow) = (0.0, 0.0);
        for i in 0..count.min(out.len().saturating_sub(first)) {
            let t = i as f32 / SR;
            let swell = 0.84 + 0.16 * (std::f32::consts::PI * (t / length).min(1.0)).sin();
            let on = ease(t / rise) * ease((length + fall - t) / fall);
            let rate = 5.4 + 0.5 * wander;
            let quiver = 0.0085 * ease((t - 0.10) / 0.22) * (TAU * rate * t + wander).sin();
            let drift = 0.0016 * (TAU * 0.9 * t + 3.0 * wander).sin();
            let scoop = if tied { 0.0 } else { -0.012 * (1.0 - ease(t / 0.045)) };
            // The arm is not a wheel: it presses and eases all the time.
            let grain = noise.next();
            slow += 0.0022 * (grain - slow);
            arm += 0.0022 * (slow - arm);
            let live = 1.0 + 9.0 * arm;
            let touch = match grace {
                Some(ratio) if (0.045..0.095).contains(&t) => ratio,
                _ => 1.0,
            };
            let place = turn(&mut phase, f * touch * (1.0 + quiver + drift + scoop + 0.03 * arm));
            let bite = if tied { 0.0 } else { 0.35 * (-t / 0.05).exp() };
            let press = (on * swell * live * note.loud + bite).clamp(0.0, 1.0);
            let sound = wave.dull.at(place) * (1.0 - press) + wave.bright.at(place) * press;
            out[first + i] += on * swell * live * note.loud * sound;
            // The hair rasps where the string slips, once a turn.
            let slip = 0.45 + 0.55 * (1.0 - place).powi(3);
            let scrape = 0.11 + if tied { 0.0 } else { 0.28 * (1.0 - ease(t / 0.05)) };
            hair[first + i] += on * live * note.loud * scrape * slip * grain;
        }
    }
    // The open strings keep to the bow: where the air rests, so do they.
    let mut bow = vec![0.0_f32; out.len()];
    for note in bowed {
        let (from, to) = (note.at * SR, (note.at + note.len * 0.97) * SR);
        for slot in bow
            .iter_mut()
            .take(to as usize)
            .skip(from as usize)
        {
            *slot = note.loud;
        }
    }
    let mut phases = [0.1, 0.6];
    let mut weight = 0.0;
    for note in open {
        let pair = [note.midi, note.midi + 7];
        for midi in pair {
            strings.get(midi, 0.8);
        }
        let first = (note.at * SR) as usize;
        let count = (note.len * SR) as usize;
        for i in first..(first + count).min(out.len()) {
            weight += 0.0012 * (bow[i] - weight);
            for (midi, phase) in pair.iter().zip(&mut phases) {
                let wave = &strings.0[midi];
                let place = turn(phase, hz(*midi as f32) * 1.0006);
                out[i] += 0.075 * weight * (0.6 * wave.dull.at(place) + 0.4 * wave.bright.at(place));
            }
        }
    }
    filter(
        &mut hair,
        &mut [Biquad::band(3100.0, 0.8), Biquad::high(900.0, 0.7)],
    );
    for (sample, hair) in out.iter_mut().zip(&hair) {
        *sample += hair;
    }
    // A deep, flat body hollowed out of one piece: a low boom of air, the
    // belly, and the nose of the bridge.
    filter(
        out,
        &mut [
            Biquad::high(150.0, 0.7),
            Biquad::peak(283.0, 7.0, 4.0),
            Biquad::peak(360.0, 8.0, -5.0),
            Biquad::peak(462.0, 9.0, 8.0),
            Biquad::peak(545.0, 10.0, 6.0),
            Biquad::peak(640.0, 9.0, -6.0),
            Biquad::peak(790.0, 9.0, 5.0),
            Biquad::peak(980.0, 7.0, -6.0),
            Biquad::peak(1180.0, 8.0, 4.0),
            Biquad::peak(1420.0, 6.0, -5.0),
            Biquad::peak(1760.0, 7.0, 4.0),
            Biquad::peak(2450.0, 1.3, 8.0),
            Biquad::low(9000.0, 0.7),
        ],
    );
}

use std::f32::consts::TAU;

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
