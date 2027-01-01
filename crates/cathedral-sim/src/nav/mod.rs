//! The walkable surface and the street graph — L1, "the Body".
//!
//! `assets/world/navigation.json` and its companion `navigation.bin` are baked
//! from the authoritative cadastral plan by `scripts/bake_navigation.py` and
//! read by the host, which hands them here as `&str` / `&[u8]` exactly like
//! `areas.json`. This module has no filesystem, clock or Bevy dependency: where
//! an NPC can walk, and the route between two places, are authoritative
//! simulation facts and must be identical in the game, in `cathedral-headless`
//! and in `cargo test -p cathedral-sim`.
//!
//! Two artifacts, one surface:
//!
//! * the **bitset** — a 0.25 m grid over the plan's bounding box, eroded by the
//!   0.35 m agent radius and reduced to its single connected component. One
//!   array index answers *is this point walkable*.
//! * the **graph** — a few thousand nodes welded from the 49 road centrelines,
//!   split at their crossings and re-routed around anything they clip, with the
//!   69 named places, 23 sites and ~2,560 building doors hung off it as leaves.
//!   A* over it is a few microseconds.
//!
//! Design: `features/implemented/movement/02_navigation.md`.

use std::{
    cell::RefCell,
    collections::{BTreeSet, BinaryHeap, HashMap},
    sync::{Arc, Mutex, OnceLock},
};

use serde::Deserialize;

use crate::{math::Vec3, rooms::Rooms, terrain, work};

mod local;
#[cfg(test)]
pub(crate) mod local_tests;
// The same tests, in the city that climbs. So is every module of this name.
#[cfg(test)]
#[path = "local_tests.rs"]
#[allow(clippy::duplicate_mod)] // the same tests in the other city
mod climbing_local_tests;
mod reach;
pub mod residents;
pub(crate) mod terraces;
pub(crate) use local::LANTHORN;
pub use local::{LocalPathBudget, LocalRoute, in_the_nave};
pub use residents::{ResidentPatch, ResidentPlaces, StandingSpot};

/// The height every NPC walks at: `PLAYER_SPAWN.y` in `controller.rs`. Baked
/// navigation is 2D on this plane; only the rooms layer
/// ([`NavData::with_rooms`]) stands anybody higher.
pub const WALK_Y: f64 = 0.91;

/// A rooms node on the walk plane links to the nearest street graph node within
/// this.
const FOOT_LINK_M: f64 = 30.0;

/// Is `p` above the walk plane? A grounded player rests at about 0.902 and the
/// first stair nosing is 0.175 up, so 8 cm clears both.
pub fn off_plane(p: Vec3) -> bool {
    p.y > WALK_Y + 0.08
}

/// How many times [`NavData::offset_route`]'s segment sweep may back a lane off
/// before it leaves that stretch on the centreline. Every failing segment halves
/// both its ends on every pass, so the widest corridor in the city (the Cut's
/// 10 m half-width) reaches the give-up width in seven; the eighth is the pass
/// that finds nothing left to do.
const LANE_BACKOFF_PASSES: usize = 8;

/// Navigation data that cannot be loaded without leaving the graph ambiguous.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavError {
    pub message: String,
}

impl NavError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for NavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for NavError {}

// --------------------------------------------------------------------------- //
// The baked document, straight off the JSON
// --------------------------------------------------------------------------- //
/// The ground that a graph was made for. The level city does not say.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Ground {
    #[default]
    Level,
    Terraces,
}

#[derive(Debug, Deserialize)]
struct NavDoc {
    schema_version: u32,
    #[serde(default)]
    ground: Ground,
    grid: GridDoc,
    nodes: Vec<[f64; 2]>,
    #[serde(default)]
    endpoint_nodes: Option<usize>,
    edges: Vec<(usize, usize, f64)>,
    places: Vec<PlaceDoc>,
    sites: Vec<SiteDoc>,
    doors: Vec<DoorDoc>,
    reference: ReferenceDoc,
    #[serde(default)]
    resident_places: ResidentPlaces,
    #[serde(default)]
    cleared_props: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct GridDoc {
    x0: f64,
    z0: f64,
    cell_m: f64,
    w: usize,
    h: usize,
    agent_radius_m: f64,
    #[allow(dead_code)]
    bitset_file: String,
    bitset_bits: usize,
    #[allow(dead_code)]
    bitset_sha256: String,
}

#[derive(Debug, Deserialize)]
struct PlaceDoc {
    name: String,
    node: usize,
    kind: String,
}

#[derive(Debug, Deserialize)]
struct SiteDoc {
    id: String,
    name: String,
    node: usize,
}

#[derive(Debug, Deserialize)]
struct DoorDoc {
    building: String,
    edge: usize,
    node: usize,
}

#[derive(Debug, Deserialize)]
struct ReferenceDoc {
    forecourt: usize,
}

// --------------------------------------------------------------------------- //
// The public model
// --------------------------------------------------------------------------- //
/// The quarter-metre grid the bitset is indexed on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavGrid {
    pub x0: f64,
    pub z0: f64,
    pub cell_m: f64,
    pub w: usize,
    pub h: usize,
    pub agent_radius_m: f64,
}

impl NavGrid {
    /// World XZ -> `(row, col)`, flooring — the cell containing the point. Row
    /// indexes z, column indexes x, matching the Python bake.
    pub fn cell(&self, x: f64, z: f64) -> Option<(usize, usize)> {
        if x < self.x0 || z < self.z0 {
            return None;
        }
        let col = ((x - self.x0) / self.cell_m) as usize;
        let row = ((z - self.z0) / self.cell_m) as usize;
        if row < self.h && col < self.w {
            Some((row, col))
        } else {
            None
        }
    }

    /// The world XZ of a cell centre.
    pub fn centre(&self, row: usize, col: usize) -> (f64, f64) {
        (
            self.x0 + (col as f64 + 0.5) * self.cell_m,
            self.z0 + (row as f64 + 0.5) * self.cell_m,
        )
    }
}

/// One named place, hung off the graph at a walkable node.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub name: String,
    pub node: usize,
    pub kind: String,
}

/// One open site (square, yard, court) — its polygon interior is free movement
/// in a later milestone; here it is a labelled leaf.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub node: usize,
}

/// One building door: the render's `stable_hash`-chosen edge (so the visible
/// door and the walked-to door are the same one) and the walkable node a metre
/// outside the threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
    pub building: String,
    pub edge: usize,
    pub node: usize,
}

/// One graph edge from a node's adjacency list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    pub to: usize,
    pub cost: f64,
    pub half_width_m: f64,
}

/// A found route: the node path, the world polyline it traces at [`WALK_Y`], the
/// corridor half-width alongside each point, and the total length.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub nodes: Vec<usize>,
    pub points: Vec<Vec3>,
    pub half_width_m: Vec<f64>,
    pub length_m: f64,
}

/// The validated walkable surface and street graph.
///
/// `PartialEq` (all fields already are) so it can sit behind an `Arc` inside a
/// `#[derive(PartialEq)]` [`crate::EngineConfig`]; not `Eq`, because the node
/// coordinates are `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct NavData {
    grid: NavGrid,
    bitset: Vec<u8>,
    nodes: Vec<[f64; 2]>,
    endpoint_nodes: usize,
    adjacency: Vec<Vec<Edge>>,
    places: Vec<Place>,
    sites: Vec<Site>,
    doors: Vec<Door>,
    resident_places: ResidentPlaces,
    cleared_props: Vec<String>,
    place_by_name: HashMap<String, usize>,
    door_by_building: HashMap<String, usize>,
    forecourt: usize,
    /// Derived from `nodes` alone, so two `NavData` built from the same graph
    /// still compare equal.
    node_index: Option<NodeIndex>,
    /// Derived lazily from this immutable graph; clones share the tables.
    distance_cache: DistanceCache,
    /// Found as they are asked for, and shared by clones too.
    dead_ends: DeadEnds,
    /// The authored rooms, empty until [`NavData::with_rooms`].
    rooms: Rooms,
    /// How many nodes came from the bake; the rooms layer's follow them.
    baked: usize,
    /// The real height of each layered node, indexed from `baked`.
    layer_y: Vec<f64>,
    /// The lines of the walls between the terraces; none in the level city.
    walls: &'static [Vec<[f64; 2]>],
}

/// One lazily built distance table per destination node. The undirected graph
/// lets a Dijkstra sweep FROM the destination answer every distance TO it.
/// f32 is ample for spoken estimates and halves the full-city bound to ~60 MiB;
/// only queried destinations allocate a row (shared home nodes share a row).
#[derive(Clone)]
struct DistanceCache(Arc<[OnceLock<Box<[f32]>>]>);

impl DistanceCache {
    /// Empty tables for a graph of `nodes` nodes.
    fn new(nodes: usize) -> Self {
        Self((0..nodes).map(|_| OnceLock::new()).collect())
    }
}

impl std::fmt::Debug for DistanceCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DistanceCache")
            .field(
                "filled_rows",
                &self.0.iter().filter(|row| row.get().is_some()).count(),
            )
            .finish()
    }
}

impl PartialEq for DistanceCache {
    fn eq(&self, _other: &Self) -> bool {
        // Cache warmth is not world state. NavData compares the graph itself;
        // any equal graph derives the same tables, regardless of query order.
        true
    }
}

/// Where [`NavData::street_connector`] found no way to the streets, as the bits of each place.
/// The streets never change, so whoever stands there gets the same answer every time. They
/// ask every few seconds all day long, and it is the longest search there is, for all of them
/// fail (`features/implemented/jamnare_bildrutor.md`).
#[derive(Debug, Clone, Default)]
struct DeadEnds(Arc<Mutex<BTreeSet<[u64; 3]>>>);

impl DeadEnds {
    fn places(&self) -> std::sync::MutexGuard<'_, BTreeSet<[u64; 3]>> {
        self.0.lock().expect("nothing fails while it is held")
    }
}

impl PartialEq for DeadEnds {
    fn eq(&self, _other: &Self) -> bool {
        // What has been asked is no part of the city, as with the distances.
        true
    }
}

impl NavData {
    /// Parse and fully validate the baked graph JSON and its walkable bitset.
    pub fn from_parts(json: &str, bitset: &[u8]) -> Result<Self, NavError> {
        let doc: NavDoc = serde_json::from_str(json)
            .map_err(|error| NavError::new(format!("invalid navigation.json: {error}")))?;
        if doc.schema_version != 1 {
            return Err(NavError::new(format!(
                "unsupported navigation schema {}; expected 1",
                doc.schema_version
            )));
        }
        let grid = NavGrid {
            x0: doc.grid.x0,
            z0: doc.grid.z0,
            cell_m: doc.grid.cell_m,
            w: doc.grid.w,
            h: doc.grid.h,
            agent_radius_m: doc.grid.agent_radius_m,
        };
        if grid.cell_m <= 0.0 || grid.w == 0 || grid.h == 0 {
            return Err(NavError::new("navigation grid has no extent"));
        }
        if doc.grid.bitset_bits != grid.w * grid.h {
            return Err(NavError::new(format!(
                "bitset_bits {} does not match {}x{} grid",
                doc.grid.bitset_bits, grid.w, grid.h
            )));
        }
        let expected_bytes = (grid.w * grid.h).div_ceil(8);
        if bitset.len() != expected_bytes {
            return Err(NavError::new(format!(
                "navigation.bin is {} bytes; expected {} for a {}x{} grid",
                bitset.len(),
                expected_bytes,
                grid.w,
                grid.h
            )));
        }

        let n = doc.nodes.len();
        let check_node = |node: usize, what: &str| -> Result<(), NavError> {
            if node >= n {
                Err(NavError::new(format!(
                    "{what} refers to node {node} but there are only {n}"
                )))
            } else {
                Ok(())
            }
        };

        let mut adjacency: Vec<Vec<Edge>> = vec![Vec::new(); n];
        for &(a, b, half_width) in &doc.edges {
            check_node(a, "edge")?;
            check_node(b, "edge")?;
            let cost = distance(doc.nodes[a], doc.nodes[b]);
            adjacency[a].push(Edge {
                to: b,
                cost,
                half_width_m: half_width,
            });
            adjacency[b].push(Edge {
                to: a,
                cost,
                half_width_m: half_width,
            });
        }

        let mut place_by_name = HashMap::new();
        let mut places = Vec::with_capacity(doc.places.len());
        for p in doc.places {
            check_node(p.node, "place")?;
            place_by_name.insert(p.name.clone(), places.len());
            places.push(Place {
                name: p.name,
                node: p.node,
                kind: p.kind,
            });
        }

        let mut sites = Vec::with_capacity(doc.sites.len());
        for s in doc.sites {
            check_node(s.node, "site")?;
            sites.push(Site {
                id: s.id,
                name: s.name,
                node: s.node,
            });
        }

        let mut door_by_building = HashMap::new();
        let mut doors = Vec::with_capacity(doc.doors.len());
        for d in doc.doors {
            check_node(d.node, "door")?;
            door_by_building.insert(d.building.clone(), doors.len());
            doors.push(Door {
                building: d.building,
                edge: d.edge,
                node: d.node,
            });
        }

        check_node(doc.reference.forecourt, "reference.forecourt")?;

        let endpoint_nodes = doc.endpoint_nodes.unwrap_or(n);
        if endpoint_nodes == 0 || endpoint_nodes > n {
            return Err(NavError::new("invalid endpoint_nodes"));
        }
        // Subdivisions add usable lane vertices, not new snapping destinations
        // across neighbouring alleys. Existing authored endpoint semantics stay
        // tied to the original graph; exact connectors can use every vertex.
        let node_index = NodeIndex::build(&doc.nodes[..endpoint_nodes]);
        let nav = Self {
            grid,
            bitset: bitset.to_vec(),
            nodes: doc.nodes,
            endpoint_nodes,
            adjacency,
            places,
            sites,
            doors,
            resident_places: doc.resident_places,
            cleared_props: doc.cleared_props,
            place_by_name,
            door_by_building,
            forecourt: doc.reference.forecourt,
            node_index,
            distance_cache: DistanceCache::new(n),
            dead_ends: DeadEnds::default(),
            rooms: Rooms::default(),
            baked: n,
            layer_y: Vec::new(),
            walls: match doc.ground {
                Ground::Level => &[],
                Ground::Terraces => terrain::walls(),
            },
        };
        nav.resident_places.validate(&nav)?;
        Ok(nav)
    }

    /// Append the rooms layer (`rooms.json`, see [`crate::rooms`]) after every
    /// baked node, joined to the streets at each of its nodes on the walk
    /// plane: a stair's foot, or a post in the street. Endpoint snapping never
    /// returns a layered node; only [`NavData::on_layer`] does. Edges cost
    /// their 3D length, which keeps the planar A* heuristic admissible, and are
    /// `agent_radius_m` wide, so [`NavData::offset_route`] gives layered
    /// vertices no lane.
    pub fn with_rooms(mut self, json: &str) -> Result<Self, NavError> {
        if !self.rooms.nodes.is_empty() {
            return Err(NavError::new("the rooms layer is already attached"));
        }
        let rooms = Rooms::parse(json).map_err(NavError::new)?;
        let baked = self.baked;
        let mut pairs: Vec<(usize, usize)> = rooms
            .edges
            .iter()
            .map(|&(a, b)| (baked + a, baked + b))
            .collect();
        let links: Vec<Option<usize>> = rooms
            .nodes
            .iter()
            .map(|node| (!off_plane(node.at)).then(|| self.street_link(node.at)).flatten())
            .collect();
        for (i, node) in rooms.nodes.iter().enumerate() {
            match links[i] {
                Some(link) => pairs.push((baked + i, link)),
                None if off_plane(node.at) || self.is_led_out(&rooms, &links, i) => {}
                None => {
                    return Err(NavError::new(format!(
                        "the rooms layer's node {} has no walkable link to a street node within {FOOT_LINK_M} m",
                        node.id
                    )));
                }
            }
        }

        let half_width_m = self.grid.agent_radius_m;
        for node in &rooms.nodes {
            self.nodes.push([node.at.x, node.at.z]);
            self.layer_y.push(node.at.y);
            self.adjacency.push(Vec::new());
        }
        for (a, b) in pairs {
            let cost = self.node_point(a).distance(self.node_point(b));
            self.adjacency[a].push(Edge {
                to: b,
                cost,
                half_width_m,
            });
            self.adjacency[b].push(Edge {
                to: a,
                cost,
                half_width_m,
            });
        }
        self.distance_cache = DistanceCache::new(self.nodes.len());
        self.dead_ends = DeadEnds::default();
        self.rooms = rooms;
        Ok(self)
    }

    /// The nearest street node within [`FOOT_LINK_M`] that a straight walk
    /// over clear ground joins to `at`.
    fn street_link(&self, at: Vec3) -> Option<usize> {
        let mut candidates: Vec<(f64, usize)> = (0..self.baked)
            .map(|node| (at.distance(self.node_point(node)), node))
            .filter(|&(distance, _)| distance <= FOOT_LINK_M)
            .collect();
        candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        candidates
            .into_iter()
            .map(|(_, node)| node)
            .find(|&node| self.segment_walkable_exact(at, self.node_point(node)))
    }

    /// Whether the rooms layer has a way over clear ground from its node `from`, on the
    /// walk plane, to another that has a street in sight. So it is in a large room
    /// that the streets do not go into, as the public room of the Hungry Ox.
    fn is_led_out(&self, rooms: &Rooms, links: &[Option<usize>], from: usize) -> bool {
        let at = |node: usize| rooms.nodes[node].at;
        let (mut seen, mut next) = (BTreeSet::from([from]), vec![from]);
        while let Some(here) = next.pop() {
            if links[here].is_some() {
                return true;
            }
            for &(a, b) in &rooms.edges {
                let there = match here {
                    _ if here == a => b,
                    _ if here == b => a,
                    _ => continue,
                };
                let is_level = !off_plane(at(there)) && self.segment_walkable_exact(at(here), at(there));
                if is_level && seen.insert(there) {
                    next.push(there);
                }
            }
        }
        false
    }

    /// Whether a walk that set out from `start`, in the street, would step from
    /// `node` to `to` down off the rooms layer again. No search takes such a
    /// step: a building with two stairs is nobody's shortcut, so a walk with
    /// both its ends in the street keeps to the streets, and only one that
    /// begins upstairs may come down whichever stair it likes.
    fn cuts_through(&self, start: usize, node: usize, to: usize) -> bool {
        start < self.baked && node >= self.baked && to < self.baked
    }

    pub fn grid(&self) -> NavGrid {
        self.grid
    }

    /// Every node, the rooms layer's included.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// The nodes that came from the bake: the street graph without the rooms
    /// layer, which follows them.
    pub fn baked_node_count(&self) -> usize {
        self.baked
    }

    /// The authored rooms; empty unless loaded [`NavData::with_rooms`].
    pub fn rooms(&self) -> &Rooms {
        &self.rooms
    }

    /// The world XZ of a node.
    pub fn node_xz(&self, node: usize) -> [f64; 2] {
        self.nodes[node]
    }

    /// The node's position as a [`Vec3`]: on the walk plane, or at its real
    /// height for a node of the rooms layer.
    pub fn node_point(&self, node: usize) -> Vec3 {
        let [x, z] = self.nodes[node];
        let y = if node < self.baked {
            WALK_Y
        } else {
            self.layer_y[node - self.baked]
        };
        Vec3::new(x, y, z)
    }

    /// The layered node a body at `p` stands on, if it is up on the rooms
    /// layer at all: `None` without rooms, otherwise [`Rooms::layer_node`]'s
    /// answer as a node of this graph.
    pub fn on_layer(&self, p: Vec3) -> Option<usize> {
        self.on_layer_avoiding(p, &[])
    }

    /// [`NavData::on_layer`], passing over every node in `avoid`: where a
    /// walker turned back at a locked door snaps to leave from, when they
    /// stand nearer the door's node than any other.
    pub fn on_layer_avoiding(&self, p: Vec3, avoid: &[usize]) -> Option<usize> {
        self.rooms
            .layer_node(p, |i| avoid.contains(&(self.baked + i)))
            .map(|i| self.baked + i)
    }

    /// The point on the rooms layer's surface nearest `p`, among those within
    /// `within_m` of `near` and in `space` (`None` is the street): `p`
    /// projected onto each edge with a layered end, the links to the street
    /// included. `None` without rooms, or when no edge has such a point.
    pub fn nearest_layer_point(
        &self,
        p: Vec3,
        near: Vec3,
        within_m: f64,
        space: Option<usize>,
    ) -> Option<Vec3> {
        let mut best: Option<(f64, Vec3)> = None;
        for a in self.baked..self.nodes.len() {
            for edge in &self.adjacency[a] {
                let (from, to) = (self.node_point(a), self.node_point(edge.to));
                let along = to - from;
                let t = ((p - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
                let point = from + along * t;
                let distance = p.distance(point);
                if point.distance(near) <= within_m
                    && best.is_none_or(|(nearest, _)| distance < nearest)
                    && self.rooms.space_of(point) == space
                {
                    best = Some((distance, point));
                }
            }
        }
        best.map(|(_, point)| point)
    }

    pub fn places(&self) -> &[Place] {
        &self.places
    }

    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    pub fn doors(&self) -> &[Door] {
        &self.doors
    }

    pub fn resident_places(&self) -> &ResidentPlaces {
        &self.resident_places
    }

    /// The barrels, crates, sacks and firewood beside the doors that would leave people no way
    /// past them in this city, by the names that the game gives them. It does not put them out.
    pub fn cleared_props(&self) -> &[String] {
        &self.cleared_props
    }

    pub fn adjacency(&self) -> &[Vec<Edge>] {
        &self.adjacency
    }

    pub fn place(&self, name: &str) -> Option<&Place> {
        self.place_by_name.get(name).map(|&i| &self.places[i])
    }

    pub fn door(&self, building: &str) -> Option<&Door> {
        self.door_by_building.get(building).map(|&i| &self.doors[i])
    }

    /// The reference start for reachability — the cathedral forecourt.
    pub fn forecourt(&self) -> usize {
        self.forecourt
    }

    /// Is this world point on walkable ground? A single bitset lookup.
    pub fn is_walkable(&self, x: f64, z: f64) -> bool {
        match self.grid.cell(x, z) {
            Some((row, col)) => self.cell_walkable(row, col),
            None => false,
        }
    }

    fn cell_walkable(&self, row: usize, col: usize) -> bool {
        let idx = row * self.grid.w + col;
        // Row-major, MSB-first within each byte — matches numpy `packbits`.
        (self.bitset[idx >> 3] >> (7 - (idx & 7))) & 1 == 1
    }

    /// The graph node nearest a world point, by straight-line distance.
    ///
    /// Answered through the uniform-grid [`NodeIndex`] the movement layer was
    /// owed: `route_between` snaps both its endpoints this way, and a sweep of
    /// all ~4,000 nodes twice per route was a real share of the burst every
    /// office crossing sets off (the whole enrolled cast re-routes at a bell).
    /// The index falls back to the sweep for a point outside the node bounding
    /// box, or for a graph the index cannot be built over.
    ///
    /// Both paths answer with the *same* node, ties included: the winner is the
    /// smallest `(distance², index)` pair, which is exactly what a sweep in
    /// index order with a strict `<` picks.
    pub fn nearest_node(&self, x: f64, z: f64) -> Option<usize> {
        // From the nave of the Lanthorn any other lies across a wall.
        if let Some(door) = self.nave_door(Vec3::new(x, WALK_Y, z)) {
            return Some(door);
        }
        if let Some(index) = &self.node_index
            && let Some(node) = index.nearest(&self.nodes, x, z)
        {
            return Some(node);
        }
        self.nearest_node_by_sweep(x, z)
    }

    fn nearest_node_by_sweep(&self, x: f64, z: f64) -> Option<usize> {
        let mut best = None;
        let mut best_d2 = f64::INFINITY;
        for (i, &[nx, nz]) in self.nodes.iter().take(self.endpoint_nodes).enumerate() {
            let d2 = (nx - x) * (nx - x) + (nz - z) * (nz - z);
            if d2 < best_d2 {
                best_d2 = d2;
                best = Some(i);
            }
        }
        best
    }

    /// Shortest-path distance from `start` to every node it can reach. `None`
    /// marks the unreachable ones. One Dijkstra sweep answers a whole batch of
    /// reachability questions (every place, every door) at once.
    pub fn distances_from(&self, start: usize) -> Vec<Option<f64>> {
        let reach = self.reach(start).into_iter();
        reach.map(|m| m.is_finite().then_some(m)).collect()
    }

    /// Approximate street distance for prompt estimates. The first query for
    /// `goal` computes its table; subsequent origins and other NPCs just index
    /// it. Movement still uses the exact route and its f64 length.
    /// A new graph owns fresh tables, and invalid/unreachable nodes return None.
    pub fn cached_distance_m(&self, start: usize, goal: usize) -> Option<f64> {
        if start >= self.nodes.len() {
            return None;
        }
        let row = self.distance_cache.0.get(goal)?.get_or_init(|| {
            let reach = self.reach(goal).into_iter();
            reach.map(|m| m as f32).collect()
        });
        let distance = row[start];
        distance.is_finite().then_some(f64::from(distance))
    }

    /// Can you get from `start` to `goal` at all?
    pub fn reachable(&self, start: usize, goal: usize) -> bool {
        self.route_nodes(start, goal).is_some()
    }

    /// A* over the street graph between two nodes.
    pub fn route_nodes(&self, start: usize, goal: usize) -> Option<Route> {
        self.route_nodes_avoiding(start, goal, &[])
    }

    /// [`route_nodes`], never expanding through any node in `avoid` — the
    /// "take Cinder Row instead" route around an occupied one-person choke
    /// (`features/implemented/movement/02_navigation.md` §5). `None` when every way there
    /// leads through an avoided node (or the start or goal *is* one).
    ///
    /// [`route_nodes`]: NavData::route_nodes
    pub fn route_nodes_avoiding(
        &self,
        start: usize,
        goal: usize,
        avoid: &[usize],
    ) -> Option<Route> {
        self.search(start, goal, avoid, f64::INFINITY)
    }

    /// [`route_nodes`], given up as soon as every way left is longer than `limit_m`. A goal
    /// that is farther off as the crow flies costs next to nothing.
    ///
    /// [`route_nodes`]: NavData::route_nodes
    pub fn route_nodes_within(&self, start: usize, goal: usize, limit_m: f64) -> Option<Route> {
        // The sum over a route can come out a hair longer than it did on the way there.
        let route = self.search(start, goal, &[], limit_m + 1e-6)?;
        (route.length_m <= limit_m).then_some(route)
    }

    fn search(&self, start: usize, goal: usize, avoid: &[usize], limit_m: f64) -> Option<Route> {
        if start >= self.nodes.len() || goal >= self.nodes.len() {
            return None;
        }
        if avoid.contains(&goal) || avoid.contains(&start) {
            return None;
        }
        if start == goal {
            return Some(self.route_from_nodes(vec![start]));
        }
        let goal_xz = self.nodes[goal];
        let heuristic = |node: usize| distance(self.nodes[node], goal_xz);

        // The working set is reused across searches rather than freshly
        // allocated and filled: two `Vec`s the length of the node set is 64 KB
        // of malloc and memset before A* expands a single edge, and the whole
        // enrolled cast re-routes together whenever the office bell changes
        // which leg of their round they are on. A generation stamp stands in
        // for the refill — an entry not stamped with *this* search's number
        // reads as infinity — so a route costs only the nodes it touches.
        let mut opened = 0;
        let route = ASTAR_SCRATCH.with_borrow_mut(|scratch| {
            let generation = scratch.begin(self.nodes.len());
            scratch.nodes[start] = Reached { g: 0.0, came: u32::MAX, stamp: generation };
            scratch.heap.push(HeapEntry {
                cost: heuristic(start),
                node: start,
            });
            while let Some(HeapEntry { cost, node }) = scratch.heap.pop() {
                opened += 1;
                // No way through any node that is left is shorter than this.
                if cost > limit_m {
                    return None;
                }
                if node == goal {
                    let mut path = vec![goal];
                    let mut cur = goal;
                    while cur != start {
                        cur = scratch.nodes[cur].came as usize;
                        path.push(cur);
                    }
                    path.reverse();
                    return Some(self.route_from_nodes(path));
                }
                let base = scratch.nodes[node].g;
                for edge in &self.adjacency[node] {
                    if avoid.contains(&edge.to) || self.cuts_through(start, node, edge.to) {
                        continue;
                    }
                    let tentative = base + edge.cost;
                    let reached = &mut scratch.nodes[edge.to];
                    let known = if reached.stamp == generation {
                        reached.g
                    } else {
                        f64::INFINITY
                    };
                    if tentative < known {
                        let came = node as u32;
                        *reached = Reached { g: tentative, came, stamp: generation };
                        scratch.heap.push(HeapEntry {
                            cost: tentative + heuristic(edge.to),
                            node: edge.to,
                        });
                    }
                }
            }
            None
        });
        work::count(|work| {
            work.routes += 1;
            work.nodes += opened;
        });
        route
    }

    /// Route between two world points, snapping each to the layered node it
    /// stands on ([`NavData::on_layer`]) or else the nearest street node.
    pub fn route_between(&self, from: Vec3, to: Vec3) -> Option<Route> {
        let start = self
            .on_layer(from)
            .or_else(|| self.nearest_node(from.x, from.z))?;
        self.route_from_node(start, to)
    }

    /// [`NavData::route_between`] from the node `start`, with `to` snapped
    /// as it snaps it.
    pub fn route_from_node(&self, start: usize, to: Vec3) -> Option<Route> {
        let goal = self
            .on_layer(to)
            .or_else(|| self.nearest_node(to.x, to.z))?;
        self.route_nodes(start, goal)
    }

    /// The bitset only describes the walk plane, so a stretch with an end up on
    /// the rooms layer is the layer's authored edge and passes; every other
    /// stretch is swept exactly.
    fn segment_passable(&self, a: Vec3, b: Vec3) -> bool {
        off_plane(a) || off_plane(b) || self.segment_walkable_exact(a, b)
    }

    /// The traversed edge's corridor half-width between two adjacent nodes —
    /// tighter than [`Route::half_width_m`]'s per-node "widest corridor meeting
    /// it", which overstates the squeeze at an alley mouth. Falls back to the
    /// graph's 0.6 m minimum for a non-adjacent pair.
    fn segment_half_width(&self, a: usize, b: usize) -> f64 {
        self.adjacency[a]
            .iter()
            .find(|edge| edge.to == b)
            .map_or(0.6, |edge| edge.half_width_m)
    }

    /// The route's polyline, shifted sideways into a walking lane (M7:
    /// "lane offsets, or you get a conga line" — 02_navigation.md §5).
    ///
    /// `lane` is a signed fraction of the usable corridor: positive is the
    /// walker's **right** (so two streams meeting pass right shoulder to right
    /// shoulder), and the usable corridor at each vertex is the *traversed*
    /// segments' half-width minus the agent radius — nothing in a 1.2 m alley,
    /// a couple of metres on the Cut. Every shifted vertex *and the whole
    /// stretch between two of them* is validated against the walkable bitset
    /// (halving the shift until it lands on ground), so the lane can never put a
    /// body inside a wall. The final vertex is left exact: arrival semantics
    /// (the curb, the doorstep) stay point-precise.
    pub fn offset_route(&self, route: &Route, lane: f64) -> Vec<Vec3> {
        let points = &route.points;
        let n = points.len();
        if n < 2 || lane == 0.0 {
            return if points.windows(2).all(|p| self.segment_passable(p[0], p[1])) {
                points.clone()
            } else {
                Vec::new()
            };
        }
        // Per-segment corridor half-widths, from the traversed edges.
        let seg_hw: Vec<f64> = (0..n - 1)
            .map(|i| match (route.nodes.get(i), route.nodes.get(i + 1)) {
                (Some(&a), Some(&b)) => self.segment_half_width(a, b),
                _ => 0.6,
            })
            .collect();

        // Each vertex's sideways displacement, held apart from the vertex itself
        // so the segment sweep below can back one off without having to work out
        // afresh which way it was shifted.
        let mut shift: Vec<Vec3> = Vec::with_capacity(n);
        for i in 0..n {
            if i == n - 1 {
                shift.push(Vec3::ZERO);
                break;
            }
            // Averaged travel direction at the vertex (miter), in XZ.
            let dir_out = planar_dir(points[i], points[i + 1]);
            let dir = if i == 0 {
                dir_out
            } else {
                match (planar_dir(points[i - 1], points[i]), dir_out) {
                    (Some(dir_in), Some(out)) => {
                        let sum = dir_in + out;
                        // A U-turn's miter is degenerate; keep the outgoing leg.
                        if sum.length() < 1e-6 {
                            Some(out)
                        } else {
                            Some(sum.normalize())
                        }
                    }
                    (dir_in, out) => out.or(dir_in),
                }
            };
            let Some(dir) = dir else {
                shift.push(Vec3::ZERO);
                continue;
            };
            // Right of travel: yaw 0 faces -Z, and looking down -Z with +Y up,
            // right is +X — i.e. `dir × up`.
            let right = Vec3::new(-dir.z, 0.0, dir.x);
            let hw = if i == 0 {
                seg_hw[0]
            } else {
                seg_hw[i - 1].min(seg_hw[i])
            };
            let usable = (hw - self.grid.agent_radius_m).max(0.0);
            let mut offset = lane.clamp(-1.0, 1.0) * usable;
            // Halve the shift until it lands on walkable ground; give up on the
            // centreline vertex, which is on the graph and always walkable.
            let mut accepted = Vec3::ZERO;
            for _ in 0..3 {
                let candidate = right * offset;
                if self.segment_walkable_exact(points[i], points[i] + candidate) {
                    accepted = candidate;
                    break;
                }
                offset *= 0.5;
            }
            shift.push(accepted);
        }

        // Two validated ends say nothing about the stretch between them. A graph
        // edge can run tens of metres while its `half_width_m` describes only its
        // widest part, so a corridor that pinches in the middle takes the whole
        // shifted segment through a building while both vertices sit happily on
        // paving. Walk each segment across the bitset and back both its ends off
        // until it clears: the centreline is on the graph, so the retreat always
        // has ground to land on.
        let give_up_m = self.grid.cell_m * 0.5;
        for _ in 0..LANE_BACKOFF_PASSES {
            let mut settled = true;
            for i in 0..n - 1 {
                if shift[i] == Vec3::ZERO && shift[i + 1] == Vec3::ZERO {
                    continue; // already the centreline; there is nowhere left to go
                }
                if self.segment_walkable_exact(points[i] + shift[i], points[i + 1] + shift[i + 1]) {
                    continue;
                }
                // Both ends give ground, so a pinch in a long leg costs the lane
                // only around itself instead of flattening the whole route.
                settled = false;
                shift[i] = back_off(shift[i], give_up_m);
                shift[i + 1] = back_off(shift[i + 1], give_up_m);
            }
            if settled {
                break;
            }
        }

        let shifted: Vec<_> = (0..n).map(|i| points[i] + shift[i]).collect();
        if shifted
            .windows(2)
            .all(|p| self.segment_passable(p[0], p[1]))
        {
            shifted
        } else if points.windows(2).all(|p| self.segment_passable(p[0], p[1])) {
            points.clone()
        } else {
            // Legacy/custom assets can contain a blocked centreline. Failure
            // is a failed route, never permission to fall through a corner.
            Vec::new()
        }
    }

    /// Legacy sampled predicate for other movers' drifts. A corner graze can
    /// hide between these samples; humanoid routes and actual movement instead
    /// use `segment_walkable_exact`.
    pub(crate) fn segment_walkable(&self, a: Vec3, b: Vec3) -> bool {
        let span = Vec3::new(b.x - a.x, 0.0, b.z - a.z);
        let length = span.length();
        if length < 1e-9 {
            return self.is_walkable(a.x, a.z);
        }
        let steps = (length / self.grid.cell_m).ceil() as usize;
        (0..=steps).all(|s| {
            let t = s as f64 / steps as f64;
            self.is_walkable(a.x + span.x * t, a.z + span.z * t)
        })
    }

    fn route_from_nodes(&self, nodes: Vec<usize>) -> Route {
        let points: Vec<Vec3> = nodes.iter().map(|&n| self.node_point(n)).collect();
        let mut half_width_m = Vec::with_capacity(nodes.len());
        let mut length_m = 0.0;
        for (i, &node) in nodes.iter().enumerate() {
            // half-width at a node is the widest corridor meeting it
            let hw = self.adjacency[node]
                .iter()
                .map(|e| e.half_width_m)
                .fold(0.6_f64, f64::max);
            half_width_m.push(hw);
            if i > 0 {
                length_m += distance(self.nodes[nodes[i - 1]], self.nodes[node]);
            }
        }
        Route {
            nodes,
            points,
            half_width_m,
            length_m,
        }
    }
}

/// Parse only the building → door-edge map from the baked graph, without the
/// bitset. The city renderer uses this so the visible door (`add_facade_openings`)
/// is drawn on the same polygon edge the sim walks to — a building absent from
/// the map has no reachable door and gets none (02_navigation.md §1).
pub fn door_edges_from_json(json: &str) -> Result<HashMap<String, usize>, NavError> {
    #[derive(Deserialize)]
    struct DoorsOnly {
        doors: Vec<DoorDoc>,
    }
    let doc: DoorsOnly = serde_json::from_str(json)
        .map_err(|error| NavError::new(format!("invalid navigation.json: {error}")))?;
    Ok(doc
        .doors
        .into_iter()
        .map(|d| (d.building, d.edge))
        .collect())
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dz = a[1] - b[1];
    (dx * dx + dz * dz).sqrt()
}

/// Halve a lane shift, or surrender it entirely once halving it again could no
/// longer change which grid cell the body stands in — a shift that small is not
/// a lane, and pretending otherwise would only cost more passes.
fn back_off(shift: Vec3, give_up_m: f64) -> Vec3 {
    let halved = shift * 0.5;
    if halved.length() < give_up_m {
        Vec3::ZERO
    } else {
        halved
    }
}

/// Unit direction `from` → `to` on the walk plane, or `None` for coincident
/// points.
fn planar_dir(from: Vec3, to: Vec3) -> Option<Vec3> {
    let d = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let length = d.length();
    if length < 1e-9 {
        None
    } else {
        Some(d / length)
    }
}

// --------------------------------------------------------------------------- //
// The A* working set, reused between searches
// --------------------------------------------------------------------------- //
thread_local! {
    /// One working set per thread. The sim is pumped from a single thread, so
    /// in the game this is one allocation for the whole run; a test harness
    /// that routes from several threads simply gets one each.
    static ASTAR_SCRATCH: RefCell<AStarScratch> = RefCell::new(AStarScratch::new());
}

/// Reusable working set for [`NavData::route_nodes_avoiding`], kept
/// current by a generation stamp instead of being refilled.
struct AStarScratch {
    nodes: Vec<Reached>,
    generation: u32,
    heap: BinaryHeap<HeapEntry>,
}

/// What a search knows of one node. Together, because a search goes from node to node all over
/// the city and asks for all of it at each.
#[derive(Clone, Copy)]
struct Reached {
    g: f64,
    came: u32,
    /// Which search last wrote this. Anything not equal
    /// to the current generation has not been reached by *this* search.
    stamp: u32,
}

impl AStarScratch {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            generation: 0,
            heap: BinaryHeap::new(),
        }
    }

    /// Ready the buffers for a search over `nodes` nodes and hand back the
    /// stamp that identifies it. The heap is emptied here rather than on the
    /// way out, because a search that finds its goal returns from the middle of
    /// the loop and leaves the rest of the frontier behind it.
    fn begin(&mut self, nodes: usize) -> u32 {
        let unreached = Reached { g: f64::INFINITY, came: u32::MAX, stamp: 0 };
        if self.nodes.len() != nodes {
            self.nodes = vec![unreached; nodes];
            self.generation = 0;
        }
        self.heap.clear();
        // Generation 0 is "written by no search", so wrapping past it has to
        // clear the stamps that would otherwise read as current.
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.nodes.fill(unreached);
            self.generation = 1;
        }
        self.generation
    }
}

// --------------------------------------------------------------------------- //
// The node index behind `nearest_node`
// --------------------------------------------------------------------------- //
/// A uniform grid over the graph's nodes, in compressed-row form: the cells in
/// `starts` window into `members`, which holds node indices.
///
/// Deliberately its own grid and not [`NavGrid`]: the walkable bitset is a
/// 0.25 m raster of the whole city (millions of cells), where this wants a few
/// hundred buckets of ~8 nodes each.
#[derive(Debug, Clone, PartialEq)]
struct NodeIndex {
    x0: f64,
    z0: f64,
    cell_m: f64,
    cols: usize,
    rows: usize,
    starts: Vec<u32>,
    members: Vec<u32>,
}

impl NodeIndex {
    /// `None` for a graph the ring search below could not answer over: no
    /// nodes at all, or a coordinate that is not finite (where the "everything
    /// unscanned is at least this far away" bound stops meaning anything).
    fn build(points: &[[f64; 2]]) -> Option<Self> {
        if points.is_empty() || points.len() > u32::MAX as usize {
            return None;
        }
        let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY);
        for &[x, z] in points {
            if !x.is_finite() || !z.is_finite() {
                return None;
            }
            x0 = x0.min(x);
            x1 = x1.max(x);
            z0 = z0.min(z);
            z1 = z1.max(z);
        }
        // About one node a cell: the ring search then reads a couple of dozen
        // candidates for a query anywhere in the city, and the table itself is
        // the same order of size as the node array.
        let span = (x1 - x0).max(z1 - z0).max(1.0);
        let cell_m = (span / (points.len() as f64).sqrt()).max(1.0);
        let cols = ((x1 - x0) / cell_m).floor() as usize + 1;
        let rows = ((z1 - z0) / cell_m).floor() as usize + 1;
        if cols == 0 || rows == 0 || cols.checked_mul(rows).is_none() {
            return None;
        }

        let cell_of = |x: f64, z: f64| -> usize {
            let col = (((x - x0) / cell_m).floor() as usize).min(cols - 1);
            let row = (((z - z0) / cell_m).floor() as usize).min(rows - 1);
            row * cols + col
        };
        let mut starts = vec![0u32; cols * rows + 1];
        for &[x, z] in points {
            starts[cell_of(x, z) + 1] += 1;
        }
        for cell in 1..starts.len() {
            starts[cell] += starts[cell - 1];
        }
        let mut cursor = starts.clone();
        let mut members = vec![0u32; points.len()];
        for (node, &[x, z]) in points.iter().enumerate() {
            let cell = cell_of(x, z);
            members[cursor[cell] as usize] = node as u32;
            cursor[cell] += 1;
        }
        Some(Self {
            x0,
            z0,
            cell_m,
            cols,
            rows,
            starts,
            members,
        })
    }

    /// The nearest node to `(x, z)`, or `None` when the point lies outside the
    /// indexed box and the caller must sweep instead.
    ///
    /// Rings of cells are scanned outward from the query's own cell. Having
    /// scanned every cell within `ring` cells, nothing left can be closer than
    /// `ring * cell_m` — the query point sits inside its own cell, so each of
    /// the block's four sides is at least that far off — and the search stops
    /// as soon as the best hit is *strictly* inside that bound, which also
    /// rules out an unscanned node tying with it.
    fn nearest(&self, points: &[[f64; 2]], x: f64, z: f64) -> Option<usize> {
        if !x.is_finite() || !z.is_finite() {
            return None;
        }
        let col = (x - self.x0) / self.cell_m;
        let row = (z - self.z0) / self.cell_m;
        if !(col >= 0.0 && row >= 0.0) {
            return None;
        }
        let (col, row) = (col.floor() as usize, row.floor() as usize);
        if col >= self.cols || row >= self.rows {
            return None;
        }

        let mut best: Option<(f64, usize)> = None;
        let visit = |cell_row: usize, cell_col: usize, best: &mut Option<(f64, usize)>| {
            let cell = cell_row * self.cols + cell_col;
            for &member in &self.members[self.starts[cell] as usize..self.starts[cell + 1] as usize]
            {
                let node = member as usize;
                let [nx, nz] = points[node];
                let d2 = (nx - x) * (nx - x) + (nz - z) * (nz - z);
                // Smallest `(d², index)` — the pair a sweep in index order with
                // a strict `<` settles on.
                let better = match *best {
                    None => true,
                    Some((best_d2, best_node)) => {
                        d2 < best_d2 || (d2 == best_d2 && node < best_node)
                    }
                };
                if better {
                    *best = Some((d2, node));
                }
            }
        };

        for ring in 0..=self.cols.max(self.rows) {
            let low_col = col.saturating_sub(ring);
            let high_col = (col + ring).min(self.cols - 1);
            let low_row = row.saturating_sub(ring);
            let high_row = (row + ring).min(self.rows - 1);
            if ring == 0 {
                visit(row, col, &mut best);
            } else {
                // The ring's two full rows (each present only when it is on the
                // grid at all), then its two columns over the rows between them.
                if row >= ring {
                    for cell_col in low_col..=high_col {
                        visit(low_row, cell_col, &mut best);
                    }
                }
                if row + ring < self.rows {
                    for cell_col in low_col..=high_col {
                        visit(high_row, cell_col, &mut best);
                    }
                }
                let inner_low = (row + 1).saturating_sub(ring);
                let inner_high = (row + ring - 1).min(self.rows - 1);
                for cell_row in inner_low..=inner_high {
                    if col >= ring {
                        visit(cell_row, low_col, &mut best);
                    }
                    if col + ring < self.cols {
                        visit(cell_row, high_col, &mut best);
                    }
                }
            }
            if let Some((best_d2, _)) = best {
                // Shaved by a hair before it is believed. The "nothing left is
                // closer than `ring * cell_m`" argument is exact arithmetic,
                // but the cell a node was filed under and the cell the query
                // lands in are both a rounded `floor(quotient)`, which can put
                // a node a couple of hundred attometres inside the bound. A
                // relative shave a million times that is still far too small to
                // cost a ring in practice, and it makes the disagreement with
                // the sweep impossible rather than merely improbable — the
                // sweep is what walkers' streets are chosen by.
                let covered = ring as f64 * self.cell_m * (1.0 - 1e-9);
                if best_d2 < covered * covered {
                    break;
                }
            }
        }
        best.map(|(_, node)| node)
    }
}

/// Min-heap entry for Dijkstra / A* — ordered by ascending cost.
struct HeapEntry {
    cost: f64,
    node: usize,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}
impl Eq for HeapEntry {}
impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Reversed so `BinaryHeap` (a max-heap) pops the smallest cost first. No cost is
        // below nothing, and of such numbers the bits have the same order.
        let [this, that] = [self.cost, other.cost].map(f64::to_bits);
        that.cmp(&this).then_with(|| self.node.cmp(&other.node))
    }
}

#[cfg(test)]
mod navigation_tests;
#[cfg(test)]
#[path = "navigation_tests.rs"]
#[allow(clippy::duplicate_mod)] // the same tests in the other city
mod climbing_navigation_tests;
