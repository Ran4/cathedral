//! Two free hands at conversational distance. Each stance is a pair:
//! an occupied hand releases its partner too. Only the skin meshes turn
//! at the wrist. The prop anchors stay fixed to the forearms.

use super::*;
use crate::smart_actors::SmartActorSet;
use std::sync::LazyLock;

#[cfg(test)]
pub(super) mod tests;

pub(super) const TOBIN: &str = "bt4hb";
const WEIGHER: &str = "fe2tn";
/// From an ordinary stance to folded hands.
const FOLD_SECONDS: f32 = 1.9;
/// How far into a stance the hands close on what they hold.
const CLOSE_AT: f32 = 0.7;
/// A hand at rest is modelled rolled in by this (`ROLL` in hand.py), and a closed one is not.
const ROLL_RAD: f32 = 0.419;
/// How far the head goes down in prayer.
const PRAYER_BOW_RAD: f32 = 0.24;
const SERGEANTS: [&str; 3] = ["p00a3", "p009x", "p009z"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stance {
    /// One hand round the other, low before the skirts.
    Low,
    /// The right thumb in the belt. The left arm hangs, for the purse is on that side.
    Hook,
    /// Both arms hang.
    Loose,
    /// The arms crossed, one hand in the crook of the elbow and one on the arm.
    Cross,
    /// One hand hangs before the skirts, and the other has it by the wrist.
    Wrist,
    Behind,
    Sleeves,
    /// Palm to palm before the breast. Nobody's habit: only for those at prayer.
    Prayer,
}

use Stance::*;

/// Who stands at prayer. Whoever knows it writes it down here, and their hands fold themselves
/// as soon as they are empty.
#[derive(Resource, Default, Debug)]
pub(in crate::smart_actors) struct AtPrayer(pub(in crate::smart_actors) HashSet<ActorId>);

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<AtPrayer>().add_systems(
        PostUpdate,
        hear_prayers
            .before_ignore_deferred(animate_body_pose)
            .in_set(SmartActorSet::Present),
    );
}

fn hear_prayers(
    at_prayer: Res<AtPrayer>,
    assets: Option<Res<BodyAssets>>,
    mut people: Query<(&ActorId, &BodyRig, &mut BodyPoseState)>,
    mut heads: Query<(&mut heads::HeadForm, &mut Mesh3d)>,
    mut hats: Query<&mut Visibility, With<heads::Hat>>,
) {
    if at_prayer.0.is_empty() && !at_prayer.is_changed() {
        return;
    }
    for (id, rig, mut state) in &mut people {
        let praying = at_prayer.0.contains(id);
        if state.idle_arms.praying == praying {
            continue;
        }
        state.idle_arms.praying = praying;
        // Men bare their heads in church, and women keep theirs covered.
        if state.idle_arms.build == Build::Male
            && let Some(hat) = rig.headgear
            && let (Ok(mut hat), Ok((mut form, mut mesh))) =
                (hats.get_mut(hat), heads.get_mut(rig.head))
            && let Some(assets) = &assets
        {
            *hat = if praying {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            form.covered = !praying;
            mesh.0 = assets.heads.mesh(*form);
        }
    }
}

/// The stances that go with a class of dress.
fn ways(class: OutfitClass) -> [Stance; 4] {
    match class {
        OutfitClass::Merchant => [Low, Wrist, Hook, Loose],
        OutfitClass::Watch => [Behind, Hook, Cross, Loose],
        OutfitClass::Poor => [Loose, Cross, Low, Wrist],
        OutfitClass::Notable => [Hook, Behind, Low, Wrist],
        OutfitClass::Cleric => [Low, Wrist, Behind, Loose],
        OutfitClass::Craftsman => [Hook, Cross, Loose, Low],
        OutfitClass::Laborer => [Loose, Cross, Hook, Wrist],
    }
}

/// One habitual stance, one alternative. Everybody has their own two, so that no two in a row
/// stand alike for long.
fn favourites(id: &str, class: OutfitClass, seed: u32) -> [Stance; 2] {
    if id == TOBIN {
        return [Sleeves; 2]; // Retuck the hands in the opposite order.
    }
    if id == WEIGHER {
        return [Hook; 2]; // Ewart Tarn keeps his thumb hooked.
    }
    if SERGEANTS.contains(&id) {
        return [Behind, Hook];
    }
    let ways = ways(class);
    let first = (hash01(seed, 43) * 4.0) as usize;
    let other = 1 + (hash01(seed, 46) * 3.0) as usize;
    [ways[first], ways[(first + other) % 4]]
}

#[derive(Debug)]
pub(super) struct Habit {
    pair: [Stance; 2],
    /// Which of them they have now: their own, or those of whoever waits.
    stands: [Stance; 2],
    /// Somebody at their post with nothing to do. The hands lie in one another.
    pub(super) waits: bool,
    /// The hands go to their work from where they are, and need not hurry out of the stance.
    pub(super) to_work: bool,
    /// Which hands are closed on the other one or on an arm.
    closed: [bool; 2],
    build: Build,
    stout: bool,
    period: f32,
    offset: f32,
    left_over: bool,
    // Wait for the first hand reconciliation. A newly made rig alone
    // says nothing about whether an item or a sale occupies either hand.
    pub(super) hands_free: bool,
    praying: bool,
    /// From the ordinary stance, over loose arms at a half, to folded hands.
    prayer: f32,
    blend: f32,
}

impl Habit {
    pub(super) fn new(id: &str, look: &AppearanceSnapshot, seed: u32) -> Self {
        let pair = favourites(id, look.outfit, seed);
        let phase = hash01(seed, 42);
        let offset = if id == WEIGHER || SERGEANTS.contains(&id) {
            0.05 + 0.3 * phase
        } else {
            2.0 * phase
        };
        Self {
            pair,
            stands: pair,
            waits: false,
            to_work: false,
            closed: [false; 2],
            build: look.build,
            stout: figures::is_stout(look),
            period: 53.0 + 14.0 * hash01(seed, 41),
            offset,
            left_over: hash01(seed, 44) < 0.5,
            hands_free: false,
            praying: false,
            prayer: 0.0,
            blend: 0.0,
        }
    }

    /// A man has his hat off in church (`hear_prayers`).
    pub(super) fn bareheaded(&self) -> bool {
        self.praying && self.build == Build::Male
    }

    fn sample(&self, now: f64) -> (Stance, bool, f32) {
        let cycles = now / f64::from(self.period) + f64::from(self.offset);
        let second = cycles as u64 % 2 == 1;
        // Release *outside* the hips before crossing from front to back.
        // Both sides of the wrap meet at the ordinary loose arm swing.
        let t = cycles.fract() as f32;
        let edge = t.min(1.0 - t) * self.period;
        (
            self.stands[usize::from(second)],
            self.left_over ^ second,
            (edge / 1.15).min(1.0),
        )
    }

    pub(super) fn active(&self) -> bool {
        self.blend > 0.0
    }

    pub(super) fn release(
        &mut self,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
    ) {
        self.closed = [false; 2];
        if self.active() {
            self.blend = 0.0;
            // Hands let go hang loose, and that is halfway between a stance and a prayer.
            self.prayer = self.prayer.min(0.5);
            for palm in [rig.left_palm, rig.right_palm] {
                if let Ok(mut hand) = parts.get_mut(palm) {
                    hand.rotation = Quat::IDENTITY;
                }
            }
        }
    }

    pub(super) fn apply(
        &mut self,
        pose: &mut PoseDeltas,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        now: f64,
        dt: f32,
        rest: f32,
    ) {
        if self.praying && !self.active() {
            // Loose hands are halfway to a prayer already. They need not go by way of a stance.
            self.prayer = self.prayer.max(0.5);
        }
        let loose = !self.active();
        let step = dt
            / if self.to_work {
                0.45
            } else {
                GESTURE_RAMP_IN_S
            };
        if rest > 0. && self.hands_free {
            // A scheduled scratch gives the clasp time to unfold first.
            self.blend = (self.blend + dt / 0.95).min(rest);
        } else if self.blend <= step {
            self.release(rig, parts);
            return;
        } else {
            self.blend -= step;
        }

        let toward = if self.praying { 1.0 } else { 0.0 };
        self.prayer = move_toward(self.prayer, toward, dt / FOLD_SECONDS);
        // From one stance to another by way of loose arms.
        if loose || self.blend.min(self.sample(now).2) < 0.05 {
            self.stands = if self.waits { [Low, Behind] } else { self.pair };
        }
        let (mut stance, left_over, amount) = self.sample(now);
        let mut reach = self.blend.min(amount).min(1.0 - 2.0 * self.prayer);
        if self.prayer >= 0.5 {
            stance = Prayer;
            reach = self.prayer_weight();
            Self::bow(pose, reach);
        }
        self.closed = stance
            .closes(left_over)
            .map(|closes| closes && reach > CLOSE_AT);
        let arms = stance.arms(self.build, self.stout, left_over);
        Self::pose_pair(pose, rig, parts, arms, self.closed, reach);
    }

    /// The hands close on one another as they come together, and open before they part.
    pub(super) fn close_hands(&self, rig: &BodyRig, palms: &mut needle::Palms) {
        let assets = &palms.assets;
        let open = [&assets.left_hand_mesh, &assets.right_hand_mesh];
        for (k, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
            let Ok(mut mesh) = palms.meshes.get_mut(palm) else {
                continue;
            };
            let closed = &assets.closed_hands[k];
            let (wanted, other) = if self.closed[k] {
                (closed, open[k])
            } else {
                (open[k], closed)
            };
            // What something else has given a shape keeps it, and so does the plain hand further off.
            if mesh.0 == *other {
                mesh.0.clone_from(wanted);
            }
        }
    }

    /// Beyond the close slots nobody holds a stance but that of prayer, for a whole church sees
    /// it. Says whether the hands moved.
    pub(super) fn pray_far(
        &mut self,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        dt: f32,
        still: bool,
    ) -> bool {
        let toward = if self.praying && self.hands_free && still {
            1.0
        } else {
            0.0
        };
        let before = (self.prayer, self.blend);
        self.prayer = move_toward(self.prayer, toward, dt / FOLD_SECONDS);
        if self.prayer <= 0.5 || !self.hands_free {
            self.release(rig, parts);
        } else {
            self.blend = 1.0;
        }
        let moved = (self.prayer, self.blend) != before;
        if moved && self.active() {
            let arms = Prayer.arms(self.build, self.stout, false);
            Self::turn_palms(rig, parts, arms, [false; 2], self.prayer_weight());
        }
        moved
    }

    /// Lay the folded arms and the bowed head over a pose, as far as they have come.
    pub(super) fn fold_far(&self, pose: &mut PoseDeltas) {
        let reach = self.prayer_weight();
        if reach > 0.0 {
            Self::bow(pose, reach);
            Self::lay_arms(pose, Prayer.arms(self.build, self.stout, false), reach);
        }
    }

    /// How far the hands are folded in prayer.
    pub(super) fn prayer_weight(&self) -> f32 {
        self.blend.min(2.0 * self.prayer - 1.0).max(0.0)
    }

    /// The head goes down with the hands coming up.
    fn bow(pose: &mut PoseDeltas, reach: f32) {
        let bowed = Quat::from_rotation_x(-PRAYER_BOW_RAD) * pose.head.rotation;
        pose.head.blend_over(
            JointDelta::from_rotation(bowed),
            smoothstep(0.3, 1.0, reach),
        );
    }

    /// Keep the same fold through the minute boundary while the shoulders
    /// are braced. The step onto and off the wall supplies its own envelope.
    pub(super) fn fold(
        &mut self,
        pose: &mut PoseDeltas,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        reach: f32,
    ) {
        self.blend = reach;
        self.closed = Cross
            .closes(self.left_over)
            .map(|closes| closes && reach > CLOSE_AT);
        Self::pose_pair(
            pose,
            rig,
            parts,
            Cross.arms(self.build, self.stout, self.left_over),
            self.closed,
            reach,
        );
    }

    fn pose_pair(
        pose: &mut PoseDeltas,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        arms: [Option<Arm>; 2],
        closed: [bool; 2],
        reach: f32,
    ) {
        Self::lay_arms(pose, arms, reach);
        Self::turn_palms(rig, parts, arms, closed, reach);
    }

    /// An arm that the stance does not take goes on hanging.
    fn lay_arms(pose: &mut PoseDeltas, [left, right]: [Option<Arm>; 2], reach: f32) {
        // Swing clear first. Coming back out, open the elbows before
        // the shoulders close, so the fingers don't cut through the coat.
        let lift = smoothstep(0.0, 0.78, reach);
        let fold = wrist_fold(reach);
        for (arm, upper, fore) in [
            (left, &mut pose.left_upper_arm, &mut pose.left_forearm),
            (right, &mut pose.right_upper_arm, &mut pose.right_forearm),
        ] {
            let Some(arm) = arm else {
                continue;
            };
            upper.blend_over(JointDelta::from_rotation(arm.upper), lift);
            fore.blend_over(JointDelta::from_rotation(arm.fore), fold);
        }
    }

    fn turn_palms(
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
        [left, right]: [Option<Arm>; 2],
        closed: [bool; 2],
        reach: f32,
    ) {
        let fold = wrist_fold(reach);
        // The roll of the hand that was open goes on the rest of the way.
        let roll = ROLL_RAD * (1.0 - smoothstep(CLOSE_AT, 1.0, reach));
        for (arm, palm, closed, side) in [
            (left, rig.left_palm, closed[0], -1.0),
            (right, rig.right_palm, closed[1], 1.0),
        ] {
            if let Ok(mut hand) = parts.get_mut(palm) {
                let angle = match arm {
                    None => Quat::IDENTITY,
                    Some(arm) if fold == 1.0 => arm.wrist,
                    Some(arm) if closed => {
                        Quat::IDENTITY.slerp(arm.wrist, fold) * Quat::from_rotation_y(side * roll)
                    }
                    Some(arm) => Quat::IDENTITY.slerp(arm.wrist, fold),
                };
                if hand.rotation != angle {
                    hand.rotation = angle;
                }
            }
        }
    }
}

/// How far the elbows and the wrists have come at a reach. The shoulders go before them.
fn wrist_fold(reach: f32) -> f32 {
    smoothstep(0.18, 1.0, reach)
}

#[derive(Clone, Copy)]
struct Arm {
    upper: Quat,
    fore: Quat,
    wrist: Quat,
}

/// The stances that have the hands before the skirts or beside them, laid over a pose. How the hands
/// are turned in them, and which are closed.
#[cfg(test)]
pub(super) fn by_the_skirts(
    look: &AppearanceSnapshot,
    pose: &PoseDeltas,
) -> [(PoseDeltas, [Quat; 2], [bool; 2]); 4] {
    [Low, Hook, Loose, Wrist].map(|stance| {
        let mut pose = *pose;
        let arms = stance.arms(look.build, figures::is_stout(look), false);
        Habit::lay_arms(&mut pose, arms, 1.0);
        let wrists = arms.map(|arm| arm.map_or(Quat::IDENTITY, |arm| arm.wrist));
        (pose, wrists, stance.closes(false))
    })
}

// The pose runs after transform propagation. Report the sample on screen
// at the drive's shutter, before the next one is written to the joints.
#[cfg(debug_assertions)]
pub(super) fn observe(id: &ActorId, root: &Transform, state: &BodyPoseState, now: f64) {
    let arms = &state.idle_arms;
    let (stance, left_over, edge) = arms.sample(state.last_eval);
    debug!(target: "idle_arms", seconds = now, actor = id.0.as_str(),
        x = root.translation.x, z = root.translation.z, pose = ?stance,
        reach = arms.blend.min(edge), left_over, carry = state.carry_blend,
        offer = state.offer_blend, walk = state.walk_blend, "Hands on screen");
}

impl Stance {
    /// Whether the left hand and the right one are closed on something.
    fn closes(self, left_over: bool) -> [bool; 2] {
        match self {
            Low | Cross => [true; 2],
            Wrist => [left_over, !left_over],
            _ => [false; 2],
        }
    }

    /// Torso-local metres, forward along −Z. Solve the eight pairs only
    /// once per build and girth. The belt rides the hips, the chest the shoulders.
    fn arms(self, build: Build, stout: bool, left_over: bool) -> [Option<Arm>; 2] {
        type MirroredPair = [[Option<Arm>; 2]; 2];
        static TABLE: LazyLock<[[[MirroredPair; 8]; 2]; 2]> = LazyLock::new(|| {
            [false, true].map(|stout| {
                [Build::Male, Build::Female].map(|build| {
                    let scales = build_scales(build);
                    let hip = scales.hip / scales.shoulder;
                    [Low, Hook, Loose, Cross, Wrist, Behind, Sleeves, Prayer].map(|pose| {
                        [false, true].map(|over| {
                            [
                                pose.arm(-1.0, over, hip, stout),
                                pose.arm(1.0, !over, hip, stout),
                            ]
                        })
                    })
                })
            })
        });
        TABLE[usize::from(stout)][usize::from(build == Build::Female)][self as usize]
            [usize::from(left_over)]
    }

    /// Nothing for an arm that hangs.
    fn arm(self, side: f32, over: bool, hip: f32, stout: bool) -> Option<Arm> {
        // Wrist, which way the elbow goes (out, up and back), angle of the fingers in from
        // vertical, roll of the palm. Stagger the clasps by one hand's thickness.
        let (mut wrist, elbow, inward, roll) = match (self, over) {
            (Low, false) => (
                vec3(0.056, -0.098, -0.208 * hip),
                vec3(1.0, 0.0, 0.25),
                0.60,
                PI - 0.10,
            ),
            (Low, true) => (
                vec3(0.074, -0.102, -0.254 * hip),
                vec3(1.0, 0.0, 0.25),
                1.28,
                PI + 0.05,
            ),
            (Hook, _) if side > 0.0 => (
                vec3(0.130 * hip, -0.006, -0.160 * hip),
                vec3(0.75, 0.0, 1.0),
                0.10,
                PI - 0.62,
            ),
            (Hook | Loose, _) => return None,
            (Cross, false) => (
                vec3(-0.062, 0.076, -0.190),
                vec3(0.25, -1.0, -0.45),
                1.74,
                PI,
            ),
            (Cross, true) => (
                vec3(-0.088, 0.166, -0.204),
                vec3(0.25, -1.0, -0.45),
                1.86,
                PI,
            ),
            (Wrist, false) => (
                vec3(0.044, -0.132, -0.212 * hip),
                vec3(1.0, 0.0, 0.12),
                0.45,
                PI - 0.45,
            ),
            (Wrist, true) => (
                vec3(0.080, -0.096, -0.246 * hip),
                vec3(1.0, 0.0, 0.25),
                1.30,
                PI - 0.05,
            ),
            (Behind, false) => (vec3(0.076, -0.075, 0.177), vec3(1.0, 0.0, 1.35), 1.13, 0.0),
            (Behind, true) => (vec3(0.076, -0.062, 0.223), vec3(1.0, 0.0, 1.35), 1.13, 0.0),
            // Cross the bare wrists, then follow the axis of the *other*
            // forearm back into its sleeve.
            (Sleeves, false) => (
                vec3(-0.024, 0.055, -0.214),
                vec3(1.0, 0.0, -0.18),
                2.08,
                PI - 0.80,
            ),
            (Sleeves, true) => (
                vec3(-0.024, 0.115, -0.208),
                vec3(1.0, 0.0, 0.06),
                1.62,
                0.80,
            ),
            // Folded hands draw the elbows down to the ribs. The palm of a hand
            // at rest already turns 24° in.
            (Prayer, _) => (
                vec3(0.034, 0.120, -0.200),
                vec3(1.0, -1.6, 0.10),
                3.10,
                FRAC_PI_2 + 0.42,
            ),
        };
        // A woman's skirts stand further out behind.
        if self == Behind && hip > 1.0 {
            wrist.z += 0.030;
        }
        if stout {
            // How far the belly of `clothes.py` stands out over a lean one, by height.
            let belly = 0.052 * (-((wrist.y + 0.010) / 0.080).powi(2)).exp() + 0.003;
            if self == Behind {
                wrist.z += 0.020;
            } else {
                wrist.z -= belly;
            }
            if self == Hook {
                wrist.x += 0.012;
            }
        }
        wrist.x *= side;
        let reach = wrist - vec3(side * SHOULDER_X, SHOULDER_Y, 0.0);
        let axis = reach.normalize();
        let pole = elbow * vec3(side, 1.0, 1.0);
        let out = (pole - axis * pole.dot(axis)).normalize();
        let a = UPPER_ARM_LENGTH;
        let b = FOREARM_LENGTH;
        let along = (a * a - b * b + reach.length_squared()) / (2.0 * reach.length());
        let elbow = axis * along + out * (a * a - along * along).sqrt();
        let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
        let fore = Quat::from_rotation_arc(Vec3::NEG_Y, (reach - elbow).normalize());
        // Round an arm.
        let wrap = match (self, over) {
            (Cross, false) => 0.62,
            (Cross, true) => 0.40,
            (Sleeves, _) => 0.08,
            _ => 0.0,
        };
        // The fingers of hands that hang follow the skirts out. Those of folded hands point up
        // and away.
        let away = match (self, over) {
            (Low, false) => 0.24,
            (Low, true) | (Wrist, true) => 0.10,
            (Wrist, false) => 0.30,
            (Hook, _) => 0.12,
            (Prayer, _) => -0.42,
            _ => 0.0,
        };
        let hand = Quat::from_rotation_y(side * wrap)
            * Quat::from_rotation_x(away)
            * Quat::from_rotation_z(-side * inward)
            * Quat::from_rotation_y(-side * roll);
        Some(Arm {
            upper: Quat::from_rotation_z(-side * ARM_HANG_TILT_RAD) * upper,
            fore: Quat::from_rotation_x(-ELBOW_BEND_RAD) * upper.inverse() * fore,
            wrist: fore.inverse() * hand,
        })
    }
}

const CUFF: f32 = -0.18;

/// A hollow, flared cuff with a turned hem. Both arms share the same
/// cloth and dye as the tunic, including on an appearance refresh.
pub(super) fn long_sleeve() -> Mesh {
    let rings = [
        Ring::new(-0.045, 0.049, 0.047),
        Ring::new(-0.110, 0.068, 0.065),
        Ring::new(CUFF, 0.082, 0.079),
        Ring::new(CUFF - 0.004, 0.089, 0.086),
        Ring::new(CUFF, 0.094, 0.091),
        Ring::new(CUFF + 0.024, 0.090, 0.087),
        Ring::new(CUFF + 0.029, 0.084, 0.081),
        Ring::new(-0.110, 0.074, 0.071),
        Ring::new(-0.060, 0.063, 0.060),
        Ring::new(0.0, 0.050, 0.048),
        Ring::new(0.032, 0.037, 0.035),
        Ring::new(0.047, 0.001, 0.001),
    ];
    let mut mesh = loft(&rings, LIMB_SECTORS, Caps::BOTH, CLOTH_TILE_M);
    let mut tints = vec![[1.0_f32; 4]; mesh.count_vertices()];
    tints[..(LIMB_SECTORS + 1) * 6].fill([0.44, 0.39, 0.35, 1.0]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, tints);
    figures::in_sleeve_cloth(&mut mesh);
    mesh
}
