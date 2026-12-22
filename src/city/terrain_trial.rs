//! The whole city on one of the four terrains, for the private picture host and
//! its tests. None of it is compiled into the game a player starts.

use super::{gates, plan, wall_ground as w};
use crate::{controller::DynamicBarrier, smart_actors::WorldClockState, soundscape::SoundscapeCue};
use bevy::prelude::*;
use cathedral_sim::{
    NavData, Office, WorldClock,
    terrain::{Profile, Terrain},
};

mod heights;
mod hill;
mod land;
mod light;
pub(super) mod parcels;
pub(super) mod props;
mod render;
mod yards;

pub(super) use heights::BANK_X;
pub(super) use light::{light, wall_bottom};

/// A process has one terrain and one position of the gate. Every builder and
/// every later system asks the same one.
#[derive(Resource)]
pub(crate) struct View {
    pub(crate) closed: bool,
    pub(super) profile: Profile,
    /// The gate and the level ground it stands on.
    pub(crate) river: w::stand::River,
    /// The household register of a live city, which has no engine here.
    pub(super) nav: NavData,
    heights: heights::Heights,
}

pub(crate) fn navigation() -> NavData {
    NavData::from_parts(
        include_str!("../../assets/world/navigation.json"),
        include_bytes!("../../assets/world/navigation.bin"),
    )
    .expect("committed city navigation")
}

/// The barrier of River Gate on the level city.
pub(crate) fn original_barrier(closed: bool) -> (DynamicBarrier, Transform) {
    let field = Terrain::new(Profile::Flat).unwrap();
    barrier(closed, w::stand::river(&plan::load(), &field).gate)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GateState {
    pub river: Entity,
    pub stone: Entity,
    pub blocked: bool,
    pub centre: [f32; 3],
    pub bar_y: f32,
    pub sine: [f32; 2],
}

#[derive(Resource, Clone, Copy, Debug)]
pub(crate) struct Settled(pub GateState);

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SettleGate;

/// The hour now in the sky, for the picture table.
pub(crate) fn clock_of(world: &World) -> f64 {
    world.resource::<WorldClockState>().fraction * 24.
}

pub(crate) fn read_gate(world: &mut World) -> GateState {
    gates::trial::read(world, true)
}

impl View {
    pub(crate) fn install(self, app: &mut App) {
        let now = clock_for(self.closed);
        app.insert_resource(self).insert_resource(now).add_systems(
            PostStartup,
            (
                gates::trial::place,
                gates::animate_gate_mechanisms,
                |world: &mut World| {
                    let gate = gates::trial::read(world, false);
                    eprintln!("M2_INITIAL_GATE {gate:?}");
                    world.insert_resource(Settled(gate));
                },
            )
                .chain()
                .in_set(SettleGate)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

// Use the same gate entities, clock and state transition as the game. With
// no actors there is no clock drain to initialize them on the first frame.
#[test]
fn the_real_gate_and_bar_have_settled_before_movement_and_survive_update() {
    for profile in [Profile::Flat, Profile::A, Profile::B, Profile::City] {
        for closed in [false, true] {
            let mut app = App::new();
            let view = View::town(profile, closed);
            let lift = match profile {
                Profile::Flat => 0.0,
                Profile::A | Profile::B => 0.8,
                // Its ground is fitted to the millimetre, and no closer.
                Profile::City => {
                    let bottom = view.river.gate.bottom_y;
                    assert!((bottom - 0.8).abs() < 0.001, "{bottom}");
                    bottom
                }
            };
            let expected = lift + if closed { 3.25_f32 } else { 7.82_f32 };
            app.add_plugins(bevy::transform::TransformPlugin)
                .init_resource::<Time<Real>>()
                .init_resource::<gates::GateRuntime>()
                .add_message::<SoundscapeCue>()
                .add_systems(Startup, |mut commands: Commands| {
                    gates::spawn_gate_mechanisms(
                        &mut commands,
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                    );
                })
                .add_systems(Update, gates::animate_gate_mechanisms);
            view.install(&mut app);
            for _ in 0..2 {
                app.update();
                let first = app.world().resource::<Settled>().0;
                let actual = read_gate(app.world_mut());
                assert_eq!(first, actual);
                assert_eq!(actual.blocked, closed);
                assert_eq!(actual.bar_y, expected);
                assert_ne!(actual.river, actual.stone);
            }
        }
    }
}

// The whole of build_city around each profile, with the real houses, props,
// lines, doors and gate. Every seat it cannot find is a panic in there.
fn built(view: View) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::transform::TransformPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .init_asset::<crate::materials::WindowGlassMaterial>()
    .init_resource::<crate::controller::CollisionWorld>()
    .init_resource::<gates::GateRuntime>()
    .add_message::<SoundscapeCue>()
    .add_systems(Startup, super::build_city)
    .add_systems(Update, gates::animate_gate_mechanisms);
    view.install(&mut app);
    app.update();
    app
}

fn whole_city(profile: Profile, closed: bool) {
    let mut app = built(View::town(profile, closed));
    let first = app.world().resource::<Settled>().0;
    app.update();
    let now = read_gate(app.world_mut());
    assert_eq!(first, now);
    assert_eq!(now.blocked, closed);
    // Both fires stand equally high over the paving at their own gate.
    let world = app.world_mut();
    let fires = world
        .query::<(&Name, &Transform)>()
        .iter(world)
        .filter(|(name, _)| name.as_str().ends_with("Gate fire"))
        .map(|(name, at)| (name.to_string(), at.translation))
        .collect::<std::collections::BTreeMap<_, _>>();
    let view = world.resource::<View>();
    let [river, stone] = ["River Gate fire", "Stone Gate fire"].map(|name| fires[name]);
    let over = [
        river.y - view.river.gate.bottom_y,
        stone.y - view.ground(stone.xz()),
    ];
    assert!((over[0] - over[1]).abs() < 0.0001, "{over:?}");
    if profile == Profile::Flat {
        assert_eq!(river.y, stone.y);
    }
    eprintln!("M2_CITY {profile:?} closed={closed} gate={now:?} fires={fires:?}");
}

#[test]
fn the_whole_city_builds_on_the_flat_control() {
    whole_city(Profile::Flat, false);
}

#[test]
fn the_whole_city_builds_on_the_main_proposal() {
    whole_city(Profile::A, false);
}

#[test]
fn the_whole_city_builds_on_the_steep_comparison() {
    whole_city(Profile::B, true);
}

#[test]
fn the_whole_city_builds_on_its_terraces() {
    whole_city(Profile::City, false);
}

/// Everything with a name and a place of its own, in the order it was built.
fn places(profile: Profile) -> std::collections::BTreeMap<String, Vec<Vec3>> {
    let mut app = built(View::town(profile, false));
    let world = app.world_mut();
    let mut places = std::collections::BTreeMap::<_, Vec<_>>::new();
    let mut named = world.query_filtered::<(&Name, &Transform), Without<ChildOf>>();
    for (name, at) in named.iter(world) {
        places
            .entry(name.to_string())
            .or_default()
            .push(at.translation);
    }
    places
}

// The same builders with the whole town on the terrain. One thing is followed
// from each group of them. The picture host lists every mesh that stays behind.
#[test]
fn the_town_stands_on_the_terrain_with_an_unchanged_plan() {
    // A gallery between two heights has other pieces than a level one, and on
    // the level city the wharves bring their own strip of raised land. Both are
    // counted and measured where they are made.
    let shared = |mut places: std::collections::BTreeMap<String, Vec<Vec3>>| {
        places.retain(|name, _| {
            !name.starts_with("Street gallery") && !name.starts_with("Bed of the Serle")
        });
        places
    };
    let flat = shared(places(Profile::Flat));
    for profile in [Profile::A, Profile::B, Profile::City] {
        let raised = shared(places(profile));
        for (name, before) in &flat {
            // A terrace wall shuts the only kerb break in this part of the Cut.
            if profile == Profile::City && name == "The Cut kerb marking [-2,-1]" {
                assert!(!raised.contains_key(name), "{name}");
                continue;
            }
            let after = raised.get(name).unwrap_or_else(|| panic!("no {name}"));
            assert_eq!(before.len(), after.len(), "{name}");
            for (a, b) in before.iter().zip(after) {
                // The ropewalk's lines reach past their end posts along the
                // slope. That moves the middle of the end pieces 0.06 mm in B.
                let moved = a.xz().distance(b.xz());
                assert!(moved < 0.0002, "{name} moved {moved} m from {a} to {b}");
            }
        }
        for name in raised.keys().filter(|name| !flat.contains_key(*name)) {
            let walls = profile == Profile::City && name.starts_with("Terrace");
            assert!(walls || name.starts_with("House footings"), "{name} is new");
        }
        let view = View::town(profile, false);
        let on_ground = |at: Vec3| view.ground(at.xz());
        let on_house = |id: &'static str| {
            let lift = view.town_lift(id);
            move |_: Vec3| lift
        };
        let follow = |name: &str, lift: &dyn Fn(Vec3) -> f32| {
            for (a, b) in flat[name].iter().zip(&raised[name]) {
                let wanted = a.y + lift(*a);
                assert!(wanted > a.y + 0.5, "{name} says nothing here");
                assert!((b.y - wanted).abs() < 0.001, "{name}: {} not {wanted}", b.y);
            }
        };
        follow("Stone Gate fire", &on_ground);
        follow("River Gate fire", &|_| view.river.gate.bottom_y);
        follow("The Bellstand pillory", &on_ground);
        follow("Mill trestle", &on_ground);
        follow("The Scold headstock", &on_house("named_bellstand_tower"));
        follow("Pawnshop hoist load", &on_house("named_copp_shop"));
        follow("Eel Bridge fishing rod", &on_house("named_eel_bridge"));
        follow(
            "Blocked dry arch of the Old Sluice",
            &on_house("named_old_sluice"),
        );
        follow(
            "Mortared Ilvane Chapel door",
            &on_house("named_ilvane_chapel"),
        );
        eprintln!("M2_TOWN {profile:?} names={}", raised.len());
    }
}

fn clock_for(closed: bool) -> WorldClockState {
    clock_at(closed, None)
}

/// The trial's fixed clock, or another hour of the same day with the gate in
/// the same position. Only the light may differ.
pub(crate) fn clock_at(closed: bool, hour: Option<f64>) -> WorldClockState {
    let initial = if closed {
        Office::Watch
    } else {
        Office::HighWick
    };
    let source = WorldClock::new(3600., initial, 1, 0.05);
    let seconds = hour.map_or(0., |hour| {
        (hour / 24. - initial.start_fraction()) * source.seconds_per_day()
    });
    let now = source.at(seconds);
    assert_eq!(
        closed,
        matches!(
            now.office,
            Office::Snuffing | Office::Watch | Office::Kindling
        ),
        "{hour:?} moves the gate"
    );
    WorldClockState {
        present: true,
        day: now.day,
        fraction: now.fraction,
        brightness: source.brightness(seconds),
        weekday: now.weekday,
        office: now.office,
        ..default()
    }
}

pub(crate) fn barrier(closed: bool, gate: w::Barrier) -> (DynamicBarrier, Transform) {
    let clock = clock_for(closed);
    let mut app = App::new();
    app.insert_resource(clock)
        .init_resource::<Time<Real>>()
        .init_resource::<gates::GateRuntime>()
        .add_message::<SoundscapeCue>()
        .add_systems(
            Startup,
            (
                |mut commands: Commands| {
                    gates::spawn_gate_mechanisms(
                        &mut commands,
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                        &default(),
                    );
                },
                gates::animate_gate_mechanisms,
            )
                .chain(),
        );
    app.update();
    let world = app.world_mut();
    let (b, tx) = world
        .query::<(&DynamicBarrier, &Transform)>()
        .iter(world)
        .find(|(_, t)| t.translation.x == gate.x)
        .unwrap();
    let (barrier, mut pose) = (*b, *tx);
    pose.translation.y += gate.bottom_y;
    assert_eq!(barrier.active, closed);
    assert_eq!(pose.translation.to_array(), gate.center());
    assert_eq!(barrier.half_size.to_array(), gate.half_size());
    let bar = gate.bar.unwrap();
    let bar_y = world
        .query_filtered::<&Transform, With<gates::RiverGateBar>>()
        .single(world)
        .unwrap()
        .translation
        .y
        + gate.bottom_y;
    assert_eq!(bar_y, if closed { bar.locked_y } else { bar.raised_y });
    let leaves = world
        .query_filtered::<&Transform, With<gates::GateLeaf>>()
        .iter(world)
        .filter(|t| t.translation.x == gate.x)
        .map(|t| (t.rotation * Vec3::Z).x.abs())
        .collect::<Vec<_>>();
    assert_eq!(leaves.len(), 2);
    assert!(
        leaves
            .iter()
            .all(|s| if closed { *s == 0. } else { *s > 0.99999 })
    );
    eprintln!(
        "M2_RIVER day={} fraction={} office={:?} closed={closed} xyz={:?} bar={bar_y} leaves={leaves:?}",
        clock.day, clock.fraction, clock.office, pose.translation
    );
    (barrier, pose)
}
