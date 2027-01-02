use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use cathedral_sim::evening::{Chance, seats::seat};

use super::*;

const FRAME: f32 = 0.05;

/// A player on the floor of the taproom in the level city, before the first seat at the long table. The
/// engine is played by the test.
fn taproom() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME,
        )))
        .init_resource::<PlayerEvening>()
        .add_message::<TeleportPlayer>()
        .add_systems(Update, (be_moved, sit_down).chain());
    let at = seat(0).at.as_vec3() + Vec3::new(0.4, 0.0, 0.3);
    app.world_mut()
        .spawn((PlayerController::default(), Transform::from_translation(at)));
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_xyz(0.0, EYE_OFFSET, 0.0)));
    app.update();
    app
}

/// As `apply_teleports` does, in the next frame.
fn be_moved(
    mut moves: MessageReader<TeleportPlayer>,
    mut body: Single<&mut Transform, With<PlayerController>>,
) {
    for to in moves.read() {
        body.translation = to.position;
    }
}

fn says(app: &mut App, view: EveningView) -> Option<String> {
    let mut evening = app.world_mut().resource_mut::<PlayerEvening>();
    evening.take(view)
}

fn sits_on(number: Option<seats::Number>) -> EveningView {
    EveningView {
        seats: seats::View {
            player: number.map(|number| (number, seat(number))),
        },
        ..default()
    }
}

/// Where the eyes are, and whether the player is to stay where they are.
fn eyes_of(app: &mut App) -> (Vec3, bool) {
    let mut body = app
        .world_mut()
        .query_filtered::<&Transform, With<PlayerController>>();
    let body = *body.single(app.world()).unwrap();
    let mut camera = app
        .world_mut()
        .query_filtered::<&Transform, With<PlayerCamera>>();
    let eye = camera.single(app.world()).unwrap().translation;
    let sits = app.world().resource::<PlayerEvening>().sits();
    (body.transform_point(eye), sits)
}

#[test]
fn the_eyes_go_down_to_the_seat_and_up_again_without_a_jump() {
    let mut app = taproom();
    let (stood, sits) = eyes_of(&mut app);
    assert!(!sits);
    let mut last = stood;
    for (number, high) in [
        (Some(0), Some(seat(0))),
        (Some(4), Some(seat(4))),
        (None, None),
    ] {
        says(&mut app, sits_on(number));
        for _ in 0..40 {
            app.update();
            let (eye, _) = eyes_of(&mut app);
            assert!(eye.distance(last) < 0.45, "{last} to {eye}");
            last = eye;
        }
        let (eye, sits) = eyes_of(&mut app);
        assert_eq!(sits, number.is_some());
        let evening = app.world().resource::<PlayerEvening>();
        assert_eq!(evening.is_down(), number.is_some());
        if let Some(spot) = high {
            let on = spot.seat.unwrap();
            let floor = spot.at.y as f32 - BODY_Y;
            let over = eye.y - floor - on.high as f32;
            assert!((over - EYES_OVER_THE_SEAT).abs() < 0.01, "{over}");
            let beside = (eye - on.at.as_vec3()).with_y(0.0).length();
            assert!(beside < 0.15, "{beside}");
            // Forwards from the seat is the table.
            let way = Quat::from_rotation_y(spot.yaw() as f32) * Vec3::NEG_Z;
            assert!((eye - on.at.as_vec3()).dot(way) > 0.05);
        } else {
            assert!((eye.y - stood.y).abs() < 0.01);
        }
    }
}

#[test]
fn a_new_notice_is_told_once_and_the_first_after_a_load_not_at_all() {
    let mut evening = PlayerEvening::default();
    let told = |count, line: &str| EveningView {
        notice: Some((count, line.into())),
        ..default()
    };
    assert_eq!(evening.take(told(3, "old")), None);
    assert_eq!(evening.take(told(3, "old")), None);
    assert_eq!(evening.take(told(4, "new")), Some("new".into()));
    assert_eq!(evening.take(told(4, "new")), None);
    evening.forget();
    assert_eq!(evening.take(told(9, "of another world")), None);
    // And the first of an evening that had none.
    let mut evening = PlayerEvening::default();
    assert_eq!(evening.take(EveningView::default()), None);
    assert_eq!(evening.take(told(1, "first")), Some("first".into()));
}

#[test]
fn the_line_names_the_keys_and_what_they_do() {
    let mut evening = PlayerEvening::default();
    assert_eq!(evening.hint(), None);
    let sit = EveningAct::Seats(seats::Act::Sit(2));
    evening.view.chances = vec![Chance {
        key: Key::E,
        act: Some(sit),
        line: "sit down at the long table".into(),
    }];
    let hint = evening.hint();
    assert_eq!(hint.as_deref(), Some("E: sit down at the long table"));
    assert_eq!(evening.act(Key::E), Some(sit));
    assert_eq!(evening.act(Key::P), None);
}
