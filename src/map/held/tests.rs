use std::time::Duration;

use bevy::{
    asset::AssetPlugin,
    mesh::VertexAttributeValues,
    time::TimeUpdateStrategy,
    window::{CursorGrabMode, CursorOptions},
};
use cathedral_sim::{
    Vec3 as SimVec3,
    city_map::{AnswerView, CityMapView, FingerView},
};
use crossbeam_channel::Receiver;

use super::*;
use crate::controller::look_for_tests;

const WIDE: f32 = 16.0 / 9.0;

fn everywhere() -> impl Iterator<Item = Vec2> {
    let share = |k: i32| k as f32 / 8.0;
    (0..81).map(move |k| on_the_sheet(Vec2::new(share(k % 9), share(k / 9))))
}

fn corners(mesh: &Mesh) -> Vec<Vec3> {
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => at.iter().map(|&at| at.into()).collect(),
        _ => panic!("a mesh without corners"),
    }
}

#[test]
fn a_place_on_the_sheet_is_the_same_place_in_the_city() {
    for uv in everywhere() {
        let (x, z) = rig::place_of(uv);
        assert!(rig::uv_of(x, z).distance(uv) < 1e-5);
    }
    // The script that draws the sheet has the same piece of the plan.
    let script = include_str!("../../../scripts/draw_hand_map.py");
    let [left, top, right, bottom] = rig::PLAN;
    let plan = format!("PLAN = ({left:?}, {top:?}, {right:?}, {bottom:?})");
    assert!(script.contains(&plan), "{plan}");
    // The Wool Gate is on the left and the river at the top, as on the minimap.
    let [wool, river] = [(-24.5, 345.0), (-360.0, 0.0)].map(|(x, z)| rig::uv_of(x, z));
    assert!(wool.x < 0.15 && river.y < 0.15, "{wool} {river}");
}

#[test]
fn every_named_place_is_on_the_sheet() {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    for place in nav.places() {
        let [x, z] = nav.node_xz(place.node);
        let uv = rig::uv_of(x as f32, z as f32);
        assert!(on_the_sheet(uv) == uv, "{} is at {uv}", place.name);
    }
    let navigation = Navigation(nav);
    let bellstand = find("the bellstand", Some(&navigation)).expect("the Bellstand");
    assert!(
        (bellstand.0 - 31.6).hypot(bellstand.1 + 178.6) < 20.0,
        "{bellstand:?}"
    );
    assert_eq!(find("12.5 -40", None), Some((12.5, -40.0)));
    assert_eq!(find("Nowhere", Some(&navigation)), None);
}

/// Both cities have their sheet, in the shape of the piece of the plan that is on it.
#[test]
fn the_pictures_have_the_shape_of_the_sheet() {
    for city in ["hand_map", "hand_map_terraces"] {
        let file = format!("{}/assets/textures/{city}.ktx2", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(file).unwrap();
        assert!(
            bytes.starts_with(b"\xabKTX 20"),
            "fetch {city}.ktx2 with Git LFS"
        );
        let [wide, high] =
            [20, 24].map(|at| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()));
        let shape = wide as f32 / high as f32;
        assert!(
            (shape - SHEET.x / SHEET.y).abs() < 0.002,
            "{city}: {wide} x {high}"
        );
    }
}

#[test]
fn the_tip_of_the_finger_is_on_the_place() {
    let tip = rig::fingertip();
    // It is a finger that reaches out past the rest of the hand.
    let hand = corners(&rig::hand_mesh(true));
    let others = hand.iter().filter(|at| at.y < tip.y + 0.03).count();
    assert!(others * 8 < hand.len(), "{others} of {}", hand.len());
    for uv in everywhere() {
        let at = rig::pointing_pose(uv, 0.0, tip).transform_point(tip);
        assert!(at.distance(rig::on_sheet(uv)) < 1e-4, "{uv}");
        for near in [0.0, 1.0] {
            let sheet = rig::sheet_pose(near, uv, WIDE);
            for shoulder in [Vec3::new(0.3, 0.1, -4.0), Vec3::new(-1.0, -0.4, -2.0)] {
                let left = rig::with_the_left(uv);
                let arm = rig::answering_pose(uv, 0.0, tip, &sheet, shoulder, left);
                let own = if left {
                    tip * Vec3::new(-1.0, 1.0, 1.0)
                } else {
                    tip
                };
                let at = arm.hand.transform_point(own);
                assert!(at.distance(rig::on_sheet(uv)) < 1e-4, "{uv}");
                // The arm is in one piece, from the wrist to the shoulder.
                let bend = arm.forearm.transform_point(Vec3::Y * 0.45);
                assert!(arm.forearm.translation.distance(arm.hand.translation) < 1e-4);
                assert!(arm.upper.translation.distance(bend) < 1e-3, "{uv} {near}");
                let end = sheet.transform_point(arm.upper.transform_point(Vec3::Y));
                assert!(end.distance(shoulder) < 1e-3, "{uv} {near}");
            }
        }
    }
}

/// At rest all of it is in the picture, under the face of somebody two metres off. Close to the eye
/// what the finger points at is, in a window of any shape.
#[test]
fn what_is_pointed_at_is_in_the_picture() {
    for aspect in [4.0 / 3.0, WIDE, 21.0 / 9.0] {
        for uv in everywhere() {
            let at = in_the_picture(&rig::sheet_pose(0.0, uv, aspect), uv, 0.0, aspect);
            assert!(
                at.y > 30.0 && at.y < 100.0 && at.x > 5.0 && at.x < 95.0,
                "{uv} {at}"
            );
            for near in [0.2, 0.4, 0.6, 0.8, 1.0] {
                let sheet = rig::sheet_pose(near, uv, aspect);
                let at = in_the_picture(&sheet, uv, 0.0, aspect);
                let inside = at.cmpge(Vec2::ZERO).all() && at.cmple(Vec2::splat(100.0)).all();
                assert!(inside, "{uv} at {near} in {aspect}: {at}");
            }
        }
        // The eyes of somebody of the same height, two metres off, are level with the player's.
        let face = (0.5 - 0.5 * (-rig::LOOK_DOWN).tan() / HALF_VIEW) * 100.0;
        let edge = in_the_picture(
            &rig::sheet_pose(0.0, Vec2::ONE, aspect),
            Vec2::ZERO,
            0.0,
            aspect,
        );
        assert!(
            face + 6.0 < edge.y,
            "a face at {face} and the edge at {}",
            edge.y
        );
    }
}

/// The player's body keeps the eye 35 cm from a wall, and the map is between them. Nor does any of it
/// come nearer than the camera draws.
#[test]
fn the_map_goes_into_no_wall() {
    let (sheet, hand) = (
        corners(&rig::parchment_mesh()),
        corners(&rig::hand_mesh(true)),
    );
    let down = Quat::from_rotation_x(rig::LOOK_DOWN);
    for uv in everywhere() {
        for near in [0.0, 0.5, 1.0] {
            let pose = rig::sheet_pose(near, uv, WIDE);
            let finger = pose * rig::pointing_pose(uv, 0.0, rig::fingertip());
            let sheet = sheet.iter().map(|&at| pose.transform_point(at));
            for at in sheet.chain(hand.iter().map(|&at| finger.transform_point(at))) {
                let at = at * SCALE;
                assert!(
                    at.z < -0.055,
                    "{uv} at {near}: {at} is too near to be drawn"
                );
                let far = (down * at).z;
                assert!(far > -0.345, "{uv} at {near}: {far} is in the wall");
            }
        }
    }
}

#[test]
fn a_spot_lies_on_the_sheet_and_not_past_its_edge() {
    let mut mesh = rig::spot_mesh(Vec2::splat(0.5), Vec2::splat(0.01), 0.0);
    for uv in everywhere() {
        rig::lay_spot(&mut mesh, uv, Vec2::new(0.15, 0.12), 0.7);
        for at in corners(&mesh) {
            let uv = at.xy() / SHEET * Vec2::new(1.0, -1.0) + 0.5;
            assert!(
                uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all(),
                "{at}"
            );
            let over = at.z - rig::on_sheet(uv).z;
            assert!(over > 0.0008 && over < 0.0022, "{at} is {over} over it");
        }
    }
}

// ------------------------------------------------------------------------------ the keys

struct Table {
    app: App,
    told: Receiver<BridgeCommand>,
}

impl Table {
    fn new() -> Self {
        let (sender, told) = crossbeam_channel::unbounded();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<Font>()
            .init_asset::<StandardMaterial>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<MapState>()
            .init_resource::<CityMapState>()
            .init_resource::<WardHeatState>()
            .insert_resource(SmartActorRuntime::ready_for_tests())
            .insert_resource(BridgeHandle::new(sender, "/tmp".into()))
            .add_systems(Update, super::super::toggle_map);
        install(&mut app);
        look_for_tests(&mut app);
        let window = Window {
            resolution: (1280, 720).into(),
            ..default()
        };
        let cursor = CursorOptions {
            grab_mode: CursorGrabMode::Locked,
            ..default()
        };
        app.world_mut().spawn((PrimaryWindow, window, cursor));
        let player = (
            PlayerController::default(),
            Transform::from_xyz(0.0, 0.91, 140.0),
        );
        let player = app.world_mut().spawn((player, Visibility::default())).id();
        app.world_mut().spawn((
            PlayerCamera,
            Transform::default(),
            Visibility::default(),
            ChildOf(player),
        ));
        app.update();
        Self { app, told }
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.app.update();
            self.app
                .insert_resource(AccumulatedMouseMotion::default())
                .insert_resource(AccumulatedMouseScroll::default());
            self.app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
            self.app
                .world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .clear();
        }
    }

    fn tap(&mut self, key: KeyCode) {
        self.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        self.frames(1);
        self.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(key);
    }

    fn click(&mut self) {
        let mut buttons = self
            .app
            .world_mut()
            .resource_mut::<ButtonInput<MouseButton>>();
        buttons.press(MouseButton::Left);
        self.frames(1);
        let mut buttons = self
            .app
            .world_mut()
            .resource_mut::<ButtonInput<MouseButton>>();
        buttons.release(MouseButton::Left);
    }

    fn mouse(&mut self, x: f32, y: f32) {
        let delta = Vec2::new(x, y);
        self.app.insert_resource(AccumulatedMouseMotion { delta });
        self.frames(1);
    }

    fn held(&self) -> &Held {
        self.app.world().resource::<Held>()
    }

    fn open(&self) -> bool {
        self.app.world().resource::<MapState>().open
    }

    /// Where the camera looks, up from level, and which way the player is turned.
    fn look(&mut self) -> [f32; 2] {
        let world = self.app.world_mut();
        let mut camera = world.query_filtered::<&Transform, With<PlayerCamera>>();
        let (_, pitch, _) = camera
            .single(world)
            .unwrap()
            .rotation
            .to_euler(EulerRot::YXZ);
        let mut player = world.query::<&PlayerController>();
        [pitch, player.single(world).unwrap().yaw()]
    }

    fn told(&self) -> Vec<String> {
        self.told
            .try_iter()
            .map(|told| format!("{told:?}"))
            .collect()
    }

    fn show(&mut self, view: CityMapView) {
        self.app.world_mut().resource_mut::<CityMapState>().view = view;
    }

    fn seen(&self, entity: Entity) -> bool {
        *self.app.world().get::<Visibility>(entity).unwrap() != Visibility::Hidden
    }

    /// The words that are on the screen.
    fn words(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        let mut slips = world.query_filtered::<(&Visibility, &Children), With<Slip>>();
        let shown = slips
            .iter(world)
            .filter(|(seen, _)| **seen != Visibility::Hidden);
        let texts: Vec<Entity> = shown.flat_map(|(_, children)| children.iter()).collect();
        texts
            .iter()
            .map(|&text| world.get::<Text>(text).unwrap().0.clone())
            .collect()
    }
}

#[test]
fn m_brings_the_map_up_and_the_eyes_down_and_puts_them_back() {
    let mut table = Table::new();
    let root = table.app.world().resource::<Rig>().root;
    table.frames(2);
    assert!(!table.seen(root));
    assert_eq!(table.look()[0], 0.0);

    table.tap(KeyCode::KeyM);
    table.frames(12);
    assert!(table.open() && table.seen(root));
    assert!((table.look()[0] - rig::LOOK_DOWN).abs() < 1e-3);
    assert!(
        table
            .words()
            .iter()
            .any(|words| words.starts_with("M  put it away"))
    );
    assert_eq!(table.told()[0], "PlayerMap { held: true }");

    table.tap(KeyCode::KeyM);
    table.frames(12);
    assert!(!table.open() && !table.seen(root));
    assert_eq!(table.look()[0], 0.0);
    assert_eq!(table.words(), Vec::<String>::new());
    assert_eq!(table.told().last().unwrap(), "PlayerMap { held: false }");
    assert!(table.told().is_empty());
}

#[test]
fn the_mouse_moves_the_finger_and_the_right_button_gives_it_back_to_the_head() {
    let mut table = Table::new();
    table.tap(KeyCode::KeyM);
    table.frames(12);
    let (finger, look) = (table.held().finger, table.look());

    table.mouse(60.0, -40.0);
    table.frames(2);
    let moved = table.held().finger - finger;
    assert!(moved.x > 0.05 && moved.y < -0.05, "{moved}");
    assert_eq!(table.look(), look);
    // It goes as far over the picture as the mouse would take a pointer.
    let sheet = rig::sheet_pose(0.0, finger, WIDE);
    let [from, to] = [finger, finger + moved].map(|uv| in_the_picture(&sheet, uv, 0.0, WIDE));
    let went = (to - from) / 100.0 * Vec2::new(1280.0, 720.0);
    assert!(went.distance(Vec2::new(60.0, -40.0)) < 14.0, "{went}");

    let finger = table.held().finger;
    let mut buttons = table
        .app
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>();
    buttons.press(MouseButton::Right);
    table.mouse(60.0, 0.0);
    table.frames(2);
    assert_eq!(table.held().finger, finger);
    assert!(table.look()[1] < look[1]);
    // And it cannot be led off the sheet.
    let mut buttons = table
        .app
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>();
    buttons.release(MouseButton::Right);
    table.mouse(4000.0, 4000.0);
    assert_eq!(table.held().finger, on_the_sheet(Vec2::ONE));
}

#[test]
fn a_finger_is_laid_by_a_click_and_lifted_by_a_real_move() {
    let mut table = Table::new();
    table.tap(KeyCode::KeyM);
    table.frames(12);
    let told = table.told();
    assert!(
        told.iter()
            .any(|told| told.starts_with("PlayerMapOver(Some")),
        "{told:?}"
    );

    table.click();
    table.frames(12);
    assert!(table.held().laid && table.held().over < 0.0005);
    let (x, z) = rig::place_of(table.held().finger);
    let at = Some((f64::from(x), f64::from(z)));
    assert_eq!(table.told(), [format!("PlayerMapFinger({at:?})")]);
    // A hand on a mouse is never quite still.
    table.mouse(5.0, 3.0);
    table.mouse(-3.0, -4.0);
    assert!(table.held().laid);
    assert!(table.told().is_empty());
    table.mouse(20.0, 0.0);
    table.frames(1);
    assert!(!table.held().laid);
    let told = table.told();
    assert_eq!(told[0], "PlayerMapFinger(None)");
    assert!(told[1].starts_with("PlayerMapOver(Some"));
}

#[test]
fn the_wheel_brings_it_nearer() {
    let mut table = Table::new();
    table.tap(KeyCode::KeyM);
    table.frames(12);
    table.app.insert_resource(AccumulatedMouseScroll {
        unit: MouseScrollUnit::Line,
        delta: Vec2::new(0.0, 9.0),
    });
    table.frames(30);
    assert!(table.held().near > 0.98);
}

#[test]
fn the_names_and_whoever_points_back_are_seen() {
    let mut table = Table::new();
    table.tap(KeyCode::KeyM);
    table.frames(12);
    let over = CityMapView {
        over: "near The Bellstand".into(),
        ..default()
    };
    table.show(over.clone());
    table.frames(2);
    assert!(table.words().contains(&"near The Bellstand".to_string()));

    table
        .app
        .world_mut()
        .write_message(PointOnMap(Some("31.6 -178.6".into())));
    let ilse = cathedral_sim::ActorId::new("ilse1").unwrap();
    let point = SimVec3::new(-250.0, 0.91, 60.0);
    // Ilse has two arms, and whoever stands beside her too.
    let world = table.app.world_mut();
    let arms = ["ilse1", "conny"].map(|who| {
        let arms = [(); 2].map(|()| world.spawn(Transform::default()).id());
        world.spawn((ActorId(who.into()), BodyRig::of_arms(arms)));
        arms
    });
    let long = |table: &Table| {
        arms.map(|arms| arms.map(|arm| table.app.world().get::<Transform>(arm).unwrap().scale.x))
    };
    let meeting = |who: &str, when: &str| MeetingView {
        actor_id: ilse.clone(),
        who: who.into(),
        place: "The Tallage".into(),
        point,
        when: when.into(),
        due: 3.5,
    };
    let answer = AnswerView {
        actor_id: ilse.clone(),
        who: "Ilse".into(),
        place: "The Tallage".into(),
        point,
        number: 1,
    };
    table.show(CityMapView {
        finger: Some(FingerView {
            point: SimVec3::new(31.6, 0.91, -178.6),
            words: "The Bellstand".into(),
        }),
        answer: Some(answer.clone()),
        meetings: vec![meeting("Ilse", "Lamplight"), meeting("Conny", "now")],
        ..over.clone()
    });
    table.frames(3);
    let (hand, ring, pieces) = {
        let rig = table.app.world().resource::<Rig>();
        (rig.their_hand, rig.ring, rig.pieces)
    };
    assert!(table.held().laid && table.seen(hand) && !table.seen(ring));
    table.frames(20);
    assert!(table.seen(hand) && table.seen(ring));
    let (left, drawn_in) = (rig::with_the_left(answered(&answer)), 0.001);
    let ilse = if left {
        [drawn_in, 1.0]
    } else {
        [1.0, drawn_in]
    };
    assert_eq!(long(&table), [ilse, [1.0; 2]], "the arm is not hers alone");
    let words = table.words();
    for expected in [
        "The Bellstand",
        "Ilse: The Tallage",
        "Ilse · Lamplight\nConny · now",
    ] {
        assert!(words.iter().any(|words| words == expected), "{words:?}");
    }
    assert_eq!(
        pieces
            .map(|piece| table.seen(piece))
            .map(usize::from)
            .iter()
            .sum::<usize>(),
        2
    );
    let places = pieces.map(|piece| {
        table
            .app
            .world()
            .get::<Transform>(piece)
            .unwrap()
            .translation
    });
    assert!(
        places[0].distance(places[1]) > 0.010,
        "one stands in the other"
    );

    // When it is over the hand goes back the way it came.
    table.show(over);
    table.frames(2);
    assert!(table.seen(hand) && !table.seen(ring));
    table.frames(20);
    assert!(!table.seen(hand));
}

#[test]
fn a_load_puts_the_map_away() {
    let mut table = Table::new();
    table.tap(KeyCode::KeyM);
    table.frames(12);
    table.told();
    table.app.world_mut().write_message(WorldLoaded);
    table.frames(12);
    assert!(!table.open());
    // The new city has never heard of a map.
    assert!(table.told().is_empty());
}

#[test]
fn a_promise_is_told_once() {
    let meeting = |place: &str, due: f64, when: &str| MeetingView {
        actor_id: cathedral_sim::ActorId::new("ilse1").unwrap(),
        who: "Ilse".into(),
        place: place.into(),
        point: SimVec3::new(0.0, 0.91, 0.0),
        when: when.into(),
        due,
    };
    let of = |meetings: Vec<MeetingView>| CityMapView {
        meetings,
        ..default()
    };
    let mut state = CityMapState {
        quiet_until: 5.0,
        ..default()
    };
    let first = meeting("The Bellstand", 2.8, "Lamplight, day 2");
    // One that the save brought.
    assert_eq!(state.take(of(vec![first.clone()]), 3.0), None);
    assert_eq!(
        state.take(of(vec![meeting("The Bellstand", 2.8, "Lamplight")]), 9.0),
        None
    );
    let told = state.take(of(vec![meeting("The Tallage", 2.9, "the Kindling")]), 9.0);
    assert_eq!(
        told.as_deref(),
        Some("Ilse will meet you at The Tallage: the Kindling")
    );
    let told = state.take(of(vec![meeting("The Tallage", 2.4, "now")]), 9.0);
    assert_eq!(
        told.as_deref(),
        Some("Ilse is going to The Tallage to meet you")
    );
    assert_eq!(state.take(of(vec![]), 9.0), None);
}
