//! The dark picture that the game opens with.
//!
//! The programs that draw the city are built in the background, and the first run of a
//! new version has none from before. A surface without its own is not drawn, but its
//! depth already is, so the whole city stands there in the colour of the sky, and the
//! game stutters. This picture hides that, until everything that a camera could see is
//! built. It comes back for a moment when a load puts another city in place of this one.
//!
//! Behind it the sim does not move (`local_engine::pump_local_engine`) and the player
//! stands still (`controller`), so the clock starts when the city is seen. The rest of
//! the game goes on, for the sky and the fog need their first seconds.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use bevy::{
    camera::visibility::{NoCpuCulling, VisibilitySystems},
    core_pipeline::blit::{BlitPipeline, BlitPipelineKey},
    ecs::system::SystemParam,
    light::{AtmosphereEnvironmentMapLight, EnvironmentMapLight},
    pbr::{LightProbeComponent, PreparedMaterial, RenderMaterialInstances, RenderViewLightProbes},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        camera::ExtractedCamera,
        erased_render_asset::ErasedRenderAssets,
        mesh::{RenderMesh, allocator::allocate_and_free_meshes},
        render_asset::{ExtractedAssets, RenderAsset, RenderAssets, prepare_assets},
        render_resource::{PipelineCache, SpecializedRenderPipelines, TextureFormat},
        texture::GpuImage,
        view::{ColorGrading, ColorGradingGlobal, ExtractedView},
    },
    shader::Shader,
    text::LetterSpacing,
    transform::TransformSystems,
    ui_render::{UiPipeline, UiPipelineKey},
};

use crate::{
    controller::PlayerCamera,
    fonts::CathedralFonts,
    smart_actors::{ConnectionUiState, SmartActorHudState, SmartActorSet, saving::WorldLoaded},
    start,
};

/// Frames in a row with nothing left to wait for. The renderer asks for the programs of
/// a picture that has just been read a few frames later.
const QUIET_FRAMES: u32 = 12;
/// A program that is never built must not keep the player out.
const PATIENCE: Duration = Duration::from_secs(20);
const FADE_SECONDS: f32 = 1.0;
/// Stops of exposure that leave nothing of the brightest sky.
const BLACK: f32 = -40.0;
/// How a finished frame is laid on the window. The renderer does not read this before it
/// starts, and then the first frames have nothing to show themselves with.
const TO_THE_WINDOW: &str = "embedded://bevy_core_pipeline/blit/blit.wgsl";

const GROUND: Color = Color::srgb(0.025, 0.03, 0.045);
const TITLE: Color = Color::srgb(0.94, 0.92, 0.84);
const GOLD: Color = Color::srgb(0.72, 0.58, 0.34);

/// What the player sees of the picture. A world without this resource has none.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub enum Opening {
    /// Nothing but the picture, for so long, and for so many quiet frames.
    Dark {
        waited: Duration,
        quiet: u32,
    },
    /// The city shows through. This much of the time that it takes is left, from 1 to 0.
    Fading(f32),
    Gone,
}

impl Default for Opening {
    fn default() -> Self {
        Self::Dark {
            waited: Duration::ZERO,
            quiet: 0,
        }
    }
}

impl Opening {
    pub fn is_up(self) -> bool {
        self != Self::Gone
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark { .. })
    }

    /// How much covers the city, from 1 to 0.
    fn cover(self) -> f32 {
        match self {
            Self::Dark { .. } => 1.0,
            Self::Fading(left) => left * left * (3.0 - 2.0 * left),
            Self::Gone => 0.0,
        }
    }

    /// One frame on. `whole` says that nothing is left to wait for.
    fn after(self, whole: bool, waited: Duration, seconds: f32) -> Self {
        match self {
            Self::Dark {
                waited: before,
                quiet,
            } => {
                let waited = before + waited;
                let quiet = if whole { quiet + 1 } else { 0 };
                if quiet >= QUIET_FRAMES || waited >= PATIENCE {
                    Self::Fading(1.0)
                } else {
                    Self::Dark { waited, quiet }
                }
            }
            Self::Fading(left) if left > seconds / FADE_SECONDS => {
                Self::Fading(left - seconds / FADE_SECONDS)
            }
            Self::Fading(_) | Self::Gone => Self::Gone,
        }
    }
}

/// Run condition: the picture has not gone yet.
pub fn is_up(opening: Option<Res<Opening>>) -> bool {
    opening.is_some_and(|opening| opening.is_up())
}

/// Run condition: nothing is seen behind the picture.
pub fn is_dark(opening: Option<Res<Opening>>) -> bool {
    opening.is_some_and(|opening| opening.is_dark())
}

/// What the renderer still waits for, as it stood at the end of its last frame.
#[derive(Resource, Clone)]
struct Missing(Arc<Counts>);

struct Counts {
    /// Nobody asks once the city is seen.
    asked: AtomicBool,
    /// Surfaces in sight whose material is not ready. It asks for no program before its
    /// pictures have been read.
    surfaces: AtomicUsize,
    programs: AtomicUsize,
    /// All programs that have been asked for, ready or not.
    known: AtomicUsize,
}

impl Missing {
    fn unknown() -> Self {
        Self(Arc::new(Counts {
            asked: AtomicBool::new(true),
            surfaces: AtomicUsize::new(usize::MAX),
            programs: AtomicUsize::new(usize::MAX),
            known: AtomicUsize::new(0),
        }))
    }

    fn now(&self) -> [usize; 2] {
        [&self.0.surfaces, &self.0.programs].map(|count| count.load(Ordering::Acquire))
    }
}

fn count_what_is_missing(
    missing: Res<Missing>,
    used: Res<RenderMaterialInstances>,
    ready: Res<ErasedRenderAssets<PreparedMaterial>>,
    programs: Res<PipelineCache>,
) {
    if !missing.0.asked.load(Ordering::Acquire) {
        return;
    }
    let surfaces = used.instances.values();
    let bare = surfaces.filter(|surface| ready.get(surface.asset_id).is_none());
    missing.0.surfaces.store(bare.count(), Ordering::Release);
    let waiting = programs.waiting_pipelines().count();
    missing.0.programs.store(waiting, Ordering::Release);
    let known = programs.pipelines().count();
    missing.0.known.store(known, Ordering::Release);
}

/// Run condition, for the renderer: the city is still waited for.
fn is_waited_for(missing: Res<Missing>) -> bool {
    missing.0.asked.load(Ordering::Acquire)
}

/// Builds the two programs of the picture, the one that draws it and the one that lays the
/// frame on the window, before the city asks for its own. They would wait in one line with
/// those, which is served in no order, and the title would come when the city was nearly
/// ready. So the first frame waits for these two, and shows the title.
fn build_the_title_first(
    mut frame: Local<u32>,
    mut built: Local<bool>,
    views: Query<(&ExtractedView, &ExtractedCamera)>,
    mut programs: ResMut<PipelineCache>,
    (ui, mut for_ui): (
        Res<UiPipeline>,
        ResMut<SpecializedRenderPipelines<UiPipeline>>,
    ),
    (blit, mut for_blit): (
        Res<BlitPipeline>,
        ResMut<SpecializedRenderPipelines<BlitPipeline>>,
    ),
) {
    *frame += 1;
    if *built || views.is_empty() {
        return;
    }
    let started = Instant::now();
    let mut wanted = Vec::new();
    for (view, camera) in &views {
        let key = UiPipelineKey {
            target_format: view.target_format,
            anti_alias: true,
        };
        wanted.push(for_ui.specialize(&programs, &ui, key));
        // Which of them the window has is not known before its first frame.
        for target_format in [TextureFormat::Bgra8UnormSrgb, TextureFormat::Rgba8UnormSrgb] {
            let key = BlitPipelineKey {
                target_format,
                blend_state: None,
                samples: 1,
                source_space: camera.compositing_space,
            };
            wanted.push(for_blit.specialize(&programs, &blit, key));
        }
    }
    for &program in &wanted {
        programs.block_on_render_pipeline(program);
    }
    *built = wanted
        .iter()
        .all(|&program| programs.get_render_pipeline(program).is_some());
    if *built {
        info!(
            "[opening] the title can be drawn from frame {} on, after {} ms for its programs",
            *frame,
            started.elapsed().as_millis()
        );
    }
}

/// Tells the renderer from its first frame on that the sky lights what the camera sees.
///
/// The light itself comes most of a second later (`attach_sky_probe_once_rendering` in
/// src/controller.rs), and a program built for a view without it is no good for one that has it.
/// So everything that the camera sees was built for nothing first, and then once more. An empty
/// list of such lights gives none, as no list does, and the real one takes its place.
///
/// `CATHEDRAL_LATE_SKY=1` leaves it out, for measuring.
#[allow(clippy::type_complexity)]
fn expect_the_light_of_the_sky(
    mut commands: Commands,
    views: Query<
        Entity,
        (
            With<Camera3d>,
            Without<RenderViewLightProbes<EnvironmentMapLight>>,
        ),
    >,
    images: Res<RenderAssets<GpuImage>>,
) {
    for view in &views {
        // As the renderer makes the list of a view that has no light of its own.
        let none = EnvironmentMapLight::create_render_view_light_probes(None, &images);
        commands.entity(view).insert(none);
    }
}

/// Says how much goes to the graphics card in this frame, if it is much. The smoke and the
/// animals send their shapes anew in every frame, but those are small.
fn weigh_what_is_sent(
    pictures: Res<ExtractedAssets<GpuImage>>,
    meshes: Res<ExtractedAssets<RenderMesh>>,
) {
    let megabytes = |bytes: usize| bytes / 1_000_000;
    let of_pictures: usize = pictures
        .extracted
        .iter()
        .filter_map(|(_, picture)| GpuImage::byte_len(picture))
        .sum();
    let of_meshes: usize = meshes
        .extracted
        .iter()
        .filter_map(|(_, mesh)| RenderMesh::byte_len(mesh))
        .sum();
    if megabytes(of_pictures + of_meshes) > 4 {
        info!(
            "[opening] to the graphics card in one frame: {} pictures, {} MB, and {} meshes, {} MB",
            pictures.extracted.len(),
            megabytes(of_pictures),
            meshes.extracted.len(),
            megabytes(of_meshes)
        );
    }
}

/// Keeps what was read early until the renderer asks for it.
#[derive(Resource)]
struct ReadEarly(#[allow(dead_code)] Handle<Shader>);

fn read_early(assets: &AssetServer) -> ReadEarly {
    ReadEarly(assets.load(TO_THE_WINDOW))
}

/// The systems that bring the picture, take it away and paint it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OpeningSet;

pub struct OpeningPlugin;

impl Plugin for OpeningPlugin {
    fn build(&self, app: &mut App) {
        let missing = Missing::unknown();
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(missing.clone()).add_systems(
                Render,
                (
                    build_the_title_first
                        .after(RenderSystems::ExtractCommands)
                        .before(RenderSystems::PrepareAssets),
                    count_what_is_missing.in_set(RenderSystems::Cleanup),
                    (|| start::done("handed over"))
                        .before(RenderSystems::ExtractCommands)
                        .run_if(is_waited_for),
                    weigh_what_is_sent
                        .after(RenderSystems::ExtractCommands)
                        .before(RenderSystems::PrepareAssets)
                        .run_if(is_waited_for),
                    // These two go to the card beside each other, so each is told by itself.
                    (|| start::done("pictures up"))
                        .in_set(RenderSystems::PrepareAssets)
                        .after(prepare_assets::<GpuImage>)
                        .run_if(is_waited_for),
                    (|| start::done("meshes up"))
                        .in_set(RenderSystems::PrepareAssets)
                        .after(allocate_and_free_meshes)
                        .run_if(is_waited_for),
                    (|| start::done("pictures sent"))
                        .after(RenderSystems::PrepareAssets)
                        .before(RenderSystems::PrepareMeshes)
                        .run_if(is_waited_for),
                    (|| start::done("meshes sent"))
                        .after(RenderSystems::PrepareMeshes)
                        .before(RenderSystems::Prepare)
                        .run_if(is_waited_for),
                ),
            );
            if std::env::var_os("CATHEDRAL_LATE_SKY").is_some() {
                info!("[opening] the programs are not told of the light of the sky");
            } else {
                render.add_systems(
                    Render,
                    expect_the_light_of_the_sky
                        .after(RenderSystems::ExtractCommands)
                        .before(RenderSystems::PrepareAssets),
                );
            }
            let early = read_early(app.world().resource::<AssetServer>());
            app.insert_resource(early);
        }
        app.insert_resource(missing)
            .init_resource::<Opening>()
            .add_message::<WorldLoaded>()
            .add_systems(Startup, hang_the_picture)
            .add_systems(PostStartup, look_everywhere_in_the_dark)
            .add_systems(
                PostUpdate,
                (
                    (|mut opening: ResMut<Opening>| *opening = Opening::default())
                        .run_if(on_message::<WorldLoaded>),
                    wait_and_fade.run_if(is_up),
                    // Also when somebody else takes the picture away, as a night's sleep does.
                    paint.run_if(resource_exists_and_changed::<Opening>),
                )
                    .chain()
                    .in_set(OpeningSet)
                    // The frame that brings another city must not show it.
                    .after(SmartActorSet::DrainBridge),
            )
            // Where the first frame, which is as long as a hundred, spends its time.
            .add_systems(
                PostUpdate,
                (
                    (|| start::done("transforms")).after(TransformSystems::Propagate),
                    (|| start::done("bounds")).after(VisibilitySystems::CalculateBounds),
                    (|| start::done("visibility")).after(VisibilitySystems::CheckVisibility),
                )
                    .run_if(is_dark),
            );
    }
}

/// The colour of a part of the picture when nothing shows through it.
#[derive(Component)]
struct Ink(Color);

fn hang_the_picture(mut commands: Commands, fonts: Res<CathedralFonts>) {
    commands
        .spawn((
            Name::new("Opening picture"),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: vh(2.6),
                ..default()
            },
            // Above the map, which is above everything else, and in nobody's way.
            GlobalZIndex(100),
            Pickable::IGNORE,
            BackgroundColor(GROUND),
            Ink(GROUND),
        ))
        .with_children(|picture| {
            picture.spawn((
                Text::new("THE CATHEDRAL OF IMPOSSIBLE LIGHT"),
                TextFont {
                    font: fonts.display(),
                    font_size: FontSize::Vw(3.0),
                    ..default()
                },
                LetterSpacing::Px(3.0),
                TextColor(TITLE),
                Ink(TITLE),
            ));
            picture.spawn((
                Node {
                    width: vw(14),
                    height: px(1),
                    ..default()
                },
                BackgroundColor(GOLD),
                Ink(GOLD),
            ));
            picture.spawn((
                Text::new("The city wakes"),
                TextFont {
                    font: fonts.body(),
                    font_size: FontSize::Vw(1.4),
                    ..default()
                },
                TextColor(GOLD),
                Ink(GOLD),
            ));
        });
}

/// Behind the picture the camera takes in the whole city, or else the first turn of the
/// head would meet surfaces that nobody has asked to have built. The picture itself waits
/// for a program too. Until it has one the camera shows black, before its exposure can
/// darken anything as well as after.
fn look_everywhere_in_the_dark(
    mut commands: Commands,
    mut cameras: Query<(Entity, &mut Camera), With<PlayerCamera>>,
) {
    for (entity, mut camera) in &mut cameras {
        start::done("all built");
        camera.clear_color = ClearColorConfig::Custom(Color::BLACK);
        commands.entity(entity).insert((
            NoCpuCulling,
            ColorGrading {
                global: ColorGradingGlobal {
                    exposure: BLACK,
                    ..default()
                },
                ..default()
            },
        ));
    }
}

/// Everything that the city can still wait for.
#[derive(SystemParam)]
struct City<'w, 's> {
    missing: Res<'w, Missing>,
    cast: Option<Res<'w, SmartActorHudState>>,
    /// The light of the sky comes to the camera a little after the start, and the city is
    /// not shown without it.
    lit: Query<'w, 's, (), (With<PlayerCamera>, With<AtmosphereEnvironmentMapLight>)>,
}

impl City<'_, '_> {
    /// A cast that cannot come is not waited for.
    fn is_whole(&self) -> bool {
        let cast = self.cast.as_ref().map(|cast| cast.connection);
        self.missing.now() == [0, 0]
            && !self.lit.is_empty()
            && cast != Some(ConnectionUiState::Starting)
    }
}

fn wait_and_fade(
    mut commands: Commands,
    mut opening: ResMut<Opening>,
    clock: Res<Time<Real>>,
    time: Res<Time>,
    city: City,
    mut cameras: Query<(Entity, &mut Camera), With<PlayerCamera>>,
) {
    let whole = city.is_whole();
    if opening.is_dark() && city.missing.now()[0] == 0 {
        start::done("pictures");
    }
    let now = opening.after(whole, clock.delta(), time.delta_secs());
    if let Opening::Dark { waited, .. } = *opening
        && !now.is_dark()
    {
        let seconds = (waited + clock.delta()).as_secs_f32();
        if whole {
            info!("[opening] the city was ready after {seconds:.1} s");
        } else {
            let [surfaces, programs] = city.missing.now();
            warn!(
                "[opening] the city is shown after {seconds:.1} s, although {surfaces} surfaces \
                 and {programs} programs are not ready"
            );
        }
        start::done("programs");
        if let Some(steps) = start::told() {
            let known = city.missing.0.known.load(Ordering::Acquire);
            info!("[start] ms from the first line of the game: {steps}. {known} programs");
        }
        for (entity, mut camera) in &mut cameras {
            camera.clear_color = ClearColorConfig::Default;
            commands
                .entity(entity)
                .remove::<NoCpuCulling>()
                .insert(ColorGrading::default());
        }
    }
    let asked = &city.missing.0.asked;
    asked.store(now.is_dark(), Ordering::Release);
    *opening = now;
}

fn paint(
    opening: Res<Opening>,
    mut parts: Query<(&Ink, &mut BackgroundColor, Option<&mut TextColor>)>,
) {
    for (ink, mut ground, text) in &mut parts {
        let colour = ink.0.with_alpha(opening.cover());
        match text {
            Some(mut text) => text.0 = colour,
            None => ground.0 = colour,
        }
    }
}

#[cfg(test)]
mod tests;
