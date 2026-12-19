//! Eleven walks over the same distance samples as the ordinary stride.
//! Keep the upper layers, the unscaled actor root and both hand anchors.

use super::*;
use cathedral_sim::gait::Limp;

mod stick;
#[cfg(test)]
mod tests;
mod wood;

pub(super) use stick::support;
pub(super) use wood::Wood;

#[cfg(debug_assertions)]
pub(super) fn observing() -> bool {
    std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_LIMPS",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
}

/// Read the previous pose, already propagated to the image, at the
/// drive's shutter. These measurements never move a joint or an actor.
#[cfg(debug_assertions)]
pub(super) fn observe(
    id: &ActorId,
    rig: &BodyRig,
    state: &BodyPoseState,
    parts: &Query<&mut Transform, Without<ActorView>>,
    visibility: &Query<&mut Visibility>,
    now: f64,
) {
    let Some(walk) = &state.limp else { return };
    let Ok(pelvis) = parts.get(rig.pelvis) else {
        return;
    };
    let knee = |e| {
        parts.get(e).map_or(0., |joint| {
            joint.rotation.angle_between(Quat::IDENTITY).to_degrees()
        })
    };
    let tip = walk
        .cane
        .as_ref()
        .filter(|s| {
            visibility
                .get(s.entity)
                .is_ok_and(|v| *v != Visibility::Hidden)
        })
        .and_then(|s| parts.get(s.entity).ok())
        .map_or(-1., |stick| stick.translation.y - GROUND_Y);
    debug!(target: "limps", actor = id.0.as_str(), seconds = now, walk = state.walk_blend,
        phase = walk.phase, shift = pelvis.translation.x, tip,
        left = knee(rig.left_shin), right = knee(rig.right_shin), "Street stride");
}

/// Only these eleven need ankle joints during a walk. Keep the extra
/// state off the hot row of every other body in the city.
#[derive(Debug)]
pub(super) struct Walk {
    pub gait: Limp,
    feet: [Entity; 2],
    active: bool,
    phase: f32,
    cane: Option<stick::Cane>,
}

impl Walk {
    pub(super) fn new(
        commands: &mut Commands,
        root: Entity,
        assets: &BodyAssets,
        gait: Limp,
        feet: [Entity; 2],
        right_shin: Entity,
        fade: &VisibilityRange,
    ) -> Box<Self> {
        if gait == Limp::Peg {
            // Same knee pivot in the street and on the stool. Leave an
            // ankle transform for poses that turn both feet. No second
            // boot, and a change of hose must not repaint the timber.
            commands
                .entity(right_shin)
                .remove::<(HosePart, ActorOutfit)>()
                .insert((
                    Name::new("Cobb's wooden leg"),
                    Mesh3d(assets.wood.peg.clone()),
                    MeshMaterial3d(assets.wood.material.clone()),
                ));
            commands
                .entity(feet[1])
                .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>)>();
        }
        Box::new(Self {
            gait,
            feet,
            active: false,
            phase: 0.,
            cane: (gait == Limp::Stick).then(|| stick::Cane::spawn(commands, root, assets, fade)),
        })
    }

    pub(super) fn has_stick(&self) -> bool {
        self.cane.is_some()
    }

    pub(super) fn settle(
        &mut self,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        visibility: &mut Query<&mut Visibility>,
    ) {
        if self.active {
            self.active = false;
            self.set_feet(parts, [Quat::IDENTITY; 2]);
            if let Some(cane) = &mut self.cane {
                cane.hide(visibility);
            }
        }
    }

    fn set_feet(&self, parts: &mut Query<&mut Transform, Without<ActorView>>, angles: [Quat; 2]) {
        for (foot, angle) in self.feet.into_iter().zip(angles) {
            if let Ok(mut foot) = parts.get_mut(foot) {
                foot.rotation = angle;
            }
        }
    }

    pub(super) fn stride(
        &mut self,
        pose: &mut PoseDeltas,
        rest: &RestPose,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        phase: f32,
        weight: f32,
        urgency: f32,
    ) {
        self.active = true;
        self.phase = phase.rem_euclid(1.);
        let angles = fit(pose, rest, self.gait, self.phase, weight, urgency);
        self.set_feet(parts, angles);
    }
}

// Left contact is phase zero, right contact half a stride later. In
// support the shoe retreats by exactly the distance travelled. Smoothly
// recover one stride in the air with the same velocity at both ends.
const SUPPORT: f32 = 0.54;

#[derive(Clone, Copy)]
struct Step {
    back: f32,
    lift: f32,
}

fn step(phase: f32, stride: f32) -> Step {
    let swing = ((phase - SUPPORT) / (1. - SUPPORT)).clamp(0., 1.);
    Step {
        back: stride * (phase - SUPPORT * 0.5 - swing * swing * (3. - 2. * swing)),
        lift: (PI * swing).sin().powi(2),
    }
}

/// Positive side is the wearer's right. A weak leg reaches less far
/// forward, but the sound leg still has to bring the body past it.
struct Style {
    side: f32,
    short: f32,
    arc: f32,
    clearance: f32,
    knee: f32,
    drop: f32,
}

impl Style {
    fn of(gait: Limp) -> Self {
        use Limp::*;
        // Side, reach lost and outward sweep (m), toe clearance (m),
        // swing flexion (rad), hip drop (rad). Petronel favours neither leg.
        let (side, short, arc, clearance, knee, drop) = match gait {
            Roll => (0., 0.000, 0.092, 0.022, 0.16, 0.12),
            StraightRight => (1., 0.046, 0.197, 0.030, 0.00, 0.07),
            Stick => (-1., 0.048, 0.040, 0.044, 0.58, 0.17),
            HipHitch => (-1., 0.055, 0.063, 0.048, 0.63, 0.21),
            Sweep => (1., 0.057, 0.159, 0.027, 0.10, 0.13),
            Drag => (-1., 0.039, 0.070, 0.013, 0.23, 0.12),
            Guarded => (1., 0.027, 0.053, 0.041, 0.47, 0.07),
            LockedRight => (1., 0.038, 0.111, 0.021, 0.08, 0.15),
            Peg => (1., 0.050, 0.112, 0.040, 0.14, 0.15),
            TurnedIn => (-1., 0.024, 0.059, 0.097, 0.83, 0.09),
            ShortStep => (-1., 0.054, 0.027, 0.052, 0.62, 0.06),
        };
        Self {
            side,
            short,
            arc,
            clearance,
            knee,
            drop,
        }
    }
}

struct Footfall {
    sole: Vec3,
    hip: Transform,
    lower: f32,
    boot: f32,
    reach: f32,
    toe: f32,
}

impl Footfall {
    // The leg inherits the build's non-uniform scale. A sole normal
    // transforms by inverse transpose. Offset the ankle along that same
    // normal in leg space so a rolling pelvis can't slide the sole.
    fn ankle(&self, inverse: Quat, scale: Vec3) -> Vec3 {
        let normal = (scale * (inverse * Vec3::Y)).normalize();
        inverse * self.sole / scale - self.hip.translation + normal * self.boot
    }

    /// Highest pelvis that still reaches this footprint at the requested
    /// knee bend. The rig scales width and depth separately from height.
    /// Express the vertical line through the pelvis in unscaled leg space
    /// and intersect it with the sphere of reach around the ankle.
    fn height(&self, inverse: Quat, scale: Vec3) -> f32 {
        let to = self.ankle(inverse, scale);
        let up = inverse * Vec3::Y / scale;
        let a = up.length_squared();
        let b = to.dot(up);
        (b + (b * b + a * (self.reach.powi(2) - to.length_squared()))
            .max(0.)
            .sqrt())
            / a
    }

    fn bend(
        &self,
        thigh: &mut JointDelta,
        shin: &mut JointDelta,
        pelvis: &Transform,
        weight: f32,
    ) -> Quat {
        let inverse = pelvis.rotation.inverse();
        let ankle = self.ankle(inverse, pelvis.scale) - inverse * pelvis.translation / pelvis.scale;
        let knee = ((ankle.length_squared() - THIGH_LENGTH.powi(2) - self.lower.powi(2))
            / (2. * THIGH_LENGTH * self.lower))
            .clamp(-1., 1.)
            .acos();
        let pitch = (self.lower * knee.sin()).atan2(THIGH_LENGTH + self.lower * knee.cos());
        let upper =
            Quat::from_rotation_arc(Vec3::NEG_Y, ankle.normalize()) * Quat::from_rotation_x(pitch);
        let lower = Quat::from_rotation_x(-knee);
        thigh.rotation = Quat::IDENTITY.slerp(self.hip.rotation.inverse() * upper, weight);
        shin.rotation = Quat::IDENTITY.slerp(lower, weight);
        // Cancel the shin and pelvis so heel and toe land together.
        let normal = (pelvis.scale * (inverse * Vec3::Y)).normalize();
        let boot = Quat::from_rotation_arc(Vec3::Y, normal) * Quat::from_rotation_y(self.toe);
        Quat::IDENTITY.slerp((upper * lower).inverse() * boot, weight)
    }
}

/// Adult root-local metres, scaled about the soles by the pose writer.
/// The torso already carries the ordinary turn lean, fatigue and stagger.
fn fit(
    pose: &mut PoseDeltas,
    rest: &RestPose,
    gait: Limp,
    phase: f32,
    weight: f32,
    urgency: f32,
) -> [Quat; 2] {
    let style = Style::of(gait);
    let load = (TAU * (phase - (SUPPORT - 0.5) * 0.5)).sin(); // +1 over the left
    let bearing = (-style.side * load).max(0.);
    let (width, sway) = match gait {
        Limp::Roll => (0.157, 0.086),
        Limp::Peg => (0.145, 0.069),
        _ => (0.119, 0.042),
    };
    let across = -sway * load;
    let yaw = if gait == Limp::Peg { 0.48 } else { 0. };
    let feet = [(-1., rest.left_thigh), (1., rest.right_thigh)].map(|(sign, hip)| {
        let weak = sign == style.side || style.side == 0.;
        let peg = gait == Limp::Peg && weak;
        let p = if sign < 0. {
            phase
        } else {
            (phase + 0.5).fract()
        };
        let step = step(p, gait.stride_m());
        let height = if weak { style.clearance } else { 0.075 };
        let offset = if weak { style.arc } else { 0.018 };
        let knee = if weak { style.knee } else { 0.79 };
        let bend = knee * (0.14 + 0.86 * step.lift);
        let lower = if peg {
            SHIN_LENGTH + FOOT_HEIGHT
        } else {
            SHIN_LENGTH
        };
        let sole = Vec3::new(
            sign * (width + offset * step.lift - 0.043 * urgency) - across,
            GROUND_Y + height * step.lift,
            step.back + style.short * sign * style.side,
        );
        Footfall {
            sole,
            hip,
            lower,
            boot: if peg { 0. } else { FOOT_HEIGHT },
            reach: (THIGH_LENGTH.powi(2) + lower.powi(2) + 2. * THIGH_LENGTH * lower * bend.cos())
                .sqrt(),
            toe: if gait == Limp::TurnedIn && weak {
                -0.47
            } else {
                0.
            },
        }
    });

    let scale = rest.pelvis.scale / rest.pelvis.scale.y;
    let heights = |roll| {
        let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll);
        (
            rotation,
            feet.each_ref()
                .map(|foot| foot.height(rotation.inverse(), scale)),
        )
    };
    let mut roll = style.drop * load;
    // At a transfer a straight leg cannot absorb an error by bending.
    // Raise its hip instead. Petronel has to do this on both sides.
    if style.knee < 0.3 {
        for _ in 0..4 {
            let (_, [l, r]) = heights(roll);
            if (r - l).abs() < 0.00001 || (style.side != 0. && style.side * (r - l) <= 0.) {
                break;
            }
            roll = (roll + (r - l) / (2. * HIP_X * scale.x)).clamp(-0.25, 0.25);
        }
    }
    let (rotation, [left, right]) = heights(roll);
    // At the limit of Nett's hip tilt the free shoe may need to stay
    // airborne a little longer. His right knee never supplies the slack.
    let height = if gait == Limp::StraightRight {
        right
    } else {
        left.min(right)
    };
    let pelvis = Transform {
        translation: Vec3::Y * height,
        rotation,
        scale,
    };
    pose.pelvis.translation = Vec3::new(across, pelvis.translation.y, 0.) * weight;
    pose.pelvis.rotation = Quat::IDENTITY.slerp(rotation, weight);
    // Petronel leads with alternating shoulders. Gile braces over the
    // right hand, while Pike carries his weight over the damaged hip.
    let lean = match gait {
        Limp::Roll => 0.205 * load,
        Limp::Stick => -0.062 - 0.085 * bearing,
        Limp::HipHitch => 0.075 * load + 0.086 * bearing,
        Limp::Peg => 0.10 * load + 0.055,
        _ => 0.054 * load - style.side * 0.045 * bearing,
    };
    pose.torso.rotation = Quat::from_rotation_z((lean - roll) * weight) * pose.torso.rotation;
    [
        feet[0].bend(&mut pose.left_thigh, &mut pose.left_shin, &pelvis, weight),
        feet[1].bend(&mut pose.right_thigh, &mut pose.right_shin, &pelvis, weight),
    ]
}
