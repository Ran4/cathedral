//! The player's hand over the stone: which point the eye rests on, what E does
//! there, and the line that says so.
//!
//! The line tells what the hand does and never what the game allows. That one
//! learns from people, and the engine refuses whatever is no move.

use super::{Flag, MerelsBoard, on_the_stone};
use crate::{
    controller::{PlayerCamera, PlayerController},
    map::MapState,
    smart_actors::SmartActorRuntime,
};
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::merels::{HAND_M, Hand, MerelsView, Now, Outcome, Place, Point, Side};

const KEY: KeyCode = KeyCode::KeyE;
/// How near a point the eye has to rest. They are 7 cm apart.
const POINT_M: f32 = 0.045;
/// How near the middle it has to rest to sweep the stone.
const MIDDLE_M: f32 = 0.032;
/// Half of the stone with the heaps, `[x, z]`.
const STONE_M: [f32; 2] = [0.26, 0.42];
/// Nobody reaches down from higher up.
const EYE_M: f32 = 2.4;
/// How high a man is held.
const HELD_M: f32 = 0.045;
/// As long as a mark of chalk takes.
const SWEEP_S: f32 = 1.4;
/// How long the hand waits for the engine's word before the man is put back.
const WAIT_S: f32 = 0.35;

/// What the eye rests on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Aim {
    Point(Point),
    Middle,
    /// Somewhere else on the stone.
    Stone,
}

#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct MerelsHand {
    aim: Option<Aim>,
    /// The point with the ring: any one that the eye rests on while it is the
    /// pebbles' turn, so that it gives nothing away.
    ring: Option<Point>,
    lifted: Option<Point>,
    /// Where the lifted man is held, from the middle of the stone.
    over: Vec3,
    /// How much of the stone is swept, from 0 to 1.
    swept: f32,
    /// How long the hand still waits for the engine.
    waits_s: f32,
    /// What the hand has done, for the engine.
    does: Option<Hand>,
    line: String,
}

impl MerelsHand {
    pub(super) fn has_lifted(&self) -> Option<Point> {
        self.lifted
    }

    pub(super) fn over(&self) -> Vec3 {
        self.over
    }

    pub(super) fn ringed(&self) -> Option<Point> {
        self.ring
    }

    /// The line under the crosshair.
    pub fn line(&self) -> &str {
        &self.line
    }

    /// What the hand has done since this was last asked.
    pub fn take(&mut self) -> Option<Hand> {
        self.does.take()
    }

    pub fn has_done_something(&self) -> bool {
        self.does.is_some()
    }

    /// Whether the hand is busy on the stone: it holds a man, has just put one
    /// down, or sweeps.
    pub fn is_at_work(&self) -> bool {
        self.lifted.is_some() || self.waits_s > 0.0 || self.swept > 0.0
    }

    /// One that has lifted the man on a point, for the tests of what else the
    /// player holds.
    #[cfg(test)]
    pub(crate) fn that_holds(point: Point) -> Self {
        Self {
            lifted: Some(point),
            ..default()
        }
    }

    fn empty(&mut self) {
        self.lifted = None;
        self.swept = 0.0;
        self.waits_s = 0.0;
    }

    /// One frame with the key. `seconds` is how long it has been held since
    /// the last frame, or `None` while it is up.
    fn work(&mut self, view: &MerelsView, pressed: bool, seconds: Option<f32>) {
        if self.waits_s > 0.0 {
            return;
        }
        let Some(seconds) = seconds else {
            self.swept = 0.0;
            return;
        };
        match self.aim {
            Some(Aim::Middle) if self.lifted.is_none() => {
                // A key that came down on a point sweeps nothing.
                if !pressed && self.swept == 0.0 {
                    return;
                }
                self.swept += (seconds / SWEEP_S).max(f32::EPSILON);
                if self.swept >= 1.0 {
                    self.send(Hand::Sweep);
                }
            }
            Some(Aim::Point(point)) if pressed => match self.at(view, point) {
                Some(Does::Lift) => self.lifted = Some(point),
                Some(Does::PutBack) => self.lifted = None,
                Some(Does::Plays(hand)) => self.send(hand),
                None => {}
            },
            _ => self.swept = 0.0,
        }
    }

    fn send(&mut self, hand: Hand) {
        self.does = Some(hand);
        self.swept = 0.0;
        self.waits_s = WAIT_S;
    }

    /// What the key does on a point, whether it is a move or not.
    fn at(&self, view: &MerelsView, point: Point) -> Option<Does> {
        if !at_play(view) {
            return None;
        }
        Some(match (self.lifted, lies_on(view, point)) {
            (Some(from), _) if from == point => Does::PutBack,
            (Some(from), None) => Does::Plays(Hand::Move(from, point)),
            (Some(_), Some(_)) => return None,
            (None, Some(Side::White)) => Does::Lift,
            (None, Some(Side::Red)) => Does::Plays(Hand::Take(point)),
            (None, None) if heap(view) => Does::Plays(Hand::Lay(point)),
            (None, None) => return None,
        })
    }

    fn says(&self, view: &MerelsView) -> String {
        let Some(aim) = self.aim else {
            return String::new();
        };
        if self.swept > 0.0 {
            let done = (self.swept * 10.0).round().min(10.0) as usize;
            return format!(
                "Sweeping the stone  [{}{}]",
                "#".repeat(done),
                "-".repeat(10 - done)
            );
        }
        let stands = match view.now {
            Now::Pebbles => match (aim, view.fresh) {
                (Aim::Point(point), Some(fresh)) if point == fresh => {
                    "This tile was not here before."
                }
                (Aim::Stone, Some(_)) => "One of the tiles was not here before.",
                (Aim::Stone, None) => "A game scratched in the stone. The pebbles are to move.",
                _ => "",
            },
            Now::PebblesOwed => "Your turn is not done yet.",
            Now::Tiles => "It is the tiles' turn, and nobody answers while you stand here.",
            Now::Over(Outcome::Won(Side::White)) => "The tiles are beaten.",
            Now::Over(Outcome::Won(Side::Red)) => "The pebbles are beaten.",
            Now::Over(Outcome::Nobody) => "Nobody has won this one.",
        };
        let key = match aim {
            Aim::Middle if self.lifted.is_none() => "Hold E to sweep the stone",
            Aim::Point(point) => match self.at(view, point) {
                Some(Does::Lift) => "E: lift the pebble",
                Some(Does::PutBack) => "E: put it back",
                Some(Does::Plays(Hand::Move(..))) => "E: put the pebble down",
                Some(Does::Plays(Hand::Lay(_))) => "E: lay a pebble",
                Some(Does::Plays(Hand::Take(_))) => "E: take the tile",
                Some(Does::Plays(Hand::Sweep)) | None => "",
            },
            _ => "",
        };
        match (stands, key) {
            ("", key) => key.to_owned(),
            (stands, "") => stands.to_owned(),
            (stands, key) => format!("{stands}    {key}"),
        }
    }
}

enum Does {
    Lift,
    PutBack,
    Plays(Hand),
}

/// Whether it is the pebbles that have something to do.
fn at_play(view: &MerelsView) -> bool {
    matches!(view.now, Now::Pebbles | Now::PebblesOwed)
}

fn lies_on(view: &MerelsView, point: Point) -> Option<Side> {
    let man = view.men.iter().position(|man| *man == Place::On(point))?;
    Some([Side::White, Side::Red][man % 2])
}

/// Whether there are pebbles to lay.
fn heap(view: &MerelsView) -> bool {
    view.men.iter().step_by(2).any(|man| *man == Place::Hand)
}

/// Where the eye meets the stone, from the middle of it, and what lies there.
pub(super) fn aim(eye: Vec3, forward: Vec3, flag: &Flag) -> Option<(Aim, Vec3)> {
    let level = flag.0.rotation.inverse();
    let (eye, forward) = (level * (eye - flag.0.translation), level * forward);
    if !(0.0..EYE_M).contains(&eye.y) || forward.y > -0.05 {
        return None;
    }
    let at = eye - forward * (eye.y / forward.y);
    if at.x.abs() > STONE_M[0] || at.z.abs() > STONE_M[1] {
        return None;
    }
    let at = at.with_y(0.0);
    if at.length() < MIDDLE_M {
        return Some((Aim::Middle, at));
    }
    let off = |point: &Point| on_the_stone(*point).distance(at);
    let nearest = Point::ALL
        .into_iter()
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .filter(|point| off(point) < POINT_M);
    Some((nearest.map_or(Aim::Stone, Aim::Point), at))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn reach(
    time: Res<Time>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    runtime: Option<Res<SmartActorRuntime>>,
    board: Res<MerelsBoard>,
    flag: Res<Flag>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    map: Option<Res<MapState>>,
    mut hand: ResMut<MerelsHand>,
) {
    // The key is the city's only while the crosshair is, as every other one,
    // and the map takes both hands.
    let free = runtime.is_some_and(|runtime| runtime.interactions_enabled())
        && !map.is_some_and(|map| map.open)
        && cursor
            .single()
            .is_ok_and(|cursor| cursor.grab_mode != CursorGrabMode::None);
    let near = players.single().is_ok_and(|player| {
        let off = player.translation().xz().distance(flag.0.translation.xz());
        f64::from(off) <= HAND_M
    });
    let seen = (free && near)
        .then(|| cameras.single().ok())
        .flatten()
        .and_then(|camera| aim(camera.translation(), camera.forward().into(), &flag));
    let Some((view, (aim, at))) = board.0.as_ref().zip(seen) else {
        if *hand != MerelsHand::default() {
            *hand = MerelsHand::default();
        }
        return;
    };
    let mut next = hand.clone();
    // The engine's word is what the board shows now. Without it the man goes
    // back to where it lay.
    if board.is_changed() {
        next.empty();
    } else if next.waits_s > 0.0 {
        next.waits_s -= time.delta_secs();
        if next.waits_s <= 0.0 {
            next.empty();
        }
    }
    next.aim = Some(aim);
    next.ring = match aim {
        Aim::Point(point) if at_play(view) => Some(point),
        _ => None,
    };
    if next.waits_s <= 0.0 {
        next.over = match aim {
            Aim::Point(point) => on_the_stone(point),
            _ => at,
        } + Vec3::Y * HELD_M;
    }
    let (pressed, held) = keyboard.map_or((false, false), |keys| {
        (keys.just_pressed(KEY), keys.pressed(KEY))
    });
    next.work(view, pressed, held.then(|| time.delta_secs()));
    next.line = next.says(view);
    if *hand != next {
        *hand = next;
    }
}
