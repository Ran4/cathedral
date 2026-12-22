//! Five voices before Kindling. The clock owns the calls. The neighbour's
//! reply takes the same number of seconds however fast the offices go by.

mod voice;

use super::*;
use voice::Clip;

#[cfg(test)]
mod tests;

const MALT: usize = 2;
const WRONG: u32 = (2 * 60 + 40) * 60;
const DAWN: u32 = (4 * 60 + 35) * 60;
const ROUTE: [usize; 5] = [3, 0, MALT, 4, 1]; // Reed to the Wool Gate
// In HEN_YARD_ANCHORS order. Malt has the same voice on both outings.
const BIRDS: [(Clip, f32); 5] = [
    (Clip::High, 0.96),
    (Clip::Low, 1.05),
    (Clip::Low, 1.0),
    (Clip::Low, 0.95),
    (Clip::High, 1.04),
];

struct Watch {
    day: i64,
    calls: [(u32, usize); 6],
    next: usize,
    reply_at: Option<f64>,
    free_at: f64,
}

impl Watch {
    fn new(day: i64, second: u32) -> Self {
        let mut calls = [(WRONG, MALT); 6];
        for (i, yard) in ROUTE.into_iter().enumerate() {
            // Jitter within the first two minutes of each five-minute turn.
            // Even the last bird leaves three minutes for the bell.
            let offset = stable_hash(&format!("{day}/{yard}/cockcrow")) % 120;
            calls[i + 1] = (DAWN + i as u32 * 300 + offset as u32, yard);
        }
        Self {
            day,
            next: calls.partition_point(|&(at, _)| at < second),
            calls,
            reply_at: None,
            free_at: 0.0,
        }
    }

    fn due(
        &mut self,
        second: u32,
        now: f64,
        clock: &WorldClockState,
    ) -> Option<(usize, Clip, f32)> {
        let passed = self.calls.partition_point(|&(at, _)| at <= second);
        if passed > self.next {
            // A long frame or a time jump mustn't empty a backlog at once.
            self.next = passed;
            self.reply_at = None;
            let (at, yard) = self.calls[passed - 1];
            // At 60× a 20 Hz poll already covers 72 game seconds. Allow
            // two polls, bounded by the minimum gap between morning calls.
            let grace = (0.1 * 86_400.0 * clock.scale / clock.seconds_per_day).clamp(60.0, 180.0);
            if f64::from(second - at) >= grace {
                return None;
            }
            let (voice, speed) = BIRDS[yard];
            if at == WRONG {
                self.reply_at = Some(now + voice.seconds() / f64::from(speed));
            }
            return Some((yard, voice, speed));
        }
        if let Some(at) = self.reply_at
            && now >= at
        {
            self.reply_at = None;
            if now - at < 1.0 && second < DAWN {
                return Some((MALT, Clip::Reply, 1.0));
            }
        }
        None
    }
}

#[derive(Default)]
pub(super) struct Cockcrow {
    watch: Option<Watch>,
    clips: [Option<Handle<AudioSource>>; 3],
}

#[allow(clippy::too_many_arguments)]
pub(super) fn schedule(
    mut commands: Commands,
    time: Res<Time>,
    clock: Option<Res<WorldClockState>>,
    mut loads: MessageReader<WorldLoaded>,
    player: Query<&Transform, With<PlayerController>>,
    activity: Option<Res<AudioActivity>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut state: Local<Cockcrow>,
    land: Land,
) {
    if loads.read().count() > 0 {
        state.watch = None;
    }
    let Some(clock) = clock.filter(|c| c.present && c.office == Office::Watch) else {
        state.watch = None;
        return;
    };
    // Allow for sub-millisecond roundoff in the projected day fraction.
    let second = (clock.fraction * 86_400.0 + 0.0001) as u32;
    let now = time.elapsed_secs_f64();
    if state.watch.as_ref().is_some_and(|w| w.day != clock.day) {
        state.watch = None;
    }
    let watch = state
        .watch
        .get_or_insert_with(|| Watch::new(clock.day, second));
    let Some((yard, clip, speed)) = watch.due(second, now, &clock) else {
        return;
    };
    let Ok(listener) = player.single() else {
        return;
    };
    let at = land.over(HEN_YARD_ANCHORS[yard]);
    let (radius, base_gain) = match clip {
        Clip::Low | Clip::High => (250.0, 0.58),
        Clip::Reply => (160.0, 0.72),
    };
    // Consume a distant turn too. At debug speeds, let a voice already in
    // earshot finish before admitting another.
    if listener.translation.distance_squared(at) > radius * radius || now < watch.free_at {
        return;
    }
    watch.free_at = now + clip.seconds() / f64::from(speed);
    let handle = state.clips[clip as usize].get_or_insert_with(|| {
        sources.add(AudioSource {
            bytes: Arc::from(clip.render()),
        })
    });
    let busy_gain = 0.16;
    let busy = activity.is_some_and(|a| a.busy);
    let current_gain = base_gain * if busy { busy_gain } else { 1.0 };
    commands.spawn((
        Name::new(match clip {
            Clip::Reply => "Malt Passage shutter, shoe and cluck",
            _ => "Hen yard cockcrow",
        }),
        PlayingSoundscapeOneShot {
            spawned_at: now,
            base_gain,
            busy_gain,
            current_gain,
        },
        AudioPlayer::new(handle.clone()),
        PlaybackSettings::DESPAWN
            .with_spatial(true)
            .with_spatial_scale(spatial_scale(radius))
            .with_speed(speed)
            .with_volume(Volume::Linear(current_gain)),
        Transform::from_translation(at),
    ));
}
