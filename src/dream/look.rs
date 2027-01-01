//! What the air of the dream looks like: white fog in the streets with the roofs over it, the
//! one window that is lit, and the dust when the tower comes down. `dream` in
//! `assets/shaders/art_style.wgsl` paints it over the finished picture, in the same step as the
//! glass.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::{vec2, vec3, vec4},
    prelude::*,
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{Extent3d, ShaderType, TextureDimension, TextureFormat},
    },
};

use super::FallAsleep;
use crate::{
    city::terrain_trial::View,
    weather::{CoverMaterial, PrecipitationOcclusionMap},
};

/// The map of how high the fog stands: so many squares to a side, and from where to where.
const SQUARES: usize = 128;
const FROM: Vec2 = vec2(-660.0, -680.0);
const SIDE_M: f32 = 1280.0;
/// Heights are kept between these.
const LOW_M: f32 = -12.0;
const SCALE_M: f32 = 72.0;
/// How deep the fog is on an open square, and between houses. The eaves are just over it.
const ON_SQUARES_M: f32 = 2.6;
const IN_STREETS_M: f32 = 6.8;
/// How quickly it ends at the top, in metres, and how thick it is within, in 1/m.
const ENDS_M: f32 = 0.9;
const THICK: f32 = 0.30;
/// Lights in the fog: the sleeper's own window first.
const GLOWS: usize = 4;

/// What the shader reads. Each is four numbers, as the renderer wants them.
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub(crate) struct AirUniform {
    /// Where the map begins, one over its side, and the highest fog of all.
    place: Vec4,
    /// The lowest height in the map, how much it spans, how the fog ends, and how thick it is.
    heights: Vec4,
    /// Seconds, how much of the dream has gone, and how much of the day has come.
    time: Vec4,
    glows: [Vec4; GLOWS],
    hues: [Vec4; GLOWS],
    /// Two clouds of dust: the middle and how wide, and how thick and how flat.
    dust: [Vec4; 2],
    thick: [Vec4; 2],
}

#[derive(Resource, Clone, ExtractResource)]
pub(crate) struct DreamAir {
    pub uniform: AirUniform,
    pub tops: Handle<Image>,
}

pub(super) struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractResourcePlugin::<DreamAir>::default())
            .add_systems(
                Update,
                lay_the_fog
                    .run_if(on_message::<FallAsleep>)
                    .run_if(not(resource_exists::<DreamAir>)),
            );
    }
}

/// How high the fog stands over each square of the map.
pub(super) fn tops(ground: impl Fn(Vec2) -> f32, housed: impl Fn(Vec2) -> bool) -> Vec<f32> {
    let step = SIDE_M / SQUARES as f32;
    let at = |n: usize| {
        let cell = vec2((n % SQUARES) as f32, (n / SQUARES) as f32);
        FROM + (cell + 0.5) * step
    };
    let own: Vec<Vec2> = (0..SQUARES * SQUARES)
        .map(|n| {
            let at = at(n);
            vec2(ground(at), f32::from(housed(at)))
        })
        .collect();
    // The fog lies evenly. It neither follows each step of a terrace nor the corner of a house.
    let near = |n: usize| {
        let (x, y) = ((n % SQUARES) as i32, (n / SQUARES) as i32);
        let last = SQUARES as i32 - 1;
        let mut sum = Vec3::ZERO;
        for dy in -2..=2_i32 {
            for dx in -2..=2_i32 {
                let (cx, cy) = ((x + dx).clamp(0, last), (y + dy).clamp(0, last));
                let weight = 1.0 / (1 + dx * dx + dy * dy) as f32;
                let cell = own[(cy as usize) * SQUARES + cx as usize];
                sum += cell.extend(1.0) * weight;
            }
        }
        sum.xy() / sum.z
    };
    (0..SQUARES * SQUARES)
        .map(|n| {
            let Vec2 { x: floor, y: full } = near(n);
            floor + ON_SQUARES_M + (IN_STREETS_M - ON_SQUARES_M) * (full * 2.2).min(1.0)
        })
        .collect()
}

fn lay_the_fog(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    view: Option<Res<View>>,
    cover: Option<Res<PrecipitationOcclusionMap>>,
) {
    let ground = |at: Vec2| view.as_deref().map_or(0.0, |view| view.ground(at));
    let housed = |at: Vec2| {
        let cover = cover.as_deref().map(|cover| cover.sample(at.x, at.y));
        cover.is_some_and(|cover| cover.material != CoverMaterial::Open)
    };
    commands.insert_resource(DreamAir::over(&tops(ground, housed), &mut images));
}

impl DreamAir {
    pub(super) fn over(tops: &[f32], images: &mut Assets<Image>) -> Self {
        let highest = tops.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let texels = tops
            .iter()
            .map(|top| ((top - LOW_M) / SCALE_M * 255.0).round().clamp(0.0, 255.0) as u8)
            .collect();
        let size = Extent3d {
            width: SQUARES as u32,
            height: SQUARES as u32,
            depth_or_array_layers: 1,
        };
        let mut map = Image::new(
            size,
            TextureDimension::D2,
            texels,
            TextureFormat::R8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        map.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            ..default()
        });
        Self {
            uniform: AirUniform {
                place: FROM.extend(1.0 / SIDE_M).extend(highest + 3.0),
                heights: vec4(LOW_M, SCALE_M, ENDS_M, THICK),
                ..default()
            },
            tops: images.add(map),
        }
    }

    /// The hour of the dream, and where the sleeper's window is.
    pub(super) fn tell(&mut self, seconds: f32, gone: f32, window: Vec3) {
        let day = ((gone - 0.1) / 0.75).clamp(0.0, 1.0);
        self.uniform.time = vec4(seconds, gone, day, 0.0);
        // A flame is never quite still.
        let flame = 1.0 + 0.05 * (seconds * 7.3).sin() * (seconds * 2.9).sin();
        self.glow(0, window, 1.0 * flame, vec3(1.0, 0.62, 0.22));
    }

    /// Something that gives light in the fog, so strong, and in this colour.
    pub(super) fn glow(&mut self, n: usize, at: Vec3, strong: f32, hue: Vec3) {
        self.uniform.glows[n] = at.extend(strong);
        self.uniform.hues[n] = hue.extend(0.0);
    }

    /// What the stones throw up: where they lie, and how long ago the wall came apart.
    pub(super) fn raise_dust(&mut self, from: Option<(Vec3, f32)>) {
        let air = &mut self.uniform;
        let Some((at, since)) = from else {
            air.thick = [Vec4::ZERO; 2];
            return;
        };
        // It wells out over the square, and is thin by the time that it is wide.
        let grown = 1.0 - (-since / 5.5).exp();
        let wide = 9.0 + 40.0 * grown;
        let comes = ((since - 2.0) / 2.2).clamp(0.0, 1.0);
        let goes = (-((since - 9.0).max(0.0)) / 20.0).exp();
        air.dust[0] = (at + Vec3::Y * (1.0 + 4.0 * grown)).extend(wide);
        air.thick[0] = vec4(0.13 * comes * goes * (16.0 / wide), 0.42, 0.0, 0.0);
        // And some of it hangs where the wall was.
        let front = vec3(at.x, at.y + 26.0 - 9.0 * grown, at.z - 6.0);
        air.dust[1] = front.extend(8.0 + 9.0 * grown);
        let hangs = (since / 0.8).min(1.0) * (-since / 7.0).exp();
        air.thick[1] = vec4(0.11 * hangs, 1.5, 0.0, 0.0);
    }

    /// What runs out of the crack when the wall has moved a little, so long ago.
    pub(super) fn let_grit_fall(&mut self, at: Vec3, since: f32) {
        let air = &mut self.uniform;
        let sinks = 1.1 * since + 1.3 * since * since;
        air.dust[1] = (at - Vec3::Y * sinks.min(14.0)).extend(1.3 + 0.7 * since);
        let thin = (since / 0.25).min(1.0) * (-since / 1.3).exp();
        air.thick[1] = vec4(0.42 * thin, 1.9, 0.0, 0.0);
    }
}
