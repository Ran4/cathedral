//! Writes the tunes to sound files, to be listened to without the game:
//!
//! ```sh
//! cargo run --release -p cathedral-music --example listen -- OUTDIR [TUNE_ID…] [--parts]
//! ```
//!
//! For every tune the band of the Hungry Ox and the one with the
//! hurdy-gurdy, and with `--parts` each player alone.

use cathedral_music::{Company, Performance, RATE, Tune, applause, mix, render, through_a_wall};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

fn write(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    let bytes = samples.len() as u32 * 2;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + bytes).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16_u32.to_le_bytes())?;
    file.write_all(&1_u16.to_le_bytes())?;
    file.write_all(&1_u16.to_le_bytes())?;
    file.write_all(&RATE.to_le_bytes())?;
    file.write_all(&(RATE * 2).to_le_bytes())?;
    file.write_all(&2_u16.to_le_bytes())?;
    file.write_all(&16_u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&bytes.to_le_bytes())?;
    for sample in samples {
        file.write_all(&((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())?;
    }
    file.flush()
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parts = args.iter().any(|a| a == "--parts");
    let mut names = args.iter().filter(|a| !a.starts_with("--"));
    let out = Path::new(names.next().expect("a directory to write to"));
    let wanted: Vec<&String> = names.collect();
    std::fs::create_dir_all(out)?;
    for tune in Tune::ALL {
        if !wanted.is_empty() && !wanted.iter().any(|w| *w == tune.id()) {
            continue;
        }
        for (company, name) in [(Company::Band, "band"), (Company::Alone, "alone")] {
            let start = std::time::Instant::now();
            let played = Performance::new(tune, company);
            let tracks: Vec<Vec<f32>> = company
                .players()
                .iter()
                .map(|&player| render(&played, player))
                .collect();
            let took = start.elapsed();
            let mixed: Vec<(f32, &[f32])> = tracks.iter().map(|t| (1.0, &t[..])).collect();
            let whole = mix(&mixed);
            write(&out.join(format!("{}_{name}.wav", tune.id())), &whole)?;
            if parts {
                for (player, track) in company.players().iter().zip(&tracks) {
                    let file = format!("{}_{name}_{player:?}.wav", tune.id());
                    write(&out.join(file), track)?;
                }
            }
            println!(
                "{:32} {name:5} {:5.1} s, rendered in {:4.0} ms",
                tune.id(),
                played.seconds,
                took.as_secs_f32() * 1000.0
            );
        }
    }
    if wanted.is_empty() {
        write(&out.join("applause_room.wav"), &applause(Company::Band))?;
        write(&out.join("applause_square.wav"), &applause(Company::Alone))?;
        let played = Performance::new(Tune::WaterKnowsOne, Company::Band);
        let all: Vec<Vec<f32>> = Company::Band
            .players()
            .iter()
            .map(|&p| render(&played, p))
            .collect();
        let all: Vec<(f32, &[f32])> = all.iter().map(|t| (1.0, &t[..])).collect();
        write(
            &out.join("through_the_floor.wav"),
            &through_a_wall(&mix(&all)),
        )?;
    }
    Ok(())
}
