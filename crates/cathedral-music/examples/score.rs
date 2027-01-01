//! Writes what is sung in a tune as lines of numbers, for a voice from outside:
//!
//! ```sh
//! cargo run -p cathedral-music --example score -- TUNE_ID band|alone
//! ```
//!
//! One line a syllable: the player, seconds from the start, seconds long, the
//! MIDI note, how loud and the syllable.

use cathedral_music::{Company, Performance, Stroke, Tune};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tune = Tune::ALL
        .into_iter()
        .find(|t| t.id() == args[0])
        .expect("the id of a tune");
    let company = if args[1] == "alone" {
        Company::Alone
    } else {
        Company::Band
    };
    let played = Performance::new(tune, company);
    println!("seconds\t{}", played.seconds);
    for &player in company.players() {
        for event in played.part(player) {
            if event.stroke == Stroke::Sing {
                println!(
                    "{player:?}\t{:.4}\t{:.4}\t{}\t{:.3}\t{}",
                    event.at, event.len, event.midi, event.loud, event.syllable
                );
            }
        }
    }
}
