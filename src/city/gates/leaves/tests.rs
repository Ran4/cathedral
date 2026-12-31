use super::*;
use crate::{
    city::{
        coswald::tests::cities,
        gates::{GateLeaf, LEAF_SWING_SECONDS, grates::tests::a_wagon, spawn_gate_mechanisms},
    },
    soundscape::SoundscapeCue,
};
use std::time::Duration;

const TICK: f32 = 0.1;
/// The middle of a player who stands on the ground, over it.
const STANDING_M: f32 = 0.905;
/// The Stone Gate stands this high here, as it does in the city that climbs.
const FOOT_M: f32 = 11.0;
const BOTH: [GateKind; 2] = [GateKind::Stone, GateKind::River];

/// The two gates alone, with bodies that the tests put where they want.
struct Gates {
    app: App,
    player: Entity,
    heard: usize,
}

impl Gates {
    fn at(office: Office) -> Self {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<GateRuntime>()
            .add_message::<SoundscapeCue>()
            .add_systems(
                Startup,
                (
                    |mut commands: Commands| {
                        let [cube, cylinder] = [Handle::default(), Handle::default()];
                        let stuff = Handle::default();
                        spawn_gate_mechanisms(
                            &mut commands,
                            &cube,
                            &cylinder,
                            &stuff,
                            &stuff,
                            &stuff,
                        );
                    },
                    |mut own: Query<(&GateBarrier, &mut Transform)>| {
                        for (gate, mut at) in &mut own {
                            at.translation.y += if gate.0 == GateKind::Stone {
                                FOOT_M
                            } else {
                                0.0
                            };
                        }
                    },
                )
                    .chain(),
            )
            .add_systems(Update, animate_gate_mechanisms);
        install(&mut app);
        let player = PlayerController::default();
        let player = app
            .world_mut()
            .spawn((player, GlobalTransform::default()))
            .id();
        let mut gates = Self {
            app,
            player,
            heard: 0,
        };
        gates.strike(1, office);
        gates.after(TICK);
        gates
    }

    /// So far within the leaves, and so far from the middle of the passage.
    fn place(gate: GateKind, within: f32, aside: f32, soles: f32) -> GlobalTransform {
        let leaves = gate.leaves();
        let foot = if gate == GateKind::Stone { FOOT_M } else { 0.0 };
        let middle = (leaves.hinges_z[0] + leaves.hinges_z[1]) as f32 * 0.5;
        let x = leaves.plane_x as f32 + within * leaves.inward as f32;
        GlobalTransform::from_xyz(x, foot + soles, middle + aside)
    }

    fn go(&mut self, gate: GateKind, within: f32, aside: f32) {
        let there = Self::place(gate, within, aside, STANDING_M);
        *self.app.world_mut().get_mut(self.player).unwrap() = there;
    }

    fn leave(&mut self) {
        *self.app.world_mut().get_mut(self.player).unwrap() = GlobalTransform::default();
    }

    fn strike(&mut self, day: i64, office: Office) {
        self.app.insert_resource(WorldClockState {
            present: true,
            day,
            fraction: office.start_fraction(),
            office,
            ..default()
        });
    }

    fn after(&mut self, seconds: f32) {
        for _ in 0..(seconds / TICK).round().max(1.0) as usize {
            let mut time = self.app.world_mut().resource_mut::<Time<Real>>();
            time.advance_by(Duration::from_secs_f32(TICK));
            self.app.update();
            let mut cues = self
                .app
                .world_mut()
                .resource_mut::<Messages<SoundscapeCue>>();
            let closing = |cue: &SoundscapeCue| matches!(cue, SoundscapeCue::StoneGateClosing);
            self.heard += cues.drain().filter(closing).count();
        }
    }

    /// How far open the leaves are, as they hang, and whether anything stops a body.
    fn leaves(&mut self, gate: GateKind) -> (f32, bool) {
        let world = self.app.world_mut();
        let mut leaves = world.query::<(&GateLeaf, &Transform)>();
        let own = leaves.iter(world).filter(|(leaf, _)| leaf.gate == gate);
        let open: Vec<f32> = own
            .map(|(leaf, at)| at.rotation.to_euler(EulerRot::YXZ).0 / leaf.open_yaw)
            .collect();
        assert!(
            open.len() == 2 && (open[0] - open[1]).abs() < 1e-3,
            "{open:?}"
        );
        let mut barriers = world.query::<(&GateBarrier, &DynamicBarrier)>();
        let mut own = barriers.iter(world).filter(|(own, _)| own.0 == gate);
        (open[0], own.next().unwrap().1.active)
    }

    fn is_open(&mut self, gate: GateKind) -> bool {
        let (open, stops) = self.leaves(gate);
        open > 0.999 && !stops
    }

    fn is_shut(&mut self, gate: GateKind) -> bool {
        let (open, stops) = self.leaves(gate);
        open < 1e-3 && stops
    }
}

#[test]
fn the_simulation_has_the_measures_of_the_leaves() {
    let mut gates = Gates::at(Office::Lamplight);
    let world = gates.app.world_mut();
    let mut hinges = world.query::<(&GateLeaf, &Transform)>();
    for gate in BOTH {
        let own = gate.leaves();
        let mut seen = vec![];
        for (leaf, at) in hinges.iter(world).filter(|(leaf, _)| leaf.gate == gate) {
            assert_eq!(f64::from(at.translation.x), own.plane_x);
            seen.push(f64::from(at.translation.z));
            // Open, a leaf lies along the wall on the side of the city.
            let along = at.rotation * Vec3::Z * leaf.open_yaw.signum() * own.inward as f32;
            assert!(
                (along.x - own.inward as f32).abs() < 1e-5,
                "{gate:?} {along}"
            );
        }
        seen.sort_by(f64::total_cmp);
        assert_eq!(seen, own.hinges_z);
        // The two meet with a gap between them.
        let long =
            (own.hinges_z[1] - own.hinges_z[0] - f64::from(crate::city::gates::MEETING_GAP)) * 0.5;
        assert!((long - own.long_m).abs() < 1e-6, "{gate:?} {long}");
    }
}

#[test]
fn with_nobody_there_they_shut_at_the_curfew_and_open_at_sunrise() {
    let mut gates = Gates::at(Office::Lamplight);
    assert!(BOTH.into_iter().all(|gate| gates.is_open(gate)));
    gates.strike(1, Office::Snuffing);
    gates.after(LEAF_SWING_SECONDS + 0.2);
    assert!(BOTH.into_iter().all(|gate| gates.is_shut(gate)));
    assert_eq!(gates.heard, 1);
    gates.strike(2, Office::Kindling);
    gates.after(10.0);
    assert!(BOTH.into_iter().all(|gate| gates.is_shut(gate)));
    // Whoever stands there in the morning wants out, and does not keep them shut.
    gates.go(GateKind::Stone, 2.0, 1.0);
    gates.strike(2, Office::Dayspring);
    gates.after(LEAF_SWING_SECONDS + 4.0);
    assert!(BOTH.into_iter().all(|gate| gates.is_open(gate)));
    assert_eq!(gates.heard, 1);
}

/// The player, a person or a dog, before they set off and in the middle of their way.
#[test]
fn they_wait_for_whoever_is_in_their_way() {
    for gate in BOTH {
        let other = BOTH[usize::from(gate == BOTH[0])];
        let far = gate.leaves().long_m as f32 - 1.0;
        for who in ["player", "person", "dog"] {
            for late in [0.0_f32, 2.5] {
                let mut gates = Gates::at(Office::Lamplight);
                let there = Gates::place(gate, far, -far.min(8.0), 0.5);
                let world = gates.app.world_mut();
                let body = match who {
                    "player" => gates.player,
                    "person" => world.spawn((ActorView, GlobalTransform::default())).id(),
                    _ => world
                        .spawn((StreetDog::default(), GlobalTransform::default()))
                        .id(),
                };
                if late == 0.0 {
                    *gates.app.world_mut().get_mut(body).unwrap() = there;
                }
                gates.strike(1, Office::Snuffing);
                gates.after(late.max(TICK));
                *gates.app.world_mut().get_mut(body).unwrap() = there;
                gates.after(TICK);
                let (then, _) = gates.leaves(gate);
                gates.after(60.0);
                let (now, stops) = gates.leaves(gate);
                assert!(now == then && !stops, "{gate:?} {who} {late}: {then} {now}");
                assert_eq!(
                    gates.is_open(gate),
                    late == 0.0,
                    "{gate:?} {who} {late}: {now}"
                );
                assert!(gates.is_shut(other), "the other gate does not wait");
                *gates.app.world_mut().get_mut(body).unwrap() = GlobalTransform::default();
                gates.after(LEAF_SWING_SECONDS + 0.2);
                assert!(gates.is_shut(gate), "{gate:?} {who} {late}");
                assert_eq!(gates.heard, 1, "{gate:?} {who} {late}");
            }
        }
    }
}

/// Between the two arcs, up on the wall and in the street they are in nobody's way, nor is a person from the Watch on.
#[test]
fn they_do_not_wait_for_whoever_is_clear_of_them() {
    for gate in BOTH {
        let post = gate.leaves().post;
        let within = gate.leaves().within(post) as f32;
        let mut gates = Gates::at(Office::Lamplight);
        gates.go(gate, within, 0.0);
        let world = gates.app.world_mut();
        for (within, aside, high) in [(within, 0.0, 0.0), (3.0, 6.0, 15.0), (25.0, 0.0, 0.0)] {
            world.spawn((ActorView, Gates::place(gate, within, aside, high)));
        }
        gates.strike(1, Office::Snuffing);
        gates.after(LEAF_SWING_SECONDS + 0.2);
        assert!(gates.is_shut(gate), "{gate:?}");

        let mut gates = Gates::at(Office::Lamplight);
        gates
            .app
            .world_mut()
            .spawn((ActorView, Gates::place(gate, 3.0, 2.0, 0.0)));
        gates.strike(1, Office::Snuffing);
        gates.after(20.0);
        assert!(gates.is_open(gate), "{gate:?}");
        gates.strike(2, Office::Watch);
        gates.after(LEAF_SWING_SECONDS + 0.2);
        assert!(gates.is_shut(gate), "{gate:?}");
    }
}

/// Whoever of the city is right outside at the bell gets in. The player reads there where to go.
#[test]
fn nobody_of_the_city_is_shut_out_who_stands_before_them() {
    for gate in BOTH {
        let mut gates = Gates::at(Office::Lamplight);
        let person = (ActorView, Gates::place(gate, -3.0, 5.0, 0.0));
        let person = gates.app.world_mut().spawn(person).id();
        gates.strike(1, Office::Snuffing);
        gates.after(20.0);
        assert!(gates.is_open(gate), "{gate:?}");
        let home = Gates::place(gate, 30.0, 0.0, 0.0);
        *gates.app.world_mut().get_mut(person).unwrap() = home;
        gates.go(gate, -4.0, 0.0);
        gates.after(LEAF_SWING_SECONDS + 0.2);
        assert!(gates.is_shut(gate), "{gate:?}");
    }
}

#[test]
fn the_stone_gate_opens_again_for_a_late_wagon() {
    let [far, near, out] = [100.0, 40.0, -5.0].map(|within| {
        let at = Gates::place(GateKind::Stone, within, 0.0, 0.0);
        at.translation()
    });
    let mut gates = Gates::at(Office::Lamplight);
    gates.app.insert_resource(a_wagon(PARTY, far));
    gates.strike(1, Office::Snuffing);
    gates.after(LEAF_SWING_SECONDS + 0.2);
    assert!(gates.is_shut(GateKind::Stone));
    for at in [near, out] {
        gates.app.insert_resource(a_wagon(PARTY, at));
        gates.after(LEAF_SWING_SECONDS + 0.2);
        assert!(gates.is_open(GateKind::Stone), "{at}");
        assert!(gates.is_shut(GateKind::River));
    }
    // It has gone.
    gates.app.insert_resource(WorldMirror::default());
    gates.after(LEAF_SWING_SECONDS + 0.2);
    assert!(gates.is_shut(GateKind::Stone) && gates.heard == 2);
    // Another wagon goes home elsewhere, and from the Watch on nobody waits for one.
    for (party, office) in [
        ("brede_wool_gate", Office::Snuffing),
        (PARTY, Office::Watch),
    ] {
        let mut gates = Gates::at(office);
        gates.app.insert_resource(a_wagon(party, near));
        gates.after(LEAF_SWING_SECONDS + 0.2);
        assert!(gates.is_shut(GateKind::Stone), "{party} {office:?}");
    }
}

/// A city is loaded, or its clock set, with the player in the middle of the way: the leaves are shut at once, but what
/// stops a body is not there before they have stepped aside. Whoever leans on it is not in it.
#[test]
fn what_stops_a_body_never_comes_into_the_player() {
    for gate in BOTH {
        for (within, free) in [
            (0.0, true),
            (0.5, true),
            (-0.8, true),
            (0.872, false),
            (-0.872, false),
        ] {
            let mut gates = Gates::at(Office::Lamplight);
            gates.go(gate, within, 0.0);
            gates.app.world_mut().resource_mut::<GateRuntime>().schedule = default();
            gates.strike(1, Office::Watch);
            gates.after(1.0);
            let (open, stops) = gates.leaves(gate);
            assert!(open < 1e-3 && stops != free, "{gate:?} {within}");
            gates.go(gate, 1.5, 0.0);
            gates.after(TICK);
            assert!(gates.is_shut(gate));
            // Now it is there, and stays.
            gates.go(gate, 0.0, 0.0);
            gates.after(TICK);
            assert!(gates.is_shut(gate));
            gates.leave();
        }
    }
}

/// Nobody has a place where the leaves are or go, or outside them, in either city: not the watch, not whoever is held
/// there, and none of those who stand before the fronts and sleep there. The places under the vaults are for the day.
#[test]
fn nobody_has_a_place_in_their_way() {
    for (city, _, nav) in &cities() {
        let mut fronts = 0;
        for patch in &nav.resident_places().patches {
            for spot in &patch.spots {
                fronts += 1;
                let at = spot.position();
                assert!(gate_leaves::leave_room(at), "{city:?} {}: {at:?}", spot.id);
            }
            if let Some(door) = patch.home_path.last() {
                let door = cathedral_sim::Vec3::new(door[0], 0.0, door[1]);
                assert!(
                    gate_leaves::leave_room(door),
                    "{city:?} {}: {door:?}",
                    patch.id
                );
            }
        }
        assert!(fronts > 5_000);
        for leaves in &gate_leaves::LEAVES {
            assert!(gate_leaves::leave_room(leaves.post));
            assert!(
                nav.is_walkable(leaves.post.x, leaves.post.z),
                "{city:?} {}",
                leaves.place
            );
        }
    }
}
