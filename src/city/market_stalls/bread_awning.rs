//! Averil's counter has its own pitch, separate from the twelve fixture
//! stalls. The dry strip on the east is where a visitor can join the group.

use super::*;
use crate::smart_actors::WorldClockState;
use bevy::camera::visibility::VisibilitySystems;

// wickmarket_bread_awning in the social shelter map. The cover grid is
// coarser than the gap between this and the provisions pitch.
pub(crate) const CENTRE: Vec2 = Vec2::new(-14., 250.);
const HALF: Vec2 = Vec2::new(3.2, 2.4);
const RAISE: f32 = 0.32;

pub(crate) fn height(x: f32, z: f32) -> Option<f32> {
    let p = Vec2::new(x, z);
    if p.cmplt(CENTRE - HALF).any() || p.cmpgt(CENTRE + HALF).any() {
        return None;
    }
    let uv = (p - CENTRE) / HALF;
    Some(RAISE + sheet_height(uv.x, uv.y))
}

pub(super) fn cloth_pose() -> Transform {
    Transform::from_xyz(CENTRE.x, RAISE, CENTRE.y).with_scale(Vec3::new(
        HALF.x / CLOTH_HALF.x,
        1.,
        HALF.y / CLOTH_HALF.y,
    ))
}

fn poles() -> MeshData {
    let mut wood = MeshData::default();
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let top = vec3(x * (HALF.x - 0.05), EAVE + RAISE, z * (HALF.y - 0.05));
            wood.set_brush([2.5, 2.1, 1.8]);
            spar(&mut wood, top.with_y(0.), top + Vec3::Y * 0.09, 0.08);
            // A pair of bindings just below the hem and a broad foot.
            wood.set_brush([1.2, 1.0, 0.85]);
            block(&mut wood, top.with_y(0.10), vec3(0.115, 0.20, 0.115));
            for drop in [0.20, 0.26] {
                block(&mut wood, top - Vec3::Y * drop, vec3(0.10, 0.036, 0.10));
            }
        }
    }
    wood
}

#[derive(Component)]
struct ReflectedSky;

pub(in crate::city) fn install(app: &mut App) {
    // The weather pass has already set the outdoor fill in Update.
    app.add_systems(
        PostUpdate,
        reflect_sky.before(VisibilitySystems::VisibilityPropagate),
    );
}

fn bounce(#[cfg(test)] lift: f32) -> impl Bundle {
    // Keep the canvas's hard sun shadow. Approximate the diffuse return
    // from its pale underside at the open, eastern edge. Even the highest
    // ray points down. The far edge falls short of the provisions pitch.
    let x = CENTRE.x + 1.8;
    let y = height(x, CENTRE.y).unwrap() - 0.02;
    #[cfg(test)]
    let y = y + lift;
    (
        Name::new("Daylight reflected by the bread awning"),
        ReflectedSky,
        Visibility::Hidden,
        SpotLight {
            color: Color::srgb(1., 0.94, 0.85),
            intensity: 0.,
            range: 4.45,
            radius: 0.48,
            inner_angle: 0.69,
            outer_angle: 0.89,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(x, y, CENTRE.y).looking_to(vec3(-0.75, -1., 0.), Vec3::Y),
    )
}

fn reflect_sky(
    clock: Option<Res<WorldClockState>>,
    sky: Option<Res<GlobalAmbientLight>>,
    mut lamps: Query<(&mut SpotLight, &mut Visibility), With<ReflectedSky>>,
) {
    let mut intensity = 0.;
    if let Some(clock) = clock.filter(|c| c.present)
        && let Some(sky) = sky
    {
        // Ease in before Dayspring and out before Lamplight. At the
        // camera's EV 12.8 the Highmarket downpour gives about 900 klm,
        // or 8 klux on a surface facing the opening 2.7 m away.
        let hour = (clock.fraction * 24.) as f32;
        let daylight = (hour - 6.).min(18. - hour).clamp(0., 1.);
        intensity = daylight * (sky.brightness * 14_000.).clamp(0., 1_200_000.);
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

pub(in crate::city) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    #[cfg(test)] trial: Option<&crate::city::terrain_trial::View>,
) {
    let (cloth, foot) = (cloth_pose(), Vec3::new(CENTRE.x, 0., CENTRE.y));
    #[cfg(test)]
    let lift = trial.map_or(0., |view| view.ground(CENTRE));
    #[cfg(test)]
    let (cloth, foot) = (
        cloth.with_translation(cloth.translation + Vec3::Y * lift),
        foot + Vec3::Y * lift,
    );
    // Same two-sided patched hemp and hem as the market. The name puts
    // it in the existing sky and shadow sight tests. No solid stall box.
    spawn_mesh_named(
        commands,
        &meshes.add(canopy([1.16, 1.03, 0.78]).into_mesh()),
        &materials.canvas,
        cloth,
        "Stall awning",
    );
    spawn_mesh_named(
        commands,
        &meshes.add(poles().into_mesh()),
        &materials.timber,
        Transform::from_translation(foot),
        "Bread awning poles",
    );
    commands.spawn(bounce(
        #[cfg(test)]
        lift,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::{CoverMaterial, PrecipitationOcclusionMap};
    use cathedral_sim as sim;

    #[test]
    fn reflected_sky_reaches_the_waiting_faces_and_fades_without_lighting_the_square_at_night() {
        let mut app = App::new();
        install(&mut app);
        let id = app.world_mut().spawn(bounce(0.)).id();
        let other = app.world_mut().spawn(SpotLight::default()).id();
        let untouched = app.world().get::<SpotLight>(other).unwrap().intensity;
        app.insert_resource(WorldClockState {
            present: true,
            fraction: 11. / 24.,
            ..default()
        })
        .insert_resource(GlobalAmbientLight {
            brightness: 66.,
            ..default()
        });
        app.update();
        let w = app.world();
        let light = w.get::<SpotLight>(id).unwrap();
        let source = w.get::<Transform>(id).unwrap();
        let p = source.translation;
        let forward = *source.forward();
        assert!(p.y < height(p.x, p.z).unwrap() && p.x - light.range > -16.75);
        assert!(forward.angle_between(Vec3::NEG_Y) + light.outer_angle < TAU / 4.);
        assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);
        assert_eq!(w.get::<Visibility>(id), Some(&Visibility::Inherited));
        // The near hand, the far side of the real group and the loaves.
        for at in [
            vec3(-13.55, 1.55, 251.),
            vec3(-15.61, 1.51, 249.),
            vec3(-14.475, 1., 251.575),
        ] {
            assert!(
                p.distance(at) < light.range && forward.angle_between(at - p) < light.outer_angle
            );
        }
        let overcast = light.intensity;
        assert!(overcast > 0.);
        app.world_mut()
            .resource_mut::<GlobalAmbientLight>()
            .brightness = 110.;
        app.update();
        let day = app.world().get::<SpotLight>(id).unwrap().intensity;
        assert!(day > overcast);
        for (hour, amount) in [(17.5, 0.5), (18., 0.), (2., 0.), (11., 1.)] {
            app.world_mut().resource_mut::<WorldClockState>().fraction = hour / 24.;
            app.update();
            let w = app.world();
            assert_eq!(w.get::<SpotLight>(id).unwrap().intensity, day * amount);
            assert_eq!(
                w.get::<Visibility>(id) == Some(&Visibility::Hidden),
                amount == 0.
            );
            assert_eq!(w.get::<SpotLight>(other).unwrap().intensity, untouched);
            assert_eq!(w.resource::<GlobalAmbientLight>().brightness, 110.);
        }
    }

    #[test]
    fn the_rendered_sheet_stops_rain_right_out_to_the_dry_walk_in_strip() {
        let map = PrecipitationOcclusionMap::default();
        let places =
            sim::ShelterMap::from_json_str(include_str!("../../../assets/world/shelters.json"))
                .unwrap();
        let bread = places
            .shelters()
            .iter()
            .find(|s| s.id == "wickmarket_bread_awning")
            .unwrap();
        assert_eq!(bread.capacity, 5);
        let mut lowest = f32::INFINITY;
        for v in canopy([1.; 3]).positions {
            let p = cloth_pose().transform_point(v.into());
            lowest = lowest.min(p.y);
            let roof = map.sample(p.x, p.z);
            assert_eq!(roof.material, CoverMaterial::Canvas);
            // The edging hangs down from (and casts no rain above) the sheet.
            assert!((-0.001..0.196).contains(&(roof.impact_y - p.y)));
            assert!(!map.is_sheltered(p.with_y(roof.impact_y + 0.1)));
        }
        assert!(lowest > 2.45);
        for x in [-17.19, -14., -11.9, -11.21, -10.81, -10.79] {
            for z in [247.59, 247.61, 249.875, 251.6, 252.39, 252.41] {
                let p = vec3(x, 1.56, z);
                let social = bread.contains(p.as_dvec3());
                assert_eq!(height(x, z).is_some(), social, "{p}");
                // A separate canvas immediately west covers the provisions stall.
                if x > -16. || z >= 250. {
                    assert_eq!(map.is_sheltered(p), social, "{p}");
                }
            }
        }
        assert!(!map.is_sheltered(vec3(-17.21, 1.56, 251.5)));
    }

    #[test]
    fn corner_posts_leave_the_counter_the_queue_and_both_exits_open() {
        let posts = poles().positions;
        let clear = |p: Vec2| {
            assert!(
                posts
                    .iter()
                    .all(|v| (Vec3::from_array(*v).xz() + CENTRE - p).abs().max_element() > 0.4),
                "{p}"
            );
        };
        let pitch = vec2(-13.875, 249.875);
        clear(pitch - Vec2::X * 0.75);
        let front = pitch + Vec2::X * 0.75;
        for i in 0..=12 {
            let step = i as f32 * 0.5;
            clear(front + Vec2::X * step);
            clear(front + vec2(step, -0.38));
            clear(front + Vec2::Y * (step * 0.5 - 1.5));
        }
        // The board sits across the pitch at fifty degrees. All four
        // corners of its planks must be dry and free of the posts.
        for x in [-0.67, 0.67] {
            for z in [-0.31, 0.31] {
                let p = pitch
                    + vec2(-0.6, 1.7)
                    + (Quat::from_rotation_y(50_f32.to_radians()) * vec3(x, 0., z)).xz();
                clear(p);
                assert!(height(p.x, p.y).is_some());
            }
        }
    }
}
