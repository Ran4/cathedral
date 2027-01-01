//! One night, one phase. Only the time of the arc changes while the player
//! watches it. A saved world needs no additional clock or lunar state.

use super::{
    CloudLayer, SmoothedWeather, direct_light_transmission,
    set_base_color_if_changed, smoothstep, solar_direction, tile_value_noise,
};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use crate::smart_actors::WorldClockState;
use cathedral_sim::Office;

const CYCLE: i64 = 28;
const FULL_EVENING: i64 = 2;
const FADE_DAYS: f64 = 15.0 / (24.0 * 60.0);
// The camera stays at daylight EV100 12.8. Compensate here for the eye's
// dark adaptation so the moon picks out one wall without lifting every alley.
pub(super) const FULL_MOON_LUX: f32 = 21_000.0;

#[derive(Clone, Copy)]
pub(super) struct Moon {
    phase: i64,
    pub(super) direction: Vec3,
    pub(super) strength: f32,
    opacity: f32,
}

impl Moon {
    /// None means the sun owns the key. Even a moonless night owns it at
    /// zero lux, with the atmosphere's default solar disc switched off.
    pub(super) fn at(clock: WorldClockState, weather: &SmoothedWeather) -> Option<Self> {
        let dusk = Office::Snuffing.start_fraction();
        let dawn = Office::Kindling.start_fraction();
        let time = clock.fraction;
        if !clock.present || (dawn..dusk).contains(&time) {
            return None;
        }

        // Date the night by its evening. Reduce before subtracting so even
        // pre-epoch dates and clocks at the limits of i64 wrap correctly.
        let evening = clock.day.rem_euclid(CYCLE) - i64::from(time < dawn);
        let phase = (evening - FULL_EVENING).rem_euclid(CYCLE);
        let age = phase as f32 / CYCLE as f32;
        let direction = solar_direction((time as f32 + 0.5 - age).rem_euclid(1.0));
        let illuminated = 0.5 + 0.5 * (age * std::f32::consts::TAU).cos();

        // Trade the one shadow map only at zero power. Ease back in over a
        // quarter hour and again over the first few degrees above the roofs.
        let edge = (time - dusk)
            .rem_euclid(1.0)
            .min((dawn - time).rem_euclid(1.0));
        let window = smoothstep((edge / FADE_DAYS) as f32) * smoothstep(direction.y / 0.14);
        let transmission = direct_light_transmission(weather.cloud_cover, weather.thunder);
        let visible = if phase == CYCLE / 2 {
            0.0
        } else {
            window * transmission.powi(2) * (1.0 - weather.fog * 0.9)
        };
        Some(Self {
            phase,
            direction,
            strength: visible * illuminated.powi(2),
            // The crescent keeps its surface brightness. A closed deck
            // hides the disc and lets only a little of the key through.
            opacity: visible * (1.0 - smoothstep((weather.cloud_cover - 0.65) / 0.25)),
        })
    }
}

// Inside the player's 2.5 km far plane, beyond the city and both drifting
// sheets. A 4.5 degree disc keeps a narrow crescent legible from street level.
const DISTANCE_M: f32 = 1_800.0;
const WIDTH_M: f32 = 152.0;

#[derive(Component, Default)]
pub(in crate::weather) struct Disc {
    drawn_phase: Option<i64>,
}

pub(in crate::weather) type DiscQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Disc,
        &'static mut Transform,
        &'static mut Visibility,
        &'static MeshMaterial3d<StandardMaterial>,
    ),
    Without<CloudLayer>,
>;

pub(super) fn spawn_disc(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    commands.spawn((
        Name::new("Moon"),
        Disc::default(),
        Mesh3d(meshes.add(Rectangle::new(WIDTH_M, WIDTH_M))),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            fog_enabled: false, // distance fog would replace the whole quad at 1.8 km
            // Behind the clouds, wherever in the view it stands.
            depth_bias: -1_800.0,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
    ));
}

pub(super) fn place_disc(
    query: &mut DiscQuery,
    moon: Option<Moon>,
    eye: Vec3,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let Ok((mut disc, mut transform, mut visibility, material)) = query.single_mut() else {
        return;
    };
    let Some(moon) = moon.filter(|moon| moon.opacity > 0.0) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    if disc.drawn_phase != Some(moon.phase) {
        let Some(mut surface) = materials.get_mut(&material.0) else {
            return;
        };
        surface.base_color_texture = Some(images.add(phase_image(moon.phase)));
        disc.drawn_phase = Some(moon.phase);
    }
    set_base_color_if_changed(
        materials,
        &material.0,
        Color::linear_rgba(2.5, 2.75, 3.0, moon.opacity),
    );
    // Rectangle faces +Z. Keep its north up and its centre on the key's ray.
    *transform = Transform::from_translation(eye + moon.direction * DISTANCE_M)
        .looking_to(moon.direction, Vec3::Y);
    visibility.set_if_neq(Visibility::Inherited);
}

/// Light the visible hemisphere from the left after full, from the right
/// before full. The same patches of dark rock stay put under the terminator.
fn phase_image(phase: i64) -> Image {
    const SIZE: u32 = 128;
    const RADIUS: f32 = 60.0;
    let (sin, cos) = (std::f32::consts::TAU * phase as f32 / CYCLE as f32).sin_cos();
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let pixel = Vec2::new(x as f32, y as f32) + 0.5;
            let p = (pixel - SIZE as f32 * 0.5) / RADIUS;
            let edge = smoothstep((1.0 - p.length()) * RADIUS + 0.5);
            if edge == 0.0 {
                pixels.extend_from_slice(&[0; 4]);
                continue;
            }
            let z = (1.0 - p.length_squared()).max(0.0).sqrt();
            let lit = smoothstep((z * cos - p.x * sin) * RADIUS + 0.5);
            let uv = pixel / SIZE as f32;
            let rock = 0.7 * tile_value_noise(uv.x, uv.y, 6, 0x5252)
                + 0.3 * tile_value_noise(uv.x, uv.y, 19, 0x5219);
            let albedo = 218.0 + 30.0 * z - 74.0 * smoothstep((rock - 0.5) / 0.16);
            let tone = |dark: f32| (dark + (albedo - dark) * lit) as u8;
            pixels.extend_from_slice(&[tone(14.0), tone(22.0), tone(32.0), (255.0 * edge) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

#[cfg(test)]
mod tests;
