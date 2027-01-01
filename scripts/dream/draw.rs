//! Draws the dream with the game's own shader and the town's own shapes, without the game and
//! without a graphics card. `README.md` beside it tells how. It is no part of any build here: it
//! goes into `examples/` for as long as it is used.
//!
//! `draw CITY FILM OUT WIDTH HEIGHT CLIP[:FROM[:TO[:STEP]]]…`

use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, Seek, SeekFrom},
    path::Path,
    sync::{Arc, Mutex},
};

use bevy::{
    anti_alias::smaa::Smaa,
    asset::RenderAssetUsages,
    camera::{Exposure, RenderTarget, visibility::{NoFrustumCulling, VisibilityRange}},
    core_pipeline::tonemapping::Tonemapping,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
        DirectionalLightShadowMap, NotShadowCaster, atmosphere::ScatteringMedium,
    },
    mesh::{Indices, PrimitiveTopology},
    pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion},
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        view::{
            Msaa,
            screenshot::{Screenshot, ScreenshotCaptured},
        },
    },
    window::{CursorOptions, ExitCondition},
};
use serde_json::Value;

#[path = "../src/art_style.rs"]
mod art_style;
mod controller {
    #[derive(bevy::prelude::Component)]
    pub struct PlayerCamera;
}
mod smart_actors {
    use bevy::prelude::*;
    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    pub struct ChatInputSet;
    #[derive(Resource, Default)]
    pub struct ChatInputState {
        pub open: bool,
    }
}
mod dream {
    use bevy::{
        prelude::*,
        render::{extract_resource::ExtractResource, render_resource::ShaderType},
    };
    /// As it lies in `src/dream/look.rs`: fifteen times four numbers.
    #[derive(Clone, Copy, Debug, Default, ShaderType)]
    pub struct AirUniform {
        pub all: [Vec4; 15],
    }
    #[derive(Resource, Clone, ExtractResource)]
    pub struct DreamAir {
        pub uniform: AirUniform,
        pub tops: Handle<Image>,
    }
}
use art_style::{ArtStyle, ArtStylePlugin};
use controller::PlayerCamera;
use dream::DreamAir;

type Taken = Arc<Mutex<Option<Image>>>;

fn numbers(value: &Value) -> Vec<f32> {
    value.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect()
}

fn place(value: &Value) -> Transform {
    Transform::from_matrix(Mat4::from_cols_slice(&numbers(value)))
}

fn tint(value: &Value) -> LinearRgba {
    let own = numbers(value);
    LinearRgba::new(own[0], own[1], own[2], own[3])
}

/// `wide` numbers to a corner: place, normal and colour, and for twelve also where in the picture.
fn shape(bytes: &[u8], corners: usize, wide: usize) -> Mesh {
    let number = |k: usize| f32::from_le_bytes(bytes[k * 4..k * 4 + 4].try_into().unwrap());
    let three = |n: usize, at: usize| [number(n * wide + at), number(n * wide + at + 1), number(n * wide + at + 2)];
    let faces = bytes[corners * wide * 4..].chunks_exact(4);
    let faces = faces.map(|four| u32::from_le_bytes(four.try_into().unwrap())).collect();
    let all = 0..corners;
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, all.clone().map(|n| three(n, 0)).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, all.clone().map(|n| three(n, 3)).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32(faces));
    let alpha = |n: usize| if wide == 12 { number(n * wide + 9) } else { 1.0 };
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        all.clone().map(|n| { let [r, g, b] = three(n, 6); [r, g, b, alpha(n)] }).collect::<Vec<_>>(),
    );
    if wide == 12 {
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_UV_0,
            all.map(|n| [number(n * 12 + 10), number(n * 12 + 11)]).collect::<Vec<_>>(),
        );
    }
    mesh
}

fn part(file: &mut std::fs::File, own: [usize; 3], wide: usize) -> Mesh {
    use std::io::Read;
    let [at, corners, faces] = own;
    let mut bytes = vec![0; corners * wide * 4 + faces * 4];
    file.seek(SeekFrom::Start(at as u64)).unwrap();
    file.read_exact(&mut bytes).unwrap();
    shape(&bytes, corners, wide)
}

fn own(value: &Value) -> [usize; 3] {
    let all = value.as_array().unwrap();
    [0, 1, 2].map(|n| all[n].as_u64().unwrap() as usize)
}

/// The town without its own north tower.
fn build_city(app: &mut App, folder: &Path) {
    let means: HashMap<String, [f32; 3]> =
        serde_json::from_slice(&std::fs::read(folder.join("means.json")).unwrap()).unwrap();
    let mut file = std::fs::File::open(folder.join("meshes.bin")).unwrap();
    let lines = std::io::BufReader::new(std::fs::File::open(folder.join("things.jsonl")).unwrap());
    let mut meshes = HashMap::new();
    let mut looks = HashMap::new();
    let (mut things, mut faces) = (0, 0);
    for line in lines.lines() {
        let thing: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let name = thing["name"].as_str().unwrap();
        let put_away = ["Lanthorn north tower [", "Lanthorn scaffold [", "Lanthorn rose", "Lanthorn painted glass"]
            .iter()
            .any(|own| name.starts_with(own));
        if thing["hidden"].as_bool().unwrap() || put_away {
            continue;
        }
        let mesh = own(&thing["mesh"]);
        let kind = thing["kind"].as_str().unwrap();
        let look = &thing["look"];
        let material = format!("{kind} {}", thing["material"]);
        let world = app.world_mut();
        let material = looks.entry(material).or_insert_with(|| {
            let mut colour = LinearRgba::new(0.03, 0.04, 0.06, 1.0);
            let mut made = StandardMaterial { perceptual_roughness: 0.92, ..default() };
            if kind == "glass" || look.is_null() {
                made.perceptual_roughness = 0.25;
            } else {
                colour = tint(&look["colour"]);
                if let Some(picture) = look["picture"].as_str() {
                    let [r, g, b] = means[picture];
                    colour = LinearRgba::new(colour.red * r, colour.green * g, colour.blue * b, colour.alpha);
                }
                if !look["opaque"].as_bool().unwrap() {
                    made.alpha_mode = AlphaMode::Mask(0.5);
                }
                if look["both_sides"].as_bool().unwrap() {
                    made.cull_mode = None;
                    made.double_sided = true;
                }
            }
            made.base_color = colour.into();
            world.resource_mut::<Assets<StandardMaterial>>().add(made)
        }).clone();
        let handle = meshes.entry(mesh[0]).or_insert_with(|| {
            let made = part(&mut file, mesh, 9);
            world.resource_mut::<Assets<Mesh>>().add(made)
        }).clone();
        let mut thing_of = world.spawn((Mesh3d(handle), MeshMaterial3d(material), place(&thing["place"])));
        if !thing["range"].is_null() {
            let m = numbers(&thing["range"]["margins"]);
            thing_of.insert(VisibilityRange {
                start_margin: m[0]..m[1],
                end_margin: m[2]..m[3],
                use_aabb: thing["range"]["by_middle"].as_bool().unwrap(),
            });
        }
        if !thing["shadow"].as_bool().unwrap() {
            thing_of.insert(NotShadowCaster);
        }
        things += 1;
        faces += mesh[2] / 3;
    }
    println!("the town: {things} things, {faces} triangles");
}

struct Stage {
    app: App,
    camera: Entity,
    sun: Entity,
    target: Handle<Image>,
    film: std::fs::File,
    /// What stands there, with its mesh.
    there: HashMap<u64, (Entity, usize, Option<Handle<StandardMaterial>>)>,
    /// What the film says stands there.
    told: HashMap<u64, Value>,
}

fn stage(city: &Path, film: &Path, size: UVec2) -> Stage {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window::default()),
                primary_cursor_options: Some(CursorOptions { visible: false, ..default() }),
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    )
    .add_plugins(bevy::render::extract_resource::ExtractResourcePlugin::<DreamAir>::default())
    .init_resource::<smart_actors::ChatInputState>()
    .insert_resource(DirectionalLightShadowMap { size: 2048 })
    .add_plugins(ArtStylePlugin);
    app.finish();
    app.cleanup();
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= bevy::render::render_resource::TextureUsages::COPY_SRC;
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let earth = app.world_mut().resource_mut::<Assets<ScatteringMedium>>().add(ScatteringMedium::earth(128, 128));
    app.world_mut().spawn(Atmosphere::earth(earth));
    // The camera of src/controller.rs, with the lens of the dream.
    let camera = app.world_mut().spawn((
        PlayerCamera,
        ArtStyle::Dream,
        ArtStyle::Dream.tonemapping(),
        Camera3d::default(),
        RenderTarget::Image(target.clone().into()),
        Projection::Perspective(PerspectiveProjection { near: 0.05, far: 2_500.0, fov: 78.0_f32.to_radians(), ..default() }),
        AtmosphereSettings { aerial_view_lut_max_distance: 2_500.0, ..default() },
        Exposure { ev100: 12.8 },
        Msaa::Off,
        Smaa::default(),
        ScreenSpaceAmbientOcclusion::default(),
        Bloom::NATURAL,
        DistanceFog::default(),
        Transform::default(),
    )).id();
    let sun = app.world_mut().spawn((
        DirectionalLight { shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { first_cascade_far_bound: 14.0, maximum_distance: 320.0, ..default() }.build(),
        Transform::default(),
    )).id();
    let tops = Image::new(
        Extent3d { width: 128, height: 128, depth_or_array_layers: 1 },
        TextureDimension::D2,
        std::fs::read(film.join("tops.bin")).unwrap(),
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    let mut tops = tops;
    tops.sampler = bevy::image::ImageSampler::linear();
    let tops = app.world_mut().resource_mut::<Assets<Image>>().add(tops);
    app.insert_resource(DreamAir { uniform: default(), tops });
    build_city(&mut app, city);
    let film = std::fs::File::open(film.join("film.bin")).unwrap();
    Stage { app, camera, sun, target, film, there: default(), told: default() }
}

impl Stage {
    /// Every frame tells only what is new in it.
    fn hear(&mut self, frame: &Value) {
        for mesh in frame["gone"].as_array().unwrap() {
            self.told.remove(&mesh.as_u64().unwrap());
        }
        for thing in frame["things"].as_array().unwrap() {
            self.told.insert(thing["own"].as_u64().unwrap(), thing.clone());
        }
    }

    fn set(&mut self, frame: &Value) {
        let world = self.app.world_mut();
        let clip = frame["clip"].as_str().unwrap();
        let eye = place(&frame["eye"]);
        *world.get_mut::<Transform>(self.camera).unwrap() = eye;
        if let Projection::Perspective(lens) = world.get_mut::<Projection>(self.camera).unwrap().into_inner() {
            lens.fov = if clip == "falls" { 52.0_f32 } else { 78.0 }.to_radians();
        }
        let mut haze = world.get_mut::<DistanceFog>(self.camera).unwrap();
        haze.color = tint(&frame["haze"]).into();
        haze.falloff = FogFalloff::from_visibility_squared(frame["sight"].as_f64().unwrap_or(2_000.0) as f32);
        *world.get_mut::<Transform>(self.sun).unwrap() = place(&frame["sun"]["place"]);
        let mut light = world.get_mut::<DirectionalLight>(self.sun).unwrap();
        light.illuminance = frame["sun"]["lux"].as_f64().unwrap() as f32;
        light.color = tint(&frame["sun"]["colour"]).into();
        world.insert_resource(GlobalAmbientLight {
            brightness: frame["ambient"][0].as_f64().unwrap() as f32,
            color: tint(&frame["ambient"][1]).into(),
            ..default()
        });
        world.insert_resource(ClearColor(tint(&frame["clear"]).into()));
        let air = numbers(&frame["air"]);
        let mut told = world.resource_mut::<DreamAir>();
        for (n, four) in air.chunks_exact(4).enumerate() {
            told.uniform.all[n] = Vec4::from_slice(four);
        }
        let mut seen = HashSet::new();
        for (&who, thing) in &self.told {
            let mesh = own(&thing["mesh"]);
            seen.insert((who, mesh[0]));
            let name = thing["name"].as_str().unwrap();
            let sky = name.starts_with("Weather");
            let changes = sky || name.starts_with("Lanthorn");
            let (base_color, emissive) = (tint(&thing["colour"]), tint(&thing["glow"]));
            if let Some((entity, _, look)) = self.there.get(&who).filter(|there| there.1 == mesh[0]) {
                *world.get_mut::<Transform>(*entity).unwrap() = place(&thing["place"]);
                if let Some(look) = look {
                    let mut looks = world.resource_mut::<Assets<StandardMaterial>>();
                    let mut look = looks.get_mut(look).unwrap();
                    look.base_color = base_color.into();
                    look.emissive = emissive;
                }
                continue;
            }
            let picture = thing["picture"].as_str().map(|path| {
                let files = world.resource::<AssetServer>();
                files.load_builder().with_settings(|s: &mut bevy::image::ImageLoaderSettings| {
                    let mut sampler = bevy::image::ImageSamplerDescriptor::linear();
                    sampler.set_address_mode(bevy::image::ImageAddressMode::Repeat);
                    s.sampler = bevy::image::ImageSampler::Descriptor(sampler);
                }).load(path.to_owned())
            });
            let opaque = thing["opaque"].as_bool().unwrap();
            let look = StandardMaterial {
                base_color: base_color.into(),
                emissive_texture: picture.clone().filter(|_| thing["glows_through"].as_bool().unwrap()),
                emissive_exposure_weight: thing["weight"].as_f64().unwrap() as f32,
                base_color_texture: picture,
                emissive,
                unlit: thing["unlit"].as_bool().unwrap(),
                perceptual_roughness: thing["shine"][0].as_f64().unwrap() as f32,
                reflectance: thing["shine"][1].as_f64().unwrap() as f32,
                alpha_mode: match thing["mode"].as_str() {
                    Some("Add") => AlphaMode::Add,
                    Some("Premultiplied") => AlphaMode::Premultiplied,
                    _ if opaque => AlphaMode::Opaque,
                    _ => AlphaMode::Blend,
                },
                fog_enabled: !sky,
                cull_mode: None,
                double_sided: !sky,
                depth_bias: thing["bias"].as_f64().unwrap_or(0.0) as f32,
                ..default()
            };
            let look = world.resource_mut::<Assets<StandardMaterial>>().add(look);
            let shape = part(&mut self.film, mesh, 12);
            let shape = world.resource_mut::<Assets<Mesh>>().add(shape);
            let mut made = world.spawn((Mesh3d(shape), MeshMaterial3d(look.clone()), place(&thing["place"]), NoFrustumCulling));
            if sky {
                made.insert(NotShadowCaster);
            }
            if let Some((before, ..)) = self.there.insert(who, (made.id(), mesh[0], changes.then_some(look))) {
                world.entity_mut(before).despawn();
            }
        }
        self.there.retain(|who, (entity, mesh, _)| {
            seen.contains(&(*who, *mesh)) || { world.entity_mut(*entity).despawn(); false }
        });
    }

    fn take(&mut self, to: &Path) {
        let taken: Taken = default();
        let gives = taken.clone();
        self.app.world_mut().spawn(Screenshot::image(self.target.clone())).observe(
            move |shot: On<ScreenshotCaptured>| *gives.lock().unwrap() = Some(shot.image.clone()),
        );
        for n in 0..300 {
            self.app.update();
            if n > 10 {
                // Somebody else has the machine.
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            if let Some(image) = taken.lock().unwrap().take() {
                image.try_into_dynamic().unwrap().to_rgb8().save(to).unwrap();
                return;
            }
        }
        panic!("no picture came");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [city, film, out] = [0, 1, 2].map(|n| Path::new(&args[n]));
    let size = UVec2::new(args[3].parse().unwrap(), args[4].parse().unwrap());
    std::fs::create_dir_all(out).unwrap();
    let mut wanted: HashMap<String, (usize, usize, usize)> = HashMap::new();
    for ask in &args[5..] {
        let all: Vec<&str> = ask.split(':').collect();
        let number = |n: usize, or: usize| all.get(n).map_or(or, |own| own.parse().unwrap());
        let from = number(1, 0);
        let to = if all.len() == 2 { from + 1 } else { number(2, usize::MAX) };
        wanted.insert(all[0].to_owned(), (from, to, number(3, 1)));
    }
    let start = std::time::Instant::now();
    let mut stage = stage(city, film, size);
    println!("built after {:.1?}", start.elapsed());
    let mut told = HashMap::<String, usize>::new();
    let mut first = true;
    for line in std::io::BufReader::new(std::fs::File::open(film.join("film.jsonl")).unwrap()).lines() {
        let frame: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let clip = frame["clip"].as_str().unwrap().to_owned();
        let n = told.entry(clip.clone()).or_default();
        let own = *n;
        *n += 1;
        stage.hear(&frame);
        let Some(&(from, to, step)) = wanted.get(&clip) else {
            continue;
        };
        if own < from || own >= to || (own - from) % step != 0 {
            continue;
        }
        stage.set(&frame);
        if std::mem::take(&mut first) {
            stage.take(&out.join("first.png"));
            // The pictures are read, and the sky lights the town from its second frame on.
            for n in 0..10 {
                stage.app.update();
                std::thread::sleep(std::time::Duration::from_millis(60));
                if n == 4 {
                    let camera = stage.camera;
                    stage.app.world_mut().entity_mut(camera).insert(AtmosphereEnvironmentMapLight {
                        intensity: 0.65,
                        size: UVec2::splat(128),
                        ..default()
                    });
                }
            }
            // And the town is in the picture only once everything that draws it has been built.
            for _ in 0..3 {
                stage.take(&out.join("first.png"));
            }
        }
        stage.take(&out.join(format!("{clip}_{own:04}.png")));
        println!("{clip} {own} after {:.1?}", start.elapsed());
    }
}
