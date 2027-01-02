use std::time::Duration;

use bevy::{
    asset::AssetPlugin, input::mouse::AccumulatedMouseMotion, mesh::VertexAttributeValues,
    time::TimeUpdateStrategy, window::CursorOptions,
};
use cathedral_sim::{ActorId as SimActorId, Office, Weekday, player_lantern::LightGiven};
use crossbeam_channel::Receiver;

use super::*;
use crate::controller::look_for_tests;

const FRAME: f32 = 0.05;

struct Street {
    app: App,
    told: Receiver<BridgeCommand>,
}

fn at(hour: f64, brightness: f64) -> WorldClockState {
    WorldClockState {
        present: true,
        day: 2,
        fraction: hour / 24.0,
        office: Office::Lamplight,
        weekday: Weekday::Bellday,
        brightness,
        scale: 1.0,
        seconds_per_day: 3600.0,
    }
}

impl Street {
    /// At night, with the player in an open street at the origin of the plan, looking to +Z.
    fn new() -> Self {
        let (sender, told) = crossbeam_channel::unbounded();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<Font>()
            .init_asset::<StandardMaterial>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                FRAME,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<MapState>()
            .init_resource::<CollisionWorld>()
            .init_resource::<SmoothedWeather>()
            .init_resource::<SmartActorHudState>()
            .insert_resource(at(22.0, 0.05))
            .insert_resource(SmartActorRuntime::ready_for_tests())
            .insert_resource(BridgeHandle::new(sender, "/tmp".into()))
            .add_systems(Update, crate::map::toggle_map)
            .add_plugins(LanternPlugin);
        look_for_tests(&mut app);
        let cursor = CursorOptions {
            grab_mode: CursorGrabMode::Locked,
            ..default()
        };
        app.world_mut()
            .spawn((PrimaryWindow, Window::default(), cursor));
        let player = (
            PlayerController::moving_at(Vec3::ZERO),
            Transform::from_xyz(0.0, 0.91, 0.0),
        );
        let player = app.world_mut().spawn((player, Visibility::default())).id();
        app.world_mut().spawn((
            PlayerCamera,
            Transform::from_xyz(0.0, crate::controller::EYE_OFFSET, 0.0),
            Visibility::default(),
            ChildOf(player),
        ));
        app.update();
        Self { app, told }
    }

    fn seconds(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME).round() as u32 {
            self.app.update();
            self.keys().clear();
        }
    }

    fn keys(&mut self) -> Mut<'_, ButtonInput<KeyCode>> {
        self.app.world_mut().resource_mut()
    }

    fn hold(&mut self, key: KeyCode, seconds: f32) {
        self.keys().press(key);
        self.seconds(seconds);
        self.keys().release(key);
        self.seconds(FRAME);
    }

    fn tap(&mut self) {
        self.hold(KEY, 2.0 * FRAME);
    }

    fn lantern(&self) -> &Lantern {
        self.app.world().resource()
    }

    fn picture(&self) -> &Picture {
        self.app.world().resource()
    }

    fn words(&mut self) -> String {
        let world = self.app.world_mut();
        let mut words = world.query_filtered::<&Text, With<LanternHint>>();
        words.single(world).unwrap().0.clone()
    }

    fn toast(&self) -> String {
        let hud: &SmartActorHudState = self.app.world().resource();
        hud.toast_for_tests().unwrap_or_default().to_string()
    }

    fn told(&self) -> Vec<LanternAct> {
        self.told
            .try_iter()
            .filter_map(|told| match told {
                BridgeCommand::PlayerLantern(act) => Some(act),
                _ => None,
            })
            .collect()
    }

    fn player(&mut self) -> (Mut<'_, PlayerController>, Mut<'_, Transform>) {
        let world = self.app.world_mut();
        let mut players = world.query::<(&mut PlayerController, &mut Transform)>();
        players.single_mut(world).unwrap()
    }

    /// A street lamp or a fire.
    fn lamp(&mut self, at: Vec3, colour: Color, intensity: f32) -> Entity {
        let light = PointLight {
            color: colour,
            intensity,
            ..default()
        };
        let place = Transform::from_translation(at);
        let places = (
            place,
            GlobalTransform::from(place),
            InheritedVisibility::VISIBLE,
        );
        self.app.world_mut().spawn((light, places)).id()
    }

    fn brazier(&mut self) -> Entity {
        self.lamp(
            Vec3::new(0.9, 1.0, -1.2),
            Color::srgb(1.0, 0.6, 0.25),
            1.0e6,
        )
    }

    /// In the hand and burning.
    fn with_the_lantern_lit() -> Self {
        let mut street = Self::new();
        street.app.world_mut().write_message(LanternOrder::Lit);
        street.seconds(3.0);
        assert!(street.lantern().is_lit());
        assert_eq!(street.lantern().place, Place::Hand);
        street.told();
        street
    }

    fn says(&mut self, view: LanternView) {
        self.app.insert_resource(LanternNews(view));
        self.seconds(FRAME);
    }
}

#[test]
fn q_takes_it_up_lights_it_at_a_fire_and_sets_it_down() {
    let mut street = Street::new();
    assert_eq!(street.picture().place, Where::Away);
    street.tap();
    street.seconds(1.0);
    assert_eq!(street.lantern().place, Place::Hand);
    assert!(matches!(street.picture().place, Where::Held { up, .. } if up == 1.0));
    assert!(!street.lantern().is_lit(), "there is no fire here");
    assert!(street.words().contains("ask somebody for a light"));

    let fire = street.brazier();
    street.seconds(2.0 * FRAME);
    assert_eq!(street.words(), "Q  light the lantern");
    street.tap();
    street.seconds(3.0);
    assert!(street.lantern().is_lit());
    assert!(street.picture().power > 0.7);
    street.app.world_mut().despawn(fire);

    street.tap();
    street.seconds(1.0);
    let Place::Standing { at, .. } = street.lantern().place else {
        panic!("{:?}", street.lantern().place);
    };
    // Before the feet, on the street, and it burns on.
    assert!(
        at.z > 0.6 && at.x.abs() < 0.4 && at.y.abs() < 1.0e-3,
        "{at}"
    );
    assert!(street.lantern().is_lit());
    assert!(matches!(
        street.picture().place,
        Where::Loose { settled: 1.0, .. }
    ));
    assert_eq!(street.words(), "Q  take up the lantern");

    street.tap();
    street.seconds(1.0);
    assert_eq!(street.lantern().place, Place::Hand);
    assert!(matches!(street.picture().place, Where::Held { .. }));
    let told = street.told();
    assert!(
        matches!(
            told[..],
            [
                LanternAct::TakeUp,
                LanternAct::Kindle,
                LanternAct::SetDown { .. },
                LanternAct::TakeUp
            ]
        ),
        "{told:?}"
    );
}

#[test]
fn q_held_down_blows_it_out_and_hangs_it_at_the_belt() {
    let mut street = Street::with_the_lantern_lit();
    street.hold(KEY, HOLD_SECONDS + 3.0 * FRAME);
    assert!(!street.lantern().is_lit());
    street.seconds(1.5);
    assert_eq!(street.picture().place, Where::Away);
    assert_eq!(street.told(), [LanternAct::PutAway]);

    // So is one that stands beside the player.
    let mut street = Street::with_the_lantern_lit();
    street.tap();
    street.hold(KEY, HOLD_SECONDS + 3.0 * FRAME);
    street.seconds(1.5);
    assert_eq!(street.lantern().place, Place::Belt);
    assert_eq!(street.picture().place, Where::Away);
}

#[test]
fn only_what_burns_within_reach_is_a_fire() {
    let warm = Color::srgb(1.0, 0.72, 0.42);
    let near = Vec3::new(0.5, 2.0, -1.0);
    for (at, colour, intensity, lights) in [
        (near, warm, 1.0e6, true),
        (near * 4.0, warm, 1.0e6, false),
        // The moon, and a lantern that was put out at nine.
        (near, Color::srgb(0.7, 0.85, 1.0), 1.0e6, false),
        (near, warm, 0.0, false),
    ] {
        let mut street = Street::new();
        street.tap();
        street.lamp(at, colour, intensity);
        street.tap();
        assert_eq!(
            street.lantern().is_lit(),
            lights,
            "{at} {colour:?} {intensity}"
        );
    }
}

/// The hearth of the Hungry Ox is a fire to all in the room, but not to the lodger over their heads, who
/// has to have a candle that burns.
#[test]
fn nobody_lights_it_through_the_floor_of_the_loft() {
    let candle = Color::srgb(1.0, 0.72, 0.42);
    for (high, has_candle, lights) in [
        (0.91, false, true),
        (4.81, false, false),
        (4.81, true, true),
    ] {
        let mut street = Street::new();
        street.player().1.translation = Vec3::new(-230.54, high, -331.28);
        street.tap();
        if has_candle {
            street.lamp(Vec3::new(-230.0, high, -331.0), candle, 1.0e6);
        }
        street.seconds(FRAME);
        street.tap();
        assert_eq!(street.lantern().is_lit(), lights, "{high} {has_candle}");
    }
}

/// The player's own flame, and those that people carry, are not for taking.
#[test]
fn a_lantern_in_a_hand_is_no_fire() {
    let mut street = Street::new();
    street.tap();
    let lamp = street.brazier();
    street.app.world_mut().entity_mut(lamp).insert(CarriedLight);
    street.tap();
    assert!(!street.lantern().is_lit());
    assert!(matches!(street.lantern().place, Place::Standing { .. }));
}

#[test]
fn a_run_puts_it_out_and_a_walk_does_not() {
    let mut street = Street::with_the_lantern_lit();
    *street.player().0 = PlayerController::moving_at(Vec3::X * 8.0);
    street.seconds(20.0);
    assert!(street.lantern().is_lit());
    *street.player().0 = PlayerController::moving_at(Vec3::X * 12.0);
    street.seconds(3.0);
    assert!(street.lantern().is_lit(), "there is time to slow down");
    assert!(street.picture().power < 0.75, "{}", street.picture().power);
    street.seconds(4.0);
    assert!(!street.lantern().is_lit());
    assert_eq!(street.told(), [LanternAct::GoOut]);
    assert!(street.words().contains("The lantern is out"));
}

#[test]
fn a_storm_puts_it_out_and_a_shower_does_not() {
    for (gust, lives) in [(0.08, true), (0.45, true), (1.0, false)] {
        let mut street = Street::with_the_lantern_lit();
        let mut weather = street.app.world_mut().resource_mut::<SmoothedWeather>();
        weather.gust = gust;
        weather.precipitation = 0.8;
        street.seconds(60.0);
        assert_eq!(street.lantern().is_lit(), lives, "{gust}");
    }
}

/// The map takes both hands. The lantern stands at one's feet meanwhile, and comes up again after it.
#[test]
fn the_map_has_the_hands_and_gives_them_back() {
    let mut street = Street::with_the_lantern_lit();
    street.hold(KeyCode::KeyM, FRAME);
    street.seconds(1.0);
    let Place::Standing { at, .. } = street.lantern().place else {
        panic!("{:?}", street.lantern().place);
    };
    assert!(at.x > 0.2 && at.xz().length() < 0.9, "{at}");
    assert!(street.lantern().is_lit());
    street.tap();
    assert!(matches!(street.lantern().place, Place::Standing { .. }));
    street.hold(KeyCode::KeyM, FRAME);
    street.seconds(1.0);
    assert_eq!(street.lantern().place, Place::Hand);

    // Whoever walks off with the map leaves it behind.
    street.hold(KeyCode::KeyM, FRAME);
    street.player().1.translation.x += 30.0;
    street.hold(KeyCode::KeyM, FRAME);
    street.seconds(1.0);
    assert!(matches!(street.lantern().place, Place::Standing { .. }));
}

/// Where there is room for nothing else it stands between one's own feet, and the engine knows of it: a
/// save has it there, and so has whoever asks where it is.
#[test]
fn the_engine_is_told_also_where_there_is_hardly_room() {
    let mut street = Street::with_the_lantern_lit();
    let mut walls = street.app.world_mut().resource_mut::<CollisionWorld>();
    for (low, high) in [
        ([-0.4, -0.4], [-0.25, 0.4]),
        ([0.25, -0.4], [0.4, 0.4]),
        ([-0.4, -0.4], [0.4, -0.25]),
        ([-0.4, 0.25], [0.4, 0.4]),
    ] {
        let [low, high] = [(low, 0.0), (high, 3.0)].map(|([x, z], y)| Vec3::new(x, y, z));
        walls.add_box(low, high);
    }
    street.hold(KeyCode::KeyM, FRAME);
    street.seconds(1.0);
    let Place::Standing { at, .. } = street.lantern().place else {
        panic!("{:?}", street.lantern().place);
    };
    assert!(at.xz().length() < 0.1, "{at}");
    let told = street.told();
    let [LanternAct::SetDown { at, .. }] = told[..] else {
        panic!("{told:?}");
    };
    assert!(at.x.abs() < 0.1 && at.z.abs() < 0.1, "{at:?}");
}

/// Whoever lies down sets the lantern beside the bed, where it burns on, and has it in the hand again
/// when they get up. In the morning, when the city is told anew, it stands where it stood.
#[test]
fn the_lantern_stands_by_the_bed_of_whoever_lies_down() {
    let mut street = Street::with_the_lantern_lit();
    street.app.insert_resource(Sleep::in_bed());
    street.seconds(1.0);
    let Place::Standing { at, .. } = street.lantern().place else {
        panic!("{:?}", street.lantern().place);
    };
    assert!(at.xz().length() < 0.9 && street.lantern().is_lit(), "{at}");
    street.tap();
    assert!(matches!(street.lantern().place, Place::Standing { .. }));
    street.app.insert_resource(Sleep::default());
    street.seconds(1.0);
    assert_eq!(street.lantern().place, Place::Hand);

    street.app.insert_resource(Sleep::in_bed());
    street.seconds(1.0);
    street.app.world_mut().write_message(WorldLoaded);
    street.app.insert_resource(Sleep::default());
    street.seconds(1.0);
    assert_ne!(street.lantern().place, Place::Hand);
}

/// The game scratched in the stone by the Cut takes the other hand. The lantern stands beside it for the
/// light, never among the men, and comes along when its owner goes.
#[test]
fn the_game_on_the_stone_has_a_hand_and_the_lantern_stands_beside() {
    use cathedral_sim::merels::{Point, STAND_XZ, STONE_XZ};
    let stone = Vec2::new(STONE_XZ[0] as f32, STONE_XZ[1] as f32);
    let play = |street: &mut Street, hand: MerelsHand| {
        street.app.insert_resource(hand);
        street.seconds(FRAME);
    };
    let standing = |street: &Street| match street.lantern().place {
        Place::Standing { at, .. } => at,
        other => panic!("{other:?}"),
    };
    let mut street = Street::with_the_lantern_lit();
    let feet = [
        (STAND_XZ[0] as f32, stone.y, 90.0_f32),
        // Right over it, as a script hangs there.
        (stone.x + 0.1, stone.y, 90.0),
        (stone.x + 0.1, stone.y, 0.0),
        (stone.x - 0.5, stone.y - 0.4, 200.0),
    ];
    for (x, z, yaw) in feet {
        let here = Vec2::new(x, z);
        let (mut controller, mut body) = street.player();
        controller.set_yaw_for_tests(yaw.to_radians());
        (body.translation.x, body.translation.z) = (x, z);
        street.seconds(FRAME);
        assert_eq!(street.lantern().place, Place::Hand);
        // Looking is not playing.
        play(&mut street, MerelsHand::default());
        assert_eq!(street.lantern().place, Place::Hand);

        play(&mut street, MerelsHand::that_holds(Point::D6));
        let at = standing(&street).xz();
        let off = (at - stone).abs();
        assert!(at.distance(here) < 0.8, "{at} {here}");
        assert!(off.x > 0.3 || off.y > 0.48, "{at} is on the stone");
        assert!(street.lantern().is_lit());
        // Q does not take it while a man is held.
        street.tap();
        play(&mut street, MerelsHand::default());
        street.seconds(1.0);
        assert_eq!(standing(&street).xz(), at);
        assert_eq!(street.words(), "");

        street.player().1.translation.x += 0.4;
        street.seconds(FRAME);
        standing(&street);
        street.player().1.translation.x += 1.2;
        street.seconds(1.0);
        assert_eq!(street.lantern().place, Place::Hand);
        assert!(street.lantern().is_lit());
    }

    // With Q it is taken up, and is the player's again, and one that they set down themselves stays.
    play(&mut street, MerelsHand::that_holds(Point::D6));
    play(&mut street, MerelsHand::default());
    street.tap();
    street.seconds(1.0);
    assert_eq!(street.lantern().place, Place::Hand);
    street.tap();
    play(&mut street, MerelsHand::that_holds(Point::D6));
    play(&mut street, MerelsHand::default());
    street.player().1.translation.x += 1.6;
    street.seconds(1.0);
    standing(&street);
}

/// Nor does Q set it down on the stone for somebody who looks at the men.
#[test]
fn q_does_not_set_it_among_the_men() {
    use cathedral_sim::merels::STONE_XZ;
    let mut street = Street::with_the_lantern_lit();
    let stone = Vec2::new(STONE_XZ[0] as f32, STONE_XZ[1] as f32);
    let (mut controller, mut body) = street.player();
    controller.set_yaw_for_tests(90.0_f32.to_radians());
    (body.translation.x, body.translation.z) = (stone.x + 0.85, stone.y);
    street.seconds(FRAME);
    street.tap();
    let Place::Standing { at, .. } = street.lantern().place else {
        panic!("{:?}", street.lantern().place);
    };
    let off = (at.xz() - stone).abs();
    assert!(off.x > 0.3 || off.y > 0.48, "{at}");
}

#[test]
fn one_that_stands_elsewhere_says_where_it_is() {
    let mut street = Street::with_the_lantern_lit();
    street.tap();
    street.player().1.translation.x += 61.0;
    street.seconds(FRAME);
    assert_eq!(street.words(), "");
    street.tap();
    assert!(matches!(street.lantern().place, Place::Standing { .. }));
    let standing = LanternPlace::Standing {
        at: cathedral_sim::Vec3::new(0.0, 0.0, 0.0),
        yaw: 0.0,
        since: 2.9,
    };
    let sent = street.lantern().sent;
    street.says(LanternView {
        place: standing,
        lit: true,
        by: "The Bellstand".into(),
        acts: sent,
        ..default()
    });
    assert_eq!(
        street.toast(),
        "Your lantern stands by The Bellstand, 60 m off"
    );
    assert!(street.lantern().is_lit());

    // In the morning somebody has sent it after the player.
    street.tap();
    let sent = street.lantern().sent;
    street.says(LanternView {
        place: LanternPlace::Hand,
        acts: sent,
        ..default()
    });
    street.seconds(1.0);
    assert!(matches!(street.picture().place, Where::Held { .. }));
    assert!(!street.lantern().is_lit());
}

#[test]
fn a_light_that_is_given_is_shown_and_an_old_word_is_not_heeded() {
    let mut street = Street::new();
    street.tap();
    let gift = |number| LanternView {
        place: LanternPlace::Hand,
        lit: true,
        gift: Some(LightGiven {
            actor_id: SimActorId::from_raw("k0fb1"),
            who: "the woman in the grey hood".into(),
            number,
        }),
        acts: 1,
        ..default()
    };
    street.says(gift(1));
    assert!(street.lantern().is_lit());
    assert_eq!(
        street.toast(),
        "The woman in the grey hood gives you a light"
    );

    // It goes out before the engine has heard of that.
    street.app.world_mut().write_message(LanternOrder::Out);
    street.seconds(FRAME);
    street.says(LanternView {
        by: "late".into(),
        ..gift(1)
    });
    assert!(!street.lantern().is_lit());
}

#[test]
fn a_city_that_is_loaded_has_its_own_lantern() {
    let mut street = Street::with_the_lantern_lit();
    let stands = LanternPlace::Standing {
        at: cathedral_sim::Vec3::new(3.0, WALK_Y, 4.0),
        yaw: 0.5,
        since: 2.0,
    };
    street.app.world_mut().write_message(WorldLoaded);
    street.says(LanternView {
        place: stands,
        lit: true,
        ..default()
    });
    let Place::Standing { at, .. } = street.lantern().place else {
        panic!("{:?}", street.lantern().place);
    };
    assert_eq!(at, Vec3::new(3.0, 0.0, 4.0));
    assert!(matches!(street.picture().place, Where::Loose { settled, .. } if settled == 1.0));
    assert!(street.picture().power > 0.7, "it burnt before the save");
    assert_eq!(street.lantern().sent, 0);
}

/// By day it costs nothing, for its light is not there.
#[test]
fn the_sun_outshines_it() {
    let mut street = Street::with_the_lantern_lit();
    let bright = |street: &mut Street| {
        let world = street.app.world_mut();
        let mut lights = world.query_filtered::<(&PointLight, &Visibility), With<OwnLight>>();
        let lights = lights.iter(world);
        let seen = lights.filter(|(_, seen)| **seen != Visibility::Hidden);
        seen.map(|(light, _)| light.intensity).sum::<f32>()
    };
    assert!(bright(&mut street) > 1.0e6);
    let burning = |street: &mut Street| {
        let world = street.app.world_mut();
        let mut lights = world.query_filtered::<&Visibility, With<OwnLight>>();
        let lights = lights.iter(world);
        lights.filter(|seen| **seen != Visibility::Hidden).count()
    };
    assert!(burning(&mut street) > 0);
    street.app.insert_resource(at(12.0, 1.0));
    street.seconds(8.0);
    assert_eq!(bright(&mut street), 0.0);
    assert!(street.lantern().is_lit());
    // A lamp of no light would have its six shadow maps drawn all the same.
    assert_eq!(burning(&mut street), 0);
    street.app.insert_resource(at(22.0, 0.05));
    street.seconds(8.0);
    assert!(bright(&mut street) > 1.0e6);
}

fn room(walls: impl FnOnce(&mut CollisionWorld)) -> CollisionWorld {
    let mut world = CollisionWorld::default();
    walls(&mut world);
    world
}

#[test]
fn it_is_set_on_a_table_and_never_through_a_wall() {
    let land = Ground::default();
    let ahead = Vec3::new(0.0, 0.0, -0.9);
    let on = |walls: &CollisionWorld| ground_ahead(&land, Some(walls), Vec3::ZERO, ahead);
    assert_eq!(on(&CollisionWorld::default()), Some(ahead));
    let table = room(|w| w.add_box(Vec3::new(-1.0, 0.0, -1.5), Vec3::new(1.0, 0.75, -0.6)));
    let top = on(&table).unwrap();
    assert!((top.y - 0.75).abs() < 0.01, "{top}");
    let wall = room(|w| w.add_box(Vec3::new(-1.0, 0.0, -0.9), Vec3::new(1.0, 3.0, -0.6)));
    assert_eq!(on(&wall), None);
    // Up in a house, where the street lies four metres below.
    let floor = Vec3::Y * 4.0;
    let up = ground_ahead(&land, None, floor, ahead).unwrap();
    assert!((up.y - 4.0).abs() < 0.01, "{up}");
}

/// In the city that climbs, on its own streets, stairs and terraces, and the same after a save.
#[test]
fn it_stands_on_the_streets_of_the_city_that_climbs() {
    let mut app = crate::city::built_terraces();
    app.update();
    let land = &Ground::of(crate::ground::City::Terraces);
    let walls: &CollisionWorld = app.world().resource();
    let mut wrong = Vec::new();
    // Up from the Wickmarket by the great stair, a lane, the Cut, and the yard of the Stone House.
    let stair = (0..30).map(|k| Vec2::new(2.0, 245.0 - 5.0 * k as f32));
    let others = [
        (-17.4, 262.0),
        (-126.3, -306.0),
        (-215.5, -166.0),
        (44.5, -207.2),
        (-38.0, 108.0),
    ];
    let (mut tried, mut stands, mut heights) = (0, 0, Vec::new());
    for plan in stair.chain(others.map(Vec2::from)) {
        let feet = plan.extend(land.y(plan)).xzy();
        if walls.contains_point(feet + Vec3::Y * 0.9) {
            continue;
        }
        heights.push(feet.y);
        for quarter in 0..8 {
            let way = Quat::from_rotation_y(quarter as f32 * 0.785) * Vec3::NEG_Z;
            tried += 1;
            let Some(at) = [0.95, 0.72, 0.48]
                .into_iter()
                .find_map(|far| ground_ahead(land, Some(walls), feet, way * far))
            else {
                continue;
            };
            stands += 1;
            let ground = land.tread(at.xz()).unwrap_or_else(|| land.y(at.xz()));
            let solid = walls.nearest_ray_hit(at + Vec3::Y * 0.02, Vec3::NEG_Y, 0.06);
            if (at.y - ground).abs() > 0.02 && solid.is_none() {
                wrong.push(format!("{at} hangs over {ground}, from {feet}"));
            }
            if walls.contains_point(at + Vec3::Y * 0.1) {
                wrong.push(format!("{at} is in a wall, from {feet}"));
            }
            let again = off_the_plan(land, Some(walls), on_the_plan(land, at));
            if again.distance(at) > 0.02 {
                wrong.push(format!("{at} comes back as {again}"));
            }
        }
    }
    let low = heights.iter().copied().fold(f32::MAX, f32::min);
    let high = heights.iter().copied().fold(f32::MIN, f32::max);
    assert!(wrong.is_empty(), "{} of {stands}: {wrong:#?}", wrong.len());
    assert!(high - low > 15.0, "from {low} to {high}");
    assert!(stands * 10 > tried * 9, "{stands} of {tried}");
}

/// Nothing that is held goes into a wall, however near the player stands and wherever they look, and the
/// light stays on their side of it.
#[test]
fn what_is_held_goes_into_no_wall() {
    let corners = |mesh: Mesh| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => {
            at.iter().map(|&at| Vec3::from(at)).collect::<Vec<_>>()
        }
        _ => panic!("a mesh without corners"),
    };
    let (frame, hand) = (corners(rig::frame_mesh()), corners(rig::hand_mesh()));
    for pitch in [-1.5, -1.0, -0.4, 0.0, 0.4, 1.0, 1.5_f32] {
        let held = rig::held(pitch, Quat::from_rotation_x(0.3), 1.0, Vec3::ZERO);
        let all = (frame.iter().map(|&at| held.lantern.transform_point(at)))
            .chain(hand.iter().map(|&at| held.hand.transform_point(at)));
        for at in all {
            let far = (at * rig::SCALE).xz().length();
            assert!(far < 0.345, "{pitch}: {far} m from the eye");
        }
        let camera = rig::before_the_camera(held.lantern, pitch);
        assert!((camera.translation * rig::SCALE).z < -0.10, "{pitch}");
    }
    let wall = room(|w| w.add_box(Vec3::new(-9.0, 0.0, -1.35), Vec3::new(9.0, 5.0, -0.35)));
    let picture = Picture {
        place: Where::Held {
            lean: Quat::IDENTITY,
            up: 1.0,
            sway: Vec3::ZERO,
        },
        eye: Vec3::Y * 1.56,
        ..default()
    };
    let (reach, _) = walls_about(&wall, picture.eye, picture.wick().unwrap());
    let light = Picture { reach, ..picture }.light_at().unwrap();
    assert!(light.z > -0.345 && light.z < -0.25, "{light}");
}

/// The hand is shut round the grip, and the grip is in it.
#[test]
fn the_hand_holds_the_grip() {
    let held = rig::held(0.0, Quat::IDENTITY, 1.0, Vec3::ZERO);
    let hand = rig::hand_mesh();
    let Some(VertexAttributeValues::Float32x3(at)) = hand.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("a hand without corners");
    };
    let into = held.lantern.to_matrix().inverse() * held.hand.to_matrix();
    let (mut round, mut inside) = ([false; 4], 0);
    for &corner in at {
        let p = into.transform_point3(corner.into());
        // The grip is a leather roll 12 mm thick along X.
        let off = p.yz().length();
        if p.x.abs() < 0.040 && off < 0.032 {
            round[usize::from(p.y > 0.0) * 2 + usize::from(p.z > 0.0)] = true;
            inside += usize::from(off < 0.006);
        }
    }
    assert!(
        round.iter().filter(|there| **there).count() >= 3,
        "{round:?}"
    );
    assert!(
        inside * 50 < at.len(),
        "{inside} corners are in the leather"
    );
}

/// Whoever one talks to has a face, and no white patch. Nobody else narrows the eye, and who walks by
/// does it little by little.
#[test]
fn the_light_is_right_for_the_face_that_one_looks_at() {
    let mut street = Street::new();
    street.app.world_mut().write_message(LanternOrder::Lit);
    street.seconds(4.0);
    assert!(street.picture().face > 0.99);
    let looks = Quat::from_rotation_y(street.picture().yaw) * Vec3::NEG_Z;
    let aside = Vec3::new(-looks.z, 0.0, looks.x);
    let body = |at: Vec3| Transform::from_translation(at.with_y(0.91));
    let one = street
        .app
        .world_mut()
        .spawn((ActorView, body(looks * 9.0)))
        .id();
    // What falls on the face, in lux, with a flame at its best.
    let falls = |street: &mut Street, at: Vec3| {
        *street.app.world_mut().get_mut::<Transform>(one).unwrap() = body(at);
        street.seconds(3.0);
        let picture = street.picture();
        let far = (body(at).translation + Vec3::Y * FACE_Y_M).distance(picture.light_at().unwrap());
        let light = rig::LUMENS * picture.face / (4.0 * std::f32::consts::PI * far * far);
        (picture.face, light)
    };
    // There it is as it was, and right.
    let (face, right) = falls(&mut street, looks * 2.6);
    assert!(face > 0.99, "{face}");
    for metres in [1.2, 1.6, 2.0] {
        let (face, light) = falls(&mut street, looks * metres);
        println!("{metres} m: {face:.2}, {light:.0} lux, and {right:.0} at 2.6 m");
        assert!(light < 2.1 * right, "{metres} m: {light}");
        assert!(light > right, "{metres} m: {light}");
    }
    for elsewhere in [looks * -1.5, aside * 1.5, aside * -1.5] {
        assert!(falls(&mut street, elsewhere).0 > 0.99, "{elsewhere}");
    }

    // Behind a wall they are not seen.
    assert!(falls(&mut street, looks * 1.5).0 < 0.6);
    let wall = looks * 0.9;
    let half = Vec3::new(3.0, 0.0, 0.1);
    let mut walls = street.app.world_mut().resource_mut::<CollisionWorld>();
    walls.add_box(wall - half, wall + half + Vec3::Y * 4.0);
    assert!(falls(&mut street, looks * 1.5).0 > 0.99);
}
