use super::*;
use crate::{
    city::{
        build_city,
        coswald::tests::cities,
        gates::{GateLeaf, RiverGateBar},
        plan,
        route_boards::RoadSupplyRouteBoard,
        segment_distance_squared,
    },
    controller::CollisionWorld,
    materials::WindowGlassMaterial,
    mesh_batch::IDLE_BATCH_VERTICES,
};
use bevy::{
    asset::AssetPlugin,
    math::vec3,
    mesh::{Indices, VertexAttributeValues},
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
    time::TimeUpdateStrategy,
};
use cathedral_sim as sim;
use std::{path::Path, sync::Arc, time::Duration};

fn city() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city)
        .add_systems(Update, animate);
    app.update();
    app
}

fn vertices<'a>(world: &'a World, mesh: &Mesh3d) -> &'a [[f32; 3]] {
    let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions")
    };
    points
}

/// How near the middle of a fire anything else is that the game draws, from just over the ground to over the
/// flames, up to `reach`.
fn nearest_drawn(world: &World, drawn: &[(&Mesh3d, &Transform)], foot: Vec3, reach: f32) -> f32 {
    let meshes = world.resource::<Assets<Mesh>>();
    let [low, high] = [vec3(-reach, 0.1, -reach), vec3(reach, 3.0, reach)].map(|at| foot + at);
    let mut nearest = reach;
    for (handle, pose) in drawn {
        let Some(mesh) = meshes.get(&handle.0) else {
            continue;
        };
        let points = vertices(world, handle);
        let to_city = pose.compute_affine();
        let city: Vec<Vec3> = points
            .iter()
            .map(|&at| to_city.transform_point3(at.into()))
            .collect();
        let ids: Vec<u32> = match mesh.indices() {
            Some(ids) => ids.iter().map(|id| id as u32).collect(),
            None => (0..points.len() as u32).collect(),
        };
        let beside = |corners: &&[u32]| {
            let [a, b, c] = [0, 1, 2].map(|k| city[corners[k] as usize]);
            a.min(b).min(c).cmple(high).all() && a.max(b).max(c).cmpge(low).all()
        };
        let near: Vec<u32> = ids
            .chunks_exact(3)
            .filter(beside)
            .flatten()
            .copied()
            .collect();
        if near.is_empty() {
            continue;
        }
        for height in 1..30 {
            for turn in 0..24 {
                let way = Quat::from_rotation_y(turn as f32 * TAU / 24.0) * Vec3::X;
                let ray = Ray3d::new(
                    foot + Vec3::Y * height as f32 * 0.1,
                    Dir3::new(way).unwrap(),
                );
                let hit = ray_mesh_intersection(
                    ray,
                    &to_city,
                    points,
                    None,
                    Some(&near),
                    None,
                    Backfaces::Include,
                );
                nearest = hit.map_or(nearest, |hit| nearest.min(hit.distance));
            }
        }
    }
    nearest
}

#[test]
fn five_grates_touch_ground_by_stone_clear_of_roads_and_swinging_leaves() {
    let mut app = city();
    let world = app.world_mut();
    let mut props = world.query::<(&Name, &Mesh3d, &Transform)>();
    let mut lights = world.query_filtered::<(&Name, &Transform), With<Fire>>();
    assert_eq!(lights.iter(world).count(), 5);
    let mut hinges = world.query_filtered::<(Entity, &Transform), With<GateLeaf>>();
    let mut parts = world.query::<(&ChildOf, &Transform, &Mesh3d)>();
    let mut bar = world.query_filtered::<&Transform, With<RiverGateBar>>();
    let mut boards = world.query::<(&RoadSupplyRouteBoard, &Transform)>();
    let mut all = world.query_filtered::<(Option<&Name>, &Mesh3d, &Transform), Without<ChildOf>>();
    // Not the fires themselves. What hangs on something else is not there yet, and the leaves come below.
    let own = [" iron fire basket", " firewood", "Gate flames and sparks"];
    let drawn = all.iter(world).filter(|(name, _, _)| {
        name.is_none_or(|name| !own.iter().any(|end| name.as_str().ends_with(end)))
    });
    let drawn: Vec<_> = drawn.map(|(_, mesh, pose)| (mesh, pose)).collect();
    let meshes = world.resource::<Assets<Mesh>>();
    let collision = world.resource::<CollisionWorld>();
    let plan = plan::load();
    let mut checked_leaves = 0;
    for (gate, stone) in [
        ("Wool Gate", Some((Vec3::NEG_X, "gate_wool_2", 1.0))),
        // It stands free between the towers, for the leaves cover their walls when they are open.
        ("Stone Gate", None),
        ("Harne Gate", Some((Vec3::X, "gate_harne_1", 1.0))),
        ("River Gate", Some((Vec3::NEG_X, "gate_river_1", 1.0))),
        // And here those who walk along the tower go between it and the fire.
        ("Reed Postern", Some((Vec3::NEG_X, "gate_reed_1", 4.5))),
    ] {
        let (_, light) = lights
            .iter(world)
            .find(|(name, _)| name.as_str().starts_with(gate))
            .unwrap();
        let at = light.translation;
        let (_, mesh, pose) = props
            .iter(world)
            .find(|(name, _, _)| {
                name.as_str().starts_with(gate) && name.as_str().ends_with("iron fire basket")
            })
            .unwrap();
        assert_eq!(pose.translation.xz(), at.xz());
        let points = vertices(world, mesh);
        let foot = points
            .iter()
            .map(|p| pose.translation.y + p[1])
            .fold(f32::INFINITY, f32::min);
        let rim = points
            .iter()
            .map(|p| Vec3::from_array(*p).xz().length())
            .fold(0., f32::max);
        assert!((foot - GROUND).abs() < 0.003 && (0.42..0.45).contains(&rim));
        assert!(!collision.contains_point(at));
        if let Some((wall, tower, reach)) = stone {
            let face = collision.nearest_ray_hit(at, wall, reach).unwrap();
            assert!(face > rim + 0.20);
            // A two-sided wall can stop the ray yet shade the back of the
            // stone. Check both winding and the actual interpolated normal.
            let ray = Ray3d::new(at, Dir3::new(wall).unwrap());
            let facing_fire = props.iter(world).any(|(name, handle, pose)| {
                // The walls of the great gates are their own (`gates/works.rs`), and the oldest has a foot
                // of boulders. The postern has the stone of the wall (`wall_stone.rs`).
                let city = name.as_str().starts_with("Limestone buildings [");
                let own = [" Gate walls", " Gate rubble", " Postern tower, stone"]
                    .map(|end| name.as_str().ends_with(end));
                if !city && !own.contains(&true) {
                    return false;
                }
                let mesh = meshes.get(&handle.0).unwrap();
                let Some(Indices::U32(ids)) = mesh.indices() else {
                    panic!("expected indexed limestone")
                };
                let normals = mesh
                    .attribute(Mesh::ATTRIBUTE_NORMAL)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                ray_mesh_intersection(
                    ray,
                    &pose.compute_affine(),
                    vertices(world, handle),
                    Some(normals),
                    Some(ids),
                    None,
                    Backfaces::Cull,
                )
                .is_some_and(|hit| {
                    (hit.distance - face).abs() < 0.01 && hit.normal.dot(-wall) > 0.98
                })
            });
            assert!(facing_fire, "{gate} must light the front of the stone");
            let building = plan.buildings.iter().find(|b| b.id == tower).unwrap();
            assert!(crate::city::point_in_polygon(
                (at + wall * (face + 0.1)).xz(),
                &building.polygon
            ));
        }
        if gate == "Wool Gate" {
            let (_, board) = boards
                .iter(world)
                .find(|(b, _)| b.location == "The Wool Gate")
                .unwrap();
            let gap = (at - board.translation).dot(*board.back()) - rim;
            println!("Wool Gate basket rim to board plane {gap:.2} m");
            assert!(gap > 10.0, "leave the map approach open");
        }
        let lintel = collision.nearest_ray_hit(at, Vec3::Y, 30.0);
        if gate == "Wool Gate" {
            assert!((at.y + lintel.unwrap() - 8.5).abs() < 0.01);
        } else {
            assert!(lintel.is_none(), "{gate} fire has something over it");
        }
        let mut clearance = f32::INFINITY;
        for road in &plan.roads {
            for segment in road.points.windows(2) {
                let d = segment_distance_squared(
                    at.xz(),
                    Vec2::from_array(segment[0]),
                    Vec2::from_array(segment[1]),
                )
                .sqrt();
                clearance = clearance.min(d - road.width_m * 0.5 - rim);
            }
        }
        println!("{gate} at {at:?}, road clearance {clearance:.2} m");
        assert!(clearance > 1.0);
        // Whoever keeps it when the leaves are shut is in the city, and so is the fire.
        let own = sim::gate_leaves::LEAVES.iter();
        for leaves in own.filter(|leaves| leaves.place.ends_with(gate)) {
            let within = leaves.within(at.as_dvec3()) as f32;
            assert!(within > rim + 1.0, "{gate} fire {within:.2} m within");
        }
        let nearest = nearest_drawn(world, &drawn, pose.translation, rim + 0.5);
        println!("{gate}: the nearest that is drawn is {nearest:.2} m from the middle");
        assert!(nearest > rim + 0.05, "{gate}: something stands in the fire");
        if gate == "Reed Postern" {
            // Whoever comes out of the passage has the fire to one side: a metre from it there is still wall.
            let aside = at + Vec3::Z * (rim + 1.0);
            let face = collision.nearest_ray_hit(aside, Vec3::NEG_X, 30.0).unwrap();
            assert!(face < 4.5, "the fire is before the passage: {face:.2} m");
        }
        if gate == "River Gate" {
            // The bar translates vertically, its entire sweep is in this slab.
            let bar = bar.single(world).unwrap();
            assert!((at.x - bar.translation.x).abs() > bar.scale.x * 0.5 + rim);
        }
        // Check the actual planks, straps and braces at both stops and
        // throughout the inward quarter-turn. Include the other leaf.
        for (entity, hinge) in hinges
            .iter(world)
            .filter(|(_, h)| h.translation.distance(at) < 40.0)
        {
            checked_leaves += 1;
            let members: Vec<_> = parts
                .iter(world)
                .filter(|(parent, _, _)| parent.parent() == entity)
                .map(|(_, part, mesh)| {
                    let ends = [Vec3::INFINITY, Vec3::NEG_INFINITY];
                    let corners = vertices(world, mesh).iter().map(|&at| Vec3::from(at));
                    let [low, high] =
                        corners.fold(ends, |[low, high], at| [low.min(at), high.max(at)]);
                    (part, low, high)
                })
                .collect();
            assert!(!members.is_empty());
            for step in 0..=24 {
                let q = Quat::IDENTITY.slerp(hinge.rotation, step as f32 / 24.0);
                let local = q.inverse() * (at - hinge.translation);
                for (part, low, high) in &members {
                    let own = part.rotation.inverse() * (local - part.translation) / part.scale;
                    let gap = (own - *high).max(*low - own).max(Vec3::ZERO) * part.scale;
                    assert!(gap.length() > rim + 0.3, "{gate} leaf at step {step}");
                }
            }
        }
    }
    assert_eq!(checked_leaves, 4);
    // Same corner as the audio measurement. The road approaches Harne
    // behind the tower before opening onto Renn's stand.
    let eye = Vec3::new(27.5, 1.56, -447.625);
    let to_post = Vec3::new(10.625, 1.56, -465.625) - eye;
    assert!(
        collision
            .nearest_ray_hit(eye, to_post, to_post.length())
            .is_some()
    );
}

/// No body stops anybody at a fire. So nobody has a way or a place through one of them, in either city: not along the
/// streets, however far to the side they keep, and not beside the wagons.
#[test]
fn nobody_goes_through_the_fires() {
    const RIM_M: f64 = 0.44;
    const BODY_M: f64 = 0.35;
    // As `World::lane_of` has them keep to the right at the most, in what a body leaves of the breadth.
    let aside = sim::LANE_KEEP_RIGHT_FRACTION + sim::LANE_JITTER_FRACTION;
    let level = include_str!("../../../assets/world/navigation.json");
    let climbs = include_str!("../../../assets/world/terraces/navigation.json");
    for ((city, view, nav), json) in cities().into_iter().zip([level, climbs]) {
        let net: serde_json::Value = serde_json::from_str(json).unwrap();
        let edges: Vec<(usize, usize, f64)> = serde_json::from_value(net["edges"].clone()).unwrap();
        assert!(edges.len() > 5_000);
        let flat = |at: sim::Vec3| bevy::math::DVec2::new(at.x, at.z);
        let node = |node: usize| bevy::math::DVec2::from(nav.node_xz(node));
        for (gate, fire) in BASKETS {
            // All three feet are on the ground there, for the whole basket has one height.
            let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
            for foot in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let step = ground(fire.xz() + foot * 0.35) - ground(fire.xz());
                assert!(step.abs() < 0.03, "{city:?} {gate}: a foot {step} m off");
            }
            let fire = fire.xz().as_dvec2();
            let from = |a: bevy::math::DVec2, b: bevy::math::DVec2| {
                let along = ((fire - a).dot(b - a) / a.distance_squared(b).max(1e-9)).clamp(0., 1.);
                fire.distance(a.lerp(b, along))
            };
            let ways = edges.iter().map(|&(a, b, half)| {
                from(node(a), node(b)) - aside * (half - BODY_M).max(0.0) - BODY_M - RIM_M
            });
            let way = ways.fold(f64::INFINITY, f64::min);
            let spots = nav.resident_places().patches.iter().flat_map(|p| &p.spots);
            let posts = sim::gate_leaves::LEAVES.iter().map(|gate| gate.post);
            let places = spots.map(|spot| spot.position()).chain(posts);
            let place = places.map(|at| flat(at).distance(fire) - BODY_M - RIM_M);
            let place = place.fold(f64::INFINITY, f64::min);
            let walks = sim::round::wagon_days(&nav).expect("both gates and every stand");
            let legs = walks.iter().flat_map(|walk| walk.windows(2));
            let wagon = legs.map(|leg| from(flat(leg[0]), flat(leg[1])) - RIM_M);
            let wagon = wagon.fold(f64::INFINITY, f64::min);
            println!(
                "{gate} {city:?}: {way:.2} m to whoever walks, {place:.2} to who stands, {wagon:.2} to a wagon"
            );
            assert!(way > 0.2 && place > 0.2 && wagon > 1.6, "{city:?} {gate}");
        }
    }
}

fn projection(clock: sim::WorldClock, now: f64) -> WorldClockState {
    let t = clock.at(now);
    WorldClockState {
        present: true,
        day: t.day,
        fraction: t.fraction,
        weekday: t.weekday,
        office: t.office,
        brightness: clock.brightness(now),
        seconds_per_day: clock.seconds_per_day(),
        scale: clock.scale(),
    }
}

#[test]
fn the_five_hour_fade_crosses_midnight_and_reconciles_clock_jumps() {
    let clock = sim::WorldClock::new(86_400.0, Office::Waning, 2, 0.05);
    let at = |hour: f64| flame(Some(&projection(clock, (hour - 15.0) * 3600.0)));
    assert_eq!(flame(None), None);
    assert_eq!(flame(Some(&WorldClockState::default())), None);
    assert_eq!(at(17.999), None);
    assert_eq!(at(18.0), Some(1.0));
    for minute in 0..=300 {
        let hour = 21.0 + minute as f64 / 60.0;
        assert!((at(hour).unwrap() - (1.0 - minute as f32 / 300.0)).abs() < 1e-6);
    }
    assert_eq!(at(28.999), Some(0.0));
    assert_eq!(at(29.0), None);
    assert_eq!(at(36.0), None);
    assert_eq!(at(19.0), Some(1.0));
}

#[test]
fn sparks_and_light_move_then_leave_red_coals_and_cold_iron() {
    let mut app = city();
    let clock = sim::WorldClock::new(3600.0, Office::Lamplight, 2, 0.05);
    let mut lights = app
        .world_mut()
        .query_filtered::<(&PointLight, &Visibility, &Children), With<Fire>>();
    let mesh = app
        .world_mut()
        .query_filtered::<&Mesh3d, With<Flames>>()
        .single(app.world())
        .unwrap()
        .clone();
    let points = |app: &App| vertices(app.world(), &mesh).to_vec();
    assert_eq!(points(&app).len(), IDLE_BATCH_VERTICES);
    let mut evening = Vec::new();
    for (hour, heat) in [(20., 1.), (20., 1.), (24., 0.4), (26., 0.), (30., -1.)] {
        app.insert_resource(projection(clock, (hour - 18.0) * 150.0));
        app.update();
        let frame = points(&app);
        let sparks = BASKETS.map(|(gate, at)| {
            let high = frame
                .iter()
                .map(|v| Vec3::from_array(*v))
                .filter(|p| p.xz().distance(at.xz()) < 0.7 && p.y > 2.05)
                .collect::<Vec<_>>();
            assert_eq!(!high.is_empty(), heat == 1.0, "{gate} at {hour}");
            high
        });
        assert_eq!(frame.len() == IDLE_BATCH_VERTICES, heat <= 0.0);
        let mut readings = Vec::new();
        for (light, visibility, children) in lights.iter(app.world()) {
            assert!(!light.shadow_maps_enabled && !light.contact_shadows_enabled);
            assert_eq!(*visibility == Visibility::Hidden, heat < 0.);
            assert!(app.world().get::<Mesh3d>(children[0]).is_some());
            let tint = light.color.to_srgba();
            match heat {
                1.0 => {
                    assert!((290_000.0..410_000.0).contains(&light.intensity));
                    assert!(tint.green > 0.5 && light.range >= 8.0);
                }
                0.4 => assert!((100_000.0..190_000.0).contains(&light.intensity)),
                0.0 => {
                    assert!(tint.red > 5.0 * tint.green && light.range < 2.5);
                    assert_eq!(light.intensity, 12_000.0);
                }
                _ => assert_eq!(light.intensity, 0.0),
            }
            readings.push(light.intensity);
        }
        assert_eq!(readings.len(), 5);
        if heat == 1.0 {
            assert!(readings.windows(2).any(|p| p[0] != p[1]));
            evening.push((readings, sparks));
        }
    }
    for i in 0..5 {
        assert_ne!(evening[0].0[i], evening[1].0[i]);
        assert_ne!(evening[0].1[i], evening[1].1[i]);
    }

    // At the normal player spawn every gate is beyond the fog. Moving
    // into the vault should bring back just the one plume immediately.
    let eye = Vec3::new(0.0, 1.56, 95.0);
    let camera = app
        .world_mut()
        .spawn((
            Camera3d::default(),
            Transform::from_translation(eye),
            GlobalTransform::from_translation(eye),
        ))
        .id();
    app.insert_resource(projection(clock, 300.0));
    app.update();
    assert_eq!(points(&app).len(), IDLE_BATCH_VERTICES);
    for (gate, at) in BASKETS {
        let eye = at + Vec3::Y;
        app.world_mut().entity_mut(camera).insert((
            Transform::from_translation(eye),
            GlobalTransform::from_translation(eye),
        ));
        app.update();
        let frame = points(&app);
        assert!(frame.len() > IDLE_BATCH_VERTICES, "{gate}");
        assert!(
            frame
                .iter()
                .all(|p| Vec3::from_array(*p).xz().distance(at.xz()) < 0.7)
        );
    }
}

#[test]
fn renn_skell_harne_round_trip_on_the_shipped_clock() {
    use sim::MOVEMENT_TICK_SECONDS as DT;
    use sim::round::motion::MotionCause;

    // Load the complete town and keep it throughout. Removing even one of
    // the usual well keepers can replace somebody else's entire round.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed =
        cathedral_backends::world_data::load_world_seed(&root.join("assets"), &root.join("lore"))
            .unwrap();
    let nav = Arc::new(
        sim::NavData::from_parts(
            include_str!("../../../assets/world/navigation.json"),
            include_bytes!("../../../assets/world/navigation.bin"),
        )
        .unwrap()
        .with_rooms(sim::rooms::ROOMS_JSON)
        .unwrap(),
    );
    let mut world = sim::build_world(&seed, sim::WorldConfig::default());
    world.nav = Some(nav.clone());
    world.shelters = Arc::new(
        sim::ShelterMap::from_json_str(include_str!("../../../assets/world/shelters.json"))
            .unwrap(),
    );
    // This is the ordinary start, including the actual weather and needs.
    // Neither the short photographic clock nor a longer day can show
    // whether the guard is still standing his post when the fire lights.
    let defaults: crate::config::AppConfig =
        ron::from_str(include_str!("../../../default_config.ron")).unwrap();
    let c = defaults.smart_actors.clock;
    let clock = sim::WorldClock::new(
        c.seconds_per_day,
        Office::from_config_name(&c.start_office).unwrap(),
        c.start_day,
        c.night_brightness,
    );
    assert_eq!(clock.at(0.0).office, Office::Dayspring);
    assert_eq!((clock.seconds_per_day(), clock.scale()), (3600.0, 1.0));
    let weather = sim::WeatherTimeline::new(sim::WeatherConfig {
        enabled: defaults.weather.enabled,
        seed: defaults.weather.seed,
        mode: sim::WeatherMode::from_config_name(&defaults.weather.mode).unwrap(),
        frequency: defaults.weather.frequency,
    });
    world.current_weather = Some(weather.sample(clock.game_days(0.0)));
    let id = sim::ActorId::from_raw("hrnsk");
    let player = sim::ActorId::from_raw("player");
    let stage = world.characters[&player].position_m();
    let start = world.characters[&id].position_m();
    assert!(start.distance(sim::Vec3::new(-287.5732, 0.91, -131.4268)) < 0.001);
    let mut round = sim::Round::new();
    round.seed(&mut world, &nav, 0.0, &clock);
    world.door_states = nav.rooms().initial_states();
    assert_eq!(round.sources().len(), 9);
    assert!(
        round
            .sources()
            .iter()
            .all(|s| s.keeper.is_some() && s.keeper.as_ref() != Some(&id))
    );
    assert_eq!(world.characters[&id].position_m(), start);
    let post = nav.node_point(nav.place("The Harne Gate").unwrap().node);
    let home = world.places.home_of(&id).unwrap().point;
    let fire = BASKETS
        .iter()
        .find(|(gate, _)| *gate == "Harne Gate")
        .unwrap()
        .1
        .as_dvec3();
    assert!(start.distance(post) > 400.0 && home.distance(post) > 400.0);
    for office in [Office::Dayspring, Office::Lamplight] {
        let leads = round.leads_of(&id, sim::WorldTime::at_office(c.start_day, office));
        assert_eq!(leads[0].label, "The Harne Gate");
        assert_eq!(leads[0].at, post);
    }

    let mut outbound = false;
    let mut arrived = false;
    let mut returning = false;
    let mut at_home = false;
    let mut closest_lit = f64::INFINITY;
    let mut by_flame_s = 0.0;
    let mut walked = 0.0;
    let mut previous = None;
    let mut by_fire = BASKETS.map(|(gate, at)| (f64::INFINITY, gate, at.as_dvec3(), None));
    // The full journey home can continue past midnight. Capture actual
    // walks and stops as well as the assigned leg at the bells.
    for step in 0..(clock.seconds_per_day() / DT) as usize {
        let now = step as f64 * DT;
        let time = clock.at(now);
        let (h, m) = time.hour_minute();
        let before = world.characters[&id].position_m();
        if step.is_multiple_of(sim::MAX_MOVEMENT_CATCHUP_SLICES) {
            world.current_time = Some(time);
            world.current_weather = Some(weather.sample(clock.game_days(now)));
            sim::round::tick(
                &mut round,
                &mut world,
                &nav,
                &clock,
                now,
                &player,
                &Default::default(),
            );
            let target = round.errand_debug(&id).unwrap().walk_target;
            let cause = round.motion_cause(&world, &id);
            let state = (time.office, target, cause);
            if previous != Some(state) {
                let weather = world.current_weather.unwrap().kind;
                let hunger = world.characters[&id].needs().hunger;
                println!(
                    "hrnsk day {} {h:02}:{m:02} {weather:?}, hunger {hunger:.1}, {before:?} ({:.1} m to post), {cause:?} to {target:?}",
                    time.day,
                    before.distance(post)
                );
                previous = Some(state);
            }
            outbound |= target == Some(post) && cause == MotionCause::Round;
            returning |= arrived && target == Some(home) && cause == MotionCause::Domestic;
        }
        world.step_movement(DT, &nav, Some(stage));
        let guard = &world.characters[&id];
        let at = guard.position_m();
        walked += at.distance(before);
        // And nobody of the whole town walks through a fire meanwhile, or stands in it.
        if step.is_multiple_of(4) {
            for (who, body) in world.characters.iter().filter(|(who, _)| **who != player) {
                let at = body.position_m();
                for (near, _, fire, name) in &mut by_fire {
                    let gap = (at.x - fire.x).hypot(at.z - fire.z);
                    if gap < *near {
                        (*near, *name) = (gap, Some(who.clone()));
                    }
                }
            }
        }
        // He keeps the gate from a place of his own, 2.2 m from the middle.
        if !arrived && !guard.is_walking() && at.distance(post) < 2.5 {
            assert!(outbound && walked > 400.0);
            assert!(at.distance(fire) < 9.0);
            println!(
                "hrnsk arrived at Harne {h:02}:{m:02} after {walked:.1} m, {:.1} m from basket",
                at.distance(fire)
            );
            arrived = true;
        }
        if time.office == Office::Lamplight {
            assert_eq!(flame(Some(&projection(clock, now))), Some(1.0));
            closest_lit = closest_lit.min(at.distance(fire));
            if at.distance(fire) < 9.0 && !guard.is_walking() {
                by_flame_s += DT;
            }
        }
        let settled = !guard.is_walking() && at.distance(home) < 0.2;
        if settled && !at_home {
            println!(
                "hrnsk arrived home day {} {h:02}:{m:02} at {at:?}",
                time.day
            );
        }
        at_home = settled;
        if matches!(time.office, Office::Snuffing | Office::Watch) && at_home {
            println!(
                "hrnsk at home day {} {h:02}:{m:02} after {walked:.1} m, closest to burning Harne basket {closest_lit:.1} m, standing in range {by_flame_s:.1} s during Lamplight",
                time.day
            );
            assert_eq!(round.leads_of(&id, time)[0].at, home);
            assert!(arrived && returning && walked > 800.0);
            for (gap, gate, _, who) in by_fire {
                println!(
                    "{gate}: the nearest to the fire all day was {who:?}, {gap:.2} m from the middle"
                );
                assert!(
                    gap > 0.44 + 0.35,
                    "{who:?} goes through the fire at the {gate}"
                );
            }
            return;
        }
    }
    panic!(
        "Renn at {:?}, walked {walked} m, closest lit {closest_lit} m, {:?}",
        world.characters[&id].position_m(),
        round.errand_debug(&id)
    );
}
