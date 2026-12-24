//! The colours that the sun lays on the floor through the painted glass: every low window
//! and every rose, drawn once more where its light falls.

use crate::{city::cathedral::inside, scene::Sun};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, light_consts::lux},
    math::vec2,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

/// How much of the colour is added to the floor in full sun.
const STRENGTH: f32 = 0.42;
/// A finger over the highest slab of the floor.
const OVER_FLOOR: f32 = 0.07;
/// The front edge of the organ loft and the top of its rail. What meets it does not reach
/// the floor.
const LOFT: Vec2 = vec2(72.9, 17.);

/// Corners of glass, three to a pane: where they are, their place in the picture and the
/// way into the church.
type Glass = Vec<(Vec3, Vec2, Vec3)>;

/// One picture of glass, and the mesh of its colours on the floor.
struct Stain {
    glass: Glass,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    entity: Entity,
}

#[derive(Resource)]
pub(in crate::scene) struct Stains {
    parts: Vec<Stain>,
    /// The way to the sun and its strength, as they were drawn last.
    drawn: Option<(Vec3, f32)>,
}

/// The unit disc of a round window as panes.
fn disc(pane: Transform) -> Glass {
    const RINGS: usize = 7;
    const PARTS: usize = 40;
    let inward = pane.rotation * Vec3::Z;
    let corner = |ring: usize, part: usize| {
        let at = Vec2::from_angle(TAU * part as f32 / PARTS as f32) * ring as f32 / RINGS as f32;
        let uv = vec2(0.5 + at.x / 2., 0.5 - at.y / 2.);
        (pane.transform_point(at.extend(0.)), uv, inward)
    };
    let mut glass = Glass::new();
    for ring in 0..RINGS {
        for part in 0..PARTS {
            let [a, b] = [part, part + 1].map(|part| corner(ring, part));
            let [d, c] = [part, part + 1].map(|part| corner(ring + 1, part));
            glass.extend([a, d, c, a, c, b]);
        }
    }
    glass
}

/// Where the light through one corner of the glass meets the floor, if it does: within the
/// room the window belongs to, with no wall or loft between.
fn falls(at: Vec3, sun: Vec3) -> Option<Vec3> {
    let on_floor = at - sun * ((at.y - OVER_FLOOR) / sun.y);
    let side = at.x.signum();
    let x = on_floor.x * side;
    let arm = (-37.7..-8.3).contains(&on_floor.z);
    let free = if at.z > 70. {
        let past_loft = at - sun * ((at.y - LOFT.y) / sun.y);
        on_floor.x.abs() < 12. && on_floor.z > -80. && past_loft.z < LOFT.x
    } else if at.x.abs() > 60. {
        arm && (17.5..65.8).contains(&x)
    } else if at.x.abs() > 46. {
        arm && (43.5..65.8).contains(&x)
    } else {
        !arm && (14.8..42.8).contains(&x) && (-81.8..77.2).contains(&on_floor.z)
    };
    free.then_some(on_floor)
}

/// The panes that the sun shines through, laid on the floor.
fn lay(glass: &Glass, sun: Vec3) -> (Vec<Vec3>, Vec<Vec2>) {
    let (mut points, mut pictures) = (Vec::new(), Vec::new());
    if sun.y < 0.12 {
        return (points, pictures);
    }
    for pane in glass.chunks_exact(3) {
        // It has to stand outside the window, and not merely graze it.
        if pane[0].2.dot(sun) > -0.12 {
            continue;
        }
        if let [Some(a), Some(b), Some(c)] = [pane[0], pane[1], pane[2]].map(|p| falls(p.0, sun)) {
            points.extend([a, b, c]);
            pictures.extend([pane[0].1, pane[1].1, pane[2].1]);
        }
    }
    (points, pictures)
}

fn mesh(points: Vec<Vec3>, pictures: Vec<Vec2>) -> Mesh {
    let n = points.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pictures)
    .with_inserted_indices(Indices::U32((0..n as u32).collect()))
}

/// Sets up the colours, unseen until the sun is in a window. `low` are the panes of the tall
/// windows near the floor; `pictures` are their glass and that of the round ones.
pub(in crate::scene) fn spawn_stains(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    low: Glass,
    pictures: [Handle<Image>; 2],
) {
    let round: Glass = inside::roses().into_iter().flat_map(disc).collect();
    let mut parts = Vec::new();
    for (glass, picture) in [low, round].into_iter().zip(pictures) {
        // A mesh without corners cannot be sent to the card.
        let bare = meshes.add(mesh(vec![Vec3::ZERO; 3], vec![Vec2::ZERO; 3]));
        let material = materials.add(StandardMaterial {
            base_color: Color::BLACK,
            base_color_texture: Some(picture),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        });
        let entity = commands
            .spawn((
                Name::new("Colours of the glass on the floor"),
                Mesh3d(bare.clone()),
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                NotShadowCaster,
                NoFrustumCulling,
                crate::scene::Fabric,
            ))
            .id();
        parts.push(Stain {
            glass,
            mesh: bare,
            material,
            entity,
        });
    }
    commands.insert_resource(Stains { parts, drawn: None });
}

/// Follows the sun in steps of a quarter of a degree, some seconds apart.
pub(in crate::scene) fn follow_sun(
    sun: Query<(&Transform, &DirectionalLight), With<Sun>>,
    stains: Option<ResMut<Stains>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut seen: Query<&mut Visibility>,
) {
    let (Ok((pose, light)), Some(mut stains)) = (sun.single(), stains) else {
        return;
    };
    let way = pose.back().as_vec3();
    // The moon is the same lamp, with up to a sixth of the sun's strength, and lays no
    // colours: `weather/render/moon.rs`.
    let strength = ((light.illuminance / lux::RAW_SUNLIGHT - 0.17) / 0.83).clamp(0., 1.);
    let strength = (strength * 32.).round() / 32.;
    if stains
        .drawn
        .is_some_and(|(old, power)| old.distance(way) < 0.0045 && power == strength)
    {
        return;
    }
    stains.drawn = Some((way, strength));
    for part in &stains.parts {
        let (points, pictures) = if strength > 0. {
            lay(&part.glass, way)
        } else {
            default()
        };
        if let Ok(mut visible) = seen.get_mut(part.entity) {
            visible.set_if_neq(if points.is_empty() {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
        if points.is_empty() {
            continue;
        }
        if let Some(mut laid) = meshes.get_mut(&part.mesh) {
            *laid = mesh(points, pictures);
        }
        if let Some(mut material) = materials.get_mut(&part.material) {
            let k = STRENGTH * strength;
            material.base_color = Color::linear_rgb(k, k * 0.95, k * 0.86);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::vec3;

    #[test]
    fn the_sun_goes_round_the_church_and_its_colours_with_it() {
        // As `weather` has it: before the west front at noon, on the side of +x three hours
        // earlier and on that of -x three hours later.
        let (_, low) = inside::batches();
        let round: Glass = inside::roses().into_iter().flat_map(disc).collect();
        let area = |points: &[Vec3]| -> f32 {
            points
                .chunks_exact(3)
                .map(|p| (p[1] - p[0]).cross(p[2] - p[0]).length() / 2.)
                .sum()
        };
        // The Great Rose lies in the nave, clear of the organ loft.
        let (noon, _) = lay(&round, vec3(0., 0.909, 0.416));
        assert!((50.0..90.0).contains(&area(&noon)), "{}", area(&noon));
        assert!(noon.iter().all(|p| p.x.abs() < 12. && p.z < 69.));
        // Afternoon and morning: the aisles and the arm on the side of the sun.
        for side in [-1., 1.] {
            let sun = vec3(side * 0.649, 0.730, 0.216);
            for glass in [&low, &round] {
                let (points, pictures) = lay(glass, sun);
                assert_eq!(points.len(), pictures.len());
                assert!(area(&points) > 30., "{}", area(&points));
                assert!(points.iter().all(|p| p.x * side > 14.));
            }
        }
        // Nothing with the sun behind the choir or on the horizon.
        assert!(lay(&round, vec3(0., 0.9, -0.43)).0.is_empty());
        assert!(lay(&low, vec3(-0.998, 0.05, 0.)).0.is_empty());
    }
}
