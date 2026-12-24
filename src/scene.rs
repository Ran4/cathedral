//! Procedural architecture for the cathedral interior.
//!
//! Bevy units are metres. The west entrance is at positive Z and the high altar
//! is at negative Z, so the controller can spawn at Z=60 looking down -Z.

mod glimpse;
pub(crate) mod nave;
mod veil;

use std::f32::consts::PI;

use bevy::{
    camera::visibility::VisibilityRange,
    light::{
        Atmosphere, CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster,
        atmosphere::ScatteringMedium, light_consts::lux,
    },
    math::Affine2,
    prelude::*,
};

use crate::{
    city::cathedral::inside,
    controller::{CollisionWorld, PlayerCamera},
    materials::load_repeating_texture,
    smart_actors::WorldClockState,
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
                    follow_daylight,
                    nave::follow_sun,
                    add_fog_to_new_cameras,
                    gate_interior_shadow_lights,
                    glimpse::leave_out_the_room,
                ),
            )
            // Takes the fog as it was last drawn, after everybody who has a say in it.
            .add_systems(PreUpdate, veil::follow_fog);
    }
}

/// Interior shadow caster, gated by player distance.
///
/// One spot over the altar and one chandelier inside the west door cast shadows now, seven
/// views together. What follows was measured when there were two and three.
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
        let threshold = gate.enable_within_m
            + if enabled {
                INTERIOR_SHADOW_HYSTERESIS_M
            } else {
                0.0
            };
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
    cylinder: Handle<Mesh>,
    crown: nave::CrownMeshes,
    rose_disc: Handle<Mesh>,
}

#[derive(Clone)]
struct CathedralMaterials {
    floor: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    vault: Handle<StandardMaterial>,
    /// For the unit boxes and cylinders of the small columns. Their pictures run from 0 to 1
    /// whatever their size, and the stone would lie on them in miniature.
    pale_stone: Handle<StandardMaterial>,
    shaft: Handle<StandardMaterial>,
    /// The flat ceilings over the aisles, hidden between their vaults and the roofs.
    dark_stone: Handle<StandardMaterial>,
    marble_light: Handle<StandardMaterial>,
    marble_dark: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    oak: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    bronze: Handle<StandardMaterial>,
    /// The pipes of the organ.
    tin: Handle<StandardMaterial>,
    rose: Handle<StandardMaterial>,
    window: Handle<StandardMaterial>,
    wax: Handle<StandardMaterial>,
    candle: Handle<StandardMaterial>,
    /// The sill in the west door lies outside, in the sun.
    sill: Handle<StandardMaterial>,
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
    let low = build_room(&mut commands, &mut meshes, &mesh, &material);
    let pictures = [&material.window, &material.rose].map(|glass| {
        let glass = materials.get(glass);
        glass.and_then(|glass| glass.base_color_texture.clone())
    });
    if let [Some(tall), Some(round)] = pictures {
        nave::spawn_stains(
            &mut commands,
            &mut meshes,
            &mut materials,
            low,
            [tall, round],
        );
    }
    build_floor(&mut commands, &mesh, &material, &mut collision_world);
    build_outer_shell(&mut collision_world);
    build_piers(&mut commands, &mesh, &material, &mut collision_world);
    build_apse_and_altar(&mut commands, &mesh, &material, &mut collision_world);
    build_west_end(&mut commands, &mesh, &material);
    veil::hang_veil(&mut commands, &mut meshes, &mut materials);
    build_lighting(&mut commands, &mesh, &material);
    commands.insert_resource(PaintedWindows(material.window.clone()));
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
    CathedralMeshes {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        // For chains, pipes and slender columns: twenty sides are round enough.
        cylinder: meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(20)),
        crown: nave::CrownMeshes::new(meshes),
        rose_disc: meshes.add(Circle::new(1.0).mesh().resolution(64)),
    }
}

/// A surface under the roof. The sky's environment map and the ambient light know of no
/// roof and laid the blue of the sky on everything that faces up: a flat picture of
/// occlusion lets an eighth of them in, and without reflectance the sky is not mirrored
/// either. The city's fog stands outside, though the church is longer than its reach:
/// `veil.rs` hangs it in the west door.
fn indoors(shade: &Handle<Image>, material: StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        occlusion_texture: Some(shade.clone()),
        reflectance: 0.0,
        fog_enabled: false,
        ..material
    }
}

fn create_materials(
    asset_server: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
) -> CathedralMaterials {
    let limestone = crate::city::cathedral::limestone(asset_server);
    let picture = |path: &'static str| load_repeating_texture(asset_server, path);
    let shade = picture("textures/indoors_shade.png");
    // Under a roof the stones are larger and more even than outside, and a wash of lime all
    // but hides the joints of the vaults.
    let within = |path: &'static str| StandardMaterial {
        base_color_texture: Some(picture(path)),
        ..limestone.clone()
    };
    let stone = within("textures/lanthorn_within.ktx2");
    let plain = |color: Color, perceptual_roughness: f32| {
        indoors(
            &shade,
            StandardMaterial {
                base_color: color,
                perceptual_roughness,
                ..default()
            },
        )
    };
    // Painted glass seen from within: the colours of the windows outside, by day alone.
    let glass = |path: &'static str| {
        indoors(
            &shade,
            StandardMaterial {
                base_color_texture: Some(picture(path)),
                emissive_texture: Some(picture(path)),
                emissive: inside::glow(1.0),
                emissive_exposure_weight: 0.35,
                perceptual_roughness: 0.24,
                double_sided: true,
                cull_mode: None,
                ..default()
            },
        )
    };

    CathedralMaterials {
        floor: materials.add(indoors(
            &shade,
            StandardMaterial {
                base_color: Color::linear_rgb(0.80, 0.76, 0.70),
                base_color_texture: Some(picture("textures/lanthorn_floor.ktx2")),
                perceptual_roughness: 0.82,
                ..default()
            },
        )),
        vault: materials.add(indoors(&shade, within("textures/lanthorn_vault.ktx2"))),
        pale_stone: materials.add(indoors(
            &shade,
            StandardMaterial {
                base_color: Color::linear_rgb(0.76, 0.71, 0.63),
                uv_transform: Affine2::from_scale(Vec2::new(0.17, 0.1)),
                ..stone.clone()
            },
        )),
        shaft: materials.add(indoors(
            &shade,
            StandardMaterial {
                uv_transform: Affine2::from_scale(Vec2::new(0.33, 1.2)),
                ..stone.clone()
            },
        )),
        stone: materials.add(indoors(&shade, stone)),
        dark_stone: materials.add(plain(Color::srgb(0.19, 0.17, 0.16), 0.84)),
        marble_light: materials.add(plain(Color::srgb(0.70, 0.66, 0.59), 0.7)),
        marble_dark: materials.add(plain(Color::srgb(0.30, 0.25, 0.21), 0.62)),
        wood: materials.add(plain(Color::srgb(0.50, 0.34, 0.21), 0.7)),
        oak: materials.add(indoors(
            &shade,
            StandardMaterial {
                base_color_texture: Some(picture("textures/ombreval_timber.png")),
                perceptual_roughness: 0.75,
                ..default()
            },
        )),
        // Metal mirrors the sky whatever its reflectance. Gilding is mostly a colour here.
        gold: materials.add(StandardMaterial {
            metallic: 0.3,
            ..plain(Color::srgb(0.82, 0.52, 0.14), 0.5)
        }),
        bronze: materials.add(StandardMaterial {
            metallic: 0.3,
            ..plain(Color::srgb(0.24, 0.15, 0.075), 0.55)
        }),
        tin: materials.add(StandardMaterial {
            metallic: 0.3,
            ..plain(Color::srgb(0.62, 0.59, 0.54), 0.45)
        }),
        rose: materials.add(glass("textures/lanthorn_rose.ktx2")),
        window: materials.add(glass("textures/lanthorn_glass.ktx2")),
        wax: materials.add(plain(Color::srgb(0.98, 0.88, 0.65), 0.7)),
        candle: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.55, 0.15),
            emissive: LinearRgba::rgb(15.0, 4.0, 0.45),
            perceptual_roughness: 0.2,
            fog_enabled: false,
            ..default()
        }),
        sill: materials.add(limestone),
    }
}

/// Walls, vaults, windows and floor, cut in `city/cathedral/inside.rs`. Gives back the panes
/// of the windows near the floor.
fn build_room(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
) -> Vec<(Vec3, Vec2, Vec3)> {
    let (batches, low) = inside::batches();
    for (name, batch, surface, shadow) in batches {
        let mut part = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(batch)),
            MeshMaterial3d(match surface {
                inside::Surface::Stone => material.stone.clone(),
                inside::Surface::Vault => material.vault.clone(),
                inside::Surface::Glass => material.window.clone(),
                inside::Surface::Oak => material.oak.clone(),
                inside::Surface::Floor => material.floor.clone(),
            }),
            Transform::IDENTITY,
            Fabric,
            glimpse::Room,
        ));
        if !shadow {
            // Vaults, floor and blind arches show through the west door at most, and not
            // from the far side of the town.
            let far = VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 300.0..340.0,
                use_aabb: false,
            };
            part.insert((NotShadowCaster, far));
        }
    }
    for pane in inside::roses() {
        spawn_mesh(commands, &mesh.rose_disc, &material.rose, pane);
    }
    low
}

fn build_floor(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    // Solid backing prevents light leaks beneath the single layer of flags. It ends within
    // the walls: outside them it would lie bare in the sun.
    for (x, z) in [
        (0.0, [-82.0, 77.8]),
        (-54.6, [-38.0, -8.0]),
        (54.6, [-38.0, -8.0]),
    ] {
        let wide = if x == 0.0 { 86.0 } else { 23.2 };
        spawn_box(
            commands,
            mesh,
            &material.marble_light,
            Vec3::new(x, -0.36, (z[0] + z[1]) * 0.5),
            Vec3::new(wide, 0.7, z[1] - z[0]),
            Quat::IDENTITY,
        );
    }
    collision_world.add_box(Vec3::new(-45.0, -1.0, -105.0), Vec3::new(45.0, 0.0, 80.0));
    collision_world.add_box(Vec3::new(-68.0, -1.0, -39.0), Vec3::new(68.0, 0.0, -7.0));
}

/// The solids of the outer walls. Their stone is cut in `city/cathedral`.
fn build_outer_shell(collision_world: &mut CollisionWorld) {
    // The two runs of outer aisle wall as (centre, length) in Z: the nave from
    // the transept's north line up to the west front, the choir from the apse
    // down to the transept's south line. The transept crosses the aisle at
    // z=-39 and z=-7 — the lines its end walls, the walls that tie them back to
    // the aisle, and the crossing piers all stand on — so the split has to land
    // on exactly those two. A span stopping short of one opens an 18 m tall
    // hole in the outer shell that the player walks straight out through; a span
    // running past one leaves a stub of aisle wall standing inside the transept
    // arch.
    const AISLE_WALL_SPANS: [(f32, f32); 2] = [(35.5, 85.0), (-67.5, 57.0)];

    for side in [-1.0, 1.0] {
        for (center_z, length) in AISLE_WALL_SPANS {
            collision_world.add_box(
                Vec3::new(side * 44.0 - 1.0, 0.0, center_z - length * 0.5),
                Vec3::new(side * 44.0 + 1.0, 18.0, center_z + length * 0.5),
            );
        }

        // Transept end walls.
        collision_world.add_box(
            Vec3::new(side * 67.0 - 1.0, 0.0, -39.0),
            Vec3::new(side * 67.0 + 1.0, 22.0, -7.0),
        );
        for z in [-39.0_f32, -7.0] {
            let inner_x = side * 44.0;
            let outer_x = side * 67.0;
            collision_world.add_box(
                Vec3::new(inner_x.min(outer_x), 0.0, z - 1.0),
                Vec3::new(inner_x.max(outer_x), 18.0, z + 1.0),
            );
        }
    }
    for [low, high] in crate::city::cathedral::west_solids() {
        collision_world.add_box(low, high);
    }
}

/// What stands on the floor between the walls, and the ceilings over the aisles.
fn build_piers(
    commands: &mut Commands,
    mesh: &CathedralMeshes,
    material: &CathedralMaterials,
    collision_world: &mut CollisionWorld,
) {
    const BAYS: [f32; 10] = [
        72.0, 56.0, 40.0, 24.0, 8.0, -8.0, -38.0, -54.0, -70.0, -82.0,
    ];
    for side in [-1.0, 1.0] {
        for z in BAYS {
            let x = side * 13.0;
            collision_world.add_box(
                Vec3::new(x - 1.35, 0.0, z - 1.35),
                Vec3::new(x + 1.35, 16.3, z + 1.35),
            );
        }
        // Four oversized piers carry the crossing.
        for z in [-39.0, -7.0] {
            let x = side * 16.0;
            collision_world.add_box(
                Vec3::new(x - 2.2, 0.0, z - 2.2),
                Vec3::new(x + 2.2, 20.5, z + 2.2),
            );
        }
        // The tables of the side altars.
        for z in inside::CHAPELS {
            collision_world.add_box(
                Vec3::new(side * 38.8 - 1.6, 0.0, z - 2.6),
                Vec3::new(side * 38.8 + 1.6, 1.1, z + 2.6),
            );
        }
        // Over the vaults of the aisles, to keep the sun out. The scaffold of the north
        // tower has its feet on the one to the north.
        for (z, length) in [(32.0, 80.1), (-69.0, 54.0)] {
            spawn_box(
                commands,
                mesh,
                &material.dark_stone,
                Vec3::new(side * 28.3, 17.5, z),
                Vec3::new(29.5, 0.55, length),
                Quat::IDENTITY,
            );
        }
    }
    for [low, high] in inside::solids() {
        collision_world.add_box(low, high);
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

    // The solids of the ambulatory's outer wall, one to each of its sides.
    for i in 0..segment_count {
        let theta = (i as f32 + 0.5) * PI / segment_count as f32;
        let middle = Vec2::new(radius * theta.cos(), center_z - radius * theta.sin());
        let out = Vec2::new(theta.cos(), -theta.sin());
        let (along, thick) = (out.perp() * 3.1, out * 0.7);
        let footprint = [-along - thick, along - thick, along + thick, thick - along]
            .map(|corner| (middle + corner).to_array());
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
            // The vault of the ambulatory springs here.
            13.7,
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

    // Gilded baldachin: four columns under a canopy of stone, which is carved in
    // `city/cathedral/inside.rs`.
    //
    // A ciborium's four columns carry one entablature, so all four have to be
    // footed on one level, and the sanctuary offers exactly one: the predella,
    // the top step. That is what its 10.7 x 7.35 m surface is sized for — a
    // 1.67 m plinth at x=±4.4 and z=centre±2.7 keeps a hand's width of stone all
    // round. Because the steps retreat toward the apse as they rise, that centre
    // is z=-83.55 and not the stair's nominal -82.5; the canopy rides the same line
    // so the gilding stays over its own columns. The
    // feet sit 20 mm into the 1.12 m top surface, bedded rather than balanced.
    const PREDELLA_CENTER_Z: f32 = -83.55;
    for x in [-4.4, 4.4] {
        for z in [PREDELLA_CENTER_Z - 2.7, PREDELLA_CENTER_Z + 2.7] {
            spawn_compound_column(commands, mesh, material, Vec3::new(x, 1.1, z), 0.62, 10.0);
        }
    }

    // The altar and the gilt tabernacle on it are carved with the canopy. The great candle
    // stands on top.
    let tabernacle = Vec3::new(0.0, 3.35, -76.2);
    let size = Vec3::new(1.8, 1.65, 1.1);
    nave::altar_candle(
        commands,
        mesh,
        material,
        tabernacle + Vec3::Y * size.y * 0.5,
    );
    for lamp in &nave::LAMPS {
        nave::hang_lamp(commands, mesh, material, lamp);
    }
}

/// The organ over the west door, under the Great Rose. The wall itself, the leaves of the
/// door and the glass are cut in `city/cathedral/inside.rs`.
fn build_west_end(commands: &mut Commands, mesh: &CathedralMeshes, material: &CathedralMaterials) {
    // The loft clears the point of the door, and its pipes the foot of the rose. It is no
    // deeper than lets the noon sun through the rose down to the floor: `nave/stains.rs`.
    const LOFT_Y: f32 = 15.4;
    spawn_box(
        commands,
        mesh,
        &material.wood,
        Vec3::new(0.0, LOFT_Y, 75.15),
        Vec3::new(24.4, 0.7, 4.5),
        Quat::IDENTITY,
    );
    // Struts from the piers, and beams from wall to wall under the floor of the loft.
    for z in [73.6, 76.6] {
        spawn_box(
            commands,
            mesh,
            &material.wood,
            Vec3::new(0.0, LOFT_Y - 0.6, z),
            Vec3::new(25.0, 0.55, 0.5),
            Quat::IDENTITY,
        );
        for side in [-1.0, 1.0] {
            spawn_beam_between(
                commands,
                mesh,
                &material.wood,
                Vec3::new(side * 12.9, LOFT_Y - 4.6, z),
                Vec3::new(side * 8.6, LOFT_Y - 0.7, z),
                0.22,
            );
        }
    }
    for i in -8_i32..=8 {
        let height = 3.8 + (8 - i.abs()) as f32 * 0.5;
        spawn_cylinder(
            commands,
            mesh,
            &material.tin,
            Vec3::new(i as f32 * 0.66, LOFT_Y + 0.9 + height * 0.5, 76.3),
            0.24,
            height,
        );
    }
    // The case under the pipes.
    spawn_box(
        commands,
        mesh,
        &material.wood,
        Vec3::new(0.0, LOFT_Y + 0.75, 76.2),
        Vec3::new(12.0, 1.1, 1.3),
        Quat::IDENTITY,
    );
    for x in -11..=11 {
        spawn_cylinder(
            commands,
            mesh,
            &material.wood,
            Vec3::new(x as f32, LOFT_Y + 0.9, 73.1),
            0.09,
            1.1,
        );
    }
    spawn_box(
        commands,
        mesh,
        &material.wood,
        Vec3::new(0.0, LOFT_Y + 1.5, 73.1),
        Vec3::new(24.4, 0.2, 0.25),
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

    // A shaft of day through the dome, and a warm focus on the high altar.
    commands.spawn((
        nave::SPOTS,
        Daylight(DOME_SHAFT_LUMENS),
        SpotLight {
            color: DAY_COLOR,
            intensity: DOME_SHAFT_LUMENS,
            range: 110.0,
            radius: 2.5,
            inner_angle: 0.10,
            outer_angle: 0.20,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-2.0, 76.0, -21.0).looking_at(Vec3::new(2.0, 0.0, -25.0), Vec3::Z),
        Fabric,
    ));
    commands.spawn((
        nave::SPOTS,
        SpotLight {
            color: CANDLE_COLOR,
            intensity: ALTAR_SPOT_LUMENS,
            range: 60.0,
            radius: 1.2,
            inner_angle: 0.35,
            outer_angle: 0.72,
            shadow_maps_enabled: shadows,
            ..default()
        },
        InteriorShadowLight {
            enable_within_m: 150.0,
        },
        Transform::from_xyz(0.0, 24.0, -60.0).looking_at(Vec3::new(0.0, 3.0, -82.0), Vec3::Y),
        Fabric,
    ));

    // The great chandeliers. Only the first, inside the west door, casts shadows: every
    // caster is six more views of the whole church, and the shadows that show are those of
    // the people who come in.
    for (index, z) in nave::CROWNS.into_iter().enumerate() {
        spawn_cylinder(
            commands,
            mesh,
            &material.bronze,
            Vec3::new(0.0, 29.2, z),
            0.06,
            23.4,
        );
        let group = nave::Group(index + 1);
        mesh.crown.hang(commands, material, group, z);
        let mut chandelier = commands.spawn((
            group,
            PointLight {
                color: CANDLE_COLOR,
                intensity: nave::CROWN_LUMENS,
                range: nave::CROWN_RANGE,
                radius: 0.45,
                shadow_maps_enabled: shadows && index == 0,
                ..default()
            },
            Transform::from_xyz(0.0, 17.2, z),
            Fabric,
        ));
        if index == 0 {
            // The light that falls out through the door is seen from the whole square.
            chandelier.insert(InteriorShadowLight {
                enable_within_m: 130.0,
            });
        }
    }

    for side in [-1.0, 1.0] {
        for z in inside::CHAPELS {
            commands.spawn((
                nave::AISLES,
                PointLight {
                    color: CANDLE_COLOR,
                    intensity: nave::CHAPEL_LUMENS,
                    range: nave::CHAPEL_RANGE,
                    radius: 0.25,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(side * 39.0, 7.0, z),
                Fabric,
            ));
        }
    }

    // What the painted windows let in. The glass shines by itself and lights nothing.
    for (at, lumens, range) in WINDOW_LIGHT {
        commands.spawn((
            Daylight(lumens),
            PointLight {
                color: DAY_COLOR,
                intensity: lumens,
                range,
                radius: 0.8,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at),
            Fabric,
        ));
    }
}

const DAY_COLOR: Color = Color::srgb(1.0, 0.95, 0.87);
const CANDLE_COLOR: Color = Color::srgb(1.0, 0.76, 0.50);
const DOME_SHAFT_LUMENS: f32 = 350_000_000.0;
const ALTAR_SPOT_LUMENS: f32 = 25_000_000.0;

/// Where the daylight of the windows gathers: under the vaults of the nave, the choir and
/// the arms, in the dome, in the aisles and in the ambulatory. The camera is set for the
/// open street, so a room of this size takes millions of lumens to be seen at all.
const WINDOW_LIGHT: [(Vec3, f32, f32); 25] = [
    (Vec3::new(0.0, 31.0, 58.0), 90.0e6, 55.0),
    (Vec3::new(0.0, 31.0, 29.0), 90.0e6, 55.0),
    (Vec3::new(0.0, 31.0, 0.0), 90.0e6, 55.0),
    (Vec3::new(0.0, 56.0, -23.0), 170.0e6, 80.0),
    (Vec3::new(0.0, 31.0, -62.0), 95.0e6, 55.0),
    (Vec3::new(34.0, 27.0, -23.0), 95.0e6, 58.0),
    (Vec3::new(-34.0, 27.0, -23.0), 95.0e6, 58.0),
    // Near enough to the end walls to light them down to the floor.
    (Vec3::new(52.0, 13.0, -23.0), 60.0e6, 26.0),
    (Vec3::new(-52.0, 13.0, -23.0), 60.0e6, 26.0),
    (Vec3::new(28.7, 11.0, 64.0), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, 64.0), 18.0e6, 32.0),
    (Vec3::new(28.7, 11.0, 48.0), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, 48.0), 18.0e6, 32.0),
    (Vec3::new(28.7, 11.0, 32.0), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, 32.0), 18.0e6, 32.0),
    (Vec3::new(28.7, 11.0, 16.0), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, 16.0), 18.0e6, 32.0),
    (Vec3::new(28.7, 11.0, 0.5), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, 0.5), 18.0e6, 32.0),
    (Vec3::new(28.7, 11.0, -46.5), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, -46.5), 18.0e6, 32.0),
    (Vec3::new(28.7, 11.0, -62.0), 18.0e6, 32.0),
    (Vec3::new(-28.7, 11.0, -62.0), 18.0e6, 32.0),
    (Vec3::new(13.0, 10.0, -95.0), 10.0e6, 18.0),
    (Vec3::new(-13.0, 10.0, -95.0), 10.0e6, 18.0),
];

/// A light that comes in through the windows: its lumens at noon.
#[derive(Component, Clone, Copy)]
struct Daylight(f32);

/// The glass of the windows within. That of the round ones is the weather's
/// [`WeatherRoseWindow`] and takes its lightning too.
#[derive(Resource)]
struct PaintedWindows(Handle<StandardMaterial>);

/// How much of the noon is left. The clock keeps a twentieth at night, for the streets.
fn day_share(clock: Option<&WorldClockState>) -> f32 {
    let day = clock
        .filter(|clock| clock.present)
        .map_or(1.0, |clock| clock.brightness as f32);
    (((day - 0.05) / 0.95).clamp(0.0, 1.0) * 64.0).round() / 64.0
}

fn follow_daylight(
    clock: Option<Res<WorldClockState>>,
    windows: Option<Res<PaintedWindows>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut points: Query<(&Daylight, &mut PointLight)>,
    mut spots: Query<(&Daylight, &mut SpotLight)>,
) {
    let day = day_share(clock.as_deref());
    for (noon, mut light) in &mut points {
        if light.intensity != noon.0 * day {
            light.intensity = noon.0 * day;
        }
    }
    for (noon, mut light) in &mut spots {
        if light.intensity != noon.0 * day {
            light.intensity = noon.0 * day;
        }
    }
    let glow = inside::glow(day);
    if let Some(windows) = windows
        && materials
            .get(&windows.0)
            .is_some_and(|m| m.emissive != glow)
        && let Some(mut glass) = materials.get_mut(&windows.0)
    {
        glass.emissive = glow;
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
        &material.shaft,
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

/// The floor ends in the shade of the west door, and from there to the street stood bare
/// soil. In a city with a view one slab of the front's own stone closes that metre, under
/// the flags of the porch. The level city keeps its soil.
fn build_threshold(commands: &mut Commands, mesh: &CathedralMeshes, material: &CathedralMaterials) {
    spawn_box(
        commands,
        mesh,
        &material.sill,
        Vec3::new(0.0, -0.15, 80.5),
        Vec3::new(10.0, 0.3, 1.0),
        Quat::IDENTITY,
    );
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

        // The room was some seven hundred boxes and cylinders once. Now it is a few large
        // meshes, so what is counted is what they draw, over a floor and under a ceiling.
        let world = app.world_mut();
        let mut drawn = world.query::<&Mesh3d>();
        let meshes = world.resource::<Assets<Mesh>>();
        let triangles: usize = drawn
            .iter(world)
            .map(|mesh| meshes.get(&mesh.0).unwrap().indices().unwrap().len() / 3)
            .sum();
        println!("the room draws {triangles} triangles");
        assert!(
            (300_000..480_000).contains(&triangles),
            "expected a detailed scene within its budget, got {triangles} triangles"
        );

        let collision_world = world.resource::<CollisionWorld>();
        assert!(!collision_world.is_empty());
        assert!(
            collision_world.len() > 40,
            "expected a navigable structural shell, got {} colliders",
            collision_world.len()
        );
    }

    #[test]
    fn nothing_without_fog_stands_before_the_veil_in_the_west_door() {
        let mut app = built_cathedral();
        let world = app.world_mut();
        let mut drawn = world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let [low, high] = inside::VEIL;
        let mut bare = 0;
        let mut before = [0; 2];
        for (mesh, material, pose) in drawn.iter(world) {
            if materials.get(&material.0).unwrap().fog_enabled {
                continue;
            }
            bare += 1;
            let mesh = meshes.get(&mesh.0).unwrap();
            let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let corners = corners.as_float3().unwrap();
            let order: Vec<usize> = mesh.indices().unwrap().iter().collect();
            for t in order.chunks_exact(3) {
                let t = [t[0], t[1], t[2]].map(|i| pose.transform_point(corners[i].into()));
                let least = t[0].min(t[1]).min(t[2]);
                let most = t[0].max(t[1]).max(t[2]);
                let in_door =
                    most.x > low.x && least.x < high.x && most.y > 0.05 && least.y < high.y;
                // Half a metre further in stands the frame of the door.
                for (count, z) in before.iter_mut().zip([high.z, high.z - 0.5]) {
                    *count += usize::from(in_door && most.z > z);
                }
            }
        }
        assert!(bare > 50, "{bare}");
        assert_eq!(before[0], 0);
        assert!(before[1] > 0);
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
