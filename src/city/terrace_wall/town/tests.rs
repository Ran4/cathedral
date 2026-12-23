//! What a line gets along it and at its ends. How the whole stands and what a body
//! does there is with the tests of the single walls.
use super::*;

/// Stones of a metre each: k is low, s has a parapet, f could have a rail and r has a view
/// as well.
fn chosen(stones: &str) -> String {
    let place = |stone: char| Place {
        leg: 0,
        span: [0.0, 1.0],
        length: 1.0,
        fall: [0.0; 2],
        step: 0.0,
        ground: [0.0; 2],
        fits: matches!(stone, 'f' | 'r'),
        open: stone == 'r',
        height: PARAPET_M,
        low: PLINTH_M,
        over: f32::MIN,
        edge: if stone == 'k' {
            Edge::Kerb
        } else {
            Edge::Stone
        },
    };
    let mut places: Vec<Place> = stones.chars().map(place).collect();
    choose(&mut places);
    rails(&mut places);
    let letter = |place: &Place| match place.edge {
        Edge::Kerb => 'k',
        Edge::Stone => 's',
        Edge::Rail => 'r',
    };
    places.iter().map(letter).collect()
}

#[test]
fn nothing_along_a_wall_is_too_short() {
    for (stones, built) in [
        ("k", "k"),
        ("s", "s"),
        ("kkkkk", "kkkkk"),
        ("rrrrr", "rrrrr"),
        // A kerb between two parapets, and one at an end.
        ("ssssksss", "ssssssss"),
        ("ssskksss", "ssskksss"),
        ("ksss", "ssss"),
        ("kksss", "kksss"),
        // A parapet grows both ways, and what it leaves of a kerb goes too.
        ("kkkkskkkk", "kkkssskkk"),
        ("skkkk", "ssskk"),
        ("ssskkskksss", "sssssssssss"),
        // A rail.
        ("sssrrrsss", "sssssssss"),
        ("sssrrrrsss", "sssrrrrsss"),
        ("krrrrk", "srrrrs"),
        // What is left between two of them.
        ("rrrrfrrrr", "rrrrrrrrr"),
        ("rrrrsrrrr", "rrrrsrrrr"),
        ("rrrrffrrrr", "rrrrssrrrr"),
        ("rrrrfsss", "rrrrssss"),
    ] {
        assert_eq!(chosen(stones), built, "from {stones}");
    }
}

/// Where the two ends of a line are cut, along its way.
fn ends(lines: &[Vec<Xz>], number: usize, houses: &[Vec<Xz>]) -> [Joint; 2] {
    let legs = walls(lines, houses)[number].legs();
    [legs[0].0[0], legs[legs.len() - 1].0[1]]
}

#[test]
fn a_wall_ends_at_what_it_meets() {
    let house = vec![vec![[0.0, -5.0], [1.0, 5.0], [-9.0, 6.0], [-10.0, -4.0]]];
    let long = vec![[20.0, -9.0], [20.0, 9.0]];
    let from = |z: f64| vec![[0.5, z], [20.0, z]];

    // Into the house along its face, and into the near side of the other wall.
    let [house_end, wall_end] = ends(&[from(0.0), long.clone()], 0, &house);
    for (out, face) in [(-HALF_M, 0.475), (0.0, 0.5), (HALF_M, 0.525)] {
        let at = house_end.at + house_end.across * out;
        assert!((at.y - out).abs() < 1e-9, "{at}");
        let inside = face - at.x;
        assert!((0.11..0.13).contains(&inside), "{inside} at {out}");
        let at = wall_end.at + wall_end.across * out;
        assert!((at.x - (20.0 - HALF_M + INTO_M)).abs() < 1e-9, "{at}");
    }
    // The same from the other side.
    let [wall_end, _] = ends(&[vec![[20.0, 0.0], [30.0, 0.0]], long.clone()], 0, &[]);
    assert!((wall_end.at.x - (20.0 + HALF_M - INTO_M)).abs() < 1e-9);

    // Free, the line is as long as it was.
    let [start, _] = ends(&[from(0.0)], 0, &[]);
    assert_eq!(start.at, DVec2::new(0.5, 0.0));
    assert!(matches!(
        walls(&[from(0.0)], &[])[0].ends,
        [End::Post, End::Post]
    ));

    // Of two that end in one place the first goes round the corner.
    let corner = [from(0.0), vec![[20.0, 0.0], [20.0, 9.0]]];
    let [_, first] = ends(&corner, 0, &[]);
    let [second, _] = ends(&corner, 1, &[]);
    assert_eq!(first.at, DVec2::new(20.0 + HALF_M, 0.0));
    assert!((second.at.y - (HALF_M - INTO_M)).abs() < 1e-9);

    // Nearly along a face it goes on until all of it is there.
    let along = vec![[10.0, 1.0], [20.0, 0.0]];
    let wall = vec![[0.0, 0.0], [40.0, 0.0]];
    let [_, far] = ends(&[along, wall], 0, &[]);
    assert!(far.at.x > 20.4 && far.at.x < 20.6, "{}", far.at);
}

/// The ground ends where the stone stands. Along the lower side and at the ends it
/// meets a wall, and from the upper side it would fall. The last line turns a little
/// more than a right angle, as a few of the town do.
#[test]
fn the_holes_are_the_walls() {
    let lines = [
        vec![[0.0, 0.0], [10.0, 0.0], [16.0, 5.0]],
        vec![[5.0, 0.0], [5.0, 8.0]],
        vec![[-112.0, 19.0], [-114.0, 17.0], [-106.0, 9.25]],
    ];
    let holes = holes(&lines, &[]);
    let walls = walls(&lines, &[]);
    let legs: Vec<Leg> = walls.iter().flat_map(TerraceWall::legs).collect();
    assert_eq!([holes.len(), legs.len()], [5, 5]);
    for ((corners, kinds), leg) in holes.into_iter().zip(legs) {
        let corners = corners.map(DVec2::from_array);
        let area = (0..4).map(|i| corners[i].perp_dot(corners[(i + 1) % 4]));
        let area = area.sum::<f64>() * 0.5;
        assert!((area - leg.length() * 2.0 * HALF_M).abs() < 1e-9, "{area}");
        for (i, kind) in kinds.into_iter().enumerate() {
            let middle = (corners[i] + corners[(i + 1) % 4]) * 0.5;
            let up = (middle - leg.at(0.5, 0.0)).dot(leg.way().perp());
            let drop = matches!(kind, EdgeKind::Drop);
            assert_eq!(drop, up > HALF_M * 0.9, "side {i} is {up} up");
            assert!(drop || matches!(kind, EdgeKind::Wall));
        }
    }
}

/// The places along the first part of a line of its own.
fn along(line: Vec<Xz>, town: &Town) -> Vec<(f64, Place)> {
    let leg = walls(&[line], &[])[0].legs()[0];
    let place = |span: [f64; 2]| {
        let middle = leg.at((span[0] + span[1]) * 0.5, 0.0);
        (middle.x, Place::new(0, &leg, span, town))
    };
    divide(0, &leg, &[]).into_iter().map(place).collect()
}

/// The next terrace begins halfway along, and that is no fall.
#[test]
fn a_parapet_is_higher_on_a_falling_street() {
    for (fall, height) in [(0.0, 1.3), (0.04, 1.3), (0.1, 1.54), (0.4, 1.6)] {
        let ground = |at: Vec2| {
            let upper = if at.x > 9.0 { 5.0 } else { 3.0 };
            at.x * fall + if at.y > 0.0 { upper } else { 0.0 }
        };
        for (x, place) in along(vec![[0.0, 0.0], [20.0, 0.0]], &Town::new(&[], &ground)) {
            let found = place.height;
            assert!(
                (found - height).abs() < 0.01,
                "{found} for {height} at {x:.2}"
            );
        }
    }
}

/// Opposite a house there is no view, and neither there nor opposite another wall is
/// there room for a buttress.
#[test]
fn what_stands_across_the_street_counts() {
    let ground = |at: Vec2| if at.y > 0.0 { 3.0 } else { 0.0 };
    let line = vec![[0.0, 0.0], [26.0, 0.0]];
    // The second house begins opposite one half of the first buttress.
    let both: &[(usize, f64)] = &[(0, 3.25), (0, 22.75)];
    for (from, stand) in [(8.0, both), (3.5, &both[1..])] {
        let house = [vec![[from, -3.0], [20.0, -3.0], [20.0, -9.0], [from, -9.0]]];
        let town = Town::new(&house, &ground);
        for (x, place) in along(line.clone(), &town) {
            assert_eq!(place.open, !(from..20.0).contains(&x), "at {x:.2}");
        }
        let mut wall = walls(&[line.clone()], &house);
        stone(&mut wall, &town);
        assert_eq!(wall[0].buttresses, stand);
    }

    for (width, count) in [(2.6, 0), (8.0, 2)] {
        let ground = |at: Vec2| {
            let lane = (-width as f32..0.0).contains(&at.y);
            if lane { 0.0 } else { 4.0 }
        };
        let lines = [[0.0, 10.0], [10.0, 0.0]].into_iter().zip([0.0, -width]);
        let lines: Vec<Vec<Xz>> = lines
            .map(|([from, to], z)| vec![[from, z], [to, z]])
            .collect();
        let mut walls = walls(&lines, &[]);
        stone(&mut walls, &Town::new(&[], &ground));
        for wall in &walls {
            assert_eq!(wall.buttresses.len(), count, "{width} m apart");
        }
    }
}

/// On a street as steep as a stair the solids are short, and next to a corner or a
/// house the slanting cut must not turn one inside out. Such a prism stops nobody.
#[test]
fn every_solid_of_a_steep_wall_is_convex() {
    let house = [vec![[-3.0, -9.0], [3.0, 9.0], [-9.0, 9.0], [-9.0, -9.0]]];
    let line = vec![[0.0, 0.0], [6.0, 4.0], [2.0, 10.0], [8.0, 14.0]];
    let ground = |at: Vec2| 0.45 * (at.x + at.y);
    let mut walls = walls(&[line], &house);
    let stone = stone(&mut walls, &Town::new(&house, &ground));
    assert!(stone.floors.len() > 40, "{}", stone.floors.len());
    for (outline, _) in stone.floors.iter().chain(&stone.solids) {
        let corner = |i: usize| Vec2::from_array(outline[i % 4]);
        for i in 0..4 {
            let [a, b, c] = [i, i + 1, i + 2].map(corner);
            assert!(a.distance(b) > 0.02, "{outline:?}");
            assert!((b - a).perp_dot(c - b) > 0.0, "{outline:?}");
        }
    }
}

/// Where a kerb ends square its solids are as short as anywhere else. A long one would
/// stand out of a steep street like a step that nobody sees.
#[test]
fn no_solid_of_a_steep_kerb_is_a_step() {
    let ground = |at: Vec2| 0.4 * at.x;
    let mut walls = walls(&[vec![[0.0, 0.0], [10.0, 0.0]]], &[]);
    let stone = stone(&mut walls, &Town::new(&[], &ground));
    assert!(stone.solids.is_empty() && stone.floors.len() > 40);
    for (outline, [_, top]) in &stone.floors {
        let low = outline.iter().map(|&[x, _]| x).fold(f32::MAX, f32::min);
        let over = top - ground(Vec2::new(low, 0.0));
        assert!(over < KERB_M + 2.0 * KERB_PLAY_M, "{over} at {low}");
    }
}

/// Each stone lies on the ground under it, and the next one would begin higher or lower.
/// Along the city their copings and rails are one line, up to where a parapet ends.
#[test]
fn copings_and_rails_run_on_from_stone_to_stone() {
    let houses = houses(&crate::city::plan::load());
    let terrain = terrain::Terrain::new(terrain::Profile::City).unwrap();
    let ground = |at: Vec2| terrain.sample(at.as_dvec2().to_array()).unwrap()[0] as f32;
    let town = Town::new(&houses, &ground).with(terrain::stairs(), terrain::shoulders());
    let walls = walls(terrain::walls(), &houses);
    let legs: Vec<Vec<Leg>> = walls.iter().map(TerraceWall::legs).collect();
    let steps = |pieces: &[Vec<Piece>]| {
        let (mut seen, mut steps) = (0, 0);
        for pair in pieces.iter().flat_map(|pieces| pieces.windows(2)) {
            let [a, b] = [&pair[0], &pair[1]];
            if a.edge == b.edge && !a.apart(b) {
                let coping = (a.coping[1] - b.coping[0]).abs();
                let top = (a.top[1] - b.top[0]).abs();
                seen += 1;
                steps += usize::from(coping.max(top) > 0.02);
            }
        }
        [seen, steps]
    };
    let measured = measure(&walls, &legs, &town).into_iter();
    let mut pieces: Vec<Vec<Piece>> = measured.map(|(pieces, _)| pieces).collect();
    let before = steps(&pieces);
    let tops = pieces.clone();
    for (pieces, legs) in pieces.iter_mut().zip(&legs) {
        even(pieces, legs);
    }
    let after = steps(&pieces);
    eprintln!("TERRACE_JOINTS before={before:?} after={after:?}");
    assert!(before[1] > 500, "{before:?}");
    assert_eq!(after, [before[0], 0]);
    // No jump gets up on the low stone of a rail, from the street or from steps below.
    let reach = |least: f32| {
        let mut within = 0;
        for (pieces, legs) in pieces.iter().zip(&legs) {
            for piece in pieces.iter().filter(|piece| piece.edge == Edge::Rail) {
                let leg = &legs[piece.leg];
                let low = |share: f64| {
                    let street = leg.beside(share, -1.0, &ground).into_iter();
                    let steps = CLIMB_M.map(|out| town.stone(leg.at(share, -HALF_M - out)));
                    let below = street.chain(steps.into_iter().flatten());
                    let part = (share - piece.span[0]) / (piece.span[1] - piece.span[0]);
                    let [a, b] = piece.coping;
                    a + (b - a) * part as f32 - below.fold(f32::MIN, f32::max)
                };
                let lows = samples(leg.length(), piece.span).into_iter().map(low);
                within += usize::from(lows.fold(f32::MAX, f32::min) < least);
            }
        }
        within
    };
    eprintln!(
        "TERRACE_LOW within={} near={}",
        reach(PARAPET_M),
        reach(1.35)
    );
    assert_eq!(reach(PARAPET_M - 0.01), 0);
    assert!(reach(1.35) > 20);
    // None has got lower, nor much higher.
    for (old, new) in tops.iter().flatten().zip(pieces.iter().flatten()) {
        for (old, new) in old.top.into_iter().zip(new.top) {
            assert!(
                (0.0..JUMP_M + FILL_M + 0.001).contains(&(new - old)),
                "{old} {new}"
            );
        }
    }
}
