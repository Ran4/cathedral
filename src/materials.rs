//! Shared material helpers for world-scale, repeating surfaces.

use std::path::Path;

use bevy::{
    asset::{AssetEventSystems, AssetPath, RenderAssetUsages, io::AssetSourceId},
    ecs::system::SystemParamItem,
    image::{
        ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    material::OpaqueRendererMethod,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupLayout, BindGroupLayoutEntry,
            BindlessDescriptor, BindlessSlabResourceLimit, RenderPipelineDescriptor,
            SpecializedMeshPipelineError, TextureFormat, UnpreparedBindGroup,
        },
        renderer::RenderDevice,
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
    tasks::ComputeTaskPool,
};

#[cfg(test)]
use bevy::render::render_resource::BindlessResourceType;

/// The city's window panes and the unlit rooms seen behind them. Glass fades with
/// camera distance (see `assets/shaders/window_glass.wgsl`) — up close one sees the
/// room behind it too, at range the pane alone. The batched window meshes span whole
/// map tiles, so the fade must be per-fragment; no per-entity swap could do it.
pub type WindowGlassMaterial = ExtendedMaterial<StandardMaterial, WindowGlassExtension>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct WindowGlassExtension {
    /// x: metres where the pane is at its clearest, y: metres where it is
    /// fully opaque again, z: the mean point-blank alpha, w: how much of the light in the
    /// shade a pane mirrors by day (`weather/materials.rs`).
    #[uniform(100)]
    pub fade: Vec4,
    /// One shared, fixed-size table for the entire town. The opaque room
    /// and the blended pane in front of it read the same slot.
    #[storage(101, read_only, visibility(fragment))]
    pub candles: Handle<ShaderBuffer>,
}

impl MaterialExtension for WindowGlassExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/window_glass.wgsl".into()
    }
}

type Extended<E> = ExtendedMaterial<StandardMaterial, E>;

/// A standard surface with something `#[bindless]` over it. The renderer draws the meshes in sets,
/// and has work to do for each set in every frame. No set has meshes of two groups of materials.
/// A kind that is not bindless has a group for every material of it, and of one that is, all lie
/// in one.
///
/// It is an [`ExtendedMaterial`] in everything but the order of its two index tables. Bevy 0.19
/// looks for a table with the comparison turned round (`get_bindless_index_table` in
/// `bevy_pbr/src/material_bind_groups.rs`), so with the table of the surface first it never finds
/// that one when a material changes. What the surface had is then not given back, and every step of the
/// rain leaves some rows behind for the whole game. Look there again with every new Bevy.
#[derive(Asset, TypePath, Debug, Clone, Deref, DerefMut)]
pub struct Over<E: Layer>(pub Extended<E>);

/// What can lie [`Over`] a surface.
pub trait Layer: MaterialExtension {
    /// For measuring only: whether every material of the kind has a group of its own, as before. It
    /// looks the same.
    fn alone() -> bool {
        own_groups()
    }
}

/// For measuring only: with `CATHEDRAL_OWN_GROUPS=1` that is so of the streets, the walls and the
/// flags.
pub fn own_groups() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("CATHEDRAL_OWN_GROUPS").is_some())
}

/// Whether all meshes of the city tell the same of their corners, so that more of them are drawn
/// in one set. For measuring only, `CATHEDRAL_OWN_LAYOUTS=1` has each tell only what it needs, as
/// before. It looks the same.
pub fn one_layout() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("CATHEDRAL_OWN_LAYOUTS").is_none())
}

impl<E: Layer> Over<E> {
    pub fn new(base: StandardMaterial, extension: E) -> Self {
        Self(ExtendedMaterial { base, extension })
    }
}

/// What lies in the rows of a kind that are its own, from 100 on. Each row is looked for as Bevy
/// does it, and has to be found.
#[cfg(test)]
pub(crate) fn rows_over<E: Layer>() -> Vec<BindlessResourceType> {
    use std::cmp::Ordering;
    let both = Over::<E>::bindless_descriptor().expect("it is bindless");
    for (row, kind) in both.resources.iter().enumerate() {
        let row = row as u32;
        let found = both.index_tables.binary_search_by(|table| {
            if row < table.indices.start.0 {
                Ordering::Less
            } else if row >= table.indices.end.0 {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });
        assert!(
            *kind == BindlessResourceType::None || found.is_ok(),
            "nobody finds row {row}"
        );
    }
    both.resources[100..].to_vec()
}

impl<E: Layer> AsBindGroup for Over<E> {
    type Data = <Extended<E> as AsBindGroup>::Data;
    type Param = <Extended<E> as AsBindGroup>::Param;

    fn bindless_slot_count() -> Option<BindlessSlabResourceLimit> {
        Extended::<E>::bindless_slot_count().filter(|_| !E::alone())
    }

    fn bindless_supported(device: &RenderDevice) -> bool {
        Extended::<E>::bindless_supported(device)
    }

    fn label() -> &'static str {
        Extended::<E>::label()
    }

    fn bind_group_data(&self) -> Self::Data {
        self.0.bind_group_data()
    }

    fn unprepared_bind_group(
        &self,
        layout: &BindGroupLayout,
        device: &RenderDevice,
        param: &mut SystemParamItem<'_, '_, Self::Param>,
        force_no_bindless: bool,
    ) -> Result<UnpreparedBindGroup, AsBindGroupError> {
        let alone = force_no_bindless || E::alone();
        self.0.unprepared_bind_group(layout, device, param, alone)
    }

    fn bind_group_layout_entries(
        device: &RenderDevice,
        force_no_bindless: bool,
    ) -> Vec<BindGroupLayoutEntry> {
        Extended::<E>::bind_group_layout_entries(device, force_no_bindless || E::alone())
    }

    fn bindless_descriptor() -> Option<BindlessDescriptor> {
        let mut both = Extended::<E>::bindless_descriptor()?;
        both.index_tables.to_mut().reverse();
        Some(both)
    }
}

impl<E: Layer> Material for Over<E> {
    fn vertex_shader() -> ShaderRef {
        Extended::<E>::vertex_shader()
    }

    fn fragment_shader() -> ShaderRef {
        Extended::<E>::fragment_shader()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.0.alpha_mode()
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        self.0.opaque_render_method()
    }

    fn depth_bias(&self) -> f32 {
        self.0.depth_bias()
    }

    fn reads_view_transmission_texture(&self) -> bool {
        self.0.reads_view_transmission_texture()
    }

    fn enable_prepass() -> bool {
        Extended::<E>::enable_prepass()
    }

    fn enable_shadows() -> bool {
        Extended::<E>::enable_shadows()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        Extended::<E>::prepass_vertex_shader()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        Extended::<E>::prepass_fragment_shader()
    }

    fn deferred_vertex_shader() -> ShaderRef {
        Extended::<E>::deferred_vertex_shader()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        Extended::<E>::deferred_fragment_shader()
    }

    fn specialize(
        pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let key = MaterialPipelineKey::<Extended<E>> {
            mesh_key: key.mesh_key,
            bind_group_data: key.bind_group_data,
        };
        Extended::<E>::specialize(pipeline, descriptor, layout, key)
    }
}

/// Ablation lever (the `CATHEDRAL_NO_*` family), for measuring only: what do the kinds of material
/// that the city has of its own cost beside `StandardMaterial`? The shapes of the city stay what
/// they are, so a run differs from the next in nothing but the material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnKinds {
    /// As the game is played.
    Worn,
    /// `CATHEDRAL_PLAIN_MATERIALS=1`: the streets, the walls, the roofs, the flags by the
    /// Ilvane Chapel and the turf of Saint Maren's keep the plain materials that they were built
    /// in.
    Idle,
    /// `CATHEDRAL_PLAIN_MATERIALS=2`: and the renderer does not even know the kinds that they
    /// have otherwise.
    Unknown,
}

impl OwnKinds {
    pub fn asked() -> Self {
        Self::of(std::env::var("CATHEDRAL_PLAIN_MATERIALS").ok().as_deref())
    }

    fn of(asked: Option<&str>) -> Self {
        match asked {
            Some("1") => Self::Idle,
            Some("2") => Self::Unknown,
            _ => Self::Worn,
        }
    }
}

/// Physical width and depth represented by one full floor texture tile.
pub const FLOOR_TEXTURE_SPAN_METERS: f32 = 6.0;

/// Loads a color texture with smooth, anisotropic filtering and wrapping on
/// both axes. Large world surfaces provide UVs outside 0..1 so the artwork
/// repeats at a believable physical scale instead of stretching once.
pub fn load_repeating_texture(
    asset_server: &AssetServer,
    path: impl Into<AssetPath<'static>>,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler
                .set_address_mode(ImageAddressMode::Repeat)
                .set_anisotropic_filter(8);
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load(path)
}

/// The wood of the front doors. It is looked at once more after it has been read
/// (`home_doors::reflected_grain`).
pub const DOOR_WOOD: &str = "textures/ombreval_timber.png";

/// What is done with the pictures of the city between the disk and the graphics card.
pub struct PicturesPlugin;

impl Plugin for PicturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, add_smaller_copies.after(AssetEventSystems));
        if std::env::var_os("CATHEDRAL_KEEP_PICTURES").is_some() {
            info!("[pictures] the renderer gets a copy of each, and the game keeps its own");
        } else {
            app.add_systems(PostUpdate, give_pictures_away.after(AssetEventSystems));
        }
    }
}

/// Lets the renderer have every picture that has been read from a file, and not a copy of it. The
/// first frame has most of a gigabyte of them, and nothing here looks at them again. What the
/// game paints for itself says for itself who needs it. It runs after `AssetEventSystems`, in the
/// frame a picture is loaded and before it goes to the renderer.
///
/// `CATHEDRAL_KEEP_PICTURES=1` leaves it out, for measuring.
fn give_pictures_away(
    mut loaded: MessageReader<AssetEvent<Image>>,
    files: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in loaded.read() {
        if let AssetEvent::Added { id } = event
            && let Some(file) = files.get_path(*id)
            && *file.source() == AssetSourceId::Default
            && file.path() != Path::new(DOOR_WOOD)
            && let Some(image) = images.get_mut_untracked(*id)
        {
            image.asset_usage = RenderAssetUsages::RENDER_WORLD;
        }
    }
}

/// Gives every repeating picture that came without them its smaller copies, in the frame it is
/// loaded and before it goes to the graphics card. A pixel far off takes in whole stones, and
/// without the copies it showed one grain of them picked at random: walls, roofs and timber
/// were speckled, and they swarmed as one walked. It runs after `AssetEventSystems`.
///
/// Some twenty of them have come when the first frame does, so they are shared out.
pub fn add_smaller_copies(
    mut loaded: MessageReader<AssetEvent<Image>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut without = Vec::new();
    for event in loaded.read() {
        if let AssetEvent::Added { id } = event
            && images.get(*id).is_some_and(repeats_in_one_size)
            && let Some(image) = images.get_mut_untracked(*id)
        {
            without.push((*id, std::mem::take(image)));
        }
    }
    if without.is_empty() {
        return;
    }
    let done = ComputeTaskPool::get().scope(|scope| {
        for (id, image) in without {
            scope.spawn(async move { (id, with_smaller_copies(image)) });
        }
    });
    for (id, done) in done {
        if let Some(image) = images.get_mut_untracked(id) {
            *image = done;
        }
    }
    crate::start::done("copies");
}

fn repeats_in_one_size(image: &Image) -> bool {
    let ImageSampler::Descriptor(sampler) = &image.sampler else {
        return false;
    };
    let shape = &image.texture_descriptor;
    let pixels = shape.size.width as usize * shape.size.height as usize;
    matches!(sampler.address_mode_u, ImageAddressMode::Repeat)
        && matches!(sampler.mipmap_filter, ImageFilterMode::Linear)
        && matches!(
            shape.format,
            TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
        )
        && shape.mip_level_count == 1
        && image
            .data
            .as_ref()
            .is_some_and(|data| data.len() == 4 * pixels)
}

/// Halves a picture of eight bits a channel again and again, down to one pixel of its mean.
pub fn with_smaller_copies(mut image: Image) -> Image {
    // The mean is one of light, and not of the numbers that stand for it.
    let srgb = image.texture_descriptor.format.is_srgb();
    let light: [f32; 256] = std::array::from_fn(|value| {
        let value = value as f32 / 255.0;
        if srgb {
            Srgba::gamma_function(value)
        } else {
            value
        }
    });
    const STEPS: usize = 4096;
    let number: Vec<u8> = (0..=STEPS)
        .map(|step| {
            let light = step as f32 / STEPS as f32;
            let value = if srgb {
                Srgba::gamma_function_inverse(light)
            } else {
                light
            };
            (value * 255.0).round() as u8
        })
        .collect();
    let mut all = image.data.take().unwrap_or_default();
    let [mut width, mut height] = [image.width(), image.height()].map(|side| side as usize);
    let (mut last, mut levels) = (0, 1);
    while width > 1 || height > 1 {
        let [wide, high] = [width, height].map(|side| (side / 2).max(1));
        let (across, down) = (width / wide, height / high);
        let share = 1.0 / (across * down) as f32;
        let next = all.len();
        all.reserve(4 * wide * high);
        for y in 0..high {
            for x in 0..wide {
                let mut mean = [0.0; 4];
                for row in y * down..(y + 1) * down {
                    for column in x * across..(x + 1) * across {
                        let at = last + 4 * (row * width + column);
                        for (mean, value) in mean.iter_mut().zip(&all[at..at + 3]) {
                            *mean += share * light[usize::from(*value)];
                        }
                        mean[3] += share * f32::from(all[at + 3]);
                    }
                }
                let [red, green, blue] = [0, 1, 2]
                    .map(|channel| number[(mean[channel] * STEPS as f32).round() as usize]);
                all.extend([red, green, blue, mean[3].round() as u8]);
            }
        }
        (width, height, last) = (wide, high, next);
        levels += 1;
    }
    image.data = Some(all);
    image.texture_descriptor.mip_level_count = levels;
    if let ImageSampler::Descriptor(sampler) = &mut image.sampler {
        sampler.mipmap_filter = ImageFilterMode::Linear;
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        image::{CompressedImageFormats, ImageLoader},
        render::render_resource::{Extent3d, TextureDimension},
    };
    use std::time::{Duration, Instant};

    #[test]
    fn the_city_is_plain_only_for_who_asks() {
        for (asked, kinds) in [
            (None, OwnKinds::Worn),
            (Some(""), OwnKinds::Worn),
            (Some("0"), OwnKinds::Worn),
            (Some("1"), OwnKinds::Idle),
            (Some("2"), OwnKinds::Unknown),
        ] {
            assert_eq!(OwnKinds::of(asked), kinds, "{asked:?}");
        }
    }

    fn picture(size: [u32; 2], address: ImageAddressMode, pixels: Vec<u8>) -> Image {
        let mut image = Image::new(
            Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        let mut sampler = ImageSamplerDescriptor::linear();
        sampler.set_address_mode(address);
        image.sampler = ImageSampler::Descriptor(sampler);
        image
    }

    /// Only pictures from files are given away, and not the one that the front doors look at.
    #[test]
    fn the_renderer_gets_the_pictures_themselves_and_the_doors_keep_their_wood() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .add_systems(PostUpdate, give_pictures_away.after(AssetEventSystems));
        let files = app.world().resource::<AssetServer>().clone();
        let wood = load_repeating_texture(&files, DOOR_WOOD);
        let smoke: Handle<Image> = files.load("textures/ombreval_smoke.png");
        let mut own = picture([1, 1], ImageAddressMode::Repeat, vec![9; 4]);
        own.asset_usage = RenderAssetUsages::default();
        let own = app.world_mut().resource_mut::<Assets<Image>>().add(own);
        let started = Instant::now();
        while [&wood, &smoke]
            .iter()
            .any(|file| !files.is_loaded(file.id()))
        {
            assert!(started.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
            app.update();
        }
        app.update();
        let images = app.world().resource::<Assets<Image>>();
        for (image, usage) in [
            (&wood, RenderAssetUsages::default()),
            (&smoke, RenderAssetUsages::RENDER_WORLD),
            (&own, RenderAssetUsages::default()),
        ] {
            let image = images.get(image).unwrap();
            assert_eq!(image.asset_usage, usage);
            assert!(image.data.is_some());
        }
    }

    #[test]
    fn a_wall_far_off_has_the_mean_light_of_its_stones() {
        // Black and white by turns, six wide and four high.
        let checks: Vec<u8> = (0..24)
            .flat_map(|i| {
                let value = if (i % 6 + i / 6) % 2 == 0 { 0 } else { 255 };
                [value, value, value, 255]
            })
            .collect();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .add_systems(PostUpdate, add_smaller_copies.after(AssetEventSystems));
        let [wall, sign] =
            [ImageAddressMode::Repeat, ImageAddressMode::ClampToEdge].map(|address| {
                let image = picture([6, 4], address, checks.clone());
                app.world_mut().resource_mut::<Assets<Image>>().add(image)
            });
        for _ in 0..3 {
            app.update();
        }
        let images = app.world().resource::<Assets<Image>>();
        let wall = images.get(&wall).unwrap();
        assert_eq!(wall.texture_descriptor.mip_level_count, 3);
        let data = wall.data.as_ref().unwrap();
        assert_eq!(data.len(), 4 * (6 * 4 + 3 * 2 + 1));
        assert_eq!(data[..96], checks);
        // Half the light, which is far more than half the number.
        for pixel in data[96..].chunks_exact(4) {
            assert_eq!(pixel, [188, 188, 188, 255]);
        }
        let sign = images.get(&sign).unwrap();
        assert_eq!(sign.texture_descriptor.mip_level_count, 1);
        assert_eq!(sign.data.as_ref().unwrap().len(), 96);
    }

    #[test]
    fn a_plain_colour_stays_as_it_is() {
        for value in 0..=255 {
            let pixels = [value, 255 - value, 7, value].repeat(16);
            let image = with_smaller_copies(picture([4, 4], ImageAddressMode::Repeat, pixels));
            let data = image.data.unwrap();
            assert_eq!(data.len(), 4 * (16 + 4 + 1));
            for pixel in data.chunks_exact(4) {
                assert_eq!(pixel, [value, 255 - value, 7, value]);
            }
        }
    }
}
