use super::*;
use crate::terrain::{Profile, Terrain};

struct Reading {
    at: Xz,
    /// The height that the design has there.
    design: f64,
    /// The height that the script read from the nets.
    read: f64,
}

/// What the script wrote down: open ground all over the city, and then a place right
/// below and one right above every wall.
fn readings() -> [Vec<Reading>; 2] {
    let mut lines = include_str!("../readings.tsv").lines();
    assert_eq!(lines.next(), Some("x\tz\tdesign\tread"));
    let row = |line: &str| {
        let row: Vec<f64> = line.split('\t').map(|v| v.parse().unwrap()).collect();
        Reading {
            at: [row[0], row[1]],
            design: row[2],
            read: row[3],
        }
    };
    let mut open: Vec<Reading> = lines.map(row).collect();
    let walls = open.split_off(open.len() - 2 * walls().len());
    assert!(open.len() > 1000 && walls.len() > 400);
    [open, walls]
}

fn city(raw: &'static [u8]) -> City {
    City::read(raw, include_str!("../walls.tsv"))
}

/// How many of the places are farther than this from what the script read.
fn off(city: &City, places: &[Reading], limit: f64) -> usize {
    let far = |place: &&Reading| (city.sample(place.at)[0] - place.read).abs() > limit;
    places.iter().filter(far).count()
}

#[test]
fn the_ground_reads_as_the_script_that_made_it() {
    let city = Terrain::new(Profile::City).unwrap();
    for place in readings().iter().flatten() {
        let y = city.sample(place.at).unwrap()[0];
        let read = place.read;
        assert!((y - read).abs() <= 0.001, "{:?} {y} {read}", place.at);
    }
}

#[test]
fn the_ground_is_the_design() {
    let [open, walls] = readings().map(|places| {
        let far = |place: &Reading| (sample(place.at)[0] - place.design).abs();
        let mut far: Vec<f64> = places.iter().map(far).collect();
        far.sort_by(f64::total_cmp);
        far
    });
    let at = |far: &[f64], share: f64| far[((far.len() - 1) as f64 * share) as usize];
    eprintln!(
        "CITY_GROUND open={} median={:.4} p99={:.3} most={:.3} walls={} median={:.3} p95={:.3}",
        open.len(),
        at(&open, 0.5),
        at(&open, 0.99),
        at(&open, 1.0),
        walls.len(),
        at(&walls, 0.5),
        at(&walls, 0.95),
    );
    assert!(at(&open, 0.5) <= 0.01);
    assert!(at(&open, 0.99) <= 0.10);
    assert!(at(&open, 1.0) <= 0.90);
    assert!(at(&walls, 0.5) <= 0.06);
    assert!(at(&walls, 0.95) <= 0.40);
}

/// The readings must tell when a rule of the nets is not kept.
#[test]
fn the_readings_tell_a_wrong_net() {
    let [open, walls] = readings();
    let raw: &'static [u8] = include_bytes!("../city.bin");

    // Every place reads the square that it stands on, whatever wall is between.
    let mut blind = city(raw);
    blind.boxes.fill(Vec::new());
    assert!(off(&blind, &walls, 0.3) >= 50);
    assert_eq!(off(&blind, &open, 0.001), 0);

    // Every square has the next number.
    let mut turned = raw.to_vec();
    for four in &mut turned[NETS * NX * NZ * 2..] {
        let next = (0..4).map(|k| ((((*four >> (2 * k)) & 3) + 1) & 3) << (2 * k));
        *four = next.sum();
    }
    assert!(off(&city(turned.leak()), &open, 0.1) >= 200);
}

#[test]
fn the_ground_steps_at_the_walls_with_the_lower_side_on_the_left() {
    let [_, places] = readings();
    let mut steps = [0; 2];
    for (wall, pair) in walls().iter().zip(places.chunks_exact(2)) {
        // The two places are at the middle of the longest part.
        let long = |[a, b]: Way| (b[0] - a[0]).hypot(b[1] - a[1]);
        let parts = wall.windows(2).map(|part| [part[0], part[1]]);
        let [a, b] = parts.max_by(|&p, &q| long(p).total_cmp(&long(q))).unwrap();
        let [low, high] = [&pair[0], &pair[1]];
        let turn = |p: Xz| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        assert!(turn(low.at) < 0.0 && turn(high.at) > 0.0, "{a:?} {b:?}");
        let rise = sample(high.at)[0] - sample(low.at)[0];
        steps[0] += usize::from(rise > 0.0);
        steps[1] += usize::from(rise > 0.45);
    }
    // Two short walls turn so sharply that there is no step at their middle.
    assert!(steps[0] + 2 >= walls().len(), "{steps:?}");
    assert!(steps[1] * 10 >= walls().len() * 8, "{steps:?}");
}

/// Heights that the rest of the city is built on.
#[test]
fn the_places_that_other_things_stand_on() {
    for (at, y) in [
        ([0.0, 0.0], 30.0),       // the floor of the cathedral
        ([0.0, 125.0], 30.0),     // before its west door
        ([-354.0, -94.625], 0.8), // River Gate
        ([10.6, -465.6], 8.0),    // Harne Gate
        ([346.6, 94.6], 11.0),    // Stone Gate
        ([-24.4, 339.4], 8.4),    // Wool Gate
        ([-198.0, 35.0], 13.0),   // the shop at the Tallage
    ] {
        let there = sample(at)[0];
        assert!((there - y).abs() <= 0.02, "{at:?} {there} {y}");
    }
}

#[test]
fn the_slopes_are_those_of_the_heights() {
    let step = 0.0001;
    for at in [
        [-391.0, -105.0],
        [-160.0, 96.0],
        [200.0, -300.0],
        [295.0, -255.0],
        [-52.0, 248.0],
        [-250.0, 150.0],
    ] {
        let slopes = sample(at);
        for axis in 0..2 {
            let mut near = [at; 2];
            near[0][axis] -= step;
            near[1][axis] += step;
            let [before, after] = near.map(|p| sample(p)[0]);
            let measured = (after - before) / (2.0 * step);
            let slope = slopes[axis + 1];
            assert!((measured - slope).abs() < 1e-7, "{at:?} {measured} {slope}");
        }
    }
}
