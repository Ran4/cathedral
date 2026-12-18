//! Two breathy, falling grunts at the doorstep. No actor percepts.
use super::*;
use crate::smart_actors::pigs::{AtDoor, GRUNTS};

const RADIUS: f32 = 14.;
const RATE: u32 = 22_050;

/// A rough glottal pulse train through the nasal and throat resonances.
/// Bake one mono clip on the first *nearby* arrival. The smaller pigs
/// play it a little faster, in step with the lift of their snouts.
fn grunts() -> Vec<u8> {
    use std::f32::consts::TAU;
    let rate = RATE as f32;
    let mut pcm = vec![0.; RATE as usize * 6 / 5];
    let mut seed = 0x34bf_90a1_u32;
    let poles = [345., 765., 1460.].map(|f| Vec2::from_angle(TAU * f / rate));
    for (start, duration, gain) in GRUNTS {
        let start = (start * rate) as usize;
        let n = (duration * rate) as usize;
        let mut phase = 0.;
        let mut modes = [Vec2::ZERO; 3];
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let breath = seed as i32 as f32 / i32::MAX as f32;
            let pitch = 87. + 38. * (1. - t) + 10. * (TAU * 1.5 * t).sin();
            phase += (pitch * gain.sqrt() + 28. * breath) / rate;
            let mut voice = 0.036 * breath;
            if phase >= 1. {
                phase -= 1.;
                voice += 0.64 + 0.25 * breath;
            }
            let mut sample = 0.;
            for (j, mode) in modes.iter_mut().enumerate() {
                *mode = poles[j].rotate(*mode) * [0.992, 0.986, 0.973][j];
                mode.x += voice;
                sample += mode.y * [0.92, 0.59, 0.34][j];
            }
            let envelope = (t * 16.).min(1.) * ((1. - t) * 3.2).min(1.);
            pcm[start + i] = 0.81 * sample.tanh() * gain * envelope;
        }
    }
    pcm16_wav(&pcm, RATE)
}

pub(super) fn grunt_at_door(
    mut commands: Commands,
    time: Res<Time>,
    arrivals: Query<(&AtDoor, &Transform), Added<AtDoor>>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut clip: Local<Option<Handle<AudioSource>>>,
) {
    let Ok(listener) = player.single() else {
        return;
    };
    for (pig, transform) in &arrivals {
        let nose = transform.transform_point(Vec3::new(0., 0.39, -0.56));
        if listener.translation.distance_squared(nose) > RADIUS * RADIUS {
            continue;
        }
        let clip = clip.get_or_insert_with(|| {
            sources.add(AudioSource {
                bytes: Arc::from(grunts()),
            })
        });
        let base_gain = 0.61;
        let busy_gain = 0.29;
        let current_gain = base_gain
            * if activity.as_ref().is_some_and(|a| a.busy) {
                busy_gain
            } else {
                1.
            };
        commands.spawn((
            Name::new("Pig at its door"),
            PlayingSoundscapeOneShot {
                spawned_at: time.elapsed_secs_f64(),
                base_gain,
                busy_gain,
                current_gain,
            },
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::DESPAWN
                .with_spatial(true)
                .with_spatial_scale(spatial_scale(RADIUS))
                .with_volume(Volume::Linear(current_gain))
                .with_speed(pig.pitch),
            Transform::from_translation(nose),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bounded_mono_grunts_with_silence_between_them() {
        let wav = grunts();
        assert_eq!(wav, grunts());
        let mut reader = hound::WavReader::new(std::io::Cursor::new(wav)).unwrap();
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.spec().sample_rate, RATE);
        let samples: Vec<_> = reader
            .samples::<i16>()
            .map(|x| f32::from(x.unwrap()) / f32::from(i16::MAX))
            .collect();
        assert_eq!(samples.len(), RATE as usize * 6 / 5);
        assert!(samples.iter().all(|s| s.abs() <= 0.82));
        let power = |a: f32, b: f32| {
            let pulse = &samples[(a * RATE as f32) as usize..(b * RATE as f32) as usize];
            (pulse.iter().map(|x| x * x).sum::<f32>() / pulse.len() as f32).sqrt()
        };
        assert_eq!(power(0., 0.05), 0.);
        assert_eq!(power(0.45, 0.81), 0.);
        assert_eq!(power(1.15, 1.2), 0.);
        let first = power(0.06, 0.44);
        let second = power(0.82, 1.14);
        assert!((0.05..0.40).contains(&first), "first RMS {first}");
        assert!((0.035..first).contains(&second), "second RMS {second}");
    }

    #[test]
    fn one_spatial_clip_per_near_arrival_ducked_under_speech() {
        // Inspect requests without an audio plugin, sink or output device.
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<AudioSource>>()
            .insert_resource(AudioActivity { busy: true })
            .add_systems(Update, grunt_at_door);
        app.world_mut()
            .spawn((PlayerController::default(), Transform::IDENTITY));
        app.world_mut()
            .spawn((AtDoor { pitch: 1. }, Transform::from_xyz(24., 0., 0.)));
        app.update();
        assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
        let pig = Transform::from_xyz(2., 0., 0.).with_rotation(Quat::from_rotation_y(1.2));
        app.world_mut().spawn((AtDoor { pitch: 1.06 }, pig));
        app.update();
        app.update();
        let mut sounds = app
            .world_mut()
            .query::<(&PlayingSoundscapeOneShot, &PlaybackSettings, &Transform)>();
        let (mix, settings, origin) = sounds.single(app.world()).unwrap();
        assert_eq!(
            origin.translation,
            pig.transform_point(Vec3::new(0., 0.39, -0.56))
        );
        assert!(settings.spatial && settings.speed == 1.06);
        assert!(mix.current_gain > 0. && mix.current_gain < mix.base_gain / 3.);
        app.world_mut().resource_mut::<AudioActivity>().busy = false;
        app.world_mut().spawn((AtDoor { pitch: 0.94 }, pig));
        app.update();
        assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 1);
        assert_eq!(sounds.iter(app.world()).count(), 2);
        assert!(
            sounds
                .iter(app.world())
                .any(|(s, _, _)| s.current_gain == s.base_gain)
        );
    }
}
