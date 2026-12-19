//! The tip leads the left shoe. Pin it to the street during support,
//! swing it clear, then solve the right arm to the handle of a rigid stick.

use super::*;
use crate::smart_actors::hands::PROP_IN_HAND_Y;

pub(super) const LENGTH: f32 = 0.94;

#[derive(Debug)]
pub(super) struct Cane {
    pub entity: Entity,
    planted: Option<Vec3>,
}

impl Cane {
    pub(super) fn spawn(
        commands: &mut Commands,
        root: Entity,
        assets: &BodyAssets,
        fade: &VisibilityRange,
    ) -> Self {
        let entity = commands
            .spawn((
                Name::new("Gile Tarn's stick"),
                Mesh3d(assets.wood.cane.clone()),
                MeshMaterial3d(assets.wood.material.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                fade.clone(),
                ChildOf(root),
            ))
            .id();
        Self {
            entity,
            planted: None,
        }
    }

    pub(super) fn hide(&mut self, visibility: &mut Query<&mut Visibility>) {
        self.planted = None;
        if let Ok(mut v) = visibility.get_mut(self.entity) {
            v.set_if_neq(Visibility::Hidden);
        }
    }

    fn tip(&mut self, phase: f32, stature: f32, root: &Transform) -> Vec3 {
        let step = step(phase, Limp::Stick.stride_m());
        let local =
            Vec3::new(0.38, 0.079 * step.lift, step.back - 0.14) * stature + Vec3::Y * GROUND_Y;
        if phase > SUPPORT {
            self.planted = None;
            return local;
        }
        let world = root.transform_point(local);
        let point = self.planted.get_or_insert(world);
        // Keep contact through steering and avoidance. Release an old
        // plant on a snap, a sharp corner or a skipped stride.
        if point.xz().distance_squared(world.xz()) > (0.18 * stature).powi(2) {
            *point = world;
        }
        root.compute_affine()
            .inverse()
            .transform_point3(*point)
            .with_y(GROUND_Y)
    }
}

pub(in crate::smart_actors::body) fn support(
    state: &mut BodyPoseState,
    root: &Transform,
    pose: &mut PoseDeltas,
    parts: &mut Query<&mut Transform, Without<ActorView>>,
    visibility: &mut Query<&mut Visibility>,
) {
    let free = state.walk_blend > 0.15 && !state.idle_arms.active() && state.right_hand_free();
    let Some(walk) = state.limp.as_deref_mut() else {
        return;
    };
    let Some(cane) = &mut walk.cane else { return };
    if !free {
        cane.hide(visibility);
        return;
    }
    let stature = state.rest.pelvis.scale.y;
    let tip = cane.tip(walk.phase, stature, root);
    if let (Ok(mut stick), Ok(mut visible)) =
        (parts.get_mut(cane.entity), visibility.get_mut(cane.entity))
    {
        *stick = reach(pose, &state.rest, tip);
        visible.set_if_neq(Visibility::Inherited);
    }
}

fn reach(pose: &mut PoseDeltas, rest: &RestPose, tip: Vec3) -> Transform {
    let stature = rest.pelvis.scale.y;
    // Match write_pose, including the independent hip and shoulder scales.
    let pelvis = Transform {
        translation: rest.pelvis.translation + pose.pelvis.translation * stature,
        rotation: pose.pelvis.rotation,
        scale: rest.pelvis.scale,
    };
    let chest = Transform {
        translation: rest.torso.translation + pose.torso.translation,
        rotation: pose.torso.rotation,
        scale: rest.torso.scale * pose.torso.scale,
    };
    let torso = pelvis.compute_affine() * chest.compute_affine();
    let shoulder = rest.right_upper_arm.translation;
    let a = -rest.right_forearm.translation.y;
    let b = -(HAND_ANCHOR_Y + PROP_IN_HAND_Y);
    let target = |axis: Vec3| {
        torso
            .inverse()
            .transform_point3(tip + axis * (LENGTH * stature))
            - shoulder
    };
    // Let the handle travel a little with the tip. On a tight turn tilt
    // it towards the shoulder if the arm would otherwise have to stretch.
    let mut shaft = ((Vec3::new(0.34, 0., -0.17) * stature - tip) * 0.68)
        .with_y(LENGTH * stature)
        .normalize();
    if target(shaft).length() > a + b - 0.004 {
        shaft = (torso.transform_point3(shoulder) - tip).normalize();
    }
    let grip = target(shaft);
    let distance = grip.length();
    let axis = grip / distance;
    let outward = Vec3::new(0.52, -0.18, 1.);
    let pole = (outward - axis * outward.dot(axis)).normalize_or(Vec3::X);
    let along = (a * a + distance * distance - b * b) / (2. * distance);
    let elbow = axis * along + pole * (a * a - along * along).max(0.).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, upper.inverse() * (grip - elbow).normalize());
    pose.right_upper_arm.rotation = rest.right_upper_arm.rotation.inverse() * upper;
    pose.right_forearm.rotation = rest.right_forearm.rotation.inverse() * fore;
    Transform::from_translation(tip)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, shaft))
        .with_scale(Vec3::splat(stature))
}
