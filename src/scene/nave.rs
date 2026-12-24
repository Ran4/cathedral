//! Seven strokes, from the west doors to the choir. The flames and lights
//! share a switch. Only an observed evening stroke raises a sound.

mod candles;
mod stains;
#[cfg(test)]
pub(crate) mod tests;

use bevy::prelude::*;
use cathedral_sim::{BELL_STROKE_INTERVAL_SECONDS, Office, stroke_times};

use crate::smart_actors::{WorldClockState, saving::WorldLoaded};
pub(super) use candles::{CrownMeshes, LAMPS, altar_candle, hang_lamp};
pub(super) use stains::{follow_sun, spawn_stains};

pub(super) const CROWNS: [f32; 5] = [56.0, 32.0, 8.0, -52.0, -72.0];

/// The camera is set for the open street and does not adapt, so candles that are to fill a
/// nave 41 m high shine more strongly than the great fire of the Scold: `city/scold.rs`.
pub(super) const CROWN_LUMENS: f32 = 11_000_000.0;
pub(super) const CROWN_RANGE: f32 = 42.0;
pub(super) const CHAPEL_LUMENS: f32 = 1_400_000.0;
pub(super) const CHAPEL_RANGE: f32 = 20.0;

/// One-based evening stroke. Hiding a light takes it out of Bevy's light
/// clusters without changing its photometry or its distance-based shadow gate.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Group(pub(super) usize);

pub(super) const AISLES: Group = Group(CROWNS.len() + 1);
pub(super) const SPOTS: Group = Group(CROWNS.len() + 2);

impl Group {
    fn bronze(self) -> Vec3 {
        match self {
            AISLES => Vec3::new(39.0, 7.0, -46.5),
            SPOTS => Vec3::new(0.0, 18.0, -70.0),
            Group(n) => Vec3::new(0.0, 17.5, CROWNS[n - 1]),
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct NaveRite {
    previous: Option<Reading>,
    /// One frame only. Consume the stroke even when nobody is in the nave.
    pub(crate) knock: Option<Vec3>,
}

struct Reading {
    days: f64,
    start: f64,
    seconds_per_day: f64,
    elapsed: f64,
    dark: usize,
}

impl NaveRite {
    /// The share of the lights that still burns: all of them by day, none after the last
    /// evening stroke.
    pub(crate) fn burning(&self) -> f32 {
        self.previous
            .as_ref()
            .map_or(1.0, |reading| 1.0 - reading.dark as f32 / SPOTS.0 as f32)
    }

    fn observe(&mut self, clock: &WorldClockState) -> usize {
        let days = clock.day as f64 + clock.fraction;
        let night = matches!(clock.office, Office::Snuffing | Office::Watch);
        // After midnight the last change is still yesterday's Snuffing.
        let start = if night {
            let midnight = if clock.fraction < Office::Kindling.start_fraction() {
                1.0
            } else {
                0.0
            };
            clock.day as f64 + Office::Snuffing.start_fraction() - midnight
        } else {
            clock.day as f64 + Office::Kindling.start_fraction()
        };
        let seconds_per_day = clock.seconds_per_day / clock.scale;
        let previous = self.previous.as_ref().filter(|p| p.days <= days);
        // The sim queues the bells in unscaled seconds. A rate change applies
        // *after* the poll that reports it. Only backdate from the current
        // rate on a first reading, rewind or load.
        let elapsed = match previous {
            Some(p) if p.start == start => p.elapsed + (days - p.days) * p.seconds_per_day,
            Some(p) => (days - start) * p.seconds_per_day,
            None => (days - start) * seconds_per_day,
        }
        .max(0.0);
        // Use the evening rhythm both ways. Kindling rings only twice.
        let steps = stroke_times(Office::Snuffing, 0.0)
            .take_while(|&due| due <= elapsed + 1e-7)
            .count();
        let dark = if night { steps } else { SPOTS.0 - steps };
        self.knock = None;
        if night
            && let Some(p) = previous
            && p.dark + 1 == dark
            && (days - p.days) * p.seconds_per_day <= BELL_STROKE_INTERVAL_SECONDS + 1e-7
            && elapsed - (steps - 1) as f64 * BELL_STROKE_INTERVAL_SECONDS < 0.5
        {
            self.knock = Some(Group(dark).bronze());
        }
        self.previous = Some(Reading {
            days,
            start,
            seconds_per_day,
            elapsed,
            dark,
        });
        dark
    }
}

pub(crate) fn follow_clock(
    clock: Option<Res<WorldClockState>>,
    mut loads: MessageReader<WorldLoaded>,
    mut rite: ResMut<NaveRite>,
    mut lights: Query<(&Group, &mut Visibility)>,
) {
    if loads.read().count() > 0 {
        *rite = default();
    }
    let dark = if let Some(clock) = clock.filter(|c| c.present) {
        rite.observe(&clock)
    } else {
        *rite = default();
        0
    };
    for (group, mut visible) in &mut lights {
        visible.set_if_neq(if group.0 <= dark {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
