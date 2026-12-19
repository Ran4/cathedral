//! A little reflected hearth light coming through the opening. The source
//! sits just inside the latch jamb, on the street side of the moving wood.

use super::{HomeDoors, HomeLeaf, PlayerCamera, Threshold};
use crate::smart_actors::WorldClockState;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    pbr::Lightmap,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

// The camera stays at daylight exposure. A smaller pool than a walker's
// lantern, with the key directed across the boards instead of up the wall.
const LUMENS: f32 = 410_000.;
const LIMIT: usize = 2;
// At EV 12.8 the dark grain, base colour and vertex tint together
// reflect about 1.5% in red. Peak linear red is then about 0.17 before
// tone mapping, with the original darker streaks and joints intact.
const BOUNCE_EXPOSURE: f32 = 96_000.;

#[derive(Component)]
pub(super) struct Spill(pub(super) Entity);

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, (spill, reflect).chain());
}

fn source(door: Threshold, intensity: f32) -> (SpotLight, Transform) {
    let right = Vec3::Y.cross(door.out);
    // Measure down from the lintel even over raised paving. The highest
    // ray slopes down from 1.45 m, below the lowest pane at 1.54 m.
    let at = door.sill + Vec3::Y * (door.height - 1.05) + right * 0.49 - door.out * 0.07;
    let direction = -Vec3::Y - right * 0.58 - door.out * 0.27;
    (
        SpotLight {
            color: Color::srgb(1., 0.74, 0.43),
            intensity,
            range: 1.9,
            radius: 0.14,
            inner_angle: 0.55,
            outer_angle: 0.95,
            shadow_maps_enabled: false,
            contact_shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(at).looking_to(direction, Vec3::Y),
    )
}

// The hinge writes its local transform *after* propagation in PostUpdate.
// Read the same swing in Update, before the next propagation. That way the
// cone and leaf reach the renderer together, including the first shut
// frame after an interruption, a rewind or a load.
fn spill(
    mut commands: Commands,
    doors: Res<HomeDoors>,
    clock: Res<WorldClockState>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    leaves: Query<(), With<HomeLeaf>>,
    mut lights: Query<(Entity, &Spill, &mut SpotLight)>,
) {
    if doors.moving.is_empty() && lights.is_empty() {
        return;
    }
    let mut nearby = Vec::new();
    if clock.present
        && clock.brightness < 0.42
        && let Ok(eye) = camera.single()
    {
        let dark = ((0.42 - clock.brightness as f32) / 0.2).clamp(0., 1.);
        // A shared leaf has just one aperture, however long its queue.
        for (&leaf, (door, swing)) in &doors.moving {
            let distance = eye.translation().distance(door.sill);
            // A residual fraction of a degree can survive one last tick.
            if distance < 14. && swing.amount > 0.02 && leaves.contains(leaf) {
                let close = ((14. - distance) / 4.).min(1.);
                let t = (swing.amount / 0.75).min(1.);
                let intensity = LUMENS * dark * close * t * t * (3. - 2. * t);
                nearby.push((distance, leaf, *door, intensity));
            }
        }
        nearby.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.2.node.cmp(&b.2.node)));
        nearby.truncate(LIMIT);
    }
    for (entity, marker, mut light) in &mut lights {
        if let Some(i) = nearby.iter().position(|row| row.1 == marker.0) {
            let intensity = nearby.swap_remove(i).3;
            if light.intensity != intensity {
                light.intensity = intensity;
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
    for (_, leaf, door, intensity) in nearby {
        commands.spawn((Spill(leaf), source(door, intensity)));
    }
}

// Diffuse reflection from the inside of the reveal. At grazing angles
// the cone alone catches only the bottom of the wood. Let the broader
// bounce reach across the moving planks, strongest below the latch.
// Bevy multiplies this by the real grain, tint and camera exposure.
// It adds no light to the actor, street, windows or other doors.
struct Bounce(Handle<Image>);

impl FromWorld for Bounce {
    fn from_world(world: &mut World) -> Self {
        const W: u32 = 16;
        const H: u32 = 32;
        let mut pixels = Vec::with_capacity((W * H * 4) as usize);
        for y in 0..H {
            for x in 0..W {
                let u = (x as f32 + 0.5) / W as f32;
                let v = (y as f32 + 0.5) / H as f32;
                let offset = Vec2::new(u - 0.79, (v - 0.40) * 1.65);
                let power = (1. - 0.9 * offset.length_squared()).max(0.).powi(2);
                let warm = |value: f32| (value * power) as u8;
                pixels.extend_from_slice(&[warm(255.), warm(185.), warm(107.), 255]);
            }
        }
        pixels[..3].fill(0); // UV1 (0, 0) is reserved for unlit surfaces.
        let mut image = Image::new(
            Extent3d {
                width: W,
                height: H,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::linear();
        Self(world.resource_mut::<Assets<Image>>().add(image))
    }
}

#[derive(Component)]
struct LitTimber {
    original: Handle<StandardMaterial>,
    local: Handle<StandardMaterial>,
}

fn reflect(
    mut commands: Commands,
    bounce: Local<Bounce>,
    lights: Query<(&Spill, &SpotLight)>,
    lit: Query<(Entity, &LitTimber)>,
    mut leaves: Query<&mut MeshMaterial3d<StandardMaterial>, Or<(With<HomeLeaf>, With<LitTimber>)>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Follow the *selected* lights, including a change of nearest pair.
    // Both systems run before propagation. Even on a load, the first
    // closed pose goes to the renderer with the shared timber restored.
    for (leaf, timber) in &lit {
        if !lights.iter().any(|(marker, _)| marker.0 == leaf) {
            if let Ok(mut surface) = leaves.get_mut(leaf)
                && surface.0 == timber.local
            {
                surface.0 = timber.original.clone();
            }
            commands.entity(leaf).remove::<(LitTimber, Lightmap)>();
        }
    }
    for (marker, light) in &lights {
        let level = BOUNCE_EXPOSURE * (light.intensity / LUMENS);
        if let Ok((_, timber)) = lit.get(marker.0) {
            if let Some(mut wood) = materials.get_mut(&timber.local)
                && wood.lightmap_exposure != level
            {
                wood.lightmap_exposure = level;
            }
        } else if let Ok(mut surface) = leaves.get_mut(marker.0)
            && let Some(mut wood) = materials.get(&surface.0).cloned()
        {
            wood.lightmap_exposure = level;
            let local = materials.add(wood);
            commands.entity(marker.0).insert((
                LitTimber {
                    original: surface.0.clone(),
                    local: local.clone(),
                },
                Lightmap {
                    image: bounce.0.clone(),
                    ..default()
                },
            ));
            surface.0 = local;
        }
    }
}
