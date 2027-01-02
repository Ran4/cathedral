//! Agent drive mode: `CATHEDRAL_DRIVE` scripts the game from the inside so
//! Claude and CI can verify changes without synthetic X11 input.
//!
//! The env var holds a `;`-separated list of actions (`key Escape`,
//! `click Continue`, `shot menu_open`, `sleep 2`, `wait-online`, `sound
//! town_bell`, `quit`).
//! Actions inject real `ButtonInput<KeyCode>` presses and `Interaction`
//! transitions, so every existing keybinding and button handler works
//! unchanged. Each fired action prints a `[drive] 3.2s key Escape` line to
//! stdout as the evidence trail (mirrored into the session's `logs.jsonl`);
//! `shot` PNGs land in the session's `screenshots/` directory. Without the
//! env var the plugin is never added and there is zero behavior change.

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::{ButtonState, InputSystems};
use bevy::prelude::*;
use bevy::reflect::enums::{DynamicEnum, DynamicVariant};
use bevy::reflect::{TypeInfo, Typed};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::ui::UiSystems;
use bevy::window::PrimaryWindow;
use cathedral_sim::{StatusKind, WeatherKind, tenancy::Staged};

use crate::controller::{EYE_OFFSET, PlayerController, TeleportPlayer};
use crate::dream::{DreamPoke, FallAsleep, Goal};
use crate::ground::Land;
use crate::lantern::LanternOrder;
use crate::map::PointOnMap;
use crate::opening::Opening;
use crate::session_log;
use crate::smart_actors::SmartActorRuntime;
use crate::smart_actors::WorldClockState;
use crate::smart_actors::actors::ActorView;
use crate::smart_actors::bridge::{BridgeCommand, BridgeHandle};
use crate::smart_actors::local_engine::LocalEngine;
use crate::smart_actors::model::{ActorId, Position};
use crate::smart_actors::saving::{LoadRequest, SaveRequest};
use crate::soundscape::{BellPattern, SoundscapeCue};

pub const DRIVE_ENV: &str = "CATHEDRAL_DRIVE";
pub const SHOT_ENV: &str = "CATHEDRAL_SHOT";
pub const TIMEOUT_ENV: &str = "CATHEDRAL_DRIVE_TIMEOUT";

/// Default spacing between actions; every action is additionally at least one
/// frame apart because the scheduler fires at most one directive per tick.
const ACTION_SPACING: f64 = 0.5;
const WAIT_ONLINE_TIMEOUT: f64 = 30.0;
const AUTO_QUIT_DELAY: f64 = 2.0;
const DEFAULT_RUN_TIMEOUT: f64 = 60.0;

/// Where the script presses keys and everything else that it does.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct DriveSet;

pub struct DrivePlugin {
    actions: Vec<Action>,
    timeout: Duration,
}

impl DrivePlugin {
    /// Builds the plugin from `CATHEDRAL_DRIVE` or the `CATHEDRAL_SHOT`
    /// shorthand. Returns `None` when neither is set. A malformed script or
    /// timeout terminates the process immediately: half a script must never
    /// run and pass for the whole one.
    pub fn from_env() -> Option<Self> {
        let script = match std::env::var(DRIVE_ENV) {
            Ok(script) => script,
            Err(_) => shot_shorthand(&std::env::var(SHOT_ENV).ok()?),
        };
        let actions = parse_script(&script).unwrap_or_else(|error| {
            eprintln!("[drive] could not parse {DRIVE_ENV}: {error}");
            std::process::exit(2);
        });
        let timeout = match std::env::var(TIMEOUT_ENV) {
            Ok(raw) => match raw.trim().parse::<f64>() {
                Ok(seconds) if seconds.is_finite() && seconds > 0.0 => seconds,
                _ => {
                    eprintln!(
                        "[drive] invalid {TIMEOUT_ENV} value `{raw}`: expected positive seconds"
                    );
                    std::process::exit(2);
                }
            },
            Err(_) => DEFAULT_RUN_TIMEOUT,
        };
        Some(Self {
            actions,
            timeout: Duration::from_secs_f64(timeout),
        })
    }
}

/// Default stand-off for `frame`: close enough that a body fills the frame,
/// far enough that the whole silhouette (headgear to feet) is in it.
const FRAME_DEFAULT_DISTANCE_M: f32 = 2.6;
/// Camera height above the actor's root for `frame` — roughly chest/chin, so
/// the shot is level rather than looking down on the crown.
const FRAME_EYE_HEIGHT_M: f32 = 0.52;
/// What the framed camera aims at, above the actor root: the sternum, which
/// puts head and feet symmetrically in frame.
const FRAME_LOOK_AT_HEIGHT_M: f32 = 0.30;

/// Where to stand to photograph `actor`, and how to aim.
///
/// The camera is placed on a bearing measured from the actor's own facing
/// (0° = in front of them, looking back at their face), so a script can walk
/// around a body without knowing which way it happens to be turned. Returns
/// `(position, yaw_degrees, pitch_degrees)` in the `tp` convention: yaw 0 looks
/// toward −Z, positive pitch looks up.
///
/// `position` is a *body* position, because that is what a teleport takes: the
/// camera rides [`EYE_OFFSET`] above the player root and no teleport moves it.
/// So the aim is solved for where the eye will be and the body handed back
/// below it — sending the eye's own position would hoist the camera that much
/// higher again and leave the pitch answering a viewpoint nobody looks from.
/// (Framing someone standing on the ground asks for an eye a little below
/// standing height, so the movement sweep floats the player back up onto the
/// pavement; that costs centimetres, not the camera's whole 0.65 m.)
fn frame_view(actor: &Transform, distance: f32, bearing_degrees: f32) -> (Vec3, f32, f32) {
    let facing = actor.rotation * Vec3::NEG_Z;
    let bearing = Quat::from_rotation_y(bearing_degrees.to_radians());
    let mut away = bearing * facing;
    away.y = 0.0;
    let away = away.normalize_or(Vec3::Z);
    let eye = actor.translation + away * distance + Vec3::Y * FRAME_EYE_HEIGHT_M;
    let target = actor.translation + Vec3::Y * FRAME_LOOK_AT_HEIGHT_M;
    let look = target - eye;
    let yaw = (-look.x).atan2(-look.z);
    let pitch = look.y.atan2(look.xz().length());
    (
        eye - Vec3::Y * EYE_OFFSET,
        yaw.to_degrees(),
        pitch.to_degrees(),
    )
}

/// Stdout is the documented evidence trail; the session `logs.jsonl` gets the
/// same line so a parsed session is complete on its own.
fn drive_log(line: &str) {
    println!("{line}");
    session_log::log_line("drive", "INFO", line);
}

impl Plugin for DrivePlugin {
    fn build(&self, app: &mut App) {
        drive_log(&format!(
            "[drive] script has {} action(s); watchdog aborts after {}s",
            self.actions.len(),
            self.timeout.as_secs_f64()
        ));
        spawn_watchdog(self.timeout);
        // Idempotent beside the smart actors' own registration; a run with the
        // cast disabled still parses and logs `save` and `load`.
        app.add_message::<SaveRequest>();
        app.add_message::<LoadRequest>();
        app.add_message::<PointOnMap>();
        app.add_message::<LanternOrder>();
        app.insert_resource(DriveState {
            last_framed: None,
            scheduler: Scheduler::new(self.actions.clone()),
            shot_saved: None,
            pressed_key: None,
            pressed_button: None,
            held_keys: Vec::new(),
        })
        .add_systems(
            PreUpdate,
            // After InputSystems so the injected press survives the frame's
            // `ButtonInput` clear, and after UiSystems::Focus so an injected
            // `Interaction::Pressed` is not overwritten until the focus
            // system naturally resets it (to None) on the next frame. Before
            // the chat box, which reads (and then eats) the frame's keyboard.
            run_drive_script
                .in_set(DriveSet)
                .after(InputSystems)
                .after(UiSystems::Focus)
                .before(crate::smart_actors::ChatInputSet),
        );
    }
}

/// A hung run (GPU stall, engine deadlock, window that never opens) must not
/// strand a background process; systems may not be ticking at all, so the
/// watchdog lives on a plain OS thread and hard-aborts.
fn spawn_watchdog(timeout: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(timeout);
        let message = format!(
            "[drive] watchdog: run exceeded {}s; aborting",
            timeout.as_secs_f64()
        );
        eprintln!("{message}");
        session_log::log_line("drive", "ERROR", &message);
        std::process::exit(124);
    });
}

#[derive(Debug, Clone, PartialEq)]
enum Action {
    Key(KeyCode),
    /// Press a mouse button for one frame: `mouse Right` is the right-click
    /// that holds the quickbar's selected item out to whoever is in reach.
    Mouse(MouseButton),
    /// Turn the mouse wheel this many lines toward the end of what is on show
    /// (negative: back toward its start), as `wheel 1000` reaches the foot of
    /// the journal's Case page.
    Wheel(f32),
    /// Hold a key or chord for a duration. `hold KeyW 20` walks forward,
    /// `hold-sim ShiftLeft+KeyW 0.4` sprints for 0.4 simulation seconds
    /// even when the frame catch-up limit slows the virtual clock.
    Hold {
        keys: Vec<KeyCode>,
        seconds: f64,
        simulated: bool,
    },
    /// Inject text as a raw `KeyboardInput` message, the stream the chat box
    /// reads. `;` cannot appear in the text — it separates script actions.
    Type(String),
    Click(String),
    Shot(String),
    Sleep(f64),
    /// Lay the player's finger on the map in their hands, on a place by its name
    /// or its `x z` in the plan, or lift it. Takes the map up if it is not.
    Map(Option<String>),
    /// Do with the player's lantern what Q would. `lit` lights it where there is no fire.
    Lantern(LanternOrder),
    /// Wait on the existing virtual clock; never advance or unpause it.
    SleepSim(f64),
    WaitOnline,
    /// Emit a catalog world sound at the player's position. The honest
    /// stand-in for world causes the sim does not model yet — nothing rings
    /// the town bell (no clock, no calendar), so drive scripts do.
    Sound(String),
    /// Ring one of the two civic bells from its own tower. The stand-in for
    /// the funeral and proclamation transactions the sim does not model yet:
    /// the Scold's curfew has a real clock trigger, but its summons and Maren
    /// Smallvoice's name-knell wait on events nothing yet raises.
    Bell(BellPattern),
    /// Set a carriage body status (`features/npc_bodies.md` §8) on the named
    /// character, so a drunk/weary walk can be eyeballed. The stand-in for the
    /// ale the sim does not model yet — like `Sound`, a developer poke.
    Status {
        name: String,
        kind: StatusKind,
        value: f64,
    },
    /// Stage an arrest (`features/implemented/law_and_order.md` M4): the named
    /// officer takes somebody — the player unless a second handle is given — in
    /// charge for the nearest station. The stand-in for a judgement that is deliberately an
    /// LLM's, and which a scripted run therefore cannot reach: without it the
    /// tether, the grab reflex and the strain meter cannot be looked at at all.
    /// It goes through the same code a real `seize` does, minus that verb's four
    /// preconditions.
    Seize {
        officer: String,
        target: Option<String>,
    },
    /// `chalk <kind> -> <anchor>` (`features/implemented/chalking_the_walls.md` M2): put a
    /// mark on a door or a place by the player's hand. Drawing is otherwise an
    /// LLM's judgement, so this is the only way a scripted run reaches the
    /// forged cross §2.3 is about.
    Chalk {
        kind: String,
        anchor: String,
    },
    /// Give the player an authored telling, or seed a ward's air so a pickup
    /// can be watched. Uses the sim's real receipt and merge path.
    SeedFact {
        fact: String,
        ward: Option<String>,
    },
    /// Start a word by a named mouth. Bypasses the occasion gate and cap while
    /// preserving the sim's single claim constructor and its guardrails.
    RaiseWord {
        who: String,
        topic: String,
        said: String,
    },
    Scrub {
        anchor: String,
    },
    /// Finish the escort at the Stone House (`features/implemented/law_and_order.md` M5).
    /// `seize` alone only ever shows the walk, and the cell is the half of M5
    /// worth looking at: the booking, the posted fee, the bell you are told you
    /// go at, and what walking out of it costs. Goes through the same
    /// `Custody::commit` and arrival announcement a real arrival does.
    Commit {
        target: Option<String>,
    },
    /// The room above the Ox, as it is after days (`features/implemented/eget_rum.md`): `let`,
    /// `late <days>`, `licence` or `linen`.
    Room(Staged),
    /// `evening <part> <what>`: the short way to something of an evening at the Ox
    /// (`cathedral_sim::evening::stage`), such as `evening guests now`.
    Evening(String),
    /// Force the sim-owned weather authority, or clear back to its timeline.
    Weather {
        kind: Option<WeatherKind>,
        intensity: Option<f64>,
    },
    /// Teleport the player to a world position and aim the view. Yaw 0 looks
    /// toward -Z, positive pitch looks up; flight engages so the pose holds.
    Tp {
        position: Vec3,
        yaw_degrees: f32,
        pitch_degrees: f32,
    },
    /// Hang over the game scratched in the stone of the Cut, with the crosshair on a point of it or
    /// on its middle (`features/implemented/kvarnspelet.md`).
    Stone(String),
    /// Frame a named actor for a portrait shot: stand off their *front* by
    /// `distance` metres at eye height and look back at them. The handle is a
    /// case-insensitive substring of the display name or the actor id; the
    /// bearing offsets the camera around them (0° dead ahead, 90° to their
    /// left, 180° behind), so one script can capture a body from every side.
    /// The stand-in for a model viewer the game does not have — actors walk,
    /// so a fixed `tp` cannot hold a body in shot.
    Frame {
        handle: String,
        distance: f32,
        bearing_degrees: f32,
    },
    /// `dream` falls asleep at once and dreams of being a raven, `dream fly <flock|shores|nest|window|x
    /// y z>` lets it fly by itself, and `dream at <x> <y> <z> [yaw [pitch]]` puts it there.
    Dream(DreamWord),
    /// Checkpoint the city into a save slot (D06), as the quicksave key does.
    Save(String),
    /// Replace the running city with a save slot, as the quickload key does.
    Load(String),
    Quit,
}

/// What a script can do to the dream.
#[derive(Debug, Clone, Copy, PartialEq)]
enum DreamWord {
    Sleep,
    Poke(DreamPoke),
}

impl DreamWord {
    fn describe(self) -> String {
        match self {
            Self::Sleep => "dream".into(),
            Self::Poke(DreamPoke::Put { at, yaw, pitch }) => {
                format!("dream at {} {} {} {yaw} {pitch}", at.x, at.y, at.z)
            }
            Self::Poke(DreamPoke::Fly(Goal::To(at))) => {
                format!("dream fly {} {} {}", at.x, at.y, at.z)
            }
            Self::Poke(DreamPoke::Fly(goal)) => format!("dream fly {goal:?}").to_lowercase(),
        }
    }
}

fn parse_dream(argument: &str, statement: &str) -> Result<DreamWord, String> {
    let needs = || {
        format!(
            "`dream` stands alone, or needs `fly <flock|shores|nest|window|x y z>` or `at <x> <y> <z> \
             [yaw [pitch]]`, got `{statement}`"
        )
    };
    let words: Vec<&str> = argument.split_whitespace().collect();
    let Some((&verb, rest)) = words.split_first() else {
        return Ok(DreamWord::Sleep);
    };
    let goal = match (verb, rest) {
        ("fly", ["flock"]) => Some(Goal::Flock),
        ("fly", ["shores"]) => Some(Goal::Shores),
        ("fly", ["window"]) => Some(Goal::Window),
        ("fly", ["nest"]) => Some(Goal::Nest),
        _ => None,
    };
    if let Some(goal) = goal {
        return Ok(DreamWord::Poke(DreamPoke::Fly(goal)));
    }
    let numbers: Result<Vec<f32>, _> = rest.iter().map(|word| word.parse::<f32>()).collect();
    let numbers = numbers.map_err(|_| needs())?;
    let poke = match (verb, &numbers[..]) {
        ("fly", &[x, y, z]) => DreamPoke::Fly(Goal::To(Vec3::new(x, y, z))),
        ("at", &[x, y, z, ref looks @ ..]) if looks.len() <= 2 => DreamPoke::Put {
            at: Vec3::new(x, y, z),
            yaw: looks.first().copied().unwrap_or_default(),
            pitch: looks.get(1).copied().unwrap_or_default(),
        },
        _ => return Err(needs()),
    };
    Ok(DreamWord::Poke(poke))
}

impl Action {
    fn describe(&self) -> String {
        match self {
            Self::Key(key) => format!("key {key:?}"),
            Self::Mouse(button) => format!("mouse {button:?}"),
            Self::Wheel(lines) => format!("wheel {lines}"),
            Self::Hold {
                keys,
                seconds,
                simulated,
            } => {
                let verb = if *simulated { "hold-sim" } else { "hold" };
                let chord = keys
                    .iter()
                    .map(|k| format!("{k:?}"))
                    .collect::<Vec<_>>()
                    .join("+");
                format!("{verb} {chord} {seconds}")
            }
            Self::Type(text) => format!("type {text}"),
            Self::Click(name) => format!("click {name}"),
            Self::Shot(name) => format!("shot {name}"),
            Self::Sleep(seconds) => format!("sleep {seconds}"),
            Self::SleepSim(seconds) => format!("sleep-sim {seconds}"),
            Self::WaitOnline => "wait-online".into(),
            Self::Sound(sound_id) => format!("sound {sound_id}"),
            Self::Bell(BellPattern::ScoldCurfew) => "bell curfew".into(),
            Self::Bell(BellPattern::ScoldSummons) => "bell summons".into(),
            Self::Bell(BellPattern::NameKnell { years }) => format!("bell knell {years}"),
            Self::Status { name, kind, value } => {
                format!("status {name} {}:{value}", kind.as_str())
            }
            Self::Seize { officer, target } => match target {
                Some(target) => format!("seize {officer} -> {target}"),
                None => format!("seize {officer}"),
            },
            Self::Chalk { kind, anchor } => format!("chalk {kind} -> {anchor}"),
            Self::SeedFact { fact, ward } => match ward {
                Some(ward) => format!("seed-fact {fact} -> {ward}"),
                None => format!("seed-fact {fact}"),
            },
            Self::RaiseWord { who, topic, said } => format!("raise-word {who} -> {topic} {said}"),
            Self::Scrub { anchor } => format!("scrub {anchor}"),
            Self::Commit { target } => match target {
                Some(target) => format!("commit {target}"),
                None => "commit".into(),
            },
            Self::Room(what) => match what {
                Staged::Let => "room let".into(),
                Staged::Late(days) => format!("room late {days}"),
                Staged::Licence => "room licence".into(),
                Staged::Linen => "room linen".into(),
            },
            Self::Evening(words) => format!("evening {words}"),
            Self::Weather { kind: None, .. } => "weather timeline".into(),
            Self::Weather {
                kind: Some(kind),
                intensity,
            } => intensity.map_or_else(
                || format!("weather {kind}"),
                |intensity| format!("weather {kind} {intensity}"),
            ),
            Self::Tp {
                position,
                yaw_degrees,
                pitch_degrees,
            } => format!(
                "tp {} {} {} {yaw_degrees} {pitch_degrees}",
                position.x, position.y, position.z
            ),
            Self::Stone(what) => format!("stone {what}"),
            Self::Frame {
                handle,
                distance,
                bearing_degrees,
            } => format!("frame {handle} {distance} {bearing_degrees}"),
            Self::Dream(word) => word.describe(),
            Self::Map(Some(place)) => format!("map point {place}"),
            Self::Map(None) => "map lift".into(),
            Self::Lantern(order) => format!("lantern {order:?}").to_lowercase(),
            Self::Save(slot) => format!("save {slot}"),
            Self::Load(slot) => format!("load {slot}"),
            Self::Quit => "quit".into(),
        }
    }
}

pub fn shot_shorthand(name: &str) -> String {
    format!("wait-online; sleep 2; shot {name}; quit")
}

/// What `wait-online` waits for: the cast, where there is one, and that the opening
/// picture has gone, with or without a cast.
fn online(picture_is_up: bool, cast: Option<bool>) -> Option<bool> {
    if picture_is_up { Some(false) } else { cast }
}

fn parse_script(source: &str) -> Result<Vec<Action>, String> {
    source
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
        .map(parse_statement)
        .collect()
}

fn parse_statement(statement: &str) -> Result<Action, String> {
    let (verb, argument) = match statement.split_once(char::is_whitespace) {
        Some((verb, argument)) => (verb, argument.trim()),
        None => (statement, ""),
    };
    match verb {
        "key" => {
            let key = keycode_from_name(argument)
                .ok_or_else(|| format!("unknown key code `{argument}` in `{statement}`"))?;
            Ok(Action::Key(key))
        }
        "mouse" => match argument {
            "Left" => Ok(Action::Mouse(MouseButton::Left)),
            "Right" => Ok(Action::Mouse(MouseButton::Right)),
            "Middle" => Ok(Action::Mouse(MouseButton::Middle)),
            _ => Err(format!("`mouse` needs Left, Right or Middle, got `{statement}`")),
        },
        "wheel" => match argument.parse::<f32>() {
            Ok(lines) if lines.is_finite() && lines != 0.0 => Ok(Action::Wheel(lines)),
            _ => Err(format!("`wheel` needs a number of lines, got `{statement}`")),
        },
        "hold" | "hold-sim" => {
            let (key_name, duration) = argument
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("`{verb}` needs a key and seconds in `{statement}`"))?;
            let keys = key_name
                .split('+')
                .map(keycode_from_name)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| format!("unknown key code `{key_name}` in `{statement}`"))?;
            match duration.trim().parse::<f64>() {
                Ok(seconds) if seconds.is_finite() && seconds > 0.0 => Ok(Action::Hold {
                    keys,
                    seconds,
                    simulated: verb == "hold-sim",
                }),
                _ => Err(format!("bad hold duration `{duration}` in `{statement}`")),
            }
        }
        "click" if !argument.is_empty() => Ok(Action::Click(argument.into())),
        "click" => Err("`click` needs a name substring, e.g. `click Continue`".into()),
        "type" if !argument.is_empty() => Ok(Action::Type(argument.into())),
        "type" => Err("`type` needs text, e.g. `type Hello there`".into()),
        "shot" => {
            if argument.is_empty() {
                return Err("`shot` needs a file name, e.g. `shot menu_open`".into());
            }
            if argument.contains(['/', '\\']) || argument.contains("..") {
                return Err(format!(
                    "screenshot name `{argument}` must be a plain file name without path separators"
                ));
            }
            Ok(Action::Shot(argument.into()))
        }
        "sleep" => match argument.parse::<f64>() {
            Ok(seconds) if seconds.is_finite() && seconds >= 0.0 => Ok(Action::Sleep(seconds)),
            _ => Err(format!("bad sleep duration `{argument}` in `{statement}`")),
        },
        "sleep-sim" => match argument.parse::<f64>() {
            Ok(seconds) if seconds.is_finite() && seconds >= 0.0 => Ok(Action::SleepSim(seconds)),
            _ => Err(format!(
                "bad simulation sleep duration `{argument}` in `{statement}`"
            )),
        },
        "sound" => {
            if !argument.is_empty()
                && argument
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
            {
                Ok(Action::Sound(argument.into()))
            } else {
                Err(format!(
                    "`sound` needs a catalog sound id like `town_bell`, got `{statement}`"
                ))
            }
        }
        "map" => match argument.split_once(char::is_whitespace) {
            Some(("point", place)) => Ok(Action::Map(Some(place.trim().into()))),
            None if argument == "lift" => Ok(Action::Map(None)),
            _ => Err(format!(
                "`map` needs `point <place>`, `point <x> <z>` or `lift`, got `{statement}`"
            )),
        },
        "lantern" => {
            let order = match argument {
                "up" => LanternOrder::Up,
                "lit" => LanternOrder::Lit,
                "down" => LanternOrder::Down,
                "out" => LanternOrder::Out,
                "away" => LanternOrder::Away,
                _ => {
                    return Err(format!(
                        "`lantern` needs `up`, `lit`, `down`, `out` or `away`, got `{statement}`"
                    ));
                }
            };
            Ok(Action::Lantern(order))
        }
        "bell" => parse_bell(argument, statement),
        "status" => parse_status(argument, statement),
        "seize" => parse_seize(argument, statement),
        "chalk" => parse_chalk(argument, statement),
        "seed-fact" => parse_seed_fact(argument, statement),
        "raise-word" => parse_raise_word(argument, statement),
        "scrub" => {
            if argument.is_empty() {
                Err(format!("`scrub` needs an anchor handle in `{statement}`"))
            } else {
                Ok(Action::Scrub {
                    anchor: argument.to_string(),
                })
            }
        }
        "commit" => Ok(Action::Commit {
            target: (!argument.is_empty()).then(|| argument.to_string()),
        }),
        "room" => parse_room(argument, statement).map(Action::Room),
        "evening" if !argument.is_empty() => Ok(Action::Evening(argument.to_string())),
        "weather" => parse_weather(argument, statement),
        "tp" => {
            let numbers = argument
                .split_whitespace()
                .map(|token| token.parse::<f32>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("bad number in `{statement}`: {error}"))?;
            match numbers[..] {
                [x, y, z] => Ok(Action::Tp {
                    position: Vec3::new(x, y, z),
                    yaw_degrees: 0.0,
                    pitch_degrees: 0.0,
                }),
                [x, y, z, yaw] => Ok(Action::Tp {
                    position: Vec3::new(x, y, z),
                    yaw_degrees: yaw,
                    pitch_degrees: 0.0,
                }),
                [x, y, z, yaw, pitch] => Ok(Action::Tp {
                    position: Vec3::new(x, y, z),
                    yaw_degrees: yaw,
                    pitch_degrees: pitch,
                }),
                _ => Err(format!(
                    "`tp` needs `x y z [yaw_deg [pitch_deg]]`, got `{statement}`"
                )),
            }
        }
        "stone" => {
            // Any flag has the same points on it. Where it lies, the city says when it is built.
            crate::city::Flag::default()
                .from_over(argument)
                .ok_or_else(|| {
                    format!("`stone` needs a point like `D2`, or `middle`, got `{statement}`")
                })?;
            Ok(Action::Stone(argument.to_string()))
        }
        "frame" => parse_frame(argument, statement),
        "dream" => parse_dream(argument, statement).map(Action::Dream),
        "save" | "load"
            if (1..=64).contains(&argument.len())
                && argument
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-') =>
        {
            Ok(if verb == "save" {
                Action::Save(argument.into())
            } else {
                Action::Load(argument.into())
            })
        }
        "save" | "load" => Err(format!(
            "`{verb}` needs a slot name of letters, digits, `_` or `-`, got `{statement}`"
        )),
        "wait-online" if argument.is_empty() => Ok(Action::WaitOnline),
        "quit" if argument.is_empty() => Ok(Action::Quit),
        "wait-online" | "quit" => Err(format!("`{verb}` takes no argument, got `{statement}`")),
        _ => Err(format!("unknown action `{verb}` in `{statement}`")),
    }
}

/// `seize <officer>` — take the player — or `seize <officer> -> <target>`.
///
/// The arrow is not decoration. Both handles are free-form names the *engine*
/// resolves (name first, then id, exactly as `status` does), and display names
/// contain spaces — "Havise Ashe" — so there is no way to tell one handle from
/// two by whitespace alone. `status` gets away with splitting on it because its
/// trailing tokens are a known kind and a number; here they are neither, so the
/// separator is explicit rather than guessed.
/// `chalk <kind> -> <anchor handle>`. The explicit `->` for the same reason
/// `seize` has one: both handles may contain spaces, so a bare split would
/// read `chalk chalk_cross Ede Clove` as three tokens and guess wrong.
fn parse_chalk(argument: &str, statement: &str) -> Result<Action, String> {
    let Some((kind, anchor)) = argument.split_once("->") else {
        return Err(format!(
            "`chalk` needs `<kind> -> <anchor>`, e.g. `chalk chalk_cross -> Ede Clove`, got `{statement}`"
        ));
    };
    let (kind, anchor) = (kind.trim(), anchor.trim());
    if kind.is_empty() || anchor.is_empty() {
        return Err(format!(
            "`chalk` needs a kind before the `->` and an anchor after it in `{statement}`"
        ));
    }
    Ok(Action::Chalk {
        kind: kind.to_string(),
        anchor: anchor.to_string(),
    })
}

/// Names contain spaces; the arrow separates the mouth from a single-word
/// topic and the rest of the sentence without guessing where the name ends.
fn parse_raise_word(argument: &str, statement: &str) -> Result<Action, String> {
    let invalid = || {
        format!(
            "`raise-word` needs `<who> -> <topic> <said>`, e.g. `raise-word Ilse -> bed the reeve's wife was at the Bellstand after curfew`, got `{statement}`"
        )
    };
    let (who, word) = argument.split_once("->").ok_or_else(invalid)?;
    let (topic, said) = word
        .trim()
        .split_once(char::is_whitespace)
        .ok_or_else(invalid)?;
    let (who, topic, said) = (who.trim(), topic.trim(), said.trim());
    if who.is_empty() || topic.is_empty() || said.is_empty() || said.contains("->") {
        return Err(invalid());
    }
    Ok(Action::RaiseWord {
        who: who.into(),
        topic: topic.into(),
        said: said.into(),
    })
}

fn parse_seed_fact(argument: &str, statement: &str) -> Result<Action, String> {
    let (fact, ward) = match argument.split_once("->") {
        Some((fact, ward)) => (fact.trim(), Some(ward.trim())),
        None => (argument.trim(), None),
    };
    if fact.is_empty()
        || fact.split_whitespace().count() != 1
        || ward.is_some_and(|ward| {
            ward.is_empty() || ward.split_whitespace().count() != 1 || ward.contains("->")
        })
    {
        return Err(format!(
            "`seed-fact` needs `<fact_id> [-> <ward>]`, e.g. `seed-fact ashe.salt.short -> wick`, got `{statement}`"
        ));
    }
    Ok(Action::SeedFact {
        fact: fact.into(),
        ward: ward.map(str::to_string),
    })
}

fn parse_seize(argument: &str, statement: &str) -> Result<Action, String> {
    let (officer, target) = match argument.split_once("->") {
        Some((officer, target)) => (officer.trim(), Some(target.trim())),
        None => (argument.trim(), None),
    };
    if officer.is_empty() {
        return Err(format!(
            "`seize` needs an officer's name or id, e.g. `seize Havise Ashe` or `seize p009x -> p0012`, got `{statement}`"
        ));
    }
    if target.is_some_and(str::is_empty) {
        return Err(format!(
            "`seize`'s `->` needs somebody after it in `{statement}` (omit it entirely to take the player)"
        ));
    }
    Ok(Action::Seize {
        officer: officer.to_string(),
        target: target.map(str::to_string),
    })
}

/// `bell curfew` / `bell summons` / `bell knell <years>`. The knell's count is
/// the dead's age, so it is required and validated here: an unparseable or
/// absurd count must fail before the run rather than ring a lie.
fn parse_room(argument: &str, statement: &str) -> Result<Staged, String> {
    match argument.split_once(' ').unwrap_or((argument, "")) {
        ("let", "") => Ok(Staged::Let),
        ("licence", "") => Ok(Staged::Licence),
        ("linen", "") => Ok(Staged::Linen),
        ("late", days) => days
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|days| (0.0..=30.0).contains(days))
            .map(Staged::Late)
            .ok_or_else(|| format!("`room late` needs 0 to 30 days in `{statement}`")),
        _ => Err(format!(
            "`room` needs let, late <days>, licence or linen in `{statement}`"
        )),
    }
}

fn parse_bell(argument: &str, statement: &str) -> Result<Action, String> {
    let mut tokens = argument.split_whitespace();
    let pattern = match (tokens.next(), tokens.next()) {
        (Some("curfew"), None) => BellPattern::ScoldCurfew,
        (Some("summons"), None) => BellPattern::ScoldSummons,
        (Some("knell"), Some(years)) => match years.parse::<u16>() {
            Ok(years) if (1..=BellPattern::MAX_KNELL_YEARS).contains(&years) => {
                BellPattern::NameKnell { years }
            }
            _ => {
                return Err(format!(
                    "`bell knell` needs an age in 1..={} in `{statement}`",
                    BellPattern::MAX_KNELL_YEARS
                ));
            }
        },
        _ => {
            return Err(format!(
                "`bell` needs `curfew`, `summons`, or `knell <years>`, got `{statement}`"
            ));
        }
    };
    if tokens.next().is_some() {
        return Err(format!("too many arguments in `{statement}`"));
    }
    Ok(Action::Bell(pattern))
}

/// `frame <name-or-id> [distance [bearing_deg]]`. The handle may contain
/// spaces, so the optional trailing numbers are peeled off the end — a token
/// only counts as one if it parses as a number, which keeps a name like
/// `Maren Smallvoice` whole.
fn parse_frame(argument: &str, statement: &str) -> Result<Action, String> {
    let mut tokens: Vec<&str> = argument.split_whitespace().collect();
    let mut numbers: Vec<f32> = Vec::new();
    while numbers.len() < 2 && tokens.len() > 1 {
        match tokens[tokens.len() - 1].parse::<f32>() {
            Ok(number) if number.is_finite() => {
                numbers.insert(0, number);
                tokens.pop();
            }
            _ => break,
        }
    }
    if tokens.is_empty() {
        return Err(format!(
            "`frame` needs `<name-or-id> [distance [bearing_deg]]`, e.g. `frame Ilse 2.5`, got `{statement}`"
        ));
    }
    let distance = numbers.first().copied().unwrap_or(FRAME_DEFAULT_DISTANCE_M);
    if !(0.2..=200.0).contains(&distance) {
        return Err(format!(
            "`frame` distance `{distance}` must be 0.2..=200 m in `{statement}`"
        ));
    }
    Ok(Action::Frame {
        handle: tokens.join(" "),
        distance,
        bearing_degrees: numbers.get(1).copied().unwrap_or(0.0),
    })
}

/// `status <name-or-id> <kind> <value>` (`features/npc_bodies.md` §8). The
/// handle may be a display name (spaces allowed — everything before the last
/// two tokens) or the actor id the HUD shows for strangers (`id p006v`); the
/// sim resolves name first, then id. The kind is a `StatusKind` wire word
/// (`drunkenness`, `weariness`, `urgency`) and the value a `0..=1` float. Validated here
/// so a malformed script fails before the run; a handle that matches nobody is
/// logged by the engine (not caught here — the target list lives in the sim).
fn parse_status(argument: &str, statement: &str) -> Result<Action, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() < 3 {
        return Err(format!(
            "`status` needs `<name> <kind> <value>`, e.g. `status Ilse drunkenness 0.8`, got `{statement}`"
        ));
    }
    let value = tokens[tokens.len() - 1];
    let kind_word = tokens[tokens.len() - 2];
    let name = tokens[..tokens.len() - 2].join(" ");
    let kind = StatusKind::from_wire(kind_word).ok_or_else(|| {
        format!(
            "unknown status kind `{kind_word}` in `{statement}` (try drunkenness, weariness, urgency)"
        )
    })?;
    let value = match value.parse::<f64>() {
        Ok(value) if value.is_finite() && (0.0..=1.0).contains(&value) => value,
        _ => {
            return Err(format!(
                "status value `{value}` must be a number in 0..=1 in `{statement}`"
            ));
        }
    };
    Ok(Action::Status { name, kind, value })
}

fn parse_weather(argument: &str, statement: &str) -> Result<Action, String> {
    let mut tokens = argument.split_whitespace();
    let Some(kind_name) = tokens.next() else {
        return Err(format!(
            "`weather` needs a kind or `timeline`, e.g. `weather rain 0.5`, got `{statement}`"
        ));
    };
    if kind_name.eq_ignore_ascii_case("timeline") {
        if tokens.next().is_some() {
            return Err(format!(
                "`weather timeline` takes no intensity in `{statement}`"
            ));
        }
        return Ok(Action::Weather {
            kind: None,
            intensity: None,
        });
    }
    let kind = WeatherKind::from_config_name(kind_name).ok_or_else(|| {
        format!(
            "unknown weather kind `{kind_name}` in `{statement}` (try clear, broken, overcast, fog, drizzle, rain, downpour, storm)"
        )
    })?;
    let intensity = match tokens.next() {
        None => None,
        Some(raw) => match raw.parse::<f64>() {
            Ok(value) if value.is_finite() && (0.0..=1.0).contains(&value) => Some(value),
            _ => {
                return Err(format!(
                    "weather intensity `{raw}` must be in 0..=1 in `{statement}`"
                ));
            }
        },
    };
    if tokens.next().is_some() {
        return Err(format!("too many arguments in `{statement}`"));
    }
    Ok(Action::Weather {
        kind: Some(kind),
        intensity,
    })
}

/// Resolves a `KeyCode` variant by name (`Escape`, `KeyZ`, `F5`) through
/// reflection, so the whole enum is accepted without a hand-written table.
fn keycode_from_name(name: &str) -> Option<KeyCode> {
    let TypeInfo::Enum(info) = KeyCode::type_info() else {
        return None;
    };
    if !info.contains_variant(name) {
        return None;
    }
    // `Unidentified(NativeKeyCode)` is the only non-unit variant; it fails
    // `from_reflect` here, which correctly rejects it as unscriptable.
    KeyCode::from_reflect(&DynamicEnum::new(name, DynamicVariant::Unit))
}

/// What the ECS layer must carry out on the current frame.
#[derive(Debug, Clone, PartialEq)]
enum Directive {
    Dream(DreamWord),
    PressKey(KeyCode),
    PressMouse(MouseButton),
    Wheel(f32),
    Hold(Vec<KeyCode>),
    Type(String),
    Click(String),
    Shot(String),
    Map(Option<String>),
    Lantern(LanternOrder),
    Sound(String),
    Bell(BellPattern),
    Status {
        name: String,
        kind: StatusKind,
        value: f64,
    },
    Seize {
        officer: String,
        target: Option<String>,
    },
    Chalk {
        kind: String,
        anchor: String,
    },
    SeedFact {
        fact: String,
        ward: Option<String>,
    },
    RaiseWord {
        who: String,
        topic: String,
        said: String,
    },
    Scrub {
        anchor: String,
    },
    Commit {
        target: Option<String>,
    },
    Room(Staged),
    Evening(String),
    Weather {
        kind: Option<WeatherKind>,
        intensity: Option<f64>,
    },
    Tp {
        position: Vec3,
        yaw_degrees: f32,
        pitch_degrees: f32,
    },
    Stone(String),
    Frame {
        handle: String,
        distance: f32,
        bearing_degrees: f32,
    },
    Save(String),
    Load(String),
    Quit,
}

/// Pure action scheduler: no ECS access, fully unit-testable. Fires at most
/// one directive per tick, which guarantees actions are at least one frame
/// apart regardless of spacing.
struct Scheduler {
    actions: Vec<Action>,
    index: usize,
    next_at: f64,
    online_deadline: Option<f64>,
    sim_deadline: Option<f64>,
    awaiting_shot: bool,
    auto_quit_at: Option<f64>,
    finished: bool,
    log: Vec<String>,
}

impl Scheduler {
    fn new(actions: Vec<Action>) -> Self {
        Self {
            actions,
            index: 0,
            // Give the window a beat to open before the first action.
            next_at: ACTION_SPACING,
            online_deadline: None,
            sim_deadline: None,
            awaiting_shot: false,
            auto_quit_at: None,
            finished: false,
            log: Vec::new(),
        }
    }

    fn push_log(&mut self, now: f64, message: &str) {
        self.log.push(format!("[drive] {now:.1}s {message}"));
    }

    fn drain_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    // Both the scheduler and the injected keys must finish a hold on the
    // same frame, including consecutive holds sharing a key.
    fn waiting(&self, now: f64, sim_now: f64) -> bool {
        now < self.next_at || self.sim_deadline.is_some_and(|deadline| sim_now < deadline)
    }

    /// `online` is `None` when the smart-actor runtime does not exist (actors
    /// disabled in config), `Some(ready)` otherwise. `shot_saved` reports
    /// whether the most recently requested screenshot has reached disk.
    #[cfg(test)]
    fn tick(&mut self, now: f64, online: Option<bool>, shot_saved: bool) -> Option<Directive> {
        self.tick_clocks(now, now, online, shot_saved)
    }

    fn tick_clocks(
        &mut self,
        now: f64,
        sim_now: f64,
        online: Option<bool>,
        shot_saved: bool,
    ) -> Option<Directive> {
        if self.finished {
            return None;
        }
        if let Some(deadline) = self.sim_deadline {
            if sim_now < deadline {
                return None;
            }
            self.sim_deadline = None;
            self.push_log(now, &format!("simulation wait completed at {sim_now:.3}s"));
        }
        if self.awaiting_shot {
            if !shot_saved {
                return None;
            }
            self.awaiting_shot = false;
            self.next_at = now + ACTION_SPACING;
            return None;
        }
        if let Some(deadline) = self.online_deadline {
            match online {
                Some(true) => self.push_log(now, "online"),
                None => self.push_log(
                    now,
                    "warning: smart actors are disabled; wait-online skipped",
                ),
                Some(false) if now >= deadline => self.push_log(
                    now,
                    "error: wait-online timed out after 30s; continuing anyway",
                ),
                Some(false) => return None,
            }
            self.online_deadline = None;
            self.next_at = now + ACTION_SPACING;
            return None;
        }
        if self.waiting(now, sim_now) {
            return None;
        }
        let Some(action) = self.actions.get(self.index).cloned() else {
            return self.tick_auto_quit(now);
        };
        self.index += 1;
        self.next_at = now + ACTION_SPACING;
        self.push_log(now, &action.describe());
        match action {
            Action::Key(key) => Some(Directive::PressKey(key)),
            Action::Mouse(button) => Some(Directive::PressMouse(button)),
            Action::Wheel(lines) => Some(Directive::Wheel(lines)),
            Action::Hold {
                keys,
                seconds,
                simulated,
            } => {
                if simulated {
                    self.next_at = now;
                    self.sim_deadline = Some(sim_now + seconds);
                } else {
                    self.next_at = now + seconds;
                }
                Some(Directive::Hold(keys))
            }
            Action::Type(text) => Some(Directive::Type(text)),
            Action::Click(name) => Some(Directive::Click(name)),
            Action::Shot(name) => {
                self.awaiting_shot = true;
                Some(Directive::Shot(name))
            }
            Action::Sleep(seconds) => {
                self.next_at = now + seconds;
                None
            }
            Action::SleepSim(seconds) => {
                self.sim_deadline = Some(sim_now + seconds);
                None
            }
            Action::WaitOnline => {
                self.online_deadline = Some(now + WAIT_ONLINE_TIMEOUT);
                None
            }
            Action::Sound(sound_id) => Some(Directive::Sound(sound_id)),
            Action::Bell(pattern) => Some(Directive::Bell(pattern)),
            Action::Status { name, kind, value } => Some(Directive::Status { name, kind, value }),
            Action::Seize { officer, target } => Some(Directive::Seize { officer, target }),
            Action::Chalk { kind, anchor } => Some(Directive::Chalk { kind, anchor }),
            Action::SeedFact { fact, ward } => Some(Directive::SeedFact { fact, ward }),
            Action::RaiseWord { who, topic, said } => {
                Some(Directive::RaiseWord { who, topic, said })
            }
            Action::Scrub { anchor } => Some(Directive::Scrub { anchor }),
            Action::Commit { target } => Some(Directive::Commit { target }),
            Action::Room(what) => Some(Directive::Room(what)),
            Action::Evening(words) => Some(Directive::Evening(words)),
            Action::Weather { kind, intensity } => Some(Directive::Weather { kind, intensity }),
            Action::Tp {
                position,
                yaw_degrees,
                pitch_degrees,
            } => Some(Directive::Tp {
                position,
                yaw_degrees,
                pitch_degrees,
            }),
            Action::Stone(what) => Some(Directive::Stone(what)),
            Action::Frame {
                handle,
                distance,
                bearing_degrees,
            } => Some(Directive::Frame {
                handle,
                distance,
                bearing_degrees,
            }),
            Action::Dream(word) => Some(Directive::Dream(word)),
            Action::Map(place) => Some(Directive::Map(place)),
            Action::Lantern(order) => Some(Directive::Lantern(order)),
            Action::Save(slot) => Some(Directive::Save(slot)),
            Action::Load(slot) => Some(Directive::Load(slot)),
            Action::Quit => {
                self.finished = true;
                Some(Directive::Quit)
            }
        }
    }

    fn tick_auto_quit(&mut self, now: f64) -> Option<Directive> {
        match self.auto_quit_at {
            None => {
                self.auto_quit_at = Some(now + AUTO_QUIT_DELAY);
                None
            }
            Some(at) if now >= at => {
                self.finished = true;
                self.push_log(now, "quit (automatic after script end)");
                Some(Directive::Quit)
            }
            Some(_) => None,
        }
    }
}

#[derive(Resource)]
struct DriveState {
    last_framed: Option<String>,
    scheduler: Scheduler,
    /// Set by the screenshot-captured observer once `save_to_disk` can no
    /// longer be outrun: both observers fire in the same trigger flush, a
    /// frame before the scheduler reads this.
    shot_saved: Option<Arc<AtomicBool>>,
    /// Key injected last frame, released on the next so handlers see a full
    /// press/release cycle.
    pressed_key: Option<KeyCode>,
    /// Likewise the mouse button injected last frame.
    pressed_button: Option<MouseButton>,
    /// No device backs these keys. Release the chord at its deadline.
    held_keys: Vec<KeyCode>,
}

fn select_resident(world: &cathedral_sim::World, selector: &str, from: Vec3) -> Option<String> {
    world
        .characters
        .values()
        .filter(|c| c.state.presence == cathedral_sim::Presence::InCity)
        .filter(|c| {
            c.state.resident.as_ref().is_some_and(|r| match selector {
                "@resident-moving" => r.optional_walk && c.is_walking(),
                "@resident-sheltered" => {
                    r.sheltered
                        && !c.is_walking()
                        && r.phase == cathedral_sim::round::residents::ResidentPhase::Sheltering
                }
                "@resident-lingering" => {
                    r.phase == cathedral_sim::round::residents::ResidentPhase::Lingering
                        && !c.is_walking()
                }
                "@resident-resting" => {
                    (r.resting_at_household_frontage || r.resting_without_home) && !c.is_walking()
                }
                _ => false,
            })
        })
        .min_by(|a, b| {
            let distance = |c: &cathedral_sim::Character| {
                let p = c.position_m();
                (p.x - f64::from(from.x)).hypot(p.z - f64::from(from.z))
            };
            distance(a)
                .total_cmp(&distance(b))
                .then_with(|| a.id().cmp(b.id()))
        })
        .map(|c| c.id().as_str().to_owned())
}

/// A single authoritative observation, never a motion classifier. Pair positions
/// across captures for displacement; a route/cause alone does not prove walking.
fn resident_capture(world: &cathedral_sim::World) -> serde_json::Value {
    let generated: Vec<_> = world
        .characters
        .values()
        .filter(|c| c.lore().is_some_and(|l| l.generated))
        .collect();
    serde_json::json!({
        "observation": "Authoritative state at screenshot request, before asynchronous image completion. Speed/path/cause are current state, not displacement measurements. All present residents, including outdoor rest, remain in the denominator.",
        "generated_total": generated.len(),
        "generated_present": generated.iter().filter(|c| c.state.presence == cathedral_sim::Presence::InCity).count(),
        "indoors": null,
        "weather": world.current_weather,
        "residents": generated.into_iter().map(|c| serde_json::json!({
            "id": c.id().as_str(), "position": [c.position_m().x, c.position_m().y, c.position_m().z],
            "presence": c.state.presence, "hunger": c.needs().hunger,
            "speed": c.state.movement.as_ref().map_or(0.0, |m| m.speed),
            "pending_waypoints": c.state.movement.as_ref().map_or(0, |m| m.path.len()),
            "path": c.state.movement.as_ref().map(|m| m.path.iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>()),
            "resident": c.state.resident,
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
#[test]
fn resident_capture_reads_real_state_and_retains_the_present_denominator() {
    use cathedral_sim::{Character, NavData, Office, Presence, Round, World, WorldClock};
    let nav = NavData::from_parts(
        include_str!("../assets/world/navigation.json"),
        include_bytes!("../assets/world/navigation.bin"),
    )
    .unwrap();
    let mut world = World::new();
    let crowd = cathedral_sim::crowd::generate_ambient(&nav, 2, 0, &[], &[]).unwrap();
    for sheet in crowd.sheets {
        world.add_character(Character::from_sheet(sheet));
    }
    Round::new().seed(
        &mut world,
        &nav,
        0.0,
        &WorldClock::new(3600.0, Office::Dayspring, 2, 0.0),
    );
    let id = world.characters.keys().next().unwrap().clone();
    world.characters.get_mut(&id).unwrap().state.presence = Presence::BeyondTheWalls;
    let before = world.clone();
    let record = resident_capture(&world);
    assert_eq!(world, before);
    assert_eq!(record["generated_total"], 2);
    assert_eq!(record["generated_present"], 1);
    assert!(record["indoors"].is_null());
    assert_eq!(record["residents"][0]["resident"]["phase"], "lingering");
    assert_eq!(record["residents"][0]["pending_waypoints"], 0);
    assert!(serde_json::to_string(&record).is_ok());
    assert!(select_resident(&world, "@resident-moving", Vec3::ZERO).is_none());
    assert!(select_resident(&world, "@resident-sheltered", Vec3::ZERO).is_none());
    assert!(select_resident(&world, "@resident-resting", Vec3::ZERO).is_none());
    let selected = select_resident(&world, "@resident-lingering", Vec3::ZERO).unwrap();
    assert_ne!(selected, id.as_str(), "absent residents are never selected");
}

#[allow(clippy::too_many_arguments)]
fn run_drive_script(
    mut commands: Commands,
    time: Res<Time<Real>>,
    sim_time: Res<Time<Virtual>>,
    mut state: ResMut<DriveState>,
    (mut keys, mut mouse, mut wheel): (
        ResMut<ButtonInput<KeyCode>>,
        ResMut<ButtonInput<MouseButton>>,
        ResMut<AccumulatedMouseScroll>,
    ),
    mut keyboard_events: MessageWriter<KeyboardInput>,
    windows: Query<Entity, With<PrimaryWindow>>,
    runtime: (
        Option<Res<SmartActorRuntime>>,
        Option<Res<WorldClockState>>,
        Land,
        Option<Res<Opening>>,
        Option<Res<crate::city::Flag>>,
    ),
    engine: Option<NonSend<LocalEngine>>,
    bridge: Option<Res<BridgeHandle>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    actors: Query<(&Name, &ActorId, &Transform), With<ActorView>>,
    mut interactions: Query<(&Name, &mut Interaction)>,
    mut teleports: MessageWriter<TeleportPlayer>,
    (mut cues, mut saves, mut loads, mut points, mut lanterns, mut sleeps, mut pokes): (
        MessageWriter<SoundscapeCue>,
        MessageWriter<SaveRequest>,
        MessageWriter<LoadRequest>,
        MessageWriter<PointOnMap>,
        MessageWriter<LanternOrder>,
        MessageWriter<FallAsleep>,
        MessageWriter<DreamPoke>,
    ),
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(key) = state.pressed_key.take() {
        keys.release(key);
    }
    if let Some(button) = state.pressed_button.take() {
        mouse.release(button);
    }

    let land = &runtime.2;
    let now = time.elapsed_secs_f64();
    let sim_now = sim_time.elapsed_secs_f64();
    if !state.held_keys.is_empty() {
        if !state.scheduler.waiting(now, sim_now) {
            for key in state.held_keys.drain(..) {
                keys.release(key);
            }
        } else {
            // Re-assert every frame: a window focus loss makes Bevy
            // release_all() the keyboard, which would silently end the hold
            // while the evidence log still claims a full walk. `press` only
            // sets `just_pressed` on the released→pressed transition, so
            // re-asserting an already-held key is free.
            for &key in &state.held_keys {
                keys.press(key);
            }
        }
    }
    let online = online(
        runtime.3.as_ref().is_some_and(|opening| opening.is_up()),
        runtime
            .0
            .as_ref()
            .map(|runtime| runtime.interactions_enabled()),
    );
    let shot_saved = state
        .shot_saved
        .as_ref()
        .is_none_or(|saved| saved.load(Ordering::Acquire));

    let directive = state
        .scheduler
        .tick_clocks(now, sim_now, online, shot_saved);
    if !state.scheduler.awaiting_shot {
        state.shot_saved = None;
    }
    for line in state.scheduler.drain_log() {
        drive_log(&line);
    }

    match directive {
        None => {}
        Some(Directive::PressKey(key)) => {
            keys.press(key);
            state.pressed_key = Some(key);
        }
        Some(Directive::PressMouse(button)) => {
            mouse.press(button);
            state.pressed_button = Some(button);
        }
        // This frame's turn of the wheel; the input systems set the next
        // frame's from the device again.
        Some(Directive::Wheel(lines)) => {
            wheel.unit = MouseScrollUnit::Line;
            wheel.delta = Vec2::new(0.0, -lines);
        }
        Some(Directive::Hold(held)) => {
            for &key in &held {
                keys.press(key);
            }
            state.held_keys = held;
        }
        Some(Directive::Type(text)) => match windows.single() {
            // One raw keyboard message carrying the whole string: the chat box
            // inserts `text` verbatim, exactly as a real keypress would arrive.
            // F35 exists on no keybinding, so the ButtonInput echo Bevy's input
            // system produces from this message next frame stays inert.
            Ok(window) => {
                for state in [ButtonState::Pressed, ButtonState::Released] {
                    keyboard_events.write(KeyboardInput {
                        key_code: KeyCode::F35,
                        logical_key: Key::Character(text.as_str().into()),
                        state,
                        text: (state == ButtonState::Pressed).then(|| text.as_str().into()),
                        repeat: false,
                        window,
                    });
                }
            }
            Err(_) => drive_log(&format!(
                "[drive] {now:.1}s warning: no primary window; `type` skipped"
            )),
        },
        Some(Directive::Click(name)) => {
            let needle = name.to_lowercase();
            let mut target = interactions
                .iter_mut()
                .find(|(entity_name, _)| entity_name.as_str().to_lowercase().contains(&needle));
            match target.as_mut() {
                // The UI focus system resets this to `None` next frame, which
                // produces the `Changed<Interaction>` press the handlers expect.
                Some((_, interaction)) => **interaction = Interaction::Pressed,
                None => drive_log(&format!(
                    "[drive] {now:.1}s warning: no UI entity named like `{name}`"
                )),
            }
        }
        Some(Directive::Shot(name)) => match session_log::paths() {
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: no session directory; screenshot `{name}` skipped"
            )),
            Some(session) => {
                if let Err(error) = fs::create_dir_all(&session.screenshots) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: could not create {}: {error}",
                        session.screenshots.display()
                    ));
                }
                let path = session.screenshots.join(format!("{name}.png"));
                if std::env::var_os("CATHEDRAL_DRIVE_RESIDENT_EVIDENCE").is_some()
                    && let Some(world) = engine.as_ref().and_then(|engine| engine.world())
                {
                    let mut evidence = resident_capture(world);
                    evidence["virtual_seconds"] = sim_time.elapsed_secs_f64().into();
                    evidence["wall_seconds"] = now.into();
                    if let Some(clock) = &runtime.1 {
                        evidence["clock"] = serde_json::json!({
                            "day": clock.day, "fraction": clock.fraction,
                            "office": clock.office.label(), "scale": clock.scale,
                            "seconds_per_day": clock.seconds_per_day,
                        });
                    }
                    if let Err(error) = fs::write(path.with_extension("json"), evidence.to_string())
                    {
                        drive_log(&format!(
                            "[drive] {now:.1}s resident evidence failed: {error}"
                        ));
                    }
                }
                let saved = Arc::new(AtomicBool::new(false));
                state.shot_saved = Some(saved.clone());
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path))
                    .observe(move |_: On<ScreenshotCaptured>| saved.store(true, Ordering::Release));
            }
        },
        Some(Directive::Sound(sound_id)) => {
            // Emitted at the player's position: the drive trigger stands in
            // for world causes the sim lacks, not for a modeled bell tower.
            let position = players
                .single()
                .ok()
                .and_then(|player| Position::try_from(player.translation()).ok());
            match (bridge.as_deref(), position) {
                (Some(bridge), Some(position_m)) => {
                    if let Err(error) = bridge.try_send(BridgeCommand::DebugSound {
                        sound_id,
                        position_m,
                    }) {
                        drive_log(&format!(
                            "[drive] {now:.1}s warning: sound not sent: {error}"
                        ));
                    }
                }
                _ => drive_log(&format!(
                    "[drive] {now:.1}s warning: `sound` needs smart actors and a player"
                )),
            }
        }
        Some(Directive::Bell(pattern)) => {
            // A civic bell is render-side texture with a diegetic meaning, not
            // a catalog event: it goes straight to the soundscape's own cue
            // stream. An accepted peal also reaches the sim's knowledge layer,
            // without adding an actor inbox percept.
            cues.write(SoundscapeCue::CivicBell(pattern));
        }
        Some(Directive::Status { name, kind, value }) => match bridge.as_deref() {
            // Travels the same host→engine path as `sound`: a bridge command the
            // engine applies to the sim (`EngineCommand::DebugSetStatus`).
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugStatus {
                    name: name.clone(),
                    kind,
                    value,
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: status not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `status` needs smart actors"
            )),
        },
        Some(Directive::Room(what)) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugRoom(what)) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: room not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `room` needs smart actors"
            )),
        },
        Some(Directive::Evening(words)) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugEvening(words)) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: evening not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `evening` needs smart actors"
            )),
        },
        Some(Directive::Commit { target }) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugCommit {
                    target: target.clone(),
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: commit not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `commit` needs smart actors"
            )),
        },
        Some(Directive::Chalk { kind, anchor }) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugChalk {
                    kind: kind.clone(),
                    anchor: anchor.clone(),
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: chalk not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `chalk` needs smart actors"
            )),
        },
        Some(Directive::SeedFact { fact, ward }) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugSeedFact {
                    fact: fact.clone(),
                    ward: ward.clone(),
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: seed-fact not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `seed-fact` needs smart actors"
            )),
        },
        Some(Directive::RaiseWord { who, topic, said }) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugRaiseWord {
                    who: who.clone(),
                    topic: topic.clone(),
                    said: said.clone(),
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: raise-word not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `raise-word` needs smart actors"
            )),
        },
        Some(Directive::Scrub { anchor }) => match bridge.as_deref() {
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugScrub {
                    anchor: anchor.clone(),
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: scrub not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `scrub` needs smart actors"
            )),
        },
        Some(Directive::Seize { officer, target }) => match bridge.as_deref() {
            // The same host→engine path `status` takes: a bridge command the
            // engine applies to the sim (`EngineCommand::DebugSeize`).
            Some(bridge) => {
                if let Err(error) = bridge.try_send(BridgeCommand::DebugSeize {
                    officer: officer.clone(),
                    target: target.clone(),
                }) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: seize not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `seize` needs smart actors"
            )),
        },
        Some(Directive::Weather { kind, intensity }) => match bridge.as_deref() {
            Some(bridge) => {
                let command = kind.map_or(BridgeCommand::ClearWeatherOverride, |kind| {
                    BridgeCommand::SetWeatherOverride { kind, intensity }
                });
                if let Err(error) = bridge.try_send(command) {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: weather override not sent: {error}"
                    ));
                }
            }
            None => drive_log(&format!(
                "[drive] {now:.1}s warning: `weather` needs the actor engine"
            )),
        },
        Some(Directive::Map(place)) => {
            points.write(PointOnMap(place));
        }
        Some(Directive::Lantern(order)) => {
            lanterns.write(order);
        }
        Some(Directive::Save(slot)) => {
            saves.write(SaveRequest { slot });
        }
        Some(Directive::Load(slot)) => {
            loads.write(LoadRequest { slot });
        }
        Some(Directive::Dream(DreamWord::Sleep)) => {
            sleeps.write(FallAsleep);
        }
        Some(Directive::Dream(DreamWord::Poke(poke))) => {
            // Over the street, as in `tp`.
            let raised = |at: Vec3| land.raise(at.as_dvec3()).as_vec3();
            pokes.write(match poke {
                DreamPoke::Put { at, yaw, pitch } => DreamPoke::Put {
                    at: raised(at),
                    yaw,
                    pitch,
                },
                DreamPoke::Fly(Goal::To(at)) => DreamPoke::Fly(Goal::To(raised(at))),
                fly => fly,
            });
        }
        Some(Directive::Tp {
            position,
            yaw_degrees,
            pitch_degrees,
        }) => {
            teleports.write(TeleportPlayer {
                // A script tells how high over the street, so it fits both cities.
                position: land.raise(position.as_dvec3()).as_vec3(),
                yaw_degrees,
                pitch_degrees,
                // The drive `tp` holds an elevated vantage for screenshots.
                fly: true,
            });
        }
        Some(Directive::Stone(what)) => {
            let over = runtime.4.as_ref().and_then(|flag| flag.from_over(&what));
            if let Some((position, yaw_degrees, pitch_degrees)) = over {
                teleports.write(TeleportPlayer {
                    position,
                    yaw_degrees,
                    pitch_degrees,
                    fly: true,
                });
            }
        }
        Some(Directive::Frame {
            handle,
            distance,
            bearing_degrees,
        }) => {
            // Animal portraits use the existing authoritative pack and move
            // only the camera. No puppet, route or conversation state changes.
            if handle == "@dog" || handle.starts_with("@dog ") {
                let needle = handle.trim_start_matches("@dog").trim().to_lowercase();
                let from = players.single().map_or(Vec3::ZERO, |p| p.translation());
                let found = engine
                    .as_ref()
                    .and_then(|engine| engine.world())
                    .into_iter()
                    .flat_map(|world| world.dogs.iter())
                    .filter(|dog| {
                        needle.is_empty()
                            || dog.name.to_lowercase().contains(&needle)
                            || dog.id.as_str().to_lowercase() == needle
                    })
                    .min_by(|a, b| {
                        let distance = |dog: &cathedral_sim::Dog| {
                            let at = land.raise(dog.position_m).as_vec3();
                            at.distance_squared(from)
                        };
                        distance(a)
                            .total_cmp(&distance(b))
                            .then_with(|| a.id.cmp(&b.id))
                    });
                if let Some(dog) = found {
                    let root = land.raise(dog.position_m).as_vec3();
                    let away =
                        Quat::from_rotation_y(dog.facing_yaw as f32 + bearing_degrees.to_radians())
                            * Vec3::NEG_Z;
                    let eye = root + away * distance + Vec3::Y * EYE_OFFSET;
                    let target = Vec3::new(root.x, root.y - 0.91 + 0.4 * dog.build, root.z);
                    let look = target - eye;
                    teleports.write(TeleportPlayer {
                        position: eye - Vec3::Y * EYE_OFFSET,
                        yaw_degrees: (-look.x).atan2(-look.z).to_degrees(),
                        pitch_degrees: look.y.atan2(look.xz().length()).to_degrees(),
                        fly: true,
                    });
                    drive_log(&format!(
                        "[drive] {now:.1}s framed dog {} ({}) at {:?}",
                        dog.id, dog.name, root
                    ));
                } else {
                    drive_log(&format!(
                        "[drive] {now:.1}s warning: no dog named like `{needle}`"
                    ));
                }
                return;
            }
            let selected = if handle == "@last" {
                state.last_framed.clone()
            } else if handle.starts_with("@resident-") {
                engine
                    .as_ref()
                    .and_then(|engine| engine.world())
                    .and_then(|world| {
                        let from = players.single().map_or(Vec3::ZERO, |p| p.translation());
                        select_resident(world, &handle, from)
                    })
            } else {
                Some(handle.clone())
            };
            let needle = selected.unwrap_or_else(|| handle.clone()).to_lowercase();
            let found = actors.iter().find(|(name, actor_id, _)| {
                name.as_str().to_lowercase().contains(&needle)
                    || actor_id.0.to_lowercase() == needle
            });
            match found {
                Some((_, id, actor)) => {
                    state.last_framed = Some(id.0.clone());
                    drive_log(&format!("[drive] {now:.1}s framed actor {}", id.0));
                    let (position, yaw_degrees, pitch_degrees) =
                        frame_view(actor, distance, bearing_degrees);
                    teleports.write(TeleportPlayer {
                        position,
                        yaw_degrees,
                        pitch_degrees,
                        fly: true,
                    });
                }
                None => drive_log(&format!(
                    "[drive] {now:.1}s warning: no actor named like `{handle}`"
                )),
            }
        }
        Some(Directive::Quit) => {
            exit.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use bevy::transform::TransformPlugin;

    use super::*;
    use crate::controller::{PhysicalPosition, PlayerCamera, apply_teleports};

    #[test]
    fn the_room_above_the_ox_is_staged_in_words() {
        let script = "room let; room late 2.5; room licence; room linen";
        let actions = parse_script(script).unwrap();
        let staged = [
            Staged::Let,
            Staged::Late(2.5),
            Staged::Licence,
            Staged::Linen,
        ];
        assert_eq!(actions, staged.map(Action::Room));
        let said: Vec<String> = actions.iter().map(Action::describe).collect();
        assert_eq!(said.join("; "), script);
        for wrong in [
            "room",
            "room late",
            "room late -1",
            "room late soon",
            "room let now",
        ] {
            assert!(parse_script(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn journal_pokes_preserve_names_and_sentences_and_reject_missing_parts() {
        let actions = parse_script("seed-fact ashe.salt.short; seed-fact ashe.salt.short -> wick; raise-word Havise Ashe -> bed the reeve wife was at the Bellstand after curfew").unwrap();
        assert_eq!(
            actions,
            vec![
                Action::SeedFact {
                    fact: "ashe.salt.short".into(),
                    ward: None
                },
                Action::SeedFact {
                    fact: "ashe.salt.short".into(),
                    ward: Some("wick".into())
                },
                Action::RaiseWord {
                    who: "Havise Ashe".into(),
                    topic: "bed".into(),
                    said: "the reeve wife was at the Bellstand after curfew".into()
                },
            ]
        );
        for action in &actions {
            assert_eq!(
                parse_script(&action.describe()).unwrap(),
                vec![action.clone()]
            );
        }
        for bad in [
            "seed-fact",
            "seed-fact -> wick",
            "seed-fact ashe.salt.short ->",
            "seed-fact ashe.salt.short -> wick -> reed",
            "raise-word Ilse bed a saying",
            "raise-word -> bed a saying",
            "raise-word Ilse -> bed",
            "raise-word Ilse -> bed   ",
            "raise-word Ilse -> bed a -> b",
        ] {
            assert!(parse_script(bad).is_err(), "accepted {bad}");
        }
        let mut scheduler = Scheduler::new(actions);
        assert!(matches!(
            scheduler.tick(ACTION_SPACING, Some(true), true),
            Some(Directive::SeedFact { ward: None, .. })
        ));
    }

    #[test]
    fn a_finger_is_laid_on_the_map_and_lifted() {
        let actions = parse_script("map point The Bellstand; map point -12.5 90; map lift").unwrap();
        let place = |place: &str| Action::Map(Some(place.into()));
        assert_eq!(
            actions,
            [place("The Bellstand"), place("-12.5 90"), Action::Map(None)]
        );
        for action in &actions {
            let again = parse_script(&action.describe()).unwrap();
            assert_eq!(again, [action.clone()]);
        }
        for bad in ["map", "map point", "map lift now", "map fold"] {
            assert!(parse_script(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn example_script_parses() {
        let actions = parse_script(
            "wait-online; key Escape; shot menu_open; click Local Canary-Qwen; sleep 1.5; quit",
        )
        .expect("example script should parse");

        assert_eq!(
            actions,
            vec![
                Action::WaitOnline,
                Action::Key(KeyCode::Escape),
                Action::Shot("menu_open".into()),
                Action::Click("Local Canary-Qwen".into()),
                Action::Sleep(1.5),
                Action::Quit,
            ]
        );
    }

    #[test]
    fn mouse_names_one_of_three_buttons() {
        assert_eq!(
            parse_script("key Digit2; mouse Right"),
            Ok(vec![
                Action::Key(KeyCode::Digit2),
                Action::Mouse(MouseButton::Right),
            ])
        );
        assert!(parse_script("mouse").is_err());
        assert!(parse_script("mouse Back").is_err());
    }

    #[test]
    fn wheel_takes_lines_either_way() {
        assert_eq!(
            parse_script("wheel 1000; wheel -2.5"),
            Ok(vec![Action::Wheel(1000.0), Action::Wheel(-2.5)])
        );
        assert!(parse_script("wheel").is_err());
        assert!(parse_script("wheel 0").is_err());
        assert!(parse_script("wheel down").is_err());
    }

    #[test]
    fn type_keeps_inner_spaces_and_requires_text() {
        assert_eq!(
            parse_script("key Enter; type Hello there, Ilse!; key Enter"),
            Ok(vec![
                Action::Key(KeyCode::Enter),
                Action::Type("Hello there, Ilse!".into()),
                Action::Key(KeyCode::Enter),
            ])
        );
        assert!(parse_script("type").is_err());
    }

    #[test]
    fn frame_peels_optional_numbers_off_a_multi_word_name() {
        assert_eq!(
            parse_script("frame Maren Smallvoice"),
            Ok(vec![Action::Frame {
                handle: "Maren Smallvoice".into(),
                distance: FRAME_DEFAULT_DISTANCE_M,
                bearing_degrees: 0.0,
            }])
        );
        assert_eq!(
            parse_script("frame Maren Smallvoice 3"),
            Ok(vec![Action::Frame {
                handle: "Maren Smallvoice".into(),
                distance: 3.0,
                bearing_degrees: 0.0,
            }])
        );
        assert_eq!(
            parse_script("frame Ilse 2.5 90"),
            Ok(vec![Action::Frame {
                handle: "Ilse".into(),
                distance: 2.5,
                bearing_degrees: 90.0,
            }])
        );
        assert!(parse_script("frame").is_err());
        assert!(parse_script("frame Ilse 900").is_err());
    }

    #[test]
    fn frame_stands_in_front_of_the_actor_and_looks_back() {
        // An actor at the origin facing +X (yaw 0 faces −Z, so −90° turns to +X).
        let actor =
            Transform::from_xyz(0.0, 0.91, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2));
        let (position, yaw, pitch) = frame_view(&actor, 3.0, 0.0);

        // Dead ahead of them: 3 m along their facing, and low enough that the
        // camera hanging EYE_OFFSET above the body lands at eye height.
        assert!((position.x - 3.0).abs() < 1e-4, "{position:?}");
        assert!(position.z.abs() < 1e-4, "{position:?}");
        let eye = position + Vec3::Y * EYE_OFFSET;
        assert!(
            (eye.y - (0.91 + FRAME_EYE_HEIGHT_M)).abs() < 1e-4,
            "{eye:?}"
        );

        // Looking back at them: the camera's forward points −X.
        let forward = Quat::from_rotation_y(yaw.to_radians())
            * Quat::from_rotation_x(pitch.to_radians())
            * Vec3::NEG_Z;
        let to_actor = (actor.translation + Vec3::Y * FRAME_LOOK_AT_HEIGHT_M) - eye;
        assert!(
            forward.dot(to_actor.normalize()) > 0.9999,
            "forward {forward:?} vs {to_actor:?}"
        );

        // A 180° bearing photographs the same body from behind.
        let (behind, _, _) = frame_view(&actor, 3.0, 180.0);
        assert!((behind.x + 3.0).abs() < 1e-4, "{behind:?}");
    }

    /// `frame_view` on its own cannot catch aiming a camera that is somewhere
    /// else, so this drives the whole path the action really takes: the pose
    /// goes out as a teleport, `apply_teleports` lands it on the player *body*,
    /// and the camera hanging `EYE_OFFSET` above it is where the shot is
    /// actually taken from.
    #[test]
    fn a_framed_shot_lands_the_real_camera_at_eye_height_looking_at_the_actor() {
        let actor =
            Transform::from_xyz(0.0, 0.91, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2));
        let (position, yaw_degrees, pitch_degrees) =
            frame_view(&actor, FRAME_DEFAULT_DISTANCE_M, 0.0);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin))
            .add_message::<TeleportPlayer>()
            .add_systems(Update, apply_teleports);
        app.world_mut()
            .spawn((
                PlayerController::default(),
                PhysicalPosition {
                    previous: Vec3::ZERO,
                    current: Vec3::ZERO,
                },
                Transform::default(),
            ))
            .with_children(|player| {
                player.spawn((PlayerCamera, Transform::from_xyz(0.0, EYE_OFFSET, 0.0)));
            });
        app.world_mut().write_message(TeleportPlayer {
            position,
            yaw_degrees,
            pitch_degrees,
            fly: true,
        });
        app.update();

        let world = app.world_mut();
        let camera = world
            .query_filtered::<&GlobalTransform, With<PlayerCamera>>()
            .single(world)
            .expect("the player camera exists")
            .compute_transform();

        // Chest/chin height, level with the body rather than over its crown.
        assert!(
            (camera.translation.y - (0.91 + FRAME_EYE_HEIGHT_M)).abs() < 1e-4,
            "camera at {:?}",
            camera.translation
        );
        assert!(
            (camera.translation.x - FRAME_DEFAULT_DISTANCE_M).abs() < 1e-4
                && camera.translation.z.abs() < 1e-4,
            "camera at {:?}",
            camera.translation
        );

        // And the solved pitch really points at the sternum from there.
        let sternum = actor.translation + Vec3::Y * FRAME_LOOK_AT_HEIGHT_M;
        let to_actor = (sternum - camera.translation).normalize();
        assert!(
            (camera.rotation * Vec3::NEG_Z).dot(to_actor) > 0.9999,
            "aimed {:?}, actor is {to_actor:?}",
            camera.rotation * Vec3::NEG_Z
        );
    }

    #[test]
    fn tp_parses_position_and_optional_view() {
        assert_eq!(
            parse_script("tp 10 2 -30"),
            Ok(vec![Action::Tp {
                position: Vec3::new(10.0, 2.0, -30.0),
                yaw_degrees: 0.0,
                pitch_degrees: 0.0,
            }])
        );
        assert_eq!(
            parse_script("tp 64 28 -270 90 -15.5"),
            Ok(vec![Action::Tp {
                position: Vec3::new(64.0, 28.0, -270.0),
                yaw_degrees: 90.0,
                pitch_degrees: -15.5,
            }])
        );
        assert!(parse_script("tp 1 2").is_err());
        assert!(parse_script("tp 1 2 3 4 5 6").is_err());
        assert!(parse_script("tp here").is_err());
    }

    #[test]
    fn bell_parses_both_ropes_and_validates_the_count() {
        assert_eq!(
            parse_script("bell curfew; bell summons; bell knell 17"),
            Ok(vec![
                Action::Bell(BellPattern::ScoldCurfew),
                Action::Bell(BellPattern::ScoldSummons),
                Action::Bell(BellPattern::NameKnell { years: 17 }),
            ])
        );
        assert_eq!(
            parse_script("bell knell 17").map(|actions| actions[0].describe()),
            Ok("bell knell 17".into())
        );
        // The knell's count is a life; it may not be missing, zero or absurd.
        assert!(parse_script("bell knell").is_err());
        assert!(parse_script("bell knell 0").is_err());
        assert!(parse_script("bell knell 900").is_err());
        assert!(parse_script("bell knell twelve").is_err());
        assert!(parse_script("bell curfew 3").is_err());
        assert!(parse_script("bell gravemouth").is_err());
        assert!(parse_script("bell").is_err());
    }

    #[test]
    fn empty_statements_are_skipped() {
        assert_eq!(parse_script(""), Ok(vec![]));
        assert_eq!(parse_script(" ; ;; quit "), Ok(vec![Action::Quit]));
    }

    #[test]
    fn status_parses_name_kind_and_bounded_value() {
        assert_eq!(
            parse_script("status Ilse drunkenness 0.8"),
            Ok(vec![Action::Status {
                name: "Ilse".into(),
                kind: StatusKind::Drunkenness,
                value: 0.8,
            }])
        );
        // A name may carry spaces; the last two tokens are kind and value.
        assert_eq!(
            parse_script("status Old Nan weariness 1"),
            Ok(vec![Action::Status {
                name: "Old Nan".into(),
                kind: StatusKind::Weariness,
                value: 1.0,
            }])
        );
        assert!(
            parse_script("status Ilse sobriety 0.5").is_err(),
            "unknown kind"
        );
        assert!(
            parse_script("status Ilse drunkenness 2").is_err(),
            "out of range"
        );
        assert!(
            parse_script("status Ilse drunkenness").is_err(),
            "missing value"
        );
    }

    #[test]
    fn weather_parses_forced_kinds_intensity_and_timeline() {
        assert_eq!(
            parse_script("weather rain 0.5; weather storm; weather timeline"),
            Ok(vec![
                Action::Weather {
                    kind: Some(WeatherKind::Rain),
                    intensity: Some(0.5),
                },
                Action::Weather {
                    kind: Some(WeatherKind::Thunderstorm),
                    intensity: None,
                },
                Action::Weather {
                    kind: None,
                    intensity: None,
                },
            ])
        );
        assert!(parse_script("weather sleet").is_err());
        assert!(parse_script("weather rain 2").is_err());
        assert!(parse_script("weather timeline 0.5").is_err());
    }

    #[test]
    fn parse_errors_name_the_bad_token() {
        let error = parse_script("key Escape; dance").expect_err("unknown verb should fail");
        assert!(error.contains("dance"), "was: {error}");

        let error = parse_script("key Escapee").expect_err("unknown key should fail");
        assert!(error.contains("Escapee"), "was: {error}");

        let error = parse_script("sleep soon").expect_err("bad duration should fail");
        assert!(error.contains("soon"), "was: {error}");

        let error = parse_script("quit now").expect_err("quit takes no argument");
        assert!(error.contains("quit now"), "was: {error}");

        assert!(parse_script("click").is_err());
        assert!(parse_script("shot").is_err());
    }

    #[test]
    fn screenshot_names_must_stay_inside_the_session_directory() {
        assert!(parse_script("shot ../escape").is_err());
        assert!(parse_script("shot sub/dir").is_err());
        assert!(parse_script("shot back\\slash").is_err());
        assert!(parse_script("shot menu_open").is_ok());
    }

    #[test]
    fn save_slots_are_plain_file_stems() {
        assert_eq!(
            parse_script("save smoke-1"),
            Ok(vec![Action::Save("smoke-1".into())])
        );
        assert!(parse_script("save").is_err());
        assert!(parse_script("save ../escape").is_err());
        assert!(parse_script("save two words").is_err());
        let flies = |goal| Ok(vec![Action::Dream(DreamWord::Poke(DreamPoke::Fly(goal)))]);
        assert_eq!(parse_script("dream"), Ok(vec![Action::Dream(DreamWord::Sleep)]));
        assert_eq!(parse_script("dream fly nest"), flies(Goal::Nest));
        assert_eq!(
            parse_script("dream fly 1 2 -3"),
            flies(Goal::To(Vec3::new(1.0, 2.0, -3.0)))
        );
        assert_eq!(
            parse_script("dream at 1 2 3 90"),
            Ok(vec![Action::Dream(DreamWord::Poke(DreamPoke::Put {
                at: Vec3::new(1.0, 2.0, 3.0),
                yaw: 90.0,
                pitch: 0.0
            }))])
        );
        for wrong in ["dream fly", "dream fly home", "dream at 1 2", "dream on"] {
            assert!(parse_script(wrong).is_err(), "{wrong}");
        }
        assert_eq!(
            parse_script("save here; load here"),
            Ok(vec![Action::Save("here".into()), Action::Load("here".into())])
        );
        assert!(parse_script("load").is_err());
        assert!(parse_script("load ../escape").is_err());
    }

    #[test]
    fn keycodes_resolve_by_variant_name() {
        assert_eq!(keycode_from_name("Escape"), Some(KeyCode::Escape));
        assert_eq!(keycode_from_name("KeyZ"), Some(KeyCode::KeyZ));
        assert_eq!(keycode_from_name("F5"), Some(KeyCode::F5));
        assert_eq!(keycode_from_name("NotAKey"), None);
        // The one tuple variant cannot be scripted.
        assert_eq!(keycode_from_name("Unidentified"), None);
    }

    #[test]
    fn shot_shorthand_expands_to_a_valid_script() {
        assert_eq!(
            parse_script(&shot_shorthand("smoke")),
            Ok(vec![
                Action::WaitOnline,
                Action::Sleep(2.0),
                Action::Shot("smoke".into()),
                Action::Quit,
            ])
        );
    }

    #[test]
    fn actions_fire_in_order_with_default_spacing() {
        let mut scheduler = Scheduler::new(vec![
            Action::Key(KeyCode::Escape),
            Action::Key(KeyCode::KeyZ),
        ]);

        assert_eq!(scheduler.tick(0.0, None, true), None);
        assert_eq!(
            scheduler.tick(0.5, None, true),
            Some(Directive::PressKey(KeyCode::Escape))
        );
        // Same instant again: gated, so actions are never batched into one frame.
        assert_eq!(scheduler.tick(0.5, None, true), None);
        assert_eq!(scheduler.tick(0.9, None, true), None);
        assert_eq!(
            scheduler.tick(1.0, None, true),
            Some(Directive::PressKey(KeyCode::KeyZ))
        );
        assert_eq!(
            scheduler.drain_log(),
            vec!["[drive] 0.5s key Escape", "[drive] 1.0s key KeyZ"]
        );
    }

    #[test]
    fn pigeon_sprint_holds_shift_and_walk_for_the_same_interval() {
        let actions = parse_script("hold-sim ShiftLeft+KeyW 0.5; hold KeyW 1; quit").unwrap();
        let mut scheduler = Scheduler::new(actions);
        assert_eq!(
            scheduler.tick_clocks(0.5, 0.25, None, true),
            Some(Directive::Hold(vec![KeyCode::ShiftLeft, KeyCode::KeyW]))
        );
        assert!(scheduler.waiting(2.0, 0.74));
        assert_eq!(scheduler.tick_clocks(2.0, 0.74, None, true), None);
        assert!(!scheduler.waiting(2.1, 0.75));
        assert_eq!(
            scheduler.tick_clocks(2.1, 0.75, None, true),
            Some(Directive::Hold(vec![KeyCode::KeyW]))
        );
        assert!(scheduler.waiting(3.0, 0.80));
        assert!(!scheduler.waiting(3.1, 0.81));
        assert_eq!(
            scheduler.tick_clocks(3.1, 0.81, None, true),
            Some(Directive::Quit)
        );
        assert!(parse_script("hold ShiftLeft+ 1").is_err());
        assert!(parse_script("hold ShiftLeft+NoSuchKey 1").is_err());
    }

    #[test]
    fn sleep_extends_the_gap_to_the_next_action() {
        let mut scheduler = Scheduler::new(vec![Action::Sleep(3.0), Action::Quit]);

        assert_eq!(scheduler.tick(0.5, None, true), None);
        assert_eq!(scheduler.tick(3.0, None, true), None);
        assert_eq!(scheduler.tick(3.5, None, true), Some(Directive::Quit));
    }

    #[test]
    fn simulation_sleep_waits_through_pauses_and_variable_frame_pacing() {
        let actions = parse_script("sleep-sim 3; quit").unwrap();
        let mut scheduler = Scheduler::new(actions);
        assert_eq!(scheduler.tick_clocks(0.5, 10.0, None, true), None);
        assert_eq!(
            scheduler.tick_clocks(100.0, 10.0, None, true),
            None,
            "paused virtual clock"
        );
        assert_eq!(
            scheduler.tick_clocks(500.0, 12.99, None, true),
            None,
            "slow frames"
        );
        assert_eq!(
            scheduler.tick_clocks(500.1, 13.0, None, true),
            Some(Directive::Quit)
        );
        for script in [
            "sleep-sim -1",
            "sleep-sim NaN",
            "sleep-sim inf",
            "sleep-sim nope",
        ] {
            assert!(parse_script(script).is_err());
        }
        assert_eq!(
            parse_script("sleep-sim 0").unwrap(),
            vec![Action::SleepSim(0.0)]
        );
    }

    #[test]
    fn wait_online_holds_until_ready() {
        let mut scheduler = Scheduler::new(vec![Action::WaitOnline, Action::Quit]);

        assert_eq!(scheduler.tick(0.5, Some(false), true), None);
        assert_eq!(scheduler.tick(5.0, Some(false), true), None);
        assert_eq!(scheduler.tick(6.0, Some(true), true), None);
        assert_eq!(scheduler.tick(6.5, Some(true), true), Some(Directive::Quit));
        let log = scheduler.drain_log();
        assert!(
            log.iter().any(|line| line == "[drive] 6.0s online"),
            "was: {log:?}"
        );
    }

    #[test]
    fn wait_online_holds_until_the_opening_picture_has_gone() {
        for cast in [Some(true), Some(false), None] {
            assert_eq!(online(true, cast), Some(false));
            assert_eq!(online(false, cast), cast);
        }
    }

    #[test]
    fn wait_online_times_out_and_continues() {
        let mut scheduler = Scheduler::new(vec![Action::WaitOnline, Action::Quit]);

        assert_eq!(scheduler.tick(0.5, Some(false), true), None);
        assert_eq!(scheduler.tick(30.0, Some(false), true), None);
        // Past the 30 s deadline (armed at 0.5 s): logs an error, then continues.
        assert_eq!(scheduler.tick(30.6, Some(false), true), None);
        assert_eq!(
            scheduler.tick(31.1, Some(false), true),
            Some(Directive::Quit)
        );
        let log = scheduler.drain_log();
        assert!(
            log.iter()
                .any(|line| line.contains("error: wait-online timed out")),
            "was: {log:?}"
        );
    }

    #[test]
    fn wait_online_skips_when_actors_are_disabled() {
        let mut scheduler = Scheduler::new(vec![Action::WaitOnline, Action::Quit]);

        assert_eq!(scheduler.tick(0.5, None, true), None);
        // The skip is noticed on this tick; the next action follows normally.
        assert_eq!(scheduler.tick(1.0, None, true), None);
        assert_eq!(scheduler.tick(1.5, None, true), Some(Directive::Quit));
        let log = scheduler.drain_log();
        assert!(
            log.iter().any(|line| line.contains("wait-online skipped")),
            "was: {log:?}"
        );
    }

    #[test]
    fn shot_blocks_until_the_file_is_saved() {
        let mut scheduler = Scheduler::new(vec![Action::Shot("proof".into()), Action::Quit]);

        assert_eq!(
            scheduler.tick(0.5, None, true),
            Some(Directive::Shot("proof".into()))
        );
        assert_eq!(scheduler.tick(1.0, None, false), None);
        assert_eq!(scheduler.tick(4.0, None, false), None);
        // Readback landed: pacing resumes from that moment.
        assert_eq!(scheduler.tick(4.2, None, true), None);
        assert_eq!(scheduler.tick(4.6, None, true), None);
        assert_eq!(scheduler.tick(4.7, None, true), Some(Directive::Quit));
    }

    #[test]
    fn script_without_quit_auto_quits_after_a_grace_period() {
        let mut scheduler = Scheduler::new(vec![Action::Key(KeyCode::Escape)]);

        assert_eq!(
            scheduler.tick(0.5, None, true),
            Some(Directive::PressKey(KeyCode::Escape))
        );
        assert_eq!(scheduler.tick(1.0, None, true), None); // arms the auto-quit
        assert_eq!(scheduler.tick(2.9, None, true), None);
        assert_eq!(scheduler.tick(3.0, None, true), Some(Directive::Quit));
        assert_eq!(scheduler.tick(3.5, None, true), None); // finished stays finished
        let log = scheduler.drain_log();
        assert!(
            log.iter().any(|line| line.contains("quit (automatic")),
            "was: {log:?}"
        );
    }
}
