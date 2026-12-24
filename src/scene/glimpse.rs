//! The room within the Lanthorn is large and is drawn whole or not at all. Its glass is no
//! window: from outside one sees it through the west door alone, and hardly from beside it.
//! So it is left out wherever it would be a few pixels wide, and where the veil in the door has
//! closed before it.

use bevy::prelude::*;

use super::veil::BEYOND;
use crate::controller::PlayerCamera;

/// The stone, glass and floor of the room.
#[derive(Component)]
pub(super) struct Room;

/// Half the width of the west door from within outwards, and where it is that wide. The stone
/// inside of 78 belongs to the room.
const DOOR: [(f32, f32); 3] = [(5.5, 78.0), (5.5, 78.85), (7.8, 81.35)];
/// Six pixels on a screen of 1080 lines.
const LEAST: f32 = 0.008;

/// How wide the open door stands to an eye out here, as an angle. Heights and distances are
/// those of the church. Within its walls and over its roofs all of the room counts as seen.
fn glimpse(eye: Vec3) -> f32 {
    let [(half, inner), further @ ..] = DOOR;
    if eye.x.abs() < 69.0 && (-107.0..82.0).contains(&eye.z) {
        return std::f32::consts::PI;
    }
    if eye.z < 82.0 {
        return 0.0;
    }
    let out = eye.z - inner;
    if eye.distance(vec3(0.0, 4.0, inner)) > BEYOND[1] + 10.0 {
        return 0.0;
    }
    let mut gap = [-half, half];
    for (half, z) in further {
        // The edges of the stone further out, seen against the plane of the inner ones.
        let [low, high] = [-half, half].map(|x| eye.x + (x - eye.x) * out / (eye.z - z));
        gap = [gap[0].max(low), gap[1].min(high)];
    }
    (gap[1] - gap[0]).max(0.0) * out / (eye.x * eye.x + out * out)
}

pub(super) fn leave_out_the_room(
    camera: Single<&GlobalTransform, With<PlayerCamera>>,
    mut room: Query<(&GlobalTransform, &mut Visibility), With<Room>>,
) {
    for (pose, mut seen) in &mut room {
        let eye = camera.translation() - pose.translation();
        seen.set_if_neq(if glimpse(eye) < LEAST {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_is_drawn_for_those_who_see_it_through_the_door() {
        let seen = |x, y, z| glimpse(vec3(x, y, z)) >= LEAST;
        // Within, on the threshold, in the dome and on the roof.
        for (x, y, z) in [
            (0.0, 1.6, 40.0),
            (-60.0, 1.6, -23.0),
            (0.0, 1.6, 79.5),
            (4.0, 1.6, 81.9),
            (0.0, 70.0, -23.0),
        ] {
            assert!(seen(x, y, z), "{x} {y} {z}");
        }
        // The square before it and the streets below.
        for (x, y, z) in [
            (0.0, 1.6, 84.0),
            (0.0, 1.6, 118.0),
            (40.0, 1.6, 112.0),
            (-4.0, -8.0, 235.0),
            // Almost along the front, where only the far jamb shows.
            (16.5, 1.6, 84.0),
            (10.0, 1.6, 82.0),
        ] {
            assert!(seen(x, y, z), "{x} {y} {z}");
        }
        // The streets beside and behind the church, close by the front, and over the roofs to
        // the south, where 3 m of the door show from 200 m off.
        for (x, y, z) in [
            (72.0, 1.6, 0.0),
            (-48.5, 1.6, 84.0),
            (0.0, 1.6, -114.0),
            (20.0, 1.6, -196.0),
            (-190.0, 22.0, 150.0),
            // Behind the closed veil: the Wickmarket and its roofs.
            (-4.0, -15.0, 274.0),
            (-20.0, 26.0, 330.0),
        ] {
            assert!(!seen(x, y, z), "{x} {y} {z}");
        }
        // The door narrows to the side, evenly.
        let widths = (0..60).map(|i| glimpse(vec3(i as f32 * 5.0, 1.6, 118.0)));
        let widths: Vec<f32> = widths.collect();
        assert!(widths.windows(2).all(|pair| pair[1] <= pair[0]));
        assert!(widths[0] > 0.25 && widths[59] == 0.0);
    }

    #[test]
    fn the_room_goes_and_comes_with_the_eye_in_both_cities() {
        for lift in [0.0, 30.0] {
            let mut app = App::new();
            app.add_systems(Update, leave_out_the_room);
            let world = app.world_mut();
            let pose = GlobalTransform::from_translation(Vec3::Y * lift);
            let room = world.spawn((Room, pose, Visibility::default())).id();
            let camera = world.spawn((PlayerCamera, pose)).id();
            for (at, drawn) in [
                (vec3(0.0, 1.6, 118.0), true),
                (vec3(72.0, 1.6, 0.0), false),
                (vec3(0.0, 1.6, 0.0), true),
                (vec3(-190.0, 22.0, 150.0), false),
            ] {
                let at = GlobalTransform::from_translation(at + Vec3::Y * lift);
                app.world_mut().entity_mut(camera).insert(at);
                app.update();
                let seen = app.world().get::<Visibility>(room).unwrap();
                assert_eq!(*seen != Visibility::Hidden, drawn, "{at:?}");
            }
        }
    }
}
