//! What the singers and the guests have sung, each tune from its beginning to its end.
//! `scripts/music/voices.py` puts the recordings on the notes, and `assets/SOURCES.md` says how they
//! were made.
//!
//! A file is `SUNG0001`, a u32 count, and for each syllable a u32 of milliseconds and a u8 of MIDI
//! note, which are the notes that it was sung to. Then comes an mp3 of one channel at
//! [`crate::RATE`]. If a note is moved, the tune has to be sung to again.

use super::Instrument;
use crate::{Event, Tune};
use symphonia::core::{
    audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream,
};

const MAGIC: &[u8] = b"SUNG0001";

macro_rules! sung {
    ($($tune:ident $who:ident $(($nth:literal))? $file:literal)*) => {
        fn file(who: Instrument, tune: Tune) -> Option<&'static [u8]> {
            match (tune, who) {
                $((Tune::$tune, Instrument::$who $(($nth))?) =>
                    Some(include_bytes!(concat!("../../assets/sung/", $file, ".sung"))),)*
                _ => None,
            }
        }
    };
}

sung! {
    WaterKnowsOne Petronel "the_water_knows_one.petronel"
    WaterKnowsOne Gude "the_water_knows_one.gude"
    WaterKnowsOne Colm "the_water_knows_one.colm"
    WaterKnowsOne Guest(0) "the_water_knows_one.guest_0"
    WaterKnowsOne Guest(1) "the_water_knows_one.guest_1"
    WaterKnowsOne Guest(2) "the_water_knows_one.guest_2"
    WaterKnowsOne Guest(3) "the_water_knows_one.guest_3"
    WaterKnowsOne Guest(4) "the_water_knows_one.guest_4"
    WaterKnowsOne Guest(5) "the_water_knows_one.guest_5"
    WaterKnowsOne Guest(6) "the_water_knows_one.guest_6"
    RainOnTheReeds Petronel "rain_on_the_reeds.petronel"
    RainOnTheReeds Colm "rain_on_the_reeds.colm"
    ThreeWentInWalking Petronel "three_went_in_walking.petronel"
    ThreeWentInWalking Gude "three_went_in_walking.gude"
    ThreeWentInWalking Colm "three_went_in_walking.colm"
    ThreeWentInWalking Guest(0) "three_went_in_walking.guest_0"
    ThreeWentInWalking Guest(1) "three_went_in_walking.guest_1"
    ThreeWentInWalking Guest(2) "three_went_in_walking.guest_2"
    ThreeWentInWalking Guest(3) "three_went_in_walking.guest_3"
    ThreeWentInWalking Guest(4) "three_went_in_walking.guest_4"
    ThreeWentInWalking Guest(5) "three_went_in_walking.guest_5"
    ThreeWentInWalking Guest(6) "three_went_in_walking.guest_6"
}

/// The notes that a file was sung to, in seconds and semitones, and its mp3.
fn read(file: &'static [u8]) -> (Vec<(f32, i32)>, &'static [u8]) {
    let rest = file.strip_prefix(MAGIC).expect("a file of a song");
    let (count, rest) = rest.split_first_chunk().expect("how many notes it has");
    let (notes, sound) = rest.split_at(u32::from_le_bytes(*count) as usize * 5);
    let notes = notes.as_chunks::<5>().0.iter().map(|&[a, b, c, d, midi]| {
        let at = u32::from_le_bytes([a, b, c, d]);
        (at as f32 / 1000.0, i32::from(midi))
    });
    (notes.collect(), sound)
}

fn decode(mp3: &'static [u8], out: &mut [f32]) -> Result<usize, symphonia::core::errors::Error> {
    let source = MediaSourceStream::new(Box::new(std::io::Cursor::new(mp3)), Default::default());
    let options = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let probe = symphonia::default::get_probe();
    let mut file = probe
        .format(&Default::default(), source, &options, &Default::default())?
        .format;
    let track = file.default_track().expect("an mp3 has a track");
    let codecs = symphonia::default::get_codecs();
    let mut decoder = codecs.make(&track.codec_params, &DecoderOptions::default())?;
    let mut upto = 0;
    while let Ok(packet) = file.next_packet() {
        let heard = decoder.decode(&packet)?;
        let (spec, frames) = (*heard.spec(), heard.capacity() as u64);
        assert_eq!((spec.rate, spec.channels.count()), (crate::RATE, 1));
        let mut samples = SampleBuffer::<f32>::new(frames, spec);
        samples.copy_interleaved_ref(heard);
        // What the coder laid before the beginning and after the end is not of the song.
        let (before, after) = (packet.trim_start as usize, packet.trim_end as usize);
        let samples = samples.samples();
        let samples = &samples[before.min(samples.len())..samples.len().saturating_sub(after)];
        let len = samples.len().min(out.len() - upto);
        out[upto..upto + len].copy_from_slice(&samples[..len]);
        upto += len;
    }
    Ok(upto)
}

/// Lays what `who` sings of `tune` into `out`.
pub(super) fn sing(out: &mut [f32], who: Instrument, tune: Tune, notes: &[Event]) {
    let Some(file) = file(who, tune) else {
        debug_assert!(notes.is_empty(), "{who:?} has not sung {}", tune.id());
        return;
    };
    decode(read(file).1, out).expect("a song that can be read");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::takes::tests::loud;
    use crate::{Company, Performance, Player, RATE};

    /// Every song, with the notes that are to be sung.
    fn songs() -> impl Iterator<Item = (Instrument, Performance, Vec<Event>)> {
        let companies = [Company::Band, Company::Alone].into_iter();
        let played = companies.flat_map(|c| Tune::ALL.map(|tune| Performance::new(tune, c)));
        played.flat_map(|played| {
            let all = played.company.players().iter();
            let of = |player: &Player| {
                Some((
                    *player,
                    *Instrument::of(*player)
                        .iter()
                        .find(|i| i.sounds_at(crate::Stroke::Sing))?,
                ))
            };
            let singers: Vec<_> = all.filter_map(of).collect();
            singers.into_iter().filter_map(move |(player, who)| {
                let notes = played.part(player).iter();
                let notes: Vec<Event> =
                    notes.filter(|e| who.sounds_at(e.stroke)).copied().collect();
                (!notes.is_empty())
                    .then(|| (who, Performance::new(played.tune, played.company), notes))
            })
        })
    }

    #[test]
    fn whoever_sings_has_sung_these_very_notes() {
        let mut songs_sung = 0;
        for (who, played, notes) in songs() {
            let name = format!("{who:?} in {}", played.tune.id());
            let (sung, _) = read(file(who, played.tune).unwrap_or_else(|| panic!("{name}")));
            assert_eq!(
                sung.len(),
                notes.len(),
                "{name}: run scripts/music/voices.py"
            );
            for (note, (at, midi)) in notes.iter().zip(sung) {
                assert!(
                    (note.at - at).abs() < 0.002 && note.midi == midi,
                    "{name}: {} at {}: run scripts/music/voices.py",
                    note.midi,
                    note.at
                );
            }
            songs_sung += 1;
        }
        assert_eq!(songs_sung, 22);
    }

    /// The sound of every one begins with its first note and ends with its last.
    #[test]
    fn they_are_heard_when_they_sing() {
        for (who, played, notes) in songs() {
            let name = format!("{who:?} in {}", played.tune.id());
            let mut out = vec![0.0; (played.seconds * RATE as f32) as usize];
            sing(&mut out, who, played.tune, &notes);
            let (first, last) = (notes[0], notes[notes.len() - 1]);
            let while_sung = loud(&out, first.at, last.at + last.len);
            assert!(while_sung > 0.02, "{name}: {while_sung}");
            assert!(
                loud(&out, 0.0, first.at - 0.35) < while_sung * 0.01,
                "{name}"
            );
            let after = loud(&out, last.at + last.len + 0.4, played.seconds - 0.1);
            assert!(after < while_sung * 0.01, "{name}: {after}");
            let on = notes.iter().filter(|e| e.len > 0.15);
            let silent = on
                .clone()
                .filter(|e| loud(&out, e.at, e.at + e.len) < while_sung * 0.1)
                .count();
            assert!(
                silent * 50 <= on.count(),
                "{name}: {silent} notes cannot be heard"
            );
        }
    }
}
