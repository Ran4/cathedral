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
    let walls = open.split_off(open.len() - 2 * CITY.edges.len());
    assert!(open.len() > 1000 && walls.len() > 400);
    [open, walls]
}

fn city(raw: &'static [u8]) -> City {
    City::read(raw, include_str!("../edges.tsv"))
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
    for (wall, pair) in CITY.edges.iter().zip(places.chunks_exact(2)) {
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
    assert!(steps[0] + 2 >= CITY.edges.len(), "{steps:?}");
    assert!(steps[1] * 10 >= CITY.edges.len() * 8, "{steps:?}");
}

/// Heights that the rest of the city is built on.
#[test]
fn the_places_that_other_things_stand_on() {
    for (at, y) in [
        ([0.0, 0.0], 30.0),        // the floor of the cathedral
        ([22.0, -99.0], 30.0),     // near the wall of its choir
        ([40.5, 21.5], 30.0),      // and in its north arm
        ([0.0, 125.0], 30.0),      // before its west door
        ([-402.5, -499.0], 0.355), // the bank of the river, from end to end
        ([-400.0, 390.0], 0.355),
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

/// Some boats and the strand compare it bit for bit.
#[test]
fn the_bank_of_the_river_has_one_height() {
    for x in [-402.5, -401.3, -400.0] {
        for z in -500..=390 {
            let y = sample([x, f64::from(z)])[0];
            assert_eq!((y as f32).to_bits(), 0.355_f32.to_bits(), "{x} {z} {y}");
        }
    }
}

#[test]
fn a_stair_tells_its_corners_and_its_treads() {
    let row = "10\t5\t10\t8\t3\t-1\t1\t-1\t1\t1\t1.2\t1.6\t1.8";
    let stair = Stair::read(row);
    // Up along +Z, so -X is to the right.
    assert_eq!(
        stair.outline(),
        [[11.0, 5.0], [11.0, 8.0], [9.0, 8.0], [9.0, 5.0]]
    );
    assert_eq!(stair.local([9.5, 6.0]), [1.0, 0.5]);
    assert!(stair.holds([10.9, 7.9]) && !stair.holds([11.1, 7.9]));
    assert!(!stair.holds([10.0, 4.9]) && !stair.holds([10.0, 8.1]));
    // Two centimetres past either end, but not to a side.
    assert!(stair.holds([10.0, 4.985]) && stair.holds([10.0, 8.015]));
    assert!(!stair.holds([10.0, 4.975]) && !stair.holds([11.015, 6.0]));
    // Half a tread at the foot, two whole ones and half a tread at the head.
    for (z, y) in [
        (5.0, 1.1),
        (5.4, 1.1),
        (5.6, 1.3),
        (7.4, 1.5),
        (7.6, 1.7),
        (8.0, 1.7),
    ] {
        let tread = stair.tread([10.0, z]);
        assert!((tread - y).abs() < 1e-9, "{z} {tread} {y}");
    }
    assert!((stair.tread([11.0, 5.0]) - 1.0).abs() < 1e-9);
    assert!((stair.tread([9.0, 8.0]) - 1.8).abs() < 1e-9);
    // One that is a metre wider to the right at the head.
    let wide = Stair {
        sides: [[-1.0, 1.0], [-1.0, 2.0]],
        ..stair
    };
    assert_eq!(wide.outline()[2..], [[8.0, 8.0], [9.0, 5.0]]);
    assert_eq!(wide.reach(0.5), [-1.0, 1.5]);
    assert!(wide.holds([8.6, 6.5]) && !wide.holds([8.4, 6.5]));
    assert!((wide.at(0.5, 1.5) - 1.5).abs() < 1e-9);
}

/// The street at the head of the great stair, right before the church. The nets once let it
/// rise and fall by 0.30 m there.
#[test]
fn the_great_stair_ends_on_level_ground() {
    let across = |z: f64| {
        let tops = (-35..=35).map(|x| sample([f64::from(x) * 0.1, z])[0]);
        tops.fold([f64::MAX, f64::MIN], |[low, high], y| {
            [low.min(y), high.max(y)]
        })
    };
    let head = stairs().iter().find(|stair| stair.head[0].abs() < 0.1);
    let [_, z] = head.unwrap().head;
    let [low, high] = across(z - 0.3);
    assert!(29.95 < low && high < 30.05, "{low} {high}");
    // Control: a line across the street at its foot is not level.
    let [low, high] = across(180.0);
    assert!(high - low > 0.1, "{low} {high}");
}

/// Every step is one that people walk up, and both ends of a flight meet the street,
/// or a landing that does. One goes up to the side of another.
#[test]
fn the_stairs_go_from_street_to_street() {
    let (mut climbs, mut worst) = (0.0, [0.0_f64; 2]);
    let landings: Vec<&Stair> = stairs().iter().filter(|stair| stair.steps == 0).collect();
    for stair in stairs() {
        let [foot, head] = [0.0, 1.0].map(|share| stair.at(share, 0.0));
        if stair.steps == 0 {
            assert_eq!(foot, head);
            continue;
        }
        let steps = f64::from(stair.steps);
        let (rise, deep) = ((head - foot) / steps, stair.length() / steps);
        assert!((0.08..=0.175).contains(&rise), "{stair:?} rises {rise}");
        assert!((0.27..=0.50).contains(&deep), "{stair:?} is {deep} deep");
        climbs += head - foot;
        for (along, out, y) in [(0.0, -0.05, foot), (stair.length(), 0.05, head)] {
            let p = stair.place(along + out, 0.0);
            let beyond = stair.place(along + 3.0 * out, 0.0);
            let landing = stairs().iter().find(|other| other.holds(beyond));
            let there = landing.map_or_else(|| sample(p)[0], |landing| landing.tread(beyond));
            let off = (there - y).abs();
            // The level place under the Three-Curb, which the city adds, moves the
            // street at the foot of one of them.
            assert!(off <= 0.25, "{stair:?} ends {off} from the street at {p:?}");
            worst[usize::from(landing.is_some())] = worst[usize::from(landing.is_some())].max(off);
        }
    }
    eprintln!(
        "CITY_STAIRS flights={} landings={} climb={climbs:.1} ends={worst:.3?}",
        stairs().len() - landings.len(),
        landings.len()
    );
}

/// The street in the joint between a high flight and its landing is three metres lower.
#[test]
fn nobody_finds_the_street_between_a_flight_and_its_landing() {
    let pairs = stairs().windows(2).filter(|pair| pair[1].steps == 0);
    let mut joints = 0;
    for pair in pairs {
        let (flight, landing) = (&pair[0], &pair[1]);
        let top = landing.at(0.0, 0.0);
        assert!(top - sample(landing.foot)[0] > 2.0, "{landing:?}");
        let [left, right] = flight.sides[1];
        for i in 0..=20 {
            let side = left + (right - left) * (0.01 + 0.049 * f64::from(i));
            for k in -10..=60 {
                let p = flight.place(flight.length() + f64::from(k) * 0.001, side);
                let on = stairs().iter().find(|stair| stair.holds(p));
                let stone = on.unwrap_or_else(|| panic!("open at {p:?}"));
                assert!((stone.tread(p) - top).abs() < 0.01, "{p:?} {top}");
            }
        }
        joints += 1;
    }
    assert_eq!(joints, 4);
}

/// How often a line goes through a stair or a landing from side to side.
fn through(lines: &[Vec<Xz>]) -> usize {
    let crossed = |stair: &Stair| {
        let parts = lines.iter().flat_map(|line| line.windows(2));
        let hit = parts.filter(|part| {
            let points = (0..=400).map(|i| {
                let share = f64::from(i) / 400.0;
                [0, 1].map(|k| part[0][k] + (part[1][k] - part[0][k]) * share)
            });
            // Well inside. The wall beside a stair can touch its edge.
            let within = |p: Xz| {
                let [along, side] = stair.local(p);
                let [left, right] = stair.reach(along / stair.length());
                let middle = (0.2..stair.length() - 0.2).contains(&along);
                middle && left + 0.4 < side && side < right - 0.4
            };
            points.filter(|&p| within(p)).count() > 0
        });
        hit.count()
    };
    stairs().iter().map(crossed).sum()
}

/// Places a step before either end of a stair that lie under one of these rows.
fn shut(rows: &[Shoulder]) -> usize {
    let ends = stairs()
        .iter()
        .filter(|stair| stair.steps > 0)
        .flat_map(|stair| {
            [(-0.2, 0.0), (stair.length() + 0.2, 1.0)]
                .into_iter()
                .flat_map(move |(along, end)| {
                    let [left, right] = stair.reach(end);
                    [0.25, 0.5, 0.75].map(|share| stair.place(along, left + (right - left) * share))
                })
        });
    ends.filter(|&p| rows.iter().any(|row| row.holds(p)))
        .count()
}

#[test]
fn no_row_of_stones_shuts_a_stair() {
    assert_eq!(shut(shoulders()), 0);
    // Control: a slab that once lay across the foot of the stair at (-125, 133).
    let slab = "-125.24\t132.45\t-125.24\t133.9\t-125.5\t133.9\t-125.62\t132.45\t18.699\t18.699\t1";
    assert!(shut(&[Shoulder::read(slab)]) > 0);
}

#[test]
fn no_wall_stands_in_a_stair() {
    assert_eq!(through(walls()), 0);
    // Control: with the openings filled in again some do.
    assert!(through(&CITY.edges) > 5);
}

#[test]
fn the_slopes_are_those_of_the_heights() {
    let step = 0.0001;
    // Each in the middle of its square metre, which reads one net.
    for at in [
        [-390.5, -104.5],
        [-159.5, 96.5],
        [200.5, -299.5],
        [295.5, -254.5],
        [-51.5, 248.5],
        [-249.5, 150.5],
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
    // Control: two nets can meet between two squares. The ground is as good as whole
    // there, but a slope measured across the joint would be another one.
    let [before, after] = [-step, step].map(|off| sample([-52.0, 248.0 + off])[0]);
    let slope = sample([-52.0, 248.0])[2];
    assert!((after - before).abs() < 0.001, "{before} {after}");
    assert!(((after - before) / (2.0 * step) - slope).abs() > 0.1);
}
