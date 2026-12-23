use super::*;
use crate::{
    city,
    ground::{City, Ground},
    mesh_batch::IDLE_BATCH_VERTICES,
};

mod host;

#[test]
fn spacing_uses_the_walk_around_a_corner_not_time_or_distance_from_the_well() {
    fn walk(slices: u32) -> Vec<f32> {
        let mut walker = Walk::new(Vec2::ZERO, Vec2::new(8.0, 24.0), 123, true);
        let mut marks = vec![];
        // Eight metres along X, then a turn onto Z. Slot each bead
        // back on the actual centre line, independently of its scatter.
        for n in 1..=32 * slices {
            let at = n as f32 / slices as f32;
            let to = Vec2::new(at.min(8.0), (at - 8.0).max(0.0));
            walker.step(to, true, |p, direction, radius| {
                let (d, left) = if direction == Vec2::X {
                    (p.x, -p.y)
                } else {
                    assert_eq!(direction, Vec2::Y);
                    (8.0 + p.y, p.x - 8.0)
                };
                assert!((0.229..0.361).contains(&left));
                assert!((0.080..0.152).contains(&radius));
                marks.push(d);
            });
            walker.step(to, true, |_, _, _| panic!("standing still"));
        }
        let before = walker.next;
        walker.step(Vec2::splat(900.0), true, |_, _, _| panic!("discontinuity"));
        assert_eq!((walker.next, walker.metres), (before, 32.0));
        marks
    }

    let short = walk(16);
    let long = walk(1);
    assert_eq!(short.len(), long.len());
    assert!(short.iter().zip(long).all(|(a, b)| (a - b).abs() < 0.0001));
    assert!((short[0] - 0.28).abs() < 0.001);
    let gaps: Vec<_> = short.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(gaps[..4].iter().all(|d| (0.312..0.368).contains(d)));
    assert!(
        gaps.iter()
            .rev()
            .take(7)
            .all(|d| (1.379..1.621).contains(d))
    );
    assert!(32.0 - short.last().unwrap() < 1.63);
}

#[test]
fn an_interruption_stops_the_line_but_an_arrival_includes_the_last_step() {
    let mut interrupted = Walk::new(Vec2::ZERO, Vec2::X * 5.0, 3, true);
    interrupted.step(Vec2::X * 0.7, false, |_, _, _| panic!("lost the pail"));
    let mut finishing = Walk::new(Vec2::ZERO, Vec2::X * 0.7, 3, true);
    let mut count = 0;
    finishing.step(Vec2::X * 0.7, false, |_, _, _| count += 1);
    assert_eq!(count, 2);

    let mut loaded = Walk::new(Vec2::X * 30.0, Vec2::X * 50.0, 3, false);
    let mut marks = vec![];
    loaded.step(Vec2::X * 31.25, true, |p, _, _| marks.push(p.x));
    assert_eq!(marks, vec![31.0]);
}

fn splash(born: f64) -> Drop {
    Drop {
        at: Vec3::ZERO,
        lean: Vec2::ZERO,
        along: Vec2::X,
        radius: 0.145,
        born,
    }
}

#[test]
fn the_older_end_dries_first_even_if_time_scale_changes_mid_walk() {
    let clock = sim::WorldClock::new(3600.0, Office::HighWick, 2, 0.05);
    let hour = |t| clock.at(t).game_days() * 24.0;
    let mut drops = Drops::default();
    drops.push(splash(hour(0.0)));
    drops.push(splash(hour(37.5)));
    let fast = clock.with_scale(75.0, 10.0);
    let later = |t| fast.at(t).game_days() * 24.0;
    assert!((drops.marks[0].strength(later(75.0)) - 0.5).abs() < 0.0001);
    assert!((drops.marks[1].strength(later(75.0)) - 0.75).abs() < 0.0001);
    drops.dry_out(later(82.49));
    assert_eq!(drops.marks.len(), 2);
    drops.dry_out(later(82.51));
    assert_eq!(drops.marks.len(), 1);
    assert_eq!(drops.marks[0].born, hour(37.5));
    drops.dry_out(later(86.26));
    assert!(drops.marks.is_empty());
}

#[test]
fn rain_damp_stone_and_standing_water_all_hide_the_spills() {
    let mut sky = sim::WeatherTimeline::default();
    sky.set_override(sim::WeatherKind::Downpour, Some(0.9), 2.5);
    assert!(!dry(sky.sample(2.5)));
    sky.set_override(sim::WeatherKind::Clear, None, 2.55);
    let aftermath = sky.sample(2.55);
    assert_eq!(aftermath.precipitation, 0.0);
    assert!(aftermath.surface_wetness > 0.8 && !dry(aftermath));
    assert!(dry(sky.sample(3.55)));

    let clear = sim::WeatherSample::CLEAR;
    assert!(dry(clear));
    assert!(!dry(sim::WeatherSample {
        kind: sim::WeatherKind::Drizzle,
        ..clear
    }));
    assert!(!dry(sim::WeatherSample {
        precipitation: 0.001,
        ..clear
    }));
    assert!(!dry(sim::WeatherSample {
        surface_wetness: 0.08,
        ..clear
    }));
    assert!(!dry(sim::WeatherSample {
        standing_water: 0.05,
        ..clear
    }));
}

#[test]
fn the_batch_is_finite_reused_and_parks_when_out_of_sight_or_washed_clean() {
    let mut meshes = Assets::<Mesh>::default();
    let mut drips = Drips {
        paving: Paving::new(&city::plan::load()),
        trails: Trails::default(),
        mesh: meshes.add(idle_batch_mesh()),
        scratch: default(),
        last_draw: None,
    };
    for i in 0..3 * MAX_DROPS {
        drips.trails.drops.push(splash(i as f64 * 0.00001));
    }
    let marks = &drips.trails.drops.marks;
    assert_eq!(marks.len(), MAX_DROPS);
    assert_eq!(marks[0].born, (2 * MAX_DROPS) as f64 * 0.00001);
    assert!(marks.capacity() <= MAX_DROPS);
    // The staging buffers swap with the asset every upload. One set
    // starts on the idle triangle, the other empty. Track both sets.
    let mut storage = [None, None];
    for frame in 0..5 {
        drips.trails.hour = Some(0.13 + frame as f64 * 0.02);
        drips.draw(Vec3::Y, &mut meshes);
        let mesh = meshes.get(&drips.mesh).unwrap();
        assert_eq!(mesh.count_vertices(), MAX_DROPS * 26);
        assert_eq!(mesh.indices().unwrap().len(), MAX_DROPS * 96);
        assert!(drips.scratch.is_empty());
        if frame > 0 {
            let scratch = &drips.scratch;
            for capacity in [
                scratch.positions.capacity(),
                scratch.normals.capacity(),
                scratch.colors.capacity(),
                scratch.uvs.capacity(),
            ] {
                assert!((26 * MAX_DROPS..=52 * MAX_DROPS).contains(&capacity));
            }
            assert!((96 * MAX_DROPS..=192 * MAX_DROPS).contains(&scratch.indices.capacity()));
            let buffers = (
                scratch.positions.as_ptr(),
                scratch.normals.as_ptr(),
                scratch.colors.as_ptr(),
                scratch.uvs.as_ptr(),
                scratch.indices.as_ptr(),
            );
            assert_eq!(buffers, *storage[frame % 2].get_or_insert(buffers));
        }
    }
    drips.draw(Vec3::X * (DRAW_M + 1.0), &mut meshes);
    assert_eq!(
        meshes.get(&drips.mesh).unwrap().count_vertices(),
        IDLE_BATCH_VERTICES
    );
    drips.draw(Vec3::Y, &mut meshes);
    assert!(meshes.get(&drips.mesh).unwrap().count_vertices() > IDLE_BATCH_VERTICES);
    drips.trails.clear();
    drips.draw(Vec3::Y, &mut meshes);
    assert_eq!(
        meshes.get(&drips.mesh).unwrap().count_vertices(),
        IDLE_BATCH_VERTICES
    );
    assert_eq!(meshes.len(), 1);
}

/// Wet earth and not blue paint: it darkens what it lies on without hiding it, it is never
/// bluer than it is red, and it gives back much less of the sky than the water in a trough.
#[test]
fn spilt_water_darkens_the_ground_and_has_no_colour_of_its_own() {
    let wet = wet_ground();
    let film = wet.base_color.to_linear();
    assert!(film.red.max(film.green).max(film.blue) < 0.02, "{film:?}");
    assert!(film.blue <= film.red, "{film:?}");
    assert!((0.4..0.75).contains(&film.alpha), "{film:?}");
    assert!(wet.perceptual_roughness > 0.4 && wet.reflectance < 0.4);
    let mut batch = BatchScratch::default();
    paving::blot(&mut batch, &splash(0.0), 1.0);
    let white = |color: &[f32; 4]| color[..3] == [1.0; 3];
    assert!(batch.colors.iter().all(white));
}

#[test]
fn blot_is_visible_from_above_and_soaks_away_at_the_edges() {
    let mut batch = BatchScratch::default();
    let mut mark = splash(0.0);
    mark.along = Vec2::Y;
    for age in [0.0, 0.5] {
        paving::blot(&mut batch, &mark, mark.strength(age));
    }
    assert_eq!(batch.colors[0][3], 0.98);
    assert_eq!(batch.colors[26][3], 0.49);
    assert_eq!(batch.colors[2][3], 0.0);
    let v = |i: u32| Vec3::from_array(batch.positions[i as usize]);
    assert!(v(28).length() < v(2).length());
    for face in batch.indices.chunks_exact(3) {
        let a = v(face[0]);
        assert!((v(face[1]) - a).cross(v(face[2]) - a).y > 0.0);
    }
}

/// Four millimetres over the stone, all the way round, on streets that climb.
#[test]
fn a_spill_lies_along_the_street_under_it() {
    let plan = city::plan::load();
    let (paving, margin) = (Paving::new(&plan), CutMarginProfile::default());
    let roads = CobbleRoadNetwork::from_roads(&plan.roads);
    let [level, climbs] = [City::Level, City::Terraces].map(Ground::of);
    for (x, z) in [(-22.0, 319.0), (-18.0, 300.0), (-56.0, 140.0)] {
        let at = Vec2::new(x, z);
        let (flat, still) = paving.under(at, &roads, &margin, &level);
        assert_eq!(still, Vec2::ZERO);
        let (height, lean) = paving.under(at, &roads, &margin, &climbs);
        assert_eq!(height, flat + climbs.y(at));
        assert!(lean.length() > 0.1, "{at} {lean}");
        let mark = Drop {
            at: Vec3::new(at.x, height + 0.004, at.y),
            lean,
            ..splash(0.0)
        };
        let mut batch = BatchScratch::default();
        paving::blot(&mut batch, &mark, 1.0);
        for [x, y, z] in batch.positions {
            let over = y - flat - climbs.y(Vec2::new(x, z));
            assert!((0.002..0.006).contains(&over), "{over} at {x} {z}");
        }
    }
    // On the stair by Chain Well it lies level on a tread, and not on the slope of a body.
    let at = Vec2::new(-125.8, 38.71);
    let (height, lean) = paving.under(at, &roads, &margin, &climbs);
    let tread = climbs.tread(at).expect("a stair");
    assert_eq!((height, lean), (tread + 0.024, Vec2::ZERO));
    assert!((tread - climbs.y(at)).abs() > 0.03);
}
