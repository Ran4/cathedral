//! The public room of the Hungry Ox, at the back of the house, where its people are.
//!
//! From the forenoon until two in the morning some thirty of them stand in the lane behind the
//! house, round Bertran and his pot. So the wall between is three open bays with the fire among
//! them, and a low roof goes on over the lane. The door on the left is to the Cut, and a passage
//! comes in from the door under the painted ox. The rest of the house is as it was. Its people have
//! their places in `cathedral_sim::round::ox_room`.
//!
//! `scripts/hungry_ox` makes the form and works out the light in it. The corners of the meshes
//! carry that light, so within there is no lamp: the surfaces are plain ones that take no light.
//! What the sky does in the doorways is laid on top of them in its colour of the hour. Only what
//! hangs outside is lit like the street.
//!
//! All counts from the first corner of the house, along its front and into it, and up from its
//! floor. In the city that climbs the lane lies higher than that, and so does the room.
//!
//! Over it is a loft with rooms of its own, up a stair from the passage (`loft`). Round the room and
//! over them are the kitchen, the dancing floor and the other rooms of `rooms`.

pub(crate) mod all_round;
mod candles;
pub(super) mod fire;
pub(crate) mod loft;
pub(crate) mod rooms;
#[cfg(test)]
mod tests;

use super::{
    Building, FacadeOpening, MeshData, OPENING_DEPTH, OpeningKind, add_footprint_colliders,
    add_glass, add_oriented_box,
    pack::{self, Batch},
    terrain_trial::View,
    wickmarket,
};
use crate::{
    controller::CollisionWorld,
    materials::load_repeating_texture,
    scene::Sun,
    weather::CoverMaterial,
};
use bevy::{
    light::{NotShadowCaster, light_consts::lux},
    math::vec2,
    prelude::*,
    render::render_resource::Face,
};
use candles::ByCandles;
use cathedral_sim::evening::closing::Candles;

pub(super) const HOUSE: &str = "named_hungry_ox";

/// The first corner of the plan, the way along the front, and the way into the house.
const CORNER: Vec2 = vec2(-248.682_13, -351.675_17);
const ALONG: Vec2 = vec2(0.996_194_7, -0.087_155_74);
const INTO: Vec2 = vec2(0.087_155_74, 0.996_194_7);
const SIZE: Vec2 = vec2(20.0, 28.0);

/// The middle of the sill of the window of the room that one can rent, which looks out over the Cut,
/// and the way out.
pub(crate) fn upstairs_window(view: Option<&View>) -> [Vec3; 2] {
    let [along, up] = loft::LODGERS_SILL;
    let at = CORNER + ALONG * SIZE.x + INTO * along;
    let floor = view.map_or(0.0, |view| view.town_lift(HOUSE));
    let out = Vec3::new(ALONG.x, 0.0, ALONG.y);
    [Vec3::new(at.x, floor + up, at.y), out]
}

/// How far the room lies over the floor of the house in the city that climbs.
const RISE: f32 = 0.60;
/// The boards over the room. From there up the house is that of the loft (`loft::solids`).
#[cfg(test)]
const CEILING: f32 = 3.12;
/// How thick its walls are.
const WALL: f32 = 0.45;
/// The room and the passage, along the front and into the house.
const ROOM: Rect = Rect {
    min: vec2(8.90, 18.25),
    max: vec2(19.55, 27.55),
};
const PASSAGE: Rect = Rect {
    min: vec2(9.06, 0.45),
    max: vec2(10.92, 17.80),
};
/// The roof over the lane: from where to where along the wall, and how high it is over the lane.
const LANE: [f32; 2] = [10.6, 20.15];
const LANE_ROOF: f32 = 3.2;

/// A hole in one of the walls: the edge of the plan, from where to where along it, and from the
/// floor of the room up, or from that of the house.
#[derive(Clone, Copy)]
struct Hole {
    edge: usize,
    along: [f32; 2],
    y: [f32; 2],
    of_the_room: bool,
}

const fn hole(edge: usize, along: [f32; 2], y: [f32; 2], of_the_room: bool) -> Hole {
    Hole {
        edge,
        along,
        y,
        of_the_room,
    }
}

impl Hole {
    /// Whether it is a window. Both are in the wall to the Cut.
    fn has_glass(&self) -> bool {
        self.y[0] > 0.0
    }
}

const HOLES: [Hole; 7] = [
    // Under the painted ox.
    hole(0, [9.35, 10.65], [0.0, 2.28], false),
    // The door to the Cut and the two windows beside it.
    hole(1, [21.55, 22.95], [0.0, 2.32], true),
    hole(1, [24.62, 25.38], [1.48, 2.33], true),
    hole(1, [26.32, 27.08], [1.48, 2.33], true),
    // The bays to the lane, from the Cut inwards.
    hole(2, [0.76, 2.14], [0.0, 2.39], true),
    hole(2, [5.08, 6.68], [0.0, 2.39], true),
    hole(2, [6.90, 8.50], [0.0, 2.39], true),
];

/// One of the four walls, as somebody in the street before it has it: to the right along it, and out.
#[derive(Clone, Copy)]
struct Edge {
    right: Vec2,
    out: Vec2,
}

impl Edge {
    fn of(edge: usize) -> Self {
        let (right, out) = match edge {
            0 => (ALONG, -INTO),
            1 => (INTO, ALONG),
            2 => (-ALONG, INTO),
            _ => (-INTO, -ALONG),
        };
        Self { right, out }
    }
}

/// Along the front and into the house.
fn own(plan: Vec2) -> Vec2 {
    let from = plan - CORNER;
    vec2(from.dot(ALONG), from.dot(INTO))
}

/// Take away the door and the windows that the holes come in place of, before anything is built
/// from them.
pub(super) fn wall_up(building: &Building, openings: &mut [Vec<FacadeOpening>]) {
    if building.id != HOUSE {
        return;
    }
    // Their frames and shutters reach out beside them.
    const BESIDE: f32 = 0.45;
    for Hole { edge, along, .. } in &HOLES {
        openings[*edge].retain(|opening| {
            let half = opening.width * 0.5 + BESIDE;
            opening.min_y() > 3.0
                || opening.along + half < along[0]
                || opening.along - half > along[1]
        });
    }
    loft::wall_up(openings);
    rooms::wall_up(openings);
}

/// The openings of the house with the holes cut out of its walls and its base. A cut has no
/// frame, no leaf and no glass. `climbs` is the city that does.
pub(super) fn cut(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
    climbs: bool,
) -> Option<Vec<Vec<FacadeOpening>>> {
    if building.id != HOUSE {
        return None;
    }
    let mut cut = openings.to_vec();
    for hole in &HOLES {
        let up = if climbs && hole.of_the_room {
            RISE
        } else {
            0.0
        };
        let ([from, to], [low, high]) = (hole.along, hole.y);
        cut[hole.edge].push(FacadeOpening {
            along: (from + to) * 0.5,
            center_y: (low + high) * 0.5 + up,
            width: to - from,
            height: high - low,
            hash: 0,
            kind: OpeningKind::Door,
        });
    }
    loft::cut(&mut cut);
    rooms::cut(&mut cut, climbs);
    Some(cut)
}

/// How far behind the face of the wall the glass is that one sees from the street.
const GLASS: f32 = 0.095;
/// Where the lead and the glass are that the room has of its own, from the front corner on.
const GLASS_WITHIN: [f32; 2] = [19.83, 19.86];
/// From here on the glass of the city is all that one sees of a window (`window_glass.wgsl`).
const CLEAR_M: f32 = 22.0;

/// The windows by the door as those of every other house: glass in lead that the evening lights, a
/// cross of oak, a sill and a lintel. The frame hides the edge of the lime, which has the light of
/// the room. Up close one sees through the glass into the room itself. `oak` is what the timber of
/// the house has to the plain one (`gator.rs`).
pub(super) fn glaze(
    windows: &mut MeshData,
    frames: &mut MeshData,
    trial: Option<&View>,
    oak: [f32; 3],
) {
    frames.set_brush(oak);
    let lift = trial.map_or(0.0, |view| view.town_lift(HOUSE) + RISE);
    for Hole { along, y, .. } in HOLES.iter().filter(|hole| hole.has_glass()) {
        let [half, tall] = [along, y].map(|[from, to]| (to - from) * 0.5);
        let middle = (y[0] + y[1]) * 0.5 + lift;
        let wall = CORNER + ALONG * SIZE.x + INTO * ((along[0] + along[1]) * 0.5);
        pane(windows, TO_THE_CUT, wall, middle, [half, tall]);
        casing(frames, TO_THE_CUT, wall, middle, [half, tall]);
        leads(frames, TO_THE_CUT, wall, middle, [half, tall]);
    }
    frames.reset_brush();
}

/// The wall to the Cut.
const TO_THE_CUT: usize = 1;

/// The glass of a window in one of the walls, about its middle: half how wide and how high it is.
fn pane(windows: &mut MeshData, edge: usize, wall: Vec2, middle: f32, [half, tall]: [f32; 2]) {
    let Edge { right, out } = Edge::of(edge);
    add_glass(
        windows,
        wall + out * (OPENING_DEPTH - GLASS),
        right,
        out,
        &FacadeOpening {
            along: 0.0,
            center_y: middle,
            width: half * 2.0,
            height: tall * 2.0,
            hash: 0,
            kind: OpeningKind::Window { shutters: false },
        },
    );
}

/// A piece of its timber: so far along the wall, up, and out from it, and half its size.
fn timber(frames: &mut MeshData, edge: usize, wall: Vec2, middle: f32, at: [f32; 3], size: Vec3) {
    let Edge { right, out } = Edge::of(edge);
    let plan = wall + right * at[0] + out * at[2];
    add_oriented_box(frames, vec3(plan.x, middle + at[1], plan.y), size, right);
}

/// The frame round it, with the sill and the lintel as `add_window_module` has them.
fn casing(frames: &mut MeshData, edge: usize, wall: Vec2, middle: f32, [half, tall]: [f32; 2]) {
    let mut timber = |at, size| timber(frames, edge, wall, middle, at, size);
    for side in [-1.0, 1.0] {
        timber([side * (half - 0.02), 0.0, -0.055], vec3(0.03, tall, 0.07));
        timber(
            [0.0, side * (tall - 0.02), -0.055],
            vec3(half - 0.05, 0.03, 0.07),
        );
    }
    timber([0.0, -tall - 0.04, 0.05], vec3(half + 0.08, 0.045, 0.09));
    timber([0.0, tall + 0.05, 0.03], vec3(half + 0.06, 0.055, 0.07));
}

/// The cross in it.
fn leads(frames: &mut MeshData, edge: usize, wall: Vec2, middle: f32, [half, tall]: [f32; 2]) {
    let mut timber = |at, size| timber(frames, edge, wall, middle, at, size);
    timber([0.0, 0.0, -0.072], vec3(0.023, tall - 0.05, 0.013));
    timber([0.0, 0.0, -0.072], vec3(half - 0.05, 0.023, 0.011));
}

/// Take the glass that the room has in its windows out of a mesh of it, with the lead.
fn glass_within(mesh: &mut MeshData) -> MeshData {
    let is_glass = |&corner: &u32| {
        let [x, _, z] = mesh.positions[corner as usize];
        let (along, into) = (vec2(x, z).dot(ALONG), vec2(x, z).dot(INTO));
        let behind = |hole: &Hole| {
            let [from, to] = hole.along;
            hole.has_glass() && (from - 0.01..to + 0.01).contains(&into)
        };
        (GLASS_WITHIN[0]..GLASS_WITHIN[1]).contains(&along) && HOLES.iter().any(behind)
    };
    let faces = mesh.indices.chunks_exact(3);
    let (glass, rest): (Vec<_>, Vec<_>) = faces.partition(|face| face.iter().all(is_glass));
    let [corners, rest] = [glass, rest].map(|faces| faces.concat());
    let pick = |k: &u32| *k as usize;
    let glass = MeshData {
        positions: corners.iter().map(|k| mesh.positions[pick(k)]).collect(),
        normals: corners.iter().map(|k| mesh.normals[pick(k)]).collect(),
        uvs: corners.iter().map(|k| mesh.uvs[pick(k)]).collect(),
        colors: corners.iter().map(|k| mesh.colors[pick(k)]).collect(),
        indices: (0..corners.len() as u32).collect(),
        ..default()
    };
    mesh.indices = rest;
    glass
}

/// The lamps, the fires and the solids, which `scripts/hungry_ox/pack.py` writes beside the
/// meshes. Those of the first two are for the level city and stand in the room.
const TOLD: &str = include_str!("../../assets/places/hungry_ox.tsv");
static LEVEL: &[u8] = include_bytes!("../../assets/places/hungry_ox_level.bin");
static TERRACES: &[u8] = include_bytes!("../../assets/places/hungry_ox_terraces.bin");
const MAGIC: &[u8] = b"HUNGRYO1";

/// The numbers after a word, of every line that begins with it.
fn told(what: &str) -> impl Iterator<Item = Vec<f32>> + '_ {
    let lines = TOLD.lines().map(|line| line.split('\t'));
    let lines = lines.filter_map(move |mut line| (line.next() == Some(what)).then_some(line));
    lines.map(|line| line.map(|n| n.parse().unwrap()).collect())
}

/// An outline in the plan of the city, and the foot and the top over the floor of the house.
type Solid = (Vec<[f32; 2]>, f32, f32);

/// The walls and the floors of the whole house as far as the ceiling of the loft: all of it that is
/// not air (`scripts/hungry_ox/hollow.py`).
const WALLS: &str = include_str!("../../assets/places/ox_house.tsv");

fn walls(climbs: bool) -> impl Iterator<Item = Solid> {
    let which = if climbs { "terraces\t" } else { "level\t" };
    let rows = WALLS.lines().filter_map(move |line| line.strip_prefix(which));
    rows.map(|row| {
        let n: Vec<f32> = row.split('\t').map(|n| n.parse().unwrap()).collect();
        let at = |u: f32, v: f32| (CORNER + ALONG * u + INTO * v).to_array();
        let ring = [at(n[0], n[4]), at(n[1], n[4]), at(n[1], n[5]), at(n[0], n[5])];
        (ring.into(), n[2], n[3])
    })
}

/// What stands in the room and in the lane.
fn things(climbs: bool) -> impl Iterator<Item = Solid> {
    told(if climbs { "terraces" } else { "level" }).map(|numbers| {
        let ring = numbers[2..].chunks_exact(2);
        let ring = ring.map(|p| [CORNER.x + p[0], CORNER.y + p[1]]);
        (ring.collect(), numbers[0], numbers[1])
    })
}

/// All that stops a body in the house, under the ceiling of the loft.
fn solids(climbs: bool) -> impl Iterator<Item = Solid> {
    let stands = things(climbs).chain(loft::things());
    walls(climbs).chain(stands).chain(rooms::things(climbs))
}

/// The solids of the house with the rooms in it, in place of the plain one. Says whether this is
/// that house.
pub(super) fn add_solids(
    world: &mut CollisionWorld,
    building: &Building,
    [bottom, top]: [f32; 2],
    climbs: bool,
) -> bool {
    if building.id != HOUSE {
        return false;
    }
    for (ring, low, high) in solids(climbs) {
        world.add_convex_prism(&ring, low.max(bottom), high);
    }
    add_footprint_colliders(world, &building.polygon, loft::HIGH, top);
    true
}

/// What stands in the house on level ground under its roof now, for [`super::carved`].
#[cfg(test)]
pub(super) fn block() -> CollisionWorld {
    let mut world = CollisionWorld::default();
    for (ring, low, high) in solids(false) {
        world.add_convex_prism(&ring, low, high);
    }
    world
}

/// What stood there when the streets were baked, before the loft and the new rooms.
#[cfg(test)]
pub(super) fn baked_block() -> CollisionWorld {
    let mut world = CollisionWorld::default();
    for row in include_str!("hungry_ox/baked.tsv").lines() {
        let n: Vec<f32> = row.split('\t').map(|n| n.parse().unwrap()).collect();
        let ring = n[2..].chunks_exact(2);
        let ring: Vec<_> = ring.map(|p| [CORNER.x + p[0], CORNER.y + p[1]]).collect();
        world.add_convex_prism(&ring, n[0], n[1]);
    }
    world
}

/// How high over the street the rain ends, and on what.
pub(crate) fn roof(x: f32, z: f32) -> Option<(f32, CoverMaterial)> {
    let at = own(vec2(x, z));
    if at.cmpge(Vec2::ZERO).all() && at.cmple(SIZE).all() {
        // As the plan has it for a house of three storeys.
        return Some((12.85, CoverMaterial::Tile));
    }
    let over = at.y - SIZE.y;
    let lane = (LANE[0]..=LANE[1]).contains(&at.x) && over > 0.0 && over < across(at.x);
    lane.then_some((LANE_ROOF, CoverMaterial::Timber))
}

/// How far it is from the wall to the warehouse on the other side of the lane.
fn across(along: f32) -> f32 {
    3.719 - 0.1227 * (SIZE.x - along)
}

/// Is this in the house, where there is a room? The height is over the floor there, and in the loft
/// over that of the house.
pub(crate) fn within(at: Vec3) -> bool {
    has_candles(at) || loft::zone(at).is_some() || rooms::room_at(at).is_some()
}

/// Is this in the room or the passage, where something burns at every hour? No floor is between them
/// and it.
pub(crate) fn has_candles(at: Vec3) -> bool {
    let plan = own(at.xz());
    at.y < loft::UP && [ROOM, PASSAGE].iter().any(|part| part.contains(plan))
}

/// Is this where one hears each of the company for themselves: in the room, the passage, or one of
/// the rooms that no door shuts off from it?
pub(crate) fn below(at: Vec3) -> bool {
    has_candles(at) || rooms::room_at(at).is_some_and(rooms::is_open_to_the_taproom)
}

/// Where somebody here hears the company in the room from, at the height of the heads of those who
/// sit: out of doors from the nearest hole in the walls, and within from the middle of the room. The
/// sound glides from the one to the other. The height of the listener is over the floors.
pub(crate) fn heard_from(at: Vec3) -> Vec3 {
    const HEADS: f32 = 1.35;
    /// So far within a door it comes from the middle of the room alone.
    const DEEP: f32 = 3.0;
    if let Some(zone) = loft::zone(at) {
        return loft::heard_from(at.xz(), zone, HEADS, ROOM.center());
    }
    let plan = own(at.xz());
    if let Some(room) = rooms::room_at(at) {
        return rooms::heard_from(room, plan, HEADS);
    }
    let of = |hole: &Hole, along: f32| match hole.edge {
        0 => vec2(along, 0.0),
        1 => vec2(SIZE.x, along),
        _ => vec2(SIZE.x - along, SIZE.y),
    };
    let middle = |hole: &Hole| of(hole, (hole.along[0] + hole.along[1]) * 0.5);
    let open = || HOLES.iter().filter(|hole| !hole.has_glass());
    let far = |hole: &Hole| middle(hole).distance(plan);
    let near = open().map(far).fold(f32::MAX, f32::min);
    // Halfway between two of them it comes from both, and a metre and a half on from one alone.
    let (mut from, mut all) = (Vec2::ZERO, 0.0);
    for hole in open() {
        let share = (-3.0 * (far(hole) - near)).exp();
        from += middle(hole) * share;
        all += share;
    }
    let hole = from / all;
    let room = ROOM.center();
    let low = at.y < loft::UP;
    let from = if low && ROOM.contains(plan) {
        let [face, back] = [0, 1].map(|end| move |hole: &Hole| of(hole, hole.along[end]));
        let gap = |hole: &Hole| {
            let sill = plan.clamp(face(hole).min(back(hole)), face(hole).max(back(hole)));
            sill.distance(plan) - WALL
        };
        let deep = open().map(gap).fold(DEEP, f32::min);
        hole.lerp(room, (deep / DEEP).max(0.0))
    } else if low
        && plan.y > 0.0
        && plan.y < ROOM.min.y
        && (plan.x - middle(&HOLES[0]).x).abs() < 1.0
    {
        down_the_passage(plan.y)
    } else {
        hole
    };
    (CORNER + ALONG * from.x + INTO * from.y)
        .extend(HEADS)
        .xzy()
}

/// So far into the passage one hears them from ahead, and at its end round the corner.
fn down_the_passage(into: f32) -> Vec2 {
    let door = (HOLES[0].along[0] + HOLES[0].along[1]) * 0.5;
    let (way, room) = (into / ROOM.min.y, ROOM.center());
    vec2(door.lerp(room.x, way.powi(3)), way * room.y)
}

/// For measuring only: with `CATHEDRAL_SKY_WITHIN=1` those in the room keep all the light of the sky,
/// as before, and it has no lamps for them.
pub(crate) fn sky_goes_within() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("CATHEDRAL_SKY_WITHIN").is_some())
}

/// How much of the sky somebody has before them who stands here in the house, from none of it to half.
/// It comes in at the doors and the windows alone. Over the lane there is a roof. The height counts
/// as in `within`.
pub(crate) fn sky_within(place: Vec3) -> Option<f32> {
    if let Some(zone) = loft::zone(place) {
        return Some(loft::sky_within(zone, place.xz()));
    }
    let at = own(place.xz());
    if let Some(room) = rooms::room_at(place) {
        return Some(rooms::sky_within(room, at));
    }
    if ![ROOM, PASSAGE].iter().any(|part| part.contains(at)) {
        return None;
    }
    let share = |hole: &Hole| {
        // How far the wall is, and where one is along it.
        let (far, along) = match hole.edge {
            0 => (at.y, at.x),
            1 => (SIZE.x - at.x, at.y),
            _ => (SIZE.y - at.y, SIZE.x - at.x),
        };
        let aside = |edge: f32| (edge - along).atan2(far);
        let half = (hole.y[1] - hole.y[0]) * 0.5;
        let wide = aside(hole.along[1]) - aside(hole.along[0]);
        let open = if hole.edge == 2 { 0.5 } else { 1.0 };
        wide * half / half.hypot(far) * open / std::f32::consts::PI
    };
    Some(HOLES.iter().map(share).sum())
}

// ------------------------------------------------------------------ what is drawn

/// What is only drawn when somebody can see it.
#[derive(Component)]
pub(crate) struct Within;

/// What the candles and the hearth give to those within. The surfaces of the room have their light
/// already and take no more. Where each lamp is, as in the file, its lumens and how far it goes: the
/// ring of candles over the long table, the one towards the kitchen, and the hearth.
const LIGHT_WITHIN: [(Vec3, f32, f32, Option<Candles>); 3] = [
    (vec3(18.19, 2.50, 22.10), 1_200_000.0, 7.0, Some(Candles::LongTable)),
    (vec3(15.12, 2.50, 21.51), 950_000.0, 7.0, Some(Candles::KitchenRing)),
    (vec3(18.60, 0.95, 24.90), 650_000.0, 5.0, None),
];

/// The surfaces that have the colour of the sky.
#[derive(Resource)]
struct Skylit(Vec<Handle<StandardMaterial>>);

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        (
            leave_out_the_room.after(rooms::look_about),
            follow_the_sky.after(leave_out_the_room),
        ),
    );
    rooms::install(app);
    loft::install(app);
    all_round::install(app);
    candles::install(app);
}

/// The corners of what is within have their light, and it goes down to nearly nothing. In the
/// file is its root, so that there are steps enough in the dark.
fn lit([r, g, b, _]: [f32; 4]) -> [f32; 4] {
    let light = |c: f32| c * c * 0.25;
    [light(r), light(g), light(b), 1.0]
}

pub(super) fn furnish(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    chandlery: &wickmarket::Stuff,
    trial: Option<&View>,
) -> rooms::Coats {
    let lift = trial.map_or(0.0, |view| view.town_lift(HOUSE));
    let place = Transform::from_xyz(CORNER.x, lift, CORNER.y);
    let bytes = if trial.is_some() { TERRACES } else { LEVEL };
    let pack = pack::read(bytes, MAGIC, "hungry_ox_*.bin");
    let mut skylit = Vec::new();
    for Batch {
        name,
        mut mesh,
        tangents,
    } in pack.batches
    {
        if let Some(what) = name.strip_prefix("out ") {
            let (material, title) = match what {
                "oak" => (&chandlery.oak, "Hungry Ox roof over the lane"),
                "iron" => (&chandlery.iron, "Hungry Ox lanterns"),
                "ston" => (&chandlery.stone, "Hungry Ox flags at the door"),
                other => panic!("no material for {other}"),
            };
            let mesh = mesh.into_mesh();
            let mesh = mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            let mut batch = commands.spawn((
                Name::new(title),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                place,
            ));
            if what != "oak" {
                batch.insert(NotShadowCaster);
            }
            continue;
        }
        for colour in &mut mesh.colors {
            *colour = lit(*colour);
        }
        loft::open_the_stair(&mut mesh);
        rooms::reach_the_leaves(&mut mesh, &[rooms::IN_PASSAGE, rooms::IN_TAPROOM], trial.is_some());
        let sky = name.starts_with('+');
        let (picture, title) = match name.trim_start_matches('+') {
            "oak" => (Some("textures/ox_oak.ktx2"), "oak"),
            "stone" => (Some("textures/coswald_stone.ktx2"), "stone"),
            "plaster" => (Some("textures/wickmarket_plaster.ktx2"), "plaster"),
            "plain" => (None, "ware"),
            "glow" => (None, "embers and lanterns"),
            "flame" => (None, "candle flames"),
            other => panic!("no material for {other}"),
        };
        // Rushes, cloaks and flames are seen from both sides.
        let thin = picture.is_none();
        let look = StandardMaterial {
            base_color: if sky { Color::BLACK } else { Color::WHITE },
            base_color_texture: picture.map(|path| load_repeating_texture(assets, path)),
            unlit: true,
            alpha_mode: if sky || name == "flame" {
                AlphaMode::Add
            } else {
                AlphaMode::Opaque
            },
            // The haze would be laid on once more with every layer, where it is black too.
            fog_enabled: !(sky || name == "flame"),
            // The light of the sky lies on the same faces.
            depth_bias: if sky { 1.0 } else { 0.0 },
            double_sided: thin,
            cull_mode: (!thin).then_some(Face::Back),
            ..default()
        };
        let candles = ByCandles::new(name, trial.is_some(), &mesh.positions, &mesh.colors);
        // The windows are seen from the room alone. The street has its own glass, before them.
        let glass = if thin {
            glass_within(&mut mesh)
        } else {
            MeshData::default()
        };
        let one_sided = StandardMaterial {
            double_sided: false,
            cull_mode: Some(Face::Back),
            ..look.clone()
        };
        for (mesh, look, title, candles) in [
            (mesh, look, title, candles),
            (glass, one_sided, "windows", None),
        ] {
            if mesh.is_empty() {
                continue;
            }
            let material = palette.add(look);
            if sky {
                skylit.push(material.clone());
            }
            let of = if sky { "Daylight on the" } else { "The" };
            let mut batch = commands.spawn((
                Name::new(format!("{of} {title} of the Hungry Ox")),
                Within,
                Mesh3d(meshes.add(mesh.into_mesh())),
                MeshMaterial3d(material),
                place,
                NotShadowCaster,
            ));
            if let Some(candles) = candles {
                batch.insert(candles);
            }
        }
    }
    loft::furnish(commands, meshes, palette, assets, place, &mut skylit);
    let climbs = trial.is_some();
    let leaves = rooms::furnish(commands, meshes, palette, assets, place, climbs, &mut skylit);
    commands.insert_resource(Skylit(skylit));

    let up = if trial.is_some() { RISE } else { 0.0 };
    commands.spawn((
        Name::new("The taproom of the Hungry Ox"),
        Taproom(up),
        place,
    ));
    let up = Vec3::Y * up;
    fire::light(commands, meshes, palette, place.translation + up);
    let lamps = LIGHT_WITHIN.into_iter().filter(|_| !sky_goes_within());
    for (at, intensity, range, ring) in lamps {
        let mut lamp = commands.spawn((
            Name::new("Light within the Hungry Ox"),
            Within,
            PointLight {
                color: Color::linear_rgb(1.0, 0.66, 0.34),
                intensity,
                range,
                radius: 0.2,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(place.translation + at + up),
        ));
        if let Some(candles) = ring {
            lamp.insert(candles::Ring(candles, intensity));
        }
    }
    for lamp in told("light") {
        // For those who stand in the lane. What is within has its light already.
        commands.spawn((
            Name::new("Hungry Ox lantern light"),
            PointLight {
                color: Color::linear_rgb(1.0, 0.66, 0.34),
                intensity: lamp[3],
                range: 6.0,
                radius: 0.06,
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(place.translation + vec3(lamp[0], lamp[1], lamp[2]) + up),
        ));
    }
    leaves
}

// ------------------------------------------------------------------ what one sees from within

/// The room, with its height over the floor of the house. It stands at the first corner of that.
#[derive(Component)]
pub(crate) struct Taproom(pub(crate) f32);

/// All that somebody within can see, in the coordinates of the world. The windows of the public room
/// are glass that nobody looks out through from there.
pub(crate) struct Prospect {
    /// Two blocks that hold the rooms on the ground with their walls. The bits of the number of a
    /// corner say how it lies along the front, up and into the house.
    pub(crate) blocks: [[Vec3; 8]; 2],
    pub(crate) doors: Vec<WayOut>,
}

/// A door, or a window of the newer rooms, as one sees out by it.
pub(crate) struct WayOut {
    /// Round it, on the outer face of the wall, and which way is out.
    pub(crate) corners: [Vec3; 4],
    pub(crate) out: Vec3,
    /// The eaves of a house over the way, up to the corner that one looks round.
    pub(crate) over_the_way: Option<[Vec3; 2]>,
}

/// Along the front, up and into the house, from where to where.
const BLOCKS: [[Vec3; 2]; 2] = [
    [vec3(-0.05, -0.10, 16.50), vec3(20.05, 3.60, 28.05)],
    [vec3(-0.05, -0.10, -0.05), vec3(20.05, 3.60, 18.30)],
];
/// The front of the warehouse on the other side of the lane, in the plan, and its eaves over the
/// floor of this house. They are a little higher than that, and a foot higher where the city climbs.
const WAREHOUSE: [Vec2; 2] = [vec2(-24.87, 26.21), vec2(20.79, 31.82)];
const WAREHOUSE_EAVES: f32 = 9.6;

impl Taproom {
    /// What an eye sees from here, if it is within. The house stands at `house`.
    pub(crate) fn prospect(&self, house: Vec3, eye: Vec3) -> Option<Prospect> {
        let from = eye - house;
        let plan = from.xz();
        self.holds(vec3(plan.dot(ALONG), from.y, plan.dot(INTO)))
            .then(|| self.outlook(house))
    }

    /// Is this eye under the boards, and clear of the walls? In the coordinates of the house.
    fn holds(&self, eye: Vec3) -> bool {
        let Self(up) = *self;
        let plan = eye.xz();
        let at = |part: Rect, y: [f32; 2]| part.contains(plan) && (y[0]..y[1]).contains(&eye.y);
        at(ROOM.inflate(-0.1), [up + 0.10, up + 3.00])
            || at(PASSAGE.inflate(-0.1), [0.10, up + 2.45])
            // Between the two.
            || at(Rect::new(9.45, 17.70, 10.55, 18.35), [up + 0.10, up + 2.10])
            || rooms::holds(eye, up > 0.0)
    }

    fn outlook(&self, house: Vec3) -> Prospect {
        let Self(up) = *self;
        let way = |plan: Vec2| vec3(plan.x, 0.0, plan.y);
        let at = |x: f32, y: f32, z: f32| house + way(ALONG * x + INTO * z) + Vec3::Y * y;
        // The one with the room goes up with it, and the passage up to it.
        let blocks = BLOCKS.map(|block| {
            std::array::from_fn(|i| {
                let [x, y, z] = [0, 1, 2].map(|axis| block[(i >> axis) & 1][axis]);
                at(x, if y > 0.0 { y + up } else { y }, z)
            })
        });
        let eaves = WAREHOUSE.map(|plan| at(plan.x, WAREHOUSE_EAVES, plan.y));
        let doors = HOLES.iter().copied().filter(|hole| !hole.has_glass());
        let doors = doors.chain(rooms::looks_out()).map(|hole| {
            let lift = if hole.of_the_room { up } else { 0.0 };
            let ([from, to], [low, high]) = (hole.along, hole.y.map(|y| y + lift));
            let corner = |along: f32, y: f32| match hole.edge {
                0 => at(along, y, 0.0),
                1 => at(SIZE.x, y, along),
                2 => at(SIZE.x - along, y, SIZE.y),
                _ => at(0.0, y, SIZE.y - along),
            };
            WayOut {
                corners: [
                    corner(from, low),
                    corner(to, low),
                    corner(to, high),
                    corner(from, high),
                ],
                out: way(match hole.edge {
                    0 => -INTO,
                    1 => ALONG,
                    2 => INTO,
                    _ => -ALONG,
                }),
                over_the_way: (hole.edge == 2).then_some(eaves),
            }
        });
        Prospect {
            blocks,
            doors: doors.collect(),
        }
    }
}

/// Six pixels on a screen of 1080 lines.
const LEAST: f32 = 0.008;

fn leave_out_the_room(
    sight: Res<rooms::InSight>,
    mut room: Query<&mut Visibility, With<Within>>,
) {
    for mut visibility in &mut room {
        visibility.set_if_neq(if sight.sees_the_taproom() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// So many cd/m² are just white to the camera.
const WHITE: f32 = 8_558.0;
/// What the camera makes of a white wall in the shade, for each cd/m² of the shade. Measured in
/// pictures of the game, a little under what the light of the surroundings gives on a flat wall.
const SHADE: f32 = 0.40 / WHITE;
/// The same for what the street throws in while the sun is on it.
const THROWN_IN: LinearRgba = LinearRgba::rgb(1.25, 1.15, 0.98);

/// The light of the sky and the street on a wall just outside. The shade of the day is a little
/// deeper once one is in the room (`is_in_deep_shade`), as for an eye that grows used to it.
fn sky(ambient: &GlobalAmbientLight, sun: f32) -> LinearRgba {
    let shade = ambient.color.to_linear() * (ambient.brightness * SHADE);
    (shade + THROWN_IN * sun).with_alpha(1.0)
}

fn follow_the_sky(
    ambient: Option<Res<GlobalAmbientLight>>,
    sun: Query<&DirectionalLight, With<Sun>>,
    skylit: Option<Res<Skylit>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    room: Query<&Visibility, Or<(With<Within>, With<loft::Upstairs>, With<rooms::Beyond>)>>,
    mut outside: ResMut<all_round::Outside>,
    mut last: Local<Option<LinearRgba>>,
) {
    let (Some(ambient), Some(skylit), Some(mut materials)) = (ambient, skylit, materials) else {
        return;
    };
    if room.iter().all(|seen| *seen == Visibility::Hidden) {
        return;
    }
    // The moon is the same lamp, with up to a sixth of the strength of the sun, and throws in
    // nothing: `weather/render/moon.rs`.
    let sun = sun.single().map_or(0.0, |sun| sun.illuminance);
    let sun = ((sun / lux::RAW_SUNLIGHT - 0.17) / 0.83).clamp(0.0, 1.0);
    let now = sky(&ambient, sun);
    // In steps that nobody sees, so that the materials are not made anew with every frame.
    let near = |old: LinearRgba| {
        let off = (now.to_vec4() - old.to_vec4()).abs().max_element();
        off < 0.01 * now.to_vec4().truncate().max_element()
    };
    if last.is_some_and(near) {
        return;
    }
    for material in &skylit.0 {
        if let Some(mut material) = materials.get_mut(material) {
            material.base_color = now.into();
        }
    }
    *last = Some(now);
    outside.0 = now.to_vec3();
}
