//! The grates of the Wool Gate and the Harne Gate. They go down when the leaves of the two others shut, and up when
//! those open, and the watch in the tower lifts them for whoever comes home late. The door of the Reed Postern is in `postern.rs`.
//!
//! The simulation knows nothing of this. Nobody in the city has a place beyond a grate (`tests.rs` walks the whole net),
//! so nobody else than the player can be shut out. The rules hold for everybody all the same:
//!
//! * A grate never comes down on a body. It waits right over it, and if they stay it goes up again until they are gone.
//! * Whoever stands outside gets in, by night too, with a key and without a word.
//! * Without a clock it is up.

#[cfg(test)]
pub(in crate::city) mod tests;

use super::{
    ClockSample, GateKind, GatePosition, GateRuntime, GateSchedule, Motion,
    postern::{self, PosternRuntime},
    stairs::{self, StairRuntime},
    works,
};
use crate::{
    city::terrain_trial::View,
    controller::{DynamicBarrier, PlayerController, SeeThrough},
    smart_actors::{
        ChatInputState, WorldClockState, actors::ActorView, dogs::StreetDog, model::WorldMirror,
        saving::WorldLoaded,
    },
    soundscape::{SoundscapeCue, SoundscapeSet},
};
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use cathedral_sim::Office;

/// A gate with a grate. `scripts/gates/wool.py` and `harne.py` have the same measures, and `tests.rs` compares them.
pub(super) struct Site {
    pub(super) key: &'static str,
    title: &'static str,
    /// The middle of the grate in the plan, and which way along Z the country is.
    pub(super) at: Vec2,
    out: f32,
    /// How far it goes up, and how high it is.
    pub(super) lift_m: f32,
    pub(super) high_m: f32,
    /// Where the arch is higher than the grate its point has bars of its own, in the wall: from here to here. They
    /// never move, and stop only who flies.
    pub(super) crest: Option<[f32; 2]>,
    /// Who goes home through it with a wagon.
    party: Option<&'static str>,
    lever: &'static str,
}

pub(super) const SITES: [Site; 2] = [
    Site {
        key: "wool",
        title: "Wool Gate",
        at: Vec2::new(-24.5, 358.3),
        out: 1.0,
        lift_m: 7.055,
        high_m: 8.62,
        crest: None,
        party: Some("brede_wool_gate"),
        lever: "CATHEDRAL_WOOL_GATE",
    },
    Site {
        key: "harne",
        title: "Harne Gate",
        at: Vec2::new(10.5, -468.5),
        out: -1.0,
        lift_m: 7.685,
        high_m: 8.10,
        crest: Some([7.95, 12.8]),
        party: None,
        lever: "CATHEDRAL_HARNE_GATE",
    },
];

/// Half the passage, and half as thick as what stops a body.
const HALF_WIDE_M: f32 = 7.0;
const HALF_THICK_M: f32 = 0.17;
/// So far within the grate are the bars in the point of an arch.
pub(super) const BEHIND_M: f32 = 0.20;
/// How high the points are over the ground when it is down.
const POINTS_M: f32 = 0.045;
const LOWER_SECONDS: f32 = 5.5;
/// As long as the chain is heard.
const RAISE_SECONDS: f32 = 7.0;

/// So high it waits over somebody who stands on the ground, and lower than this the player does not get in under it.
const WAIT_M: f32 = 2.6;
const HEAD_M: f32 = 1.9;
/// From a player's middle to the crown and to the soles, and to the side.
const HALF_BODY_M: f32 = 0.9;
const HALF_BROAD_M: f32 = 0.35;
/// Whoever leans on it is not under it.
const LEAN_M: f32 = 0.03;
/// It waits already when the player comes this near, for they run. The others are only counted right under it: they
/// work half a metre from it, and none of them has any business beyond.
const PLAYER_ROOM_M: f32 = 2.0;
const OTHERS_ROOM_M: f32 = 0.45;
/// And lower than this nobody else does.
const SHUT_M: f32 = 0.5;
/// So long it waits before it goes up again, and so long nobody may have been there when it then comes down.
const PATIENCE_SECONDS: f32 = 20.0;
const FREE_SECONDS: f32 = 3.0;

/// A shorter way than this, of the whole, is not heard.
const HEARD: f32 = 0.1;

/// From here one can call the watch, and from here they see that somebody comes.
const CALL_M: f32 = 8.0;
const SEEN_M: f32 = 22.0;
/// They let it down when nobody has been before it for so long, or when nobody has come in for so long.
const CALLED_SECONDS: f32 = 20.0;
const LONGEST_CALL_SECONDS: f32 = 90.0;
/// And so long after the one that they let in.
const BEHIND_SECONDS: f32 = 2.0;
/// They look beyond the walls of the passage too, but not up into the air.
const ASIDE_M: f32 = 4.0;
const ALOFT_M: f32 = 4.0;
/// The watch waits for a wagon that is so near.
pub(super) const WAGON_M: f32 = 60.0;
/// So long after a load the city it came from still reaches us.
const SETTLE_SECONDS: f32 = 0.5;

const HAIL: &str = "The watch, from the tower: \"Late, are you? Call up, and the grate comes up. It costs you nothing.\"";
const LETS_IN: &str = "The watch: \"Mind the points, and come in quickly.\"";
pub(super) const LETS_NOBODY_OUT: &str = "The watch: \"Nobody goes out before Dayspring.\"";
const CALL_HINT: &str = "O: call the watch to lift the grate";
const LIFTING_HINT: &str = "The watch is lifting the grate";
const INSIDE_HINT: &str = "The grate is down until Dayspring";
const LEAVES_HINT: &str = "The gate is shut until Dayspring";
const LEAVES_OUTSIDE_HINT: &str =
    "The gate is shut until Dayspring  ·  The watch lets the late in at the Wool Gate, the Harne Gate and the Reed Postern";

/// What moves, and what stops a body: the middle of the grate, over the foot of its gate.
#[derive(Component)]
pub(super) struct Grate {
    pub(super) site: &'static Site,
    foot: f32,
}

impl Grate {
    fn middle(&self, open: f32) -> Vec3 {
        let high = self.foot + POINTS_M + self.site.lift_m * open + self.site.high_m * 0.5;
        Vec3::new(self.site.at.x, high, self.site.at.y)
    }

    /// From there to the ground under it when it is down, as its form counts.
    pub(super) fn sole(&self) -> f32 {
        -POINTS_M - self.site.high_m * 0.5
    }
}

pub(super) fn spawn(commands: &mut Commands, trial: Option<&View>) {
    for site in &SITES {
        let tower = format!("gate_{}_1", site.key);
        let grate = Grate {
            site,
            foot: trial.map_or(0.0, |view| view.town_lift(&tower)),
        };
        if let Some([from, to]) = site.crest {
            let within = site.at.y - site.out * BEHIND_M;
            let high = grate.foot + (from + to) * 0.5;
            commands.spawn((
                Name::new(format!("{} crest", site.title)),
                Transform::from_xyz(site.at.x, high, within),
                DynamicBarrier {
                    half_size: Vec3::new(HALF_WIDE_M, (to - from) * 0.5, HALF_THICK_M),
                    active: true,
                },
                SeeThrough,
            ));
        }
        commands.spawn((
            Name::new(format!("{} grate", site.title)),
            // Up, until a clock says otherwise.
            Transform::from_translation(grate.middle(1.0)),
            Visibility::default(),
            DynamicBarrier {
                half_size: Vec3::new(HALF_WIDE_M, site.high_m * 0.5, HALF_THICK_M),
                active: true,
            },
            SeeThrough,
            grate,
        ));
    }
}

/// What the player reads at a gate that is shut.
#[derive(Resource, Default, Debug)]
pub(crate) struct GateWatch {
    /// What a key does here, or why the way is shut.
    pub(crate) hint: &'static str,
    /// What the watch has just said.
    pub(crate) said: Vec<&'static str>,
}

/// How a body stands to a grate.
#[derive(Clone, Copy, Debug)]
struct Stand {
    /// How far out from it, less than nothing in the city.
    out: f32,
    /// How far from the middle of the passage.
    aside: f32,
    soles: f32,
    crown: f32,
}

impl Stand {
    /// So high the points have to be. In steps, so that the grate does not follow every hair of one who jumps.
    fn clear(&self) -> f32 {
        WAIT_M.max(((self.crown + 0.3) * 4.0).ceil() / 4.0)
    }

    fn new(grate: &Grate, middle: Vec3, half: f32) -> Self {
        Self {
            out: (middle.z - grate.site.at.y) * grate.site.out,
            aside: (middle.x - grate.site.at.x).abs(),
            soles: middle.y - half - grate.foot,
            crown: middle.y + half - grate.foot,
        }
    }

    fn within(&self, room: f32) -> bool {
        self.aside < HALF_WIDE_M && self.out.abs() < room
    }

    /// Right under the bars, or in them.
    fn under(&self) -> bool {
        self.within(HALF_THICK_M + HALF_BROAD_M - LEAN_M)
    }

    fn outside(&self, room: f32) -> bool {
        self.aside < HALF_WIDE_M + ASIDE_M
            && self.soles < ALOFT_M
            && (HALF_THICK_M..room).contains(&self.out)
    }
}

/// What is about a grate in this frame.
#[derive(Clone, Copy, Debug, Default)]
struct Around {
    /// How high the points have to be, for somebody who is under them or soon may be.
    clear: Option<f32>,
    player: Option<Stand>,
    /// Somebody else is shut out.
    stranger: bool,
    wagon: bool,
}

/// Somebody has asked to come in: for how long more the watch waits for them, and how long they have.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Call {
    pub(super) left: f32,
    pub(super) past: f32,
}

impl Call {
    pub(super) fn new(left: f32) -> Self {
        Self { left, past: 0.0 }
    }
}

#[derive(Debug)]
struct Windlass {
    open: Motion,
    called: Option<Call>,
    /// For how long somebody has kept it from coming down.
    waited: f32,
    /// It has given up and gone up again. How long nobody has been there since.
    back: Option<f32>,
    /// The watch has spoken to whoever is outside.
    hailed: bool,
}

impl Default for Windlass {
    fn default() -> Self {
        Self {
            open: Motion::at(1.0),
            called: None,
            waited: 0.0,
            back: None,
            hailed: false,
        }
    }
}

impl Windlass {
    fn points(&self, site: &Site) -> f32 {
        POINTS_M + self.open.value * site.lift_m
    }

    fn at(site: &Site, points: f32) -> f32 {
        ((points - POINTS_M) / site.lift_m).clamp(0.0, 1.0)
    }

    /// Where the clock wants it, without a sound. Whoever stands right under it keeps it up.
    fn snap(&mut self, site: &Site, position: GatePosition, around: &Around) {
        *self = Self {
            hailed: self.hailed,
            ..default()
        };
        if position == GatePosition::Closed {
            let clear = around.clear.map_or(0.0, |clear| Self::at(site, clear));
            self.open.snap(clear);
        }
    }

    /// Whether the watch has it up although it is night.
    fn attended(&self, around: &Around) -> bool {
        self.called.is_some() || around.stranger || around.wagon
    }

    fn wait(&mut self, seconds: f32, around: &Around) {
        if let Some(call) = &mut self.called {
            call.past += seconds;
            call.left -= seconds;
            match around.player {
                Some(player) if player.outside(CALL_M) => call.left = CALLED_SECONDS,
                // They are in.
                Some(player) if player.out < -PLAYER_ROOM_M && player.out > -SEEN_M => {
                    call.left = call.left.min(BEHIND_SECONDS);
                }
                _ => {}
            }
            if call.left <= 0.0 || call.past >= LONGEST_CALL_SECONDS {
                self.called = None;
            }
        }
        match (&mut self.back, around.clear.is_some()) {
            (Some(gone), true) => *gone = 0.0,
            (Some(gone), false) => {
                *gone += seconds;
                if *gone >= FREE_SECONDS {
                    self.back = None;
                }
            }
            (None, clear) => {
                // From when somebody first was in its way until it is down, for they may walk in and out under it.
                if clear || self.waited > 0.0 {
                    self.waited += seconds;
                }
                if self.waited >= PATIENCE_SECONDS {
                    self.back = Some(0.0);
                }
            }
        }
        if self.open.is_at(0.0) || self.back.is_some() || self.called.is_some() {
            self.waited = 0.0;
        }
    }

    /// Move it on, and tell which way it sets off if it does.
    fn step(
        &mut self,
        site: &Site,
        position: GatePosition,
        around: &Around,
        seconds: f32,
    ) -> Option<Way> {
        let open = position == GatePosition::Open;
        if open {
            (self.called, self.waited, self.back) = (None, 0.0, None);
        } else {
            self.wait(seconds, around);
        }
        let target = if open || self.attended(around) || self.back.is_some() {
            1.0
        } else {
            around.clear.map_or(0.0, |clear| Self::at(site, clear))
        };
        let far = target - self.open.value;
        let way = ((self.open.target - target).abs() > 1.0e-3).then(|| {
            let (way, pace) = if far > 0.0 {
                (Way::Up, RAISE_SECONDS)
            } else {
                (Way::Down, LOWER_SECONDS)
            };
            self.open.start(target, pace);
            way
        });
        let _ = self.open.advance(seconds);
        way.filter(|_| far.abs() > HEARD)
    }

    /// How high the points have to be for the player, if they are so near that the grate has to wait.
    /// Who stands beside it when it has come down is in nobody's way.
    fn room_for(&self, site: &Site, player: &Stand) -> Option<f32> {
        let points = self.points(site);
        let near = points >= HEAD_M && player.within(PLAYER_ROOM_M);
        // Nor is who flies over it.
        ((near || player.under()) && player.soles < points.max(ALOFT_M)).then(|| player.clear())
    }

    /// Whether the bars are in somebody, as they never are but for a loaded city or one who flies.
    fn in_a_body(&self, site: &Site, player: &Stand) -> bool {
        let points = self.points(site);
        player.under() && player.soles < points + site.high_m && player.crown > points
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Up,
    Down,
}

#[derive(Resource, Debug)]
pub(crate) struct GrateRuntime {
    schedule: GateSchedule,
    position: GatePosition,
    own: [Windlass; 2],
}

impl Default for GrateRuntime {
    fn default() -> Self {
        Self {
            schedule: GateSchedule::default(),
            position: GatePosition::Open,
            own: default(),
        }
    }
}

impl GrateRuntime {
    fn of(&mut self, site: &Site) -> &mut Windlass {
        let which = SITES.iter().position(|own| own.key == site.key);
        &mut self.own[which.expect("a gate with a grate")]
    }
}

pub(in crate::city) fn install(app: &mut App) {
    app.init_resource::<GrateRuntime>()
        .init_resource::<PosternRuntime>()
        .init_resource::<StairRuntime>()
        .init_resource::<GateWatch>()
        .add_message::<WorldLoaded>()
        .add_systems(
            Update,
            (
                forget_replaced_world,
                move_grates,
                tell_of_the_leaves,
                postern::move_the_leaf,
                stairs::move_the_leaves,
            )
                .chain()
                .before(super::animate_gate_mechanisms)
                .in_set(SoundscapeSet::EmitCues),
        );
}

/// A loaded city is another timeline. Its clock is not one that has gone on, so all five gates stand at once
/// as they shall at that hour.
fn forget_replaced_world(
    time: Res<Time<Real>>,
    mut loads: MessageReader<WorldLoaded>,
    mut settling: Local<f32>,
    mut leaves: ResMut<GateRuntime>,
    mut grates: ResMut<GrateRuntime>,
    mut door: ResMut<PosternRuntime>,
    mut stairs: ResMut<StairRuntime>,
    mut watch: ResMut<GateWatch>,
) {
    if loads.read().count() > 0 {
        *settling = SETTLE_SECONDS;
    } else {
        *settling = (*settling - time.delta_secs()).max(0.0);
    }
    if *settling > 0.0 {
        leaves.schedule = default();
        grates.schedule = default();
        door.forget();
        stairs.forget();
        *watch = default();
    }
}

/// Whether O is pressed, and not in a menu or into the chat box. That the actors have no engine to talk to is no
/// matter here: nobody is to be left outside for that.
pub(super) fn calls(
    keyboard: Option<&ButtonInput<KeyCode>>,
    cursor: &Query<&CursorOptions, With<PrimaryWindow>>,
    chat: Option<&ChatInputState>,
) -> bool {
    keyboard.is_some_and(|keyboard| keyboard.just_pressed(KeyCode::KeyO))
        && chat.is_none_or(|chat| !chat.open)
        && cursor
            .single()
            .is_ok_and(|cursor| cursor.grab_mode != CursorGrabMode::None)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn move_grates(
    time: Res<Time<Real>>,
    clock: Option<Res<WorldClockState>>,
    mirror: Option<Res<WorldMirror>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    chat: Option<Res<ChatInputState>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    players: Query<&GlobalTransform, With<PlayerController>>,
    others: Query<&GlobalTransform, Or<(With<ActorView>, With<StreetDog>)>>,
    mut runtime: ResMut<GrateRuntime>,
    mut watch: ResMut<GateWatch>,
    mut cues: MessageWriter<SoundscapeCue>,
    mut grates: Query<(&Grate, &mut Transform, &mut DynamicBarrier)>,
) {
    let clock = clock.as_deref().filter(|clock| clock.present);
    let sample = clock.map(|clock| ClockSample {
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
    let evening = clock.is_some_and(|clock| clock.office == Office::Snuffing);
    let player = players.single().ok().map(GlobalTransform::translation);
    let called = calls(keyboard.as_deref(), &cursor, chat.as_deref());
    if !watch.hint.is_empty() {
        watch.hint = "";
    }
    for (grate, mut transform, mut barrier) in &mut grates {
        let site = grate.site;
        let windlass = runtime.of(site);
        let player = player.map(|at| Stand::new(grate, at, HALF_BODY_M));
        let silent = action.is_some_and(|action| action.is_silent());
        let clear = match player {
            // It was nowhere before. Only who is right under it is in its way.
            Some(player) if silent => (player.under() && player.soles < ALOFT_M).then(|| player.clear()),
            Some(player) => windlass.room_for(site, &player),
            None => None,
        };
        let mut around = Around {
            player,
            clear,
            ..default()
        };
        if night {
            let shut = !silent && windlass.points(site) < SHUT_M;
            for at in &others {
                let at = at.translation();
                if (at.z - site.at.y).abs() > CALL_M {
                    continue;
                }
                let stand = Stand::new(grate, at, 0.0);
                if !(-1.0..3.0).contains(&stand.soles) {
                    continue;
                }
                if !shut && stand.within(OTHERS_ROOM_M) {
                    around.clear = Some(around.clear.unwrap_or(WAIT_M).max(WAIT_M));
                }
                around.stranger |= stand.outside(CALL_M) && !stand.within(OTHERS_ROOM_M);
            }
            // Only until the Watch: who has not come by then stays for the night.
            let mirror = mirror.as_deref().filter(|_| evening);
            around.wagon = mirror.is_some_and(|mirror| {
                let mut wagons = mirror
                    .road_carts()
                    .filter(|cart| site.party == Some(cart.party_id.as_str()))
                    .filter_map(|cart| mirror.actor(&cart.leader_id));
                wagons.any(|leader| {
                    Vec3::from(leader.position_m).xz().distance(site.at) < WAGON_M
                })
            });
            if let Some(player) = player {
                attend(windlass, &player, called, &mut watch);
            }
        }
        if silent {
            windlass.snap(site, position, &around);
        }
        if let Some(way) = windlass.step(site, position, &around, time.delta_secs()) {
            info!(
                "[gates] the grate of the {} goes {}",
                site.title,
                if way == Way::Up { "up" } else { "down" }
            );
            cues.write(SoundscapeCue::GrateWindlass {
                position: Vec3::new(site.at.x, grate.foot + 9.0, site.at.y),
            });
        }
        let open = works::held(site.lever).unwrap_or(windlass.open.value);
        let middle = grate.middle(open);
        // It moves for some seconds a day.
        if transform.translation != middle {
            transform.translation = middle;
        }
        let free = player.is_some_and(|player| windlass.in_a_body(site, &player));
        if barrier.active == free {
            barrier.active = !free;
        }
    }
}

/// What the watch says to the player, and does.
fn attend(windlass: &mut Windlass, player: &Stand, called: bool, watch: &mut GateWatch) {
    let down = windlass.open.value < 0.3;
    if player.outside(SEEN_M) {
        if !windlass.hailed && down {
            windlass.hailed = true;
            watch.said.push(HAIL);
        }
    } else if player.out.abs() > 2.0 * SEEN_M || player.out < -PLAYER_ROOM_M {
        windlass.hailed = false;
    }
    if player.outside(CALL_M) {
        if windlass.called.is_some() {
            if down {
                watch.hint = LIFTING_HINT;
            }
        } else {
            watch.hint = CALL_HINT;
            if called {
                windlass.called = Some(Call::new(CALLED_SECONDS));
                watch.said.push(LETS_IN);
            }
        }
    } else if player.aside < HALF_WIDE_M
        && player.soles < ALOFT_M
        && (-3.0..0.0).contains(&player.out)
        && down
        && windlass.called.is_none()
    {
        watch.hint = INSIDE_HINT;
        if called {
            watch.said.push(LETS_NOBODY_OUT);
        }
    }
}

/// The two others have leaves that no watch opens for one alone. Who stands before them reads where to go.
fn tell_of_the_leaves(
    players: Query<&GlobalTransform, With<PlayerController>>,
    runtime: Res<GateRuntime>,
    mut watch: ResMut<GateWatch>,
) {
    if runtime.position != GatePosition::Closed || !runtime.initialized {
        return;
    }
    let Ok(player) = players.single() else {
        return;
    };
    let at = player.translation();
    for (gate, x, low, high) in [
        (GateKind::Stone, 346.5, super::STONE_MIN_Z, super::STONE_MAX_Z),
        (GateKind::River, -353.5, super::RIVER_MIN_Z, super::RIVER_MAX_Z),
    ] {
        let out = match gate {
            GateKind::Stone => at.x - x,
            GateKind::River => x - at.x,
        };
        // While they wait for somebody the way is open.
        if !(low..high).contains(&at.z) || out.abs() > 6.0 || !runtime.are_shut(gate) {
            continue;
        }
        watch.hint = if out > 0.0 {
            LEAVES_OUTSIDE_HINT
        } else {
            LEAVES_HINT
        };
    }
}
