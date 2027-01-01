//! A brief interruption of the ordinary two-handed rest. No gesture slot,
//! route, prop or saved timer. The clock sets opportunities, not a backlog.

use super::*;
use crate::smart_actors::local_engine::LocalEngine;
use cathedral_sim::round::{motion::MotionCause, residents::ResidentPhase};

#[cfg(debug_assertions)]
pub(in crate::smart_actors) mod capture;
mod fingers;
pub(super) use fingers::Hands;
#[cfg(test)]
mod tests;

const UNFOLD: f32 = 0.48;
const LIFT: f32 = 0.64;
const RUB: f32 = 1.50;
const PINCH: f32 = 1.76;
const LOWER: f32 = 0.64;
const CONTACT: f32 = UNFOLD + LIFT;
const DRAW: f32 = CONTACT + RUB;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Crown,
    Armpit,
    Nape,
}

#[derive(Debug)]
pub(super) struct Habit {
    /// The kind of what they wear, however it was called for. Straw has a brim too.
    gear: Headgear,
    /// In linen that leaves no way in at the nape.
    wrapped: bool,
    /// Over the hair of this head, from the joint of the neck.
    crown: f32,
    poor: bool,
    phase: f32,
    // A missed lift must never play just the tail of a pinch.
    started: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Beat {
    cycle: u32,
    age: f32,
    target: Target,
    pinch: bool,
    stroke: f32,
}

impl Habit {
    pub(super) fn new(look: &AppearanceSnapshot, seed: u32) -> Self {
        use heads::Hat::*;
        let hat = heads::Hat::of(look);
        Self {
            gear: match hat {
                None => Headgear::None,
                Some(Hood) => Headgear::Hood,
                Some(Kettle) => Headgear::KettleHelm,
                Some(Brim | Straw | Rolled) => Headgear::Brim,
                Some(Coif | Knotted | Wrapped | Veil) => Headgear::Coif,
            },
            wrapped: matches!(hat, Some(Wrapped | Veil)),
            crown: heads::landmarks(face_index(look)).crown,
            poor: look.outfit == OutfitClass::Poor,
            phase: hash01(seed, 93),
            started: None,
        }
    }

    fn period(&self) -> f64 {
        if self.poor { 30. } else { 120. }
    }

    pub(super) fn active(&self) -> bool {
        self.started.is_some()
    }

    pub(super) fn sample(&self, now: f64, dt: f32, seed: u32) -> Option<Beat> {
        let period = self.period();
        let cycles = now / period + f64::from(self.phase);
        let age = (cycles.fract() * period) as f32;
        let cycle = cycles as u32;
        if age >= DRAW + PINCH + LOWER || (self.started != Some(cycle) && age > dt + 0.00001) {
            return None;
        }
        // Different bits stagger the three reaches and the five-beat
        // follow-up. Every target can lead to the pinch on the same body.
        let pinch = (cycle + (seed >> 9)) % 5 == 0;
        if !pinch && age >= DRAW + LOWER {
            return None;
        }
        let target =
            [Target::Armpit, Target::Crown, Target::Nape][((cycle + (seed >> 24)) % 3) as usize];
        let target = if self.wrapped && target == Target::Nape {
            Target::Crown
        } else {
            target
        };
        let t = (age - CONTACT).clamp(0., RUB);
        let rate = 3.88 + 0.24 * hash01(seed ^ cycle, 94);
        let stroke = (t * TAU * rate).sin() * smoothstep(0., 0.10, t.min(RUB - t));
        Some(Beat {
            cycle,
            age,
            target,
            pinch,
            stroke,
        })
    }

    pub(super) fn release(
        &mut self,
        rig: &BodyRig,
        palms: &mut needle::Palms,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
    ) {
        if self.started.take().is_some() {
            fingers::dress(palms, rig, fingers::Shape::Loose);
            for palm in [rig.left_palm, rig.right_palm] {
                if let Ok(mut hand) = parts.get_mut(palm) {
                    hand.rotation = Quat::IDENTITY;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply(
        &mut self,
        beat: Beat,
        // Their hat is off, as in church.
        bare: bool,
        pose: &mut PoseDeltas,
        rest: &RestPose,
        rig: &BodyRig,
        palms: &mut needle::Palms,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
    ) {
        self.started = Some(beat.cycle);
        if beat.age <= UNFOLD {
            return;
        }
        let draw = if beat.pinch { beat.age - DRAW } else { -1. };
        let gather = smoothstep(0., 0.72, draw);
        let close = smoothstep(0.85, 1.04, draw) * (1. - smoothstep(1.43, PINCH, draw));
        let lower = DRAW + if beat.pinch { PINCH } else { 0. };
        let lift = smoothstep(UNFOLD, CONTACT, beat.age)
            * (1. - smoothstep(lower, lower + LOWER, beat.age));
        let gear = if bare { Headgear::None } else { self.gear };
        let (bow, right) = beat.scratch(rest, gear, self.crown);
        let head = bow.slerp(Quat::from_rotation_x(-0.67 - 0.06 * close), gather);
        pose.head.blend_over(JointDelta::from_rotation(head), lift);

        let hanging_left = Arm::hanging(
            (rest.left_upper_arm, rest.left_forearm),
            &pose.left_upper_arm,
            &pose.left_forearm,
        );
        let hanging_right = Arm::hanging(
            (rest.right_upper_arm, rest.right_forearm),
            &pose.right_upper_arm,
            &pose.right_forearm,
        );
        // The left elbow leads the cross-body reach. Otherwise that arm
        // only comes up if the right hand has brought something back.
        let left = if beat.target == Target::Armpit {
            Arm {
                wrist: vec3(-0.31, 0.686, -0.11),
                pole: vec3(-1., 0.16, 0.08),
                hand: Quat::from_rotation_x(2.55) * Quat::from_rotation_z(0.42),
            }
            .towards(Arm::pinch(-1., close), gather, vec3(-0.08, 0., -0.14))
            .lift(hanging_left, (lift * 1.25).min(1.), vec3(-0.18, 0., -0.12))
        } else {
            Arm::pinch(-1., close).lift(hanging_left, lift * gather, vec3(-0.06, 0., -0.13))
        };
        let arc = match beat.target {
            Target::Crown => vec3(0.15, 0., -0.18),
            Target::Armpit => vec3(0.09, 0., -0.16),
            Target::Nape => vec3(0.26, 0., -0.12),
        };
        let right =
            right
                .towards(Arm::pinch(1., close), gather, arc)
                .lift(hanging_right, lift, arc);
        let shape = if lift <= 0.18 {
            fingers::Shape::Loose
        } else if gather > 0.38 {
            fingers::Shape::Pinching
        } else {
            fingers::Shape::Raised
        };
        fingers::dress(palms, rig, shape);
        for (arm, shoulder, upper, fore, palm) in [
            (
                left,
                rest.left_upper_arm,
                &mut pose.left_upper_arm,
                &mut pose.left_forearm,
                rig.left_palm,
            ),
            (
                right,
                rest.right_upper_arm,
                &mut pose.right_upper_arm,
                &mut pose.right_forearm,
                rig.right_palm,
            ),
        ] {
            let wrist = arm.solve(shoulder, upper, fore);
            if let Ok(mut hand) = parts.get_mut(palm) {
                hand.rotation = wrist;
            }
        }
    }
}

impl Beat {
    pub(super) fn rest(self) -> f32 {
        1. - smoothstep(0., UNFOLD, self.age)
    }

    // Targets are the pad of the extended finger, not the wrist. The
    // scalp moves with the head, the collar and armpit with the torso.
    fn scratch(self, rest: &RestPose, gear: Headgear, crown: f32) -> (Quat, Arm) {
        let s = self.stroke;
        let point = |yaw: f32, angle: f32| {
            Quat::from_rotation_y(yaw)
                * Quat::from_rotation_z(-angle)
                * Quat::from_rotation_y(-FRAC_PI_2)
        };
        let (head, pad, hand, pole) = match self.target {
            Target::Crown => {
                let head = Quat::from_rotation_z(0.10) * Quat::from_rotation_x(-0.16);
                let (at, hand) = match gear {
                    Headgear::None | Headgear::Coif => {
                        // A little down the side of it, into the hair or on the linen.
                        let top = if gear == Headgear::None {
                            crown - 0.008
                        } else {
                            0.232
                        };
                        (
                            vec3(0.029, top, -0.014 + 0.021 * s),
                            point(0.33 + 0.08 * s, 1.36),
                        )
                    }
                    // Enter from below the brim. The hood hangs lower
                    // at the side of the face than either rigid hat.
                    _ => {
                        let y = if gear == Headgear::Hood { 0.112 } else { 0.137 };
                        let (sin, cos) = (0.72 + 0.26 * s).sin_cos();
                        (
                            vec3(0.079 * cos, y, -0.092 * sin),
                            point(0.65 + 0.05 * s, 2.08),
                        )
                    }
                };
                (
                    head,
                    rest.head.translation + neck_gives(rest, head) + head * (rest.head.scale * at),
                    head * hand,
                    vec3(1., -0.85, -0.45),
                )
            }
            // Follow the widening of the ribs towards the shoulder.
            Target::Armpit => (
                Quat::from_rotation_y(0.33) * Quat::from_rotation_x(-0.37),
                vec3(-0.171 - 0.005 * s, 0.277 + 0.021 * s, -0.071),
                point(0.51, 2.02 + 0.06 * s),
                vec3(0.8, -1., -1.),
            ),
            Target::Nape => {
                // Sweep the nape of the bowed head, just over the collar.
                let (sin, cos) = (0.25 + 0.55 * s).sin_cos();
                (
                    Quat::from_rotation_x(-0.46) * Quat::from_rotation_z(0.11),
                    vec3(0.037 * sin, 0.455, 0.039 * cos - 0.012),
                    point(-0.94 + 0.06 * s, 1.32),
                    vec3(1., 0.25, -0.65),
                )
            }
        };
        (
            head,
            Arm {
                wrist: pad - hand * fingers::TIP,
                pole,
                hand,
            },
        )
    }
}

/// Torso space, +X on the wearer's right. Solve the elbow on the way
/// up and down too, so the wrist takes an arc outside the garment.
struct Arm {
    wrist: Vec3,
    pole: Vec3,
    hand: Quat,
}

impl Arm {
    fn pinch(side: f32, close: f32) -> Self {
        let hand = Quat::from_rotation_y(side * 0.33)
            * Quat::from_rotation_x(2.08)
            * Quat::from_rotation_y(-side * PI);
        let nail = vec3(side * 0.047 * (1. - close), 0.29 - 0.012 * close, -0.355);
        Self {
            wrist: nail - hand * fingers::nail(side),
            pole: vec3(side * 0.78, -1., 0.2),
            hand,
        }
    }

    fn towards(self, end: Self, t: f32, arc: Vec3) -> Self {
        Self {
            wrist: self.wrist.lerp(end.wrist, t) + arc * (4. * t * (1. - t)),
            pole: self.pole.lerp(end.pole, t),
            hand: self.hand.slerp(end.hand, t),
        }
    }

    /// The arm as the layers below left it, so that a reach starts and ends there.
    fn hanging(
        (shoulder, elbow): (Transform, Transform),
        upper: &JointDelta,
        fore: &JointDelta,
    ) -> Self {
        let up = shoulder.rotation * upper.rotation;
        let hand = up * elbow.rotation * fore.rotation;
        let bent = up * elbow.translation;
        Self {
            wrist: shoulder.translation + bent + hand * Vec3::Y * WRIST_Y,
            pole: bent,
            hand,
        }
    }

    fn lift(self, from: Self, t: f32, arc: Vec3) -> Self {
        from.towards(self, t, arc)
    }

    fn solve(self, shoulder: Transform, upper: &mut JointDelta, fore: &mut JointDelta) -> Quat {
        let reach = self.wrist - shoulder.translation;
        let axis = reach.normalize();
        let out = (self.pole - axis * self.pole.dot(axis)).normalize_or(Vec3::X);
        let a = UPPER_ARM_LENGTH;
        let b = FOREARM_LENGTH;
        let along = (a * a - b * b + reach.length_squared()) / (2. * reach.length());
        let elbow = axis * along + out * (a * a - along * along).max(0.).sqrt();
        let up = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
        let bend = Quat::from_rotation_arc(Vec3::NEG_Y, up.inverse() * (reach - elbow).normalize());
        upper.rotation = shoulder.rotation.inverse() * up;
        fore.rotation = Quat::from_rotation_x(-ELBOW_BEND_RAD) * bend;
        (up * bend).inverse() * self.hand
    }
}

/// Asked only during a live opportunity. A queued drawer, an examiner
/// and a mover waiting for their first step can all have zero speed.
pub(super) fn idle(engine: &LocalEngine, actor: &ActorId) -> bool {
    let Some((world, round)) = engine.world().zip(engine.round()) else {
        return false;
    };
    let Some(person) = world.characters.get(actor.0.as_str()) else {
        return false;
    };
    let id = person.id();
    world.is_present(id)
        && person.is_settled()
        && !person.is_walking()
        && person.state.intent.is_none()
        && !person.state.leaving_city
        && person.state.resident.as_ref().is_none_or(|r| {
            matches!(r.phase, ResidentPhase::Lingering | ResidentPhase::Resting)
                && r.destination_spot.is_none()
                && !r.optional_walk
                && !r.sheltered
        })
        && !world.custody.is_held(id)
        && !world.custody.is_escorting(id)
        && (!world.custody.holds(id) || world.custody.is_confined(id))
        && !(id.as_str() == cathedral_sim::custody::pillory::AUBIN
            && cathedral_sim::custody::pillory::occupied(world))
        && world.active_transform_job(id).is_none()
        && round
            .errand_debug(id)
            .is_none_or(|e| e.phase == cathedral_sim::round::Phase::Idle)
        && round.weather_shelter(world, id).is_none()
        && !matches!(
            round.motion_cause(world, id),
            MotionCause::Water | MotionCause::Food | MotionCause::Market
        )
        && cathedral_sim::orders::lead_point(world, id).is_none()
        && !cathedral_sim::orders::may_open(world, id)
        && !world
            .things
            .examinations
            .iter()
            .any(|e| e.examiner == *id && e.end.is_none())
        && !world.current_time.is_some_and(|time| {
            world
                .things
                .errands
                .iter()
                .any(|e| e.actor == *id && (e.due..e.ends).contains(&time.game_days()))
        })
}
