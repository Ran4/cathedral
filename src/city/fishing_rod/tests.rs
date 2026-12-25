use super::*;
use crate::{
    city::{build_city, coswald, create_materials, plan, point_in_polygon, terrain_trial::View},
    controller::{CollisionWorld, EYE_OFFSET, WALK_BAND_HI, WALK_BAND_LO},
    materials::WindowGlassMaterial,
};
use bevy::{
    asset::AssetPlugin,
    camera::visibility::VisibilityPlugin,
    ecs::system::SystemState,
    math::{vec2, vec3},
    mesh::skinning::SkinnedMeshInverseBindposes,
    picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastVisibility},
};
use cathedral_sim::{NavData, Office, WALK_Y, WorldClock};

fn scene() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        VisibilityPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .init_asset::<StandardMaterial>();
    install(&mut app);
    app
}

fn rig_only() -> App {
    let mut app = scene();
    app.add_systems(
        Startup,
        |mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>| {
            spawn(&mut commands, &mut meshes, &default(), None);
        },
    );
    app
}

fn visible(app: &mut App) -> (Catch, Entity) {
    app.update();
    let world = app.world_mut();
    let mut q = world.query::<(&Catch, Entity, &InheritedVisibility, &Mesh3d)>();
    assert_eq!(q.iter(world).count(), 5);
    let mut active = q.iter(world).filter(|(_, _, shown, _)| shown.get());
    let (&catch, id, _, handle) = active.next().expect("bare hook");
    assert!(active.next().is_none(), "multiple catches");
    assert!(world.resource::<Assets<Mesh>>().get(&handle.0).is_some());
    (catch, id)
}

#[test]
fn exactly_one_catch_through_midnight_wraparound_and_clock_jumps() {
    use Catch::*;
    let mut app = rig_only();
    let shoe = visible(&mut app);
    assert_eq!(shoe.0, Shoe);
    app.insert_resource(WorldClockState::default());
    assert_eq!(visible(&mut app), shoe);
    let clock = WorldClock::new(3600., Office::HighWick, 4, 0.05);
    let at = |app: &mut App, now| {
        let t = clock.at(now);
        app.insert_resource(WorldClockState {
            present: true,
            day: t.day,
            fraction: t.fraction,
            weekday: t.weekday,
            office: t.office,
            brightness: clock.brightness(now),
            ..default()
        });
        visible(app)
    };
    let glove = at(&mut app, 0.);
    assert_eq!(glove.0, Glove);
    for (i, pair) in [Glove, Shoe, Key, Bottle, Pail, Glove, Shoe]
        .windows(2)
        .enumerate()
    {
        let midnight = 1800. + i as f64 * 3600.;
        assert_eq!(at(&mut app, midnight - 0.01).0, pair[0]);
        let next = at(&mut app, midnight);
        assert_eq!(next.0, pair[1]);
        assert_eq!(at(&mut app, midnight + 1800.), next);
    }
    assert_eq!(visible(&mut app), shoe);
    assert_eq!(at(&mut app, 103. * 3600.).0, Bottle);
    app.world_mut().remove_resource::<WorldClockState>();
    assert_eq!(visible(&mut app).0, Bottle);
    assert_eq!(at(&mut app, 0.), glove);
    assert_eq!(at(&mut app, -5. * 3600.), glove);
    assert_eq!(at(&mut app, -6. * 3600.).0, Pail);
}

#[test]
fn five_recognisable_profiles_rest_on_the_bend_and_clear_the_lane() {
    let mut app = rig_only();
    app.update();
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &Catch, &GlobalTransform, &Mesh3d)>();
    let mut state = SystemState::<MeshRayCast>::new(world);
    let mut rays = state.get(world).unwrap();
    let meshes = world.resource::<Assets<Mesh>>();
    assert_eq!(q.iter(world).count(), 5);
    for (entity, &catch, pose, handle) in q.iter(world) {
        let bend = pose.translation();
        assert!(bend.distance(vec3(-243.05, 2.82, -247.16)) < 0.001);
        let mesh = meshes.get(&handle.0).unwrap();
        let mut bottom = f32::INFINITY;
        let mut gap = f32::INFINITY;
        for triangle in mesh.triangles().unwrap() {
            let [a, b, c] = triangle.vertices;
            assert!(
                (b - a).cross(c - a).length_squared() > 0.,
                "{catch:?} at {a}"
            );
            for p in [a, b, c] {
                bottom = bottom.min(pose.transform_point(p).y);
                gap = gap.min(p.length());
            }
        }
        assert!(gap < 0.012, "{catch:?} misses the iron by {gap} m");
        assert!((2.412..2.52).contains(&bottom), "{catch:?} at {bottom}");

        // Shoot the actual triangles, including gaps only that object has.
        let only = |id| id == entity;
        let settings = MeshRayCastSettings::default()
            .with_visibility(RayCastVisibility::Any)
            .with_filter(&only);
        let mut solid = |x, y| {
            let ray = Ray3d::new(bend + vec3(x, y, 0.5), Dir3::NEG_Z);
            !rays.cast_ray(ray, &settings).is_empty()
        };
        match catch {
            Catch::Shoe => {
                // toe, daylight and the flapping sole
                assert!(solid(0.15, -0.243) && !solid(0.096, -0.289) && solid(0.067, -0.344));
            }
            Catch::Key => {
                assert!(solid(-0.045, -0.032) && !solid(0., -0.032));
                assert!(solid(0.07, -0.339) && !solid(0.07, -0.32));
            }
            Catch::Bottle => {
                assert!(solid(0.072, -0.25) && !solid(0.072, -0.12) && solid(0.021, -0.12));
            }
            Catch::Pail => {
                assert!(solid(-0.12, -0.205) && !solid(0., -0.085));
            }
            Catch::Glove => {
                assert!(solid(-0.118, -0.23) && !solid(0., -0.30));
                for x in [-0.065, -0.022, 0.022, 0.07] {
                    assert!(solid(x, -0.30), "missing finger at {x}");
                }
            }
        }
    }
}

#[test]
fn saddle_bites_the_real_sill_and_walkers_see_the_line_and_hook_from_both_sides() {
    let mut app = scene();
    app.init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city);
    assert_eq!(visible(&mut app).0, Catch::Shoe);
    let nav = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .unwrap();
    let city = plan::load();
    let green = city.sites.iter().find(|s| s.id == "marens_green").unwrap();
    let mut state = SystemState::<MeshRayCast>::new(app.world_mut());
    let world = app.world();
    let solids = world.resource::<CollisionWorld>();
    let mut rays = state.get(world).unwrap();
    let settings = MeshRayCastSettings::default().with_visibility(RayCastVisibility::Visible);
    let mut first = |from: Vec3, to: Vec3, expected: &str| {
        let ray = Ray3d::new(from, Dir3::new(to - from).unwrap());
        let (id, hit) = rays
            .cast_ray(ray, &settings)
            .first()
            .unwrap_or_else(|| panic!("nothing from {from} towards {to}"));
        let name = world.get::<Name>(*id).unwrap();
        assert!(
            name.starts_with(expected),
            "saw {name} from {from} towards {to}"
        );
        hit.point
    };

    // Sample both faces of the wooden saddle beside the lashings and the
    // timber it penetrates. The boards of the bridge stand at X = -246.30, and its
    // sill was hewn by hand.
    let rod = "Eel Bridge fishing rod";
    let edge = vec3(-246.30, 4.31, -247.30);
    let front = first(edge + Vec3::X * 0.6, edge, rod);
    let back = first(edge + Vec3::X * 0.01, edge + Vec3::X, rod);
    let sill = first(edge + Vec3::X * 0.19, edge, "Eel Bridge oak");
    assert!((sill.x + 246.17).abs() < 0.06 && back.x < sill.x && sill.x < front.x);
    let stud = vec3(-246.30, 4.66, -247.16);
    let post = first(stud + Vec3::X * 0.25, stud, "Eel Bridge oak");
    assert!((post.x + 246.18).abs() < 0.06);

    let under = vec3(-243.05, 2.40, -247.16);
    assert!(point_in_polygon(under.xz(), &green.polygon));
    let flag = first(under, under.with_y(0.), "Named paved places");
    assert!((flag.y - 0.012).abs() < 0.001);
    let walkable = |p: Vec3| {
        assert!(nav.is_walkable(p.x as f64, p.z as f64));
        assert!(!solids.blocks_walk_band(p.x, p.z, WALK_BAND_LO, WALK_BAND_HI));
    };
    walkable(under);

    for (x, z) in [(-240.8, -241.), (-241.55, -252.25), (-243.45, -245.66)] {
        let eye = vec3(x, WALK_Y as f32 + EYE_OFFSET, z);
        walkable(eye);
        // Aim through the cord above and below the float, the iron shank
        // and the upturned point. The very first surface must be the rig.
        for (x, y) in [
            (-243.10, 4.65),
            (-243.10, 3.37),
            (-243.10, 2.93),
            (-243.00, 2.87),
        ] {
            let aim = vec3(x, y, -247.16);
            let hit = first(eye, aim, rod);
            assert!(hit.distance(aim) < 0.04, "from {eye} to {aim} hit {hit}");
            assert!(
                solids
                    .nearest_ray_hit(eye, aim - eye, eye.distance(hit))
                    .is_none()
            );
        }
        first(eye, under.with_y(2.66), "Eel Bridge catch");
    }
}

/// Where a line along X through this height and this Z goes through the triangles.
fn crossings(all: &[[Vec3; 3]], y: f32, z: f32) -> Vec<f32> {
    let through = |[a, b, c]: &[Vec3; 3]| {
        let flat = |p: &Vec3| vec2(p.z, p.y);
        let (to_b, to_c) = (flat(b) - flat(a), flat(c) - flat(a));
        let at = vec2(z, y) - flat(a);
        let area = to_b.perp_dot(to_c);
        let (s, t) = (at.perp_dot(to_c) / area, to_b.perp_dot(at) / area);
        let within = s >= 0. && t >= 0. && s + t <= 1.;
        within.then(|| a.x + s * (b.x - a.x) + t * (c.x - a.x))
    };
    all.iter().filter_map(through).collect()
}

/// The bridge was once built anew and narrower, and it may be again. Wherever it stands, the
/// saddle of the rod is let into its sill, on the street and on the terraces.
#[test]
fn the_saddle_is_let_into_the_sill_in_both_cities() {
    for view in [None, Some(View::terraces())] {
        let mut app = scene();
        let world = app.world_mut();
        let assets = world.resource::<AssetServer>().clone();
        let city = create_materials(&assets, &mut Assets::default(), &mut Assets::default());
        let masonry = coswald::Stuff::new(&assets, &mut Assets::default());
        let mut meshes = Assets::<Mesh>::default();
        alder::spawn(
            &mut world.commands(),
            &mut meshes,
            &assets,
            &mut Assets::default(),
            &city,
            &masonry,
            &|at: Vec2| view.as_ref().map_or(0., |view| view.ground(at)),
            &|id: &str| view.as_ref().map_or(0., |view| view.town_lift(id)),
        );
        spawn(
            &mut world.commands(),
            &mut meshes,
            &default(),
            view.as_ref(),
        );
        world.flush();

        let (mut oak, mut rod) = (Vec::new(), Vec::new());
        let mut seat = Vec3::ZERO;
        let mut parts = world.query::<(&Name, &Transform, &Mesh3d)>();
        for (name, place, handle) in parts.iter(world) {
            let all = match name.as_str() {
                "Eel Bridge oak" => &mut oak,
                "Eel Bridge fishing rod" => &mut rod,
                _ => continue,
            };
            if name.as_str() == "Eel Bridge fishing rod" {
                seat = place.translation;
            }
            let mesh = meshes.get(&handle.0).unwrap();
            let triangles = mesh.triangles().unwrap();
            all.extend(triangles.map(|t| t.vertices.map(|p| place.transform_point(p))));
        }
        for z in [-0.23, -0.1, 0.1, 0.23] {
            let (y, z) = (seat.y - 0.06, seat.z + z);
            let near = |x: &f32| (x - seat.x).abs() < 0.5;
            let sill = crossings(&oak, y, z).into_iter().filter(near);
            let sill = sill.fold(f32::MIN, f32::max);
            let saddle = crossings(&rod, y, z);
            let back = saddle.iter().copied().fold(f32::MAX, f32::min);
            let front = saddle.iter().copied().fold(f32::MIN, f32::max);
            let climbs = view.is_some();
            assert!(
                back + 0.05 < sill && sill + 0.1 < front,
                "climbs={climbs}: the saddle from {back} to {front}, the sill at {sill}"
            );
        }
    }
}
