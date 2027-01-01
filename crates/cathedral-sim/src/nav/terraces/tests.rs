use super::*;
use crate::{
    WALK_Y,
    nav::{Edge, LocalPathBudget},
    rooms::ROOMS_JSON,
    terrain::{Stair, shoulders, walls},
};

/// From one foot to the next: a riser, on a slope as steep as a stair.
pub(crate) const STEP_M: f64 = 0.27;

type Xz = [f64; 2];

fn level() -> NavData {
    NavData::level()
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

/// Ways over open ground that the script leaves out when the way round is just short enough
/// for it, unless they are in its list (`KEPT`). Without them twenty-three people walked forty
/// metres further to the Draper's Reach.
#[test]
fn people_go_straight_over_the_yard_and_between_the_cloth_halls() {
    let city = city();
    // From node to node. `route_between` would end at the nearest street, up to eight metres
    // beside the way.
    let node = |point: Xz| {
        let mut nodes = 0..city.baked_node_count();
        nodes.find(|&node| city.node_point(node).distance(at(point)) < 0.01)
    };
    for ends in [
        [[201.875, 144.875], [217.1, 104.33]],
        [[84.875, 243.625], [68.28, 227.51]],
        [[142.375, 221.375], [129.76, 197.58]],
    ] {
        let [from, to] = ends.map(|end| node(end).expect("the way ends there"));
        let way = city.route_nodes(from, to).expect("a way");
        let straight = city.node_point(from).distance(city.node_point(to));
        let limit = straight * 1.1 + 1.0;
        assert!(way.length_m < limit, "{ends:?} {} {straight}", way.length_m);

        // Control: whoever has to go round without it goes farther than that.
        let own = &way.nodes[1..way.nodes.len() - 1];
        let round = city
            .route_nodes_avoiding(from, to, own)
            .expect("a way round");
        assert!(
            round.length_m > limit,
            "{ends:?} {} {straight}",
            round.length_m
        );
    }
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
    let mut faults = [0; 2];
    for (from, edges) in nav.adjacency().iter().enumerate() {
        for &Edge { to, cost, .. } in edges.iter().filter(|edge| edge.to > from) {
            let ends = [from, to].map(|node| nav.node_xz(node));
            faults[0] += usize::from(parts().any(|part| crossing(ends, part).is_some()));

            let steps = (cost / 0.25).ceil().max(1.0) as usize;
            let height = |step: usize| {
                let t = step as f64 / steps as f64;
                let there = [0, 1].map(|k| ends[0][k] + (ends[1][k] - ends[0][k]) * t);
                footing(there).expect("a link inside the city")
            };
            let high = |step: usize| (height(step + 1) - height(step)).abs() > STEP_M;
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
    assert!(walls >= 80 && steps >= 80, "{walls} {steps}");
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

/// The stones beside a stair are up to a metre and a half high. No open cell has its middle
/// on one, unless a stair is there too.
#[test]
fn nobody_walks_on_the_stones_beside_a_stair() {
    let (mut asked, mut open) = (0, [0; 2]);
    let (city, level) = (city(), level());
    let grid = city.grid();
    for row in shoulders() {
        let [xs, zs] = [0, 1].map(|k| row.outline.map(|corner| corner[k]));
        let span = |of: [f64; 4], from: f64| {
            let cell = |at: f64| ((at - from) / grid.cell_m) as usize;
            let ends = of.iter().copied();
            cell(ends.clone().fold(f64::MAX, f64::min))..=cell(ends.fold(f64::MIN, f64::max))
        };
        for r in span(zs, grid.z0) {
            for c in span(xs, grid.x0) {
                let (x, z) = grid.centre(r, c);
                if row.holds([x, z]) && !stairs().iter().any(|stair| stair.holds([x, z])) {
                    asked += 1;
                    open[0] += usize::from(city.is_walkable(x, z));
                    open[1] += usize::from(level.is_walkable(x, z));
                }
            }
        }
    }
    assert_eq!(open[0], 0, "of {asked}");
    // The same places are street in the level city.
    assert!(open[1] >= 1000, "{open:?} of {asked}");
}

/// The bake shuts a place where it takes two low steps for a high one.
#[test]
fn every_stair_is_open_from_its_foot_to_its_head() {
    let nav = city();
    let open = |stair: &Stair| {
        let long = stair.length();
        let [from, to] = [(0.0, -0.6), (1.0, long + 0.6)].map(|(share, along)| {
            let [left, right] = stair.reach(share);
            let side = |k: u32| left + (right - left) * f64::from(k) / 20.0;
            let places = (0..=20).map(|k| at(stair.place(along, side(k))));
            let places = places.filter(|p| nav.is_walkable(p.x, p.z));
            places.collect::<Vec<_>>()
        });
        let ways = from.iter().flat_map(|&a| to.iter().map(move |&b| (a, b)));
        ways.filter_map(|(a, b)| nav.local_route(a, b, LocalPathBudget::VISIT))
            .any(|way| way.length_m <= long + 3.0)
    };
    let flights = stairs().iter().filter(|stair| stair.steps > 0);
    let shut: Vec<_> = flights.filter(|stair| !open(stair)).collect();
    assert!(shut.is_empty(), "{shut:?}");
}

/// A walk that begins off the graph tries the nodes nearest as the crow flies. Beside a
/// wall all of those could lie past it. The way there goes round the wall.
#[test]
fn whoever_stands_in_the_street_finds_the_graph() {
    let nav = city();
    let grid = nav.grid();
    let mut asked = 0;
    for row in (0..grid.h).step_by(32) {
        for col in (0..grid.w).step_by(32) {
            let (x, z) = grid.centre(row, col);
            if nav.is_walkable(x, z) {
                asked += 1;
                let found = nav.street_connector(at([x, z]));
                let (_, walk) = found.unwrap_or_else(|| panic!("no way from {x} {z}"));
                let mut steps = walk.points.windows(2);
                let falls = steps.find(|step| nav.wall_between(step[0], step[1]));
                assert!(falls.is_none(), "{x} {z} {falls:?}");
            }
        }
    }
    assert!(asked > 4000, "{asked}");
}

#[test]
fn a_wall_stands_between_two_people_only_where_it_is() {
    let [city, level] = [city(), level()];
    // Three metres of wall by the apse, with somebody above and somebody below.
    let [above, below, beside] = [[86.5, -117.0], [89.2, -117.0], [89.2, -113.0]].map(at);
    assert!(city.wall_between(above, below) && city.wall_between(below, above));
    assert!(!city.wall_between(below, beside));
    assert!(!level.wall_between(above, below));

    // On either side of a terrace two metres and a half high, on much the same ground.
    let [near, far] = [[-102.56, -4.203], [-99.159, -2.196]].map(at);
    assert!(city.wall_between(near, far));

    // A hand reaches over a kerb of a quarter of a metre, and down a slope past the end
    // of a wall, where the ground does not step.
    for way in [
        [[-12.7, 298.5], [-14.4, 297.7]],
        [[-11.662, 210.346], [-15.498, 210.949]],
    ] {
        assert!(parts().any(|part| crossing(way, part).is_some()));
        assert!(!city.wall_between(at(way[0]), at(way[1])), "{way:?}");
    }
}

#[test]
fn a_stair_through_a_wall_joins_the_two_terraces() {
    let nav = city();
    let mut through = 0;
    for stair in stairs() {
        let ends = [-0.4, stair.length() + 0.4].map(|along| stair.place(along, 0.0));
        let [below, above] = ends.map(|p| footing(p).expect("a stair inside the city"));
        assert!(!nav.wall_between(at(ends[0]), at(ends[1])), "{stair:?}");
        // The short ones, that were cut for the sake of a way through.
        through += usize::from(above - below > 0.5 && stair.length() < 3.0);
    }
    assert!(through >= 12, "{through}");

    // Beside a flight along a wall it is as far down as from the terrace.
    let [flight, street, terrace] = [[90.37, -81.97], [92.2, -82.6], [87.9, -81.1]].map(at);
    assert!(nav.wall_between(flight, street) && nav.wall_between(street, flight));
    assert!(nav.wall_between(street, terrace));
}

#[test]
fn nobody_falls_between_a_flight_and_its_landing() {
    let pairs = stairs().windows(2).filter(|pair| pair[1].steps == 0);
    let mut landings = 0;
    for pair in pairs {
        let (flight, landing) = (&pair[0], &pair[1]);
        let from = flight.place(flight.length() - 0.2, 0.0);
        let to = landing.place(0.2, 0.0);
        let top = landing.heights[0][0];
        for step in 0..=1000 {
            let t = f64::from(step) / 1000.0;
            let there = [0, 1].map(|k| from[k] + (to[k] - from[k]) * t);
            let y = footing(there).unwrap();
            assert!((y - top).abs() < STEP_M, "{there:?} {y} {top}");
        }
        landings += 1;
    }
    assert_eq!(landings, 4);
}

#[test]
fn a_wall_is_as_long_as_its_line() {
    let wall = [[0.0, 0.0], [4.0, 0.0]];
    for (x, meets) in [(-0.1, false), (0.1, true), (3.9, true), (4.1, false)] {
        let there = crossing([[x, -1.0], [x, 3.0]], wall);
        let back = crossing([[x, 3.0], [x, -1.0]], wall);
        assert_eq!(there, meets.then_some(0.25), "{x}");
        assert_eq!(back, meets.then_some(0.75), "{x}");
    }
    // Two people on one side of it, and a walk right through a corner.
    assert_eq!(crossing([[1.0, 1.0], [3.0, 1.0]], wall), None);
    let corner = [[-3.0, 2.0], [0.0, 0.0], [4.0, 1.0]];
    let through = [[0.0, -1.0], [0.0, 1.0]];
    let met = [0, 1].map(|k| crossing(through, [corner[k], corner[k + 1]]).is_some());
    assert_ne!(met[0], met[1]);
}

/// Whoever changes the ground, a stair, a buttress or the streets of the level city has to
/// make these streets again. The script says whether they are what it makes today. It writes
/// nothing in `assets`, but it needs `uv`, 1.2 GB of memory and a minute. A job without the
/// network needs `UV_OFFLINE=1` and a cache with the libraries.
#[test]
#[ignore = "requires uv + python; asks the bake whether the committed streets are its own"]
fn the_streets_are_what_the_tables_of_today_make() {
    let script = "scripts/terrain/bake_terrace_navigation.py";
    let bake = std::process::Command::new("uv")
        .args(["run", "--script", script, "--check"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("uv runs the bake");
    let said = String::from_utf8_lossy(&bake.stderr);
    assert!(bake.status.success(), "{script}: {said}");
}
