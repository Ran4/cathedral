//! A loaded wooden bearing giving a little at a time. Only the operator's
//! actual half-turns raise this sound. It never enters an actor's inbox.

use super::*;
use crate::city::treadwheel::Crane;

const RADIUS: f32 = 26.0;
const SAMPLE_RATE: u32 = 22_050;

/// Uneven stick-slip pulses excite three short-lived resonances in the
/// timber. Bake once on first use and share the mono source across strokes.
fn axle_wav() -> Vec<u8> {
    let rate = SAMPLE_RATE as f32;
    let count = SAMPLE_RATE as usize * 6 / 5;
    let mut samples = Vec::with_capacity(count);
    let mut seed = 0x516a_9431_u32;
    let mut phase = 0.0;
    let mut modes = [Vec2::ZERO; 3];
    let poles = [157.0, 381.0, 743.0].map(|f| Vec2::from_angle(std::f32::consts::TAU * f / rate));
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = seed as i32 as f32 / i32::MAX as f32;
        phase += (69.0 - 44.0 * t + 9.0 * (31.0 * t).sin() + 14.0 * noise) / rate;
        let mut drive = 0.015 * noise;
        if phase >= 1.0 {
            phase -= 1.0;
            drive += 0.64 + 0.25 * noise;
        }
        let mut sample = 0.0;
        for (j, mode) in modes.iter_mut().enumerate() {
            *mode = poles[j].rotate(*mode) * [0.997, 0.994, 0.989][j];
            mode.x += drive;
            sample += mode.y * [0.48, 0.30, 0.16][j];
        }
        let envelope = (t * 14.0).min(1.0) * ((1.0 - t) * 3.3).min(1.0);
        samples.push(sample.tanh() * envelope * (0.78 + 0.17 * (18.0 * t).sin()));
    }
    pcm16_wav(&samples, SAMPLE_RATE)
}

fn mix(now: f64, busy: bool) -> PlayingSoundscapeOneShot {
    let base_gain = 0.52;
    let busy_gain = 0.27;
    PlayingSoundscapeOneShot {
        spawned_at: now,
        base_gain,
        busy_gain,
        current_gain: base_gain * if busy { busy_gain } else { 1.0 },
    }
}

#[derive(Default)]
pub(super) struct AxleSound {
    clip: Option<Handle<AudioSource>>,
    next: f64,
}

pub(super) fn play_axle(
    mut commands: Commands,
    time: Res<Time>,
    crane: Option<Res<Crane>>,
    listener: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut axle: Local<AxleSound>,
) {
    let Some(at) = crane.and_then(|crane| crane.groan) else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let Ok(player) = listener.single() else {
        return;
    };
    if now < axle.next || player.translation.distance_squared(at) > RADIUS * RADIUS {
        return;
    }
    // At 10×/60× let the previous stroke die away before admitting another.
    axle.next = now + 1.6;
    let source = axle.clip.get_or_insert_with(|| {
        sources.add(AudioSource {
            bytes: Arc::from(axle_wav()),
        })
    });
    let sound = mix(now, activity.is_some_and(|a| a.busy));
    let settings = PlaybackSettings::DESPAWN
        .with_volume(Volume::Linear(sound.current_gain))
        .with_speed(0.98 + 0.08 * (now as f32 * 0.38).sin())
        .with_spatial(true)
        .with_spatial_scale(spatial_scale(RADIUS));
    commands.spawn((
        Name::new("Coswald's treadwheel axle"),
        sound,
        AudioPlayer::new(source.clone()),
        settings,
        Transform::from_translation(at),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axle_pcm_is_repeatable_bounded_and_ducked_in_conversation() {
        let wav = axle_wav();
        assert_eq!(wav, axle_wav());
        let mut reader = hound::WavReader::new(std::io::Cursor::new(wav)).unwrap();
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.spec().sample_rate, SAMPLE_RATE);
        let samples: Vec<_> = reader
            .samples::<i16>()
            .map(|s| f32::from(s.unwrap()) / f32::from(i16::MAX))
            .collect();
        assert_eq!(samples.len(), SAMPLE_RATE as usize * 6 / 5);
        assert_eq!(samples[0], 0.0);
        assert_eq!(samples.last(), Some(&0.0));
        assert!(samples.iter().all(|s| s.abs() <= 0.96));
        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
        let normal = rms * mix(0.0, false).current_gain;
        let busy = rms * mix(0.0, true).current_gain;
        assert!((0.025..0.23).contains(&normal), "RMS {normal}");
        assert!((0.0..normal / 3.0).contains(&busy) && busy > 0.0);
    }

    #[test]
    fn only_a_nearby_stroke_spawns_a_spatial_source_and_fast_time_cannot_stack_it() {
        // Inspect requests without installing AudioPlugin or opening a device.
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<AudioSource>>()
            .insert_resource(AudioActivity { busy: true })
            .insert_resource(Crane::new(Vec3::ZERO, 0.0))
            .add_systems(Update, play_axle);
        let at = Vec3::new(240.0, 1.955, 98.0);
        let listener = app
            .world_mut()
            .spawn((PlayerController::default(), Transform::IDENTITY))
            .id();
        app.world_mut().resource_mut::<Crane>().groan = Some(at);
        app.update();
        assert!(app.world().resource::<Assets<AudioSource>>().is_empty());
        app.world_mut()
            .get_mut::<Transform>(listener)
            .unwrap()
            .translation = at + Vec3::Z;
        app.update();
        app.update();
        let world = app.world_mut();
        let mut emitters =
            world.query::<(&PlayingSoundscapeOneShot, &PlaybackSettings, &Transform)>();
        let (sound, settings, origin) = emitters.single(world).unwrap();
        assert!(settings.spatial);
        assert_eq!(origin.translation, at);
        assert_eq!(sound.current_gain, mix(0.0, true).current_gain);
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        app.update();
        assert_eq!(emitters.iter(app.world()).count(), 2);
        assert_eq!(app.world().resource::<Assets<AudioSource>>().len(), 1);
    }
}
