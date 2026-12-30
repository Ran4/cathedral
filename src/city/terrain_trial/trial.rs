//! What the private picture host and the tests need around the city on either
//! terrain: its gate, a clock without an engine and the builders.
use super::{Profile, View, navigation, w};
use crate::{
    city::{gates, plan},
    controller::DynamicBarrier,
    smart_actors::WorldClockState,
    soundscape::SoundscapeCue,
};
use bevy::{prelude::*, transform::TransformSystems};
use cathedral_sim::{Office, WorldClock};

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
        let closed = self.closed;
        self.stand(app);
        settle(app, closed);
    }
}

/// Give the gate its position before anything moves, and the houses their register.
/// The game leaves both to its engine, and here there is none.
pub(crate) fn settle(app: &mut App, closed: bool) {
    let nav = navigation().with_rooms(cathedral_sim::rooms::ROOMS_JSON);
    let mut view = app.world_mut().resource_mut::<View>();
    view.closed = closed;
    view.nav = Some(nav.unwrap());
    app.insert_resource(clock_for(closed)).add_systems(
        PostStartup,
        (gates::animate_gate_mechanisms, |world: &mut World| {
            let gate = gates::trial::read(world, false);
            eprintln!("M2_INITIAL_GATE {gate:?}");
            world.insert_resource(Settled(gate));
        })
            .chain()
            .in_set(SettleGate)
            .after(gates::trial::place)
            .before(TransformSystems::Propagate),
    );
}

// Use the same gate entities, clock and state transition as the game. With
// no actors there is no clock drain to initialize them on the first frame.
#[test]
fn the_real_gate_and_bar_have_settled_before_movement_and_survive_update() {
    for profile in [Profile::Flat, Profile::City] {
        for closed in [false, true] {
            let mut app = App::new();
            let view = View::town(profile, closed);
            // The ground of the terraces is fitted to the millimetre, and no closer.
            let lift = view.river.gate.bottom_y;
            let wanted = if profile == Profile::Flat { 0. } else { 0.8 };
            assert!((lift - wanted).abs() < 0.001, "{lift}");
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
    .add_systems(Startup, crate::city::build_city)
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
fn the_whole_city_builds_on_its_terraces() {
    whole_city(Profile::City, false);
}

#[test]
fn the_whole_city_builds_on_its_terraces_behind_shut_gates() {
    whole_city(Profile::City, true);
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
    let raised = shared(places(Profile::City));
    let view = View::town(Profile::City, false);
    // A stall can have another place there, with its goods and its awning.
    let level = plan::load().fixtures;
    let mut terraced = level.clone();
    view.arrange(&mut terraced);
    let place = |at: Vec2| {
        let mut both = level.iter().zip(&terraced);
        let found = both.find(|(stall, _)| Vec2::from_array(stall.position) == at);
        found.map_or(at, |(_, stall)| Vec2::from_array(stall.position))
    };
    for (name, before) in &flat {
        // A terrace wall shuts the only kerb break in this part of the Cut.
        if name == "The Cut kerb marking [-2,-1]" {
            assert!(!raised.contains_key(name), "{name}");
            continue;
        }
        let after = raised.get(name).unwrap_or_else(|| panic!("no {name}"));
        assert_eq!(before.len(), after.len(), "{name}");
        for (a, b) in before.iter().zip(after) {
            // The ropewalk's lines reach past their end posts along the
            // slope. That moves the middle of the end pieces a hair.
            let moved = place(a.xz()).distance(b.xz());
            assert!(moved < 0.0002, "{name} moved {moved} m from {a} to {b}");
        }
    }
    // The glaziers have hung their lights on a wall that only this city has (`YARDS` in `fronts.rs`). In the
    // other they would hang in the air.
    const HUNG: &str = "Front of the wall under the Dawn Bearer: ";
    let mut hung = 0;
    for name in raised.keys().filter(|name| !flat.contains_key(*name)) {
        let walls = name.starts_with("Terrace");
        let lights = name.starts_with(HUNG);
        hung += usize::from(lights);
        assert!(
            walls || lights || name.starts_with("House footings"),
            "{name} is new"
        );
    }
    // Near by and far away, each in some materials. All of it is new here.
    assert!(hung > 6, "{hung}");
    assert!(!flat.keys().any(|name| name.starts_with(HUNG)));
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
    // The gatehouse stands on the street before it, not on the floor of its house.
    let gate = view.ground(Vec2::new(-213.5, -405.95));
    follow("Old Sluice walls", &|_| gate);
    follow("Ilvane ashlar", &on_house("named_ilvane_chapel"));
    follow("Ilvane candle", &on_house("named_anchorhold"));
    follow("Tally Bridge walls", &on_house("named_tally_bridge"));
    follow("Bellstand ashlar", &on_house("named_bellstand_tower"));
    follow("Tallage balance mechanism", &on_house("named_tally_bridge"));
    eprintln!("M2_TOWN City names={}", raised.len());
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
