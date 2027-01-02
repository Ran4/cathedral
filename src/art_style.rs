//! Optional paint for the player's view, after tone mapping and before SMAA and UI.
//! Original leaves the city's normal ACES render path intact.

use bevy::{
    anti_alias::smaa::smaa,
    asset::RenderAssetUsages,
    core_pipeline::{
        Core3dSystems, FullscreenShader,
        prepass::ViewPrepassTextures,
        schedule::Core3d,
        tonemapping::{Tonemapping, prepare_view_tonemapping_pipelines, tonemapping},
    },
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    input::{InputSystems, keyboard::KeyboardInput},
    pbr::{FogMeta, GpuFog, ViewFogUniformOffset},
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        diagnostic::RecordDiagnostics,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        texture::GpuImage,
        view::{ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
    window::{CursorOptions, PrimaryWindow},
};

use crate::{
    controller::PlayerCamera,
    dream::{AirUniform, DreamAir},
    smart_actors::{ChatInputSet, ChatInputState},
};

pub struct ArtStylePlugin;

// Bloom enables the default HDR main colour attachment on the player camera.
const PAINT_FORMAT: TextureFormat = TextureFormat::Rgba16Float;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, ExtractComponent)]
#[extract_component_filter(With<PlayerCamera>)]
#[require(Sight)]
pub enum ArtStyle {
    #[default]
    Original,
    Limewash,
    StainedGlass,
    /// The glass, and the fog of the dream over it. Nobody chooses this one.
    Dream,
}

/// What the paint is told of the weather and the hour (`weather/render.rs`).
#[derive(Component, Clone, Copy, Debug, PartialEq, ExtractComponent, ShaderType)]
#[extract_component_filter(With<PlayerCamera>)]
pub(crate) struct Sight {
    /// How far one sees down in the streets. Over the roofs the fog of the game grows thin, and the
    /// paint would take a fog below for dry air.
    pub metres: f32,
    /// How much of the light about one is that of lanterns, candles and fires: 1 by night, and in a
    /// room as dark as one. All is red in it, and the paint is not to take a face for red cloth.
    pub flames: f32,
    /// How far up the map is, from 0 to 1. Its ink stays as dark as it is, and is not lifted as a
    /// dark alley is.
    pub page: f32,
}

impl Default for Sight {
    /// Dry air, and day.
    fn default() -> Self {
        Self {
            metres: 900.0,
            flames: 0.0,
            page: 0.0,
        }
    }
}

impl ArtStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Limewash => "Målad kalk",
            Self::StainedGlass => "Blyglas",
            Self::Dream => "Drömmen",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Original => Self::Limewash,
            Self::Limewash => Self::StainedGlass,
            Self::StainedGlass => Self::Original,
            Self::Dream => Self::Dream,
        }
    }

    pub(crate) fn tonemapping(self) -> Tonemapping {
        match self {
            Self::Original => Tonemapping::AcesFitted,
            Self::Limewash | Self::StainedGlass | Self::Dream => Tonemapping::Reinhard,
        }
    }
}

impl Plugin for ArtStylePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<ArtStyle>::default(),
            ExtractComponentPlugin::<Sight>::default(),
            UniformComponentPlugin::<Sight>::default(),
        ))
        .init_resource::<StylePresses>()
        .add_systems(
            PreUpdate,
            collect_style_presses
                .after(InputSystems)
                .after(ChatInputSet),
        )
        .add_systems(PostUpdate, cycle_style);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .init_resource::<DreamAirBuffer>()
                .add_systems(RenderStartup, init_pipelines)
                .add_systems(
                    Render,
                    send_the_air
                        .in_set(RenderSystems::PrepareResources)
                        .run_if(resource_exists::<DreamAir>),
                )
                .add_systems(
                    Render,
                    build_the_painted_curve
                        .in_set(RenderSystems::Prepare)
                        .before(prepare_view_tonemapping_pipelines),
                )
                .add_systems(
                    Core3d,
                    paint_city
                        .in_set(Core3dSystems::PostProcess)
                        .after(tonemapping)
                        .before(smaa),
                );
        }
    }
}

/// Physical Ö presses in this frame, after chat has consumed its input.
#[derive(Resource, Default)]
pub(crate) struct StylePresses(usize);

fn collect_style_presses(
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<(Entity, &CursorOptions), With<PrimaryWindow>>,
    mut events: MessageReader<KeyboardInput>,
    mut presses: ResMut<StylePresses>,
) {
    let (primary, cursor) = window.into_inner();
    presses.0 = 0;
    // Check both sides of Update. An overlay closing this frame still owns Ö.
    if cursor.visible || !keys.just_pressed(KeyCode::Semicolon) {
        events.clear();
        return;
    }

    // ButtonInput collapses several taps in one frame. It can also report an
    // OS repeat as a new press after chat cleared the keyboard on close.
    let mut physical = false;
    for event in events.read() {
        if event.key_code == KeyCode::Semicolon && event.state.is_pressed() {
            physical = true;
            if event.window == primary && !event.repeat {
                presses.0 += 1;
            }
        }
    }
    if !physical {
        // A button-only press has no corresponding raw keyboard event.
        presses.0 = 1;
    }
}

// The menu, map, journal and inventory show the cursor while they own input.
// Visibility follows the UI even if the OS refuses to re-grab the mouse.
pub(crate) fn cycle_style(
    presses: Res<StylePresses>,
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    chat: Option<Res<ChatInputState>>,
    camera: Single<(&mut ArtStyle, &mut Tonemapping), With<PlayerCamera>>,
) {
    if presses.0 == 0 || cursor.visible || chat.is_some_and(|chat| chat.open) {
        return;
    }
    let (mut style, mut tone) = camera.into_inner();
    for _ in 0..presses.0 {
        let next = style.next();
        *style = next;
        tone.set_if_neq(next.tonemapping());
        info!("Art style: {}", next.label());
    }
}

#[derive(Resource)]
struct PaintPipelines {
    layout: BindGroupLayoutDescriptor,
    material: Handle<Image>,
    limewash: CachedRenderPipelineId,
    stained_glass: CachedRenderPipelineId,
    /// The glass with two bindings more: how high the fog stands, and the air itself.
    dream_layout: BindGroupLayoutDescriptor,
    dream: CachedRenderPipelineId,
}

/// The air of the dream, as the renderer has it.
#[derive(Resource, Default)]
struct DreamAirBuffer(UniformBuffer<AirUniform>);

fn send_the_air(
    air: Res<DreamAir>,
    mut buffer: ResMut<DreamAirBuffer>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    buffer.0.set(air.uniform);
    buffer.0.write_buffer(&device, &queue);
}

fn init_pipelines(
    mut commands: Commands,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    // What they all read. The two styles that one can choose have the sight in the streets too.
    let shared = || {
        (
            texture_2d(TextureSampleType::Float { filterable: false }),
            texture_depth_2d(),
            texture_2d(TextureSampleType::Float { filterable: false }),
            uniform_buffer::<ViewUniform>(true),
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
            uniform_buffer::<GpuFog>(true),
        )
    };
    let (scene, depths, normals, view, sheet, repeats, fog) = shared();
    let layout = BindGroupLayoutDescriptor::new(
        "city_paint_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                scene,
                depths,
                normals,
                view,
                sheet,
                repeats,
                fog,
                uniform_buffer::<Sight>(true),
            ),
        ),
    );
    let (scene, depths, normals, view, sheet, repeats, fog) = shared();
    let dream_layout = BindGroupLayoutDescriptor::new(
        "dream_paint_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                scene,
                depths,
                normals,
                view,
                sheet,
                repeats,
                fog,
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<AirUniform>(false),
            ),
        ),
    );
    // The four linear channels (lead, pane tint, clouding, bevel)
    // include the whole mip chain. The plaster also uses the clouding.
    let material = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
            let mut sampler = ImageSamplerDescriptor::linear();
            sampler
                .set_address_mode(ImageAddressMode::Repeat)
                .set_anisotropic_filter(4);
            settings.sampler = ImageSampler::Descriptor(sampler);
        })
        .load("textures/ombreval_vitraux.ktx2");

    // Original never needs a paint pipeline.
    let shader: Handle<Shader> = assets.load("shaders/art_style.wgsl");
    let queue = |entry: &'static str, layout: &BindGroupLayoutDescriptor| {
        let shader_defs = if entry == "dream" {
            vec!["DREAM".into()]
        } else {
            vec![]
        };
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(entry.into()),
            layout: vec![layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: shader.clone(),
                shader_defs,
                entry_point: Some(entry.into()),
                targets: vec![Some(ColorTargetState {
                    format: PAINT_FORMAT,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        })
    };
    commands.insert_resource(PaintPipelines {
        limewash: queue("limewash", &layout),
        stained_glass: queue("stained_glass", &layout),
        dream: queue("dream", &dream_layout),
        layout,
        dream_layout,
        material,
    });
}

/// Asks for the program of the painted views' tone curve in the first frame, behind the
/// opening picture. Bevy builds one only when a camera wants it, and shows the city with no
/// curve at all until it is there: a glaring frame or more at the first Ö. The next frame
/// has the curve of the style again.
fn build_the_painted_curve(
    mut asked: Local<bool>,
    mut views: Query<&mut Tonemapping, (With<ArtStyle>, With<ViewTarget>)>,
) {
    if *asked {
        return;
    }
    for mut curve in &mut views {
        *curve = ArtStyle::Limewash.tonemapping();
        *asked = true;
    }
}

fn paint_city(
    view: ViewQuery<(
        &ViewTarget,
        &ViewPrepassTextures,
        &ViewUniformOffset,
        &ViewFogUniformOffset,
        &DynamicUniformIndex<Sight>,
        &ArtStyle,
    )>,
    (uniforms, fogs, sights): (
        Res<ViewUniforms>,
        Res<FogMeta>,
        Res<ComponentUniforms<Sight>>,
    ),
    paints: Res<PaintPipelines>,
    (air, air_buffer): (Option<Res<DreamAir>>, Res<DreamAirBuffer>),
    images: Res<RenderAssets<GpuImage>>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (target, prepass, offset, fog, sight, style) = view.into_inner();
    let id = match style {
        ArtStyle::Original => return,
        ArtStyle::Limewash => paints.limewash,
        ArtStyle::StainedGlass => paints.stained_glass,
        ArtStyle::Dream => paints.dream,
    };

    // Bloom gives the player an HDR target. SSAO already provides single-sample
    // depth and world normals. Never flip the target until all inputs exist.
    if target.main_texture_format() != PAINT_FORMAT {
        return;
    }
    let (
        Some(pipeline),
        Some(depth),
        Some(normals),
        Some(view_binding),
        Some(fog_binding),
        Some(sight_binding),
        Some(material),
    ) = (
        cache.get_render_pipeline(id),
        prepass.depth_view(),
        prepass.normal_view(),
        uniforms.uniforms.binding(),
        fogs.gpu_fogs.binding(),
        sights.uniforms().binding(),
        images.get(&paints.material),
    )
    else {
        return;
    };

    let tops = air.and_then(|air| images.get(&air.tops));
    let of_the_dream = tops.zip(air_buffer.0.binding());
    if *style == ArtStyle::Dream && of_the_dream.is_none() {
        return;
    }

    let post = target.post_process_write();
    let bindings = match of_the_dream {
        Some((tops, air)) if *style == ArtStyle::Dream => ctx.render_device().create_bind_group(
            "dream_paint",
            &cache.get_bind_group_layout(&paints.dream_layout),
            &BindGroupEntries::sequential((
                post.source,
                depth,
                normals,
                view_binding,
                &material.texture_view,
                &material.sampler,
                fog_binding,
                &tops.texture_view,
                &tops.sampler,
                air,
            )),
        ),
        _ => ctx.render_device().create_bind_group(
            "city_paint",
            &cache.get_bind_group_layout(&paints.layout),
            &BindGroupEntries::sequential((
                post.source,
                depth,
                normals,
                view_binding,
                &material.texture_view,
                &material.sampler,
                fog_binding,
                sight_binding,
            )),
        ),
    };
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let span = diagnostics.time_span(ctx.command_encoder(), "city_paint");
    {
        let mut pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("city_paint"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: post.destination,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        pass.set_pipeline(pipeline);
        let offsets = [offset.offset, fog.offset, sight.index()];
        let has = if *style == ArtStyle::Dream { 2 } else { 3 };
        pass.set_bind_group(0, &bindings, &offsets[..has]);
        pass.draw(0..3, 0..1);
    }
    span.end(ctx.command_encoder());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ChatInputState>()
            .add_message::<KeyboardInput>()
            .add_plugins(ArtStylePlugin);
        let camera = app
            .world_mut()
            .spawn((PlayerCamera, ArtStyle::default(), Tonemapping::AcesFitted))
            .id();
        let window = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                CursorOptions {
                    visible: false,
                    ..default()
                },
            ))
            .id();
        (app, camera, window)
    }

    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    }

    fn expect(app: &App, camera: Entity, style: ArtStyle, tone: Tonemapping) {
        assert_eq!(app.world().get::<ArtStyle>(camera), Some(&style));
        assert_eq!(app.world().get::<Tonemapping>(camera), Some(&tone));
    }

    #[test]
    fn original_is_default_and_restores_aces_after_every_round() {
        let (mut app, camera, _) = setup();
        let other = app.world_mut().spawn(Tonemapping::None).id();
        expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);
        for _ in 0..4 {
            for (style, tone, name) in [
                (ArtStyle::Limewash, Tonemapping::Reinhard, "Målad kalk"),
                (ArtStyle::StainedGlass, Tonemapping::Reinhard, "Blyglas"),
                (ArtStyle::Original, Tonemapping::AcesFitted, "Original"),
            ] {
                press(&mut app, KeyCode::Semicolon);
                expect(&app, camera, style, tone);
                assert_eq!(style.label(), name);
                // Emulate the input plugin clearing edges while a key stays down.
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.clear();
                assert!(keys.pressed(KeyCode::Semicolon));
                app.update();
                expect(&app, camera, style, tone);
            }
        }
        assert_eq!(
            app.world().get::<Tonemapping>(other),
            Some(&Tonemapping::None)
        );
    }

    #[test]
    fn chat_overlays_and_adjacent_keys_leave_the_camera_alone() {
        let (mut app, camera, window) = setup();
        for key in [KeyCode::Quote, KeyCode::BracketLeft] {
            press(&mut app, key);
            expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);
        }
        app.world_mut().resource_mut::<ChatInputState>().open = true;
        press(&mut app, KeyCode::Semicolon);
        expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);
        app.world_mut().resource_mut::<ChatInputState>().open = false;
        app.world_mut()
            .get_mut::<CursorOptions>(window)
            .unwrap()
            .visible = true;
        press(&mut app, KeyCode::Semicolon);
        expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);
        app.world_mut()
            .get_mut::<CursorOptions>(window)
            .unwrap()
            .visible = false;
        app.world_mut().remove_resource::<ChatInputState>();
        press(&mut app, KeyCode::Semicolon);
        expect(&app, camera, ArtStyle::Limewash, Tonemapping::Reinhard);
    }

    #[test]
    fn overlay_owns_the_opening_and_closing_frame() {
        let (mut app, camera, _) = setup();
        app.add_systems(
            Update,
            |keys: Res<ButtonInput<KeyCode>>, mut cursor: Single<&mut CursorOptions>| {
                if keys.just_pressed(KeyCode::KeyM) {
                    cursor.visible = !cursor.visible;
                }
            },
        );
        for _ in 0..2 {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::KeyM);
            keys.press(KeyCode::Semicolon);
            app.update();
            expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);
        press(&mut app, KeyCode::Semicolon);
        expect(&app, camera, ArtStyle::Limewash, Tonemapping::Reinhard);
    }

    #[test]
    fn ignores_repeats_after_chat_reset_and_counts_two_taps_in_one_frame() {
        use bevy::input::{ButtonState, InputPlugin, keyboard::Key};

        let (mut app, camera, window) = setup();
        app.add_plugins(InputPlugin);
        let event = |state: ButtonState, repeat| KeyboardInput {
            key_code: KeyCode::Semicolon,
            logical_key: Key::Character("ö".into()),
            state,
            text: state.is_pressed().then(|| "ö".into()),
            repeat,
            window,
        };
        app.world_mut().resource_mut::<ChatInputState>().open = true;
        app.world_mut()
            .write_message(event(ButtonState::Pressed, false));
        app.update();
        expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);

        app.world_mut().resource_mut::<ChatInputState>().open = false;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .write_message(event(ButtonState::Pressed, true));
        app.update();
        expect(&app, camera, ArtStyle::Original, Tonemapping::AcesFitted);

        for _ in 0..2 {
            app.world_mut()
                .write_message(event(ButtonState::Released, false));
            app.world_mut()
                .write_message(event(ButtonState::Pressed, false));
        }
        app.update();
        expect(&app, camera, ArtStyle::StainedGlass, Tonemapping::Reinhard);
    }
}
