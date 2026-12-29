//! What the people of the works bring there from Coswald's Yard: planks on a shoulder, a sack on the
//! back, or a yoke with two pails. The round says who bears what
//! (`cathedral_sim::round::outings`). Here is how it looks.
//!
//! None of it is an item: nobody can take, sell or ask for it. It hangs on the chest, and so do the
//! arms, so the hands are on it however somebody is built and wherever they turn.

use super::{
    at_work::{Arm, Shape, give_shape, turn},
    *,
};
use crate::{
    ground::{Ground, Land},
    smart_actors::{
        SmartActorSet,
        hands::{self, ItemPropAssets},
        local_engine::LocalEngine,
        model::actor_id_from_sim,
        saving::WorldLoaded,
    },
};
use cathedral_sim::round::outings::Load;
use std::sync::LazyLock;

#[cfg(test)]
mod tests;

/// The round is asked every so many frames.
const FRAMES: u32 = 6;
/// They stand when no step of theirs has been heard of for so long. The round never says that
/// somebody has stopped, and some wait a moment to let others by.
const STOOD_S: f64 = 0.8;
/// From where the round has them there it is eleven metres at the most to their own place. Whoever
/// walks still after this has turned round, or is led elsewhere.
const LAST_STEPS_S: f64 = 7.0;
/// So long it takes to get it up, and to put it down.
const TAKE_UP_S: f64 = 0.6;
const PUT_DOWN_S: f64 = 0.7;
/// And so long they are bent for it.
const STOOP_S: f64 = 0.9;
/// Nobody sees anything of it from farther off (`crowd_fade`), and what lies there is taken away.
const OUT_OF_SIGHT_M: f32 = 150.0;
/// So many of theirs lie in one place. Then these have been used.
const HEAP: usize = 3;

/// Where the middle of the lower plank lies on the shoulder, and how far that slopes outwards.
const PLANKS: Vec3 = Vec3::new(-0.205, 0.390, -0.05);
const SHOULDER_RAD: f32 = 0.18;
const PLANKS_LEAN_RAD: f32 = 0.05;
/// The neck of the sack, where the right hand is round it and where the left one is.
pub(in crate::smart_actors) const NECK: [Vec3; 2] = [
    Vec3::new(-0.128, 0.365, -0.135),
    Vec3::new(-0.120, 0.262, -0.190),
];
pub(in crate::smart_actors) const YOKE_LEAN_RAD: f32 = 0.09;
/// The right rope of the yoke, from the beam down to the pail. The left one is its mirror.
pub(in crate::smart_actors) const ROPE: [Vec3; 2] = [
    Vec3::new(0.585, 0.404, 0.045),
    Vec3::new(0.585, -0.361, -0.024),
];
/// From the crown of the bail to the bottom of a pail.
pub(in crate::smart_actors) const PAIL_M: f32 = 0.404;
/// So much lower than on the shoulders the beam lies on the pails.
pub(in crate::smart_actors) const BEAM_DOWN_M: f32 = 0.125;

/// Who is to bear what now, as the round has it.
#[derive(Resource, Default, PartialEq)]
struct Bound(HashMap<ActorId, Load>);

/// Who has something on them, and what. They have put away what they carry of their own. It is
/// nothing while their hands are on the way from the one to the other.
#[derive(Resource, Default, PartialEq)]
pub(in crate::smart_actors) struct Borne(HashMap<ActorId, Option<Load>>);

impl Borne {
    pub(in crate::smart_actors) fn by(&self, who: &ActorId) -> Option<Option<Load>> {
        self.0.get(who).copied()
    }
}

/// Somebody with a load, until their hands have let go of it.
#[derive(Component)]
struct Burden {
    load: Load,
    /// What they have on them, until they put it down.
    thing: Option<Entity>,
    /// The same afterwards, for the one frame that it takes until the other is drawn.
    old: Option<Entity>,
    /// When they took it up, and when the round had them there with it.
    since: f64,
    over: Option<f64>,
    /// The last that was heard of their walk, and when they last took a step.
    step: u64,
    stepped: f64,
}

/// A load on its way to the ground, and there.
#[derive(Component)]
struct Laid {
    who: ActorId,
    load: Load,
    /// Where they have put down the first of these, and how many lay there before this one.
    place: Transform,
    nth: usize,
    from: Transform,
    to: Transform,
    since: f64,
}

impl Laid {
    /// Places all over the ground that it takes.
    fn spots(&self) -> impl Iterator<Item = Vec3> {
        let at = self.place * beside(self.load, self.nth);
        let half = half(self.load);
        (0..25).map(move |k| {
            let [x, z] = [k % 5, k / 5].map(|i| i as f32 / 2.0 - 1.0);
            at.transform_point(vec3(half.x * x, 0.0, half.y * z))
        })
    }
}

/// For measuring: with `CATHEDRAL_NO_LOADS=1` they go to the works with empty hands.
fn empty_handed() -> bool {
    let asked = std::env::var_os("CATHEDRAL_NO_LOADS").is_some();
    if asked {
        info!("[loads] CATHEDRAL_NO_LOADS: nobody bears anything to the works");
    }
    asked
}

pub(in crate::smart_actors) fn install(app: &mut App) {
    if empty_handed() {
        return;
    }
    app.init_resource::<Bound>()
        .init_resource::<Borne>()
        .add_systems(
            PostUpdate,
            (follow_round, take_up_and_put_down)
                .chain()
                .before_ignore_deferred(hands::reconcile_hand_props)
                .in_set(SmartActorSet::ReconcileMirror),
        )
        .add_systems(
            PostUpdate,
            (hold, sink)
                .after_ignore_deferred(animate_body_pose)
                .in_set(SmartActorSet::Present),
        );
}

fn follow_round(mut frame: Local<u32>, engine: NonSend<LocalEngine>, mut bound: ResMut<Bound>) {
    *frame = frame.wrapping_add(1);
    if *frame % FRAMES != 1 {
        return;
    }
    let loads = engine.round().map(|round| round.loads().iter());
    let loads = loads.into_iter().flatten();
    let now = loads.map(|(id, load)| (actor_id_from_sim(id), *load));
    bound.set_if_neq(Bound(now.collect()));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn take_up_and_put_down(
    mut commands: Commands,
    time: Res<Time>,
    mut bound: ResMut<Bound>,
    mut borne: ResMut<Borne>,
    assets: Res<ItemPropAssets>,
    land: Land,
    inbox: Res<MovementInbox>,
    mut loaded: MessageReader<WorldLoaded>,
    mut bearers: Query<
        (
            &ActorId,
            &Transform,
            &BodyRig,
            &mut BodyPoseState,
            &mut Burden,
        ),
        With<ActorView>,
    >,
    mut others: Query<
        (Entity, &ActorId, &BodyRig, &mut BodyPoseState),
        (With<ActorView>, Without<Burden>),
    >,
    people: Query<&Transform, With<ActorView>>,
    laid: Query<(Entity, &Laid)>,
    places: Query<&GlobalTransform>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
) {
    // The people of another game have nothing on them, and have put nothing down.
    let another_world = loaded.read().count() > 0;
    if another_world {
        bound.0.clear();
    }
    if bound.0.is_empty() && borne.0.is_empty() && bearers.is_empty() && laid.is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let eye = camera.single().ok().map(GlobalTransform::translation);
    let near = |at: Vec3| eye.is_some_and(|eye| eye.distance(at) < OUT_OF_SIGHT_M);
    for (thing, there) in &laid {
        if another_world || !near(there.to.translation) {
            commands.entity(thing).try_despawn();
        }
    }

    let mut wanted = bound.0.clone();
    let mut all = HashMap::new();
    for (id, stands, rig, mut state, mut burden) in &mut bearers {
        let sample = inbox.0.get(id);
        if let Some(sample) = sample.filter(|sample| sample.seq != burden.step) {
            burden.step = sample.seq;
            if sample.speed > SETTLED_SPEED_MPS as f32 {
                burden.stepped = now;
            }
        }
        let still = wanted.remove(id) == Some(burden.load);
        let Some(thing) = burden.thing else {
            if let Some(old) = burden.old.take() {
                commands.entity(old).try_despawn();
            }
            all.insert(id.clone(), None);
            continue;
        };
        let over = (!still).then(|| burden.over.unwrap_or(now));
        if burden.over != over {
            burden.over = over;
        }
        // They go the last steps to their own place with it.
        let seen = near(stands.translation) && !another_world;
        let goes_on =
            now - burden.stepped < STOOD_S && over.is_some_and(|over| now - over < LAST_STEPS_S);
        if still || seen && goes_on {
            all.insert(id.clone(), Some(burden.load));
            continue;
        }
        burden.thing = None;
        burden.old = Some(thing);
        all.insert(id.clone(), None);
        let Ok(chest) = places.get(rig.torso) else {
            continue;
        };
        if !seen {
            continue;
        }
        let load = burden.load;
        state.stoops(now, if load == Load::Yoke { 0.30 } else { 0.55 });

        let theirs = laid.iter().filter(|(_, there)| {
            let near_by = there.place.translation.distance(stands.translation) < 2.5;
            there.who == *id && there.load == load && near_by
        });
        let theirs: Vec<_> = theirs.collect();
        let mut nth = theirs.iter().map(|(_, there)| there.nth + 1).max();
        if nth.is_some_and(|nth| nth >= HEAP) {
            for (thing, _) in &theirs {
                commands.entity(*thing).try_despawn();
            }
            nth = Some(0);
        }
        let place = theirs.first().map(|(_, there)| there.place);
        let place = place.unwrap_or_else(|| {
            let here = |at: &Vec3| at.distance(stands.translation) < 4.0;
            let people = people.iter().map(|at| at.translation);
            let things = laid.iter().flat_map(|(_, there)| there.spots());
            let taken: Vec<Vec3> = people.chain(things).filter(here).collect();
            place_for(load, stands, &land, &taken)
        });
        let nth = nth.unwrap_or(0);
        let lies = place * beside(load, nth);
        // What others have laid where this one comes to lie has been used.
        let room = half(load) + 0.1;
        for (old, there) in &laid {
            let in_the_way = there.spots().any(|spot| {
                let off = lies.rotation.inverse() * (spot - lies.translation);
                off.x.abs() < room.x && off.z.abs() < room.y
            });
            if there.who != *id && in_the_way {
                commands.entity(old).try_despawn();
            }
        }
        for piece in pieces(load) {
            let from = hands::flight_pose(&chest.mul_transform(piece.worn));
            commands.spawn((
                Name::new("A load for the works, put down"),
                Mesh3d(assets.model(piece.model)),
                MeshMaterial3d(assets.painted.clone()),
                from,
                GlobalTransform::from(from),
                crowd_fade(),
                Laid {
                    who: id.clone(),
                    load,
                    place,
                    nth,
                    from,
                    to: lies * piece.lies,
                    since: now + piece.late,
                },
            ));
        }
    }

    if !wanted.is_empty() {
        for (root, id, rig, mut state) in &mut others {
            let Some(load) = wanted.remove(id) else {
                continue;
            };
            // What is their own goes first, and the hands come out of the belt.
            if state.carry_blend > 0.01 || state.idle_arms.active() {
                all.insert(id.clone(), None);
                continue;
            }
            let thing = commands
                .spawn((
                    Name::new("A load for the works"),
                    Mesh3d(assets.model(model(load))),
                    MeshMaterial3d(assets.painted.clone()),
                    comes(load),
                    crowd_fade(),
                    ChildOf(rig.torso),
                ))
                .id();
            commands.entity(root).try_insert(Burden {
                load,
                thing: Some(thing),
                old: None,
                since: now,
                over: None,
                step: 0,
                stepped: now,
            });
            // Pails would swing far out behind whoever bent down with them.
            state.stoops(now, if load == Load::Yoke { 0.15 } else { 0.55 });
            all.insert(id.clone(), Some(load));
        }
    }
    borne.set_if_neq(Borne(all));
}

/// Its name among the models.
fn model(load: Load) -> &'static str {
    match load {
        Load::Plank => "load_planks",
        Load::Sack => "load_sack",
        Load::Yoke => "load_yoke",
    }
}

/// Where it is on the chest.
fn sits(load: Load) -> Transform {
    match load {
        // Level from end to end, whoever leans under it.
        Load::Plank => Transform::from_translation(PLANKS).with_rotation(
            Quat::from_rotation_x(PLANKS_LEAN_RAD) * Quat::from_rotation_z(SHOULDER_RAD),
        ),
        Load::Sack | Load::Yoke => Transform::IDENTITY,
    }
}

/// From where it comes when they take it up: from the ground beside them or behind their back.
fn comes(load: Load) -> Transform {
    let mut at = sits(load);
    at.translation += match load {
        Load::Plank => vec3(-0.20, -1.39, -0.10),
        Load::Sack => vec3(0.0, -0.87, 0.10),
        Load::Yoke => vec3(0.0, -0.26, 0.22),
    };
    at
}

/// A part of a load that goes to the ground by itself.
struct Piece {
    model: &'static str,
    /// Where it is on the chest, and where on its place on the ground.
    worn: Transform,
    lies: Transform,
    /// How much later than the others it goes.
    late: f64,
}

fn pieces(load: Load) -> Vec<Piece> {
    match load {
        Load::Plank => vec![Piece {
            model: model(load),
            worn: sits(load),
            lies: Transform::from_xyz(0.0, 0.016, 0.0),
            late: 0.0,
        }],
        Load::Sack => vec![Piece {
            model: "load_sack_down",
            worn: Transform::from_xyz(0.0, -0.12, 0.25),
            lies: Transform::IDENTITY,
            late: 0.0,
        }],
        // The pails first, and then the beam on them.
        Load::Yoke => {
            let hangs = Transform::from_translation(ROPE[1].with_x(0.0))
                .with_rotation(Quat::from_rotation_x(YOKE_LEAN_RAD));
            vec![
                Piece {
                    model: "load_pails",
                    worn: hangs * Transform::from_xyz(0.0, -PAIL_M, 0.0),
                    lies: Transform::IDENTITY,
                    late: 0.0,
                },
                Piece {
                    model: "load_beam",
                    worn: Transform::IDENTITY,
                    lies: Transform::from_xyz(0.0, -BEAM_DOWN_M, 0.0),
                    late: 0.15,
                },
            ]
        }
    }
}

/// Half of the ground that one of these takes, across and along.
fn half(load: Load) -> Vec2 {
    match load {
        Load::Plank => vec2(0.10, 1.16),
        Load::Sack => vec2(0.21, 0.16),
        Load::Yoke => vec2(0.74, 0.17),
    }
}

/// Where the next one goes: on the planks, beside the sack or behind the pails.
fn beside(load: Load, nth: usize) -> Transform {
    let nth = nth as f32;
    match load {
        Load::Plank => Transform::from_xyz(0.0, 0.056 * nth, 0.0),
        Load::Sack => Transform::from_xyz(-0.44 * nth, 0.0, 0.0),
        Load::Yoke => Transform::from_xyz(0.0, 0.0, 0.42 * nth),
    }
}

/// A place for it beside or behind whoever puts it down, so that nothing goes through them on the
/// way there, and where nobody stands and nothing lies.
fn place_for(load: Load, stands: &Transform, land: &Ground, taken: &[Vec3]) -> Transform {
    let room = half(load) + 0.2;
    let asides = match load {
        Load::Plank => [[-0.46, 0.35], [-0.46, 1.45], [-0.90, 0.35]],
        Load::Sack => [[-0.45, 0.28], [-0.45, 0.75], [-0.90, 0.28]],
        Load::Yoke => [[0.0, 0.48], [0.0, 0.90], [0.0, 1.30]],
    };
    let free = |[x, z]: &[f32; 2]| {
        taken.iter().all(|at| {
            let off = stands.rotation.inverse() * (*at - stands.translation);
            (off.x - x).abs() > room.x || (off.z - z).abs() > room.y
        })
    };
    let [x, z] = asides.into_iter().find(free).unwrap_or(asides[0]);
    on_the_ground(stands, vec3(x, 0.0, z), land)
}

/// The ground there, as steep as it is.
fn on_the_ground(stands: &Transform, aside: Vec3, land: &Ground) -> Transform {
    let feet = stands.translation.y + GROUND_Y;
    // Not over the edge of a terrace, nor up on a wall.
    let ground = |at: Vec3| {
        let higher = land.y(at.xz()) - land.y(stands.translation.xz());
        feet + if higher.abs() < 0.3 { higher } else { 0.0 }
    };
    let at = stands.transform_point(aside);
    let slope = |way: Vec3| ((ground(at + way) - ground(at - way)) / 2.0).atan();
    let tilt = Quat::from_rotation_z(slope(*stands.right()))
        * Quat::from_rotation_x(slope(*stands.forward()));
    Transform::from_xyz(at.x, ground(at), at.z).with_rotation(stands.rotation * tilt)
}

/// Brings it up on them, and keeps the hands on it.
#[allow(clippy::type_complexity)]
fn hold(
    mut commands: Commands,
    time: Res<Time>,
    bearers: Query<(Entity, &BodyRig, &BodyPoseState, &Burden)>,
    mut parts: Query<&mut Transform, Without<ActorView>>,
    mut palms: needle::Palms,
) {
    let now = time.elapsed_secs_f64();
    for (root, rig, state, burden) in &bearers {
        if let Some(thing) = burden.thing
            && let Ok(mut thing) = parts.get_mut(thing)
        {
            let up = ((now - burden.since) / TAKE_UP_S) as f32;
            let at = between(
                comes(burden.load),
                sits(burden.load),
                smoothstep(0.0, 1.0, up),
            );
            thing.set_if_neq(at);
        }
        let left = state.has_the_load();
        let right = left * (1.0 - state.offer_blend);
        let mut shapes = [Shape::Loose; 2];
        let hands = [(rig.left_palm, left), (rig.right_palm, right)];
        for (k, (palm, held)) in hands.into_iter().enumerate() {
            let Some(arm) = &bearing(burden.load).arms[k] else {
                continue;
            };
            turn(palm, Quat::IDENTITY.slerp(arm.wrist, held), &mut parts);
            if held > 0.6 {
                shapes[k] = Shape::Shut;
            }
        }
        give_shape(shapes, rig, &mut palms);
        if burden.thing.is_none() && burden.old.is_none() && left == 0.0 {
            commands.entity(root).try_remove::<Burden>();
        }
    }
}

/// Lets down what has been put down.
fn sink(time: Res<Time>, mut laid: Query<(&Laid, &mut Transform)>) {
    let now = time.elapsed_secs_f64();
    for (laid, mut at) in &mut laid {
        let part = ((now - laid.since) / PUT_DOWN_S) as f32;
        at.set_if_neq(between(laid.from, laid.to, smoothstep(0.0, 1.0, part)));
    }
}

fn between(a: Transform, b: Transform, part: f32) -> Transform {
    if part >= 1.0 {
        return b;
    }
    Transform {
        translation: a.translation.lerp(b.translation, part),
        rotation: a.rotation.slerp(b.rotation, part),
        scale: a.scale.lerp(b.scale, part),
    }
}

// ------------------------------------------------------------------ the stance

/// How somebody goes with a load on them.
struct Bearing {
    /// What the left arm does and the right one, if it has to.
    arms: [Option<Held>; 2],
    /// How far they lean forwards, and to the left.
    lean: f32,
    aslant: f32,
    /// How much of that the head makes up for.
    head: f32,
}

/// The joints of an arm, away from how they hang.
struct Held {
    upper: Quat,
    fore: Quat,
    wrist: Quat,
}

fn bearing(load: Load) -> &'static Bearing {
    static ALL: LazyLock<[Bearing; 3]> =
        LazyLock::new(|| [Load::Plank, Load::Sack, Load::Yoke].map(Bearing::of));
    &ALL[load as usize]
}

/// A hand round something at this place on the chest, which way the thumb is, and where the elbow
/// goes for the right arm. The left one is its mirror.
type Grip = (Vec3, Vec3, Vec3);

fn grips(load: Load) -> [Option<Grip>; 2] {
    match load {
        // Round the outer edge, with the fingers on top.
        Load::Plank => {
            let it = sits(load);
            let edge = it.transform_point(vec3(-0.083, 0.0, -0.25));
            [
                Some((edge, it.rotation * Vec3::Z, vec3(0.3, -1.0, -0.4))),
                None,
            ]
        }
        // One hand over the other, with the thumbs up.
        Load::Sack => {
            let [high, low] = NECK;
            let up = high - low;
            [
                Some((low, up, vec3(1.0, -0.7, 0.1))),
                Some((high, up, vec3(1.1, -0.5, -0.3))),
            ]
        }
        // On the ropes, to keep the pails from swinging.
        Load::Yoke => {
            let [top, crown] = ROPE;
            let at = crown.lerp(top, 0.57);
            let hand = |side: f32| {
                let mirror = vec3(side, 1.0, 1.0);
                Some((at * mirror, (top - crown) * mirror, vec3(0.3, -1.0, 0.3)))
            };
            [hand(-1.0), hand(1.0)]
        }
    }
}

impl Bearing {
    fn of(load: Load) -> Self {
        let grips = grips(load);
        let arms = std::array::from_fn(|k| {
            let (at, thumb, elbow) = grips[k]?;
            let side = [-1.0, 1.0][k];
            let shoulder = LEFT_SHOULDER * vec3(-side, 1.0, 1.0);
            let arm = Arm::grasp(side, at - shoulder, thumb.normalize(), elbow);
            Some(Held {
                upper: Quat::from_rotation_z(-side * ARM_HANG_TILT_RAD) * arm.upper,
                fore: Quat::from_rotation_x(-ELBOW_BEND_RAD) * arm.fore,
                wrist: (arm.upper * arm.fore).inverse() * arm.hand,
            })
        });
        let (lean, aslant, head) = match load {
            Load::Plank => (PLANKS_LEAN_RAD, -0.04, 0.0),
            Load::Sack => (0.38, -0.05, 0.6),
            Load::Yoke => (YOKE_LEAN_RAD, 0.0, 0.5),
        };
        Self {
            arms,
            lean,
            aslant,
            head,
        }
    }
}

/// The left arm of whoever bears this, upper arm and forearm.
pub(super) fn left_arm(load: Load) -> (Quat, Quat) {
    let arm = bearing(load).arms[0].as_ref();
    arm.map_or((Quat::IDENTITY, Quat::IDENTITY), |arm| {
        (arm.upper, arm.fore)
    })
}

/// Lays the stance over a pose, as far as it has come. `right` is how far the right hand is on it, for
/// they may hold something out with that, and `gaze` how far they look at something.
pub(super) fn bear(pose: &mut PoseDeltas, load: Load, weight: f32, right: f32, gaze: f32) {
    let bearing = bearing(load);
    for (arm, upper, fore, weight) in [
        (
            &bearing.arms[0],
            &mut pose.left_upper_arm,
            &mut pose.left_forearm,
            weight,
        ),
        (
            &bearing.arms[1],
            &mut pose.right_upper_arm,
            &mut pose.right_forearm,
            right,
        ),
    ] {
        if let Some(arm) = arm {
            upper.blend_over(JointDelta::from_rotation(arm.upper), weight);
            fore.blend_over(JointDelta::from_rotation(arm.fore), weight);
        }
    }
    let bow = Quat::from_rotation_z(bearing.aslant * weight)
        * Quat::from_rotation_x(-bearing.lean * weight);
    pose.torso.rotation *= bow;
    // They look ahead from under it, and straight at whoever they look at.
    let up = bearing.lean * (bearing.head + (1.0 - bearing.head) * gaze) * weight;
    pose.head.rotation = Quat::from_rotation_x(up) * pose.head.rotation;
}

/// How far it is up on them so long after they took it up. The hands are on it when it is there.
pub(super) fn risen(age: f64) -> f32 {
    smoothstep(0.25, 1.0, (age / TAKE_UP_S) as f32)
}

/// Bends the back of whoever has just taken something up or put it down, this far at the most.
pub(super) fn stoop(pose: &mut PoseDeltas, age: f64, most: f32) {
    if (0.0..STOOP_S).contains(&age) {
        let bent = most * (PI * (age / STOOP_S) as f32).sin().powi(2);
        pose.torso.rotation *= Quat::from_rotation_x(-bent);
        pose.head.rotation = Quat::from_rotation_x(0.4 * bent) * pose.head.rotation;
    }
}
