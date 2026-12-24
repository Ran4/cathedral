//! Observe the actual office-driven mechanisms without the game, a player,
//! clock scaling or an opening order supplied by this module.

use super::{Rect, *};
use crate::{
    city::gates::{self, GateLeaf, GateRuntime, RiverGateBar},
    controller::DynamicBarrier,
    smart_actors::WorldClockState,
    soundscape::SoundscapeCue,
};
use bevy::prelude::*;
use cathedral_sim::Office;
use std::time::Duration;

/// Both gates as the game hangs them, moved by its clock and nothing else.
pub(super) struct Works(App);

/// How far the leaves and the bar have come, and whether a body is stopped.
struct Pose {
    openness: f64,
    bar_lift: f64,
    active: bool,
}

/// A part of what hangs in a gate, as a box in the frame of its own leaf. The heights
/// are over the foot of the leaves.
pub(super) struct Piece {
    plank: bool,
    plan: [Xz; 4],
    y: [f64; 2],
}

impl Piece {
    /// Below zero they overlap.
    fn margin(&self, area: Rect, [low, high]: [f64; 2]) -> f64 {
        let beside = super::super::ring::margin(self.plan, area).unwrap();
        beside.max(low - self.y[1]).max(self.y[0] - high)
    }
}

/// The low and the high corner of a box or a pin with this pose.
fn extent(at: Transform, half: Vec3) -> [Vec3; 2] {
    let sign = |i: u32, bit: u32| if i & bit == 0 { -1. } else { 1. };
    let corner = |i| at.transform_point(half * Vec3::new(sign(i, 1), sign(i, 2), sign(i, 4)));
    (0..8)
        .map(corner)
        .fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[min, max], p| {
            [min.min(p), max.max(p)]
        })
}

fn spawn(mut commands: Commands) {
    let shape = Handle::default();
    let surface = Handle::default();
    gates::spawn_gate_mechanisms(&mut commands, &shape, &shape, &surface, &surface, &surface);
}

impl Works {
    fn new() -> Self {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<GateRuntime>()
            .add_message::<SoundscapeCue>()
            .add_systems(Startup, spawn)
            .add_systems(Update, gates::animate_gate_mechanisms);
        Self(app)
    }

    /// As they are when the game starts in this office.
    pub fn at(office: Office) -> Self {
        let mut works = Self::new();
        assert!(works.advance(office, 0).is_empty());
        works
    }

    fn advance(&mut self, office: Office, elapsed_ms: u64) -> Vec<SoundscapeCue> {
        let Self(app) = self;
        app.insert_resource(WorldClockState {
            present: true,
            day: 1,
            fraction: office.start_fraction(),
            office,
            ..default()
        });
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_millis(elapsed_ms));
        app.update();
        app.world_mut()
            .resource_mut::<Messages<SoundscapeCue>>()
            .drain()
            .collect()
    }

    /// Whether the barrier in this gate stops a body.
    pub fn barred(&mut self, gate: Barrier) -> bool {
        let world = self.0.world_mut();
        let mut barriers = world.query::<(&Transform, &DynamicBarrier)>();
        let mut barriers = barriers.iter(world);
        let own = barriers.find(|(t, _)| t.translation.x == gate.x);
        own.unwrap().1.active
    }

    pub fn pieces(&mut self, gate: Barrier) -> Vec<Piece> {
        let world = self.0.world_mut();
        let mut hinges = world.query_filtered::<(&Transform, &Children), With<GateLeaf>>();
        let mut pieces = Vec::new();
        let mut foot = f32::NAN;
        for (hinge, wood) in hinges.iter(world) {
            if hinge.translation.x != gate.x {
                continue;
            }
            foot = hinge.translation.y;
            for &part in &wood[..] {
                let own = world.get::<Transform>(part).unwrap();
                let name = world.get::<Name>(part).unwrap().as_str();
                // The pins are cylinders of radius 1. All the rest are cubes of side 1.
                let across = if name.contains("pin") { 1. } else { 0.5 };
                let [min, max] = extent(*own, Vec3::new(across, 0.5, across));
                let own = [
                    [min.x, min.z],
                    [max.x, min.z],
                    [max.x, max.z],
                    [min.x, max.z],
                ];
                pieces.push(Piece {
                    plank: name.contains("plank"),
                    plan: own.map(|[x, z]| {
                        let p = hinge.transform_point(Vec3::new(x, 0., z));
                        [p.x, p.z].map(f64::from)
                    }),
                    y: [min.y, max.y].map(f64::from),
                });
            }
        }
        if gate.bar.is_some() {
            let mut bars = world.query_filtered::<&Transform, With<RiverGateBar>>();
            let [min, max] = extent(*bars.single(world).unwrap(), Vec3::splat(0.5));
            let plan = Rect {
                min: [min.x, min.z].map(f64::from),
                max: [max.x, max.z].map(f64::from),
            };
            pieces.push(Piece {
                plank: false,
                plan: plan.corners(),
                y: [min.y - foot, max.y - foot].map(f64::from),
            });
        }
        pieces
    }

    /// The room that the wood and the iron leave beside or over a load on its way
    /// through. Below zero they are in the way of it.
    pub fn clear(&mut self, gate: Barrier, load: Load) -> f64 {
        let way = Rect {
            min: [-1e3, load.z - load.half_width],
            max: [1e3, load.z + load.half_width],
        };
        let pieces = self.pieces(gate).into_iter();
        let room = pieces.map(|piece| piece.margin(way, [0., load.height]));
        room.fold(f64::INFINITY, f64::min)
    }

    fn pose(&mut self, b: Barrier) -> Pose {
        let world = self.0.world_mut();
        let mut barriers = world.query::<(&Transform, &DynamicBarrier)>();
        let (t, barrier) = barriers
            .iter(world)
            .find(|(t, _)| t.translation.x == b.x)
            .unwrap();
        assert_eq!(t.translation.to_array(), b.center());
        assert_eq!(barrier.half_size.to_array(), b.half_size());
        let active = barrier.active;
        let mut leaves = world.query_filtered::<&Transform, With<GateLeaf>>();
        let mut angles = Vec::new();
        for t in leaves.iter(world).filter(|t| t.translation.x == b.x) {
            assert!(b.hinges().contains(&t.translation.to_array()));
            let yaw = t.rotation.to_scaled_axis().y;
            let side = if t.translation.z == b.z[0] { 1. } else { -1. };
            angles.push((yaw * side * b.inward / std::f32::consts::FRAC_PI_2) as f64);
        }
        assert_eq!(angles.len(), 2);
        close(angles[0], angles[1]);
        let bar_lift = if let Some(bar) = b.bar {
            let mut bars = world.query_filtered::<&Transform, With<RiverGateBar>>();
            let t = bars.single(world).unwrap();
            assert_eq!(t.translation.x, bar.x);
            assert_eq!(t.scale.x, 0.62);
            assert_eq!(t.scale.y, 0.48);
            ((t.translation.y - bar.locked_y) / (bar.raised_y - bar.locked_y)) as f64
        } else {
            1.
        };
        assert!((-0.00001..=1.00001).contains(&angles[0]));
        assert!((-0.00001..=1.00001).contains(&bar_lift));
        Pose {
            openness: angles[0].clamp(0., 1.),
            bar_lift: bar_lift.clamp(0., 1.),
            active,
        }
    }
}

fn gear(gate: Gate) -> Barrier {
    gate_at(gate).barrier.unwrap()
}

/// Does a plank strike a body that stands on the ground here?
fn struck(pieces: &[Piece], at: Xz, half: f64) -> bool {
    let mut planks = pieces.iter().filter(|piece| piece.plank);
    planks.any(|plank| plank.margin(square(at, half), [0.01, 1.81]) < 0.)
}

#[test]
fn the_clock_requests_opening_even_when_nobody_is_within_six_metres() {
    let [river, stone] = [Gate::River, Gate::Stone].map(gear);
    let mut works = Works::at(Office::Kindling);
    // Two leaves with their planks, ledgers, straps, brace and pins, and the bar.
    assert_eq!(
        [river, stone].map(|gate| works.pieces(gate).len()),
        [49, 40]
    );
    // In particular no actors standing on either gate node are required.
    assert!(works.pose(stone).active && works.pose(river).active);
    assert_eq!(
        works.advance(Office::Dayspring, 1000),
        [SoundscapeCue::RiverGateBarLift]
    );
    let lifting = works.pose(river);
    assert!(!lifting.active && lifting.openness == 0.);
    assert!(lifting.bar_lift > 0. && lifting.bar_lift < 1.);
    assert!(works.clear(river, foot(-94.625)) < 0.);
    let moving = works.pose(stone);
    assert!(!moving.active && moving.openness > 0.);
    assert!(works.clear(stone, foot(94.625)) < 0.);
    assert!(works.advance(Office::Dayspring, 2527).is_empty());
    let raised = works.pose(river);
    close(raised.bar_lift, 1.);
    close(raised.openness, 0.);
    works.advance(Office::Dayspring, 2000);
    close(works.pose(stone).openness, 1.);
    assert!(works.pose(river).openness < 0.5);
    assert!(works.clear(river, wagon(-94.625)) > 0.);
    works.advance(Office::Dayspring, 3513);
    close(works.pose(river).openness, 1.);
    assert_eq!(
        works.advance(Office::Snuffing, 5000),
        [SoundscapeCue::StoneGateClosing]
    );
    for gate in [Gate::River, Gate::Stone] {
        let pose = works.pose(gear(gate));
        assert!(!pose.active && pose.openness > 0.);
        assert!(works.clear(gear(gate), foot(gate.center()[1])) < 0.);
    }
    works.advance(Office::Snuffing, 120);
    assert!(works.pose(river).active && works.pose(stone).active);
    works.advance(Office::Snuffing, 392);
    let closed = works.pose(river);
    close(closed.openness, 0.);
    close(closed.bar_lift, 1.);
    works.advance(Office::Snuffing, 1801);
    close(works.pose(river).bar_lift, 0.);

    // Cold initial observation during an open office snaps silently.
    close(Works::at(Office::Dayspring).pose(river).openness, 1.);
}

#[test]
fn stone_leaves_and_barrier_work_at_the_height_of_their_own_gate() {
    let gate = prepare(Gate::Stone, Model::City).gates[0].place();
    let stone = gate.barrier.unwrap();
    close(stone.bottom_y.into(), 11.000206);
    let mut works = Works::new();
    works
        .0
        .add_systems(PostStartup, move |mut commands: Commands| {
            commands.queue(move |world: &mut World| stand::hang(world, stone));
        });
    // Every pose below compares hinges and barrier with the raised seat, and
    // River with the level it had.
    let river = gear(Gate::River);
    let load = wagon(94.625);
    works.advance(Office::Kindling, 0);
    assert!(works.pose(stone).active && works.clear(stone, load) < 0.);
    assert!(works.pose(river).active);
    works.advance(Office::Dayspring, 2000);
    let moving = works.pose(stone);
    assert!(!moving.active && moving.openness > 0. && moving.openness < 1.);
    works.advance(Office::Dayspring, 10_000);
    let open = works.pose(stone);
    close(open.openness, 1.);
    assert!(!open.active && works.clear(stone, load) > 0.);
    works.advance(Office::Snuffing, 5600);
    let again = works.pose(stone);
    close(again.openness, 0.);
    assert!(again.active && works.clear(stone, load) < 0.);
}

#[test]
fn measured_physical_windows_are_not_full_open_timers() {
    let [river, stone] = [Gate::River, Gate::Stone].map(gear);
    let mut works = Works::at(Office::Kindling);
    // Compare the actual transforms immediately before and after the
    // calculated change of sign. The times below are observations only.
    for (office, windows) in [
        (
            Office::Dayspring,
            [
                (1468, stone, foot(94.625)),
                (2073, stone, wagon(94.625)),
                (4861, river, foot(-94.625)),
                (5403, river, wagon(-94.625)),
            ],
        ),
        (
            Office::Snuffing,
            [
                (3439, stone, wagon(94.625)),
                (3636, river, wagon(-94.625)),
                (4044, stone, foot(94.625)),
                (4178, river, foot(-94.625)),
            ],
        ),
    ] {
        let mut last = 0;
        for (t, gate, load) in windows {
            for at in [t - 2, t + 2] {
                works.advance(office, at - last);
                last = at;
                let pose = works.pose(gate);
                assert!(!pose.active && pose.openness < 1.);
                let room = works.clear(gate, load);
                assert_eq!(
                    room > 0.,
                    (at > t) == (office == Office::Dayspring),
                    "{office:?} {load:?} at {at} ms: {room}"
                );
            }
        }
        works.advance(office, 10_000 - last);
    }
}

#[test]
fn straight_clearance_does_not_authorise_the_actual_turn_or_six_metre_stop() {
    let stone = gear(Gate::Stone);
    let mut works = Works::at(Office::Kindling);
    works.advance(Office::Dayspring, 2360);
    assert!(works.clear(stone, wagon(94.625)) > 0.);
    // At nominal 2.10 m/s the actual SL leader is already turning.
    let along = |[x, z]: Xz| {
        let r = 2.36 * 2.10 / (x - 344.125).hypot(z - 94.625);
        [344.125 + r * (x - 344.125), 94.625 + r * (z - 94.625)]
    };
    let moving = works.pieces(stone);
    assert!(struck(&moving, along([331.75, 105.5]), 0.35));
    assert!(!struck(&moving, along([232., 99.5]), 0.35));
    // Counterfactual delay of the returning crew. The normal departure
    // starts at Lamplight, hours before the Snuffing request.
    works.advance(Office::Lamplight, 10_000);
    let crews = [
        ([340.640658, 95.058183], [340.787005, 96.009851]),
        ([340.630419, 94.879949], [340.747942, 95.833382]),
    ];
    let open = works.pieces(stone);
    works.advance(Office::Snuffing, 3446);
    let closing = works.pieces(stone);
    for (leader, companion) in crews {
        assert!(!struck(&open, companion, 0.35));
        assert!(!struck(&closing, leader, 0.35));
        assert!(struck(&closing, companion, 0.35));
    }
}

/// The level ground at a gate is laid by this measure, and not by the leaves themselves.
#[test]
fn the_leaves_swing_just_as_far_as_the_level_ground_is_measured_for() {
    for gate in [Gate::River, Gate::Stone].map(gear) {
        let mut works = Works::at(Office::Kindling);
        let [mut low, mut high] = [f64::INFINITY, f64::NEG_INFINITY];
        for _ in 0..=200 {
            let pieces = works.pieces(gate);
            for [x, _] in pieces.iter().filter(|p| p.plank).flat_map(|p| p.plan) {
                (low, high) = (low.min(x), high.max(x));
            }
            works.advance(Office::Dayspring, 50);
        }
        close(works.pose(gate).openness, 1.);
        let floor = gate.floor();
        let off = (low - floor.min[0]).abs().max((high - floor.max[0]).abs());
        assert!(off < 0.001, "{low}..{high}, not {floor:?}");
    }
}

/// Every place where people shelter in the vault of River Gate lies in the swing of its
/// leaves.
#[test]
fn weather_slots_are_neither_a_vault_outline_nor_safe_queuing_space() {
    let gate = gate_at(Gate::River);
    let stone = Rect::bounds(&gate.store.unwrap().footprint);
    let [over, end] = [crate::city::STORE_OVERHANG, crate::city::STORE_END].map(f64::from);
    let roof = |[x, z]: Xz| (x + 353.5).abs() <= 3.5 + over && (z + 94.5).abs() <= 41. - end + over;
    let [x, z] = nav().node_xz(4524);
    assert!(!roof([x, z]) && !stone.contains([x, z]));
    let spots = nav().resident_places().shelter_spots.iter();
    let spots = spots.filter(|slot| slot.shelter == "river_gate_vault");
    let spots: Vec<Xz> = spots.map(|slot| slot.spot.xz).collect();
    let under = |a: &dyn Fn(Xz) -> bool| spots.iter().filter(|&&at| a(at)).count();
    // The roof was turned by 45° over the store and reached over four of them.
    let whole = |at| square(at, 0.352).corners().into_iter().all(roof);
    let counts = [under(&roof), under(&|at| stone.contains(at)), under(&whole)];
    assert_eq!((spots.len(), counts), (14, [1, 1, 1]));

    let river = gate.barrier.unwrap();
    let mut works = Works::at(Office::Kindling);
    let mut clear = spots.clone();
    for _ in 0..200 {
        works.advance(Office::Dayspring, 50);
        let pieces = works.pieces(river);
        assert!(!struck(&pieces, [x, z], 0.352));
        clear.retain(|&at| !struck(&pieces, at, 0.352));
    }
    close(works.pose(river).openness, 1.);
    assert!(clear.is_empty(), "{clear:?}");
}
