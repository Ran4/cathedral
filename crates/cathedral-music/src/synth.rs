//! The sound of each of the players, out of their strokes alone.

use crate::arrange::{Company, Event, Performance, Player, Stroke};
use crate::dsp::{Biquad, Noise, SR, filter, walls};

mod bowed;
mod drums;
mod pipe;
mod plucked;
mod strokes;
mod voice;

pub use strokes::{Slip, practise};

/// All that one of them plays and sings, in one track as long as the tune.
/// Every track is at the strength that it has beside the others.
pub fn render(played: &Performance, player: Player) -> Vec<f32> {
    let part = played.part(player);
    let mut out = vec![0.0; (played.seconds * SR) as usize];
    let chosen = |wanted: fn(Stroke) -> bool| -> Vec<Event> {
        part.iter().copied().filter(|e| wanted(e.stroke)).collect()
    };
    let bowed = |s| matches!(s, Stroke::Bow { .. });
    let sung = chosen(|s| s == Stroke::Sing);
    match player {
        Player::Fiddle => {
            strokes::fiddle(&mut out, &chosen(bowed), &chosen(|s| s == Stroke::Open));
            level(&mut out, 0.105);
        }
        Player::PipeAndTabor => {
            pipe::pipe(&mut out, &chosen(|s| s == Stroke::Blow));
            level(&mut out, 0.05);
            let mut skin = vec![0.0; out.len()];
            drums::tabor(&mut skin, &chosen(|s| s == Stroke::Drum));
            add(&mut out, &skin, 0.5);
        }
        Player::Gittern => {
            plucked::gittern(&mut out, &chosen(|s| s == Stroke::Pluck));
            level(&mut out, 0.07);
            if !sung.is_empty() {
                let mut voice = vec![0.0; out.len()];
                voice::sing(&mut voice, &sung, &voice::GUDE);
                level(&mut voice, 0.07);
                add(&mut out, &voice, 1.0);
            }
        }
        Player::Singer => {
            if !sung.is_empty() {
                voice::sing(&mut out, &sung, &voice::PETRONEL);
                level(&mut out, 0.115);
            }
            let mut skin = vec![0.0; out.len()];
            drums::timbrel(&mut skin, &chosen(|s| s == Stroke::Shake));
            add(&mut out, &skin, 0.2);
        }
        Player::Room => {
            if !sung.is_empty() {
                voice::guests(&mut out, &sung);
                level(&mut out, 0.085);
            }
            let mut hands = vec![0.0; out.len()];
            drums::claps(&mut hands, &chosen(|s| s == Stroke::Clap));
            add(&mut out, &hands, 0.34);
        }
        Player::HurdyGurdy => {
            bowed::hurdy_gurdy(
                &mut out,
                &chosen(bowed),
                &chosen(|s| s == Stroke::Jerk),
                played.tonic(),
            );
            level(&mut out, 0.1);
            if !sung.is_empty() {
                let mut voice = vec![0.0; out.len()];
                voice::sing(&mut voice, &sung, &voice::COLM);
                level(&mut voice, 0.12);
                add(&mut out, &voice, 1.0);
            }
        }
    }
    if played.company == Company::Band {
        out = walls(&out, 0.20);
    }
    for sample in &mut out {
        *sample = soften(*sample);
    }
    out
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
