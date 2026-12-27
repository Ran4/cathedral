//! Maren's Green, the fish market between the Eel Bridge and Saint Maren's.
//!
//! The plan has bare ground here, with stalls and a few posts. The lore has a fish hall with steps,
//! smoke sheds behind it, lofts over it that lean out over the lane, and the open gate of the
//! warehouse of the Moorings on the other side. The hall, the lofts and the sheds are new houses.
//! The gate is cut out of [`WAREHOUSE`].
//!
//! `scripts/green` makes the form, shades it and packs it with its solids. The square is level in both
//! cities, so all of it stands on one height. The warehouse has a floor of its own, which lies lower
//! in the city that climbs, but its room is even with the square.
//!
//! The streets were baked before all this and stay as they were. Nobody's way goes through any of
//! it (`tests.rs`), and only the player goes into the hall and the warehouse.
//!
//! `CATHEDRAL_NO_GREEN=1` draws none of it, to measure what it costs. It stops a body all the same.

#[cfg(test)]
mod tests;

use super::{
    Building, CityMaterials, FacadeOpening, OpeningKind, add_footprint_colliders,
    fronts::{self, Gate, Lit},
    pack::{self, Batch, Pack},
    smoke, stable_hash,
    tally::Stuff,
    terrain_trial::View,
    wickmarket,
};
use crate::{controller::CollisionWorld, weather::CoverMaterial};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};

pub(super) const WAREHOUSE: &str = "named_moorings_3";
/// Its wall to the square. All lengths along it are from its first corner.
const EDGE: usize = 1;
/// The racks of the plan that have others in their place, with fish on them. The first of the four
/// stands within the wall of the charnel house and stays.
pub(super) const RACKS: [&str; 3] = ["maren_fixture_02", "maren_fixture_03", "maren_fixture_04"];
/// The form counts from here, and up from the square.
const PLACE: Vec2 = vec2(-214.0, -255.0);
/// The leaves of the gate are folded back against the wall and reach so far from its middle.
const LEAVES_M: f32 = 5.0;
/// The loft over the gate: how far it goes to the sides, and between what heights.
const LOFT_M: f32 = 4.1;
const LOFT_Y: [f32; 2] = [4.2, 12.2];
/// How far in the room behind the gate goes, with a wall, and how high it is, with a sill.
const ROOM_M: [f32; 2] = [8.9, 5.8];
/// What has been put out is gone where the haze has it.
const FAR_M: std::ops::Range<f32> = 125.0..145.0;
/// The roofs, from corner to corner from [`PLACE`], and how high the rain ends on them over the
/// square.
const ROOFS: [([f32; 4], f32, CoverMaterial); 8] = [
    // The lofts with what they lean out, of which the third is the shortest, the sheds, and the
    // boards before the counter.
    ([-25.2, 12.3, -18.8, 21.0], 10.5, CoverMaterial::Tile),
    ([-18.8, 12.3, -6.6, 24.3], 10.5, CoverMaterial::Tile),
    ([-19.8, 24.3, -7.4, 34.4], 6.0, CoverMaterial::Tile),
    ([-13.7, 11.9, -7.9, 12.3], 3.4, CoverMaterial::Timber),
    // The loft over the gate, where it stands out before the wall.
    ([-24.0, -11.0, -21.9, -2.6], 8.4, CoverMaterial::Tile),
    // The boards on posts, and the two racks that have a roof.
    ([-11.0, 0.9, -5.9, 4.6], 2.8, CoverMaterial::Timber),
    ([-6.7, 16.7, -4.4, 22.1], 2.9, CoverMaterial::Timber),
    ([7.0, 27.3, 9.4, 31.9], 2.7, CoverMaterial::Timber),
];

static PACK: &[u8] = include_bytes!("../../assets/places/green.bin");
const MAGIC: &[u8] = b"GREEN001";
/// What the game makes itself, and the solids of the warehouse: a word and numbers. Places are on
/// the map, heights over the square.
const TOLD: &str = include_str!("../../assets/places/green.tsv");
/// What the names of the meshes of all that has been put out begin with.
const WARES: &str = "g_";
const LEVER: &str = "CATHEDRAL_NO_GREEN";

fn pack() -> Pack {
    pack::read(PACK, MAGIC, "green.bin")
}

/// Where the warehouse may be open now, along its wall and into it (`carved.rs`): the room, and the
/// way through the gate.
#[cfg(test)]
pub(super) const OPEN: [[f32; 4]; 2] = [[19.89, 0.49, 28.11, 8.41], [21.64, -0.01, 26.36, 0.51]];

/// From a place on the map to one along the wall of the gate and into the house.
#[cfg(test)]
pub(super) fn own(at: Vec2) -> Vec2 {
    const CORNER: Vec2 = vec2(-237.000_05, -285.742_17);
    const ALONG: Vec2 = vec2(-0.034_899_5, 0.999_390_8);
    let from = at - CORNER;
    vec2(from.dot(ALONG), from.dot(vec2(-ALONG.y, ALONG.x)))
}

/// The numbers after a word, of every line that begins with it.
fn told(what: &str) -> impl Iterator<Item = Vec<f32>> + '_ {
    let lines = TOLD.lines().map(|line| line.split('\t'));
    let lines = lines.filter_map(move |mut line| (line.next() == Some(what)).then_some(line));
    lines.map(|line| line.map(|n| n.parse().unwrap()).collect())
}

/// How high the square lies.
fn square(trial: Option<&View>) -> f32 {
    trial.map_or(0.0, |view| view.ground(PLACE))
}

/// How high it lies over the floor of the warehouse.
fn rise(trial: Option<&View>) -> f32 {
    trial.map_or(0.0, |view| square(trial) - view.town_lift(WAREHOUSE))
}

/// The way through the gate: from and to along the wall, and from and to over the square.
fn hole() -> [f32; 4] {
    let hole = told("hole").next().expect("the warehouse has a gate");
    hole.try_into().expect("four numbers")
}

fn middle() -> f32 {
    let [from, to, ..] = hole();
    (from + to) * 0.5
}

/// Take away the windows that the leaves of the gate and the loft over it hide, before anything is
/// built from them.
pub(super) fn wall_up(
    building: &Building,
    openings: &mut [Vec<FacadeOpening>],
    trial: Option<&View>,
) {
    if building.id != WAREHOUSE {
        return;
    }
    let up = rise(trial);
    let [.., head] = hole();
    // Behind every window there is a dark box as deep as a room. From the next wall some of them
    // would stand out in the room of the gate.
    openings[EDGE + 1].retain(|opening| {
        let near = opening.along - opening.width * 0.5 < ROOM_M[0];
        let low = opening.min_y() < ROOM_M[1] + up;
        !(near && low) || !matches!(opening.kind, OpeningKind::Window { .. })
    });
    openings[EDGE].retain(|opening| {
        let off = (opening.along - middle()).abs() - opening.width * 0.5;
        let by_the_leaves = off < LEAVES_M && opening.min_y() < head + up;
        let [low, high] = LOFT_Y.map(|y| y + up);
        let by_the_loft = off < LOFT_M && opening.max_y() > low && opening.min_y() < high;
        !(by_the_leaves || by_the_loft) || !matches!(opening.kind, OpeningKind::Window { .. })
    });
}

/// The openings of the warehouse with the gate cut out of its wall. A cut has no frame, no leaf and
/// no glass.
pub(super) fn cut(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
    trial: Option<&View>,
) -> Option<Vec<Vec<FacadeOpening>>> {
    if building.id != WAREHOUSE {
        return None;
    }
    let [from, to, low, high] = hole();
    let mut cut = openings.to_vec();
    cut[EDGE].push(FacadeOpening {
        along: (from + to) * 0.5,
        center_y: (low + high) * 0.5 + rise(trial),
        width: to - from,
        height: high - low,
        hash: 0,
        kind: OpeningKind::Door,
    });
    Some(cut)
}

/// The gate is higher than the lowest beam of the wall. That ends at the leaves, which lie flat on
/// the wall where its timbers would be.
pub(super) fn gate(building: &Building, trial: Option<&View>) -> Option<Gate> {
    let [from, to, _, high] = hole();
    let leaves = 2.5;
    (building.id == WAREHOUSE)
        .then(|| Gate::square(EDGE, [from - leaves, to + leaves], high + rise(trial)))
}

/// The part of the wall of the gate, in metres along it, that keeps the arcade of a square: as far
/// as the leaves.
pub(super) fn arcade(building: &Building, edge: usize) -> Option<Vec<[f32; 2]>> {
    (building.id == WAREHOUSE && edge == EDGE).then(|| vec![[0.0, middle() - LEAVES_M - 0.3]])
}

/// The solids of the warehouse with the room in it, in place of the plain one. Says whether this
/// is that house.
pub(super) fn add_solids(
    world: &mut CollisionWorld,
    building: &Building,
    [bottom, top]: [f32; 2],
    trial: Option<&View>,
) -> bool {
    if building.id != WAREHOUSE {
        return false;
    }
    let up = rise(trial);
    for line in told("shell") {
        let (ring, [low, high]) = fronts::prism(&line);
        world.add_convex_prism(&ring, (low + up).max(bottom), high + up);
    }
    if trial.is_some() {
        // The streets of the city that climbs end at the walls of its houses, so the room has a
        // floor of its own.
        add_footprint_colliders(world, &building.polygon, bottom, up);
    }
    let ceiling = told("ceiling").next().expect("the room has a ceiling")[0];
    add_footprint_colliders(world, &building.polygon, ceiling + up, top);
    true
}

/// The new houses, and all that has been put out. The walking net is baked from the solids of
/// `build_city`. All this came later, and leaves the net as it is.
pub(super) fn stand(mut collision_world: ResMut<CollisionWorld>, trial: Option<Res<View>>) {
    let level = square(trial.as_deref());
    for solid in pack().solids {
        let ring = solid.ring.iter();
        let ring: Vec<_> = ring.map(|&[x, z]| [PLACE.x + x, PLACE.y + z]).collect();
        collision_world.add_convex_prism(&ring, solid.low + level, solid.high + level);
    }
}

/// The stacks of the lofts, the louvres of the sheds and the slow fires under the fish, which
/// smoke from morning to curfew.
pub(super) fn smokes(trial: Option<&View>) -> Vec<smoke::ChimneyAnchor> {
    if left_out() {
        return Vec::new();
    }
    let level = square(trial);
    let stacks = told("chimney").map(|at| (at, 1.0));
    let fires = told("smoke").map(|at| {
        let size = at[3];
        (at, size)
    });
    let all = stacks.chain(fires).enumerate();
    let anchors = all.map(|(k, (at, size))| smoke::ChimneyAnchor {
        top: vec3(at[0], at[1] + level, at[2]),
        // Only a seed that four divides is lit.
        seed: stable_hash(&format!("smoke-marens-green-{k}")) & !3,
        early: false,
        cold: false,
        size,
    });
    anchors.collect()
}

/// How high over the street the rain ends, and on what.
pub(crate) fn roof(x: f32, z: f32) -> Option<(f32, CoverMaterial)> {
    let at = vec2(x, z) - PLACE;
    let under = |[x0, z0, x1, z1]: [f32; 4]| (x0..=x1).contains(&at.x) && (z0..=z1).contains(&at.y);
    let mut roofs = ROOFS.into_iter();
    let roof = roofs.find(|&(corners, ..)| under(corners));
    roof.map(|(_, high, material)| (high, material))
}

fn left_out() -> bool {
    std::env::var_os(LEVER).is_some()
}

#[expect(
    clippy::too_many_arguments,
    reason = "the oak is that of the bridge and the glass that of the Wickmarket"
)]
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    city: &CityMaterials,
    stuff: &Stuff,
    chandlery: &wickmarket::Stuff,
    trial: Option<&View>,
) {
    if left_out() {
        info!("[green] {LEVER}: nothing of Maren's Green is drawn");
        return;
    }
    let level = square(trial);
    let place = Transform::from_xyz(PLACE.x, level, PLACE.y);
    let lit = Lit::new(palette, assets);
    let up = |at: &[f32]| vec3(at[0], at[1] + level, at[2]);
    let fires = told("light").map(|at| ("fire", at));
    let lights = fires.chain(told("lamp").map(|at| ("lantern", at)));
    fronts::light_up(
        commands,
        meshes,
        &lit.flame,
        "Maren's Green",
        lights.map(|(what, at)| (what, up(&at), at[3])),
        told("fire").map(|at| (up(&at), [at[3], at[4]])),
    );
    // These are dark by day, unlike the one in the warehouse.
    for at in told("evening") {
        let mut lantern = commands.spawn(wickmarket::lantern(up(&at), at[3], at[4]));
        lantern.insert(Name::new("Maren's Green lantern light"));
    }
    let small = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FAR_M,
        use_aabb: true,
    };
    for Batch {
        name,
        mesh,
        tangents,
    } in pack().batches
    {
        let (name, wares) = match name.strip_prefix(WARES) {
            Some(name) => (name, true),
            None => (name, false),
        };
        // Whether it throws a shadow.
        let (material, title, shadow) = match name {
            "oak" => (&stuff.oak, "oak", true),
            "plaster" => (&city.plaster, "plaster", true),
            "tile" => (&stuff.tile, "tiles", true),
            "stone" => (&city.fieldstone, "rubble", true),
            "sack" => (&stuff.sacking, "bales", true),
            "cut" => (&stuff.cut, "stones", false),
            "dark" => (&stuff.dark, "fish", false),
            "rope" => (&city.linen, "ropes", false),
            "iron" => (&city.iron, "ironwork", false),
            "hearth" => (&lit.hearth, "hall", false),
            "glow" => (&lit.glow, "embers", false),
            "lit" => (&chandlery.lit, "evening lanterns", false),
            "flame" => (&lit.flame, "lantern flames", false),
            other => panic!("no material for {other}"),
        };
        let what = if wares { "wares" } else { "houses" };
        let mesh = mesh
            .into_mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
        let mut batch = commands.spawn((
            Name::new(format!("Maren's Green, {what}: {title}")),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            place,
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if wares {
            batch.insert(small.clone());
        }
    }
}
