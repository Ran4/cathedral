//! Strings under a bow, and under the wheel of a hurdy-gurdy.

use super::takes::{self, Held, choose};
use crate::arrange::{Event, Stroke};
use crate::dsp::{Biquad, Noise, SR, ease, filter};
use std::f32::consts::TAU;

fn tied(note: &Event) -> bool {
    note.stroke == Stroke::Bow { tied: true }
}

/// The air, or a pair of long notes, and the open strings that the flat bridge
/// lets the bow touch at the same time.
pub(super) fn fiddle(out: &mut [f32], bowed: &[Event], open: &[Event]) {
    let strokes = takes::fiddle();
    let mut turns = [0_usize; 128];
    for (index, note) in bowed.iter().enumerate() {
        let next = bowed[index + 1..]
            .iter()
            .find(|n| n.at > note.at + 0.02)
            .filter(|n| n.at < note.at + note.len + 0.08);
        let tied_on = next.is_some_and(tied);
        let turn = &mut turns[note.midi.clamp(0, 127) as usize];
        *turn += 1;
        Held {
            from: choose(strokes, 0, note.midi, note.len, *turn),
            at: note.at,
            len: if tied_on {
                note.len + 0.010
            } else {
                note.len * 0.97 - 0.030
            },
            fall: if tied_on { 0.018 } else { 0.050 },
            tied: tied(note),
            midi: note.midi as f32,
            grace: note.grace,
            own: 0.35,
            quiver: if note.len > 0.4 { 0.09 } else { 0.0 },
            loud: note.loud,
            swing: index as f32,
        }
        .play(out);
    }
    // The open strings keep to the bow: where the air rests, so do they.
    let mut bow = vec![0.0_f32; out.len()];
    for note in bowed {
        let (from, to) = (note.at * SR, (note.at + note.len * 0.97) * SR);
        for slot in bow.iter_mut().take(to as usize).skip(from as usize) {
            *slot = note.loud;
        }
    }
    let mut under = vec![0.0; out.len()];
    for (index, note) in open.iter().enumerate() {
        for midi in [note.midi, note.midi + 7] {
            Held {
                from: choose(strokes, 0, midi, note.len, 0),
                at: note.at,
                len: note.len,
                fall: 0.040,
                tied: index > 0,
                midi: midi as f32,
                grace: None,
                own: 0.5,
                quiver: 0.0,
                loud: 0.16,
                swing: 0.0,
            }
            .play(&mut under);
        }
    }
    let mut weight = 0.0;
    for ((slot, under), bow) in out.iter_mut().zip(&under).zip(&bow) {
        weight += 0.0012 * (bow - weight);
        *slot += weight * under;
    }
}

/// A wheel for a bow: it never stops, so a key that goes down says so with a
/// click and the same note twice needs a flick of the one above. Three drones
/// sound all the while, and the loose bridge of one rattles when the wheel is
/// jerked.
pub(super) fn hurdy_gurdy(out: &mut [f32], keys: &[Event], jerks: &[Event], tonic: i32) {
    let Some(last) = keys.last() else { return };
    let strings = takes::wheel();
    let starts = (keys[0].at - 0.55).max(0.02);
    let stops = last.at + last.len;
    let whole = |t: f32| ease((t - starts) / 0.5) * ease((stops + 0.45 - t) / 0.55);
    // The wheel is never quite round.
    let round = |t: f32| {
        1.0 + 0.10 * (TAU * 1.85 * t).sin()
            + 0.06 * (TAU * 3.7 * t + 0.8).sin()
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
    let held = |from, at: f32, until: f32, key: Option<&Event>, midi: i32, loud| Held {
        from,
        at,
        len: until - at,
        fall: 0.018,
        // The key stops the string at once, and the wheel is there already.
        tied: true,
        midi: midi as f32,
        grace: key.and_then(|key| key.grace),
        own: 0.25,
        quiver: 0.0,
        loud,
        swing: 0.0,
    };

    let mut air = vec![0.0; out.len()];
    let mut turns = [0_usize; 128];
    for (index, key) in keys.iter().enumerate() {
        let at = if index == 0 { starts } else { key.at };
        let until = keys.get(index + 1).map_or(stops + 0.5, |next| next.at);
        let turn = &mut turns[key.midi.clamp(0, 127) as usize];
        *turn += 1;
        let from = choose(strings, 0, key.midi, until - at, *turn);
        held(from, at, until, Some(key), key.midi, key.loud).play(&mut air);
    }
    let mut drones = vec![0.0; out.len()];
    for (midi, loud) in [(tonic - 12, 0.26), (tonic - 5, 0.20), (tonic, 0.16)] {
        let from = choose(strings, 1, midi, 0.0, 0);
        held(from, starts, stops + 0.5, None, midi, loud).play(&mut drones);
    }
    // The air is over them.
    filter(&mut drones, &mut [Biquad::low(1800.0, 0.6)]);
    // The loose bridge: what it beats against the belly has no low notes.
    let mut rattle = vec![0.0; out.len()];
    let trumpet = choose(strings, 1, 40, 0.0, 0);
    held(trumpet, starts, stops + 0.5, None, tonic - 12, 1.0).play(&mut rattle);
    filter(
        &mut rattle,
        &mut [Biquad::high(1100.0, 0.7), Biquad::high(900.0, 0.7)],
    );

    let mut noise = Noise(0x77d1_052b);
    let (mut index, mut click) = (0, 0.0_f32);
    let (from, to) = ((starts * SR) as usize, ((stops + 0.5) * SR) as usize);
    for (i, slot) in out.iter_mut().enumerate().take(to).skip(from) {
        let t = i as f32 / SR;
        while keys.get(index + 1).is_some_and(|k| k.at <= t) {
            index += 1;
            click = 1.0;
        }
        click *= 0.9965;
        let push = jerked[i];
        *slot += whole(t)
            * ((round(t) + 0.25 * push) * (air[i] + drones[i])
                + 1.8 * push * rattle[i]
                + 0.12 * click * noise.next());
    }
    filter(out, &mut [Biquad::high(120.0, 0.7)]);
}

#[cfg(test)]
mod tests {
    use super::super::takes::tests::{loud, note, pitch};
    use super::*;

    const BOW: Stroke = Stroke::Bow { tied: false };

    #[test]
    fn the_fiddler_hits_every_note_of_the_tunes() {
        for midi in 50..=79 {
            let mut out = vec![0.0; (0.8 * SR) as usize];
            fiddle(&mut out, &[note(BOW, 0.1, 0.6, midi)], &[]);
            let heard = pitch(&out, 0.3, midi);
            assert!(
                (heard - midi as f32).abs() < 0.13,
                "{midi} sounds as {heard}"
            );
        }
    }

    #[test]
    fn a_long_note_is_held_to_its_end_and_no_longer() {
        let mut out = vec![0.0; (4.5 * SR) as usize];
        let long = |midi| [note(BOW, 0.5, 3.4, midi)];
        fiddle(&mut out, &long(69), &long(50));
        for tenth in 7..38 {
            let t = tenth as f32 / 10.0;
            let heard = loud(&out, t, t + 0.1);
            assert!(heard > 0.4, "{heard} at {t} s");
        }
        assert_eq!(loud(&out, 0.0, 0.4), 0.0);
        assert_eq!(loud(&out, 4.1, 4.5), 0.0);
    }

    #[test]
    fn the_keys_stop_the_string_where_they_should() {
        for midi in 57..=81 {
            let mut out = vec![0.0; (2.0 * SR) as usize];
            hurdy_gurdy(&mut out, &[note(BOW, 0.7, 0.8, midi)], &[], 50);
            let heard = pitch(&out, 1.0, midi);
            assert!(
                (heard - midi as f32).abs() < 0.13,
                "{midi} sounds as {heard}"
            );
        }
    }

    #[test]
    fn a_jerk_of_the_wheel_is_heard() {
        let keys = [note(BOW, 0.7, 1.6, 69)];
        let (mut plain, mut jerked) = (vec![0.0; 96_000], vec![0.0; 96_000]);
        hurdy_gurdy(&mut plain, &keys, &[], 50);
        hurdy_gurdy(&mut jerked, &keys, &[note(Stroke::Jerk, 1.5, 0.1, 0)], 50);
        let apart: Vec<f32> = jerked.iter().zip(&plain).map(|(a, b)| a - b).collect();
        assert!(loud(&apart, 1.5, 1.6) > 0.2, "{}", loud(&apart, 1.5, 1.6));
        assert!(loud(&apart, 1.0, 1.49) < 0.001);
    }
}
