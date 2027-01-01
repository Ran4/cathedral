//! What the players of the city play. The tunes are written down as notes
//! (`tunes`), given out among those who play together (`arrange`) and made
//! into one sound for each of them (`synth`).
//!
//! The crate knows nothing of the game or of the simulation, and has no
//! clock, files or threads, so that a tune can be listened to without
//! either: `cargo run -p cathedral-music --example listen -- OUTDIR`.

mod arrange;
mod dsp;
mod score;
mod synth;
mod tunes;

pub use arrange::{Company, Event, Performance, Player, Stroke};
pub use synth::{
    Instrument, Instruments, Recorded, Slip, Sound, applause, mix, practise, render, through_a_wall,
};

/// Samples a second of all that this crate renders.
pub const RATE: u32 = 32_000;

/// The seven tunes that are known in the taverns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tune {
    WaterKnowsOne,
    DryRace,
    ButchersOx,
    RainOnTheReeds,
    ThreeWentInWalking,
    OneMoreTurn,
    Lamplighter,
}

impl Tune {
    pub const ALL: [Self; 7] = [
        Self::WaterKnowsOne,
        Self::DryRace,
        Self::ButchersOx,
        Self::RainOnTheReeds,
        Self::ThreeWentInWalking,
        Self::OneMoreTurn,
        Self::Lamplighter,
    ];

    /// The name by which the simulation, a save and a file know it.
    pub fn id(self) -> &'static str {
        match self {
            Self::WaterKnowsOne => "the_water_knows_one",
            Self::DryRace => "the_dry_race",
            Self::ButchersOx => "the_butchers_ox",
            Self::RainOnTheReeds => "rain_on_the_reeds",
            Self::ThreeWentInWalking => "three_went_in_walking",
            Self::OneMoreTurn => "one_more_turn",
            Self::Lamplighter => "three_notes_for_the_lamplighter",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tune| tune.id() == id)
    }
}

#[cfg(test)]
mod tests;
