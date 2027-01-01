//! The navigation acceptance suite — `cargo test -p cathedral-sim navigation`.
//!
//! Several of these were written for us in `lore/places/04_routes_and_sightlines.md`
//! under "Route acceptance tests for later builds"; the rest are the mechanical
//! guards from `features/implemented/movement/02_navigation.md` §8. They load the committed
//! artifacts exactly as the host does — no filesystem, no bake at test time.

use serde_json::Value;

use super::*;

const NAV_JSON: &str = include_str!("../../../../assets/world/navigation.json");
const NAV_BIN: &[u8] = include_bytes!("../../../../assets/world/navigation.bin");
const PLAN_JSON: &str = include_str!("../../../../lore/places/ombreval_buildings.json");

/// The streets of one city: `mod.rs` takes this file in once for each.
fn nav() -> NavData {
    NavData::for_tests(module_path!())
}

fn plan() -> Value {
    serde_json::from_str(PLAN_JSON).expect("the cadastral plan is valid JSON")
}

fn road_points(plan: &Value, id: &str) -> Vec<[f64; 2]> {
    plan["roads"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("road {id} exists"))["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()])
        .collect()
}

fn point(xz: [f64; 2]) -> Vec3 {
    Vec3::new(xz[0], WALK_Y, xz[1])
}

fn straight_len(pts: &[[f64; 2]]) -> f64 {
    pts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
        })
        .sum()
}

#[test]
fn navigation_loads_with_a_plausible_shape() {
    let nav = nav();
    assert!(nav.node_count() > 500, "a real street graph");
    assert_eq!(nav.grid().cell_m, 0.25);
    assert!((nav.grid().agent_radius_m - 0.35).abs() < 1e-9);
    // Player spawn is on the walkable apron before the west doors.
    assert!(nav.is_walkable(0.0, 95.0));
    // The choir, beyond the middle of the nave, is still closed.
    assert!(!nav.is_walkable(0.0, -50.0));
    // Beyond the south wall is not walkable.
    assert!(!nav.is_walkable(0.0, -800.0));
}

#[test]
fn navigation_the_nave_has_one_checked_way_out() {
    let nav = nav().with_rooms(crate::rooms::ROOMS_JSON).unwrap();
    let side = nav.node_point(nav.place("The Lanthorn").unwrap().node);
    let gate = nav.node_point(nav.place("The Great Rose and eye").unwrap().node);
    assert_eq!(side, point([-44.375, -6.625]));
    assert_eq!(gate, point([0.125, 81.625]));
    assert!(!nav.is_walkable(0.0, 28.5));
    // Open between the piers, and not in one, past them, by the leaves of the doors, or
    // beside the runner nearer the altar.
    assert!(nav.is_walkable(4.0, 44.0) && nav.is_walkable(-11.0, 64.0));
    for [x, z] in [[12.0, 56.0], [20.0, 50.0], [5.2, 74.0], [-8.0, 30.0]] {
        assert!(!nav.is_walkable(x, z), "{x} {z}");
    }
    for inside in [
        point([-2.3, 32.5]),
        point([2.3, 32.5]),
        point([1.0, 46.0]),
        point([9.0, 50.0]),
    ] {
        assert!(
            nav.local_route(inside, gate, LocalPathBudget::VISIT)
                .is_none()
        );
        let (node, walk) = nav.street_connector(inside).unwrap();
        assert_eq!(nav.node_point(node), gate);
        assert_eq!(walk.points[0], inside);
        let sill = *walk.points.last().unwrap();
        assert!(sill.x.abs() <= 3.0 && sill.distance(gate) < 3.0);
        // By the gap behind the row, and then along the aisle.
        let far = |p: &&Vec3| p.x != inside.x && (35.0..80.0).contains(&p.z);
        let mut aisle = walk.points.iter().filter(far);
        assert!(aisle.all(|p| p.x.abs() <= 0.5), "{:?}", walk.points);
        assert_eq!(walk.expanded_cells, 0);
        for (start, end) in [(inside, side), (side, inside)] {
            let route = nav.connected_route(start, end, 0.6).unwrap();
            assert_eq!(route.points[0], start);
            assert_eq!(route.points.last(), Some(&end));
            assert!(route.points.contains(&sill));
            assert!(
                route
                    .points
                    .windows(2)
                    .all(|p| nav.segment_walkable_exact(p[0], p[1]))
            );
        }
    }
    // The Gradine is still outside this connector. Earlier street starts
    // within the footprint retain their reviewed outward correction.
    assert!(
        nav.nave_door(nav.node_point(nav.place("The Gradine").unwrap().node))
            .is_none()
    );
    for start in [point([0.0, 45.0]), point([-8.0, 25.0])] {
        let outside = nav.initial_surface_position(start, 40.0, &[]).unwrap();
        assert!(outside.distance(start) > 20.0);
        assert!(nav.street_start(outside));
    }
}

/// Jonet Ashe begins the day in a yard. In the level city the sixteen nodes nearest to it lie in
/// the streets behind the houses, and the way out is to the next one. While no more than sixteen
/// were tried, the day passed there. In the other the nearest node is the way out.
#[test]
fn navigation_there_is_a_way_out_of_the_yard_where_jonet_ashe_begins() {
    let nav = nav();
    let yard = point([-250.4985, -339.9576]);
    let (node, walk) = nav.street_connector(yard).unwrap();
    let out = nav.node_point(node);
    let nodes = (0..nav.baked_node_count()).map(|n| nav.node_point(n));
    let nearer = nodes.filter(|at| at.distance(yard) < out.distance(yard));
    assert_eq!(nearer.count(), if nav.is_terraced() { 0 } else { 16 });
    assert!(nav.is_terraced() || walk.length_m >= 20.0);
    assert!(walk.length_m <= 30.0, "{}", walk.length_m);
    for post in ["The Wickmarket", "The Tallage"] {
        let post = nav.node_point(nav.place(post).unwrap().node);
        let way = nav.connected_route(yard, post, 0.4).unwrap().points;
        assert_eq!((way[0], way.last()), (yard, Some(&post)));
        let mut steps = way.windows(2);
        assert!(steps.all(|p| nav.segment_walkable_exact(p[0], p[1])));
    }
}

/// Whoever stands where no street can be reached asks for a way every few seconds. It is
/// searched for once. Only the level city has such places, see
/// `terraces/tests.rs: whoever_stands_in_the_street_finds_the_graph`.
#[test]
fn navigation_a_place_with_no_way_to_the_streets_is_searched_once() {
    let nav = NavData::level();
    let ask = |nav: &NavData, from: Vec3| {
        let before = crate::work::Work::done();
        let found = nav.street_connector(from);
        (found, crate::work::Work::since(before).walks_lost)
    };
    // Another yard of the level city. Thirteen nodes lie within thirty metres of it, and to
    // each of them it is farther than that to walk.
    let shut_in = point([70.875, -329.625]);
    let (found, lost) = ask(&nav, shut_in);
    assert!(found.is_none() && lost > 0, "{found:?} {lost}");
    for asked in [&nav, &nav.clone()] {
        assert_eq!(ask(asked, shut_in), (None, 0));
    }
    // What has been asked is no part of the city.
    assert_eq!(nav, NavData::level());
    // Elsewhere there is a way, and it is the same every time.
    let street = nav.node_point(nav.place("The Wickmarket").unwrap().node);
    let (found, _) = ask(&nav, street);
    assert!(found.is_some());
    assert_eq!(ask(&nav, street).0, found);
}

/// A search with a limit finds the same way as one without, or none if that is too long. It opens
/// a single node when the goal is too far off as the crow flies, and never more than the other.
#[test]
fn navigation_a_search_gives_up_at_its_limit_and_not_before() {
    let opened = |search: &dyn Fn() -> Option<Route>| {
        let before = crate::work::Work::done();
        let found = search();
        (found, crate::work::Work::since(before).nodes)
    };
    let nav = nav();
    let (mut near, mut round_about, mut far) = (0, 0, 0);
    for start in (0..nav.baked_node_count()).step_by(431) {
        for goal in (0..nav.baked_node_count()).step_by(397) {
            let [a, b] = [start, goal].map(|n| nav.node_point(n));
            let (way, all) = opened(&|| nav.route_nodes(start, goal));
            let (within, some) = opened(&|| nav.route_nodes_within(start, goal, 130.0));
            let short = way.filter(|way| way.length_m <= 130.0);
            assert_eq!(within, short, "{start} to {goal}");
            assert!(some <= all, "{start} to {goal}: {some} and {all}");
            if a.distance(b) > 130.1 {
                assert_eq!(some, 1, "{start} to {goal}");
                far += 1;
            } else if within.is_some() {
                near += 1;
            } else {
                round_about += 1;
            }
        }
    }
    assert!(
        near > 10 && round_about > 10 && far > 100,
        "{near} {round_about} {far}"
    );
}

/// What a save holds for its city, since the streets were made anew on 2026-12-26. The game
/// refuses a save with any other (`Checkpoint::verify`), so a change that fails here ends every
/// game that somebody has saved.
#[test]
fn navigation_the_saves_of_both_cities_still_load() {
    let areas = include_str!("../../../../assets/world/areas.json");
    let areas = crate::AreaMap::from_json_str(areas).unwrap();
    let shelters = include_str!("../../../../assets/world/shelters.json");
    let shelters = crate::ShelterMap::from_json_str(shelters).unwrap();
    for (nav, saved) in [
        (NavData::level(), 11777791060805814174),
        (NavData::terraced().unwrap(), 17801928807585730973),
    ] {
        let nav = nav.with_rooms(crate::rooms::ROOMS_JSON).unwrap();
        let now: u64 = crate::geometry_fingerprint(Some(&nav), &areas, &shelters);
        assert_eq!(now, saved);
    }
}

#[test]
fn navigation_distance_cache_matches_routes_and_reuses_destination_tables() {
    let cold = nav();
    let nav = nav();
    // A different origin reuses the same destination row, as does a clone.
    let destination = nav.place("The Harne Gate").unwrap().node;
    assert!(nav.distance_cache.0[destination].get().is_none());
    for start in (0..nav.node_count()).step_by(97) {
        let cached = nav.cached_distance_m(start, destination).unwrap();
        let route = nav.route_nodes(start, destination).unwrap();
        assert!((cached - route.length_m).abs() < 0.001);
    }
    let row = nav.distance_cache.0[destination].get().unwrap();
    let cloned = nav.clone();
    assert!(std::ptr::eq(
        row.as_ptr(),
        cloned.distance_cache.0[destination].get().unwrap().as_ptr()
    ));
    assert_eq!(
        nav.distance_cache
            .0
            .iter()
            .filter(|row| row.get().is_some())
            .count(),
        1
    );
    assert!(cold.distance_cache.0[destination].get().is_none());
    assert_eq!(nav, cold, "cache warmth must not change graph equality");
    assert_eq!(nav.cached_distance_m(usize::MAX, destination), None);
    assert_eq!(nav.cached_distance_m(0, usize::MAX), None);

    // Same node indices, changed topology: no stale values from the old graph.
    let mut doc: Value = serde_json::from_str(NAV_JSON).unwrap();
    doc["edges"] = serde_json::json!([]);
    let disconnected = NavData::from_parts(&doc.to_string(), NAV_BIN).unwrap();
    let other = (destination + 1) % nav.node_count();
    assert_eq!(disconnected.cached_distance_m(other, destination), None);
    assert_eq!(
        disconnected.cached_distance_m(destination, destination),
        Some(0.0)
    );
}

/// Both cities' bitsets must still match the manifest their JSON carries, so the
/// two files cannot silently drift apart in a commit. A dependency-free FNV-1a
/// stands in for the sha256 the crate cannot hash.
#[test]
fn navigation_bitset_matches_its_manifest() {
    for (json, bitset) in [
        (NAV_JSON, NAV_BIN),
        (terraces::TERRACES_JSON, terraces::TERRACES_BIN),
    ] {
        let manifest: Value = serde_json::from_str(json).unwrap();
        let claimed = manifest["grid"]["bitset_fnv1a"]
            .as_u64()
            .expect("the manifest carries bitset_fnv1a");
        let mut fnv: u64 = 0xcbf2_9ce4_8422_2325;
        for &byte in bitset {
            fnv = (fnv ^ byte as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        assert_eq!(
            fnv, claimed,
            "navigation.bin no longer matches navigation.json"
        );
    }
}

/// Every named place routes from the cathedral forecourt. Since the 0.7x
/// shrink even "Outer Serle wharves" bakes: its anchor moved within the 60 m
/// place-snap of the River Gate street nodes, so walking there ends at the
/// gate — the closest dry ground the city offers (02_navigation.md §6).
///
/// This pins the *identity* of the present places, not just their count: the
/// baked set must be exactly the plan's `named_place_index` names. A
/// count-only check would pass a 1-for-1 swap, which this does not.
#[test]
fn every_named_place_is_reachable() {
    use std::collections::BTreeSet;

    let nav = nav();
    let plan = plan();

    let expected: BTreeSet<String> = plan["named_place_index"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect();

    let present: BTreeSet<String> = nav.places().iter().map(|p| p.name.clone()).collect();
    assert_eq!(
        present, expected,
        "the baked places must be exactly the plan anchors"
    );

    let dist = nav.distances_from(nav.forecourt());
    let unreachable: Vec<&str> = nav
        .places()
        .iter()
        .filter(|p| dist[p.node].is_none())
        .map(|p| p.name.as_str())
        .collect();
    assert!(
        unreachable.is_empty(),
        "these named places do not route from the forecourt: {unreachable:?}"
    );
}

/// The test M1 exists to catch: the `stable_hash % polygon.len()` door once put
/// 106 front doors against a wall. Picking the edge by reachability takes it from
/// 2,154 to essentially every building — 1,025 in the post-shrink fabric. The
/// five buildings the renderer draws no door for (the Lanthorn, the malt-house
/// and the three bridges) plus two enclosed parcels with no reachable edge
/// correctly get none, so 1,032 − 5 − 2 = 1,025 is the ceiling; the floor
/// keeps a little headroom.
#[test]
fn every_door_is_reachable() {
    let nav = nav();
    assert!(
        nav.doors().len() >= 1_020,
        "expected >= 1020 doors, baked {}",
        nav.doors().len()
    );
    let dist = nav.distances_from(nav.forecourt());
    let stranded = nav
        .doors()
        .iter()
        .filter(|d| dist[d.node].is_none())
        .count();
    assert_eq!(
        stranded, 0,
        "{stranded} baked doors do not route from the forecourt"
    );
}

/// Every graph edge lies on walkable ground: the midpoint of each edge is inside
/// the bitset. Guards against a route that clips a wall.
#[test]
fn graph_matches_bitset() {
    let nav = nav();
    let mut bad = 0;
    for (a, edges) in nav.adjacency().iter().enumerate() {
        let pa = nav.node_xz(a);
        for edge in edges {
            if edge.to <= a {
                continue; // each undirected edge once
            }
            let pb = nav.node_xz(edge.to);
            let mid = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
            if !nav.is_walkable(mid[0], mid[1]) {
                bad += 1;
            }
        }
    }
    assert_eq!(bad, 0, "{bad} graph edges have a non-walkable midpoint");
}

/// Every one of the 49 road centrelines is traversable end to end on the graph.
/// A schematic centreline may clip a building (St Maren's sits across one); the
/// graph re-routes around it, so the road stays passable without walking through
/// a wall.
#[test]
fn roads_are_walkable_end_to_end() {
    let nav = nav();
    let plan = plan();
    let roads = plan["roads"].as_array().unwrap();
    assert_eq!(roads.len(), 49);
    for road in roads {
        let id = road["id"].as_str().unwrap();
        let pts = road_points(&plan, id);
        let route = nav
            .route_between(point(pts[0]), point(*pts.last().unwrap()))
            .unwrap_or_else(|| panic!("road {id} has no end-to-end route"));
        let ratio = route.length_m / straight_len(&pts).max(1.0);
        assert!(
            ratio < 2.5,
            "road {id} detours {ratio:.2}x its length — likely disconnected"
        );
    }
}

/// The Draper's Reach is a covered trade route; its three cloth halls sit across
/// it, but it still walks nearly straight through.
#[test]
fn the_reach_is_passable() {
    let nav = nav();
    let plan = plan();
    let pts = road_points(&plan, "drapers_reach");
    let route = nav
        .route_between(point(pts[0]), point(*pts.last().unwrap()))
        .expect("the Draper's Reach routes end to end");
    let ratio = route.length_m / straight_len(&pts).max(1.0);
    assert!(
        ratio < 1.5,
        "the Reach should be near-direct, got {ratio:.2}x"
    );
}

/// The malt-house stands *over* Malt Passage: it is an overhead structure, so the
/// ground beneath stays open and the named place routes.
#[test]
fn malt_passage_is_passable() {
    let nav = nav();
    let plan = plan();
    let malt = plan["buildings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == "named_malt_house")
        .unwrap();
    let poly = malt["polygon"].as_array().unwrap();
    let n = poly.len() as f64;
    let cx: f64 = poly.iter().map(|p| p[0].as_f64().unwrap()).sum::<f64>() / n;
    let cz: f64 = poly.iter().map(|p| p[1].as_f64().unwrap()).sum::<f64>() / n;
    assert!(
        nav.is_walkable(cx, cz),
        "the ground under the malt-house must stay walkable"
    );
    let dist = nav.distances_from(nav.forecourt());
    let passage = nav
        .place("Malt Passage")
        .expect("Malt Passage is a named place");
    assert!(
        dist[passage.node].is_some(),
        "Malt Passage routes from the forecourt"
    );
}

/// The Cut is a filled, dry canal — a 20 m cartway and the widest walkable space
/// in Ombreval. Its centreline is almost entirely walkable and it routes the full
/// length (Chain Bridge to Old Sluice).
#[test]
fn the_cut_is_walkable() {
    let nav = nav();
    let plan = plan();
    let pts = road_points(&plan, "cut");

    let mut walkable = 0;
    let mut total = 0;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        let steps = (len / 0.5).ceil() as usize;
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let x = a[0] + (b[0] - a[0]) * t;
            let z = a[1] + (b[1] - a[1]) * t;
            total += 1;
            if nav.is_walkable(x, z) {
                walkable += 1;
            }
        }
    }
    let fraction = walkable as f64 / total as f64;
    assert!(
        fraction > 0.95,
        "the dry Cut should be almost entirely walkable, got {fraction:.2}"
    );
    assert!(
        nav.route_between(point(pts[0]), point(*pts.last().unwrap()))
            .is_some(),
        "the Cut routes end to end"
    );
}

/// Wickmarket to Tallage — the lore's own route acceptance test — connects.
#[test]
fn wickmarket_to_tallage_connects() {
    let nav = nav();
    let wick = nav.place("The Wickmarket").expect("Wickmarket exists");
    let tallage = nav.place("The Tallage").expect("Tallage exists");
    assert!(nav.reachable(wick.node, tallage.node));
}

/// A* and Dijkstra agree on reachability, and a route's traced polyline starts
/// and ends where it should.
#[test]
fn route_is_self_consistent() {
    let nav = nav();
    let a = nav.forecourt();
    let b = nav.place("The Wickmarket").unwrap().node;
    let route = nav.route_nodes(a, b).expect("a route exists");
    assert_eq!(*route.nodes.first().unwrap(), a);
    assert_eq!(*route.nodes.last().unwrap(), b);
    assert_eq!(route.points.len(), route.nodes.len());
    assert_eq!(route.half_width_m.len(), route.nodes.len());
    assert!(route.length_m > 0.0);
    // every routed point is on walkable ground
    for p in &route.points {
        assert!(
            nav.is_walkable(p.x, p.z),
            "routed point {p:?} is off-surface"
        );
    }
}

/// The longest unbroken off-surface stretch of `a` → `b`, in metres. Walked at
/// 0.05 m — five times finer than `offset_route`'s own stride — so a lane cannot
/// clear this by merely agreeing with the production sampling.
fn off_surface_run_m(nav: &NavData, a: Vec3, b: Vec3) -> f64 {
    let length = ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt();
    if length < 1e-9 {
        return 0.0;
    }
    let steps = (length / 0.05).ceil() as usize;
    let stride = length / steps as f64;
    let (mut run, mut worst) = (0.0_f64, 0.0_f64);
    for s in 0..=steps {
        let t = s as f64 / steps as f64;
        if nav.is_walkable(a.x + (b.x - a.x) * t, a.z + (b.z - a.z) * t) {
            run = 0.0;
        } else {
            run += stride;
            worst = worst.max(run);
        }
    }
    worst
}

/// A lane must clear the walls along the whole stretch it walks, not merely at
/// the vertices it shifts. An edge can run tens of metres while its
/// `half_width_m` describes only its widest part, so a vertex-only check passed
/// both ends of a pinching corridor while the shifted line between them lay
/// inside a building — 10.5 m of it at the worst, on a route between two named
/// places anybody could be sent to.
///
/// Every named place to every other, both ways (the mirrored lane walks the
/// other side of the street), across the whole range `world::lane_fraction`
/// produces: 0.4 keeping right, jittered ±0.3. What is tolerated is one grid
/// cell of corner clipping between two of `offset_route`'s samples, which the
/// bitset's 0.35 m erosion still leaves a body clear of the wall.
///
/// The second assertion is the other half of the bargain: the cheap way to keep
/// every lane out of a wall is to have no lanes, and a conga line down the crown
/// of the street is what the offset exists to prevent.
// Slow: its #[test] is in `mod slow` at the end of this file.
fn lanes_clear_the_walls_between_their_vertices() {
    let nav = nav();
    let nodes: Vec<usize> = nav.places().iter().map(|p| p.node).collect();
    let (mut worst_run_m, mut worst_where) = (0.0_f64, String::new());
    let (mut total_shift_m, mut vertices) = (0.0_f64, 0usize);
    for &a in &nodes {
        for &b in &nodes {
            let Some(route) = nav.route_nodes(a, b) else {
                continue;
            };
            for lane in [0.1_f64, 0.4, 0.7] {
                let path = nav.offset_route(&route, lane);
                for (i, point) in path.iter().enumerate() {
                    // The last vertex is deliberately left exact, so it is not
                    // evidence either way about how much lane survived.
                    if i + 1 < path.len() {
                        let centre = route.points[i];
                        total_shift_m +=
                            ((point.x - centre.x).powi(2) + (point.z - centre.z).powi(2)).sqrt();
                        vertices += 1;
                    }
                }
                for pair in path.windows(2) {
                    let run = off_surface_run_m(&nav, pair[0], pair[1]);
                    if run > worst_run_m {
                        worst_run_m = run;
                        worst_where = format!("node {a} -> {b}, lane {lane}");
                    }
                }
            }
        }
    }
    assert!(
        worst_run_m <= nav.grid().cell_m + 1e-9,
        "a lane runs {worst_run_m:.2} m off the walkable surface ({worst_where})"
    );
    // 0.29 m as this is written; the floor leaves room for the fabric to change.
    let mean_shift_m = total_shift_m / vertices.max(1) as f64;
    assert!(
        mean_shift_m > 0.25,
        "the lanes have collapsed onto the centreline: mean shift {mean_shift_m:.3} m"
    );
}

/// The uniform node index answers exactly what the brute-force sweep answers —
/// the same node, ties included — everywhere a query can land.
///
/// This is the contract that lets `nearest_node` stop sweeping ~4,000 nodes
/// twice per route. It is not "close enough": `route_between` snaps both its
/// endpoints through it, so a single disagreement would put a walker on a
/// different street. The probe set is deliberately adversarial — every node's
/// own coordinate (where ties are dense, since a welded graph stacks nodes at
/// crossings), a lattice across the whole city, and points well outside the
/// indexed box, which must fall back to the sweep rather than answer wrongly.
#[test]
fn the_node_index_agrees_with_the_sweep_everywhere() {
    let nav = nav();
    assert!(
        nav.node_index.is_some(),
        "the committed graph is indexable; without the index this test proves nothing"
    );

    let mut probes: Vec<(f64, f64)> = Vec::new();
    // Every third node, since the sweep this is checked against is itself
    // O(nodes) and the pair is quadratic.
    for node in (0..nav.node_count()).step_by(3) {
        let [x, z] = nav.node_xz(node);
        probes.push((x, z));
        // Just off a node, in each quadrant: the near-tie cases.
        for (dx, dz) in [(0.13, 0.0), (-0.7, 0.7), (3.0, -3.0)] {
            probes.push((x + dx, z + dz));
        }
    }
    let index = nav.node_index.as_ref().expect("checked above");
    for row in 0..=24 {
        for col in 0..=24 {
            let x = index.x0 + col as f64 * index.cell_m * index.cols as f64 / 24.0;
            let z = index.z0 + row as f64 * index.cell_m * index.rows as f64 / 24.0;
            probes.push((x, z));
        }
    }
    for (x, z) in [
        (-9_000.0, 0.0),
        (0.0, -9_000.0),
        (9_000.0, 9_000.0),
        (f64::NAN, 0.0),
        (0.0, f64::INFINITY),
    ] {
        probes.push((x, z));
    }

    for (x, z) in probes {
        if nav.nave_door(Vec3::new(x, WALK_Y, z)).is_some() {
            continue; // the node by the doors, and not the nearest
        }
        assert_eq!(
            nav.nearest_node(x, z),
            nav.nearest_node_by_sweep(x, z),
            "the index and the sweep disagree at ({x}, {z})"
        );
    }
}

/// A* reuses one working set across every search, so a route must not depend on
/// what was routed before it. A search that finds its goal returns from the
/// middle of the loop and leaves the rest of its frontier in the shared heap,
/// which is exactly the state the next search must not inherit.
#[test]
fn reusing_the_astar_working_set_changes_no_route() {
    let nav = nav();
    let nodes: Vec<usize> = nav.places().iter().map(|p| p.node).collect();
    let forecourt = nav.forecourt();
    let expected: Vec<Option<Route>> = nodes
        .iter()
        .map(|&node| nav.route_nodes(forecourt, node))
        .collect();

    for (&node, expected) in nodes.iter().zip(&expected) {
        // Interleave unrelated work: the same route backwards, one refused
        // before the search starts (the avoided node *is* the goal), and one
        // refused for a goal off the end of the graph.
        let _ = nav.route_nodes(node, forecourt);
        let _ = nav.route_nodes_avoiding(forecourt, node, &[node]);
        let _ = nav.route_nodes(forecourt, nav.node_count() + 1);
        assert_eq!(&nav.route_nodes(forecourt, node), expected);
    }
}

/// Lanes that meet on the ground meet in the graph. M8's court walls once
/// left the lanes round Lise Copp's pawnshop joined only round a block, and
/// a walk of 40 m on the ground took 350 m by the graph; the bake's `LINKS`
/// join them again. Each walk here is held to its length on the bitset, as
/// an 8-connected search of it measured: the shop's front to the lane by
/// Ferrant's house, from both its ends, that lane's foot to the lane west to
/// the Cut, and the shop across the square to the Tallage.
#[test]
fn the_lanes_round_the_pawnshop_meet_where_the_ground_does() {
    let nav = nav();
    for (from, to, ground_m) in [
        ([-196.875, 33.125], [-178.375, 8.625], 36.7),
        ([-198.125, 39.375], [-177.625, 17.375], 40.6),
        ([-169.57, -13.97], [-180.19, -13.08], 10.8),
        ([-196.875, 33.125], [-214.625, 63.625], 42.3),
    ] {
        let route = nav
            .route_between(point(from), point(to))
            .unwrap_or_else(|| panic!("no route from {from:?} to {to:?}"));
        assert!(
            route.length_m <= 1.3 * ground_m + 5.0,
            "{from:?} to {to:?} is {:.1} m by the graph, {ground_m} m on the ground",
            route.length_m
        );
    }
}

/// The tests above that take 10 s or more each under the 40% build cap (measured
/// 2026-12-16). The everyday `cargo test --workspace` skips them; the acceptance
/// gate runs every file's `mod slow` as `cargo test --workspace -- --ignored
/// slow::`, a filter no hand-run `#[ignore]` matches: never widen it to
/// `--include-ignored`.
mod slow {
    #[test]
    #[ignore = "slow: the acceptance gate runs it with -- --ignored slow::"]
    fn lanes_clear_the_walls_between_their_vertices() {
        super::lanes_clear_the_walls_between_their_vertices()
    }
}
