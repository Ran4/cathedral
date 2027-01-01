//! A fiddle made of bow strokes that real violinists played into a microphone
//! (`scripts/music/strokes.py`, which names them and their licences). Every
//! note is one of those strokes, or the middle of one where the bow goes on
//! without turning, brought to its pitch.

use crate::arrange::{Event, Stroke};
use crate::dsp::{SR, ease};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Where in every stroke the bow takes hold of the string, in seconds.
const LEAD: f32 = 0.060;

struct Recorded {
    midi: i32,
    /// How far it is off its pitch as a whole, and every 10 ms about that,
    /// in semitones.
    mean: f32,
    about: Vec<f32>,
    /// What can go round and round when a note is longer than the stroke.
    round: Option<(f32, f32)>,
    samples: Vec<f32>,
}

impl Recorded {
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
}

fn unpack(bytes: &[u8]) -> Option<Vec<Recorded>> {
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
    let mut rest = bytes.strip_prefix(b"STROKES1")?;
    let count = u16::from_le_bytes(half(&mut rest)?);
    (0..count)
        .map(|_| {
            let [midi, _] = half(&mut rest)?;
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
                .map(|s| f32::from(i16::from_le_bytes(*s)) / (0.22 * 32767.0))
                .collect();
            Some(Recorded {
                midi: i32::from(midi),
                mean,
                about,
                // A little before the end, for the curve looks two samples ahead.
                round: (to > from).then_some((from as f32 - 4.0, to as f32 - 4.0)),
                samples,
            })
        })
        .collect()
}

fn fiddler() -> &'static [Recorded] {
    static STROKES: OnceLock<Vec<Recorded>> = OnceLock::new();
    STROKES.get_or_init(|| {
        unpack(include_bytes!("../../assets/fiddler.strokes")).expect("the strokes of the fiddler")
    })
}

/// How one note is to be taken out of a stroke.
struct Bowing<'a> {
    from: &'a Recorded,
    /// Seconds from the beginning, and how long until the bow lets go.
    at: f32,
    len: f32,
    fall: f32,
    tied: bool,
    midi: f32,
    grace: Option<i32>,
    /// How much of what the stroke itself was off is left in it, as a whole
    /// and from moment to moment.
    own: (f32, f32),
    quiver: f32,
    loud: f32,
    /// Where in its turn whatever swings begins.
    swing: f32,
}

impl Bowing<'_> {
    fn play(&self, out: &mut [f32]) {
        let strike = if self.tied { 0.0 } else { 0.035 };
        let first = ((self.at - strike).max(0.0) * SR) as usize;
        let end = self.len + strike + self.fall;
        // Into the middle of the stroke, or to where the hair takes hold.
        let mut place = SR * if self.tied { LEAD + 0.30 } else { LEAD - 0.045 };
        let wanted = self.midi - self.from.midi as f32;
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
                let off =
                    self.from.mean * (1.0 - self.own.0) + self.from.off(place) * (1.0 - self.own.1);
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

/// The stroke for a note: the nearest in pitch, and another as near where
/// there is one, so that the same note twice is not the same sound twice.
fn choose(strokes: &[Recorded], midi: i32, turn: usize, among: usize) -> &Recorded {
    let apart = |s: &Recorded| ((s.midi - midi).abs(), s.midi);
    let near = strokes.iter().map(apart).min().unwrap_or_default();
    let alike = || strokes.iter().filter(|s| apart(s) == near);
    alike()
        .nth(turn % alike().count().clamp(1, among))
        .expect("strokes to choose from")
}

fn tied(note: &Event) -> bool {
    note.stroke == Stroke::Bow { tied: true }
}

/// The air, or a pair of long notes, and the open strings that the flat bridge
/// lets the bow touch at the same time.
pub(super) fn fiddle(out: &mut [f32], bowed: &[Event], open: &[Event]) {
    let strokes = fiddler();
    let mut turns = [0_usize; 128];
    for (index, note) in bowed.iter().enumerate() {
        let next = bowed[index + 1..]
            .iter()
            .find(|n| n.at > note.at + 0.02)
            .filter(|n| n.at < note.at + note.len + 0.08);
        let tied_on = next.is_some_and(tied);
        let turn = &mut turns[note.midi.clamp(0, 127) as usize];
        *turn += 1;
        Bowing {
            from: choose(strokes, note.midi, *turn, 2),
            at: note.at,
            len: if tied_on {
                note.len + 0.010
            } else {
                note.len * 0.97 - 0.030
            },
            fall: if tied_on { 0.018 } else { 0.050 },
            tied: tied(note),
            midi: note.midi as f32,
            grace: note.grace,
            own: (0.15, 0.35),
            quiver: if note.len > 0.4 { 0.09 } else { 0.0 },
            loud: note.loud,
            swing: index as f32,
        }
        .play(out);
    }
    // The open strings keep to the bow: where the air rests, so do they.
    let mut bow = vec![0.0_f32; out.len()];
    for note in bowed {
        let (from, to) = (note.at * SR, (note.at + note.len * 0.97) * SR);
        for slot in bow.iter_mut().take(to as usize).skip(from as usize) {
            *slot = note.loud;
        }
    }
    let mut under = vec![0.0; out.len()];
    for (index, note) in open.iter().enumerate() {
        for midi in [note.midi, note.midi + 7] {
            Bowing {
                from: choose(strokes, midi, index, 1),
                at: note.at,
                len: note.len,
                fall: 0.040,
                tied: index > 0,
                midi: midi as f32,
                grace: None,
                own: (0.0, 0.5),
                quiver: 0.0,
                loud: 0.16,
                swing: 0.0,
            }
            .play(&mut under);
        }
    }
    let mut weight = 0.0;
    for ((slot, under), bow) in out.iter_mut().zip(&under).zip(&bow) {
        weight += 0.0012 * (bow - weight);
        *slot += weight * under;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strokes_are_read_and_cover_what_is_played() {
        assert_eq!(fiddler().len(), 20);
        for s in fiddler() {
            assert!(
                s.samples.iter().any(|x| x.abs() > 1.0),
                "{} is silent",
                s.midi
            );
            assert!(s.mean.abs() < 0.5 && s.about.iter().all(|a| a.abs() < 1.3));
            let (from, to) = s.round.expect("all of them can be held");
            assert!(from > 0.3 * SR && to - from > 0.3 * SR);
            assert!(to as usize <= s.samples.len());
        }
        assert!(unpack(b"version https://git-lfs.github.com/spec/v1").is_none());
    }

    fn bow(at: f32, len: f32, midi: i32) -> Event {
        Event {
            at,
            len,
            stroke: Stroke::Bow { tied: false },
            midi,
            loud: 1.0,
            grace: None,
            syllable: "",
        }
    }

    /// The pitch of the fifth of a second from `from`, in semitones: the one
    /// whose first overtones together are the strongest.
    fn pitch(out: &[f32], from: f32, about: i32) -> f32 {
        let samples = &out[(from * SR) as usize..((from + 0.2) * SR) as usize];
        let strength = |midi: f32| -> f32 {
            (1..=4)
                .map(|n| {
                    let step = TAU * n as f32 * crate::dsp::hz(midi) / SR;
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

    #[test]
    fn the_fiddler_hits_every_note_of_the_tunes() {
        for midi in 50..=79 {
            let mut out = vec![0.0; (0.8 * SR) as usize];
            fiddle(&mut out, &[bow(0.1, 0.6, midi)], &[]);
            let heard = pitch(&out, 0.3, midi);
            assert!(
                (heard - midi as f32).abs() < 0.13,
                "{midi} sounds as {heard}"
            );
        }
    }

    #[test]
    fn a_long_note_is_held_to_its_end_and_no_longer() {
        let mut out = vec![0.0; (4.5 * SR) as usize];
        fiddle(&mut out, &[bow(0.5, 3.4, 69)], &[bow(0.5, 3.4, 50)]);
        let loud = |from: f32, to: f32| {
            let part = &out[(from * SR) as usize..(to * SR) as usize];
            (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
        };
        for tenth in 7..38 {
            let t = tenth as f32 / 10.0;
            assert!(loud(t, t + 0.1) > 0.4, "{} at {t} s", loud(t, t + 0.1));
        }
        assert_eq!(loud(0.0, 0.4), 0.0);
        assert_eq!(loud(4.1, 4.5), 0.0);
    }
}
