//! The gates at the foot of the two stairs that lead up on the wall (`wall_walk.rs`): a leaf of bars, that anybody goes
//! past by day. At the Snuffing the watch shuts it, as the gates of the city. Whoever wants up at night asks for it, and
//! whoever is up comes down.
//!
//! * The leaf never shuts on a body. When somebody comes into its way it goes back, and shuts when they have been gone
//!   for a while.
//! * Without a clock it is open.

#[cfg(test)]
pub(in crate::city) mod tests;

use super::{
    ClockSample, GatePosition, GateSchedule, Motion,
    grates::{Call, GateWatch, calls},
};
use crate::{
    city::fronts::works::{CLIMB_HALF_M, Climb},
    controller::{DynamicBarrier, PlayerController, SeeThrough},
    smart_actors::{ChatInputState, WorldClockState, actors::ActorView, dogs::StreetDog},
    soundscape::SoundscapeCue,
};
use bevy::{
    prelude::*,
    window::{CursorOptions, PrimaryWindow},
};
use std::f32::consts::{FRAC_PI_2, PI};

/// How long the leaf is, and how high. `scripts/wall/wall_walk.py` has the same measures.
const LONG_M: f32 = 0.90;
const HIGH_M: f32 = 2.20;
/// Half as thick as what stops a body.
const THICK_M: f32 = 0.06;
const SWING_SECONDS: f32 = 1.6;
/// From when one hears the key until the leaf moves.
const KEY_SECONDS: f32 = 1.1;
/// Open so far it lets a body through.
const THROUGH: f32 = 0.75;
/// So long nobody may have been in its way when it shuts.
const FREE_SECONDS: f32 = 3.0;
/// From here one can ask.
const ASK_M: f32 = 3.0;
/// They shut it when nobody has been by it for so long, or in any case.
const CALLED_SECONDS: f32 = 4.0;
const LONGEST_CALL_SECONDS: f32 = 60.0;
/// From a player's middle to the crown and to the soles, and to the side.
const HALF_BODY_M: f32 = 0.9;
const HALF_BROAD_M: f32 = 0.35;
/// Whoever leans on the leaf is not in it.
const LEAN_M: f32 = 0.03;

const HAIL: &str = "The watch, from the wall: \"The stair is shut for the night. If you must come up, ask, and I let you.\"";
const LETS_UP: &str = "The watch: \"Up with you, then. Keep a hand on the rail, it is dark at the landing.\"";
const ASK_HINT: &str = "O: ask the watch to let you up on the wall";
const TURNING_HINT: &str = "The watch is opening the stair";
const INSIDE_HINT: &str = "O: open the gate of the stair";

/// What turns: the leaf hangs on this.
#[derive(Component, Debug)]
pub(in crate::city) struct StairGate {
    /// Its hinge, the way up the stair, and the way out from the wall.
    at: Vec3,
    up: Vec2,
    out: Vec2,
    lock: Entity,
    door: Door,
}

/// Where the leaf of this stair hangs.
pub(in crate::city) fn spawn(commands: &mut Commands, climb: &Climb) -> Entity {
    let [up, out] = climb.ways();
    let at = Vec3::new(climb.hinge.x, climb.low, climb.hinge.y);
    let middle = climb.hinge + out * LONG_M * 0.5;
    // A box along X and Z round a leaf that stands a little aslant.
    let half = out.abs() * LONG_M * 0.5 + up.abs() * THICK_M;
    let lock = commands.spawn((
        Name::new("Lock of a stair on the wall"),
        Transform::from_xyz(middle.x, at.y + HIGH_M * 0.5, middle.y),
        DynamicBarrier {
            half_size: Vec3::new(half.x, HIGH_M * 0.5, half.y),
            active: false,
        },
        SeeThrough,
    ));
    let lock = lock.id();
    let gate = StairGate {
        at,
        up,
        out,
        lock,
        door: Door::default(),
    };
    // Open, until a clock says otherwise.
    let place = Transform::from_translation(at).with_rotation(gate.turned(1.0));
    let hinge = commands.spawn((Name::new("Gate of a stair on the wall"), place, Visibility::default(), gate));
    hinge.id()
}

impl StairGate {
    /// The leaf lies along X as it is made. Shut it reaches out from the wall, and open it lies back along that.
    fn turned(&self, open: f32) -> Quat {
        let yaw = |way: Vec2| (-way.y).atan2(way.x);
        let shut = yaw(self.out);
        let turn = (yaw(-self.up) - shut + PI).rem_euclid(2.0 * PI) - PI;
        debug_assert!((turn.abs() - FRAC_PI_2).abs() < 1e-3);
        Quat::from_rotation_y(shut + turn * open)
    }

    fn stand(&self, middle: Vec3, half: f32) -> Stand {
        let far = (middle - self.at).xz();
        Stand {
            up: far.dot(self.up),
            out: far.dot(self.out) - LONG_M * 0.5,
            soles: middle.y - half - self.at.y,
        }
    }
}

/// Where a body is: how far up the stair from the leaf, how far out from the middle of that, and its soles over the foot.
#[derive(Clone, Copy, Debug)]
struct Stand {
    up: f32,
    out: f32,
    soles: f32,
}

impl Stand {
    /// Where the leaf swings, with room for a body. Not where one leans on it from the steps.
    fn swung_over(&self) -> bool {
        let far = LONG_M + HALF_BROAD_M;
        (-1.0..HIGH_M).contains(&self.soles)
            && (-far..HALF_BROAD_M + THICK_M - LEAN_M).contains(&self.up)
            && self.out.abs() < LONG_M * 0.5 + HALF_BROAD_M
    }

    fn outside(&self) -> bool {
        (-1.5..1.0).contains(&self.soles) && (-ASK_M..0.0).contains(&self.up) && self.out.abs() < ASK_M * 0.6
    }

    fn inside(&self) -> bool {
        (-0.5..HIGH_M).contains(&self.soles) && (0.0..ASK_M).contains(&self.up) && self.out.abs() < CLIMB_HALF_M + 0.3
    }

    /// One of the city comes down, or stands right before the leaf.
    fn waits(&self) -> bool {
        self.inside() || self.outside() && self.up < -1.3 && self.out.abs() < 0.4
    }
}

/// Who is about a gate in this frame.
#[derive(Clone, Copy, Debug, Default)]
struct Around {
    swing: bool,
    player: Option<Stand>,
    /// Somebody else is to go through.
    other: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Heard {
    Key,
    Leaf { opens: bool },
}

#[derive(Debug)]
struct Door {
    open: Motion,
    called: Option<Call>,
    /// So long until the key has turned.
    key: Option<f32>,
    /// For how long nobody has been in the way of the leaf.
    free: f32,
    hailed: bool,
}

impl Default for Door {
    fn default() -> Self {
        Self {
            open: Motion::at(1.0),
            called: None,
            key: None,
            free: FREE_SECONDS,
            hailed: false,
        }
    }
}

impl Door {
    /// Where the clock wants it, without a sound. Whoever stands in its way keeps it open.
    fn snap(&mut self, position: GatePosition, around: &Around) {
        *self = default();
        if position == GatePosition::Closed {
            if around.swing {
                self.free = 0.0;
            } else {
                self.open.snap(0.0);
            }
        }
    }

    fn wait(&mut self, seconds: f32, around: &Around) {
        let Some(call) = &mut self.called else {
            return;
        };
        call.past += seconds;
        call.left -= seconds;
        if around.player.is_some_and(|player| player.outside() || player.inside()) {
            call.left = CALLED_SECONDS;
        }
        if call.left <= 0.0 || call.past >= LONGEST_CALL_SECONDS {
            self.called = None;
        }
    }

    /// Move it on, and tell what is heard of that.
    fn step(&mut self, position: GatePosition, around: &Around, seconds: f32) -> Option<Heard> {
        let day = position == GatePosition::Open;
        if day {
            self.called = None;
        } else {
            self.wait(seconds, around);
        }
        self.free = if around.swing { 0.0 } else { self.free + seconds };
        let wanted = day || self.called.is_some() || around.other;
        if self.open.is_at(0.0) {
            return self.unlock(wanted, seconds);
        }
        // One that has gone back for somebody stays so for a while.
        let stays = self.open.target > 0.5 && self.free < FREE_SECONDS;
        let target = if wanted || around.swing || stays { 1.0 } else { 0.0 };
        let mut heard = None;
        if self.open.target != target {
            self.open.start(target, SWING_SECONDS);
            heard = Some(Heard::Leaf { opens: target > 0.5 });
        }
        let _ = self.open.advance(seconds);
        if self.open.is_at(0.0) {
            heard = Some(Heard::Key);
        }
        heard
    }

    /// It opens away from whoever comes down, and is only bars: who stands before it steps aside.
    fn unlock(&mut self, wanted: bool, seconds: f32) -> Option<Heard> {
        if !wanted {
            self.key = None;
            return None;
        }
        let Some(left) = &mut self.key else {
            self.key = Some(KEY_SECONDS);
            return Some(Heard::Key);
        };
        *left -= seconds;
        if *left > 0.0 {
            return None;
        }
        self.key = None;
        self.open.start(1.0, SWING_SECONDS);
        Some(Heard::Leaf { opens: true })
    }

    /// What the player reads at night, and asks for.
    fn attend(&mut self, player: &Stand, called: bool, watch: &mut GateWatch) {
        let (outside, inside) = (player.outside(), player.inside());
        if !(outside || inside) {
            self.hailed &= player.up.abs() < 4.0 * ASK_M;
            return;
        }
        if self.open.value >= THROUGH {
            return;
        }
        if outside && !self.hailed && self.called.is_none() {
            self.hailed = true;
            watch.said.push(HAIL);
        }
        if self.called.is_some() {
            watch.hint = TURNING_HINT;
            return;
        }
        watch.hint = if outside { ASK_HINT } else { INSIDE_HINT };
        if called {
            self.called = Some(Call::new(CALLED_SECONDS));
            if outside {
                watch.said.push(LETS_UP);
            }
        }
    }
}

#[derive(Resource, Debug)]
pub(in crate::city) struct StairRuntime {
    schedule: GateSchedule,
    position: GatePosition,
}

impl Default for StairRuntime {
    fn default() -> Self {
        Self {
            schedule: GateSchedule::default(),
            position: GatePosition::Open,
        }
    }
}

impl StairRuntime {
    /// A loaded city is another timeline.
    pub(super) fn forget(&mut self) {
        self.schedule = default();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn move_the_leaves(
    time: Res<Time<Real>>,
    clock: Option<Res<WorldClockState>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    chat: Option<Res<ChatInputState>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    others: Query<&GlobalTransform, Or<(With<ActorView>, With<StreetDog>)>>,
    mut runtime: ResMut<StairRuntime>,
    mut watch: ResMut<GateWatch>,
    mut cues: MessageWriter<SoundscapeCue>,
    mut gates: Query<(&mut StairGate, &mut Transform)>,
    mut locks: Query<(&Transform, &mut DynamicBarrier), Without<StairGate>>,
) {
    let sample = clock.as_deref().filter(|clock| clock.present);
    let sample = sample.map(|clock| ClockSample {
        day: clock.day,
        fraction: clock.fraction,
        office: clock.office,
    });
    let action = runtime.schedule.observe(sample);
    if let Some(action) = action {
        runtime.position = action.position();
    }
    let position = runtime.position;
    let night = position == GatePosition::Closed;
    let at = players.single().ok().map(GlobalTransform::translation);
    for (mut gate, mut hinge) in &mut gates {
        // By day they stand open, and nobody is asked.
        if !night && gate.door.open.is_at(1.0) && action.is_none() {
            continue;
        }
        let player = at.map(|at| gate.stand(at, HALF_BODY_M));
        let mut around = Around {
            player,
            swing: player.is_some_and(|player| player.swung_over()),
            ..default()
        };
        for other in &others {
            let other = other.translation();
            if other.distance_squared(gate.at) > (2.0 * ASK_M).powi(2) {
                continue;
            }
            let stand = gate.stand(other, 0.0);
            around.swing |= stand.swung_over();
            around.other |= night && stand.waits();
        }
        if action.is_some_and(|action| action.is_silent()) {
            gate.door.snap(position, &around);
        }
        if night && let Some(player) = &player {
            let called = calls(keyboard.as_deref(), &cursor, chat.as_deref());
            gate.door.attend(player, called, &mut watch);
        }
        let lock = gate.at + (gate.out * LONG_M).extend(1.1).xzy();
        match gate.door.step(position, &around, time.delta_secs()) {
            Some(Heard::Key) => {
                cues.write(SoundscapeCue::CustodyKeys { position: lock });
            }
            Some(Heard::Leaf { opens }) => {
                let goes = if opens { "opens" } else { "shuts" };
                info!("[gates] the gate of the stair on the wall at z {:.0} {goes}", gate.at.z);
                cues.write(SoundscapeCue::GaolDoor { position: lock });
            }
            None => {}
        }
        let open = gate.door.open.value;
        let turned = gate.turned(open);
        // It moves for some seconds a day.
        if hinge.rotation != turned {
            hinge.rotation = turned;
        }
        let Ok((middle, mut barrier)) = locks.get_mut(gate.lock) else {
            continue;
        };
        let half = barrier.half_size;
        // It is never in a body but when a city is loaded, or for one who flies.
        let caught = at.is_some_and(|at| {
            let away = (at - middle.translation).abs() - half;
            away.x.max(away.z) < HALF_BROAD_M - LEAN_M && away.y < HALF_BODY_M
        });
        let stops = open < THROUGH && !caught;
        if barrier.active != stops {
            barrier.active = stops;
        }
    }
}
