//! Those who work in the open houses, with their hands at it (`features/folket_arbetar.md`). The
//! round says who is at what, and where that lies. Here is how it looks, for those who are near.
//!
//! The tools are no items. They lie at the work for as long as whoever uses them is there, and
//! nobody can take, sell or ask for one. `scripts/figures/hand.py` has the hand that is shut
//! round them.

use super::*;
use crate::smart_actors::{
    SmartActorSet, hands::ItemPropAssets, local_engine::LocalEngine, model::actor_id_from_sim,
};
use bevy::light::NotShadowCaster;
use cathedral_sim::round::at_work::{Bench, Craft, Place};
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// So long the hands take to get to the work, and to let it be. Whoever is spoken to looks up at
/// once.
const COME_S: f32 = 1.0;
const GO_S: f32 = 0.22;
/// The round is asked every so many frames.
const FRAMES: u32 = 6;
/// So far the wrist goes from the shoulder before the back bends after it. The arm is 56 cm.
const STRETCH_M: f32 = 0.535;
/// The middle of a shaft in a hand that is shut round it, from the wrist, with the thumb outwards.
pub(super) const SHAFT: Vec3 = Vec3::new(0.0, -0.074, -0.024);
/// What a flat hand rests on, how far its wrist is raised, and how a hand at rest is rolled in.
const FINGERTIPS: Vec3 = Vec3::new(0.0, -0.115, -0.020);
const RAISED_RAD: f32 = 0.384;
const ROLL_RAD: f32 = 0.419;

/// Who is at something. They have put away what they carry.
#[derive(Resource, Default, PartialEq)]
pub(in crate::smart_actors) struct AtWork(pub(in crate::smart_actors) HashSet<ActorId>);

/// Somebody at their place of work.
#[derive(Component)]
pub(crate) struct Worker {
    place: &'static Place,
    /// Whether they have turned to it and nothing keeps them from it.
    busy: bool,
    /// How far the hands have come, from 0 to 1.
    reach: f32,
    /// How much further down than others they lean, to have their hands there.
    further: f32,
    tool: Option<Entity>,
    /// Whether the hands are shut round it.
    shut: bool,
}

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<AtWork>();
    if at_rest() {
        return;
    }
    app.add_systems(
        PostUpdate,
        follow_round
            .before_ignore_deferred(crate::smart_actors::hands::reconcile_hand_props)
            .in_set(SmartActorSet::ReconcileMirror),
    );
}

/// For measuring: with `CATHEDRAL_NO_WORK_POSES=1` they stand at their work with the hands at the
/// belt, as before.
fn at_rest() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var_os("CATHEDRAL_NO_WORK_POSES").is_some();
        if asked {
            info!("[work] CATHEDRAL_NO_WORK_POSES: nobody has their hands at their work");
        }
        asked
    })
}

/// The tool of a craft, by its name among the models.
fn tool(craft: Craft) -> Option<&'static str> {
    match craft {
        Craft::Fire => Some("work_iron"),
        Craft::Glass => Some("work_cutter"),
        Craft::Shears => Some("work_shears"),
        _ => None,
    }
}

/// Whether there is a movement for it.
fn is_known(craft: Craft) -> bool {
    use Craft::*;
    matches!(craft, Fire | Glass | Shears | Cloth | Linen)
}

fn follow_round(
    mut commands: Commands,
    mut frame: Local<u32>,
    engine: NonSend<LocalEngine>,
    assets: Res<ItemPropAssets>,
    mut at_work: ResMut<AtWork>,
    mut workers: Query<(Entity, &ActorId, &mut Worker)>,
    standing: Query<(Entity, &ActorId, &Transform), (With<ActorView>, Without<Worker>)>,
) {
    *frame = frame.wrapping_add(1);
    if *frame % FRAMES != 1 {
        return;
    }
    let (mut here, mut busy) = (HashMap::new(), HashSet::new());
    if let Some((round, world)) = engine.round().zip(engine.world()) {
        let all = round.at_work(world).into_iter();
        here.extend(all.map(|(id, place)| (actor_id_from_sim(&id), place)));
        let these = round.busy(world).into_iter();
        busy.extend(these.map(|(id, _)| actor_id_from_sim(&id)));
    }
    let crafts = here.iter().filter(|(_, place)| is_known(place.craft));
    at_work.set_if_neq(AtWork(crafts.map(|(id, _)| id.clone()).collect()));

    for (root, id, mut worker) in &mut workers {
        let place = here.remove(id);
        let stays = place.is_some_and(|place| std::ptr::eq(place, worker.place));
        let at_it = stays && busy.contains(id);
        if worker.busy != at_it {
            worker.busy = at_it;
        }
        // The hands let go of it first.
        if !stays && !worker.active() {
            if let Some(tool) = worker.tool {
                commands.entity(tool).try_despawn();
            }
            commands.entity(root).try_remove::<Worker>();
        }
    }
    if here.is_empty() {
        return;
    }
    for (root, id, transform) in &standing {
        if let Some(place) = here.get(id) {
            let busy = busy.contains(id);
            begin(&mut commands, &assets, root, transform, place, busy);
        }
    }
}

/// Somebody has come to their place. What they need lies there.
fn begin(
    commands: &mut Commands,
    assets: &ItemPropAssets,
    root: Entity,
    transform: &Transform,
    place: &'static Place,
    busy: bool,
) {
    let tool = tool(place.craft).zip(place.bench).map(|(key, bench)| {
        let at = frame_of(place, transform) * laid(place.craft, Work::of(bench));
        let tool = (
            Name::new("Tool at the work"),
            Mesh3d(assets.model(key)),
            MeshMaterial3d(assets.painted.clone()),
            at,
            crowd_fade(),
            NotShadowCaster,
        );
        commands.spawn(tool).id()
    });
    commands.entity(root).try_insert(Worker {
        place,
        busy,
        reach: 0.0,
        further: 0.0,
        tool,
        shut: false,
    });
}

/// The place itself, as high as whoever stands there. Whoever turns to the player leaves the work
/// where it is.
fn frame_of(place: &Place, root: &Transform) -> Transform {
    let at = place.at.as_vec3();
    Transform::from_xyz(at.x, root.translation.y, at.z)
        .with_rotation(Quat::from_rotation_y(place.yaw() as f32))
}

// ------------------------------------------------------------------ the movements

/// Where the work lies from the hips of a grown person: ahead, and up.
#[derive(Clone, Copy)]
struct Work {
    ahead: f32,
    up: f32,
}

impl Work {
    fn of(bench: Bench) -> Self {
        Self {
            ahead: bench.ahead as f32,
            up: bench.high as f32 + GROUND_Y,
        }
    }

    /// The same between these bounds. A table goes on behind the middle of it, and so does a fire.
    fn within(self, near: f32, far: f32) -> Self {
        Self {
            ahead: self.ahead.clamp(near, far),
            ..self
        }
    }
}

/// What a hand has.
#[derive(Clone, Copy)]
enum Hold {
    /// The shaft of the tool, so far from its tip. The thumb is towards the tip, or away from it.
    Tool { along: f32, thumb: f32 },
    /// The fingertips on what lies here, and which way they point.
    Flat { at: Vec3, fingers: Vec3 },
}

/// One moment of a movement. Everything counts from the hips, to the right, up and back, and the
/// tool from its tip up along the shaft.
struct Moment {
    tool: Transform,
    hands: [Hold; 2],
    /// Where the elbows go, for the right arm. The left one is its mirror.
    elbows: [Vec3; 2],
    lean: f32,
    twist: f32,
    head: f32,
}

/// A tool with its tip here, that points this way.
fn pointing(tip: Vec3, way: Vec3) -> Transform {
    Transform::from_translation(tip)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, -way.normalize()))
}

/// How the tool lies when nobody has a hand on it: in the coals with its end on the edge of the
/// hearth, or on the table to the right.
fn laid(craft: Craft, work: Work) -> Transform {
    match craft {
        Craft::Fire => {
            let Work { ahead, up } = work.within(0.88, 0.92);
            pointing(
                vec3(-0.10, up + 0.03, -ahead - 0.12),
                vec3(-0.55, 0.0, -0.83),
            )
        }
        _ => {
            let Work { ahead, up } = work.within(0.47, 0.50);
            pointing(
                vec3(0.10, up + 0.014, -ahead - 0.05),
                vec3(-0.97, 0.0, -0.24),
            )
        }
    }
}

/// Nobody keeps time with their neighbour.
fn clock(now: f64, seed: u32) -> f32 {
    ((now + 1.7 * f64::from(seed % 977)) % 3_600.0) as f32
}

fn moment(craft: Craft, work: Work, t: f32) -> Moment {
    match craft {
        Craft::Fire => fire(work.within(0.88, 0.92), t),
        Craft::Glass => glass(work.within(0.0, 0.50), t),
        Craft::Shears => shears(work.within(0.47, 0.50), t),
        craft => cloth(work.within(0.0, 0.52), t, craft == Craft::Linen),
    }
}

/// The iron lies in the coals and is turned a little, comes out to be looked at and goes in again.
fn fire(Work { ahead, up }: Work, t: f32) -> Moment {
    let u = (t / 13.0).fract();
    let out = smoothstep(0.62, 0.72, u) * (1.0 - smoothstep(0.90, 1.0, u));
    let stirs = 0.015 * (t * 1.3).sin() * (1.0 - out);
    let tip = vec3(
        -0.02,
        up + 0.10 + stirs + 0.10 * out,
        -ahead + 0.04 + 0.23 * out,
    );
    let end = vec3(0.25, up + 0.03 - 0.02 * out, -ahead + 0.81 + 0.10 * out);
    let mut tool = pointing(tip, tip - end);
    tool.rotation *= Quat::from_rotation_y(0.9 * (t * 0.5).sin());
    Moment {
        tool,
        // The one before over it, and the one behind under it.
        hands: [0.46, 0.80].map(|along| Hold::Tool { along, thumb: -1.0 }),
        elbows: [vec3(0.7, -1.0, 0.1), vec3(0.9, -0.7, 0.7)],
        // Further down to a low hearth.
        lean: 0.20 + 1.6 * (-0.07 - up).max(0.0) - 0.05 * out,
        twist: -0.42,
        head: 0.20 + 0.10 * (1.0 - out),
    }
}

/// The left hand holds the pane, and the right one draws the iron over it, four times. Then they
/// look at it.
fn glass(Work { ahead, up }: Work, t: f32) -> Moment {
    let v = t % 13.0;
    let u = if v < 10.4 { (v / 2.6).fract() } else { 0.0 };
    let drawn = smoothstep(0.0, 0.62, u) - smoothstep(0.70, 1.0, u);
    let lift = 0.035 * (PI * ((u - 0.62) / 0.38).clamp(0.0, 1.0)).sin();
    let tip = vec3(
        0.02 + 0.01 * drawn,
        up + 0.006 + lift,
        -ahead - 0.06 + 0.14 * drawn,
    );
    Moment {
        tool: pointing(tip, vec3(-0.72, -0.68, 0.05)),
        hands: [
            Hold::Flat {
                at: vec3(-0.13, up + 0.008, -ahead + 0.04),
                fingers: vec3(0.45, 0.0, -0.9),
            },
            Hold::Tool {
                along: 0.17,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.9, -0.8, 0.3), vec3(1.0, -0.7, 0.3)],
        lean: 0.33,
        twist: 0.0,
        head: 0.34,
    }
}

/// The left hand holds the cloth, and the right one cuts its way along.
fn shears(Work { ahead, up }: Work, t: f32) -> Moment {
    let u = (t / 6.5).fract();
    let on = smoothstep(0.0, 0.8, u) - smoothstep(0.86, 1.0, u);
    // Every snip is a small push.
    let snip = 0.006 * (t * 5.0).sin();
    let tip = vec3(
        0.03 - 0.11 * on + snip,
        up + 0.03,
        -ahead - 0.03 - 0.03 * on,
    );
    Moment {
        tool: pointing(tip, vec3(-0.95, -0.20, -0.05)),
        hands: [
            Hold::Flat {
                at: vec3(-0.21 - 0.05 * on, up + 0.008, -ahead),
                fingers: vec3(0.45, 0.0, -0.9),
            },
            Hold::Tool {
                along: 0.19,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.9, -0.8, 0.3), vec3(1.0, -0.45, 0.5)],
        lean: 0.34,
        twist: -0.10,
        head: 0.34,
    }
}

/// Both hands go over the cloth from the middle outwards. Whoever has a weak left arm lets that
/// one lie.
fn cloth(Work { ahead, up }: Work, t: f32, right_alone: bool) -> Moment {
    let out = |late: f32| 0.5 - 0.5 * (t * 1.1 + late).cos();
    let (right, left) = (out(0.5), if right_alone { 0.0 } else { out(0.0) });
    let sway = if right_alone { 0.0 } else { 1.0 };
    let hand = |side: f32, out: f32, back: f32| Hold::Flat {
        at: vec3(
            side * (0.07 + 0.17 * out),
            up + 0.008,
            -ahead + 0.02 + 0.05 * back,
        ),
        fingers: vec3(-0.25 * side, 0.0, -1.0),
    };
    Moment {
        tool: Transform::IDENTITY,
        hands: [hand(-1.0, left, right * sway), hand(1.0, right, left)],
        elbows: [vec3(0.9, -0.8, 0.3); 2],
        // Upright where it hangs on a line.
        lean: (0.33 - 1.3 * (up - 0.05).max(0.0)).max(0.05),
        twist: 0.04 * (t * 0.55).sin() * sway,
        head: 0.30,
    }
}

// ------------------------------------------------------------------ the arms

/// The upper arm and the hand as the chest has them, and the forearm as the upper arm has it.
struct Arm {
    upper: Quat,
    fore: Quat,
    hand: Quat,
    /// From the shoulder to the wrist.
    stretch: f32,
}

/// The left side is -1 and the right one 1. `wrist` counts from the shoulder.
fn arm_to(side: f32, wrist: Vec3, elbow: Vec3) -> [Quat; 2] {
    let pole = elbow * vec3(side, 1.0, 1.0);
    seated::reach_for_work(pole, wrist, FOREARM_LENGTH)
}

/// Shut round a shaft that runs through `at`, towards the thumb. The hand turns round it until the
/// wrist is as straight as it can be. That depends on the arm and the arm on the wrist, so it takes
/// a few rounds.
fn grasp(side: f32, at: Vec3, shaft: Vec3, elbow: Vec3) -> Arm {
    let thumb = shaft * side;
    let along = |fore: Vec3| {
        let back = -(fore - shaft * fore.dot(shaft)).normalize();
        let hand = Quat::from_mat3(&Mat3::from_cols(thumb, back, thumb.cross(back)));
        let wrist = at - hand * SHAFT;
        let [upper, fore] = arm_to(side, wrist, elbow);
        Arm {
            upper,
            fore,
            hand,
            stretch: wrist.length(),
        }
    };
    let mut arm = along(at.normalize());
    for _ in 0..3 {
        arm = along(arm.upper * arm.fore * Vec3::NEG_Y);
    }
    arm
}

/// The fingertips on `at`, with the back of the hand up.
fn rest_on(side: f32, at: Vec3, up: Vec3, fingers: Vec3, elbow: Vec3) -> Arm {
    let flat = (fingers - up * fingers.dot(up)).normalize();
    let (sin, cos) = RAISED_RAD.sin_cos();
    let (fingers, up) = (flat * cos - up * sin, up * cos + flat * sin);
    let across = (-fingers).cross(up);
    let hand = Quat::from_mat3(&Mat3::from_cols(across, -fingers, up));
    let wrist = at - hand * FINGERTIPS;
    let [upper, fore] = arm_to(side, wrist, elbow);
    Arm {
        upper,
        fore,
        hand: hand * Quat::from_rotation_y(side * ROLL_RAD),
        stretch: wrist.length(),
    }
}

type Parts<'w, 's, 'a> = Query<'w, 's, &'a mut Transform, Without<ActorView>>;

fn turn(palm: Entity, rotation: Quat, parts: &mut Parts) {
    if let Ok(mut hand) = parts.get_mut(palm)
        && hand.rotation != rotation
    {
        hand.rotation = rotation;
    }
}

/// Gives each hand its shape: shut round a shaft, or at rest.
fn shut(which: [bool; 2], rig: &BodyRig, palms: &mut needle::Palms) {
    let assets = &palms.assets;
    let at_rest = [&assets.left_hand_mesh, &assets.right_hand_mesh];
    for (k, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
        let shape = if which[k] {
            &assets.shut_hands[k]
        } else {
            at_rest[k]
        };
        if let Ok(mut mesh) = palms.meshes.get_mut(palm)
            && mesh.0 != *shape
        {
            mesh.0.clone_from(shape);
        }
    }
}

impl Worker {
    pub(super) fn active(&self) -> bool {
        self.reach > 0.0
    }

    /// Whether they have come for this and will have their hands at it as soon as they can.
    pub(super) fn wants(&self) -> bool {
        self.busy && is_known(self.place.craft)
    }

    /// Whether they only stand here: they wait, read, or receive people.
    pub(super) fn waits(&self) -> bool {
        self.place.craft == Craft::Idle
    }

    /// Nobody sees what the hands do from here on.
    pub(super) fn leave(
        &mut self,
        root: &Transform,
        rig: &BodyRig,
        palms: &mut needle::Palms,
        parts: &mut Parts,
    ) {
        if self.active() {
            self.reach = 0.0;
            self.let_go(root, rig, palms, parts);
        }
    }

    fn let_go(
        &mut self,
        root: &Transform,
        rig: &BodyRig,
        palms: &mut needle::Palms,
        parts: &mut Parts,
    ) {
        for palm in [rig.left_palm, rig.right_palm] {
            turn(palm, Quat::IDENTITY, parts);
        }
        if std::mem::take(&mut self.shut) {
            shut([false; 2], rig, palms);
        }
        if let Some(bench) = self.place.bench {
            self.lay(laid(self.place.craft, Work::of(bench)), root, parts);
        }
    }

    /// The tool, seen from the place of work.
    fn lay(&self, at: Transform, root: &Transform, parts: &mut Parts) {
        if let Some(tool) = self.tool
            && let Ok(mut tool) = parts.get_mut(tool)
        {
            tool.set_if_neq(frame_of(self.place, root) * at);
        }
    }

    /// Lays the work over a pose. `free` is whether nothing else has the hands.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pose(
        &mut self,
        pose: &mut PoseDeltas,
        rest: &RestPose,
        root: &Transform,
        rig: &BodyRig,
        palms: &mut needle::Palms,
        parts: &mut Parts,
        free: bool,
        now: f64,
        dt: f32,
        seed: u32,
    ) {
        let Some(bench) = self.place.bench else {
            return;
        };
        let was = self.reach;
        self.reach = if free && self.wants() {
            (was + dt / COME_S).min(1.0)
        } else {
            (was - dt / GO_S).max(0.0)
        };
        if !self.active() {
            if was > 0.0 {
                self.let_go(root, rig, palms, parts);
            }
            return;
        }
        let w = smoothstep(0.0, 1.0, self.reach);
        let t = clock(now, seed);
        let work = moment(self.place.craft, Work::of(bench), t);
        // They have a hand on it before it moves.
        let held = smoothstep(0.55, 1.0, self.reach);
        let from = laid(self.place.craft, Work::of(bench));
        let tool = Transform {
            translation: from.translation.lerp(work.tool.translation, held),
            rotation: from.rotation.slerp(work.tool.rotation, held),
            ..from
        };
        self.lay(tool, root, parts);

        let breath = 0.010 * (t * 1.5).sin();
        let lean = work.lean + self.further + breath;
        let bow = Quat::from_rotation_y(work.twist) * Quat::from_rotation_x(-lean);
        pose.torso.blend_over(JointDelta::from_rotation(bow), w);
        let head = Quat::from_rotation_x(-work.head) * Quat::from_rotation_y(-0.8 * work.twist);
        pose.head.blend_over(JointDelta::from_rotation(head), w);

        // From the place of work to the chest, whoever's it is and however they stand.
        let mut hips = pose.pelvis;
        hips.translation *= rest.pelvis.scale.y;
        let hips = hips.over(&rest.pelvis).compute_affine();
        let chest = root.compute_affine() * hips * pose.torso.over(&rest.torso).compute_affine();
        let to_chest = chest.inverse() * frame_of(self.place, root).compute_affine();
        let way = |way: Vec3| to_chest.transform_vector3(way).normalize();

        let mut stretch = 0.0_f32;
        let mut round_it = [false; 2];
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let (upper, fore, shoulder, elbow, palm) = if k == 0 {
                (
                    &mut pose.left_upper_arm,
                    &mut pose.left_forearm,
                    rest.left_upper_arm,
                    rest.left_forearm,
                    rig.left_palm,
                )
            } else {
                (
                    &mut pose.right_upper_arm,
                    &mut pose.right_forearm,
                    rest.right_upper_arm,
                    rest.right_forearm,
                    rig.right_palm,
                )
            };
            let from_shoulder = |at: Vec3| to_chest.transform_point3(at) - shoulder.translation;
            let arm = match work.hands[k] {
                Hold::Tool { along, thumb } => {
                    round_it[k] = self.reach > 0.7;
                    let at = from_shoulder(tool.transform_point(Vec3::Y * along));
                    let tip = way(tool.rotation * Vec3::NEG_Y);
                    grasp(side, at, tip * thumb, work.elbows[k])
                }
                Hold::Flat { at, fingers } => {
                    let at = from_shoulder(at);
                    rest_on(side, at, way(Vec3::Y), way(fingers), work.elbows[k])
                }
            };
            stretch = stretch.max(arm.stretch);
            let lift = smoothstep(0.0, 0.85, self.reach);
            let joint =
                |rest: Transform, turn| JointDelta::from_rotation(rest.rotation.inverse() * turn);
            upper.blend_over(joint(shoulder, arm.upper), lift);
            fore.blend_over(joint(elbow, arm.fore), lift);
            let wrist = (arm.upper * arm.fore).inverse() * arm.hand;
            turn(palm, Quat::IDENTITY.slerp(wrist, w), parts);
        }
        if self.reach == 1.0 {
            let enough = (self.further + (stretch - STRETCH_M) * 2.5).clamp(0.0, 0.45);
            self.further = move_toward(self.further, enough, dt * 0.6);
        }
        let any = round_it != [false; 2];
        if any || self.shut {
            shut(round_it, rig, palms);
        }
        self.shut = any;
    }
}
