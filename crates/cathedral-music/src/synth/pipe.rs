//! The pipe: three holes and one hand, and all its notes are overblown.

use super::takes::{self, Held, choose};
use crate::arrange::Event;

pub(super) fn pipe(out: &mut [f32], blown: &[Event]) {
    let notes = takes::pipe();
    let mut turns = [0_usize; 128];
    let joins = |a: &Event, b: &Event| b.at - (a.at + a.len) < 0.03 && a.midi != b.midi;
    for (index, note) in blown.iter().enumerate() {
        let joined = blown.get(index + 1).is_some_and(|next| joins(note, next));
        let after = index
            .checked_sub(1)
            .is_some_and(|before| joins(&blown[before], note));
        let turn = &mut turns[note.midi.clamp(0, 127) as usize];
        *turn += 1;
        Held {
            from: choose(notes, 0, note.midi, note.len, *turn),
            at: note.at,
            len: if joined {
                note.len + 0.006
            } else {
                note.len * 0.9 - 0.02
            },
            fall: if joined { 0.016 } else { 0.05 },
            tied: after,
            midi: note.midi as f32,
            grace: note.grace,
            own: 0.4,
            quiver: if note.len > 0.35 { 0.07 } else { 0.0 },
            loud: note.loud,
            swing: index as f32,
        }
        .play(out);
    }
}

#[cfg(test)]
mod tests {
    use super::super::takes::tests::{note, pitch};
    use super::*;
    use crate::{arrange::Stroke, dsp::SR};

    #[test]
    fn the_piper_hits_every_note_of_the_tunes() {
        for midi in 69..=93 {
            let mut out = vec![0.0; (0.8 * SR) as usize];
            pipe(&mut out, &[note(Stroke::Blow, 0.1, 0.6, midi)]);
            let heard = pitch(&out, 0.3, midi);
            assert!(
                (heard - midi as f32).abs() < 0.13,
                "{midi} sounds as {heard}"
            );
        }
    }
}
