use super::{hand::MerelsHand, *};
use crate::{
    city::{self, CUT_FURNITURE, CUT_KERB_WIDTH_M, CutProp, plan},
    controller::{EYE_OFFSET, PlayerCamera, PlayerController},
    smart_actors::SmartActorRuntime,
};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use cathedral_sim::merels::{Hand, LINES, Now, Outcome, STAND_XZ, STONE_XZ, Side};
use std::time::Duration;

fn board(men: [Place; 18], now: Now) -> MerelsView {
    MerelsView {
        men,
        now,
        fresh: None,
    }
}

/// An afternoon on the stone, with pebbles and tiles on it, in the heaps and
/// taken.
fn afternoon() -> MerelsView {
    use Point::*;
    let on = Place::On;
    let men = [
        on(A7),
        on(D7),
        on(B6),
        on(F6),
        on(D3),
        on(E4),
        Place::Taken,
        on(G1),
        Place::Hand,
        Place::Taken,
        Place::Hand,
        Place::Hand,
        Place::Hand,
        Place::Hand,
        Place::Hand,
        Place::Hand,
        Place::Hand,
        Place::Hand,
    ];
    board(men, Now::Pebbles)
}

struct Street {
    app: App,
    camera: Entity,
}

impl Street {
    fn new(view: Option<MerelsView>) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<WorldClockState>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(20),
            ));
        install(&mut app);
        let mut runtime = SmartActorRuntime::starting(true);
        runtime.connected = true;
        runtime.ready = true;
        app.insert_resource(runtime);
        app.insert_resource(MerelsBoard(view));
        app.world_mut().spawn((
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Locked,
                ..default()
            },
        ));
        let feet = Vec3::new(STAND_XZ[0] as f32, centre().y + 0.9, STAND_XZ[1] as f32);
        app.world_mut().spawn((
            PlayerController::default(),
            Transform::from_translation(feet),
        ));
        let camera = app
            .world_mut()
            .spawn((
                PlayerCamera,
                Transform::from_translation(feet + Vec3::Y * EYE_OFFSET),
            ))
            .id();
        let mut street = Self { app, camera };
        street.frames(3);
        street
    }

    fn frames(&mut self, frames: usize) {
        for _ in 0..frames {
            self.app.update();
            // Without the input plugin nobody else forgets it.
            self.app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        }
    }

    fn look_at(&mut self, on_the_board: Vec3) {
        let mut camera = self.app.world_mut().entity_mut(self.camera);
        camera
            .get_mut::<Transform>()
            .unwrap()
            .look_at(centre() + on_the_board, Vec3::Y);
        // The camera's place in the world comes at the end of a frame.
        self.frames(2);
    }

    fn press(&mut self) -> Option<Hand> {
        let mut keys = self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyE);
        self.frames(1);
        self.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyE);
        self.hand().take()
    }

    fn hand(&mut self) -> Mut<'_, MerelsHand> {
        self.app.world_mut().resource_mut::<MerelsHand>()
    }

    fn line(&mut self) -> String {
        self.hand().line().to_owned()
    }

    fn show(&mut self, view: MerelsView) {
        self.app.world_mut().resource_mut::<MerelsBoard>().0 = Some(view);
        self.frames(1);
    }

    fn man(&mut self, wanted: usize) -> Option<Vec3> {
        let world = self.app.world_mut();
        world
            .query::<(&Man, &Transform, &Visibility)>()
            .iter(world)
            .find(|(man, ..)| man.0 == wanted)
            .filter(|(_, _, visibility)| **visibility != Visibility::Hidden)
            .map(|(_, at, _)| at.translation - centre())
    }

    fn ringed(&mut self) -> Option<Vec3> {
        let world = self.app.world_mut();
        world
            .query_filtered::<(&Transform, &Visibility), With<Ring>>()
            .iter(world)
            .find(|(_, visibility)| **visibility != Visibility::Hidden)
            .map(|(at, _)| at.translation - centre())
    }
}

#[test]
fn the_stone_in_the_street_is_the_stone_of_the_simulation() {
    let [x, z] = STONE_XZ;
    assert!(centre().xz().distance(Vec2::new(x as f32, z as f32)) < 1e-3);
}

#[test]
fn the_men_lie_where_the_engine_says_and_move_there_when_it_says_otherwise() {
    let mut street = Street::new(None);
    assert!((0..18).all(|man| street.man(man).is_none()));

    let view = afternoon();
    street.show(view.clone());
    for (man, &lies) in view.men.iter().enumerate() {
        let at = street.man(man).expect("every man lies somewhere");
        assert!(at.distance(place(man, lies)) < 1e-4, "{man}: {at}");
    }

    // A tile goes from one point to another over some frames, and nothing else moves.
    let mut later = view.clone();
    later.men[5] = Place::On(Point::G4);
    street.show(later.clone());
    let under_way = street.man(5).unwrap();
    assert!(under_way.y > 0.0 && under_way.distance(on_the_stone(Point::G4)) > 0.01);
    street.frames(60);
    for (man, &lies) in later.men.iter().enumerate() {
        let at = street.man(man).unwrap();
        assert!(at.distance(place(man, lies)) < 1e-3, "{man}: {at}");
    }
}

#[test]
fn a_city_without_an_engine_has_a_game_on_the_stone_but_no_hand_over_it() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
    install(&mut app);
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world.resource::<MerelsBoard>().0,
        Some(MerelsView::without_a_clock())
    );
    let lie = world.query::<(&Man, &Visibility)>();
    let mut lie = lie;
    assert!(
        lie.iter(world)
            .all(|(_, visibility)| *visibility != Visibility::Hidden)
    );
    assert_eq!(world.resource::<MerelsHand>().line(), "");
}

#[test]
fn the_eye_picks_out_every_point_and_the_key_does_what_the_line_says() {
    let mut street = Street::new(Some(afternoon()));
    for point in Point::ALL {
        let at = on_the_stone(point);
        street.look_at(at);
        assert!(street.ringed().unwrap().distance(at) < 1e-4, "{point:?}");
        let man = afternoon()
            .men
            .iter()
            .position(|man| *man == Place::On(point));
        let line = street.line();
        let hand = street.press();
        match man {
            None => {
                assert_eq!(line, "E: lay a pebble");
                assert_eq!(hand, Some(Hand::Lay(point)));
                // No answer comes here.
                street.frames(30);
            }
            Some(man) if man % 2 == 1 => {
                assert_eq!(line, "E: take the tile");
                assert_eq!(hand, Some(Hand::Take(point)));
                street.frames(30);
            }
            Some(_) => {
                assert_eq!(line, "E: lift the pebble");
                assert_eq!(hand, None);
                street.frames(1);
                assert_eq!(street.line(), "E: put it back");
                assert_eq!(street.press(), None);
                street.frames(1);
                assert_eq!(street.line(), "E: lift the pebble");
            }
        }
    }
}

#[test]
fn a_lifted_pebble_follows_the_hand_and_is_put_back_when_it_was_no_move() {
    let mut street = Street::new(Some(afternoon()));
    street.look_at(on_the_stone(Point::B6));
    assert_eq!(street.press(), None);
    street.look_at(on_the_stone(Point::B4));
    street.frames(60);
    let held = street.man(2).unwrap();
    assert!(held.xz().distance(on_the_stone(Point::B4).xz()) < 1e-3 && held.y > 0.03);
    assert_eq!(street.line(), "E: put the pebble down");
    // Another man stands here, and a hand does not put one on top of it.
    street.look_at(on_the_stone(Point::A7));
    assert_eq!((street.line(), street.press()), (String::new(), None));

    street.look_at(on_the_stone(Point::B4));
    assert_eq!(street.press(), Some(Hand::Move(Point::B6, Point::B4)));
    // A second press while the engine has said nothing sends nothing.
    assert_eq!(street.press(), None);
    street.frames(90);
    assert!(street.man(2).unwrap().distance(on_the_stone(Point::B6)) < 1e-3);

    // When it was a move the engine shows it there, and the hand is empty.
    street.look_at(on_the_stone(Point::B6));
    street.press();
    street.look_at(on_the_stone(Point::B4));
    street.press();
    let mut after = afternoon();
    after.men[2] = Place::On(Point::B4);
    after.now = Now::Tiles;
    street.show(after);
    street.frames(60);
    assert!(street.man(2).unwrap().distance(on_the_stone(Point::B4)) < 1e-3);
    assert_eq!(street.hand().has_lifted(), None);
    assert_eq!(
        street.line(),
        "It is the tiles' turn, and nobody answers while you stand here."
    );
    assert_eq!((street.ringed(), street.press()), (None, None));
}

#[test]
fn only_a_long_press_in_the_middle_sweeps_the_stone() {
    for now in [
        Now::Pebbles,
        Now::PebblesOwed,
        Now::Tiles,
        Now::Over(Outcome::Won(Side::Red)),
    ] {
        let mut street = Street::new(Some(MerelsView { now, ..afternoon() }));
        street.look_at(Vec3::ZERO);
        assert!(street.line().ends_with("Hold E to sweep the stone"));
        assert_eq!(street.press(), None);
        let hold = |street: &mut Street, frames| {
            street
                .app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyE);
            street.frames(frames);
        };
        let release = |street: &mut Street| {
            street
                .app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(KeyCode::KeyE);
            street.frames(1);
        };
        hold(&mut street, 35);
        assert!(street.line().starts_with("Sweeping the stone  [#"));
        release(&mut street);
        assert_eq!(street.hand().take(), None);
        // A key that comes down on a point and slides to the middle does nothing.
        street.look_at(on_the_stone(Point::C5));
        hold(&mut street, 1);
        street.hand().take();
        street.look_at(Vec3::ZERO);
        street.frames(100);
        assert_eq!(street.hand().take(), None, "{now:?}");
        release(&mut street);
        hold(&mut street, 72);
        assert_eq!(street.hand().take(), Some(Hand::Sweep), "{now:?}");
    }
}

#[test]
fn there_is_no_hand_from_afar_or_past_the_stone_or_in_a_menu() {
    let mut street = Street::new(Some(afternoon()));
    let beside = Vec3::new(0.5, 0.0, 0.0);
    street.look_at(beside);
    assert_eq!((street.line(), street.ringed()), (String::new(), None));
    street.look_at(on_the_stone(Point::D5));
    assert!(!street.line().is_empty());

    let world = street.app.world_mut();
    let mut cursors = world.query::<&mut CursorOptions>();
    cursors.single_mut(world).unwrap().grab_mode = CursorGrabMode::None;
    assert_eq!((street.press(), street.line()), (None, String::new()));
    let world = street.app.world_mut();
    cursors.single_mut(world).unwrap().grab_mode = CursorGrabMode::Locked;
    street.frames(1);
    assert!(!street.line().is_empty());

    let world = street.app.world_mut();
    let mut players = world.query_filtered::<&mut Transform, With<PlayerController>>();
    players.single_mut(world).unwrap().translation.x += 1.5;
    street.frames(2);
    assert_eq!((street.press(), street.line()), (None, String::new()));
}

/// The map takes both hands, and does not let go of the cursor. A pebble that was lifted goes back.
#[test]
fn nobody_plays_with_the_map_in_their_hands() {
    let mut street = Street::new(Some(afternoon()));
    street.app.init_resource::<crate::map::MapState>();
    let map = |street: &mut Street, open| {
        let world = street.app.world_mut();
        world.resource_mut::<crate::map::MapState>().open = open;
        street.frames(1);
    };
    street.look_at(on_the_stone(Point::B6));
    street.press();
    street.frames(1);
    assert!(street.hand().is_at_work());

    map(&mut street, true);
    assert!(!street.hand().is_at_work());
    assert_eq!((street.press(), street.line()), (None, String::new()));
    street.look_at(on_the_stone(Point::A1));
    assert_eq!((street.press(), street.ringed()), (None, None));
    street.frames(60);
    assert!(street.man(2).unwrap().distance(on_the_stone(Point::B6)) < 1e-3);

    map(&mut street, false);
    assert_eq!(street.press(), Some(Hand::Lay(Point::A1)));
}

/// The drive action `stone`. The flag is 28 cm over the street of the level
/// city and 3 cm over that of the one that climbs.
#[test]
fn a_script_can_lay_its_eye_on_every_point_in_both_cities() {
    for lift in [0.28, 0.03] {
        let mut street = Street::new(Some(afternoon()));
        let mut see = |what: &str| {
            let (body, yaw, pitch) = over_the_stone(what).unwrap();
            let eye = Vec3::new(body.x, centre().y - lift + body.y + EYE_OFFSET, body.z);
            let world = street.app.world_mut();
            *world
                .entity_mut(street.camera)
                .get_mut::<Transform>()
                .unwrap() = Transform::from_translation(eye).with_rotation(Quat::from_euler(
                EulerRot::YXZ,
                yaw.to_radians(),
                pitch.to_radians(),
                0.0,
            ));
            let mut players = world.query_filtered::<&mut Transform, With<PlayerController>>();
            players.single_mut(world).unwrap().translation = eye - Vec3::Y * EYE_OFFSET;
            street.frames(2);
            (street.ringed(), street.line())
        };
        for point in Point::ALL {
            let ring = see(&format!("{point:?}").to_lowercase()).0.unwrap();
            assert!(
                ring.distance(on_the_stone(point)) < 1e-4,
                "{point:?} {lift}"
            );
        }
        assert!(see(" Middle").1.ends_with("Hold E to sweep the stone"));
    }
    assert!(over_the_stone("D4").is_none() && over_the_stone("").is_none());
}

/// The user wants people to explain the game. Nothing that the HUD says may.
#[test]
fn the_line_never_says_how_the_game_goes() {
    let mut lines = std::collections::BTreeSet::new();
    for now in [
        Now::Pebbles,
        Now::PebblesOwed,
        Now::Tiles,
        Now::Over(Outcome::Won(Side::White)),
        Now::Over(Outcome::Won(Side::Red)),
        Now::Over(Outcome::Nobody),
    ] {
        for fresh in [None, Some(Point::D7)] {
            let mut street = Street::new(Some(MerelsView {
                now,
                fresh,
                ..afternoon()
            }));
            for at in Point::ALL.map(on_the_stone).into_iter().chain([
                Vec3::ZERO,
                Vec3::new(0.035, 0.0, 0.035),
                Vec3::new(0.0, 0.0, 0.35),
            ]) {
                street.look_at(at);
                lines.insert(street.line());
            }
        }
    }
    assert!(lines.len() > 12, "{lines:#?}");
    for line in &lines {
        let line = line.to_lowercase();
        for told in [
            "mill", "three", "row", "line", "next", "jump", "hop", "fly", "corner", "must", "may",
            "can", "allowed", "rule", "point",
        ] {
            let said = line
                .split(|c: char| !c.is_alphabetic())
                .any(|word| word == told);
            assert!(!said, "{line}");
        }
    }
}

fn vertices(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .copied()
        .map(Vec3::from_array)
}

#[test]
fn the_sixteen_cuts_and_both_kinds_of_man_fit_one_existing_flag() {
    assert!(CUT_FURNITURE.contains(&(CutProp::Bollard, CutBank::East, 22.4)));
    let plan = plan::load();
    let strips = city::cut_margin_strips(&plan);
    let cuts = model::scratches();
    let extent = |p: Vec3| p.xz().abs().max_element();
    assert!(vertices(&cuts).all(|p| p.y > 0.0 && (0.06..0.22).contains(&extent(p))));
    for &p in LINES.iter().flatten() {
        assert!(vertices(&cuts).any(|v| v.xz().distance(on_the_stone(p).xz()) < 1e-5));
    }
    for mesh in [model::pebble(), model::tile()] {
        let radius = vertices(&mesh).map(|p| p.xz().length()).fold(0.0, f32::max);
        assert!((0.020..0.027).contains(&radius));
        assert!(vertices(&mesh).any(|p| p.y > 0.01));
    }
    // The ring goes round a man and not under the next one.
    assert!(vertices(&model::ring()).all(|p| (0.027..0.07 - 0.027).contains(&p.xz().length())));
    // Include a 30 mm allowance for even the largest rotated corner piece.
    let [x, y, z] = centre().to_array();
    assert!((z - 22.4).abs() < 0.5);
    assert!(x - 0.24 > CutBank::East.kerb_x() + CUT_KERB_WIDTH_M / 2.0);
    let &strip = strips
        .iter()
        .find(|&&[x0, z0, x1, z1]| x0 < x - 0.24 && x + 0.24 < x1 && z0 < z - 0.24 && z + 0.24 < z1)
        .unwrap();
    let mut slab = city::MeshData::default();
    city::add_margin_slab(&mut slab, strip);
    assert!(slab.positions[..4].iter().all(|p| p[1] == y));
    // At this flag the usable strip of the 1024 px repeat ends before
    // the joint on the right, and clear of the end of the stone at z 23.3.
    let pixel = |m: f32| (m / city::FLOOR_TEXTURE_SPAN_METERS).rem_euclid(1.0) * 1024.0;
    assert!(pixel(x - 0.24) > 282.0 && pixel(x + 0.24) < 374.0);
    assert!(pixel(z - 0.24) > 732.0 && pixel(z + 0.24) < 904.0);
}

#[test]
fn the_heaps_lie_on_the_same_stone_clear_of_the_board_the_bollard_and_each_other() {
    let heaps = [Place::Hand, Place::Taken]
        .map(|at| (0..18).map(move |man| place(man, at)))
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    const MAN_M: f32 = 0.0255;
    for (i, &at) in heaps.iter().enumerate() {
        // Clear of whoever stands on the outer square.
        for point in Point::ALL {
            assert!(at.distance(on_the_stone(point)) > 0.045, "{i} {at}");
        }
        for other in &heaps[..i] {
            assert!(at.distance(*other) > 0.040, "{i} {at} {other}");
        }
        let [x, _, z] = (centre() + at).to_array();
        // The end of this stone, its joint and the kerb.
        assert!(z + MAN_M < 23.3 && z - MAN_M > 22.3, "{i} {z}");
        assert!(x - MAN_M > CutBank::East.kerb_x() + CUT_KERB_WIDTH_M / 2.0);
        assert!((x + MAN_M) < centre().x + 0.24);
        // The plinth of the bollard is 42 cm square.
        let off = Vec2::new(x - CutBank::East.kerb_x(), z - BOLLARD_Z).abs();
        assert!(off.max_element() > 0.21 + MAN_M, "{i} {off}");
    }
}
