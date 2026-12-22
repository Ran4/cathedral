//! Observe the actual office-driven mechanisms without the game, a player,
//! clock scaling or an opening order supplied by this module.

use super::*;
use crate::{
    city::gates::{self, GateLeaf, GateRuntime, RiverGateBar},
    controller::DynamicBarrier,
    smart_actors::WorldClockState,
    soundscape::SoundscapeCue,
};
use bevy::prelude::*;
use cathedral_sim::Office;
use std::time::Duration;

fn spawn(mut commands: Commands) {
    let shape = Handle::default();
    let surface = Handle::default();
    gates::spawn_gate_mechanisms(&mut commands, &shape, &shape, &surface, &surface, &surface);
}

fn rig() -> App {
    let mut app = App::new();
    app.init_resource::<Time<Real>>()
        .init_resource::<GateRuntime>()
        .add_message::<SoundscapeCue>()
        .add_systems(Startup, spawn)
        .add_systems(Update, gates::animate_gate_mechanisms);
    app
}

fn advance(app: &mut App, office: Office, elapsed_ms: u64) -> Vec<SoundscapeCue> {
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

fn pose(app: &mut App, gate: GateFit) -> Drive {
    let b = gate.barrier.unwrap();
    let world = app.world_mut();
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
    Drive {
        openness: angles[0].clamp(0., 1.),
        bar_lift: bar_lift.clamp(0., 1.),
        active,
    }
}

#[test]
fn the_clock_requests_opening_even_when_nobody_is_within_six_metres() {
    let river = gate_at(Gate::River);
    let stone = gate_at(Gate::Stone);
    let mut app = rig();
    // In particular no actors standing on either gate node are required.
    assert!(advance(&mut app, Office::Kindling, 0).is_empty());
    assert!(pose(&mut app, stone).active && pose(&mut app, river).active);
    assert_eq!(
        advance(&mut app, Office::Dayspring, 1000),
        [SoundscapeCue::RiverGateBarLift]
    );
    let lifting = pose(&mut app, river);
    assert!(!lifting.active && lifting.openness == 0.);
    assert!(lifting.bar_lift > 0. && lifting.bar_lift < 1.);
    let body = foot(-94.625);
    let blocked = river.crossing(body, Travel::IntoCity, lifting).unwrap();
    assert!(!blocked.fits_pose() && blocked.overhead_m > 0.);
    let moving = pose(&mut app, stone);
    assert!(!moving.active && moving.openness > 0.);
    assert!(
        !stone
            .crossing(foot(94.625), Travel::IntoCity, moving)
            .unwrap()
            .fits_pose()
    );
    assert!(advance(&mut app, Office::Dayspring, 2527).is_empty());
    let raised = pose(&mut app, river);
    close(raised.bar_lift, 1.);
    close(raised.openness, 0.);
    advance(&mut app, Office::Dayspring, 2000);
    close(pose(&mut app, stone).openness, 1.);
    let still_opening = pose(&mut app, river);
    assert!(still_opening.openness < 0.5);
    assert!(
        river
            .crossing(load(-94.625), Travel::IntoCity, still_opening)
            .unwrap()
            .fits_pose()
    );
    advance(&mut app, Office::Dayspring, 3513);
    close(pose(&mut app, river).openness, 1.);
    assert_eq!(
        advance(&mut app, Office::Snuffing, 5000),
        [SoundscapeCue::StoneGateClosing]
    );
    for g in [river, stone] {
        let d = pose(&mut app, g);
        assert!(!d.active && d.openness > 0.);
        assert!(
            !g.crossing(foot(g.gate.center()[1]), Travel::OutOfCity, d)
                .unwrap()
                .fits_pose()
        );
    }
    advance(&mut app, Office::Snuffing, 120);
    assert!(pose(&mut app, river).active && pose(&mut app, stone).active);
    advance(&mut app, Office::Snuffing, 392);
    let closed = pose(&mut app, river);
    close(closed.openness, 0.);
    close(closed.bar_lift, 1.);
    advance(&mut app, Office::Snuffing, 1801);
    close(pose(&mut app, river).bar_lift, 0.);

    // Cold initial observation during an open office snaps silently.
    let mut restored = rig();
    assert!(advance(&mut restored, Office::Dayspring, 0).is_empty());
    close(pose(&mut restored, river).openness, 1.);
}

#[test]
fn stone_leaves_and_barrier_work_at_the_height_of_their_own_gate() {
    let stone = prepare(Gate::Stone, Model::City).gates[0].place();
    let gear = stone.barrier.unwrap();
    close(gear.bottom_y.into(), 11.000206);
    let mut app = rig();
    app.add_systems(PostStartup, move |mut commands: Commands| {
        commands.queue(move |world: &mut World| stand::hang(world, gear));
    });
    // Every pose below compares hinges and barrier with the raised seat, and
    // River with the level it had.
    let river = gate_at(Gate::River);
    let wagon = |drive| {
        let crossing = stone.crossing(load(94.625), Travel::IntoCity, drive);
        crossing.unwrap().fits_pose()
    };
    advance(&mut app, Office::Kindling, 0);
    let shut = pose(&mut app, stone);
    assert!(shut.active && !wagon(shut));
    assert!(pose(&mut app, river).active);
    advance(&mut app, Office::Dayspring, 2000);
    let moving = pose(&mut app, stone);
    assert!(!moving.active && moving.openness > 0. && moving.openness < 1.);
    advance(&mut app, Office::Dayspring, 10_000);
    let open = pose(&mut app, stone);
    close(open.openness, 1.);
    assert!(!open.active && wagon(open));
    advance(&mut app, Office::Snuffing, 5600);
    let again = pose(&mut app, stone);
    close(again.openness, 0.);
    assert!(again.active && !wagon(again));
}

#[test]
fn measured_physical_windows_are_not_full_open_timers() {
    let river = gate_at(Gate::River);
    let stone = gate_at(Gate::Stone);
    let mut app = rig();
    advance(&mut app, Office::Kindling, 0);
    // Compare the actual transforms immediately before and after the
    // calculated change of sign. The times below are observations only.
    for (office, windows) in [
        (
            Office::Dayspring,
            [
                (1468, stone, foot(94.625)),
                (2073, stone, load(94.625)),
                (4861, river, foot(-94.625)),
                (5403, river, load(-94.625)),
            ],
        ),
        (
            Office::Snuffing,
            [
                (3439, stone, load(94.625)),
                (3636, river, load(-94.625)),
                (4044, stone, foot(94.625)),
                (4178, river, foot(-94.625)),
            ],
        ),
    ] {
        let mut last = 0;
        for (t, gate, body) in windows {
            for at in [t - 2, t + 2] {
                advance(&mut app, office, at - last);
                last = at;
                let state = pose(&mut app, gate);
                let crossing = gate.crossing(body, Travel::IntoCity, state).unwrap();
                assert!(!crossing.barrier_active && state.openness < 1.);
                assert_eq!(
                    crossing.fits_pose(),
                    (at > t) == (office == Office::Dayspring),
                    "{office:?} {:?} at {at} ms",
                    gate.gate
                );
            }
        }
        advance(&mut app, office, 10_000 - last);
    }
}

#[test]
fn the_actual_plank_corners_agree_at_both_hinges_throughout_the_stroke() {
    let mut app = rig();
    advance(&mut app, Office::Kindling, 0);
    for step in [0, 1000, 1300, 1230, 1900, 3610] {
        advance(&mut app, Office::Dayspring, step);
        for id in [Gate::River, Gate::Stone] {
            let g = gate_at(id);
            let d = pose(&mut app, g);
            let gear = g.barrier.unwrap();
            let world = app.world_mut();
            let mut hinges = world.query_filtered::<(Entity, &Transform), With<GateLeaf>>();
            let mut pieces = world.query::<(&ChildOf, &Name, &Transform)>();
            let mut planks = 0;
            let mut total = 0;
            gear.visit_motion(d, |part| {
                total += 1;
                let MovingPart::Plank(_) = part.part else {
                    return;
                };
                let hinge = gear.hinges()[part.hinge.unwrap() as usize];
                let (entity, origin) = hinges
                    .iter(world)
                    .find(|(_, t)| t.translation.to_array() == hinge)
                    .unwrap();
                // Do not assume a particular ECS child order.
                let q = part.footprint;
                let center = Vec3::new(
                    ((q[0][0] + q[2][0]) * 0.5) as f32,
                    3.6,
                    ((q[0][1] + q[2][1]) * 0.5) as f32,
                );
                let (_, _, local) = pieces
                    .iter(world)
                    .find(|(parent, name, t)| {
                        parent.parent() == entity
                            && name.as_str() == "Gate leaf vertical oak plank"
                            && origin.transform_point(t.translation).distance(center) < 0.0001
                    })
                    .unwrap();
                for a in [-0.5, 0.5] {
                    for b in [-0.5, 0.5] {
                        for h in [-0.5, 0.5] {
                            let p =
                                origin.transform_point(local.transform_point(Vec3::new(a, h, b)));
                            assert!(
                                q.iter()
                                    .any(|&[x, z]| (x - p.x as f64).hypot(z - p.z as f64) < 0.0001)
                            );
                            close(p.y as f64, part.y[usize::from(h > 0.)]);
                        }
                    }
                }
                planks += 1;
            })
            .unwrap();
            assert_eq!(total, if id == Gate::Stone { 40 } else { 49 });
            assert_eq!(planks, if id == Gate::Stone { 22 } else { 30 });
        }
    }
}

#[test]
fn straight_clearance_does_not_authorise_the_actual_turn_or_six_metre_stop() {
    let g = gate_at(Gate::Stone);
    let b = g.barrier.unwrap();
    let mut app = rig();
    advance(&mut app, Office::Kindling, 0);
    advance(&mut app, Office::Dayspring, 2360);
    let d = pose(&mut app, g);
    let hit = |drive, point| {
        let mut contact = false;
        b.visit_motion(drive, |part| {
            if matches!(part.part, MovingPart::Plank(_)) {
                contact |= part.margin(square(point, 0.35), [0.01, 1.81]).unwrap() < 0.;
            }
        })
        .unwrap();
        contact
    };
    assert!(
        g.crossing(load(94.625), Travel::IntoCity, d)
            .unwrap()
            .fits_pose()
    );
    // At nominal 2.10 m/s the actual SL leader is already turning.
    let along = |[x, z]: Xz| {
        let r = 2.36 * 2.10 / (x - 344.125).hypot(z - 94.625);
        [344.125 + r * (x - 344.125), 94.625 + r * (z - 94.625)]
    };
    assert!(hit(d, along([331.75, 105.5])));
    assert!(!hit(d, along([232., 99.5])));
    // Counterfactual delay of the returning crew. The normal departure
    // starts at Lamplight, hours before the Snuffing request.
    advance(&mut app, Office::Lamplight, 10_000);
    advance(&mut app, Office::Snuffing, 3446);
    let closing = pose(&mut app, g);
    for (leader, companion) in [
        ([340.640658, 95.058183], [340.787005, 96.009851]),
        ([340.630419, 94.879949], [340.747942, 95.833382]),
    ] {
        assert!(!hit(OPEN, companion));
        assert!(!hit(closing, leader));
        assert!(hit(closing, companion));
    }
}
