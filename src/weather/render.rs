//! Bounded weather presentation: one rain mesh, one impact mesh, one static
//! puddle batch, a moon, the clouds of a clear day, two cloud sheets with the closed sky behind
//! them, and two broad fog volumes.

mod moon;

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    color::ColorToComponents,
    image::{
        ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    light::{
        AtmosphereEnvironmentMapLight, FogVolume, NotShadowCaster, SunDisk, VolumetricFog,
        VolumetricLight, light_consts::lux,
    },
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    art_style::Sight,
    controller::PlayerCamera,
    ground::{City, Land},
    materials::with_smaller_copies,
    mesh_batch::{BatchScratch, batch_mesh, idle_batch_mesh, write_batch_mesh_reusing},
    scene::Sun,
    smart_actors::SkyClock,
};

use super::{
    PrecipitationOcclusionMap, SmoothedWeather, WeatherLightning, WeatherQuality,
    WeatherRoseWindow, WeatherSettings,
    materials::{Mirrors, Overhead},
};

const NIGHT_FLOOR: f32 = 0.05;
/// Lighter than the wet stone round them when seen along the street, and no lighter from
/// above.
const PUDDLES: Mirrors = Mirrors {
    by_day: 0.5,
    by_night: 0.12,
};
const NIGHT_AMBIENT: f32 = 14.0;
const DAY_AMBIENT: f32 = 110.0;
const SUN_LATITUDE_DEG: f32 = 48.0;
const SUN_DECLINATION_DEG: f32 = 23.44;
const LIGHTNING_FLASH_SECONDS: f64 = 0.24;
const CLOUD_TILE_M: f32 = 190.0;
/// The breadth of the cloud sheets. From the terraces one sees out over the roofs. There
/// the sheets are broader, though every corner is still drawn, and hang down behind the
/// land at their edges.
const CLOUD_SHEET_M: f32 = 1_900.0;
const TERRACES_CLOUD_SHEET_M: f32 = 3_200.0;
const CLOUD_CURTAIN_M: f32 = 240.0;
/// The two sheets come with this cover. Under a clear sky they were a film that nobody saw.
const SHEETS_BEGIN: f32 = 0.16;
/// How much the clouds of a clear day hide of the sky behind them.
const FAIR_CLOUDS: f32 = 0.92;
/// They are lit in the picture (`scripts/sky/clouds.py`), and the lightest is lighter than one.
const LIGHTEST_CLOUD: f32 = 1.1;
/// How fast they go round, in degrees a second. The wind takes a cloud a mile off as slowly.
const CLOUDS_GO_ROUND: f32 = 0.03;
/// How far off the veils of the sky are: behind all houses and whatever land is seen through
/// the haze, before the far plane.
const VEIL_M: f32 = 2_300.0;
/// The haze over the glow is gone so many degrees up.
const HAZE_OVER_GLOW_DEG: f32 = 7.0;
/// How far off the sun in the haze is seen, and the rim of the shine round it. Whatever is nearer
/// stands dark before them. All of the shine as far off as the sun ended in an edge on the land,
/// for whoever stands thirty metres over that.
const AUREOLE_M: [f32; 2] = [700.0, 250.0];
/// From about this height one looks out over the terraced city.
const TERRACES_EYE_M: f32 = 20.0;
/// The volumetric fog/light passes are forced on (at near-zero density) for
/// this long after startup so their pipelines compile inside the load window
/// instead of at the first mid-play fog onset.
const VOLUMETRIC_WARMUP_SECONDS: f32 = 5.0;
/// How far one sees in clear weather in the city that climbs. The cathedral stands 300 m
/// from the squares below it and is not to fade there.
const TERRACES_SIGHT_M: f32 = 700.0;

#[derive(Component)]
pub(super) struct RainBatch;

#[derive(Component)]
pub(super) struct RainImpactBatch;

#[derive(Component)]
pub(super) struct PuddleBatch;

#[derive(Component)]
pub(super) struct CloudLayer {
    depth: f32,
    /// Is this a tent, whose curtain shows an endless sheet to an eye in its middle?
    tent: bool,
}

/// A dome before the sky, for what the atmosphere does not show.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Veil {
    /// The grey of the haze behind the two sheets when the clouds are closed. Through their
    /// holes the sky was as blue in the rain as on a fine evening.
    Closed,
    /// The blue behind the night, low over the roofs. The air lets none of it through there,
    /// and until the moon is up the houses would stand before a black wall.
    Dark,
    /// The haze over the edge of the land. Beyond it lay a brown strip of the atmosphere's own
    /// ground, and the sky began at a line.
    Low,
    /// The air before that haze. The land in front has it, and without it there was a grey and
    /// greener band between the land and the sky.
    Air,
    /// The glow round the sun, which was a small white disc like a moon. Low in the evening it
    /// is broad and golden, and it lingers when the sun has set.
    Glow,
    /// The haze over the edge of the land when it is dark. The blue behind the night begins at
    /// the horizon, but from a tower the land ends half a degree lower, and between them lay a
    /// black line. It goes over into the blue in ten degrees. In three it ended in a line too.
    Edge,
    /// The haze once more, over the glow. That shone on the land that goes on behind the domes and
    /// not on the land before them, and the two met in a line under the sun.
    Land,
    /// The sun in the haze: its disc and the shine close round it. The haze over the glow hid both
    /// as it went down. It is as much as the haze takes, and it lies before the land far off,
    /// which is all haze too, so that nothing of it is cut off at the horizon.
    Aureole,
    /// The heaps of cloud of a clear day, a picture of them all round the sky. It was empty then,
    /// half of every view. When the sky closes they give way to the sheets.
    Clouds,
}

type VeilQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Veil,
        &'static mut Mesh3d,
        &'static mut Transform,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static mut Visibility,
    ),
    (Without<CloudLayer>, Without<moon::Disc>),
>;

#[derive(Component)]
pub(super) struct WeatherFogLayer {
    strength: f32,
}

#[derive(Component)]
pub(super) struct LightningFlash {
    started_at: f64,
    strength: f32,
    secondary: bool,
}

#[derive(Resource)]
pub(super) struct WeatherMeshes {
    rain: Handle<Mesh>,
    impacts: Handle<Mesh>,
    rain_material: Handle<StandardMaterial>,
    impact_material: Handle<StandardMaterial>,
    puddle_material: Handle<StandardMaterial>,
    cloud_materials: [Handle<StandardMaterial>; 2],
    quality: WeatherQuality,
    capacity: usize,
    splash_stride: usize,
    runoff_anchors: Vec<RunoffAnchor>,
    puddle_centers: Vec<Vec3>,
}

#[derive(Debug, Clone, Copy)]
struct RunoffAnchor {
    top: Vec3,
    ground_y: f32,
}

#[allow(
    clippy::too_many_arguments,
    reason = "each kind of asset is missing in some of the apps without a renderer"
)]
pub(super) fn setup_weather_rendering(
    mut commands: Commands,
    settings: Res<WeatherSettings>,
    city: Option<Res<City>>,
    cover: Res<PrecipitationOcclusionMap>,
    files: Option<Res<AssetServer>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    let wide = city.is_some_and(|city| *city == City::Terraces);
    let quality = WeatherQuality::from_name(&settings.quality);
    let (capacity, splash_stride) = match quality {
        WeatherQuality::Low => (800, 18),
        WeatherQuality::Medium => (1_450, 10),
        WeatherQuality::High => (2_200, 7),
    };

    let rain = meshes.add(idle_batch_mesh());
    let impacts = meshes.add(idle_batch_mesh());
    let rain_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.70, 0.82, 0.92, 0.78),
        emissive: LinearRgba::rgb(0.025, 0.035, 0.045),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let impact_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.67, 0.78, 0.86, 0.45),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let puddle_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.10, 0.17, 0.20, 0.0),
        alpha_mode: AlphaMode::Blend,
        metallic: 0.08,
        perceptual_roughness: 0.16,
        reflectance: PUDDLES.by_day,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let (cloud_textures, fog_texture): ([Option<Handle<Image>>; 2], Option<Handle<Image>>) =
        if let Some(mut images) = images {
            moon::spawn_disc(&mut commands, &mut meshes, &mut materials);
            let clouds = [0x41c6, 0xa92d].map(cloud_noise_image);
            let clouds = if wide {
                // A wide sheet is seen so flat towards its edge that a pixel there takes in
                // whole clouds, and it would flicker.
                clouds.map(with_smaller_copies)
            } else {
                clouds
            };
            (
                clouds.map(|image| Some(images.add(image))),
                Some(images.add(fog_noise_image(0x7f03))),
            )
        } else {
            ([None, None], None)
        };
    let cloud_materials = [0, 1].map(|layer| {
        materials.add(StandardMaterial {
            base_color: if layer == 0 {
                Color::srgba(0.64, 0.68, 0.72, 0.0)
            } else {
                Color::srgba(0.48, 0.52, 0.57, 0.0)
            },
            base_color_texture: cloud_textures[layer].clone(),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    });

    commands.spawn((
        Name::new("Camera-local weather rain streak batch"),
        RainBatch,
        Mesh3d(rain.clone()),
        MeshMaterial3d(rain_material.clone()),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
    ));
    commands.spawn((
        Name::new("Weather rain impact and ripple batch"),
        RainImpactBatch,
        Mesh3d(impacts.clone()),
        MeshMaterial3d(impact_material.clone()),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
    ));

    let (puddle_mesh, puddle_centers) = if quality == WeatherQuality::Low {
        (idle_batch_mesh(), Vec::new())
    } else {
        puddle_mesh(&cover)
    };
    let puddles = meshes.add(puddle_mesh);
    commands.spawn((
        Name::new("Static weather puddle batch"),
        PuddleBatch,
        Mesh3d(puddles),
        MeshMaterial3d(puddle_material.clone()),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
    ));

    for (index, height) in [175.0, 215.0].into_iter().enumerate() {
        commands.spawn((
            Name::new(format!("Weather cloud sheet {}", index + 1)),
            CloudLayer {
                depth: index as f32,
                tent: wide,
            },
            Mesh3d(meshes.add(if wide {
                cloud_tent_mesh(
                    TERRACES_CLOUD_SHEET_M,
                    CLOUD_CURTAIN_M,
                    height - TERRACES_EYE_M,
                )
            } else {
                cloud_plane_mesh(CLOUD_SHEET_M, 10.0)
            })),
            MeshMaterial3d(cloud_materials[index].clone()),
            Transform::from_xyz(0.0, height, 0.0),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }

    for veil in [
        Veil::Closed,
        Veil::Dark,
        Veil::Low,
        Veil::Air,
        Veil::Glow,
        Veil::Edge,
        Veil::Land,
        Veil::Aureole,
    ] {
        commands.spawn((
            Name::new(match veil {
                Veil::Closed => "Weather closed sky",
                Veil::Dark => "Weather night sky over the roofs",
                Veil::Low => "Weather haze over the horizon",
                Veil::Air => "Weather air before the horizon",
                Veil::Glow => "Weather glow round the sun",
                Veil::Edge => "Weather haze over the horizon by night",
                Veil::Land => "Weather haze over the land under the sun",
                Veil::Aureole => "Weather sun in the haze",
                Veil::Clouds => unreachable!("they have a dome of their own"),
            }),
            veil,
            Mesh3d(meshes.add(veil_mesh(veil))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::NONE,
                alpha_mode: match veil {
                    Veil::Closed | Veil::Low | Veil::Air | Veil::Edge | Veil::Land => {
                        AlphaMode::Blend
                    }
                    Veil::Dark | Veil::Glow | Veil::Aureole => AlphaMode::Add,
                    Veil::Clouds => unreachable!(),
                },
                unlit: true,
                // It is all behind the haze, and has its colours without it. Only over the
                // land the haze is to be as golden towards the sun as in front of it. So far
                // off nothing but the haze is seen of those, whatever their own colour is.
                fog_enabled: matches!(veil, Veil::Low | Veil::Edge | Veil::Land),
                // Drawn before the sheets, the rain and the smoke. Bevy keeps the place they had
                // when their colour last changed, so the bias is to reach across the city.
                depth_bias: match veil {
                    Veil::Closed => -1_400.0,
                    Veil::Dark => -1_410.0,
                    Veil::Low => -1_390.0,
                    Veil::Edge => -1_387.0,
                    Veil::Glow => -1_384.0,
                    Veil::Land => -1_382.0,
                    // The land under the sun has it before its haze as all the other land has.
                    Veil::Air => -1_380.0,
                    Veil::Aureole => -1_378.0,
                    Veil::Clouds => unreachable!(),
                },
                double_sided: true,
                cull_mode: None,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }

    commands.spawn((
        Name::new("Weather clouds of a clear day"),
        Veil::Clouds,
        Mesh3d(meshes.add(cloud_dome_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::NONE,
            base_color_texture: files.map(|files| fair_clouds_image(&files)),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            // The air before them is in the picture.
            fog_enabled: false,
            // Before all the domes of the sky, and behind the sheets, the rain and the smoke.
            depth_bias: -1_376.0,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
    ));

    // A low city-wide bank and a denser Cut/Reed/canal bank. Density starts at
    // zero; distance fog remains the fallback at every quality.
    commands.spawn((
        Name::new("Weather city fog sea"),
        WeatherFogLayer { strength: 0.55 },
        FogVolume {
            fog_color: Color::srgb(0.62, 0.69, 0.72),
            density_factor: 0.0,
            density_texture: fog_texture.clone(),
            absorption: 0.42,
            scattering: 0.58,
            scattering_asymmetry: 0.62,
            ..default()
        },
        Transform::from_xyz(-21.0, 10.0, -49.0).with_scale(Vec3::new(805.0, 21.0, 826.0)),
        Visibility::Hidden,
    ));
    commands.spawn((
        Name::new("Weather Cut and Reed fog bank"),
        WeatherFogLayer { strength: 1.0 },
        FogVolume {
            fog_color: Color::srgb(0.56, 0.64, 0.67),
            density_factor: 0.0,
            density_texture: fog_texture,
            absorption: 0.48,
            scattering: 0.62,
            scattering_asymmetry: 0.54,
            ..default()
        },
        Transform::from_xyz(-213.5, 7.0, -101.5).with_scale(Vec3::new(273.0, 15.0, 686.0)),
        Visibility::Hidden,
    ));

    commands.insert_resource(WeatherMeshes {
        rain,
        impacts,
        rain_material,
        impact_material,
        puddle_material,
        cloud_materials,
        quality,
        capacity,
        splash_stride,
        runoff_anchors: if quality == WeatherQuality::High {
            build_runoff_anchors(&cover)
        } else {
            Vec::new()
        },
        puddle_centers,
    });
}

/// Sparse deterministic eave points, derived once from covered/open grid
/// boundaries. Runtime filters this bounded list around the camera and writes
/// the selected streams into the existing impact batch—never one emitter per
/// building.
fn build_runoff_anchors(cover: &PrecipitationOcclusionMap) -> Vec<RunoffAnchor> {
    let (min, max) = cover.bounds();
    let mut anchors = Vec::new();
    let step = 4.0;
    let mut z = min.y + step;
    while z < max.y - step {
        let mut x = min.x + step;
        while x < max.x - step {
            let roof = cover.sample(x, z);
            if roof.material != super::CoverMaterial::Open && roof.impact_y > roof.ground_y + 2.0 {
                for offset in [
                    Vec2::new(step, 0.0),
                    Vec2::new(-step, 0.0),
                    Vec2::new(0.0, step),
                    Vec2::new(0.0, -step),
                ] {
                    let open = cover.sample(x + offset.x, z + offset.y);
                    let hash = mix64(
                        u64::from(x.to_bits()).rotate_left(17)
                            ^ u64::from(z.to_bits())
                            ^ u64::from(offset.x.to_bits()).rotate_left(41)
                            ^ u64::from(offset.y.to_bits()).rotate_left(7),
                    );
                    if open.material == super::CoverMaterial::Open && hash.is_multiple_of(29) {
                        let top = Vec3::new(
                            x + offset.x * 0.48,
                            roof.impact_y - 0.08,
                            z + offset.y * 0.48,
                        );
                        anchors.push(RunoffAnchor {
                            top,
                            ground_y: cover.sample(top.x, top.z).ground_y,
                        });
                        break;
                    }
                }
            }
            x += step;
        }
        z += step;
    }
    anchors
}

/// All the way round from left to right, and from straight overhead down to the horizon.
fn fair_clouds_image(files: &AssetServer) -> Handle<Image> {
    files
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler.address_mode_u = ImageAddressMode::Repeat;
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load("textures/fair_clouds.ktx2")
}

/// The dome that they are seen on. It has the corners that the sheets have, for the renderer.
fn cloud_dome_mesh() -> Mesh {
    const HEIGHTS_DEG: [f32; 13] = [
        2.0, 6.0, 11.0, 17.0, 24.0, 32.0, 41.0, 50.0, 59.0, 68.0, 77.0, 84.0, 90.0,
    ];
    const AROUND: u32 = 64;
    let (mut positions, mut uvs) = (Vec::new(), Vec::new());
    for height in HEIGHTS_DEG {
        let (up, out) = height.to_radians().sin_cos();
        for step in 0..=AROUND {
            let round = step as f32 / AROUND as f32;
            let (z, x) = (TAU * round).sin_cos();
            positions.push((Vec3::new(x * out, up, z * out) * VEIL_M).to_array());
            uvs.push([round, 1.0 - height / 90.0]);
        }
    }
    // No face has this corner, as in the other domes.
    positions.push([0.0, -VEIL_M, 0.0]);
    uvs.push([0.0; 2]);
    let row = AROUND + 1;
    let indices = (0..HEIGHTS_DEG.len() as u32 - 1).flat_map(|height| {
        (0..AROUND).flat_map(move |step| {
            let at = height * row + step;
            [at, at + 1, at + row, at + 1, at + row + 1, at + row]
        })
    });
    let indices = Indices::U32(indices.collect());
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(indices)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, -1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

/// A small tileable fractal field breaks the cloud shell into broad lobes. It
/// is generated once, shared by the whole sheet and sampled linearly; the two
/// layers use different seeds and travel at different speeds down the same
/// authoritative wind vector.
fn cloud_noise_image(seed: u64) -> Image {
    const SIZE: u32 = 192;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let nx = x as f32 / SIZE as f32;
            let ny = y as f32 / SIZE as f32;
            let value = tile_value_noise(nx, ny, 5, seed) * 0.52
                + tile_value_noise(nx, ny, 11, seed.rotate_left(17)) * 0.30
                + tile_value_noise(nx, ny, 23, seed.rotate_left(39)) * 0.18;
            let alpha = (((value - 0.34) / 0.52).clamp(0.0, 1.0).powf(0.72) * 255.0).round() as u8;
            pixels.extend_from_slice(&[245, 249, 255, alpha]);
        }
    }
    let mut image = Image::new_fill(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Small repeating 3D density field for the broad fog banks. Keeping the
/// texture coarse is intentional: trilinear sampling and two octaves make it
/// read as slow variation rather than voxel detail, at only 32 KiB.
fn fog_noise_image(seed: u64) -> Image {
    const X: u32 = 32;
    const Y: u32 = 16;
    const Z: u32 = 32;
    let mut pixels = Vec::with_capacity((X * Y * Z) as usize);
    for z in 0..Z {
        for y in 0..Y {
            for x in 0..X {
                let broad = unit(mix64(
                    seed ^ u64::from(x % 8).wrapping_mul(0x9e37_79b9)
                        ^ u64::from(y % 4).wrapping_mul(0x85eb_ca6b)
                        ^ u64::from(z % 8).wrapping_mul(0xc2b2_ae35),
                ));
                let fine = unit(mix64(
                    seed.rotate_left(29)
                        ^ u64::from(x).wrapping_mul(0x27d4_eb2d)
                        ^ u64::from(y).wrapping_mul(0x1656_67b1)
                        ^ u64::from(z).wrapping_mul(0xd3a2_646c),
                ));
                pixels.push(((0.32 + broad * 0.48 + fine * 0.20) * 255.0) as u8);
            }
        }
    }
    let mut image = Image::new_fill(
        Extent3d {
            width: X,
            height: Y,
            depth_or_array_layers: Z,
        },
        TextureDimension::D3,
        &pixels,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// A repeated horizontal sheet lets translation wrap by one 190 m noise tile
/// without a visual seam while the 1.9 km mesh remains centred on the camera.
fn cloud_plane_mesh(size: f32, tiles: f32) -> Mesh {
    let half = size * 0.5;
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-half, 0.0, -half],
            [half, 0.0, -half],
            [half, 0.0, half],
            [-half, 0.0, half],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, -1.0, 0.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [tiles, 0.0], [tiles, tiles], [0.0, tiles]],
    );
    mesh.insert_indices(Indices::U32(vec![0, 2, 1, 0, 3, 2]));
    mesh
}

/// A cloud sheet with a curtain hanging from its edges. To an eye `over` metres below the
/// sheet, the curtain shows what the sheet would if it went on. Towards the horizon the
/// clouds are pressed together, until only their mean is seen.
fn cloud_tent_mesh(size: f32, drop: f32, over: f32) -> Mesh {
    /// How many times farther off than the curtain the clouds are that its rows show. The
    /// last row is below the horizon, where there is nothing left to show but the mean.
    const FARTHER: [f32; 11] = [1.0, 1.2, 1.45, 1.8, 2.3, 3.0, 4.0, 6.0, 10.0, 20.0, 60.0];
    const COLUMNS: u8 = 16;
    let half = size * 0.5;
    let corners = [
        Vec2::new(-half, -half),
        Vec2::new(half, -half),
        Vec2::new(half, half),
        Vec2::new(-half, half),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut quad = |corners: [(Vec2, f32, f32); 4]| {
        for (at, y, farther) in corners {
            positions.push([at.x, y, at.y]);
            uvs.push((at * farther / CLOUD_TILE_M).to_array());
        }
    };
    // The sheet has a corner wherever the curtain has one, or light comes in between them.
    let along = |step: u8| size * (f32::from(step) / f32::from(COLUMNS)) - half;
    for i in 0..COLUMNS {
        for j in 0..COLUMNS {
            let square = [[0, 0], [1, 0], [1, 1], [0, 1]]
                .map(|[x, z]| Vec2::new(along(i + x), along(j + z)));
            quad(square.map(|at| (at, 0.0, 1.0)));
        }
    }
    // The line of sight to a cloud so many times farther off goes through the curtain here.
    let rows = FARTHER.map(|farther| (over / farther - over, farther));
    let last = rows.len() - 1;
    for i in 0..4 {
        let (from, to) = (corners[i], corners[(i + 1) % 4]);
        for column in 0..COLUMNS {
            let [a, b] = [column, column + 1]
                .map(|column| from.lerp(to, f32::from(column) / f32::from(COLUMNS)));
            for row in 0..last {
                let (top, near) = rows[row];
                let (mut bottom, far) = rows[row + 1];
                if row + 1 == last {
                    bottom = -drop;
                }
                quad([
                    (a, top, near),
                    (b, top, near),
                    (b, bottom, far),
                    (a, bottom, far),
                ]);
            }
        }
    }
    let quads = positions.len() as u32 / 4;
    let indices = (0..quads).flat_map(|quad| [0, 2, 1, 0, 3, 2].map(|corner| 4 * quad + corner));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U32(indices.collect()))
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, -1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

/// From under the horizon to straight overhead. The closed sky is a little darker there, so
/// that the sheets are seen before it, and it meets the haze over the land with no line
/// between. The night sky is there only low over the roofs. What stands straight overhead in
/// the glow is turned to the sun.
fn veil_mesh(veil: Veil) -> Mesh {
    const HEIGHTS_DEG: [f32; 12] = [
        -8.0, -0.15, 0.0, 3.0, 7.0, 12.0, 18.0, 26.0, 36.0, 50.0, 68.0, 90.0,
    ];
    /// The haze is as thick at the horizon as under it, and thins out from there up to the row
    /// before the last. From a tower all of the land far off is haze, and where that was gone six
    /// degrees up, and over the glow two, the whole of the sky began at a level line.
    const HAZE_DEG: [f32; 12] = [
        -8.0, -0.15, 0.0, 1.0, 2.2, 3.6, 5.2, 7.0, 9.0, 11.2, 14.0, 90.0,
    ];
    const EDGE_DEG: [f32; 12] = [
        -8.0, -0.15, 0.0, 0.8, 1.6, 2.6, 3.7, 5.0, 6.4, 8.0, 10.0, 90.0,
    ];
    const LAND_DEG: [f32; 12] = [
        -8.0,
        -0.15,
        0.0,
        0.5,
        1.1,
        1.8,
        2.6,
        3.5,
        4.5,
        5.6,
        HAZE_OVER_GLOW_DEG,
        90.0,
    ];
    /// Degrees from the sun.
    const BESIDE_DEG: [f32; 12] = [
        54.0, 40.0, 30.0, 22.0, 16.0, 11.0, 7.0, 4.0, 2.5, 1.5, 0.7, 0.0,
    ];
    /// The same in the haze. The disc of the sun is a little more than half a degree broad.
    const AUREOLE_DEG: [f32; 12] = [
        7.0, 5.4, 4.1, 3.1, 2.3, 1.65, 1.15, 0.75, 0.45, 0.31, 0.26, 0.0,
    ];
    const AROUND: u32 = 32;
    let near = |beside: f32| 0.8 * (-beside / 0.7).exp() + 0.75 * (-beside / 2.6).exp();
    let far = |height: f32| match veil {
        Veil::Aureole => {
            let [sun, rim] = AUREOLE_M;
            sun + (rim - sun) * ((90.0 - height - 0.5) / 6.5).clamp(0.0, 1.0)
        }
        _ => VEIL_M,
    };
    let glow = |beside: f32| {
        [(3.0, 1.5), (0.9, 6.0), (0.4, 18.0)]
            .map(|(light, reach)| light * (-beside / reach).exp())
            .into_iter()
            .sum::<f32>()
    };
    let heights = match veil {
        Veil::Glow => BESIDE_DEG.map(|beside| 90.0 - beside),
        Veil::Aureole => AUREOLE_DEG.map(|beside| 90.0 - beside),
        Veil::Low | Veil::Air => HAZE_DEG,
        Veil::Edge => EDGE_DEG,
        Veil::Land => LAND_DEG,
        Veil::Closed | Veil::Dark => HEIGHTS_DEG,
        Veil::Clouds => unreachable!("they have a dome of their own"),
    };
    // The haze is gone here.
    let end = heights[10];
    let (mut positions, mut colors) = (Vec::new(), Vec::new());
    for height in heights {
        let (up, out) = height.to_radians().sin_cos();
        let low = 1.0 - smoothstep(height / 36.0);
        let color = match veil {
            Veil::Closed => {
                let share = 0.65 + 0.35 * low;
                [share, share, share, 1.0]
            }
            // The land goes on far behind the domes, and with the blue added to its haze it lay
            // as a light line along the horizon.
            Veil::Dark => [1.0, 1.0, 1.0, if height < 0.0 { 0.0 } else { low }],
            Veil::Low | Veil::Air | Veil::Edge | Veil::Land => {
                [1.0, 1.0, 1.0, 1.0 - smoothstep(height / end)]
            }
            Veil::Glow => {
                let share = glow(90.0 - height) - glow(BESIDE_DEG[0]);
                [share, share, share, 1.0]
            }
            Veil::Aureole => {
                let beside = 90.0 - height;
                let disc = if beside < 0.3 { 12.0 } else { 0.0 };
                let share = near(beside) - near(AUREOLE_DEG[0]) + disc;
                [share, share, share, 1.0]
            }
            Veil::Clouds => unreachable!(),
        };
        for step in 0..=AROUND {
            let (z, x) = (TAU * step as f32 / AROUND as f32).sin_cos();
            positions.push((Vec3::new(x * out, up, z * out) * far(height)).to_array());
            colors.push(color);
        }
    }
    // No face has this corner. It puts the middle of the mesh, by which it is sorted, in the
    // eye and not a thousand metres over it.
    positions.push([0.0, -far(90.0), 0.0]);
    colors.push([0.0; 4]);
    let row = AROUND + 1;
    // Where there is nothing of it, it is not drawn. That is most of the sky.
    let there = |height: u32| colors[(height * row) as usize][3] > 0.0;
    let bands = (0..heights.len() as u32 - 1).filter(|&low| there(low) || there(low + 1));
    let indices = bands.flat_map(|height| {
        (0..AROUND).flat_map(move |step| {
            let at = height * row + step;
            [at, at + 1, at + row, at + 1, at + row + 1, at + row]
        })
    });
    let indices = Indices::U32(indices.collect());
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(indices)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, -1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn tile_value_noise(x: f32, y: f32, cells: u32, seed: u64) -> f32 {
    let fx = x * cells as f32;
    let fy = y * cells as f32;
    let x0 = fx.floor() as u32;
    let y0 = fy.floor() as u32;
    let tx = fx.fract();
    let ty = fy.fract();
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let at = |ix: u32, iy: u32| {
        unit(mix64(
            seed ^ u64::from(ix % cells).wrapping_mul(0x9e37_79b9)
                ^ u64::from(iy % cells).wrapping_mul(0x85eb_ca6b),
        )) as f32
    };
    let sx = smooth(tx);
    let sy = smooth(ty);
    let low = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
    let high = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
    low + (high - low) * sy
}

/// The light, disc and both moving cloud sheets must see the same clock
/// sample, even if a bridge update or a load arrives during this frame.
pub(super) struct Sky {
    night: f32,
    /// How much of the day is left in the haze and the clouds.
    far: f32,
    moon: Option<moon::Moon>,
    /// Where the sun is.
    sun: Vec3,
    /// The colours of the domes, in the order of `Veil`. No alpha: it is not there.
    veils: [Color; 9],
}

impl Sky {
    fn tint(&self, day: Color, night: Color) -> Color {
        day.mix(&night, self.night)
    }

    /// The same for the haze and the clouds, which grow dark before the rest.
    fn tint_far(&self, day: Color, night: Color) -> Color {
        night.mix(&day, self.far)
    }
}

#[allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "the sole environment compositor declares each independent ECS input"
)]
pub(super) fn compose_environment(
    mut commands: Commands,
    time: Res<Time>,
    clock: SkyClock,
    weather: Res<SmoothedWeather>,
    city: Option<Res<City>>,
    cover: Res<PrecipitationOcclusionMap>,
    mut sun: Query<
        (
            Entity,
            &mut Transform,
            &mut DirectionalLight,
            Has<VolumetricLight>,
            Option<&SunDisk>,
        ),
        With<Sun>,
    >,
    mut cameras: Query<
        (
            Entity,
            &GlobalTransform,
            &mut DistanceFog,
            Option<&mut AtmosphereEnvironmentMapLight>,
            Has<VolumetricFog>,
            Option<&mut Sight>,
        ),
        With<Camera3d>,
    >,
    ambient: Option<ResMut<GlobalAmbientLight>>,
    clear_color: Option<ResMut<ClearColor>>,
    settings: Res<WeatherSettings>,
    mut fog_layers: Query<(&WeatherFogLayer, &mut FogVolume, &mut Visibility)>,
    mut room: Local<Option<(Vec3, Vec2)>>,
) -> Sky {
    let clock = clock.as_deref().copied().unwrap_or_default();
    let (fraction, brightness) = if clock.present {
        (clock.fraction as f32, clock.brightness as f32)
    } else {
        (17.0 / 24.0, 1.0)
    };
    let lit = daylight(brightness);
    let cloud = weather.cloud_cover;
    let storm = weather.thunder;
    let banked = if banks_in_rain() {
        weather.fog
    } else {
        in_the_banks(weather.fog)
    };
    let mut sky = Sky {
        night: 1.0 - smoothstep(lit / 0.4),
        far: (lit / HAZE_DIMS).min(1.0),
        moon: moon::Moon::at(clock, &weather),
        sun: solar_direction(fraction),
        veils: [Color::NONE; 9],
    };
    // What there is of light in the air, where the full sun outside it is one.
    let mut key = LinearRgba::BLACK;
    // A closed sky hides the sun, as it does the moon.
    let open = 1.0 - smoothstep((cloud - 0.34) / (0.62 - 0.34));
    let silver = sky.moon.map_or(0.0, |moon| moon.strength);

    if let Ok((sun_entity, mut transform, mut light, volumetric, disk)) = sun.single_mut() {
        if let Some(moon) = sky.moon {
            *transform = Transform::from_translation(moon.direction * 500.0)
                .looking_to(-moon.direction, Vec3::Y);
            light.illuminance = moon::FULL_MOON_LUX * moon.strength;
            light.color = Color::srgb(0.65, 0.80, 1.0);
            // Otherwise the physical atmosphere draws a small, white sun
            // through the unlit half of the moon. Clouds can have left a faint one.
            if disk.is_none_or(|disk| disk.intensity > 0.0) {
                commands.entity(sun_entity).insert(SunDisk::OFF);
            }
        } else {
            *transform = Transform::from_translation(sky.sun * 500.0)
                .looking_at(Vec3::new(0.0, 0.0, 40.0), Vec3::Y);
            // The lamp aims at the city, and its disc stands four degrees beside the sun that it
            // was set out by. The glow goes round the disc.
            sky.sun = transform.back().as_vec3();
            light.illuminance = lux::RAW_SUNLIGHT * lit * direct_light_transmission(cloud, storm);
            light.color = Color::srgb(1.0 - 0.18 * cloud, 1.0 - 0.12 * cloud, 1.0 - 0.03 * cloud);
            if open < 1.0 {
                commands.entity(sun_entity).insert(SunDisk {
                    intensity: open,
                    ..SunDisk::EARTH
                });
            } else if disk.is_some() {
                commands.entity(sun_entity).remove::<SunDisk>();
            }
        }
        key = light.color.to_linear() * (light.illuminance / lux::RAW_SUNLIGHT);
        // Same warm-up + hysteresis as the camera's VolumetricFog below: the
        // sunbeam pipeline variant compiles on first use too.
        let wants_volumetric = settings.volumetric_fog
            && (time.elapsed_secs() < VOLUMETRIC_WARMUP_SECONDS
                || if volumetric {
                    banked > 0.015
                } else {
                    banked > 0.03
                });
        if wants_volumetric != volumetric {
            if wants_volumetric {
                commands.entity(sun_entity).insert(VolumetricLight);
            } else {
                commands.entity(sun_entity).remove::<VolumetricLight>();
            }
        }
    }

    let eye = cameras.iter().next().map(|(_, at, ..)| at.translation());
    let inside = eye.map_or([0.0; 2], |eye| {
        let inside = [cover.is_in_deep_shade(eye), cover.is_indoors(eye)];
        let inside = Vec2::from(inside.map(f32::from));
        let share = match *room {
            Some((last, share)) if last.distance(eye) < SET_DOWN_M => {
                let step = Vec2::splat(time.delta_secs() / TO_COME_IN_SECONDS);
                share + (inside - share).clamp(-step, step)
            }
            _ => inside,
        };
        *room = Some((eye, share));
        share.to_array().map(smoothstep)
    });
    if let Some(mut ambient) = ambient {
        let day_fill = NIGHT_AMBIENT + (DAY_AMBIENT - NIGHT_AMBIENT) * lit.sqrt();
        // Cloud cools and weakens daylight, but never lifts the night floor.
        let weather_fill = 1.0 - cloud * 0.46 - storm * 0.16;
        ambient.brightness = NIGHT_AMBIENT + (day_fill - NIGHT_AMBIENT) * weather_fill.max(0.32);
        let sky_fill = Color::srgb(
            0.58 - cloud * 0.10,
            0.66 - cloud * 0.08,
            0.72 - cloud * 0.02,
        );
        // Others read the brightness as that of the sky, so it goes into the colour.
        let sun = lit * direct_light_transmission(cloud, storm);
        let clouds = closed(cloud) * (1.0 - storm * 0.35);
        let shade = shade_light(fraction, lit, sun, clouds, inside) / ambient.brightness;
        ambient.color = (sky_fill.to_linear() + shade).with_alpha(1.0).into();
    }
    // The atmosphere is black as soon as the sun is well down. What is behind it keeps the
    // blue of the dusk until the moon lights it, and some of it when there is none.
    let glow = dusk(fraction * 24.0).max(MOONLESS_GLOW * (1.0 - silver)) * (1.0 - cloud * 0.4);
    let night_sky = Color::srgb(
        0.13 + silver * 0.04 + glow * 0.11,
        0.17 + silver * 0.06 + glow * 0.16,
        0.24 + silver * 0.09 + glow * 0.29 - cloud * 0.04,
    );
    if let Some(mut clear) = clear_color {
        clear.0 = sky.tint(
            Color::srgb(
                0.52 - cloud * 0.28,
                0.67 - cloud * 0.31,
                0.76 - cloud * 0.29,
            ),
            night_sky,
        );
    }

    let city = city.map_or(City::Level, |city| *city);
    let sight = clear_sight(city, &weather);
    let haze = sky.tint_far(
        Color::srgb(
            0.67 - cloud * 0.13,
            0.75 - cloud * 0.13,
            0.79 - cloud * 0.11,
        ),
        Color::srgb(
            0.15 + silver * 0.08,
            0.19 + silver * 0.10,
            0.24 + silver * 0.14 - cloud * 0.03,
        ),
    );
    // A thick fog closes the sky too, for whoever stands in it.
    let mist = eye.map_or(0.0, |eye| fog_response(weather.fog, sight, eye.y, false).0);
    let closed = smoothstep((cloud - 0.6) / 0.35).max(smoothstep(mist / 0.45));
    // The moon lights the low sky itself.
    let dark = smoothstep((sky.night - 0.1) / 0.7) * (1.0 - silver) * (1.0 - closed);
    // As far as the blue of the night stands behind the land, the haze over the land has it too.
    let blue = (night_sky.to_linear() * HAZE_BEFORE_THE_NIGHT).with_alpha(1.0);
    // The lower the sun, the more gold is in its light. In steps, for each of them touches the
    // material of the glow.
    let step = |share: f32| (share * 32.0).round() / 32.0;
    let gold = step(smoothstep((0.5 - sky.sun.y) / 0.4));
    let shining = if sky.moon.is_some() {
        0.0
    } else {
        let set = smoothstep((sky.sun.y + 0.15) / 0.15) * smoothstep(lit / 0.2);
        step(open * (1.0 - closed) * set)
    };
    let haze = in_low_sun(haze, gold * gold * shining).mix(&blue.into(), dark);
    // Until the haze of the day is light enough itself. In the evening the sun is lower when its
    // light is as weak.
    let risen = smoothstep((sky.sun.y - 0.1) / 0.04) * (1.0 - smoothstep((lit - 0.07) / 0.45));
    let first = FIRST_LIGHT * key.luminance().min(0.07) * risen;
    let haze = LinearRgba::from_vec3(haze.to_linear().to_vec3() + first);
    // The clouds are lit by what it was, and keep their colour.
    let behind_the_clouds = Color::from(Srgba::from(haze));
    // In steps, for each of them touches the materials of the domes.
    let lighter = step(fair_day(sky.sun.y, cloud) * (1.0 - closed));
    let haze = haze * (1.0 + (fair_haze() - 1.0) * lighter);
    let haze = Color::from(Srgba::from(haze.with_alpha(1.0)));
    let high = sky.moon.map_or(sky.sun.y, |moon| moon.direction.y);
    let air = air_before_the_land(haze, key, step(high));
    let noon = LinearRgba::rgb(1.0, 0.93, 0.80);
    let glow = noon.mix(&LinearRgba::rgb(1.0, 0.56, 0.18), gold) * (0.25 + 0.75 * gold);
    // As much of the sun as the haze over the glow hides, until it is under the land.
    let sun_deg = sky.sun.y.asin().to_degrees();
    let hidden = 1.0 - smoothstep(sun_deg / HAZE_OVER_GLOW_DEG);
    let aureole = step(shining * hidden * smoothstep((sun_deg + 0.27) / 0.8));
    let fair = if bare_sky() {
        0.0
    } else {
        FAIR_CLOUDS * (1.0 - smoothstep((cloud - 0.45) / 0.35)) * (1.0 - closed)
    };
    let clouds = lit_clouds(behind_the_clouds, key, step(high), sky.moon.is_some());
    // The moon has a light of its own in the haze.
    let spread = if sky.moon.is_some() || dark_haze() {
        0.0
    } else {
        smoothstep(-sun_deg / GOLD_SPREADS_DEG)
    };
    sky.veils = [
        haze.with_alpha(closed),
        night_sky.with_alpha(dark),
        // The blue of the night begins under the horizon itself, and is lighter than the haze.
        haze.with_alpha(1.0 - dark),
        air.with_alpha(air.alpha() * (1.0 - dark)),
        Color::from(glow).with_alpha(shining),
        // It is closed long before the one that lies there by day is gone.
        haze.with_alpha((6.0 * dark).min(1.0)),
        // As soon as there is any of the glow, which grows in as many steps, all of this is there.
        haze.with_alpha((32.0 * shining).min(1.0)),
        Color::from(glow).with_alpha(aureole),
        clouds.with_alpha(fair),
    ];
    for (entity, transform, mut fog, environment, has_volumetric, paint) in &mut cameras {
        if let Some(mut paint) = paint {
            let flames = sky.night.max(inside[0]);
            let told = Sight {
                metres: sight,
                flames,
                ..*paint
            };
            paint.set_if_neq(told);
        }
        let sheltered = cover.is_sheltered(transform.translation());
        let height = transform.translation().y;
        let (_, visibility) = fog_response(weather.fog, sight, height, sheltered);
        let (local_fog, _) = fog_response(banked, sight, height, sheltered);
        fog.color = haze;
        let toward_the_sun = sky.tint(
            Color::srgba(
                0.92,
                0.82 - 0.16 * gold,
                0.68 - 0.30 * gold,
                0.24 * (1.0 - cloud),
            ),
            Color::srgba(0.59, 0.73, 0.95, 0.035 * (1.0 - cloud)),
        );
        let share = 1.0 - GOLD_THINS * spread;
        fog.directional_light_color = toward_the_sun.with_alpha(toward_the_sun.alpha() * share);
        // As wide as the glow over it, which is broad when the sun is low.
        fog.directional_light_exponent = 20.0 - 11.0 * gold - 4.0 * spread;
        fog.falloff = FogFalloff::from_visibility_squared(visibility);
        if let Some(mut environment) = environment {
            environment.intensity = (0.65 * (1.0 - cloud * 0.60)).max(0.18);
        }
        // Warm-up: the first insertion of VolumetricFog in a session compiles
        // its pipelines — a classic one-time hitch that used to land at the
        // first mid-play fog onset. Forcing the pass on (at near-zero density)
        // during the opening seconds moves the compile into the load window.
        // Hysteresis afterwards: on past 0.02, off below 0.008, so the
        // threshold never flickers the component (and its pipeline state) on
        // and off frame to frame.
        let warming = time.elapsed_secs() < VOLUMETRIC_WARMUP_SECONDS;
        let wants_volumetric = !volumetric_fog_disabled()
            && settings.volumetric_fog
            && WeatherQuality::from_name(&settings.quality) != WeatherQuality::Low
            && (warming
                || if has_volumetric {
                    local_fog > 0.008
                } else {
                    local_fog > 0.02
                });
        if wants_volumetric != has_volumetric {
            if wants_volumetric {
                commands.entity(entity).insert(VolumetricFog {
                    ambient_color: Color::srgb(0.60, 0.67, 0.70),
                    // Light of its own is seen only where the sight goes a few metres
                    // through a bank, as a bright line round every roof at its top.
                    ambient_intensity: 0.0,
                    jitter: 0.1,
                    step_count: match WeatherQuality::from_name(&settings.quality) {
                        WeatherQuality::Medium => 32,
                        WeatherQuality::High => 64,
                        WeatherQuality::Low => 16,
                    },
                });
            } else {
                commands.entity(entity).remove::<VolumetricFog>();
            }
        }
        // The volume itself is global; attenuation at the listener is conveyed
        // through its density so the nave stays readable while exterior fog is
        // still visible through the doors.
        for (layer, mut volume, mut visibility_component) in &mut fog_layers {
            let next_visibility = if wants_volumetric {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *visibility_component != next_visibility {
                *visibility_component = next_visibility;
            }
            // A hidden volume needs no density animation; skipping the write
            // keeps the FogVolume unchanged for the render world.
            if next_visibility == Visibility::Hidden {
                continue;
            }
            volume.density_factor = local_fog * layer.strength * BANK_DENSITY;
            let drift = weather.wind * time.elapsed_secs() * 0.000_45;
            volume.density_texture_offset = Vec3::new(
                drift.x.rem_euclid(1.0),
                (time.elapsed_secs() * 0.002).rem_euclid(1.0),
                drift.y.rem_euclid(1.0),
            );
        }
    }
    sky
}

/// The haze grows dark once so little is left of the daylight, at six in the evening, as the sky
/// over it does. In the morning it has the colours of the day a little after six. When it kept them
/// until half past seven in the evening it was twice as light as that sky, and the houses at the
/// end of a street shone. So would the clouds before it.
const HAZE_DIMS: f32 = 0.75;

/// So much more light the haze has on a fair day. From a tower it lay as a dark band, grey and
/// blue, between the city and the sky: 154, 171, 182 of 255 in pictures of the game, and the sky
/// eight degrees up 182, 204, 219. Now it is 178, 192, 200. With twice the light it would be as
/// light as that sky, but the roofs three hundred metres off stand in it too, and would be lost.
const FAIR_HAZE: f32 = 1.44;

/// How much of that there is. The lower the sun, the darker is the sky over the haze, and at six
/// in the evening, as at six in the morning, the two are alike as they are. So the haze is lighter
/// from there on up to where the sun stands at four in the afternoon. The clouds take the light of
/// the sky away too, and under broken clouds the haze has always been light enough.
fn fair_day(sun_up: f32, cloud: f32) -> f32 {
    if dark_haze() {
        return 0.0;
    }
    let high = smoothstep((sun_up - 0.29) / (0.62 - 0.29));
    high * (1.0 - smoothstep((cloud - SHEETS_BEGIN) / (0.48 - SHEETS_BEGIN)))
}

/// Once the sun has set its gold spreads in the haze, until it is so many degrees under the
/// horizon, and thins out by so much. The haze beside it is dark then, and seen from a tower it
/// went over from blue to pink in a narrow, upright zone.
const GOLD_SPREADS_DEG: f32 = 1.5;
const GOLD_THINS: f32 = 0.2;

/// `CATHEDRAL_DARK_HAZE=1` leaves the haze of a fair day as dark, and the gold in it after sunset
/// as narrow, as both were before, to lay two pictures side by side.
fn dark_haze() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var_os("CATHEDRAL_DARK_HAZE").is_some();
        if asked {
            info!("[weather] CATHEDRAL_DARK_HAZE: the haze of a fair day is as dark as before");
        }
        asked
    })
}

/// `CATHEDRAL_FAIR_HAZE=1.25` tries another number, from 1 to 2, in place of [`FAIR_HAZE`]. The colour
/// can be judged only in the game, and pale houses far off come near to that of the haze.
fn fair_haze() -> f32 {
    static ASKED: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| {
        let Some(asked) = std::env::var_os("CATHEDRAL_FAIR_HAZE") else {
            return FAIR_HAZE;
        };
        let number = asked.to_str().and_then(|asked| asked.parse().ok());
        match number.filter(|number| (1.0..=2.0).contains(number)) {
            Some(number) => {
                info!("[weather] CATHEDRAL_FAIR_HAZE: the haze of a fair day has {number} times the light");
                number
            }
            None => {
                warn!("[weather] CATHEDRAL_FAIR_HAZE: {asked:?} is no number from 1 to 2");
                FAIR_HAZE
            }
        }
    })
}

/// So much of the light of the blue behind the night is in the haze before it. In its own grey it
/// lay as another field against the blue, seen from a tower. With all of the light, the houses that
/// stand in it would be lost in the sky.
const HAZE_BEFORE_THE_NIGHT: f32 = 0.8;

/// How dense the two fog banks are in full fog. The sun loses its light over the whole
/// breadth of a bank before it lights any of it, so a dense one is dark and blackens the
/// street behind it. So thin they shine, and the grey haze is what closes the streets. Half
/// as much again already darkens the far end of a street.
const BANK_DENSITY: f32 = 0.005;

/// So much of the fog of the weather lies in the two banks. They are marched through for every
/// pixel, which took 6 ms of the 19 of a frame on the Wickmarket, and in a thin mist all they
/// do is to darken a street by one or two steps of 255. So they are there when a fog closes in,
/// and grow out of nothing. Rain never has them: that of the calendar has no fog, and that
/// which is called for (`weather rain`) no more than 0.18.
fn in_the_banks(fog: f32) -> f32 {
    fog * smoothstep((fog - THIN_MIST) / (GROWN_FOG - THIN_MIST))
}
const THIN_MIST: f32 = 0.2;
/// No fog of the calendar is thinner than this once it has grown.
const GROWN_FOG: f32 = 0.45;

/// `CATHEDRAL_BANKS_IN_RAIN=1` marches through the banks in the thinnest mist too, and so in
/// rain that is called for, to measure what it saves to leave that out.
fn banks_in_rain() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var_os("CATHEDRAL_BANKS_IN_RAIN").is_some();
        if asked {
            info!("[weather] CATHEDRAL_BANKS_IN_RAIN: the fog banks lie in thin mist and rain too");
        }
        asked
    })
}

/// Ablation lever (the `CATHEDRAL_NO_*` family): a 64-step raymarch over two
/// city-scale volumes is one of the render costs Bevy's diagnostics do not
/// price, so the way to price it is a run without it.
///
/// Answered once and remembered, the same way `scene::shadows_disabled` is:
/// `compose_environment` asks per camera per frame, and `var_os` takes the
/// environment lock and allocates an `OsString` to say the same thing each
/// time. The lever is a launch decision, so there is nothing later to notice.
fn volumetric_fog_disabled() -> bool {
    static DISABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DISABLED.get_or_init(|| std::env::var_os("CATHEDRAL_NO_VOLUMETRIC_FOG").is_some())
}

/// Of the light from the edge of the land, at the distance of the veils, the air takes so much,
/// of red, green and blue.
const AIR_TAKES: Vec3 = Vec3::new(0.023, 0.040, 0.082);
/// And so much it lends, at the exposure of the camera, were the full sun not dimmed. But the
/// lower that stands the more air is before it, and the less is left of its blue. Together they
/// are what Bevy's atmosphere does with the land, to two thousandths, on the average of all
/// directions.
const AIR_LENDS: Vec3 = Vec3::new(0.042, 0.109, 0.291);
const AIR_DIMS: Vec3 = Vec3::new(0.214, 0.379, 0.601);

/// What the sun adds to the sky over the land in the first minutes of the morning, were its light
/// full. The haze has the blue of the night still, and lay as a dark field under that sky.
const FIRST_LIGHT: Vec3 = Vec3::new(0.83, 0.72, 0.29);

/// How the haze is coloured by the low sun. The sky over the land is brown and golden then all
/// round, and the haze under it was as blue as at noon. Where the gold round the sun came to an
/// end in it there stood an upright edge.
///
/// It is less than half of what the sky has, for the haze is to be blue beside the gold still. With
/// more it was as grey as smoke.
const LOW_SUN: Vec3 = Vec3::new(1.12, 0.98, 0.91);

/// The haze with so much of the colour of the low sun, and as light as before.
fn in_low_sun(haze: Color, share: f32) -> Color {
    let before = haze.to_linear();
    let warm = LinearRgba::from_vec3(before.to_vec3() * Vec3::ONE.lerp(LOW_SUN, share));
    let warm = warm * (before.luminance() / warm.luminance());
    Srgba::from(warm.with_alpha(1.0)).into()
}

/// The air as a thin veil before the haze over the edge of the land, for the haze there to look
/// as the land does. `key` is the light of the sun or the moon, and `high` how high it stands.
fn air_before_the_land(haze: Color, key: LinearRgba, high: f32) -> Color {
    // It takes most of the blue. Of the others it gives back what it takes too much.
    let share = AIR_TAKES.z;
    let lent = key.to_vec3() * AIR_LENDS * (-AIR_DIMS / (high.max(0.0) + 0.07)).exp();
    let color = (haze.to_linear().to_vec3() * (share - AIR_TAKES) + lent) / share;
    LinearRgba::from_vec3(color).with_alpha(share).into()
}

/// The colour of the clouds of a clear day: the light that the sun or the moon still has after the
/// air, where that of noon is white, and that of the haze round them.
fn lit_clouds(haze: Color, key: LinearRgba, high: f32, moonlit: bool) -> Color {
    let through = |high: f32| (-AIR_DIMS / (high.max(0.0) + 0.07)).exp();
    let light = key.to_vec3() * through(high) / through(0.91);
    let light = light * if moonlit { 1.65 } else { 1.1 } + haze.to_linear().to_vec3() * 0.9;
    LinearRgba::from_vec3(light * LIGHTEST_CLOUD).into()
}

/// `CATHEDRAL_BARE_SKY=1` leaves the clouds of a clear day out and draws the two sheets under any
/// sky, as before, to measure what they take.
fn bare_sky() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var_os("CATHEDRAL_BARE_SKY").is_some();
        if asked {
            info!("[weather] CATHEDRAL_BARE_SKY: a clear sky has no clouds");
        }
        asked
    })
}

fn solar_direction(fraction: f32) -> Vec3 {
    let lat = SUN_LATITUDE_DEG.to_radians();
    let decl = SUN_DECLINATION_DEG.to_radians();
    let (sin_lat, cos_lat) = lat.sin_cos();
    let (sin_decl, cos_decl) = decl.sin_cos();
    let hour_angle = (fraction - 0.5) * TAU;
    let (sin_h, cos_h) = hour_angle.sin_cos();
    let up = sin_lat * sin_decl + cos_lat * cos_decl * cos_h;
    let east = -cos_decl * sin_h;
    let south = (sin_lat * up - sin_decl) / cos_lat;
    Vec3::new(east, up.max(-0.15), south).normalize()
}

/// What lights the shade beside the sky, in candela per square metre: by day what sunlit
/// walls and streets throw back into it, warm, and in the dark what an eye makes out that
/// has grown used to it. The camera stays at daylight exposure, where a street under the
/// evening sky is as black as a cellar and its stairs are not seen. In between the sky
/// still glows, and as no moon is up yet its glow has to do for one.
pub(super) const DAY_SHADE: f32 = 9_600.0;
/// The rooms with lamps and Gaunt Passage keep a deeper shade by day. Their windows, candles and
/// lanterns are set against it.
const DAY_SHADE_INDOORS: f32 = 6_400.0;
const DUSK_SHADE: f32 = 8_000.0;
const NIGHT_SHADE: f32 = 5_000.0;
/// Under a closed sky by day it is the clouds that shine, from every side alike. Without
/// them a wall was as dark in the rain at noon as at midnight.
const CLOUD_SHADE: f32 = 12_000.0;
/// What a room with lamps gets of that of the dark. Beside its lamps, whoever stands there
/// would shine blue. The light of the clouds stays outside.
const INDOORS: f32 = 0.25;
/// It goes down as slowly as this when one comes in, and at once for who is set down that
/// far away between two frames.
const TO_COME_IN_SECONDS: f32 = 1.5;
const SET_DOWN_M: f32 = 5.0;
/// How much of the blue of the dusk is left behind the stars on a night with no moon.
const MOONLESS_GLOW: f32 = 0.2;
/// The colour of the light of the day and that of the dark. The luminance of each is one.
const THROWN_BACK: LinearRgba = LinearRgba::rgb(1.121, 0.986, 0.762);
const DARK_SIGHT: LinearRgba = LinearRgba::rgb(0.62, 1.02, 1.87);

/// How much there is of the dusk. It comes as the sun leaves the streets and outlasts it,
/// until the moon has come up. The dawn is there before the moon goes.
fn dusk(hour: f32) -> f32 {
    let gone = |from: f32, to: f32| smoothstep((hour - from) / (to - from));
    gone(3.75, 5.25) - gone(6.0, 8.0) + gone(17.0, 19.0) - gone(20.75, 22.0)
}

/// The one gives way to the other as the sun goes down or the clouds close, so that the
/// shade never grows darker than by night. What the clouds keep of the `sun` they give back
/// grey, as far as they are closed: `clouds` is 1 under a sky that is, and less in a storm.
/// `deep` is 1 where the day is as in a room, and `indoors` where all of it is.
fn shade_light(
    fraction: f32,
    lit: f32,
    sun: f32,
    clouds: f32,
    [deep, indoors]: [f32; 2],
) -> LinearRgba {
    let up = |hour: f32| solar_direction(hour / 24.0).y;
    let high = smoothstep((solar_direction(fraction).y - up(20.0)) / (up(17.0) - up(20.0)));
    let day = high * sun;
    let sight = DARK_SIGHT.mix(&LinearRgba::WHITE, lit);
    let sky = NIGHT_SHADE + (DUSK_SHADE - NIGHT_SHADE) * dusk(fraction * 24.0);
    let left = 1.0 - (1.0 - INDOORS) * indoors * (1.0 - lit);
    let kept = high * (lit - sun).max(0.0) * clouds * (1.0 - indoors);
    let thrown = DAY_SHADE + (DAY_SHADE_INDOORS - DAY_SHADE) * deep;
    THROWN_BACK * (thrown * day)
        + sight * (sky * left * (1.0 - day))
        + LinearRgba::WHITE * ((CLOUD_SHADE - sky) * kept)
}

fn direct_light_transmission(cloud: f32, storm: f32) -> f32 {
    ((1.0 - cloud.clamp(0.0, 1.0) * 0.88) * (1.0 - storm.clamp(0.0, 1.0) * 0.55)).max(0.025)
}

fn smoothstep(value: f32) -> f32 {
    let t = value.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The sim calls a sky clear up to the first cover, and its overcast has the other.
pub(super) fn closed(cloud_cover: f32) -> f32 {
    smoothstep((cloud_cover - 0.34) / (0.92 - 0.34))
}

/// The sight before the mist is dealt out over the heights. The city that climbs has a
/// longer one in clear weather. It shrinks as the sky closes, and nothing is left of it
/// under a closed sky, in a grown fog or in rain: there the two cities are the same.
fn clear_sight(city: City, weather: &SmoothedWeather) -> f32 {
    let seen = weather.visibility_m;
    if city == City::Level {
        return seen;
    }
    // No drizzle is thinner than 0.1.
    let open = 1.0 - closed(weather.cloud_cover);
    let dry = 1.0 - smoothstep(weather.precipitation / 0.1);
    let bright = 1.0 - smoothstep(weather.fog / GROWN_FOG);
    seen + (TERRACES_SIGHT_M - seen).max(0.0) * open * dry * bright
}

/// Morning mist is a low layer rather than a camera-centred white wall. Rain
/// visibility remains altitude-independent; only the fog contribution burns
/// away as the camera climbs above the roofs.
fn fog_response(fog: f32, visibility_m: f32, camera_y: f32, sheltered: bool) -> (f32, f32) {
    let above_layer = ((camera_y - 12.0) / 38.0).clamp(0.0, 1.0);
    let altitude_relief = fog.clamp(0.0, 1.0) * above_layer;
    let local_fog = fog * (1.0 - above_layer) * if sheltered { 0.22 } else { 1.0 };
    let visibility =
        visibility_m.max(40.0) + (340.0 - visibility_m.max(40.0)).max(0.0) * altitude_relief;
    (
        local_fog.clamp(0.0, 1.0),
        visibility * if sheltered { 1.45 } else { 1.0 },
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "the disc and both cloud sheets share a camera and clock sample"
)]
pub(super) fn animate_sky(
    In(sky): In<Sky>,
    time: Res<Time>,
    weather: Res<SmoothedWeather>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut layers: Query<(
        &CloudLayer,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
    mut veils: VeilQuery,
    mut disc: moon::DiscQuery,
    images: Option<ResMut<Assets<Image>>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(camera) = camera.single() else { return };
    if let Some(mut images) = images {
        moon::place_disc(
            &mut disc,
            sky.moon,
            camera.translation(),
            &mut materials,
            &mut images,
        );
    }
    for (veil, mut mesh, mut transform, material_handle, mut visibility) in &mut veils {
        let color = sky.veils[*veil as usize];
        let next_visibility = if color.alpha() > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next_visibility {
            *visibility = next_visibility;
        }
        if next_visibility == Visibility::Hidden {
            continue;
        }
        transform.translation = camera.translation();
        // Bevy sorts by where a mesh was when it or its material last changed. The domes lie so
        // close that they would trade places as one walks.
        mesh.set_changed();
        if matches!(veil, Veil::Glow | Veil::Aureole) {
            transform.rotation = Quat::from_rotation_arc(Vec3::Y, sky.sun);
        }
        if *veil == Veil::Clouds {
            let turned = (time.elapsed_secs() * CLOUDS_GO_ROUND) % 360.0;
            transform.rotation = Quat::from_rotation_y(turned.to_radians());
        }
        set_base_color_if_changed(&mut materials, &material_handle.0, color);
    }
    for (layer, mut transform, material_handle, mut visibility) in &mut layers {
        let cover = weather.cloud_cover;
        // All there when the sky is no longer clear.
        let begun = if bare_sky() {
            1.0
        } else {
            smoothstep((cover - SHEETS_BEGIN) / (0.34 - SHEETS_BEGIN))
        };
        let next_visibility = if cover > 0.015 && begun > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next_visibility {
            *visibility = next_visibility;
        }
        // A hidden sheet needs no drift and, crucially, no material touch: a
        // `get_mut` on the shared material re-prepares it every frame.
        if next_visibility == Visibility::Hidden {
            continue;
        }
        // Both layers travel downwind; their unequal speeds shear the field
        // without making one cloud deck visibly contradict rain and smoke.
        let drift = cloud_drift(weather.wind, weather.gust, time.elapsed_secs(), layer.depth);
        if layer.tent {
            transform.translation.x = camera.translation().x;
            transform.translation.z = camera.translation().z;
            move_image_if_changed(&mut materials, &material_handle.0, image_shift(drift));
        } else {
            transform.translation.x =
                camera.translation().x + drift.x.rem_euclid(CLOUD_TILE_M) - CLOUD_TILE_M * 0.5;
            transform.translation.z =
                camera.translation().z + drift.y.rem_euclid(CLOUD_TILE_M) - CLOUD_TILE_M * 0.5;
        }
        let darkness = weather.thunder.max(weather.precipitation * 0.65);
        let shade = 0.68 - darkness * 0.34 + layer.depth * 0.08;
        let alpha = (cover * (0.24 + cover * 0.48) * (1.0 - layer.depth * 0.18)).clamp(0.0, 0.78);
        let alpha = alpha * begun;
        set_base_color_if_changed(
            &mut materials,
            &material_handle.0,
            sky.tint_far(
                Color::srgba(shade, shade + 0.025, shade + 0.045, alpha),
                Color::srgba(shade * 0.28, shade * 0.34, shade * 0.43, alpha),
            ),
        );
    }
}

/// 1 by day and 0 by night, of the brightness of the clock.
pub(super) fn daylight(brightness: f32) -> f32 {
    ((brightness - NIGHT_FLOOR) / (1.0 - NIGHT_FLOOR)).clamp(0.0, 1.0)
}

/// Writes a material's base color only when it actually differs:
/// `Assets::get_mut` marks the asset Modified even for an identical value,
/// which re-prepares the material and re-bins everything drawn with it.
fn set_base_color_if_changed(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    color: Color,
) {
    if materials.get(handle).is_some_and(|m| m.base_color != color)
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.base_color = color;
    }
}

/// How far the image of a tent is moved for its clouds to have drifted so far. The tent
/// itself stays around the camera: the near clouds and the far ones go equally far, and only
/// the image of an endless sheet can do that. Whole images make no difference.
fn image_shift(drift: Vec2) -> Vec2 {
    0.5 - drift.map(|along| along.rem_euclid(CLOUD_TILE_M)) / CLOUD_TILE_M
}

/// As for the colour, but the clouds go slowly, and a tenth of a metre up there is not seen.
fn move_image_if_changed(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    to: Vec2,
) {
    let far = |material: &StandardMaterial| {
        let step = material.uv_transform.translation - to;
        step.abs().max_element() * CLOUD_TILE_M > 0.1
    };
    if materials.get(handle).is_some_and(far)
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.uv_transform.translation = to;
    }
}

fn cloud_drift(wind: Vec2, gust: f32, elapsed: f32, depth: f32) -> Vec2 {
    let drift_scale = if depth < 0.5 { 1.0 } else { 0.57 };
    // Gust is a small bounded displacement around the monotonic downwind
    // travel. Multiplying total elapsed time by an oscillating speed would
    // eventually make the apparent cloud velocity reverse.
    let amount =
        elapsed * 0.025 * drift_scale + gust * 0.025 * (elapsed * 0.31 + depth * 2.7).sin();
    wind * amount
}

/// Where the rain ends in each column of drops. The columns stand still until the
/// camera comes to another square, so only then is it asked for again.
#[derive(Default)]
pub(super) struct RainColumns {
    anchor: Option<[f32; 2]>,
    impacts: Vec<f32>,
}

#[allow(
    clippy::too_many_arguments,
    reason = "the bounded precipitation batch is one Bevy system with disjoint ECS inputs"
)]
pub(super) fn animate_precipitation(
    time: Res<Time>,
    weather: Res<SmoothedWeather>,
    cover: Res<PrecipitationOcclusionMap>,
    state: Option<Res<WeatherMeshes>>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rain_visibility: Query<&mut Visibility, (With<RainBatch>, Without<RainImpactBatch>)>,
    mut impact_visibility: Query<&mut Visibility, (With<RainImpactBatch>, Without<RainBatch>)>,
    // The two batches are rewritten every frame it rains; holding their vertex
    // buffers keeps ~475 KB of allocation and the same again of `free` — one
    // buffer of it over glibc's mmap threshold — out of every one of those
    // frames. `write_batch_mesh_reusing` hands them back empty.
    mut rain_scratch: Local<BatchScratch>,
    mut splash_scratch: Local<BatchScratch>,
    mut columns: Local<RainColumns>,
    mut fallen: Local<f32>,
) {
    let Some(state) = state else { return };
    let intensity = weather.precipitation.clamp(0.0, 1.0);
    let active = ((state.capacity as f32) * intensity.powf(0.72)).round() as usize;
    // Compare before writing, as the cloud sheets and the fog volumes three
    // functions away already do: a dry sky would otherwise re-flag both batches
    // every frame for a visibility they have held since the shower ended.
    let rain_wanted = if active > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut rain_visibility {
        if *visibility != rain_wanted {
            *visibility = rain_wanted;
        }
    }
    let has_aftereffects = (weather.surface_wetness > 0.25 && intensity > 0.12)
        || weather.standing_water > 0.03
        || intensity > 0.72;
    let impacts_wanted = if active > 20 || has_aftereffects {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut impact_visibility {
        if *visibility != impacts_wanted {
            *visibility = impacts_wanted;
        }
    }
    let Ok(camera) = camera.single() else { return };
    let camera_position = camera.translation();
    let camera_right = camera.right().as_vec3();
    let horizontal_right = Vec3::new(camera_right.x, 0.0, camera_right.z).normalize_or(Vec3::X);
    let elapsed = time.elapsed_secs();
    let radius = 32.0;
    let fall_speed = 18.0 + intensity * 15.0;
    let span = 38.0;
    // Counted frame by frame: the pace changes as a shower comes and goes, and the pace of now times all
    // the time that has passed would throw every drop up or down by metres in each frame.
    *fallen = (*fallen + time.delta_secs() * fall_speed / span).fract();
    let anchor_x = (camera_position.x / 4.0).floor() * 4.0;
    let anchor_z = (camera_position.z / 4.0).floor() * 4.0;
    if columns.anchor != Some([anchor_x, anchor_z]) {
        columns.anchor = Some([anchor_x, anchor_z]);
        columns.impacts.clear();
    }

    let rain = &mut *rain_scratch;
    let splash = &mut *splash_scratch;

    for index in 0..active {
        let seed = mix64(index as u64 ^ 0x12f4_98ab_73c1);
        let x = anchor_x + signed_unit(seed) * radius;
        let z = anchor_z + signed_unit(mix64(seed ^ 0x91e1)) * radius;
        let phase = (*fallen + unit(mix64(seed ^ 0x3721)) as f32).fract();
        let top_y = camera_position.y + 21.0 - phase * span;
        if index == columns.impacts.len() {
            columns.impacts.push(cover.sample(x, z).impact_y);
        }
        let impact = columns.impacts[index];
        let long = 0.32 + intensity * 1.25;
        let Some((bottom_y, top_y)) = rain_vertical_segment(top_y, impact, long) else {
            continue;
        };
        let fall_seconds = (top_y - bottom_y) / fall_speed;
        let gust_pulse =
            1.0 + weather.gust * (0.20 + 0.22 * (elapsed * 1.37 + unit(seed) as f32 * 5.1).sin());
        let slant =
            Vec3::new(weather.wind.x, 0.0, weather.wind.y) * fall_seconds * gust_pulse.max(0.55);
        let top = Vec3::new(x, top_y, z);
        // `wind_xz_mps` says where the air travels. A falling drop therefore
        // reaches its lower endpoint downwind of its upper endpoint, matching
        // cloud and chimney-smoke drift instead of leaning against them.
        let bottom = Vec3::new(x, bottom_y, z) + slant;
        let half_width = streak_half_width(camera_position.distance(bottom), intensity);
        push_quad(
            &mut rain.positions,
            &mut rain.normals,
            &mut rain.uvs,
            &mut rain.colors,
            &mut rain.indices,
            [
                bottom - horizontal_right * half_width,
                bottom + horizontal_right * half_width,
                top + horizontal_right * half_width,
                top - horizontal_right * half_width,
            ],
            [0.70, 0.82, 0.92, 0.30 + intensity * 0.46],
            -camera.forward().as_vec3(),
        );

        if index % state.splash_stride == 0 && top_y - impact < 1.15 {
            let radius = 0.035 + intensity * 0.10;
            // Over the stone around a well too, which is a little higher than the street.
            let center = Vec3::new(x, impact + 0.04, z);
            push_round(
                &mut splash.positions,
                &mut splash.normals,
                &mut splash.uvs,
                &mut splash.colors,
                &mut splash.indices,
                center,
                &ring(center, radius),
                [0.68, 0.80, 0.88, 0.22 + intensity * 0.30],
                0.0,
            );
        }
    }
    append_weather_aftereffects(
        state.as_ref(),
        &cover,
        camera_position,
        horizontal_right,
        elapsed,
        weather.as_ref(),
        &mut splash.positions,
        &mut splash.normals,
        &mut splash.uvs,
        &mut splash.colors,
        &mut splash.indices,
    );
    write_batch_mesh_reusing(&mut meshes, &state.rain, rain);
    write_batch_mesh_reusing(&mut meshes, &state.impacts, splash);
}

#[allow(
    clippy::too_many_arguments,
    reason = "the single impact mesh owns five parallel vertex buffers"
)]
fn append_weather_aftereffects(
    state: &WeatherMeshes,
    cover: &PrecipitationOcclusionMap,
    camera: Vec3,
    camera_right: Vec3,
    elapsed: f32,
    weather: &SmoothedWeather,
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    colors: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
) {
    if state.quality == WeatherQuality::High
        && weather.precipitation > 0.12
        && weather.surface_wetness > 0.25
    {
        let alpha = (weather.precipitation * weather.surface_wetness).clamp(0.0, 1.0);
        for (sequence, anchor) in state
            .runoff_anchors
            .iter()
            .filter(|anchor| anchor.top.xz().distance_squared(camera.xz()) < 36.0_f32.powi(2))
            .take(24)
            .enumerate()
        {
            let sway = (elapsed * 3.1 + sequence as f32 * 1.73).sin() * 0.018;
            let bottom = Vec3::new(anchor.top.x + sway, anchor.ground_y + 0.04, anchor.top.z);
            let top = anchor.top;
            let width = 0.008 + weather.precipitation * 0.014;
            push_quad(
                positions,
                normals,
                uvs,
                colors,
                indices,
                [
                    bottom - camera_right * width,
                    bottom + camera_right * width,
                    top + camera_right * width,
                    top - camera_right * width,
                ],
                [0.64, 0.76, 0.84, 0.12 + alpha * 0.34],
                -Vec3::Z,
            );
        }
    }

    if state.quality != WeatherQuality::Low && weather.standing_water > 0.03 {
        for (sequence, center) in state
            .puddle_centers
            .iter()
            .filter(|center| center.xz().distance_squared(camera.xz()) < 34.0_f32.powi(2))
            .take(38)
            .enumerate()
        {
            let phase = (elapsed * 0.85 + sequence as f32 * 0.317).fract();
            if phase > 0.42 {
                continue;
            }
            let radius = 0.04 + phase * (0.34 + weather.standing_water * 0.34);
            let alpha = (1.0 - phase / 0.42) * weather.standing_water * 0.34;
            push_round(
                positions,
                normals,
                uvs,
                colors,
                indices,
                *center,
                &ring(*center, radius),
                [0.68, 0.80, 0.86, alpha],
                0.0,
            );
        }
    }

    if weather.precipitation > 0.72 {
        let anchor_x = (camera.x / 4.0).floor() * 4.0;
        let anchor_z = (camera.z / 4.0).floor() * 4.0;
        let mist_count = match state.quality {
            WeatherQuality::Low => 8,
            WeatherQuality::Medium => 16,
            WeatherQuality::High => 24,
        };
        for sequence in 0..mist_count {
            let hash = mix64(sequence ^ 0xe74a_11c3);
            let x = anchor_x + signed_unit(hash) * 26.0;
            let z = anchor_z + signed_unit(hash.rotate_left(23)) * 26.0;
            let sample = cover.sample(x, z);
            if sample.material != super::CoverMaterial::Open {
                continue;
            }
            let half = 0.26 + unit(hash.rotate_left(37)) as f32 * 0.48;
            let base = Vec3::new(x, sample.ground_y + 0.035, z);
            // A little cloud with no edge. As panes, they lay on the street like tiles.
            let middle = base + Vec3::Y * 0.09;
            let around: [Vec3; 12] = std::array::from_fn(|k| {
                let (up, along) = (TAU * k as f32 / 12.0).sin_cos();
                middle + camera_right * (along * half * 1.2) + Vec3::Y * (up * 0.12)
            });
            push_round(
                positions,
                normals,
                uvs,
                colors,
                indices,
                middle,
                &around,
                [0.72, 0.79, 0.82, 0.015 + weather.precipitation * 0.035],
                2.5,
            );
        }
    }
}

fn rain_vertical_segment(top_y: f32, impact_y: f32, length: f32) -> Option<(f32, f32)> {
    if top_y <= impact_y + 0.04 {
        return None;
    }
    let bottom_y = (top_y - length).max(impact_y + 0.035);
    (bottom_y < top_y - 0.015).then_some((bottom_y, top_y))
}

#[allow(clippy::too_many_arguments)]
fn push_quad(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    colors: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
    corners: [Vec3; 4],
    color: [f32; 4],
    normal: Vec3,
) {
    let first = positions.len() as u32;
    positions.extend(corners.map(|corner| corner.to_array()));
    normals.extend([normal.to_array(); 4]);
    uvs.extend([[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    colors.extend([color; 4]);
    indices.extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
}

/// A drop is a pixel or two wide on the screen, and thinner far away. A drop with a breadth
/// of its own was a rod in front of the eye.
fn streak_half_width(away: f32, intensity: f32) -> f32 {
    (away * 0.0011).clamp(0.0016, 0.006 + intensity * 0.010)
}

/// The points of a level circle.
fn ring(center: Vec3, radius: f32) -> [Vec3; 10] {
    std::array::from_fn(|k| {
        let (z, x) = (TAU * k as f32 / 10.0).sin_cos();
        center + Vec3::new(x, 0.0, z) * radius
    })
}

/// A level patch of water that thins out to nothing at `shore`, whose points go round from
/// X to Z. The middle has `middle` of the alpha: 1 for a pool, 0 for the ring of a drop, and
/// more than 1 for a little cloud that thins out all the way.
#[allow(clippy::too_many_arguments)]
fn push_round(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    colors: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
    center: Vec3,
    shore: &[Vec3],
    color: [f32; 4],
    middle: f32,
) {
    /// How far out the water is as deep as it gets.
    const DEEP: f32 = 0.72;
    let first = positions.len() as u32;
    let around = shore.len() as u32;
    let deep = shore.iter().map(|point| center.lerp(*point, DEEP));
    let corners = std::iter::once((center, middle))
        .chain(deep.map(|point| (point, 1.0)))
        .chain(shore.iter().map(|point| (*point, 0.0)));
    for (point, share) in corners {
        positions.push(point.to_array());
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([0.5, 0.5]);
        colors.push([color[0], color[1], color[2], color[3] * share]);
    }
    for k in 0..around {
        let next = (k + 1) % around;
        let [deep, deep_next] = [k, next].map(|k| first + 1 + k);
        let [edge, edge_next] = [deep, deep_next].map(|point| point + around);
        indices.extend_from_slice(&[first, deep_next, deep]);
        indices.extend_from_slice(&[edge_next, edge, deep, edge_next, deep, deep_next]);
    }
}

/// Water lies still, so a puddle needs ground that falls no more than this from one
/// corner of it to another.
const PUDDLE_FALL_M: f32 = 0.05;
/// How many points the shore of a puddle has.
const PUDDLE_SHORE: usize = 14;

fn puddle_mesh(cover: &PrecipitationOcclusionMap) -> (Mesh, Vec<Vec3>) {
    let nav = cathedral_sim::NavData::from_parts(
        include_str!("../../assets/world/navigation.json"),
        include_bytes!("../../assets/world/navigation.bin"),
    )
    .expect("the committed navigation bake already validates at startup");
    let (min, max) = cover.bounds();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let mut centers = Vec::new();
    let mut index = 0_u64;
    let mut z = min.y + 8.0;
    while z < max.y - 8.0 && centers.len() < 720 {
        let mut x = min.x + 8.0;
        while x < max.x - 8.0 && centers.len() < 720 {
            let hash = mix64(index ^ 0xa21c_7f9d);
            let center = Vec2::new(
                x + signed_unit(hash) * 5.0,
                z + signed_unit(hash.rotate_left(21)) * 5.0,
            );
            let sample = cover.sample(center.x, center.y);
            // Stable sparse candidates only on exposed, near-ground cells.
            if puddle_candidate(sample, hash) && puddle_location_is_clear(&nav, center) {
                let half_x = 0.35 + unit(hash.rotate_left(9)) as f32 * 0.8;
                let half_z = 0.22 + unit(hash.rotate_left(37)) as f32 * 0.55;
                // The ground at the corners of the plot it lies in.
                let heights = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].map(|[x, z]| {
                    let corner = center + Vec2::new(x * half_x, z * half_z);
                    cover.sample(corner.x, corner.y).ground_y + 0.018
                });
                let low = heights.into_iter().fold(f32::INFINITY, f32::min);
                let high = heights.into_iter().fold(f32::NEG_INFINITY, f32::max);
                if high - low <= PUDDLE_FALL_M {
                    let y = sample.ground_y + 0.018;
                    centers.push(Vec3::new(center.x, y + 0.004, center.y));
                    let lies = |x: f32, z: f32| {
                        let across = |row: usize| {
                            heights[row] + (heights[row + 1] - heights[row]) * (x + 1.0) * 0.5
                        };
                        let y = across(0) + (across(2) - across(0)) * (z + 1.0) * 0.5;
                        Vec3::new(center.x + x * half_x, y, center.y + z * half_z)
                    };
                    let [bend, lobe] = [13, 45].map(|k| unit(hash.rotate_left(k)) as f32 * TAU);
                    let shore: [Vec3; PUDDLE_SHORE] = std::array::from_fn(|k| {
                        let turn = TAU * k as f32 / PUDDLE_SHORE as f32;
                        let reach = 0.80
                            + 0.12 * (2.0 * turn + bend).sin()
                            + 0.08 * (3.0 * turn + lobe).sin();
                        lies(turn.cos() * reach, turn.sin() * reach)
                    });
                    push_round(
                        &mut positions,
                        &mut normals,
                        &mut uvs,
                        &mut colors,
                        &mut indices,
                        lies(0.0, 0.0),
                        &shore,
                        [1.0; 4],
                        1.0,
                    );
                }
            }
            index += 1;
            x += 13.0;
        }
        z += 13.0;
    }
    (
        batch_mesh(positions, normals, uvs, colors, indices),
        centers,
    )
}

fn puddle_candidate(sample: super::cover::CoverSample, hash: u64) -> bool {
    sample.puddle_surface
        && !sample.sheltered_listener
        && sample.impact_y <= sample.ground_y + 0.05
        && hash.is_multiple_of(11)
}

/// Stay on broad walkable paving while avoiding door thresholds and the
/// narrowest navigation chokes. The puddle is non-colliding, but keeping a dry
/// shoulder around it makes those routes read as deliberate passages.
fn puddle_location_is_clear(nav: &cathedral_sim::NavData, center: Vec2) -> bool {
    const SHOULDER_M: f64 = 1.35;
    [
        [0.0, 0.0],
        [SHOULDER_M, 0.0],
        [-SHOULDER_M, 0.0],
        [0.0, SHOULDER_M],
        [0.0, -SHOULDER_M],
    ]
    .into_iter()
    .all(|offset| {
        nav.is_walkable(
            f64::from(center.x) + offset[0],
            f64::from(center.y) + offset[1],
        )
    })
}

pub(super) fn update_weather_materials(
    clock: SkyClock,
    weather: Res<SmoothedWeather>,
    state: Option<Res<WeatherMeshes>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut puddles: Query<&mut Visibility, With<PuddleBatch>>,
) {
    let Some(state) = state else { return };
    set_base_color_if_changed(
        &mut materials,
        &state.puddle_material,
        Color::srgba(0.10, 0.17, 0.20, weather.standing_water * 0.72),
    );
    let sky = Overhead::now(clock.as_deref(), &weather);
    let mirrored = PUDDLES.of_water(sky);
    if materials
        .get(&state.puddle_material)
        .is_some_and(|puddle| puddle.reflectance != mirrored)
        && let Some(mut puddle) = materials.get_mut(&state.puddle_material)
    {
        puddle.reflectance = mirrored;
    }
    for mut visibility in &mut puddles {
        let next = if state.quality != WeatherQuality::Low && weather.standing_water > 0.015 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next {
            *visibility = next;
        }
    }
    // Nothing lights the rain. In the dark it would shine by itself. Half the colour is a
    // fifth of the light.
    let seen = 0.5 + 0.5 * sky.lit;
    set_base_color_if_changed(
        &mut materials,
        &state.rain_material,
        Color::srgba(
            0.70 * seen,
            0.82 * seen,
            0.92 * seen,
            0.64 + weather.precipitation * 0.22,
        ),
    );
    set_base_color_if_changed(
        &mut materials,
        &state.impact_material,
        Color::srgba(
            0.67 * seen,
            0.78 * seen,
            0.86 * seen,
            0.28 + weather.precipitation * 0.30,
        ),
    );
    // Touch cloud handles here so asset loss is diagnosed by absence rather
    // than a stale resource; color itself is updated by `animate_sky`.
    let _ = &state.cloud_materials;
}

pub(super) fn present_lightning(
    mut commands: Commands,
    time: Res<Time>,
    land: Land,
    mut strikes: MessageReader<WeatherLightning>,
) {
    let now = time.elapsed_secs_f64();
    let nave = land.over(Vec3::new(0.0, 23.0, 68.0));
    for strike in strikes.read() {
        let origin = Vec3::new(
            strike.0.origin_m[0] as f32,
            strike.0.origin_m[1] as f32,
            strike.0.origin_m[2] as f32,
        );
        commands.spawn((
            Name::new(format!("Weather lightning flash {}", strike.0.id)),
            LightningFlash {
                started_at: now,
                strength: strike.0.strength as f32,
                secondary: false,
            },
            PointLight {
                color: Color::srgb(0.72, 0.84, 1.0),
                intensity: lightning_flash_intensity(0.0, strike.0.strength as f32),
                // Strike origins sit at y ∈ [360, 680] m, so the range must
                // reach the ground from sky height with slant to spare — a
                // tighter radius silently stopped most flashes lighting the
                // city at all. It costs every cluster for only 0.24 s.
                range: 1_400.0,
                radius: 24.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(origin),
        ));
        // A simultaneous interior flare makes the rose response legible from
        // the nave without rebuilding a shadow map.
        commands.spawn((
            Name::new(format!("Rose-window lightning flare {}", strike.0.id)),
            LightningFlash {
                started_at: now,
                strength: strike.0.strength as f32 * 0.42,
                secondary: true,
            },
            PointLight {
                color: Color::srgb(0.66, 0.73, 1.0),
                intensity: 8_000_000.0 * strike.0.strength as f32,
                range: 115.0,
                radius: 6.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(nave),
        ));
    }
}

pub(super) fn update_lightning_flashes(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &LightningFlash, &mut PointLight)>,
    rose: Res<WeatherRoseWindow>,
    clock: SkyClock,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs_f64();
    let mut rose_boost = 0.0_f32;
    for (entity, flash, mut light) in &mut flashes {
        let elapsed = now - flash.started_at;
        if elapsed >= LIGHTNING_FLASH_SECONDS {
            commands.entity(entity).despawn();
        } else {
            light.intensity = lightning_flash_intensity(elapsed, flash.strength)
                * if flash.secondary { 0.08 } else { 1.0 };
            if flash.secondary {
                rose_boost = rose_boost.max(lightning_pulse(elapsed) * flash.strength * 9.0);
            }
        }
    }
    if let Some(handle) = &rose.handle {
        // Keep the flash itself bright at night. Always work from the
        // original daylight glass, including on the last frame of a flash.
        let daylight = clock
            .as_deref()
            .filter(|c| c.present)
            .map_or(1.0, |c| c.brightness as f32);
        let target = rose.baseline_emissive * (daylight + rose_boost);
        if materials.get(handle).is_some_and(|m| m.emissive != target)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.emissive = target;
        }
    }
}

fn lightning_pulse(elapsed: f64) -> f32 {
    match elapsed {
        t if t < 0.045 => 1.0,
        t if t < 0.085 => 0.075,
        t if t < 0.135 => 0.47,
        t if t < LIGHTNING_FLASH_SECONDS => {
            ((LIGHTNING_FLASH_SECONDS - t) / (LIGHTNING_FLASH_SECONDS - 0.135)) as f32 * 0.22
        }
        _ => 0.0,
    }
}

fn lightning_flash_intensity(elapsed: f64, strength: f32) -> f32 {
    lightning_pulse(elapsed) * 320_000_000.0 * strength
}

fn mix64(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

fn unit(hash: u64) -> f64 {
    ((hash >> 11) as f64) * (1.0 / ((1_u64 << 53) as f64))
}

fn signed_unit(hash: u64) -> f32 {
    (unit(hash) as f32) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use cathedral_sim::{WeatherConfig, WeatherKind, WeatherMode, WeatherTimeline};

    #[test]
    fn rain_capacity_is_bounded_and_monotonic() {
        for capacity in [800_usize, 1_450, 2_200] {
            let mut previous = 0;
            for step in 0..=100 {
                let intensity = step as f32 / 100.0;
                let count = (capacity as f32 * intensity.powf(0.72)).round() as usize;
                assert!(count >= previous);
                assert!(count <= capacity);
                previous = count;
            }
        }
    }

    #[test]
    fn representative_cloud_states_dim_direct_light_monotonically() {
        let clear = direct_light_transmission(0.08, 0.0);
        let broken = direct_light_transmission(0.45, 0.0);
        let overcast = direct_light_transmission(0.88, 0.0);
        let storm = direct_light_transmission(1.0, 1.0);
        assert!(clear > broken && broken > overcast && overcast > storm);
        assert!(storm >= 0.025);
    }

    #[test]
    fn streaks_stop_above_cover_and_still_exist_for_a_flying_camera() {
        let (bottom, top) = rain_vertical_segment(10.0, 8.0, 5.0).unwrap();
        assert!(bottom > 8.0 && top > bottom);
        assert!(rain_vertical_segment(8.03, 8.0, 1.0).is_none());
        let (flying_bottom, _) = rain_vertical_segment(105.0, 84.0, 1.5).unwrap();
        assert!(flying_bottom > 84.0);
    }

    #[test]
    fn puddle_candidates_are_stable_and_reject_covered_cells() {
        let open = super::super::cover::CoverSample {
            puddle_surface: true,
            ..default()
        };
        assert!(puddle_candidate(open, 22));
        assert_eq!(puddle_candidate(open, 22), puddle_candidate(open, 22));
        let covered = super::super::cover::CoverSample {
            impact_y: 8.0,
            sheltered_listener: true,
            ..open
        };
        assert!(!puddle_candidate(covered, 22));
    }

    #[test]
    fn committed_puddles_and_runoff_are_static_bounded_batches() {
        let cover = PrecipitationOcclusionMap::default();
        let anchors = build_runoff_anchors(&cover);
        assert!(!anchors.is_empty());
        assert!(anchors.len() < 5_000, "{} runoff anchors", anchors.len());
        let (mesh, puddles) = puddle_mesh(&cover);
        assert!(!puddles.is_empty());
        let mut faces = mesh.triangles().unwrap();
        assert!(faces.all(|face| face.normal().unwrap().y > 0.9));
        assert!(puddles.len() <= 720);

        // The water ends in a shore with no corner to it, and none of it is outside the plot
        // that was found clear.
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("puddles without colours")
        };
        let Some(VertexAttributeValues::Float32x3(places)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("puddles without places")
        };
        const EACH: usize = 1 + 2 * PUDDLE_SHORE;
        assert_eq!(places.len(), EACH * puddles.len());
        for (puddle, center) in puddles.iter().enumerate() {
            let of = puddle * EACH..(puddle + 1) * EACH;
            for (k, (color, place)) in colors[of.clone()].iter().zip(&places[of]).enumerate() {
                let out = k > PUDDLE_SHORE;
                assert_eq!(color[3], if out { 0.0 } else { 1.0 });
                let [x, y, z] = (Vec3::from(*place) - *center).abs().to_array();
                assert!(x <= 1.15 && z <= 0.77 && y <= PUDDLE_FALL_M, "{place:?}");
            }
        }
    }

    /// The breadth of a drop as the eye sees it: a rod up close would be many times the
    /// others, and it is never thinner than a millimetre and a half.
    #[test]
    fn a_drop_before_the_eye_is_no_rod() {
        let seen = |away: f32| streak_half_width(away, 1.0) / away;
        for away in [1.5, 3.0, 6.0, 12.0] {
            assert!((0.8..1.2).contains(&(seen(away) / seen(9.0))), "{away} m");
        }
        assert!(0.016 / 1.5 > 5.0 * seen(9.0), "as it was");
        assert!((streak_half_width(30.0, 1.0) - 0.016).abs() < 1e-6);
        assert!(streak_half_width(0.1, 0.0) > 0.0015);
    }

    /// A shower comes and goes, and the faster its drops fall the harder it rains. None of them goes up
    /// again for that, nor down in a flash, however long the game has run.
    #[test]
    fn rain_that_begins_or_ends_falls_as_any_rain() {
        let mut app = App::new();
        let blank = || Mesh::new(default(), default());
        let mut meshes = Assets::<Mesh>::default();
        let (rain, impacts) = (meshes.add(blank()), meshes.add(blank()));
        app.insert_resource(meshes)
            .insert_resource(SmoothedWeather::default())
            .insert_resource(PrecipitationOcclusionMap::default())
            .insert_resource(WeatherMeshes {
                rain: rain.clone(),
                impacts,
                rain_material: default(),
                impact_material: default(),
                puddle_material: default(),
                cloud_materials: default(),
                quality: WeatherQuality::High,
                capacity: 200,
                splash_stride: 4,
                runoff_anchors: Vec::new(),
                puddle_centers: Vec::new(),
            })
            .init_resource::<Time>()
            .add_systems(Update, animate_precipitation);
        // High over the plain outside the city, where no drop reaches the ground.
        app.world_mut().spawn((
            PlayerCamera,
            GlobalTransform::from(Transform::from_xyz(5000.0, 100.0, 5000.0)),
        ));
        let step = 1.0 / 60.0;
        let mut frame = |intensity: f32, seconds: f32| {
            let past = std::time::Duration::from_secs_f32(seconds);
            app.world_mut().resource_mut::<Time>().advance_by(past);
            app.world_mut()
                .resource_mut::<SmoothedWeather>()
                .precipitation = intensity;
            app.update();
            let drops = app.world().resource::<Assets<Mesh>>().get(&rain).unwrap();
            let corners = drops.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let corners = corners.as_float3().unwrap();
            corners.chunks(4).map(|drop| drop[2][1]).collect::<Vec<_>>()
        };
        for each_second in [0.015, -0.015] {
            let mut before = frame(0.5, 1800.0);
            assert!(before.len() > 50, "{}", before.len());
            for k in 1..120 {
                let now = frame(0.5 + each_second * step * k as f32, step);
                for (high, low) in before.iter().zip(&now) {
                    // Those that have come to the end of their way begin it again.
                    let fell = (high - low).rem_euclid(38.0);
                    assert!((0.25..0.6).contains(&fell), "{fell} m in a frame");
                }
                before = now;
            }
        }
    }

    /// The ring of a drop faces up, is clear in the middle and ends in nothing.
    #[test]
    fn a_drop_leaves_a_ring() {
        let (mut positions, mut normals, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
        let (mut colors, mut indices) = (Vec::new(), Vec::new());
        let around = ring(Vec3::Y, 0.2);
        push_round(
            &mut positions,
            &mut normals,
            &mut uvs,
            &mut colors,
            &mut indices,
            Vec3::Y,
            &around,
            [1.0, 1.0, 1.0, 0.5],
            0.0,
        );
        assert_eq!(positions.len(), 21);
        assert_eq!([colors[0][3], colors[1][3], colors[11][3]], [0.0, 0.5, 0.0]);
        let at = |k: u32| Vec3::from(positions[k as usize]);
        let mut whole = 0.0;
        for face in indices.chunks(3) {
            let [a, b, c] = [at(face[0]), at(face[1]), at(face[2])];
            let up = (b - a).cross(c - a).y * 0.5;
            assert!(up > 0.0, "{face:?}");
            whole += up;
        }
        // Nothing of the circle is left out and nothing is covered twice.
        let circle = 0.5 * 10.0 * 0.04 * (TAU / 10.0).sin();
        assert!((whole - circle).abs() < 1e-4, "{whole} of {circle}");
    }

    /// Water stands on the level streets and squares of the terraces, on their paving,
    /// and nowhere that the level city has none.
    #[test]
    fn puddles_and_runoff_go_up_with_the_terraces() {
        use crate::ground::{City, Ground};
        let ground = Ground::of(City::Terraces);
        let [level, terraces] = [City::Level, City::Terraces]
            .map(|city| PrecipitationOcclusionMap::of(city, Ground::of(city)));
        let [before, after] = [&level, &terraces].map(|cover| puddle_mesh(cover).1);
        eprintln!(
            "KAJ_PUDDLES level={} terraces={}",
            before.len(),
            after.len()
        );
        // On the paving in the level city too, and none of them on the margin of the Cut.
        assert!(before.iter().all(|at| (at.y - 0.046).abs() < 0.001));
        assert!(after.len() > 8 && after.len() < before.len());
        for at in &after {
            assert!(before.iter().any(|old| old.xz() == at.xz()), "{at}");
            let over = at.y - ground.y(at.xz());
            assert!((over - 0.046).abs() < 0.001, "{over} m over the street");
        }

        let margin = crate::city::cut_margin();
        let [before, after] = [&level, &terraces].map(build_runoff_anchors);
        // The roof of the merchant's hoist sheds water in the city that climbs alone.
        let (after, own): (Vec<_>, Vec<_>) = after
            .into_iter()
            .partition(|new| before.iter().any(|old| old.top.xz() == new.top.xz()));
        assert_eq!(own.len(), 1);
        assert_eq!(before.len(), after.len());
        for (old, new) in before.iter().zip(&after) {
            assert_eq!(old.top.xz(), new.top.xz());
            let paving = margin.ground_lift(old.top.x, old.top.z) + 0.024;
            assert_eq!(old.ground_y, paving);
            let fall = new.top.y - new.ground_y;
            assert!(fall > 2.0, "{fall} m from {}", new.top);
        }
    }

    #[test]
    fn flash_has_two_pulses_and_ends_before_thunder_can_arrive() {
        assert!(lightning_flash_intensity(0.0, 1.0) > lightning_flash_intensity(0.06, 1.0));
        assert!(lightning_flash_intensity(0.10, 1.0) > lightning_flash_intensity(0.06, 1.0));
        assert_eq!(lightning_flash_intensity(LIGHTNING_FLASH_SECONDS, 1.0), 0.0);
    }

    #[test]
    fn fog_is_dense_at_street_level_and_clears_above_the_roofs() {
        let (street_density, street_visibility) = fog_response(0.9, 70.0, 2.0, false);
        let (sky_density, sky_visibility) = fog_response(0.9, 70.0, 70.0, false);
        assert!(street_density > 0.8);
        assert!(street_visibility < 100.0);
        assert_eq!(sky_density, 0.0);
        assert!(sky_visibility > 300.0);
    }

    /// What is seen through a hundred and fifty metres of both banks in full fog, and how
    /// much of the sun gets into them. Fifteen times as dense, as they once were, they let
    /// through nothing of either.
    #[test]
    fn the_fog_banks_shine_and_do_not_blacken_the_street() {
        let through = |bank: f32, metres: f32| {
            // The mean of the noise, for the bank of the city and for that of the Cut.
            let density = 0.82 * 0.66 * bank;
            (-density * (0.55 + 1.0) * metres).exp()
        };
        let sun = |bank: f32| {
            let breadth = Vec3::new(805.0, 21.0, 826.0).length() * 0.5;
            (-0.82 * 0.66 * 0.55 * bank * breadth).exp()
        };
        assert!(through(BANK_DENSITY, 150.0) > 0.35 && sun(BANK_DENSITY) > 0.2);
        assert!(through(0.075, 150.0) < 0.001 && sun(0.075) < 0.001);
    }

    #[test]
    fn a_grown_fog_lies_in_the_banks_as_thick_as_it_is() {
        for fog in [GROWN_FOG, 0.6, 1.0] {
            assert_eq!(in_the_banks(fog), fog);
        }
        // On its way there it never comes or goes at one stroke.
        let mut last = 0.0;
        for step in 1..=1_000 {
            let now = in_the_banks(step as f32 / 1_000.0);
            assert!((0.0..0.004).contains(&(now - last)), "{step}: {now}");
            last = now;
        }
        // The calendar has no rain with a fog in it, and no fog that does not grow.
        let sky = WeatherTimeline::new(WeatherConfig::default());
        let (mut wet, mut thickest) = (0, Vec::new());
        for day in 0..200 {
            let mut thick = 0.0_f64;
            for quarter in 0..96 {
                let sample = sky.sample(f64::from(day) + f64::from(quarter) / 96.0);
                if sample.precipitation > 0.0 {
                    wet += 1;
                    assert_eq!(sample.fog, 0.0, "day {day}, quarter {quarter}");
                }
                thick = thick.max(sample.fog);
            }
            if thick > 0.0 {
                thickest.push(thick as f32);
            }
        }
        assert!(wet > 1_000 && thickest.len() > 5, "{wet} {thickest:?}");
        assert!(thickest.iter().all(|fog| *fog >= GROWN_FOG), "{thickest:?}");
    }

    /// Neither the camera nor the sun marches through the banks in any rain that can be called
    /// for, though each has a mist of its own that would once have been enough.
    #[test]
    fn no_rain_is_seen_through_the_fog_banks() {
        use super::super::{WeatherPlugin, WorldWeatherState};
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<ClearColor>()
            .init_resource::<GlobalAmbientLight>()
            .add_plugins(WeatherPlugin::new(WeatherSettings {
                quality: "medium".into(),
                ..default()
            }));
        // On the Wickmarket, beside its awnings.
        let eye = Vec3::new(-17.5, 1.5, 241.5);
        let world = app.world_mut();
        let camera = world
            .spawn((
                PlayerCamera,
                Camera3d::default(),
                DistanceFog::default(),
                GlobalTransform::from_translation(eye),
            ))
            .id();
        let sun = world.spawn((Sun, DirectionalLight::default())).id();
        let mut banks = world.query::<(&WeatherFogLayer, &FogVolume, &Visibility)>();
        let mut marched = |app: &mut App| {
            let world = app.world();
            let seen = banks
                .iter(world)
                .filter(|bank| *bank.2 != Visibility::Hidden);
            [
                world.get::<VolumetricFog>(camera).is_some(),
                world.get::<VolumetricLight>(sun).is_some(),
                seen.count() > 0,
            ]
        };
        let run = |app: &mut App, kind: WeatherKind, frames: u32| {
            let called = WeatherTimeline::new(WeatherConfig {
                mode: WeatherMode::Forced(kind),
                ..default()
            })
            .sample(1.5);
            app.world_mut()
                .resource_mut::<WorldWeatherState>()
                .receive(called, 0.0);
            for _ in 0..frames {
                app.update();
            }
            called.fog as f32
        };

        // The opening is over, and the passes that were compiled in it are off again.
        run(&mut app, WeatherKind::Clear, 70);
        assert!(app.world().resource::<Time>().elapsed_secs() > VOLUMETRIC_WARMUP_SECONDS);
        assert_eq!(marched(&mut app), [false; 3]);
        for kind in [
            WeatherKind::Drizzle,
            WeatherKind::Rain,
            WeatherKind::Downpour,
            WeatherKind::Thunderstorm,
        ] {
            for frame in 0..80 {
                let mist = run(&mut app, kind, 1);
                assert!(mist > 0.03, "{kind:?} has no mist, and this shows nothing");
                assert_eq!(marched(&mut app), [false; 3], "{kind:?}, frame {frame}");
            }
        }
        // A fog has all of them, as thick as before.
        run(&mut app, WeatherKind::Fog, 100);
        assert_eq!(marched(&mut app), [true; 3]);
        let fog = app.world().resource::<SmoothedWeather>().fog;
        assert!(fog > 0.8, "{fog}");
        let world = app.world_mut();
        let mut banks = world.query::<(&WeatherFogLayer, &FogVolume)>();
        for (layer, bank) in banks.iter(world) {
            let before = fog * layer.strength * BANK_DENSITY;
            assert!((bank.density_factor - before).abs() < 1e-7);
        }
        // The rain that comes after it washes them away.
        run(&mut app, WeatherKind::Rain, 40);
        assert_eq!(marched(&mut app), [false; 3]);
    }

    /// From the cathedral's terrace the clouds go down behind the land. The sheets of the
    /// level city are what they were, flat and with one image without smaller copies.
    #[test]
    fn the_clouds_reach_the_horizon_of_the_terraces() {
        for (city, breadth, copies) in [(City::Level, 1_900.0, 1), (City::Terraces, 3_200.0, 8)] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<Assets<Mesh>>()
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<StandardMaterial>>()
                .insert_resource(city)
                .init_resource::<PrecipitationOcclusionMap>()
                .insert_resource(WeatherSettings {
                    quality: "low".into(),
                    ..default()
                })
                .add_systems(Startup, setup_weather_rendering);
            app.update();
            let world = app.world_mut();
            let mut sheets = world.query::<(
                &CloudLayer,
                &Transform,
                &Mesh3d,
                &MeshMaterial3d<StandardMaterial>,
            )>();
            assert_eq!(sheets.iter(world).count(), 2);
            for (_, frame, mesh, material) in sheets.iter(world) {
                let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
                let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                let corners = corners.as_float3().unwrap();
                let side = |k: usize| corners.iter().map(move |corner| corner[k]);
                assert_eq!(2.0 * side(0).fold(0.0, f32::max), breadth);
                let far = corners
                    .iter()
                    .map(|&[x, _, z]| x.hypot(z))
                    .fold(0.0, f32::max);
                assert!(
                    far + CLOUD_TILE_M < 2_500.0,
                    "a corner {far} m away is cut off"
                );
                let lowest = frame.translation.y + side(1).fold(0.0, f32::min);
                if city == City::Terraces {
                    assert!((-100.0..-10.0).contains(&lowest), "{lowest}");
                } else {
                    assert_eq!(lowest, frame.translation.y);
                }

                let materials = world.resource::<Assets<StandardMaterial>>();
                let texture = materials
                    .get(&material.0)
                    .unwrap()
                    .base_color_texture
                    .clone();
                let images = world.resource::<Assets<Image>>();
                let image = images.get(&texture.unwrap()).unwrap();
                assert_eq!(image.texture_descriptor.mip_level_count, copies);
                let data = image.data.as_ref().unwrap();
                let alpha: Vec<f32> = data.iter().skip(3).step_by(4).map(|&a| a.into()).collect();
                let sides = [192_usize, 96, 48, 24, 12, 6, 3, 1];
                let pixels: usize = sides[..copies as usize]
                    .iter()
                    .map(|side| side * side)
                    .sum();
                assert_eq!(alpha.len(), pixels);
                let mean = alpha[..192 * 192].iter().sum::<f32>() / (192.0 * 192.0);
                if copies > 1 {
                    assert!((alpha[pixels - 1] - mean).abs() < 2.0, "{mean}");
                }
            }
        }
    }

    /// Through the curtain one sees the clouds that lie behind it on a sheet without an end,
    /// and at its foot whole clouds in much less than a pixel.
    #[test]
    fn the_curtain_shows_the_clouds_that_lie_behind_it() {
        let (over, half) = (155.0, 1_600.0);
        let mesh = cloud_tent_mesh(2.0 * half, 240.0, over);
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let corners = corners.as_float3().unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(tiles)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("the clouds have no image")
        };
        let (mut behind, mut below) = (0, 0);
        for (&[x, y, z], &tile) in corners.iter().zip(tiles) {
            assert!(y == 0.0 || x.abs().max(z.abs()) == half);
            let tile = Vec2::from(tile) * CLOUD_TILE_M;
            if y > -over {
                let seen = Vec2::new(x, z) * over / (over + y);
                assert!(tile.distance(seen) <= 0.001 * seen.length(), "{x} {y} {z}");
                behind += usize::from(y < 0.0);
            } else {
                // The row above shows what is 20 times farther off. From there to the foot
                // the whole image has less than half a metre, and a pixel is two metres.
                assert_eq!(y, -240.0);
                let images = tile.distance(Vec2::new(x, z) * 20.0) / CLOUD_TILE_M;
                assert!((240.0 - 0.95 * over) / images < 0.5, "{images}");
                below += 1;
            }
        }
        assert!(behind > 1_000 && below == 4 * 16 * 2, "{behind} {below}");

        // Every corner of the curtain's upper edge is one of the sheet too.
        let bits = |[x, _, z]: [f32; 3]| [x, z].map(f32::to_bits);
        let (sheet, curtain) = corners.split_at(16 * 16 * 4);
        let sheet: std::collections::HashSet<_> = sheet.iter().map(|&at| bits(at)).collect();
        assert_eq!(sheet.len(), 17 * 17);
        let mut upper = curtain.iter().filter(|at| at[1] == 0.0);
        assert!(upper.all(|&at| sheet.contains(&bits(at))));
    }

    /// The clouds of a tent go on at the same pace when their image begins again.
    #[test]
    fn the_clouds_of_a_tent_drift_without_a_jump() {
        for along in [0.0, 60.0, 189.95, 379.98, -0.05] {
            let [was, now] = [along, along + 0.1].map(|along| image_shift(Vec2::new(along, 20.0)));
            let gone = (was - now) * CLOUD_TILE_M;
            assert_eq!(gone.y, 0.0);
            let over = (gone.x + 95.0).rem_euclid(CLOUD_TILE_M) - 95.0;
            assert!((over - 0.1).abs() < 1e-3, "{along}: {over}");
        }
    }

    /// Only a clear sky lets one see farther, and only in the city that climbs.
    #[test]
    fn a_clear_day_shows_the_cathedral_from_the_lower_squares() {
        let under = |kind, city| {
            let sky = WeatherTimeline::new(WeatherConfig {
                mode: WeatherMode::Forced(kind),
                ..WeatherConfig::default()
            });
            let weather = SmoothedWeather::from_sample(sky.sample(2.5), true);
            (weather.visibility_m, clear_sight(city, &weather))
        };
        for (kind, farther) in [
            (WeatherKind::Clear, true),
            (WeatherKind::BrokenCloud, true),
            (WeatherKind::Overcast, false),
            (WeatherKind::Fog, false),
            (WeatherKind::Drizzle, false),
            (WeatherKind::Rain, false),
            (WeatherKind::Downpour, false),
            (WeatherKind::Thunderstorm, false),
        ] {
            let (seen, level) = under(kind, City::Level);
            assert_eq!(level.to_bits(), seen.to_bits(), "{kind:?}");
            let (_, terraces) = under(kind, City::Terraces);
            assert_eq!(terraces > seen, farther, "{kind:?}: {terraces} m");
            if !farther {
                assert_eq!(terraces, seen, "{kind:?}");
            }
        }
        assert_eq!(
            under(WeatherKind::Clear, City::Terraces).1,
            TERRACES_SIGHT_M
        );
        // Before the sim has said anything.
        let silent = SmoothedWeather::default();
        assert_eq!(clear_sight(City::Terraces, &silent), TERRACES_SIGHT_M);
    }

    /// A month of weather, minute by minute. A minute takes two and a half seconds, and
    /// the picture is eased between them besides.
    #[test]
    fn the_long_sight_never_jumps() {
        let sky = WeatherTimeline::new(WeatherConfig::default());
        let at = |minute: u32| {
            let sample = sky.sample(f64::from(minute) / 1_440.0);
            clear_sight(City::Terraces, &SmoothedWeather::from_sample(sample, true))
        };
        let mut last = at(0);
        let (mut most, mut longest, mut shortest) = (0.0_f32, last, last);
        for minute in 1..30 * 1_440 {
            let now = at(minute);
            most = most.max((now - last).abs());
            (longest, shortest) = (longest.max(now), shortest.min(now));
            last = now;
        }
        println!("KAJ_SIGHT most={most:.1} m a minute, {shortest:.0}..{longest:.0} m");
        assert!((longest - TERRACES_SIGHT_M).abs() < 0.01 && shortest < 200.0);
        assert!(most < 200.0, "{most} m in a minute");
    }

    #[test]
    fn falling_rain_moves_downwind_like_clouds_and_smoke() {
        let wind = Vec3::new(4.0, 0.0, -2.0);
        let top = Vec3::new(1.0, 8.0, 3.0);
        let bottom = Vec3::new(1.0, 3.0, 3.0) + wind * 0.2;
        assert!((bottom - top).xz().dot(wind.xz()) > 0.0);
        let cloud_wind = Vec2::new(wind.x, wind.z);
        for depth in [0.0, 1.0] {
            let early = cloud_drift(cloud_wind, 1.0, 4.0, depth);
            let later = cloud_drift(cloud_wind, 1.0, 5.0, depth);
            assert!((later - early).dot(cloud_wind) > 0.0);
        }
    }
}
