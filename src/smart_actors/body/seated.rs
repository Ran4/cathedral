//! Eight seated trades on the ordinary body rig. The round owns the ground
//! position and the bearing. Only the pelvis moves relative to that root.
use super::*;
use crate::smart_actors::{
    SmartActorSet,
    actors::{NAME_ANCHOR_Y, NameAnchor, SPEECH_ANCHOR_Y, SpeechAnchor},
    hands::{self, HeldProp, ItemPropAssets},
    local_engine::LocalEngine,
    saving::WorldLoaded,
    targeting::ActorTarget,
};
use cathedral_sim::round::seated::Work;

mod models;
#[cfg(test)]
mod tests;

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.add_systems(Startup, models::setup).add_systems(
        PostUpdate,
        (follow_round, prepare)
            .chain_ignore_deferred()
            .after_ignore_deferred(hands::hold_the_seized)
            .in_set(SmartActorSet::ReconcileMirror),
    );
    #[cfg(debug_assertions)]
    if std::env::var_os("CATHEDRAL_DRIVE").is_some()
        && [
            "CATHEDRAL_DRIVE_SEATED",
            "CATHEDRAL_HEADLESS",
            "CATHEDRAL_FAKE_BACKEND",
        ]
        .iter()
        .all(|key| std::env::var(key).as_deref() == Ok("1"))
    {
        app.add_systems(
            PostUpdate,
            capture
                .after(TransformSystems::Propagate)
                .before_ignore_deferred(SmartActorSet::DrainBridge),
        );
    }
}

// Sample the body the camera actually sees, before the next simulation poll.
#[cfg(debug_assertions)]
fn capture(
    shots: Query<(), Added<bevy::render::view::screenshot::Screenshot>>,
    time: Res<Time<Virtual>>,
    actors: Query<(&Seat, &BodyRig, &BodyPoseState)>,
    parts: Query<(&GlobalTransform, &InheritedVisibility)>,
    camera: Single<(&Camera, &GlobalTransform), With<PlayerCamera>>,
) {
    if shots.is_empty() {
        return;
    }
    for (seat, rig, state) in &actors {
        if state.tier != PoseTier::A {
            continue;
        }
        let Ok((head, _)) = parts.get(rig.head) else {
            continue;
        };
        let Ok(pixel) = camera.0.world_to_viewport(camera.1, head.translation()) else {
            continue;
        };
        let visible = |e| parts.get(e).is_ok_and(|(_, shown)| shown.get());
        let stool = seat.kit.as_ref().is_some_and(|k| visible(k.stool));
        let work = seat
            .kit
            .as_ref()
            .is_some_and(|k| visible(k.lap) && visible(k.tool));
        debug!(target: "seated_work", seconds = time.elapsed_secs_f64(), actor = seat.job.who(),
            x = pixel.x, y = pixel.y, down = seat.weight(), stool, work, paper = seat.paper,
            idle = state.idle_arms.active(), walk = state.walk_blend, "Working pose");
    }
}

/// Both of these shallow floors are rendered over the flat walk plane.
/// Lift the entire rig, stool included, without moving a simulation post.
pub(in crate::smart_actors) fn floor_lift(id: &ActorId, at: Vec3) -> f32 {
    match id.0.as_str() {
        "em3rl" | "a3crk" => spare_shadow::runner_top(at),
        // coswald_tracing is 32 × 21 m, centred at y = 0.055, 0.1 m thick.
        "b5ewk" if (at.x - 225.6).abs() <= 16. && (at.z - 117.6).abs() <= 10.5 => 0.105,
        _ => 0.,
    }
}

const HEIGHT: f32 = 0.45;
// A clothed hip has depth. Allow 15 mm compression at the seat.
const DROP: f32 = -GROUND_Y - HEIGHT + PELVIS_CROTCH_Y + 0.015;
const SET_BACK: f32 = 0.18;
const BOARD: Vec3 = Vec3::new(0.0, 0.065, -0.345);
const PROP: f32 = 0.12;

#[derive(Component)]
pub(crate) struct Seat {
    job: Work,
    feet: [Entity; 2],
    skirt: Entity,
    standing: Handle<Mesh>,
    cut: usize,
    kit: Option<Kit>,
    at: Option<Vec3>,
    // The stool stays on the stones when a walker starts to get up.
    planted: Transform,
    progress: f32,
    changed: bool,
    paper: bool,
    stroke: Stroke,
}

struct Kit {
    stool: Entity,
    lap: Entity,
    tool: Entity,
}

impl Seat {
    pub(super) fn new(
        job: Work,
        feet: [Entity; 2],
        skirt: Entity,
        standing: Handle<Mesh>,
        outfit: OutfitClass,
    ) -> Self {
        Self {
            job,
            feet,
            skirt,
            standing,
            cut: garment_index(outfit),
            kit: None,
            at: None,
            planted: Transform::IDENTITY,
            progress: 0.,
            changed: false,
            paper: false,
            stroke: Stroke::default(),
        }
    }

    pub(super) fn active(&self) -> bool {
        self.progress > 0.0
    }
    pub(super) fn changing(&self) -> bool {
        self.changed
    }
    pub(super) fn writing(&self) -> bool {
        self.paper && self.active()
    }

    fn weight(&self) -> f32 {
        smoothstep(0., 1., self.progress)
    }

    pub(super) fn offset(&self) -> Vec3 {
        Vec3::new(0., -DROP, SET_BACK) * self.weight()
    }
}

fn follow_round(engine: NonSend<LocalEngine>, mut seats: Query<&mut Seat>) {
    for mut seat in &mut seats {
        seat.at = engine
            .round()
            .zip(engine.world())
            .and_then(|(round, world)| round.seated_work(world, seat.job))
            .map(|at| at.as_vec3());
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(
    mut commands: Commands,
    time: Res<Time>,
    mut loads: MessageReader<WorldLoaded>,
    models: Res<models::Furniture>,
    items: Res<ItemPropAssets>,
    props: Query<&HeldProp>,
    mut people: Query<
        (
            Entity,
            &Transform,
            &BodyRig,
            &BodyPoseState,
            &Children,
            &mut ActorTarget,
            &mut Seat,
        ),
        With<ActorView>,
    >,
    names: Query<(), With<NameAnchor>>,
    speech: Query<(), With<SpeechAnchor>>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
    mut visible: Query<&mut Visibility>,
    mut clothes: Query<&mut Mesh3d>,
) {
    let now = time.elapsed_secs_f64();
    let snap = loads.read().count() > 0;
    let paper = props.iter().any(|prop| {
        prop.actor.0 == Work::Letter.who()
            && prop.side == BodySide::Left
            && prop.visual_key == "letter"
    });
    for (root, transform, rig, state, children, mut target, mut seat) in &mut people {
        let seat = &mut *seat;
        let old = seat.progress;
        let had_paper = seat.paper;
        seat.paper = seat.job == Work::Letter && paper;
        let here = seat
            .at
            .is_some_and(|at| at.xz().distance(transform.translation.xz()) <= 0.15);
        let free = !state.dance
            && state.dance_blend < 0.01
            && state.right_arm_target(now).is_none()
            && state.offer_blend < 0.01
            && (seat.paper || !state.carry_target && state.carry_blend < 0.01)
            && !state.needle.raised()
            && state
                .gesture
                .is_none_or(|g| matches!(g.kind, OneShotGesture::Nod | OneShotGesture::ShakeHead));
        let sit = here && free && (snap || state.walk_blend < 0.01 || state.tier == PoseTier::C);
        let dt = time.delta_secs().min(0.25);
        seat.progress = if snap {
            if sit { 1. } else { 0. }
        } else if sit {
            move_toward(old, 1., dt / 0.82)
        } else {
            // At walking speed reach the first full stride standing. At
            // the evening bell the worker can take a little more time.
            let distance = transform.translation.distance(seat.planted.translation);
            move_toward(old, 0., dt / 0.56).min((1. - distance / 0.56).max(0.))
        };
        seat.changed = snap || seat.progress != old || seat.paper != had_paper;
        if !seat.active() && old == 0. {
            continue;
        }
        if snap || old == 0. {
            seat.planted = *transform;
        }
        let w = seat.weight();
        if seat.changed {
            let drop = head_drop(state.rest.pelvis.scale.y) + DROP * w;
            let full = ActorTarget::default();
            target.center.y = full.center.y - drop * 0.5;
            target.half_extents.y = full.half_extents.y - drop * 0.5;
            for child in children.iter() {
                let y = if names.contains(child) {
                    NAME_ANCHOR_Y
                } else if speech.contains(child) {
                    SPEECH_ANCHOR_Y
                } else {
                    continue;
                };
                parts.get_mut(child).unwrap().translation = vec3(0., y - drop, SET_BACK * w);
            }
            let mut skirt = parts.get_mut(seat.skirt).unwrap();
            let fold = smoothstep(0., 0.7, w);
            skirt.scale.y = if w >= 0.7 {
                1.0
            } else {
                1.0 - fold * (1.0 - 0.10 / -GARMENT_CUTS[seat.cut].hem_y)
            };
            let mesh = if w >= 0.7 {
                &models.folded[seat.cut]
            } else {
                &seat.standing
            };
            let mut cloth = clothes.get_mut(seat.skirt).unwrap();
            if &cloth.0 != mesh {
                cloth.0.clone_from(mesh);
            }
            // Before L0 writes this frame's gait, release only the rotations
            // the seated pose owned. Never replace a shin, boot or prosthesis.
            if !seat.active() {
                for foot in seat.feet {
                    parts.get_mut(foot).unwrap().rotation = Quat::IDENTITY;
                }
            }
            if had_paper && !seat.writing() {
                parts.get_mut(rig.left_hand).unwrap().rotation = Quat::IDENTITY;
            }
        }

        let working = w > 0.83 && free;
        // Freeze tool and hands together when the far rig stops evaluating.
        if old == 0. || snap || state.tier != PoseTier::C {
            seat.stroke = stroke(seat.job, now as f32 + (state.seed % 37) as f32);
        }
        let stool = transform.compute_affine().inverse() * seat.planted.compute_affine();
        let stool = Transform::from_matrix(Mat4::from(stool))
            .mul_transform(Transform::from_xyz(0., GROUND_Y, SET_BACK));
        let lap = Transform::from_translation(BOARD);
        let tool = Transform::from_translation(BOARD + seat.stroke.tool);
        let show = |on| {
            if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        };
        if let Some(kit) = &seat.kit {
            for (part, at, on) in [
                (kit.stool, stool, seat.active()),
                (kit.lap, lap, working),
                (kit.tool, tool, working),
            ] {
                visible.get_mut(part).unwrap().set_if_neq(show(on));
                if on {
                    parts.get_mut(part).unwrap().set_if_neq(at);
                }
            }
        } else if seat.active() {
            let mut spawn = |name, parent, mesh: &Handle<Mesh>, at, on| {
                commands
                    .spawn((
                        Name::new(name),
                        ChildOf(parent),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(items.painted.clone()),
                        crowd_fade(),
                        at,
                        show(on),
                    ))
                    .id()
            };
            let job = &models.jobs[seat.job as usize];
            seat.kit = Some(Kit {
                stool: spawn("Worker's stool", root, &job.stool, stool, true),
                lap: spawn("Work across the knees", rig.pelvis, &job.lap, lap, working),
                tool: spawn("Working tool", rig.pelvis, &job.tool, tool, working),
            });
        }
    }
}

/// Contact points in the board's frame. The tool and its hand share a
/// stroke, including the moment the mallet reaches the head of the chisel.
#[derive(Default)]
struct Stroke {
    left: Vec3,
    right: Vec3,
    tool: Vec3,
    lean: f32,
}

fn stroke(job: Work, t: f32) -> Stroke {
    let pick = (t * 2.8).sin();
    let lift = ((t * 2.8).cos() + 1.) * 0.5;
    let (left, tool, grip) = match job {
        Work::Letter => {
            // Write a line, then lift the nib on the way back.
            let line = (t * 0.31).fract();
            let x = if line < 0.8 {
                line / 0.8
            } else {
                (1. - line) * 5.
            };
            let y = if line < 0.8 {
                0.
            } else {
                0.048 * ((line - 0.8) * 5. * PI).sin()
            };
            (
                vec3(-0.155, 0.062, 0.),
                vec3(
                    -0.004 + 0.165 * x,
                    y + 0.006,
                    -0.024 + 0.01 * (t * 21.).sin(),
                ),
                vec3(0.034, 0.071, 0.024),
            )
        }
        Work::Stone => {
            let blow = (0.5 + 0.5 * (t * 7.6).cos()).powi(2);
            (
                vec3(-0.036, 0.159, 0.),
                vec3(0., 0.260 + 0.108 * blow, 0.),
                vec3(0.14, 0., 0.036),
            )
        }
        Work::Rushlights => (
            vec3(-0.17, 0.069, 0.04),
            vec3(0.08 + 0.085 * pick, 0.031 + 0.078 * lift, 0.04),
            vec3(0.01, 0.03, 0.),
        ),
        Work::Oakum => (
            vec3(-0.124, 0.102, 0.01),
            vec3(0.10 + 0.055 * pick, 0.076 + 0.048 * lift, 0.015),
            vec3(0.035, 0.034, 0.),
        ),
        Work::Badges => (
            vec3(-0.229, 0.05, 0.065),
            vec3(0.068 + 0.082 * pick, 0.028 + 0.094 * lift, 0.024),
            vec3(0.01, 0.031, 0.),
        ),
        Work::Oven => (
            vec3(-0.18, 0.065, 0.04),
            vec3(0.115, 0.027 + 0.015 * lift, -0.02 + 0.084 * pick),
            vec3(0.04, 0.032, 0.014),
        ),
        Work::Needlework => (
            vec3(-0.12, 0.056, 0.015),
            vec3(0.025 + 0.094 * lift, 0.03 + 0.168 * lift, 0.012),
            vec3(0.03, 0.038, 0.),
        ),
        Work::Wax => (
            vec3(-0.19, 0.048, 0.02),
            vec3(0.07 + 0.117 * pick, 0.023 + 0.053 * lift, 0.046),
            vec3(0., 0.041, 0.),
        ),
    };
    let bend = match job {
        Work::Stone | Work::Letter | Work::Needlework => 0.20,
        Work::Rushlights | Work::Badges => 0.066,
        _ => 0.136,
    };
    Stroke {
        left,
        tool,
        right: tool + grip,
        lean: bend + 0.017 * (t * 2.2).sin(),
    }
}

impl Seat {
    pub(super) fn pose(
        &self,
        pose: &mut PoseDeltas,
        rest: &RestPose,
        rig: &BodyRig,
        parts: &mut Query<&mut Transform, Without<ActorView>>,
    ) {
        let w = self.weight();
        // Sweep the knees forward as the hips travel back. A little extra
        // bow over the feet brings the weight forwards when getting up.
        pose.pelvis = JointDelta {
            translation: self.offset(),
            ..default()
        };
        let bow = self.stroke.lean + 0.35 * (1. - w);
        pose.torso
            .blend_over(JointDelta::from_rotation(Quat::from_rotation_x(-bow)), w);
        let head = if matches!(self.job, Work::Badges | Work::Rushlights) {
            0.07
        } else {
            0.34
        };
        pose.head
            .blend_over(JointDelta::from_rotation(Quat::from_rotation_x(-head)), w);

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
            let [hip, knee, sole] = leg(self.job, i == 1, w);
            let take = smoothstep(0., 0.32, w);
            thigh.blend_over(
                JointDelta::from_rotation(home.rotation.inverse() * Quat::from_rotation_x(hip)),
                take,
            );
            shin.blend_over(
                JointDelta::from_rotation(Quat::from_rotation_x(-knee)),
                take,
            );
            parts.get_mut(self.feet[i]).unwrap().rotation = Quat::from_rotation_x(sole * take);
        }

        // Blend from the actual standing carry so the letter stays in the
        // hand right through a rise, including on the distant rig.
        if self.paper {
            apply_carry(pose, 1., CarryGrip::Palm);
        }
        let torso = rest.torso.rotation * pose.torso.rotation;
        let scale = rest.torso.scale * pose.torso.scale;
        for (side, hand, upper, fore, shoulder, elbow) in [
            (
                -1.,
                self.stroke.left,
                &mut pose.left_upper_arm,
                &mut pose.left_forearm,
                rest.left_upper_arm,
                rest.left_forearm,
            ),
            (
                1.,
                self.stroke.right,
                &mut pose.right_upper_arm,
                &mut pose.right_forearm,
                rest.right_upper_arm,
                rest.right_forearm,
            ),
        ] {
            let wrist = torso.inverse()
                * (BOARD + hand - rest.torso.translation - pose.torso.translation)
                / scale;
            let sheet = side < 0. && self.paper;
            let reach = if sheet {
                -HAND_ANCHOR_Y
            } else {
                -HAND_ANCHOR_Y - hands::PROP_IN_HAND_Y
            };
            let [arm, bend] = reach_for_work(side, wrist - shoulder.translation, reach);
            let lift = smoothstep(0., 0.82, w);
            upper.blend_over(
                JointDelta::from_rotation(shoulder.rotation.inverse() * arm),
                lift,
            );
            fore.blend_over(
                JointDelta::from_rotation(elbow.rotation.inverse() * bend),
                lift,
            );
            if sheet {
                // The live letter lies under his left hand. Keep the very
                // same prop and anchor for offering or handing it over.
                parts.get_mut(rig.left_hand).unwrap().rotation =
                    Quat::IDENTITY.slerp((torso * arm * bend).inverse(), lift);
            }
        }
    }
}

/// Solve the two rigid links to the ankle. Keep the foot level. Cobb's
/// prosthesis uses the same shin pivot, with its tip vertically below it.
fn leg(job: Work, right: bool, w: f32) -> [f32; 3] {
    let raised = if job == Work::Wax && right { PROP } else { 0. };
    let down = THIGH_LENGTH + SHIN_LENGTH - w * (DROP + raised);
    let forward = match (job, right) {
        (Work::Stone, true) => {
            ((THIGH_LENGTH + SHIN_LENGTH).powi(2) - down * down)
                .max(0.)
                .sqrt()
                * 0.997
        }
        (Work::Oven, false) => 0.59 * w,
        (Work::Badges, false) => 0.49 * w,
        (Work::Oakum, true) => (THIGH_LENGTH.powi(2) - (down - SHIN_LENGTH).powi(2))
            .max(0.)
            .sqrt(),
        (Work::Wax, true) => 0.53 * w,
        (_, true) => 0.43 * w,
        (_, false) => 0.375 * w,
    };
    let cosine = (down * down + forward * forward - THIGH_LENGTH.powi(2) - SHIN_LENGTH.powi(2))
        / (2. * THIGH_LENGTH * SHIN_LENGTH);
    let knee = cosine.clamp(-1., 1.).acos();
    let hip = forward.atan2(down)
        + (SHIN_LENGTH * knee.sin()).atan2(THIGH_LENGTH + SHIN_LENGTH * knee.cos());
    [hip, knee, knee - hip]
}

fn reach_for_work(side: f32, to: Vec3, reach: f32) -> [Quat; 2] {
    let axis = to.normalize();
    let pole = vec3(side * 0.64, -1., 0.2);
    let bend = (pole - axis * pole.dot(axis)).normalize();
    let along =
        (UPPER_ARM_LENGTH.powi(2) - reach * reach + to.length_squared()) / (2. * to.length());
    let elbow = axis * along + bend * (UPPER_ARM_LENGTH.powi(2) - along * along).max(0.).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, (to - elbow).normalize());
    [upper, upper.inverse() * fore]
}
