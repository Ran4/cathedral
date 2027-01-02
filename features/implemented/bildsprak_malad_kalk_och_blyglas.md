Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41 (det sista). Kvar: fyra av nio punkter på checklistan sist i filen: bilderna och farten, i 59:s natt.

# Ö växlar mellan Original, Målad kalk och Blyglas

**Starta i Original. Tryck Ö för Målad kalk, Ö igen för Blyglas och Ö en tredje gång för Original.** Bytet sker på plats under spel. För Blyglas gäller paletten **Balanserat** på stadens ytor och **Målad himmel** på himlavalvet, precis som prov 2 med reglaget på 100 %.

Det finns tre bildlägen, två bildbehandlingspass att välja mellan och en enda himmel för Blyglas. Spelaren behöver aldrig välja palett, himmel eller styrka separat. Klar linje, de övriga himlarna, jämförelsereglagen och studiens inspelningskod stannar i bildprovet.

## Så ska det kännas i rörelse

Gå fram till ståndet med de röda dukarna. I Original ser du spelets vanliga ljus, texturer och skuggor. Tryck Ö. Den kalkade fasaden får ojämna penseldrag som sitter kvar på putsen när du går förbi. Tryck igen. I Blyglas får fasaden färgade glasbitar och mörka fogar. Den ljusa stenen är varm i solen, träet går att skilja från skuggorna och marknadsduken behåller sitt röda pigment. Lyft blicken. Fogarna tar slut vid taket. Sol, moln och måne syns i en mjuk, målad himmel.

Valet bygger på film i den riktiga spelvärlden. Den första blå glasvarianten drog sten, skugga och avlägsna hus mot samma kulör. Den balanserade paletten skiljer materialen åt. Glasrutorna över himlen drog fortfarande blicken från husen. Även varianten med fri horisont kunde dra en fog tvärs över månen när kameran tittade upp. Den valda himlen använder tunna, utdragna stråk, en varm övergång vid horisonten och spelets befintliga ljus.

### Facit i prioriteringsordning

| Vad som ska bedömas | Lokal referens | Så läser du den |
| --- | --- | --- |
| Slutligt Blyglas, inklusive himlen | `/home/ran/tmp/ombreval-bevy-stilar-20261219/himmelsprov/index.html` | Välj **2 Målad himmel**, 100 %. **D** jämför med fullt blyglas. Den önskade bilden finns till vänster i den jämförelsen. |
| Samma film utan spelaren | `/home/ran/tmp/ombreval-bevy-stilar-20261219/himmelsprov/film/himlar.mp4` | Övre raden, mitten. Sex samtidiga vyer, 1280 × 720 per vy, 30 bilder/s i 28 sekunder. |
| Målad kalk och ursprunglig spelbild | `/home/ran/src/rust/cathedralbevy-bildsprak/docs/bildsprak/spel.html` | Välj **1** för kalk och **0** för Original. Glaset i den äldre filmen har en tidigare palett. |
| Närstudier av glasets färg på hus och människor | `/home/ran/tmp/ombreval-bevy-stilar-20261219/glasprov/index.html` | Välj **2 Balanserat** och granska motiv under taklinjen. Himmelns facit finns i filmen ovan. |

Den äldre spelprototypen finns på `design/bildsprak`, commit `b60a9ea`. Den börjar i kalk, har Klar linje och har den äldre glasfärgen. Bevara den som referens. Använd A–D nedan vid implementationen och låt prototypens commits ligga kvar på sin egen gren.

Referenserna är lokala hjälpmedel. Koden, generatorn, de sex kameravinklarna och de visuella kriterierna här räcker för att genomföra arbetet även om de lokala filmerna senare flyttas.

## Spelbeteende

| Tryck i varje varv | Namn i HUD | Kamerans tonmappning | Vad körs efter tonmappningen? |
| --- | --- | --- | --- |
| 0 | Original | `Tonemapping::AcesFitted` | Spelets ordinarie kedja. Returnera före `post_process_write()`. |
| 1 | Målad kalk | `Tonemapping::Reinhard` | `limewash`, med kalkprovets egen himmel. |
| 2 | Blyglas | `Tonemapping::Reinhard` | `stained_glass`, med målad himmel när djupet är noll. |

- Den fysiska tangenten direkt till höger om L är Ö på sv-SE och `KeyCode::Semicolon` i Bevy. Ä fortsätter att styra flygläget. Å behåller spelets befintliga funktion. Behåll även tangentkartan överst i kontrollermodulen korrekt.
- Ett nytt tryck ger ett steg. Att hålla nere tangenten ger ett steg totalt. Släpp och tryck igen för nästa. Funktionen ska fungera till fots, i luften och både inne och ute.
- Chatten får ta emot både **ö** och **Ö**. Med inställningar, helskärmskarta, inventarium eller journal öppna tillhör tangenten gränssnittet. Ett ignorerat tryck utförs aldrig retroaktivt.
- Visa aktiv stil vid Ö på den befintliga raden med styrtips. Använd samma namn i loggen. Växla bara spelarens 3D-kamera. Sikteskors, text, karta, fönster och andra kameror ska förbli läsbara.
- Varje programstart börjar i Original. Valet sitter på spelkameran och hör till den pågående spelsessionen. Inga nya savefält, nätverksanrop, menyval eller ändringar av simuleringen behövs. Ett stilbyte ska bevara kamerapos, rörelse, dygnstid, pågående repliker och väder.

## Tekniskt upplägg

### En uppsättning modeller

Skapa en modell och en uppsättning vanliga PBR-material per objekt. Låt grundfärg, former, normaler och materialgränser bära läsbarheten. Ett marknadsstånd behöver en tydlig trästomme, duk och varor. Samma underlag används i alla tre lägen. Ange modellernas skala i meter, eftersom rutstorlek, konturer och dämpning nära ansikten använder världsmått.

De två extra uttrycken byggs som bildbehandling på den redan renderade världen. Djup, normal och den inverterade kameramatrisen ger positionen för varje pixel. På en vägg följer mönstret det dominerande planet. Det sitter därför på huset när spelaren rör sig. Ett föremål som självt rör sig kan däremot gå genom mönstret. Bedöm händer, ansikten och tyg i rörelse innan någon överväger dyrare objektbundna koordinater.

### Ett pass per stiliserad vy

Spelarens kamera i Bevy 0.19 har redan `Bloom::NATURAL`, `Msaa::Off`, `Smaa`, `ScreenSpaceAmbientOcclusion`, exponering 12,8 och en perspektivprojektion. Behåll dem. SSAO ger tillgång till djup och normaler och HDR-målet är `Rgba16Float`. Kör efter `tonemapping` i `Core3dSystems::PostProcess` och före `smaa`. Bevy ritar gränssnittet senare.

Båda färgprogrammen förbereds vid uppstart. Original gör ingen extra helskärmsritning. Pluginen har fortfarande en uppstartskostnad och håller en textur i minnet. Varje aktivt färgläge ritar en helskärmstriangel. Kontrollera målformat, pipeline, djup, normaler, vybuffert och textur **före** `post_process_write()`. Anropet byter aktiv källa och destination. Vid ett saknat underlag ska scenen gå vidare med aktuell tonmappning utan ett tomt färgmål.

| Bindning i grupp 0 | Rust | Betydelse i WGSL |
| --- | --- | --- |
| 0 | `post.source` | Färgbild efter tonmappning, fortfarande i linjär representation |
| 1 | `prepass.depth_view()` | Omvänt djup, med 0 för fri himmel |
| 2 | `prepass.normal_view()` | Packad världsnormal, avkodas med `2n − 1` |
| 3 | `ViewUniforms` och `ViewUniformOffset` | Spelkamerans matris, position och projektion |
| 4 | `GpuImage.texture_view` | Linjär, sömlös RGBA-textur med mipnivåer |
| 5 | `GpuImage.sampler` | Repetition, linjär filtrering och anisotropi 4 |

### Vad som gör provet igenkännbart

1. **Gemensam grund.** Arbeta med kvadratroten av linjär färg, filtrera försiktigt över fyra grannpixlar inom samma yta och kvadrera på vägen ut. Lägg konturen på förgrundssidan av ett djupsprång. Återanvänd samma geometriska mask när byggnaderna blir mindre i fjärran.
2. **Kalk.** Låt stråk och korn följa ytan. Tunn kontur, varma högdagrar, svalare skuggor och en ljus himmel följer den första spelstudien.
3. **Balanserat glas.** Mättnad 1,62. Skifta neutralt material mellan dovt violettgrå skugga och varmt gräddvit sten. Låt mättade färger behålla sitt pigment. Växla gradvis till större rutor mellan 12 och 29 meter för att begränsa flimmer. Dämpa fogar på nära, små former med åtta prov i en ring med cirka 17 cm radie. Det är en geometrisk uppskattning som även skyddar fingrar och smala föremål.
4. **Målad himmel.** Använd kamerans strålriktning så att stråken följer himlavalvet när spelaren tittar runt. Hämta marmoreringen i den blå datakanalen på två skalor. Låt ljus och höjd styra horisontens värme. Returnera himmelsfärgen innan glasets fogar, färgceller och fasningar blandas in. Natten får behålla sin mörka himmel. Färgen på en blå vägg får aldrig i sig klassificera den som himmel.
5. **Normal upplösning.** Filmen byggdes av sex samtidiga vyer. Inspelningsshadern i `/home/ran/tmp/ombreval-bevy-stilar-20261219/himmelsprov/underlag/sex-himlar.wgsl` använde ett steg på tre pixlar mellan grannar och ett särskilt bildrutnät. Spelversionen nedan läser grannar en pixel bort och använder hela vyn. Prov 2 i spelaren är gren 1 i den nollbaserade inspelningskoden.

## Arbetsordning

| Milstolpe | Leverans | Klar när |
| --- | --- | --- |
| M0 · Lås referensen | Bekräfta utgångsläget, skapa texturen och kontrollera dess data. Ta en vanlig spelbild i Original före ändringen. | Bild, kameravinkel och texturens kontrollsumma är dokumenterade. |
| M1 · Koppla spelkameran | Inför modulen, shadern, HUD-raden och tangentkopplingen som en byggbar helhet. | Enhetstesterna passerar. Original är startläge. Ö går ett steg per tryck och återställer ACES. |
| M2 · Kontrollera uttrycket | Jämför båda färglägena i de sex tagningarna nedan och nära en människa. | Kalken håller sig på väggen, glaset har rätt palett och månen saknar blyfog. |
| M3 · Kontrollera i spel | Testa chatt, alla överlägg, omstart, upplösningsbyte, övergångar och renderingskostnad. | Kontrollistan sist i dokumentet är uppfylld. Redovisa eventuella kvarstående begränsningar. |

## Fullständig kod för implementationen

De fyra blocken A–D är maskinläsbara. Det första är en sammanhängande patch för befintliga filer. De andra innehåller hela nya filer. Kontrollkommandot efter D bygger en patch i minnet. Den binära texturen återskapas av D. Ingen ändring av Cargo-beroenden behövs för den angivna basen.

### A. Befintliga filer

Patchen lägger till pluginen, kamerakomponenten och stiltipset. Kamerans befintliga rad med `Tonemapping::AcesFitted` ska stå kvar. Git LFS-reglerna gäller den nya texturen och de tre befintliga EB Garamond-filerna. Basversionen har redan lagrat de senare som LFS-pekare. Vid en ny utcheckning måste de riktiga teckensnitten vara tillgängliga för att hjälpraden med Ö ska gå att läsa. Inga teckensnittsdata ändras.

```diff
diff --git a/.gitattributes b/.gitattributes
--- a/.gitattributes
+++ b/.gitattributes
@@ -5,3 +5,5 @@
 *.wav filter=lfs diff=lfs merge=lfs -text
 *.mp4 filter=lfs diff=lfs merge=lfs -text
 *.webp filter=lfs diff=lfs merge=lfs -text
+assets/textures/ombreval_vitraux.ktx2 filter=lfs diff=lfs merge=lfs -text
+assets/fonts/EBGaramond* filter=lfs diff=lfs merge=lfs -text
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -170,6 +170,9 @@
 - `F` - fart (a real sound percept: everyone within 20 m hears it, and anyone
   whose view cone contains you knows it was you - see `features/sounds.md`)
 - `'` - toggle gravity-free flight (physical key position; `ä` on sv-SE)
+- `Ö` on sv-SE (physical `;` on US) - cycle Original → Målad kalk → Blyglas
+  → Original. Every launch starts in Original. Blyglas uses a painted sky.
+  Chat and overlays keep this key while they own input.
 - `Space` / `Ctrl` - rise / descend while flying
 - `Esc` - release the mouse
 - Left click - recapture the mouse
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
+mod art_style;
 mod city;
 mod config;
 mod controller;
@@ -188,6 +189,7 @@
     app.add_plugins((
         CathedralFontsPlugin,
         ControllerPlugin,
+        art_style::ArtStylePlugin,
         CathedralPlugin,
         SoundscapePlugin,
         CityPlugin,
diff --git a/src/controller.rs b/src/controller.rs
--- a/src/controller.rs
+++ b/src/controller.rs
@@ -12,7 +12,7 @@
 //!    └─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┘
 //!      │ Q │   │ E │   │ T │   │   │ I │ O │ P │     W=fwd  R=retract  Y=accept  U=look in
 //!      └─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┘
-//!        │   │   │   │   │ G │   │ J │ K │ L │       A/S/D=move  F=fart  H=ask leave  '=fly (ä on sv-SE)
+//!        │   │   │   │   │ G │   │ J │ K │ L │       A/S/D=move  F=fart  H=ask leave  ;=style (ö on sv-SE)  '=fly (ä on sv-SE)
 //!        └─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴───┴───┘
 //!          │   │   │ C │   │ B │   │ M │             Z=STT  X=TTS  V=mic  N=decline
 //!          └───┴───┴───┴───┴───┴───┴───┘
@@ -34,6 +34,7 @@
     window::{CursorGrabMode, CursorOptions, PrimaryWindow},
 };

+use crate::art_style::ArtStyle;
 use crate::map::MapState;
 use crate::smart_actors::model::ActorId;
 use crate::smart_actors::{ConfigMenuState, InventoryUiState};
@@ -559,6 +560,7 @@
             player.spawn((
                 Name::new("Player camera"),
                 PlayerCamera,
+                ArtStyle::default(),
                 SpatialListener::new(0.18),
                 Camera3d::default(),
                 Projection::Perspective(PerspectiveProjection {
diff --git a/src/ui.rs b/src/ui.rs
--- a/src/ui.rs
+++ b/src/ui.rs
@@ -1,6 +1,6 @@
 use bevy::prelude::*;

-use crate::{controller::PlayerController, fonts::CathedralFonts};
+use crate::{art_style::ArtStyle, controller::PlayerController, fonts::CathedralFonts};

 const PANEL_BACKGROUND: Color = Color::srgba(0.025, 0.03, 0.045, 0.78);
 const TEXT_PRIMARY: Color = Color::srgb(0.94, 0.92, 0.84);
@@ -14,7 +14,11 @@
 impl Plugin for HudPlugin {
     fn build(&self, app: &mut App) {
         app.add_systems(Startup, spawn_hud)
-            .add_systems(Update, update_flight_status);
+            .add_systems(Update, update_flight_status)
+            .add_systems(
+                PostUpdate,
+                update_style_hint.after(crate::art_style::cycle_style),
+            );
     }
 }

@@ -22,6 +26,23 @@
 #[derive(Component)]
 pub struct FlightStatusText;

+#[derive(Component)]
+struct StyleHint;
+
+fn controls_line(style: ArtStyle) -> String {
+    format!(
+        "WASD  move   ·   SHIFT  run   ·   SPACE  jump   ·   Ö  {}",
+        style.label()
+    )
+}
+
+fn update_style_hint(
+    style: Single<&ArtStyle, Changed<ArtStyle>>,
+    mut hint: Single<&mut Text, With<StyleHint>>,
+) {
+    hint.0 = controls_line(**style);
+}
+
 fn spawn_hud(mut commands: Commands, fonts: Res<CathedralFonts>) {
     spawn_crosshair(&mut commands);
     spawn_controls(&mut commands, &fonts);
@@ -104,7 +125,8 @@
             ));

             panel.spawn((
-                Text::new("WASD  move   ·   SHIFT  run   ·   SPACE  jump"),
+                StyleHint,
+                Text::new(controls_line(ArtStyle::default())),
                 TextFont {
                     font: fonts.body(),
                     font_size: FontSize::Px(12.5),
```

### B. Hela spelmodulen och två enhetstester

Ny fil `/home/ran/src/rust/cathedralbevy/src/art_style.rs`.

`cycle_style` körs i `PostUpdate`, efter att chatten och överläggen behandlat inmatningen. HUD-systemet i A läser ändringen efteråt. Original finns i samma enum som övriga stilar, men har ingen egen ritpipeline. Testerna använder Bevy utan fönster, renderare eller nätverk.

```rust
//! Optional paint for the player's view, after tone mapping and before SMAA and UI.
//! Original leaves the city's normal ACES render path intact.

use bevy::{
    anti_alias::smaa::smaa,
    asset::RenderAssetUsages,
    core_pipeline::{
        Core3dSystems, FullscreenShader,
        prepass::ViewPrepassTextures,
        schedule::Core3d,
        tonemapping::{Tonemapping, tonemapping},
    },
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        diagnostic::RecordDiagnostics,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, ViewQuery},
        texture::GpuImage,
        view::{ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
    window::{CursorOptions, PrimaryWindow},
};

use crate::{controller::PlayerCamera, smart_actors::ChatInputState};

pub struct ArtStylePlugin;

// Bloom enables the default HDR main colour attachment on the player camera.
const PAINT_FORMAT: TextureFormat = TextureFormat::Rgba16Float;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, ExtractComponent)]
pub enum ArtStyle {
    #[default]
    Original,
    Limewash,
    StainedGlass,
}

impl ArtStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Limewash => "Målad kalk",
            Self::StainedGlass => "Blyglas",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Original => Self::Limewash,
            Self::Limewash => Self::StainedGlass,
            Self::StainedGlass => Self::Original,
        }
    }

    fn tonemapping(self) -> Tonemapping {
        match self {
            Self::Original => Tonemapping::AcesFitted,
            Self::Limewash | Self::StainedGlass => Tonemapping::Reinhard,
        }
    }
}

impl Plugin for ArtStylePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ExtractComponentPlugin::<ArtStyle>::default())
            .add_systems(PostUpdate, cycle_style);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .add_systems(RenderStartup, init_pipelines)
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

// Ö on a Swedish keyboard. Chat consumes input in PreUpdate. The menu, map,
// journal and inventory show the cursor while they own input. Visibility
// follows the UI even if the OS refuses to re-grab the mouse on close.
pub(crate) fn cycle_style(
    keys: Res<ButtonInput<KeyCode>>,
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    chat: Option<Res<ChatInputState>>,
    camera: Single<(&mut ArtStyle, &mut Tonemapping), With<PlayerCamera>>,
) {
    if !keys.just_pressed(KeyCode::Semicolon)
        || cursor.visible
        || chat.is_some_and(|chat| chat.open)
    {
        return;
    }
    let (mut style, mut tone) = camera.into_inner();
    let next = style.next();
    *style = next;
    tone.set_if_neq(next.tonemapping());
    info!("Art style: {}", next.label());
}

#[derive(Resource)]
struct PaintPipelines {
    layout: BindGroupLayoutDescriptor,
    material: Handle<Image>,
    limewash: CachedRenderPipelineId,
    stained_glass: CachedRenderPipelineId,
}

fn init_pipelines(
    mut commands: Commands,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "city_paint_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_depth_2d(),
                texture_2d(TextureSampleType::Float { filterable: false }),
                uniform_buffer::<ViewUniform>(true),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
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
    let queue = |entry: &'static str| {
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(entry.into()),
            layout: vec![layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: shader.clone(),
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
        limewash: queue("limewash"),
        stained_glass: queue("stained_glass"),
        layout,
        material,
    });
}

fn paint_city(
    view: ViewQuery<(
        &ViewTarget,
        &ViewPrepassTextures,
        &ViewUniformOffset,
        &ArtStyle,
    )>,
    uniforms: Res<ViewUniforms>,
    paints: Res<PaintPipelines>,
    images: Res<RenderAssets<GpuImage>>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (target, prepass, offset, style) = view.into_inner();
    let id = match style {
        ArtStyle::Original => return,
        ArtStyle::Limewash => paints.limewash,
        ArtStyle::StainedGlass => paints.stained_glass,
    };

    // Bloom gives the player an HDR target. SSAO already provides single-sample
    // depth and world normals. Never flip the target until all inputs exist.
    if target.main_texture_format() != PAINT_FORMAT {
        return;
    }
    let (Some(pipeline), Some(depth), Some(normals), Some(view_binding), Some(material)) = (
        cache.get_render_pipeline(id),
        prepass.depth_view(),
        prepass.normal_view(),
        uniforms.uniforms.binding(),
        images.get(&paints.material),
    ) else {
        return;
    };

    let post = target.post_process_write();
    let bindings = ctx.render_device().create_bind_group(
        "city_paint",
        &cache.get_bind_group_layout(&paints.layout),
        &BindGroupEntries::sequential((
            post.source,
            depth,
            normals,
            view_binding,
            &material.texture_view,
            &material.sampler,
        )),
    );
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
        pass.set_bind_group(0, &bindings, &[offset.offset]);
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
            .add_systems(PostUpdate, cycle_style);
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
        for _ in 0..3 {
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
}
```

### C. Hela shadern

Ny fil `/home/ran/src/rust/cathedralbevy/assets/shaders/art_style.wgsl`.

De enda ingångarna är `limewash` och `stained_glass`. Texturprov med implicita derivator tas före den pixelberoende förgreningen för himlen. Grenen för glas på mark och hus nås bara för pixlar med geometri.

```wgsl
// The colour attachment is still linear after Bevy's tone mapping. Work in a
// perceptual space for the paint mixtures, then return to linear before SMAA.
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::view::{View, uv_to_ndc, position_ndc_to_world}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var depths: texture_depth_2d;
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> view: View;
@group(0) @binding(4) var sheet: texture_2d<f32>;
@group(0) @binding(5) var repeat_sampler: sampler;

fn value(c: vec3f) -> f32 {
    return dot(c, vec3f(0.269, 0.588, 0.143));
}

fn paint(c: vec3f, alpha: f32) -> vec4f {
    let clamped = saturate(c);
    return vec4f(clamped * clamped, alpha);
}

struct Surface {
    colour: vec3f,
    alpha: f32,
    normal: vec3f,
    metres: f32,
    sky: bool,
    tile: vec2f,
    contour: f32,
}

// Project onto the dominant plane of a wall, roof or paving stone in metres.
// Offset parallel surfaces so that different buildings cut different panes.
// Use a stereographic projection for the sky, fixed to the viewing direction.
fn coordinates(p: vec3f, n: vec3f, sky: bool) -> vec2f {
    if sky {
        let ray = normalize(p - view.world_position);
        return 2.35 * ray.xz / max(0.5, 1.0 + ray.y);
    }
    let a = abs(n);
    let offset = vec2f(0.219, 0.573);
    if a.y >= max(a.x, a.z) {
        return p.xz + p.y * offset;
    }
    if a.x > a.z {
        return p.zy + p.x * offset;
    }
    return p.xy + p.z * offset;
}

const CROSS = array<vec2i, 4>(vec2i(-1, 0), vec2i(1, 0), vec2i(0, -1), vec2i(0, 1));

fn surface(frag: FullscreenVertexOutput) -> Surface {
    let px = vec2i(frag.position.xy);
    let last = vec2i(textureDimensions(scene)) - 1;
    let centre = textureLoad(scene, px, 0);
    let c = sqrt(saturate(centre.rgb));
    let depth = textureLoad(depths, px, 0);
    let n = textureLoad(normals, px, 0).xyz * 2.0 - 1.0;
    let sky = depth == 0.0;
    let ndc = vec3f(uv_to_ndc(frag.uv), max(depth, 1e-6));
    let world = position_ndc_to_world(ndc, view.world_from_clip);
    let metres = distance(world, view.world_position);

    // Ink the foreground side of a depth break. Reverse-Z is affine on a
    // plane, so the second difference ignores a receding floor at the horizon.
    var neighbours = vec4f(0.0);
    var crease = 0.0;
    var contrast = 0.0;
    var total = c * 1.5;
    var weights = 1.5;
    for (var i = 0; i < 4; i++) {
        let q = clamp(px + CROSS[i], vec2i(0), last);
        let z = textureLoad(depths, q, 0);
        let other_n = textureLoad(normals, q, 0).xyz * 2.0 - 1.0;
        let other = sqrt(saturate(textureLoad(scene, q, 0).rgb));
        let difference = length(c - other);
        let facing = saturate(dot(n, other_n));
        neighbours[i] = z;
        crease = max(crease, 1.0 - facing);
        contrast = max(contrast, difference);
        // Keep pigment within a surface even at fine silhouettes.
        let w = facing * (1.0 - smoothstep(0.08, 0.33, difference));
        total += other * w;
        weights += w;
    }
    let ridge = 2.0 * depth - neighbours.xz - neighbours.yw;
    let silhouette = smoothstep(0.005, 0.042, max(ridge.x, ridge.y) / max(depth, 1e-7));
    let fold = smoothstep(0.19, 0.83, crease);
    let detail = smoothstep(0.17, 0.51, contrast);
    let near = 1.0 - smoothstep(6.0, 48.0, metres);
    let line = max(silhouette, max(0.58 * fold, 0.44 * detail) * (0.61 + 0.39 * near));
    let ink = line * mix(0.64, 1.0, near) * (1.0 - 0.60 * smoothstep(60.0, 240.0, metres));
    return Surface(total / weights, centre.a, n, metres, sky, coordinates(world, n, sky),
                   select(ink, 0.0, sky));
}

// The colour film is more sensitive in shadow, especially in the narrow
// alleys. Preserve black and let the sky and emissive surfaces keep their range.
fn pigment(s: Surface, saturation: f32) -> vec3f {
    let c = s.colour;
    let y = value(c);
    // Keep reds legible in the ochre light of the market. Separate the red
    // component from the yellow shared by the roof tiles and sunlit walls.
    let upright = 1.0 - smoothstep(0.30, 0.83, abs(s.normal.y));
    let madder = smoothstep(0.023, 0.108, c.r - c.g - 0.55 * (c.g - c.b))
                 * smoothstep(0.044, 0.132, c.r - c.g);
    let dye = vec3f(0.043, -0.208, -0.146) * madder * mix(0.18, 1.0, upright);
    return (y + (c - y) * saturation) / (0.441 + 0.559 * y) + dye;
}

fn daylight(c: vec3f) -> f32 {
    return smoothstep(0.023, 0.195, value(c));
}

fn sky_light(c: vec3f) -> f32 {
    return smoothstep(0.36, 0.65, value(c));
}

@fragment
fn limewash(frag: FullscreenVertexOutput) -> @location(0) vec4f {
    let s = surface(frag);
    let c = s.colour;
    let light = daylight(c);
    let wash = textureSample(sheet, repeat_sampler, s.tile * 0.103).b - 0.5;
    let strokes = vec2f(s.tile.x + s.tile.y * 0.14, s.tile.y - s.tile.x * 0.065);
    let brush = textureSample(sheet, repeat_sampler, strokes * vec2f(0.039, 0.32) + wash * 0.014).b - 0.5;
    let dry = textureSample(sheet, repeat_sampler, strokes * vec2f(0.30, 1.76)).b - 0.5;

    let lime = pigment(s, 1.075);
    let sun = smoothstep(0.30, 0.80, value(lime));
    let earth = mix(vec3f(1.008, 0.885, 1.045), vec3f(1.047, 0.963, 0.887), sun);
    let chalk = mix(vec3f(0.046, 0.022, 0.051), vec3f(0.051, 0.033, 0.026), sun);
    var col = lime * earth + chalk * light + vec3f(0.017, 0.009, 0.016);
    col += light * (vec3f(0.115, 0.098, 0.079) * (wash + brush) + 0.102 * dry);
    col = mix(col, vec3f(0.23, 0.142, 0.156) * light, 0.21 * s.contour);
    if s.sky {
        col = c * vec3f(0.96, 0.98, 1.0) + sky_light(c) * (vec3f(0.070, 0.057, 0.055) + 0.053 * wash);
    }
    return paint(col, s.alpha);
}

// A close-up of a face, a hand or a narrow prop already has a silhouette
// small enough to form a single piece of glass. Test the surrounding surface
// in a 17 cm radius to avoid cutting extra lead lines across these pieces.
const RING = array<vec2f, 8>(
    vec2f(1, 0), vec2f(0.707, 0.707), vec2f(0, 1), vec2f(-0.707, 0.707),
    vec2f(-1, 0), vec2f(-0.707, -0.707), vec2f(0, -1), vec2f(0.707, -0.707)
);

fn pane_coverage(px: vec2i, s: Surface) -> f32 {
    if s.sky || s.metres >= 10.0 {
        return 1.0;
    }
    let size = textureDimensions(scene);
    let depth = textureLoad(depths, px, 0);
    let forward = view.clip_from_view[3].z / depth;
    let radius = 0.17 * 0.5 * f32(size.y) * view.clip_from_view[1].y / forward;
    var same = 0.0;
    for (var i = 0; i < 8; i++) {
        let q = clamp(px + vec2i(round(RING[i] * radius)), vec2i(0), vec2i(size) - 1);
        let z = textureLoad(depths, q, 0);
        let n = 2.0 * textureLoad(normals, q, 0).xyz - 1.0;
        let gap = forward * abs(z - depth) / depth;
        same += smoothstep(0.59, 0.965, dot(n, s.normal)) * (1.0 - smoothstep(0.19, 0.56, gap));
    }
    return mix(smoothstep(1.75, 5.85, same), 1.0, smoothstep(5.5, 10.0, s.metres));
}

@fragment
fn stained_glass(frag: FullscreenVertexOutput) -> @location(0) vec4f {
    let s = surface(frag);
    let c = s.colour;
    let light = daylight(c);
    let st = select(s.tile * vec2f(0.183, 0.208), s.tile, s.sky);
    // Blend to a second, coarser sheet as the small panes approach pixel
    // size. Both are anchored to the masonry throughout the transition.
    let fine = textureSample(sheet, repeat_sampler, st);
    let coarse = textureSample(sheet, repeat_sampler, st * 0.331);
    let cloud = textureSample(sheet, repeat_sampler, st * vec2f(1.23, 1.67) + vec2f(0.12, 0.07)).b;
    // Sample ahead of the depth-dependent branch to keep implicit derivatives
    // valid. Only the sky uses the two washes. No cames or bevels there.
    let wet = textureSample(sheet, repeat_sampler, st * vec2f(0.135, 0.95)).b - 0.5;
    let wash = textureSample(sheet, repeat_sampler, st * vec2f(0.37, 2.6) + wet * 0.027).b - 0.5;
    if s.sky {
        // Invert the stereographic projection to recover the ray's height.
        let dir = s.tile / 2.35;
        let height = saturate((1.0 - dot(dir, dir)) / (1.0 + dot(dir, dir)));
        let sun = sky_light(c);
        let y_sky = value(c);
        let air = vec3f(y_sky) + (c - y_sky) * 1.1 + vec3f(0.018, 0.021, 0.015) * sun;
        let horizon = 1.0 - smoothstep(0.02, 0.56, height + 0.095 * wet);
        let tint = mix(vec3f(0.907, 0.978, 1.021), vec3f(1.16, 1.055, 0.935), horizon);
        let paper = air * mix(vec3f(1.0), tint, 0.90 * sun)
                    + sun * vec3f(0.051, 0.028, -0.011);
        let brush = (wet * 0.085 + wash * 0.054) * (0.25 + 0.75 * sun);
        return paint(paper + brush, s.alpha);
    }

    let coverage = pane_coverage(vec2i(frag.position.xy), s);
    let glass = mix(fine, coarse, smoothstep(12.0, 29.0, s.metres));
    let temper = dot(glass.gb - 0.5, vec2f(0.318, 0.583)) + (cloud - 0.5) * 0.318;
    let jewel = pigment(s, 1.62);
    let y = value(jewel);
    let warm = smoothstep(0.35, 0.74, y);
    let neutral = 1.0 - smoothstep(0.060, 0.32, length(jewel - y));
    let stone = mix(vec3f(0.223, 0.205, 0.300), vec3f(1.0, 0.869, 0.615), warm);
    let tint = (0.105 + 0.308 * neutral) * mix(0.16, 1.0, coverage) * light;
    var col = mix(jewel, stone * (0.391 + 0.886 * y), tint);
    col += vec3f(0.040, 0.026, 0.037) * light;
    let glint = glass.a * light * coverage;
    col *= 0.943 + temper * mix(0.13, 1.0, coverage);
    col += vec3f(1.0, 0.795, 0.39) * 0.37 * glint;
    col += vec3f(0.07, 0.15, 0.24) * abs(glass.g - 0.5) * light * coverage;
    let lead = vec3f(0.045, 0.024, 0.053) + vec3f(0.10, 0.08, 0.12) * glint;
    let outline = max(saturate(glass.r * 1.17) * coverage, saturate(1.72 * s.contour));
    return paint(mix(col, lead, 0.98 * outline), s.alpha);
}
```

### D. Hela texturgeneratorn

Ny fil `/home/ran/src/rust/cathedralbevy/scripts/generate_ombreval_vitraux.py`.

Kör en gång vid implementationen. Lägg den genererade filen `/home/ran/src/rust/cathedralbevy/assets/textures/ombreval_vitraux.ktx2` i Git LFS. Spelaren behöver varken Python, NumPy eller kommandot `zstd` vid uppstart. Generatorn använder fast frö och skapar filen exklusivt för att skydda en redan befintlig resurs.

| Kanal | Data | Tillämpning |
| --- | --- | --- |
| R | Avståndsbaserad fogmask | Mörka blyfogar på geometri |
| G | Slumptal per glasbit | Färgvariation mellan intilliggande rutor |
| B | Periodisk marmorering | Kalk, variation i glaset och himlens stråk |
| A | Upphöjd fasning | Ljusa kanter i glaset. Kanalen anger en materialegenskap och ska inte tolkas som transparens. |

Texturen är linjär RGBA8 UNORM, 1024 × 1024, med 11 mipnivåer ned till 1 × 1. Varje kanal medelvärdesbildas separat. Aktivera varken sRGB-avkodning eller premultiplicering av alfa.

```python
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5"]
# ///
"""Make the shared linear RGBA tile for limewash, leaded glass and the sky."""

import argparse
from pathlib import Path
from struct import pack
import subprocess

import numpy as np


def glass_tile():
    r = np.random.default_rng(970422)
    N = 1024

    def fade(x):
        return x * x * (3.0 - 2.0 * x)

    def periodic(w, h=None):
        if h is None:
            h = w
        xf = np.arange(N, dtype=np.float32) * w / N
        yf = np.arange(N, dtype=np.float32) * h / N
        ix, iy = xf.astype(int), yf.astype(int)
        a = r.uniform(-1, 1, (h, w)).astype(np.float32)
        tx = fade(xf - ix)
        ty = fade(yf - iy)
        ax = a[:, ix] * (1.0 - tx) + a[:, (ix + 1) % w] * tx
        return (ax[iy, :] * (1.0 - ty[:, None]) + ax[(iy + 1) % h, :] * ty[:, None]).astype(
            np.float32
        )

    Y, X = np.mgrid[0:N, 0:N].astype(np.float32) / N

    # Lead, tint, cloudy inclusions and bead marks in a sheet of glass.
    w = 11
    x = X * w + 0.052 * periodic(12) + 0.026 * periodic(36) + 0.004 * periodic(156)
    y = Y * w + 0.052 * periodic(12) + 0.026 * periodic(36) + 0.004 * periodic(156)
    i = np.floor(x).astype("int32")
    j = np.floor(y).astype("int32")
    low = np.full((N, N), 16, "float32")
    hi = low.copy()
    cell = np.zeros_like(low)
    cells = r.uniform(0.10, 0.90, (w, w, 3)).astype(np.float32)
    for y0 in [-1, 0, 1]:
        for x0 in [-1, 0, 1]:
            g = cells[(j + y0) % w, (i + x0) % w]
            d2 = ((x - (i + x0) - g[:, :, 0]) ** 2 + (y - (j + y0) - g[:, :, 1]) ** 2).astype(
                np.float32
            )
            cell = np.where(d2 < low, g[:, :, 2], cell)
            hi = np.minimum(hi, np.maximum(low, d2))
            low = np.minimum(low, d2)
    gap = np.sqrt(hi) - np.sqrt(low)
    line = np.clip(1.0 - (gap - 0.011) * 75, 0, 1)
    bead = np.exp(-(((gap - 0.043) / 0.012) ** 2))
    bloom = (
        0.5
        + 0.24 * periodic(15)
        + 0.15 * periodic(42)
        + 0.16 * periodic(96)
        + 0.064 * periodic(256)
        + 0.062 * periodic(512)
        + 0.039 * periodic(N)
    )
    bevel = 0.75 * bead + 0.19 * np.abs(periodic(37) + periodic(133))
    rgba = np.stack((line, cell, bloom, bevel), axis=-1)
    return np.uint8(np.clip(rgba * 255.0 + 0.5, 0, 255))


def ktx2(data):
    """One linear RGBA8 tile. Average the four channels independently, including A."""
    size = data.shape[0]
    levels = []
    while True:
        src = data.tobytes()
        dst = subprocess.check_output(["zstd", "-q", "-T1", "-9", "-c"], input=src)
        levels.append((dst, len(src)))
        if data.shape[0] == 1:
            break
        n = data.shape[0] // 2
        data = np.uint8(data.reshape(n, 2, n, 2, 4).mean(axis=(1, 3)) + 0.5)

    # Basic data format descriptor. RGBSDA, linear transfer, 4 bytes per texel.
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 1, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 15]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)

    # VK_FORMAT_R8G8B8A8_UNORM (37), one face, Zstandard (2), no key/value data.
    after_index = 80 + 24 * len(levels)
    header = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q", 37, 1, size, size, 0, 0, 1, len(levels), 2, after_index, len(dfd), 0, 0, 0, 0
    )
    # The index starts at full resolution, the level data at the smallest mip.
    index, pixels = b"", b""
    for dst, slen in reversed(levels):
        start = after_index + len(dfd) + len(pixels)
        index = pack("<QQQ", start, len(dst), slen) + index
        pixels += dst
    return header + index + dfd + pixels


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, help="New .ktx2 file")
    args = parser.parse_args()
    packed = ktx2(glass_tile())
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with args.out.open("xb") as file:
        file.write(packed)
```

## Ta ut förslaget i ett separat arbetsträd

### Kontrollera kodblocken utan att skriva till projektet

Kör från projektroten i det arbetsträd som senare ska få ändringen. Kommandot nedan verifierar hela patchen med `git apply --check`. Det ska gå att köra medan specifikationen ligger kvar i kön. Vid själva implementationen kan man lägga till `--apply` efter `python -` på första raden för att även applicera patchen. Vid en kontextkonflikt, jämför A med dagens motsvarande rader och bevara mellanliggande arbete.

```sh
uv run --offline --no-project python - <<'PY'
from pathlib import Path
import re
import subprocess
import sys

repo = Path(subprocess.check_output(
    ["git", "rev-parse", "--show-toplevel"], text=True
).strip())
doc = repo / "features/implemented/bildsprak_malad_kalk_och_blyglas.md"
fence = "`" * 3
blocks = re.findall(
    "^" + fence + r"(diff|rust|wgsl|python)\n(.*?)^" + fence + "$",
    doc.read_text(encoding="utf-8"), flags=re.M | re.S,
)
if [lang for lang, _ in blocks] != ["diff", "rust", "wgsl", "python"]:
    raise SystemExit("Expected the four implementation blocks A–D in order")
patch = blocks[0][1]
for (_, body), name in zip(blocks[1:], [
    "src/art_style.rs",
    "assets/shaders/art_style.wgsl",
    "scripts/generate_ombreval_vitraux.py",
], strict=True):
    lines = body.splitlines()
    patch += f"diff --git a/{name} b/{name}\nnew file mode 100644\n"
    patch += f"--- /dev/null\n+++ b/{name}\n@@ -0,0 +1,{len(lines)} @@\n"
    patch += "".join("+" + line + "\n" for line in lines)
args = ["git", "apply", "--whitespace=error"]
subprocess.run(args + ["--check", "-"], cwd=repo, input=patch.encode(), check=True)
if sys.argv[1:] == ["--apply"]:
    subprocess.run(args + ["-"], cwd=repo, input=patch.encode(), check=True)
    print("Applied A–D. Generate the KTX2 file next.")
else:
    print("A–D apply cleanly. No files written.")
PY
```

### Generera och verifiera texturen efter att A–D lagts in

Kör detta i samma rot. Första raden behövs när texturen saknas. Övriga rader går att köra om. Kontrollera att `git check-attr` visar `lfs`. Filerna för EB Garamond ska redan finnas i projektets Git LFS. Om de fortfarande är korta textpekare i ett nytt arbetsträd, hämta dem där med `git lfs pull --include='assets/fonts/EBGaramond*'` innan du kör spelet. Referensfilen är 3 953 050 byte. Med zstd 1.4.8 har den SHA-256 `dda6da86cac247bb02d8133ba3cb48db165a3952c80d19955155e722ab6068fe`. Andra kompressorversioner kan ge andra bytes. Bindande är avkodade kanaler och mipnivåer i ordning från störst till minst.

```sh
uv run --script scripts/generate_ombreval_vitraux.py assets/textures/ombreval_vitraux.ktx2
git check-attr filter -- assets/textures/ombreval_vitraux.ktx2 assets/fonts/EBGaramond*
uv run --offline --no-project python - <<'PY'
from hashlib import sha256
from pathlib import Path
from struct import unpack_from
import subprocess

for name in ("EBGaramond12-Regular.otf", "EBGaramondSC12-Regular.otf"):
    font = Path("assets/fonts", name)
    assert font.read_bytes()[:4] == b"OTTO", f"Check Git LFS for {font}"
data = Path("assets/textures/ombreval_vitraux.ktx2").read_bytes()
assert data[:12] == b"\xabKTX 20\xbb\r\n\x1a\n"
assert unpack_from("<9I", data, 12) == (37, 1, 1024, 1024, 0, 0, 1, 11, 2)
digest = sha256()
for i in range(11):
    start, size, raw = unpack_from("<3Q", data, 80 + 24 * i)
    image = subprocess.check_output(["zstd", "-qdc"], input=data[start:start + size])
    assert len(image) == raw == 4 * (1024 >> i) ** 2
    digest.update(image)
assert digest.hexdigest() == "bdc7f6d2af882ca561b2407f322de1aa27c24d768d34c31bebb7a9bf727adb1b"
print("All 11 levels match the reference.")
PY
```

### Funktionsprov med spelets egen kamerastyrning

Kör alla Cargo-kommandon och spelstarter genom projektets CPU-begränsade tjänst enligt `/home/ran/src/rust/cathedralbevy/CLAUDE.md` och `/home/ran/src/rust/cathedralbevy/scripts/capped_verification/README.md`. Följande block är **innehåll i ett byggjobb** vars arbetskatalog är implementationsgrenen. Behåll lokal backend, osynligt fönster, avstängt ljud och egna loggar i arbetsträdet. Tangentnamnet `Semicolon` stöds redan av spelets `key` och `hold`.

```bash
set -euo pipefail
export CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1
unset CATHEDRAL_HEADLESS_AUDIO
export DISPLAY=:0 WINIT_UNIX_BACKEND=x11 XDG_RUNTIME_DIR=/run/user/1000
export BEVY_ASSET_ROOT="$PWD" CATHEDRAL_DRIVE_RES=1440x810 CATHEDRAL_DRIVE_TIMEOUT=420
cargo test --workspace --locked --bin cathedralbevy art_style::tests
export CATHEDRAL_DRIVE='wait-online; weather clear; sleep 45;
tp -16.610 1.010 252.658 205.098 15.531; sleep 2; shot stil_0;
key Semicolon; sleep 3; shot stil_1; hold Semicolon 2; sleep 2; shot stil_2;
tp 28.126 27.819 116.107 19.615 23.415; sleep 2; shot stil_tak;
tp -16.610 1.010 252.658 205.098 15.531; key Semicolon; sleep 3; shot stil_3;
key Enter; type öl Örebro; key Semicolon; shot stil_chatt; key Escape;
key Escape; key Semicolon; shot stil_meny; key Escape;
key KeyM; key Semicolon; shot stil_karta; key KeyM;
key KeyI; key Semicolon; shot stil_fickor; key KeyI;
key KeyJ; key Semicolon; shot stil_journal; key KeyJ;
key BracketLeft; sleep 1; shot stil_efter; quit'
cargo run --locked --bin cathedralbevy
for shot in stil_0 stil_1 stil_2 stil_tak stil_3 stil_chatt \
            stil_meny stil_karta stil_fickor stil_journal stil_efter; do
    test -s "logs/latest_session/screenshots/$shot.png"
done
if grep -E 'Shader processing error|Shader translation error|Validation Error|panicked at|[Ff]ailed to load.*(art_style|vitraux)|Unable to load.*(art_style|vitraux)' \
    logs/latest_session/logs.jsonl; then
    exit 1
fi
uv run --offline --no-project python - <<'PY'
from pathlib import Path
import re
t=Path('logs/latest_session/logs.jsonl').read_text()
m=re.findall(r'Art style: (Original|Målad kalk|Blyglas)',t)
print(m)
assert m == ["Målad kalk", "Blyglas", "Original"], m
PY
```

Ge spelvärlden och renderingen tid att bli klara. `wait-online` gäller aktörsmotorn. De första 45 sekunderna i jobbet ger utrymme för scenen att laddas. Förväntad följd i de fem första bilderna är **Original, Målad kalk, Blyglas, Blyglas, Original**. Det långa trycket ska ge en enda ändring. Loggen ska innehålla tre stilmeddelanden i ordningen **Målad kalk, Blyglas, Original**. Kontrollera att chatten visar `öl Örebro` och att den sista bilden efter överläggen fortfarande visar Original. Öppna bilderna, granska taklinjen och kontrollera att inställningen verkligen påverkat världen. Ett filnamn eller en växlande text i HUD räcker inte som bildkontroll. Världen fortsätter att leva mellan bilderna.

## Bildprov att upprepa

Exakta positioner för varje filmruta finns i `/home/ran/tmp/ombreval-bevy-stilar-20261219/himmelsprov/underlag/kamera.csv`. Tabellen ger körbara `tp`-värden för sex representativa ögonblick. Talen är spelarens position i meter följd av yaw och pitch i grader. Filmrutorna räknas från noll. Sätt `start_office` och väderläget i testkörningens lokala konfiguration för att matcha referensen. Vid framtida ombyggnad av staden har samma synintryck högre prioritet än en föråldrad koordinat mitt i ett nytt hus.

| Ruta | Ljus och väder | Förflyttning | Granska under rörelse |
| --- | --- | --- | --- |
| 75 | `high_wick`, `clear` | `tp -16.610 1.010 252.658 205.098 15.531` | Marknaden. Röda dukar mot varm sten. Varken mörka fogar eller glasfasningar ovanför taken. |
| 215 | `high_wick`, `clear` | `tp 60.507 0.995 125.589 -22.898 28.411` | Gränden. Se upp mellan husen. Bjälkar, kläder och smal himmelsremsa behåller rätt material. |
| 362 | `high_wick`, `clear` | `tp 28.126 27.819 116.107 19.615 23.415` | Byggställningen. Titta genom ribborna. Himlen ska vara målad i varje liten öppning. |
| 495 | `lamplight`, `broken` | `tp 54.386 30.815 211.430 19.276 2.544` | Över taken. Molnen ska synas. Avlägsna hus behåller sina fogar. Horisonten är varm och lugn. |
| 637 | `lamplight`, `broken` | `tp -19.900 1.350 145.500 -22.500 26.000` | Kvällsljus. Skuggiga ytor har färg. Följ kanterna på taket och ståndet när kameran rör sig. |
| 818 | `snuffing`, `clear` | `tp -13.914 1.090 295.033 215.429 41.387` | Månsken. Månen och himlen ovanför skorstenen saknar rutnät även när blicken höjs. |

### Klar för speltest

Prövat i molnet 2026-12-31 på bygge 55 (`3b9ddc79`). *Provfönstret* är spelets egen `src/art_style.rs` och shader med spelkamerans inställningar på en enkel gata av lådor, ritad av processorn. Det är inte spelet. Inget nedan är sett i spelet.

- [x] En ren start och en omstart efter Blyglas visar Original, med ACES, spelarens exponering och utan passet `city_paint`. *Provfönstret:* start i Original och `AcesFitted`, passet ritas inte, och bilden är lika på bildpunkten med samma scen utan modulen. Stilen sparas ingenstans, så en omstart börjar om.
- [x] Fyra hela varv, hållen tangent, byte i gång och flygning, Ä och Å. *Provfönstret:* varje stil är lika på bildpunkten i alla fyra varven, och Original är detsamma efteråt. En tangent som hålls i tjugo bildrutor ger ett byte. *Koden:* bytet skriver bara stilen och ljuskurvan på kameran, så läge, ljus, väder och simulering rörs inte. *Prov:* Ä och Å byter inte stil.
- [x] Chatten med `öl Örebro`, inställningar, helskärmskarta, inventarium och journal. *Prov med spelets egna fönster:* `no_overlay_and_no_word_in_the_chat_changes_the_style`. Texten kommer fram hel, inget av trycken byter stil, och Ö fungerar igen när allt är stängt. Körningen `tangenter` visar samma sak i spelet.
- [ ] De sex vyerna, en interiör utan synlig himmel och en människa på nära håll. **Väntar på spelet:** körningarna `dag`, `kvall` och `natt`. Händer, ansikte och små föremål ska gå att läsa. *Redan prövat i provfönstret:* stråk och blyfogar sitter kvar på väggen när kameran går förbi (två bilder från olika platser, omräknade till väggen, är lika till 0,99 i kalk och 0,97 i glas; på samma plats på skärmen till 0,02 och 0,00), och ett ansikte och två händer av kulor får inga fogar.
- [ ] Regn och dimma. Två fel funna i provfönstret och rättade, se "Dimma och regn i stilarna". **Väntar på spelet:** körningarna `regn`, `duggregn` och `dimma`. Regnet framför himlen är ljust i båda stilarna, och månen och natthimlen saknar rutnät.
- [ ] Två upplösningar, HUD, kanter och loggen. **Väntar på spelet:** körningarna `storlek-1280x720` och `storlek-2560x1440`. *Redan prövat i provfönstret:* fyra storlekar i rad utan en tom bild, tillbaka till samma ljus. Hjälpraden är lika på bildpunkten i alla tre stilarna. Loggarna saknar shaderfel och valideringsfel. **Rättat:** första gången en stil valdes syntes en eller flera för ljusa bildrutor utan ljuskurva, för att grafikkortets program för Reinhard byggdes först då. Nu byggs det bakom öppningsbilden.
- [x] Ett försenat eller saknat underlag byter inte bort scenbilden. *Provfönstret:* utan texturen, och sedan utan shadern, stannar scenen kvar med enbart Reinhard. När filen släpps fram börjar passet rita av sig självt inom fem bildrutor, utan nytt tryck.
- [ ] Bildtid för Original, kalk och glas, och grafikkortets tid för `city_paint`. **Väntar på spelet:** de fyra körningarna `fart-…`, sex platser i två upplösningar, två varv.
- [x] Leveransen. `df0dfb0` har spelkopplingen, hjälpen, modulen, shadern, generatorn och texturen, och inga gallerier, filmer eller riggar. Texturen kommer ur Git LFS som en läsbar KTX2 (1024 × 1024, elva nivåer) med samma innehåll som referensen.

### Natten på datorn

`uv run scripts/bild/bildsprak.py` skriver `scripts/bild/indata/korningar-bildsprak.tsv`: tretton körningar, 128 bilder och fyra mätningar, i den klättrande staden. Kolumnerna är som i `korningar-55.tsv`. Räknat tar bilderna 10 minuter och mätningarna 19, plus tretton starter. **Inte provkört.** Kamerorna är räknade mot hindren i 55, och ingen står i ett hus.

- Varje kamera tas i Original (`-o`), kalk (`-k`) och glas (`-g`) direkt efter varandra.
- Bygg från den här grenen eller senare. På 55 självt visar `regn`, `duggregn` och `dimma` det gamla utseendet.
- I dimman ska hus långt bort vara borta också i kalk och glas, utan en hård kant mellan mark och himmel. I regnet ska strecken vara ljusa mot väggen i glas (`granden-vaggen-g`).
- `vagg-0` till `vagg-5` är sex halva steg längs gränden. Mönstret ska ligga still på stenen från bild till bild.
- `uv run scripts/bild/bildsprak.py --logg SESSION…` läser loggarna: `tangenter` ska ge exakt Målad kalk, Blyglas, Original, och ingen körning får ha shaderfel.
- `scripts/perf_places.py --passes SESSION…` ger bildtiden före och efter varje Ö på samma plats, och `city_paint` för sig.
- Ett byte medan man går går inte att skriva i ett körskript, för nästa tangent väntar tills den förra är uppe. Prova det för hand någon gång.

### Dimma och regn i stilarna

Byggt 2026-12-31 i en egen commit, så att det går att ta bort för sig. Samordnaren valde det, inte Rasmus. **Provat i provfönstret, inte sett i spelet.** Bilder före och efter: `bildsprak/dimma-och-regn.jpg` i projektets filer.

- **Dimman försvann.** I Original ser man knappt 50 m i en tät morgondimma. I kalk och glas lyftes dimmans grå fram som sten, så att hela gatan syntes till slutet, och marken fick en hård kant mot himlen.
- **Regnet åts upp i Blyglas.** Dropparna har inget djup, så deras ljusa färg mot väggen räknades som en kant och fylldes till en del med bly. Strecken blev avbrutna, och en fjärdedel av dem mörkare än väggen.

Shadern läser nu samma dimma som staden ritas med (`FogMeta`, en bindning till i passet, ingen ny textur). När sikten är under 255 m tonar målningen, konturerna och fogarna över i luftens färg lika mycket som dimman täcker, och färgkanter utan djup får ingen kontur. Under 180 m gäller det fullt ut. Priset är att streck som bara är färg, som korsvirke målat på en plan vägg, får mjukare konturer när det regnar.

| Väder | Sikt | Prövat |
| --- | --- | --- |
| Torrt | 260 m eller mer | Lika på bildpunkten med tidigare, i klart väder och på en mulen dag med 260 m |
| Duggregn 0,1 och 0,2 | 256 och 244 m | Dropparna ljusare än väggen; högst 0,2 % av deras bildpunkter mörkare |
| `weather rain 0.7` | 170 m | I glas var 24 % av dropparnas bildpunkter mörkare än väggen, nu 0,3 % |
| Dimma | 48 och 72 m | Husen tonar bort, ingen kant vid horisonten |

**Uppifrån (2027-01-02).** I bilderna av bygge 59 låg staden vit mot en grå himmel från tornet, med en hård kant. Spelets dimma glesnar ju högre upp kameran är, och shadern såg bara den glesa. Nu får den sikten nere på gatan av vädret (`Sight`, en bindning till) och tonar också där uppe, lika mycket som dimman täcker. Provat i provfönstret på 40 och 70 m höjd med 48 m sikt under.

**Långt bort i torrt väder (2027-01-02).** Samma hårda kant fanns också en torr kväll, sedd från taken. Spelets dis har redan gett marken längst bort himlens färg, men stilarna målade den som sten, och då blev den ljus igen. Nu ger målningen vika för luftens färg där mindre än en fjärdedel av marken syns genom diset (`LOST` i shadern). Med 300 m sikt börjar det 200 m bort, är halvvägs vid 250 m, och vid 300 m är en tiondel av målningen kvar. Närmare än så är inget ändrat, och inte heller i korpens dröm. Provat i provfönstret på 31 och 60 m höjd, inte sett i spelet.

Passets tid är inte mätt, och tas av körningarna `fart-…`.

## Underlag kontrollerat 2026-12-19

Kodförslaget bygger på den separata prototypen och på den shader som faktiskt spelade in prov 2. Den fristående generatorn återskapade texturen byte för byte. Båda WGSL-ingångarna gick att bygga för `Rgba16Float`. En separat mjukvarukörning med sparade färg-, djup- och normalbilder från spelet gav samma RGB-värden som referensberäkningarna för kalk respektive valt glas i 71 vyer per stil. Det är 142 jämförelser av bildbehandlingen. Det visuella speltestet ovan behövs också, framför allt vid rörelse och kamerabyte.

## Eldsljus och kartan

Byggt 2027-01-02 efter bilderna av bygge 60. **Ritat med den riktiga shadern utan grafikkort, inte sett i spelet.**

- **Ansikten i lyktans sken blev brandorange.** `madder` i `pigment`, som håller röda tak och tyger röda, tog varm hud för rött tyg, för i eldsljus är allt rött. Shadern räknar nu ut hur röd saken själv är (`dyed`): den räknar ljuset före tonkurvan och delar bort lågans färg. Det gäller bara på natten och i rum som är mörka på dagen (`Sight::flames`, ur `weather/render.rs`). Hud förlorar det röda tillägget, rött tyg behåller det och tegel nästan allt. På dagen är varje bildpunkt som förut.
- **Kartans namn bleknade.** Målningen lyfter det mörka, och då blev bläcket nästan lika ljust som pergamentet. Medan kartan är uppe lyfts det som är inom 46 cm från ögat bara en fjärdedel så mycket (`Sight::page`, ur `map/held.rs`).
- Drömmen är orörd.
