//! The player in a bed of their own (`features/implemented/eget_rum.md`, R3; the night itself is
//! `cathedral_sim::sleep`).
//!
//! P by the bed lays the head on the pillow: the camera goes down there, and one may look about,
//! choose the bell to wake to with the wheel or the brackets, and get up again with the keys that
//! one walks with. P once more shuts the eyes. When it is dark the engine is asked to sleep, and
//! its pump (`smart_actors/local_engine.rs`) lives the night through as fast as the computer can,
//! while the hour stands dimly in the dark and each bell is heard from far away. Any key wakes.
//!
//! In the morning the city is another hour's, so the host forgets the old one and is told
//! everything anew, as it is after a load ([`WorldLoaded`]). The opening picture is then behind
//! these lids, and the eyes open when it has gone.
//!
//! Something else may have the dark to itself before the night begins, a dream for one: it asks
//! [`Sleep::hold`] for it when [`Sleep::is_dark`], the lids are taken away and the city stands
//! still until [`Sleep::let_go`].

use std::{f32::consts::PI, time::Duration};

use bevy::{
    audio::{AudioPlugin, AudioSinkPlayback, Volume},
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::{
    Office,
    clock::WorldTime,
    rooms::DoorState,
    sleep::{Waking, slept_for, usual_bell},
    tenancy::DOOR,
};

use crate::{
    city::pillow,
    controller::{EYE_OFFSET, PlayerCamera, PlayerController},
    fonts::CathedralFonts,
    ground::Land,
    map::MapState,
    opening::Opening,
    smart_actors::{
        ChatInputSet, SmartActorRuntime, SmartActorSet, WorldClockState, keepsakes::Keepsakes,
        lodging::PlayerLodging, model::WorldMirror, saving::SaveRequest,
    },
};

/// The slot that the city is saved to when the player wakes.
pub const SLOT: &str = "room";

const LIE_DOWN_SECONDS: f32 = 1.5;
const GET_UP_SECONDS: f32 = 1.1;
/// The eyes fall to, come up once more, and shut.
const FALL_ASLEEP_SECONDS: f32 = 3.2;
const WAKE_SECONDS: f32 = 2.4;
/// Somebody shouts, and the eyes are open.
const START_UP_SECONDS: f32 = 0.5;
/// The head lies a little over on the cheek.
const ON_THE_CHEEK: f32 = 0.10;
/// So far may one turn the head on the pillow, to each side and up and down.
const TURN: [f32; 2] = [1.25, 0.95];
/// Nobody lies in a bed that is so far off.
const TAKEN_AWAY_M: f32 = 4.0;
/// Nothing but the dark, behind the lids.
const DARK: Color = Color::srgb(0.010, 0.008, 0.012);
const WORDS: Color = Color::srgb(0.62, 0.53, 0.38);
/// The bell is at the other end of a dream.
const FAR_BELL: f32 = 0.14;
const STROKE_SECONDS: f64 = 0.55;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// On their feet, and the bed is a bed.
    Up,
    /// On the pillow, or on the way there, with the eyes open.
    Lying,
    /// The eyes fall to. What is left of it, from 1 to 0.
    Falling(f32),
    /// Dark, before the night. The engine has been asked, or has not.
    Dark { asked: bool },
    /// The night runs.
    Night,
    /// Awake, and the city is still behind the opening picture. What is left of the lids, and how
    /// long they take.
    Waking { left: f32, seconds: f32 },
    /// On the way up from the pillow.
    Rising,
}

/// What is asked of the engine (`smart_actors/lodging.rs`).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) enum SleepRequest {
    Until(Office),
    /// Before the bell.
    Wake,
}

/// Where the player is between lying down and getting up.
#[derive(Resource, Debug, Clone)]
pub struct Sleep {
    stage: Stage,
    /// How far down on the pillow the head is, from 0 to 1.
    down: f32,
    /// The bell to wake to.
    until: Office,
    held: bool,
    /// Where the clock of the night is, which nobody else is told.
    hour: Option<Hour>,
    /// Somebody pressed a key in the night.
    called: bool,
    /// What the player is told on the pillow in the morning.
    word: Option<String>,
    /// Strokes still to be heard, in seconds of the app.
    strokes: Vec<f64>,
}

impl Default for Sleep {
    fn default() -> Self {
        Self {
            stage: Stage::Up,
            down: 0.0,
            until: Office::Dayspring,
            held: false,
            hour: None,
            called: false,
            word: None,
            strokes: Vec::new(),
        }
    }
}

/// An hour of the night.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hour {
    pub day: i64,
    pub fraction: f64,
    pub office: Office,
}

impl Hour {
    fn clock(self) -> String {
        let minutes = (self.fraction * 1440.0).floor() as i64;
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

impl Sleep {
    /// Whether the player has their feet to themselves.
    pub fn is_up(&self) -> bool {
        self.stage == Stage::Up
    }

    /// Whether the head is on the pillow with the eyes open, and may be turned.
    fn looks_about(&self) -> bool {
        self.stage == Stage::Lying
    }

    /// Nothing is seen but the dark, and the night has not begun: whoever wants the dark for a
    /// dream takes it now.
    pub fn is_dark(&self) -> bool {
        matches!(self.stage, Stage::Dark { .. })
    }

    /// Keep the night waiting, and take the lids away. Only while it [`Self::is_dark`].
    pub fn hold(&mut self) {
        self.held = self.is_dark();
    }

    /// Give the dark back. The night begins.
    pub fn let_go(&mut self) {
        self.held = false;
    }

    /// Somebody whose eyes have just shut.
    #[cfg(test)]
    pub(crate) fn in_the_dark() -> Self {
        Self {
            stage: Stage::Dark { asked: false },
            down: 1.0,
            ..default()
        }
    }

    /// Whether the dark is somebody else's, and the city stands still.
    pub fn is_held(&self) -> bool {
        self.held
    }

    /// Whether the engine is to live the night as fast as it can.
    pub fn is_night(&self) -> bool {
        self.stage == Stage::Night
    }

    /// Nobody sees, hears or does anything but wake.
    fn is_gone(&self) -> bool {
        !self.held
            && matches!(
                self.stage,
                Stage::Dark { .. } | Stage::Night | Stage::Waking { .. }
            )
    }

    /// From when the eyes begin to fall to until they are open again. Any key is for waking then.
    pub fn has_heavy_lids(&self) -> bool {
        !matches!(self.stage, Stage::Up | Stage::Lying | Stage::Rising)
    }

    /// Whether the head is on the pillow and P would shut the eyes.
    #[cfg(test)]
    pub(crate) fn may_shut(&self) -> bool {
        self.looks_about() && self.down >= 1.0
    }

    /// The head is on the pillow.
    #[cfg(test)]
    pub(crate) fn in_bed() -> Self {
        Self {
            stage: Stage::Lying,
            down: 1.0,
            ..default()
        }
    }

    /// What the clock of the night says, if it runs.
    #[cfg(test)]
    pub(crate) fn hour(&self) -> Option<Hour> {
        self.hour
    }

    /// The engine has shut the player's eyes.
    pub(crate) fn fell_asleep(&mut self) {
        self.stage = Stage::Night;
        self.called = false;
        self.hour = None;
    }

    /// The engine would not have it, or it is gone, or a dream has woken the sleeper.
    pub(crate) fn refused(&mut self) {
        if self.is_dark() || self.is_night() {
            self.held = false;
            self.stage = Stage::Waking {
                left: 1.0,
                seconds: START_UP_SECONDS,
            };
        }
    }

    /// The clock of the night went on. Nobody else is told.
    pub(crate) fn keeps(&mut self, hour: Hour, now: f64) {
        if self.hour.is_some_and(|before| before.office != hour.office) {
            let strokes = (0..hour.office.ordinal()).map(|k| now + f64::from(k) * STROKE_SECONDS);
            self.strokes = strokes.collect();
        }
        self.hour = Some(hour);
    }

    /// The engine has woken the player after so many days. The bell that has just rung does so again
    /// after a whole day, so it is another one that is chosen now.
    pub(crate) fn woke(&mut self, by: Waking, slept: f64) {
        let seconds = match &by {
            Waking::Roused(_) => START_UP_SECONDS,
            Waking::Bell(_) | Waking::Themselves => WAKE_SECONDS,
        };
        if let Waking::Bell(office) = &by {
            self.until = usual_bell(WorldTime::at_office(0, *office));
        }
        let slept = slept_for(slept);
        self.strokes.clear();
        self.word = Some(match by {
            Waking::Bell(office) => format!("{} rings. You slept {slept}.", office.label()),
            Waking::Themselves => format!("You wake in the dark, after {slept}."),
            Waking::Roused(why) => format!("You start up. {}", cathedral_sim::cap_first(&why)),
        });
        self.stage = Stage::Waking { left: 1.0, seconds };
    }

    /// How much of the sight the lids cover, from 0 to 1.
    fn lids(&self) -> f32 {
        match self.stage {
            _ if self.held => 0.0,
            Stage::Up | Stage::Lying | Stage::Rising => 0.0,
            Stage::Falling(left) => heavy(1.0 - left),
            Stage::Dark { .. } | Stage::Night => 1.0,
            Stage::Waking { left, .. } => left * left * (3.0 - 2.0 * left),
        }
    }

    /// Step the bell to wake to by `steps`, among the seven that ring within a day of `now`.
    fn step_bell(&mut self, now: WorldTime, steps: i32) {
        let mut bells = Office::ALL.to_vec();
        bells.sort_by(|a, b| now.next_ringing(*a).total_cmp(&now.next_ringing(*b)));
        let at = bells.iter().position(|bell| *bell == self.until);
        let at = at.unwrap_or(0) as i32 + steps;
        self.until = bells[at.clamp(0, bells.len() as i32 - 1) as usize];
    }
}

/// How far the lids are shut `t` of the way to sleep: down, up once more, and shut.
fn heavy(t: f32) -> f32 {
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let (first, back, last) = (
        ease(t / 0.38),
        ease((t - 0.38) / 0.22),
        ease((t - 0.62) / 0.38),
    );
    let once = 0.72 * first - 0.42 * back;
    once + (1.0 - once) * last
}

/// Run condition: the player is on their feet.
pub fn is_up(sleep: Option<Res<Sleep>>) -> bool {
    sleep.is_none_or(|sleep| sleep.is_up())
}

/// Run condition: the mouse turns the head, on their feet or on the pillow.
pub fn looks_about(sleep: Option<Res<Sleep>>) -> bool {
    sleep.is_none_or(|sleep| sleep.is_up() || sleep.looks_about())
}

/// What the game's clock says, as the sim reads it.
fn time_of(clock: &WorldClockState) -> WorldTime {
    WorldTime {
        day: clock.day,
        fraction: clock.fraction,
        office: clock.office,
        weekday: clock.weekday,
    }
}

pub struct SleepPlugin;

impl Plugin for SleepPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sleep>()
            .add_message::<SleepRequest>()
            .add_systems(Startup, hang_the_lids)
            .add_systems(
                PreUpdate,
                // What the chat box has eaten is no key of ours.
                take_the_keys.after(ChatInputSet),
            )
            .add_systems(
                RunFixedMainLoop,
                lay_the_head
                    .after(crate::controller::interpolate_player)
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            )
            .add_systems(Update, go_on)
            .add_systems(
                PostUpdate,
                draw_the_lids
                    .after(SmartActorSet::DrainBridge)
                    .after(crate::opening::OpeningSet),
            );
        if app.is_plugin_added::<AudioPlugin>() {
            app.add_systems(Update, toll.after(go_on))
                .add_systems(Last, shut_the_ears);
        }
    }
}

/// P at the bed, and every key that is pressed in it. What is pressed in the dark is for waking
/// alone, and nobody else gets it.
#[allow(clippy::too_many_arguments)]
fn take_the_keys(
    mut sleep: ResMut<Sleep>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut wheel: ResMut<AccumulatedMouseScroll>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    runtime: Option<Res<SmartActorRuntime>>,
    lodging: Option<Res<PlayerLodging>>,
    (keepsakes, map): (Option<Res<Keepsakes>>, Option<Res<MapState>>),
    clock: Option<Res<WorldClockState>>,
) {
    if sleep.held {
        return;
    }
    if sleep.is_gone() {
        let pressed =
            keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some();
        sleep.bypass_change_detection().called |= pressed;
        keys.bypass_change_detection().reset_all();
        mouse.bypass_change_detection().reset_all();
        wheel.delta = Vec2::ZERO;
        return;
    }
    let free = cursor
        .single()
        .is_ok_and(|cursor| cursor.grab_mode != CursorGrabMode::None);
    if !free || !runtime.is_some_and(|runtime| runtime.interactions_enabled()) {
        return;
    }
    let Some(now) = clock
        .filter(|clock| clock.present)
        .map(|clock| time_of(&clock))
    else {
        return;
    };
    match sleep.stage {
        Stage::Up => {
            // By the bed there is nobody to pay, and the keeper's own line goes first.
            let bed = lodging.is_some_and(|lodging| lodging.bed && lodging.chance.is_none());
            // A candle by the bed is put out with the same key.
            let candle = keepsakes.is_some_and(|keepsakes| keepsakes.burns().is_some());
            // And with the map in both hands nobody lies down.
            let map = map.is_some_and(|map| map.open);
            if bed && !candle && !map && keys.clear_just_pressed(KeyCode::KeyP) {
                sleep.stage = Stage::Lying;
                sleep.until = usual_bell(now);
                sleep.word = None;
            }
        }
        Stage::Lying => {
            // The hands are under the blanket.
            for hand in [KeyCode::KeyM, KeyCode::KeyQ, KeyCode::KeyE] {
                keys.clear_just_pressed(hand);
            }
            let walk = [
                KeyCode::KeyW,
                KeyCode::KeyA,
                KeyCode::KeyS,
                KeyCode::KeyD,
                KeyCode::Space,
            ];
            if keys.any_just_pressed(walk) {
                sleep.stage = Stage::Rising;
            } else if keys.clear_just_pressed(KeyCode::KeyP) && sleep.down >= 1.0 {
                sleep.stage = Stage::Falling(1.0);
                sleep.word = None;
            }
            let later = i32::from(keys.clear_just_pressed(KeyCode::BracketRight))
                - i32::from(keys.clear_just_pressed(KeyCode::BracketLeft));
            let turned = -wheel.delta.y.signum() as i32 * i32::from(wheel.delta.y != 0.0);
            if later + turned != 0 {
                sleep.step_bell(now, (later + turned).signum());
                sleep.word = None;
            }
            wheel.delta = Vec2::ZERO;
        }
        Stage::Falling(_) => {
            // Any key, and one is awake again after all.
            if keys.get_just_pressed().next().is_some() {
                keys.reset_all();
                sleep.stage = Stage::Lying;
            }
        }
        _ => {}
    }
}

/// From one stage to the next, as the time goes.
fn go_on(
    time: Res<Time>,
    mut sleep: ResMut<Sleep>,
    opening: Option<ResMut<Opening>>,
    mut asks: MessageWriter<SleepRequest>,
    mut saves: MessageWriter<SaveRequest>,
) {
    if sleep.is_up() || sleep.held {
        return;
    }
    let seconds = time.delta_secs();
    match sleep.stage {
        Stage::Up => {}
        Stage::Lying => {
            if sleep.down < 1.0 {
                sleep.down = (sleep.down + seconds / LIE_DOWN_SECONDS).min(1.0);
            }
        }
        Stage::Rising => {
            sleep.down -= seconds / GET_UP_SECONDS;
            if sleep.down <= 0.0 {
                sleep.down = 0.0;
                sleep.word = None;
                sleep.stage = Stage::Up;
            }
        }
        Stage::Falling(left) => {
            let left = left - seconds / FALL_ASLEEP_SECONDS;
            sleep.stage = if left > 0.0 {
                Stage::Falling(left)
            } else {
                Stage::Dark { asked: false }
            };
        }
        // A frame of the dark goes by before the engine is asked, so that somebody may hold it.
        Stage::Dark { asked: false } => {
            asks.write(SleepRequest::Until(sleep.until));
            sleep.stage = Stage::Dark { asked: true };
        }
        Stage::Dark { asked: true } => {}
        Stage::Night => {
            if std::mem::take(&mut sleep.called) {
                asks.write(SleepRequest::Wake);
            }
        }
        Stage::Waking { left, seconds: all } => {
            // The picture behind the lids goes as soon as the city could be seen.
            if let Some(mut opening) = opening {
                if opening.is_dark() {
                    return;
                }
                if opening.is_up() {
                    *opening = Opening::Gone;
                }
            }
            if left >= 1.0 && sleep.word.is_some() {
                saves.write(SaveRequest { slot: SLOT.into() });
            }
            let left = left - seconds.min(0.05) / all;
            sleep.stage = if left > 0.0 {
                Stage::Waking { left, seconds: all }
            } else {
                Stage::Lying
            };
        }
    }
}

/// The eyes are where the head is: between standing by the bed and the pillow. On the pillow one
/// may look about, but not behind.
fn lay_the_head(
    mut sleep: ResMut<Sleep>,
    land: Land,
    player: Single<(&mut Transform, &mut PlayerController), Without<PlayerCamera>>,
    mut camera: Single<&mut Transform, (With<PlayerCamera>, Without<PlayerController>)>,
    mut from: Local<Option<[f32; 2]>>,
) {
    if sleep.held {
        return;
    }
    if sleep.is_up() {
        if from.take().is_some() {
            camera.translation = Vec3::new(0.0, EYE_OFFSET, 0.0);
            camera.rotation = Quat::from_rotation_x(player.into_inner().1.pitch());
        }
        return;
    }
    let (mut body, mut controller) = player.into_inner();
    let pillow = pillow();
    let [eye, sight] = [pillow.eye, pillow.sight].map(|at| land.over(at));
    let way = (sight - eye).normalize();
    let there = [(-way.x).atan2(-way.z), way.y.asin()];
    // Somebody has been taken away from the bed, by the law or by a script.
    if body.translation.distance(eye) > TAKEN_AWAY_M {
        *sleep = default();
        return;
    }
    let from = from.get_or_insert([controller.yaw(), controller.pitch()]);
    let t = sleep.down * sleep.down * (3.0 - 2.0 * sleep.down);
    if sleep.stage == Stage::Lying && sleep.down >= 1.0 {
        // The mouse has turned the head by now, if it is to be turned.
        let yaw = there[0] + turn(there[0], controller.yaw()).clamp(-TURN[0], TURN[0]);
        let pitch = there[1] + (controller.pitch() - there[1]).clamp(-TURN[1], TURN[1]);
        controller.face(yaw, pitch);
        *from = [yaw, pitch];
    } else if sleep.stage == Stage::Lying {
        let yaw = from[0] + turn(from[0], there[0]) * t;
        controller.face(yaw, from[1] + (there[1] - from[1]) * t);
    }
    body.rotation = Quat::from_rotation_y(controller.yaw());
    let standing = Vec3::new(0.0, EYE_OFFSET, 0.0);
    let lying = body.rotation.inverse() * (eye - body.translation);
    camera.translation = standing.lerp(lying, t);
    camera.rotation =
        Quat::from_rotation_x(controller.pitch()) * Quat::from_rotation_z(ON_THE_CHEEK * t);
}

/// The shortest turn from `a` to `b`.
fn turn(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(2.0 * PI) - PI
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Part {
    Whole,
    /// The dark that comes over everything as the eyes get heavy.
    Dusk,
    Upper,
    Lower,
    Hour,
    Word,
}

fn hang_the_lids(mut commands: Commands, fonts: Res<CathedralFonts>) {
    let clear = DARK.with_alpha(0.0);
    let lid = |part: Part, top: bool| {
        let stops = [
            ColorStop::new(DARK, percent(0)),
            ColorStop::new(DARK, percent(78)),
            ColorStop::new(clear, percent(100)),
        ];
        let lashes = if top {
            LinearGradient::to_bottom(stops.to_vec())
        } else {
            LinearGradient::to_top(stops.to_vec())
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(0),
            ..default()
        };
        if top {
            node.top = px(0);
        } else {
            node.bottom = px(0);
        }
        (
            part,
            node,
            Pickable::IGNORE,
            BackgroundGradient::from(lashes),
        )
    };
    let words = |part: Part, font: FontSource, size: f32| {
        (
            part,
            Text::default(),
            TextFont {
                font,
                font_size: FontSize::Vw(size),
                ..default()
            },
            TextColor(WORDS),
            TextLayout::justify(Justify::Center),
        )
    };
    commands
        .spawn((
            Name::new("Eyelids"),
            Part::Whole,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            // Over the opening picture, which comes back in the morning.
            GlobalZIndex(110),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .with_children(|eyes| {
            eyes.spawn((
                Part::Dusk,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(clear),
                Pickable::IGNORE,
            ));
            eyes.spawn(lid(Part::Upper, true));
            eyes.spawn(lid(Part::Lower, false));
            eyes.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    padding: UiRect::bottom(vh(12)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::End,
                    row_gap: vh(1.2),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|lines| {
                lines.spawn(words(Part::Hour, fonts.display(), 2.2));
                lines.spawn(words(Part::Word, fonts.body(), 1.25));
            });
        });
}

/// What is written over the pillow and in the dark: the hour, and what the keys do.
fn words(sleep: &Sleep, now: WorldTime, unlocked: bool) -> [String; 2] {
    match sleep.stage {
        Stage::Lying if sleep.down >= 1.0 => {
            let away = now.next_ringing(sleep.until) - now.game_days();
            let bell = sleep.until;
            let hours = (bell.start_fraction() * 24.0).round() as i64;
            let head = format!("Wake at {}, {hours:02}:00", bell.label());
            let mut rest = format!(
                "in {}     P: sleep     wheel or [ ]: another bell     W: get up",
                slept_for(away)
            );
            if unlocked {
                rest = format!("Your door is not locked.\n{rest}");
            }
            if let Some(word) = &sleep.word {
                rest = format!("{word}\n{rest}");
            }
            [head, rest]
        }
        Stage::Night => match sleep.hour {
            Some(hour) => [hour.clock(), hour.office.label().to_string()],
            None => default(),
        },
        _ => default(),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_the_lids(
    sleep: Res<Sleep>,
    clock: Option<Res<WorldClockState>>,
    mirror: Option<Res<WorldMirror>>,
    mut parts: Query<(
        &Part,
        Option<&mut Node>,
        Option<&mut Visibility>,
        Option<&mut BackgroundColor>,
        Option<&mut Text>,
        Option<&mut TextColor>,
    )>,
) {
    let shown = !sleep.is_up() && !sleep.held;
    let lids = sleep.lids();
    let now = clock
        .filter(|clock| clock.present)
        .map(|clock| time_of(&clock));
    let unlocked = mirror.is_some_and(|mirror| mirror.door(DOOR) != DoorState::Locked);
    let lines = now.map_or_else(Default::default, |now| words(&sleep, now, unlocked));
    for (part, node, visibility, ground, text, colour) in &mut parts {
        match part {
            Part::Whole => {
                let to = if shown {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if let Some(mut visibility) = visibility {
                    visibility.set_if_neq(to);
                }
            }
            Part::Dusk => {
                if let Some(mut ground) = ground {
                    ground.set_if_neq(BackgroundColor(DARK.with_alpha(0.8 * lids * lids)));
                }
            }
            // The lower one meets it below the middle. Shut, they lie over each other.
            Part::Upper | Part::Lower => {
                let share = if *part == Part::Upper { 0.82 } else { 0.50 };
                let to = percent(100.0 * share * lids);
                if let Some(mut node) = node
                    && node.height != to
                {
                    node.height = to;
                }
            }
            Part::Hour | Part::Word => {
                let line = &lines[usize::from(*part == Part::Word)];
                if let Some(mut text) = text
                    && text.0 != *line
                {
                    text.0.clone_from(line);
                }
                let strong = if sleep.is_night() { 0.34 } else { 0.95 };
                if let Some(mut colour) = colour {
                    colour.set_if_neq(TextColor(WORDS.with_alpha(strong)));
                }
            }
        }
    }
}

/// A bell in somebody's sleep.
#[derive(Component)]
pub(crate) struct FarBell;

fn toll(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AssetServer>,
    mut sleep: ResMut<Sleep>,
) {
    let now = time.elapsed_secs_f64();
    if sleep.strokes.first().is_none_or(|due| *due > now) {
        return;
    }
    sleep.strokes.remove(0);
    commands.spawn((
        Name::new("Far bell"),
        FarBell,
        AudioPlayer::new(assets.load(crate::soundscape::TOWN_BELL)),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(FAR_BELL)),
    ));
}

/// The sounds of the evening fall away one by one as the eyes fall to, and come back so. The far
/// bell is heard all night. A dream has a silence of its own.
pub(crate) fn shut_the_ears(
    sleep: Res<Sleep>,
    mut ours: Local<bool>,
    plain: Query<(Entity, &mut AudioSink), Without<FarBell>>,
    placed: Query<(Entity, &mut SpatialAudioSink), Without<FarBell>>,
) {
    let lids = sleep.lids();
    if sleep.held || lids <= 0.0 && !*ours {
        return;
    }
    *ours = lids > 0.0;
    // Each has its own moment, somewhere between heavy lids and none.
    let silent = |entity: Entity| {
        let own = (entity.index_u32().wrapping_mul(2_654_435_769) >> 24) as f32 / 255.0;
        lids > 0.45 + 0.5 * own
    };
    for (entity, mut sink) in plain {
        hush(&mut *sink, silent(entity));
    }
    for (entity, mut sink) in placed {
        hush(&mut *sink, silent(entity));
    }
}

fn hush(sink: &mut impl AudioSinkPlayback, silent: bool) {
    if silent != sink.is_muted() {
        if silent {
            sink.mute();
        } else {
            sink.unmute();
        }
    }
}

/// How long the engine may take of one frame of the night, in which there is nothing to see but
/// the hour.
pub(crate) const NIGHT_BUDGET: Duration = Duration::from_millis(70);

#[cfg(test)]
mod tests;
