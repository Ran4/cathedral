use super::*;
use crate::{WALK_Y, nav::Edge, rooms::ROOMS_JSON, terrain::walls};

type Xz = [f64; 2];

fn level() -> NavData {
    let json = include_str!("../../../../../assets/world/navigation.json");
    let bits = include_bytes!("../../../../../assets/world/navigation.bin");
    NavData::from_parts(json, bits).expect("the committed graph of the level city")
}

fn city() -> NavData {
    NavData::terraced().expect("the committed graph of the terraced city")
}

/// Every straight part of a wall.
fn parts() -> impl Iterator<Item = [Xz; 2]> {
    let straight = |wall: &'static Vec<Xz>| wall.windows(2).map(|part| [part[0], part[1]]);
    walls().iter().flat_map(straight)
}

fn at([x, z]: Xz) -> Vec3 {
    Vec3::new(x, WALK_Y, z)
}

#[test]
fn the_terraced_city_keeps_every_number_of_the_level_one() {
    let level = level();
    let city = city()
        .with_rooms(ROOMS_JSON)
        .expect("its rooms are reached");
    assert!(city.baked_node_count() >= level.node_count());
    assert!(city.is_terraced() && !level.is_terraced());
    assert_eq!(city.places(), level.places());
    assert_eq!(city.sites(), level.sites());
    assert_eq!(city.doors(), level.doors());
    assert_eq!(city.forecourt(), level.forecourt());

    // Homes and doorsteps are shared by number and by point. A place may have
    // moved off a wall.
    for door in city.doors() {
        assert_eq!(
            city.node_xz(door.node),
            level.node_xz(door.node),
            "{door:?}"
        );
    }
    for place in city.places() {
        let [now, before] = [&city, &level].map(|nav| nav.node_point(place.node));
        assert!(now.distance(before) <= 1.3, "{place:?} {now:?} {before:?}");
    }

    let far = city.distances_from(city.forecourt());
    let lost: Vec<usize> = (0..far.len()).filter(|&node| far[node].is_none()).collect();
    assert!(lost.is_empty(), "no way to {lost:?}");
}

/// The links that a body could not walk on the terraces: how many go over the line of
/// a wall, and on how many the ground rises or falls too much from one foot to the next.
fn faults(nav: &NavData) -> [usize; 2] {
    let ground = Terrain::new(Profile::City).unwrap();
    let mut faults = [0; 2];
    for (from, edges) in nav.adjacency().iter().enumerate() {
        for &Edge { to, cost, .. } in edges.iter().filter(|edge| edge.to > from) {
            let ends = [from, to].map(|node| nav.node_xz(node));
            faults[0] += usize::from(parts().any(|part| crosses(ends, part)));

            let steps = (cost / 0.25).ceil().max(1.0) as usize;
            let height = |step: usize| {
                let t = step as f64 / steps as f64;
                let there = [0, 1].map(|k| ends[0][k] + (ends[1][k] - ends[0][k]) * t);
                ground.sample(there).expect("a link inside the city")[0]
            };
            let high = |step: usize| (height(step + 1) - height(step)).abs() > 0.25;
            faults[1] += usize::from((0..steps).any(high));
        }
    }
    faults
}

#[test]
fn no_link_goes_over_a_wall_or_a_step() {
    assert_eq!(faults(&city()), [0, 0]);
    // The same count tells the links of the level city that the terraces cut.
    let [walls, steps] = faults(&level());
    assert!(walls >= 90 && steps >= 60, "{walls} {steps}");
}

/// The middle of the open cells keeps clear of every wall, so whoever stands on one is
/// on the ground of that cell.
#[test]
fn the_open_ground_ends_before_the_walls() {
    let nav = city();
    for [a, b] in parts() {
        let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.1).ceil() as usize;
        for step in 0..=steps {
            let t = step as f64 / steps as f64;
            let [x, z] = [0, 1].map(|k| a[k] + (b[k] - a[k]) * t);
            assert!(!nav.is_walkable(x, z), "{x} {z}");
        }
    }
}

#[test]
fn a_wall_stands_between_two_people_only_where_it_is() {
    let [city, level] = [city(), level()];
    // Three metres of wall by the apse, with somebody above and somebody below.
    let [above, below, beside] = [[86.5, -117.0], [89.2, -117.0], [89.2, -113.0]].map(at);
    assert!(city.wall_between(above, below) && city.wall_between(below, above));
    assert!(!city.wall_between(below, beside));
    assert!(!level.wall_between(above, below));

    // Over a kerb of a quarter of a metre a hand reaches.
    let [low, high] = [[-12.7, 298.5], [-14.4, 297.7]];
    assert!(parts().any(|part| crosses([low, high], part)));
    assert!(!city.wall_between(at(low), at(high)));
}

#[test]
fn a_wall_is_as_long_as_its_line() {
    let wall = [[0.0, 0.0], [4.0, 0.0]];
    for (x, meets) in [(-0.1, false), (0.1, true), (3.9, true), (4.1, false)] {
        assert_eq!(crosses([[x, -1.0], [x, 1.0]], wall), meets, "{x}");
        assert_eq!(crosses([[x, 1.0], [x, -1.0]], wall), meets, "{x}");
    }
    // Two people on one side of it, and a walk right through a corner.
    assert!(!crosses([[1.0, 1.0], [3.0, 1.0]], wall));
    let corner = [[-3.0, 2.0], [0.0, 0.0], [4.0, 1.0]];
    let through = [[0.0, -1.0], [0.0, 1.0]];
    let met = [0, 1].map(|k| crosses(through, [corner[k], corner[k + 1]]));
    assert_ne!(met[0], met[1]);
}
