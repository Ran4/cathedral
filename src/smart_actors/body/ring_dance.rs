//! How those who dance in a ring at the Hungry Ox go (`features/vardshuskvallen.md`, part 6).
//!
//! The engine has each of them at their place in the ring, and says what they dance to since when
//! (`cathedral_sim::evening::ring`). Where a foot is at any moment is in `ring::dances`, and here the
//! legs reach for it, so that a shoe stands still on the boards until it is lifted. The hands meet
//! halfway between two who stand beside each other, the player's too.
//!
//! This lies over every other movement that they have, and under none.

use super::*;
use crate::{
    controller::PlayerController,
    evening::PlayerEvening,
    smart_actors::{model::actor_id_from_sim, music::NowPlaying},
};
use at_work::{Arm, turn};
use cathedral_sim::evening::ring::Hands;

const TAKE_HANDS_S: f32 = 0.6;
const LET_GO_S: f32 = 0.45;
/// So far under the lower one of two shoulders the hands hang between them.
const HANG_M: f32 = 0.30;
/// How much higher they are in the middle of the floor, where all go close together.
const RAISE_M: f32 = 0.46;
const IN_THE_MIDDLE_M: f32 = 0.42;
/// The palms lie so far before and behind where they meet.
const PALMS_M: f32 = 0.016;
/// How much of the way down the fingers point, beside where the arm does.
const HANGS: f32 = 0.6;
/// The fingers close when the hands have come so near each other.
const CLOSE_AT: f32 = 0.85;
/// From the middle of somebody to each of their feet, and how far the toes point out.
const STANCE_M: f32 = 0.10;
const TOES_RAD: f32 = 0.20;
/// The knees are never quite straight.
const EASED_M: f32 = 0.012;
const LEG_M: f32 = THIGH_LENGTH + SHIN_LENGTH - 0.006;
/// The body comes to its place in the ring by steps of the engine, and the feet must not.
const STEADY_PER_S: f32 = 9.0;
/// How long they laugh at whoever stamped in the wrong place, and how many of them look there.
const LAUGH_S: f64 = 2.4;
/// The shoulders of a player who stands, over the middle of the body.
const PLAYER_SHOULDER_M: f32 = 0.42;

/// One of those in the ring, as their own body has it: to the right, up and back from its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dancer {
    /// Where the left and the right hand are held.
    grips: [Vec3; 2],
    /// Where the soles are, and how far each foot is turned to the left.
    feet: [Vec3; 2],
    toes: [f32; 2],
    /// How much higher the body is than when it stands.
    up: f32,
    /// How fast they go to the left, and how far into the ring they are.
    goes: f32,
    inward: f32,
    laughs: f32,
}

/// Everybody who dances in this frame.
#[derive(Resource, Default)]
pub(crate) struct Dancers {
    dancers: HashMap<ActorId, Dancer>,
    /// The place in the ring of each, from the one that is theirs: the angle, and how far out.
    steady: HashMap<ActorId, Vec2>,
    /// Who holds out a hand to the player, and where that hand is wanted.
    asks: Option<(ActorId, Vec3)>,
    /// When somebody was laughed at last, and how often it has happened.
    laughed: Option<f64>,
    laughs: u32,
}

impl Dancers {
    pub(super) fn of(&self, id: &ActorId) -> Option<&Dancer> {
        self.dancers.get(id)
    }

    /// Where whoever asks the player to dance holds out a hand.
    pub(super) fn hand_held_out_by(&self, id: &ActorId) -> Option<Vec3> {
        let (who, at) = self.asks.as_ref()?;
        (who == id).then_some(*at)
    }

    /// How much they laugh now, from 0 to 1.
    fn laughter(&self, now: f64) -> f32 {
        self.laughed.map_or(0.0, |since| {
            let t = (now - since) as f32;
            smoothstep(0.0, 0.25, t) * (1.0 - smoothstep(LAUGH_S as f32 - 0.8, LAUGH_S as f32, t))
        })
    }

    /// Whether this one looks at the player, whom they laugh at.
    pub(super) fn looks_at_the_player(&self, id: &ActorId, now: f64) -> bool {
        self.dancers.contains_key(id) && self.laughter(now) > 0.1
    }
}

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<Dancers>().add_systems(
        PostUpdate,
        follow
            .after_ignore_deferred(crate::smart_actors::music::follow_music)
            .after_ignore_deferred(crate::smart_actors::actors::drive_npc_bodies)
            .before_ignore_deferred(animate_body_pose),
    );
}

/// Where somebody in the ring stands: the middle of them, and their shoulders.
#[derive(Clone, Copy)]
struct Stands {
    at: Vec3,
    shoulders: f32,
}

/// Everybody's hands and feet in this frame.
fn follow(
    time: Res<Time>,
    evening: Option<Res<PlayerEvening>>,
    music: Option<Res<NowPlaying>>,
    actors: Query<(&ActorId, &Transform, &BodyPoseState), With<ActorView>>,
    player: Query<&Transform, (With<PlayerController>, Without<ActorView>)>,
    mut ring: ResMut<Dancers>,
) {
    let (Some(evening), Some(music)) = (evening, music) else {
        return;
    };
    let view = &evening.view.ring;
    let now = time.elapsed_secs_f64();
    if view.ring.is_none() && view.asks.is_none() {
        if !ring.dancers.is_empty() || ring.asks.is_some() {
            *ring = Dancers::default();
        }
        return;
    }
    let ring = &mut *ring;
    if view.laughs > ring.laughs {
        ring.laughed = Some(now);
    }
    ring.laughs = view.laughs;
    let player = player.single().ok().map(|body| body.translation);
    ring.asks = view.asks.as_ref().zip(player).map(|(who, player)| {
        // Before the player's breast, where one would take it.
        (actor_id_from_sim(who), player + Vec3::Y * 0.12)
    });
    ring.dancers.clear();
    let Some(hands) = &view.ring else {
        ring.steady.clear();
        return;
    };
    let ids: Vec<ActorId> = hands.people.iter().map(|(who, _)| actor_id_from_sim(who)).collect();
    let mut bodies: Vec<Option<(Transform, Stands)>> = vec![None; ids.len()];
    if let Some((place, at)) = view.player.zip(player)
        && place < ids.len()
    {
        let stands = Stands {
            at,
            shoulders: at.y + PLAYER_SHOULDER_M,
        };
        bodies[place] = Some((Transform::from_translation(at), stands));
    }
    for (id, body, state) in &actors {
        if let Some(k) = ids.iter().position(|one| one == id) {
            let tall = state.rest.pelvis.scale.y;
            let shoulders = body.translation.y + GROUND_Y + (SHOULDER_ROOT_Y - GROUND_Y) * tall;
            let at = body.translation;
            bodies[k] = Some((*body, Stands { at, shoulders }));
        }
    }
    let laughs = ring.laughter(now);
    let steady = (time.delta_secs() * STEADY_PER_S).min(1.0);
    let engine = now + music.offset();
    for (k, id) in ids.iter().enumerate() {
        let Some((body, stands)) = bodies[k] else {
            continue;
        };
        if Some(k) == view.player {
            continue;
        }
        let beside = |other: usize| bodies[other].map(|(_, stands)| stands);
        let [left, right] = [beside((k + 1) % ids.len()), beside((k + ids.len() - 1) % ids.len())];
        let own = own_place(hands, engine, hands.people[k].1, stands.at);
        let held = ring.steady.entry(id.clone()).or_insert(own);
        // Whoever has just come, or was put somewhere else, has no steps behind them.
        *held = if held.distance(own) > 0.5 { own } else { held.lerp(own, steady) };
        let dancer = dance(hands, engine, *held, hands.people[k].1, &body, stands, [left, right]);
        ring.dancers.insert(id.clone(), Dancer { laughs, ..dancer });
    }
    ring.steady.retain(|id, _| ids.contains(id));
}

/// How far somebody is from where the ring would have them: the angle, and how much farther out.
fn own_place(hands: &Hands, now: f64, angle: f64, at: Vec3) -> Vec2 {
    let middle = hands.middle.as_vec3();
    let (turned, out) = hands.at(now);
    let from = (at - middle).xz();
    let off = from.y.atan2(from.x) - (turned + angle) as f32;
    let off = (off + PI).rem_euclid(TAU) - PI;
    vec2(off, from.length() - out as f32)
}

/// On the floor at this angle and so far out, with what is to the right of whoever looks to the
/// middle from there.
fn on_the_floor(middle: Vec3, angle: f32, out: f32) -> (Vec3, Vec3) {
    let (sin, cos) = angle.sin_cos();
    let back = vec3(cos, 0.0, sin);
    (middle + back * out, Vec3::Y.cross(back))
}

fn dance(
    hands: &Hands,
    now: f64,
    steady: Vec2,
    angle: f64,
    body: &Transform,
    stands: Stands,
    beside: [Option<Stands>; 2],
) -> Dancer {
    let pose = hands.pose(now);
    let (turned, out) = hands.at(now);
    let here = (turned + angle) as f32 + steady.x;
    let middle = hands.middle.as_vec3();
    let back = body.rotation.inverse();
    let own = |at: Vec3| back * (at - body.translation);
    let floor = body.translation.y + GROUND_Y;
    let looks = |angle: f32| angle.cos().atan2(angle.sin());
    let (ahead, ..) = body.rotation.to_euler(EulerRot::YXZ);
    let (mut feet, mut toes) = ([Vec3::ZERO; 2], [0.0; 2]);
    for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
        let sole = pose.feet[k];
        let from = here + ((sole.side - pose.side) * hands.per_m) as f32;
        let far = out as f32 + steady.y - ((sole.inward - pose.inward) * hands.deep) as f32;
        let (at, right) = on_the_floor(middle, from, far);
        let at = at + right * side * STANCE_M;
        feet[k] = own(at.with_y(floor + sole.up as f32));
        toes[k] = angle_delta(ahead, looks(from)) - side * TOES_RAD;
    }
    let inward = (pose.inward * hands.deep) as f32;
    let raised = RAISE_M * smoothstep(0.1, IN_THE_MIDDLE_M, inward);
    let grips = std::array::from_fn(|k| {
        let side = [-1.0, 1.0][k];
        // Nobody is there yet, and the hand waits for them.
        let other = beside[k].unwrap_or_else(|| {
            let (at, _) = on_the_floor(middle, here - side * 0.8, out as f32);
            Stands { at, ..stands }
        });
        let low = stands.shoulders.min(other.shoulders);
        let between = stands.at.lerp(other.at, 0.5);
        let apart = stands.at.xz().distance(other.at.xz());
        // An arm that has to go far does not hang.
        let hang = HANG_M * (1.0 - 0.75 * smoothstep(1.15, 1.45, apart));
        let to_middle = (middle - between).with_y(0.0).normalize_or_zero();
        let up = low - hang + raised + 0.7 * pose.up as f32;
        // The left hand of one is before the right one of the other.
        let at = between.with_y(up) + to_middle * (0.05 - side * PALMS_M);
        own(at)
    });
    Dancer {
        grips,
        feet,
        toes,
        up: pose.up as f32,
        goes: pose.goes as f32,
        inward,
        laughs: 0.0,
    }
}

/// What a body remembers of the ring, until it has let go.
#[derive(Debug, Default)]
pub(super) struct Hold {
    /// How far it has come in, from 0 to 1.
    within: f32,
    last: Option<Dancer>,
    /// Which way round each wrist is turned, for it is to go the same way all the time.
    wrists: [Quat; 2],
}

impl Hold {
    pub(super) fn active(&self) -> bool {
        self.within > 0.0
    }

    /// Whether the fingers are about somebody else's hand.
    pub(super) fn holds(&self) -> bool {
        self.within > CLOSE_AT
    }

    /// Gives a loose hand the shape of one that holds another. `idle_arms` opens it again.
    pub(super) fn close_hands(&self, rig: &BodyRig, palms: &mut needle::Palms) {
        let assets = &palms.assets;
        let open = [&assets.left_hand_mesh, &assets.right_hand_mesh];
        for (k, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
            if let Ok(mut mesh) = palms.meshes.get_mut(palm)
                && mesh.0 == *open[k]
            {
                mesh.0.clone_from(&assets.closed_hands[k]);
            }
        }
    }

    /// Nobody sees it any more.
    pub(super) fn leave(&mut self, rig: &BodyRig, parts: &mut Parts) {
        if self.active() {
            *self = Self::default();
            straighten(rig, parts);
        }
    }

    /// Lays the dance over the pose.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pose(
        &mut self,
        dancer: Option<&Dancer>,
        pose: &mut PoseDeltas,
        rest: &RestPose,
        rig: &BodyRig,
        parts: &mut Parts,
        now: f64,
        dt: f32,
        seed: u32,
    ) {
        let (to, pace) = match dancer {
            Some(dancer) => {
                self.last = Some(*dancer);
                (1.0, TAKE_HANDS_S)
            }
            None => (0.0, LET_GO_S),
        };
        let was = self.active();
        self.within = move_toward(self.within, to, dt / pace);
        let Some(dancer) = self.last.filter(|_| self.active()) else {
            if was {
                self.last = None;
                straighten(rig, parts);
            }
            return;
        };
        let weight = smoothstep(0.0, 1.0, self.within);
        let feet = step(&dancer, pose, rest, weight);
        for (foot, flat) in rig.feet.into_iter().zip(feet) {
            turn(foot, flat, parts);
        }
        hold_up(&dancer, pose, weight, now, seed);
        let wrists = reach(&dancer, pose, rest, weight);
        for (k, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
            let mut wrist = wrists[k];
            if wrist.dot(self.wrists[k]) < 0.0 {
                wrist = -wrist;
            }
            self.wrists[k] = wrist;
            let (axis, angle) = wrist.to_axis_angle();
            turn(palm, Quat::from_axis_angle(axis, angle * weight), parts);
        }
    }
}

type Parts<'w, 's, 'a> = Query<'w, 's, &'a mut Transform, Without<ActorView>>;

fn straighten(rig: &BodyRig, parts: &mut Parts) {
    for joint in [rig.left_palm, rig.right_palm].into_iter().chain(rig.feet) {
        turn(joint, Quat::IDENTITY, parts);
    }
}

/// The hips go as low as the feet need them to, and the legs reach for the floor. Says how the feet
/// are turned on the shins.
fn step(dancer: &Dancer, pose: &mut PoseDeltas, rest: &RestPose, weight: f32) -> [Quat; 2] {
    let size = rest.pelvis.scale;
    let mut way = footing::Way::BY_ITSELF;
    let mut lifts = [0.0; 2];
    let mut low = 0.0_f32;
    for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
        let at = dancer.feet[k];
        let up = (at.y - GROUND_Y) / size.y;
        way.feet[k] = vec3(side * at.x / size.x, -at.z / size.z, -side * dancer.toes[k]);
        lifts[k] = up;
        let aside = vec2(at.x / size.x - side * HIP_X, at.z / size.z).length();
        let reaches = (LEG_M * LEG_M - aside * aside).max(0.0).sqrt();
        let hangs = HIP_Y - (GROUND_Y + FOOT_HEIGHT + up) + dancer.up / size.y;
        low = low.max(hangs - reaches);
    }
    way.hips.y = dancer.up / size.y - EASED_M - low;
    way.shift_hips(pose, weight);
    way.plant(lifts, pose, rest, weight)
}

/// The chest turns a little the way they go, and shakes when they laugh.
fn hold_up(dancer: &Dancer, pose: &mut PoseDeltas, weight: f32, now: f64, seed: u32) {
    let own = hash01(seed, 131);
    let twist = (0.34 * dancer.goes).clamp(-0.22, 0.22);
    let t = now as f32 % 1000.0;
    let shakes = dancer.laughs * (0.035 * (t * (27.0 + 5.0 * own)).sin() - 0.05);
    let bow = 0.05 + 0.10 * dancer.inward.max(0.0) - shakes.max(-0.02);
    let chest = Quat::from_rotation_y(twist) * Quat::from_rotation_x(-bow);
    pose.torso.blend_over(JointDelta::from_rotation(chest), weight);
    // The face stays where the others are.
    let back = Quat::from_rotation_y(-0.8 * twist) * Quat::from_rotation_x(0.7 * bow + shakes);
    let head = JointDelta::from_rotation(back * pose.head.rotation);
    pose.head.blend_over(head, weight);
}

/// Lets the arms reach for the hands of those beside them, and says how the wrists are turned.
fn reach(dancer: &Dancer, pose: &mut PoseDeltas, rest: &RestPose, weight: f32) -> [Quat; 2] {
    let mut hips = pose.pelvis;
    hips.translation *= rest.pelvis.scale.y;
    let chest = hips.over(&rest.pelvis).compute_affine() * pose.torso.over(&rest.torso).compute_affine();
    let to_chest = chest.inverse();
    let across = |normal: Vec3A| Vec3::from(chest.matrix3.transpose() * normal).normalize();
    std::array::from_fn(|k| {
        let side = [-1.0, 1.0][k];
        let (upper, fore, shoulder, elbow) = if k == 0 {
            (
                &mut pose.left_upper_arm,
                &mut pose.left_forearm,
                rest.left_upper_arm,
                rest.left_forearm,
            )
        } else {
            (
                &mut pose.right_upper_arm,
                &mut pose.right_forearm,
                rest.right_upper_arm,
                rest.right_forearm,
            )
        };
        let at = to_chest.transform_point3(dancer.grips[k]) - shoulder.translation;
        // The palm of the right hand looks ahead and that of the left one back.
        let looks = across(Vec3A::NEG_Z * side);
        let pole = vec3(0.35, -0.6, 1.0);
        let mut arm = Arm::under(side, at, looks, at.normalize(), pole);
        for _ in 0..2 {
            // Both hang down a little from the wrist, so that the one lies across the other.
            let along = arm.upper * arm.fore * Vec3::NEG_Y + across(Vec3A::NEG_Y) * HANGS;
            arm = Arm::under(side, at, looks, along, pole);
        }
        let joint = |rest: Transform, turn: Quat| JointDelta::from_rotation(rest.rotation.inverse() * turn);
        upper.blend_over(joint(shoulder, arm.upper), weight);
        fore.blend_over(joint(elbow, arm.fore), weight);
        (arm.upper * arm.fore).inverse() * arm.hand
    })
}

#[cfg(test)]
mod tests;
