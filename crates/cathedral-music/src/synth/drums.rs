//! Skins, jingles and hands.

use super::takes::{self, Take};
use crate::arrange::{Company, Event};
use crate::dsp::{Noise, SR, ease};

/// One after the other, and each a little higher or lower than the last time.
fn strokes(out: &mut [f32], takes: &[&Take], hits: &[Event], early: f32, seed: u32) {
    let mut noise = Noise(seed);
    for (turn, hit) in hits.iter().enumerate() {
        // Not the same hand or the same spot twice running.
        let take = takes[turn % takes.len()];
        take.strike(out, hit.at - early, 0.3 * noise.next(), hit.loud, 9.0, 1.0);
    }
}

/// A small drum hung from the wrist, with one gut string across the skin that
/// buzzes at every stroke.
pub(super) fn tabor(out: &mut [f32], hits: &[Event]) {
    // The soft strokes are others than the hard ones, and not those played softly.
    for kind in [0, 1] {
        let hits: Vec<Event> = hits
            .iter()
            .filter(|hit| (hit.loud > 0.6) == (kind == 0))
            .copied()
            .collect();
        let takes: Vec<&Take> = takes::tabor().iter().filter(|t| t.kind == kind).collect();
        strokes(out, &takes, &hits, 0.0, 0x5d2f_8a31);
    }
}

/// A hoop with a thin skin and loose brass plates.
pub(super) fn timbrel(out: &mut [f32], shakes: &[Event]) {
    let takes: Vec<&Take> = takes::timbrel().iter().collect();
    strokes(out, &takes, shakes, 0.004, 0x62b9_3cd7);
}

/// The `nth` of the guests claps along, a little before or after the others, and with hands that
/// are larger or smaller than theirs.
pub(super) fn claps(out: &mut [f32], beats: &[Event], nth: u8) {
    let takes = || takes::claps().iter().filter(|t| t.kind == nth % 2);
    let takes: Vec<&Take> = takes()
        .cycle()
        .skip(nth.into())
        .take(takes().count())
        .collect();
    let mut noise = Noise(0x0c4e_71fb ^ (u32::from(nth) + 1).wrapping_mul(0x9e37_79b9));
    let (size, late) = (1.5 * noise.next(), 0.012 * noise.next());
    for (turn, beat) in beats.iter().enumerate() {
        // Each has its loudest at 10 ms.
        let at = beat.at - 0.010 + late + 0.014 * noise.next();
        let up = size + 0.4 * noise.next();
        takes[turn % takes.len()].strike(out, at, up, beat.loud, 9.0, 1.0);
    }
}

/// Those who listened and liked it: a full room for the band, and a few on a square for one who
/// plays alone.
pub(super) fn applause(company: Company) -> Vec<f32> {
    let kind = u8::from(company == Company::Alone);
    let take = takes::applause().iter().find(|t| t.kind == kind);
    let samples = &take.expect("an applause").samples;
    let seconds = samples.len() as f32 / SR;
    let fades = |t: f32| ease(t / 0.15) * ease((seconds - t) / 1.2);
    let heard = |(i, x): (usize, &f32)| x * fades(i as f32 / SR);
    samples.iter().enumerate().map(heard).collect()
}
