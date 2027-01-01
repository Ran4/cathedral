//! The sound of each of the players, out of their strokes alone.

use crate::Tune;
use crate::arrange::{Company, Event, Performance, Player, Stroke};
use crate::dsp::{Biquad, Noise, SR, filter, walls};
use std::collections::BTreeMap;
use std::sync::Arc;

mod bowed;
mod drums;
mod pipe;
mod plucked;
mod strokes;
mod voice;

pub use strokes::{Slip, practise};

/// What makes a sound of its own. Each can be made by something else than what this crate
/// reckons out: see [`Instruments::with`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Instrument {
    Fiddle,
    Pipe,
    Tabor,
    Gittern,
    Timbrel,
    HurdyGurdy,
    /// The hands of the guests.
    Claps,
    /// The voices: the singer with the timbrel, Gude at the gittern, old Colm at the wheel, and
    /// the whole room.
    Petronel,
    Gude,
    Colm,
    Guests,
}

/// How strong a sound comes out.
#[derive(Clone, Copy)]
enum Strength {
    /// Brought to this, measured where it sounds at all.
    Even(f32),
    /// Times this. A beat on a skin is as strong as it is struck.
    Struck(f32),
}

impl Instrument {
    pub const ALL: [Self; 11] = [
        Self::Fiddle,
        Self::Pipe,
        Self::Tabor,
        Self::Gittern,
        Self::Timbrel,
        Self::HurdyGurdy,
        Self::Claps,
        Self::Petronel,
        Self::Gude,
        Self::Colm,
        Self::Guests,
    ];

    /// What `player` has in hand, and the voice.
    pub fn of(player: Player) -> &'static [Self] {
        match player {
            Player::Fiddle => &[Self::Fiddle],
            Player::PipeAndTabor => &[Self::Pipe, Self::Tabor],
            Player::Gittern => &[Self::Gittern, Self::Gude],
            Player::Singer => &[Self::Petronel, Self::Timbrel],
            Player::HurdyGurdy => &[Self::HurdyGurdy, Self::Colm],
            Player::Room => &[Self::Guests, Self::Claps],
        }
    }

    /// Whether it is this that sounds at `stroke`, in the part of a player who has it.
    pub fn sounds_at(self, stroke: Stroke) -> bool {
        match self {
            Self::Fiddle => matches!(stroke, Stroke::Bow { .. } | Stroke::Open),
            Self::HurdyGurdy => matches!(stroke, Stroke::Bow { .. } | Stroke::Jerk),
            Self::Pipe => stroke == Stroke::Blow,
            Self::Tabor => stroke == Stroke::Drum,
            Self::Gittern => stroke == Stroke::Pluck,
            Self::Timbrel => stroke == Stroke::Shake,
            Self::Claps => stroke == Stroke::Clap,
            Self::Petronel | Self::Gude | Self::Colm | Self::Guests => stroke == Stroke::Sing,
        }
    }

    /// Beside the others.
    fn strength(self) -> Strength {
        match self {
            Self::Fiddle => Strength::Even(0.105),
            Self::Pipe => Strength::Even(0.05),
            Self::Tabor => Strength::Struck(0.5),
            Self::Gittern | Self::Gude => Strength::Even(0.07),
            Self::Timbrel => Strength::Struck(0.2),
            Self::HurdyGurdy => Strength::Even(0.1),
            Self::Claps => Strength::Struck(0.34),
            Self::Petronel => Strength::Even(0.115),
            Self::Colm => Strength::Even(0.12),
            Self::Guests => Strength::Even(0.085),
        }
    }
}

/// Whatever can make the sound of an [`Instrument`] out of the notes.
pub trait Sound: Send + Sync {
    /// Writes what is heard of `strokes`, which are those of one instrument and by time, into
    /// `out`: [`crate::RATE`] samples a second from the beginning of `played` to its end, silent
    /// until now. The caller brings it to its strength beside the others.
    fn play(&self, played: &Performance, strokes: &[Event], out: &mut [f32]);
}

impl<F: Fn(&Performance, &[Event], &mut [f32]) + Send + Sync> Sound for F {
    fn play(&self, played: &Performance, strokes: &[Event], out: &mut [f32]) {
        self(played, strokes, out);
    }
}

/// What this crate makes by itself: out of strokes that somebody played for the fiddle, and for the
/// others out of nothing but the notes.
fn reckoned(instrument: Instrument, played: &Performance, strokes: &[Event], out: &mut [f32]) {
    let bowed = |strokes: &[Event]| -> (Vec<Event>, Vec<Event>) {
        let bowed = |e: &Event| matches!(e.stroke, Stroke::Bow { .. });
        strokes.iter().partition(|e| bowed(e))
    };
    match instrument {
        Instrument::Fiddle => {
            let (bow, open) = bowed(strokes);
            strokes::fiddle(out, &bow, &open);
        }
        Instrument::HurdyGurdy => {
            let (keys, jerks) = bowed(strokes);
            bowed::hurdy_gurdy(out, &keys, &jerks, played.tonic());
        }
        Instrument::Pipe => pipe::pipe(out, strokes),
        Instrument::Tabor => drums::tabor(out, strokes),
        Instrument::Gittern => plucked::gittern(out, strokes),
        Instrument::Timbrel => drums::timbrel(out, strokes),
        Instrument::Claps => drums::claps(out, strokes),
        Instrument::Petronel => voice::sing(out, strokes, &voice::PETRONEL),
        Instrument::Gude => voice::sing(out, strokes, &voice::GUDE),
        Instrument::Colm => voice::sing(out, strokes, &voice::COLM),
        Instrument::Guests => voice::guests(out, strokes),
    }
}

/// Recordings of whole tunes, each from its beginning and at [`crate::RATE`]: a voice that has sung
/// these very notes. A tune without one is silent.
#[derive(Clone, Default)]
pub struct Recorded(pub BTreeMap<Tune, Vec<f32>>);

impl Sound for Recorded {
    fn play(&self, played: &Performance, _strokes: &[Event], out: &mut [f32]) {
        if let Some(take) = self.0.get(&played.tune) {
            let len = take.len().min(out.len());
            out[..len].copy_from_slice(&take[..len]);
        }
    }
}

/// What every instrument and every voice sounds like. Those that nobody has given another sound
/// are reckoned out here.
#[derive(Clone, Default)]
pub struct Instruments(BTreeMap<Instrument, Arc<dyn Sound>>);

impl Instruments {
    /// The same, but `instrument` sounds like `sound`.
    #[must_use]
    pub fn with(mut self, instrument: Instrument, sound: Arc<dyn Sound>) -> Self {
        self.0.insert(instrument, sound);
        self
    }

    /// All that `player` plays and sings, in one track as long as the tune. Every track is at the
    /// strength that it has beside the others.
    pub fn render(&self, played: &Performance, player: Player) -> Vec<f32> {
        let part = played.part(player);
        let mut out = vec![0.0; (played.seconds * SR) as usize];
        for &instrument in Instrument::of(player) {
            let strokes = part.iter().filter(|e| instrument.sounds_at(e.stroke));
            let strokes: Vec<Event> = strokes.copied().collect();
            if strokes.is_empty() {
                continue;
            }
            let mut alone = vec![0.0; out.len()];
            match self.0.get(&instrument) {
                Some(sound) => sound.play(played, &strokes, &mut alone),
                None => reckoned(instrument, played, &strokes, &mut alone),
            }
            let gain = match instrument.strength() {
                Strength::Even(to) => {
                    level(&mut alone, to);
                    1.0
                }
                Strength::Struck(gain) => gain,
            };
            add(&mut out, &alone, gain);
        }
        if played.company == Company::Band {
            out = walls(&out, 0.20);
        }
        for sample in &mut out {
            *sample = soften(*sample);
        }
        out
    }
}

/// [`Instruments::render`], with every sound reckoned out.
pub fn render(played: &Performance, player: Player) -> Vec<f32> {
    Instruments::default().render(played, player)
}

/// Nothing is ever cut off square: what is over two thirds is rounded.
fn soften(x: f32) -> f32 {
    const KNEE: f32 = 0.66;
    let over = x.abs() - KNEE;
    if over <= 0.0 {
        x
    } else {
        x.signum() * (KNEE + (1.0 - KNEE) * (over / (1.0 - KNEE)).tanh() * 0.98)
    }
}

fn add(out: &mut [f32], other: &[f32], gain: f32) {
    for (a, b) in out.iter_mut().zip(other) {
        *a += b * gain;
    }
}

/// Bring what sounds to one strength, measured where it does sound.
fn level(samples: &mut [f32], to: f32) {
    let loud: Vec<f32> = samples
        .chunks(SR as usize / 20)
        .map(|c| c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32)
        .collect();
    let top = loud.iter().copied().fold(0.0, f32::max);
    let (sum, count) = loud
        .iter()
        .filter(|&&e| e > top * 0.01)
        .fold((0.0, 0), |(s, n), e| (s + e, n + 1));
    if count > 0 && sum > 0.0 {
        let gain = to / (sum / count as f32).sqrt();
        samples.iter_mut().for_each(|x| *x *= gain);
    }
}

/// Several tracks as one.
pub fn mix(tracks: &[(f32, &[f32])]) -> Vec<f32> {
    let len = tracks.iter().map(|(_, t)| t.len()).max().unwrap_or(0);
    let mut out = vec![0.0; len];
    for (gain, track) in tracks {
        add(&mut out, track, *gain);
    }
    out.iter_mut().for_each(|x| *x = soften(*x));
    out
}

/// What is left of a track behind a wall or under a floor.
pub fn through_a_wall(samples: &[f32]) -> Vec<f32> {
    let mut out = samples.to_vec();
    filter(
        &mut out,
        &mut [
            Biquad::low(420.0, 0.7),
            Biquad::low(900.0, 0.6),
            Biquad::peak(130.0, 1.0, 4.0),
        ],
    );
    out
}

/// A room that liked it: some thirty hands for `seconds`, thinning out.
pub fn applause(seconds: f32, seed: u32) -> Vec<f32> {
    let mut out = vec![0.0; ((seconds + 0.4) * SR) as usize];
    let mut noise = Noise(seed | 1);
    let mut claps = Vec::new();
    for _ in 0..26 {
        let starts = 0.35 * (noise.next() + 1.0);
        let stops = seconds * (0.55 + 0.225 * (noise.next() + 1.0));
        let pace = 0.19 + 0.05 * (noise.next() + 1.0);
        let loud = 0.35 + 0.3 * (noise.next() + 1.0);
        let mut at = starts;
        while at < stops {
            let fade = ((stops - at) / 0.9).clamp(0.25, 1.0);
            claps.push((at, loud * fade, noise.next()));
            at += pace * (1.0 + 0.13 * noise.next());
        }
    }
    drums::hands(&mut out, &claps, seed ^ 0x51ed);
    level(&mut out, 0.1);
    let mut out = walls(&out, 0.25);
    out.iter_mut().for_each(|x| *x = soften(*x));
    out
}
