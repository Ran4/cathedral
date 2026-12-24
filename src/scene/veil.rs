//! The fog in the west door. Nothing in the room stands in the fog of the town (`indoors` in
//! `scene.rs`), so from afar the open door would hang in the fog as a brown box. A veil in it
//! takes the colour of the fog and covers as much as the fog does on the way there. It is
//! seen from the street alone and is gone before anybody reaches it.
//!
//! Shadows of the sun are drawn within 320 m of the eye (`build_lighting`). Further off its light
//! fell through roof and vault, and floor and altar shone white in the door. The apse ends 175 m
//! behind it. So from [`BEYOND`] on the veil hides the room and shows its dusk instead, and
//! nothing of it is drawn: `glimpse.rs`.
//!
//! The banks of morning fog (`weather/render.rs`) do not stop at it but go on through the nave,
//! so in them the door is still a little darker than the front.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{Fabric, day_share};
use crate::{
    city::cathedral::inside::VEIL, controller::PlayerCamera, smart_actors::WorldClockState,
};

/// Where the room begins to give way to its dusk, and where it has gone, in metres.
pub(super) const BEYOND: [f32; 2] = [138.0, 165.0];
/// What an eye far off, straight before the door, makes of the room at noon, and what the lamps
/// add at any hour. It is darker than the room itself, or the door would look walled up.
const DUSK: LinearRgba = LinearRgba::rgb(0.1, 0.068, 0.041);
const LAMPS: LinearRgba = LinearRgba::rgb(0.02, 0.009, 0.003);

#[derive(Component)]
pub(super) struct Veil;

pub(super) fn hang_veil(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let [low, high] = VEIL;
    let size = high - low;
    commands.spawn((
        Name::new("Fog in the west door"),
        // It faces the street, and its back is not drawn.
        Mesh3d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::NONE,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })),
        Transform::from_translation((low + high) / 2.0),
        Visibility::Hidden,
        NotShadowCaster,
        Fabric,
        Veil,
    ));
}

pub(super) fn follow_fog(
    clock: Option<Res<WorldClockState>>,
    camera: Single<(&GlobalTransform, &DistanceFog), With<PlayerCamera>>,
    veil: Single<
        (
            &GlobalTransform,
            &MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        With<Veil>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (eye, fog) = camera.into_inner();
    let (pose, material, mut seen) = veil.into_inner();
    let eye = eye.translation() - pose.translation();
    let half = (VEIL[1] - VEIL[0]) / 2.0;
    let far = eye.distance(eye.clamp(-half, half));
    let (fogged, gone) = if eye.z > 0.0 {
        let share = (far - BEYOND[0]) / (BEYOND[1] - BEYOND[0]);
        (cover(fog, far), share.clamp(0.0, 1.0))
    } else {
        (0.0, 0.0)
    };
    let cover = fogged + (1.0 - fogged) * gone;
    // In steps too small to see, so that the material rests while nothing moves.
    let alpha = (cover * 255.0).round() as u8;
    seen.set_if_neq(if alpha > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    // From before the door one sees the bright floor, from beside only the dark piers.
    let ahead = (eye.z / eye.length()).max(0.0);
    // The shader lays the fog over this once more. What is left of the dusk then is right.
    let dusk = DUSK * (day_share(clock.as_deref()) * ahead) + LAMPS;
    let mist = fog.color.to_linear() * (fogged * (1.0 - gone));
    let color = Color::from((mist + dusk * gone) * (1.0 / cover.max(1e-6)));
    let [r, g, b, _] = color.to_srgba().to_u8_array();
    let color = Color::srgba_u8(r, g, b, alpha);
    if alpha > 0
        && materials
            .get(&material.0)
            .is_some_and(|m| m.base_color != color)
        && let Some(mut veil) = materials.get_mut(&material.0)
    {
        veil.base_color = color;
    }
}

/// How much of a thing this far away the fog covers: the sum in Bevy's `fog.wgsl`. The town
/// has no other kind of fog.
fn cover(fog: &DistanceFog, far: f32) -> f32 {
    let FogFalloff::ExponentialSquared { density } = fog.falloff else {
        return 0.0;
    };
    fog.color.alpha() * (1.0 - (-(far * density).powi(2)).exp())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How the veil looks at noon from here, if it is seen at all, with the church this much
    /// higher.
    fn veil_from(eye: Vec3, sight: f32, lift: f32) -> Option<Srgba> {
        let mut app = App::new();
        app.insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<StandardMaterial>::default())
            .add_systems(
                Startup,
                |mut commands: Commands,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<StandardMaterial>>| {
                    hang_veil(&mut commands, &mut meshes, &mut materials);
                },
            )
            .add_systems(Update, follow_fog);
        app.world_mut().spawn((
            PlayerCamera,
            GlobalTransform::from_translation(eye + Vec3::Y * lift),
            DistanceFog {
                color: Color::srgb(0.5, 0.6, 0.7),
                falloff: FogFalloff::from_visibility_squared(sight),
                ..default()
            },
        ));
        app.update();
        let world = app.world_mut();
        let mut veil = world.query_filtered::<(&mut GlobalTransform, &Transform), With<Veil>>();
        let (mut pose, at) = veil.single_mut(world).unwrap();
        *pose = GlobalTransform::from_translation(at.translation + Vec3::Y * lift);
        app.update();
        let world = app.world_mut();
        let mut veil =
            world.query_filtered::<(&MeshMaterial3d<StandardMaterial>, &Visibility), With<Veil>>();
        let (material, seen) = veil.single(world).unwrap();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let material = materials.get(&material.0).unwrap();
        (*seen != Visibility::Hidden).then(|| material.base_color.to_srgba())
    }

    #[test]
    fn the_veil_is_as_thick_as_the_fog_before_the_door_and_gone_within_it() {
        const RAIN: f32 = 100.0;
        for lift in [0.0, 30.0] {
            // As far off as one sees at all, a twentieth is left of anything.
            let far = veil_from(vec3(0.0, 1.6, VEIL[1].z + RAIN), RAIN, lift).unwrap();
            assert!((far.alpha - 0.95).abs() < 0.005, "{far:?}");
            assert!(
                (far.blue - 0.7).abs() < 0.005 && far.red < far.green,
                "{far:?}"
            );
            // From the roofs of the Wickmarket nothing of the room is left in the rain.
            let roofs = veil_from(vec3(-20.0, 26.0, 330.0), RAIN, lift).unwrap();
            assert!(roofs.alpha > 0.995, "{roofs:?}");
            // On a clear day the open door is seen from the Gradine.
            let clear = veil_from(vec3(0.0, 1.6, 118.0), 500.0, lift).unwrap();
            assert!(clear.alpha < 0.03, "{clear:?}");
            // From the roofs of the Wickmarket on a clear day it is closed, and dusky.
            let dusk = veil_from(vec3(-20.0, 26.0, 330.0), 700.0, lift).unwrap();
            assert!(dusk.alpha > 0.995 && dusk.red < 0.5, "{dusk:?}");
            assert!(dusk.red > dusk.green && dusk.green > dusk.blue, "{dusk:?}");
            // From over the roofs beside the church the door is darker still.
            let beside = veil_from(vec3(-190.0, 22.0, 150.0), 700.0, lift).unwrap();
            assert!(beside.alpha > 0.995, "{beside:?}");
            assert!(beside.red < 0.8 * dusk.red, "{beside:?} {dusk:?}");
            // It thins out towards the door and is not there within.
            let near = veil_from(vec3(2.0, 1.6, VEIL[1].z + 6.0), RAIN, lift);
            assert!(near.is_none_or(|veil| veil.alpha < 0.02), "{near:?}");
            for z in [VEIL[1].z + 1.0, VEIL[1].z - 0.1, 40.0, -70.0] {
                assert_eq!(veil_from(vec3(-1.0, 1.6, z), RAIN, lift), None);
            }
        }
    }
}
