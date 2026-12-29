use super::*;
use crate::{
    city::{build_city, terrain_trial::View},
    controller::EYE_OFFSET,
    mesh_batch::IDLE_BATCH_VERTICES,
};
use bevy::{
    asset::AssetPlugin, camera::CameraProjection, ecs::system::SystemState,
    mesh::VertexAttributeValues, time::TimeUpdateStrategy,
};
use cathedral_sim::{NavData, WALK_Y};

const EYE: f32 = WALK_Y as f32 + EYE_OFFSET;

fn navigation() -> Navigation {
    Navigation(
        NavData::from_parts(
            include_str!("../../../assets/world/navigation.json"),
            include_bytes!("../../../assets/world/navigation.bin"),
        )
        .unwrap(),
    )
}

struct Scene {
    app: App,
    camera: Entity,
    hen: Entity,
}

impl Scene {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::materials::WindowGlassMaterial>()
            .init_resource::<CollisionWorld>()
            .insert_resource(navigation())
            .insert_resource(WorldClockState {
                present: true,
                day: 2,
                ..default()
            })
            .insert_resource(TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(50),
            ))
            .add_systems(Startup, build_city);
        install(&mut app);
        let camera = app
            .world_mut()
            .spawn((PlayerCamera, GlobalTransform::IDENTITY, Frustum::default()))
            .id();
        app.update();
        let world = app.world_mut();
        let hen = world
            .query_filtered::<Entity, With<MissingHen>>()
            .single(world)
            .unwrap();
        Self { app, camera, hen }
    }

    fn look(&mut self, eye: Vec3, target: Vec3) {
        let camera =
            GlobalTransform::from(Transform::from_translation(eye).looking_at(target, Vec3::Y));
        let view = PerspectiveProjection {
            fov: 70.0_f32.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            ..default()
        }
        .compute_frustum(&camera);
        self.app
            .world_mut()
            .entity_mut(self.camera)
            .insert((camera, view));
        self.app.update();
    }

    fn visit(&self) -> Option<&Visit> {
        self.app
            .world()
            .get::<MissingHen>(self.hen)
            .unwrap()
            .visit
            .as_ref()
    }

    fn drawn(&self) -> bool {
        let world = self.app.world();
        let handle = &world.get::<Mesh3d>(self.hen).unwrap().0;
        world
            .resource::<Assets<Mesh>>()
            .get(handle)
            .unwrap()
            .count_vertices()
            > IDLE_BATCH_VERTICES
    }

    fn approach(&mut self, from: Vec3, side: Vec3) -> Vec3 {
        // The last step crosses the startle radius. A second approach must
        // work even while she is still looking back from the first.
        let eye = |distance: f32| (from + side * distance).with_y(EYE);
        let nav = &self.app.world().resource::<Navigation>().0;
        assert!(nav.segment_walkable_exact(eye(2.2).as_dvec3(), eye(1.7).as_dvec3()));
        self.look(eye(2.2), from);
        assert!(self.visit().unwrap().flight.is_none());
        self.look(eye(1.7), from);
        let to = self
            .visit()
            .unwrap()
            .flight
            .as_ref()
            .expect("a close step starts a hop")
            .to;
        assert!(to.xz().distance((from - side * 3.0).xz()) < 0.001);
        for _ in 0..9 {
            self.app.update();
            let bird = self.visit().unwrap();
            assert!(
                !self
                    .app
                    .world()
                    .resource::<CollisionWorld>()
                    .contains_point(bird.feet + Vec3::Y * 0.06)
            );
        }
        assert!(self.visit().unwrap().feet.y > (from.y + to.y) * 0.5 + 0.7);
        assert!(self.drawn());
        for _ in 0..20 {
            self.app.update();
        }
        let bird = self.visit().unwrap();
        assert!(bird.flight.is_none() && bird.watch > 0.0);
        assert_eq!(bird.feet, to);
        assert!(bird.facing.dot(side.xz()) > 0.99);
        to
    }
}

#[test]
fn every_perch_has_support_and_a_clear_escape_in_the_built_city() {
    let mut scene = Scene::new();
    let world = scene.app.world_mut();
    let mut params = SystemState::<Street>::new(world);
    let mut batches = world.query::<(&Name, &Transform, &Mesh3d)>();
    let street = params.get(world).unwrap();
    let nav = &street.nav.as_ref().unwrap().0;
    let spots = &street.perches.spots;
    assert_eq!(spots.len(), DOORS.len() + 2);
    let terraced = NavData::terraced().unwrap();
    for name in nav.cleared_props().iter().chain(terraced.cleared_props()) {
        let house = name.split('.').next().unwrap();
        assert!(!DOORS.contains(&house), "her cask by {house} is in the way");
    }
    let gaunt = nav
        .node_point(nav.place("Gaunt Passage").unwrap().node)
        .as_vec3();
    assert!(gaunt.xz().distance(GAUNT_BASE.xz()) < 2.0);
    let meshes = world.resource::<Assets<Mesh>>();
    for (i, spot) in spots.iter().enumerate() {
        let from = spot.feet;
        assert!(
            spots[..i]
                .iter()
                .all(|other| other.feet.distance(from) > 1.0)
        );
        assert!(!street.collision.contains_point(from + Vec3::Y * 0.1));
        if street.perches.platform.contains(from.xz()) {
            assert!(street.collision.contains_point(from - Vec3::Y * 0.01));
            assert!(!nav.is_walkable(from.x as f64, from.z as f64));
        } else {
            // Read the top disc in the actual tiled cooperage, including
            // its tile transform. A bare point of walkable ground won't do.
            assert!(
                batches.iter(world).any(|(name, frame, mesh)| {
                    if !name.as_str().starts_with("Street props: cooperage") {
                        return false;
                    }
                    let attribute = meshes
                        .get(&mesh.0)
                        .unwrap()
                        .attribute(Mesh::ATTRIBUTE_POSITION);
                    let Some(VertexAttributeValues::Float32x3(vertices)) = attribute else {
                        return false;
                    };
                    vertices
                        .iter()
                        .any(|&v| frame.transform_point(Vec3::from_array(v)).distance(from) < 0.001)
                }),
                "no barrel lid under {from:?}"
            );
        }
        let to = street
            .escape(from, -spot.facing)
            .unwrap_or_else(|| panic!("no escape from {from:?}"));
        assert!((2.49..3.01).contains(&from.xz().distance(to.xz())));
        if to.y != STAGE {
            let on = past_the_cask(nav, from, to);
            assert!(nav.segment_walkable_exact(on.as_dvec3(), to.as_dvec3()));
            // She does not come down in the middle of another cask, nor on this one.
            assert!(nav.is_walkable(to.x.into(), to.z.into()));
        }
    }
}

#[test]
fn two_approaches_then_the_same_bird_on_tomorrows_platform() {
    let mut scene = Scene::new();
    let barrel = GAUNT_BASE + Vec3::Y * LID;
    let eye = (barrel + Vec3::Z * 3.2).with_y(EYE);
    scene.look(eye, barrel);
    assert!(
        scene.visit().is_none() && !scene.drawn(),
        "no pop into view"
    );
    scene.look(eye, eye + Vec3::Z);
    scene.look(eye, barrel);
    assert_eq!(scene.visit().unwrap().feet, barrel);
    assert!(scene.drawn());
    scene.look(eye.with_z(barrel.z + 1.0).with_y(6.0), barrel);
    assert!(scene.visit().unwrap().flight.is_none(), "flying overhead");
    let landed = scene.approach(barrel, Vec3::Z);
    assert!((landed.y + 0.035).abs() < 0.001, "bare yard ground");
    let second = scene.approach(landed, Vec3::Z);

    let stage = Vec3::new(10.9, STAGE, -163.6);
    let square = (stage + Vec3::Z * 3.2).with_y(EYE);
    scene.look(square, square + Vec3::Z);
    assert!(!scene.drawn());
    scene.look((second + Vec3::Z * 3.0).with_y(EYE), second);
    assert_eq!(
        scene.visit().unwrap().feet,
        second,
        "keeps the landing across a trip"
    );
    scene
        .app
        .world_mut()
        .resource_mut::<WorldClockState>()
        .office = Office::Lamplight;
    scene.app.update();
    assert!(scene.drawn(), "the bell must not make her vanish in view");
    scene.look(square, square + Vec3::Z);
    assert!(scene.visit().is_none() && !scene.drawn());
    scene.app.insert_resource(WorldClockState {
        present: true,
        day: 3,
        office: Office::HighWick,
        ..default()
    });
    scene.look(eye, eye + Vec3::Z);
    assert!(scene.visit().is_none(), "skip yesterday's perch");
    scene.look(square, square + Vec3::Z);
    scene.look(square, stage);
    let first = scene.visit().unwrap().feet;
    assert!(first.distance(stage) < 0.001 && scene.drawn());
    let next = scene.approach(first, Vec3::Z);
    assert_eq!(next.y, STAGE);
    scene.look((next - Vec3::X * 2.3).with_y(EYE), next);
    for _ in 0..4 {
        scene.app.update();
    }
    assert!(scene.visit().unwrap().facing.x < -0.99, "tracks a sidestep");
    assert_eq!(scene.approach(next, Vec3::NEG_X).y, STAGE);
    scene.app.world_mut().write_message(WorldLoaded);
    scene.look(square, stage);
    assert!(scene.visit().is_none() && !scene.drawn());
}

fn perched() -> Visit {
    Visit {
        day: 2,
        perch: 0,
        feet: GAUNT_BASE + Vec3::Y * LID,
        facing: Vec2::X,
        flight: None,
        armed: true,
        watch: 0.0,
    }
}

#[test]
fn a_screen_blocks_the_approach_and_a_low_beam_blocks_the_arc() {
    // Keep the shipped street grid. Add two obstacles that the grid
    // cannot know about, then follow her so closely she lands at our feet.
    let plan = crate::city::plan::load();
    let mut world = World::new();
    world.insert_resource(Perches::new(
        &plan,
        &mut MeshData::default(),
        &mut MeshData::default(),
        None,
    ));
    world.insert_resource(crate::city::cut_margin_profile(&plan));
    world.insert_resource(CobbleRoadNetwork::from_roads(&plan.roads));
    world.insert_resource(navigation());
    let mut collision = CollisionWorld::default();
    collision.add_box(vec3(-160., 0., 14.3), vec3(-158., 2., 14.4));
    collision.add_box(vec3(-160., 1.18, 12.0), vec3(-158., 1.80, 12.3));
    world.insert_resource(collision);
    let mut params = SystemState::<Street>::new(&mut world);
    let mut bird = perched();
    let near = (bird.feet + Vec3::Z * 1.6).with_y(EYE);
    {
        let street = params.get(&world).unwrap();
        bird.advance(&street, near, 0.05);
        assert!(bird.armed && bird.flight.is_none());
        assert!(
            street
                .landing(bird.feet, bird.feet.xz() - Vec2::Y * 3.0)
                .is_none()
        );
    }
    world.insert_resource(CollisionWorld::default());
    let street = params.get(&world).unwrap();
    bird.advance(&street, near, 0.05);
    let following = near - Vec3::Z * 3.0;
    bird.advance(&street, following, FLIGHT_S);
    let landed = bird.feet;
    for _ in 0..100 {
        bird.advance(&street, following, 0.05);
        assert!(bird.flight.is_none() && bird.feet == landed);
    }
    bird.advance(&street, near, 0.1);
    bird.advance(&street, following, 0.1);
    assert!(bird.flight.is_some());
}

#[test]
fn beak_reaches_the_lid_and_both_wings_open_and_beat() {
    let pose = |time: f32, flight: Option<f32>| {
        let mut bird = perched();
        bird.feet = Vec3::ZERO;
        bird.flight = flight.map(|t| Flight {
            from: Vec3::ZERO,
            to: Vec3::X * 3.0,
            elapsed: t * FLIGHT_S,
        });
        let mut mesh = BatchScratch::default();
        model::draw(&mut mesh, &bird, time);
        let count = mesh.positions.len();
        assert_eq!(
            (mesh.normals.len(), mesh.colors.len(), mesh.uvs.len()),
            (count, count, count)
        );
        assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
        assert!(
            mesh.normals
                .iter()
                .all(|&v| Vec3::from_array(v).is_normalized())
        );
        assert!(
            mesh.positions
                .iter()
                .all(|&v| Vec3::from_array(v).is_finite())
        );
        mesh.positions
    };
    let standing = pose(0., None);
    assert!(
        standing
            .iter()
            .all(|&[_, y, z]| y >= -0.001 && z.abs() < 0.16)
    );
    let touching = |p: &[f32; 3]| p[0] > 0.24 && p[1].abs() < 0.004;
    assert!(!standing.iter().any(touching));
    assert!(pose(0.85, None).iter().any(touching));
    let beak = (0..standing.len())
        .max_by(|&a, &b| standing[a][0].total_cmp(&standing[b][0]))
        .unwrap();
    assert!(
        pose(3.9, None)[beak][2].abs() > 0.06,
        "turns her head between pecks"
    );
    let open = pose(0., Some(0.5));
    let up = pose(0., Some(5.0 / 12.0));
    let down = pose(0., Some(7.0 / 12.0));
    for side in [-1.0, 1.0] {
        assert!(open.iter().any(|p| p[2] * side > 0.42));
        assert!(up.iter().any(|p| p[2] * side > 0.25 && p[1] > 0.4));
        assert!(down.iter().any(|p| p[2] * side > 0.25 && p[1] < 0.1));
    }
}

/// Off her lid in Gaunt Passage and off the crier's boards. A street that knows of no
/// heights lets her drop through the ground.
#[test]
fn she_lands_on_the_street_of_the_terraced_city() {
    let plan = crate::city::plan::load();
    let view = View::terraces();
    let mut world = World::new();
    world.insert_resource(Perches::new(
        &plan,
        &mut MeshData::default(),
        &mut MeshData::default(),
        Some(&view),
    ));
    world.insert_resource(CutMarginProfile::default());
    world.insert_resource(CobbleRoadNetwork::from_roads(&plan.roads));
    world.insert_resource(navigation());
    world.insert_resource(CollisionWorld::default());
    world.insert_resource(view);
    let mut params = SystemState::<Street>::new(&mut world);
    {
        let street = params.get(&world).unwrap();
        let view = world.resource::<View>();
        let [lid, boards] = [0, 1].map(|i| {
            let Perch { feet, facing } = street.perches.spots[i];
            (feet, street.escape(feet, -facing).expect("a way down"))
        });
        let over = lid.1.y - view.ground(lid.1.xz());
        assert!((-0.036..0.025).contains(&over), "{lid:?}: {over:.3}");
        assert!(
            lid.1.y > 10. && (lid.0.y - lid.1.y - LID).abs() < 0.5,
            "{lid:?}"
        );
        assert!(boards.0.y > 15. && boards.1.y == boards.0.y, "{boards:?}");

        // The bank of the Cut is stone all the way up, with no paving on top.
        let bank = (-460..-200)
            .flat_map(|z| (-226..-200).map(move |x| Vec2::new(x as f32, z as f32)))
            .find(|&at| view.bank(at) > 0.2)
            .expect("the Cut has a bank");
        assert_eq!(street.ground(bank), view.ground(bank) + view.bank(bank));
    }
    world.remove_resource::<View>();
    let street = params.get(&world).unwrap();
    let Perch { feet, facing } = street.perches.spots[0];
    let to = street.escape(feet, -facing).expect("a way down");
    assert!(feet.y - to.y > 10., "{feet} {to}");
}
