//! Metered from the interpolated walk, including turns. Looking round at
//! market must not swing a seven-metre turnout through the crowd.
use bevy::prelude::*;
use std::collections::VecDeque;
use std::f32::consts::TAU;

pub(super) const RADIUS: f32 = 0.52;
pub(super) const TRACK: f32 = 1.10; // hub to centre
pub(super) const STRIDE: f32 = 1.64;
const HORSE: f32 = 2.12;
const WAGON: f32 = 5.55;
const STEP: f32 = 0.065;
const JUMP: f32 = 2.0;

pub(super) struct Team {
    // At most 128 samples. The newest point is live, the rest are at
    // least STEP apart, enough for both axles even at high frame rates.
    trail: VecDeque<Vec3>,
    pub bed: Transform,
    pub horse: Transform,
    pub roll: [f32; 2],
    pub phase: f32,
    pub walk: f32,
    still: f32,
}

fn ground(leader: &Transform) -> Vec3 {
    // Sample the Cut's kerb lift *where the leader walked*. The wheels
    // reach that same ramp a few metres later than the head does.
    leader.translation - Vec3::Y * cathedral_sim::WALK_Y as f32
}

impl Team {
    pub fn new(leader: &Transform) -> Self {
        let start = ground(leader);
        let back = leader.rotation * Vec3::Z;
        let mut trail = VecDeque::with_capacity(128);
        trail.push_back(start);
        trail.push_back(start + back * 8.0);
        let pose = |behind: f32| {
            Transform::from_translation(start + back * behind).with_rotation(leader.rotation)
        };
        Self {
            trail,
            bed: pose(WAGON),
            horse: pose(HORSE),
            roll: [0.; 2],
            phase: 0.,
            walk: 0.,
            still: 1.,
        }
    }

    fn behind(&self, mut metres: f32) -> Vec3 {
        let mut a = self.trail[0];
        for &b in self.trail.iter().skip(1) {
            let length = a.distance(b);
            if length > 0. && metres <= length {
                return a.lerp(b, metres / length);
            }
            metres -= length;
            a = b;
        }
        a
    }

    fn along(&self, metres: f32, half: f32, previous: Transform) -> Transform {
        let fore = self.behind(metres - half);
        let aft = self.behind(metres + half);
        let forward = (fore - aft).normalize_or(previous.rotation * Vec3::NEG_Z);
        Transform::from_translation(fore.midpoint(aft)).looking_to(forward, Vec3::Y)
    }

    pub fn follow(&mut self, leader: &Transform, dt: f32) {
        let point = ground(leader);
        let step = point.distance(self.trail[0]);
        if step > JUMP {
            *self = Self::new(leader);
            return;
        }
        if step == 0. {
            self.still += dt;
            // Do not settle between successive 20 Hz samples.
            if self.still > 0.075 {
                self.walk = (self.walk - dt * 5.).max(0.);
            }
            return;
        }

        self.still = 0.;
        if self.trail[0].distance(self.trail[1]) >= STEP {
            self.trail.truncate(127);
            self.trail.push_front(point);
        } else {
            self.trail[0] = point;
        }
        let horse = self.along(HORSE, 1.2, self.horse);
        let travel = horse.translation.distance(self.horse.translation);
        self.phase = (self.phase + travel / STRIDE).fract();
        self.walk = (self.walk + travel * 3.5).min(1.0);
        self.horse = horse;

        let bed = self.along(WAGON, 1.0, self.bed);
        // Roll about +X. Forward is -Z, so a forward turn is negative.
        // Project each hub's displacement onto its rolling direction.
        // This leaves the inside wheel slower on a bend.
        let forward =
            ((self.bed.rotation * Vec3::NEG_Z) + (bed.rotation * Vec3::NEG_Z)).normalize_or_zero();
        for (angle, x) in self.roll.iter_mut().zip([-TRACK, TRACK]) {
            let hub = Vec3::new(x, RADIUS, 0.);
            let delta = bed.transform_point(hub) - self.bed.transform_point(hub);
            *angle = (*angle - delta.dot(forward) / RADIUS) % TAU;
        }
        self.bed = bed;
    }

    /// The shafts and cross-tree stay square to the horse. A pivoted
    /// drawbar joins the tree to the wagon even when the axle is still
    /// rounding the last bend.
    pub fn horse_in_cart(&self) -> Transform {
        let inverse = self.bed.rotation.inverse();
        Transform::from_translation(inverse * (self.horse.translation - self.bed.translation))
            .with_rotation(inverse * self.horse.rotation)
    }
}
