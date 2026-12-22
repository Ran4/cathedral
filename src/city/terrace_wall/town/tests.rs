//! What a line gets along it and at its ends. How the whole stands and what a body
//! does there is with the tests of the single walls.
use super::*;

/// Stones of a metre each: k is low, s has a parapet and r a view as well.
fn chosen(stones: &str) -> String {
    let place = |stone: char| Place {
        leg: 0,
        span: [0.0, 1.0],
        length: 1.0,
        fall: [0.0; 2],
        open: stone == 'r',
        height: PARAPET_M,
        edge: if stone == 'k' {
            Edge::Kerb
        } else {
            Edge::Stone
        },
    };
    let mut places: Vec<Place> = stones.chars().map(place).collect();
    choose(&mut places);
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
        ("sssskksss", "sssssssss"),
        ("ssskkksss", "ssskkksss"),
        ("ksss", "ssss"),
        ("kksss", "kksss"),
        // A parapet grows both ways, and what it leaves of a kerb goes too.
        ("kkkkskkkk", "kkkssskkk"),
        ("skkkk", "ssskk"),
        ("ssskkkskkksss", "sssssssssssss"),
        // A rail.
        ("sssrrrsss", "sssssssss"),
        ("sssrrrrsss", "sssrrrrsss"),
        ("krrrrk", "srrrrs"),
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
/// meets a wall, and from the upper side it would fall.
#[test]
fn the_holes_are_the_walls() {
    let lines = [
        vec![[0.0, 0.0], [10.0, 0.0], [16.0, 5.0]],
        vec![[5.0, 0.0], [5.0, 8.0]],
    ];
    let holes = holes(&lines, &[]);
    let walls = walls(&lines, &[]);
    let legs: Vec<Leg> = walls.iter().flat_map(TerraceWall::legs).collect();
    assert_eq!([holes.len(), legs.len()], [3, 3]);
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
