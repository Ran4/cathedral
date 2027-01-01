//! Notes and strokes that were recorded one by one, or rather made by a model
//! that had been asked for a single one of them (`assets/SOURCES.md`, and
//! `scripts/music/takes.py`, which cuts them out). Every note of a tune is one
//! of them, or the middle of one where the bow, the breath or the wheel goes
//! on, brought to its pitch.

use crate::dsp::{SR, ease};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Where in what can be held the bow or the breath takes hold, in seconds.
const LEAD: f32 = 0.060;

pub(super) struct Take {
    /// Nought where it has no pitch.
    midi: i32,
    /// What sets some of a pack apart from the others: the drones of the
    /// wheel, the soft strokes on the drum, the applause of a square.
    pub kind: u8,
    /// How far it is off its pitch as a whole, and every 10 ms about that,
    /// in semitones.
    mean: f32,
    about: Vec<f32>,
    /// What can go round and round when a note is longer than the take.
    round: Option<(f32, f32)>,
    pub samples: Vec<f32>,
}

impl Take {
    fn off(&self, place: f32) -> f32 {
        let point = (place / SR * 100.0) as usize;
        self.about
            .get(point)
            .or(self.about.last())
            .copied()
            .unwrap_or(0.0)
    }

    /// Four points and the curve through them. `None` past the end.
    fn at(&self, place: f32) -> Option<f32> {
        let index = place as usize;
        let part = place - index as f32;
        let y = self.samples.get(index.checked_sub(1)?..index + 3)?;
        Some(
            y[1] + 0.5
                * part
                * (y[2] - y[0]
                    + part
                        * (2.0 * y[0] - 5.0 * y[1] + 4.0 * y[2] - y[3]
                            + part * (3.0 * (y[1] - y[2]) + y[3] - y[0]))),
        )
    }

    /// Whether a note of so many seconds can be made of it.
    fn lasts(&self, seconds: f32) -> bool {
        // A note may be a few semitones higher, and is over sooner then.
        self.round.is_some() || self.samples.len() as f32 > 1.25 * (seconds + 0.15) * SR
    }

    /// Lets it sound from `at` on and die away by itself, or within `damps` of a second once it
    /// has sounded for `rings`. `up` semitones over what it was.
    pub fn strike(&self, out: &mut [f32], at: f32, up: f32, loud: f32, rings: f32, damps: f32) {
        let pace = 2.0_f32.powf((up - self.mean) / 12.0);
        let first = (at.max(0.0) * SR) as usize;
        for (i, slot) in out.iter_mut().skip(first).enumerate() {
            let left = 1.0 - (i as f32 / SR - rings) / damps;
            let Some(sound) = self.at(1.0 + i as f32 * pace).filter(|_| left > 0.0) else {
                break;
            };
            *slot += loud * ease(left) * sound;
        }
    }

    /// As [`Self::strike`], for what is plucked and has a pitch.
    pub fn pluck(&self, out: &mut [f32], at: f32, midi: i32, loud: f32, rings: f32) {
        self.strike(out, at, (midi - self.midi) as f32, loud, rings, 0.12);
    }
}

fn unpack(bytes: &[u8]) -> Option<Vec<Take>> {
    fn take<'a>(rest: &mut &'a [u8], count: usize) -> Option<&'a [u8]> {
        let (head, tail) = rest.split_at_checked(count)?;
        *rest = tail;
        Some(head)
    }
    fn whole(rest: &mut &[u8]) -> Option<usize> {
        Some(u32::from_le_bytes(take(rest, 4)?.try_into().ok()?) as usize)
    }
    fn half(rest: &mut &[u8]) -> Option<[u8; 2]> {
        take(rest, 2)?.try_into().ok()
    }
    let mut rest = bytes.strip_prefix(b"NOTES001")?;
    let count = u16::from_le_bytes(half(&mut rest)?);
    (0..count)
        .map(|_| {
            let [midi, kind] = half(&mut rest)?;
            let mean = f32::from(i16::from_le_bytes(half(&mut rest)?)) / 100.0;
            let (len, from, to) = (whole(&mut rest)?, whole(&mut rest)?, whole(&mut rest)?);
            let points = usize::from(u16::from_le_bytes(half(&mut rest)?));
            let about = take(&mut rest, points)?
                .iter()
                .map(|&p| f32::from(p as i8) / 50.0)
                .collect();
            let samples = take(&mut rest, len * 2)?
                .as_chunks()
                .0
                .iter()
                .map(|s| f32::from(i16::from_le_bytes(*s)) / (0.16 * 32767.0))
                .collect();
            Some(Take {
                midi: i32::from(midi),
                kind,
                mean,
                about,
                // A little before the end, for the curve looks two samples ahead.
                round: (to > from).then_some((from as f32 - 4.0, to as f32 - 4.0)),
                samples,
            })
        })
        .collect()
}

macro_rules! packs {
    ($($name:ident)*) => {$(
        pub(super) fn $name() -> &'static [Take] {
            static TAKES: OnceLock<Vec<Take>> = OnceLock::new();
            TAKES.get_or_init(|| {
                unpack(include_bytes!(concat!("../../assets/", stringify!($name), ".notes")))
                    .expect(stringify!($name))
            })
        }
    )*};
}
packs!(fiddle pipe wheel gittern tabor timbrel claps applause);

/// The take for a note of `seconds`: the nearest in pitch of those that last so long, and another
/// as near where there is one, so that the same note twice is not the same sound twice.
pub(super) fn choose(takes: &[Take], kind: u8, midi: i32, seconds: f32, turn: usize) -> &Take {
    let apart = |t: &Take| ((t.midi - midi).abs(), t.midi);
    let fit = || takes.iter().filter(|t| t.kind == kind && t.lasts(seconds));
    let near = fit().map(apart).min().unwrap_or_default();
    let alike = || fit().filter(|t| apart(t) == near);
    alike()
        .nth(turn % alike().count().max(1))
        .expect("takes to choose from")
}

/// How one note is to be taken out of a take that can be held.
pub(super) struct Held<'a> {
    pub from: &'a Take,
    /// Seconds from the beginning, and how long until it is let go.
    pub at: f32,
    pub len: f32,
    pub fall: f32,
    /// The bow, the breath or the wheel was there already.
    pub tied: bool,
    pub midi: f32,
    pub grace: Option<i32>,
    /// How much of what the take itself was off is left in it from moment to moment.
    pub own: f32,
    pub quiver: f32,
    pub loud: f32,
    /// Where in its turn whatever swings begins.
    pub swing: f32,
}

impl Held<'_> {
    pub fn play(&self, out: &mut [f32]) {
        let strike = if self.tied { 0.0 } else { 0.035 };
        let first = ((self.at - strike).max(0.0) * SR) as usize;
        let end = self.len + strike + self.fall;
        // Into the middle of it, or to where it takes hold.
        let mut place = SR * if self.tied { LEAD + 0.15 } else { LEAD - 0.045 };
        let wanted = self.midi - self.from.midi as f32 - self.from.mean;
        let mut pace = 1.0;
        for (i, slot) in out
            .iter_mut()
            .skip(first)
            .take((end * SR) as usize)
            .enumerate()
        {
            let t = i as f32 / SR;
            // A hand is slow: twice a millisecond is often enough to ask it.
            if i % 16 == 0 {
                let off = self.from.off(place) * (1.0 - self.own);
                let quiver =
                    self.quiver * ease((t - 0.16) / 0.2) * (TAU * 5.3 * t + self.swing).sin();
                let touch = match self.grace {
                    Some(midi) if (0.045..0.095).contains(&(t - strike)) => midi as f32 - self.midi,
                    _ => 0.0,
                };
                pace = 2.0_f32.powf((wanted - off + quiver + touch) / 12.0);
            }
            let Some(sound) = self.from.at(place) else {
                break;
            };
            let on = ease(t / if self.tied { 0.016 } else { 0.010 }) * ease((end - t) / self.fall);
            *slot += on * self.loud * sound;
            place += pace;
            if let Some((from, to)) = self.from.round
                && place >= to
            {
                place -= to - from;
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::arrange::{Event, Stroke};

    #[test]
    fn every_pack_is_read() {
        let packs = [
            (fiddle(), 18),
            (pipe(), 9),
            (wheel(), 10),
            (gittern(), 9),
            (tabor(), 5),
            (timbrel(), 4),
            (claps(), 8),
            (applause(), 2),
        ];
        for (k, (takes, count)) in packs.into_iter().enumerate() {
            assert_eq!(takes.len(), count, "pack {k}");
            for take in takes {
                let at = (k, take.midi);
                assert!(take.samples.iter().any(|x| x.abs() > 1.0), "{at:?}");
                assert!(take.mean.abs() < 0.5, "{at:?}");
                assert!(take.about.iter().all(|a| a.abs() < 0.7), "{at:?}");
                if let Some((from, to)) = take.round {
                    assert!(from > 0.2 * SR && to - from > 0.5 * SR, "{at:?}");
                    assert!(to as usize <= take.samples.len(), "{at:?}");
                }
            }
        }
        assert!(unpack(b"version https://git-lfs.github.com/spec/v1").is_none());
    }

    pub fn note(stroke: Stroke, at: f32, len: f32, midi: i32) -> Event {
        Event {
            at,
            len,
            stroke,
            midi,
            loud: 1.0,
            grace: None,
            syllable: "",
        }
    }

    /// The pitch of the fifth of a second from `from`, in semitones: the one
    /// whose first overtones together are the strongest.
    pub fn pitch(out: &[f32], from: f32, about: i32) -> f32 {
        let samples = &out[(from * SR) as usize..((from + 0.2) * SR) as usize];
        let strength = |midi: f32| -> f32 {
            (1..=4)
                .map(|n| {
                    let step = TAU * n as f32 * 440.0 * 2.0_f32.powf((midi - 69.0) / 12.0) / SR;
                    let (sin, cos) =
                        samples
                            .iter()
                            .enumerate()
                            .fold((0.0, 0.0), |(s, c), (i, x)| {
                                let (ds, dc) = (step * i as f32).sin_cos();
                                (s + x * ds, c + x * dc)
                            });
                    sin.hypot(cos)
                })
                .sum()
        };
        (-25..=25)
            .map(|i| about as f32 + i as f32 * 0.04)
            .max_by(|a, b| strength(*a).total_cmp(&strength(*b)))
            .unwrap()
    }

    pub fn loud(out: &[f32], from: f32, to: f32) -> f32 {
        let part = &out[(from * SR) as usize..(to * SR) as usize];
        (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
    }
}
