//! The way out to the river through the tower at the Reed Postern, and its door: one leaf of oak in a doorway for those who walk.
//! It is open from Dayspring to the Snuffing, as the great gates are. At night the watch lets in whoever comes home late.
//!
//! The simulation knows nothing of this. Nobody in the city has a place outside the walls, and the streets are baked as if the tower
//! were whole (`carved.rs`), so nobody but the player goes through. The rules hold for everybody all the same:
//!
//! * The leaf never shuts on a body. When somebody comes into its way it goes back, and shuts when they have been gone for a while.
//! * Nor does it open into one: the watch waits until they step back.
//! * Whoever stands outside gets in, by night too, with a key and without a word.
//! * Without a clock it is open.

#[cfg(test)]
pub(in crate::city) mod tests;

use super::{
    ClockSample, GatePosition, GateSchedule, Motion,
    grates::{Call, GateWatch, LETS_NOBODY_OUT, calls},
    works,
};
use crate::{
    city::{Building, CollisionWorld, WALL_THICKNESS, wall_stone},
    controller::{DynamicBarrier, PlayerController},
    smart_actors::{ChatInputState, WorldClockState, actors::ActorView, dogs::StreetDog},
    soundscape::SoundscapeCue,
};
use bevy::{
    prelude::*,
    window::{CursorOptions, PrimaryWindow},
};
use std::f32::consts::FRAC_PI_2;

/// The tower in the plan.
pub(in crate::city) const TOWER: &str = "gate_reed_1";
/// Its middle, and the ways into the city and north along the wall. `scripts/wall/wall_postern.py` has the same measures, and
/// `tests.rs` compares them with the plan and with the form.
const MIDDLE: Vec2 = Vec2::new(-318.5, -374.5);
const INTO: Vec2 = Vec2::new(0.992_546, -0.121_869);
const NORTH: Vec2 = Vec2::new(0.121_869, 0.992_546);

/// Half as deep as the tower, and the plane that the leaf shuts against.
const DEEP_M: f32 = 10.0;
const SHUT_M: f32 = -8.9;
/// Half as wide as the passage and as the doorway.
const HALF_M: f32 = 1.30;
const DOOR_M: f32 = 0.95;
/// Where the leaf turns, how long and how high it is, and how far its nails and its ring stand out from it.
const HINGE: Vec2 = Vec2::new(SHUT_M + 0.035, 1.10);
const LONG_M: f32 = 2.10;
const HIGH_M: f32 = 2.62;
const THICK_M: f32 = 0.135;
const RING_M: f32 = 0.045;
/// Under the vault, in steps: from the middle to here, and how high it is free there.
const VAULT: [[f32; 2]; 2] = [[0.90, 3.10], [HALF_M, 2.68]];
const ARCH: [[f32; 2]; 2] = [[0.60, 2.38], [DOOR_M, 2.04]];
/// The tower is whole from here on.
const OVER_M: f32 = 3.45;

const SWING_SECONDS: f32 = 2.5;
/// From when one hears the key until the leaf moves.
const KEY_SECONDS: f32 = 1.1;
/// Open so far it lets a body through.
const THROUGH: f32 = 0.7;
/// So long nobody may have been in its way when it shuts.
const FREE_SECONDS: f32 = 3.0;
/// From here one can knock, and from here the watch sees that somebody comes.
const KNOCK_M: f32 = 8.0;
const SEEN_M: f32 = 22.0;
/// They shut it when nobody has been before it for so long, or when nobody has come in for so long.
const CALLED_SECONDS: f32 = 20.0;
const LONGEST_CALL_SECONDS: f32 = 90.0;
/// And so long after the one that they let in.
const BEHIND_SECONDS: f32 = 2.0;
const ASIDE_M: f32 = 4.0;
const ALOFT_M: f32 = 4.0;
/// From a player's middle to the crown and to the soles, and to the side.
const HALF_BODY_M: f32 = 0.9;
const HALF_BROAD_M: f32 = 0.35;
/// Whoever leans on the leaf is not in it.
const LEAN_M: f32 = 0.03;

const HAIL: &str = "The watch, behind the door: \"Late, are you? Knock, and I turn the key. It costs you nothing.\"";
const LETS_IN: &str = "The watch: \"Come in, and mind the sill. I lock it behind you.\"";
const STEP_BACK: &str = "The watch: \"Step back from the door, or I cannot open it.\"";
const KNOCK_HINT: &str = "O: knock for the watch";
const TURNING_HINT: &str = "The watch is turning the key";
const INSIDE_HINT: &str = "The postern is shut until Dayspring";

/// From the middle of the tower: so far towards the city, and so far north.
fn at(d: f32, v: f32) -> Vec2 {
    MIDDLE + INTO * d + NORTH * v
}

fn from_the_middle(at: Vec2) -> Vec2 {
    let far = at - MIDDLE;
    Vec2::new(far.dot(INTO), far.dot(NORTH))
}

/// Whether a place is on the floor of the passage. In the city that climbs that is the floor of the tower.
pub(in crate::city) fn on_its_floor(at: Vec2) -> bool {
    let at = from_the_middle(at);
    at.x.abs() <= DEEP_M + 0.05 && at.y.abs() <= HALF_M
}

/// Where the tower may be open in `carved.rs`.
#[cfg(test)]
pub(in crate::city) const OPEN: [[f32; 4]; 1] = [[-329.9, -377.1, -307.1, -371.9]];

/// What stops a body at a bay of the wall is a box round it, and much wider than its stone. Two of them reach over the passage, and
/// end within the tower on its own side of it.
pub(in crate::city) fn beside_the_way([min, max]: [Vec2; 2]) -> [Vec2; 2] {
    let ends = |x: f32| {
        // The middle of the passage there, and from it to its walls.
        let middle = MIDDLE.y + (x - MIDDLE.x) * INTO.y / INTO.x;
        (middle, HALF_M / NORTH.y + 0.05)
    };
    let within = |x: f32| (x - MIDDLE.x).abs() < DEEP_M + WALL_THICKNESS;
    if !within(min.x) || !within(max.x) {
        return [min, max];
    }
    let [(a, half), (b, _)] = [min.x, max.x].map(ends);
    let [south, north] = [a.min(b) - half, a.max(b) + half];
    if max.y <= south || min.y >= north {
        [min, max]
    } else if (min.y + max.y) * 0.5 < (south + north) * 0.5 {
        [min, max.with_y(south)]
    } else {
        [min.with_y(north), max]
    }
}

/// The stone round the passage, and what stands in it, each with how high it is over the floor. The leaf lies along the north wall
/// by day, and whoever walks there at night does not miss the hand's breadth.
fn stone([a, b, c, d]: [Vec2; 4], [bottom, top]: [f32; 2]) -> Vec<(Vec<Vec2>, [f32; 2])> {
    // On the walls of the plan, that are no more square than any.
    let on = |p: Vec2, q: Vec2, v: f32| {
        let [from, to] = [p, q].map(|p| from_the_middle(p).y);
        p.lerp(q, (v - from) / (to - from))
    };
    let country = |v: f32| on(a, d, v);
    let city = |v: f32| on(b, c, v);
    let mut all = vec![
        (vec![a, b, city(-HALF_M), country(-HALF_M)], [bottom, top]),
        (vec![country(HALF_M), city(HALF_M), c, d], [bottom, top]),
        // Between them, over the vault. In the city that climbs the soil is lower under a house.
        (
            vec![
                country(-HALF_M),
                city(-HALF_M),
                city(HALF_M),
                country(HALF_M),
            ],
            [OVER_M, top],
        ),
        (
            vec![
                country(-HALF_M),
                city(-HALF_M),
                city(HALF_M),
                country(HALF_M),
            ],
            [bottom, 0.0],
        ),
        (
            vec![
                at(SHUT_M, HINGE.y - RING_M),
                at(HINGE.x + LONG_M, HINGE.y - RING_M),
                at(HINGE.x + LONG_M, HALF_M),
                at(SHUT_M, HALF_M),
            ],
            [bottom, HIGH_M],
        ),
    ];
    for side in [-1.0, 1.0] {
        let shut = |v: f32| at(SHUT_M, v * side);
        let doorway = |u: f32, v: f32| vec![country(u * side), shut(u), shut(v), country(v * side)];
        let passage = |u: f32, v: f32| vec![shut(u), city(u * side), city(v * side), shut(v)];
        all.push((doorway(DOOR_M, HALF_M), [bottom, OVER_M]));
        let mut before = 0.0;
        for [half, high] in ARCH {
            all.push((doorway(before, half), [high, OVER_M]));
            before = half;
        }
        before = 0.0;
        for [half, high] in VAULT {
            all.push((passage(before, half), [high, OVER_M]));
            before = half;
        }
    }
    all
}

/// The solids of the tower with the way through it, in place of the plain one. Says whether this is that house.
pub(in crate::city) fn add_solids(
    world: &mut CollisionWorld,
    building: &Building,
    height: [f32; 2],
) -> bool {
    if building.id != TOWER || wall_stone::old() {
        return false;
    }
    let ring: Vec<Vec2> = building
        .polygon
        .iter()
        .copied()
        .map(Vec2::from_array)
        .collect();
    let ring = ring.try_into().expect("the tower has four corners");
    for (ring, [low, high]) in stone(ring, height) {
        let ring: Vec<[f32; 2]> = ring.into_iter().map(|at| at.to_array()).collect();
        world.add_convex_prism(&ring, low, high);
    }
    true
}

/// What turns: the leaf hangs on this, and here it has its hooks.
#[derive(Component)]
pub(in crate::city) struct Hinge;

/// What stops a body when it is shut.
#[derive(Component)]
pub(in crate::city) struct Shut;

/// The middle of the leaf when it is shut.
fn shut_middle() -> Vec2 {
    at(HINGE.x + THICK_M * 0.5, HINGE.y - LONG_M * 0.5)
}

fn shut_half() -> Vec3 {
    // A box along X and Z round a leaf that stands a little aslant.
    let half = Vec2::new(THICK_M, LONG_M) * 0.5;
    let [x, z] = [INTO, NORTH].map(|way| way.abs().dot(Vec2::new(half.x, half.y)));
    Vec3::new(x, HIGH_M * 0.5, z)
}

/// Where the leaf hangs, on a floor of this height. What is seen of it is put on it (`wall_stone.rs`).
pub(in crate::city) fn spawn(commands: &mut Commands, foot: f32) -> Entity {
    let (hinge, middle, half) = (at(HINGE.x, HINGE.y), shut_middle(), shut_half());
    commands.spawn((
        Name::new("Reed Postern lock"),
        Shut,
        Transform::from_xyz(middle.x, foot + half.y, middle.y),
        DynamicBarrier {
            half_size: half,
            active: false,
        },
    ));
    let hinge = commands.spawn((
        Name::new("Reed Postern leaf"),
        Hinge,
        // Open, until a clock says otherwise.
        Transform::from_xyz(hinge.x, foot, hinge.y).with_rotation(turned(1.0)),
        Visibility::default(),
    ));
    hinge.id()
}

fn turned(open: f32) -> Quat {
    Quat::from_rotation_y(-FRAC_PI_2 * open)
}

/// Where a body is: how far towards the city from the middle of the tower, how far north, and its soles over the floor.
#[derive(Clone, Copy, Debug)]
struct Stand {
    d: f32,
    v: f32,
    soles: f32,
}

impl Stand {
    fn new(middle: Vec3, half: f32, foot: f32) -> Self {
        let Vec2 { x: d, y: v } = from_the_middle(middle.xz());
        Self {
            d,
            v,
            soles: middle.y - half - foot,
        }
    }

    fn on_the_floor(&self) -> bool {
        (-1.0..HIGH_M).contains(&self.soles)
    }

    /// Where the leaf swings, with room for a body. Not in the doorway, where one leans on it from outside.
    fn swung_over(&self) -> bool {
        let far = HINGE.x + LONG_M + HALF_BROAD_M;
        self.on_the_floor()
            && self.v.abs() < HALF_M
            && (HINGE.x - HALF_BROAD_M + 0.10..far).contains(&self.d)
    }

    fn outside(&self, room: f32) -> bool {
        self.v.abs() < HALF_M + ASIDE_M
            && (-ALOFT_M..ALOFT_M).contains(&self.soles)
            && (-DEEP_M - room..HINGE.x).contains(&self.d)
            && !self.swung_over()
    }

    /// In the city, or in the passage behind the leaf.
    fn come_in(&self) -> bool {
        self.d > HINGE.x && !self.swung_over() && self.d < SEEN_M
    }

    fn behind_the_door(&self) -> bool {
        self.on_the_floor() && self.v.abs() < HALF_M && (HINGE.x..HINGE.x + 3.0).contains(&self.d)
    }
}

/// Who is about the door in this frame.
#[derive(Clone, Copy, Debug, Default)]
struct Around {
    /// Somebody is where the leaf swings.
    swing: bool,
    player: Option<Stand>,
    /// Somebody else is shut out.
    stranger: bool,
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
    /// The watch has spoken to whoever is outside, and to whoever stands in the way.
    hailed: bool,
    warned: bool,
}

impl Default for Door {
    fn default() -> Self {
        Self {
            open: Motion::at(1.0),
            called: None,
            key: None,
            free: FREE_SECONDS,
            hailed: false,
            warned: false,
        }
    }
}

impl Door {
    /// Where the clock wants it, without a sound. Whoever stands in its way keeps it open.
    fn snap(&mut self, position: GatePosition, around: &Around) {
        *self = Self {
            hailed: self.hailed,
            ..default()
        };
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
        match around.player {
            Some(player) if player.outside(KNOCK_M) => call.left = CALLED_SECONDS,
            Some(player) if player.come_in() => call.left = call.left.min(BEHIND_SECONDS),
            _ => {}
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
        self.free = if around.swing {
            0.0
        } else {
            self.free + seconds
        };
        let wanted = day || self.called.is_some() || around.stranger;
        if self.open.is_at(0.0) {
            return self.unlock(wanted, around, seconds);
        }
        // One that has gone back for somebody stays so for a while.
        let stays = self.open.target > 0.5 && self.free < FREE_SECONDS;
        let target = if wanted || around.swing || stays {
            1.0
        } else {
            0.0
        };
        let mut heard = None;
        if self.open.target != target {
            self.open.start(target, SWING_SECONDS);
            heard = Some(Heard::Leaf {
                opens: target > 0.5,
            });
        }
        let _ = self.open.advance(seconds);
        if self.open.is_at(0.0) {
            heard = Some(Heard::Key);
        }
        heard
    }

    fn unlock(&mut self, wanted: bool, around: &Around, seconds: f32) -> Option<Heard> {
        if !wanted {
            self.key = None;
            return None;
        }
        if around.swing {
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

    /// What the watch says to the player, and does. It is night, or the door is not open yet.
    fn attend(&mut self, player: &Stand, called: bool, watch: &mut GateWatch) {
        let shut = self.open.value < THROUGH;
        if player.outside(SEEN_M) {
            if !self.hailed && shut {
                self.hailed = true;
                watch.said.push(HAIL);
            }
        } else if player.come_in() || player.d.abs() > 2.0 * SEEN_M {
            self.hailed = false;
        }
        if player.outside(KNOCK_M) {
            if self.called.is_some() {
                if shut {
                    watch.hint = TURNING_HINT;
                }
            } else if shut {
                watch.hint = KNOCK_HINT;
                if called {
                    self.called = Some(Call::new(CALLED_SECONDS));
                    watch.said.push(LETS_IN);
                }
            }
        } else if player.behind_the_door() && shut && self.called.is_none() {
            watch.hint = INSIDE_HINT;
            if called {
                watch.said.push(LETS_NOBODY_OUT);
            }
        }
    }

    /// At Dayspring somebody leans on the leaf from within.
    fn warn(&mut self, position: GatePosition, around: &Around, watch: &mut GateWatch) {
        let blocks = position == GatePosition::Open
            && self.open.is_at(0.0)
            && around.player.is_some_and(|player| player.swung_over());
        if blocks && !self.warned {
            watch.said.push(STEP_BACK);
        }
        self.warned = blocks;
    }
}

#[derive(Resource, Debug)]
pub(in crate::city) struct PosternRuntime {
    schedule: GateSchedule,
    position: GatePosition,
    door: Door,
}

impl Default for PosternRuntime {
    fn default() -> Self {
        Self {
            schedule: GateSchedule::default(),
            position: GatePosition::Open,
            door: Door::default(),
        }
    }
}

impl PosternRuntime {
    /// A loaded city is another timeline.
    pub(super) fn forget(&mut self) {
        self.schedule = default();
    }
}

/// The leaf is never in a body but when a city is loaded, or for one who flies.
fn in_a_body(middle: Vec3, half: Vec3, player: Vec3) -> bool {
    let away = (player - middle).abs() - half;
    away.x.max(away.z) < HALF_BROAD_M - LEAN_M && away.y < HALF_BODY_M
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn move_the_leaf(
    time: Res<Time<Real>>,
    clock: Option<Res<WorldClockState>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    chat: Option<Res<ChatInputState>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    others: Query<&GlobalTransform, Or<(With<ActorView>, With<StreetDog>)>>,
    mut runtime: ResMut<PosternRuntime>,
    mut watch: ResMut<GateWatch>,
    mut cues: MessageWriter<SoundscapeCue>,
    mut hinges: Query<&mut Transform, With<Hinge>>,
    mut locks: Query<(&Transform, &mut DynamicBarrier), (With<Shut>, Without<Hinge>)>,
) {
    let Ok(mut hinge) = hinges.single_mut() else {
        return;
    };
    let foot = hinge.translation.y;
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
    let at = players.single().ok().map(GlobalTransform::translation);
    let player = at.map(|at| Stand::new(at, HALF_BODY_M, foot));
    let mut around = Around {
        player,
        swing: player.is_some_and(|player| player.swung_over()),
        ..default()
    };
    let door = &mut runtime.door;
    // By day it stands open, and nobody is asked.
    if position == GatePosition::Closed || !door.open.is_at(1.0) {
        for other in &others {
            let other = other.translation();
            if other.xz().distance_squared(MIDDLE) > (DEEP_M + KNOCK_M).powi(2) {
                continue;
            }
            let stand = Stand::new(other, 0.0, foot);
            around.swing |= stand.swung_over();
            around.stranger |= position == GatePosition::Closed && stand.outside(KNOCK_M);
        }
    }
    if action.is_some_and(|action| action.is_silent()) {
        door.snap(position, &around);
    }
    if position == GatePosition::Closed
        && let Some(player) = &player
    {
        let called = calls(keyboard.as_deref(), &cursor, chat.as_deref());
        door.attend(player, called, &mut watch);
    }
    door.warn(position, &around, &mut watch);
    let heard = door.step(position, &around, time.delta_secs());
    let lock = shut_middle();
    match heard {
        Some(Heard::Key) => {
            cues.write(SoundscapeCue::CustodyKeys {
                position: Vec3::new(lock.x, foot + 1.1, lock.y),
            });
        }
        Some(Heard::Leaf { opens }) => {
            info!(
                "[gates] the door of the Reed Postern {}",
                if opens { "opens" } else { "shuts" }
            );
            cues.write(SoundscapeCue::GaolDoor {
                position: Vec3::new(lock.x, foot + 1.1, lock.y),
            });
        }
        None => {}
    }
    let open = works::held("CATHEDRAL_REED_POSTERN").unwrap_or(door.open.value);
    let turned = turned(open);
    // It moves for some seconds a day.
    if hinge.rotation != turned {
        hinge.rotation = turned;
    }
    for (middle, mut barrier) in &mut locks {
        let half = barrier.half_size;
        let stops = open < THROUGH && !at.is_some_and(|at| in_a_body(middle.translation, half, at));
        if barrier.active != stops {
            barrier.active = stops;
        }
    }
}
