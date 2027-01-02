//! The player's side of a long evening at the Hungry Ox (`features/vardshuskvallen.md`, and
//! `cathedral_sim::evening` for what is so).
//!
//! The engine says what each key does where the player is ([`cathedral_sim::evening::Chance`]), and
//! here the keys are taken, the line under the crosshair is written, and the player sits down: the
//! body stands by the seat, and the eyes go down to it. The keys that one walks with get up again.
//!
//! What is to be seen of the other parts has a file for each: the mug ([`mug`]), the coin and the
//! board ([`shove`]), the ring of those who dance ([`ring`]) and what the ale does to the eyes
//! ([`sway`]). Each has one `build`, reads [`PlayerEvening::view`], and sends what the player does as a
//! [`Press`].

use std::f32::consts::PI;

use bevy::{
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::{
    evening::{EveningAct, EveningView, Key, seats},
    round::ox_room::Spot,
};

use crate::{
    controller::{EYE_OFFSET, PlayerCamera, PlayerController, TeleportPlayer},
    ground::Land,
    map::MapState,
    smart_actors::{ChatInputSet, SmartActorRuntime},
};

mod mug;
mod ring;
mod shove;
mod sway;
#[cfg(test)]
mod tests;

const SIT_DOWN_SECONDS: f32 = 0.9;
const GET_UP_SECONDS: f32 = 0.7;
/// How high the eyes are over the seat, and how far before its middle.
const EYES_OVER_THE_SEAT: f32 = 0.74;
const EYES_BEFORE_IT: f32 = 0.10;
/// The middle of a body that stands is so far over the floor, as the sim has it.
const BODY_Y: f32 = 0.91;

/// The last of what the engine has said of the evening. A new world has none until there is
/// something to say.
#[derive(Resource, Debug, Default, Clone)]
pub struct PlayerEvening {
    pub view: EveningView,
    /// How many notices there have been, once any has come. The first after a load is no news.
    heard: Option<u32>,
    /// How far down on the seat the player is, from 0 to 1.
    down: f32,
    /// The last seat, for as long as it takes to get up from it.
    last: Option<Spot>,
}

impl PlayerEvening {
    /// Take in what the engine says, and return what the player is to be told of it.
    pub(crate) fn take(&mut self, view: EveningView) -> Option<String> {
        self.view = view;
        let (count, line) = self.view.notice.clone().unwrap_or_default();
        let before = self.heard.replace(count);
        (before.is_some_and(|before| count > before)).then_some(line)
    }

    /// Another world has come, with an evening of its own. Whoever sat is on their feet until it says
    /// otherwise.
    pub(crate) fn forget(&mut self) {
        *self = Self {
            down: self.down,
            last: self.last,
            ..default()
        };
    }

    /// Whether the player sits, or is on the way down or up. Nobody walks meanwhile.
    pub fn sits(&self) -> bool {
        self.view.seats.player.is_some() || self.down > 0.0
    }

    /// Whether the player has come down on the seat.
    pub fn is_down(&self) -> bool {
        self.view.seats.player.is_some() && self.down >= 1.0
    }

    /// What the keys do, in words, for the line under the crosshair.
    pub(crate) fn hint(&self) -> Option<String> {
        let chances = self.view.chances.iter();
        let lines = chances.filter(|chance| !chance.line.is_empty()).map(|chance| {
            let key = match chance.key {
                _ if chance.act.is_none() => return chance.line.clone(),
                Key::E => "E",
                Key::H => "H",
                Key::P => "P",
                Key::Up | Key::Down => "Wheel",
            };
            format!("{key}: {}", chance.line)
        });
        let lines: Vec<String> = lines.collect();
        (!lines.is_empty()).then(|| lines.join(" · "))
    }

    fn act(&self, key: Key) -> Option<EveningAct> {
        let chance = self.view.chances.iter().find(|chance| chance.key == key)?;
        chance.act
    }
}

/// Run condition: the player is on their feet, and nobody has them by the hands in the ring.
pub fn is_up(evening: Option<Res<PlayerEvening>>) -> bool {
    evening.is_none_or(|evening| !evening.sits() && evening.view.ring.player.is_none())
}

/// Something that the player does, for the engine (`smart_actors/evening.rs`).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Press(pub EveningAct);

pub struct EveningPlugin;

impl Plugin for EveningPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerEvening>()
            .add_message::<Press>()
            .add_systems(
                PreUpdate,
                // What the chat box has eaten is no key of ours.
                take_the_keys.after(ChatInputSet),
            )
            .add_systems(
                RunFixedMainLoop,
                sit_down
                    .after(crate::controller::interpolate_player)
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            );
        mug::build(app);
        shove::build(app);
        ring::build(app);
        sway::build(app);
    }
}

/// Each key does what the engine said that it does here, and then nobody else gets it.
fn take_the_keys(
    evening: Res<PlayerEvening>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut wheel: ResMut<AccumulatedMouseScroll>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    runtime: Option<Res<SmartActorRuntime>>,
    sleep: Option<Res<crate::sleep::Sleep>>,
    map: Option<Res<MapState>>,
    mut presses: MessageWriter<Press>,
) {
    let free = cursor
        .single()
        .is_ok_and(|cursor| cursor.grab_mode != CursorGrabMode::None);
    if !free
        || !runtime.is_some_and(|runtime| runtime.interactions_enabled())
        || !crate::sleep::is_up(sleep)
    {
        return;
    }
    let walk = [
        KeyCode::KeyW,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::Space,
    ];
    if evening.is_down() && keys.any_just_pressed(walk) {
        presses.write(Press(EveningAct::Seats(seats::Act::Rise)));
        return;
    }
    // With the map in both hands nobody does anything else with them.
    if map.is_some_and(|map| map.open) {
        return;
    }
    for (key, code) in [
        (Key::E, KeyCode::KeyE),
        (Key::H, KeyCode::KeyH),
        (Key::P, KeyCode::KeyP),
        (Key::Up, KeyCode::BracketRight),
        (Key::Down, KeyCode::BracketLeft),
    ] {
        if let Some(act) = evening.act(key)
            && keys.clear_just_pressed(code)
        {
            presses.write(Press(act));
        }
    }
    let turned = match wheel.delta.y {
        y if y > 0.0 => evening.act(Key::Up),
        y if y < 0.0 => evening.act(Key::Down),
        _ => None,
    };
    if let Some(act) = turned {
        presses.write(Press(act));
        wheel.delta = Vec2::ZERO;
    }
}

/// Where the eyes of whoever sits on that seat are, in the city as it lies.
fn eyes(land: &Land, spot: &Spot) -> Option<Vec3> {
    let seat = spot.seat?;
    let yaw = spot.yaw() as f32;
    let at = seat.at.as_vec3() - Quat::from_rotation_y(yaw) * Vec3::Z * EYES_BEFORE_IT;
    let floor = spot.at.y as f32 - BODY_Y;
    Some(land.over(at.with_y(floor + seat.high as f32 + EYES_OVER_THE_SEAT)))
}

/// The body goes to where one stands by the seat, and the eyes from where they were down to it.
fn sit_down(
    time: Res<Time<Virtual>>,
    mut evening: ResMut<PlayerEvening>,
    land: Land,
    mut teleports: MessageWriter<TeleportPlayer>,
    player: Single<(&mut Transform, &mut PlayerController), Without<PlayerCamera>>,
    mut camera: Single<&mut Transform, (With<PlayerCamera>, Without<PlayerController>)>,
    // Where the eyes were, and which way they looked, when the player sat down.
    mut from: Local<Option<(Vec3, [f32; 2])>>,
) {
    let seat = evening.view.seats.player.map(|(_, spot)| spot);
    if seat.is_none() && evening.down <= 0.0 {
        if from.take().is_some() {
            camera.translation = Vec3::new(0.0, EYE_OFFSET, 0.0);
            evening.last = None;
        }
        return;
    }
    let (mut body, mut controller) = player.into_inner();
    let seconds = time.delta_secs();
    // Down on a seat, over to another one, or up.
    let (spot, down) = match seat {
        Some(spot) => {
            if evening.last != Some(spot) {
                let eye = body.transform_point(camera.translation);
                *from = Some((eye, [controller.yaw(), controller.pitch()]));
                evening.last = Some(spot);
                evening.down = 0.0;
                let position = land.over(seats::gets_up_at(&spot).as_vec3());
                teleports.write(TeleportPlayer {
                    position,
                    yaw_degrees: controller.yaw().to_degrees(),
                    pitch_degrees: controller.pitch().to_degrees(),
                    fly: false,
                });
            }
            (spot, (evening.down + seconds / SIT_DOWN_SECONDS).min(1.0))
        }
        None => {
            let Some(spot) = evening.last else {
                evening.down = 0.0;
                return;
            };
            (spot, (evening.down - seconds / GET_UP_SECONDS).max(0.0))
        }
    };
    evening.down = down;
    let Some(there) = eyes(&land, &spot) else {
        return;
    };
    let t = down * down * (3.0 - 2.0 * down);
    let standing = body.transform_point(Vec3::new(0.0, EYE_OFFSET, 0.0));
    let (began, way) = from.unwrap_or((standing, [controller.yaw(), controller.pitch()]));
    let eye = if seat.is_some() {
        if down < 1.0 {
            // One looks at the table as one sits down, and after that wherever one likes.
            let yaw = spot.yaw() as f32;
            let pitch = way[1] + (-0.14 - way[1]) * t;
            controller.face(way[0] + turn(way[0], yaw) * t, pitch);
            body.rotation = Quat::from_rotation_y(controller.yaw());
            camera.rotation = Quat::from_rotation_x(controller.pitch());
        }
        began.lerp(there, t)
    } else {
        standing.lerp(there, t)
    };
    camera.translation = body.rotation.inverse() * (eye - body.translation);
}

/// The shortest turn from `a` to `b`.
fn turn(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(2.0 * PI) - PI
}
