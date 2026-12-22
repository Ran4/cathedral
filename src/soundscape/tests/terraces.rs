//! The sounds with a place of their own, in the city that climbs from the river and
//! in the level one. No AudioPlugin and no sim.

use super::*;
use crate::ground::City;
use bevy::ecs::system::RunSystemOnce;
use std::time::Duration;

/// Squares and gates of the design, with the height of their ground.
const PLACES: [(Vec3, f32); 6] = [
    (RIVER_GATE, 0.8),
    (STONE_GATE, 11.0),
    (TALLAGE_WEIGHBEAM, 13.0),
    (WICKMARKET, 14.0),
    (SCOLD_TOWER, 21.0),
    (NORTH_TOWER_NESTS, 30.0),
];

fn world(city: City) -> World {
    let mut world = World::new();
    world.insert_resource(Ground::of(city));
    world
}

fn there_and_back(land: Land) -> [[Vec3; 2]; PLACES.len()] {
    PLACES.map(|(place, _)| {
        let over = land.over(place);
        [over, land.level(over)]
    })
}

#[test]
fn a_fixed_sound_is_over_the_street_of_its_city() {
    let level = world(City::Level).run_system_once(there_and_back).unwrap();
    // A host that has said nothing about its city has the level one.
    let silent = World::new().run_system_once(there_and_back).unwrap();
    let high = world(City::Terraces)
        .run_system_once(there_and_back)
        .unwrap();
    for (i, (place, ground)) in PLACES.into_iter().enumerate() {
        assert_eq!(level[i], [place; 2]);
        assert_eq!(silent[i], [place; 2]);
        let [over, back] = high[i];
        assert!((over.y - place.y - ground).abs() < 0.1, "{place}: {over}");
        assert_eq!(over.xz(), place.xz());
        assert!(back.distance(place) < 0.0001, "{place}: {back}");
    }
}

/// The bell that is heard and the one that the sim is told of hang in one place, and
/// the sim gets the old height of it back.
#[test]
fn a_bell_rings_in_the_sim_from_where_it_is_heard() {
    fn knell(land: Land) -> (Vec3, BridgeCommand) {
        let pattern = BellPattern::NameKnell { years: 3 };
        let plan = pattern.hung(&land);
        (plan.position, bell_bridge_command(pattern, &plan).unwrap())
    }
    for city in [City::Level, City::Terraces] {
        let (heard, command) = world(city).run_system_once(knell).unwrap();
        let BridgeCommand::Knell { at, .. } = command else {
            panic!("{command:?}");
        };
        assert_eq!(at, Position::try_from_vec3(heard).unwrap());
        let told = Ground::of(city).lower(heard.as_dvec3()).as_vec3();
        assert!(told.distance(SMALLVOICE_TOWER) < 0.0001, "{city:?}: {told}");
        assert_eq!(heard == SMALLVOICE_TOWER, city == City::Level);
    }
}

/// The bees reach twelve metres. The honey stall is on ground at fourteen.
#[test]
fn the_bees_are_at_the_honey_stall_and_not_under_it() {
    const BEES: u64 = 33;
    let clock = cathedral_sim::WorldClock::new(3600.0, Office::HighWick, 2, 0.05);
    let noon = clock.at(0.0);
    let bees = |city: City, listener: Vec3| {
        let handles = ALL_SOUNDS.map(|sound| (sound, Handle::default()));
        let mut app = App::new();
        app.insert_resource(Ground::of(city))
            .insert_resource(SoundscapeAssets(HashMap::from(handles)))
            .insert_resource(WorldClockState {
                present: true,
                day: noon.day,
                office: noon.office,
                fraction: noon.fraction,
                weekday: noon.weekday,
                brightness: clock.brightness(0.0),
                ..default()
            })
            .init_resource::<Time>()
            .init_resource::<AudioActivity>()
            .init_resource::<CartSoundState>()
            .init_resource::<WellSoundState>()
            .init_resource::<WorkSoundState>()
            .init_resource::<UrbanNatureState>()
            .add_systems(Update, update_virtualized_loops);
        app.world_mut().spawn((
            PlayerController::default(),
            Transform::from_translation(listener),
        ));
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(100));
        app.update();
        let world = app.world_mut();
        let mut loops = world.query::<(&PlayingSoundscapeLoop, &Transform)>();
        let mut bees = loops.iter(world).filter(|(sound, _)| sound.key == BEES);
        bees.next().map(|(_, at)| at.translation)
    };
    let before = HONEY_STALL.with_y(0.91) + Vec3::X * 2.0;
    let up = Ground::of(City::Terraces).over(before);
    assert_eq!(bees(City::Level, before), Some(HONEY_STALL));
    let found = bees(City::Terraces, up).expect("the bees at the stall");
    assert!((found.y - HONEY_STALL.y - 14.0).abs() < 0.1, "{found}");
    // Where they were, nobody hears them any more.
    assert_eq!(bees(City::Terraces, before), None);
    assert_eq!(bees(City::Level, up), None);
}
