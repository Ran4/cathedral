use super::*;

// Model forward is -Z. A positive waist pitch lays the shoulders back.
const PITCH: f32 = 0.305;

#[derive(Clone, Copy, Default)]
struct Leg {
    thigh: Quat,
    shin: Quat,
    boot: Quat,
}

pub(in crate::smart_actors::body) struct Frame {
    pub(super) wall: Wall,
    pub(super) start: Vec3,
    pub(super) progress: f32,
    pub body: Transform,
    pub eyes: Transform,
    pub passerby: Option<Vec3>,
    visible: bool,
    check_at: f64,
    pub(super) right: bool,
    duration: f32,
    /// How far they bow their heads, for what is behind them.
    bow: f32,
    /// How far out the head stands beyond where the neck brings it.
    out: f32,
    /// What meets the wall: height over the waist and depth, in the chest's own measure.
    pub(super) shoulder: Vec2,
    leaving: bool,
    fold: f32,
    weight: f32,
    brace: f32,
    legs: [Leg; 2],
}

impl Frame {
    pub(super) fn new(wall: Wall, start: Vec3, look: &AppearanceSnapshot, seed: u32) -> Self {
        Self {
            wall,
            start,
            progress: 0.,
            body: Transform::IDENTITY,
            eyes: Transform::IDENTITY,
            passerby: None,
            visible: false,
            check_at: 0.,
            right: hash01(seed, 51) < 0.5,
            duration: 1.12 + 0.23 * hash01(seed, 52),
            bow: bow(look),
            // An open veil falls behind the neck however the head is bowed, and covers the neck.
            out: match heads::Hat::of(look) {
                Some(heads::Hat::Veil) => 0.045,
                _ => 0.015,
            },
            shoulder: figures::shoulder(look, PITCH),
            leaving: false,
            fold: 0.,
            weight: 0.,
            brace: 0.,
            legs: default(),
        }
    }

    pub(super) fn local(&self, root: &Transform, at: Vec3) -> Vec3 {
        root.rotation.inverse() * (at - root.translation)
    }

    /// Watch an approaching passerby on this side of the wall. Occlusion
    /// needs a fresh test only a few times a second.
    pub(super) fn watch(
        &mut self,
        camera: Option<Vec3>,
        stature: f32,
        city: Option<&CollisionWorld>,
        now: f64,
    ) {
        self.passerby = None;
        let Some(eye) = camera else { return };
        let here = eye_position(self.eyes.translation, stature);
        let to = eye - here;
        let distance = to.length();
        if self.leaving
            || self.brace < 0.1
            || !(0.45..=20.).contains(&distance)
            || to.xz().dot(self.wall.out) < -0.10
        {
            self.check_at = 0.;
            return;
        }
        if now >= self.check_at {
            self.visible =
                city.is_none_or(|city| city.nearest_ray_hit(here, to, distance).is_none());
            self.check_at = now + 0.16;
        }
        if self.visible {
            self.passerby = Some(eye);
        }
    }

    pub(super) fn step(
        &mut self,
        root: &Transform,
        rest: &RestPose,
        dt: f32,
        stay: bool,
        walking: bool,
    ) {
        self.leaving = !stay;
        let duration = if stay {
            self.duration
        } else if walking {
            0.48
        } else {
            0.74
        };
        self.progress = move_toward(self.progress, if stay { 1. } else { 0. }, dt / duration);
        // A sudden interruption can reverse a half-finished fold. Open
        // early on the way out without jumping to the other envelope.
        self.fold = if stay {
            (self.fold + dt / 0.54).min(smoothstep(0.20, 0.91, self.progress))
        } else {
            (self.fold - dt / 0.30).max(0.)
        };
        let turn = smoothstep(0., 0.50, self.progress);
        let t = ((self.progress - 0.10) / 0.9).clamp(0., 1.);
        let back = smoothstep(0., 1., t);
        self.brace = smoothstep(0.36, 1., t);
        self.weight = smoothstep(0., if walking { 0.90 } else { 0.22 }, self.progress);

        let Wall {
            point, out, ground, ..
        } = self.wall;
        let stature = rest.pelvis.scale.y;
        let hip = rest.pelvis.scale.z / stature;
        let chest = rest.torso.scale;
        let (sin, cos) = PITCH.sin_cos();
        // Scale occurs before the waist rotates and again at the hips.
        let depth =
            hip * (self.shoulder.x * chest.y * sin + self.shoulder.y * chest.z * cos);
        let at = root
            .translation
            .xz()
            .lerp(point + out * (depth * stature), back);
        let outward = Quat::from_rotation_y((-out.x).atan2(-out.y));
        self.body.rotation = root.rotation.slerp(outward, turn);

        // Three alternating contacts, in reverse on the push off. The
        // inside step goes halfway back, the other leg takes the weight,
        // then the inside foot comes up heel first. All in leg space.
        let first = smoothstep(0., 0.32, t);
        let plant = smoothstep(0.32, 0.66, t);
        let lift = smoothstep(0.66, 1., t);
        let from = (self.start.xz() - point).dot(out) / stature;
        let across = (point - self.start.xz()).dot(out.perp()) / (stature * hip);
        let planted = depth + 0.21;
        let centre = from.lerp(depth, back);
        let mut height = -GROUND_Y - 0.047 * self.brace;
        let ankles = [false, true].map(|right| {
            let up = right == self.right;
            let step = if up { first } else { plant };
            let pitch = if up { -FRAC_PI_2 * lift } else { 0. };
            let offset = if up {
                // In the raised boot local -Y points along +Z. The
                // horizontal hip scale multiplies the sole thickness.
                let middle = from.lerp(planted, 0.62 * first);
                middle.lerp(FOOT_HEIGHT * hip, lift)
            } else {
                from.lerp(planted, plant)
            };
            let y = FOOT_HEIGHT + 0.065 * (PI * step).sin() + if up { 0.355 * lift } else { 0. };
            let lateral = if up {
                0.62 * first + 0.38 * lift
            } else {
                plant
            };
            let x = across * (lateral - back);
            let z = (centre - offset) / hip;
            // Lower the hips, never lengthen either bone to reach a
            // planted shoe. Both builds and both sides use the same IK.
            let down = ((THIGH_LENGTH + SHIN_LENGTH).powi(2) - x * x - z * z)
                .max(0.)
                .sqrt();
            height = height.min(y + down - HIP_Y);
            (vec3(x, y - HIP_Y, z), pitch)
        });
        self.legs = std::array::from_fn(|i| {
            let (ankle, pitch) = ankles[i];
            let side = if i == 0 { -1. } else { 1. };
            bend(ankle - Vec3::Y * height, pitch, side)
        });
        let floor = (root.translation.y + GROUND_Y).lerp(ground, back);
        self.body.translation = vec3(at.x, floor - GROUND_Y + (height + GROUND_Y) * stature, at.y);

        let head = neck_gives(rest, self.bowed()) + self.stands_out();
        let neck = rest.head.translation + head;
        let shift = rest.pelvis.scale
            * (Quat::from_rotation_x(PITCH * self.brace) * (neck * chest)
                - rest.head.translation * chest);
        self.eyes = self.body;
        self.eyes.translation += self.body.rotation * shift;
    }

    pub fn fold(&self) -> f32 {
        self.fold
    }

    pub fn pose(
        &self,
        pose: &mut PoseDeltas,
        rest: &RestPose,
        root: &Transform,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        feet: [Quat; 2],
    ) {
        let local = self.local(root, self.body.translation);
        pose.pelvis = JointDelta {
            translation: local / rest.pelvis.scale.y + pose.pelvis.translation * (1. - self.weight),
            rotation: root.rotation.inverse()
                * self.body.rotation
                * pose.pelvis.rotation.slerp(Quat::IDENTITY, self.weight),
            ..default()
        };
        // Breathe across the chest, with the back held at the support
        // plane. Let normal carriage take over as the shoulders come off.
        let mut torso = JointDelta::from_rotation(Quat::from_rotation_x(PITCH));
        torso.scale.x = pose.torso.scale.x;
        pose.torso.blend_over(torso, self.brace);

        for (i, thigh, shin, home) in [
            (
                0,
                &mut pose.left_thigh,
                &mut pose.left_shin,
                rest.left_thigh,
            ),
            (
                1,
                &mut pose.right_thigh,
                &mut pose.right_shin,
                rest.right_thigh,
            ),
        ] {
            let leg = self.legs[i];
            thigh.blend_over(
                JointDelta::from_rotation(home.rotation.inverse() * leg.thigh),
                self.weight,
            );
            shin.blend_over(JointDelta::from_rotation(leg.shin), self.weight);
            if let Ok(mut foot) = parts.get_mut(rig.feet[i]) {
                foot.rotation = feet[i].slerp(leg.boot, self.weight);
            }
        }
        // Tip the hem around the waist so the raised knee has cloth
        // over it and the back of the tunic clears the stone.
        let fold = Quat::from_rotation_x(0.28 * self.brace);
        let waist = Vec3::Y * PELVIS_WAIST_Y;
        if let Ok(mut skirt) = parts.get_mut(rig.skirt) {
            skirt.set_if_neq(Transform::from_translation(waist - fold * waist).with_rotation(fold));
        }
    }

    /// The waist pitch is made up for, and the head is bowed beyond that.
    fn bowed(&self) -> Quat {
        Quat::from_rotation_x(-(PITCH + self.bow) * self.brace)
    }

    fn stands_out(&self) -> Vec3 {
        Vec3::NEG_Z * (self.out * self.brace)
    }

    /// A brim can't tilt back through the masonry once they lean on it.
    pub fn highest_look(&self) -> f32 {
        GAZE_PITCH_CLAMP_RAD.lerp(0.06, self.brace)
    }

    /// Bends the neck of somebody whose shoulders are on the wall, after head tracking.
    pub fn collar(&self, pose: &mut PoseDeltas, rest: &RestPose) {
        pose.head.rotation = self.bowed() * pose.head.rotation;
        pose.bend_neck(rest);
        pose.head.translation += self.stands_out();
        pose.neck.translation += self.stands_out();
    }
}

/// Nobody stands with the back of the head in the wall: the shoulders are on it and the head is
/// bowed, further under a wide brim, which comes up behind then. A woman's back is thinner than a
/// man's, her knot of hair needs room as well, and a child's head is large for its body.
fn bow(look: &AppearanceSnapshot) -> f32 {
    use heads::Hat::*;
    let woman = look.build == Build::Female;
    let worn = match heads::Hat::of(look) {
        Some(Straw) => 0.33,
        Some(Brim) => 0.30,
        Some(Kettle) => 0.26,
        Some(Veil) => 0.23,
        Some(Knotted) => 0.18,
        Some(Hood | Rolled) => 0.15,
        Some(Coif) => 0.10,
        // One end of it lies on the shoulders, between them and the wall.
        Some(Wrapped) => 0.03,
        None if woman => 0.21,
        None => 0.10,
    };
    let small = look.stature() < 1.0;
    worn + if woman { 0.07 } else { 0.0 } + if small { 0.10 } else { 0.0 }
}

fn bend(to: Vec3, pitch: f32, side: f32) -> Leg {
    let axis = to.normalize();
    let pole = vec3(0.15 * side, 0., -1.);
    let forward = (pole - axis * pole.dot(axis)).normalize_or_zero();
    let along =
        (THIGH_LENGTH.powi(2) - SHIN_LENGTH.powi(2) + to.length_squared()) / (2. * to.length());
    let knee = axis * along + forward * (THIGH_LENGTH.powi(2) - along * along).max(0.).sqrt();
    let thigh = Quat::from_rotation_arc(Vec3::NEG_Y, knee.normalize());
    let calf = Quat::from_rotation_arc(Vec3::NEG_Y, (to - knee).normalize());
    Leg {
        thigh,
        shin: thigh.inverse() * calf,
        boot: calf.inverse() * Quat::from_rotation_x(pitch),
    }
}

pub(in crate::smart_actors::body) fn restore(
    rig: &BodyRig,
    parts: &mut Query<&mut Transform, Without<ActorView>>,
) {
    for foot in rig.feet {
        if let Ok(mut t) = parts.get_mut(foot) {
            t.rotation = Quat::IDENTITY;
        }
    }
    if let Ok(mut t) = parts.get_mut(rig.skirt) {
        t.set_if_neq(Transform::IDENTITY);
    }
}
