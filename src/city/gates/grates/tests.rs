use super::*;
use crate::{
    city::{coswald::tests::cities, gates::GateLeaf, route_boards},
    controller::{ControllerPlugin, PhysicalPosition, TeleportPlayer},
    ground::City,
    map::MapState,
    materials::WindowGlassMaterial,
    smart_actors::{
        ConfigMenuState,
        custody::PlayerCustodyState,
        model::{
            ActorControl, ActorId, ActorSnapshot, Position, RoadCartSnapshot, WorldSnapshot,
        },
    },
};
use bevy::{
    asset::AssetPlugin, input::mouse::AccumulatedMouseMotion, time::TimeUpdateStrategy,
};
use std::time::Duration;

pub(in crate::city::gates) const TICK: f32 = 0.1;
/// The middle of a player who stands on the ground.
pub(in crate::city::gates) const STANDING_M: f32 = 0.905;

pub(in crate::city::gates) fn clock(day: i64, office: Office) -> WorldClockState {
    WorldClockState {
        present: true,
        day,
        fraction: office.start_fraction(),
        office,
        ..default()
    }
}

/// The gates alone, with bodies that the tests put where they want.
pub(in crate::city::gates) struct Gates {
    pub(in crate::city::gates) app: App,
    pub(in crate::city::gates) player: Entity,
    heard: Vec<Vec3>,
    /// The keys and the door of the Reed Postern, as they were heard.
    pub(in crate::city::gates) door: Vec<&'static str>,
}

impl Gates {
    /// As they are when the game starts in this office.
    pub(in crate::city::gates) fn at(office: Office) -> Self {
        Self::among(office, |mut commands: Commands| {
            spawn(&mut commands, None);
            postern::spawn(&mut commands, 0.0);
        })
    }

    /// Those that this puts there.
    pub(in crate::city::gates) fn among(office: Office, build: fn(Commands)) -> Self {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<GateRuntime>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ChatInputState>()
            .add_message::<SoundscapeCue>()
            .insert_resource(clock(1, office))
            .add_systems(Startup, build)
            .add_systems(Update, super::super::animate_gate_mechanisms);
        install(&mut app);
        app.world_mut().spawn((
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Locked,
                ..default()
            },
        ));
        let away = GlobalTransform::from_xyz(0.0, STANDING_M, 0.0);
        let player = app.world_mut().spawn((PlayerController::default(), away));
        let player = player.id();
        let mut gates = Self {
            app,
            player,
            heard: Vec::new(),
            door: Vec::new(),
        };
        gates.after(TICK);
        gates
    }

    /// So far out from a grate, and so far to the side.
    fn place(site: usize, out: f32, aside: f32, y: f32) -> GlobalTransform {
        let site = &SITES[site];
        GlobalTransform::from_xyz(site.at.x + aside, y, site.at.y + site.out * out)
    }

    fn stand(&mut self, who: Entity, site: usize, out: f32) {
        let y = if who == self.player { STANDING_M } else { 0.0 };
        let there = Self::place(site, out, 0.5, y);
        *self.app.world_mut().get_mut::<GlobalTransform>(who).unwrap() = there;
    }

    fn go(&mut self, site: usize, out: f32) {
        self.stand(self.player, site, out);
    }

    fn somebody(&mut self, site: usize, out: f32) -> Entity {
        let there = Self::place(site, out, 2.0, 0.0);
        self.app.world_mut().spawn((ActorView, there)).id()
    }

    pub(in crate::city::gates) fn strike(&mut self, day: i64, office: Office) {
        self.app.insert_resource(clock(day, office));
    }

    pub(in crate::city::gates) fn after(&mut self, seconds: f32) {
        for _ in 0..(seconds / TICK).round().max(1.0) as usize {
            let mut time = self.app.world_mut().resource_mut::<Time<Real>>();
            time.advance_by(Duration::from_secs_f32(TICK));
            self.app.update();
            let mut cues = self.app.world_mut().resource_mut::<Messages<SoundscapeCue>>();
            for cue in cues.drain() {
                match cue {
                    SoundscapeCue::GrateWindlass { position } => self.heard.push(position),
                    SoundscapeCue::CustodyKeys { .. } => self.door.push("key"),
                    SoundscapeCue::GaolDoor { .. } => self.door.push("door"),
                    _ => {}
                }
            }
            let mut keys = self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
        }
    }

    pub(in crate::city::gates) fn call(&mut self) {
        let mut keys = self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyO);
        self.after(TICK);
    }

    /// How high the points hang over the ground, and whether the bars stop anybody.
    fn points(&mut self, site: usize) -> f32 {
        let world = self.app.world_mut();
        let mut grates = world.query::<(&Grate, &Transform, &DynamicBarrier)>();
        let (grate, pose, barrier) = grates
            .iter(world)
            .find(|(grate, _, _)| grate.site.key == SITES[site].key)
            .unwrap();
        assert!((barrier.half_size.y * 2.0 - grate.site.high_m).abs() < 1e-5);
        assert!(barrier.active);
        pose.translation.y - barrier.half_size.y
    }

    fn is_up(&mut self, site: usize) -> bool {
        let top = POINTS_M + SITES[site].lift_m;
        (self.points(site) - top).abs() < 1e-3
    }

    fn is_down(&mut self, site: usize) -> bool {
        (self.points(site) - POINTS_M).abs() < 1e-3
    }

    fn waits_over_somebody(&mut self, site: usize) -> bool {
        (self.points(site) - WAIT_M).abs() < 0.26
    }

    pub(in crate::city::gates) fn hint(&self) -> &'static str {
        self.app.world().resource::<GateWatch>().hint
    }

    pub(in crate::city::gates) fn said(&mut self) -> Vec<&'static str> {
        let mut watch = self.app.world_mut().resource_mut::<GateWatch>();
        std::mem::take(&mut watch.said)
    }
}

const BOTH: [usize; 2] = [0, 1];

#[test]
fn the_grates_come_down_at_the_curfew_and_go_up_at_sunrise() {
    let mut gates = Gates::at(Office::Lamplight);
    assert!(BOTH.into_iter().all(|site| gates.is_up(site)));
    assert_eq!(gates.heard, []);
    gates.strike(1, Office::Snuffing);
    gates.after(LOWER_SECONDS - 0.5);
    assert!(BOTH.into_iter().all(|site| !gates.is_down(site) && !gates.is_up(site)));
    gates.after(1.0);
    assert!(BOTH.into_iter().all(|site| gates.is_down(site)));
    // Each is heard from its own gate, and once.
    assert_eq!(gates.heard.len(), 2);
    for (site, at) in SITES.iter().zip(&gates.heard) {
        assert_eq!(at.xz(), site.at);
    }
    // And they stay so through the Watch and the Kindling.
    for (day, office) in [(2, Office::Watch), (2, Office::Kindling)] {
        gates.strike(day, office);
        gates.after(30.0);
        assert!(BOTH.into_iter().all(|site| gates.is_down(site)));
    }
    assert_eq!(gates.heard.len(), 2);
    gates.strike(2, Office::Dayspring);
    gates.after(RAISE_SECONDS + 0.2);
    assert!(BOTH.into_iter().all(|site| gates.is_up(site)));
    assert_eq!(gates.heard.len(), 4);
}

/// The clock may turn them midway, and may leap over a whole night. Without a clock nobody is shut in.
#[test]
fn the_grates_follow_a_clock_that_leaps_and_need_none() {
    let mut gates = Gates::at(Office::Lamplight);
    gates.strike(1, Office::Snuffing);
    gates.after(2.0);
    let midway = gates.points(0);
    gates.strike(2, Office::Dayspring);
    gates.after(0.3);
    assert!(gates.points(0) > midway);
    gates.after(RAISE_SECONDS);
    assert!(gates.is_up(0) && gates.is_up(1));
    // Over nights and days, to the middle of a later day.
    let heard = gates.heard.len();
    gates.strike(9, Office::HighWick);
    gates.after(1.0);
    assert!(gates.is_up(0) && gates.heard.len() == heard);

    let mut gates = Gates::at(Office::Watch);
    assert!(gates.is_down(0) && gates.is_down(1) && gates.heard.is_empty());
    // From there the afternoon is later the same day, so they go up as they do at sunrise.
    gates.strike(1, Office::Waning);
    gates.after(RAISE_SECONDS + 0.2);
    assert!(gates.is_up(0) && gates.is_up(1) && gates.heard.len() == 2);
    // From the evening it is a clock that was set back: at once, and without a sound.
    let mut gates = Gates::at(Office::Snuffing);
    gates.strike(1, Office::Waning);
    gates.after(TICK);
    assert!(gates.is_up(0) && gates.is_up(1) && gates.heard.is_empty());

    let mut app = App::new();
    app.init_resource::<Time<Real>>()
        .init_resource::<GateRuntime>()
        .add_message::<SoundscapeCue>()
        .add_systems(Startup, |mut commands: Commands| {
                spawn(&mut commands, None);
                postern::spawn(&mut commands, 0.0);
            });
    install(&mut app);
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let mut grates = world.query::<(&Grate, &Transform)>();
    let mut own = grates.iter(world);
    assert!(own.all(|(grate, pose)| pose.translation == grate.middle(1.0)));
}

/// A loaded city has its gates as they shall be at its hour from the first moment, also when its clock comes a little
/// after it, and whoever was saved under a grate is not in it.
#[test]
fn a_loaded_city_has_its_gates_as_its_hour_has_them() {
    for (before, after) in [
        ((1, Office::HighWick), (3, Office::Watch)),
        ((3, Office::Watch), (1, Office::HighWick)),
        ((1, Office::Lamplight), (1, Office::Snuffing)),
    ] {
        for late in [false, true] {
            let mut gates = Gates::at(before.1);
            gates.strike(before.0, before.1);
            gates.after(20.0);
            gates.app.world_mut().write_message(WorldLoaded);
            if late {
                gates.after(0.2);
            }
            gates.strike(after.0, after.1);
            gates.heard.clear();
            gates.after(TICK);
            let shut = after.1.gates_are_shut();
            for site in BOTH {
                let there = if shut { gates.is_down(site) } else { gates.is_up(site) };
                assert!(there, "{before:?} {after:?} {late}");
            }
            let world = gates.app.world_mut();
            let leaves = world.resource::<GateRuntime>();
            assert_eq!(leaves.stone_leaves.value, if shut { 0.0 } else { 1.0 });
            gates.after(2.0);
            assert!(gates.heard.is_empty());
        }
    }
    let mut gates = Gates::at(Office::Snuffing);
    gates.go(1, 0.0);
    gates.app.world_mut().write_message(WorldLoaded);
    gates.after(TICK);
    assert!(gates.waits_over_somebody(1) && gates.is_down(0));
    // One who was saved beside it, on either side, is there still.
    for out in [-0.53, 0.53] {
        gates.go(1, out);
        gates.app.world_mut().write_message(WorldLoaded);
        gates.after(TICK);
        assert!(gates.is_down(1), "{out}");
    }
}

/// The player, a person or a dog: the grate comes no lower than over their heads, and does not stay there for ever.
#[test]
fn a_grate_waits_over_whoever_is_under_it_and_then_goes_up_again() {
    for who in ["player", "person", "dog"] {
        for site in BOTH {
            let mut gates = Gates::at(Office::Lamplight);
            let body = match who {
                "player" => gates.player,
                "person" => gates.somebody(site, 0.0),
                _ => {
                    let there = Gates::place(site, 0.0, -3.0, 0.0);
                    gates.app.world_mut().spawn((StreetDog::default(), there)).id()
                }
            };
            gates.stand(body, site, 0.1);
            gates.strike(1, Office::Snuffing);
            let mut lowest = f32::MAX;
            for _ in 0..100 {
                gates.after(TICK);
                lowest = lowest.min(gates.points(site));
            }
            assert!(gates.waits_over_somebody(site), "{who}: {}", gates.points(site));
            assert!(lowest > 2.0 * STANDING_M + 0.3, "{who}: {lowest}");
            assert!(gates.is_down(1 - site), "the other does not wait");
            gates.after(PATIENCE_SECONDS + RAISE_SECONDS - 10.0);
            assert!(gates.is_up(site), "{who}");
            // It stays there for as long as they do.
            gates.after(60.0);
            assert!(gates.is_up(site), "{who}");
            gates.stand(body, site, -6.0);
            gates.after(FREE_SECONDS - 0.5);
            assert!(gates.is_up(site), "{who}");
            gates.after(LOWER_SECONDS + 1.0);
            assert!(gates.is_down(site), "{who}");
        }
    }
}

/// Somebody runs in under it as it comes down, at every moment of its way.
#[test]
fn a_grate_never_comes_down_on_the_player() {
    for site in BOTH {
        for tenths in 0..(LOWER_SECONDS / TICK) as usize {
            let mut gates = Gates::at(Office::Lamplight);
            gates.strike(1, Office::Snuffing);
            gates.after(tenths as f32 * TICK);
            // They run at 7 m/s from the street.
            for step in 0..60 {
                let out = (step as f32 * 0.7 - 6.0).min(0.0);
                let points = gates.points(site);
                if points < 2.0 * STANDING_M && out > -0.53 {
                    // The bars stop them, as they do the real one (below).
                    gates.go(site, -0.53);
                } else {
                    gates.go(site, out);
                    if out > -0.4 {
                        assert!(points > 2.0 * STANDING_M, "{tenths} {step}: {points}");
                    }
                }
                gates.after(TICK);
            }
        }
    }
}

/// Whatever they do under it, it is never long between up and down.
#[test]
fn a_grate_never_stays_halfway() {
    let mut chance = 7_u32;
    let mut dice = || {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 16) as f32 / 65_536.0
    };
    for site in BOTH {
        let mut gates = Gates::at(Office::Snuffing);
        let person = gates.somebody(site, -9.0);
        gates.go(site, 5.0);
        let mut between = 0.0;
        let mut longest = 0.0_f32;
        // How many times it has come all the way up and all the way down.
        let [mut ups, mut downs] = [0, 0];
        let mut last = None;
        for step in 0..9_000 {
            // They hop in and out under it, and now and then one of them calls. Then they go away for half a minute.
            let [player, other] = [dice(), dice()].map(|at| at * 5.0 - 2.5);
            let stopped = gates.points(site) < 2.0 * STANDING_M;
            gates.go(site, if stopped { player.signum() * 2.4 } else { player });
            gates.stand(person, site, if stopped { -2.4 } else { other });
            let away = step % 150 >= 50;
            if away {
                gates.go(site, -30.0);
                gates.stand(person, site, -9.0);
            }
            if dice() < 0.02 && !away {
                gates.go(site, 4.0);
                gates.call();
            }
            gates.after(0.3);
            if gates.is_up(site) || gates.is_down(site) {
                let up = gates.is_up(site);
                if last.replace(up) != Some(up) {
                    [ups, downs] = [ups + usize::from(up), downs + usize::from(!up)];
                }
                between = 0.0;
            } else {
                between += 0.3;
            }
            longest = longest.max(between);
        }
        println!("{}: {longest:.1} s between, {ups} up, {downs} down", SITES[site].title);
        assert!(ups >= 20 && downs >= 20);
        assert!(longest < PATIENCE_SECONDS + RAISE_SECONDS + LOWER_SECONDS + 1.0);
    }
}

/// Late home: they read how to call, call, come in, and it comes down behind them.
#[test]
fn the_watch_lets_the_late_in() {
    for site in BOTH {
        let mut gates = Gates::at(Office::Watch);
        assert_eq!(gates.hint(), "");
        gates.go(site, 20.0);
        gates.after(TICK);
        assert_eq!(gates.said(), [HAIL]);
        gates.go(site, 6.0);
        gates.after(1.0);
        assert_eq!((gates.hint(), gates.said()), (CALL_HINT, vec![]));
        assert!(gates.is_down(site));
        gates.call();
        assert_eq!(gates.said(), [LETS_IN]);
        gates.after(TICK);
        assert_eq!(gates.hint(), LIFTING_HINT);
        gates.after(RAISE_SECONDS);
        assert!(gates.is_up(site) && gates.is_down(1 - site));
        // They stand and look for a while.
        gates.after(CALLED_SECONDS + 5.0);
        assert!(gates.is_up(site));
        gates.go(site, 0.0);
        gates.after(TICK);
        gates.go(site, -3.0);
        gates.after(BEHIND_SECONDS + LOWER_SECONDS + 0.5);
        assert!(gates.is_down(site));
        assert_eq!(gates.said(), Vec::<&str>::new());
        // It costs nothing to do it again.
        gates.go(site, 4.0);
        gates.after(TICK);
        assert_eq!(gates.said(), [HAIL]);
        gates.call();
        gates.after(RAISE_SECONDS);
        assert!(gates.is_up(site));
    }
}

/// Somebody who has called and then goes away, or never comes in, does not leave the city open. They may always call
/// again.
#[test]
fn a_call_ends_and_can_be_made_again() {
    let mut gates = Gates::at(Office::Watch);
    gates.go(1, 5.0);
    gates.call();
    gates.after(LONGEST_CALL_SECONDS + LOWER_SECONDS + 1.0);
    assert!(gates.is_down(1));
    assert_eq!(gates.hint(), CALL_HINT);
    gates.call();
    gates.after(RAISE_SECONDS);
    assert!(gates.is_up(1));
    gates.go(1, 60.0);
    gates.after(CALLED_SECONDS + LOWER_SECONDS + 1.0);
    assert!(gates.is_down(1));
    // They have forgotten them by then, and speak to whoever comes.
    gates.said();
    gates.go(1, 15.0);
    gates.after(TICK);
    assert_eq!(gates.said(), [HAIL]);
}

/// From within it is shut. A key that is meant for something else calls nobody.
#[test]
fn nobody_goes_out_at_night_and_no_other_key_calls() {
    let mut gates = Gates::at(Office::Watch);
    gates.go(0, -2.0);
    gates.after(TICK);
    assert_eq!(gates.hint(), INSIDE_HINT);
    gates.call();
    gates.after(3.0);
    assert_eq!(gates.said(), [LETS_NOBODY_OUT]);
    assert!(gates.is_down(0));

    gates.go(0, 4.0);
    gates.after(TICK);
    gates.said();
    gates.app.world_mut().resource_mut::<ChatInputState>().open = true;
    gates.call();
    gates.app.world_mut().resource_mut::<ChatInputState>().open = false;
    let set = |gates: &mut Gates, mode| {
        let world = gates.app.world_mut();
        let mut cursors = world.query::<&mut CursorOptions>();
        cursors.single_mut(world).unwrap().grab_mode = mode;
    };
    set(&mut gates, CursorGrabMode::None);
    gates.call();
    gates.after(1.0);
    assert!(gates.is_down(0) && gates.said().is_empty());
    set(&mut gates, CursorGrabMode::Locked);
    gates.call();
    assert_eq!(gates.said(), [LETS_IN]);

    // By day nobody says a word.
    let mut gates = Gates::at(Office::HighWick);
    for out in [15.0, 4.0, 0.0, -2.0] {
        gates.go(0, out);
        gates.call();
        assert_eq!((gates.hint(), gates.said()), ("", vec![]));
        assert!(gates.is_up(0));
    }
}

/// None of the people in the city can be shut out (below). If one ever is, the watch sees them.
#[test]
fn anybody_else_who_is_outside_is_let_in_too() {
    for site in BOTH {
        let mut gates = Gates::at(Office::Watch);
        let late = gates.somebody(site, 5.0);
        // Others stand inside meanwhile, and are not in the way.
        for out in [-0.6, -1.5, -3.0] {
            gates.somebody(site, out);
        }
        gates.after(RAISE_SECONDS + 0.5);
        assert!(gates.is_up(site) && gates.is_down(1 - site));
        gates.stand(late, site, 0.0);
        gates.after(2.0);
        assert!(gates.points(site) >= WAIT_M - 0.01);
        gates.stand(late, site, -2.0);
        gates.after(LOWER_SECONDS + 1.0);
        assert!(gates.is_down(site));
    }
}

/// A city that has a wagon of this party, with its leader there.
pub(in crate::city::gates) fn a_wagon(party: &str, at: Vec3) -> WorldMirror {
    let mut mirror = WorldMirror::default();
    let actor = |name: &str, control| ActorSnapshot {
        id: ActorId(name.into()),
        name_for_player: name.into(),
        control,
        position_m: Position::new(at.x, at.y, at.z).unwrap(),
        facing_yaw: 0.0,
        appearance: default(),
        resident: None,
        holds: vec![],
        active_gesture: None,
        statuses: vec![],
        pockets: vec![],
    };
    let snapshot = WorldSnapshot {
        world_revision: 1,
        player_id: ActorId("player".into()),
        actors: vec![
            actor("rbred", ActorControl::Llm),
            actor("player", ActorControl::Player),
        ],
        items: vec![],
        offers: vec![],
        road_carts: vec![RoadCartSnapshot {
            party_id: party.into(),
            leader_id: ActorId("rbred".into()),
            load: vec![],
            walk: vec![],
        }],
        marks: vec![],
        doors: vec![],
    };
    mirror.replace_snapshot(snapshot).unwrap();
    mirror
}

/// The wagon that goes home to Brede late: the grate is up as long as it is on its way through, until midnight comes.
#[test]
fn the_grate_waits_for_a_late_wagon() {
    let within = Vec3::new(-24.0, 0.905, 320.0);
    let far = Vec3::new(-24.0, 0.905, 250.0);
    for (party, at, office, up) in [
        ("brede_wool_gate", within, Office::Snuffing, true),
        ("brede_wool_gate", far, Office::Snuffing, false),
        ("brede_wool_gate", within, Office::Watch, false),
        ("lantern_road", within, Office::Snuffing, false),
    ] {
        let mut gates = Gates::at(office);
        gates.app.insert_resource(a_wagon(party, at));
        gates.after(RAISE_SECONDS + 0.5);
        assert_eq!(gates.is_up(0), up, "{party} {at} {office:?}");
        assert_eq!(gates.is_down(0), !up, "{party} {at} {office:?}");
        assert!(gates.is_down(1));
    }
}

/// Before the leaves that nobody opens for one alone they read where to go.
#[test]
fn a_gate_with_leaves_tells_the_late_where_to_go() {
    let mut gates = Gates::at(Office::Watch);
    let river = (super::super::RIVER_MIN_Z + super::super::RIVER_MAX_Z) * 0.5;
    let stone = (super::super::STONE_MIN_Z + super::super::STONE_MAX_Z) * 0.5;
    for (x, z, hint) in [
        (349.0, stone, LEAVES_OUTSIDE_HINT),
        (344.0, stone, LEAVES_HINT),
        (-356.0, river, LEAVES_OUTSIDE_HINT),
        (-351.0, river, LEAVES_HINT),
        (330.0, stone, ""),
    ] {
        let there = GlobalTransform::from_xyz(x, STANDING_M, z);
        let player = gates.player;
        *gates.app.world_mut().get_mut::<GlobalTransform>(player).unwrap() = there;
        gates.after(TICK);
        assert_eq!(gates.hint(), hint, "{x}");
    }
    gates.strike(2, Office::Dayspring);
    gates.after(TICK);
    assert_eq!(gates.hint(), "");
    // That is where the leaves are.
    let mut app = App::new();
    app.add_systems(Startup, |mut commands: Commands| {
        let (mesh, finish) = (Handle::default(), Handle::default());
        super::super::spawn_gate_mechanisms(&mut commands, &mesh, &mesh, &finish, &finish, &finish);
    });
    app.update();
    let world = app.world_mut();
    let mut hinges = world.query::<(&GateLeaf, &Transform)>();
    for (leaf, hinge) in hinges.iter(world) {
        let x = match leaf.gate {
            GateKind::Stone => 346.5,
            GateKind::River => -353.5,
        };
        assert!((hinge.translation.x - x).abs() < 1.0, "{hinge:?}");
    }
}

/// Nobody but the player walks where a grate comes down, in either city, or has a place out there.
#[test]
fn nobody_has_a_way_beyond_a_grate() {
    for (city, view, nav) in &cities() {
        for site in &SITES {
            let grid = nav.grid();
            let mut nearest = f32::MIN;
            for step in 0..4_000 {
                let [i, j] = [step % 100, step / 100].map(|k| k as f32);
                let x = site.at.x - 12.5 + i * 0.25;
                let out = -3.0 + j * 0.25;
                let z = site.at.y + site.out * out;
                let [x, z] = [x, z].map(f64::from);
                if nav.is_walkable(x, z) {
                    let (row, col) = grid.cell(x, z).unwrap();
                    let (_, z) = grid.centre(row, col);
                    nearest = nearest.max((z as f32 - site.at.y) * site.out);
                }
            }
            println!("{city:?}: {nearest:.2} m from the grate of the {}", site.title);
            assert!(nearest < -OTHERS_ROOM_M, "{city:?} {}", site.title);
            for node in 0..nav.node_count() {
                let at = Vec2::from(nav.node_xz(node).map(|k| k as f32));
                let out = (at.y - site.at.y) * site.out;
                let there = (at.x - site.at.x).abs() < 60.0 && out > -OTHERS_ROOM_M;
                assert!(!there, "{city:?}: a way to {at}");
            }
            // The ground under it is level, so that nobody gets in under the points, and no higher than they are.
            let Some(view) = view else { continue };
            let lift = view.town_lift(&format!("gate_{}_1", site.key));
            for step in -27..=27 {
                let at = site.at + Vec2::X * step as f32 * 0.25;
                let ground = view.ground(at) - lift;
                assert!(ground.abs() < 0.04, "{}: {ground} at {at}", site.title);
            }
        }
    }
}

/// The real body, city, keys and ground.
pub(in crate::city::gates) fn walk(city: City) -> App {
    let mut app = App::new();
    // The gates read where the player is in the picture, as the rest of the game does.
    app.add_plugins((MinimalPlugins, TransformPlugin, AssetPlugin::default(), ControllerPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerCustodyState>()
        .init_resource::<ConfigMenuState>()
        .init_resource::<MapState>()
        .init_resource::<GateRuntime>()
        .add_message::<SoundscapeCue>()
        .insert_resource(clock(1, Office::Snuffing))
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f32(TICK),
        ))
        .add_systems(Startup, crate::city::build_city)
        .add_systems(Update, super::super::animate_gate_mechanisms);
    install(&mut app);
    if city == City::Terraces {
        View::terraces().stand(&mut app);
    }
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            visible: false,
            ..default()
        },
        CursorOptions {
            grab_mode: CursorGrabMode::Locked,
            ..default()
        },
    ));
    app.update();
    app
}

/// Up against the bars, under them, and in from outside, on foot in the city as it is built.
fn on_foot(city: City) {
    let mut app = walk(city);
    let mut bodies = app
        .world_mut()
        .query::<(&PhysicalPosition, &PlayerController)>();
    let mut grates = app.world_mut().query::<(&Grate, &Transform)>();
    let feet: Vec<f32> = SITES
        .iter()
        .map(|site| {
            let mut all = grates.iter(app.world());
            all.find(|(grate, _)| grate.site.key == site.key).unwrap().0.foot
        })
        .collect();
    let mut day = 1;
    for (site, foot) in SITES.iter().zip(feet) {
        let mut body = |app: &App| {
            let (body, controller) = bodies.single(app.world()).unwrap();
            let at = body.current;
            assert!(!controller.flying);
            assert!((at.y - foot - STANDING_M).abs() < 0.05, "{city:?} {at} {foot}");
            Vec2::new(at.x - site.at.x, (at.z - site.at.y) * site.out)
        };
        let go = |app: &mut App, out: f32, inward: bool| {
            let way = if inward { -site.out } else { site.out };
            let world = app.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().release_all();
            world.write_message(TeleportPlayer {
                position: Vec3::new(site.at.x, foot + STANDING_M, site.at.y + site.out * out),
                yaw_degrees: if way > 0.0 { 180.0 } else { 0.0 },
                pitch_degrees: 0.0,
                fly: false,
            });
            app.update();
        };
        let press = |app: &mut App, key: KeyCode, ticks: usize| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(key);
            for _ in 0..ticks {
                app.update();
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.clear();
            }
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(key);
        };
        let name = format!("{city:?}, {}", site.title);
        // By night the bars stop them, from within and from outside, and they stand there on the ground.
        for (from, inward) in [(-6.0, false), (6.0, true)] {
            go(&mut app, from, inward);
            press(&mut app, KeyCode::KeyW, 40);
            let at = body(&app).y;
            println!("{name}: stopped {at:.3} m out");
            assert!((0.5..0.56).contains(&at.abs()) && (at > 0.0) == inward, "{name}: {at}");
        }
        // They are outside now. The watch lifts it, and they walk in.
        press(&mut app, KeyCode::KeyO, 1);
        for _ in 0..80 {
            app.update();
        }
        press(&mut app, KeyCode::KeyW, 25);
        assert!(body(&app).y < -4.0, "{name}: {}", body(&app).y);
        for _ in 0..80 {
            app.update();
        }
        go(&mut app, -6.0, false);
        press(&mut app, KeyCode::KeyW, 40);
        assert!((-0.56..-0.5).contains(&body(&app).y), "{name}");
        // By day the way is free, and the grate that comes down over them waits.
        day += 1;
        app.insert_resource(clock(day, Office::Dayspring));
        for _ in 0..80 {
            app.update();
        }
        press(&mut app, KeyCode::KeyW, 30);
        assert!(body(&app).y > 4.0, "{name}: {}", body(&app).y);
        go(&mut app, 0.0, false);
        app.insert_resource(clock(day, Office::Snuffing));
        for tick in 0..400 {
            app.update();
            if tick % 50 == 20 {
                // They jump up into it, too.
                press(&mut app, KeyCode::Space, 9);
            }
            let (own, _) = bodies_at(&mut app);
            let mut all = grates.iter(app.world());
            let (grate, pose) = all.find(|(grate, _)| grate.site.key == site.key).unwrap();
            let points = pose.translation.y - grate.site.high_m * 0.5;
            assert!(own.y + HALF_BODY_M < points + 0.02, "{name}: {own} under {points}");
            assert!((own.xz() - site.at).length() < 0.05, "{name}: {own}");
        }
    }
}

fn bodies_at(app: &mut App) -> (Vec3, bool) {
    let world = app.world_mut();
    let mut bodies = world.query::<(&PhysicalPosition, &PlayerController)>();
    let (body, controller) = bodies.single(world).unwrap();
    (body.current, controller.is_grounded())
}

#[test]
fn the_bars_stop_the_player_and_never_hurt_them_in_the_level_city() {
    on_foot(City::Level);
}

#[test]
fn the_bars_stop_the_player_and_never_hurt_them_in_the_city_that_climbs() {
    on_foot(City::Terraces);
}

/// At the Wool Gate the map of the roads hung over the groove, and the grate went through it.
#[test]
fn no_map_of_the_roads_hangs_where_a_grate_goes() {
    let mut near = Vec::new();
    for (place, [lantern, end]) in route_boards::spans() {
        for site in &SITES {
            // The wall that the groove is in, and not one somewhere else in the city.
            let aside = (end.x - site.at.x).abs() - HALF_WIDE_M;
            if aside.abs() > 1.0 || (end.y - site.at.y).abs() > 30.0 {
                continue;
            }
            let [a, b] = [lantern.y - site.at.y, end.y - site.at.y];
            let clear = a.signum() * b.signum() * a.abs().min(b.abs());
            let gate = site.title;
            assert!(
                clear > 1.0,
                "{place}: {clear} m to the grate of the {gate}"
            );
            near.push(place);
        }
    }
    assert_eq!(near, ["The Wool Gate"]);
}
