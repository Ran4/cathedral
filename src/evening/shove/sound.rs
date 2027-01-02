//! What is heard of a stroke: the coin over the wood, for as long as it glides and as loud as it is fast, a
//! clink when it meets the other one, and a knock when it goes down in the gutter. It is worked out from the
//! glide, and nobody in the city is told of it.

use std::f32::consts::TAU;

use bevy::{
    audio::{AudioPlayer, AudioSource, PlaybackSettings, SpatialScale, Volume},
    prelude::*,
};
use cathedral_sim::evening::shove::board::{Glide, STEP_S};

use super::{Board, place};
use crate::{ground::Land, smart_actors::AudioActivity, soundscape::pcm16_wav};

const RATE: u32 = 22_050;
/// From how far away one still hears it in the room.
const HEARD: f32 = 0.35;

/// The coin that one hears, which goes with the one that one sees.
#[derive(Component)]
pub(super) struct Heard(f64);

pub(super) fn sound(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    land: Land,
    board: Res<Board>,
    activity: Option<Res<AudioActivity>>,
    clips: Option<ResMut<Assets<AudioSource>>>,
    mut heard: Query<(&Heard, &mut Transform)>,
    mut last: Local<f64>,
) {
    let (Some(run), Some(mut clips)) = (&board.run, clips) else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let at = |now| place(&land).transform_point(run.coin(0, now).unwrap_or_default());
    for (one, mut pose) in &mut heard {
        if one.0 == run.began && run.goes(now) {
            pose.translation = at(now);
        }
    }
    // It is heard from when it is let go, and never a second time.
    if *last == run.began || run.seconds(now) < 0.0 || !run.goes(now) {
        return;
    }
    *last = run.began;
    let bytes = pcm16_wav(&of(&run.glide), RATE);
    let busy = activity.is_some_and(|activity| activity.busy);
    commands.spawn((
        Name::new("A coin over the long board"),
        Heard(run.began),
        AudioPlayer::new(clips.add(AudioSource {
            bytes: bytes.into(),
        })),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(if busy { 0.28 } else { 0.85 }))
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(HEARD)),
        Transform::from_translation(at(now)),
    ));
}

/// The whole stroke, from when the coin has left the line.
pub(super) fn of(glide: &Glide) -> Vec<f32> {
    let step = |t: f32| (f64::from(t) / STEP_S) as usize;
    let long = glide.seconds() as f32;
    // How fast each of the two goes at a step, and when it went over the edge.
    let fast = |which: usize, at: usize| -> f32 {
        let two = (glide.steps.get(at), glide.steps.get(at + 1));
        let (Some(a), Some(b)) = two else { return 0.0 };
        match (a[which], b[which]) {
            (Some(a), Some(b)) if !b.over => {
                ((b.at[0] - a.at[0]).hypot(b.at[1] - a.at[1]) / STEP_S) as f32
            }
            _ => 0.0,
        }
    };
    let falls: Vec<f32> = [0, 1]
        .into_iter()
        .filter(|&k| {
            glide
                .steps
                .first()
                .is_some_and(|first| first[k].is_some_and(|coin| !coin.over))
        })
        .filter_map(|k| {
            glide
                .steps
                .iter()
                .position(|now| now[k].is_some_and(|coin| coin.over))
        })
        .map(|at| (at as f64 * STEP_S) as f32 + super::FALLS_S * 0.9)
        .collect();
    let meets: Vec<f32> = glide
        .meets
        .iter()
        .map(|at| (*at as f64 * STEP_S) as f32)
        .collect();

    let mut seed = 0x51f3_09a7_u32;
    let (mut low, mut mid) = (0.0_f32, 0.0_f32);
    let all = ((long + 0.45) * RATE as f32) as usize;
    let samples = (0..all).map(|i| {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        let speed = fast(0, step(t)).max(0.8 * fast(1, step(t)));
        // Silver on waxed wood: a hiss that grows dull as it slows, over the hum of the planks.
        let share = (speed / 2.8).clamp(0.0, 1.0);
        low += (0.10 + 0.34 * share) * (noise - low);
        mid += 0.045 * (low - mid);
        let hiss = (low - mid) * 0.34 * share.powf(0.8);
        let hum = mid * 0.9 * share;
        let rings = |since: f32, tones: &[(f32, f32, f32)]| -> f32 {
            if since < 0.0 {
                return 0.0;
            }
            let all = tones.iter();
            all.map(|(hz, loud, dies)| loud * (TAU * hz * since).sin() * (-dies * since).exp())
                .sum()
        };
        let clinks = meets.iter().map(|at| {
            // Two coins that lie on wood ring short.
            rings(
                t - at,
                &[
                    (3_870.0, 0.20, 34.0),
                    (6_240.0, 0.13, 46.0),
                    (9_100.0, 0.06, 70.0),
                    (410.0, 0.10, 60.0),
                ],
            )
        });
        let knocks = falls.iter().map(|at| {
            let first = rings(
                t - at,
                &[
                    (235.0, 0.34, 42.0),
                    (620.0, 0.16, 60.0),
                    (3_300.0, 0.06, 55.0),
                ],
            );
            // It falls over and lies.
            first
                + 0.45
                    * rings(
                        t - at - 0.085,
                        &[(260.0, 0.30, 55.0), (3_450.0, 0.07, 60.0)],
                    )
        });
        (t * 160.0).min(1.0) * (hiss + hum) + clinks.sum::<f32>() + knocks.sum::<f32>()
    });
    samples.collect()
}
