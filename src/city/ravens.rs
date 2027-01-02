//! The Lanthorn ravens. The clock locates every bird, even if the player
//! arrives halfway through a flight or loads a game on a different weekday.

mod model;
mod plumage;
pub(crate) use model::{OwnBody, Pose, in_own_bill};
#[cfg(test)]
mod tests;

use std::f32::consts::{PI, TAU};

use bevy::{
    camera::{
        primitives::{Frustum, Sphere as ViewSphere},
        visibility::{NoFrustumCulling, VisibilitySystems},
    },
    math::{vec2, vec3},
    prelude::*,
    tasks::ComputeTaskPool,
};
use cathedral_sim::{Office, Weekday};
use plumage::Detail;

use super::north_tower::ROOST;
use crate::{
    controller::PlayerCamera,
    mesh_batch::{BatchScratch, idle_batch_mesh, write_batch_mesh_reusing},
    smart_actors::WorldClockState,
    soundscape::office_bell_span_seconds,
};

// Along the scaffold's outer rail. The resident pair live in the middle.
pub(crate) const SEATS: [f32; 10] = [-6.3, -4.85, -3.60, -2.1, 2.15, 3.8, 5.25, 6.45, -0.65, 0.6];
const TRAVELLERS: usize = 8;
const DRAW_M: f32 = 180.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Yard {
    Shambles,
    Coswald,
    Maren,
}

impl Yard {
    // The butcher's market_trader_green round. On an ordinary working day
    // the birds know just the slaughter court, whichever door the man uses.
    fn on(day: Weekday) -> Option<Self> {
        match day {
            Weekday::Bellday => None,
            Weekday::Highmarket => Some(Self::Coswald),
            Weekday::Lowmarket => Some(Self::Maren),
            Weekday::Second | Weekday::Fourth | Weekday::Fifth | Weekday::Seventh => {
                Some(Self::Shambles)
            }
        }
    }

    fn patch(self) -> Vec3 {
        match self {
            Self::Shambles => vec3(-294.0, 0.024, 219.65), // Gnaw's bend in Shambles Lane
            Self::Coswald => vec3(229.7, 0.012, 91.6),     // paving by the fish board
            Self::Maren => vec3(-217.8, 0.024, -255.6),    // the Cut between the stalls
        }
    }

    fn flight_seconds(self) -> f32 {
        match self {
            Self::Shambles => 32.0,
            Self::Coswald => 20.0,
            Self::Maren => 42.0,
        }
    }

    fn landing(self, rank: usize) -> Vec3 {
        // Leave the middle of the feeding ground clear. Land on the far
        // side first and take off in the opposite order at Lamplight.
        let offset = [
            vec2(-2.2, -0.65),
            vec2(-1.68, 0.78),
            vec2(-1.12, -1.23),
            vec2(-0.36, 1.12),
            vec2(0.25, -0.98),
            vec2(0.98, 1.18),
            vec2(1.54, -1.10),
            vec2(2.30, 0.52),
        ][rank];
        let at = if self == Self::Shambles {
            offset
        } else {
            offset.yx()
        };
        self.patch() + vec3(at.x, 0.0, at.y)
    }

    /// Points on the line, in seconds from takeoff. First drop clear of
    /// the rail, then row above the chimneys. Turn *outside* the west
    /// front for Maren's Green to give the crossing dome a wide berth.
    fn route(self, seat: Vec3, rank: usize) -> [(f32, Vec3); 6] {
        let (first, second, approach) = match self {
            Self::Shambles => (
                (12.0, vec3(-91.0, 31.0, 143.5)), // Cinder Row
                (26.0, vec3(-246.0, 26.0, 202.0)),
                vec3(-282.0, 9.0, 215.0),
            ),
            Self::Coswald => (
                (8.0, vec3(115.0, 31.0, 99.0)),
                (15.0, vec3(201.0, 20.0, 104.0)),
                vec3(227.0, 7.5, 98.0),
            ),
            Self::Maren => (
                // Well out before the south tower.
                (7.0, vec3(-46.0, 34.0, 88.0)),
                (36.0, vec3(-205.0, 28.0, -200.0)),
                vec3(-218.0, 9.0, -243.0),
            ),
        };
        let out = if self == Self::Coswald { 4.0 } else { -4.0 };
        let side = [0.0, 1.8, -1.5, -0.4, 2.7, -2.4, 0.8, -0.9][rank];
        let lift = [0.0, -0.8, 0.5, 1.5, 0.4, -1.3, -0.6, 0.9][rank];
        let across = (second.1 - first.1).cross(Vec3::Y).normalize();
        let drift = across * side + Vec3::Y * lift;
        [
            (0.0, seat),
            (1.2, seat + vec3(out, -2.8, 7.0)),
            (first.0, first.1 + drift),
            (second.0, second.1 + drift),
            (self.flight_seconds() - 2.0, approach + drift * 0.6),
            (self.flight_seconds(), self.landing(rank)),
        ]
    }
}

/// Cubic Hermite segments with shared velocities across unequal spans.
/// The same curve, read backwards, brings a bird back to its own seat.
fn flight(line: &[(f32, Vec3); 6], t: f32) -> (Vec3, Vec3) {
    let velocity = |i: usize| match i {
        0 => vec3(0.0, 1.5, 5.0),
        5 => (line[5].1 - line[4].1).normalize() * 2.0,
        _ => (line[i + 1].1 - line[i - 1].1) / (line[i + 1].0 - line[i - 1].0),
    };
    let i = line[1..].partition_point(|&(time, _)| time < t).min(4);
    let (begin, start) = line[i];
    let (end, finish) = line[i + 1];
    let span = end - begin;
    let u = (t - begin) / span;
    let a = velocity(i) * span;
    let b = velocity(i + 1) * span;
    let delta = finish - start;
    let quadratic = delta * 3.0 - a * 2.0 - b;
    let cubic = a + b - delta * 2.0;
    (
        start + u * (a + u * (quadratic + u * cubic)),
        (a + u * (quadratic * 2.0 + u * cubic * 3.0)) / span,
    )
}

/// The birds of a dream, in place of those that live on the tower.
#[derive(Resource, Debug, Default)]
pub(crate) struct DreamtRavens {
    pub others: Vec<Pose>,
    /// The eyes of the one that the sleeper is, looking along their +X.
    pub own: Option<(Transform, OwnBody)>,
}

/// How far a bird leans, to the left, that turns with so many m/s².
pub(crate) fn banked(turns: f32) -> f32 {
    (turns / 9.8).atan().clamp(-1.0, 1.0)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pulse(t: f32, width: f32) -> f32 {
    0.5 + 0.5 * (PI * (t / width).clamp(-1.0, 1.0)).cos()
}

fn forage(yard: Yard, rank: usize, elapsed: f32, duration: f32) -> Pose {
    let at = yard.landing(rank);
    let inward = (yard.patch() - at).xz().normalize();
    // Fit whole bouts into the shift. Both flight endpoints are planted
    // even on a short day and nobody slides back into place at the bell.
    let bouts = (duration / (4.8 + (rank * 5 % 8) as f32 * 0.33)).round();
    let period = duration / bouts;
    let t = elapsed.rem_euclid(period);
    let hop = |when: f32| ((t - when) / 0.30).clamp(0.0, 1.0);
    let go = hop(0.32 + rank as f32 * 0.16);
    let back = hop(period - 1.1);
    let step = inward * (go - back) * 0.35;
    let height = 0.52 * (go * (1.0 - go) + back * (1.0 - back));
    let peck = pulse(t - 2.25, 0.24) + pulse(t - 2.86, 0.21);
    Pose {
        feet: at + vec3(step.x, height, step.y),
        facing: inward,
        peck,
        look: (TAU * t / period).sin() * 0.74 * (1.0 - peck),
        ..default()
    }
}

fn pose(clock: &WorldClockState, index: usize, trial: Option<&super::terrain_trial::View>) -> Pose {
    let seat = ROOST + Vec3::X * SEATS[index];
    let church = Vec3::Y * trial.map_or(0., |view| view.church());
    let seat = seat + church;
    // Use seconds at 1×. Cycling the debug speed cannot relocate a bird.
    // Compress the entire routine together for very short debug days.
    let day = clock.seconds_per_day.max(300.0);
    let seconds = (day * clock.fraction) as f32;
    let phase = seconds + index as f32 * 2.37;
    let since_bell = |office: Office| ((clock.fraction - office.start_fraction()) * day) as f32;
    let calling = clock.present
        && clock.brightness > 0.22
        && since_bell(clock.office) >= office_bell_span_seconds(clock.office) as f32;
    let home = Pose {
        feet: seat,
        facing: vec2(-SEATS[index].signum() * 0.78, 0.63).normalize(),
        look: (phase * 1.53).sin() * 0.56,
        call: if calling {
            pulse(phase.rem_euclid(8.7) - 2.7, 0.34)
        } else {
            0.0
        },
        ..default()
    };
    let Some(yard) = Yard::on(clock.weekday).filter(|_| clock.present && index < TRAVELLERS) else {
        return home;
    };
    let rank = if yard == Yard::Coswald {
        TRAVELLERS - 1 - index
    } else {
        index
    };
    let ground = Vec3::Y * trial.map_or(0., |view| view.ground(yard.landing(rank).xz()));
    let lag = |i: usize| i as f32 * 0.53;
    let out = since_bell(Office::Dayspring)
        - office_bell_span_seconds(Office::Dayspring) as f32
        - lag(rank);
    let back = since_bell(Office::Lamplight) - lag(TRAVELLERS - 1 - rank);
    let duration = yard.flight_seconds();
    if out <= 0.0 || back >= duration {
        return home;
    }
    if out >= duration && back <= 0.0 {
        let bird = forage(yard, rank, out - duration, out - duration - back);
        let bird = Pose {
            feet: bird.feet + ground,
            ..bird
        };
        return bird;
    }
    let returning = back > 0.0;
    let t = if returning { duration - back } else { out };
    let line = yard.route(seat, rank);
    // The seat is up already, and the drop from it. The way on is flown over the
    // roofs, and they stand on the ground under it.
    let line = {
        let mut line = line;
        for (_, at) in &mut line[2..5] {
            at.y += trial.map_or(0., |view| view.ground(at.xz()));
        }
        line[5].1 += ground;
        line
    };
    let (feet, tangent) = flight(&line, t);
    let velocity = if returning { -tangent } else { tangent };
    let edge = t.min(duration - t);
    let spread = smooth(edge / 0.32);
    let near_roost = t < duration * 0.5;
    let standing = if near_roost {
        home.facing
    } else {
        (yard.patch() - yard.landing(rank)).xz().normalize()
    };
    let glide = smooth(((phase * 1.22).sin() - 0.12) * 2.6) * smooth(edge - 1.0);
    let stroke = phase * TAU * (2.65 + 0.04 * index as f32);
    let rows = (1.0 - glide) * smooth((edge - 0.24) / 0.32);
    // Into the bends of the line.
    let (_, before) = flight(&line, t - 0.2);
    let (_, after) = flight(&line, t + 0.2);
    let bends = before.xz().angle_to(after.xz()) / 0.4 * if returning { 1.0 } else { -1.0 };
    let bends = if bends.is_finite() { bends } else { 0.0 };
    Pose {
        feet,
        facing: standing.rotate_towards(velocity.xz().normalize(), PI * spread),
        pitch: velocity.y.atan2(velocity.xz().length()).clamp(-0.48, 0.45) * spread,
        roll: banked(bends * velocity.xz().length()),
        spread,
        beat: 0.12 + 0.76 * stroke.sin() * rows,
        drive: -stroke.cos() * rows,
        look: if near_roost {
            home.look * (1.0 - spread)
        } else {
            0.0
        },
        ..default()
    }
}

#[derive(Component)]
struct Ravens;

/// What they are made of by day, and the black glass of a dream.
#[derive(Resource)]
struct Looks([Handle<StandardMaterial>; 2]);

pub(crate) fn install(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(PostUpdate, animate.after(VisibilitySystems::UpdateFrusta));
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let looks = [false, true].map(|dreaming| materials.add(model::looks(dreaming)));
    commands.insert_resource(Looks(looks.clone()));
    commands.spawn((
        Ravens,
        Name::new("The Lanthorn ravens"),
        Mesh3d(meshes.add(idle_batch_mesh())),
        MeshMaterial3d(looks[0].clone()),
        NoFrustumCulling,
    ));
}

#[allow(clippy::too_many_arguments)]
fn animate(
    clock: Option<Res<WorldClockState>>,
    camera: Single<(&GlobalTransform, &Frustum), With<PlayerCamera>>,
    batch: Single<(&Mesh3d, &mut MeshMaterial3d<StandardMaterial>), With<Ravens>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scratch: Local<BatchScratch>,
    mut others: Local<Vec<BatchScratch>>,
    looks: Res<Looks>,
    trial: Option<Res<super::terrain_trial::View>>,
    dreamt: Option<Res<DreamtRavens>>,
) {
    let (camera, view) = *camera;
    let (mesh, mut material) = batch.into_inner();
    let eye = camera.translation();
    let glass = dreamt.is_some();
    let looks = &looks.0[usize::from(glass)];
    if material.0 != *looks {
        material.0 = looks.clone();
    }
    let sight = model::Sight { eye, glass };
    let clock = clock.as_deref().copied().unwrap_or_default();
    let count = dreamt
        .as_deref()
        .map_or(SEATS.len(), |birds| birds.others.len());
    let birds = (0..count).map(|i| match dreamt.as_deref() {
        Some(birds) => birds.others[i],
        None => pose(&clock, i, trial.as_deref()),
    });
    let seen: Vec<(Pose, Detail)> = birds
        .map(|bird| (bird, eye.distance(bird.feet)))
        .filter(|(bird, far)| {
            let sphere = ViewSphere {
                center: bird.feet.into(),
                radius: 1.1,
            };
            *far <= DRAW_M && view.intersects_sphere(&sphere, true)
        })
        .map(|(bird, far)| (bird, Detail::at(far)))
        .collect();
    let own = dreamt.as_deref().and_then(|birds| birds.own);
    // A bird near by has some twenty thousand corners. Each is a task of its own.
    let room = seen.len().max(others.len());
    others.resize_with(room, BatchScratch::default);
    ComputeTaskPool::get().scope(|tasks| {
        for (&(bird, detail), out) in seen.iter().zip(others.iter_mut()) {
            tasks.spawn(async move { model::draw(out, bird, detail, sight) });
        }
        if let Some((eye, body)) = own {
            let scratch = &mut *scratch;
            tasks.spawn(async move { model::draw_own(scratch, eye, body) });
        }
    });
    for other in others.iter_mut().take(seen.len()) {
        scratch.append(other);
    }
    write_batch_mesh_reusing(&mut meshes, &mesh.0, &mut scratch);
}
