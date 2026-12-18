use super::*;
use crate::{
    city::{CobbleRoadNetwork, build_city, gate_fires, gates},
    controller::{
        CollisionWorld, ControllerPlugin, DynamicBarrier, PhysicalPosition, PlayerController,
        TeleportPlayer, WALK_BAND_HI, WALK_BAND_LO,
    },
    map::MapState,
    materials::WindowGlassMaterial,
    smart_actors::{ConfigMenuState, custody::PlayerCustodyState},
    soundscape::SoundscapeCue,
};
use bevy::{
    asset::AssetPlugin,
    camera::visibility::{VisibilityPlugin, VisibilityRange},
    input::mouse::AccumulatedMouseMotion,
    math::{vec2, vec3},
    mesh::skinning::SkinnedMeshInverseBindposes,
    time::TimeUpdateStrategy,
    transform::TransformPlugin,
    window::{CursorOptions, PrimaryWindow},
};
use cathedral_sim::{Office, Weekday, WorldClock};
use std::{collections::BTreeSet, time::Duration};

fn clock(day: i64, office: Office, elapsed: f64) -> WorldClockState {
    let c = WorldClock::new(3600., office, day, 0.05);
    let t = c.at(elapsed);
    WorldClockState {
        present: true,
        day: t.day,
        weekday: t.weekday,
        fraction: t.fraction,
        office: t.office,
        brightness: c.brightness(elapsed),
        ..default()
    }
}

fn fields() -> App {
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

fn nearest_road(p: Vec3) -> Road {
    let distance = |r: Road| r.arch().0.distance_squared(p.xz());
    Road::ALL
        .into_iter()
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
        .unwrap()
}

// Count after propagation. A day's soil and stalks must switch together
// on all three roads, with no frame of double planting or bare ground.
fn visible(app: &mut App, now: WorldClockState) -> BTreeSet<i64> {
    app.insert_resource(now);
    app.update();
    let world = app.world_mut();
    let mut plots = world.query::<(
        &Crop,
        &Transform,
        &InheritedVisibility,
        Option<&VisibilityRange>,
    )>();
    let mut seen = BTreeSet::new();
    let mut cut = BTreeSet::new();
    for (crop, pose, shown, detail) in plots.iter(world) {
        if shown.get() {
            let key = (
                nearest_road(pose.translation) as u8,
                crop.rank,
                detail.is_some(),
            );
            assert!(seen.insert(key), "duplicate {key:?}");
            if crop.cut {
                cut.insert(crop.rank);
            }
        }
    }
    assert_eq!(seen.len(), 3 * 18 * 2);
    for (crop, _, shown, _) in plots.iter(world) {
        assert_eq!(shown.get(), crop.cut == cut.contains(&crop.rank));
    }
    cut
}

#[test]
fn each_midnight_including_markets_holds_only_on_bellday_and_reconciles_jumps() {
    let mut app = fields();
    let opening = BTreeSet::from([1, 2]);
    assert_eq!(visible(&mut app, default()), opening);
    let mut previous = visible(&mut app, clock(0, Office::HighWick, 0.));
    assert!(previous.is_empty());
    for day in 1..=24 {
        let at = |seconds| clock(day - 1, Office::HighWick, 1800. + seconds);
        assert_eq!(visible(&mut app, at(-0.01)), previous);
        let after = visible(&mut app, at(0.));
        if Weekday::of_day(day) == Weekday::Bellday {
            assert_eq!(after, previous);
        } else {
            assert_eq!(after.difference(&previous).count(), 1, "day {day}");
            assert_eq!(after.len(), (previous.len() + 1).min(12));
        }
        assert_eq!(visible(&mut app, clock(day, Office::Lamplight, 0.)), after);
        previous = after;
    }
    let inventory = app.world().resource::<Assets<Mesh>>().len();
    assert_eq!(visible(&mut app, default()), previous);
    assert_eq!(visible(&mut app, clock(2, Office::Dayspring, 0.)), opening);
    assert_eq!(
        visible(&mut app, clock(8, Office::Waning, 0.)),
        (1..=7).collect()
    );
    assert_eq!(
        visible(&mut app, clock(24, Office::Dayspring, 0.)),
        previous
    );
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), inventory);
}

fn vertices(mesh: &Mesh, pose: &Transform) -> Vec<Vec3> {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .map(|&p| pose.transform_point(Vec3::from_array(p)))
        .collect()
}

#[test]
fn both_versions_keep_the_lane_and_mill_clear_and_leave_a_real_row_of_tied_stooks() {
    let mut app = fields();
    app.update();
    let world = app.world_mut();
    let mut plots = world.query::<(
        &Crop,
        &Mesh3d,
        &Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>();
    let mut ricks = world.query::<(&Name, &Mesh3d, &Transform)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    let mut counts = [0; 3];
    for (crop, mesh, pose, material) in plots.iter(world) {
        let road = nearest_road(pose.translation);
        let (gate, forward) = road.arch();
        let m = materials.get(&material.0).unwrap();
        assert!(m.fog_enabled && !m.unlit);
        let points = vertices(meshes.get(&mesh.0).unwrap(), pose);
        let mut high = 0_f32;
        let mut heads = Vec::new();
        for &p in &points {
            let out = (p.xz() - gate).dot(forward);
            let side = (p - road.at(out, 0.)).xz().dot(forward.perp());
            assert!(
                p.is_finite() && out > 14. && side.abs() > 2.75,
                "{road:?} {p}"
            );
            assert!(p.xz().distance(vec2(-33., 432.)) > 8.);
            high = high.max(p.y);
            if p.y > 0.7 {
                heads.push(out);
            }
        }
        if matches!(m.alpha_mode, AlphaMode::Mask(_)) {
            let top = if crop.cut { 0.12..0.24 } else { 1.2..1.5 };
            assert!(top.contains(&high), "{high}");
            let pixels = world
                .resource::<Assets<Image>>()
                .get(m.base_color_texture.as_ref().unwrap())
                .unwrap()
                .data
                .as_ref()
                .unwrap();
            let ink = pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
            assert!(ink > 7000 && ink < 50000);
        } else if crop.cut {
            counts[road as usize] += 1;
            // Separate heads by the empty space between them. Measure the
            // first one's narrow dark binding against its splayed crown.
            heads.sort_by(f32::total_cmp);
            assert!(heads.windows(2).filter(|w| w[1] - w[0] > 3.).count() >= 3);
            let foot = heads[0];
            let reach = |lo: f32, hi: f32| {
                let mut span = (f32::INFINITY, f32::NEG_INFINITY);
                for p in &points {
                    let d = (p.xz() - gate).dot(forward);
                    if (d - foot).abs() < 1.5 && (lo..hi).contains(&p.y) {
                        span = (span.0.min(d), span.1.max(d));
                    }
                }
                span.1 - span.0
            };
            assert!((0.27..0.55).contains(&reach(0.71, 1.10)));
            assert!(reach(1.13, 1.6) > 0.59);
        } else {
            assert!((0.85..0.96).contains(&high));
        }
    }
    assert_eq!(counts, [18; 3]);
    let mut stacks = [0; 3];
    for (name, mesh, pose) in ricks
        .iter(world)
        .filter(|(n, ..)| n.as_str().ends_with(" hayrick"))
    {
        let road = nearest_road(pose.translation);
        let points = vertices(meshes.get(&mesh.0).unwrap(), pose);
        assert!(points.iter().any(|p| p.y > 5.), "{name}");
        assert!(
            points
                .iter()
                .all(|p| p.xz().distance(vec2(-33., 432.)) > 8.)
        );
        stacks[road as usize] += 1;
    }
    assert_eq!(stacks, [2; 3]);
}

// Exercise the real swept body, input, city and gate mechanisms. The
// Window component supplies cursor state without a renderer or winit.
fn city() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ControllerPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<PlayerCustodyState>()
        .init_resource::<ConfigMenuState>()
        .init_resource::<MapState>()
        .init_resource::<gates::GateRuntime>()
        .add_message::<SoundscapeCue>()
        .insert_resource(clock(2, Office::Snuffing, 0.))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_systems(Startup, build_city)
        .add_systems(Update, gates::animate_gate_mechanisms);
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            visible: false,
            ..default()
        },
        CursorOptions::default(),
    ));
    install(&mut app);
    app.update();
    app
}

fn inspect_ground(world: &mut World) {
    let mut barriers = world.query::<(&DynamicBarrier, &Transform)>();
    let mut terrain = world.query::<(
        &Name,
        &Mesh3d,
        &Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>();
    let meshes = world.resource::<Assets<Mesh>>();
    let materials = world.resource::<Assets<StandardMaterial>>();
    let collision = world.resource::<CollisionWorld>();
    let cobbles = world.resource::<CobbleRoadNetwork>();
    let mut tracks = [[0; 2]; 3];
    let mut area = 0_f32;
    let mut caps = [0; 3];
    for (name, handle, pose, material) in terrain.iter(world) {
        let name = name.as_str();
        if name.ends_with(" hayrick") {
            // Same eyes as the ground-level captures. Keep both ricks
            // in the actual arch opening, clear of the flanking towers.
            let road = nearest_road(pose.translation);
            let eye = match road {
                Road::Lantern => vec3(335.6, 1.56, 94.5),
                Road::Brede => vec3(-23.7, 1.56, 349.5),
                Road::Harne => vec3(11.4, 1.56, -458.),
            };
            let to = pose.translation + Vec3::Y * 4. - eye;
            assert!(
                collision.nearest_ray_hit(eye, to, to.length()).is_none(),
                "{name} behind stone at {pose:?}"
            );
            caps[road as usize] += 1;
            continue;
        }
        let skirt = name.starts_with("Beyond Ombreval [");
        let lane = name.starts_with("Country wheel tracks [");
        if !(skirt || lane || name.starts_with("Hedgerows and outfields [")) {
            continue;
        }
        let mesh = meshes.get(&handle.0).unwrap();
        let mat = materials.get(&material.0).unwrap();
        assert!(mat.fog_enabled && !mat.unlit);
        if skirt {
            for triangle in mesh.triangles().unwrap() {
                let [a, b, c] = triangle.vertices.map(|p| pose.transform_point(p));
                assert!([a, b, c].iter().all(|p| p.y == -0.035));
                assert!(
                    [a, b, c].iter().all(|p| p.x <= -497.)
                        || [a, b, c].iter().all(|p| p.x >= 385.)
                        || [a, b, c].iter().all(|p| p.z <= -521.5)
                        || [a, b, c].iter().all(|p| p.z >= 455.)
                );
                area += (b - a).cross(c - a).y * 0.5;
            }
            continue;
        }
        for p in vertices(mesh, pose) {
            assert!(p.xz().distance(vec2(-33., 432.)) > 8., "mill site at {p}");
            let road = nearest_road(p);
            let (gate, forward) = road.arch();
            let out = (p.xz() - gate).dot(forward);
            let side = (p - road.at(out, 0.)).xz().dot(forward.perp());
            if lane && (p.y + 0.012).abs() < 0.0001 && out <= 350. {
                assert!((0.82..1.35).contains(&side.abs()));
                tracks[road as usize][usize::from(side > 0.)] += 1;
            }
            if !lane && p.y > 0. {
                assert!(side.abs() > 3.4, "hedge in track at {p}");
            }
        }
    }
    assert_eq!(caps, [2; 3]);
    assert!((area - (4882. * 4976.5 - 882. * 976.5)).abs() < 5.);
    assert!(tracks.into_iter().flatten().all(|n| n >= 350));
    for road in Road::ALL {
        let gate = road.at(0., 0.);
        assert!(cobbles.contains(gate.xz()));
        assert!(!cobbles.contains(road.at(4., 0.).xz()));
        assert!(
            gate_fires::BASKETS
                .iter()
                .any(|(_, p)| (5.9..12.).contains(&p.xz().distance(gate.xz())))
        );
        for d in (0..=350).step_by(2).chain([1999]) {
            for offset in [-2.4, 0., 2.4] {
                let p = road.at(d as f32, offset);
                assert!(
                    collision.contains_point(p.with_y(-0.02)),
                    "no ground at {p}"
                );
                assert!(
                    !collision.blocks_walk_band(p.x, p.z, WALK_BAND_LO, WALK_BAND_HI),
                    "{p}"
                );
                for (barrier, pose) in barriers.iter(world).filter(|(b, _)| b.active) {
                    let gap = (p.xz() - pose.translation.xz()).abs() - barrier.half_size.xz();
                    assert!(gap.max_element() > 0.35, "obstacle at {p}");
                }
            }
        }
    }
}

fn approach(app: &mut App, road: Road) {
    let (_, f) = road.arch();
    let world = app.world_mut();
    world.resource_mut::<ButtonInput<KeyCode>>().release_all();
    world.write_message(TeleportPlayer {
        position: road.at(-3., 0.).with_y(0.91),
        yaw_degrees: (-f.x).atan2(-f.y).to_degrees(),
        pitch_degrees: 0.,
        fly: false,
    });
    app.update();
}

#[test]
fn the_closed_stone_gate_stops_the_player_then_all_three_roads_carry_them_past_the_old_edge() {
    let mut app = city();
    let mut player = app
        .world_mut()
        .query::<(&PhysicalPosition, &PlayerController)>();
    approach(&mut app, Road::Lantern);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    for _ in 0..10 {
        app.update();
    }
    let stopped = player.single(app.world()).unwrap().0.current.x;
    assert!((345.5..345.7).contains(&stopped), "{stopped}");
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release_all();
    app.insert_resource(clock(3, Office::Dayspring, 0.));
    for _ in 0..60 {
        app.update();
    }
    inspect_ground(app.world_mut());
    for road in Road::ALL {
        approach(&mut app, road);
        let (gate, forward) = road.arch();
        let mut out = -3.;
        for _ in 0..210 {
            let (body, controller) = player.single(app.world()).unwrap();
            assert!(
                !controller.flying && controller.is_grounded(),
                "{road:?} {:?}",
                body.current
            );
            assert!((0.90..0.91).contains(&body.current.y));
            out = (body.current.xz() - gate).dot(forward);
            let side = (body.current - road.at(out, 0.)).xz().dot(forward.perp());
            assert!(side.abs() < 2.3, "{road:?} at {out}, drift {side}");
            if out > 110. {
                break;
            }
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release_all();
            keys.press(KeyCode::KeyW);
            if side.abs() > 0.47 {
                keys.press(if side > 0. {
                    KeyCode::KeyA
                } else {
                    KeyCode::KeyD
                });
            }
            app.update();
        }
        assert!(out > 110., "{road:?} stopped {out} m out");
    }
}
