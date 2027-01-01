//! Gut strings under a quill.

use super::takes::{self, choose};
use crate::arrange::Event;

/// A small lute with its back and neck of one piece.
pub(super) fn gittern(out: &mut [f32], plucked: &[Event]) {
    let strings = takes::gittern();
    let mut turns = [0_usize; 128];
    for (index, note) in plucked.iter().enumerate() {
        // The string rings until it is wanted again.
        let again = plucked[index + 1..]
            .iter()
            .take(24)
            .find(|n| n.midi == note.midi)
            .map_or(1.9, |n| n.at - note.at);
        let turn = &mut turns[note.midi.clamp(0, 127) as usize];
        *turn += 1;
        let string = choose(strings, 0, note.midi, 0.0, *turn);
        string.pluck(out, note.at, note.midi, note.loud, again.clamp(0.08, 1.9));
    }
}

#[cfg(test)]
mod tests {
    use super::super::takes::tests::{note, pitch};
    use super::*;
    use crate::{arrange::Stroke, dsp::SR};

    #[test]
    fn every_string_is_in_tune() {
        for midi in 50..=79 {
            let mut out = vec![0.0; (0.8 * SR) as usize];
            gittern(&mut out, &[note(Stroke::Pluck, 0.1, 0.6, midi)]);
            let heard = pitch(&out, 0.12, midi);
            assert!(
                (heard - midi as f32).abs() < 0.17,
                "{midi} sounds as {heard}"
            );
        }
    }
}
