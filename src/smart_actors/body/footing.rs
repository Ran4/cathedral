//! How people stand when they stand still: with the weight on one leg, the feet together, or one of
//! them a step behind. Everybody has two ways of their own, and changes between them now and then, a
//! foot at a time. The hips move over feet that stay where they are.

use super::*;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// How long somebody has stood, at least and at most, before they make themselves comfortable. Nobody
/// does it in the same moment as the others.
const SETTLE_S: [f32; 2] = [1.2, 3.8];
const COME_S: f32 = 0.2;
const GO_S: f32 = 0.25;
/// From one way to the other, and how high a foot is lifted for it.
const CHANGE_S: f32 = 1.1;
const LIFT_M: f32 = 0.022;

/// A way to stand, in metres and radians on a grown person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Way {
    /// How far the hips go to the right, up and back.
    pub(super) hips: Vec3,
    /// How far their right side is up, and how far the chest leans back to the right over them. It
    /// does not turn, for the eyes are aimed from the root.
    pub(super) tips: f32,
    pub(super) leans: f32,
    /// The left foot and the right one: how far out from the middle, how far forward, and how far
    /// the toes point out.
    pub(super) feet: [Vec3; 2],
}

/// The same numbers are in the sketch that was approved, so whoever changes one draws it again.
const WAYS: [Way; 5] = [
    // On the right leg, the left one eased.
    Way {
        hips: Vec3::new(0.040, -0.012, 0.0),
        tips: 0.070,
        leans: 0.100,
        feet: [Vec3::new(0.112, 0.050, 0.52), Vec3::new(0.078, 0.0, 0.21)],
    },
    // On the left leg.
    Way {
        hips: Vec3::new(-0.040, -0.012, 0.0),
        tips: -0.070,
        leans: -0.100,
        feet: [
            Vec3::new(0.078, -0.004, 0.17),
            Vec3::new(0.114, 0.045, 0.56),
        ],
    },
    // One foot a step behind.
    Way {
        hips: Vec3::new(-0.014, -0.012, 0.0),
        tips: -0.026,
        leans: -0.026,
        feet: [
            Vec3::new(0.084, 0.058, 0.10),
            Vec3::new(0.092, -0.085, 0.59),
        ],
    },
    // The feet together.
    Way {
        hips: Vec3::new(0.0, -0.002, 0.0),
        tips: 0.0,
        leans: 0.0,
        feet: [Vec3::new(0.058, 0.0, 0.35), Vec3::new(0.058, -0.006, 0.28)],
    },
    // The feet apart.
    Way {
        hips: Vec3::new(0.0, -0.003, 0.0),
        tips: 0.0,
        leans: 0.0,
        feet: [Vec3::new(0.128, 0.008, 0.35), Vec3::new(0.124, 0.0, 0.28)],
    },
];
/// The first of those in which the chest is straight, for whoever has something in their hands.
const STRAIGHT: usize = 3;
/// How the rig stands by itself. They come from there with a step like any other.
const BY_ITSELF: usize = WAYS.len();

/// For measuring: with `CATHEDRAL_NO_FOOTING=1` everybody stands straight on both legs, as before.
fn is_off() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var_os("CATHEDRAL_NO_FOOTING").is_some();
        if asked {
            info!("[footing] CATHEDRAL_NO_FOOTING: nobody stands in a way of their own");
        }
        asked
    })
}

fn way(k: usize) -> Way {
    WAYS.get(k).copied().unwrap_or(Way::BY_ITSELF)
}

impl Way {
    /// How the rig stands by itself.
    pub(super) const BY_ITSELF: Self = Self {
        hips: Vec3::ZERO,
        tips: 0.0,
        leans: 0.0,
        feet: [Vec3::new(0.113, 0.0, 0.0); 2],
    };

    /// On the way to another one: the hips all along, first the left foot and then the right.
    /// Says how high the feet are, too.
    pub(super) fn towards(self, other: Self, t: f32) -> (Self, [f32; 2]) {
        let hips = smoothstep(0.0, 1.0, t);
        let steps = [smoothstep(0.0, 0.5, t), smoothstep(0.5, 1.0, t)];
        let between = |from: f32, to: f32| from * (1.0 - hips) + to * hips;
        let way = Self {
            hips: self.hips.lerp(other.hips, hips),
            tips: between(self.tips, other.tips),
            leans: between(self.leans, other.leans),
            feet: std::array::from_fn(|k| self.feet[k].lerp(other.feet[k], steps[k])),
        };
        (way, steps.map(|step| LIFT_M * 4.0 * step * (1.0 - step)))
    }

    /// Lays it over a pose, and says how the feet are turned on the shins.
    fn lay(
        &self,
        lifts: [f32; 2],
        pose: &mut PoseDeltas,
        rest: &RestPose,
        weight: f32,
    ) -> [Quat; 2] {
        self.shift_hips(pose, weight);
        let back = Quat::from_rotation_z(-self.leans * weight);
        pose.torso.rotation = back * pose.torso.rotation;
        // On the side that the chest leans to, an arm that hangs would hang in the skirts.
        let arm = if self.leans > 0.0 {
            &mut pose.right_upper_arm
        } else {
            &mut pose.left_upper_arm
        };
        arm.rotation = back.inverse() * arm.rotation;
        self.plant(lifts, pose, rest, weight)
    }

    pub(super) fn shift_hips(&self, pose: &mut PoseDeltas, weight: f32) {
        pose.pelvis.translation += self.hips * weight;
        pose.pelvis.rotation = Quat::from_rotation_z(self.tips * weight) * pose.pelvis.rotation;
    }

    /// Lets the legs reach from the hips, wherever those are, to the feet, and says how these are
    /// turned on the shins to lie flat.
    pub(super) fn plant(
        &self,
        lifts: [f32; 2],
        pose: &mut PoseDeltas,
        rest: &RestPose,
        weight: f32,
    ) -> [Quat; 2] {
        let size = rest.pelvis.scale;
        let mut hips = pose.pelvis;
        hips.translation *= size.y;
        let to_hips = hips.over(&rest.pelvis).compute_affine().inverse();
        let turned = pose.pelvis.rotation.inverse();
        let legs = [
            (
                -1.0,
                &mut pose.left_thigh,
                &mut pose.left_shin,
                &rest.left_thigh,
            ),
            (
                1.0,
                &mut pose.right_thigh,
                &mut pose.right_shin,
                &rest.right_thigh,
            ),
        ];
        let mut feet = [Quat::IDENTITY; 2];
        for (k, (side, thigh, shin, hip)) in legs.into_iter().enumerate() {
            let foot = self.feet[k];
            let ankle = vec3(
                side * foot.x * size.x,
                GROUND_Y + (FOOT_HEIGHT + lifts[k]) * size.y,
                -foot.y * size.z,
            );
            let flat = turned * Quat::from_rotation_y(-side * foot.z);
            let to = to_hips.transform_point3(ankle) - hip.translation;
            let [upper, lower] = leg(to, flat * Vec3::NEG_Z);
            let bent = [hip.rotation.inverse() * upper, upper.inverse() * lower];
            thigh.blend_over(JointDelta::from_rotation(bent[0]), weight);
            shin.blend_over(JointDelta::from_rotation(bent[1]), weight);
            feet[k] = Quat::IDENTITY.slerp(lower.inverse() * flat, weight);
        }
        feet
    }
}

/// The thigh and the shin of a leg that reaches from the hip `to` the ankle, the knee `ahead`.
fn leg(to: Vec3, ahead: Vec3) -> [Quat; 2] {
    let axis = to.normalize();
    let reach = to.length().min(THIGH_LENGTH + SHIN_LENGTH - 0.0015);
    let along = (THIGH_LENGTH.powi(2) - SHIN_LENGTH.powi(2) + reach * reach) / (2.0 * reach);
    let out = (ahead - axis * ahead.dot(axis)).normalize();
    let knee = axis * along + out * (THIGH_LENGTH.powi(2) - along * along).max(0.0).sqrt();
    [knee, axis * reach - knee].map(|bone| {
        let up = -bone.normalize();
        let behind = -(ahead - up * ahead.dot(up)).normalize();
        Quat::from_mat3(&Mat3::from_cols(up.cross(behind), up, behind))
    })
}

/// A pose in every one of them.
#[cfg(test)]
pub(super) fn every_way(pose: &PoseDeltas, rest: &RestPose) -> [PoseDeltas; WAYS.len()] {
    WAYS.map(|way| {
        let mut pose = *pose;
        way.lay([0.0; 2], &mut pose, rest, 1.0);
        pose
    })
}

#[derive(Debug)]
pub(super) struct Footing {
    own: [usize; 2],
    period: f32,
    offset: f32,
    /// The way they stand, the one they come from, and how far they have come.
    way: usize,
    from: usize,
    changed: f32,
    /// How long it takes them to settle, how long they have stood still, and how much of it is laid
    /// over the pose.
    settles: f32,
    still: f32,
    weight: f32,
    /// How far the feet had gone with the hips when they began to settle.
    swayed: f32,
    /// Whether the feet are turned on the shins.
    turned: bool,
}

impl Footing {
    pub(super) fn new(seed: u32) -> Self {
        let ways = WAYS.len() as f32;
        let first = (hash01(seed, 47) * ways) as usize;
        let other = 1 + (hash01(seed, 48) * (ways - 1.0)) as usize;
        Self {
            own: [first, (first + other) % WAYS.len()],
            period: 41.0 + 22.0 * hash01(seed, 49),
            offset: 2.0 * hash01(seed, 50),
            way: first,
            from: first,
            changed: 1.0,
            settles: SETTLE_S[0] + (SETTLE_S[1] - SETTLE_S[0]) * hash01(seed, 55),
            still: 0.0,
            weight: 0.0,
            swayed: 0.0,
            turned: false,
        }
    }

    /// The way that they have at this time. With something in their hands they keep the chest
    /// straight over the hips.
    fn wanted(&self, laden: bool, now: f64) -> usize {
        let cycles = now / f64::from(self.period) + f64::from(self.offset);
        let own = self.own[(cycles as u64 % 2) as usize];
        if laden && own < STRAIGHT {
            STRAIGHT + self.own[0] % (WAYS.len() - STRAIGHT)
        } else {
            own
        }
    }

    /// A step further towards standing, or away from it. Somebody who comes into sight stands
    /// `already`. Further off nobody `shifts`. Says whether anything moved.
    pub(super) fn step(
        &mut self,
        stands: bool,
        laden: bool,
        already: bool,
        shifts: bool,
        now: f64,
        dt: f32,
    ) -> bool {
        let stands = stands && !is_off();
        let before = (self.weight, self.way, self.changed);
        self.still = if !stands {
            0.0
        } else if already {
            self.settles
        } else {
            (self.still + dt).min(self.settles)
        };
        let settled = self.still >= self.settles;
        if self.weight == 0.0 {
            self.way = self.wanted(laden, now);
            (self.from, self.changed) = if already || !shifts {
                (self.way, 1.0)
            } else {
                (BY_ITSELF, 0.0)
            };
        } else if !shifts {
            self.changed = 1.0;
        } else if self.changed < 1.0 {
            self.changed = (self.changed + dt / CHANGE_S).min(1.0);
        } else {
            let wanted = self.wanted(laden, now);
            if settled && wanted != self.way {
                (self.from, self.way, self.changed) = (self.way, wanted, 0.0);
            }
        }
        self.weight = if settled && already {
            1.0
        } else if settled {
            (self.weight + dt / COME_S).min(1.0)
        } else {
            (self.weight - dt / GO_S).max(0.0)
        };
        before != (self.weight, self.way, self.changed)
    }

    /// Until they settle the feet go with the hips, and from there they step.
    pub(super) fn sways(&mut self, hips: f32, rest: &RestPose) {
        if self.weight == 0.0 {
            self.swayed = hips * rest.pelvis.scale.y / rest.pelvis.scale.x;
        }
    }

    /// So far off nobody sees how they stand. Says whether they stood in a way of their own.
    pub(super) fn leave(&mut self) -> bool {
        self.still = 0.0;
        std::mem::take(&mut self.weight) > 0.0
    }

    /// Lays it over a pose, and says how the feet are turned.
    pub(super) fn lay(&self, pose: &mut PoseDeltas, rest: &RestPose) -> [Quat; 2] {
        if self.weight == 0.0 {
            return [Quat::IDENTITY; 2];
        }
        let mut from = way(self.from);
        if self.from == BY_ITSELF {
            from.feet[0].x -= self.swayed;
            from.feet[1].x += self.swayed;
        }
        let (way, lifts) = from.towards(way(self.way), self.changed);
        way.lay(lifts, pose, rest, smoothstep(0.0, 1.0, self.weight))
    }

    /// Turns the feet, and once back again. Whoever sits, limps or walks the wheel turns their
    /// own, after this.
    pub(super) fn turn_feet(
        &mut self,
        feet: [Quat; 2],
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
    ) {
        let stands = self.weight > 0.0;
        if !stands && !self.turned {
            return;
        }
        self.turned = stands;
        for (foot, turned) in rig.feet.into_iter().zip(feet) {
            at_work::turn(foot, turned, parts);
        }
    }
}
