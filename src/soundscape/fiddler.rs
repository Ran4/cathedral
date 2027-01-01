//! Three attempts each Lamplight. Only the day on the town clock tells
//! this household how to play, even if nobody came to listen last night.

use super::*;
use crate::config::PersistedConfig;

mod recording;
#[cfg(test)]
mod tests;

// Facing upper storeys of omb_f0164 and omb_f0156. The third voice is
// the same roof as the Crookneck cat in the night-time soundscape.
const WINDOW: Vec3 = Vec3::new(115.0, 6.0, -10.0);
const OPPOSITE: Vec3 = Vec3::new(110.8, 5.5, -2.7);
const ROOF: Vec3 = CAT_ROOF_ANCHORS[2];
const EARSHOT: f32 = 36.0;
const STARTS: [u16; 3] = [18 * 60 + 35, 19 * 60 + 25, 20 * 60 + 15];

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        practise
            .after_ignore_deferred(schedule_curfew_bell)
            .before_ignore_deferred(schedule_urban_nature_sounds),
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Take {
    Sharp,
    Flat,
    SixBars,
    SourEnding,
    Clean,
}

impl Take {
    fn on_day(day: i64, opening_day: i64) -> Self {
        match day.saturating_sub(opening_day) {
            ..=1 => Self::Sharp,
            2..=3 => Self::Flat,
            4..=5 => Self::SixBars,
            6..=7 => Self::SourEnding,
            _ => Self::Clean,
        }
    }

    fn answer(self) -> Option<Part> {
        match self {
            Self::Sharp | Self::Flat => Some(Part::Cat(self)),
            Self::SixBars | Self::SourEnding => None,
            Self::Clean => Some(Part::Claps),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Part {
    Rebec(Take),
    Cat(Take),
    Claps,
}

#[derive(Default)]
struct Practice {
    last: Option<(i64, u16)>,
    clips: HashMap<Part, Handle<AudioSource>>,
}

fn opportunity(clock: &WorldClockState) -> Option<(i64, u16)> {
    if !clock.present || clock.office != Office::Lamplight {
        return None;
    }
    // At 60× even a single clock update can span a town minute. Allow
    // three to catch the edge. A tiny epsilon absorbs day-fraction rounding.
    let minute = (clock.fraction * 1440.0 + 1e-8) as u16;
    STARTS
        .into_iter()
        .find(|&at| (at..at + 3).contains(&minute))
        .map(|at| (clock.day, at))
}

#[allow(clippy::too_many_arguments)]
fn practise(
    mut commands: Commands,
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    config: Option<Res<PersistedConfig>>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut loads: MessageReader<WorldLoaded>,
    playing: Query<Entity, With<Part>>,
    mut nature: ResMut<UrbanNatureState>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut practice: Local<Practice>,
    land: Land,
) {
    let slot = clock.as_deref().and_then(opportunity);
    if loads.read().count() > 0 {
        for entity in &playing {
            commands.entity(entity).try_despawn();
        }
        practice.last = slot;
        return;
    }
    let Some((day, at)) = slot else { return };
    if practice
        .last
        .is_some_and(|(d, last)| d == day && last >= at)
    {
        return;
    }
    // Consume the start even if the player is elsewhere or time has run
    // so fast that the last performance is still on the audio thread.
    practice.last = slot;
    let Ok(listener) = player.single() else {
        return;
    };
    if !playing.is_empty()
        || !listener.translation.is_finite()
        || listener.translation.distance_squared(land.over(WINDOW)) > EARSHOT * EARSHOT
    {
        return;
    }

    let now = time.elapsed_secs_f64();
    // Keep an unrelated night-time yowl out of these few seconds. Leave
    // the usual longer cooldown and the first call of the evening intact.
    if let Some(due) = &mut nature.next_cat_at {
        *due = due.max(now + 12.0);
    }
    let opening_day = config.map_or(0, |c| c.0.smart_actors.clock.start_day);
    let take = Take::on_day(day, opening_day);
    let busy = activity.is_some_and(|a| a.busy);
    for part in std::iter::once(Part::Rebec(take)).chain(take.answer()) {
        // As loud in the lane as the strings that the game reckoned out until
        // 2027, with the answers as strong beside them as when this was chosen.
        let (name, origin, radius, base_gain) = match part {
            Part::Rebec(_) => ("Crookneck rebec", WINDOW, EARSHOT, 0.80),
            Part::Cat(_) => ("Crookneck roof reply", ROOF, 56.0, 1.41),
            Part::Claps => ("Crookneck applause", OPPOSITE, 40.0, 1.51),
        };
        let clip = practice.clips.entry(part).or_insert_with(|| {
            sources.add(AudioSource {
                bytes: recording::of(part).into(),
            })
        });
        let busy_gain = 0.10;
        let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
        commands.spawn((
            Name::new(name),
            part,
            PlayingSoundscapeOneShot {
                spawned_at: now,
                base_gain,
                busy_gain,
                current_gain,
            },
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::DESPAWN
                .with_spatial(true)
                .with_spatial_scale(spatial_scale(radius))
                .with_volume(Volume::Linear(current_gain)),
            Transform::from_translation(land.over(origin)),
        ));
    }
}
