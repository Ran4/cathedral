//! Diffuse daylight from the underside of Bellfoot's entrance arch in rain.
//! Only the first patch of paving and the people crossing it catch this light.

use crate::{smart_actors::WorldClockState, weather::SmoothedWeather};
use bevy::{camera::visibility::VisibilitySystems, prelude::*};

const PEAK_LUMENS: f32 = 120_000.;

#[derive(Component)]
struct ArchBounce;

pub(super) fn install(app: &mut App) {
    // Use this frame's smoothed sky, including on the first frame after a load.
    app.add_systems(
        PostUpdate,
        reflect_daylight.before(VisibilitySystems::VisibilityPropagate),
    );
}

pub(super) fn reflected_sky() -> impl Bundle {
    // Just below the crown, looking down and inward. Even the outer rays
    // miss the west wall, the open slot by the stairs and the square.
    (
        Name::new("Daylight reflected by Bellfoot arch"),
        ArchBounce,
        Visibility::Hidden,
        SpotLight {
            color: Color::srgb(1., 0.94, 0.85),
            intensity: 0.,
            range: 3.60,
            radius: 0.30,
            inner_angle: 0.35,
            outer_angle: 0.53,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(37.05, 2.81, -163.34).looking_at(vec3(37.05, 0.85, -164.60), Vec3::Y),
    )
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn reflect_daylight(
    clock: Option<Res<WorldClockState>>,
    sky: Option<Res<SmoothedWeather>>,
    mut lamps: Query<(&mut SpotLight, &mut Visibility), With<ArchBounce>>,
) {
    let mut intensity = 0.;
    if let Some(clock) = clock.filter(|clock| clock.present)
        && let Some(sky) = sky
    {
        // Fade over the same morning and evening hours as the bread awning.
        // Leave the dry arch and the existing lanterns to the ordinary sky.
        let hour = (clock.fraction * 24.) as f32;
        let day = ease((hour - 6.).min(18. - hour));
        let cloud = ease((sky.cloud_cover - 0.60) / 0.36);
        intensity = PEAK_LUMENS * day * cloud * ease(sky.precipitation / 0.45);
    }
    for (mut light, mut visibility) in &mut lamps {
        if light.intensity != intensity {
            light.intensity = intensity;
        }
        visibility.set_if_neq(if intensity > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_cone_stays_inside_the_mouth_and_below_the_deck() {
        let mut world = World::new();
        let arch = world.spawn(reflected_sky());
        let light = arch.get::<SpotLight>().unwrap();
        let source = arch.get::<Transform>().unwrap();
        let p = source.translation;
        let forward = *source.forward();
        let angle = forward.angle_between(Vec3::NEG_Y);
        let edge = light.outer_angle;
        assert!(angle > edge && angle + edge < std::f32::consts::FRAC_PI_2);
        assert!(forward.x.abs() < 1e-5 && forward.z < 0.);
        // Extremal rays of the cone clipped to the range sphere.
        let half_width = light.range * edge.sin();
        assert!(p.x - half_width > 35.15 && p.x + half_width < 38.95);
        assert!(p.y < 2.88 && p.z < -163.32);
        assert!(p.z - light.range * (angle + edge).sin() > -166.56);
        assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);

        // Raised hand, face, feet and the paving on the way through.
        for point in [
            vec3(36.55, 1.83, -164.00),
            vec3(36.85, 1.62, -164.25),
            vec3(36.85, 0.05, -164.25),
            vec3(37.50, 0.05, -165.20),
        ] {
            assert!(p.distance(point) < light.range && forward.angle_between(point - p) < edge);
        }
    }

    #[test]
    fn only_the_arch_fades_with_daylight_cloud_and_rain() {
        let mut app = App::new();
        install(&mut app);
        let arch = app.world_mut().spawn(reflected_sky()).id();
        let other = app.world_mut().spawn(SpotLight::default()).id();
        let original = app.world().get::<SpotLight>(other).unwrap().intensity;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(arch),
            Some(&Visibility::Hidden)
        );
        app.init_resource::<SmoothedWeather>();
        for (hour, clouds, rain, fraction) in [
            (5., 1., 0.90, 0.),
            (6.5, 1., 0.90, 0.5),
            (12., 0.96, 0.45, 1.),
            (12., 0.78, 0.45, 0.5),
            (12., 1., 0.225, 0.5),
            (12., 1., 0., 0.),
            (12., 0.48, 0.90, 0.),
            (12., 0.06, 0., 0.),
            (17.5, 1., 0.90, 0.5),
            (18., 1., 0.90, 0.),
            (21.5, 1., 0.90, 0.),
        ] {
            app.insert_resource(WorldClockState {
                present: true,
                fraction: hour / 24.,
                ..default()
            });
            {
                let mut sky = app.world_mut().resource_mut::<SmoothedWeather>();
                sky.cloud_cover = clouds;
                sky.precipitation = rain;
            }
            app.update();
            let world = app.world();
            let intensity = world.get::<SpotLight>(arch).unwrap().intensity;
            assert!((intensity / PEAK_LUMENS - fraction).abs() < 1e-5);
            assert!(intensity <= PEAK_LUMENS);
            assert_eq!(
                world.get::<Visibility>(arch) == Some(&Visibility::Hidden),
                fraction == 0.
            );
            assert_eq!(world.get::<SpotLight>(other).unwrap().intensity, original);
        }
    }
}
