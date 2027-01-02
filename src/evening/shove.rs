//! The coin on its way along the long board in the games room, whose hand is on it, and where the coins lie.
//!
//! The engine says which stroke was made, and here the same stroke makes the same glide again
//! ([`cathedral_sim::evening::shove::board::Glide`]). Whoever shoves follows the coin with their eyes: they
//! lean in over the board, and look closer the further away it is. A movement of the mouse is enough to look
//! where one likes.
//!
//! Everything hangs under the board and counts from its middle, in metres: X towards whoever shoves, Y up from
//! the wood and Z to the left of them. The forms are in [`rig`], and the sound in [`sound`]. What the hand of
//! whoever plays against the player does is in `smart_actors/body/at_work/shoves.rs`.

mod rig;
mod sound;
#[cfg(test)]
mod tests;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use cathedral_sim::evening::{
    EveningAct,
    shove::{
        Act, DRAWS_BACK_S, Made, PUSH_S, Phase, Side, View,
        board::{self, BED_M, BEDS, FAR_LINE_X, Glide, Lies, START_X, STEP_S},
    },
};

use super::{PlayerEvening, Press, take_the_keys, turn};
use crate::{
    city::hungry_ox::{
        self,
        all_round::{AllRound, Part as Room},
    },
    controller::{EYE_OFFSET, PlayerCamera, PlayerController},
    ground::Land,
    map::rig as hands,
    smart_actors::body::at_work::shoves::{DRAWN_M, Shoving},
};

/// Nobody sees a coin on the board from further away, and then nothing of it is drawn.
const SEEN_M: f32 = 9.0;
/// So long the hand takes to the line or away from it.
const HAND_S: f32 = 0.45;
/// How long it takes a hand to go on after the coin.
const AFTER_S: f32 = 0.24;
/// A coin that goes over the edge is in the gutter so much later, and so far down.
const FALLS_S: f32 = 0.11;
const GUTTER_M: f32 = -0.0475;
/// It lies on the grain of the wood.
const LIES_M: f32 = 0.0006;
/// One looks at it for so long when it lies, and then up again.
const LOOKS_S: f32 = 0.85;
const LOOKS_UP_S: f32 = 0.55;
/// Where the eyes are while the hand is on the coin, and while they follow it: how far along the board, and how
/// high over the wood.
const AIMS: Vec2 = Vec2::new(2.46, 0.695);
const FOLLOWS: Vec2 = Vec2::new(2.05, 0.775);
/// Nobody leans further than that.
const LEANS_M: f32 = 0.75;
/// So much of the board they see about the coin, from below to above, however far off it is.
const SEES_M: f32 = 0.95;
const SEES_LEAST: f32 = 15.5_f32.to_radians();
/// What the mouse does by itself on a table, in pixels, is no wish to look elsewhere.
const STIRS: f32 = 3.0;
/// The middle of the beds.
const BEDS_X: f32 = (FAR_LINE_X + 0.5 * BED_M * BEDS as f64) as f32;

/// A stroke that one has seen being made, from when the hand goes off with the coin.
struct Run {
    made: Made,
    glide: Glide,
    /// The step at which each of the two went over the edge.
    over: [Option<usize>; 2],
    began: f64,
    /// How far behind the line the coin was.
    back: f32,
}

impl Run {
    fn new(made: Made, began: f64, back: f32) -> Self {
        let glide = Glide::of(&made.stroke);
        let over = [0, 1].map(|k| {
            let mut steps = glide.steps.iter();
            steps.position(|step| step[k].is_some_and(|coin| coin.over))
        });
        Self {
            made,
            glide,
            over,
            began,
            back,
        }
    }

    /// The seconds since the coin left the line. Until then the hand has it.
    fn seconds(&self, now: f64) -> f32 {
        (now - self.began - PUSH_S) as f32
    }

    /// Whether anything still moves.
    fn goes(&self, now: f64) -> bool {
        self.seconds(now) < self.glide.seconds() as f32 + FALLS_S
    }

    /// How far the hand is behind the line, or after the coin has left it, beyond it.
    fn hand(&self, now: f64) -> f32 {
        let t = self.seconds(now);
        if t < 0.0 {
            // As fast at the line as the coin is when it leaves it.
            let push = PUSH_S as f32;
            let grows = (self.made.stroke.speed as f32 * push / self.back).clamp(1.5, 5.0);
            self.back * (1.0 - (1.0 + t / push).powf(grows))
        } else {
            let after = (t / AFTER_S).min(1.0);
            -0.095 * after * (2.0 - after)
        }
    }

    /// Where the coin that was shoved is, or the other one, on the board.
    fn coin(&self, which: usize, now: f64) -> Option<Vec3> {
        let t = self.seconds(now);
        if t < 0.0 && which == 0 {
            return Some(vec3(START_X as f32 + self.hand(now), LIES_M, 0.0));
        }
        let at = |step: usize| {
            let step = step.min(self.glide.steps.len().checked_sub(1)?);
            self.glide.steps[step][which].map(lying)
        };
        let step = f64::from(t.max(0.0)) / STEP_S;
        let falls = self.over[which].map(|over| (over, t - (over as f64 * STEP_S) as f32));
        if let Some((over, t)) = falls.filter(|(_, t)| *t >= 0.0) {
            let part = (t / FALLS_S).min(1.0);
            let (edge, gutter) = (at(over.saturating_sub(1))?, at(over)?);
            return Some(
                edge.lerp(gutter, part)
                    .with_y(LIES_M.lerp(GUTTER_M, part * part)),
            );
        }
        Some(at(step as usize)?.lerp(at(step as usize + 1)?, step.fract() as f32))
    }
}

/// Where a coin lies that lies still.
fn lying(coin: Lies) -> Vec3 {
    let [x, z] = coin.at.map(|m| m as f32);
    vec3(x, if coin.over { GUTTER_M } else { LIES_M }, z)
}

/// How a coin lies turned. It turns a little as it glides, and it does not turn when nobody looks.
fn turned(at: Vec3) -> Quat {
    Quat::from_rotation_y(2.3 * at.x + 5.0 * at.z)
}

/// What is to be seen of the board now.
#[derive(Resource, Default)]
pub(super) struct Board {
    /// How many strokes there have been, as the player has seen it. The first after a load is no news.
    seen: Option<u32>,
    run: Option<Run>,
    /// How far the player's hand is at the line, and how far it has drawn the coin back.
    reach: f32,
    back: f32,
    /// What whoever plays against them is at, and since when.
    phase: Option<(Phase, f64)>,
    /// What stands in chalk on the rails.
    chalked: Option<[u8; 2]>,
    eyes: Eyes,
}

impl Board {
    /// The stroke, for as long as it is not all over.
    fn going(&self, now: f64) -> Option<&Run> {
        self.run.as_ref().filter(|run| run.goes(now))
    }

    /// Take in what the engine says. Whoever shoved meanwhile has a new stroke.
    fn take(&mut self, view: &View, is_known: bool, now: f64) -> bool {
        let count = view.made.map_or(0, |made| made.count);
        let before = self.seen;
        self.seen = is_known.then_some(count);
        let phase = view.with.as_ref().map(|(_, phase)| *phase);
        if phase != self.phase.map(|(phase, _)| phase) {
            self.phase = phase.map(|phase| (phase, now));
        }
        let Some(made) = view
            .made
            .filter(|_| before.is_some_and(|before| count > before))
        else {
            if before.is_none() || count < before.unwrap_or(0) {
                self.run = None;
            }
            return false;
        };
        let back = match made.by {
            Side::Player => self.back.max(0.02),
            Side::Them => DRAWN_M,
        };
        self.run = Some(Run::new(made, now, back));
        true
    }

    /// How far whoever plays against the player has come with their hand.
    fn theirs(&self, now: f64) -> Option<Shoving> {
        let (phase, since) = self.phase?;
        let t = (now - since) as f32;
        let ease = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        match phase {
            // They look at how it lies, and then put a coin there.
            Phase::StepsUp => Some(Shoving {
                back: 0.02,
                lifted: 0.05 * (1.0 - ease(t / 0.9)),
                looks: 1.0 - ease((t - 0.5) / 0.6),
            }),
            Phase::DrawsBack => {
                let part = ease(t / (DRAWS_BACK_S as f32 - 0.15));
                Some(Shoving {
                    back: 0.02.lerp(DRAWN_M, part),
                    lifted: 0.0,
                    looks: 0.0,
                })
            }
            Phase::Glides => {
                let run = self.run.as_ref().filter(|run| run.made.by == Side::Them)?;
                let t = run.seconds(now);
                (t < AFTER_S + 0.5).then(|| Shoving {
                    back: run.hand(now),
                    lifted: 0.035 * ease(t / AFTER_S),
                    looks: ease(t / 0.25),
                })
            }
            _ => None,
        }
    }
}

/// What the eyes do with the coin.
#[derive(Default)]
struct Eyes {
    /// How far they have leaned from where they are at rest, in the city, and how fast they go there.
    leans: Vec3,
    going: Vec3,
    /// How much they see when they look at nothing in particular, while they look closer.
    rest: Option<f32>,
    closes: f32,
    follows: Option<Follows>,
}

struct Follows {
    /// Where they looked before, and for how long they have been on their way back there.
    from: [f32; 2],
    back: f32,
    /// Where the body stood.
    stood: Vec3,
}

/// Something that is drawn of it, and what.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Board,
    /// The player's coin, theirs, and the one that somebody has their hand on.
    Coins(usize),
    Hand,
    Sleeve,
    /// The edge of the shirt, which looks out of it.
    Cuff,
    Shades,
    Chalk,
}

/// What things are made of here, each with its own colour, and the light from all sides of the room.
#[derive(Resource)]
struct Stuffs {
    lit: Vec<(Handle<StandardMaterial>, Vec3)>,
    coins: [Handle<StandardMaterial>; 2],
    shades: Handle<Mesh>,
    chalk: Handle<Mesh>,
}

pub(super) fn build(app: &mut App) {
    app.init_resource::<Board>()
        .init_resource::<Shoving>()
        .add_systems(Startup, lay_out)
        .add_systems(PreUpdate, say_where.after(take_the_keys))
        .add_systems(
            RunFixedMainLoop,
            (follow_the_game, follow_the_coin)
                .chain()
                .after(super::sit_down)
                .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
        )
        .add_systems(Update, (draw, light_it, sound::sound).chain());
}

/// The board in the drawn city.
fn place(land: &Land) -> Transform {
    let at = |x: f64, z: f64| board::in_the_city([x, z]).as_vec3();
    let middle = at(0.0, 0.0);
    let (along, across) = (at(1.0, 0.0) - middle, at(0.0, 1.0) - middle);
    let turn = Mat3::from_cols(along, Vec3::Y, across);
    Transform::from_translation(land.over(middle)).with_rotation(Quat::from_mat3(&turn).normalize())
}

fn lay_out(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let (Some(assets), Some(mut meshes), Some(mut materials), Some(mut images)) =
        (assets, meshes, materials, images)
    else {
        return;
    };
    // Little of the sky comes in to the board, and the rest of its light is that of the room.
    let sky = hungry_ox::sky_within(board::in_the_city([0.0; 2]).as_vec3()).unwrap_or(0.05);
    let shade = images.add(rig::so_much(sky));
    let mut lit = Vec::new();
    let mut of = |material: StandardMaterial| {
        let colour = material.base_color.to_linear().to_vec3();
        let handle = materials.add(StandardMaterial {
            occlusion_texture: Some(shade.clone()),
            emissive_texture: material.base_color_texture.clone(),
            ..material
        });
        lit.push((handle.clone(), colour));
        handle
    };
    let coins = [rig::SILVER, rig::COPPER].map(|colour| of(rig::metal(colour)));
    let skin = of(hands::skin_material(assets.load("textures/npc/skin.ktx2")));
    let wool = of(hands::cloth_material(Color::srgb(0.30, 0.22, 0.15)));
    let linen = of(hands::cloth_material(Color::srgb(0.62, 0.57, 0.46)));
    let white = of(hands::cloth_material(Color::srgb(0.80, 0.78, 0.70)));
    let soft = images.add(hands::blot_image());
    let dark = hands::blot_material(soft, Color::srgb(0.10, 0.055, 0.02), true);
    // After the light of the evening, which is laid on the wood at the same place.
    let dark = materials.add(StandardMaterial {
        depth_bias: 50.0,
        ..dark
    });

    let coin = meshes.add(rig::coin_mesh());
    let shades = meshes.add(rig::shades_mesh(&[]));
    let chalk = meshes.add(rig::chalk_mesh([0; 2]));
    let root = (commands.spawn((
        Name::new("Game at the long board"),
        Part::Board,
        Transform::IDENTITY,
        Visibility::Hidden,
    )))
    .id();
    let mut part = |part: Part, mesh: Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands.spawn((
            part,
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            hands::before_the_eye(),
            ChildOf(root),
        ));
    };
    for (k, metal) in [&coins[0], &coins[1], &coins[0]].into_iter().enumerate() {
        part(Part::Coins(k), coin.clone(), metal);
    }
    part(Part::Hand, meshes.add(rig::hand_mesh()), &skin);
    part(Part::Sleeve, meshes.add(hands::sleeve_mesh(false)), &wool);
    part(Part::Cuff, meshes.add(hands::sleeve_mesh(true)), &linen);
    part(Part::Shades, shades.clone(), &dark);
    part(Part::Chalk, chalk.clone(), &white);
    commands.insert_resource(Stuffs {
        lit,
        coins,
        shades,
        chalk,
    });
}

/// Where whoever shoves looks, as exactly as the eyes have it.
fn say_where(
    mut presses: MessageMutator<Press>,
    land: Land,
    camera: Option<Single<&GlobalTransform, With<PlayerCamera>>>,
    player: Option<Single<&PlayerController>>,
) {
    let (Some(camera), Some(player)) = (camera, player) else {
        return;
    };
    for Press(act) in presses.read() {
        if let EveningAct::Shove(Act::Shove(way @ None)) = act {
            let eye = land.level(camera.translation()).as_dvec3();
            *way = Some(board::aim(eye, f64::from(player.yaw())));
        }
    }
}

/// What goes on at the board, and what the two hands do there.
fn follow_the_game(
    time: Res<Time<Virtual>>,
    evening: Res<PlayerEvening>,
    mut board: ResMut<Board>,
    mut theirs: ResMut<Shoving>,
    player: Option<Single<(&Transform, &PlayerController)>>,
) {
    let (now, seconds) = (time.elapsed_secs_f64(), time.delta_secs());
    let view = &evening.view.shove;
    let board = &mut *board;
    let new = board.take(view, evening.heard.is_some(), now);
    if let (true, Some(player), false) = (new, player, evening.sits()) {
        let (body, controller) = *player;
        let by = board.run.as_ref().map(|run| run.made.by);
        // Whoever looks on does that only if they look there already.
        let looks = board::is_at_the_head(body.translation.as_dvec3(), f64::from(controller.yaw()));
        if by == Some(Side::Player) || looks {
            board.eyes.follows = Some(Follows {
                from: [controller.yaw(), controller.pitch()],
                back: 0.0,
                stood: body.translation,
            });
        }
    }
    let wants = view.hand.filter(|_| board.going(now).is_none());
    // The hand goes on a little after the coin before it lets go of the air.
    let after = board
        .going(now)
        .filter(|run| run.made.by == Side::Player && run.seconds(now) < AFTER_S + 0.1);
    let comes = if wants.is_some() || after.is_some() {
        1.0
    } else {
        -1.0
    };
    board.reach = (board.reach + comes * seconds / HAND_S).clamp(0.0, 1.0);
    if let Some(strength) = wants {
        let to = board::drawn_back_m(strength) as f32;
        let part = if board.reach < 0.5 {
            1.0
        } else {
            1.0 - (-12.0 * seconds).exp()
        };
        board.back += (to - board.back) * part;
    }
    theirs.set_if_neq(board.theirs(now).unwrap_or_default());
}

/// Whoever has a hand on the coin leans over the board, and when it goes off their eyes go with it.
#[allow(clippy::type_complexity)]
fn follow_the_coin(
    time: Res<Time<Virtual>>,
    land: Land,
    evening: Res<PlayerEvening>,
    mouse: Option<Res<AccumulatedMouseMotion>>,
    mut board: ResMut<Board>,
    player: Option<Single<(&mut Transform, &mut PlayerController), Without<PlayerCamera>>>,
    camera: Option<
        Single<(&mut Transform, &mut Projection), (With<PlayerCamera>, Without<PlayerController>)>,
    >,
) {
    let (Some(player), Some(camera)) = (player, camera) else {
        return;
    };
    let (mut body, mut controller) = player.into_inner();
    let (mut pose, mut lens) = camera.into_inner();
    let (now, seconds) = (time.elapsed_secs_f64(), time.delta_secs());
    let Board {
        run,
        eyes,
        reach,
        back,
        ..
    } = &mut *board;
    if evening.sits() {
        // Whoever sits has their eyes where the seat is.
        (eyes.leans, eyes.going, eyes.follows) = (Vec3::ZERO, Vec3::ZERO, None);
    }
    let stands = body.transform_point(Vec3::Y * EYE_OFFSET);
    let mut closer = None;
    if let (Some(run), Some(follows)) = (run.as_ref(), &mut eyes.follows) {
        let stirs = mouse.is_some_and(|mouse| mouse.delta.length() > STIRS);
        let over = run.seconds(now) - run.glide.seconds() as f32;
        let own = [controller.yaw(), controller.pitch()];
        if stirs || follows.stood.distance(body.translation) > 0.25 {
            eyes.follows = None;
        } else if over < LOOKS_S {
            let (to, far) = looks_at(run, now, &place(&land), stands + eyes.leans);
            closer = Some((2.0 * (0.5 * SEES_M / far).atan()).max(SEES_LEAST));
            // Not down to the line first, where it is off from already.
            let pull = 7.0 * smoothstep(-0.05, 0.35, run.seconds(now));
            if pull > 0.0 {
                let part = 1.0 - (-pull * seconds).exp();
                controller.face(
                    own[0] + turn(own[0], to[0]) * part,
                    own[1] + (to[1] - own[1]) * part,
                );
            }
        } else {
            // And then up again, to where they were.
            let [yaw, pitch] = follows.from;
            let part = (seconds / (LOOKS_UP_S - follows.back).max(1e-3)).min(1.0);
            follows.back += seconds;
            controller.face(
                own[0] + turn(own[0], yaw) * part,
                own[1] + (pitch - own[1]) * part,
            );
            if part >= 1.0 {
                eyes.follows = None;
            }
        }
        body.rotation = Quat::from_rotation_y(controller.yaw());
        pose.rotation = Quat::from_rotation_x(controller.pitch());
    }
    if let Projection::Perspective(lens) = lens.as_mut()
        && let Some(fov) = eyes.look_closer(lens.fov, closer, seconds)
    {
        lens.fov = fov;
    }
    if evening.sits() {
        return;
    }
    let to = match &eyes.follows {
        Some(follows) if follows.back == 0.0 => Some(FOLLOWS),
        // The further back the coin is drawn, the further back is the weight.
        _ => (*reach > 0.0).then_some(AIMS + 0.9 * *back * Vec2::X),
    };
    let leant = eyes.leans != Vec3::ZERO;
    eyes.lean(to, &place(&land), stands, seconds);
    if leant || eyes.leans != Vec3::ZERO {
        pose.translation = Vec3::Y * EYE_OFFSET + body.rotation.inverse() * eyes.leans;
    }
}

/// Which way eyes at `eye` have to look to follow the coin, and how far it is.
fn looks_at(run: &Run, now: f64, place: &Transform, eye: Vec3) -> ([f32; 2], f32) {
    let coin = run.coin(0, now).unwrap_or_default();
    // It is more and more the beds that they look at, the nearer it comes to them.
    let near = smoothstep(0.9, -0.6, coin.x);
    let at = coin.lerp(Vec3::X * BEDS_X, 0.35 * near);
    let way = place.transform_point(at) - eye;
    let to = [(-way.x).atan2(-way.z), way.y.atan2(way.xz().length())];
    (to, way.length())
}

impl Eyes {
    /// How much the eyes are to see now, if that is any other than what they see of themselves.
    fn look_closer(&mut self, now: f32, closer: Option<f32>, seconds: f32) -> Option<f32> {
        if self.rest.is_none() && closer.is_none() {
            return None;
        }
        let rest = *self.rest.get_or_insert(now);
        let to = closer.unwrap_or(rest).min(rest);
        let fov = eased(now, &mut self.closes, to, 11.0, seconds);
        if closer.is_none() && (fov - rest).abs() < 0.002 {
            self.closes = 0.0;
            return self.rest.take();
        }
        Some(fov)
    }

    /// Leans so far, or back.
    fn lean(&mut self, to: Option<Vec2>, place: &Transform, stands: Vec3, seconds: f32) {
        let to = to.map_or(Vec3::ZERO, |to| {
            let own = place.compute_affine().inverse().transform_point3(stands);
            let there = vec3(to.x, to.y, 0.4 * own.z);
            place.rotation * (there - own).clamp_length_max(LEANS_M)
        });
        self.leans = eased(self.leans, &mut self.going, to, 8.0, seconds);
        if to == Vec3::ZERO && self.leans.length() < 0.002 {
            (self.leans, self.going) = (Vec3::ZERO, Vec3::ZERO);
        }
    }
}

/// Where something is that is drawn to a place and sets off as softly as it stops, when `going` is how fast it goes.
fn eased<V: bevy::math::VectorSpace<Scalar = f32>>(
    at: V,
    going: &mut V,
    to: V,
    pull: f32,
    seconds: f32,
) -> V {
    let (off, fades) = (at - to, (-pull * seconds).exp());
    let on = (*going + off * pull) * seconds;
    *going = (*going - on * pull) * fades;
    to + (off + on) * fades
}

fn smoothstep(from: f32, to: f32, t: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What there is on the board now: the three coins, and the player's hand.
struct Seen {
    coins: [Option<Vec3>; 3],
    /// Whose the third one is.
    of: usize,
    /// Where the fingers of the player are, and how near they are to where they belong.
    fingers: Option<(Vec3, f32)>,
}

impl Board {
    fn seen(&self, view: &View, theirs: &Shoving, now: f64) -> Seen {
        let going = self.going(now);
        let lies = [0, 1].map(|k| match going {
            Some(run) if run.made.by as usize == k => run.coin(0, now),
            Some(run) if run.made.stroke.other.is_some() => run.coin(1, now),
            _ => view.coins[k].map(lying),
        });
        let line = |back: f32| vec3(START_X as f32 + back, LIES_M, 0.0);
        // The hand comes in over the edge with a coin under the fingers.
        let near = smoothstep(0.0, 1.0, self.reach);
        let away = (1.0 - near) * vec3(0.42, 0.06, -0.42);
        let mine = going.filter(|run| run.made.by == Side::Player);
        let (coin, lifted) = match mine {
            Some(run) => {
                let after = (run.seconds(now) / AFTER_S).clamp(0.0, 1.0);
                (line(run.hand(now)), 0.035 * after * after)
            }
            None => (line(self.back), 0.0),
        };
        let fingers = (self.reach > 0.0)
            .then_some((coin + away + Vec3::Y * lifted, near * (1.0 - 12.0 * lifted)));
        let (of, held) = match &view.with {
            _ if view.hand.is_some() && going.is_none() => (0, fingers.map(|(at, _)| at)),
            Some((_, Phase::StepsUp | Phase::DrawsBack)) => {
                (1, (theirs.lifted < 0.03).then(|| line(theirs.back)))
            }
            _ => (0, None),
        };
        Seen {
            coins: [lies[0], lies[1], held],
            of,
            fingers,
        }
    }
}

/// What lies and goes on the board has a shade under it, for nothing else has it stand on the wood.
fn shades(seen: &Seen, theirs: &Shoving) -> Vec<rig::Shade> {
    let coins = seen.coins.iter().flatten().filter(|at| at.y >= LIES_M);
    let mut all: Vec<rig::Shade> = coins
        .map(|at| rig::Shade {
            at: at.xz() + vec2(0.004, 0.002),
            half: vec2(0.046, 0.043),
            turn: 0.0,
            dark: 1.0 - (at.y - LIES_M) * 14.0,
        })
        .collect();
    if let Some((at, near)) = seen.fingers {
        let hand = |along: f32, half: Vec2, dark: f32| rig::Shade {
            at: at.xz() + Vec2::from_angle(-rig::ARM_YAW) * along,
            half,
            turn: -rig::ARM_YAW,
            dark: dark * near,
        };
        all.push(hand(0.045, vec2(0.10, 0.075), 1.0));
        all.push(hand(0.165, vec2(0.20, 0.12), 0.75));
    }
    if theirs.is_there() {
        // Theirs reaches in from the long side on the right, and is behind the coin.
        let coin = vec2(START_X as f32 + theirs.back, 0.0);
        let hand = |along: f32, half: Vec2, dark: f32| rig::Shade {
            at: coin + Vec2::from_angle(-1.08) * along,
            half,
            turn: -1.08,
            dark: dark * (1.0 - 12.0 * theirs.lifted),
        };
        all.push(hand(0.055, vec2(0.11, 0.075), 1.0));
        all.push(hand(0.17, vec2(0.15, 0.10), 0.6));
    }
    all.retain(|shade| shade.dark > 0.02);
    all
}

/// Everything goes where it is now.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    time: Res<Time<Virtual>>,
    land: Land,
    evening: Res<PlayerEvening>,
    mut board: ResMut<Board>,
    theirs: Res<Shoving>,
    stuffs: Option<Res<Stuffs>>,
    camera: Option<Single<&GlobalTransform, With<PlayerCamera>>>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        Option<&mut MeshMaterial3d<StandardMaterial>>,
    )>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut shaded: Local<Vec<rig::Shade>>,
) {
    let (Some(stuffs), Some(camera), Some(mut meshes)) = (stuffs, camera, meshes) else {
        return;
    };
    let place = place(&land);
    let is_near = camera.translation().distance(place.translation) < SEEN_M;
    let (view, now) = (&evening.view.shove, time.elapsed_secs_f64());
    let seen = board.seen(view, &theirs, now);
    let arm = seen.fingers.map(|(at, _)| rig::arm(at));
    for (part, mut pose, mut visibility, material) in &mut parts {
        let at = match part {
            Part::Board => is_near.then_some(place),
            _ if !is_near => continue,
            Part::Coins(k) => {
                seen.coins[*k].map(|at| Transform::from_translation(at).with_rotation(turned(at)))
            }
            Part::Hand => arm.map(|[hand, _]| hand),
            Part::Cuff => arm.map(|[_, sleeve]| sleeve),
            Part::Sleeve => {
                arm.map(|[_, sleeve]| sleeve.with_scale(vec3(1.0, rig::LONG_SLEEVE, 1.0)))
            }
            Part::Shades | Part::Chalk => Some(Transform::IDENTITY),
        };
        visibility.set_if_neq(if at.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(at) = at {
            pose.set_if_neq(at);
        }
        if let (Part::Coins(2), Some(mut material)) = (part, material) {
            material.set_if_neq(MeshMaterial3d(stuffs.coins[seen.of].clone()));
        }
    }
    if !is_near {
        return;
    }
    let shades = shades(&seen, &theirs);
    if *shaded != shades {
        if let Some(mut mesh) = meshes.get_mut(&stuffs.shades) {
            *mesh = rig::shades_mesh(&shades);
        }
        *shaded = shades;
    }
    let points = view.points.unwrap_or_default();
    if board.chalked != Some(points) {
        if let Some(mut mesh) = meshes.get_mut(&stuffs.chalk) {
            *mesh = rig::chalk_mesh(points);
        }
        board.chalked = Some(points);
    }
}

/// The light that comes from all sides of the room, for what is not part of it. Its lamps are there already.
fn light_it(
    stuffs: Option<Res<Stuffs>>,
    all_round: Option<Res<AllRound>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(stuffs), Some(all_round), Some(mut materials)) = (stuffs, all_round, materials)
    else {
        return;
    };
    if !stuffs.is_added() && !all_round.is_changed() {
        return;
    }
    let Some(room) = Room::of(board::in_the_city([0.0; 2]).as_vec3()) else {
        return;
    };
    for (stuff, colour) in &stuffs.lit {
        if let Some(mut stuff) = materials.get_mut(stuff) {
            stuff.emissive = LinearRgba::from_vec3(all_round.on(room) * *colour);
        }
    }
}
