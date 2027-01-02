//! The player in the ring of those who dance (`cathedral_sim::evening::ring`).
//!
//! The ring goes by itself. Here the player is taken along in it: the body goes where the engine has
//! its place in the ring, as soft as the steps of the others, and the face follows round so that the
//! middle stays before it. It follows slowly, and the eyes only bob. They never tilt or swing, for
//! nobody is to feel sick of it. The mouse looks about as ever.
//!
//! E stamps, and so does the space bar. P lets go, and so do the keys that one walks with. What is
//! heard of the dance is in `src/soundscape/ring_dance.rs`, and how the others move in
//! `src/smart_actors/body/ring_dance.rs`.

use bevy::prelude::*;
use cathedral_sim::evening::{
    EveningAct,
    ring::{Act, Hands},
};
use std::f64::consts::{PI, TAU};

use super::{PlayerEvening, Press, turn};
use crate::{
    controller::{EYE_OFFSET, PhysicalPosition, PlayerCamera, PlayerController, interpolate_player},
    smart_actors::{ChatInputSet, SmartActorRuntime, music::NowPlaying},
};

/// How fast the player comes to the place that is theirs, and how fast at the most.
const COMES_PER_S: f64 = 2.6;
const COMES_MPS: f64 = 1.5;
/// How long it takes to turn to the middle when one has taken the hand.
const TURNS_S: f32 = 1.1;
/// The face follows the ring so much later, and never faster than this.
const FOLLOWS_S: f64 = 0.8;
const FOLLOWS_RAD_PER_S: f64 = 0.5;
/// How much of a bob of the body the eyes have.
const BOB: f32 = 0.55;
/// How far the knees give when one stamps, and how long.
const STAMP_M: f32 = 0.032;
const STAMP_S: f32 = 0.24;
/// Whoever lets go takes a step back, out of the way of the others.
const BACK_M: f32 = 0.8;
const BACK_S: f32 = 0.55;
/// Whoever comes with a key held down has not let go with it.
const HOLDS_ON_S: f32 = 0.7;
/// Farther from the middle than this nobody was in the ring.
const NEAR_M: f32 = 3.0;

/// How the player goes along.
#[derive(Resource, Debug, Default)]
pub(crate) struct Along {
    /// The angle in the ring, and how far from the middle.
    at: Option<(f64, f64)>,
    /// The angle that the face has followed the ring to, and which way it looked at first.
    faces: f64,
    looked: [f32; 2],
    /// For how long the player has been in it, and since when the last stamp was.
    seconds: f32,
    stamped: Option<f32>,
    /// How much is left of the step back, and which way that is.
    back: f32,
    way: Vec3,
    stood: Vec3,
    /// When the ring was here last, in the seconds of the engine.
    last: f64,
}

pub(super) fn build(app: &mut App) {
    app.init_resource::<Along>()
        .add_systems(
            PreUpdate,
            take_the_feet
                .after(ChatInputSet)
                .before(super::take_the_keys),
        )
        .add_systems(
            RunFixedMainLoop,
            go_along
                .after(interpolate_player)
                .after(super::sit_down)
                .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
        );
}

/// The space bar stamps like E, and whoever walks lets go.
fn take_the_feet(
    evening: Res<PlayerEvening>,
    along: Res<Along>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    cursor: Query<&bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    runtime: Option<Res<SmartActorRuntime>>,
    mut presses: MessageWriter<Press>,
) {
    let free = cursor
        .single()
        .is_ok_and(|cursor| cursor.grab_mode != bevy::window::CursorGrabMode::None);
    let hears = runtime.is_some_and(|runtime| runtime.interactions_enabled());
    if evening.view.ring.player.is_none() || !free || !hears {
        return;
    }
    let stamp = EveningAct::Ring(Act::Stamp);
    let may_stamp = evening.view.chances.iter().any(|chance| chance.act == Some(stamp));
    if may_stamp && keys.clear_just_pressed(KeyCode::Space) {
        presses.write(Press(stamp));
    }
    let walk = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    if along.seconds > HOLDS_ON_S && keys.any_just_pressed(walk) {
        presses.write(Press(EveningAct::Ring(Act::LetGo)));
    }
}

/// Where the ring has its `nth` at that moment: the angle, and how far from the middle.
fn place_in(hands: &Hands, nth: usize, now: f64) -> (f64, f64) {
    let (turned, out) = hands.at(now);
    (turned + hands.people[nth].1, out)
}

fn around(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// What is left of a way after so many seconds, for somebody who slows down at the end of it.
fn less(left: f64, dt: f64, most: f64) -> f64 {
    left - (left * (1.0 - (-COMES_PER_S * dt).exp())).clamp(-most * dt, most * dt)
}

#[allow(clippy::type_complexity)]
fn go_along(
    time: Res<Time<Virtual>>,
    evening: Res<PlayerEvening>,
    music: Option<Res<NowPlaying>>,
    mut along: ResMut<Along>,
    mut presses: MessageReader<Press>,
    player: Single<
        (&mut Transform, &mut PhysicalPosition, &mut PlayerController),
        Without<PlayerCamera>,
    >,
    mut camera: Single<&mut Transform, (With<PlayerCamera>, Without<PlayerController>)>,
) {
    let stamp = EveningAct::Ring(Act::Stamp);
    let stamps = presses.read().filter(|press| press.0 == stamp).count() > 0;
    let dt = time.delta_secs();
    let (mut body, mut physical, mut controller) = player.into_inner();
    let (along, physical) = (&mut *along, &mut *physical);
    let place = evening.view.ring.ring.as_ref().zip(evening.view.ring.player);
    let Some((hands, nth)) = place.filter(|(hands, nth)| *nth < hands.people.len()) else {
        step_back(along, &mut body, physical, &mut camera, dt);
        return;
    };
    let now = time.elapsed_secs_f64() + music.map_or(0.0, |music| music.offset());
    let middle = hands.middle.as_vec3();
    let (angle, out) = place_in(hands, nth, now);
    let (at, far) = match along.at {
        // Somebody has come or gone, and the place is another one than it was.
        Some((was, far)) => {
            let (then, out_then) = place_in(hands, nth, along.last.min(now));
            (around(was - then), far - out_then)
        }
        None => {
            let from = (body.translation - middle).xz().as_dvec2();
            let was = from.y.atan2(from.x);
            along.faces = angle;
            along.looked = [controller.yaw(), controller.pitch()];
            (along.seconds, along.back) = (0.0, 0.0);
            (around(was - angle), from.length() - out)
        }
    };
    let seconds = f64::from(dt);
    // Both ways at once, along the floor no faster than that.
    let long = (at * (out + far).max(0.5)).hypot(far);
    let still = if long > 1e-6 { less(long, seconds, COMES_MPS) / long } else { 0.0 };
    let (at, far) = (angle + at * still, out + far * still);
    (along.at, along.last) = (Some((at, far)), now);
    let (sin, cos) = at.sin_cos();
    let way = Vec3::new(cos as f32, 0.0, sin as f32);
    along.way = way;
    let to = middle + way * far as f32;
    along.stood = to;
    for position in [&mut physical.previous, &mut physical.current, &mut body.translation] {
        (position.x, position.z) = (to.x, to.z);
    }

    // The face goes round after the ring, and first of all to the middle.
    let most = FOLLOWS_RAD_PER_S * seconds;
    let left = around(at - along.faces);
    let follows = (left * (1.0 - (-seconds / FOLLOWS_S).exp())).clamp(-most, most);
    along.faces += follows;
    let before = along.seconds;
    along.seconds += dt;
    let (yaw, pitch) = if before < TURNS_S {
        let t = (along.seconds / TURNS_S).min(1.0);
        let t = t * t * (3.0 - 2.0 * t);
        along.faces = at;
        let [yaw, pitch] = along.looked;
        let ahead = std::f32::consts::FRAC_PI_2 - at as f32;
        (yaw + turn(yaw, ahead) * t, pitch + (-0.06 - pitch) * t)
    } else {
        (controller.yaw() - follows as f32, controller.pitch())
    };
    controller.face(yaw, pitch);
    body.rotation = Quat::from_rotation_y(controller.yaw());
    camera.rotation = Quat::from_rotation_x(controller.pitch());

    along.stamped = match along.stamped {
        _ if stamps => Some(0.0),
        Some(since) if since < STAMP_S => Some(since + dt),
        _ => None,
    };
    let pose = hands.pose(now);
    let comes = (along.seconds / 0.6).min(1.0);
    camera.translation = Vec3::Y * (EYE_OFFSET + comes * BOB * pose.up as f32 - dip(along.stamped));
}

/// How far down the eyes go for a stamp, so long after it.
fn dip(since: Option<f32>) -> f32 {
    since.map_or(0.0, |since| {
        let t = (since / STAMP_S).clamp(0.0, 1.0);
        STAMP_M * (std::f32::consts::PI * t.sqrt()).sin()
    })
}

/// Whoever has let go is a step behind the others, and may walk where they like meanwhile.
fn step_back(
    along: &mut Along,
    body: &mut Transform,
    physical: &mut PhysicalPosition,
    camera: &mut Transform,
    dt: f32,
) {
    if let Some((_, far)) = along.at.take() {
        // They may have been taken somewhere else, by a load or by the law.
        let moved = along.stood.xz().distance(body.translation.xz());
        let near = (far as f32) < NEAR_M && moved < 1.0;
        along.back = if near { BACK_M } else { 0.0 };
        camera.translation = Vec3::Y * EYE_OFFSET;
        (along.seconds, along.stamped) = (0.0, None);
    }
    if along.back > 0.0 {
        let step = (BACK_M * dt / BACK_S).min(along.back);
        along.back -= step;
        for position in [&mut physical.previous, &mut physical.current, &mut body.translation] {
            *position += along.way * step;
        }
    }
}

#[cfg(test)]
mod tests;
