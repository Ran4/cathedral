//! Eight seated trades on the ordinary body rig, and the guests of the Hungry Ox. The round
//! owns the ground position and the bearing. Only the pelvis moves relative to that root: a
//! worker's back onto a stool of their own, and a guest's onto the seat that they stand by.
use super::*;
use crate::smart_actors::{
    SmartActorSet,
    actors::{NAME_ANCHOR_Y, NameAnchor, SPEECH_ANCHOR_Y, SpeechAnchor},
    hands::{self, HeldProp, ItemPropAssets},
    local_engine::LocalEngine,
    model::actor_id_from_sim,
    saving::WorldLoaded,
    targeting::ActorTarget,
};
use cathedral_sim::{
    music::Company,
    nav::WALK_Y,
    round::{ox_room::Spot, players, seated::Work},
};

mod models;
#[cfg(test)]
mod tests;
mod ware;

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
        debug!(target: "seated_work", seconds = time.elapsed_secs_f64(), actor = seat.job.map_or("a guest", Work::who),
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
        // The four who play for the ring at the Ox go up on a platform for it. None of them has
        // anything to do in the rooms above it.
        who if Company::Ox.members().contains(&who) => {
            players::up_on_the_boards(at.as_dvec3().with_y(WALK_Y)) as f32
        }
        _ => 0.,
    }
}

const HEIGHT: f32 = 0.45;
// A clothed hip has depth. Allow 15 mm compression at the seat.
const DROP: f32 = -GROUND_Y - HEIGHT + PELVIS_CROTCH_Y + 0.015;
const SET_BACK: f32 = 0.18;
/// The feet are on the floor before any seat up to this height.
const HIGHEST_BENCH: f32 = 0.53;
const BOARD: Vec3 = Vec3::new(0.0, 0.065, -0.345);
const PROP: f32 = 0.12;
/// The tables of the Ox (`long_table` in scripts/hungry_ox/tools.py).
const TABLE: f32 = 0.76;
/// Where the elbows of a guest are at a table, to either side and before the hips.
const ELBOW: [f32; 2] = [0.30, -0.21];

#[derive(Component)]
pub(crate) struct Seat {
    /// A guest has none.
    job: Option<Work>,
    /// How far the hips go to be on the seat, as seen from where the round has them.
    to: Vec3,
    /// How high the seat of a guest is, and how tall they are to a grown person.
    high: f32,
    stature: f32,
    /// A guest who has a table before them.
    table: bool,
    /// Where in the city the seat is, and which way it looks.
    place: Vec2,
    yaw: f32,
    /// Where the hands lie on the table, from the middle of the board. None is in the lap.
    laid: [Option<Vec2>; 2],
    lean: f32,
    feet: [Entity; 2],
    kit: Option<Kit>,
    at: Option<Vec3>,
    // The stool stays on the stones when a walker starts to get up.
    planted: Transform,
    progress: f32,
    changed: bool,
    paper: bool,
    /// The paper, or what a guest has in the left hand.
    carries: bool,
    /// Too big for a laid table, or without a place on it. It is out of sight meanwhile.
    aside: bool,
    stroke: Stroke,
}

struct Kit {
    stool: Entity,
    lap: Entity,
    tool: Entity,
}

impl Seat {
    pub(super) fn new(job: Work, feet: [Entity; 2]) -> Self {
        Self {
            job: Some(job),
            to: Vec3::new(0., -DROP, SET_BACK),
            high: HEIGHT,
            stature: 1.,
            table: false,
            place: Vec2::ZERO,
            yaw: 0.,
            laid: [None; 2],
            lean: 0.10,
            feet,
            kit: None,
            at: None,
            planted: Transform::IDENTITY,
            progress: 0.,
            changed: false,
            paper: false,
            carries: false,
            aside: false,
            stroke: Stroke::default(),
        }
    }

    fn guest(feet: [Entity; 2]) -> Self {
        Self {
            job: None,
            ..Self::new(Work::Letter, feet)
        }
    }

    /// Where the round has a guest, and the seat there.
    fn take(&mut self, spot: &Spot) {
        let Some(seat) = spot.seat else { return };
        let far = (seat.at - spot.at).as_vec3();
        let far = Quat::from_rotation_y(-spot.yaw() as f32) * far;
        (self.to.x, self.to.z) = (far.x, far.z);
        self.high = seat.high as f32;
        self.table = seat.table;
        (self.place, self.yaw) = (seat.at.as_vec3().xz(), spot.yaw() as f32);
        self.at = Some(spot.at.as_vec3());
    }

    /// Not everybody sits alike at a table, and nobody has a hand in a bowl.
    fn lay_the_hands(&mut self, way: u32) {
        let (own, lean) = match way {
            0 => ([Some(vec2(-0.15, -0.13)), Some(vec2(0.15, -0.09))], 0.10),
            // The fingers together.
            1 => ([Some(vec2(-0.05, -0.16)), Some(vec2(0.06, -0.15))], 0.17),
            // One hand in the lap.
            2 => ([Some(vec2(-0.10, -0.15)), None], 0.10),
            // Leaning on both arms.
            _ => ([Some(vec2(-0.12, -0.19)), Some(vec2(0.13, -0.17))], 0.25),
        };
        self.lean = lean;
        self.laid = [None; 2];
        if self.table {
            self.laid[0] = own[0].and_then(|own| self.beside_the_ware(-1., own));
            self.laid[1] = own[1].and_then(|own| self.beside_the_ware(1., own));
        }
    }

    /// The nearest place for a hand where nothing stands, if there is one that it would go to.
    fn beside_the_ware(&self, side: f32, own: Vec2) -> Option<Vec2> {
        let other = self.laid[0].filter(|_| side > 0.);
        let free = |at: &Vec2| {
            other.is_none_or(|other| at.distance(other) > 0.095) && self.room(side, *at) > 0.005
        };
        if free(&own) {
            return Some(own);
        }
        let places = (1..16).flat_map(|x| (0..9).map(move |z| (x as f32, z as f32)));
        places
            .map(|(x, z)| vec2(side * 0.02 * x, -0.03 - 0.02 * z))
            .filter(|at| at.distance(own) <= 0.17 && free(at))
            .min_by(|a, b| a.distance(own).total_cmp(&b.distance(own)))
    }

    /// How far it is from a hand and its forearm to the nearest thing on the table.
    fn room(&self, side: f32, at: Vec2) -> f32 {
        let turn = Quat::from_rotation_y(self.yaw);
        let there = |x, z| self.place + (turn * vec3(x, 0., z) * self.stature).xz();
        let elbow = there(side * ELBOW[0], ELBOW[1]);
        let palm = there(at.x, BOARD.z + at.y);
        let fingers = palm + (palm - elbow).normalize() * 0.085;
        let arm = fingers - elbow;
        let to = |&[x, z, wide]: &[f32; 3]| {
            let thing = vec2(x, z);
            let along = ((thing - elbow).dot(arm) / arm.length_squared()).clamp(0., 1.);
            thing.distance(elbow + arm * along) - wide
        };
        ware::WARE.iter().map(to).fold(f32::MAX, f32::min) - 0.040
    }

    /// A child has not as far down to a bench as a grown person, and a small one climbs up.
    fn measure(&mut self, stature: f32) {
        self.stature = stature;
        self.to.y = self.high - 0.015 - stature * (PELVIS_CROTCH_Y - GROUND_Y);
    }

    /// How far down the hips go as the legs have it, to a grown person's measure. On a high chair the
    /// feet are on its rung, as far under the seat as a floor is.
    fn fall(&self) -> f32 {
        let rung = if self.job.is_none() {
            (self.high - HIGHEST_BENCH).max(0.)
        } else {
            0.
        };
        (rung - self.to.y) / self.stature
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
    /// The seat has the arm that carries, and not the walk. A guest holds the thing before them.
    /// With a pail or a load on the shoulder nobody sits down.
    pub(super) fn has_the_hands(&self) -> bool {
        self.active() && (self.paper || self.job.is_none())
    }

    fn weight(&self) -> f32 {
        smoothstep(0., 1., self.progress)
    }

    /// In metres, whoever it is.
    pub(super) fn offset(&self) -> Vec3 {
        self.to * self.weight()
    }
}

/// A guest gets their seat when they have come to it, and gives it back once they are up: the
/// day after somebody else can sit there.
fn follow_round(
    mut commands: Commands,
    engine: NonSend<LocalEngine>,
    mut seats: Query<(Entity, &ActorId, &mut Seat)>,
    standing: Query<(Entity, &ActorId, &BodyRig), (With<ActorView>, Without<Seat>)>,
) {
    let town = engine.round().zip(engine.world());
    let guests = town.map(|(round, world)| round.ox_sitters(world));
    let guests = guests.into_iter().flatten();
    let mut guests: HashMap<ActorId, Spot> = guests
        .map(|(id, spot)| (actor_id_from_sim(&id), spot))
        .collect();
    for (root, id, mut seat) in &mut seats {
        if let Some(job) = seat.job {
            let at = town.and_then(|(round, world)| round.seated_work(world, job));
            seat.at = at.map(|at| at.as_vec3());
        } else if let Some(spot) = guests.remove(id) {
            seat.take(&spot);
        } else {
            seat.at = None;
            if !seat.active() && !seat.changed {
                commands.entity(root).try_remove::<Seat>();
            }
        }
    }
    if guests.is_empty() {
        return;
    }
    for (root, id, rig) in &standing {
        if let Some(spot) = guests.get(id) {
            let mut seat = Seat::guest(rig.feet);
            seat.take(spot);
            commands.entity(root).try_insert(seat);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(
    mut commands: Commands,
    time: Res<Time>,
    mut loads: MessageReader<WorldLoaded>,
    models: Res<models::Furniture>,
    items: Res<ItemPropAssets>,
    props: Query<(Entity, &HeldProp)>,
    mut people: Query<
        (
            Entity,
            &ActorId,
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
) {
    let now = time.elapsed_secs_f64();
    let snap = loads.read().count() > 0;
    let paper = props.iter().any(|(_, prop)| {
        prop.actor.0 == Work::Letter.who()
            && prop.side == BodySide::Left
            && prop.visual_key == "letter"
    });
    for (root, id, transform, rig, state, children, mut target, mut seat) in &mut people {
        let seat = &mut *seat;
        if seat.job.is_none() {
            seat.measure(state.rest.pelvis.scale.y);
        }
        let old = seat.progress;
        let had_paper = seat.paper;
        seat.paper = seat.job == Some(Work::Letter) && paper;
        seat.carries = seat.paper || seat.job.is_none() && state.carry_target;
        let here = seat
            .at
            .is_some_and(|at| at.xz().distance(transform.translation.xz()) <= 0.15);
        let free = !state.dance
            && state.dance_blend < 0.01
            && state.right_arm_target(now).is_none()
            && state.offer_blend < 0.01
            && (seat.paper
                || seat.job.is_none() && state.carry_grip == CarryGrip::Palm
                || !state.carry_target && state.carry_blend < 0.01)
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
        let way = state.seed / 37 % 4;
        if snap || old == 0. {
            seat.planted = *transform;
            if seat.job.is_none() {
                seat.lay_the_hands(way);
            }
        }
        let w = seat.weight();
        if seat.job.is_none() {
            let held = props
                .iter()
                .find(|(_, prop)| prop.actor == *id && prop.side == BodySide::Left);
            // Nor does anybody sit among others with a knife in the fist.
            seat.aside = held.is_some_and(|(_, prop)| {
                let key = prop.visual_key.as_str();
                let big = seat.laid[0].is_none() || hands::too_big_for_a_table(key);
                hands::has_a_shaft(key) || seat.table && big
            });
            if let Some((prop, _)) = held {
                let shown = if seat.aside && w > 0.5 {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
                visible.get_mut(prop).unwrap().set_if_neq(shown);
            }
        }
        if seat.changed {
            let hips = seat.offset();
            let drop = head_drop(state.rest.pelvis.scale.y) - hips.y;
            let full = ActorTarget::default();
            target.center.y = full.center.y - drop * 0.5;
            target.half_extents.y = full.half_extents.y - drop * 0.5;
            // A worker sits where they stood. The seat of a guest is a step away.
            if seat.job.is_none() {
                (target.center.x, target.center.z) = (hips.x, hips.z);
            }
            for child in children.iter() {
                let y = if names.contains(child) {
                    NAME_ANCHOR_Y
                } else if speech.contains(child) {
                    SPEECH_ANCHOR_Y
                } else {
                    continue;
                };
                parts.get_mut(child).unwrap().translation = vec3(hips.x, y - drop, hips.z);
            }
            // Before L0 writes this frame's gait, release only the rotations
            // the seated pose owned. Never replace a shin, boot or prosthesis.
            if !seat.active() {
                for foot in seat.feet {
                    parts.get_mut(foot).unwrap().rotation = Quat::IDENTITY;
                }
            }
            if had_paper && !seat.writing() || seat.job.is_none() && !seat.active() {
                parts.get_mut(rig.left_hand).unwrap().rotation = Quat::IDENTITY;
            }
            if seat.job.is_none() && !seat.active() {
                for palm in [rig.left_palm, rig.right_palm] {
                    parts.get_mut(palm).unwrap().rotation = Quat::IDENTITY;
                }
                *parts.get_mut(rig.skirt).unwrap() = Transform::IDENTITY;
            }
        }

        let working = w > 0.83 && free;
        // Freeze tool and hands together when the far rig stops evaluating.
        if old == 0. || snap || state.tier != PoseTier::C {
            let t = now as f32 + (state.seed % 37) as f32;
            seat.stroke = seat
                .job
                .map_or_else(|| seat.at_ease(way, t), |job| stroke(job, t));
        }
        // The room has its own furniture.
        let Some(job) = seat.job else { continue };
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
            let job = &models.jobs[job as usize];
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
    /// Both hands on the table, or on the knees where there is none.
    fn at_ease(&self, way: u32, t: f32) -> Stroke {
        // The fingertips touch the table, whoever's they are. A child's arms go higher.
        let hips = self.high - 0.015 - self.stature * PELVIS_CROTCH_Y;
        let up = (TABLE + 0.049 - hips) / self.stature - BOARD.y;
        let (left, right, lean) = match (self.table, way) {
            (true, _) => {
                let [left, right] = self.laid.map(|at| at.map(|at| vec3(at.x, up, at.y)));
                (
                    left.unwrap_or(vec3(-0.13, 0.02, 0.06)),
                    right.unwrap_or(vec3(0.13, 0.02, 0.06)),
                    self.lean,
                )
            }
            (false, 0 | 2) => (vec3(-0.13, 0.01, 0.05), vec3(0.13, 0.01, 0.09), 0.12),
            // Bent towards the fire.
            (false, _) => (vec3(-0.05, 0.07, -0.06), vec3(0.06, 0.06, -0.04), 0.42),
        };
        Stroke {
            left,
            right,
            tool: Vec3::ZERO,
            lean: lean + 0.02 * (t * 0.9).sin(),
        }
    }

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
            translation: self.offset() / self.stature,
            ..default()
        };
        let bow = self.stroke.lean + 0.35 * (1. - w);
        pose.torso
            .blend_over(JointDelta::from_rotation(Quat::from_rotation_x(-bow)), w);
        let head = if matches!(self.job, None | Some(Work::Badges | Work::Rushlights)) {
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
            let [hip, knee, sole] = leg(self.job, i == 1, w, self.fall());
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

        if self.job.is_none() {
            // The front of a coat lies over the thighs, and its back is sat on. The dress of those
            // who work sitting is made so.
            let lap = Quat::from_rotation_x(0.49 * w);
            let belt = Vec3::Y * figures::BELT_Y;
            *parts.get_mut(rig.skirt).unwrap() =
                Transform::from_translation(belt - lap * belt).with_rotation(lap);
        }

        // Blend from the actual standing carry so the letter stays in the
        // hand right through a rise, including on the distant rig.
        if self.carries {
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
            let load = side < 0. && self.carries && !self.aside;
            let reach = if load {
                -HAND_ANCHOR_Y
            } else {
                -HAND_ANCHOR_Y - hands::PROP_IN_HAND_Y
            };
            // Elbows go out over the edge of a table, and hang where there is none.
            let pole = if self.job.is_none() && self.table {
                vec3(side * 0.9, -0.72, 0.2)
            } else {
                vec3(side * 0.64, -1., 0.2)
            };
            let [arm, bend] = reach_for_work(pole, wrist - shoulder.translation, reach);
            let lift = smoothstep(0., 0.82, w);
            upper.blend_over(
                JointDelta::from_rotation(shoulder.rotation.inverse() * arm),
                lift,
            );
            fore.blend_over(
                JointDelta::from_rotation(elbow.rotation.inverse() * bend),
                lift,
            );
            if self.job.is_none() {
                // An arm that reaches out has the palm upwards, as for the thing in it. A free one
                // is turned over at the wrist until its back is level.
                let hand = torso * arm * bend;
                let turn = if load {
                    0.
                } else {
                    (hand * Vec3::X).y.atan2((hand * Vec3::Z).y)
                };
                let palm = if side < 0. {
                    rig.left_palm
                } else {
                    rig.right_palm
                };
                parts.get_mut(palm).unwrap().rotation = Quat::from_rotation_y(turn * lift);
            }
            if sheet {
                // The live letter lies under his left hand. Keep the very
                // same prop and anchor for offering or handing it over.
                parts.get_mut(rig.left_hand).unwrap().rotation =
                    Quat::IDENTITY.slerp((torso * arm * bend).inverse(), lift);
            } else if side < 0. && self.job.is_none() {
                // Any other thing was made level for the arm of who stands, and stays so.
                let level = level_in_hand(BodySide::Left, CarryGrip::Palm).inverse();
                let turn = if self.carries {
                    (torso * arm * bend).inverse() * level
                } else {
                    Quat::IDENTITY
                };
                parts.get_mut(rig.left_hand).unwrap().rotation = Quat::IDENTITY.slerp(turn, lift);
            }
        }
    }
}

/// Solve the two rigid links to the ankle. Keep the foot level. Cobb's
/// prosthesis uses the same shin pivot, with its tip vertically below it.
/// `drop` is how far down the hips go, to a grown person's measure.
fn leg(job: Option<Work>, right: bool, w: f32, drop: f32) -> [f32; 3] {
    let raised = if job == Some(Work::Wax) && right {
        PROP
    } else {
        0.
    };
    let down = THIGH_LENGTH + SHIN_LENGTH - w * (drop + raised);
    let forward = match (job, right) {
        (Some(Work::Stone), true) => {
            ((THIGH_LENGTH + SHIN_LENGTH).powi(2) - down * down)
                .max(0.)
                .sqrt()
                * 0.997
        }
        (Some(Work::Oven), false) => 0.59 * w,
        (Some(Work::Badges), false) => 0.49 * w,
        (Some(Work::Oakum), true) => (THIGH_LENGTH.powi(2) - (down - SHIN_LENGTH).powi(2))
            .max(0.)
            .sqrt(),
        (Some(Work::Wax), true) => 0.53 * w,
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

pub(super) fn reach_for_work(pole: Vec3, to: Vec3, reach: f32) -> [Quat; 2] {
    let axis = to.normalize();
    let bend = (pole - axis * pole.dot(axis)).normalize();
    let along =
        (UPPER_ARM_LENGTH.powi(2) - reach * reach + to.length_squared()) / (2. * to.length());
    let elbow = axis * along + bend * (UPPER_ARM_LENGTH.powi(2) - along * along).max(0.).sqrt();
    let upper = Quat::from_rotation_arc(Vec3::NEG_Y, elbow.normalize());
    let fore = Quat::from_rotation_arc(Vec3::NEG_Y, (to - elbow).normalize());
    [upper, upper.inverse() * fore]
}
