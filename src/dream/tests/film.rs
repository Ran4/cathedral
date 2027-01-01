//! Writes what is seen in a dream, frame by frame, so that it can be drawn without the game and
//! without a graphics card. `scripts/dream/README.md` tells how.

use super::*;
use crate::{scene::Sun, weather::WeatherPlugin};
use bevy::{
    camera::{
        CameraProjection,
        primitives::Frustum,
        visibility::{NoFrustumCulling, VisibilitySystems},
    },
    mesh::VertexAttributeValues,
    platform::collections::{HashMap, HashSet},
    render::render_resource::encase::UniformBuffer,
};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
};

/// Every mesh once: corners of position, normal, colour and place in the picture, twelve numbers
/// to each, and then the faces.
struct Film {
    shapes: BufWriter<File>,
    frames: BufWriter<File>,
    at: usize,
    known: HashMap<AssetId<Mesh>, [usize; 3]>,
    /// What stands there, as it was last told.
    there: HashMap<u64, Value>,
    /// The sounds that have been told.
    heard: HashSet<u64>,
}

impl Film {
    fn write_shape(&mut self, mesh: &Mesh) -> [usize; 3] {
        let corners = mesh.count_vertices();
        let mut told = vec![[0., 0., 0., 0., 1., 0., 1., 1., 1., 1., 0., 0_f32]; corners];
        for (attribute, values) in mesh.attributes() {
            let first = match attribute.id {
                id if id == Mesh::ATTRIBUTE_POSITION.id => 0,
                id if id == Mesh::ATTRIBUTE_NORMAL.id => 3,
                id if id == Mesh::ATTRIBUTE_COLOR.id => 6,
                id if id == Mesh::ATTRIBUTE_UV_0.id => 10,
                _ => continue,
            };
            let mut put = |n: usize, own: &[f32]| {
                told[n][first..first + own.len()].copy_from_slice(own);
            };
            match values {
                VertexAttributeValues::Float32x2(all) => {
                    all.iter().enumerate().for_each(|(n, own)| put(n, own));
                }
                VertexAttributeValues::Float32x3(all) => {
                    all.iter().enumerate().for_each(|(n, own)| put(n, own));
                }
                VertexAttributeValues::Float32x4(all) => {
                    all.iter().enumerate().for_each(|(n, own)| put(n, own));
                }
                _ => {}
            }
        }
        let faces: Vec<u32> = mesh.indices().map_or_else(
            || (0..corners as u32).collect(),
            |all| all.iter().map(|k| k as u32).collect(),
        );
        let own = [self.at, corners, faces.len()];
        let bytes: Vec<u8> = told
            .iter()
            .flatten()
            .flat_map(|x| x.to_le_bytes())
            .chain(faces.iter().flat_map(|k| k.to_le_bytes()))
            .collect();
        self.at += bytes.len();
        self.shapes.write_all(&bytes).unwrap();
        own
    }

    /// The frame as it stands, seen from `eye`, or else with the eyes of the raven.
    fn take(&mut self, app: &mut App, clip: &str, eye: Option<Transform>) {
        let world = app.world_mut();
        let mut things = Vec::new();
        let mut there = HashMap::new();
        let mut drawn = world.query::<(
            Entity,
            &Name,
            &Mesh3d,
            &MeshMaterial3d<StandardMaterial>,
            &GlobalTransform,
            Option<&Visibility>,
        )>();
        let meshes = world.resource::<Assets<Mesh>>();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let pictures = world.resource::<AssetServer>();
        for (thing, name, mesh, material, place, shows) in drawn.iter(world) {
            let changes = name.as_str() == "The Lanthorn ravens";
            let of_the_dream = [
                "Dreamt",
                "Weather",
                "Lanthorn rose",
                "Lanthorn painted glass",
            ]
            .iter()
            .any(|own| name.starts_with(own));
            if shows == Some(&Visibility::Hidden) || !(changes || of_the_dream) {
                continue;
            }
            let Some(shape) = meshes.get(&mesh.0) else {
                continue;
            };
            let shape = match self.known.get(&mesh.0.id()) {
                Some(known) if !changes => *known,
                _ => {
                    let own = self.write_shape(shape);
                    self.known.insert(mesh.0.id(), own);
                    own
                }
            };
            let look = materials.get(&material.0).unwrap();
            let picture = look.base_color_texture.as_ref();
            let picture = picture.and_then(|picture| pictures.get_path(picture.id()));
            let own = thing.to_bits();
            let thing = json!({
                "own": own,
                "name": name.as_str(),
                "mesh": shape,
                "place": place.to_matrix().to_cols_array(),
                "colour": look.base_color.to_linear().to_f32_array(),
                "glow": look.emissive.to_f32_array(),
                "glows_through": look.emissive_texture.is_some(),
                "weight": look.emissive_exposure_weight,
                "shine": [look.perceptual_roughness, look.reflectance],
                "picture": picture.map(|path| path.to_string()),
                "unlit": look.unlit,
                "opaque": look.alpha_mode == AlphaMode::Opaque,
                "mode": format!("{:?}", look.alpha_mode),
                "bias": look.depth_bias,
            });
            if self.there.get(&own) != Some(&thing) {
                things.push(thing.clone());
            }
            there.insert(own, thing);
        }
        let gone = self.there.keys().filter(|own| !there.contains_key(*own));
        let gone: Vec<u64> = gone.copied().collect();
        self.there = there;
        // What is heard for the first time, with no one there to play it.
        let mut heard = world.query::<(Entity, &Name, &PlaybackSettings, &Transform)>();
        let sounds: Vec<Value> = heard
            .iter(world)
            .filter(|(own, ..)| self.heard.insert(own.to_bits()))
            .filter_map(|(_, name, plays, at)| {
                Some(json!({
                    "name": name.strip_prefix("Dreamt sound: ")?,
                    "at": at.translation.to_array(),
                    "loud": plays.volume.to_linear(),
                    "pace": plays.speed,
                    "scale": plays.spatial_scale?.0.x,
                }))
            })
            .collect();
        let mut sun = world.query_filtered::<(&Transform, &DirectionalLight), With<Sun>>();
        let (sun, light) = sun.single(world).unwrap();
        let sun = json!({
            "place": sun.to_matrix().to_cols_array(),
            "lux": light.illuminance,
            "colour": light.color.to_linear().to_f32_array(),
        });
        let mut camera =
            world.query_filtered::<(&GlobalTransform, &DistanceFog), With<PlayerCamera>>();
        let (own, haze) = camera.single(world).unwrap();
        let eye = eye.map_or(own.to_matrix(), |eye| eye.to_matrix());
        let ambient = world.resource::<GlobalAmbientLight>();
        let dream = world.resource::<Dream>();
        let mut air = UniformBuffer::new(Vec::<u8>::new());
        let uniform = &world.resource::<DreamAir>().uniform;
        air.write(uniform).unwrap();
        let air: Vec<f32> = air
            .into_inner()
            .chunks_exact(4)
            .map(|four| f32::from_le_bytes(four.try_into().unwrap()))
            .collect();
        let night = dream.night.as_deref().unwrap();
        let frame: Value = json!({
            "clip": clip,
            "seconds": night.time,
            "stage": format!("{:?}", night.stage),
            "eye": eye.to_cols_array(),
            "cover": dream.cover(),
            "sun": sun,
            "ambient": [ambient.brightness, ambient.color.to_linear().to_f32_array()],
            "clear": world.resource::<ClearColor>().to_linear().to_f32_array(),
            "haze": haze.color.to_linear().to_f32_array(),
            "sight": world.resource::<SmoothedWeather>().visibility_m,
            "air": air,
            "gone": gone,
            "wind": sounds::blows(&night.raven, night.stage),
            "sounds": sounds,
            "things": things,
        });
        writeln!(self.frames, "{frame}").unwrap();
    }
}

fn see_as_wide_as_the_lens(
    mut cameras: Query<(&Projection, &GlobalTransform, &mut Frustum), With<PlayerCamera>>,
) {
    for (lens, at, mut sees) in &mut cameras {
        if let Projection::Perspective(lens) = lens {
            *sees = lens.compute_frustum(at);
        }
    }
}

/// A step of the dream until the next picture is taken.
fn on(app: &mut App, steps: usize) {
    for _ in 0..steps {
        app.update();
    }
}

fn now(app: &App) -> &Night {
    app.world().resource::<Dream>().night.as_deref().unwrap()
}

/// `DREAM_FILM` is a directory that is there.
#[test]
#[ignore = "writes some hundred megabytes where DREAM_FILM says"]
fn write_the_film() {
    let out = PathBuf::from(std::env::var_os("DREAM_FILM").expect("DREAM_FILM says where"));
    let mut app = town_with(true, |app| {
        app.add_plugins(WeatherPlugin::new(default()))
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<ClearColor>()
            .add_systems(
                PostUpdate,
                see_as_wide_as_the_lens.in_set(VisibilitySystems::UpdateFrusta),
            );
        crate::city::ravens::install(app);
        crate::city::cathedral::install(app);
    });
    app.world_mut()
        .spawn((Sun, DirectionalLight::default(), Transform::default()));
    let camera = app
        .world_mut()
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(app.world())
        .unwrap();
    app.world_mut().entity_mut(camera).insert((
        DistanceFog::default(),
        Frustum::default(),
        NoFrustumCulling,
    ));
    let mut film = Film {
        shapes: BufWriter::new(File::create(out.join("film.bin")).unwrap()),
        frames: BufWriter::new(File::create(out.join("film.jsonl")).unwrap()),
        at: 0,
        known: default(),
        there: default(),
        heard: default(),
    };
    // A picture for so many steps of the dream. DREAM_STEPS=2 makes it fifteen in a second.
    let steps = std::env::var("DREAM_STEPS").map_or(3, |steps| steps.parse().unwrap());
    let own = steps as f32 * STEP.as_secs_f32();
    let begin = |app: &mut App, goal: Option<Goal>| {
        app.world_mut().write_message(FallAsleep);
        app.update();
        if let Some(goal) = goal {
            app.world_mut().write_message(DreamPoke::Fly(goal));
        }
        while matches!(now(app).stage, Stage::Dark(_)) {
            app.update();
        }
    };
    let end = |app: &mut App| {
        let mut dream = app.world_mut().resource_mut::<Dream>();
        dream.night.as_deref_mut().unwrap().stage = Stage::Ends(Woke::Called, CALLED_S);
        on(app, 40);
        assert!(app.world().resource::<Dream>().night.is_none());
    };

    // Off the rail and out over the town, past the window and round the cathedral.
    begin(&mut app, None);
    let church = now(&app).church;
    let window = now(&app).window.feet;
    let tops = app.world().resource::<DreamAir>().tops.clone();
    let tops = app.world().resource::<Assets<Image>>().get(&tops).unwrap();
    std::fs::write(out.join("tops.bin"), tops.data.as_ref().unwrap()).unwrap();
    for _ in 0..36 / steps {
        on(&mut app, steps);
        film.take(&mut app, "sits", None);
    }
    for goal in [
        vec3(-20.0, church + 44.0, 190.0),
        vec3(-170.0, church + 26.0, 120.0),
        vec3(-210.0, church + 20.0, -120.0),
        window + vec3(30.0, 22.0, 60.0),
        window + vec3(14.0, 6.0, 8.0),
    ] {
        app.world_mut()
            .write_message(DreamPoke::Fly(Goal::To(goal)));
        let mut gone = 0;
        while now(&app).raven.at.distance(goal) > 16.0 && gone < 900 {
            on(&mut app, steps);
            gone += steps;
            film.take(&mut app, "flies", None);
        }
    }
    end(&mut app);

    // High over the dome: down without a beat, up again on the speed, and along the roofs.
    begin(&mut app, None);
    let up = church + 92.0;
    app.world_mut().write_message(DreamPoke::Put {
        at: vec3(-58.0, up, 118.0),
        yaw: 0.0,
        pitch: -10.0,
    });
    for (goal, near) in [
        (vec3(-30.0, church + 52.0, 40.0), 14.0),
        (vec3(-24.0, church + 78.0, -24.0), 12.0),
        (vec3(-40.0, church + 46.0, -110.0), 16.0),
        (vec3(-120.0, church + 24.0, -150.0), 16.0),
    ] {
        app.world_mut()
            .write_message(DreamPoke::Fly(Goal::To(goal)));
        let mut gone = 0;
        while now(&app).raven.at.distance(goal) > near && gone < 450 {
            on(&mut app, steps);
            gone += steps;
            film.take(&mut app, "dives", None);
        }
    }
    end(&mut app);

    // The tower, both as the raven sees it and from the square before the church.
    begin(&mut app, Some(Goal::Shores));
    let square = Transform::from_xyz(6.0, church + 12.0, 139.0)
        .looking_at(vec3(28.0, church + 30.5, 80.0), Vec3::Y);
    let mut since = 0.0;
    while since < 15.0 {
        on(&mut app, steps);
        film.take(&mut app, "shores", None);
        if now(&app).tower.shores_left() <= 1 {
            film.take(&mut app, "falls", Some(square));
            since += if now(&app).tower.has_fallen() {
                own
            } else {
                0.0
            };
        }
    }
    end(&mut app);

    // What glimmers near by, and home to the nest with it.
    begin(&mut app, Some(Goal::Nest));
    for _ in 0..1500 / steps {
        on(&mut app, steps);
        film.take(&mut app, "steals", None);
        let laid = now(&app).hoard.things[0].place == Place::Nest;
        if laid && now(&app).leans < 0.05 {
            break;
        }
    }
    end(&mut app);

    // Home to the window that is lit.
    begin(&mut app, Some(Goal::Window));
    for _ in 0..1350 / steps {
        on(&mut app, steps);
        if app.world().resource::<Dream>().night.is_none() {
            break;
        }
        film.take(&mut app, "home", None);
    }
    if app.world().resource::<Dream>().night.is_some() {
        end(&mut app);
    }

    // With the flock, and into the glass.
    begin(&mut app, Some(Goal::Flock));
    while app.world().resource::<Dream>().night.is_some() {
        on(&mut app, steps);
        let Some(night) = app.world().resource::<Dream>().night.as_deref() else {
            break;
        };
        let left = night.flock.length() - night.flock.tail();
        let clip = if left < 260.0 { "glass" } else { "flock" };
        film.take(&mut app, clip, None);
    }
}
