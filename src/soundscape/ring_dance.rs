//! The shoes of those who dance at the Hungry Ox, and how they laugh at whoever stamps in the wrong
//! place (`cathedral_sim::evening::ring`).
//!
//! Every foot comes down when `ring::dances` has it come down, by the same clock as the music and the
//! legs. One sound does for all of them, from the middle of the floor. The player's own stamp is heard
//! as soon as the key is down, from under them.

use super::*;
use crate::{
    city::hungry_ox,
    controller::PlayerCamera,
    evening::{PlayerEvening, Press},
    smart_actors::music::NowPlaying,
};
use cathedral_sim::{
    evening::{
        EveningAct,
        ring::{Act, dances},
    },
    music::Tune,
};

#[cfg(test)]
mod tests;

const RATE: u32 = 22_050;
const REACH_M: f32 = 26.0;
/// What is left of it through a wall or a floor.
const THROUGH_WALLS: f32 = 0.25;
/// Nobody hears the steps that they missed while the picture stood still.
const MISSED_S: f64 = 0.25;
/// As many as the sound of all their shoes is made for.
const SHOES: usize = 7;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, prepare).add_systems(Update, hear);
}

#[derive(Resource)]
struct Shoes {
    stamp: Handle<AudioSource>,
    step: Handle<AudioSource>,
    own: Handle<AudioSource>,
    laugh: Handle<AudioSource>,
}

fn prepare(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut add = |samples: Vec<f32>| {
        sources.add(AudioSource {
            bytes: pcm16_wav(&samples, RATE).into(),
        })
    };
    commands.insert_resource(Shoes {
        stamp: add(shoes(SHOES, 1.0, 3)),
        step: add(shoes(SHOES, 0.0, 5)),
        own: add(shoes(1, 1.0, 9)),
        laugh: add(laughter()),
    });
}

/// How far the ears have followed a dance, and how often they have heard laughter.
#[derive(Default)]
struct Heard {
    dance: Option<(Tune, f64)>,
    until: f64,
    laughs: u32,
}

/// What is to be heard between two moments of a dance: whether anybody put a foot down, and whether
/// they stamped.
fn steps(tune: Tune, from: f64, to: f64) -> Option<bool> {
    let dance = dances::of(tune)?;
    let feet = [dances::Foot::Left, dances::Foot::Right];
    let landings = feet.iter().flat_map(|foot| dance.landings(*foot));
    let now = landings.filter(|step| from < step.at && step.at <= to);
    now.map(|step| step.stamps).reduce(|a, b| a || b)
}

#[allow(clippy::too_many_arguments)]
fn hear(
    mut commands: Commands,
    time: Res<Time>,
    evening: Option<Res<PlayerEvening>>,
    music: Option<Res<NowPlaying>>,
    shoes: Option<Res<Shoes>>,
    activity: Option<Res<AudioActivity>>,
    settings: Option<Res<crate::config::PersistedConfig>>,
    mut presses: MessageReader<Press>,
    ears: Query<&GlobalTransform, With<PlayerCamera>>,
    mut heard: Local<Heard>,
    land: Land,
) {
    let stamp = EveningAct::Ring(Act::Stamp);
    let stamps = presses.read().filter(|press| press.0 == stamp).count() > 0;
    let (Some(evening), Some(music), Some(shoes), Ok(ear)) = (evening, music, shoes, ears.single())
    else {
        return;
    };
    let view = &evening.view.ring;
    let laughs = std::mem::replace(&mut heard.laughs, view.laughs) < view.laughs;
    let Some(hands) = &view.ring else {
        heard.dance = None;
        return;
    };
    let clock = time.elapsed_secs_f64();
    let now = clock + music.offset();
    let from = std::mem::replace(&mut heard.until, now);
    let same = std::mem::replace(&mut heard.dance, hands.dance) == hands.dance;
    if settings.is_some_and(|settings| !settings.0.smart_actors.sounds.enabled) || music.adrift {
        return;
    }
    let ear = ear.translation();
    let middle = land.over(hands.middle.as_vec3()) - Vec3::Y * 0.8;
    if ear.distance_squared(middle) > REACH_M * REACH_M {
        return;
    }
    let busy = activity.is_some_and(|activity| activity.busy);
    let wall = if hungry_ox::below(land.level(ear)) { 1.0 } else { THROUGH_WALLS };
    let mut play = |clip: &Handle<AudioSource>, at: Vec3, gain: f32, speed: f32| {
        let (base_gain, busy_gain) = (gain * wall, 0.4);
        let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
        commands.spawn((
            Name::new("Soundscape: the ring at the Hungry Ox"),
            PlayingSoundscapeOneShot {
                spawned_at: clock,
                base_gain,
                busy_gain,
                current_gain,
            },
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::DESPAWN
                .with_speed(speed)
                .with_volume(Volume::Linear(current_gain))
                .with_spatial(true)
                .with_spatial_scale(spatial_scale(REACH_M)),
            Transform::from_translation(at),
        ));
    };
    if stamps && view.player.is_some() {
        play(&shoes.own, ear - Vec3::Y * 1.5, 0.85, 1.0);
    }
    if laughs {
        play(&shoes.laugh, middle + Vec3::Y * 1.5, 0.55, 1.0);
    }
    let Some((tune, began)) = hands.dance.filter(|_| same && hands.cut.is_none()) else {
        return;
    };
    if now - from > MISSED_S {
        return;
    }
    if let Some(stamped) = steps(tune, from - began, now - began) {
        let many = (hands.people.len() as f32 / SHOES as f32).sqrt().min(1.2);
        // No two steps are quite alike.
        let speed = 0.95 + 0.1 * (now * 7.3).fract() as f32;
        let (clip, gain) = if stamped { (&shoes.stamp, 0.9) } else { (&shoes.step, 0.30) };
        play(clip, middle, gain * many, speed);
    }
}

/// From 0 to 1, always the same for the same number.
fn chance(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / (1 << 24) as f32
}

fn tone(cycles: f32) -> f32 {
    (std::f32::consts::TAU * cycles).sin()
}

/// So many shoes that come down on old boards at very nearly the same time, flat and hard (`stamps` is
/// 1) or as in a step (0): the floor on its joists, the board, and the leather.
fn shoes(count: usize, stamps: f32, seed: u32) -> Vec<f32> {
    let mut seed = 0x51f0_a7e3_u32.wrapping_mul(seed);
    let seconds = 0.30 + 0.22 * stamps;
    let mut sound = vec![0.0_f32; (seconds * RATE as f32) as usize];
    for _ in 0..count {
        let late = if count == 1 { 0.0 } else { 0.034 * chance(&mut seed) };
        let loud = (0.65 + 0.35 * chance(&mut seed)) / (count as f32).sqrt();
        let own = 0.90 + 0.22 * chance(&mut seed);
        // Of a step one hears the sole slide before the heel is down.
        let slides = (1.0 - stamps) * (0.03 + 0.03 * chance(&mut seed));
        let mut soft = 0.0_f32;
        for (i, sample) in sound.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32 - late;
            let noise = 2.0 * chance(&mut seed) - 1.0;
            if t < 0.0 {
                continue;
            }
            soft += (noise - soft) * (0.16 + 0.22 * stamps);
            let hit = t - slides;
            let mut all = (1.0 - stamps) * 0.10 * soft * tone(0.5 * (t / 0.09).min(1.0));
            if hit >= 0.0 {
                let mode = |hz: f32, loss: f32| tone(hz * own * hit) * (-loss * hit).exp();
                let floor = 0.62 * mode(71.0, 15.0) + 0.34 * mode(113.0, 21.0) + 0.16 * mode(167.0, 30.0);
                let board = 0.16 * mode(318.0, 62.0) + 0.10 * mode(547.0, 85.0) + 0.05 * mode(905.0, 120.0);
                let leather = 0.34 * soft * (-150.0 * hit).exp();
                let quick = (hit * 900.0).min(1.0);
                all += quick * (floor * (0.25 + 0.75 * stamps) + board + leather * (0.5 + 0.5 * stamps));
            }
            *sample += loud * all;
        }
    }
    fade(&mut sound);
    sound
}

/// No louder than full, and gone at the end.
fn fade(sound: &mut [f32]) {
    let most = sound.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
    let long = sound.len() as f32;
    for (i, sample) in sound.iter_mut().enumerate() {
        let end = ((long - i as f32) / (0.15 * long)).min(1.0);
        *sample *= 0.86 * end / most.max(1e-6);
    }
}

/// Five of them, good-natured: each a few breathy "ha"s that fall, in a throat and a mouth of their
/// own.
fn laughter() -> Vec<f32> {
    let mut seed = 0x1a06_88c1_u32;
    let mut sound = vec![0.0_f32; (1.9 * RATE as f32) as usize];
    for (pitch, mouth, begins, beats, pace) in [
        (168.0, 0.92, 0.00, 6, 0.196),
        (296.0, 1.14, 0.09, 7, 0.172),
        (141.0, 0.88, 0.21, 5, 0.214),
        (334.0, 1.20, 0.30, 5, 0.181),
        (252.0, 1.10, 0.13, 6, 0.203),
    ] {
        let (mut phase, mut air) = (0.0_f32, 0.0_f32);
        let drift = chance(&mut seed);
        for (i, sample) in sound.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32 - begins;
            let noise = 2.0 * chance(&mut seed) - 1.0;
            air += (noise - air) * 0.42;
            let beat = (t / pace).floor();
            if t < 0.0 || beat >= beats as f32 {
                continue;
            }
            let x = t / pace - beat;
            let done = beat / beats as f32;
            // The breath comes first, then the voice, and then it is shut off.
            let breath = (1.0 - ((x - 0.16) / 0.16).abs()).max(0.0);
            let voice = (((x - 0.14) / 0.10).clamp(0.0, 1.0) * ((0.74 - x) / 0.26).clamp(0.0, 1.0)).sqrt();
            let hz = pitch * (1.14 - 0.30 * done - 0.16 * x + 0.03 * tone(1.3 * t + drift));
            phase = (phase + hz / RATE as f32).fract();
            let mut throat = 0.0;
            for n in 1..=18 {
                let f = hz * n as f32;
                let band = |centre: f32, width: f32| 1.0 / (1.0 + ((f - centre * mouth) / width).powi(2));
                let open = band(760.0, 130.0) + 0.62 * band(1240.0, 170.0) + 0.26 * band(2680.0, 260.0);
                throat += (open + 0.05) * tone(phase * n as f32) / (n as f32).sqrt();
            }
            let loud = 1.0 - 0.55 * done;
            *sample += loud * (0.34 * voice * throat + 0.16 * breath * air + 0.03 * voice * air);
        }
    }
    fade(&mut sound);
    sound
}
