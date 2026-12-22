//! No projectile, no owner, no speech cue. The stain and the sound
//! have exactly the same origin and onset, even on a long frame.
use super::*;
use crate::{
    city::pillory::{LINGER, impact_point},
    smart_actors::body::pillory::Duty,
};

#[cfg(test)]
mod tests;

const REACH_M: f32 = 14.0;
const FIRST_S: f64 = 3.0;

#[derive(Resource, Default, PartialEq)]
pub(crate) struct WetStrike(pub(crate) Option<f64>);

#[derive(Default)]
struct Turn {
    day: Option<i64>,
    next: f64,
    count: u32,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<WetStrike>()
        .add_systems(Update, strike.in_set(SoundscapeSet::ProjectActivity));
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_systems(Update, play.after(strike));
    }
}

fn strike(
    time: Res<Time>,
    duty: Option<Res<Duty>>,
    mut loads: MessageReader<WorldLoaded>,
    player: Query<&Transform, With<PlayerController>>,
    mut turn: Local<Turn>,
    mut hit: ResMut<WetStrike>,
    land: Land,
) {
    let now = time.elapsed_secs_f64();
    let day = duty.and_then(|d| d.day);
    if loads.read().count() > 0 || day != turn.day {
        *turn = Turn { day, ..default() };
        hit.set_if_neq(WetStrike(None));
    }
    let Some(day) = day else { return };
    let stock = land.over(impact_point());
    let close = player
        .single()
        .is_ok_and(|p| p.translation.distance_squared(stock) <= REACH_M * REACH_M);
    // Start the first wait on approach. Walking back and forth across
    // the boundary never buys another throw or resets the cooldown.
    if close && turn.next == 0.0 {
        turn.next = now + FIRST_S;
    }
    if close && now >= turn.next {
        let jitter = unit(stable_hash(&format!("pillory/{day}/{}", turn.count)));
        turn.next = now + 31.0 + 26.0 * jitter;
        turn.count += 1;
        *hit = WetStrike(Some(now));
    } else if hit.0.is_some_and(|start| now - start >= f64::from(LINGER)) {
        *hit = WetStrike(None);
    }
}

fn play(
    mut commands: Commands,
    hit: Res<WetStrike>,
    duty: Option<Res<Duty>>,
    activity: Option<Res<AudioActivity>>,
    mut clips: ResMut<Assets<AudioSource>>,
    mut cached: Local<Option<Handle<AudioSource>>>,
    land: Land,
) {
    if !hit.is_changed() || !duty.is_some_and(|d| d.sounds) {
        return;
    }
    let Some(spawned_at) = hit.0 else { return };
    let source = cached.get_or_insert_with(|| {
        clips.add(AudioSource {
            bytes: splat().into(),
        })
    });
    let base_gain = 0.86;
    let busy_gain = 0.32;
    let current_gain = base_gain
        * if activity.is_some_and(|a| a.busy) {
            busy_gain
        } else {
            1.0
        };
    commands.spawn((
        Name::new("Wet strike on the Bellstand pillory"),
        PlayingSoundscapeOneShot {
            spawned_at,
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(source.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(current_gain))
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(REACH_M)),
        Transform::from_translation(land.over(impact_point())),
    ));
}

// Synthesize once on demand. A short hollow knock excites the oak,
// then a spray of little bursts and rising bubble tones dies away.
fn splat() -> Vec<u8> {
    use std::f32::consts::TAU;
    const RATE: u32 = 22_050;
    let mut seed = 0xc107_e071_u32;
    let mut low = 0.0;
    let mut high = 0.0;
    let mut pcm = Vec::with_capacity(RATE as usize / 2);
    for i in 0..RATE / 2 {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        low += 0.083 * (noise - low);
        high += 0.67 * (noise - high);
        let oak = (0.32 * (TAU * 191.0 * t).sin()
            + 0.15 * (TAU * 473.0 * t).sin()
            + 0.079 * (TAU * 1036.0 * t).sin())
            * (-35.0 * t).exp();
        let mut wet = (high - low) * 0.34 * (-18.0 * t).exp();
        for (start, pitch, strength) in [
            (0.012, 371.0, 0.22),
            (0.028, 765.0, 0.15),
            (0.045, 546.0, 0.19),
            (0.073, 903.0, 0.11),
            (0.107, 482.0, 0.15),
            (0.149, 627.0, 0.085),
            (0.223, 862.0, 0.070),
            (0.337, 519.0, 0.054),
        ] {
            let dt = t - start;
            if dt >= 0.0 {
                let pop = (TAU * pitch * dt * (1.0 + 8.0 * dt)).sin();
                wet += strength
                    * (dt * 650.0).min(1.0)
                    * (-54.0 * dt).exp()
                    * (0.65 * pop + high - low);
            }
        }
        pcm.push((oak + wet) * (t * 750.0).min(1.0));
    }
    pcm16_wav(&pcm, RATE)
}
