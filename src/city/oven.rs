//! Ansel Quern's common oven. The street door stays half shut. It is
//! the much smaller iron door inside that tips down into the light.

use super::{
    Building, CityMaterials, FLOOR_TEXTURE_SPAN_METERS, FacadeOpening, MeshData, OpeningKind,
    add_oriented_box, add_surface_quad, plan,
};
use crate::{
    controller::PlayerCamera, smart_actors::local_engine::LocalEngine, soundscape::OvenFire,
};
use bevy::prelude::*;
use std::f32::consts::PI;

pub(super) const BUILDING: &str = "omb_i0363";
const HALF_DOOR: f32 = 1.02;
const HINGE: Vec3 = Vec3::new(0.0, 1.30, -0.52);
const RADIUS: f32 = 0.39;
const SPRING: f32 = 0.32;
const BRICKS: usize = 13;

#[derive(Component)]
pub(super) struct Hearth(Handle<StandardMaterial>);

#[derive(Component)]
pub(super) struct IronDoor;

#[derive(Component)]
pub(super) struct Batch;

/// Local +Z points into the lane. Use the same opening the wall builder
/// just cut, including its edge direction and any raised floor.
fn doorway(building: &Building, edge: usize, door: &FacadeOpening) -> Transform {
    let polygon = &building.polygon;
    let a = Vec2::from_array(polygon[edge]);
    let b = Vec2::from_array(polygon[(edge + 1) % polygon.len()]);
    let along = (b - a).normalize();
    let at = a + along * door.along;
    let out = -along.perp() * plan::signed_area(polygon).signum();
    Transform::from_xyz(at.x, door.min_y(), at.y)
        .with_rotation(Quat::from_rotation_y(out.x.atan2(out.y)))
}

pub(super) fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
    palette: &mut Assets<StandardMaterial>,
    building: &Building,
    edge: usize,
    openings: &mut [FacadeOpening],
    #[cfg(test)] lift: f32,
) {
    let Some(door) = openings.iter_mut().find(|o| o.kind == OpeningKind::Door) else {
        return;
    };
    let pose = doorway(building, edge, door);
    #[cfg(test)]
    let pose =
        Transform::from_translation(pose.translation + Vec3::Y * lift).with_rotation(pose.rotation);
    let (width, height) = (door.width, door.height);
    // Let add_door_module keep the stone threshold and the dark backing
    // between planks. Its low lintel becomes the shelf over the lower leaf.
    door.center_y = door.min_y() + HALF_DOOR * 0.5;
    door.height = HALF_DOOR;

    // Like the window rooms, the recess would otherwise get full skylight.
    // The single tint multiplies the room, brick and ember vertex colours.
    let glow = palette.add(StandardMaterial {
        unlit: true,
        base_color: tint(OvenFire::Cold, 0.0),
        ..default()
    });
    let loaf = meshes.add(Sphere::new(1.0).mesh().uv(16, 8));
    // This lane is bare yard ground (y = -0.035). A short apron of setts
    // gives the spill a surface without extending a road or raising the walk.
    let mut apron = MeshData::default();
    add_surface_quad(
        &mut apron,
        -1.6,
        1.6,
        0.0,
        2.8,
        -0.008,
        FLOOR_TEXTURE_SPAN_METERS,
    );
    commands
        .spawn((
            Name::new("Quern's common oven"),
            pose,
            Visibility::default(),
        ))
        .with_children(|doorway| {
            doorway.spawn((
                Mesh3d(meshes.add(apron.into_mesh())),
                MeshMaterial3d(materials.cobbles.clone()),
            ));
            doorway.spawn((
                Mesh3d(meshes.add(woodwork(width, height).into_mesh())),
                MeshMaterial3d(materials.timber.clone()),
            ));
            doorway.spawn((
                Mesh3d(meshes.add(chamber(width, height).into_mesh())),
                MeshMaterial3d(glow.clone()),
            ));
            doorway.spawn((
                IronDoor,
                Mesh3d(meshes.add(iron_door().into_mesh())),
                MeshMaterial3d(materials.iron.clone()),
                Transform::from_translation(HINGE),
            ));
            doorway
                .spawn((Batch, Transform::default(), Visibility::Hidden))
                .with_children(|batch| {
                    for (x, z) in [
                        (-0.22, -0.65),
                        (0.0, -0.65),
                        (0.22, -0.65),
                        (-0.11, -0.78),
                        (0.11, -0.78),
                    ] {
                        batch.spawn((
                            Mesh3d(loaf.clone()),
                            MeshMaterial3d(materials.cloth_ochre.clone()),
                            Transform::from_xyz(x, HINGE.y + 0.066, z)
                                .with_scale(Vec3::new(0.105, 0.072, 0.086)),
                        ));
                    }
                });
            doorway.spawn((
                Hearth(glow),
                PointLight {
                    color: Color::srgb(1.0, 0.55, 0.19),
                    intensity: 0.0,
                    range: 6.5,
                    radius: 0.09,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.94, -0.285),
            ));
        });
}

fn woodwork(width: f32, height: f32) -> MeshData {
    let mut wood = MeshData::default();
    let plank = width / 7.0;
    for i in -3..=3 {
        add_oriented_box(
            &mut wood,
            Vec3::new(plank * i as f32, 0.56, -0.064),
            Vec3::new(plank * 0.5 - 0.004, 0.464, 0.049),
            Vec2::X,
        );
    }
    for side in [-1.0, 1.0] {
        add_oriented_box(
            &mut wood,
            Vec3::new(side * width * 0.5, height * 0.5, 0.0),
            Vec3::new(0.045, height * 0.5, 0.094),
            Vec2::X,
        );
    }
    add_oriented_box(
        &mut wood,
        Vec3::new(0.0, height + 0.07, 0.04),
        Vec3::new(width * 0.5 + 0.12, 0.07, 0.09),
        Vec2::X,
    );
    wood.set_brush([0.13, 0.15, 0.18]);
    for y in [0.26, 0.88] {
        add_oriented_box(
            &mut wood,
            Vec3::new(-0.20, y, -0.004),
            Vec3::new(0.43, 0.029, 0.012),
            Vec2::X,
        );
    }
    wood
}

/// Trace the same arch on the iron and on the fire behind it. The front
/// and back both matter as the iron turns from vertical to horizontal.
fn arch(mesh: &mut MeshData, base: Vec3, radius: f32) {
    let centre = base + Vec3::Y * SPRING;
    let lip = Vec3::Z * 0.015;
    add_oriented_box(
        mesh,
        base + Vec3::Y * (SPRING * 0.5),
        Vec3::new(radius, SPRING * 0.5, lip.z),
        Vec2::X,
    );
    for i in 0..BRICKS {
        let at = |i: usize| {
            centre + Vec2::from_angle(PI * i as f32 / BRICKS as f32).extend(0.0) * radius
        };
        let (a, b) = (at(i), at(i + 1));
        mesh.triangle([centre + lip, a + lip, b + lip], [Vec2::ZERO; 3], false);
        mesh.triangle([centre - lip, b - lip, a - lip], [Vec2::ZERO; 3], false);
        mesh.quad(
            [a + lip, a - lip, b - lip, b + lip],
            (a + b) * 0.5 - centre,
            [Vec2::ZERO; 4],
        );
    }
}

fn iron_door() -> MeshData {
    let mut iron = MeshData::default();
    arch(&mut iron, Vec3::ZERO, RADIUS);
    for x in [-0.10, 0.10] {
        add_oriented_box(
            &mut iron,
            Vec3::new(x, 0.49, 0.053),
            Vec3::new(0.016, 0.022, 0.04),
            Vec2::X,
        );
    }
    add_oriented_box(
        &mut iron,
        Vec3::new(0.0, 0.49, 0.10),
        Vec3::new(0.118, 0.02, 0.018),
        Vec2::X,
    );
    iron
}

fn chamber(width: f32, height: f32) -> MeshData {
    let mut room = MeshData::default();
    let half = width * 0.5;
    let top = HALF_DOOR + 0.14;
    let middle = (height + top) * 0.5;
    let rise = (height - top) * 0.5;
    room.set_brush([0.45, 0.38, 0.31]);
    add_oriented_box(
        &mut room,
        Vec3::new(0.0, middle, -0.97),
        Vec3::new(half, rise, 0.03),
        Vec2::X,
    );
    room.set_brush([0.22, 0.15, 0.12]);
    for side in [-1.0, 1.0] {
        add_oriented_box(
            &mut room,
            Vec3::new(side * (half + 0.012), middle, -0.48),
            Vec3::new(0.02, rise, 0.48),
            Vec2::X,
        );
    }
    add_oriented_box(
        &mut room,
        Vec3::new(0.0, height, -0.48),
        Vec3::new(half, 0.02, 0.48),
        Vec2::X,
    );
    room.set_brush([0.55, 0.38, 0.23]);
    add_oriented_box(
        &mut room,
        Vec3::new(0.0, top - 0.025, -0.49),
        Vec3::new(half, 0.026, 0.48),
        Vec2::X,
    );
    add_oriented_box(
        &mut room,
        Vec3::new(0.0, (top + HINGE.y) * 0.5, -0.70),
        Vec3::new(0.56, (HINGE.y - top) * 0.5, 0.26),
        Vec2::X,
    );

    // Narrow mortar joints separate the arch stones. A taller, brighter
    // keystone picks up the last light when the plate is back in place.
    let centre = Vec3::new(0.0, HINGE.y + SPRING, -0.57);
    let step = PI / BRICKS as f32;
    for i in 0..BRICKS {
        let cap = i == BRICKS / 2;
        let ray = |a| Vec2::from_angle(a).extend(0.0);
        let a = ray(i as f32 * step + 0.009);
        let b = ray((i + 1) as f32 * step - 0.009);
        let inner = RADIUS + 0.012;
        let outer = if cap { 0.57 } else { 0.534 };
        let warm = if cap {
            0.88
        } else {
            0.59 + 0.06 * ((i * 3) % 4) as f32
        };
        room.set_brush([warm, warm * 0.49, warm * 0.36]);
        let [ia, oa, ob, ib] = [
            centre + a * inner,
            centre + a * outer,
            centre + b * outer,
            centre + b * inner,
        ];
        let back = Vec3::NEG_Z * 0.37;
        room.quad([ia, oa, ob, ib], Vec3::Z, [Vec2::ZERO; 4]);
        room.set_brush([0.38, 0.15, 0.09]);
        room.quad([ob, oa, oa + back, ob + back], a + b, [Vec2::ZERO; 4]);
        room.set_brush([0.92, 0.61, 0.30]);
        room.quad([ia, ib, ib + back, ia + back], -a - b, [Vec2::ZERO; 4]);
    }
    room.set_brush([0.59, 0.28, 0.18]);
    for x in [-0.468, 0.468] {
        for i in 0..3 {
            add_oriented_box(
                &mut room,
                Vec3::new(x, HINGE.y + (i as f32 + 0.5) * SPRING / 3.0, -0.735),
                Vec3::new(0.066, SPRING / 6.0 - 0.004, 0.165),
                Vec2::X,
            );
        }
    }
    room.set_brush([2.4, 3.0, 3.1]);
    arch(&mut room, Vec3::new(0.0, HINGE.y, -0.90), RADIUS + 0.012);
    room
}

fn tint(fire: OvenFire, opening: f32) -> Color {
    if fire == OvenFire::Cold {
        return Color::linear_rgb(0.038, 0.031, 0.025);
    }
    Color::linear_rgb(
        0.16 + 1.64 * opening,
        0.039 + 0.54 * opening,
        0.009 + 0.08 * opening,
    )
}

fn baking(world: &cathedral_sim::World) -> bool {
    world
        .transform_jobs()
        .any(|job| job.producer.as_str() == "davqn" && job.spec_id == "bake_loaves")
}

#[allow(clippy::too_many_arguments)]
pub(super) fn animate(
    time: Res<Time>,
    fire: Res<OvenFire>,
    engine: Option<NonSend<LocalEngine>>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    mut hearth: Query<(&Hearth, &GlobalTransform, &mut PointLight)>,
    mut iron: Query<&mut Transform, With<IronDoor>>,
    mut batch: Query<&mut Visibility, With<Batch>>,
    mut palette: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((hearth, at, mut light)) = hearth.single_mut() else {
        return;
    };
    let opening = fire.opening(time.elapsed_secs_f64());
    // Banked coals show in the recess only. The six shadow views are
    // worthwhile during the spill, when a passer-by can cut across it.
    let shadows = opening > 0.0
        && !crate::scene::shadows_disabled()
        && camera
            .single()
            .is_ok_and(|eye| eye.translation().distance_squared(at.translation()) < 30.0 * 30.0);
    if light.shadow_maps_enabled != shadows {
        light.shadow_maps_enabled = shadows;
    }
    let intensity = 1_800_000.0 * opening;
    if fire.is_changed() || light.intensity != intensity {
        light.intensity = intensity;
        if let Some(mut room) = palette.get_mut(&hearth.0) {
            room.base_color = tint(*fire, opening);
        }
        if let Ok(mut door) = iron.single_mut() {
            door.rotation = Quat::from_rotation_x(1.51 * opening);
        }
    }

    // A cold start can have no flour. Never put a fictitious batch on
    // display or infer production from the contents of Averil's basket.
    let loaded = opening > 0.0 && engine.as_ref().and_then(|e| e.world()).is_some_and(baking);
    if let Ok(mut batch) = batch.single_mut() {
        batch.set_if_neq(if loaded {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cathedral_sim as sim;

    #[test]
    fn the_shipped_door_opens_onto_the_worksite_and_banks_again() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::materials::WindowGlassMaterial>()
            .init_resource::<crate::controller::CollisionWorld>()
            .insert_resource(OvenFire::Banked)
            .add_systems(Startup, super::super::build_city)
            .add_systems(Update, animate);
        app.update();
        let world = app.world_mut();
        let (at, hearth, light) = world
            .query::<(&ChildOf, &Hearth, &PointLight)>()
            .single(world)
            .unwrap();
        let pose = *world.get::<Transform>(at.parent()).unwrap();
        let worksite = pose.transform_point(Vec3::Z * 0.8);
        assert!(worksite.xz().distance(Vec2::new(-95.875, 324.875)) < 0.15);
        assert_eq!(light.intensity, 0.0);
        let glow = hearth.0.clone();
        let colour = |world: &World| {
            world
                .resource::<Assets<StandardMaterial>>()
                .get(&glow)
                .unwrap()
                .base_color
                .to_linear()
        };
        let dim = colour(world);
        let mut door = world.query_filtered::<&Transform, With<IronDoor>>();
        let mut lamp = world.query_filtered::<&PointLight, With<Hearth>>();
        assert_eq!(
            *door.single(world).unwrap(),
            Transform::from_translation(HINGE)
        );
        let now = world.resource::<Time>().elapsed_secs_f64();
        app.insert_resource(OvenFire::Open(now - 1.0));
        app.update();
        let down = door.single(app.world()).unwrap();
        assert_eq!(down.translation, HINGE);
        assert!((down.rotation * Vec3::Y).z > 0.99);
        assert!(lamp.single(app.world()).unwrap().intensity > 0.0);
        let bright = colour(app.world());
        assert!(
            bright.red > 5.0 * dim.red && bright.red > bright.green && bright.green > bright.blue
        );
        app.insert_resource(OvenFire::Banked);
        app.update();
        assert_eq!(colour(app.world()), dim);
        assert_eq!(door.single(app.world()).unwrap().rotation, Quat::IDENTITY);
        assert_eq!(lamp.single(app.world()).unwrap().intensity, 0.0);
        app.insert_resource(OvenFire::Cold);
        app.update();
        assert!(colour(app.world()).red < dim.red);
    }

    #[test]
    fn a_real_batch_disappears_when_averil_finishes_it() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let seed = cathedral_backends::world_data::load_world_seed(
            &root.join("assets"),
            &root.join("lore"),
        )
        .unwrap();
        let mut world = sim::build_world(&seed, sim::WorldConfig::default());
        let food: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/world/food.json")).unwrap();
        let plan = food["production_plans"]
            .as_array()
            .unwrap()
            .iter()
            .find(|plan| plan["producer"] == "davqn")
            .unwrap();
        let recipe = &plan["transforms"][0];
        assert_eq!(recipe["anchor_actor"], "danqn");
        let baker = sim::ActorId::from_raw("davqn");
        let flour: sim::StockSpec = serde_json::from_value(recipe["consumes"][0].clone()).unwrap();
        let loaves: sim::StockSpec = serde_json::from_value(recipe["produces"][0].clone()).unwrap();
        let before = world.held_quantity(&baker, &loaves.matcher());
        assert!(!baking(&world));
        let item_id = world.add_stock(&baker, &flour, "oven-test").unwrap();
        world
            .start_transform_job(sim::TransformJob {
                job_id: "oven-test-batch".into(),
                spec_id: recipe["id"].as_str().unwrap().into(),
                producer: baker.clone(),
                production_day: 2,
                start_slot: 0,
                inputs: vec![sim::ReservedInput {
                    item_id,
                    quantity: flour.quantity,
                }],
                outputs: vec![loaves.clone()],
                progress_work_minutes: 0.0,
            })
            .unwrap();
        assert!(baking(&world));
        assert_eq!(world.held_quantity(&baker, &loaves.matcher()), before);
        world.complete_transform_job(&baker, 2).unwrap();
        assert!(!baking(&world));
        assert_eq!(
            world.held_quantity(&baker, &loaves.matcher()),
            before + loaves.quantity
        );
    }
}
