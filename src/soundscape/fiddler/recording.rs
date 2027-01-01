//! "One More Turn", an eight-bar air in D Dorian, dotted quarter = 100, the
//! five ways that it is played, and what the neighbours have to say about it.
//! The notes are those of `cathedral_music::Tune::OneMoreTurn`.
//!
//! Put together note by note out of single strokes that a service made up
//! (`assets/sounds/fiddler/README.md`), and chosen by ear among four. Every
//! track starts with the bow, and the answers have the rest before their
//! entry in them, so that all of them can be started at once.

use super::{Part, Take};

macro_rules! sound {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/sounds/fiddler/", $name, ".mp3"))
    };
}

pub(super) fn of(part: Part) -> &'static [u8] {
    match part {
        // The leap to the high D goes too far, and the bow slips.
        Part::Rebec(Take::Sharp) => sound!("sharp"),
        // It falls short, and the bow slips.
        Part::Rebec(Take::Flat) => sound!("flat"),
        // It works. Two bars are still missing.
        Part::Rebec(Take::SixBars) => sound!("six_bars"),
        // All of it, and the very last note is too low.
        Part::Rebec(Take::SourEnding) => sound!("sour_ending"),
        Part::Rebec(Take::Clean) => sound!("clean"),
        // Comes in over the end of the scrape, four seconds from the start.
        Part::Cat(Take::Flat) => sound!("cat_flat"),
        Part::Cat(_) => sound!("cat_sharp"),
        // One pair of hands, ten seconds from the start.
        Part::Claps => sound!("claps"),
    }
}
