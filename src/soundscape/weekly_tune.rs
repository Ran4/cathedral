//! A tune changes hands once a day. Only the people within earshot matter.
//! Nothing is sent to the sim, and nobody has to change their round.

use super::*;
use bevy::ecs::system::SystemParam;

mod voice;
use voice::{TUNES, Voice};

#[cfg(test)]
mod tests;

const EARSHOT: f32 = 10.0;

/// Post-shrink WARD_BOUNDS and the overlap rule from scripts/bake_places.py.
/// Cinder competes for its streets even though it doesn't have a day. Beyond
/// the eight rectangles we don't extend a tune to the nearest building.
fn day_at(p: Vec2) -> Option<Weekday> {
    use Weekday::*;
    const WARDS: [(Option<Weekday>, [f32; 4]); 8] = [
        (Some(Lowmarket), [-77.0, 126.0, -112.0, 164.5]), // Fabric
        (Some(Highmarket), [-119.0, 91.0, 164.5, 350.0]), // Wick
        (Some(Fourth), [56.0, 192.5, 133.0, 273.0]),      // Cloth
        (Some(Fifth), [122.5, 339.5, 28.0, 182.0]),       // Wallwright
        (None, [-189.0, 14.0, 80.5, 220.5]),              // Cinder
        (Some(Second), [-304.5, -122.5, -28.0, 164.5]),   // Weigh
        (Some(Bellday), [-318.5, -112.0, -350.0, -164.5]), // Reed
        (Some(Seventh), [-126.0, 231.0, -434.0, -105.0]), // Bell and Sluice
    ];
    WARDS
        .into_iter()
        .filter_map(|(day, [x0, x1, z0, z1])| {
            ((x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.y)).then(|| {
                let centre = Vec2::new(x0 + x1, z0 + z1) * 0.5;
                (centre.distance_squared(p), day)
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, day)| day)
}

fn tune(day: i64) -> usize {
    day.div_euclid(Weekday::ALL.len() as i64)
        .rem_euclid(TUNES.len() as i64) as usize
}

struct Waiting {
    actor: ActorId,
    day: i64,
    due: f64,
}

#[derive(Default)]
struct Hums {
    waiting: Option<Waiting>,
    next_at: f64,
    clips: [[Option<Handle<AudioSource>>; 2]; TUNES.len()],
}

#[derive(SystemParam)]
pub(super) struct Humming<'w, 's> {
    commands: Commands<'w, 's>,
    sources: Option<ResMut<'w, Assets<AudioSource>>>,
    activity: Option<Res<'w, AudioActivity>>,
    hums: Local<'s, Hums>,
}

impl Humming<'_, '_> {
    /// Called by the 4 Hz body scan with the same standing actors as coughs
    /// and yawns, in stable id order. Only one person can be about to hum.
    pub(super) fn schedule<'a>(
        &mut self,
        now: f64,
        clock: Option<&WorldClockState>,
        listener: Vec3,
        standing: impl Iterator<Item = (&'a ActorId, Vec3)>,
        mirror: Option<&WorldMirror>,
        bodies: &mut NpcSoundState,
    ) {
        let Some(sources) = self.sources.as_mut() else {
            return;
        };
        let hums = &mut *self.hums;
        if now < hums.next_at {
            return;
        }
        let Some(clock) = clock.filter(|c| {
            c.present
                && matches!(
                    c.office,
                    Office::Dayspring | Office::HighWick | Office::Waning | Office::Lamplight
                )
        }) else {
            hums.waiting = None;
            return;
        };
        let mut eligible = standing.filter(|(id, at)| {
            at.distance_squared(listener) <= EARSHOT * EARSHOT
                && now >= bodies.actors[&id.0].next_hum_at
                && day_at(at.xz()) == Some(clock.weekday)
        });
        // Start with the nearest. Passing another stall shouldn't keep
        // restarting the wait while the first singer is still in earshot.
        let waiting = hums.waiting.as_ref().filter(|w| w.day == clock.day);
        let singer = match waiting {
            Some(wait) => eligible.find(|(id, _)| *id == &wait.actor),
            None => eligible.min_by(|(_, a), (_, b)| {
                a.distance_squared(listener)
                    .total_cmp(&b.distance_squared(listener))
            }),
        };
        let Some((id, at)) = singer else {
            hums.waiting = None;
            return;
        };
        // Recheck the singer every scan, including while another body sound
        // has the floor. A passer-by can't leave a delayed clip in the street.
        let Some(wait) = waiting else {
            let delay = unit(stable_hash(&format!("hum:{}:{}", id.0, clock.day)));
            hums.waiting = Some(Waiting {
                actor: id.clone(),
                day: clock.day,
                due: now + 2.0 + 4.0 * delay,
            });
            return;
        };
        if now < wait.due || now < bodies.next_global_at {
            return;
        }

        let colour = stable_hash(&id.0).rotate_left(24);
        let appearance = mirror.and_then(|m| m.actor(id)).map(|a| &a.appearance);
        let stature = appearance.map_or(1.0, |a| a.stature());
        let voice = match appearance {
            Some(a) if stature < 1.0 || a.build == cathedral_sim::Build::Female => Voice::High,
            None if colour & 1 == 1 => Voice::High,
            _ => Voice::Low,
        };
        let melody = tune(clock.day);
        let clip = hums.clips[melody][voice as usize].get_or_insert_with(|| {
            sources.add(AudioSource {
                bytes: Arc::from(voice::render(melody, voice)),
            })
        });
        // ActorView's root sits 0.91 m above the soles, even on a child.
        let mouth = at + Vec3::Y * (1.55 * stature - cathedral_sim::WALK_Y as f32);
        let base_gain = 0.46;
        let busy_gain = 0.08;
        let busy = self.activity.as_ref().is_some_and(|activity| activity.busy);
        let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
        self.commands.spawn((
            Name::new("This week's tune"),
            PlayingSoundscapeOneShot {
                spawned_at: now,
                base_gain,
                busy_gain,
                current_gain,
            },
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::DESPAWN
                .with_spatial(true)
                .with_spatial_scale(spatial_scale(18.0))
                .with_speed(1.0 + signed_unit(colour) * 0.025)
                .with_volume(Volume::Linear(current_gain)),
            Transform::from_translation(mouth),
        ));

        hums.waiting = None;
        let turn = stable_hash(&format!("hum-next:{}:{now:.0}", id.0));
        hums.next_at = now + 90.0 + 60.0 * unit(turn);
        bodies.actors.get_mut(&id.0).unwrap().next_hum_at =
            now + 240.0 + 90.0 * unit(turn.rotate_left(32));
        bodies.next_global_at = now + NPC_BODY_SOUND_GLOBAL_COOLDOWN_SECONDS;
    }
}
