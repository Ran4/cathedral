//! Reflected daylight at the entrance and a hooded night light on the timber stair.

use crate::{smart_actors::WorldClockState, weather::SmoothedWeather};
use bevy::{camera::visibility::VisibilitySystems, prelude::*};

const PEAK_LUMENS: f32 = 410_000.;
const TURN_LUMENS: f32 = 2_400_000.;

#[derive(Component)]
pub(super) enum BellfootLight {
    Arch,
    Turn,
}

pub(super) fn install(app: &mut App) {
    // Use this frame's smoothed sky, including on the first frame after a load.
    app.add_systems(
        PostUpdate,
        illuminate_bellfoot.before(VisibilitySystems::VisibilityPropagate),
    );
}

pub(super) fn reflected_sky() -> impl Bundle {
    // Just below the crown, looking down and inward. Even the outer rays
    // miss the west wall, the open slot by the stairs and the square.
    (
        Name::new("Daylight reflected by Bellfoot arch"),
        BellfootLight::Arch,
        Visibility::Hidden,
        SpotLight {
            color: Color::srgb(1., 0.94, 0.85),
            intensity: 0.,
            range: 3.60,
            radius: 0.30,
            inner_angle: 0.40,
            outer_angle: 0.53,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(37.05, 2.81, -163.34).looking_at(vec3(37.05, 0.85, -164.60), Vec3::Y),
    )
}

pub(super) fn turn_lantern(lip: Vec3) -> impl Bundle {
    // The iron cheeks hide the pane. Cut the beam off above the girder
    // underneath the landing without allocating a shadow map.
    (
        Name::new("Bellfoot stair lantern"),
        BellfootLight::Turn,
        Visibility::Hidden,
        SpotLight {
            color: Color::srgb(1., 0.78, 0.48),
            intensity: 0.,
            range: 2.24,
            radius: 0.035,
            inner_angle: 0.35,
            outer_angle: 0.375,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(lip).looking_at(vec3(32.88, 4.66, -168.24), Vec3::Y),
    )
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn illuminate_bellfoot(
    clock: Option<Res<WorldClockState>>,
    sky: Option<Res<SmoothedWeather>>,
    mut lamps: Query<(&BellfootLight, &mut SpotLight, &mut Visibility)>,
) {
    let clock = clock.as_deref().filter(|clock| clock.present);
    let mut daylight = 0.;
    if let Some(clock) = clock
        && let Some(sky) = sky
    {
        // Fade over the same morning and evening hours as the bread awning.
        // Leave the dry arch and the existing lanterns to the ordinary sky.
        let hour = (clock.fraction * 24.) as f32;
        let day = ease((hour - 6.).min(18. - hour));
        let cloud = ease((sky.cloud_cover - 0.60) / 0.36);
        daylight = PEAK_LUMENS * day * cloud * ease(sky.precipitation / 0.45);
    }
    // Start at the walking lanterns' dusk threshold and fade in down to
    // the city's night floor. The arch and the stair never light together.
    let night = clock.map_or(0., |c| ease(((0.22 - c.brightness) / 0.17) as f32));
    for (kind, mut light, mut visibility) in &mut lamps {
        let intensity = match kind {
            BellfootLight::Arch => daylight,
            BellfootLight::Turn => TURN_LUMENS * night,
        };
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
    use crate::city::{MeshData, walking_levels};
    use cathedral_sim::{Office, WorldClock};

    #[test]
    fn turn_light_reaches_the_first_three_treads_and_stays_above_the_girder() {
        let lip = walking_levels::turn_lantern(&mut MeshData::default(), &mut MeshData::default());
        let mut world = World::new();
        let turn = world.spawn(turn_lantern(lip));
        let light = turn.get::<SpotLight>().unwrap();
        let source = turn.get::<Transform>().unwrap();
        assert_eq!(source.translation, lip);
        assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);
        let axis = *source.forward();
        for point in [
            vec3(33.25, 4.405, -168.16),
            vec3(33.25, 4.610, -168.48),
            vec3(33.25, 4.815, -168.80),
            vec3(33.25, 4.200, -167.96),
        ] {
            let ray = point - lip;
            assert!(ray.length() < light.range && axis.angle_between(ray) < light.inner_angle);
        }
        // Extreme rays of the cone on the range sphere. The tip is its
        // highest point and the whole cone points away from the post.
        let extent =
            |dir| light.range * (axis.angle_between(dir) - light.outer_angle).cos().max(0.);
        assert_eq!(extent(Vec3::Y), 0.);
        assert_eq!(extent(Vec3::X), 0.);
        assert!(lip.y - extent(Vec3::NEG_Y) > 3.96 + 0.059);
        assert!(lip.x - extent(Vec3::NEG_X) > 32.24);
        assert!(lip.z - extent(Vec3::NEG_Z) > -169.17);
        assert!(lip.z + extent(Vec3::Z) < -167.37);
    }

    #[test]
    fn turn_light_covers_the_visible_landing_and_misses_the_fourth_plank() {
        let lip = walking_levels::turn_lantern(&mut MeshData::default(), &mut MeshData::default());
        let mut world = World::new();
        let turn = world.spawn(turn_lantern(lip));
        let light = turn.get::<SpotLight>().unwrap();
        let axis = *turn.get::<Transform>().unwrap().forward();

        // On the descent the first tread hides 18 cm of the landing.
        // Check a visible patch beyond it, keeping it off the range cutoff.
        let eye = vec3(33.25, 8.007, -171.168);
        let landing = vec3(33.25, 4.20, -167.79);
        let patch = landing + Vec3::Y * 0.001;
        let hidden = vec3(33.25, patch.y, -167.96);
        assert!(walking_levels::bellfoot_deck_between(eye, hidden));
        assert!(!walking_levels::bellfoot_deck_between(eye, patch));
        assert!(!walking_levels::bellfoot_deck_between(lip, patch));
        assert!(axis.angle_between(landing - lip) < light.inner_angle);
        assert!(light.range - lip.distance(landing) > 0.060);

        let fourth = vec3(33.25, 5.02, -169.12);
        for p in [landing, fourth] {
            let (y, _) = walking_levels::rain_surface(p.x, p.z).unwrap();
            assert!((y - p.y).abs() < 0.0001);
        }
        assert!(axis.angle_between(fourth - lip) > light.outer_angle);
        // The near bevel is closer to the axis than the tread centre.
        let bevel = vec3(32.69, 5.008, -168.96) - lip;
        assert!(bevel.length() < light.range && axis.angle_between(bevel) > light.outer_angle);

        // A plane through the lamp and the lower front edge separates
        // the whole 85 mm plank from the cone, across the full stair width.
        let edge = fourth + vec3(0., -0.085, 0.16) - lip;
        let toward_plank = vec3(0., -edge.z, edge.y).normalize();
        assert!(axis.dot(toward_plank) < -light.outer_angle.sin());
    }

    #[test]
    fn the_turn_fades_at_dark_and_goes_out_on_a_daytime_load() {
        let mut app = App::new();
        install(&mut app);
        let turn = app.world_mut().spawn(turn_lantern(Vec3::ZERO)).id();
        let arch = app.world_mut().spawn(reflected_sky()).id();
        let other = app.world_mut().spawn(SpotLight::default()).id();
        let original = app.world().get::<SpotLight>(other).unwrap().intensity;
        let mut sky = SmoothedWeather::default();
        sky.cloud_cover = 1.;
        sky.precipitation = 0.9;
        app.insert_resource(sky);
        let clock = WorldClock::new(86400., Office::HighWick, 2, 0.05);
        // Continue through the next morning, then load noon from midnight.
        for (hour, expected) in [
            (12., 0.),
            (17.5, 0.),
            (20.25, 0.),
            (20.65, 0.5),
            (21., 1.),
            (29., 1.),
            (29.13, 0.5),
            (29.5, 0.),
            (24., 1.),
            (12., 0.),
        ] {
            let now = (hour - 12.) * 3600.;
            app.insert_resource(WorldClockState {
                present: true,
                fraction: clock.at(now).fraction,
                brightness: clock.brightness(now),
                ..default()
            });
            app.update();
            let world = app.world();
            let intensity = world.get::<SpotLight>(turn).unwrap().intensity;
            assert!((intensity / TURN_LUMENS - expected).abs() < 0.04);
            assert_eq!(intensity == 0., expected == 0.);
            assert_eq!(
                world.get::<Visibility>(turn) == Some(&Visibility::Hidden),
                expected == 0.
            );
            assert!(intensity == 0. || world.get::<SpotLight>(arch).unwrap().intensity == 0.);
            assert_eq!(world.get::<SpotLight>(other).unwrap().intensity, original);
        }
    }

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

        // Fill the raised palm on the oblique approach, leaving a soft
        // border before the existing cut-off at the entrance.
        let palm = vec3(36.73, 1.49, -163.74);
        let palm_angle = forward.angle_between(palm - p);
        assert!(p.distance(palm) < light.range && palm_angle < light.inner_angle);
        assert!(edge - light.inner_angle >= 0.12);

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
            // Drizzle at 0.20, then a dry overcast sky.
            (12., 0.88, 0.20, 0.364383),
            (12., 0.92, 0., 0.),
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
            assert!(intensity <= 410_000.);
            assert_eq!(
                world.get::<Visibility>(arch) == Some(&Visibility::Hidden),
                fraction == 0.
            );
            assert_eq!(world.get::<SpotLight>(other).unwrap().intensity, original);
        }
    }
}
