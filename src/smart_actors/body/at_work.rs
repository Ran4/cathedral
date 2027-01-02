//! Those who work in the open houses, with their hands at it (`features/implemented/folket_arbetar.md`). The
//! round says who is at what, and where that lies. Here is how it looks, for those who are near.
//!
//! The tools are no items. They lie at the work until nobody is there to see them go, and nobody
//! can take, sell or ask for one. `scripts/figures/hand.py` has the hand that is shut
//! round them.

use super::{footing::Way, *};
use crate::{
    ground::City,
    smart_actors::{
        SmartActorSet,
        hands::ItemPropAssets,
        local_engine::LocalEngine,
        model::actor_id_from_sim,
        music::{NowPlaying, Piece},
    },
};
use bevy::{light::NotShadowCaster, math::Affine3A};
use cathedral_sim::{
    evening::shove,
    round::at_work::{Craft, Place, THE_LONG_BOARD},
};
use shoves::Shoving;
use std::sync::OnceLock;

pub(in crate::smart_actors) mod players;
pub(crate) mod shoves;
#[cfg(test)]
mod tests;

/// Somebody as they stand at each of these crafts, at some moments of it, with the chest over it.
#[cfg(test)]
pub(super) fn every_stance(pose: &PoseDeltas, rest: &RestPose) -> Vec<(Craft, PoseDeltas)> {
    let work = Work {
        ahead: 0.55,
        up: 0.03,
        aside: 0.0,
        apart: 0.07,
        spread: 0.15,
        brings: false,
    };
    let crafts = [
        Craft::Fire,
        Craft::Glass,
        Craft::Shears,
        Craft::Cloth,
        Craft::Anvil,
        Craft::Paint,
        Craft::Lean,
        Craft::Stir,
        Craft::Knead,
        Craft::Chop,
        Craft::Scrub,
        Craft::Shove,
    ];
    crafts
        .into_iter()
        .flat_map(|craft| [0.0, 0.5, 2.2, 6.3, 11.0].map(|t| (craft, moment(craft, work, t))))
        .flat_map(|(craft, now)| [(craft, now.stands), (craft, mirrored(now.stands))])
        .map(|(craft, stands)| {
            let mut pose = *pose;
            stands.shift_hips(&mut pose, 1.0);
            stands.plant([0.0; 2], &mut pose, rest, 1.0);
            (craft, pose)
        })
        .collect()
}

/// So long the hands take to get to the work, and to let it be.
const COME_S: f32 = 1.0;
const GO_S: f32 = 0.32;
/// A hot iron is laid down and not thrown.
const LAY_DOWN_S: f32 = 0.50;
/// Whoever is spoken to looks up before the hands are done.
const LOOK_UP_S: f32 = 0.20;
/// Whoever has a spade or a hammer in hand stops, and begins again, in this time.
const REST_S: f32 = 0.9;
/// They stop before they let go of it.
const STOP_S: f32 = 0.3;
/// What nobody uses any more is taken away when the player is so far off.
const OUT_OF_SIGHT_M: f32 = 60.0;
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
/// How far a shoe goes ahead of the ankle, and a little more, for nobody stands with it in the table.
const TOE_M: f32 = 0.200;
/// What an open hand has something lie on: the ball of the thumb and the fingertips.
const PALM: Vec3 = Vec3::new(0.0, -0.100, -0.029);
/// Where the thumb meets the forefinger in a pinching right hand, and which way a pen runs through
/// there to its tip, clear of the root of the thumb.
const NIP: Vec3 = Vec3::new(0.046, -0.104, -0.029);
const PEN: Vec3 = Vec3::new(-0.28, -0.56, -0.78);

/// How thick the cloth is that is brought to a bare table.
pub(in crate::smart_actors) const CLOTH_M: f32 = 0.010;

/// Who is at something. They have put away what they carry.
#[derive(Resource, Default, PartialEq)]
pub(in crate::smart_actors) struct AtWork(pub(in crate::smart_actors) HashSet<ActorId>);

/// Somebody at their place of work.
#[derive(Component)]
pub(crate) struct Worker {
    place: &'static Place,
    /// How high they stood when they came.
    high: f32,
    /// Where it lies, if they have anything to do here.
    work: Option<Work>,
    /// Whether this is still where they are to be.
    stays: bool,
    /// Whether they have turned to it and nothing keeps them from it.
    busy: bool,
    /// How far they have stopped with the tools in their hands, from 0 to 1.
    rests: f32,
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
    tools: [Option<Entity>; 2],
    /// The tune that they played last, or play now.
    piece: Option<Piece>,
    /// What the hand does that has the coin.
    shoves: Shoving,
    /// How many blows have been struck, and whether one of them just now.
    blows: u32,
    rings: bool,
}

/// Where a hammer has just come down on an anvil, and when. `src/soundscape/anvil.rs` lets it be
/// heard. The people of the city do not hear it: a sound of theirs would have somebody answer it.
#[derive(Resource, Default)]
pub(crate) struct Blow(pub(crate) Option<(Vec3, f64)>);

/// Something to work with, and where it is used.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) struct Tool {
    pub key: &'static str,
    /// The place of the work, as the round has it.
    pub at: Vec3,
}

pub(in crate::smart_actors) fn install(app: &mut App) {
    app.init_resource::<AtWork>()
        .init_resource::<Blow>()
        .init_resource::<Shoving>();
    if at_rest() {
        return;
    }
    app.add_systems(
        PostUpdate,
        (
            follow_round
                .before_ignore_deferred(crate::smart_actors::hands::reconcile_hand_props)
                .in_set(SmartActorSet::ReconcileMirror),
            (hand_out_the_notes, shoves::hand_it_out)
                .after_ignore_deferred(crate::smart_actors::music::follow_music)
                .before_ignore_deferred(animate_body_pose),
            tell_of_blows
                .after_ignore_deferred(animate_body_pose)
                .in_set(SmartActorSet::Present),
        ),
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

/// What is at their work, by its name among the models.
pub(super) fn tools(place: &Place) -> [Option<&'static str>; 2] {
    match place.craft {
        Craft::Cloth if brings_cloth(place.who) => [Some("work_cloth"), None],
        Craft::Fire => [Some("work_iron"), None],
        Craft::Glass => [Some("work_cutter"), None],
        Craft::Shears => [Some("work_shears"), None],
        Craft::Dig => [Some("work_spade"), Some("work_clod")],
        Craft::Lean => [Some("work_spade"), None],
        Craft::Anvil => [Some("work_hammer"), Some("work_iron")],
        Craft::Paint => [Some("work_pane"), Some("work_brush")],
        Craft::Stir => [Some("work_paddle"), None],
        Craft::Chop => [Some("work_chopper"), None],
        craft if craft.is_music() => players::tools(craft),
        _ => [None; 2],
    }
}

/// Whether there is a movement for it. Whoever dances does that with the whole body, as others do.
fn is_known(craft: Craft) -> bool {
    !matches!(craft, Craft::Idle | Craft::Dance)
}

/// Whether they keep hold of it when they are spoken to, and turn round with it in their hands.
fn keeps_hold(craft: Craft) -> bool {
    matches!(
        craft,
        Craft::Dig | Craft::Lean | Craft::Anvil | Craft::Paint
    ) || craft.is_music()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn follow_round(
    mut commands: Commands,
    mut frame: Local<u32>,
    time: Res<Time>,
    engine: NonSend<LocalEngine>,
    assets: Res<ItemPropAssets>,
    city: Option<Res<City>>,
    shoving: Res<Shoving>,
    mut at_work: ResMut<AtWork>,
    mut workers: Query<(Entity, &ActorId, &mut Worker)>,
    lying: Query<(Entity, &Tool)>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    standing: Query<(Entity, &ActorId, &Transform), (With<ActorView>, Without<Worker>)>,
) {
    *frame = frame.wrapping_add(1);
    if *frame % FRAMES != 1 {
        return;
    }
    let (mut here, mut busy) = (HashMap::new(), HashSet::new());
    if let Some((round, world)) = engine.round().zip(engine.world()) {
        // Ewart Fitch digs and rests on the same spot, and only one of them is for now.
        let office = world.current_time.map(|time| time.office);
        let all = round.at_work(world).into_iter();
        let all = all.filter(|(_, place)| office.is_some_and(|now| place.hours().contains(&now)));
        here.extend(all.map(|(id, place)| (actor_id_from_sim(&id), place)));
        let talks = engine.kept_from_work(time.elapsed_secs_f64());
        let these = round.busy(world, talks).into_iter();
        busy.extend(these.map(|(id, _)| actor_id_from_sim(&id)));
        // Whoever plays at the long board has come there for that alone.
        if let Some((who, plays)) = shove::at_the_line(world) {
            let id = actor_id_from_sim(who);
            if plays && shoving.is_there() {
                busy.insert(id.clone());
            }
            here.insert(id, &THE_LONG_BOARD);
        }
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
        if (worker.stays, worker.busy) != (stays, at_it) {
            (worker.stays, worker.busy) = (stays, at_it);
        }
        // The hands let go of it first.
        if !stays && !worker.active() {
            commands.entity(root).try_remove::<Worker>();
        }
    }
    // What they used stays there, for whoever comes next or until nobody sees it go.
    let used: HashSet<Entity> = workers
        .iter()
        .flat_map(|(.., w)| w.tools)
        .flatten()
        .collect();
    let left = lying.iter().filter(|(tool, _)| !used.contains(tool));
    let mut left: Vec<(Entity, Tool)> = left.map(|(tool, what)| (tool, *what)).collect();
    if let Ok(eye) = camera.single() {
        left.retain(|(tool, what)| {
            let near = what.at.distance(eye.translation()) <= OUT_OF_SIGHT_M;
            if !near {
                commands.entity(*tool).try_despawn();
            }
            near
        });
    }
    if here.is_empty() {
        return;
    }
    let city = city.map_or(City::Level, |city| *city);
    for (root, id, transform) in &standing {
        if let Some(place) = here.get(id) {
            let worker = Worker::at(place, city, busy.contains(id));
            worker.begin(&mut commands, &assets, root, transform, &left);
        }
    }
}

/// The hands of those who play go by the same notes as what one hears, and so does the boy who
/// dances to them.
fn hand_out_the_notes(
    time: Res<Time>,
    now: Option<Res<NowPlaying>>,
    mut workers: Query<(&ActorId, &mut Worker, &mut BodyPoseState)>,
) {
    let Some(now) = now else {
        return;
    };
    for (id, mut worker, mut pose) in &mut workers {
        if worker.place.craft == Craft::Dance {
            let elapsed = time.elapsed_secs_f64();
            let piece = now.danced_to().filter(|piece| worker.busy && piece.is_on(elapsed));
            let bar = piece.map(|piece| f64::from(piece.score.bar(piece.at(elapsed).1)));
            pose.danced = bar.map(|bar| bar * std::f64::consts::TAU);
            continue;
        }
        let same = |a: &Piece, b: &Piece| (a.tune, a.began, a.cut) == (b.tune, b.began, b.cut);
        if let Some(piece) = now.of(id)
            && worker.place.craft.is_music()
            && worker.piece.as_ref().is_none_or(|had| !same(had, piece))
        {
            worker.piece = Some(piece.clone());
        }
    }
}

fn tell_of_blows(
    time: Res<Time>,
    mut workers: Query<&mut Worker>,
    tools: Query<&Transform, With<Tool>>,
    mut blow: ResMut<Blow>,
) {
    for mut worker in &mut workers {
        if !worker.rings {
            continue;
        }
        worker.rings = false;
        if let Some(hammer) = worker.tools[0].and_then(|tool| tools.get(tool).ok()) {
            blow.0 = Some((hammer.translation, time.elapsed_secs_f64()));
        }
    }
}

/// The place itself, as high as they stood when they came. Whoever turns to the player leaves the
/// work where it is, and so does whoever has gone some way up or down the street from it.
fn frame_of(place: &Place, high: f32) -> Transform {
    let at = place.at.as_vec3();
    Transform::from_xyz(at.x, high, at.z).with_rotation(Quat::from_rotation_y(place.yaw() as f32))
}

// ------------------------------------------------------------------ the movements

/// Where the work lies from the hips of a grown person: ahead, up and to the right. The hands are
/// so far from the middle of a cloth, and go so far out over it.
#[derive(Clone, Copy)]
struct Work {
    ahead: f32,
    up: f32,
    aside: f32,
    apart: f32,
    spread: f32,
    /// Whether the cloth is their own.
    brings: bool,
}

/// Whose table is bare where their hands are. The wares of the hall lie behind that.
fn brings_cloth(who: &str) -> bool {
    matches!(who, "p006h" | "p006l")
}

/// Where the cloth of each of them lies on their table, for a bench only tells of its middle: how
/// far to the right, how far from there the hands begin and how far out they go, how far ahead, how
/// high over the feet, and how much higher in the city that climbs, where the tables go up with the
/// street and the floor in steps. Measured on the model of the halls (`assets/places/drapers.bin`),
/// and to be measured again when other wares are laid out there.
fn cloth_of(who: &str) -> Option<[f32; 6]> {
    Some(match who {
        "e1skl" => [0.15, 0.07, 0.17, 0.64, 0.96, -0.012],
        "e2rhs" => [-0.22, 0.07, 0.17, 0.625, 0.99, 0.052],
        "p002l" => [0.0, 0.07, 0.17, 0.54, 0.82, 0.0],
        "p0068" => [-0.15, 0.07, 0.15, 0.55, 1.13, -0.009],
        // A cap under either hand.
        "p0069" => [-0.10, 0.13, 0.075, 0.70, 1.010, 0.0],
        // Both on one pair of hose.
        "p006a" => [-0.15, 0.05, 0.08, 0.58, 0.888, 0.0],
        "p006l" => [0.17, 0.07, 0.14, 0.54, 0.85, -0.019],
        "p006h" => [-0.05, 0.07, 0.15, 0.52, 0.85, -0.012],
        // Those with shears have rolls in the way, and the cloth in folds to the left of them.
        "p006d" => [-0.30, 0.0, 0.0, 0.53, 0.96, -0.013],
        "p006j" => [-0.30, 0.0, 0.0, 0.60, 0.98, -0.030],
        _ => return None,
    })
}

impl Work {
    fn of(place: &Place, city: City) -> Option<Self> {
        let middle = match place.bench {
            Some(bench) => [0.0, 0.0, 0.0, bench.ahead as f32, bench.high as f32, 0.0],
            // Rohese has it all in her hands, and lays it down on the table of her mother.
            None if place.craft == Craft::Paint => [0.555, 0.0, 0.0, 0.70, 0.8875, 0.065],
            // All that these need they have in their arms.
            None if place.craft.is_music() => [0.0; 6],
            None => return None,
        };
        let [aside, apart, spread, ahead, high, climbs] = cloth_of(place.who).unwrap_or(middle);
        // A table in the street is as high as the slope makes it, and in the level city the floor
        // of the smithy lies over the street that they stand on.
        let slope = match city {
            City::Level if place.craft == Craft::Anvil => 0.035,
            City::Terraces if place.is_dry() || place.craft == Craft::Paint => climbs,
            _ if place.is_dry() => 0.0,
            City::Level => -0.03,
            City::Terraces => 0.025,
        };
        Some(Self {
            ahead,
            up: high + slope + GROUND_Y,
            aside,
            apart,
            spread,
            brings: brings_cloth(place.who),
        })
    }

    /// The cloth that they have brought. It hangs over the edge of the table, just clear of it.
    fn cloth(self) -> [Transform; 2] {
        if !self.brings {
            return [NOTHING; 2];
        }
        let at = vec3(self.aside, self.up - CLOTH_M, -0.55);
        [Transform::from_translation(at), NOTHING]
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
    /// The shaft of one of the tools, so far from its tip. The thumb is towards the tip, or away
    /// from it.
    Tool {
        which: usize,
        along: f32,
        thumb: f32,
    },
    /// The same between the thumb and the forefinger, as a pen is held.
    Pen { which: usize, along: f32 },
    /// The fingertips on what is here, which way that looks, and which way they point.
    Flat { at: Vec3, up: Vec3, fingers: Vec3 },
    /// An open hand under one of the tools: where the palm is on it, and which way the fingers
    /// point. The tool counts from its own middle, with the side that looks up along Z.
    Under {
        which: usize,
        at: Vec3,
        fingers: Vec3,
    },
}

/// How a hand is modelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Loose,
    Flat,
    Shut,
    Pinching,
}

/// One moment of a movement. Everything counts from the hips, to the right, up and back, and the
/// tools from their tips up along the shaft.
struct Moment {
    tools: [Transform; 2],
    hands: [Hold; 2],
    /// Where the elbows go, for the right arm. The left one is its mirror.
    elbows: [Vec3; 2],
    /// Where the feet are, and the hips over them.
    stands: Way,
    lean: f32,
    twist: f32,
    /// How far the head is bowed on the chest, and turned to the left.
    head: f32,
    look: f32,
}

/// How they stand at it: a step apart and with soft knees, for nobody works on stiff legs. The feet stay
/// where they are for as long as they are at it, and the hips go with the work.
fn stance(craft: Craft) -> Way {
    let (hips, tips, feet) = match craft {
        // From straight legs down into the grave.
        Craft::Dig | Craft::Idle => return Way::BY_ITSELF,
        Craft::Fiddle
        | Craft::PipeAndTabor
        | Craft::Gittern
        | Craft::Timbrel
        | Craft::HurdyGurdy
        | Craft::Dance => return players::STANCE,
        // A long step towards the heat, with the other leg to draw back on.
        Craft::Fire => (
            [0.0, -0.026, 0.0],
            0.0,
            [[0.105, 0.120, 0.05], [0.120, -0.120, 0.55]],
        ),
        Craft::Glass => (
            [0.008, -0.030, 0.015],
            0.0,
            [[0.100, 0.050, 0.15], [0.110, -0.050, 0.35]],
        ),
        // Turned to the cloth on the left.
        Craft::Shears => (
            [0.010, -0.032, 0.015],
            0.0,
            [[0.105, -0.060, 0.40], [0.105, 0.070, 0.10]],
        ),
        Craft::Cloth | Craft::Linen => (
            [0.012, -0.028, 0.018],
            0.0,
            [[0.105, 0.065, 0.10], [0.110, -0.075, 0.40]],
        ),
        Craft::Anvil => (
            [0.004, -0.036, 0.0],
            0.0,
            [[0.125, 0.110, 0.05], [0.130, -0.110, 0.60]],
        ),
        // Broad, for the whole body goes round with the paddle and down on the dough.
        Craft::Stir | Craft::Knead | Craft::Chop | Craft::Scrub => (
            [0.004, -0.034, 0.010],
            0.0,
            [[0.125, 0.085, 0.10], [0.130, -0.100, 0.50]],
        ),
        // Both stand on one leg and have the other eased.
        Craft::Paint => (
            [-0.030, -0.014, 0.005],
            -0.050,
            [[0.080, 0.0, 0.15], [0.115, 0.045, 0.50]],
        ),
        // Close to the board, with the weight ready to go from the left to the right.
        Craft::Shove => (
            [0.0, -0.030, 0.0],
            0.0,
            [[0.115, 0.035, 0.30], [0.130, -0.060, 0.45]],
        ),
        Craft::Lean => (
            [0.036, -0.014, 0.0],
            0.060,
            [[0.115, 0.050, 0.50], [0.080, 0.0, 0.20]],
        ),
    };
    Way {
        hips: Vec3::from_array(hips),
        tips,
        leans: 0.0,
        feet: feet.map(Vec3::from_array),
    }
}

/// The same with the hips so much further to the right, up and back.
fn moved(way: Way, [right, up, back]: [f32; 3]) -> Way {
    Way {
        hips: way.hips + vec3(right, up, back),
        ..way
    }
}

/// The same with the other foot ahead.
fn mirrored(way: Way) -> Way {
    Way {
        hips: way.hips * vec3(-1.0, 1.0, 1.0),
        tips: -way.tips,
        leans: -way.leans,
        feet: [way.feet[1], way.feet[0]],
    }
}

/// A tool with its tip here, that points this way.
fn pointing(tip: Vec3, way: Vec3) -> Transform {
    Transform::from_translation(tip)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, -way.normalize()))
}

/// The same with this side of it turned that way, as far as it goes.
fn facing(tip: Vec3, way: Vec3, side: Vec3) -> Transform {
    let shaft = -way.normalize();
    let side = side.reject_from_normalized(shaft).normalize();
    let turned = Mat3::from_cols(shaft.cross(side), shaft, side);
    Transform::from_translation(tip).with_rotation(Quat::from_mat3(&turned))
}

/// A tool that is not there.
const NOTHING: Transform = Transform {
    translation: Vec3::ZERO,
    rotation: Quat::IDENTITY,
    scale: Vec3::ZERO,
};

/// How the tools lie when nobody has a hand on them: in the coals with the end on the edge of the
/// hearth, on the table to the right, on the cloth or on the anvil. A spade stands in the ground.
fn laid(craft: Craft, work: Work) -> [Transform; 2] {
    let (tip, way) = match craft {
        Craft::Dig | Craft::Lean => return leaning(0.0).tools,
        // It stands in what it stirs, and leans on the edge.
        Craft::Stir => return stir(work.within(0.55, 0.75), 0.0).tools,
        Craft::Knead | Craft::Scrub => return [NOTHING; 2],
        // It lies on the board, with its back to the wall.
        Craft::Chop => {
            let tip = vec3(0.10, work.up + 0.012, -work.ahead - 0.12);
            return [facing(tip, vec3(-0.25, 0.0, -1.0), Vec3::Y), NOTHING];
        }
        // It comes with them and goes with them.
        craft if craft.is_music() => return [NOTHING; 2],
        Craft::Cloth | Craft::Linen => return work.cloth(),
        Craft::Paint => {
            let Work {
                aside, up, ahead, ..
            } = work;
            let flat = Quat::from_rotation_y(0.08) * Quat::from_rotation_x(-FRAC_PI_2);
            let pane = vec3(aside, up + 0.0035, -ahead);
            let brush = vec3(aside - 0.09, up + 0.006, -ahead + 0.14);
            return [
                Transform::from_translation(pane).with_rotation(flat),
                pointing(brush, vec3(-0.98, 0.0, 0.17)),
            ];
        }
        Craft::Anvil => {
            let hammer = vec3(0.03, work.up + 0.022, -0.92);
            let iron = vec3(0.49, work.up + 0.012, -0.985);
            return [
                facing(hammer, vec3(-0.45, 0.0, -0.89), vec3(0.89, 0.0, -0.45)),
                pointing(iron, Vec3::X),
            ];
        }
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
    [pointing(tip, way), NOTHING]
}

fn moment(craft: Craft, work: Work, t: f32) -> Moment {
    match craft {
        Craft::Fire => fire(work.within(0.88, 0.92), t),
        Craft::Glass => glass(work.within(0.0, 0.60), t),
        Craft::Shears => shears(work, t),
        Craft::Dig => dig(t),
        Craft::Lean => leaning(t),
        Craft::Anvil => anvil(work, t),
        Craft::Paint => paint(t),
        Craft::Stir => stir(work.within(0.55, 0.75), t),
        Craft::Knead => knead(work.within(0.40, 0.56), t),
        Craft::Chop => chop(work.within(0.42, 0.58), t),
        Craft::Scrub => scrub(work.within(0.42, 0.58), t),
        Craft::Shove => shoves::moment(work, shoves::AT_THE_LINE, t),
        craft => cloth(work, t, craft == Craft::Linen),
    }
}

/// How they stop with the tools in their hands, and how far out these swing on the way, clear of
/// the shoulder.
fn pause(craft: Craft, work: Work, t: f32) -> Option<(Moment, f32)> {
    match craft {
        // On both feet, where they are.
        Craft::Dig => Some((
            Moment {
                stands: stance(craft),
                ..leaning(t)
            },
            0.16,
        )),
        Craft::Anvil => Some((holding(work), 0.0)),
        Craft::Paint => Some((showing(), 0.0)),
        _ => None,
    }
}

impl Moment {
    /// Part of the way to another, which has the same thumbs.
    fn towards(self, other: Self, part: f32, swing: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * part;
        let out = Vec3::NEG_Z * swing * 4.0 * part * (1.0 - part);
        Self {
            tools: both(self.tools, other.tools, part).map(|mut tool| {
                tool.translation += out;
                tool
            }),
            hands: std::array::from_fn(|k| match (self.hands[k], other.hands[k]) {
                (
                    Hold::Tool {
                        which,
                        along: a,
                        thumb,
                    },
                    Hold::Tool { along: b, .. },
                ) => Hold::Tool {
                    which,
                    along: mix(a, b),
                    thumb,
                },
                (Hold::Flat { at, up, fingers }, Hold::Flat { at: b, up: c, fingers: d }) => {
                    Hold::Flat {
                        at: at.lerp(b, part),
                        up: up.lerp(c, part).normalize(),
                        fingers: fingers.lerp(d, part).normalize(),
                    }
                }
                (hold, _) => hold,
            }),
            elbows: std::array::from_fn(|k| self.elbows[k].lerp(other.elbows[k], part)),
            stands: Way {
                hips: self.stands.hips.lerp(other.stands.hips, part),
                tips: mix(self.stands.tips, other.stands.tips),
                leans: 0.0,
                feet: std::array::from_fn(|k| self.stands.feet[k].lerp(other.stands.feet[k], part)),
            },
            lean: mix(self.lean, other.lean),
            twist: mix(self.twist, other.twist),
            head: mix(self.head, other.head),
            look: mix(self.look, other.look),
        }
    }
}

fn between(a: Transform, b: Transform, part: f32) -> Transform {
    Transform {
        translation: a.translation.lerp(b.translation, part),
        rotation: a.rotation.slerp(b.rotation, part),
        scale: a.scale.lerp(b.scale, part),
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
    // Into a hearth at the knees it goes down at a slant, and the hands stay where they can.
    let deep = (low - 0.12).max(0.0);
    let low = low - deep;
    let end = vec3(
        0.27 - 0.09 * deep,
        up + 0.03 + 0.87 * deep + (low - 0.02) * out,
        -ahead + 0.81 + 0.12 * deep + 0.10 * out,
    );
    let mut tool = pointing(tip, tip - end);
    tool.rotation *= Quat::from_rotation_y(0.9 * (t * 0.5).sin());
    Moment {
        tools: [tool, NOTHING],
        hands: [
            // Over it, with the thumb towards them.
            Hold::Tool {
                which: 0,
                along: 0.50 - 0.40 * deep,
                thumb: -1.0,
            },
            // Beside the hip, with the thumb forwards.
            Hold::Tool {
                which: 0,
                along: 0.80 + 0.30 * deep,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.7, -1.0, 0.1), vec3(0.9 + 2.5 * deep, -0.7 + 1.4 * deep, 0.7 - 1.5 * deep)],
        // They go in after it and come back with it.
        stands: moved(
            stance(Craft::Fire),
            [
                0.0,
                0.006 * out - 0.25 * low - 0.17 * deep,
                0.018 * out - 0.008 + 0.3 * stirs,
            ],
        ),
        // And they bend further down to it.
        lean: 0.25 + 1.6 * low + 1.2 * deep - 0.05 * out,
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
        tools: [pointing(tip, vec3(-0.72, -0.68, 0.05)), NOTHING],
        hands: [
            Hold::Flat {
                at: vec3(-0.04, up + 0.004, -ahead - 0.03),
                up: Vec3::Y,
                fingers: vec3(0.25, 0.0, -1.0),
            },
            Hold::Tool {
                which: 0,
                along: 0.17,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(1.0, -0.6, 0.3), vec3(1.0, -0.4, 0.3)],
        // Back with the line that they draw, and up to look at it.
        stands: moved(
            stance(Craft::Glass),
            [0.0, 0.014 * looks, 0.020 * drawn - 0.010],
        ),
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
        tools: [pointing(tip, turned * vec3(-0.95, -0.20, -0.05)), NOTHING],
        hands: [
            Hold::Flat {
                at: vec3(aside - 0.15 - 0.05 * smooths, up + 0.004, -ahead),
                up: Vec3::Y,
                fingers: turned * vec3(0.45, 0.0, -0.9),
            },
            Hold::Tool {
                which: 0,
                along: 0.19,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(0.9, -0.8, 0.3), vec3(1.0, -0.45, 0.5)],
        // Along with the cut.
        stands: moved(
            stance(Craft::Shears),
            [0.012 - 0.034 * on, 0.006 * smooths, 0.0],
        ),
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
        apart,
        spread,
        ..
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
            aside + side * (apart + spread * out),
            up + 0.004 + lift,
            -ahead + 0.02 + 0.02 * out,
        ),
        up: Vec3::Y,
        fingers: turned * vec3(-0.25 * side, 0.0, -1.0),
    };
    let (left, right) = (
        if right_alone { [0.0; 2] } else { stroke(0.0) },
        stroke(0.15),
    );
    let sways = (t * 0.55).sin();
    Moment {
        tools: work.cloth(),
        hands: [hand(-1.0, left), hand(1.0, right)],
        elbows: [vec3(1.0, -0.6, 0.3); 2],
        // Down after the hands, and now more on one leg and now on the other.
        stands: moved(
            stance(Craft::Cloth),
            [0.014 * sways, -0.012 * right[0], -0.014 * right[0]],
        ),
        // Upright where the pile is high.
        lean: (0.33 - 1.3 * (up - 0.05).max(0.0)).max(0.05),
        twist: -0.8 * aside,
        head: 0.52,
        look: 0.0,
    }
}

/// The paddle goes round in the tun, five times and then the other way, and the one who has it
/// goes with it. The hands go the same way as the blade, but not so far.
fn stir(Work { ahead, up, .. }: Work, t: f32) -> Moment {
    const ROUND_S: f32 = 2.9;
    const ROUNDS: f32 = 5.0;
    // It slows down before it turns.
    let v = (t / (ROUNDS * ROUND_S)).rem_euclid(2.0);
    let there = if v < 1.0 { v } else { 2.0 - v };
    let way = TAU * ROUNDS * (there + 0.02 * (TAU * there).sin());
    let (side, out) = (way.sin(), way.cos());
    let tip = vec3(0.15 * side, up - 0.24, -ahead - 0.06 - 0.13 * out);
    // Over a high tun the hands are before the chest, and no higher.
    let high = (up + 0.47).min(0.50);
    // By one that comes up to the ribs they hold it shorter, with the elbows out.
    let tall = smoothstep(0.02, 0.22, up);
    let by = |low: Vec3, tall_: Vec3| low.lerp(tall_, tall);
    let grip = vec3(
        0.045 - 0.095 * tall + 0.085 * side,
        high + 0.05 * tall,
        -0.335 + 0.011 * tall - 0.055 * out,
    );
    Moment {
        tools: [facing(tip, tip - grip, Vec3::Z), NOTHING],
        hands: [
            Hold::Tool {
                which: 0,
                along: 0.54 + 0.02 * tall,
                thumb: -1.0,
            },
            Hold::Tool {
                which: 0,
                along: 0.84 - 0.12 * tall,
                thumb: -1.0,
            },
        ],
        elbows: [
            by(vec3(0.8, -0.9, 0.2), vec3(3.0, -1.46, 2.26)),
            by(vec3(1.0, -0.4, 0.3), vec3(1.85, -0.64, -1.52)),
        ],
        stands: moved(
            stance(Craft::Stir),
            [0.022 * side, -0.004 + 0.006 * out, -0.012 * out],
        ),
        lean: 0.22 + 0.05 * out,
        twist: -0.22 * tall - 0.10 * side,
        head: 0.42,
        look: 0.0,
    }
}

/// The heels of both hands go out into the dough with the weight behind them, and come back with
/// it. After four of those it is turned.
fn knead(Work { ahead, up, aside, .. }: Work, t: f32) -> Moment {
    const PUSH_S: f32 = 1.35;
    let v = t % (5.0 * PUSH_S);
    let u = (v / PUSH_S).fract();
    let turns = v > 4.0 * PUSH_S;
    let out = smoothstep(0.05, 0.45, u) - smoothstep(0.52, 0.95, u);
    let (push, turn) = if turns { (0.0, out) } else { (out, 0.0) };
    let back = (PI * ((u - 0.52) / 0.43).clamp(0.0, 1.0)).sin();
    let hand = |side: f32| Hold::Flat {
        at: vec3(
            aside + side * (0.060 + 0.035 * turn),
            up + 0.004 - 0.020 * push + 0.012 * back,
            -ahead + 0.045 - 0.095 * push - 0.07 * side * turn,
        ),
        up: Vec3::Y,
        fingers: vec3(-0.22 * side, 0.0, -1.0),
    };
    Moment {
        tools: [NOTHING; 2],
        hands: [hand(-1.0), hand(1.0)],
        elbows: [vec3(1.0, -0.5, 0.3); 2],
        stands: moved(
            stance(Craft::Knead),
            [0.012 * turn, -0.010 * push, 0.014 - 0.040 * push],
        ),
        lean: 0.30 + 0.09 * push,
        twist: 0.10 * turn,
        head: 0.50,
        look: 0.0,
    }
}

/// The point of the knife stays on the board, and its heel goes up and down along what the left hand
/// holds. Then the blade pushes it all aside.
fn chop(Work { ahead, up, .. }: Work, t: f32) -> Moment {
    const ROUND_S: f32 = 9.0;
    let v = t % ROUND_S;
    let cuts = smoothstep(0.0, 0.3, v) * (1.0 - smoothstep(6.3, 6.6, v));
    let on = smoothstep(0.2, 6.4, v) - smoothstep(8.2, 9.0, v);
    let heel = cuts * (0.5 - 0.5 * (TAU * 2.1 * v).cos());
    let pushes = (PI * ((v - 6.8) / 1.5).clamp(0.0, 1.0)).sin();
    let side = 0.085 - 0.10 * on;
    let tip = vec3(
        side - 0.05 * pushes,
        up + 0.010,
        -ahead - 0.085 + 0.02 * pushes,
    );
    // It lies across the table, so that the hand can close over it with the arm straight behind.
    let way = vec3(-0.95, -0.10 - 0.26 * heel, -0.35);
    Moment {
        tools: [facing(tip, way, Vec3::X), NOTHING],
        hands: [
            Hold::Flat {
                at: vec3(side - 0.085 - 0.03 * pushes, up + 0.022, -ahead + 0.005),
                up: Vec3::Y,
                fingers: vec3(0.55, 0.0, -0.85),
            },
            Hold::Tool {
                which: 0,
                along: 0.245,
                thumb: 1.0,
            },
        ],
        elbows: [vec3(1.0, -0.6, 0.3), vec3(0.9, -0.7, 0.5)],
        stands: moved(
            stance(Craft::Chop),
            [0.010 - 0.022 * on, -0.002 * heel, -0.004 * pushes],
        ),
        lean: 0.30,
        twist: -0.06,
        head: 0.56,
        look: 0.0,
    }
}

/// Round and round with a fistful of horsetail, a little further on each time, while the other hand
/// keeps the dish from going along. Then it turns the dish.
fn scrub(Work { ahead, up, .. }: Work, t: f32) -> Moment {
    let v = t % 7.0;
    let turns = (PI * ((v - 5.9) / 1.0).clamp(0.0, 1.0)).sin();
    let way = TAU * 1.15 * v.min(5.9);
    let broad = 0.030 + 0.016 * (v * 0.9).sin();
    let (side, out) = (broad * way.cos(), broad * way.sin());
    Moment {
        tools: [NOTHING; 2],
        hands: [
            Hold::Flat {
                at: vec3(-0.115 + 0.03 * turns, up + 0.006, -ahead + 0.02 - 0.03 * turns),
                up: Vec3::Y,
                fingers: vec3(0.40, 0.0, -0.92),
            },
            Hold::Flat {
                at: vec3(
                    0.055 + side,
                    up + 0.010 + 0.02 * turns,
                    -ahead - 0.01 + out,
                ),
                up: Vec3::Y,
                fingers: vec3(-0.30, 0.0, -0.95),
            },
        ],
        elbows: [vec3(1.0, -0.6, 0.3), vec3(1.0, -0.5, 0.3)],
        stands: moved(
            stance(Craft::Scrub),
            [0.10 * side, -0.022, 0.10 * out],
        ),
        lean: 0.34,
        twist: -0.25 * side,
        head: 0.50,
        look: 0.0,
    }
}

/// Both tools part of the way. What there is on one side only stays on the other tool and dwindles.
fn both(a: [Transform; 2], b: [Transform; 2], part: f32) -> [Transform; 2] {
    let first = between(a[0], b[0], part);
    let on_it = |of: [Transform; 2], left: f32| {
        let on = seen_from(&of[0], of[1]);
        first
            * Transform {
                scale: on.scale * left,
                ..on
            }
    };
    let second = match (a[1].scale == Vec3::ZERO, b[1].scale == Vec3::ZERO) {
        (false, true) => on_it(a, 1.0 - part),
        (true, false) => on_it(b, part),
        _ => between(a[1], b[1], part),
    };
    [first, second]
}

/// Down into the grave with bent knees, up with the earth on the blade, and over onto the heap
/// behind it.
fn dig(t: f32) -> Moment {
    /// When, the tip of the blade, the end of the shaft, and how far the knees, the back and the
    /// shoulders go. Found by trying, until neither wrist nor shaft was anywhere it cannot be.
    const KEYS: [(f32, [[f32; 3]; 3]); 7] = [
        (0.00, [[0.02, -1.20, -0.80], [0.07, 0.22, -0.65], DOWN]),
        (
            0.10,
            [
                [0.02, -1.26, -0.84],
                [0.20, 0.14, -0.56],
                [0.19, 0.87, -0.36],
            ],
        ),
        (
            0.38,
            [
                [0.05, -0.62, -1.12],
                [0.24, -0.03, 0.16],
                [0.13, 0.32, -0.22],
            ],
        ),
        (
            0.54,
            [
                [0.05, -0.30, -1.40],
                [0.21, 0.05, -0.07],
                [0.09, 0.37, -0.16],
            ],
        ),
        (
            0.62,
            [
                [0.05, -0.32, -1.38],
                [0.21, 0.05, 0.02],
                [0.05, 0.42, -0.18],
            ],
        ),
        (
            0.80,
            [
                [0.04, -0.70, -1.16],
                [0.21, 0.23, -0.16],
                [0.04, 0.45, -0.34],
            ],
        ),
        (1.00, [[0.02, -1.20, -0.80], [0.07, 0.22, -0.65], DOWN]),
    ];
    const DOWN: [f32; 3] = [0.17, 0.76, -0.35];
    /// The top of the heap, which lies behind the grave.
    const HEAP: Vec3 = Vec3::new(0.0, GROUND_Y + 0.42, -1.95);

    let u = (t / 6.0).fract();
    let next = KEYS.iter().position(|(at, _)| u <= *at).unwrap_or(6).max(1);
    let ((from, a), (to, b)) = (KEYS[next - 1], KEYS[next]);
    let part = smoothstep(from, to, u);
    let [tip, end, body] =
        std::array::from_fn(|i| Vec3::from_array(a[i]).lerp(Vec3::from_array(b[i]), part));
    let [sink, lean, twist] = body.to_array();
    let spade = facing(tip, tip - end, vec3(0.0, 0.6, -1.0));

    // The clod comes up on the blade, flies the last piece and is part of the heap.
    let flies = ((u - 0.56) / 0.09).clamp(0.0, 1.0);
    let on_the_blade = spade.transform_point(vec3(0.0, 0.13, 0.035));
    let clod = Transform {
        translation: on_the_blade.lerp(HEAP, flies) + Vec3::Y * 0.22 * (PI * flies).sin(),
        rotation: spade.rotation * Quat::from_rotation_x(1.4 * flies),
        scale: Vec3::splat(smoothstep(0.08, 0.14, u) * (1.0 - smoothstep(0.70, 0.80, u))),
    };
    Moment {
        tools: [spade, clod],
        hands: [
            Hold::Tool {
                which: 0,
                along: 1.00,
                thumb: -1.0,
            },
            Hold::Tool {
                which: 0,
                along: 1.30,
                thumb: -1.0,
            },
        ],
        elbows: [vec3(0.5, -0.5, -0.1), vec3(1.0, 0.2, 0.2)],
        stands: moved(stance(Craft::Dig), [0.0, -sink, 0.0]),
        lean,
        twist,
        head: 0.35,
        look: -0.5 * twist,
    }
}

/// Both hands on a spade that stands in the ground, one over the other.
fn leaning(t: f32) -> Moment {
    let sways = 0.012 * (t * 0.5).sin();
    let tip = vec3(-0.02, GROUND_Y - 0.04, -0.45);
    let end = vec3(0.04 + sways, 0.45, -0.38);
    let hand = |along| Hold::Tool {
        which: 0,
        along,
        thumb: -1.0,
    };
    Moment {
        tools: [facing(tip, tip - end, vec3(0.0, 0.6, -1.0)), NOTHING],
        hands: [hand(1.20), hand(1.33)],
        elbows: [vec3(0.5, -1.0, 0.2), vec3(0.5, -0.5, -0.1)],
        stands: moved(stance(Craft::Lean), [0.5 * sways, 0.0, 0.0]),
        lean: 0.12 + 0.4 * sways,
        twist: 0.10,
        head: 0.05,
        look: 0.0,
    }
}

/// How long the hammer takes from one blow to the next, how many there are in a row, and how long
/// it is until the next row.
const BLOW_S: f32 = 1.0;
const BLOWS: f32 = 5.0;
const ROUND_S: f32 = 8.0;

/// When in each of them the hammer is down.
const STRIKES_S: f32 = 0.76;

/// How many blows have come down until then.
fn blows_until(t: f32) -> u32 {
    let round = (t / ROUND_S).floor();
    let these = ((t - round * ROUND_S - STRIKES_S) / BLOW_S + 1.0).floor();
    (round * BLOWS + these.clamp(0.0, BLOWS)) as u32
}

/// Five blows on the iron that the left hand holds. Then the hammer sinks to the side, and the iron
/// is lifted and looked at.
fn anvil(Work { up, .. }: Work, t: f32) -> Moment {
    let v = t % ROUND_S;
    let u = if v < BLOWS { v % BLOW_S } else { 0.0 };
    let raised = smoothstep(0.0, 0.55, u) * (1.0 - smoothstep(0.62, STRIKES_S, u));
    // The hammer is out of the way before the iron comes up, and back when it lies there again.
    let looks = smoothstep(5.3, 6.0, v) * (1.0 - smoothstep(6.9, 7.5, v));
    let hangs = smoothstep(4.95, 5.65, v) * (1.0 - smoothstep(7.15, 7.95, v));
    let over = Vec3::Y * 0.08 * (PI * hangs).sin();
    let head = vec3(-0.012, up + 0.092, -0.866).lerp(vec3(0.05, up + 0.48, -0.56), raised);
    // Between him and the edge of the hearth, which is close to his right.
    let head = head.lerp(vec3(0.21, -0.16, -0.48), hangs) + over;
    let hand = vec3(0.21, up + 0.07, -0.51).lerp(vec3(0.24, up + 0.19, -0.47), raised);
    let hand = hand.lerp(vec3(0.27, -0.09, -0.15), hangs) + over;
    let tip = vec3(
        -0.02 * looks,
        up + 0.018 + 0.17 * looks,
        -0.90 + 0.16 * looks,
    );
    let end = vec3(-0.24, up + 0.10 + 0.02 * looks, -0.01);
    let twist = 0.19 - 0.06 * raised;
    Moment {
        tools: [facing(head, head - hand, Vec3::Y), pointing(tip, tip - end)],
        hands: [
            Hold::Tool {
                which: 1,
                along: 0.50,
                thumb: -1.0,
            },
            Hold::Tool {
                which: 0,
                along: 0.30,
                thumb: 1.0,
            },
        ],
        elbows: [
            vec3(0.5, 0.2, -0.1),
            vec3(1.0, 0.3, 0.2).lerp(vec3(0.85, -0.10, 0.35), hangs),
        ],
        // Up with the hammer, and down with it into the knees.
        stands: moved(
            stance(Craft::Anvil),
            [
                0.006 * raised.max(hangs),
                0.012 * raised.max(0.6 * hangs),
                0.010 * raised - 0.006,
            ],
        ),
        lean: 0.45 - 0.05 * looks,
        twist,
        head: 0.35,
        look: -0.5 * twist,
    }
}

/// Four strokes along the leaves of a small pane, which lies on the open left hand. Then she looks up
/// at the great one on the easel, two metres before her, to see how it goes on.
fn paint(t: f32) -> Moment {
    /// From where to where on the pane each of them goes.
    const STROKES: [[Vec2; 2]; 4] = [
        [vec2(-0.016, -0.050), vec2(0.040, -0.025)],
        [vec2(-0.009, -0.018), vec2(-0.059, 0.004)],
        [vec2(-0.007, -0.006), vec2(0.053, 0.021)],
        [vec2(0.003, 0.034), vec2(0.051, 0.056)],
    ];
    const STROKE_S: f32 = 2.4;
    let v = t % 14.0;
    let u = v / STROKE_S;
    let (nr, u) = if u < 4.0 {
        (u as usize, u.fract())
    } else {
        (0, 0.0)
    };
    let drawn = smoothstep(0.08, 0.62, u);
    let on = smoothstep(0.70, 1.0, u);
    let lift = 0.022 * (1.0 - smoothstep(0.0, 0.10, u) * (1.0 - smoothstep(0.62, 0.74, u)));
    let looks = smoothstep(9.8, 10.7, v) * (1.0 - smoothstep(12.6, 13.6, v));
    let [from, to] = STROKES[nr];
    let at = from.lerp(to, drawn).lerp(STROKES[(nr + 1) % 4][0], on);

    // Tilted towards her, with its top a little to the left.
    let face = vec3(0.10, 1.0, 0.50).normalize();
    let top = Vec3::NEG_Z.reject_from_normalized(face).normalize();
    let top = (top + 0.14 * face.cross(top)).normalize();
    let pane = Transform {
        translation: vec3(-0.02, 0.245, -0.335) + vec3(0.0, 0.03, -0.02) * looks,
        rotation: Quat::from_mat3(&Mat3::from_cols(top.cross(face), top, face)),
        ..default()
    };
    let tip = pane.transform_point(at.extend(0.003 + lift)) + vec3(0.09, 0.02, 0.03) * looks;
    let way = vec3(-0.55, -1.0, -0.15).lerp(vec3(-0.35, -1.0, -0.60), looks);
    Moment {
        tools: [pane, pointing(tip, way)],
        hands: [
            Hold::Under {
                which: 0,
                at: vec3(-0.012, -0.028, -0.0025),
                fingers: vec3(0.60, 0.77, 0.0),
            },
            Hold::Pen {
                which: 1,
                along: 0.070,
            },
        ],
        elbows: [vec3(0.35, -0.95, 0.20), vec3(0.75, -0.30, 0.40)],
        // Off that leg a little, to see better.
        stands: moved(
            stance(Craft::Paint),
            [0.018 * looks, 0.004 * looks, 0.015 * looks],
        ),
        lean: 0.10 - 0.05 * looks,
        twist: 0.0,
        head: 0.62 - 0.52 * looks,
        look: 0.05,
    }
}

/// The same, but upright, with the pane lower and the brush clear of it.
fn showing() -> Moment {
    let mut held = paint(11.5);
    for tool in &mut held.tools {
        tool.translation += vec3(0.0, -0.09, 0.03);
    }
    Moment {
        lean: 0.0,
        head: 0.0,
        look: 0.0,
        ..held
    }
}

/// As they look at the iron, but upright and with both nearer, and the hammer over the hearth.
fn holding(work: Work) -> Moment {
    let mut held = anvil(work, 6.5);
    let [hammer, iron] = &mut held.tools;
    hammer.translation += vec3(0.0, 0.20, 0.08);
    iron.translation += vec3(0.0, 0.08, 0.10);
    Moment {
        lean: 0.12,
        twist: 0.0,
        head: 0.10,
        look: 0.0,
        ..held
    }
}

// ------------------------------------------------------------------ the arms

/// The upper arm and the hand as the chest has them, and the forearm as the upper arm has it.
pub(super) struct Arm {
    pub(super) upper: Quat,
    pub(super) fore: Quat,
    pub(super) hand: Quat,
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
    pub(super) fn grasp(side: f32, at: Vec3, shaft: Vec3, elbow: Vec3) -> Self {
        Self::hold(side, at, shaft, elbow, [SHAFT, Vec3::X * side])
    }

    /// The same for a hand that has the shaft in another way: where it is from the wrist, and how
    /// it runs through that hand.
    fn hold(side: f32, at: Vec3, shaft: Vec3, elbow: Vec3, [middle, way]: [Vec3; 2]) -> Self {
        let frame = |way: Vec3, fingers: Vec3| {
            let fingers = fingers.reject_from_normalized(way).normalize();
            Mat3::from_cols(way, fingers, way.cross(fingers))
        };
        let own = frame(way, Vec3::NEG_Y).transpose();
        let along = |fore: Vec3| {
            let hand = Quat::from_mat3(&(frame(shaft, fore) * own));
            Self::to(side, at - hand * middle, elbow, hand)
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

    /// Open, with the palm up under `at`.
    fn under(side: f32, at: Vec3, up: Vec3, fingers: Vec3, elbow: Vec3) -> Self {
        let fingers = fingers.reject_from_normalized(up).normalize();
        let hand = Quat::from_mat3(&Mat3::from_cols(fingers.cross(up), -fingers, -up));
        Self::to(side, at - hand * PALM, elbow, hand)
    }
}

type Parts<'w, 's, 'a> = Query<'w, 's, &'a mut Transform, Without<ActorView>>;

pub(super) fn turn(palm: Entity, rotation: Quat, parts: &mut Parts) {
    if let Ok(mut hand) = parts.get_mut(palm)
        && hand.rotation != rotation
    {
        hand.rotation = rotation;
    }
}

/// The same place, as seen from here.
fn seen_from(here: &Transform, at: Transform) -> Transform {
    let back = here.rotation.inverse();
    Transform {
        translation: back * (at.translation - here.translation),
        rotation: back * at.rotation,
        ..at
    }
}

pub(super) fn give_shape(shapes: [Shape; 2], rig: &BodyRig, palms: &mut needle::Palms) {
    let assets = &palms.assets;
    let loose = [&assets.left_hand_mesh, &assets.right_hand_mesh];
    for (k, palm) in [rig.left_palm, rig.right_palm].into_iter().enumerate() {
        let Ok(mut mesh) = palms.meshes.get_mut(palm) else {
            continue;
        };
        let (flat, shut) = (&assets.flat_hands[k], &assets.shut_hands[k]);
        let pinching = assets.itching.pinching()[k];
        let wanted = match shapes[k] {
            Shape::Flat => flat,
            Shape::Shut => shut,
            Shape::Pinching => pinching,
            Shape::Loose if [flat, shut, pinching].contains(&&mesh.0) => loose[k],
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
            high: 0.0,
            work: Work::of(place, city).filter(|_| is_known(place.craft)),
            stays: true,
            busy,
            rests: 1.0,
            reach: 0.0,
            heed: 0.0,
            held: 0.0,
            since: 0.0,
            further: 0.0,
            seen: Affine3A::IDENTITY,
            wrists: [Quat::IDENTITY; 2],
            shapes: [Shape::Loose; 2],
            tools: [None; 2],
            piece: None,
            shoves: shoves::AT_THE_LINE,
            blows: 0,
            rings: false,
        }
    }

    /// Somebody has come to their place. What they need lies there, if it is not there `already`.
    fn begin(
        mut self,
        commands: &mut Commands,
        assets: &ItemPropAssets,
        root: Entity,
        transform: &Transform,
        already: &[(Entity, Tool)],
    ) {
        self.high = transform.translation.y;
        let there = frame_of(self.place, self.high);
        if let Some(work) = self.work {
            let lies = laid(self.place.craft, work);
            for (i, key) in tools(self.place).into_iter().enumerate() {
                let Some(key) = key else {
                    continue;
                };
                let what = Tool {
                    key,
                    at: self.place.at.as_vec3(),
                };
                let old = already.iter().find(|(_, tool)| *tool == what);
                let tool = old.map(|(tool, _)| *tool).unwrap_or_else(|| {
                    let tool = (
                        Name::new("Tool at the work"),
                        what,
                        Mesh3d(assets.model(key)),
                        MeshMaterial3d(assets.painted.clone()),
                        there * lies[i],
                        crowd_fade(),
                        NotShadowCaster,
                    );
                    commands.spawn(tool).id()
                });
                self.tools[i] = Some(tool);
            }
        }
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
        let there = if keeps_hold(self.place.craft) {
            self.stays
        } else {
            self.busy
        };
        there && self.work.is_some()
    }

    /// Whether they only stand here: they wait, read, or receive people.
    pub(super) fn waits(&self) -> bool {
        matches!(self.place.craft, Craft::Idle | Craft::Dance)
    }

    /// Where their hands are, and the tools.
    fn moment(&self, work: Work, now: f64, seed: u32) -> Moment {
        let (craft, t) = (self.place.craft, self.time(now, seed));
        let (now, stops) = if craft.is_music() {
            let played = self.piece.as_ref().map(|piece| piece.at(now));
            let played = played.as_ref().map(|(score, t)| (*score, *t));
            let stopped = players::lowered(craft, played, t);
            (players::playing(craft, played), Some((stopped, 0.0)))
        } else if craft == Craft::Shove {
            (shoves::moment(work, self.shoves, t), None)
        } else {
            (moment(craft, work, t), pause(craft, work, t))
        };
        match stops {
            Some((stopped, swing)) if self.rests > 0.0 => {
                now.towards(stopped, smoothstep(0.0, 1.0, self.rests), swing)
            }
            _ => now,
        }
    }

    /// The round is not asked in every frame, and they may have turned since.
    fn faces(&self, root: &Transform) -> bool {
        let way = Quat::from_rotation_y(self.place.yaw() as f32) * Vec3::NEG_Z;
        root.forward().dot(way) > 0.998
    }

    /// The stance for this one. Of those who stand in a row some have the other foot ahead, and it does not
    /// go further than to where the table begins.
    fn stands(&self, way: Way, seed: u32) -> Way {
        let either = matches!(self.place.craft, Craft::Cloth | Craft::Linen | Craft::Glass);
        let mut way = if either && hash01(seed, 97) < 0.5 {
            mirrored(way)
        } else {
            way
        };
        if let Some(bench) = self.place.bench {
            let room = (bench.edge as f32 - TOE_M).max(0.0);
            for foot in &mut way.feet {
                foot.y = foot.y.min(room);
            }
        }
        way
    }

    /// Nobody keeps time with their neighbour.
    fn time(&self, now: f64, seed: u32) -> f32 {
        let pace = f64::from(0.90 + 0.20 * hash01(seed, 45));
        ((now - self.since + 1.7 * f64::from(seed % 977)) * pace) as f32
    }

    /// Nobody sees what the hands do from here on.
    pub(super) fn leave(&mut self, rig: &BodyRig, palms: &mut needle::Palms, parts: &mut Parts) {
        if self.active() {
            self.let_go(rig, palms, parts);
        }
    }

    fn let_go(&mut self, rig: &BodyRig, palms: &mut needle::Palms, parts: &mut Parts) {
        (self.reach, self.heed, self.held) = (0.0, 0.0, 0.0);
        for joint in [rig.left_palm, rig.right_palm].into_iter().chain(rig.feet) {
            turn(joint, Quat::IDENTITY, parts);
        }
        self.shapes = [Shape::Loose; 2];
        give_shape(self.shapes, rig, palms);
        if let Some(work) = self.work {
            let there = frame_of(self.place, self.high);
            self.lay(laid(self.place.craft, work).map(|tool| there * tool), parts);
        }
    }

    fn lay(&self, at: [Transform; 2], parts: &mut Parts) {
        for (tool, at) in self.tools.into_iter().zip(at) {
            if let Some(tool) = tool
                && let Ok(mut tool) = parts.get_mut(tool)
            {
                tool.set_if_neq(at);
            }
        }
    }

    /// Hands, eyes and tool, a step further on their way there or back.
    /// `at_it` is whether they work, and do not only stand there with it.
    fn step(&mut self, goes: bool, at_it: bool, now: f64, dt: f32) {
        if goes {
            if !self.active() {
                self.since = now;
                self.wrists = [Quat::IDENTITY; 2];
                self.rests = 1.0;
            }
            self.reach = (self.reach + dt / COME_S).min(1.0);
            // First they have it in their hands, and then they begin.
            let begins = at_it && self.reach == 1.0;
            let rests = if begins { 0.0 } else { 1.0 };
            self.rests = move_toward(self.rests, rests, dt / REST_S);
            self.heed = (self.heed + dt / COME_S).min(1.0);
            // They have a hand on it before it moves.
            self.held = self.held.max((self.reach - 0.55) / 0.45);
        } else if keeps_hold(self.place.craft) && self.rests < 1.0 {
            self.rests = (self.rests + dt / STOP_S).min(1.0);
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
        let (craft, faces) = (self.place.craft, self.faces(root));
        // They turn to it before they take it up.
        let turned = faces || keeps_hold(craft) && self.active();
        let goes = free && self.wants() && turned;
        let plays = || self.piece.as_ref().is_some_and(|piece| piece.is_on(now));
        let at_it = faces && self.busy && (!craft.is_music() || plays());
        self.step(goes, at_it, now, dt);
        if !self.active() {
            if was_active {
                self.let_go(rig, palms, parts);
            }
            return;
        }
        let w = smoothstep(0.0, 1.0, self.reach);
        let t = self.time(now, seed);
        if craft == Craft::Anvil {
            let blows = blows_until(t);
            // Not the ones that they only had in mind.
            self.rings = blows > self.blows && self.rests == 0.0 && self.reach == 1.0;
            self.blows = blows;
        }
        let mut work = self.moment(place, now, seed);
        let held = smoothstep(0.0, 1.0, self.held);
        // What they keep hold of turns with them. The rest is where the work is.
        let there = frame_of(self.place, self.high);
        let frame = if keeps_hold(craft) {
            Transform::from_translation(root.translation).with_rotation(root.rotation)
        } else {
            there
        };
        let towards_it = root.forward().dot(there.rotation * Vec3::NEG_Z);
        if craft == Craft::Dig {
            // The blade comes out of the grave before they turn from it.
            let below = (GROUND_Y - 0.04 - work.tools[0].translation.y).max(0.0);
            let up = 0.5 * smoothstep(0.0, 0.25, 1.0 - towards_it) * below;
            for tool in &mut work.tools {
                tool.translation.y += up;
            }
        }
        let lies = laid(craft, place).map(|tool| seen_from(&frame, there * tool));
        let music = craft.is_music();
        let behind = keeps_hold(craft) && (towards_it < 0.7 || craft == Craft::Paint || music);
        let tools = if behind && held < 1.0 {
            // Nothing flies through them to what is behind them, nor a pane over the table.
            let from = if held < 0.5 { lies } else { work.tools };
            from.map(|tool| Transform {
                scale: tool.scale * (2.0 * held - 1.0).abs(),
                ..tool
            })
        } else {
            both(lies, work.tools, held)
        };
        let grips = if behind { work.tools } else { tools };
        self.lay(tools.map(|tool| frame * tool), parts);
        let (stands, lifts) = Way::BY_ITSELF.towards(self.stands(work.stands, seed), self.reach);
        stands.shift_hips(pose, 1.0);
        let feet = stands.plant(lifts, pose, rest, smoothstep(0.0, 0.2, self.reach));
        for (foot, flat) in rig.feet.into_iter().zip(feet) {
            turn(foot, flat, parts);
        }

        // What they play on goes with the chest, and with each breath of it that is theirs to give.
        let breath = if music { 0.0 } else { 0.010 * (t * 1.5).sin() };
        // An iron lies further off than it is held.
        let hot = craft == Craft::Fire;
        let after_it = if hot { 0.6 * (w - held).max(0.0) } else { 0.0 };
        let lean = work.lean + self.further + breath + after_it;
        // The chest is as upright as before over hips that are not level.
        let bow = Quat::from_rotation_z(-stands.tips)
            * Quat::from_rotation_y(work.twist)
            * Quat::from_rotation_x(-lean);
        pose.torso.blend_over(JointDelta::from_rotation(bow), w);
        // Whose back goes further down has the head less bowed on it.
        let least = if music { -0.5 } else { 0.2 };
        let bowed = (work.head - 0.6 * (self.further + after_it)).max(least);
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
        if root.forward().dot(frame.rotation * Vec3::NEG_Z) > 0.7
            && root.translation.distance(frame.translation) < 0.25
        {
            self.seen = body.inverse() * frame.compute_affine();
        }
        let to_chest = chest.inverse() * body * self.seen;
        let way = |way: Vec3| to_chest.transform_vector3(way).normalize();
        // Not every chest is as broad as it is deep, and a table is level all the same.
        let looks = |way: Vec3A| Vec3::from(chest.matrix3.transpose() * way).normalize();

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
                Hold::Tool {
                    which,
                    along,
                    thumb,
                } => {
                    let tool = grips[which];
                    let at = from_shoulder(tool.transform_point(Vec3::Y * along));
                    let tip = way(tool.rotation * Vec3::NEG_Y);
                    let arm = Arm::grasp(side, at, tip * thumb, work.elbows[k]);
                    // Nobody shuts a hand before it is there.
                    if self.reach > 0.7 && arm.stretch < ARM_M + 0.015 {
                        shapes[k] = Shape::Shut;
                    }
                    arm
                }
                Hold::Pen { which, along } => {
                    let tool = grips[which];
                    let at = from_shoulder(tool.transform_point(Vec3::Y * along));
                    let tip = way(tool.rotation * Vec3::NEG_Y);
                    if self.reach > 0.7 {
                        shapes[k] = Shape::Pinching;
                    }
                    let own = [NIP, PEN.normalize()].map(|own| own * vec3(side, 1.0, 1.0));
                    Arm::hold(side, at, tip, work.elbows[k], own)
                }
                Hold::Under { which, at, fingers } => {
                    let tool = grips[which];
                    if self.reach > 0.5 {
                        shapes[k] = Shape::Flat;
                    }
                    let face = body.matrix3 * (self.seen.matrix3 * (tool.rotation * Vec3A::Z));
                    let fingers = way(tool.rotation * fingers);
                    let at = from_shoulder(tool.transform_point(at));
                    Arm::under(side, at, looks(face), fingers, work.elbows[k])
                }
                Hold::Flat { at, up, fingers } => {
                    if self.reach > 0.5 {
                        shapes[k] = Shape::Flat;
                    }
                    let up = looks(body.matrix3 * (self.seen.matrix3 * Vec3A::from(up)));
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
