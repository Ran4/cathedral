//! Draws the ravens of `src/city/ravens` alone, close by and in the styles of the game, without
//! the game and without a graphics card. Like `draw.rs` beside it, it goes into `examples/` for
//! as long as it is used.
//!
//! `raven OUT WIDTH HEIGHT SCENE[:STYLE]…`, where the style is `dream` or `day`

use std::{path::Path, sync::{Arc, Mutex}};

use bevy::{
    anti_alias::smaa::Smaa,
    asset::RenderAssetUsages,
    camera::{Exposure, RenderTarget, visibility::NoFrustumCulling},
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        atmosphere::ScatteringMedium,
    },
    math::{vec2, vec3},
    pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion},
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        view::{Msaa, screenshot::{Screenshot, ScreenshotCaptured}},
    },
    window::ExitCondition,
};

#[path = "../src/art_style.rs"]
mod art_style;
#[allow(dead_code)]
#[path = "../src/mesh_batch.rs"]
mod mesh_batch;
#[allow(dead_code)]
mod ravens {
    pub use super::mesh_batch::BatchScratch;
    #[path = "../../src/city/ravens/model.rs"]
    pub mod model;
    #[path = "../../src/city/ravens/plumage.rs"]
    pub mod plumage;
    pub fn bird(batch: &mut BatchScratch, pose: model::Pose, sight: model::Sight) {
        let detail = plumage::Detail::at(pose.feet.distance(sight.eye));
        model::draw(batch, pose, detail, sight);
    }
    pub fn own(batch: &mut BatchScratch, eye: bevy::prelude::Transform, body: model::OwnBody) {
        model::draw_own(batch, eye, body);
    }
}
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
use ravens::{BatchScratch, model::{OwnBody, Pose, in_own_bill}};

/// A scene: where the eye is, how wide it sees, and the birds in it.
struct Scene {
    eye: Transform,
    fov: f32,
    birds: Vec<(Pose, u8)>,
    own: Option<OwnBody>,
    coin: bool,
    rail: bool,
}

fn looks(from: Vec3, to: Vec3) -> Transform {
    Transform::from_translation(from).looking_at(to, Vec3::Y)
}

const UP: f32 = 40.0;

fn flier(at: Vec3, yaw: f32, phase: f32, glide: bool) -> Pose {
    let (sin, cos) = (phase * std::f32::consts::TAU).sin_cos();
    Pose {
        feet: at + Vec3::Y * UP,
        facing: Vec2::from_angle(yaw),
        spread: 1.0,
        beat: if glide { 0.10 } else { 0.12 + 0.72 * sin },
        drive: if glide { 0.15 } else { -cos },
        ..default()
    }
}

fn scene(name: &str) -> Scene {
    let up = Vec3::Y * UP;
    let empty = Scene { eye: Transform::IDENTITY, fov: 40.0, birds: vec![], own: None, coin: false, rail: false };
    let sits = |x: f32, yaw: f32| Pose { feet: up + vec3(x, 0.0, 0.0), facing: Vec2::from_angle(yaw), ..default() };
    let own = |spread: f32, phase: f32, effort: f32, pitch: f32| {
        let (sin, cos) = (phase * std::f32::consts::TAU).sin_cos();
        Scene {
            eye: Transform::from_translation(up + vec3(0.0, 0.42, 0.0))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.0, pitch, 0.0)),
            fov: 78.0,
            own: Some(OwnBody { spread, beat: 0.1 + sin * (0.12 + 0.75 * effort), drive: -cos * effort, peck: 0.0 }),
            ..Scene { eye: Transform::IDENTITY, fov: 78.0, birds: vec![], own: None, coin: false, rail: spread < 0.1 }
        }
    };
    match name {
        // On the rail, from the side and from before, as near as the next bird sits.
        "side" => Scene { eye: looks(up + vec3(0.05, 0.30, 1.0), up + vec3(0.02, 0.20, 0.0)), birds: vec![(sits(0.0, 0.0), 2)], rail: true, ..empty },
        "front" => Scene { eye: looks(up + vec3(0.72, 0.38, 0.5), up + vec3(0.0, 0.22, 0.0)), birds: vec![(Pose { look: -0.35, ..sits(0.0, 0.0) }, 2)], rail: true, ..empty },
        "head" => Scene { eye: looks(up + vec3(0.38, 0.42, 0.34), up + vec3(0.17, 0.34, 0.0)), birds: vec![(sits(0.0, 0.0), 2)], rail: true, ..empty },
        "back" => Scene { eye: looks(up + vec3(-0.75, 0.62, 0.55), up + vec3(-0.02, 0.20, 0.0)), birds: vec![(sits(0.0, 0.0), 2)], rail: true, ..empty },
        "calls" => Scene { eye: looks(up + vec3(0.25, 0.34, 0.95), up + vec3(0.05, 0.24, 0.0)), birds: vec![(Pose { call: 1.0, ..sits(0.0, 0.0) }, 2)], rail: true, ..empty },
        "pecks" => Scene { eye: looks(up + vec3(0.35, 0.45, 1.1), up + vec3(0.05, 0.16, 0.0)), birds: vec![(Pose { peck: 1.0, ..sits(0.0, 0.0) }, 2)], ..empty },
        // In the air.
        "glides" => Scene { eye: looks(up + vec3(-1.0, 1.0, 1.1), up + vec3(0.0, 0.22, 0.0)), birds: vec![(flier(Vec3::ZERO, 0.0, 0.0, true), 2)], fov: 30.0, ..empty },
        "under" => Scene { eye: looks(up + vec3(0.6, -1.1, 0.8), up + vec3(0.0, 0.2, 0.0)), birds: vec![(flier(Vec3::ZERO, 0.0, 0.0, true), 2)], fov: 30.0, ..empty },
        "top" => Scene { eye: looks(up + vec3(-0.30, 2.05, 0.0), up + vec3(-0.05, 0.2, 0.0)), birds: vec![(flier(Vec3::ZERO, 0.0, 0.0, true), 2)], fov: 30.0, ..empty },
        "beats" => Scene {
            eye: looks(up + vec3(0.2, 0.9, 5.2), up + vec3(0.2, 0.15, 0.0)), fov: 50.0,
            birds: (0..8).map(|n| {
                let at = vec3((n % 4) as f32 * 1.55 - 2.25, 0.75 - 1.45 * (n / 4) as f32, 0.0);
                (flier(at, 0.55, n as f32 / 8.0, false), 2)
            }).collect(),
            ..empty
        },
        "flock" => Scene {
            eye: looks(up, up + vec3(0.0, 0.1, -8.0)), fov: 78.0,
            birds: (0..9).map(|n| {
                let f = n as f32;
                let at = vec3((f * 2.1).sin() * 3.0, (f * 1.3).cos() * 1.1, -2.6 - 1.25 * f);
                let bird = flier(at, std::f32::consts::FRAC_PI_2 + 0.25 * (f * 3.1).sin(), f * 0.37, n % 4 == 0);
                (Pose { roll: 0.3 * (f * 1.7).sin(), pitch: 0.06, ..bird }, if n < 7 { 2 } else { 1 })
            }).collect(),
            own: Some(OwnBody { spread: 1.0, beat: 0.1, drive: 0.1, peck: 0.0 }), ..empty
        },
        "far" => Scene { eye: looks(up + vec3(0.0, -6.0, 36.0), up), fov: 12.0,
            birds: (0..6).map(|n| (flier(vec3(n as f32 * 2.2 - 5.5, 0.0, 0.0), 0.5 + n as f32, n as f32 * 0.17, false), (n % 2) as u8)).collect(), ..empty },
        "dead" => Scene { eye: looks(up + vec3(0.7, 1.1, 1.0), up), fov: 34.0,
            birds: vec![
                (Pose { feet: up - Vec3::Y * 0.1, facing: Vec2::X, spread: 0.5, beat: -0.1, limp: 1.0, tumble: Quat::from_rotation_x(std::f32::consts::PI - 0.25), ..default() }, 2),
            ], rail: false, ..empty },
        // With its own eyes.
        "own_sits" => own(0.0, 0.0, 0.0, -0.15),
        "own_glides" => own(1.0, 0.0, 0.0, -0.1),
        "own_up" => own(1.0, 0.25, 1.0, -0.1),
        "own_mid" => own(1.0, 0.5, 1.0, -0.1),
        "own_down" => own(1.0, 0.75, 1.0, -0.1),
        "own_coin" => Scene { coin: true, ..own(1.0, 0.0, 0.0, -0.1) },
        _ => panic!("no scene {name}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = Path::new(&args[0]);
    std::fs::create_dir_all(out).unwrap();
    let size = UVec2::new(args[1].parse().unwrap(), args[2].parse().unwrap());
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(Window::default()), exit_condition: ExitCondition::DontExit, ..default() })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    )
    .add_plugins(bevy::render::extract_resource::ExtractResourcePlugin::<dream::DreamAir>::default())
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
    let camera = app.world_mut().spawn((
        PlayerCamera,
        ArtStyle::Original,
        ArtStyle::Original.tonemapping(),
        Camera3d::default(),
        RenderTarget::Image(target.clone().into()),
        Projection::Perspective(PerspectiveProjection { near: 0.05, far: 2_500.0, ..default() }),
        AtmosphereSettings { aerial_view_lut_max_distance: 2_500.0, ..default() },
        Exposure { ev100: 12.8 },
        Msaa::Off,
        Smaa::default(),
        ScreenSpaceAmbientOcclusion::default(),
        Bloom::NATURAL,
        DistanceFog { falloff: FogFalloff::from_visibility_squared(2_000.0), color: Color::srgb(0.6, 0.66, 0.78), ..default() },
        Transform::default(),
    )).id();
    let sun = app.world_mut().spawn((
        DirectionalLight { shadow_maps_enabled: true, illuminance: 42_000.0, color: Color::srgb(1.0, 0.90, 0.78), ..default() },
        CascadeShadowConfigBuilder { first_cascade_far_bound: 4.0, maximum_distance: 60.0, ..default() }.build(),
        Transform::default(),
    )).id();
    let tops = Image::new(
        Extent3d { width: 2, height: 2, depth_or_array_layers: 1 },
        TextureDimension::D2, vec![60; 4], TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD,
    );
    let tops = app.world_mut().resource_mut::<Assets<Image>>().add(tops);
    let mut air = dream::AirUniform::default();
    air.all[0] = vec4(-660.0, -680.0, 1.0 / 1280.0, 12.0);
    air.all[1] = vec4(-12.0, 72.0, 0.9, 0.30);
    air.all[2] = vec4(25.0, 0.12, 0.04, 0.0);
    app.insert_resource(dream::DreamAir { uniform: air, tops });
    let world = app.world_mut();
    let mut wood = |r: f32, g: f32, b: f32| world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        base_color: Color::linear_rgb(r, g, b), perceptual_roughness: 0.9, ..default() });
    let (oak, pale, gold) = (wood(0.12, 0.085, 0.055), wood(0.42, 0.40, 0.36), wood(0.9, 0.6, 0.12));
    let feathers = world.resource_mut::<Assets<StandardMaterial>>().add(ravens::model::looks(false));
    let mut shape = |mesh: Mesh| world.resource_mut::<Assets<Mesh>>().add(mesh);
    let rail = shape(Cuboid::new(0.09, 0.09, 6.0).into());
    let floor = shape(Plane3d::default().mesh().size(900.0, 900.0).build());
    let coin = shape(Cylinder::new(0.013, 0.002).into());
    let batch = shape(mesh_batch::idle_batch_mesh());
    world.spawn((Mesh3d(floor), MeshMaterial3d(pale)));
    let rail = world.spawn((Mesh3d(rail), MeshMaterial3d(oak), Transform::from_xyz(0.0, UP - 0.045, 0.0))).id();
    let coin = world.spawn((Mesh3d(coin), MeshMaterial3d(gold), Transform::default())).id();
    world.spawn((Mesh3d(batch.clone()), MeshMaterial3d(feathers.clone()), NoFrustumCulling));

    let mut scratch = BatchScratch::default();
    // The first picture is taken before the light is there, so it is taken twice.
    for (n, ask) in args[3..4].iter().chain(&args[3..]).enumerate() {
        let (name, style) = ask.split_once(':').unwrap_or((ask, "day"));
        let own = scene(name);
        let world = app.world_mut();
        *world.get_mut::<Transform>(camera).unwrap() = own.eye;
        if let Projection::Perspective(lens) = world.get_mut::<Projection>(camera).unwrap().into_inner() {
            lens.fov = own.fov.to_radians();
        }
        let style = match style { "dream" => ArtStyle::Dream, "glass" => ArtStyle::StainedGlass, _ => ArtStyle::Original };
        world.entity_mut(camera).insert((style, style.tonemapping()));
        // The light of the dream after half a minute, as the game has it, and that of a clear day.
        let of_the_dream = style == ArtStyle::Dream;
        let gloss = ravens::model::looks(of_the_dream);
        *world.resource_mut::<Assets<StandardMaterial>>().get_mut(&feathers).unwrap().into_inner() = gloss;
        let (from, lux, hue, all_round) = if of_the_dream {
            (vec3(0.87, 0.18, -0.45), 20_000.0, [0.91, 0.94, 0.99], [5800.0, 8000.0, 12800.0])
        } else {
            (vec3(0.62, 0.62, 0.85), 60_000.0, [1.0, 0.92, 0.82], [2600.0, 3000.0, 3700.0])
        };
        *world.get_mut::<Transform>(sun).unwrap() = Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y);
        let mut light = world.get_mut::<DirectionalLight>(sun).unwrap();
        light.illuminance = lux;
        light.color = Color::linear_rgb(hue[0], hue[1], hue[2]);
        let [r, g, b] = all_round;
        world.insert_resource(GlobalAmbientLight { brightness: 1.0, color: Color::linear_rgb(r, g, b), ..default() });
        let along = own.eye.with_rotation(own.eye.rotation * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        *world.get_mut::<Visibility>(rail).unwrap() = if own.rail { Visibility::Visible } else { Visibility::Hidden };
        *world.get_mut::<Visibility>(coin).unwrap() = if own.coin { Visibility::Visible } else { Visibility::Hidden };
        *world.get_mut::<Transform>(coin).unwrap() = in_own_bill(along, 0.0) * Transform::from_rotation(Quat::from_rotation_y(1.2));
        let start = std::time::Instant::now();
        for (pose, _) in &own.birds {
            ravens::bird(&mut scratch, *pose, ravens::model::Sight { eye: own.eye.translation, glass: of_the_dream });
        }
        if let Some(body) = own.own {
            ravens::own(&mut scratch, along, body);
        }
        println!("{name}: {} corners, {} triangles, {:.2?}", scratch.positions.len(), scratch.indices.len() / 3, start.elapsed());
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        mesh_batch::write_batch_mesh_reusing(&mut meshes, &batch, &mut scratch);
        for k in 0..if n == 0 { 14 } else { 3 } {
            app.update();
            if n == 0 { std::thread::sleep(std::time::Duration::from_millis(60)); }
            if n == 0 && k == 5 {
                app.world_mut().entity_mut(camera).insert(AtmosphereEnvironmentMapLight { intensity: 0.65, size: UVec2::splat(128), ..default() });
            }
        }
        let taken: Arc<Mutex<Option<Image>>> = default();
        let gives = taken.clone();
        app.world_mut().spawn(Screenshot::image(target.clone())).observe(
            move |shot: On<ScreenshotCaptured>| *gives.lock().unwrap() = Some(shot.image.clone()),
        );
        let image = (0..50).find_map(|_| { app.update(); taken.lock().unwrap().take() }).expect("no picture came");
        image.try_into_dynamic().unwrap().to_rgb8().save(out.join(format!("{}.png", ask.replace(':', "_")))).unwrap();
    }
}

fn vec4(x: f32, y: f32, z: f32, w: f32) -> Vec4 {
    let _ = vec2(x, y);
    Vec4::new(x, y, z, w)
}
