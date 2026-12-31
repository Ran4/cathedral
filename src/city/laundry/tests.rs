use super::*;
use crate::{
    city::{
        BATCH_TILE_M, build_city, building_verticals, plan, plan_facade_openings, point_in_polygon,
        split_batch_into_tiles,
    },
    controller::CollisionWorld,
    materials::WindowGlassMaterial,
    weather::{WeatherPlugin, WeatherSettings, WorldWeatherState},
};
use bevy::{
    asset::AssetPlugin, camera::visibility::VisibilityRange, mesh::VertexAttributeValues,
    time::TimeUpdateStrategy,
};
use cathedral_sim::{WeatherKind, WeatherTimeline};
use std::time::Duration;

#[test]
fn a_sheet_across_a_tile_boundary_keeps_the_three_pegs_and_free_hem() {
    let peg = Vec3::new(BATCH_TILE_M, 4.0, 9.0);
    let top = [
        peg + Vec3::new(-0.4, 0.06, 0.0),
        peg,
        peg + Vec3::new(0.4, 0.02, 0.0),
    ];
    let mut washing = Washing::default();
    washing.begin_line(top[0], top[2]);
    let lean = Vec3::Z * 0.1;
    let dye = [0.8, 0.7, 0.6];
    washing.add_cloth_piece(top, 1.15, lean, dye);
    let tiles = split_batch_into_tiles(washing.mesh, BATCH_TILE_M);
    assert_eq!(tiles.len(), 2);
    for (x, _, tile) in tiles {
        let mut seam = Vec::new();
        for (i, &point) in tile.positions.iter().enumerate() {
            let p = Vec3::from_array(point);
            let weight = tile.colors[i][3];
            assert_eq!(tile.colors[i][..3], dye);
            assert!((0.0..=1.0).contains(&weight));
            if p.x == peg.x {
                assert_eq!(tile.uvs_b[i][0], 0.0);
                assert!((tile.uvs_b[i][1] - 1.2).abs() < 0.0001);
                let expected = peg + (lean - Vec3::Y * 1.2) * weight;
                assert!(p.distance(expected) < 0.0001);
                seam.push(weight);
            }
        }
        seam.sort_by(f32::total_cmp);
        assert_eq!(
            seam,
            (0..=STRIPS)
                .map(|r| r as f32 / STRIPS as f32)
                .collect::<Vec<_>>()
        );
        let outer = if x == 0 { top[0] } else { top[2] };
        assert!(tile.positions.iter().enumerate().any(|(i, &p)| {
            Vec3::from_array(p).distance(outer) < 0.0001 && tile.colors[i][3] == 0.0
        }));
    }
}

/// Opposite anchor order on the middle rope must not reverse its motion.
fn three_lines() -> Lines {
    let mut washing = Washing::default();
    for (x, span) in [(9.0, 2.0), (15.0, -2.0), (21.0, 2.0)] {
        washing.begin_line(Vec3::new(x, 4.0, -span), Vec3::new(x, 4.0, span));
    }
    Lines {
        motion: Motion {
            lines: washing.lines,
            ..default()
        },
        buffer: default(),
        travelled: 0.0,
    }
}

#[test]
fn the_lift_and_release_travel_six_metres_in_one_second_in_either_direction() {
    for sign in [1.0, -1.0] {
        let mut lines = three_lines();
        let mut weather = SmoothedWeather::default();
        weather.wind = Vec2::X * (sign * 6.0);
        weather.gust = 0.8;
        let mut raised: [Vec<i32>; 3] = default();
        let mut horizontal = [false; 3];
        for frame in 0..360 {
            lines.advance(&weather, 1.0 / 60.0);
            for (i, line) in lines.motion.lines.iter().enumerate() {
                assert!(line.swing.is_normalized());
                assert!(weather.wind.dot(line.normal * line.swing.y) >= 0.0);
                if line.swing.x < 0.6 {
                    raised[i].push(frame);
                }
                horizontal[i] |= line.swing.x < 0.13;
            }
        }
        assert!(horizontal.into_iter().all(|reached| reached));
        if sign < 0.0 {
            raised.reverse();
        }
        for pair in raised.windows(2) {
            let lift = pair[1].first().unwrap() - pair[0].first().unwrap();
            let fall = pair[1].last().unwrap() - pair[0].last().unwrap();
            assert!((58..=62).contains(&lift), "lift delayed {lift} frames");
            assert!((58..=62).contains(&fall), "fall delayed {fall} frames");
        }
    }
}

#[test]
fn only_crosswind_lifts_the_sheet_and_it_settles_without_a_snap() {
    let mut weather = SmoothedWeather::default();
    let mut lines = three_lines();
    let dt = 1.0 / 60.0;
    weather.gust = 1.0;
    for wind in [Vec2::ZERO, Vec2::new(0.25, -0.08), Vec2::Y * 8.0] {
        weather.wind = wind;
        assert!(!lines.advance(&weather, dt));
    }
    let peak = |speed: f32, gust: f32| {
        let mut weather = SmoothedWeather::default();
        weather.wind = Vec2::X * speed;
        weather.gust = gust;
        let mut lines = three_lines();
        (0..480).fold(0.0_f32, |max, _| {
            lines.advance(&weather, dt);
            max.max(lines.motion.lines[0].swing.y)
        })
    };
    assert!(peak(3.0, 0.75) > peak(3.0, 0.1));
    assert!(peak(6.0, 0.75) > peak(3.0, 0.75));
    weather.wind = Vec2::X * 6.0;
    for _ in 0..90 {
        lines.advance(&weather, dt);
    }
    let before = lines.motion.lines[0].swing;
    assert!(before.y > 0.95);
    weather.wind = Vec2::ZERO;
    assert!(lines.advance(&weather, dt));
    let first = &lines.motion.lines[0];
    assert_eq!(first.previous, before);
    assert!(first.swing.y > 0.8 && first.swing.y < before.y);
    for _ in 0..120 {
        lines.advance(&weather, dt);
    }
    assert!(!lines.advance(&weather, dt));
    for line in &lines.motion.lines {
        assert_eq!((line.swing, line.previous), (Vec2::X, Vec2::X));
    }
}

#[test]
fn all_three_slip_lines_clear_the_warehouse_and_reach_solid_walls() {
    let plan = plan::load();
    let slip = plan.roads.iter().find(|r| r.id == "tanners_slip").unwrap();
    let a = Vec2::from_array(slip.points[2]);
    let b = Vec2::from_array(slip.points[3]);
    let across = (b - a).normalize().perp() * (slip.width_m * 0.5 + 0.55);
    let warehouse = |id: &str| plan.buildings.iter().find(|b| b.id == id).unwrap();
    let front = warehouse("named_moorings_1");
    let end = warehouse("named_moorings_4");
    let outside = |p| {
        plan.buildings
            .iter()
            .all(|b| !point_in_polygon(p, &b.polygon))
    };
    for (slot, old, y_a, y_b) in [
        (1, vec2(-301.73, -269.09), 4.5, 4.4),
        (7, vec2(-297.35, -279.76), 3.7, 3.6),
        (14, vec2(-292.09, -292.56), 3.9, 3.9),
    ] {
        for p in [old - across, old, old + across] {
            assert!(point_in_polygon(p, &front.polygon));
        }
        let (start, finish) = slip_seats(&plan, slot).unwrap();
        let axis = (finish - start).normalize();
        for (seat, wall, edge, y) in [(start, front, 2, y_a), (finish, end, 3, y_b)] {
            assert!(point_in_polygon(seat, &wall.polygon));
            let (base, eave) = building_verticals(wall);
            assert!(y > base && y < eave);
            let along = seat.distance(Vec2::from_array(wall.polygon[edge]));
            for opening in &plan_facade_openings(wall, None, base, eave)[edge] {
                assert!(
                    y < opening.min_y()
                        || y > opening.max_y()
                        || (along - opening.along).abs() > opening.width * 0.5 + 0.15
                );
            }
        }
        let middle = (start + finish) * 0.5;
        // Check the whole exposed span, then the full swing envelope of
        // the 3.26 m strip of washing and the sight line from the street.
        for i in 0..=40 {
            let t = i as f32 / 40.0;
            assert!(outside((start + axis * 0.16).lerp(finish - axis * 0.16, t)));
            assert!(outside(vec2(-303.093, -256.895).lerp(middle, t)));
            let peg = middle + axis * ((t - 0.5) * 3.26);
            for reach in [-1.6, 0.0, 1.6] {
                assert!(outside(peg + axis.perp() * reach));
            }
        }
    }
}

#[test]
fn the_real_city_shares_one_pose_buffer_only_among_washing_tiles() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .add_plugins(WeatherPlugin::new(WeatherSettings::default()))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<WashingMaterial>()
        .init_resource::<CollisionWorld>()
        .add_systems(Startup, build_city)
        .add_systems(PostStartup, allow_for_swing)
        .add_systems(PostUpdate, blow);
    let mut sky = WeatherTimeline::default();
    sky.set_override(WeatherKind::Fog, None, 3.5);
    app.world_mut()
        .resource_mut::<WorldWeatherState>()
        .receive(sky.sample(3.5), 0.0);
    app.update();

    let world = app.world_mut();
    let mut batches = world.query::<(
        Entity,
        &Name,
        &Mesh3d,
        Option<&MeshMaterial3d<WashingMaterial>>,
        Option<&MeshMaterial3d<StandardMaterial>>,
    )>();
    let lines = world.resource::<Lines>();
    let palette = world.resource::<Assets<WashingMaterial>>();
    assert_eq!(palette.len(), 1);
    let (id, material) = palette.iter().next().unwrap();
    assert_eq!(material.extension.motion, lines.buffer);
    assert_eq!(material.base.alpha_mode, AlphaMode::Mask(0.0));
    let mut seen = vec![(false, false); lines.motion.lines.len()];
    let mut tiles = 0;
    let mut fixed = [false; 3];
    for (entity, name, handle, washing, ordinary) in batches.iter(world) {
        assert_eq!(washing.is_some(), name.starts_with("Laundry washing ["));
        for (i, prefix) in ["Laundry ropes [", "Shopfront awnings [", "Crane fall"]
            .iter()
            .enumerate()
        {
            if name.starts_with(*prefix) {
                let base = world
                    .resource::<Assets<StandardMaterial>>()
                    .get(&ordinary.unwrap().0)
                    .unwrap();
                if i == 2 {
                    assert_eq!(base.base_color_texture, material.base.base_color_texture);
                    assert_eq!(base.alpha_mode, AlphaMode::Opaque);
                }
                fixed[i] = true;
            }
        }
        let Some(washing) = washing else { continue };
        tiles += 1;
        assert_eq!(washing.0.id(), id);
        assert!(world.get::<VisibilityRange>(entity).is_some());
        assert!(world.get::<NoAutoAabb>(entity).is_some());
        // Light goes through it, but not where a house stands before the sun.
        assert!(material.base.diffuse_transmission > 0.0);
        assert!(world.get::<TransmittedShadowReceiver>(entity).is_some());
        let mesh = world.resource::<Assets<Mesh>>().get(&handle.0).unwrap();
        let Some(VertexAttributeValues::Float32x2(indices)) = mesh.attribute(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!("missing line indices")
        };
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("missing peg weights")
        };
        assert_eq!(indices.len(), mesh.count_vertices());
        for (&[index, drop], color) in indices.iter().zip(colors) {
            assert!((0.69..=1.36).contains(&drop));
            let row = &mut seen[index as usize];
            row.0 |= color[3] == 0.0;
            row.1 |= color[3] == 1.0;
        }
    }
    assert_eq!(fixed, [true; 3]);
    assert!(tiles > 1 && tiles < seen.len());
    assert_eq!(seen.len(), 146);
    assert!(seen.iter().all(|&(peg, hem)| peg && hem));
    let present = |x, z| {
        lines
            .motion
            .lines
            .iter()
            .any(|line| line.center.distance(vec2(x, z)) < 0.03)
    };
    // Both lanes point into the same building on the plan. Move only
    // the Slip's three ropes, never the river lane's or Crookneck's.
    for (x, z) in [(-301.73, -269.09), (-297.35, -279.76), (-292.09, -292.56)] {
        assert!(!present(x, z));
    }
    for (x, z) in [
        (-298.83, -256.56),
        (-296.63, -258.60),
        (-294.43, -260.65),
        (-294.44, -280.29),
        (-292.88, -292.71),
        (-290.60, -310.86),
        (155.23, 20.95),
        (150.38, 17.88),
        (146.51, 15.43),
    ] {
        assert!(present(x, z), "missing rope at ({x}, {z})");
    }
    let buffer = lines.buffer.clone();
    let bytes = |world: &World| {
        world
            .resource::<Assets<ShaderBuffer>>()
            .get(&buffer)
            .unwrap()
            .data
            .clone()
            .unwrap()
    };
    let resting = bytes(world);
    assert!(lines.motion.lines.iter().all(|line| line.swing == Vec2::X));
    sky.set_override(WeatherKind::Downpour, Some(0.0), 3.5);
    world
        .resource_mut::<WorldWeatherState>()
        .receive(sky.sample(3.5), 0.1);
    app.update();
    let world = app.world();
    let airborne = bytes(world);
    assert_eq!(resting.len(), airborne.len());
    assert_ne!(resting, airborne);
    let wind = world.resource::<SmoothedWeather>().wind;
    assert!(wind.x > 0.25 && wind.x < 1.0);
    let lines = world.resource::<Lines>();
    assert!(lines.motion.lines.iter().any(|line| line.swing != Vec2::X));
    assert_eq!(airborne, ShaderBuffer::from(&lines.motion).data.unwrap());
}
