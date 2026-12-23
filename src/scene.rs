//! Procedural architecture for the cathedral interior.
//!
//! Bevy units are metres. The west entrance is at positive Z and the high altar
//! is at negative Z, so the controller can spawn at Z=60 looking down -Z.

pub(crate) mod nave;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    light::{
        Atmosphere, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        atmosphere::ScatteringMedium, light_consts::lux,
    },
    mesh::{Indices, MeshBuilder, PrimitiveTopology},
    prelude::*,
};

use crate::{
    controller::{CollisionWorld, PlayerCamera},
    materials::{FLOOR_TEXTURE_SPAN_METERS, load_repeating_texture},
    weather::WeatherRoseWindow,
};

pub struct CathedralPlugin;

/// The one directional key light. Marked so the world clock can rotate it and
/// set its strength as the day passes (`smart_actors::clock`); without the smart
/// actors it keeps the fixed late-afternoon pose spawned in `build_lighting`.
#[derive(Component)]
pub struct Sun;

impl Plugin for CathedralPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<crate::smart_actors::saving::WorldLoaded>()
            .init_resource::<nave::NaveRite>()
            .add_systems(Startup, (build_cathedral, build_daylight_atmosphere))
            .add_systems(
                Update,
                (
                    nave::follow_clock,
                    add_fog_to_new_cameras,
                    gate_interior_shadow_lights,
                ),
            );
    }
}

/// Interior shadow caster, gated by player distance.
///
/// Every shadow-casting light renders its shadow views each frame no matter
/// how far away it is (the camera has no far plane, so the light volume is
/// always "in frustum"): the cathedral's 2 spot + 3 point casters cost 20
/// auxiliary render-graph views ≈ 5 ms of render-thread CPU per frame, paid
/// even at the far end of the city. Shadows only read when the interior is
/// on screen, so switch them off beyond a per-light distance (small hysteresis
/// so the boundary never flickers).
///
/// **Each light keeps its own gate.** Flipping all five together on the union
/// of their distances was tried on 2026-08-09, on the theory that the shadow
/// atlas' texture descriptor changes shape with the caster count and that
/// crossing the gates one at a time therefore reallocates it up to five times
/// per approach. That is true, and it is still much the cheaper side of the
/// trade: the union leaves all five casting — twenty auxiliary shadow views —
/// across the whole 175–250 m shell around the cathedral, which is where the
/// player spends most of their time. Measured over the standard route it cost
/// **+4 ms on the median frame** and took frames over budget from 13% to 24%,
/// while a run with `CATHEDRAL_NO_SHADOWS=1` showed the two revisions
/// identical — so all of it was this. The reallocations are rare and the shell
/// is not; per-light gates win.
#[derive(Component)]
struct InteriorShadowLight {
    enable_within_m: f32,
}

/// How much further than [`InteriorShadowLight::enable_within_m`] the player has
/// to retreat before a light stops casting again. Small on purpose: every metre
/// of it is a metre of the expensive shell above.
const INTERIOR_SHADOW_HYSTERESIS_M: f32 = 15.0;

fn gate_interior_shadow_lights(
    cameras: Query<&GlobalTransform, With<PlayerCamera>>,
    mut spots: Query<(&InteriorShadowLight, &GlobalTransform, &mut SpotLight)>,
    mut points: Query<(&InteriorShadowLight, &GlobalTransform, &mut PointLight)>,
) {
    if shadows_disabled() {
        // The ablation lever spawned these dark; re-enabling them on approach
        // would quietly put the interior's twenty shadow views back into a run
        // whose whole purpose is to be without them.
        return;
    }
    let Ok(camera) = cameras.single() else { return };
    let camera_position = camera.translation();

    let gate = |gate: &InteriorShadowLight, transform: &GlobalTransform, enabled: bool| {
        let distance = transform.translation().distance(camera_position);
        let threshold = gate.enable_within_m + if enabled { INTERIOR_SHADOW_HYSTERESIS_M } else { 0.0 };
        distance < threshold
    };
    // Only ever written when it differs, so the steady state leaves the lights
    // alone and never touches the atlas descriptor.
    for (light_gate, transform, mut light) in &mut spots {
        let next = gate(light_gate, transform, light.shadow_maps_enabled);
        if light.shadow_maps_enabled != next {
            light.shadow_maps_enabled = next;
        }
    }
    for (light_gate, transform, mut light) in &mut points {
        let next = gate(light_gate, transform, light.shadow_maps_enabled);
        if light.shadow_maps_enabled != next {
            light.shadow_maps_enabled = next;
        }
    }
}

/// Adds a physical Earth atmosphere. Besides drawing the sky, this lets the
/// camera's generated environment map provide soft skylight in shadowed lanes.
fn build_daylight_atmosphere(
    mut commands: Commands,
    mut scattering_media: ResMut<Assets<ScatteringMedium>>,
) {
    let earth = scattering_media.add(ScatteringMedium::earth(128, 128));
    commands.spawn((
        Name::new("Mediterranean daylight atmosphere"),
        Atmosphere::earth(earth),
    ));
}

/// Every mesh and light of the church. The private terrain trial lifts them as
/// one, along with the solids.
#[derive(Component)]
struct Fabric;

#[derive(Clone)]
struct CathedralMeshes {
    cube: Handle<Mesh>,
    floor: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    sphere: Handle<Mesh>,
    crown: nave::CrownMeshes,
    pane: Handle<Mesh>,
    rose_disc: Handle<Mesh>,
    nave_arch: Handle<Mesh>,
    arcade_arch: Handle<Mesh>,
    chapel_arch: Handle<Mesh>,
    crossing_arch: Handle<Mesh>,
    rose_ring: Handle<Mesh>,
    drum_ring: Handle<Mesh>,
    dome: Handle<Mesh>,
}

#[derive(Clone)]
struct CathedralMaterials {
    floor: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    pale_stone: Handle<StandardMaterial>,
    dark_stone: Handle<StandardMaterial>,
    marble_light: Handle<StandardMaterial>,
    marble_dark: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    bronze: Handle<StandardMaterial>,
    rose: Handle<StandardMaterial>,
    blue_glass: Handle<StandardMaterial>,
    amber_glass: Handle<StandardMaterial>,
    red_glass: Handle<StandardMaterial>,
    wax: Handle<StandardMaterial>,
    candle: Handle<StandardMaterial>,
    apse_mosaic: Handle<StandardMaterial>,
}

fn build_cathedral(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut collision_world: ResMut<CollisionWorld>,
    weather_rose: Option<ResMut<WeatherRoseWindow>>,
    trial: Option<Res<crate::city::terrain_trial::View>>,
) {
    // Modest flat fill: the atmosphere environment map carries most sky light,
    // and SSAO needs crevices it can actually darken — a strong constant term
    // (this was 300 lux pre-SSAO) fills every reveal and alley mouth back in.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.58, 0.66, 0.72),
        brightness: 110.0,
        ..default()
    });

    let mesh = create_meshes(&mut meshes);
    let material = create_materials(&asset_server, &mut materials);
    if let Some(mut weather_rose) = weather_rose {
        weather_rose.handle = Some(material.rose.clone());
        weather_rose.baseline_emissive = materials
            .get(&material.rose)
            .map_or(LinearRgba::BLACK, |rose| rose.emissive);
    }

    let solids = collision_world.trial_count();
    build_floor(&mut commands, &mesh, &material, &mut collision_world);
    build_outer_shell(&mut commands, &mesh, &material, &mut collision_world);
    build_nave(&mut commands, &mesh, &material, &mut collision_world);
    build_side_aisles_and_chapels(&mut commands, &mesh, &material, &mut collision_world);
    build_crossing_and_dome(&mut commands, &mesh, &material, &mut collision_world);
    build_apse_and_altar(&mut commands, &mesh, &material, &mut collision_world);
    build_west_end(&mut commands, &mesh, &material, &mut collision_world);
    build_lighting(&mut commands, &mesh, &material);
    if let Some(view) = trial {
        build_threshold(&mut commands, &mesh, &material);
        let lift = view.church();
        collision_world.trial_lift(solids, lift);
        // Queued behind the spawns above. A light keeps the direction it was
        // aimed in, so its target rises with it.
        commands.queue(move |world: &mut World| {
            let mut fabric = world.query_filtered::<&mut Transform, With<Fabric>>();
            for mut pose in fabric.iter_mut(world) {
                pose.translation.y += lift;
            }
        });
    }
}

fn create_meshes(meshes: &mut Assets<Mesh>) -> CathedralMeshes {
    let half_arch = |inner: f32, outer: f32, major_resolution: usize| {
        Torus::new(inner, outer)
            .mesh()
            .major_resolution(major_resolution)
            .minor_resolution(8)
            .angle_range(0.0..=PI)
            .build()
    };

    CathedralMeshes {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        floor: meshes.add(cathedral_floor_mesh()),
        cylinder: meshes.add(Cylinder::new(1.0, 1.0)),
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(24, 16)),
        crown: nave::CrownMeshes::new(meshes),
        pane: meshes.add(Rectangle::new(1.0, 1.0)),
        rose_disc: meshes.add(Circle::new(1.0).mesh().resolution(64)),
        nave_arch: meshes.add(half_arch(11.45, 12.75, 32)),
        arcade_arch: meshes.add(half_arch(6.65, 7.75, 24)),
        chapel_arch: meshes.add(half_arch(3.35, 4.15, 20)),
        crossing_arch: meshes.add(half_arch(13.7, 15.25, 32)),
        rose_ring: meshes.add(Torus::new(6.8, 7.55).mesh().major_resolution(48).build()),
        drum_ring: meshes.add(
            Torus::new(21.9, 23.0)
                .mesh()
                .major_resolution(64)
                .minor_resolution(8)
                .build(),
        ),
        dome: meshes.add(hemisphere_mesh(22.5, 25.0, 64, 20)),
    }
}

fn create_materials(
    asset_server: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
) -> CathedralMaterials {
    let limestone = crate::city::cathedral::limestone(asset_server);
    let floor_texture = load_repeating_texture(asset_server, "textures/cathedral_floor.png");
    let rose_texture = asset_server.load("textures/rose_window.png");

    CathedralMaterials {
        floor: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(floor_texture),
            // Worn by feet, and under a roof: the environment map knows of no roof and
            // would lay the blue of the sky on anything smoother.
            perceptual_roughness: 0.86,
            reflectance: 0.12,
            ..default()
        }),
        // The stone of the front, inside and out.
        stone: materials.add(limestone.clone()),
        pale_stone: materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.76, 0.71, 0.63),
            ..limestone
        }),
        dark_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.19, 0.17, 0.16),
            perceptual_roughness: 0.84,
            // Also used on the dome shell, which must be visible from below.
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        marble_light: materials.add(StandardMaterial {
            base_color: Color::srgb(0.70, 0.66, 0.59),
            perceptual_roughness: 0.7,
            reflectance: 0.16,
            ..default()
        }),
        marble_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.105, 0.10),
            perceptual_roughness: 0.62,
            reflectance: 0.2,
            ..default()
        }),
        wood: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.055, 0.024),
            perceptual_roughness: 0.43,
            reflectance: 0.28,
            ..default()
        }),
        gold: materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.47, 0.10),
            metallic: 0.92,
            perceptual_roughness: 0.25,
            reflectance: 0.78,
            ..default()
        }),
        bronze: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.095, 0.045),
            metallic: 0.86,
            perceptual_roughness: 0.42,
            ..default()
        }),
        rose: materials.add(StandardMaterial {
            base_color_texture: Some(rose_texture.clone()),
            emissive_texture: Some(rose_texture),
            emissive: LinearRgba::rgb(2.8, 2.4, 2.0),
            emissive_exposure_weight: 0.35,
            perceptual_roughness: 0.24,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        blue_glass: glass_material(
            materials,
            Color::srgba(0.09, 0.28, 0.58, 0.84),
            LinearRgba::rgb(0.15, 0.55, 2.4),
        ),
        amber_glass: glass_material(
            materials,
            Color::srgba(0.76, 0.30, 0.055, 0.84),
            LinearRgba::rgb(2.5, 0.72, 0.11),
        ),
        red_glass: glass_material(
            materials,
            Color::srgba(0.48, 0.035, 0.045, 0.84),
            LinearRgba::rgb(2.3, 0.13, 0.10),
        ),
        wax: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.88, 0.65),
            perceptual_roughness: 0.7,
            ..default()
        }),
        candle: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.55, 0.15),
            emissive: LinearRgba::rgb(15.0, 4.0, 0.45),
            perceptual_roughness: 0.2,
            ..default()
        }),
        apse_mosaic: materials.add(StandardMaterial {
            base_color: Color::srgb(0.075, 0.18, 0.28),
            emissive: LinearRgba::rgb(0.03, 0.12, 0.23),
            metallic: 0.16,
            perceptual_roughness: 0.36,
            ..default()
        }),
    }
}

fn glass_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
    emissive: LinearRgba,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        emissive,
        emissive_exposure_weight: 0.35,
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.18,
        reflectance: 0.66,
        double_sided: true,
        cull_mode: None,
        ..default()
    })
}

fn build_floor(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    // Solid backing prevents light leaks beneath a single, world-UV-mapped top
    // surface. The transept backing is split into wings so no coplanar faces
    // overlap and shimmer below the textured surface.
    spawn_box(
        commands,
        mesh,
        &material.marble_light,
        Vec3::new(0.0, -0.36, -10.0),
        Vec3::new(90.0, 0.7, 180.0),
        Quat::IDENTITY,
    );
    for x in [-56.5, 56.5] {
        spawn_box(
            commands,
            mesh,
            &material.marble_light,
            Vec3::new(x, -0.36, -23.0),
            Vec3::new(23.0, 0.7, 31.0),
            Quat::IDENTITY,
        );
    }
    spawn_mesh(commands, &mesh.floor, &material.floor, Transform::IDENTITY);
    collision_world.add_box(Vec3::new(-45.0, -1.0, -105.0), Vec3::new(45.0, 0.0, 80.0));
    collision_world.add_box(Vec3::new(-68.0, -1.0, -39.0), Vec3::new(68.0, 0.0, -7.0));

    // A dark processional runner broken by pale diamonds gives the long nave a
    // readable axis and catches the low, warm lighting.
    spawn_box(
        commands,
        mesh,
        &material.marble_dark,
        Vec3::new(0.0, 0.025, 9.0),
        Vec3::new(7.6, 0.05, 137.0),
        Quat::IDENTITY,
    );
    for z in (-72..=72).step_by(16) {
        spawn_box(
            commands,
            mesh,
            &material.marble_light,
            Vec3::new(0.0, 0.058, z as f32),
            Vec3::new(4.2, 0.04, 4.2),
            Quat::from_rotation_y(FRAC_PI_2 / 2.0),
        );
    }

    // Radial compass below the dome.
    spawn_cylinder(
        commands,
        mesh,
        &material.marble_dark,
        Vec3::new(0.0, 0.055, -23.0),
        10.2,
        0.07,
    );
    spawn_cylinder(
        commands,
        mesh,
        &material.marble_light,
        Vec3::new(0.0, 0.10, -23.0),
        7.7,
        0.06,
    );
    spawn_cylinder(
        commands,
        mesh,
        &material.gold,
        Vec3::new(0.0, 0.14, -23.0),
        2.0,
        0.065,
    );
    for i in 0..12 {
        let angle = i as f32 * TAU / 12.0;
        spawn_box(
            commands,
            mesh,
            &material.marble_dark,
            Vec3::new(angle.sin() * 5.0, 0.145, -23.0 + angle.cos() * 5.0),
            Vec3::new(0.35, 0.055, 7.2),
            Quat::from_rotation_y(angle),
        );
    }
}

fn build_outer_shell(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    // The two runs of outer aisle wall as (centre, length) in Z: the nave from
    // the transept's north line up to the west front, the choir from the apse
    // down to the transept's south line. The transept crosses the aisle at
    // z=-39 and z=-7 — the lines its end walls, the walls that tie them back to
    // the aisle, and the crossing piers all stand on — so the split has to land
    // on exactly those two. A span stopping short of one opens an 18 m tall
    // hole in the outer shell that the player walks straight out through; a span
    // running past one leaves a stub of aisle wall standing inside the transept
    // arch. The wall box, its collider and the cornice that caps it all read
    // this single pair, so they can no longer drift apart from each other.
    const AISLE_WALL_SPANS: [(f32, f32); 2] = [(35.5, 85.0), (-67.5, 57.0)];

    for side in [-1.0, 1.0] {
        for (center_z, length) in AISLE_WALL_SPANS {
            spawn_box(
                commands,
                mesh,
                &material.stone,
                // The outer half metre is cut in city/cathedral/body.rs.
                Vec3::new(side * 43.7, 9.0, center_z),
                Vec3::new(1.4, 18.0, length),
                Quat::IDENTITY,
            );
            collision_world.add_box(
                Vec3::new(side * 44.0 - 1.0, 0.0, center_z - length * 0.5),
                Vec3::new(side * 44.0 + 1.0, 18.0, center_z + length * 0.5),
            );
        }

        // Transept end walls.
        spawn_box(
            commands,
            mesh,
            &material.stone,
            // As along the aisles, the outer face is cut in city/cathedral.
            Vec3::new(side * 66.7, 11.0, -23.0),
            Vec3::new(1.4, 22.0, 32.0),
            Quat::IDENTITY,
        );
        collision_world.add_box(
            Vec3::new(side * 67.0 - 1.0, 0.0, -39.0),
            Vec3::new(side * 67.0 + 1.0, 22.0, -7.0),
        );
    }

    for z in [-39.0_f32, -7.0] {
        for side in [-1.0, 1.0] {
            let inner_x = side * 44.0;
            let outer_x = side * 67.0;
            spawn_box(
                commands,
                mesh,
                &material.stone,
                Vec3::new(side * 55.5, 9.0, z - (z + 23.0).signum() * 0.3),
                Vec3::new(23.0, 18.0, 1.4),
                Quat::IDENTITY,
            );
            collision_world.add_box(
                Vec3::new(inner_x.min(outer_x), 0.0, z - 1.0),
                Vec3::new(inner_x.max(outer_x), 18.0, z + 1.0),
            );
        }
    }

    // Heavy cornices visually cap the lower side aisles.
    for side in [-1.0, 1.0] {
        for (center_z, length) in AISLE_WALL_SPANS {
            spawn_box(
                commands,
                mesh,
                &material.pale_stone,
                Vec3::new(side * 42.7, 17.1, center_z),
                Vec3::new(3.5, 1.0, length),
                Quat::IDENTITY,
            );
        }
    }
}

fn build_nave(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    const WEST_BAYS: [f32; 6] = [72.0, 56.0, 40.0, 24.0, 8.0, -8.0];
    const CHOIR_BAYS: [f32; 4] = [-38.0, -54.0, -70.0, -82.0];

    for z in WEST_BAYS.into_iter().chain(CHOIR_BAYS) {
        for side in [-1.0, 1.0] {
            let x = side * 13.0;
            spawn_compound_column(commands, mesh, material, Vec3::new(x, 0.0, z), 1.0, 16.0);
            collision_world.add_box(
                Vec3::new(x - 1.35, 0.0, z - 1.35),
                Vec3::new(x + 1.35, 16.3, z + 1.35),
            );
        }

        // Transverse arches create the powerful repeated ribs visible along the
        // central vista.
        spawn_mesh(
            commands,
            &mesh.nave_arch,
            &material.pale_stone,
            Transform::from_xyz(0.0, 16.0, z).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        );
        spawn_box(
            commands,
            mesh,
            &material.pale_stone,
            Vec3::new(0.0, 29.0, z),
            Vec3::new(28.5, 0.55, 0.75),
            Quat::IDENTITY,
        );
    }

    // Longitudinal arcades between the major piers.
    for pair in WEST_BAYS.windows(2).chain(CHOIR_BAYS.windows(2)) {
        let midpoint = (pair[0] + pair[1]) * 0.5;
        for side in [-1.0, 1.0] {
            spawn_mesh(
                commands,
                &mesh.arcade_arch,
                &material.pale_stone,
                Transform::from_xyz(side * 13.0, 16.0, midpoint).with_rotation(
                    Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2),
                ),
            );
            // Clerestory backing and a slender divider above each arcade.
            spawn_box(
                commands,
                mesh,
                &material.stone,
                Vec3::new(side * 13.7, 24.0, midpoint),
                Vec3::new(1.2, 10.5, 14.5),
                Quat::IDENTITY,
            );
            spawn_cylinder(
                commands,
                mesh,
                &material.pale_stone,
                Vec3::new(side * 12.95, 24.0, midpoint),
                0.35,
                7.8,
            );
        }
    }

    // Faceted stone panels approximate a high barrel vault. Each segment is a
    // reusable cuboid, so the ceiling remains inexpensive despite its scale.
    for (start, end) in [(80.0, -16.0), (-30.0, -88.0)] {
        let mut z = start - 8.0;
        while z > end {
            // The first length stops at the inner face of the west wall.
            let (middle, length) = if z == 72.0 { (70.8, 13.2) } else { (z, 15.7) };
            for segment in 0..10 {
                let theta = (segment as f32 + 0.5) * PI / 10.0;
                let radius = 12.8;
                let p = Vec3::new(radius * theta.cos(), 16.0 + radius * theta.sin(), middle);
                spawn_box(
                    commands,
                    mesh,
                    &material.stone,
                    p,
                    Vec3::new(4.15, 0.34, length),
                    Quat::from_rotation_z(theta - FRAC_PI_2),
                );
            }
            z -= 16.0;
        }
    }

    // A second, slimmer order of columns adds the layered Baroque complexity of
    // the reference rather than leaving the structural piers as plain cylinders.
    for z in [64.0, 48.0, 32.0, 16.0, 0.0, -46.0, -62.0, -76.0] {
        for side in [-1.0, 1.0] {
            spawn_compound_column(
                commands,
                mesh,
                material,
                Vec3::new(side * 16.0, 0.0, z),
                0.52,
                12.2,
            );
        }
    }
}

fn build_side_aisles_and_chapels(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    // Low aisle ceilings and transverse ribs emphasize the vertical jump into
    // the nave and hide the outer wall tops from ground level.
    for side in [-1.0, 1.0] {
        spawn_box(
            commands,
            mesh,
            &material.dark_stone,
            Vec3::new(side * 28.3, 17.5, 32.0),
            Vec3::new(29.5, 0.55, 88.0),
            Quat::IDENTITY,
        );
        spawn_box(
            commands,
            mesh,
            &material.dark_stone,
            Vec3::new(side * 28.3, 17.5, -69.0),
            Vec3::new(29.5, 0.55, 54.0),
            Quat::IDENTITY,
        );

        for z in [72.0, 56.0, 40.0, 24.0, 8.0, -8.0, -40.0, -56.0, -72.0] {
            spawn_box(
                commands,
                mesh,
                &material.pale_stone,
                Vec3::new(side * 28.5, 16.9, z),
                Vec3::new(30.0, 0.65, 0.8),
                Quat::IDENTITY,
            );
        }
    }

    let chapel_z = [60.0, 36.0, 12.0, -50.0, -74.0];
    for (index, z) in chapel_z.into_iter().enumerate() {
        for side in [-1.0, 1.0] {
            let x = side * 42.85;
            let rotation = if side > 0.0 {
                Quat::from_rotation_y(-FRAC_PI_2)
            } else {
                Quat::from_rotation_y(FRAC_PI_2)
            };
            let glass = if (index + (side > 0.0) as usize).is_multiple_of(3) {
                &material.blue_glass
            } else if index % 2 == 0 {
                &material.amber_glass
            } else {
                &material.red_glass
            };

            spawn_mesh(
                commands,
                &mesh.pane,
                glass,
                Transform::from_xyz(x - side * 0.06, 10.4, z)
                    .with_rotation(rotation)
                    .with_scale(Vec3::new(5.3, 10.0, 1.0)),
            );
            spawn_mesh(
                commands,
                &mesh.chapel_arch,
                &material.pale_stone,
                Transform::from_xyz(x - side * 0.25, 7.0, z).with_rotation(
                    Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2),
                ),
            );

            // Small chapel altar, reredos, and gilded devotional figure.
            spawn_box(
                commands,
                mesh,
                &material.marble_dark,
                Vec3::new(side * 38.8, 0.55, z),
                Vec3::new(3.2, 1.1, 5.2),
                Quat::IDENTITY,
            );
            collision_world.add_box(
                Vec3::new(side * 38.8 - 1.6, 0.0, z - 2.6),
                Vec3::new(side * 38.8 + 1.6, 1.1, z + 2.6),
            );
            spawn_box(
                commands,
                mesh,
                &material.gold,
                Vec3::new(side * 39.3, 4.3, z),
                Vec3::new(0.35, 6.2, 3.1),
                Quat::IDENTITY,
            );
            spawn_cylinder(
                commands,
                mesh,
                &material.gold,
                Vec3::new(side * 38.8, 3.1, z),
                0.42,
                3.0,
            );
            spawn_mesh(
                commands,
                &mesh.sphere,
                &material.gold,
                Transform::from_xyz(side * 38.8, 5.0, z).with_scale(Vec3::splat(0.62)),
            );
        }
    }

    // Paired outer-wall pilasters make the chapels feel recessed rather than
    // pasted onto a featureless wall.
    for z in [76.0, 52.0, 28.0, 4.0, -38.0, -62.0, -86.0] {
        for side in [-1.0, 1.0] {
            spawn_compound_column(
                commands,
                mesh,
                material,
                Vec3::new(side * 41.8, 0.0, z),
                0.48,
                13.2,
            );
        }
    }
}

fn build_crossing_and_dome(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    const CENTER_Z: f32 = -23.0;

    // Four oversized crossing piers carry the drum and provide an unmistakable
    // transition from nave to transept.
    for x in [-16.0, 16.0] {
        for z in [-39.0, -7.0] {
            spawn_box(
                commands,
                mesh,
                &material.stone,
                Vec3::new(x, 10.0, z),
                Vec3::new(4.2, 20.0, 4.2),
                Quat::IDENTITY,
            );
            spawn_compound_column(commands, mesh, material, Vec3::new(x, 0.0, z), 1.45, 20.0);
            collision_world.add_box(
                Vec3::new(x - 2.2, 0.0, z - 2.2),
                Vec3::new(x + 2.2, 20.5, z + 2.2),
            );
        }
    }

    for z in [-39.0, -7.0] {
        spawn_mesh(
            commands,
            &mesh.crossing_arch,
            &material.pale_stone,
            Transform::from_xyz(0.0, 20.0, z).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        );
    }
    for x in [-16.0, 16.0] {
        spawn_mesh(
            commands,
            &mesh.crossing_arch,
            &material.pale_stone,
            Transform::from_xyz(x, 20.0, CENTER_Z).with_rotation(
                Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2),
            ),
        );
    }

    // Repeated wall pieces leave deep dark seams around the drum, creating the
    // impression of a ring of windows without requiring boolean mesh cuts.
    let drum_segments = 20;
    for i in 0..drum_segments {
        let angle = i as f32 * TAU / drum_segments as f32;
        let radial = Vec3::new(angle.cos(), 0.0, angle.sin());
        let position = Vec3::new(0.0, 34.0, CENTER_Z) + radial * 22.25;
        spawn_box(
            commands,
            mesh,
            &material.stone,
            position,
            Vec3::new(5.8, 9.0, 1.25),
            Quat::from_rotation_y(-angle + FRAC_PI_2),
        );
        spawn_cylinder(
            commands,
            mesh,
            &material.pale_stone,
            Vec3::new(0.0, 34.0, CENTER_Z) + radial * 21.45,
            0.42,
            9.4,
        );

        if i % 2 == 0 {
            spawn_mesh(
                commands,
                &mesh.pane,
                if i % 4 == 0 {
                    &material.blue_glass
                } else {
                    &material.amber_glass
                },
                Transform::from_translation(Vec3::new(0.0, 34.3, CENTER_Z) + radial * 21.58)
                    .with_rotation(Quat::from_rotation_y(-angle + FRAC_PI_2))
                    .with_scale(Vec3::new(3.2, 5.8, 1.0)),
            );
        }
    }

    for y in [29.3, 38.9] {
        spawn_mesh(
            commands,
            &mesh.drum_ring,
            &material.pale_stone,
            Transform::from_xyz(0.0, y, CENTER_Z),
        );
    }

    // The dome shell is a genuine open hemisphere with inward-visible material,
    // avoiding the lower half of a stock sphere intruding into the crossing.
    spawn_mesh(
        commands,
        &mesh.dome,
        &material.dark_stone,
        Transform::from_xyz(0.0, 39.0, CENTER_Z),
    );

    // Sixteen segmented ribs follow the ellipsoid closely. Pale stone ribs over
    // the blue-black shell are legible even from the entrance sixty metres away.
    for rib in 0..16 {
        let azimuth = rib as f32 * TAU / 16.0;
        let (sin_azimuth, cos_azimuth) = azimuth.sin_cos();
        for step in 0..8 {
            let a0 = step as f32 * FRAC_PI_2 / 8.0;
            let a1 = (step + 1) as f32 * FRAC_PI_2 / 8.0;
            let dome_point = |angle: f32| {
                let horizontal = 22.18 * angle.cos();
                Vec3::new(
                    horizontal * cos_azimuth,
                    38.8 + 24.72 * angle.sin(),
                    CENTER_Z + horizontal * sin_azimuth,
                )
            };
            spawn_beam_between(
                commands,
                mesh,
                &material.pale_stone,
                dome_point(a0),
                dome_point(a1),
                0.24,
            );
        }
    }

    // Oculus, pendant, and lantern-like inner crown.
    spawn_mesh(
        commands,
        &mesh.rose_ring,
        &material.gold,
        Transform::from_xyz(0.0, 63.0, CENTER_Z).with_scale(Vec3::splat(0.33)),
    );
    spawn_cylinder(
        commands,
        mesh,
        &material.bronze,
        Vec3::new(0.0, 57.8, CENTER_Z),
        0.12,
        9.4,
    );
    spawn_mesh(
        commands,
        &mesh.sphere,
        &material.gold,
        Transform::from_xyz(0.0, 52.5, CENTER_Z).with_scale(Vec3::splat(0.75)),
    );

    // Transept colonnades and end-window landmarks.
    for side in [-1.0, 1.0] {
        for x_abs in [31.0, 47.0, 61.0] {
            spawn_compound_column(
                commands,
                mesh,
                material,
                Vec3::new(side * x_abs, 0.0, -10.0),
                0.7,
                15.0,
            );
            spawn_compound_column(
                commands,
                mesh,
                material,
                Vec3::new(side * x_abs, 0.0, -36.0),
                0.7,
                15.0,
            );
        }
        spawn_mesh(
            commands,
            &mesh.rose_disc,
            if side < 0.0 {
                &material.blue_glass
            } else {
                &material.red_glass
            },
            Transform::from_xyz(side * 65.9, 13.0, CENTER_Z)
                .with_rotation(if side < 0.0 {
                    Quat::from_rotation_y(FRAC_PI_2)
                } else {
                    Quat::from_rotation_y(-FRAC_PI_2)
                })
                .with_scale(Vec3::splat(6.0)),
        );
    }
}

/// How many treads the high altar rises through.
const ALTAR_STEP_COUNT: usize = 4;

/// One tread of the high altar's stair as a (centre, size) box standing on the
/// sanctuary floor.
///
/// Each step is 2.1 m narrower and 1.55 m shallower than the one below it and
/// its centre retreats 0.35 m toward the apse, so the tread the congregation
/// climbs is cut back 1.125 m each time while the back edge barely moves. The
/// shape is named rather than inlined because the baldachin has to stand on the
/// top one and nothing else in the sanctuary is level — see the predella note in
/// `build_apse_and_altar`.
fn altar_step(index: usize) -> (Vec3, Vec3) {
    let step = index as f32;
    let height = 0.28 * (step + 1.0);
    (
        Vec3::new(0.0, height * 0.5, -82.5 - step * 0.35),
        Vec3::new(17.0 - step * 2.1, height, 12.0 - step * 1.55),
    )
}

fn build_apse_and_altar(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    let center_z = -82.0;
    let radius = 23.0;
    let segment_count = 12;

    for i in 0..segment_count {
        let theta = (i as f32 + 0.5) * PI / segment_count as f32;
        let position = Vec3::new(radius * theta.cos(), 9.0, center_z - radius * theta.sin());
        spawn_box(
            commands,
            mesh,
            if i % 2 == 0 {
                &material.apse_mosaic
            } else {
                &material.stone
            },
            position,
            Vec3::new(6.2, 18.0, 1.4),
            Quat::from_rotation_y(FRAC_PI_2 + theta),
        );
        let out = Vec2::new(theta.cos(), -theta.sin());
        let (along, thick) = (out.perp() * 3.1, out * 0.7);
        let footprint = [-along - thick, along - thick, along + thick, thick - along]
            .map(|corner| (position.xz() + corner).to_array());
        collision_world.add_convex_prism(&footprint, 0.0, 18.0);
    }
    // The choir aisles end in a wall to either side of the apse.
    for side in [-1.0, 1.0] {
        collision_world.add_box(
            Vec3::new(side * 19.0, 0.0, -96.0),
            Vec3::new(side * 45.0, 18.0, -95.0),
        );
    }

    // A compound pier on every seam between segments, and one at each end of
    // the sweep. Twelve segments have thirteen boundaries, so this range is
    // inclusive where the segments' is not — riding along in the loop above
    // drops the closing pier at theta=pi, and the arcade then terminates in
    // stone at one side of the choir and in nothing at the other, the single
    // asymmetry in an otherwise mirrored hemicycle.
    for i in 0..=segment_count {
        let boundary_angle = i as f32 * PI / segment_count as f32;
        spawn_compound_column(
            commands,
            mesh,
            material,
            Vec3::new(
                radius * boundary_angle.cos() * 0.985,
                0.0,
                center_z - radius * boundary_angle.sin() * 0.985,
            ),
            0.62,
            17.0,
        );
    }

    // A coarse rear boundary follows the outside silhouette while keeping the
    // collision representation deliberately simple and stable.
    collision_world.add_box(Vec3::new(-24.0, 0.0, -106.0), Vec3::new(24.0, 22.0, -104.0));

    // Rising altar steps.
    for i in 0..ALTAR_STEP_COUNT {
        let (center, size) = altar_step(i);
        spawn_box(
            commands,
            mesh,
            if i % 2 == 0 {
                &material.marble_dark
            } else {
                &material.marble_light
            },
            center,
            size,
            Quat::IDENTITY,
        );
    }
    collision_world.add_box(Vec3::new(-8.5, 0.0, -89.0), Vec3::new(8.5, 1.15, -76.5));

    // Gilded baldachin: four dark columns, entablature, canopy, and cross.
    //
    // A ciborium's four columns carry one entablature, so all four have to be
    // footed on one level, and the sanctuary offers exactly one: the predella,
    // the top step. That is what its 10.7 x 7.35 m surface is sized for — a
    // 1.67 m plinth at x=±4.4 and z=centre±2.7 keeps a hand's width of stone all
    // round. Because the steps retreat toward the apse as they rise, that centre
    // is z=-83.55 and not the stair's nominal -82.5; entablature, canopy and
    // cross ride the same line so the gilding stays over its own columns. The
    // feet sit 20 mm into the 1.12 m top surface, bedded rather than balanced.
    const PREDELLA_CENTER_Z: f32 = -83.55;
    for x in [-4.4, 4.4] {
        for z in [PREDELLA_CENTER_Z - 2.7, PREDELLA_CENTER_Z + 2.7] {
            spawn_compound_column(commands, mesh, material, Vec3::new(x, 1.1, z), 0.62, 10.0);
            spawn_cylinder(
                commands,
                mesh,
                &material.gold,
                Vec3::new(x, 7.2, z),
                0.72,
                0.28,
            );
        }
    }
    spawn_box(
        commands,
        mesh,
        &material.gold,
        Vec3::new(0.0, 11.25, PREDELLA_CENTER_Z),
        Vec3::new(11.3, 1.0, 10.1),
        Quat::IDENTITY,
    );
    spawn_mesh(
        commands,
        &mesh.sphere,
        &material.gold,
        Transform::from_xyz(0.0, 12.0, PREDELLA_CENTER_Z).with_scale(Vec3::new(5.3, 2.1, 4.7)),
    );
    spawn_box(
        commands,
        mesh,
        &material.gold,
        Vec3::new(0.0, 15.0, PREDELLA_CENTER_Z),
        Vec3::new(0.28, 4.3, 0.28),
        Quat::IDENTITY,
    );
    spawn_box(
        commands,
        mesh,
        &material.gold,
        Vec3::new(0.0, 15.6, PREDELLA_CENTER_Z),
        Vec3::new(2.4, 0.28, 0.28),
        Quat::IDENTITY,
    );

    // Altar table and luminous tabernacle.
    spawn_box(
        commands,
        mesh,
        &material.marble_light,
        Vec3::new(0.0, 2.15, -76.1),
        Vec3::new(7.2, 1.2, 2.3),
        Quat::IDENTITY,
    );
    let tabernacle = Vec3::new(0.0, 3.35, -76.2);
    let size = Vec3::new(1.8, 1.65, 1.1);
    spawn_box(
        commands,
        mesh,
        &material.gold,
        tabernacle,
        size,
        Quat::IDENTITY,
    );
    nave::altar_candle(
        commands,
        mesh,
        material,
        tabernacle + Vec3::Y * size.y * 0.5,
    );
}

fn build_west_end(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    // The inner face of the west wall. The central doors stand open so the nave connects
    // directly to the forecourt and the surrounding city. The front itself, and all that
    // is solid in it, is cut in city/cathedral.
    for ([x0, x1], [y0, y1]) in [
        ([-43.5, -14.6], [0.0, 17.7]),
        ([-14.6, -5.5], [0.0, 30.0]),
        ([-5.5, 5.5], [8.3, 30.0]),
        ([5.5, 14.6], [0.0, 30.0]),
        ([14.6, 43.5], [0.0, 17.7]),
    ] {
        spawn_box(
            commands,
            mesh,
            &material.stone,
            Vec3::new((x0 + x1) * 0.5, (y0 + y1) * 0.5, 77.65),
            Vec3::new(x1 - x0, y1 - y0, 0.5),
            Quat::IDENTITY,
        );
    }
    for [low, high] in crate::city::cathedral::west_solids() {
        collision_world.add_box(low, high);
    }

    for side in [-1.0, 1.0] {
        spawn_box(
            commands,
            mesh,
            &material.wood,
            Vec3::new(side * 5.3, 2.5, 74.4),
            Vec3::new(0.45, 5.0, 5.8),
            Quat::IDENTITY,
        );
        for y in [1.0, 2.5, 4.0] {
            spawn_box(
                commands,
                mesh,
                &material.bronze,
                Vec3::new(side * 5.05, y, 74.4),
                Vec3::new(0.12, 0.16, 4.9),
                Quat::IDENTITY,
            );
        }
    }

    // The supplied rose window is the west-end color landmark. The front has the same
    // glass in the same colours, higher up than here under the vault: city/cathedral.
    spawn_mesh(
        commands,
        &mesh.rose_disc,
        &material.rose,
        Transform::from_xyz(0.0, 21.5, 77.2).with_scale(Vec3::splat(7.0)),
    );
    spawn_mesh(
        commands,
        &mesh.rose_ring,
        &material.pale_stone,
        Transform::from_xyz(0.0, 21.5, 77.1).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    );

    // Organ loft, pipes, and balustrade below the rose.
    spawn_box(
        commands,
        mesh,
        &material.wood,
        Vec3::new(0.0, 11.1, 73.5),
        Vec3::new(24.0, 1.0, 8.0),
        Quat::IDENTITY,
    );
    for i in -8_i32..=8 {
        let height = 3.8 + (8 - i.abs()) as f32 * 0.55;
        spawn_cylinder(
            commands,
            mesh,
            &material.bronze,
            Vec3::new(i as f32 * 0.66, 13.0 + height * 0.5, 76.3),
            0.18,
            height,
        );
    }
    for x in -10..=10 {
        spawn_cylinder(
            commands,
            mesh,
            &material.pale_stone,
            Vec3::new(x as f32, 12.5, 69.7),
            0.11,
            2.4,
        );
    }
    spawn_box(
        commands,
        mesh,
        &material.pale_stone,
        Vec3::new(0.0, 13.55, 69.7),
        Vec3::new(22.0, 0.25, 0.25),
        Quat::IDENTITY,
    );
}

/// Ablation lever, the `CATHEDRAL_NO_*` family's render-side member: drops
/// every shadow map in the scene. The sun's four cascades re-draw the whole
/// visible city each frame and are not instrumented by Bevy's render
/// diagnostics, so the only way to price them is to run without them.
/// Attribution only — the game looks wrong like this.
///
/// Answered once and remembered: `gate_interior_shadow_lights` asks every
/// frame, and `var_os` takes the environment lock and allocates an `OsString`
/// to say the same thing each time. The lever is a launch decision, so there
/// is nothing later to notice.
pub(crate) fn shadows_disabled() -> bool {
    static DISABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DISABLED.get_or_init(|| std::env::var_os("CATHEDRAL_NO_SHADOWS").is_some())
}

fn build_lighting(commands: &mut Commands, mesh: &CathedralMeshes, material: &CathedralMaterials) {
    let shadows = !shadows_disabled();
    commands.spawn((
        Sun,
        DirectionalLight {
            // Raw sunlight is filtered by the atmosphere into a warm, late
            // afternoon key light and a cooler sky fill.
            color: Color::WHITE,
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_xyz(-420.0, 560.0, 300.0).looking_at(Vec3::new(0.0, 0.0, 40.0), Vec3::Y),
        // Concentrate shadow texels where façade detail lives. Beyond ~320 m
        // the distance fog owns depth anyway, so spending cascade range there
        // bought blur everywhere; the tight first cascade keeps door frames,
        // eaves, and window reveals crisp at arm's length.
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 14.0,
            maximum_distance: 320.0,
            ..default()
        }
        .build(),
    ));
    commands.insert_resource(DirectionalLightShadowMap { size: 4096 });

    // A cool shaft from the oculus and a warm focus on the high altar.
    commands.spawn((
        nave::SPOTS,
        SpotLight {
            color: Color::srgb(0.62, 0.76, 1.0),
            intensity: 1_200_000.0,
            range: 75.0,
            radius: 2.5,
            inner_angle: 0.18,
            outer_angle: 0.43,
            shadow_maps_enabled: shadows,
            ..default()
        },
        InteriorShadowLight {
            enable_within_m: 210.0,
        },
        Transform::from_xyz(-2.0, 60.0, -21.0).looking_at(Vec3::new(2.0, 0.0, -25.0), Vec3::Z),
        Fabric,
    ));
    commands.spawn((
        nave::SPOTS,
        SpotLight {
            color: Color::srgb(1.0, 0.52, 0.20),
            intensity: 850_000.0,
            range: 42.0,
            radius: 1.2,
            inner_angle: 0.35,
            outer_angle: 0.72,
            shadow_maps_enabled: shadows,
            ..default()
        },
        InteriorShadowLight {
            enable_within_m: 185.0,
        },
        Transform::from_xyz(0.0, 18.0, -70.0).looking_at(Vec3::new(0.0, 2.0, -82.0), Vec3::Y),
        Fabric,
    ));

    // Sparse chandeliers; only alternating lights cast shadows to keep the large
    // procedural scene affordable.
    for (index, z) in nave::CROWNS.into_iter().enumerate() {
        spawn_cylinder(
            commands,
            mesh,
            &material.bronze,
            Vec3::new(0.0, 21.5, z),
            0.08,
            8.0,
        );
        let group = nave::Group(index + 1);
        mesh.crown.hang(commands, material, group, z);
        let mut chandelier = commands.spawn((
            group,
            PointLight {
                color: Color::srgb(1.0, 0.56, 0.24),
                intensity: 55_000.0,
                range: 23.0,
                radius: 0.45,
                shadow_maps_enabled: shadows && index % 2 == 0,
                ..default()
            },
            Transform::from_xyz(0.0, 17.2, z),
            Fabric,
        ));
        if index % 2 == 0 {
            // The nave's own sightline is ~152 m (west door to apse), so the
            // gate must sit beyond it: shadows may only switch where the
            // interior cannot be on screen.
            chandelier.insert(InteriorShadowLight {
                enable_within_m: 175.0,
            });
        }
    }

    for side in [-1.0, 1.0] {
        for z in [60.0, 36.0, 12.0, -50.0, -74.0] {
            commands.spawn((
                nave::AISLES,
                PointLight {
                    color: if side < 0.0 {
                        Color::srgb(0.38, 0.55, 1.0)
                    } else {
                        Color::srgb(1.0, 0.42, 0.12)
                    },
                    intensity: 18_000.0,
                    range: 12.0,
                    radius: 0.25,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(side * 39.0, 7.0, z),
                Fabric,
            ));
        }
    }
}

fn add_fog_to_new_cameras(
    mut commands: Commands,
    cameras: Query<Entity, (With<Camera3d>, Without<DistanceFog>)>,
) {
    for entity in &cameras {
        commands.entity(entity).insert(DistanceFog {
            // The alpha is a ceiling on the blend, not a tint: the shader
            // computes `mix(scene, fog, falloff * color.a)`, so an alpha of 0.22
            // pinned every surface past ~150 m at 22% fog whether it stood 200 m
            // or 1200 m away — a flat film over the city rather than depth. At
            // 1.0 the falloff alone decides, and distance reads again.
            color: Color::srgba(0.74, 0.82, 0.88, 1.0),
            directional_light_color: Color::srgba(1.0, 0.78, 0.52, 0.32),
            directional_light_exponent: 24.0,
            // Squared falloff keeps the near lane crisp and then closes in hard.
            // Lower the visibility for thicker weather, raise it for a clear day.
            falloff: FogFalloff::from_visibility_squared(300.0),
        });
    }
}

fn spawn_compound_column(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    foot: Vec3,
    scale: f32,
    height: f32,
) {
    let shaft_height = height - 2.2 * scale;
    spawn_box(
        commands,
        mesh,
        &material.pale_stone,
        foot + Vec3::Y * 0.35 * scale,
        Vec3::new(2.7, 0.7, 2.7) * scale,
        Quat::IDENTITY,
    );
    spawn_cylinder(
        commands,
        mesh,
        &material.pale_stone,
        foot + Vec3::Y * 1.0 * scale,
        1.28 * scale,
        0.65 * scale,
    );
    spawn_cylinder(
        commands,
        mesh,
        &material.stone,
        foot + Vec3::Y * (1.32 * scale + shaft_height * 0.5),
        0.82 * scale,
        shaft_height,
    );

    // Two attached shafts make each support read as a compound pier.
    for z_offset in [-0.84, 0.84] {
        spawn_cylinder(
            commands,
            mesh,
            &material.pale_stone,
            foot + Vec3::new(0.0, 1.28 * scale + shaft_height * 0.5, z_offset * scale),
            0.26 * scale,
            shaft_height * 0.94,
        );
    }
    spawn_cylinder(
        commands,
        mesh,
        &material.pale_stone,
        foot + Vec3::Y * (height - 0.75 * scale),
        1.18 * scale,
        0.85 * scale,
    );
    spawn_box(
        commands,
        mesh,
        &material.pale_stone,
        foot + Vec3::Y * (height - 0.2 * scale),
        Vec3::new(2.45, 0.55, 2.45) * scale,
        Quat::IDENTITY,
    );
}

fn spawn_box(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &Handle<StandardMaterial>,
    center: Vec3,
    size: Vec3,
    rotation: Quat,
) {
    spawn_mesh(
        commands,
        &mesh.cube,
        material,
        Transform {
            translation: center,
            rotation,
            scale: size,
        },
    );
}

fn spawn_cylinder(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &Handle<StandardMaterial>,
    center: Vec3,
    radius: f32,
    height: f32,
) {
    spawn_mesh(
        commands,
        &mesh.cylinder,
        material,
        Transform::from_translation(center).with_scale(Vec3::new(radius, height, radius)),
    );
}

fn spawn_beam_between(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &Handle<StandardMaterial>,
    start: Vec3,
    end: Vec3,
    radius: f32,
) {
    let delta = end - start;
    let length = delta.length();
    if length <= f32::EPSILON {
        return;
    }
    spawn_mesh(
        commands,
        &mesh.cylinder,
        material,
        Transform {
            translation: (start + end) * 0.5,
            rotation: Quat::from_rotation_arc(Vec3::Y, delta / length),
            scale: Vec3::new(radius, length, radius),
        },
    );
}

fn spawn_mesh(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) {
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        transform,
        Fabric,
    ));
}

fn hemisphere_mesh(radius: f32, height: f32, sectors: u32, stacks: u32) -> Mesh {
    let row = sectors + 1;
    let mut positions = Vec::with_capacity(((sectors + 1) * (stacks + 1)) as usize);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity((sectors * stacks * 6) as usize);

    for stack in 0..=stacks {
        let v = stack as f32 / stacks as f32;
        let latitude = v * FRAC_PI_2;
        let ring_radius = radius * latitude.cos();
        let y = height * latitude.sin();

        for sector in 0..=sectors {
            let u = sector as f32 / sectors as f32;
            let longitude = u * TAU;
            let (sin_longitude, cos_longitude) = longitude.sin_cos();
            let x = ring_radius * cos_longitude;
            let z = ring_radius * sin_longitude;
            let normal = Vec3::new(
                x / (radius * radius),
                y / (height * height),
                z / (radius * radius),
            )
            .normalize_or_zero();

            positions.push([x, y, z]);
            normals.push(normal.to_array());
            uvs.push([u, 1.0 - v]);
        }
    }

    for stack in 0..stacks {
        for sector in 0..sectors {
            let a = stack * row + sector;
            let b = a + row;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U32(indices))
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

/// The floor ends in the middle of the west front, and from there to the street the
/// open doors stand on bare soil. In a city with a view one slab closes that metre.
/// The level city keeps its soil.
fn build_threshold(commands: &mut Commands, mesh: &CathedralMeshes, material: &CathedralMaterials) {
    spawn_box(
        commands,
        mesh,
        &material.marble_light,
        Vec3::new(0.0, -0.15, 80.5),
        Vec3::new(10.0, 0.3, 1.0),
        Quat::IDENTITY,
    );
}

/// A non-overlapping union of the nave and transept floor. UVs derive from
/// world X/Z coordinates, keeping every slab the same size across all wings.
fn cathedral_floor_mesh() -> Mesh {
    let rectangles = [
        (-45.0, 45.0, -100.0, 80.0),
        (-68.0, -45.0, -38.5, -7.5),
        (45.0, 68.0, -38.5, -7.5),
    ];
    let mut positions = Vec::with_capacity(rectangles.len() * 4);
    let mut normals = Vec::with_capacity(rectangles.len() * 4);
    let mut uvs = Vec::with_capacity(rectangles.len() * 4);
    let mut indices = Vec::with_capacity(rectangles.len() * 6);

    for (min_x, max_x, min_z, max_z) in rectangles {
        let first = positions.len() as u32;
        for (x, z) in [
            (min_x, min_z),
            (min_x, max_z),
            (max_x, max_z),
            (max_x, min_z),
        ] {
            positions.push([x, 0.0, z]);
            normals.push(Vec3::Y.to_array());
            uvs.push([x / FLOOR_TEXTURE_SPAN_METERS, z / FLOOR_TEXTURE_SPAN_METERS]);
        }
        indices.extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_indices(Indices::U32(indices))
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

#[cfg(test)]
mod tests {
    use bevy::asset::{AssetApp, AssetPlugin};

    use super::*;

    /// The whole interior, built once headlessly: meshes as entities, masonry in
    /// the `CollisionWorld`.
    fn built_cathedral() -> App {
        built_cathedral_in(None)
    }

    fn built_cathedral_in(view: Option<crate::city::terrain_trial::View>) -> App {
        let mut app = App::new();
        if let Some(view) = view {
            app.insert_resource(view);
        }
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_resource::<CollisionWorld>()
            .add_systems(Startup, build_cathedral);
        app.update();
        app
    }

    #[test]
    fn cathedral_builds_headlessly_with_architecture_and_collision() {
        let mut app = built_cathedral();

        let world = app.world_mut();
        let mesh_entity_count = world
            .query_filtered::<Entity, With<Mesh3d>>()
            .iter(world)
            .count();
        assert!(
            mesh_entity_count > 300,
            "expected a detailed scene, got {mesh_entity_count} mesh entities"
        );

        let collision_world = world.resource::<CollisionWorld>();
        assert!(!collision_world.is_empty());
        assert!(
            collision_world.len() > 40,
            "expected a navigable structural shell, got {} colliders",
            collision_world.len()
        );
    }

    /// Boxes of the church that lie flush with its floor in the west door, outside the
    /// floor itself.
    fn thresholds(view: Option<crate::city::terrain_trial::View>) -> usize {
        let lift = view.as_ref().map_or(0.0, |view| view.church());
        let mut app = built_cathedral_in(view);
        let world = app.world_mut();
        let mut fabric = world.query_filtered::<&Transform, With<Fabric>>();
        fabric
            .iter(world)
            .filter(|pose| {
                let [low, high] = [-0.5, 0.5].map(|half| pose.translation + pose.scale * half);
                let flush = (high.y - lift).abs() < 0.001;
                let door = low.x <= -4.99 && high.x >= 4.99;
                flush && door && (low.z - 80.0).abs() < 0.001 && (high.z - 81.0).abs() < 0.001
            })
            .count()
    }

    #[test]
    fn a_threshold_closes_the_west_door_of_the_terraced_city_alone() {
        let view = crate::city::terrain_trial::View::terraces();
        assert!(view.church() > 29.0);
        assert_eq!([thresholds(Some(view)), thresholds(None)], [1, 0]);
    }

    #[test]
    fn spare_shadow_runner_clears_the_built_west_doors_and_nave() {
        let app = built_cathedral();
        let masonry = app.world().resource::<CollisionWorld>();
        let nav = cathedral_sim::NavData::from_parts(
            include_str!("../assets/world/navigation.json"),
            include_bytes!("../assets/world/navigation.bin"),
        )
        .unwrap();
        let grid = nav.grid();
        let (r0, c0) = grid.cell(-3.75, 29.0).unwrap();
        let (r1, c1) = grid.cell(3.75, 81.5).unwrap();
        let mut open = 0;
        for r in r0..r1 {
            for c in c0..c1 {
                let (x, z) = grid.centre(r, c);
                if !nav.is_walkable(x, z) {
                    continue;
                }
                open += 1;
                let margin = (grid.agent_radius_m + grid.cell_m * 0.5) as f32;
                for dx in [-margin, 0.0, margin] {
                    for dz in [-margin, 0.0, margin] {
                        for height in [0.1, 0.91, 1.8] {
                            let p = Vec3::new(x as f32 + dx, height, z as f32 + dz);
                            assert!(!masonry.contains_point(p), "walk through masonry at {p:?}");
                        }
                    }
                }
            }
        }
        assert!(open > 5000);
        for x in [-7.0, 7.0] {
            assert!(masonry.contains_point(Vec3::new(x, 1.0, 80.0)));
            assert!(!nav.is_walkable(x as f64, 80.0));
        }
    }

    /// The outer aisle wall is broken for the transept, and the break has to
    /// land on the transept's own lines or the shell is not closed. Walk the
    /// whole wall line at standing height: from the apse to the west front,
    /// x=±44 is solid stone everywhere except the daylight of the transept
    /// arch, which is the 30 m between the inner faces of the 2 m connecting
    /// walls centred on z=-39 and z=-7. A span that stops short of a connecting
    /// wall shows up as a hole you can walk out of; one that overruns shows up
    /// as a stub of 18 m wall standing inside the arch.
    #[test]
    fn outer_aisle_wall_closes_the_shell_except_at_the_transept_arch() {
        const APSE_Z: f32 = -96.0;
        const WEST_FRONT_Z: f32 = 78.0;
        const ARCH_SOUTH_Z: f32 = -38.0;
        const ARCH_NORTH_Z: f32 = -8.0;
        const SAMPLE_M: f32 = 0.25;
        const WALK_Y: f32 = 1.0;

        let app = built_cathedral();
        let collision_world = app.world().resource::<CollisionWorld>();

        let mut holes = Vec::new();
        let mut stubs = Vec::new();
        for sample in 0..=((WEST_FRONT_Z - APSE_Z) / SAMPLE_M) as i32 {
            let z = APSE_Z + sample as f32 * SAMPLE_M;
            let inside_arch = z > ARCH_SOUTH_Z && z < ARCH_NORTH_Z;
            for x in [-44.0, 44.0] {
                match collision_world.contains_point(Vec3::new(x, WALK_Y, z)) {
                    true if inside_arch => stubs.push((x, z)),
                    false if !inside_arch => holes.push((x, z)),
                    _ => {}
                }
            }
        }

        assert!(
            holes.is_empty(),
            "{} samples of the aisle wall line are open ground, e.g. {:?}",
            holes.len(),
            &holes[..holes.len().min(8)]
        );
        assert!(
            stubs.is_empty(),
            "{} samples inside the transept arch are walled off, e.g. {:?}",
            stubs.len(),
            &stubs[..stubs.len().min(8)]
        );
    }

    /// The apse arcade carries a pier on every one of its segment boundaries.
    /// Twelve wall segments have thirteen of those, and the hemicycle is a
    /// mirror about the choir's axis, so a loop that stops at the twelfth
    /// leaves the sweep ending in stone at one side and in nothing at the
    /// other. Both halves of the invariant are checked: every boundary angle
    /// has a plinth, and no plinth stands without its reflection in x.
    #[test]
    fn apse_arcade_carries_a_column_on_every_segment_boundary() {
        // `build_apse_and_altar`'s hemicycle: twelve segments of a radius 23 m
        // arc about z=-82, the piers pulled in to 0.985 of that radius.
        const SEGMENT_COUNT: usize = 12;
        const CENTER_Z: f32 = -82.0;
        const PIER_RADIUS: f32 = 23.0 * 0.985;
        // The baldachin's columns share the apse's 0.62 scale but are footed on
        // the predella, so height alone separates the two sets.
        let plinth_size = Vec3::new(2.7, 0.7, 2.7) * 0.62;

        let mut app = built_cathedral();
        let world = app.world_mut();
        let plinths = world
            .query_filtered::<&Transform, With<Mesh3d>>()
            .iter(world)
            .filter(|transform| {
                transform.scale.distance(plinth_size) < 1.0e-3 && transform.translation.y < 1.0
            })
            .map(|transform| transform.translation)
            .collect::<Vec<_>>();
        assert_eq!(
            plinths.len(),
            SEGMENT_COUNT + 1,
            "{} segments have {} boundaries, but {} apse columns were spawned",
            SEGMENT_COUNT,
            SEGMENT_COUNT + 1,
            plinths.len()
        );

        let stands_at = |x: f32, z: f32| {
            plinths
                .iter()
                .any(|plinth| (plinth.x - x).abs() < 1.0e-3 && (plinth.z - z).abs() < 1.0e-3)
        };
        for i in 0..=SEGMENT_COUNT {
            let angle = i as f32 * PI / SEGMENT_COUNT as f32;
            let (x, z) = (
                PIER_RADIUS * angle.cos(),
                CENTER_Z - PIER_RADIUS * angle.sin(),
            );
            assert!(
                stands_at(x, z),
                "the boundary at {:.1}° has no pier: nothing stands at ({x:.3}, {z:.3})",
                angle.to_degrees()
            );
        }
        for plinth in &plinths {
            assert!(
                stands_at(-plinth.x, plinth.z),
                "the pier at ({:.3}, {:.3}) has no mirror across the choir's axis",
                plinth.x,
                plinth.z
            );
        }
    }

    /// Every baldachin column stands on stone. `spawn_compound_column` takes the
    /// bottom of the base plinth, and the altar steps both shrink and retreat
    /// toward the apse as they rise, so a column footed at the predella's height
    /// but placed beyond the predella's edge hangs in mid-air over a lower
    /// tread. Sample just beneath each plinth's four corners and require an
    /// altar step to be there.
    #[test]
    fn baldachin_columns_stand_on_the_altar_steps() {
        // `spawn_compound_column`'s plinth, at the baldachin's 0.62 scale.
        let plinth_size = Vec3::new(2.7, 0.7, 2.7) * 0.62;
        // The apse's boundary columns share that scale but are footed on the
        // floor, so height alone separates the baldachin's four from them.
        let mut app = built_cathedral();
        let world = app.world_mut();
        let plinths = world
            .query_filtered::<&Transform, With<Mesh3d>>()
            .iter(world)
            .filter(|transform| {
                transform.scale.distance(plinth_size) < 1.0e-3 && transform.translation.y > 1.0
            })
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(
            plinths.len(),
            4,
            "expected the baldachin's four column plinths above the altar steps"
        );

        for plinth in plinths {
            let underside = plinth.translation.y - plinth.scale.y * 0.5;
            for (toward_x, toward_z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let corner = plinth.translation
                    + Vec3::new(
                        toward_x * plinth.scale.x * 0.5,
                        0.0,
                        toward_z * plinth.scale.z * 0.5,
                    );
                // A step bears the corner when its top surface reaches the
                // plinth's underside; 50 mm of slack allows the bedding-in
                // without allowing a visible shadow gap.
                let borne = (0..ALTAR_STEP_COUNT).any(|index| {
                    let (center, size) = altar_step(index);
                    center.y + size.y * 0.5 >= underside - 0.05
                        && (corner.x - center.x).abs() <= size.x * 0.5
                        && (corner.z - center.z).abs() <= size.z * 0.5
                });
                assert!(
                    borne,
                    "the plinth corner at {corner:?} hangs over nothing: its underside is at \
                     y={underside} and none of the {ALTAR_STEP_COUNT} altar steps reaches it"
                );
            }
        }
    }
}
