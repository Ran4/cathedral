//! A little reflected hearth light coming through the opening. The source
//! sits just inside the latch jamb, on the street side of the moving wood.
//! The room behind it is lit for as long, as it is behind the panes.

use super::{HomeDoors, HomeLeaf, PlayerCamera, Threshold};
use crate::smart_actors::WorldClockState;
use bevy::{light::NotShadowCaster, prelude::*};

// The camera stays at daylight exposure. A smaller pool than a walker's
// lantern, with the key directed across the boards instead of up the wall.
const LUMENS: f32 = 410_000.;
const LIMIT: usize = 2;
// At EV 12.8 the dark grain, base colour and vertex tint together
// reflect about 1.5% in red. Peak linear red is then about 0.17 before
// tone mapping, with the original darker streaks and joints intact.
const BOUNCE_EXPOSURE: f32 = 96_000.;
// The fire burns round the corner. What one sees of it on the walls is so
// much of what the candle of a window gives the room behind the panes.
const ROOM: f32 = 0.8;

#[derive(Component)]
pub(super) struct Spill(pub(super) Entity);

/// The lit walls of the room behind a leaf.
#[derive(Component)]
pub(super) struct Room(pub(super) Entity);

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

// One unmodified finish for every idle door, two reusable copies for
// the nearest moving leaves. UV1 and the mesh stay the same throughout.
// The emissive channel carries just reflected radiance, modulated by
// camera exposure. It lights no other surface and never replaces the sky.
struct TimberPool {
    plain: Handle<StandardMaterial>,
    slots: [Slot; LIMIT],
    room: Handle<Mesh>,
}

struct Slot {
    surface: Handle<StandardMaterial>,
    /// Of the room. It adds its light, as the flames in the fire baskets do.
    walls: Handle<StandardMaterial>,
    leaf: Option<Entity>,
}

impl TimberPool {
    fn prepare(
        plain: &Handle<StandardMaterial>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
        meshes: &mut Assets<Mesh>,
    ) -> Option<Self> {
        let mut wood = materials.get(plain)?.clone();
        let grain = images.get(wood.base_color_texture.as_ref()?)?;
        let reflection = crate::city::home_doors::reflected_grain(grain)?;
        wood.emissive_texture = Some(images.add(reflection));
        Some(Self {
            plain: plain.clone(),
            slots: std::array::from_fn(|_| Slot {
                surface: materials.add(wood.clone()),
                walls: materials.add(StandardMaterial {
                    base_color: Color::BLACK,
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    cull_mode: None,
                    ..default()
                }),
                leaf: None,
            }),
            room: meshes.add(crate::city::home_doors::firelit_room()),
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn reflect(
    mut commands: Commands,
    mut pool: Local<Option<TimberPool>>,
    doors: Res<HomeDoors>,
    lights: Query<(&Spill, &SpotLight)>,
    rooms: Query<(Entity, &Room)>,
    mut leaves: Query<&mut MeshMaterial3d<StandardMaterial>, With<HomeLeaf>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // Prepare as soon as the city texture arrives. If it is still
    // loading, keep rendering the original timber and hardware.
    if pool.is_none()
        && let Some(surface) = leaves.iter().next()
    {
        *pool = TimberPool::prepare(&surface.0, &mut materials, &mut images, &mut meshes);
    }
    let Some(pool) = pool.as_mut() else { return };

    // Release before reassigning, even when both nearest doors change in
    // a single frame. A closed or reloaded leaf gets its exact handle back
    // before transform propagation.
    for slot in &mut pool.slots {
        if let Some(leaf) = slot.leaf
            && !lights.iter().any(|(marker, _)| marker.0 == leaf)
        {
            if let Ok(mut surface) = leaves.get_mut(leaf)
                && surface.0 == slot.surface
            {
                surface.0 = pool.plain.clone();
            }
            slot.leaf = None;
        }
    }
    for (entity, room) in &rooms {
        if !pool.slots.iter().any(|slot| slot.leaf == Some(room.0)) {
            commands.entity(entity).despawn();
        }
    }

    for (marker, light) in &lights {
        let Some(index) = pool
            .slots
            .iter()
            .position(|slot| slot.leaf == Some(marker.0))
            .or_else(|| pool.slots.iter().position(|slot| slot.leaf.is_none()))
        else {
            continue;
        };
        let slot = &mut pool.slots[index];
        let Ok(mut surface) = leaves.get_mut(marker.0) else {
            continue;
        };
        let Some(original) = materials.get(&pool.plain) else {
            continue;
        };
        // Rain continues to act on the plain finish during a passage.
        let color = original.base_color;
        let roughness = original.perceptual_roughness;
        let tint = color.to_linear();
        let share = light.intensity / LUMENS;
        let level = BOUNCE_EXPOSURE * share;
        let reflected = LinearRgba::rgb(tint.red * level, tint.green * level, tint.blue * level);
        let Some(mut local) = materials.get_mut(&slot.surface) else {
            continue;
        };
        if local.emissive != reflected
            || local.base_color != color
            || local.perceptual_roughness != roughness
        {
            local.emissive = reflected;
            local.base_color = color;
            local.perceptual_roughness = roughness;
        }
        drop(local);
        let glow = LinearRgba::gray(ROOM * share).into();
        if let Some(mut walls) = materials.get_mut(&slot.walls)
            && walls.base_color != glow
        {
            walls.base_color = glow;
        }
        if slot.leaf.is_none() && surface.0 == pool.plain {
            surface.0 = slot.surface.clone();
            slot.leaf = Some(marker.0);
            if let Some((door, _)) = doors.moving.get(&marker.0) {
                commands.spawn((
                    Name::new(format!("Room behind home door {}", door.node)),
                    Room(marker.0),
                    Mesh3d(pool.room.clone()),
                    MeshMaterial3d(slot.walls.clone()),
                    door.room(),
                    NotShadowCaster,
                ));
            }
        }
    }
}
