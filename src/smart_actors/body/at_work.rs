//! Those who work in the open houses, with their hands at it (`features/folket_arbetar.md`). The
//! round says who is at what, and where that lies. Here is how it looks, for those who are near.
//!
//! The tools are no items. They lie at the work for as long as whoever uses them is there, and
//! nobody can take, sell or ask for one. `scripts/figures/hand.py` has the hand that is shut
//! round them.

use super::*;
use crate::{
    ground::City,
    smart_actors::{
        SmartActorSet, hands::ItemPropAssets, local_engine::LocalEngine, model::actor_id_from_sim,
    },
};
use bevy::{light::NotShadowCaster, math::Affine3A};
use cathedral_sim::round::at_work::{Craft, Place};
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// So long the hands take to get to the work, and to let it be.
const COME_S: f32 = 1.0;
const GO_S: f32 = 0.32;
/// A hot iron is laid down and not thrown.
const LAY_DOWN_S: f32 = 0.50;
/// Whoever is spoken to looks up before the hands are done.
const LOOK_UP_S: f32 = 0.20;
/// The round is asked every so many frames.
const FRAMES: u32 = 6;
/// So far the wrist goes from the shoulder before the back bends after it. The arm is 56 cm, and
/// not quite all of that is used, or the elbow would snap straight.
const STRETCH_M: f32 = 0.535;
const ARM_M: f32 = 0.556;
/// The middle of a shaft in a hand that is shut round it, from the wrist, with the thumb outwards.
pub(super) const SHAFT: Vec3 = Vec3::new(0.0, -0.074, -0.024);
/// What a flat hand rests on, and how far its wrist is raised.
const FINGERTIPS: Vec3 = Vec3::new(0.0, -0.160, -0.021);
const RAISED_RAD: f32 = 0.14;

/// Who is at something. They have put away what they carry.
#[derive(Resource, Default, PartialEq)]
pub(in crate::smart_actors) struct AtWork(pub(in crate::smart_actors) HashSet<ActorId>);

/// Somebody at their place of work.
#[derive(Component)]
pub(crate) struct Worker {
    place: &'static Place,
    /// Where it lies, if they have anything to do here.
    work: Option<Work>,
    /// Whether they have turned to it and nothing keeps them from it.
    busy: bool,
    /// How far the hands have come, from 0 to 1, and the eyes.
    reach: f32,
    heed: f32,
    /// How far the tool has come from where it lay into its movement.
    held: f32,
    /// When the hands set out.
    since: f64,
    /// How much further down than others they lean, to have their hands there.
    further: f32,
    /// The place of work as the body had it when it last stood there and looked at it.
    seen: Affine3A,
    /// How the wrists were turned last.
    wrists: [Quat; 2],
    shapes: [Shape; 2],
    tool: Option<Entity>,
}

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<AtWork>();
    if at_rest() {
        return;
    }
    app.add_observer(clear_away).add_systems(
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn follow_round(
    mut commands: Commands,
    mut frame: Local<u32>,
    time: Res<Time>,
    engine: NonSend<LocalEngine>,
    assets: Res<ItemPropAssets>,
    city: Option<Res<City>>,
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
        let partner = engine.partner(time.elapsed_secs_f64());
        let these = round.busy(world, partner).into_iter();
        busy.extend(these.map(|(id, _)| actor_id_from_sim(&id)));
    }
    // Nobody has their own things back before they have let go of the work.
    let crafts = here.iter().filter(|(_, place)| is_known(place.craft));
    let still = workers.iter().filter(|(.., worker)| worker.active());
    let all = crafts.map(|(id, _)| id).chain(still.map(|(_, id, _)| id));
    let all = AtWork(all.cloned().collect());
    at_work.set_if_neq(all);

    for (root, id, mut worker) in &mut workers {
        let place = here.remove(id);
        let stays = place.is_some_and(|place| std::ptr::eq(place, worker.place));
        let at_it = stays && busy.contains(id);
        if worker.busy != at_it {
            worker.busy = at_it;
        }
        // The hands let go of it first.
        if !stays && !worker.active() {
            commands.entity(root).try_remove::<Worker>();
        }
    }
    if here.is_empty() {
        return;
    }
    let city = city.map_or(City::Level, |city| *city);
    for (root, id, transform) in &standing {
        if let Some(place) = here.get(id) {
            let worker = Worker::at(place, city, busy.contains(id));
            worker.begin(&mut commands, &assets, root, transform);
        }
    }
}

/// What they worked with goes when they do.
fn clear_away(gone: On<Remove, Worker>, workers: Query<&Worker>, mut commands: Commands) {
    if let Some(tool) = workers.get(gone.entity).ok().and_then(|w| w.tool) {
        commands.entity(tool).try_despawn();
    }
}

/// The place itself, as high as whoever stands there. Whoever turns to the player leaves the work
/// where it is.
fn frame_of(place: &Place, root: &Transform) -> Transform {
    let at = place.at.as_vec3();
    Transform::from_xyz(at.x, root.translation.y, at.z)
        .with_rotation(Quat::from_rotation_y(place.yaw() as f32))
}

// ------------------------------------------------------------------ the movements

/// Where the work lies from the hips of a grown person: ahead, up and to the right. The hands go
/// so far out over a cloth.
#[derive(Clone, Copy)]
struct Work {
    ahead: f32,
    up: f32,
    aside: f32,
    spread: f32,
}

/// Where the cloth of each of them lies on their table, for a bench only tells of its middle: how
/// far to the right, how far out the hands go on it, how far ahead, and how high over the feet.
/// Measured on the model of the halls.
fn cloth_of(who: &str) -> Option<[f32; 4]> {
    Some(match who {
        "e1skl" => [0.15, 0.17, 0.64, 0.96],
        "e2rhs" => [-0.22, 0.17, 0.62, 0.99],
        "p002l" => [0.0, 0.17, 0.54, 0.82],
        "p0068" => [-0.15, 0.15, 0.55, 1.13],
        "p0069" => [-0.05, 0.08, 0.57, 1.16],
        "p006a" => [-0.22, 0.12, 0.58, 0.96],
        "p006l" => [0.15, 0.17, 0.54, 0.84],
        "p006h" => [-0.05, 0.17, 0.52, 0.84],
        // Those with shears have rolls in the way, and the cloth in folds to the left of them.
        "p006d" => [-0.30, 0.0, 0.53, 0.96],
        "p006j" => [-0.30, 0.0, 0.60, 0.98],
        _ => return None,
    })
}

impl Work {
    fn of(place: &Place, city: City) -> Option<Self> {
        let bench = place.bench?;
        let middle = [0.0, 0.0, bench.ahead as f32, bench.high as f32];
        let [aside, spread, ahead, high] = cloth_of(place.who).unwrap_or(middle);
        // A table in the street is as high as the slope makes it.
        let slope = match city {
            _ if place.is_dry() => 0.0,
            City::Level => -0.03,
            City::Terraces => 0.025,
        };
        Some(Self {
            ahead,
            up: high + slope + GROUND_Y,
            aside,
            spread,
        })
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

/// How a hand is modelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Loose,
    Flat,
    Shut,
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
    /// How far the head is bowed on the chest, and turned to the left.
    head: f32,
    look: f32,
}

/// A tool with its tip here, that points this way.
fn pointing(tip: Vec3, way: Vec3) -> Transform {
    Transform::from_translation(tip)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, -way.normalize()))
}

/// How the tool lies when nobody has a hand on it: in the coals with its end on the edge of the
/// hearth, on the table to the right, or on the cloth.
fn laid(craft: Craft, work: Work) -> Transform {
    let (tip, way) = match craft {
        Craft::Fire => {
            let Work { ahead, up, .. } = work.within(0.88, 0.92);
            (
                vec3(-0.10, up + 0.03, -ahead - 0.12),
                vec3(-0.55, 0.0, -0.83),
            )
        }
        Craft::Glass => {
            let Work { ahead, up, .. } = work.within(0.47, 0.60);
            (
                vec3(0.10, up + 0.014, -ahead - 0.05),
                vec3(-0.97, 0.0, -0.24),
            )
        }
        _ => {
            let tip = vec3(work.aside - 0.14, work.up + 0.014, -work.ahead - 0.08);
            (tip, vec3(-0.97, 0.0, -0.24))
        }
    };
    pointing(tip, way)
}

fn moment(craft: Craft, work: Work, t: f32) -> Moment {
    match craft {
        Craft::Fire => fire(work.within(0.88, 0.92), t),
        Craft::Glass => glass(work.within(0.0, 0.60), t),
        Craft::Shears => shears(work, t),
        craft => cloth(work, t, craft == Craft::Linen),
    }
}

/// The iron lies in the coals and is turned a little, comes out to be looked at and goes in again.
fn fire(Work { ahead, up, .. }: Work, t: f32) -> Moment {
    let u = (t / 13.0).fract();
    let out = smoothstep(0.62, 0.72, u) * (1.0 - smoothstep(0.90, 1.0, u));
    let stirs = 0.015 * (t * 1.3).sin() * (1.0 - out);
    let tip = vec3(
        -0.02,
        up + 0.065 + stirs + 0.155 * out,
        -ahead + 0.04 + 0.23 * out,
    );
    // From a low hearth it comes up to where the hand by the hip can have it.
    let low = (-0.07 - up).max(0.0);
    let end = vec3(
        0.27,
        up + 0.03 + (low - 0.02) * out,
        -ahead + 0.81 + 0.10 * out,
    );
    let mut tool = pointing(tip, tip - end);
    tool.rotation *= Quat::from_rotation_y(0.9 * (t * 0.5).sin());
    Moment {
        tool,
        hands: [
            // Over it, with the thumb towards them.
            Hold::Tool {
                along: 0.50,
                thumb: -1.0,
            },
            // Beside the hip, with the thumb forwards.
            Hold::Tool {
                along: 0.80,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.7, -1.0, 0.1), vec3(0.9, -0.7, 0.7)],
        // And they bend further down to it.
        lean: 0.25 + 1.6 * low - 0.05 * out,
        twist: -0.42,
        head: 0.40,
        look: 0.50,
    }
}

/// The left hand holds the pane, and the right one draws the iron over it, four times. Then they
/// lift it and look.
fn glass(Work { ahead, up, .. }: Work, t: f32) -> Moment {
    /// Where each line is drawn, and from where the next round begins.
    const LINES: [f32; 6] = [0.02, 0.07, 0.04, 0.09, 0.02, 0.02];
    let v = t % 13.0;
    let nr = ((v / 2.6) as usize).min(4);
    let u = if nr < 4 { (v / 2.6).fract() } else { 0.0 };
    let drawn = smoothstep(0.0, 0.62, u) - smoothstep(0.70, 1.0, u);
    let lift = 0.035 * (PI * ((u - 0.62) / 0.38).clamp(0.0, 1.0)).sin();
    let on = smoothstep(0.66, 0.98, u);
    let line = LINES[nr] + (LINES[nr + 1] - LINES[nr]) * on;
    let looks = smoothstep(10.4, 11.2, v) * (1.0 - smoothstep(12.2, 13.0, v));
    let tip = vec3(
        line + 0.10 * looks,
        up + 0.006 + lift + 0.05 * looks,
        -ahead - 0.10 + 0.10 * drawn,
    );
    Moment {
        tool: pointing(tip, vec3(-0.72, -0.68, 0.05)),
        hands: [
            Hold::Flat {
                at: vec3(-0.04, up + 0.004, -ahead - 0.03),
                fingers: vec3(0.25, 0.0, -1.0),
            },
            Hold::Tool {
                along: 0.17,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(1.0, -0.6, 0.3), vec3(1.0, -0.4, 0.3)],
        lean: 0.33 - 0.07 * looks,
        twist: 0.0,
        head: 0.60,
        look: 0.0,
    }
}

/// The left hand holds the cloth, and the right one cuts its way along. Then the left one smooths
/// it.
fn shears(work: Work, t: f32) -> Moment {
    let Work {
        ahead, up, aside, ..
    } = work;
    let v = t % 8.0;
    let on = smoothstep(0.0, 5.2, v) - smoothstep(6.9, 8.0, v);
    // Every snip is a small push.
    let snip = 0.006 * (t * 5.0).sin() * (1.0 - smoothstep(5.0, 5.4, v));
    let smooths = smoothstep(5.4, 6.0, v) * (1.0 - smoothstep(6.6, 7.2, v));
    let tip = vec3(
        aside + 0.05 - 0.09 * on + snip,
        up + 0.03,
        -ahead - 0.03 - 0.03 * on,
    );
    // Whoever has it beside them turns to it, and the hands with them.
    let turned = Quat::from_rotation_y(-1.6 * aside);
    Moment {
        tool: pointing(tip, turned * vec3(-0.95, -0.20, -0.05)),
        hands: [
            Hold::Flat {
                at: vec3(aside - 0.15 - 0.05 * smooths, up + 0.004, -ahead),
                fingers: turned * vec3(0.45, 0.0, -0.9),
            },
            Hold::Tool {
                along: 0.19,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.9, -0.8, 0.3), vec3(1.0, -0.45, 0.5)],
        lean: 0.34,
        twist: -0.10 - 1.5 * aside,
        head: 0.60,
        look: 0.08,
    }
}

/// Both hands go over the cloth from the middle outwards and come back over it, three times, and
/// then they rest. Whoever has a weak left arm lets that one lie.
fn cloth(work: Work, t: f32, right_alone: bool) -> Moment {
    let Work {
        ahead,
        up,
        aside,
        spread,
    } = work;
    let v = t % 18.1;
    let stroke = |late: f32| {
        let v = (v - late).max(0.0);
        let u = if v < 15.6 { (v / 5.2).fract() } else { 0.0 };
        let out = smoothstep(0.0, 0.55, u) - smoothstep(0.60, 0.92, u);
        let lift = 0.025 * (PI * ((u - 0.60) / 0.32).clamp(0.0, 1.0)).sin();
        [out, lift]
    };
    let turned = Quat::from_rotation_y(-0.8 * aside);
    let hand = |side: f32, [out, lift]: [f32; 2]| Hold::Flat {
        at: vec3(
            aside + side * (0.07 + spread * out),
            up + 0.004 + lift,
            -ahead + 0.02 + 0.02 * out,
        ),
        fingers: turned * vec3(-0.25 * side, 0.0, -1.0),
    };
    let left = if right_alone { [0.0; 2] } else { stroke(0.0) };
    Moment {
        tool: Transform::IDENTITY,
        hands: [hand(-1.0, left), hand(1.0, stroke(0.15))],
        elbows: [vec3(1.0, -0.6, 0.3); 2],
        // Upright where the pile is high.
        lean: (0.33 - 1.3 * (up - 0.05).max(0.0)).max(0.05),
        twist: -0.8 * aside,
        head: 0.52,
        look: 0.0,
    }
}

// ------------------------------------------------------------------ the arms

/// The upper arm and the hand as the chest has them, and the forearm as the upper arm has it.
struct Arm {
    upper: Quat,
    fore: Quat,
    hand: Quat,
    /// From the shoulder to the wrist, if the arm were long enough.
    stretch: f32,
}

impl Arm {
    /// The left side is -1 and the right one 1. `wrist` counts from the shoulder.
    fn to(side: f32, wrist: Vec3, elbow: Vec3, hand: Quat) -> Self {
        let pole = elbow * vec3(side, 1.0, 1.0);
        let near = wrist.clamp_length_max(ARM_M);
        let [upper, fore] = seated::reach_for_work(pole, near, FOREARM_LENGTH);
        Self {
            upper,
            fore,
            hand,
            stretch: wrist.length(),
        }
    }

    /// Shut round a shaft that runs through `at`, towards the thumb. The hand turns round it until
    /// the wrist is as straight as it can be. That depends on the arm and the arm on the wrist, so
    /// it takes a few rounds.
    fn grasp(side: f32, at: Vec3, shaft: Vec3, elbow: Vec3) -> Self {
        let thumb = shaft * side;
        let along = |fore: Vec3| {
            let back = -(fore - shaft * fore.dot(shaft)).normalize();
            let hand = Quat::from_mat3(&Mat3::from_cols(thumb, back, thumb.cross(back)));
            Self::to(side, at - hand * SHAFT, elbow, hand)
        };
        let mut arm = along(at.normalize());
        for _ in 0..3 {
            arm = along(arm.upper * arm.fore * Vec3::NEG_Y);
        }
        arm
    }

    /// The fingertips on `at`, with the back of the hand up.
    fn rest_on(side: f32, at: Vec3, up: Vec3, fingers: Vec3, elbow: Vec3) -> Self {
        let flat = (fingers - up * fingers.dot(up)).normalize();
        let (sin, cos) = RAISED_RAD.sin_cos();
        let (fingers, up) = (flat * cos - up * sin, up * cos + flat * sin);
        let across = (-fingers).cross(up);
        let hand = Quat::from_mat3(&Mat3::from_cols(across, -fingers, up));
        Self::to(side, at - hand * FINGERTIPS, elbow, hand)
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

fn give_shape(shapes: [Shape; 2], rig: &BodyRig, palms: &mut needle::Palms) {
    let assets = &palms.assets;
    let loose = [&assets.left_hand_mesh, &assets.right_hand_mesh];
    for (k, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
        let Ok(mut mesh) = palms.meshes.get_mut(palm) else {
            continue;
        };
        let (flat, shut) = (&assets.flat_hands[k], &assets.shut_hands[k]);
        let wanted = match shapes[k] {
            Shape::Flat => flat,
            Shape::Shut => shut,
            Shape::Loose if mesh.0 == *flat || mesh.0 == *shut => loose[k],
            // A fist round a knife of their own, and the plain hand of those further off.
            Shape::Loose => continue,
        };
        if mesh.0 != *wanted {
            mesh.0.clone_from(wanted);
        }
    }
}

impl Worker {
    fn at(place: &'static Place, city: City, busy: bool) -> Self {
        Self {
            place,
            work: Work::of(place, city).filter(|_| is_known(place.craft)),
            busy,
            reach: 0.0,
            heed: 0.0,
            held: 0.0,
            since: 0.0,
            further: 0.0,
            seen: Affine3A::IDENTITY,
            wrists: [Quat::IDENTITY; 2],
            shapes: [Shape::Loose; 2],
            tool: None,
        }
    }

    /// Somebody has come to their place. What they need lies there.
    fn begin(
        mut self,
        commands: &mut Commands,
        assets: &ItemPropAssets,
        root: Entity,
        transform: &Transform,
    ) {
        self.tool = tool(self.place.craft).zip(self.work).map(|(key, work)| {
            let tool = (
                Name::new("Tool at the work"),
                Mesh3d(assets.model(key)),
                MeshMaterial3d(assets.painted.clone()),
                frame_of(self.place, transform) * laid(self.place.craft, work),
                crowd_fade(),
                NotShadowCaster,
            );
            commands.spawn(tool).id()
        });
        commands.entity(root).try_insert(self);
    }

    pub(super) fn active(&self) -> bool {
        self.reach > 0.0
    }

    /// How far the hands are at it, from 0 to 1.
    pub(super) fn reach(&self) -> f32 {
        self.reach
    }

    /// Whether they have come for this and will have their hands at it as soon as they can.
    pub(super) fn wants(&self) -> bool {
        self.busy && self.work.is_some()
    }

    /// Whether they only stand here: they wait, read, or receive people.
    pub(super) fn waits(&self) -> bool {
        self.place.craft == Craft::Idle
    }

    /// The round is not asked in every frame, and they may have turned since.
    fn faces(&self, root: &Transform) -> bool {
        let way = Quat::from_rotation_y(self.place.yaw() as f32) * Vec3::NEG_Z;
        root.forward().dot(way) > 0.998
    }

    /// Nobody keeps time with their neighbour.
    fn time(&self, now: f64, seed: u32) -> f32 {
        let pace = f64::from(0.90 + 0.20 * hash01(seed, 45));
        ((now - self.since + 1.7 * f64::from(seed % 977)) * pace) as f32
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
        (self.reach, self.heed, self.held) = (0.0, 0.0, 0.0);
        for palm in [rig.left_palm, rig.right_palm] {
            turn(palm, Quat::IDENTITY, parts);
        }
        self.shapes = [Shape::Loose; 2];
        give_shape(self.shapes, rig, palms);
        if let Some(work) = self.work {
            self.lay(laid(self.place.craft, work), root, parts);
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

    /// Hands, eyes and tool, a step further on their way there or back.
    fn step(&mut self, goes: bool, now: f64, dt: f32) {
        if goes {
            if !self.active() {
                self.since = now;
                self.wrists = [Quat::IDENTITY; 2];
            }
            self.reach = (self.reach + dt / COME_S).min(1.0);
            self.heed = (self.heed + dt / COME_S).min(1.0);
            // They have a hand on it before it moves.
            self.held = self.held.max((self.reach - 0.55) / 0.45);
        } else {
            let hot = self.place.craft == Craft::Fire;
            let go = if hot { LAY_DOWN_S } else { GO_S };
            self.reach = (self.reach - dt / go).max(0.0);
            self.heed = (self.heed - dt / LOOK_UP_S).max(0.0);
            // It lies there before they have let go.
            self.held = (self.held - dt / (0.7 * go)).max(0.0);
        }
    }

    /// Lays the work over a pose. `free` is whether nothing else has the hands, and `folded`
    /// whether they come from a stance that has just turned them.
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
        folded: bool,
        now: f64,
        dt: f32,
        seed: u32,
    ) {
        let Some(place) = self.work else {
            return;
        };
        let was_active = self.active();
        self.step(free && self.wants() && self.faces(root), now, dt);
        if !self.active() {
            if was_active {
                self.let_go(root, rig, palms, parts);
            }
            return;
        }
        let w = smoothstep(0.0, 1.0, self.reach);
        let t = self.time(now, seed);
        let work = moment(self.place.craft, place, t);
        let held = smoothstep(0.0, 1.0, self.held);
        let from = laid(self.place.craft, place);
        let tool = Transform {
            translation: from.translation.lerp(work.tool.translation, held),
            rotation: from.rotation.slerp(work.tool.rotation, held),
            ..from
        };
        self.lay(tool, root, parts);

        let breath = 0.010 * (t * 1.5).sin();
        // An iron lies further off than it is held.
        let hot = self.place.craft == Craft::Fire;
        let after_it = if hot { 0.6 * (w - held).max(0.0) } else { 0.0 };
        let lean = work.lean + self.further + breath + after_it;
        let bow = Quat::from_rotation_y(work.twist) * Quat::from_rotation_x(-lean);
        pose.torso.blend_over(JointDelta::from_rotation(bow), w);
        // Whose back goes further down has the head less bowed on it.
        let bowed = (work.head - 0.6 * (self.further + after_it)).max(0.2);
        let head = Quat::from_rotation_x(-bowed) * Quat::from_rotation_y(work.look);
        let heed = smoothstep(0.0, 1.0, self.heed);
        pose.head.blend_over(JointDelta::from_rotation(head), heed);

        // From the place of work to the chest, whoever's it is and however they stand.
        let mut hips = pose.pelvis;
        hips.translation *= rest.pelvis.scale.y;
        let hips = hips.over(&rest.pelvis).compute_affine();
        let body = root.compute_affine();
        let chest = body * hips * pose.torso.over(&rest.torso).compute_affine();
        // Whoever turns their back on it or walks away has their hands with them.
        let there = frame_of(self.place, root);
        if root.forward().dot(there.rotation * Vec3::NEG_Z) > 0.7
            && root.translation.distance(there.translation) < 0.25
        {
            self.seen = body.inverse() * there.compute_affine();
        }
        let to_chest = chest.inverse() * body * self.seen;
        let way = |way: Vec3| to_chest.transform_vector3(way).normalize();
        // Not every chest is as broad as it is deep, and a table is level all the same.
        let up = Vec3::from(chest.matrix3.transpose() * Vec3A::Y).normalize();

        let mut stretch = 0.0_f32;
        let mut shapes = [Shape::Loose; 2];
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
                    let at = from_shoulder(tool.transform_point(Vec3::Y * along));
                    let tip = way(tool.rotation * Vec3::NEG_Y);
                    let arm = Arm::grasp(side, at, tip * thumb, work.elbows[k]);
                    // Nobody shuts a hand before it is there.
                    if self.reach > 0.7 && arm.stretch < ARM_M + 0.015 {
                        shapes[k] = Shape::Shut;
                    }
                    arm
                }
                Hold::Flat { at, fingers } => {
                    if self.reach > 0.5 {
                        shapes[k] = Shape::Flat;
                    }
                    Arm::rest_on(side, from_shoulder(at), up, way(fingers), work.elbows[k])
                }
            };
            stretch = stretch.max(arm.stretch);
            let lift = smoothstep(0.0, 0.85, self.reach);
            let joint = |rest: Transform, turn: Quat| {
                JointDelta::from_rotation(rest.rotation.inverse() * turn)
            };
            upper.blend_over(joint(shoulder, arm.upper), lift);
            fore.blend_over(joint(elbow, arm.fore), lift);

            let mut wrist = (arm.upper * arm.fore).inverse() * arm.hand;
            // The same way round all the time, or the hand turns over on its way.
            if wrist.dot(self.wrists[k]) < 0.0 {
                wrist = -wrist;
            }
            self.wrists[k] = wrist;
            let from = match parts.get(palm) {
                Ok(hand) if folded => hand.rotation,
                _ => Quat::IDENTITY,
            };
            let (axis, angle) = (from.inverse() * wrist).to_axis_angle();
            turn(palm, from * Quat::from_axis_angle(axis, angle * w), parts);
        }
        if self.reach == 1.0 {
            let enough = (self.further + (stretch - STRETCH_M) * 2.5).clamp(0.0, 0.45);
            self.further = move_toward(self.further, enough, dt * 0.6);
        }
        if shapes != self.shapes {
            self.shapes = shapes;
            give_shape(shapes, rig, palms);
        }
    }
}
