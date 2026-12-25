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
/// How much wider and deeper than a stand's it is.
pub(super) const WIDER: Vec2 = Vec2::new(HALF.x / CLOTH_HALF.x, HALF.y / CLOTH_HALF.y);
/// The oak of the stalls round it, which `scripts/wickmarket` has half as light as the houses.
/// One stands beside these to buy bread, so they are a little lighter.
const OAK: [f32; 3] = [0.38, 0.365, 0.345];
const HEMP: [f32; 3] = [0.88, 0.82, 0.62];

pub(crate) fn height(x: f32, z: f32) -> Option<f32> {
    let p = Vec2::new(x, z);
    if p.cmplt(CENTRE - HALF).any() || p.cmpgt(CENTRE + HALF).any() {
        return None;
    }
    let uv = (p - CENTRE) / HALF;
    Some(RAISE + sheet_height(uv.x, uv.y))
}

pub(super) fn cloth_pose() -> Transform {
    Transform::from_xyz(CENTRE.x, RAISE, CENTRE.y).with_scale(Vec3::new(WIDER.x, 1., WIDER.y))
}

/// One course of a hewn timber: eight faces between two outlines, each a middle, half a
/// breadth and how much of the corners is gone. `along` is how the grain goes over a face.
fn course(mesh: &mut MeshData, [low, high]: [(Vec3, f32, f32); 2], along: impl Fn(Vec3) -> Vec3) {
    let corner = |(middle, half, gone): (Vec3, f32, f32), k: usize| {
        let edge = half - gone;
        let (x, z) = [(edge, half), (half, edge)][k % 2];
        // Two corners to a quarter of the way round.
        middle + Quat::from_rotation_y(TAU * 0.25 * (k / 2) as f32) * vec3(x, 0., z)
    };
    for k in 0..8 {
        let next = (k + 1) % 8;
        let points = [
            corner(low, k),
            corner(low, next),
            corner(high, next),
            corner(high, k),
        ];
        let out = (points[1] - points[0]).cross(points[3] - points[0]);
        let out = out * out.dot(points[0] + points[1] - low.0 * 2.).signum();
        let first = mesh.positions.len();
        mesh.facing_quad(points, out, [Vec2::ZERO; 4]);
        grain(mesh, first..first + 4, along(out.normalize()));
    }
}

/// Four poles, hewn by hand from young oaks, that carry the corners of the sheet.
pub(super) fn poles() -> MeshData {
    let mut wood = MeshData::default();
    for (n, (x, z)) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
        .into_iter()
        .enumerate()
    {
        let first = wood.positions.len();
        let height = EAVE + RAISE + 0.09;
        // It bends a finger's breadth, tapers, and is nowhere quite as thick as elsewhere.
        let turn = n as f32 * 1.7;
        let outline = |t: f32| {
            let bend = vec2((t * 4.1 + turn).sin(), (t * 3.3 + turn * 2.3).cos());
            let bend = bend * 0.016 * (t * TAU * 0.5).sin();
            let half = (0.050 - 0.010 * t) * (1. + 0.05 * (t * 9. + turn).sin());
            (vec3(bend.x, t * height, bend.y), half, half * 0.3)
        };
        // Up the face, also where that leans.
        let up = |out: Vec3| out.cross(Vec3::Y).cross(out).normalize();
        wood.set_brush(OAK);
        for pair in [-0.015, 0.16, 0.36, 0.58, 0.80, 1.].windows(2) {
            course(&mut wood, [outline(pair[0]), outline(pair[1])], up);
        }
        let head = outline(1.);
        let point = (head.0 + Vec3::Y * 0.02, 0.003, 0.001);
        course(&mut wood, [head, point], up);
        // A block round the foot keeps it from sinking between the stones.
        wood.set_brush(OAK.map(|c| c * 0.8));
        let block = |y: f32, half: f32| (Vec3::Y * y, half, 0.012);
        course(&mut wood, [block(-0.04, 0.082), block(0.13, 0.078)], up);
        course(&mut wood, [block(0.13, 0.078), block(0.15, 0.035)], up);
        // The rope that holds the corner of the sheet goes round it below the hem.
        wood.set_brush(HEMP);
        for k in 0..4 {
            let y = EAVE + RAISE - 0.275 + 0.021 * k as f32;
            let coil = |y: f32, thick: f32| {
                let (middle, half, gone) = outline(y / height);
                (middle, half + thick, gone + thick * 0.6)
            };
            let round = |out: Vec3| out.cross(Vec3::Y).normalize();
            let [under, belly, over] = [coil(y, 0.), coil(y + 0.0105, 0.014), coil(y + 0.021, 0.)];
            course(&mut wood, [under, belly], round);
            course(&mut wood, [belly, over], round);
        }
        // Only now does it go to its corner. Far from the middle of the mesh the picture would
        // jump aside from one course to the next. A young tree has a finer grain than the oaks
        // in the houses, and each has its own.
        let foot = vec3(x * (HALF.x - 0.05), 0., z * (HALF.y - 0.05));
        place(&mut wood, first, foot, Quat::IDENTITY);
        for uv in &mut wood.uvs[first..] {
            *uv = uv.map(|c| c * 2. + 0.37 * n as f32);
        }
    }
    // The street has splashed up on them.
    for (color, at) in wood.colors.iter_mut().zip(&wood.positions) {
        let clean = 0.68 + 0.32 * (at[1] / 0.6).clamp(0., 1.);
        for c in &mut color[..3] {
            *c *= clean;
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

fn bounce(lift: f32) -> impl Bundle {
    // Keep the canvas's hard sun shadow. Approximate the diffuse return
    // from its pale underside at the open, eastern edge. Even the highest
    // ray points down. The far edge falls short of the provisions pitch.
    let x = CENTRE.x + 1.8;
    let y = height(x, CENTRE.y).unwrap() - 0.02;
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
    oak: &Handle<StandardMaterial>,
    trial: Option<&crate::city::terrain_trial::View>,
) {
    let (cloth, foot) = (cloth_pose(), Vec3::new(CENTRE.x, 0., CENTRE.y));
    let lift = trial.map_or(0., |view| view.ground(CENTRE));
    let (cloth, foot) = (
        cloth.with_translation(cloth.translation + Vec3::Y * lift),
        foot + Vec3::Y * lift,
    );
    // Same two-sided patched hemp and hem as the market. The name puts
    // it in the existing sky and shadow sight tests. No solid stall box.
    spawn_mesh_named(
        commands,
        &meshes.add(canopy([0.92, 0.98, 1.20], WIDER).into_mesh()),
        &materials.canvas,
        cloth,
        "Stall awning",
    );
    let poles = poles().into_mesh().with_generated_tangents();
    let poles = poles.expect("every corner has its place on the picture");
    spawn_mesh_named(
        commands,
        &meshes.add(poles),
        oak,
        Transform::from_translation(foot),
        "Bread awning poles",
    );
    commands.spawn(bounce(lift));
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
        for v in canopy([1.; 3], WIDER).positions {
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
        // They stand under the corners of the sheet, from the street up through it.
        for v in &posts {
            let off = (Vec2::new(v[0].abs(), v[2].abs()) - (HALF - 0.05)).abs();
            assert!(off.max_element() < 0.09, "{v:?}");
        }
        let highest = posts.iter().map(|v| v[1]).fold(0., f32::max);
        assert!(posts.iter().any(|v| v[1] < 0.) && highest > EAVE + RAISE);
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
