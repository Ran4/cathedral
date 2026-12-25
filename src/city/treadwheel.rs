//! The one man-powered crane, on the yard side of the stone stacks.
//! Local X follows the old crane arm, Y is up and Z runs along the axle.

mod woodwork;

#[cfg(test)]
mod tests;

use std::f32::consts::TAU;

use bevy::prelude::*;
use cathedral_sim::{Office, Weekday};

use super::CityMaterials;
use crate::smart_actors::{WorldClockState, actors, body, saving::WorldLoaded};

pub(super) use woodwork::spawn;

const AXLE: Vec3 = Vec3::new(-4.5, 1.955, -0.55);
pub(crate) const TREAD_RADIUS: f32 = 1.84;
const TREAD_COUNT: usize = 32;
pub(crate) const TREAD_ANGLE: f32 = TAU / TREAD_COUNT as f32;
pub(crate) const FOOT_X: f32 = 0.52;
const POST: Vec3 = Vec3::new(AXLE.x + FOOT_X, 1.10, AXLE.z);
pub(crate) const AXLE_ABOVE_ROOT: f32 = AXLE.y - POST.y;
const DRUM_RADIUS: f32 = 0.20;
const GUIDE: Vec3 = Vec3::new(-1.6, 8.16, 0.48);
const SHEAVE: Vec3 = Vec3::new(3.50, GUIDE.y, GUIDE.z);
const FALL: Vec3 = Vec3::new(SHEAVE.x + DRUM_RADIUS, SHEAVE.y, SHEAVE.z);
const STONE_LOW: f32 = 0.055;
const SLING_TOP: f32 = 1.40;

// Two planks a step. Twenty full strides take up just over three metres
// of line on the drum. The block, the two feet and the drum cannot drift.
const STRIDES: f32 = 20.0;
const LIFT_ANGLE: f32 = STRIDES * 4.0 * TREAD_ANGLE;
const LIFT_MIN: f64 = 12.0;
const HALF_CYCLE_MIN: f64 = LIFT_MIN + 3.0;

/// A stride on a moving surface, including a stationary stance on the brake.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tread {
    pub phase: f32,
    pub moving: bool,
}

/// Twelve clock minutes up (30 s at 1×), three hanging, the same down
/// and three on the chips. Leave the last morning lift on the brake for
/// dinner. Begin the afternoon by paying it out and finish on the ground.
fn scheduled_winding(minute: f64) -> f64 {
    let start = Office::Dayspring.start_fraction() * 1440.0;
    let noon = Office::HighWick.start_fraction() * 1440.0;
    let resume = Office::Waning.start_fraction() * 1440.0;
    let end = Office::Lamplight.start_fraction() * 1440.0;
    let t = if (start..noon - HALF_CYCLE_MIN).contains(&minute) {
        minute - start
    } else if (noon - HALF_CYCLE_MIN..resume).contains(&minute) {
        return 1.0;
    } else if (resume..end - HALF_CYCLE_MIN).contains(&minute) {
        minute - resume + HALF_CYCLE_MIN
    } else {
        return 0.0;
    };
    let t = t.rem_euclid(2.0 * HALF_CYCLE_MIN);
    if t < HALF_CYCLE_MIN {
        (t / LIFT_MIN).min(1.0)
    } else {
        (1.0 - (t - HALF_CYCLE_MIN) / LIFT_MIN).max(0.0)
    }
}

#[derive(Resource)]
pub(crate) struct Crane {
    frame: Transform,
    last_minute: Option<f64>,
    winding: f64,
    moving: bool,
    twist: f32,
    /// Strain on entering a new half-turn, at most once per frame.
    pub(crate) groan: Option<Vec3>,
}

impl Crane {
    pub(crate) fn new(position: Vec3, angle: f32) -> Self {
        Self {
            frame: Transform::from_translation(position)
                .with_rotation(Quat::from_rotation_y(angle - 0.2)),
            last_minute: None,
            winding: 0.0,
            moving: false,
            twist: 0.0,
            groan: None,
        }
    }

    /// What it takes up of the yard in plan: the wheel between its bearings, and the arm with
    /// the stone that hangs from it. All of it is drawn, and none of it is a solid.
    #[cfg(test)]
    pub(super) fn plans(&self) -> [[Vec2; 4]; 2] {
        let wheel = [-1.0, 1.0].map(|side| AXLE.xz() + Vec2::new(2.0, 1.0) * side);
        let arm = [Vec2::new(-4.0, -1.4), Vec2::new(4.5, 1.4)];
        [wheel, arm].map(|[low, high]| {
            let corners = [
                low,
                Vec2::new(high.x, low.y),
                high,
                Vec2::new(low.x, high.y),
            ];
            corners.map(|at| self.frame.transform_point(Vec3::new(at.x, 0.0, at.y)).xz())
        })
    }

    fn angle(&self) -> f32 {
        self.winding as f32 * LIFT_ANGLE
    }

    fn advance(&mut self, clock: &WorldClockState, occupied: bool) -> Tread {
        let minute = clock.fraction * 1440.0;
        let last = self.last_minute.replace(minute);
        let elapsed = last.map_or(0.0, |then| minute - then);
        let working = clock.weekday != Weekday::Bellday
            && matches!(clock.office, Office::Dayspring | Office::Waning);
        let target = scheduled_winding(minute);
        let before = self.angle();
        if clock.weekday == Weekday::Bellday || !(working || clock.office == Office::HighWick) {
            self.winding = 0.0;
        } else if last.is_none() || elapsed < 0.0 {
            // A fresh start at dinner or a restored shift has no previous
            // frame. Don't run the mechanism through the intervening hours.
            self.winding = if occupied || clock.office == Office::HighWick {
                target
            } else {
                0.0
            };
        } else if working && occupied {
            // A thirsty or called-away operator leaves the brake on. On his
            // return take up the slack at walking pace, never jump to time.
            let limit = elapsed / LIFT_MIN;
            self.winding += (target - self.winding).clamp(-limit, limit);
        }
        let angle = self.angle();
        // Between sim polls the same clock reading can last several render
        // frames. Hold the blend on the planted board until the next sample.
        let moved = working && occupied && elapsed > 0.0 && angle != before;
        if last.is_none() || elapsed != 0.0 || !working || !occupied {
            self.moving = moved;
        }
        let half_turn = |angle: f32| (angle / (TAU * 0.5) + 0.75).floor();
        self.groan = (moved && half_turn(before) != half_turn(angle))
            .then(|| self.frame.transform_point(AXLE));
        self.twist =
            (minute as f32 * TAU / 7.5).sin() * 0.32 * (self.winding as f32 * 12.0).min(1.0);
        Tread {
            phase: angle / (4.0 * TREAD_ANGLE),
            moving: self.moving,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Part {
    Frame,
    Wheel,
    Line,
    Load,
}

impl Part {
    fn pose(self, crane: &Crane) -> Transform {
        let height = STONE_LOW + crane.angle() * DRUM_RADIUS;
        let local = match self {
            Self::Frame => Transform::IDENTITY,
            Self::Wheel => Transform::from_translation(AXLE)
                .with_rotation(Quat::from_rotation_z(-crane.angle())),
            Self::Line => Transform::from_translation(FALL).with_scale(Vec3::new(
                1.0,
                FALL.y - height - SLING_TOP,
                1.0,
            )),
            Self::Load => Transform::from_translation(FALL.with_y(height))
                .with_rotation(Quat::from_rotation_y(crane.twist)),
        };
        crane.frame * local
    }
}

pub(super) fn install(app: &mut App) {
    // Both the puppet and the rig write local transforms after propagation.
    // They will reach the renderer together on the next frame.
    app.add_message::<WorldLoaded>().add_systems(
        PostUpdate,
        animate
            .after_ignore_deferred(actors::drive_npc_bodies)
            .before(body::animate_body_pose),
    );
}

fn animate(
    clock: Option<Res<WorldClockState>>,
    mut loads: MessageReader<WorldLoaded>,
    mut crane: ResMut<Crane>,
    mut operator: Query<(&Transform, &mut body::Wheelman)>,
    mut parts: Query<(&Part, &mut Transform), Without<body::Wheelman>>,
) {
    if loads.read().count() > 0 {
        crane.last_minute = None;
    }
    let man = operator.single_mut().ok();
    let post = crane.frame.transform_point(POST);
    let occupied = man
        .as_ref()
        .is_some_and(|(root, _)| root.translation.distance_squared(post) < 0.01 * 0.01);
    let tread = if let Some(clock) = clock.filter(|c| c.present) {
        Some(crane.advance(&clock, occupied))
    } else {
        crane.groan = None;
        None
    };
    if let Some((_, mut man)) = man {
        man.tread = tread.filter(|_| occupied);
    }
    for (part, mut transform) in &mut parts {
        let pose = part.pose(&crane);
        if *transform != pose {
            *transform = pose;
        }
    }
}
