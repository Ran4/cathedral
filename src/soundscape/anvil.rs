//! Sven's hammer on the anvil. The hand on the shaft keeps the time (`body/at_work.rs`), and each blow
//! is heard where it falls. It is no sound of the catalog: those are heard by everybody near, also
//! through walls, and somebody would have to answer it.

use super::*;
use crate::smart_actors::body::at_work::Blow;

const REACH_M: f32 = 26.0;

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, ring.in_set(SoundscapeSet::ProjectActivity));
}

fn ring(
    mut commands: Commands,
    blow: Option<Res<Blow>>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut clips: ResMut<Assets<AudioSource>>,
    mut cached: Local<Option<Handle<AudioSource>>>,
) {
    let Some(blow) = blow.filter(|blow| blow.is_changed()) else {
        return;
    };
    let Some((at, spawned_at)) = blow.0 else {
        return;
    };
    let near = |p: &Transform| p.translation.distance_squared(at) <= REACH_M * REACH_M;
    if !player.single().is_ok_and(near) {
        return;
    }
    let source = cached.get_or_insert_with(|| {
        clips.add(AudioSource {
            bytes: iron_on_iron().into(),
        })
    });
    // No two of them are as hard.
    let hard = unit(stable_hash(&format!("anvil/{spawned_at:.2}")));
    let base_gain = 0.50 + 0.18 * hard as f32;
    let busy_gain = 0.30;
    let busy = activity.is_some_and(|activity| activity.busy);
    let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
    commands.spawn((
        Name::new("Soundscape: hammer on the anvil"),
        PlayingSoundscapeOneShot {
            spawned_at,
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(source.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(current_gain))
            .with_speed(0.985 + 0.03 * hard as f32)
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(REACH_M)),
        Transform::from_translation(at),
    ));
}

/// Hot iron takes most of the blow, so it is a dull knock with the ring of the anvil after it, whose
/// tones are in no harmony and die away the faster the higher they are.
fn iron_on_iron() -> Vec<u8> {
    use std::f32::consts::TAU;
    const RATE: u32 = 22_050;
    /// How high, how loud, and how fast they die away.
    const TONES: [(f32, f32, f32); 5] = [
        (612.0, 0.16, 16.0),
        (1_487.0, 0.20, 7.5),
        (2_731.0, 0.13, 10.0),
        (4_218.0, 0.08, 15.0),
        (6_904.0, 0.05, 26.0),
    ];
    let mut seed = 0x3a51_77c9_u32;
    let mut low = 0.0;
    let samples: Vec<f32> = (0..RATE)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = seed as i32 as f32 / i32::MAX as f32;
            low += 0.35 * (noise - low);
            let knock = 0.30 * (TAU * 148.0 * t).sin() * (-38.0 * t).exp();
            let scale = 0.42 * low * (-150.0 * t).exp();
            let tones =
                TONES.map(|(hz, loud, dies)| loud * (TAU * hz * t).sin() * (-dies * t).exp());
            let ring: f32 = tones.iter().sum();
            // It begins at once, but not with a crack in the loudspeaker.
            (t * 1_500.0).min(1.0) * (knock + scale + ring)
        })
        .collect();
    pcm16_wav(&samples, RATE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_heard_once_for_each_blow_and_only_nearby() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Blow>()
            .init_resource::<Assets<AudioSource>>()
            .add_systems(Update, ring);
        let anvil = Vec3::new(-96.0, 1.0, 146.0);
        let player = (
            PlayerController::default(),
            Transform::from_translation(anvil),
        );
        let player = app.world_mut().spawn(player).id();
        let mut heard = app
            .world_mut()
            .query::<(&PlayingSoundscapeOneShot, &PlaybackSettings, &Transform)>();
        app.update();
        assert_eq!(heard.iter(app.world()).count(), 0);
        for (nth, now) in [3.0, 4.0].into_iter().enumerate() {
            app.world_mut().resource_mut::<Blow>().0 = Some((anvil, now));
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(heard.iter(app.world()).count(), nth + 1);
        }
        for (sound, playback, at) in heard.iter(app.world()) {
            assert!(playback.spatial && at.translation == anvil);
            assert!((0.45..0.7).contains(&sound.current_gain));
        }
        let mut stands = app.world_mut().get_mut::<Transform>(player).unwrap();
        stands.translation.x += REACH_M + 1.0;
        app.world_mut().resource_mut::<Blow>().0 = Some((anvil, 5.0));
        app.update();
        assert_eq!(heard.iter(app.world()).count(), 2);
    }

    #[test]
    fn the_anvil_rings_and_falls_silent_without_clipping() {
        let reader = hound::WavReader::new(std::io::Cursor::new(iron_on_iron())).unwrap();
        let samples: Vec<_> = reader
            .into_samples::<i16>()
            .map(|s| f32::from(s.unwrap()) / f32::from(i16::MAX))
            .collect();
        assert!(samples[0] == 0.0 && samples.iter().all(|s| s.abs() < 0.95));
        let rms =
            |part: &[f32]| (part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32).sqrt();
        assert!(rms(&samples[..600]) > 0.12, "no blow");
        assert!(rms(&samples[2_000..4_000]) > 0.03, "no ring");
        assert!(rms(&samples[20_000..]) < 0.002, "it never dies away");
    }
}
