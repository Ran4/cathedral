//! The rooms layer (M5): `assets/world/rooms.json` on the committed street
//! graph. The dev building's stair, gallery and two upper rooms are walked on
//! their own surface, and nothing on the ground notices they are there. Its
//! doors lock: a walker without the key goes round, a keyholder goes through,
//! and only the player's hand changes a door. Its floors and shut doors stop
//! what is said, and an escort leads a prisoner down its stair on the surface.

mod prompt_support;
mod streets;

use std::{collections::BTreeSet, sync::Arc};

use cathedral_sim::{
    ActionError, ActionErrorCode, ActorId, BodySlot, Capabilities, Character, CharacterSheet,
    Control, EconomicClass, Engine, EngineCommand, EngineConfig, EngineMessage, FactId,
    FakeCognition, HEARING_RADIUS_M, ITEM_INTERACTION_RADIUS_M, Item, ItemId, Movement, NavData,
    NullSight, NullTranscription, NullTts, Office, PlaceRegistry, PrecipitationKind, Presence,
    TtsBackendKind, Vec3, WALK_Y, WeatherKind, WeatherSample, World, WorldClock, WorldSeed,
    apply_action, context_hash, emit_sound,
    inquiry::{self, Inquiry, Lodged, Wanted},
    knowledge::{self, FactView, Telling},
    notices::confront,
    off_plane,
    orders::{self, Lead, OrderState},
    prompt::render_sheet_value,
    rooms::{DoorOp, DoorState, ROOMS_JSON, Rooms, operate_door},
    round::Round,
    things::{self, Grant, Owned},
};
use serde_json::json;
use streets::streets;

const TICK: f64 = 0.05;

fn layered_nav() -> NavData {
    streets()
        .with_rooms(ROOMS_JSON)
        .expect("the rooms layer attaches")
}

/// The index in `rooms.json` of the node called `id`.
fn node(rooms: &Rooms, id: &str) -> usize {
    rooms
        .nodes
        .iter()
        .position(|node| node.id == id)
        .unwrap_or_else(|| panic!("rooms.json has no node {id}"))
}

/// Planar distance from `p` to the doorway between `jambs`.
fn jamb_distance(p: Vec3, [[ax, az], [bx, bz]]: [[f64; 2]; 2]) -> f64 {
    let (dx, dz) = (bx - ax, bz - az);
    let t = (((p.x - ax) * dx + (p.z - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
    (p.x - ax - t * dx).hypot(p.z - az - t * dz)
}

/// Planar distance from `p` to the infinite line through `jambs`.
fn jamb_line_distance(p: Vec3, [[ax, az], [bx, bz]]: [[f64; 2]; 2]) -> f64 {
    let (dx, dz) = (bx - ax, bz - az);
    ((p.x - ax) * dz - (p.z - az) * dx).abs() / dx.hypot(dz)
}

fn segment_distance(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[test]
fn rooms_json_is_well_authored() {
    let rooms = Rooms::parse(ROOMS_JSON).expect("rooms.json parses");

    for (i, a) in rooms.spaces.iter().enumerate() {
        for b in &rooms.spaces[i + 1..] {
            // Sharing a wall's face is how two rooms meet; sharing volume is not.
            // Those of one house are compared as it counts them, and the rest by
            // the boxes round them in the plan.
            let [(a_min, a_max), (b_min, b_max)] = if a.frame == b.frame {
                [(a.min, a.max), (b.min, b.max)]
            } else {
                [a.bounds(), b.bounds()]
            };
            let overlap = a_min.x < b_max.x
                && b_min.x < a_max.x
                && a_min.y < b_max.y
                && b_min.y < a_max.y
                && a_min.z < b_max.z
                && b_min.z < a_max.z;
            assert!(!overlap, "{} and {} overlap", a.id, b.id);
        }
    }

    // A node on the walk plane, a stair's foot or a post, is in the street.
    for node in rooms.nodes.iter().filter(|node| !off_plane(node.at)) {
        assert_eq!(node.at.y, WALK_Y, "{} is off the plane", node.id);
        assert_eq!(rooms.space_of(node.at), None, "{} is indoors", node.id);
    }

    for threshold in &rooms.thresholds {
        let at = rooms.nodes[threshold.node].at;
        assert!(
            off_plane(at),
            "{} stands on the walk plane, where the ground routes are",
            threshold.id
        );
        assert!(
            jamb_distance(at, threshold.jambs) <= 0.05,
            "{}'s node is not on its jamb line",
            threshold.id
        );
        assert_ne!(
            threshold.between[0], threshold.between[1],
            "{} must join two different spaces",
            threshold.id
        );
        // Whoever waits before a door stands clear of the doorway.
        for &(a, b) in &rooms.edges {
            let other = match (a == threshold.node, b == threshold.node) {
                (true, _) => b,
                (_, true) => a,
                _ => continue,
            };
            assert!(
                jamb_line_distance(rooms.nodes[other].at, threshold.jambs) > 0.6,
                "{} is too close to {}",
                rooms.nodes[other].id,
                threshold.id
            );
        }
    }

    for &(a, b) in &rooms.edges {
        let length = rooms.nodes[a].at.distance(rooms.nodes[b].at);
        assert!(
            length <= 12.0,
            "{} - {} is {length:.1} m",
            rooms.nodes[a].id,
            rooms.nodes[b].id
        );
    }

    // Whoever walks to a piece of furniture stops at the layer node nearest
    // where one stands to use it: that node reaches it and is no doorway.
    // Every box clears the band the 2D nav bake sweeps, so no pin moves.
    let doorways: Vec<usize> = rooms.thresholds.iter().map(|t| t.node).collect();
    for piece in &rooms.furniture {
        let nearest = rooms
            .layer_node(piece.at, |_| false)
            .unwrap_or_else(|| panic!("{} is used from off the layer", piece.id));
        assert!(
            rooms.reaches(piece, rooms.nodes[nearest].at),
            "{} is out of reach from {}",
            piece.id,
            rooms.nodes[nearest].id
        );
        assert!(
            !doorways.contains(&nearest),
            "{} is used from a doorway",
            piece.id
        );
        assert!(
            piece.min.x < piece.max.x && piece.min.y < piece.max.y && piece.min.z < piece.max.z,
            "{} has an empty box",
            piece.id
        );
        assert!(
            piece.min.y > WALK_BAND_HI,
            "{} comes down into the walk band",
            piece.id
        );
    }
}

/// The top of the band the 2D nav bake sweeps for colliders
/// (`src/controller.rs`'s `WALK_BAND_HI`).
const WALK_BAND_HI: f64 = 1.81;

/// A piece of furniture is named once and stands in a room, since what lies
/// in it is saved under its id and its reach is its room's.
#[test]
fn rooms_json_refuses_repeated_or_roomless_furniture() {
    let doc: serde_json::Value = serde_json::from_str(ROOMS_JSON).expect("rooms.json is JSON");
    let parsed = |doc: &serde_json::Value| Rooms::parse(&doc.to_string());
    let shelf = doc["furniture"][0].clone();
    assert_eq!(shelf["id"], "dev_shelf");

    let mut repeated = doc.clone();
    repeated["furniture"]
        .as_array_mut()
        .expect("a furniture list")
        .push(shelf);
    assert_eq!(
        parsed(&repeated),
        Err("rooms.json repeats furniture dev_shelf".into())
    );

    let mut below = doc.clone();
    below["furniture"][0]["at"] = json!([182.85, WALK_Y, -457.0]);
    assert_eq!(
        parsed(&below),
        Err("furniture dev_shelf is used from outside every room".into())
    );

    let mut bare = doc.clone();
    bare.as_object_mut().expect("an object").remove("furniture");
    assert_eq!(parsed(&bare).map(|rooms| rooms.furniture.len()), Ok(0));
    let pieces = doc["furniture"].as_array().expect("a furniture list").len();
    assert_eq!(parsed(&doc).map(|rooms| rooms.furniture.len()), Ok(pieces));
}

/// The street nodes the layered node `layered` is linked to.
fn street_links(nav: &NavData, layered: usize) -> Vec<usize> {
    let links = nav.adjacency()[layered].iter().map(|edge| edge.to);
    links.filter(|&to| to < nav.baked_node_count()).collect()
}

/// Whether one comes from the layered node `from` to a street node without leaving the walk plane.
fn leads_out(nav: &NavData, from: usize) -> bool {
    let (mut seen, mut next) = (vec![from], vec![from]);
    while let Some(here) = next.pop() {
        for edge in &nav.adjacency()[here] {
            if edge.to < nav.baked_node_count() {
                return true;
            }
            let clear = nav.segment_walkable_exact(nav.node_point(here), nav.node_point(edge.to));
            if clear && !off_plane(nav.node_point(edge.to)) && !seen.contains(&edge.to) {
                seen.push(edge.to);
                next.push(edge.to);
            }
        }
    }
    false
}

#[test]
fn with_rooms_appends_after_the_baked_nodes_and_links_each_foot() {
    let street = streets();
    let nav = layered_nav();
    let rooms = nav.rooms();
    let baked = nav.baked_node_count();

    assert_eq!(baked, street.node_count());
    assert_eq!(nav.node_count(), street.node_count() + rooms.nodes.len());

    let mut linked = Vec::new();
    for (i, node) in rooms.nodes.iter().enumerate() {
        assert_eq!(nav.node_point(baked + i), node.at, "{}", node.id);
        let links = street_links(&nav, baked + i);
        if off_plane(node.at) {
            assert!(links.is_empty(), "{} touches the streets", node.id);
            continue;
        }
        if links.is_empty() {
            // It is in a large room, and clear ground leads from it to one that has.
            assert!(leads_out(&nav, baked + i), "{} leads nowhere", node.id);
            continue;
        }
        assert_eq!(links.len(), 1, "{} hangs off one street node", node.id);
        let link = nav.node_point(links[0]);
        assert!(node.at.distance(link) <= 30.0, "{}", node.id);
        assert!(nav.segment_walkable_exact(node.at, link), "{}", node.id);
        linked.extend(links);
    }
    assert!(!linked.is_empty(), "there is a way up");
    for n in 0..baked {
        let gained = nav.adjacency()[n].len() - street.adjacency()[n].len();
        let links = linked.iter().filter(|&&link| link == n).count();
        assert_eq!(gained, links, "node {n}");
    }

    let post = rooms.nodes[node(rooms, "hall_post")].at;
    assert!(
        nav.nearest_node(post.x, post.z).unwrap() < baked,
        "street snapping never answers a layered node"
    );
}

#[test]
fn ground_routes_never_enter_the_layer() {
    let street = streets();
    let nav = layered_nav();
    let baked = nav.baked_node_count();

    let places = street.places();
    let mut pairs: Vec<(Vec3, Vec3)> = Vec::new();
    for (i, a) in places.iter().enumerate().step_by(5) {
        for b in places.iter().skip(i % 7).step_by(11) {
            pairs.push((street.node_point(a.node), street.node_point(b.node)));
        }
    }
    // The baked nodes whose adjacency changed, both ways.
    for link in (baked..nav.node_count()).flat_map(|n| street_links(&nav, n)) {
        for b in places.iter().step_by(7) {
            pairs.push((street.node_point(link), street.node_point(b.node)));
            pairs.push((street.node_point(b.node), street.node_point(link)));
        }
    }
    assert!(pairs.len() > 50);

    for (from, to) in pairs {
        let expected = street.route_between(from, to);
        let route = nav.route_between(from, to);
        assert_eq!(route, expected, "{from:?} -> {to:?}");
        if let Some(route) = route {
            assert!(route.nodes.iter().all(|&n| n < baked));
            assert_eq!(
                nav.offset_route(&route, 0.6),
                street.offset_route(&route, 0.6)
            );
        }
    }
}

/// `rooms.json` with a second stair, from the inner chamber down to `foot`.
fn two_stair_rooms(foot: Vec3) -> String {
    let mut doc: serde_json::Value = serde_json::from_str(ROOMS_JSON).expect("rooms.json is JSON");
    let nodes = doc["nodes"].as_array_mut().expect("a node list");
    nodes.push(json!({"id": "back_foot", "at": [foot.x, foot.y, foot.z]}));
    let edges = doc["edges"].as_array_mut().expect("an edge list");
    edges.push(json!(["inner_post", "back_foot"]));
    doc.to_string()
}

/// A building with a stair into each of two streets is a way up from either
/// and a way down to either, and a way through for nobody: a walk between the
/// streets goes the 700 m round, as if it were not there. The second stair
/// here comes down in the yard behind the dev building.
#[test]
fn a_second_stair_is_a_way_up_and_down_and_never_a_way_through() {
    let street = streets();
    let nav = streets()
        .with_rooms(&two_stair_rooms(Vec3::new(190.0, WALK_Y, -458.0)))
        .expect("both stairs have a street");
    let baked = nav.baked_node_count();
    let at = |id: &str| baked + node(nav.rooms(), id);
    let (front, back) = (
        street_links(&nav, at("foot"))[0],
        street_links(&nav, at("back_foot"))[0],
    );
    let route = |from: usize, to: usize| nav.route_nodes(from, to).expect("a route");

    // It would be a short cut.
    let round = street.route_nodes(front, back).expect("a street route");
    let through = route(at("foot"), back);
    assert!(through.nodes.contains(&at("inner_post")));
    assert!(through.length_m < 70.0 && round.length_m > 2.0 * through.length_m);

    for (from, to) in [(front, back), (back, front)] {
        assert_eq!(nav.route_nodes(from, to), street.route_nodes(from, to));
        let reach = nav.distances_from(from);
        assert_eq!(reach[..baked], street.distances_from(from));
        assert!(reach[baked..].iter().all(Option::is_some));
    }

    for (outside, foot) in [(front, at("foot")), (back, at("back_foot"))] {
        for room in [at("hall_post"), at("inner_post")] {
            assert_eq!(route(outside, room).nodes[1], foot, "up the nearer stair");
            let down = route(room, outside).nodes;
            assert_eq!(down[down.len() - 2], foot, "down the nearer stair");
        }
    }
}

/// A foot with no clear way to a street is refused by name: here inside the
/// dev building's own ground storey.
#[test]
fn a_foot_no_street_reaches_is_refused_by_name() {
    let error = streets()
        .with_rooms(&two_stair_rooms(Vec3::new(178.0, WALK_Y, -458.0)))
        .expect_err("walled in");
    assert!(error.message.contains("back_foot"), "{error}");
}

/// An NPC with nothing to do but walk `path`.
fn walker(id: &ActorId, at: Vec3, path: Vec<Vec3>) -> Character {
    let mut character = Character::from_sheet(CharacterSheet {
        pockets: Vec::new(),
        frontbutt: None,
        id: id.clone(),
        name: "WALKER".into(),
        control: Control::Llm,
        back_story: "test".into(),
        location_description: "Bell-and-Sluice streets".into(),
        appearance: Default::default(),
        voice_key: None,
        position_m: at,
        facing_yaw: 0.0,
        holds: Vec::new(),
        goal: "None".into(),
        memories: Vec::new(),
        knows: BTreeSet::new(),
        lore: None,
        presence: Presence::InCity,
        presence_epoch: 0,
        economic_class: EconomicClass::Resident,
    });
    character.state.movement = Some(Movement {
        path,
        speed: 0.0,
        gait_phase: 0.0,
        patrol: None,
        choke_wait: 0.0,
        exact_local: false,
    });
    character
}

/// Every edge with an end on the layer, the stair foot's link to the street
/// included, as its two end points.
fn layer_edges(nav: &NavData) -> Vec<(Vec3, Vec3)> {
    (nav.baked_node_count()..nav.node_count())
        .flat_map(|n| nav.adjacency()[n].iter().map(move |edge| (n, edge.to)))
        .map(|(a, b)| (nav.node_point(a), nav.node_point(b)))
        .collect()
}

/// On the walk plane inside the stair's footprint: in the solid treads, which
/// rise from the ground beside the stair's nodes from its bottom to its top.
fn in_the_stair(rooms: &Rooms, p: Vec3) -> bool {
    let (low, top) = (layer_point(rooms, "stair_low"), layer_point(rooms, "stair_top"));
    !off_plane(p) && (low.x..=top.x).contains(&p.x) && (p.z - low.z).abs() < 0.65
}

/// On the walk plane clear of the stair, or on one of `edges` at that edge's
/// height.
fn on_surface(rooms: &Rooms, edges: &[(Vec3, Vec3)], p: Vec3) -> bool {
    (!off_plane(p) && !in_the_stair(rooms, p))
        || edges
            .iter()
            .any(|&(a, b)| segment_distance(p, a, b) <= 0.05)
}

/// Step `id` until its path runs out, checking at every tick that the body is
/// on the walk plane clear of the stair or on one of the layer's edges at
/// that edge's height. Returns where it stood after each tick.
fn walk_out(world: &mut World, nav: &NavData, id: &ActorId) -> Vec<Vec3> {
    let edges = layer_edges(nav);
    let mut trace = Vec::new();
    for _ in 0..20_000 {
        world.step_movement(TICK, nav, None);
        let p = world.characters[id].position_m();
        assert!(
            on_surface(nav.rooms(), &edges, p),
            "{p:?} is neither on the plane nor on the layer's surface"
        );
        trace.push(p);
        let walking = world.characters[id]
            .state
            .movement
            .as_ref()
            .is_some_and(|movement| !movement.path.is_empty());
        if !walking {
            return trace;
        }
    }
    panic!("the walk never ended");
}

#[test]
fn a_walker_climbs_to_the_hall_post_on_the_surface() {
    let nav = layered_nav();
    let rooms = nav.rooms();
    let baked = nav.baked_node_count();
    let foot = rooms.nodes[0].at;
    let post_index = baked + node(rooms, "hall_post");
    let post = nav.node_point(post_index);
    let start = nav.node_point(nav.nearest_node(foot.x, foot.z).expect("a street node"));
    let id = ActorId::from_raw("walker");

    let up = nav
        .route_between(start, post)
        .expect("the street routes up to the hall post");
    assert_eq!(up.nodes.last(), Some(&post_index));
    let mut world = World::new();
    world.add_character(walker(&id, start, up.points[1..].to_vec()));
    let top = *walk_out(&mut world, &nav, &id).last().expect("a walk");
    assert_eq!(top, post, "the walk ends on the hall post");
    assert!((top.y - 4.06).abs() < 1e-9);

    let down = nav
        .route_between(post, start)
        .expect("the hall post routes back down to the street");
    let layered = |route: &cathedral_sim::Route| -> Vec<usize> {
        route
            .nodes
            .iter()
            .copied()
            .filter(|&n| n >= baked)
            .collect()
    };
    let mut retraced = layered(&up);
    retraced.reverse();
    assert_eq!(layered(&down), retraced, "down the way it came up");
    world
        .characters
        .get_mut(&id)
        .expect("the walker")
        .state
        .movement
        .as_mut()
        .expect("still a mover")
        .path = down.points[1..].to_vec();
    let bottom = *walk_out(&mut world, &nav, &id).last().expect("a walk");
    assert_eq!(bottom, start, "the walk ends back in the street");
    assert_eq!(bottom.y, WALK_Y);
}

#[test]
fn on_layer_answers_only_off_the_walk_plane() {
    let nav = layered_nav();
    let rooms = nav.rooms();
    let baked = nav.baked_node_count();
    let at = |id: &str| baked + node(rooms, id);

    // Beside the stair, standing as a grounded player does and at walk height.
    assert_eq!(nav.on_layer(Vec3::new(171.5, 0.902, -451.5)), None);
    assert_eq!(nav.on_layer(Vec3::new(171.5, WALK_Y, -451.5)), None);
    assert_eq!(streets().on_layer(Vec3::new(174.3, 2.5, -453.3)), None);

    assert_eq!(
        nav.on_layer(Vec3::new(174.3, 2.5, -453.3)),
        Some(at("stair_mid"))
    );
    assert_eq!(
        nav.on_layer(Vec3::new(178.5, 4.06, -453.6)),
        Some(at("gallery_a"))
    );
    // A hall node, not the nearer stair top a wall away.
    assert_eq!(
        nav.on_layer(Vec3::new(177.0, 4.06, -454.3)),
        Some(at("door_a"))
    );
    assert_eq!(
        nav.on_layer(Vec3::new(180.0, 4.06, -460.5)),
        Some(at("inner_post"))
    );
    // Anywhere in a room is on its floor, however far its nearest node: the
    // inner chamber's far end and the hall's south-west corner are each more
    // than 6 m from any node in their room.
    assert_eq!(
        nav.on_layer(Vec3::new(174.0, 4.05, -460.5)),
        Some(at("inner_post"))
    );
    assert_eq!(
        nav.on_layer(Vec3::new(172.5, 4.06, -457.5)),
        Some(at("hall_a"))
    );
}

/// M8's pawnshop and the loft over it are one space and two storeys. A body
/// in the shop's open bay under the loft stands on a shop-floor node, not on
/// the loft's service door a storey overhead though that is nearer, and one
/// in the loft's far corner on a loft node, not the shop's below it.
#[test]
fn one_space_of_two_storeys_keeps_each_body_on_its_own() {
    let nav = layered_nav();
    let rooms = nav.rooms();
    let baked = nav.baked_node_count();
    let at = |id: &str| baked + node(rooms, id);
    let point = |id: &str| rooms.nodes[node(rooms, id)].at;

    let bay = Vec3::new(-189.4, 1.085, 30.5);
    let corner = Vec3::new(-195.5, 4.235, 31.0);
    assert_eq!(rooms.space_of(bay), rooms.space_of(corner));
    assert!(bay.distance(point("service_wait")) < bay.distance(point("shop_in")));
    assert!(corner.distance(point("shop_in")) < corner.distance(point("loft_mid")));
    assert_eq!(nav.on_layer(bay), Some(at("shop_in")));
    assert_eq!(nav.on_layer(corner), Some(at("loft_mid")));
}

// ------------------------------------------------------------------ doors

/// A layer node's point, by its `rooms.json` id.
fn layer_point(rooms: &Rooms, id: &str) -> Vec3 {
    rooms.nodes[node(rooms, id)].at
}

/// The street node the stair foot hangs off, where the walks below start.
fn street_start(nav: &NavData) -> Vec3 {
    let foot = nav.rooms().nodes[0].at;
    nav.node_point(nav.nearest_node(foot.x, foot.z).expect("a street node"))
}

/// A world on the layered nav with every door as `rooms.json` hangs it.
fn door_world(nav: &Arc<NavData>) -> World {
    let mut world = World::new();
    world.nav = Some(Arc::clone(nav));
    world.door_states = nav.rooms().initial_states();
    world
}

/// Somebody standing still at `at`.
fn body(id: &ActorId, at: Vec3) -> Character {
    let mut character = walker(id, at, Vec::new());
    character.state.movement = None;
    character
}

/// A key of `pattern`, with the id `item`, in `holder`'s hands.
fn give_key(world: &mut World, holder: &ActorId, item: &str, pattern: &str) {
    world.add_item(Item::new(ItemId::from_raw(item), "key").with_metadata("pattern", pattern));
    world
        .characters
        .get_mut(holder)
        .expect("the holder is in the world")
        .state
        .holds
        .push(ItemId::from_raw(item));
}

/// A walker setting off from the street to the layer node `to`, along the
/// route a planner gives, which never asks about doors.
fn sent_up(world: &mut World, nav: &NavData, id: &ActorId, to: &str) {
    let start = street_start(nav);
    let route = nav
        .route_between(start, layer_point(nav.rooms(), to))
        .expect("the street routes up");
    world.add_character(walker(id, start, route.points[1..].to_vec()));
}

/// Acceptance 2, read off the walk rather than the mover's own rule: the
/// walker never comes within 0.3 m of the locked door's node, never steps from
/// the street into a room within a metre of it, and walks the other door's
/// node instead.
fn assert_went_round(rooms: &Rooms, trace: &[Vec3], locked: &str, other: &str) {
    let (locked, other) = (layer_point(rooms, locked), layer_point(rooms, other));
    for p in trace {
        assert!(p.distance(locked) > 0.3, "{p:?} is at the locked door");
    }
    for pair in trace.windows(2) {
        if rooms.space_of(pair[0]).is_none() && rooms.space_of(pair[1]).is_some() {
            let (dx, dz) = (pair[1].x - locked.x, pair[1].z - locked.z);
            assert!(
                dx.hypot(dz) > 1.0,
                "into the room at {:?}, by the locked door",
                pair[1]
            );
        }
    }
    assert!(
        trace.iter().any(|p| p.distance(other) <= 0.01),
        "never through the other door"
    );
}

/// Acceptance 2, without the key: the planner's way up to the hall post runs
/// through the locked gallery door, so the walker stops at the gallery node
/// before it and goes on along the gallery and in at the north door.
#[test]
fn a_locked_gallery_door_sends_the_keyless_walker_through_b() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let id = ActorId::from_raw("walker");
    let mut world = door_world(&nav);
    world
        .door_states
        .insert("dev_door_a".into(), DoorState::Locked);
    sent_up(&mut world, &nav, &id, "hall_post");
    let planned = &world.characters[&id].state.movement.as_ref().unwrap().path;
    assert!(
        planned.contains(&layer_point(rooms, "door_a")),
        "the planner's way up runs through the gallery door"
    );

    let trace = walk_out(&mut world, &nav, &id);
    assert_went_round(rooms, &trace, "door_a", "door_b");
    assert_eq!(trace.last(), Some(&layer_point(rooms, "hall_post")));
    assert_eq!(world.door_states["dev_door_a"], DoorState::Locked);
    assert!(world.drain_events().is_empty(), "nobody unlocked anything");
}

/// Acceptance 2, with the key: the inner door's keyholder unlocks it, goes
/// through and locks it behind them, and the bystanders are told who did: on
/// both sides of the door, and not in the street beyond the shut gallery doors.
#[test]
fn the_keyholder_passes_c_and_it_stays_locked() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let id = ActorId::from_raw("walker");
    let mut world = door_world(&nav);
    assert_eq!(world.door_states["dev_door_c"], DoorState::Locked);
    sent_up(&mut world, &nav, &id, "inner_post");
    give_key(&mut world, &id, "loftk", "loft");
    let inside = ActorId::from_raw("inside");
    let hall = ActorId::from_raw("hall");
    let yard = ActorId::from_raw("yard");
    world.add_character(body(&inside, Vec3::new(182.0, 4.06, -460.5)));
    world.add_character(body(&hall, layer_point(rooms, "hall_b")));
    world.add_character(body(&yard, BELOW_THE_GALLERY));

    let trace = walk_out(&mut world, &nav, &id);
    let door = layer_point(rooms, "door_c");
    assert!(trace.iter().any(|p| p.distance(door) <= 0.01));
    assert_eq!(trace.last(), Some(&layer_point(rooms, "inner_post")));
    assert_eq!(
        world.door_states["dev_door_c"],
        DoorState::Locked,
        "locked behind them"
    );
    let events = world.drain_events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].kind, "unlock_door");
    assert_eq!(events[0].actor_id, Some(id));
    assert_eq!(events[0].item_id, Some(ItemId::from_raw("loftk")));
    assert_eq!(events[0].position_m, Some(door));
    assert_eq!(events[0].recipient_ids, [inside, hall]);
}

/// V29 at the door itself: the inner door is locked in front of a keyless
/// walker who stands between its doorway and the hall post, nearer the door's
/// node than any other. The planner snaps them to that node; turned back
/// there, they leave by the hall post rather than stand in the open hall until
/// somebody unlocks it.
#[test]
fn a_walker_a_step_from_a_locked_door_still_leaves() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let id = ActorId::from_raw("walker");
    let mut world = door_world(&nav);
    assert_eq!(world.door_states["dev_door_c"], DoorState::Locked);
    let door = layer_point(rooms, "door_c");
    let start = door + Vec3::new(0.0, 0.0, 0.6);
    let inner_door = rooms
        .thresholds
        .iter()
        .find(|threshold| threshold.id == "dev_door_c")
        .expect("rooms.json hangs the inner door");
    assert!(!inner_door.in_doorway(start), "out of the doorway");
    let street = street_start(&nav);
    let down = nav
        .route_between(start, street)
        .expect("the hall routes down to the street");
    assert_eq!(down.points[0], door, "snapped to the locked door's node");
    world.add_character(walker(&id, start, down.points));

    let trace = walk_out(&mut world, &nav, &id);
    assert!(trace.iter().all(|p| p.distance(door) > 0.5));
    let end = *trace.last().expect("a walk");
    assert!(
        !off_plane(end) && (end.x - street.x).hypot(end.z - street.z) < 0.05,
        "down in the street, not stood in the hall: {end:?}"
    );
}

/// A locked door with no other way past it: the walker stands at the node
/// before it, off the doorway, with nowhere left to walk.
#[test]
fn with_no_way_round_they_stand_at_the_door() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let id = ActorId::from_raw("walker");
    let mut world = door_world(&nav);
    sent_up(&mut world, &nav, &id, "inner_post");

    let trace = walk_out(&mut world, &nav, &id);
    let door = layer_point(rooms, "door_c");
    assert!(trace.iter().all(|p| p.distance(door) > 0.3));
    assert_eq!(trace.last(), Some(&layer_point(rooms, "hall_post")));
    let movement = world.characters[&id].state.movement.as_ref().unwrap();
    assert!(movement.path.is_empty());
    assert_eq!(movement.speed, 0.0);
    assert_eq!(world.door_states["dev_door_c"], DoorState::Locked);
}

/// V29: the gallery door is locked while the walker is already on the stair
/// with a route through it. They find it locked at the door and go round.
#[test]
fn a_door_locked_mid_route_reroutes() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let id = ActorId::from_raw("walker");
    let mut world = door_world(&nav);
    sent_up(&mut world, &nav, &id, "hall_post");

    let mut trace = Vec::new();
    for _ in 0..2_000 {
        world.step_movement(TICK, &nav, None);
        let p = world.characters[&id].position_m();
        trace.push(p);
        if off_plane(p) && p.y < 3.0 {
            break;
        }
    }
    assert!(off_plane(trace[trace.len() - 1]), "on the stair");
    world
        .door_states
        .insert("dev_door_a".into(), DoorState::Locked);

    trace.extend(walk_out(&mut world, &nav, &id));
    assert_went_round(rooms, &trace, "door_a", "door_b");
    assert_eq!(trace.last(), Some(&layer_point(rooms, "hall_post")));
}

fn refusal(result: Result<String, ActionError>) -> (ActionErrorCode, String) {
    let error = result.expect_err("the door refuses");
    (error.code, error.message)
}

/// Acceptance 5 and V26: reach, the doorway, the lock and the key. A key in
/// the mouth or held out is promised and opens nothing, and the refusal says
/// which and how to free it; a key lent away opens nothing for the lender; a
/// second key of the same pattern, handed over, opens what the first did.
#[test]
fn the_operate_door_rules() {
    use ActionErrorCode::{InvalidAction, OutOfRange, UnknownTarget};

    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let opener = ActorId::from_raw("opener");
    let friend = ActorId::from_raw("friend");
    let below = ActorId::from_raw("below");
    let gallery = layer_point(rooms, "gallery_a");
    let aside = gallery + Vec3::new(2.0, 0.0, 0.0);
    let doorway = layer_point(rooms, "door_a");
    world.add_character(body(&opener, gallery));
    world.add_character(body(&friend, aside));
    world.add_character(body(&below, Vec3::new(gallery.x, WALK_Y, -452.0)));
    let place = |world: &mut World, who: &ActorId, at: Vec3| {
        world
            .characters
            .get_mut(who)
            .expect("in the world")
            .state
            .position_m = at;
    };
    let door = |world: &mut World, op: DoorOp| operate_door(world, &opener, "dev_door_a", op);

    let out_of_reach = (OutOfRange, "the gallery door is out of reach".to_string());
    let from_below = operate_door(&mut world, &below, "dev_door_a", DoorOp::Open);
    assert_eq!(refusal(from_below), out_of_reach, "a storey below");
    let from_aside = operate_door(&mut world, &friend, "dev_door_a", DoorOp::Open);
    assert_eq!(
        refusal(from_aside),
        out_of_reach,
        "two metres along the gallery and a little more"
    );
    let unknown = operate_door(&mut world, &opener, "dev_door_z", DoorOp::Open);
    assert_eq!(refusal(unknown).0, UnknownTarget);

    let no_key = (
        InvalidAction,
        "no key you hold fits the gallery door".to_string(),
    );
    assert_eq!(refusal(door(&mut world, DoorOp::Lock)), no_key, "no key");
    give_key(&mut world, &opener, "loftk", "loft");
    let revision = world.world_revision;
    assert_eq!(
        refusal(door(&mut world, DoorOp::Lock)),
        no_key,
        "a key of another pattern"
    );
    place(&mut world, &opener, layer_point(rooms, "gallery_b"));
    let no_lock = operate_door(&mut world, &opener, "dev_door_b", DoorOp::Lock);
    assert_eq!(
        refusal(no_lock),
        (InvalidAction, "the north gallery door has no lock".into())
    );
    place(&mut world, &opener, gallery);
    assert_eq!(world.world_revision, revision, "a refusal changes nothing");

    assert_eq!(
        door(&mut world, DoorOp::Open),
        Ok("WALKER opens the gallery door".into())
    );
    assert_eq!(world.door_states["dev_door_a"], DoorState::Open);
    assert!(world.world_revision > revision, "the snapshot is owed it");
    assert_eq!(
        refusal(door(&mut world, DoorOp::Open)),
        (InvalidAction, "the gallery door is already open".into())
    );
    assert_eq!(
        refusal(door(&mut world, DoorOp::Lock)),
        (
            InvalidAction,
            "the gallery door is open; close it first".into()
        )
    );

    let in_the_way = (
        InvalidAction,
        "the gallery door would shut on someone standing in it".to_string(),
    );
    place(&mut world, &friend, doorway);
    assert_eq!(refusal(door(&mut world, DoorOp::Close)), in_the_way);
    place(&mut world, &friend, aside);
    assert_eq!(
        door(&mut world, DoorOp::Close),
        Ok("WALKER closes the gallery door".into())
    );

    give_key(&mut world, &opener, "hall1", "hall");
    apply_action(
        &mut world,
        &opener,
        "pocket_item",
        &json!({"item_id": "hall1", "slot": "mouth"}),
    )
    .expect("into the cheek");
    assert_eq!(
        refusal(door(&mut world, DoorOp::Lock)),
        (
            InvalidAction,
            "the key that fits the gallery door is in your mouth; take it out first".into()
        ),
        "a key in the mouth"
    );
    apply_action(
        &mut world,
        &opener,
        "retrieve_item",
        &json!({"item_id": "hall1"}),
    )
    .expect("out again");
    place(&mut world, &friend, doorway);
    assert_eq!(refusal(door(&mut world, DoorOp::Lock)), in_the_way);
    place(&mut world, &friend, aside);
    assert_eq!(
        door(&mut world, DoorOp::Lock),
        Ok("WALKER locks the gallery door".into())
    );
    assert_eq!(world.door_states["dev_door_a"], DoorState::Locked);
    assert_eq!(
        refusal(door(&mut world, DoorOp::Open)),
        (InvalidAction, "the gallery door is locked".into())
    );
    assert_eq!(
        refusal(door(&mut world, DoorOp::Lock)),
        (InvalidAction, "the gallery door is already locked".into())
    );

    give_key(&mut world, &friend, "hall2", "hall");
    apply_action(
        &mut world,
        &opener,
        "offer_item",
        &json!({"item_id": "hall1", "target": "friend"}),
    )
    .expect("held out");
    assert_eq!(
        refusal(door(&mut world, DoorOp::Unlock)),
        (
            InvalidAction,
            "the key that fits the gallery door is held out in an offer; take the offer back first"
                .into()
        ),
        "a key held out"
    );
    apply_action(
        &mut world,
        &friend,
        "accept_offered_item",
        &json!({"item_id": "hall1"}),
    )
    .expect("taken");
    assert_eq!(
        refusal(door(&mut world, DoorOp::Unlock)),
        no_key,
        "lent away"
    );
    apply_action(
        &mut world,
        &friend,
        "offer_item",
        &json!({"item_id": "hall2", "target": "opener"}),
    )
    .expect("held out");
    apply_action(
        &mut world,
        &opener,
        "accept_offered_item",
        &json!({"item_id": "hall2"}),
    )
    .expect("taken");
    assert_eq!(
        world.usable_key(&opener, "hall"),
        Some(ItemId::from_raw("hall2"))
    );
    assert_eq!(
        door(&mut world, DoorOp::Unlock),
        Ok("WALKER unlocks the gallery door".into())
    );
    assert_eq!(world.door_states["dev_door_a"], DoorState::Closed);
    world.assert_invariants();
}

/// What the engine answered `request_id`: the line, or the refusal.
fn answer(messages: &[EngineMessage], request_id: &str) -> Result<String, String> {
    messages
        .iter()
        .find_map(|message| match message {
            EngineMessage::CommandResult {
                request_id: answered,
                success,
                message,
                ..
            } if answered == request_id => Some(if *success {
                Ok(message.clone())
            } else {
                Err(message.clone())
            }),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{request_id} was never answered"))
}

/// The demo seed's engine on the layered nav, polled once, with the player
/// standing in the street below the stair.
fn demo_engine(nav: &Arc<NavData>, clock: WorldClock) -> Engine {
    let mut engine = Engine::new(
        EngineConfig {
            clock,
            nav: Some(Arc::clone(nav)),
            ..EngineConfig::default()
        },
        &WorldSeed::from_json_str(&prompt_support::demo_seed()).expect("the demo seed loads"),
        prompt_support::areas(),
        prompt_support::catalog(),
        prompt_support::prompt_env(),
        Box::new(FakeCognition::default()),
        Box::new(NullTranscription),
        Box::new(NullTts),
        Box::new(NullSight),
        Capabilities::new(false, false, false, false, false, TtsBackendKind::Off),
        (street_start(nav), 0.0),
        0,
        0.0,
    )
    .expect("the demo seed has a player");
    engine.poll(0.0, Vec::new());
    engine
}

/// Acceptance 5: the player's hall key, swallowed, comes back through the gut
/// as the very same item, stained, and opens the gallery door again once it
/// is out of their breeches; until then they are told it is there. It still
/// fits no other lock.
#[test]
fn a_swallowed_key_comes_back_the_same_key() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let player = ActorId::from_raw("player");
    let key = ItemId::from_raw("hallk");
    // One game day a minute: the gut gives back what it took 7.5 to 15 s on.
    let mut engine = demo_engine(&nav, WorldClock::new(60.0, Office::Dayspring, 0, 0.05));
    give_key(engine.world_mut(), &player, key.as_str(), "hall");

    let mut spatial_seq = 0;
    let mut door = |engine: &mut Engine, now: f64, id: &str, op: DoorOp, at: Vec3| {
        spatial_seq += 1;
        let command = EngineCommand::PlayerDoor {
            request_id: "door".into(),
            door: id.into(),
            op,
            position_m: at,
            spatial_seq,
        };
        answer(&engine.poll(now, vec![command]), "door")
    };
    let gallery = layer_point(rooms, "gallery_a");
    let no_key = Err("no key you hold fits the gallery door".to_string());

    assert_eq!(
        door(&mut engine, 0.5, "dev_door_a", DoorOp::Lock, gallery),
        Ok("Player locks the gallery door".into())
    );
    let pocket = EngineCommand::PlayerPocket {
        request_id: "pocket".into(),
        item_id: key.clone(),
        slot: BodySlot::Mouth,
    };
    answer(&engine.poll(1.0, vec![pocket]), "pocket").expect("into the mouth");
    let swallow = EngineCommand::PlayerSwallow {
        request_id: "swallow".into(),
        item_id: key.clone(),
    };
    answer(&engine.poll(1.5, vec![swallow]), "swallow").expect("down it goes");
    assert!(!engine.world().items.contains_key(&key));
    assert_eq!(
        door(&mut engine, 2.0, "dev_door_a", DoorOp::Unlock, gallery),
        no_key
    );

    engine.poll(20.0, Vec::new());
    let world = engine.world();
    assert!(
        world.characters[&player]
            .pockets()
            .iter()
            .any(|unit| unit.slot == BodySlot::Butt && unit.item_id == key),
        "the same key is back, riding in the breeches"
    );
    let metadata = &world.items[&key].metadata;
    assert_eq!(metadata.get("pattern").map(String::as_str), Some("hall"));
    assert_eq!(
        metadata.get("condition").map(String::as_str),
        Some("poopstained")
    );
    assert_eq!(
        door(&mut engine, 20.5, "dev_door_a", DoorOp::Unlock, gallery),
        Err("the key that fits the gallery door is in your butt; take it out first".into()),
        "not while it rides there, and the player is told where it is"
    );

    let retrieve = EngineCommand::PlayerRetrieve {
        request_id: "retrieve".into(),
        item_id: key.clone(),
    };
    answer(&engine.poll(21.0, vec![retrieve]), "retrieve").expect("fished out");
    assert_eq!(
        door(&mut engine, 21.5, "dev_door_a", DoorOp::Unlock, gallery),
        Ok("Player unlocks the gallery door".into())
    );
    assert_eq!(engine.world().door_states["dev_door_a"], DoorState::Closed);

    let inside = layer_point(rooms, "door_c") + Vec3::new(0.0, 0.0, 1.0);
    assert_eq!(
        door(&mut engine, 22.0, "dev_door_c", DoorOp::Unlock, inside),
        Err("no key you hold fits the inner door".into())
    );
}

// ------------------------------------------------------------------ weather

/// A tenant at work upstairs is under a roof in the rain, and the sheet says
/// so; somebody in the yard below is out in it.
#[test]
fn it_does_not_rain_indoors() {
    let nav = Arc::new(layered_nav());
    let mut world = door_world(&nav);
    let tenant = ActorId::from_raw("tenant");
    let yard = ActorId::from_raw("yard");
    world.add_character(body(&tenant, layer_point(nav.rooms(), "hall_post")));
    world.add_character(body(&yard, BELOW_THE_GALLERY));
    world.current_time = Some(WorldClock::new(3600.0, Office::HighWick, 0, 0.05).at(0.0));
    let mut rain = WeatherSample::CLEAR;
    rain.kind = WeatherKind::Rain;
    rain.precipitation_kind = PrecipitationKind::Rain;
    rain.precipitation = 0.58;
    world.current_weather = Some(rain);

    let env = prompt_support::prompt_env();
    let weather = |who: &ActorId| {
        let sheet = render_sheet_value(&world, who, None, &env).expect("a sheet");
        let line = &sheet["you_are"]["weather"];
        line.as_str().expect("a weather line").to_string()
    };
    let (inside, outside) = (weather(&tenant), weather(&yard));
    assert!(inside.contains("you are under a roof"), "{inside}");
    assert!(!inside.contains("exposed"), "{inside}");
    assert!(outside.contains("you are exposed to it"), "{outside}");
}

// ----------------------------------------------------------------- senses

/// In the street under the gallery, a floor below the hall and a few metres
/// from anyone in it.
const BELOW_THE_GALLERY: Vec3 = Vec3::new(181.0, WALK_Y, -453.0);

/// Who heard what `speaker` just said aloud: the `say` event's recipients.
fn said(world: &mut World, speaker: &ActorId) -> Vec<ActorId> {
    world.drain_events();
    apply_action(world, speaker, "say", &json!({"text": "Is anybody there?"})).expect("said");
    world
        .drain_events()
        .into_iter()
        .find(|event| event.kind == "say")
        .expect("a say event")
        .recipient_ids
}

/// Acceptance 3: talk in the hall behind its two shut gallery doors reaches
/// the hall and not the street below, nor the inner room behind its own shut
/// door. With the north gallery door open, the street hears it too.
#[test]
fn talk_upstairs_stays_behind_shut_doors() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let speaker = ActorId::from_raw("speaker");
    let hall = ActorId::from_raw("hall");
    let inner = ActorId::from_raw("inner");
    let yard = ActorId::from_raw("yard");
    world.add_character(body(&speaker, layer_point(rooms, "hall_post")));
    world.add_character(body(&hall, layer_point(rooms, "hall_a")));
    world.add_character(body(&inner, layer_point(rooms, "inner_post")));
    world.add_character(body(&yard, BELOW_THE_GALLERY));
    assert_eq!(world.door_states["dev_door_a"], DoorState::Closed);
    assert_eq!(world.door_states["dev_door_b"], DoorState::Closed);
    assert_eq!(world.door_states["dev_door_c"], DoorState::Locked);

    assert_eq!(
        said(&mut world, &speaker),
        [hall.clone()],
        "the same room, every door shut"
    );
    assert!(!world.characters[&hall].inbox().is_empty());
    assert!(
        world.characters[&yard].inbox().is_empty(),
        "no percept below"
    );

    world
        .door_states
        .insert("dev_door_b".into(), DoorState::Open);
    assert_eq!(
        said(&mut world, &speaker),
        [hall.clone(), yard.clone()],
        "out of the open door and down to the street"
    );
    assert!(!world.characters[&yard].inbox().is_empty());

    world
        .door_states
        .insert("dev_door_c".into(), DoorState::Open);
    assert_eq!(
        said(&mut world, &yard),
        [speaker, hall, inner],
        "up through one open door and on through the next"
    );
}

/// Acceptance 3 for the player: who hears their words and whether they are in
/// earshot to be told an account follow the same walls.
#[test]
fn the_players_words_and_ears_keep_the_same_walls() {
    use ActionErrorCode::{InvalidAction, OutOfRange};

    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let player = ActorId::from_raw("player");
    let hall = ActorId::from_raw("hall");
    let yard = ActorId::from_raw("yard");
    let mut you = body(&player, layer_point(rooms, "hall_post"));
    you.sheet.control = Control::Player;
    world.add_character(you);
    world.add_character(body(&hall, layer_point(rooms, "hall_a")));
    world.add_character(body(&yard, BELOW_THE_GALLERY));
    world.inquiries.push(Inquiry {
        id: "dev".into(),
        title: "nothing in particular".into(),
        reviewer: hall.clone(),
        review_office: Office::Dayspring,
        facts: Vec::new(),
        sources_needed: 1,
        every_fact: false,
        full_finding: String::new(),
        order: None,
        recalls: None,
        search: None,
        word: None,
        lodged: Vec::new(),
        review_due: None,
        finding: None,
    });
    // Asked about a matter they know nothing of: "nothing to tell" in
    // earshot, "too far" out of it.
    let asked = |world: &mut World, who: &ActorId| {
        inquiry::ask(world, who, "dev")
            .expect_err("nobody knows anything")
            .code
    };

    assert_eq!(said(&mut world, &player), [hall.clone()]);
    assert_eq!(asked(&mut world, &hall), InvalidAction);
    assert_eq!(
        asked(&mut world, &yard),
        OutOfRange,
        "a floor and a door away"
    );
    assert!(!world.hears_between(layer_point(rooms, "hall_post"), BELOW_THE_GALLERY));

    world
        .door_states
        .insert("dev_door_b".into(), DoorState::Open);
    assert_eq!(said(&mut world, &player), [hall.clone(), yard.clone()]);
    assert_eq!(
        asked(&mut world, &yard),
        InvalidAction,
        "through the open door"
    );
    assert!(world.hears_between(BELOW_THE_GALLERY, layer_point(rooms, "hall_post")));
}

/// The bell is made in no room: it rings into the inner room through every
/// shut door. Somebody's own sound in the street stops at the same doors.
#[test]
fn a_bell_rings_through_shut_doors_and_a_body_does_not() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let inner = ActorId::from_raw("inner");
    let yard = ActorId::from_raw("yard");
    world.add_character(body(&inner, layer_point(rooms, "inner_post")));
    world.add_character(body(&yard, BELOW_THE_GALLERY));
    let catalog = prompt_support::catalog();

    let bell = catalog.get("town_bell").expect("the shipped bell");
    emit_sound(
        &mut world,
        None,
        bell,
        Some(Vec3::new(181.0, WALK_Y, -450.0)),
    );
    let rung = world.drain_events().pop().expect("the bell's event");
    assert_eq!(rung.recipient_ids, [yard.clone(), inner.clone()]);
    assert!(!world.characters[&inner].inbox().is_empty());

    let body_sound = catalog.get("fart").expect("the shipped body sound");
    emit_sound(&mut world, Some(&yard), body_sound, None);
    let made = world.drain_events().pop().expect("the sound's event");
    assert_eq!(
        made.recipient_ids,
        Vec::<ActorId>::new(),
        "shut out of the inner room"
    );
}

// ----------------------------------------------------------------- escort

/// Acceptance 4: a guard takes somebody in charge at the hall post and leads
/// them down the stair toward the nearest station. At every step both bodies
/// stand on the walk plane clear of the stair's solid treads or on the
/// layer's surface at its height, and the prisoner is never put through the
/// wall into the inner room.
#[test]
fn an_escort_down_the_stair_stays_on_the_surface() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let edges = layer_edges(&nav);
    let inner = rooms
        .spaces
        .iter()
        .position(|space| space.id == "dev_inner")
        .expect("rooms.json declares the inner room");
    let foot = rooms.nodes[0].at;
    let officer = ActorId::from_raw("sv3n1");
    let prisoner = ActorId::from_raw("cb947");
    let mut engine = demo_engine(&nav, EngineConfig::default().clock);
    let led = engine
        .world_mut()
        .characters
        .get_mut(&prisoner)
        .expect("the demo seed's Conny");
    led.state.position_m = layer_point(rooms, "hall_post");
    led.state.movement = None;

    let seize = EngineCommand::DebugSeize {
        officer: officer.to_string(),
        target: Some(prisoner.to_string()),
    };
    let mut now = 0.05;
    engine.poll(now, vec![seize]);
    assert!(engine.world().custody.holds(&prisoner), "taken in charge");
    let beside = engine.world().characters[&officer].position_m();
    assert!(
        off_plane(beside) && beside.distance(layer_point(rooms, "hall_post")) <= 2.5,
        "the guard is put beside them up in the hall: {beside:?}"
    );

    let mut both_on_the_stair = false;
    loop {
        let world = engine.world();
        let bodies = [
            world.characters[&officer].position_m(),
            world.characters[&prisoner].position_m(),
        ];
        for p in bodies {
            assert!(
                !in_the_stair(rooms, p),
                "{p:?} at {now:.2} s is in the stair's solid treads"
            );
            assert!(
                on_surface(rooms, &edges, p),
                "{p:?} at {now:.2} s is off the surface"
            );
        }
        assert_ne!(
            rooms.space_of(bodies[1]),
            Some(inner),
            "led into the inner room"
        );
        both_on_the_stair |= bodies.iter().all(|p| off_plane(*p) && p.y < 3.5);
        let [guard, _] = bodies;
        let walked_off = (guard.x - foot.x).hypot(guard.z - foot.z) > 3.0;
        if walked_off && bodies.iter().all(|p| !off_plane(*p)) {
            break;
        }
        assert!(now < 50.0, "the escort never came down the stair");
        now += TICK;
        engine.poll(now, Vec::new());
    }
    assert!(both_on_the_stair, "the two came down the stair together");
    assert!(
        engine.world().custody.holds(&prisoner),
        "still in charge in the street"
    );
}

/// Whoever is taken on the wall of the city walks along it and down by the stair.
#[test]
fn an_escort_comes_down_from_the_wall_by_the_stair() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let edges = layer_edges(&nav);
    let [officer, prisoner] = ["sv3n1", "cb947"].map(ActorId::from_raw);
    let mut engine = demo_engine(&nav, EngineConfig::default().clock);
    let led = engine.world_mut().characters.get_mut(&prisoner).expect("the demo seed's Conny");
    led.state.position_m = layer_point(rooms, "the wall by the Stone Gate");
    led.state.movement = None;
    let seize = EngineCommand::DebugSeize {
        officer: officer.to_string(),
        target: Some(prisoner.to_string()),
    };
    let mut now = 0.05;
    engine.poll(now, vec![seize]);
    let [mut on_the_walk, mut on_the_stair] = [0; 2];
    loop {
        let world = engine.world();
        let bodies = [&officer, &prisoner].map(|id| world.characters[id].position_m());
        assert!(world.custody.holds(&prisoner), "in charge at {now:.2} s, {bodies:?}");
        for p in bodies {
            assert!(on_surface(rooms, &edges, p), "{p:?} at {now:.2} s is off the surface");
            on_the_walk += usize::from(p.y > 15.0);
            on_the_stair += usize::from((2.0..14.0).contains(&p.y));
        }
        if on_the_stair > 0 && bodies.iter().all(|p| !off_plane(*p)) {
            break;
        }
        assert!(now < 120.0, "the escort never came down the stair: {bodies:?}");
        now += TICK;
        engine.poll(now, Vec::new());
    }
    assert!(on_the_walk > 20 && on_the_stair > 20, "{on_the_walk} {on_the_stair}");
}

// ------------------------------------------------------------------ hands

/// Somebody who serves the city's law: the lore occupation is all `seize`
/// and `grab` ask of the hand.
fn sergeant(id: &ActorId, at: Vec3) -> Character {
    let mut character = body(id, at);
    character.sheet.lore = Some(
        serde_json::from_value(json!({
            "significance": "minor",
            "planning_ward": "bell_and_sluice",
            "age": 40,
            "gender": "f",
            "occupation_id": "bailiff_and_gaoler",
            "district": "Bell-and-Sluice streets",
            "children": [],
            "circumstances": [],
            "conditions": [],
            "core_character_description": "",
            "extended_character_description": ""
        }))
        .expect("a law profile"),
    );
    character
}

/// Hands keep the senses' walls, or the escort would lead a prisoner out
/// through them. A sergeant on the gallery a metre and a half from somebody in
/// the hall can neither take them in charge, take hold of them nor hand them
/// anything through the shut gallery door, and nobody in the yard reaches up
/// to the gallery overhead. With the door open, the same reach is no refusal,
/// and nor is the open stair, though it rises well over a metre between two
/// people a couple of steps apart on it.
#[test]
fn hands_stop_at_shut_doors_and_floors() {
    use ActionErrorCode::{NoWarrant, OutOfRange};

    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let officer = ActorId::from_raw("officer");
    let accused = ActorId::from_raw("accused");
    let (gallery, hall) = (
        layer_point(rooms, "gallery_a"),
        layer_point(rooms, "hall_a"),
    );
    world.add_character(sergeant(&officer, gallery));
    world.add_character(body(&accused, hall));
    give_key(&mut world, &officer, "trink", "hall");
    assert_eq!(world.door_states["dev_door_a"], DoorState::Closed);
    let place = |world: &mut World, who: &ActorId, at: Vec3| {
        world
            .characters
            .get_mut(who)
            .expect("in the world")
            .state
            .position_m = at;
    };
    let seize = |world: &mut World| {
        apply_action(world, &officer, "say", &json!({"text": "Stand still."})).expect("said");
        apply_action(world, &officer, "seize", &json!({"person": "accused"}))
    };
    let grab =
        |world: &mut World| apply_action(world, &officer, "grab", &json!({"person": "accused"}));
    let offer = |world: &mut World| {
        apply_action(
            world,
            &officer,
            "offer_item",
            &json!({"item_id": "trink", "target": "accused"}),
        )
    };
    let in_charge = |world: &mut World| {
        let station = cathedral_sim::custody::Station {
            place_id: cathedral_sim::PlaceId::from_raw("pl_test"),
            name: "a test post".into(),
            point: street_start(&nav),
            stone_house: false,
        };
        world
            .custody
            .seize(accused.clone(), officer.clone(), None, station, 0.0);
    };
    let walled = |result: Result<String, ActionError>| {
        let (code, message) = refusal(result);
        assert_eq!(code, OutOfRange, "{message}");
        assert!(message.contains("a shut door or a floor"), "{message}");
    };

    walled(seize(&mut world));
    walled(offer(&mut world));
    in_charge(&mut world);
    walled(grab(&mut world));
    world
        .custody
        .release(&accused)
        .expect("the test's own record");

    let overhead = Vec3::new(BELOW_THE_GALLERY.x, gallery.y, gallery.z);
    place(&mut world, &officer, BELOW_THE_GALLERY);
    place(&mut world, &accused, overhead);
    assert!(BELOW_THE_GALLERY.distance(overhead) < 4.0);
    assert!(
        world.hears_between(BELOW_THE_GALLERY, overhead),
        "both in the street"
    );
    walled(seize(&mut world));
    walled(offer(&mut world));

    place(&mut world, &officer, gallery);
    place(&mut world, &accused, hall);
    world
        .door_states
        .insert("dev_door_a".into(), DoorState::Open);
    assert_eq!(
        refusal(seize(&mut world)).0,
        NoWarrant,
        "past the reach, as far as the warrant"
    );
    offer(&mut world).expect("held out through the open door");
    in_charge(&mut world);
    grab(&mut world).expect("taken hold of through the open door");

    let (low, mid) = (
        layer_point(rooms, "stair_low"),
        layer_point(rooms, "stair_mid"),
    );
    assert!(low.distance(mid) < 3.0 && mid.y - low.y > 1.0);
    place(&mut world, &officer, low);
    place(&mut world, &accused, mid);
    grab(&mut world).expect("taken hold of up the stair");
    world
        .custody
        .release(&accused)
        .expect("the test's own record");
    assert_eq!(
        refusal(seize(&mut world)).0,
        NoWarrant,
        "up the stair, as far as the warrant"
    );
    offer(&mut world).expect("held out again, up the stair");
}

/// M8's two properties meet only at the service door. With the court door
/// hung open and the street door left open behind the player, the street
/// joins neither the shop to the comparison room nor the hands in them: a
/// body in the loft at the service door neither hears nor reaches one just
/// through it, whether the door is locked or only shut. A cry at the table
/// goes out by the court door to the lower beam, and round the house by that
/// way the hoist yard is out of earshot. Open the service door, and they meet.
#[test]
fn the_street_joins_no_two_buildings() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    world
        .door_states
        .insert("tallage_shop_door".into(), DoorState::Open);
    assert_eq!(world.door_states["tallage_court_door"], DoorState::Open);
    let at = |id: &str| layer_point(rooms, id);
    let (loft, room) = (at("service_wait"), at("room_in"));
    let (table, counter) = (at("the comparison room"), at("the pawn counter"));
    let (beam, yard) = (at("the lower beam"), at("the hoist yard"));
    // 13.5 m apart through the walls, and 17.3 m by the street.
    let (court, shop) = (at("court_in"), at("shop_in"));
    assert!(court.distance(shop) < HEARING_RADIUS_M);
    for state in [DoorState::Closed, DoorState::Locked] {
        world
            .door_states
            .insert("tallage_service_door".into(), state);
        assert!(!rooms.hands_meet(loft, room, &world.door_states), "{state:?}");
        assert!(!world.hears_between(loft, room), "{state:?}");
        assert!(!world.hears_between(room, loft), "{state:?}");
        assert!(!world.hears_between(table, counter), "{state:?}");
        assert!(!world.hears_between(court, shop), "{state:?}");
        assert!(!world.hears_between(shop, court), "{state:?}");
    }
    assert!(world.hears_between(table, beam), "out by the court door");
    assert!(world.hears_between(beam, table), "and in by it");
    assert!(world.hears_between(counter, yard), "out by the street door");
    assert!(!world.hears_between(table, yard), "round the house");
    assert!(!world.hears_between(yard, table), "round the house");
    // Who hears what is said at the table: the lower beam, 12.6 m out by the
    // court door, and not the hoist yard, 13.8 m off through the walls and
    // 22.4 m round.
    let (at_the_beam, at_the_hoist) = (ActorId::from_raw("beam"), ActorId::from_raw("hoist"));
    world.add_character(body(&at_the_beam, beam));
    world.add_character(body(&at_the_hoist, yard));
    assert!(table.distance(yard) < HEARING_RADIUS_M);
    assert_eq!(world.characters_within(table, HEARING_RADIUS_M, None), [at_the_beam]);

    world
        .door_states
        .insert("tallage_service_door".into(), DoorState::Open);
    assert!(rooms.hands_meet(loft, room, &world.door_states));
    assert!(world.hears_between(table, counter));
}

/// A hand into another space goes round by the open doorway, as a sound does,
/// and no further than arm's length that way. With the pawnshop's street door
/// open, the player against its front, level with the counter and well within
/// arm's length of whoever stands at it, reaches nobody through the wall; nor,
/// with that door shut, round by the court door and the service door. A step
/// either side of the doorway, hands meet through it.
#[test]
fn a_hand_reaches_indoors_only_by_the_doorway() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut doors = rooms.initial_states();
    let at = |id: &str| layer_point(rooms, id);
    let counter = at("the pawn counter");
    let front = Vec3::new(-196.85, WALK_Y, counter.z);
    assert!(front.distance(counter) < ITEM_INTERACTION_RADIUS_M);

    doors.insert("tallage_shop_door".into(), DoorState::Open);
    assert!(!rooms.hands_meet(front, counter, &doors), "in through the front");
    assert!(!rooms.hands_meet(counter, front, &doors), "out through the front");
    assert!(rooms.hands_meet(at("shop_foot"), at("shop_in"), &doors), "in at the door");
    assert!(rooms.hands_meet(at("shop_in"), at("shop_foot"), &doors), "out at the door");

    doors.insert("tallage_shop_door".into(), DoorState::Closed);
    doors.insert("tallage_service_door".into(), DoorState::Open);
    assert_eq!(doors["tallage_court_door"], DoorState::Open);
    assert!(!rooms.hands_meet(front, counter, &doors), "round by the court");
    assert!(!rooms.hands_meet(counter, front, &doors), "round by the court");
}

/// M7, hearsay case 4: a word an officer of the law puts to the ward against
/// somebody behind a shut door is had at second hand, however near they
/// stand, because he could not perceive them. With the door open, the same
/// word is what he saw.
#[test]
fn a_word_against_somebody_behind_a_shut_door_is_hearsay() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let officer = ActorId::from_raw("officer");
    let (gallery, hall) = (
        layer_point(rooms, "gallery_a"),
        layer_point(rooms, "hall_a"),
    );
    world.add_character(sergeant(&officer, gallery));
    world.add_character(body(&ActorId::from_raw("accused"), hall));
    assert!(gallery.distance(hall) < 2.0);
    let raise = |world: &mut World| {
        apply_action(
            world,
            &officer,
            "raise_notice",
            &json!({
                "about": "a carter in a red hood",
                "deed": "took a cart from the ford",
                "accused": "accused",
            }),
        )
        .expect("the law may put a wrong to the ward");
        world.notices.live().last().expect("raised").hearsay
    };
    assert_eq!(world.door_states["dev_door_a"], DoorState::Closed);
    assert!(raise(&mut world), "the gallery door shut between them");
    world
        .door_states
        .insert("dev_door_a".into(), DoorState::Open);
    assert!(!raise(&mut world), "the gallery door open");
}

/// A withdrawn offer is heard withdrawn only where the giver's words would
/// be: through the open inner door, and not once it is shut between them.
#[test]
fn a_withdrawn_offer_is_not_heard_through_a_shut_door() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let giver = ActorId::from_raw("giver");
    let taker = ActorId::from_raw("taker");
    let door_c = layer_point(rooms, "door_c");
    world.add_character(body(&giver, door_c - Vec3::Z * 1.5));
    world.add_character(body(&taker, door_c + Vec3::Z));
    give_key(&mut world, &giver, "trink", "loft");
    let hang = |world: &mut World, state: DoorState| {
        world.door_states.insert("dev_door_c".into(), state);
    };
    let offer = |world: &mut World| {
        apply_action(
            world,
            &giver,
            "offer_item",
            &json!({"item_id": "trink", "target": "taker"}),
        )
        .expect("held out through the open door");
    };
    let withdrawn = |world: &mut World| {
        world.drain_events();
        apply_action(world, &giver, "retract_offer", &json!({"item_id": "trink"}))
            .expect("taken back");
        let told = world.characters[&taker]
            .inbox()
            .iter()
            .any(|line| line.contains("withdrew"));
        let recipients = world
            .drain_events()
            .into_iter()
            .find(|event| event.kind == "retract_offer")
            .expect("a retract_offer event")
            .recipient_ids;
        (told, recipients)
    };

    hang(&mut world, DoorState::Open);
    offer(&mut world);
    hang(&mut world, DoorState::Closed);
    assert_eq!(
        withdrawn(&mut world),
        (false, Vec::new()),
        "taken back behind the shut inner door"
    );

    hang(&mut world, DoorState::Open);
    offer(&mut world);
    assert_eq!(
        withdrawn(&mut world),
        (true, vec![taker.clone()]),
        "taken back through the open door"
    );
}

/// What is on the table keeps the hand's walls: what a giver on the gallery
/// holds out to anyone is not offered to somebody in the hall a pace and a
/// half away through the shut gallery door, nor to anybody in the yard under
/// the gallery, and neither one's next turn is news for it. With the door
/// open the hall is offered it, and that is news; the yard still is not.
#[test]
fn an_offer_is_not_on_the_table_through_a_shut_door_or_a_floor() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let env = prompt_support::prompt_env();
    let giver = ActorId::from_raw("giver");
    let hall = ActorId::from_raw("hall");
    let yard = ActorId::from_raw("yard");
    let gallery = layer_point(rooms, "gallery_a");
    let below = Vec3::new(gallery.x, WALK_Y, gallery.z);
    world.add_character(body(&giver, gallery));
    world.add_character(body(&hall, layer_point(rooms, "hall_a")));
    world.add_character(body(&yard, below));
    give_key(&mut world, &giver, "trink", "hall");
    assert!(gallery.distance(layer_point(rooms, "hall_a")) < 4.0 && gallery.distance(below) < 4.0);
    let offer = |world: &mut World| {
        apply_action(world, &giver, "offer_item", &json!({"item_id": "trink"}))
            .expect("held out to anyone");
    };
    let table = |world: &World, who: &ActorId| {
        let sheet = render_sheet_value(world, who, None, &env).expect("a sheet");
        (sheet.get("offered_to_you").is_some(), context_hash(world, who))
    };

    let (hall_before, yard_before) = (table(&world, &hall), table(&world, &yard));
    offer(&mut world);
    assert_eq!(table(&world, &hall), hall_before, "behind the shut gallery door");
    assert_eq!(table(&world, &yard), yard_before, "a storey down");

    apply_action(&mut world, &giver, "retract_offer", &json!({"item_id": "trink"}))
        .expect("taken back");
    world
        .door_states
        .insert("dev_door_a".into(), DoorState::Open);
    let (hall_before, yard_before) = (table(&world, &hall), table(&world, &yard));
    offer(&mut world);
    let hall_after = table(&world, &hall);
    assert!(hall_after.0, "offered through the open gallery door");
    assert_ne!(hall_after.1, hall_before.1, "and that is news");
    assert_eq!(table(&world, &yard), yard_before, "still a storey down");
}

/// The ward's word keeps the senses' walls: an officer in the yard under the
/// gallery, within hearing of the accused in the hall behind both shut gallery
/// doors, is not told the accused is within reach, so they are still told
/// once the north gallery door stands open between them.
#[test]
fn the_ward_does_not_serve_its_word_through_a_shut_door() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    let officer = ActorId::from_raw("officer");
    let accused = ActorId::from_raw("accused");
    world.add_character(sergeant(&officer, BELOW_THE_GALLERY));
    world.add_character(body(&accused, layer_point(rooms, "hall_post")));
    world
        .notices
        .raise(
            "a stranger".into(),
            "a wrong".into(),
            None,
            None,
            None,
            ActorId::from_raw("raiser"),
            Some(accused.clone()),
            None,
            None,
        )
        .expect("the ward has room");
    let told = |world: &World| {
        world.characters[&officer]
            .inbox()
            .iter()
            .filter(|line| line.contains("within reach of you"))
            .count()
    };

    confront(&mut world);
    assert_eq!(told(&world), 0, "behind both shut gallery doors");
    world
        .door_states
        .insert("dev_door_b".into(), DoorState::Open);
    confront(&mut world);
    assert_eq!(told(&world), 1, "through the open north gallery door");
}

// ------------------------------------------------------------------ orders

/// Somebody standing at `at` who serves the law as `occupation`.
fn sworn(id: &ActorId, at: Vec3, occupation: &str) -> Character {
    let mut character = sergeant(id, at);
    character
        .sheet
        .lore
        .as_mut()
        .expect("a law profile")
        .occupation_id = Some(occupation.into());
    character
}

/// [`sworn`], setting off from the street along the planner's way up to the
/// layer node `to`, which never asks about doors.
fn law_walker(nav: &NavData, id: &ActorId, occupation: &str, to: &str) -> Character {
    let start = street_start(nav);
    let route = nav
        .route_between(start, layer_point(nav.rooms(), to))
        .expect("the street routes up");
    let mut character = sworn(id, start, occupation);
    character.state.movement = walker(id, start, route.points[1..].to_vec()).state.movement;
    character
}

/// Acceptance 2, locked premises (D07): a clerk of the law with no order is
/// turned back at the locked inner door. A gaoler out on an order, sent from
/// the street to look in the inner chamber, goes through it with no key; the
/// door opens for the order and is locked again behind him, and the hall
/// beside the chamber is never taken for it. Inside, he finds the order's
/// subject and takes them.
#[test]
fn an_officer_with_the_order_passes_a_locked_door_and_it_stays_locked() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let hall = rooms
        .spaces
        .iter()
        .position(|space| space.id == "dev_hall")
        .expect("rooms.json declares the hall");
    let door = layer_point(rooms, "door_c");
    let mut world = door_world(&nav);
    world.places = PlaceRegistry::from_embedded(&nav).expect("the shipped places load");
    world.current_time = Some(WorldClock::new(3600.0, Office::Watch, 0, 0.05).at(0.0));

    let clerk = ActorId::from_raw("clerk");
    world.add_character(law_walker(&nav, &clerk, "civic_officer", "inner_post"));
    let trace = walk_out(&mut world, &nav, &clerk);
    assert!(trace.iter().all(|p| p.distance(door) > 0.3), "turned back");
    assert_eq!(trace.last(), Some(&layer_point(rooms, "hall_post")));
    assert!(world.drain_events().is_empty(), "nobody unlocked anything");

    let reviewer = ActorId::from_raw("rev");
    let gaoler = ActorId::from_raw("gaoler");
    let subject = ActorId::from_raw("subj");
    world.add_character(sworn(&reviewer, street_start(&nav), "civic_officer"));
    world.add_character(law_walker(&nav, &gaoler, "bailiff_and_gaoler", "inner_post"));
    world.add_character(body(&subject, Vec3::new(182.5, 4.06, -461.5)));
    let fact = FactId::from_raw("test.cart");
    let witness = ActorId::from_raw("wit");
    world.inquiries.push(Inquiry {
        id: "test_cart".into(),
        title: "The matter of the cart".into(),
        reviewer: reviewer.clone(),
        review_office: Office::HighWick,
        facts: vec![fact.clone()],
        sources_needed: 1,
        every_fact: false,
        full_finding: "The cart was taken.".into(),
        order: Some(Wanted {
            subject: subject.clone(),
            about: "a carter in a red hood".into(),
            deed: "took a cart from the ford".into(),
        }),
        recalls: None,
        search: None,
        word: None,
        lodged: vec![Lodged {
            fact,
            speaker: witness.clone(),
            origin: Some(witness),
            view: FactView::default(),
        }],
        review_due: Some(0.0),
        finding: None,
    });
    inquiry::hold_reviews(&mut world);
    let id = world.notices.live()[0].id;
    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the finding's order")
        .leads = vec![Lead {
        label: "the inner chamber".into(),
        at: layer_point(rooms, "inner_post"),
    }];
    let order = |world: &World| {
        world
            .notices
            .get(id)
            .and_then(|notice| notice.order.clone())
            .expect("the finding's order")
    };

    // The gaoler hears it from the reviewer beside him, is sent, and walks.
    let round = Round::new();
    let mut now = 0.0;
    while order(&world).state() != OrderState::Escorting {
        now += TICK;
        assert!(now < 120.0, "never taken: {:#?}", order(&world).log);
        world.step_movement(TICK, &nav, None);
        orders::tick(&mut world, &round, now);
        let order = order(&world);
        if order.state() == OrderState::Searching
            && rooms.space_of(world.characters[&gaoler].position_m()) == Some(hall)
        {
            assert_eq!(
                order.leads.first().map(|lead| lead.label.as_str()),
                Some("the inner chamber"),
                "looked for in the hall"
            );
        }
    }

    let steps: Vec<(OrderState, String)> = order(&world)
        .log
        .iter()
        .map(|(state, _, note)| (*state, note.clone()))
        .collect();
    let through = (
        OrderState::Searching,
        "through the inner door, under the order".to_string(),
    );
    let at = steps
        .iter()
        .position(|step| *step == through)
        .unwrap_or_else(|| panic!("never through the inner door: {steps:#?}"));
    let after: Vec<OrderState> = steps[at + 1..].iter().map(|(state, _)| *state).collect();
    assert_eq!(
        after,
        [
            OrderState::Encountered,
            OrderState::Seized,
            OrderState::Escorting
        ],
        "{steps:#?}"
    );
    assert!(
        steps
            .iter()
            .all(|(_, note)| !note.starts_with("not at") && !note.starts_with("never reached")),
        "{steps:#?}"
    );
    assert!(world.custody.holds(&subject));
    assert_eq!(
        world.door_states["dev_door_c"],
        DoorState::Locked,
        "locked behind him"
    );
    let unlocked: Vec<_> = world
        .drain_events()
        .into_iter()
        .filter(|event| event.kind == "unlock_door")
        .collect();
    assert_eq!(unlocked.len(), 1, "{unlocked:?}");
    assert_eq!(unlocked[0].actor_id, Some(gaoler));
    assert_eq!(unlocked[0].item_id, None, "no key turned");
    assert_eq!(unlocked[0].position_m, Some(door));
}

// ------------------------------------------------------------ owned doors

/// Somebody called `id` in capitals, standing still at `at` and knowing
/// `knows`.
fn someone(id: &ActorId, at: Vec3, control: Control, knows: &[&ActorId]) -> Character {
    Character::from_sheet(CharacterSheet {
        pockets: Vec::new(),
        frontbutt: None,
        id: id.clone(),
        name: id.as_str().to_uppercase(),
        control,
        back_story: "test".into(),
        location_description: "the dev building".into(),
        appearance: Default::default(),
        voice_key: None,
        position_m: at,
        facing_yaw: 0.0,
        holds: Vec::new(),
        goal: "None".into(),
        memories: Vec::new(),
        knows: knows.iter().map(|known| (*known).clone()).collect(),
        lore: None,
        presence: Presence::InCity,
        presence_epoch: 0,
        economic_class: EconomicClass::Resident,
    })
}

fn stand(world: &mut World, who: &ActorId, at: Vec3) {
    world
        .characters
        .get_mut(who)
        .expect("in the world")
        .state
        .position_m = at;
}

/// 07:00 on day 3, the Dayspring bell, running a game minute a second.
fn door_clock() -> WorldClock {
    WorldClock::new(1440.0, Office::Dayspring, 3, 0.0)
}

/// Out in the street, out of earshot of the gallery.
const ACROSS_THE_YARD: Vec3 = Vec3::new(150.0, WALK_Y, -400.0);

/// [`door_world`] at 07:00 on day 3, with YOU, the player, on the gallery
/// before the north door, and OWNER beside them, whose the gallery door and
/// the north door are, and who gives leave to pass either for two hours.
fn owned_doors() -> (World, ActorId, ActorId) {
    let nav = Arc::new(layered_nav());
    let mut world = door_world(&nav);
    world.current_time = Some(door_clock().at(0.0));
    let (you, owner) = (ActorId::from_raw("you"), ActorId::from_raw("owner"));
    let gallery_b = layer_point(nav.rooms(), "gallery_b");
    world.add_character(someone(&you, gallery_b, Control::Player, &[&owner]));
    world.add_character(someone(
        &owner,
        gallery_b + Vec3::new(1.0, 0.0, 0.0),
        Control::Llm,
        &[],
    ));
    for door in ["dev_door_a", "dev_door_b"] {
        world.things.owners.insert(
            door.into(),
            Owned {
                owner: owner.clone(),
                leave_hours: Some(2.0),
                withdraw_when: Vec::new(),
            },
        );
    }
    (world, you, owner)
}

/// M10's entry grants, at the door. The player opens or unlocks a door
/// somebody owns only on its owner's live leave to pass it: leave standing
/// from before or leave asked for, never leave that ran out, nor leave to
/// pass another of the owner's doors. Shutting and locking ask nothing, and
/// nobody else's hand asks at all.
#[test]
fn an_owned_door_opens_to_the_player_only_on_live_leave() {
    use ActionErrorCode::NotOwner;

    let (mut world, you, owner) = owned_doors();
    let nav = world.nav.clone().expect("the layered nav");
    let door_b = |world: &mut World, op: DoorOp| operate_door(world, &you, "dev_door_b", op);
    assert_eq!(
        refusal(door_b(&mut world, DoorOp::Open)),
        (NotOwner, "the north gallery door is OWNER's; ask leave".into()),
        "never asked"
    );
    assert_eq!(world.door_states["dev_door_b"], DoorState::Closed);
    assert_eq!(
        operate_door(&mut world, &owner, "dev_door_b", DoorOp::Open),
        Ok("OWNER opens the north gallery door".into()),
        "an NPC's hand asks nobody"
    );
    assert_eq!(
        door_b(&mut world, DoorOp::Close),
        Ok("YOU closes the north gallery door".into()),
        "shutting asks nobody"
    );

    world.things.grants.push(Grant {
        to: you.clone(),
        scope: "dev_door_b".into(),
        until: door_clock().at(60.0).game_days(),
        withdrawn: false,
    });
    assert_eq!(
        door_b(&mut world, DoorOp::Open),
        Ok("YOU opens the north gallery door".into()),
        "standing leave"
    );
    assert!(door_b(&mut world, DoorOp::Close).is_ok());
    world.current_time = Some(door_clock().at(61.0));
    assert_eq!(
        refusal(door_b(&mut world, DoorOp::Open)),
        (
            NotOwner,
            "your leave to pass the north gallery door ran out at 08:00 on day 3".into()
        )
    );

    assert_eq!(
        things::ask_leave(&mut world, &you, "dev_door_b"),
        Ok("OWNER gives you leave to pass the north gallery door until 10:01 on day 3".into())
    );
    assert_eq!(
        world.characters[&owner].state.inbox.last().map(String::as_str),
        Some(
            "A stranger (id you) asked you for leave to pass the north gallery door, and you \
             gave it until 10:01 on day 3."
        )
    );
    assert_eq!(
        door_b(&mut world, DoorOp::Open),
        Ok("YOU opens the north gallery door".into()),
        "asked"
    );

    // Leave to pass the north door is no leave to unlock the gallery door,
    // which is the owner's too; locking it asks nothing.
    stand(&mut world, &you, layer_point(nav.rooms(), "gallery_a"));
    give_key(&mut world, &you, "hallk", "hall");
    let door_a = |world: &mut World, op: DoorOp| operate_door(world, &you, "dev_door_a", op);
    assert_eq!(
        door_a(&mut world, DoorOp::Lock),
        Ok("YOU locks the gallery door".into())
    );
    assert_eq!(
        refusal(door_a(&mut world, DoorOp::Unlock)),
        (
            NotOwner,
            "your leave covers the north gallery door, not the gallery door".into()
        )
    );
    assert_eq!(world.door_states["dev_door_a"], DoorState::Locked);
    things::ask_leave(&mut world, &you, "dev_door_a").expect("the owner is in earshot");
    assert_eq!(
        door_a(&mut world, DoorOp::Unlock),
        Ok("YOU unlocks the gallery door".into())
    );
    world.assert_invariants();
}

/// [`owned_doors`] with the north door's row laid by a case pack, which
/// withdraws the player's leave once OWNER knows TELLER's word that somebody
/// forced it; TELLER saw it from the yard.
fn withdrawing_doors() -> (World, ActorId, ActorId) {
    let (mut world, you, owner) = owned_doors();
    world.things.owners.remove("dev_door_b");
    world.add_character(someone(
        &ActorId::from_raw("teller"),
        BELOW_THE_GALLERY,
        Control::Llm,
        &[],
    ));
    let pack = json!({
        "schema_version": 1,
        "facts": [{"id": "test.forced", "topic": "law",
            "said": "somebody forced the north gallery door", "seeded": ["teller"],
            "decays": false}],
        "owners": [{"door": "dev_door_b", "owner": "owner", "leave_hours": 2,
            "withdraw_when": ["test.forced"]}]
    });
    inquiry::install(&mut world, &pack.to_string()).expect("the pack installs");
    (world, you, owner)
}

/// OWNER has it from TELLER that somebody forced the north door.
fn told_of_the_forcing(world: &mut World, owner: &ActorId) {
    let key = world
        .knowledge
        .key_of(&FactId::from_raw("test.forced"))
        .expect("the pack's fact");
    let telling = Telling {
        hops: 1,
        from: Some(ActorId::from_raw("teller")),
        heat: 1.0,
        view: FactView::default(),
    };
    knowledge::learn(world, owner, key, telling, None);
}

/// Once the owner knows what their row withdraws leave on, the player's
/// leave to pass is withdrawn for good, whether they had asked for it or
/// never had: the door refuses them, and so does asking, said even with the
/// owner out of earshot, and the owner remembers withdrawing it.
#[test]
fn a_withdrawn_leave_refuses_the_door_and_the_asking() {
    let withdrawn = |stamp: &str| {
        (
            ActionErrorCode::NotOwner,
            format!(
                "OWNER has withdrawn leave for you to pass the north gallery door, since {stamp}"
            ),
        )
    };
    let open = |world: &mut World, you: &ActorId| {
        operate_door(world, you, "dev_door_b", DoorOp::Open)
    };

    // Asked, and then the owner is told.
    let (mut world, you, owner) = withdrawing_doors();
    assert_eq!(
        world.things.owners["dev_door_b"].withdraw_when,
        [FactId::from_raw("test.forced")]
    );
    things::ask_leave(&mut world, &you, "dev_door_b").expect("given until 09:00");
    assert!(open(&mut world, &you).is_ok());
    operate_door(&mut world, &you, "dev_door_b", DoorOp::Close).expect("shut again");
    world.current_time = Some(door_clock().at(30.0));
    assert!(things::tick(&mut world).is_empty(), "nothing known, nothing withdrawn");
    told_of_the_forcing(&mut world, &owner);
    assert_eq!(
        things::tick(&mut world),
        ["[things] owner withdrew leave for you to pass dev_door_b"]
    );
    assert_eq!(
        world.things.grants,
        [Grant {
            to: you.clone(),
            scope: "dev_door_b".into(),
            until: door_clock().at(30.0).game_days(),
            withdrawn: true,
        }]
    );
    assert_eq!(
        world.characters[&owner].state.recent_history.last().map(String::as_str),
        Some(
            "You withdrew your leave for a stranger (id you) to pass the north gallery door, \
             for good."
        )
    );
    assert_eq!(refusal(open(&mut world, &you)), withdrawn("07:30 on day 3"));
    stand(&mut world, &owner, ACROSS_THE_YARD);
    assert_eq!(
        refusal(things::ask_leave(&mut world, &you, "dev_door_b")),
        withdrawn("07:30 on day 3"),
        "out of earshot, and told all the same"
    );
    world.current_time = Some(door_clock().at(600.0));
    assert!(things::tick(&mut world).is_empty(), "withdrawn once");
    assert_eq!(refusal(open(&mut world, &you)), withdrawn("07:30 on day 3"), "for good");

    // Told before the player ever asked, with the owner across the yard.
    let (mut world, you, owner) = withdrawing_doors();
    stand(&mut world, &owner, ACROSS_THE_YARD);
    told_of_the_forcing(&mut world, &owner);
    world.current_time = Some(door_clock().at(5.0));
    assert_eq!(things::tick(&mut world).len(), 1);
    assert_eq!(
        world.things.grants,
        [Grant {
            to: you.clone(),
            scope: "dev_door_b".into(),
            until: door_clock().at(5.0).game_days(),
            withdrawn: true,
        }]
    );
    assert_eq!(refusal(open(&mut world, &you)), withdrawn("07:05 on day 3"));
    assert_eq!(
        refusal(things::ask_leave(&mut world, &you, "dev_door_b")),
        withdrawn("07:05 on day 3")
    );

    // Asked, run out at 09:00, and the owner told only at noon: refused
    // since the owner withdrew it, not since the leave ran out.
    let (mut world, you, owner) = withdrawing_doors();
    things::ask_leave(&mut world, &you, "dev_door_b").expect("given until 09:00");
    world.current_time = Some(door_clock().at(300.0));
    things::tick(&mut world);
    told_of_the_forcing(&mut world, &owner);
    assert_eq!(things::tick(&mut world).len(), 1);
    assert_eq!(refusal(open(&mut world, &you)), withdrawn("12:00 on day 3"));
    assert_eq!(
        refusal(things::ask_leave(&mut world, &you, "dev_door_b")),
        withdrawn("12:00 on day 3")
    );
}

/// Leave left open is not leave: once the player's leave to pass it ends, a
/// door its owner has left standing open is shut on the next poll, unless
/// somebody stands in its doorway. A door nobody owns stays as it was left.
#[test]
fn an_open_owned_door_is_shut_when_leave_ends_unless_someone_stands_in_it() {
    let (mut world, you, owner) = owned_doors();
    let nav = world.nav.clone().expect("the layered nav");
    let rooms = nav.rooms();
    world.things.owners.remove("dev_door_a");
    world.things.grants.push(Grant {
        to: you.clone(),
        scope: "dev_door_b".into(),
        until: door_clock().at(60.0).game_days(),
        withdrawn: false,
    });
    operate_door(&mut world, &you, "dev_door_b", DoorOp::Open).expect("on leave");
    stand(&mut world, &you, layer_point(rooms, "gallery_a"));
    operate_door(&mut world, &you, "dev_door_a", DoorOp::Open).expect("nobody's");
    assert!(things::tick(&mut world).is_empty(), "leave while it lasts");

    world.current_time = Some(door_clock().at(61.0));
    let aside = world.characters[&owner].position_m();
    stand(&mut world, &owner, layer_point(rooms, "door_b"));
    assert!(things::tick(&mut world).is_empty(), "not shut on somebody in it");
    assert_eq!(world.door_states["dev_door_b"], DoorState::Open);

    stand(&mut world, &owner, aside);
    let revision = world.world_revision;
    assert_eq!(
        things::tick(&mut world),
        ["[things] dev_door_b was shut: open, with no leave to pass it"]
    );
    assert_eq!(world.door_states["dev_door_b"], DoorState::Closed);
    assert!(world.world_revision > revision, "the snapshot is owed it");
    assert_eq!(world.door_states["dev_door_a"], DoorState::Open);
    assert!(things::tick(&mut world).is_empty());
}

/// The owner of a door restricts the player's hand on it and nobody else's
/// feet. With every dev door owned and the player given leave for none, a
/// keyless walker goes round the locked gallery door and in at the shut
/// north door, as ever, and a gaoler out on an order passes the locked inner
/// door with no key and finds his man; it is locked behind him.
#[test]
fn npcs_and_orders_pass_an_owned_door() {
    let nav = Arc::new(layered_nav());
    let rooms = nav.rooms();
    let mut world = door_world(&nav);
    world.places = PlaceRegistry::from_embedded(&nav).expect("the shipped places load");
    world.current_time = Some(WorldClock::new(3600.0, Office::Watch, 0, 0.05).at(0.0));
    let (you, owner) = (ActorId::from_raw("you"), ActorId::from_raw("owner"));
    world.add_character(someone(&you, ACROSS_THE_YARD, Control::Player, &[]));
    world.add_character(someone(&owner, ACROSS_THE_YARD, Control::Llm, &[]));
    for door in ["dev_door_a", "dev_door_b", "dev_door_c"] {
        world.things.owners.insert(
            door.into(),
            Owned {
                owner: owner.clone(),
                leave_hours: None,
                withdraw_when: Vec::new(),
            },
        );
    }
    world
        .door_states
        .insert("dev_door_a".into(), DoorState::Locked);

    let walker_id = ActorId::from_raw("walker");
    sent_up(&mut world, &nav, &walker_id, "hall_post");
    let trace = walk_out(&mut world, &nav, &walker_id);
    assert_went_round(rooms, &trace, "door_a", "door_b");
    assert_eq!(trace.last(), Some(&layer_point(rooms, "hall_post")));

    let reviewer = ActorId::from_raw("rev");
    let gaoler = ActorId::from_raw("gaoler");
    let subject = ActorId::from_raw("subj");
    world.add_character(sworn(&reviewer, street_start(&nav), "civic_officer"));
    world.add_character(law_walker(&nav, &gaoler, "bailiff_and_gaoler", "inner_post"));
    world.add_character(body(&subject, Vec3::new(182.5, 4.06, -461.5)));
    let fact = FactId::from_raw("test.cart");
    let witness = ActorId::from_raw("wit");
    world.inquiries.push(Inquiry {
        id: "test_cart".into(),
        title: "The matter of the cart".into(),
        reviewer: reviewer.clone(),
        review_office: Office::HighWick,
        facts: vec![fact.clone()],
        sources_needed: 1,
        every_fact: false,
        full_finding: "The cart was taken.".into(),
        order: Some(Wanted {
            subject: subject.clone(),
            about: "a carter in a red hood".into(),
            deed: "took a cart from the ford".into(),
        }),
        recalls: None,
        search: None,
        word: None,
        lodged: vec![Lodged {
            fact,
            speaker: witness.clone(),
            origin: Some(witness),
            view: FactView::default(),
        }],
        review_due: Some(0.0),
        finding: None,
    });
    inquiry::hold_reviews(&mut world);
    let id = world.notices.live()[0].id;
    world
        .notices
        .get_mut(id)
        .and_then(|notice| notice.order.as_mut())
        .expect("the finding's order")
        .leads = vec![Lead {
        label: "the inner chamber".into(),
        at: layer_point(rooms, "inner_post"),
    }];
    let state = |world: &World| {
        world
            .notices
            .get(id)
            .and_then(|notice| notice.order.as_ref())
            .expect("the finding's order")
            .state()
    };
    let round = Round::new();
    let mut now = 0.0;
    while state(&world) != OrderState::Escorting {
        now += TICK;
        assert!(now < 120.0, "never taken");
        world.step_movement(TICK, &nav, None);
        orders::tick(&mut world, &round, now);
        things::tick(&mut world);
    }
    let log = &world
        .notices
        .get(id)
        .and_then(|notice| notice.order.as_ref())
        .expect("the finding's order")
        .log;
    assert!(
        log.iter().any(|(_, _, note)| note == "through the inner door, under the order"),
        "{log:#?}"
    );
    assert!(world.custody.holds(&subject));
    assert_eq!(world.door_states["dev_door_c"], DoorState::Locked, "locked behind him");
    assert_eq!(world.door_states["dev_door_a"], DoorState::Locked);
}
