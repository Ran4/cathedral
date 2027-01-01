//! The rooms layer (M5): a few authored floors, the spaces they enclose and
//! the doorways between them.
//!
//! `assets/world/rooms.json` is hand-authored, not baked.
//! [`NavData::with_rooms`] appends its nodes to the street graph with their
//! real heights, and links each one that stands on the walk plane to the
//! street: the foot of every stair, and any post in the street. A building may
//! have several stairs, but no walk from street to street goes through it.
//! Every doorway is off the walk plane, be it only a step up to a raised ground
//! floor, so the 2D bitset, the bake and every ground route never meet a door.
//! Parsing needs no nav, so the host builds the same buildings from the same
//! file.
//!
//! [`NavData::with_rooms`]: crate::nav::NavData::with_rooms

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    character::Presence,
    error::{ActionError, ActionErrorCode},
    ids::{ActorId, ItemId},
    math::Vec3,
    nav::{WALK_Y, off_plane},
    world::World,
};

/// The shipped layer.
pub const ROOMS_JSON: &str = include_str!("../../../assets/world/rooms.json");

/// How far from a body out in the open air of the layer (the stair and the
/// gallery) a layered node may be and still be the one it stands on: the
/// stair's whole flight is within this of one of its nodes. Inside a declared
/// room every point is on a floor of that room, however far its nearest node.
const LAYER_SNAP_M: f64 = 6.0;

/// How far either side of a doorway's wall [`Threshold::sides`] looks for the
/// two spaces it joins.
const SIDE_PROBE_M: f64 = 0.3;

/// How far a body may stand from the wall line and still be in the doorway.
const DOORWAY_DEPTH_M: f64 = 0.5;

/// How far from a doorway's midpoint a hand reaches its door.
pub const DOOR_REACH_M: f64 = 2.0;

/// A body within this of a floor's walking height stands on that floor.
pub const SAME_FLOOR_M: f64 = 1.0;

/// Two bodies on the layer, or a body and a node, this far apart in height
/// stand a storey apart: more than the stair rises within a hand's 4 m reach
/// along it (2.1 m), and less than the 3.15 m from the yard up to the gallery
/// over it, or from the shop floor up to the loft.
pub const STOREY_APART_M: f64 = 2.5;

/// How far across the floor from where one stands to use a piece of
/// furniture a hand still reaches into it.
pub const FURNITURE_REACH_M: f64 = 3.0;

/// A threshold's door. Saved as `"open"`, `"closed"` or `"locked"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoorState {
    Open,
    Closed,
    Locked,
}

/// What a hand can do to a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorOp {
    Open,
    Close,
    Lock,
    Unlock,
}

/// How a building that stands askew in the plan lies in it: its first corner
/// and the way along its front. What rooms.json writes `in` one counts x along
/// that front and z into the house from it. The heights are the plan's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub corner: [f64; 2],
    /// Of length one.
    pub along: [f64; 2],
}

impl Frame {
    /// A place of the house, in the plan.
    pub fn place(&self, own: Vec3) -> Vec3 {
        let ([cx, cz], [ax, az]) = (self.corner, self.along);
        Vec3::new(
            cx + ax * own.x - az * own.z,
            own.y,
            cz + az * own.x + ax * own.z,
        )
    }

    /// A place of the plan, as the house counts it.
    pub fn own(&self, place: Vec3) -> Vec3 {
        let (dx, dz) = (place.x - self.corner[0], place.z - self.corner[1]);
        let [ax, az] = self.along;
        Vec3::new(dx * ax + dz * az, place.y, dz * ax - dx * az)
    }
}

/// A declared room: a box running to its wall centrelines, along the axes of
/// the plan or of its house's [`Frame`]. A room with a corner in it is several
/// boxes of one id. Everything outside every space is street, the stair and
/// gallery included.
#[derive(Debug, Clone, PartialEq)]
pub struct Space {
    pub id: String,
    /// In the frame, where there is one.
    pub min: Vec3,
    pub max: Vec3,
    pub frame: Option<Frame>,
    /// Derived: the first box with this id, which stands for the whole room.
    pub room: usize,
}

impl Space {
    /// Whether `p`, a place of the plan, is in this box.
    pub fn holds(&self, p: Vec3) -> bool {
        inside(self.min, self.max, self.frame.map_or(p, |frame| frame.own(p)))
    }

    /// The box round it along the axes of the plan.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let Some(frame) = self.frame else {
            return (self.min, self.max);
        };
        let (min, max) = (self.min, self.max);
        [(min.x, min.z), (max.x, min.z), (max.x, max.z), (min.x, max.z)]
            .map(|(x, z)| frame.place(Vec3::new(x, min.y, z)))
            .into_iter()
            .fold((frame.place(min), frame.place(max)), |(low, high), at| {
                (low.min(at), high.max(at))
            })
    }
}

/// One walkable point of the layer, at body height (floor + [`WALK_Y`]).
#[derive(Debug, Clone, PartialEq)]
pub struct LayerNode {
    pub id: String,
    pub at: Vec3,
    /// Which way somebody looks who stands there to work or to sit down, as the yaw of a body.
    pub yaw: Option<f64>,
}

impl LayerNode {
    /// Whether it is up on the wall of the city, or on one of the stairs there
    /// (`scripts/wall/wall_nodes.py`).
    pub fn is_on_the_wall(&self) -> bool {
        self.id.contains("wall")
    }
}

/// A doorway between two spaces (or a space and the street).
#[derive(Debug, Clone, PartialEq)]
pub struct Threshold {
    pub id: String,
    /// What the player is told, e.g. "the gallery door".
    pub name: String,
    /// The node on the doorway's wall centreline, as an index into
    /// [`Rooms::nodes`]; its nav index is `baked_node_count() + node`.
    pub node: usize,
    /// The two jambs on the wall centreline, in world XZ.
    pub jambs: [[f64; 2]; 2],
    /// Derived: the threshold node's height less [`WALK_Y`].
    pub floor_y: f64,
    /// Derived: the space on each side of the wall (`None` is the street).
    pub between: [Option<usize>; 2],
    /// The key pattern that fits its lock, or `None` for a door without one.
    pub lock: Option<String>,
    /// The space whose side of the door has a bolt and no keyhole: a hand
    /// there locks and unlocks it with no key, so nobody is ever locked in.
    pub latch: Option<usize>,
    pub initial: DoorState,
    /// There is no door in it, only the opening: it stands open for good, and no
    /// hand does anything to it.
    pub gap: bool,
}

impl Threshold {
    /// The middle of the doorway, in world XZ.
    pub fn midpoint(&self) -> [f64; 2] {
        let [[ax, az], [bx, bz]] = self.jambs;
        [(ax + bx) * 0.5, (az + bz) * 0.5]
    }

    /// Whether a body at `p` stands in this doorway: between the jambs, within
    /// [`DOORWAY_DEPTH_M`] of the wall line, on this door's floor. Nobody can
    /// shut or lock a door on them.
    pub fn in_doorway(&self, p: Vec3) -> bool {
        let [[ax, az], [bx, bz]] = self.jambs;
        let (dx, dz) = (bx - ax, bz - az);
        let width = dx.hypot(dz);
        let along = ((p.x - ax) * dx + (p.z - az) * dz) / (width * width);
        let across = ((p.x - ax) * dz - (p.z - az) * dx).abs() / width;
        (0.0..=1.0).contains(&along)
            && across <= DOORWAY_DEPTH_M
            && (p.y - (self.floor_y + WALK_Y)).abs() < SAME_FLOOR_M
    }

    /// A probe a hand's breadth either side of the jamb line, at chest height
    /// above this door's floor: one point in each space it joins, in
    /// [`Threshold::between`]'s order.
    pub fn sides(&self) -> [Vec3; 2] {
        let [[ax, az], [bx, bz]] = self.jambs;
        let width = (bx - ax).hypot(bz - az);
        let (nx, nz) = (
            -(bz - az) / width * SIDE_PROBE_M,
            (bx - ax) / width * SIDE_PROBE_M,
        );
        let [mx, mz] = self.midpoint();
        let y = self.floor_y + 1.0;
        [
            Vec3::new(mx + nx, y, mz + nz),
            Vec3::new(mx - nx, y, mz - nz),
        ]
    }

    /// Whether `p` is on this door's floor and within `within_m` of the
    /// doorway's middle, across the ground: with [`DOOR_REACH_M`], whether a
    /// hand there reaches the door.
    pub fn is_near(&self, p: Vec3, within_m: f64) -> bool {
        let [mx, mz] = self.midpoint();
        (p.x - mx).hypot(p.z - mz) <= within_m
            && (p.y - (self.floor_y + WALK_Y)).abs() < SAME_FLOOR_M
    }
}

/// A piece of furniture things lie in: a shelf, a chest, a desk. What is in
/// it is world state ([`crate::things`]); this is only where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Furniture {
    pub id: String,
    /// What the player is told, e.g. "the shelf".
    pub name: String,
    /// Its box, which the host draws and collides, in its frame.
    pub min: Vec3,
    pub max: Vec3,
    pub frame: Option<Frame>,
    /// Where somebody stands to use it, at body height: reach is measured
    /// from here.
    pub at: Vec3,
    /// Derived: the space `at` is in.
    pub space: usize,
    /// The key pattern that fits its lock, or `None` for one without.
    pub lock: Option<String>,
}

/// A flat place in a room that one may lie down on, or set a thing on: a bed,
/// a table. Its box lies as its house does, and the top of it is the flat.
#[derive(Debug, Clone, PartialEq)]
pub struct Surface {
    pub id: String,
    /// What the player is told, e.g. "the bed".
    pub name: String,
    pub min: Vec3,
    pub max: Vec3,
    /// The rectangles of it that something else takes up, from corner to
    /// corner: what stands on a floor, or the room that a door needs.
    pub taken: Vec<[f64; 4]>,
    pub frame: Option<Frame>,
    /// Derived: the space that its middle is in.
    pub space: usize,
}

impl Surface {
    /// How far a body at `p` is from the edge of it, across the ground: none
    /// for one who stands on it.
    pub fn away(&self, p: Vec3) -> f64 {
        let own = self.frame.map_or(p, |frame| frame.own(p));
        let past = |v: f64, low: f64, high: f64| (low - v).max(v - high).max(0.0);
        past(own.x, self.min.x, self.max.x).hypot(past(own.z, self.min.z, self.max.z))
    }

    /// Whether a thing so wide, set down at `p`, lies well on it: most of it over
    /// the flat, and none of it where something else is.
    pub fn holds(&self, p: Vec3, breadth: f64) -> bool {
        let own = self.frame.map_or(p, |frame| frame.own(p));
        let inset = breadth * 0.6;
        let within = |v: f64, low: f64, high: f64| {
            // A thing wider than a shelf lies in the middle of it.
            let room = ((high - low) * 0.5 - inset).max(0.03);
            (v - (low + high) * 0.5).abs() <= room
        };
        let clear = |&[x0, z0, x1, z1]: &[f64; 4]| {
            let past = |v: f64, low: f64, high: f64| (low - v).max(v - high).max(0.0);
            past(own.x, x0, x1).hypot(past(own.z, z0, z1)) >= breadth * 0.8
        };
        breadth <= (self.max.x - self.min.x).min(self.max.z - self.min.z) * 0.75
            && within(own.x, self.min.x, self.max.x)
            && within(own.z, self.min.z, self.max.z)
            && self.taken.iter().all(clear)
    }
}

/// The parsed layer. Its nodes on the walk plane, each a stair's foot or a
/// post in the street, are the ones linked to the street graph.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rooms {
    pub nodes: Vec<LayerNode>,
    pub edges: Vec<(usize, usize)>,
    pub spaces: Vec<Space>,
    pub thresholds: Vec<Threshold>,
    pub furniture: Vec<Furniture>,
    pub surfaces: Vec<Surface>,
    /// The box around every space, however many buildings they are in: outside
    /// it, [`Rooms::space_of`] answers with one test.
    bounds: Option<(Vec3, Vec3)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomsDoc {
    schema_version: u32,
    #[serde(default)]
    frames: Vec<FrameDoc>,
    spaces: Vec<SpaceDoc>,
    nodes: Vec<NodeDoc>,
    edges: Vec<[String; 2]>,
    thresholds: Vec<ThresholdDoc>,
    #[serde(default)]
    furniture: Vec<FurnitureDoc>,
    #[serde(default)]
    surfaces: Vec<SurfaceDoc>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameDoc {
    id: String,
    corner: [f64; 2],
    along: [f64; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceDoc {
    id: String,
    #[serde(rename = "in")]
    frame: Option<String>,
    min: [f64; 3],
    max: [f64; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeDoc {
    id: String,
    #[serde(rename = "in")]
    frame: Option<String>,
    at: [f64; 3],
    /// In degrees: 0 is into the house, and 90 along its front.
    looks: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThresholdDoc {
    id: String,
    name: String,
    #[serde(rename = "in")]
    frame: Option<String>,
    node: String,
    jambs: [[f64; 2]; 2],
    lock: Option<String>,
    latch: Option<String>,
    initial: DoorState,
    #[serde(default)]
    gap: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FurnitureDoc {
    id: String,
    name: String,
    #[serde(rename = "in")]
    frame: Option<String>,
    min: [f64; 3],
    max: [f64; 3],
    at: [f64; 3],
    lock: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SurfaceDoc {
    id: String,
    name: String,
    #[serde(rename = "in")]
    frame: Option<String>,
    min: [f64; 3],
    max: [f64; 3],
    #[serde(default)]
    taken: Vec<[f64; 4]>,
}

impl Rooms {
    /// Parse `rooms.json`, resolve its node ids and derive each threshold's
    /// floor height and the spaces it joins, and each piece of furniture's
    /// room, refusing a piece that stands in none. The authoring rules (no
    /// overlapping spaces, every doorway off the walk plane, door nodes on
    /// their jambs) are held by `tests/rooms_tests.rs`, not checked here.
    pub fn parse(json: &str) -> Result<Self, String> {
        let doc: RoomsDoc =
            serde_json::from_str(json).map_err(|error| format!("invalid rooms.json: {error}"))?;
        if doc.schema_version != 1 {
            return Err(format!(
                "unsupported rooms schema {}; expected 1",
                doc.schema_version
            ));
        }
        if doc.nodes.is_empty() {
            return Err("rooms.json has no nodes".into());
        }
        let mut frames = HashMap::new();
        for frame in doc.frames {
            let [x, z] = frame.along;
            if (x.hypot(z) - 1.0).abs() > 1e-6 {
                return Err(format!("frame {} has no way along its front", frame.id));
            }
            let (corner, along) = (frame.corner, frame.along);
            frames.insert(frame.id, Frame { corner, along });
        }
        let frame_of = |id: Option<&String>| {
            id.map(|id| {
                let frame = frames.get(id).copied();
                frame.ok_or_else(|| format!("rooms.json names a missing frame {id}"))
            })
            .transpose()
        };
        let placed = |frame: Option<Frame>, at: [f64; 3]| {
            let at = Vec3::from_array(at);
            frame.map_or(at, |frame| frame.place(at))
        };
        let mut index = HashMap::new();
        for (i, node) in doc.nodes.iter().enumerate() {
            if index.insert(node.id.clone(), i).is_some() {
                return Err(format!("rooms.json repeats node {}", node.id));
            }
        }
        let resolve = |id: &str| {
            index
                .get(id)
                .copied()
                .ok_or_else(|| format!("rooms.json names a missing node {id}"))
        };
        let edges = doc
            .edges
            .iter()
            .map(|[a, b]| Ok((resolve(a.as_str())?, resolve(b.as_str())?)))
            .collect::<Result<Vec<_>, String>>()?;
        let mut spaces: Vec<Space> = Vec::new();
        for space in doc.spaces {
            let first = spaces.iter().position(|other| other.id == space.id);
            spaces.push(Space {
                room: first.unwrap_or(spaces.len()),
                frame: frame_of(space.frame.as_ref())?,
                id: space.id,
                min: Vec3::from_array(space.min),
                max: Vec3::from_array(space.max),
            });
        }
        let bounds = spaces
            .iter()
            .map(Space::bounds)
            .reduce(|(low, high), (min, max)| (low.min(min), high.max(max)));
        let mut rooms = Rooms {
            nodes: doc
                .nodes
                .into_iter()
                .map(|node| {
                    let frame = frame_of(node.frame.as_ref())?;
                    let yaw = node.looks.map(|looks| {
                        let (along, into) = looks.to_radians().sin_cos();
                        let way = placed(frame, [along, 0.0, into]) - placed(frame, [0.0; 3]);
                        (-way.x).atan2(-way.z)
                    });
                    Ok(LayerNode {
                        at: placed(frame, node.at),
                        id: node.id,
                        yaw,
                    })
                })
                .collect::<Result<_, String>>()?,
            edges,
            spaces,
            thresholds: Vec::new(),
            furniture: Vec::new(),
            surfaces: Vec::new(),
            bounds,
        };

        let mut seen = HashSet::new();
        for threshold in doc.thresholds {
            if !seen.insert(threshold.id.clone()) {
                return Err(format!("rooms.json repeats threshold {}", threshold.id));
            }
            let node = resolve(&threshold.node)?;
            let floor_y = rooms.nodes[node].at.y - WALK_Y;
            let frame = frame_of(threshold.frame.as_ref())?;
            let jambs = threshold.jambs.map(|[x, z]| {
                let at = placed(frame, [x, 0.0, z]);
                [at.x, at.z]
            });
            let [[ax, az], [bx, bz]] = jambs;
            if (bx - ax).hypot(bz - az) <= 0.0 {
                return Err(format!("threshold {} has no width", threshold.id));
            }
            let latch = match &threshold.latch {
                Some(name) => Some(
                    rooms
                        .spaces
                        .iter()
                        .position(|space| space.id == *name)
                        .ok_or_else(|| format!("no space {name} to latch {}", threshold.id))?,
                ),
                None => None,
            };
            if threshold.gap && (threshold.lock.is_some() || threshold.initial != DoorState::Open) {
                return Err(format!("{} has no door to shut", threshold.id));
            }
            let mut door = Threshold {
                id: threshold.id,
                name: threshold.name,
                node,
                jambs,
                floor_y,
                between: [None, None],
                lock: threshold.lock,
                latch,
                initial: threshold.initial,
                gap: threshold.gap,
            };
            door.between = door.sides().map(|side| rooms.space_of(side));
            if door.latch.is_some() && !door.between.contains(&door.latch) {
                return Err(format!("{} does not open on its latch", door.id));
            }
            rooms.thresholds.push(door);
        }

        for piece in doc.furniture {
            if rooms.furniture(&piece.id).is_some() {
                return Err(format!("rooms.json repeats furniture {}", piece.id));
            }
            let frame = frame_of(piece.frame.as_ref())?;
            let at = placed(frame, piece.at);
            let Some(space) = rooms.space_of(at) else {
                return Err(format!(
                    "furniture {} is used from outside every room",
                    piece.id
                ));
            };
            rooms.furniture.push(Furniture {
                id: piece.id,
                name: piece.name,
                min: Vec3::from_array(piece.min),
                max: Vec3::from_array(piece.max),
                frame,
                at,
                space,
                lock: piece.lock,
            });
        }

        for flat in doc.surfaces {
            if rooms.surface(&flat.id).is_some() {
                return Err(format!("rooms.json repeats surface {}", flat.id));
            }
            let frame = frame_of(flat.frame.as_ref())?;
            let (min, max) = (Vec3::from_array(flat.min), Vec3::from_array(flat.max));
            let middle = [(min.x + max.x) * 0.5, max.y, (min.z + max.z) * 0.5];
            let Some(space) = rooms.space_of(placed(frame, middle)) else {
                return Err(format!("surface {} lies outside every room", flat.id));
            };
            rooms.surfaces.push(Surface {
                id: flat.id,
                name: flat.name,
                min,
                max,
                taken: flat.taken,
                frame,
                space,
            });
        }
        Ok(rooms)
    }

    /// The flat place with id `id`.
    pub fn surface(&self, id: &str) -> Option<&Surface> {
        self.surfaces.iter().find(|flat| flat.id == id)
    }

    /// The piece of furniture with id `id`.
    pub fn furniture(&self, id: &str) -> Option<&Furniture> {
        self.furniture.iter().find(|piece| piece.id == id)
    }

    /// Whether a hand at `p` reaches into `piece`: in its room, on its floor,
    /// and within [`FURNITURE_REACH_M`] of where one stands to use it, across
    /// the ground. Nobody reaches through a wall.
    pub fn reaches(&self, piece: &Furniture, p: Vec3) -> bool {
        self.space_of(p) == Some(piece.space)
            && (p.y - piece.at.y).abs() < SAME_FLOOR_M
            && (p.x - piece.at.x).hypot(p.z - piece.at.z) <= FURNITURE_REACH_M
    }

    /// The nearest piece of furniture a hand at `p` reaches, if any.
    pub fn furniture_in_reach(&self, p: Vec3) -> Option<&Furniture> {
        let across = |piece: &Furniture| (p.x - piece.at.x).hypot(p.z - piece.at.z);
        self.furniture
            .iter()
            .filter(|piece| self.reaches(piece, p))
            .min_by(|a, b| across(a).total_cmp(&across(b)))
    }

    /// The space containing `p`, or `None` in the street. Bounds are
    /// inclusive; on a face two spaces share, the first listed wins. A room of
    /// several boxes answers with the first of them.
    pub fn space_of(&self, p: Vec3) -> Option<usize> {
        let (low, high) = self.bounds?;
        if !inside(low, high, p) {
            return None;
        }
        self.spaces
            .iter()
            .find(|space| space.holds(p))
            .map(|space| space.room)
    }

    /// How far a sound made at `from` goes to reach `to`: straight across one
    /// space, and from one space to another out through the open doorways
    /// between them, the shortest way, so a wall is never a short cut. The
    /// street is one place to a sound made in it, which goes in at every open
    /// door; a sound made indoors that gets out into the street goes no
    /// further in, so no building hears another across the street. `None`
    /// when no open door joins the two. A door with no state in `states` is
    /// shut.
    pub fn sound_path(
        &self,
        from: Vec3,
        to: Vec3,
        states: &BTreeMap<String, DoorState>,
    ) -> Option<f64> {
        let (start, end) = (self.space_of(from), self.space_of(to));
        if start == end {
            return Some(from.distance(to));
        }
        let doors: Vec<(&Threshold, Vec3)> = self
            .open_doors(states)
            .map(|threshold| (threshold, self.nodes[threshold.node].at))
            .collect();
        // The shortest way from `from` to each doorway's middle: out of
        // `start` at once, or through a doorway that shares a space with it,
        // never across the street from indoors.
        let mut way: Vec<f64> = doors
            .iter()
            .map(|(door, at)| {
                if door.between.contains(&start) {
                    from.distance(*at)
                } else {
                    f64::INFINITY
                }
            })
            .collect();
        let mut done = vec![false; doors.len()];
        while let Some(i) = (0..doors.len())
            .filter(|&i| !done[i] && way[i].is_finite())
            .min_by(|&a, &b| way[a].total_cmp(&way[b]))
        {
            done[i] = true;
            for j in 0..doors.len() {
                let shared = doors[i].0.between.iter().any(|side| {
                    (side.is_some() || start.is_none()) && doors[j].0.between.contains(side)
                });
                if shared {
                    way[j] = way[j].min(way[i] + doors[i].1.distance(doors[j].1));
                }
            }
        }
        (0..doors.len())
            .filter(|&j| doors[j].0.between.contains(&end) && way[j].is_finite())
            .map(|j| way[j] + doors[j].1.distance(to))
            .min_by(f64::total_cmp)
    }

    /// The thresholds whose doors stand open in `states`.
    fn open_doors<'a>(
        &'a self,
        states: &'a BTreeMap<String, DoorState>,
    ) -> impl Iterator<Item = &'a Threshold> {
        self.thresholds
            .iter()
            .filter(move |threshold| states.get(&threshold.id) == Some(&DoorState::Open))
    }

    /// The index in [`Rooms::nodes`] of the node a body at `p` stands on, if
    /// it is up on the layer at all: `None` on the walk plane, otherwise the
    /// nearest node `avoid` does not pass over in the same space as `p` and
    /// less than [`STOREY_APART_M`] above or below it, within [`LAYER_SNAP_M`]
    /// unless that space is a room. One space may hold two storeys, as the
    /// pawnshop and the loft over it do, and neither stands for the other.
    /// This is the one place that decides "on the layer"; [`NavData::on_layer`]
    /// numbers its answer in the street graph, and the host asks it here, with
    /// no graph.
    ///
    /// [`NavData::on_layer`]: crate::nav::NavData::on_layer
    pub fn layer_node(&self, p: Vec3, avoid: impl Fn(usize) -> bool) -> Option<usize> {
        if self.nodes.is_empty() || !off_plane(p) {
            return None;
        }
        let space = self.space_of(p);
        let mut best: Option<(f64, usize)> = None;
        for (i, node) in self.nodes.iter().enumerate() {
            let distance = p.distance(node.at);
            if (distance <= LAYER_SNAP_M || space.is_some())
                && (node.at.y - p.y).abs() < STOREY_APART_M
                && best.is_none_or(|(nearest, _)| distance < nearest)
                && !avoid(i)
                && self.space_of(node.at) == space
            {
                best = Some((distance, i));
            }
        }
        best.map(|(_, i)| i)
    }

    /// Whether a hand at `a` gets to a body at `b`, however near they are: it
    /// keeps the senses' walls, so into another space it goes round through
    /// the open doorways between them ([`Rooms::sound_path`]) and reaches
    /// [`ITEM_INTERACTION_RADIUS_M`] at most that way, never through a wall
    /// beside the door. On the layer it keeps to its own floor. The gallery
    /// and the yard under it are both street, so nobody reaches a storey up or
    /// down from either, while two people on the open stair reach each other.
    ///
    /// [`ITEM_INTERACTION_RADIUS_M`]: crate::ITEM_INTERACTION_RADIUS_M
    pub fn hands_meet(&self, a: Vec3, b: Vec3, states: &BTreeMap<String, DoorState>) -> bool {
        let on_layer = |p: Vec3| self.layer_node(p, |_| false).is_some();
        let storeys_apart = (a.y - b.y).abs() >= STOREY_APART_M && (on_layer(a) || on_layer(b));
        !storeys_apart
            && (self.space_of(a) == self.space_of(b)
                || self
                    .sound_path(a, b, states)
                    .is_some_and(|way| way <= crate::ITEM_INTERACTION_RADIUS_M))
    }

    /// The door that a hand at `p` works: the nearest one in reach on that floor.
    pub fn door_in_reach(&self, p: Vec3) -> Option<&Threshold> {
        let across = |door: &Threshold| {
            let [x, z] = door.midpoint();
            (p.x - x).hypot(p.z - z)
        };
        let doors = self.thresholds.iter().filter(|door| !door.gap);
        doors
            .filter(|door| door.is_near(p, DOOR_REACH_M))
            .min_by(|a, b| across(a).total_cmp(&across(b)))
    }

    /// Every door as `rooms.json` hangs it, for a fresh world's
    /// `World::door_states`.
    pub fn initial_states(&self) -> BTreeMap<String, DoorState> {
        self.thresholds
            .iter()
            .map(|threshold| (threshold.id.clone(), threshold.initial))
            .collect()
    }
}

/// A hand on a door, which only the player has: open, close, lock or unlock
/// the threshold with id `door`. The actor must be on the door's floor within
/// [`DOOR_REACH_M`] of the doorway; locking and unlocking take a key of the
/// lock's pattern in hand ([`World::usable_key`]); nobody can shut or lock a
/// door on a body standing in it. The player opens or unlocks an owned door
/// only with its owner's leave to pass it ([`crate::things::owner_consents`]).
/// A door with no saved state reads as closed. Every refusal names its reason.
pub fn operate_door(
    world: &mut World,
    actor: &ActorId,
    door: &str,
    op: DoorOp,
) -> Result<String, ActionError> {
    let refuse = |code, message: String| Err(ActionError::new(code, message));
    let Some(nav) = world.nav.clone() else {
        return refuse(
            ActionErrorCode::UnknownTarget,
            format!("there is no door {door}"),
        );
    };
    let mut doors = nav.rooms().thresholds.iter().filter(|t| !t.gap);
    let Some(threshold) = doors.find(|t| t.id == door) else {
        return refuse(
            ActionErrorCode::UnknownTarget,
            format!("there is no door {door}"),
        );
    };
    let Some(character) = world.characters.get(actor) else {
        return refuse(
            ActionErrorCode::UnknownActor,
            format!("there is nobody with id {actor}"),
        );
    };
    let name = &threshold.name;
    let who = character.name().to_string();
    let at = character.position_m();
    if !threshold.is_near(at, DOOR_REACH_M) {
        return refuse(
            ActionErrorCode::OutOfRange,
            format!("{name} is out of reach"),
        );
    }
    let is_shut = world.door_states.get(door) != Some(&DoorState::Open);
    if op == DoorOp::Open && is_shut && world.is_player(actor) {
        crate::neighbours::knock(world, actor, door)?;
    }
    let blocked = world.characters.values().any(|body| {
        body.state.presence == Presence::InCity && threshold.in_doorway(body.position_m())
    });
    let latched = threshold.latch.is_some() && nav.rooms().space_of(at) == threshold.latch;
    if is_shut
        && !latched
        && world.is_player(actor)
        && let Some(reason) = crate::arrears::barred(world, door)
    {
        return refuse(ActionErrorCode::InvalidAction, reason);
    }
    let keyless = || {
        !latched
            && crate::tenancy::lock_of(world, threshold)
                .and_then(|pattern| world.usable_key(actor, pattern))
                .is_none()
    };
    let state = world
        .door_states
        .get(door)
        .copied()
        .unwrap_or(DoorState::Closed);
    // Opening a way through an owned door is the player's only with its
    // owner's leave. Shutting it never is, and nobody else's hand asks.
    if matches!(
        (op, state),
        (DoorOp::Open, DoorState::Closed) | (DoorOp::Unlock, DoorState::Locked)
    ) && world.is_player(actor)
    {
        crate::things::owner_consents(world, actor, door, name, "pass")?;
    }
    let no = ActionErrorCode::InvalidAction;
    let (next, verb) = match (op, state) {
        (DoorOp::Open, DoorState::Closed) => (DoorState::Open, "opens"),
        (DoorOp::Open, DoorState::Open) => return refuse(no, format!("{name} is already open")),
        // A door with a latch is a door to live behind: one press on it with
        // the key in hand, or from within, turns the lock and opens it.
        (DoorOp::Open, DoorState::Locked) if threshold.latch.is_some() && !keyless() => {
            (DoorState::Open, "unlocks and opens")
        }
        (DoorOp::Open, DoorState::Locked) => return refuse(no, format!("{name} is locked")),
        (DoorOp::Close, DoorState::Open) if blocked => {
            return refuse(no, format!("{name} would shut on someone standing in it"));
        }
        (DoorOp::Close, DoorState::Open) => (DoorState::Closed, "closes"),
        (DoorOp::Close, _) => return refuse(no, format!("{name} is already shut")),
        (DoorOp::Lock | DoorOp::Unlock, _) if threshold.lock.is_none() => {
            return refuse(no, format!("{name} has no lock"));
        }
        (DoorOp::Lock, DoorState::Locked) => {
            return refuse(no, format!("{name} is already locked"));
        }
        (DoorOp::Lock, DoorState::Open) => {
            return refuse(no, format!("{name} is open; close it first"));
        }
        (DoorOp::Lock, DoorState::Closed) if blocked => {
            return refuse(no, format!("{name} would shut on someone standing in it"));
        }
        (DoorOp::Unlock, DoorState::Open | DoorState::Closed) => {
            return refuse(no, format!("{name} is not locked"));
        }
        (DoorOp::Lock | DoorOp::Unlock, _) if keyless() => {
            let pattern = crate::tenancy::lock_of(world, threshold)
                .expect("a lockless door was refused above");
            return refuse(no, no_key_reason(world, actor, name, pattern));
        }
        (DoorOp::Lock, _) => (DoorState::Locked, "locks"),
        (DoorOp::Unlock, _) => (DoorState::Closed, "unlocks"),
    };
    world.door_states.insert(threshold.id.clone(), next);
    world.touch_public_state();
    Ok(format!("{who} {verb} {name}"))
}

/// Why `actor` has no key to turn in the lock of `pattern` on the door or the
/// piece of furniture called `name`. A key of its pattern that they hold but
/// have held out in an open offer, or carry in a body slot, is named with what
/// would free it; otherwise none they hold fits.
pub(crate) fn no_key_reason(world: &World, actor: &ActorId, name: &str, pattern: &str) -> String {
    let fitting: Vec<&ItemId> = world.fitting_keys(actor, pattern).collect();
    if fitting.iter().any(|id| world.offered_quantity(id) > 0) {
        return format!(
            "the key that fits {name} is held out in an offer; take the offer back first"
        );
    }
    let pocketed = world.characters.get(actor).and_then(|character| {
        character
            .pockets()
            .iter()
            .find(|unit| fitting.contains(&&unit.item_id))
    });
    match pocketed {
        Some(unit) => format!(
            "the key that fits {name} is in your {}; take it out first",
            unit.slot.as_str()
        ),
        None => format!("no key you hold fits {name}"),
    }
}

fn inside(min: Vec3, max: Vec3, p: Vec3) -> bool {
    (min.x..=max.x).contains(&p.x)
        && (min.y..=max.y).contains(&p.y)
        && (min.z..=max.z).contains(&p.z)
}
