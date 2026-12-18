//! House sounds follow contact, independently of locks and door actions.
use super::*;
use crate::smart_actors::home_doors::{Contact, animate};

const LATCH_RANGE: f32 = 12.;
const CATCH_AT: f32 = 0.107;

pub(super) fn install(app: &mut App) {
    app.add_message::<Contact>()
        .add_systems(Startup, prepare)
        .add_systems(PostUpdate, play.after_ignore_deferred(animate));
}

#[derive(Resource)]
struct Latch(Handle<AudioSource>);

fn prepare(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    commands.insert_resource(Latch(sources.add(AudioSource {
        bytes: Arc::from(latch_wav()),
    })));
}

/// A short, damped plank resonance followed by the pin falling and
/// bouncing on iron. One shared mono buffer keeps the delay sample-accurate.
fn latch_wav() -> Vec<u8> {
    use std::f32::consts::TAU;
    const RATE: u32 = 22_050;
    let mut samples = Vec::with_capacity(RATE as usize / 2);
    let mut seed = 0x94cc_b710_u32;
    let mut low = 0.;
    for i in 0..RATE / 2 {
        let t = i as f32 / RATE as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        low += (noise - low) * 0.17;
        let knock = (t * 440.).min(1.) * (-30. * t).exp();
        let plank = knock
            * (0.36 * (TAU * 115. * t).sin()
                + 0.20 * (TAU * 262. * t).sin()
                + 0.28 * low
                + 0.09 * noise * (-180. * t).exp());
        let pin = |age: f32| {
            let s = age.max(0.);
            let hit = (s * 2400.).min(1.) * (-41. * s).exp();
            hit * (0.25 * (TAU * 891. * s).sin()
                + 0.16 * (TAU * 2443. * s).sin()
                + 0.09 * (TAU * 3817. * s).sin()
                + 0.23 * (noise - low) * (-140. * s).exp())
        };
        samples.push(plank + pin(t - CATCH_AT) + 0.28 * pin(t - CATCH_AT - 0.048));
    }
    pcm16_wav(&samples, RATE)
}

fn play(
    mut commands: Commands,
    time: Res<Time>,
    mut contacts: MessageReader<Contact>,
    listener: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    sounds: Res<SoundscapeAssets>,
    latch: Res<Latch>,
) {
    let busy = activity.is_some_and(|a| a.busy);
    let ear = listener.single().ok().map(|t| t.translation);
    for &contact in contacts.read() {
        let (position, radius, base_gain, busy_gain, speed) = match contact {
            Contact::Step { at, left } => {
                let shoe = SoundscapeSound::CobbleFootstep.descriptor();
                (
                    at,
                    shoe.radius_m,
                    0.62 * shoe.gain,
                    shoe.busy_gain,
                    if left { 0.96 } else { 1.04 },
                )
            }
            Contact::Latch { at } => (at, LATCH_RANGE, 0.85, 0.38, 1.),
        };
        if !ear.is_some_and(|p| p.distance_squared(position) <= radius * radius) {
            continue;
        }
        let (name, clip) = match contact {
            Contact::Step { .. } => (
                "Shoe on the doorstep",
                sounds.get(SoundscapeSound::CobbleFootstep),
            ),
            Contact::Latch { .. } => ("House latch", latch.0.clone()),
        };
        let current_gain = if busy {
            base_gain * busy_gain
        } else {
            base_gain
        };
        commands.spawn((
            Name::new(name),
            PlayingSoundscapeOneShot {
                spawned_at: time.elapsed_secs_f64(),
                base_gain,
                busy_gain,
                current_gain,
            },
            AudioPlayer::new(clip),
            PlaybackSettings::DESPAWN
                .with_speed(speed)
                .with_volume(Volume::Linear(current_gain))
                .with_spatial(true)
                .with_spatial_scale(spatial_scale(radius)),
            Transform::from_translation(position),
        ));
    }
}

#[cfg(test)]
mod tests;
