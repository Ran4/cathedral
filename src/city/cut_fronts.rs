//! The fronts that the houses along the Cut carry out over its banks: storeys of oak and plaster
//! under gables of their own, with awnings, gates, stalls and beams with loads, and the bridge of
//! timber from house to house.
//!
//! `scripts/tally/cut.py` makes the form. The house behind a front is that of the plan, but its wall
//! on the street has only the windows that are seen, and it has no storeys of its own that step out.
//! A front goes up and down with its house. What stands on the ground is made for each city, since
//! the street lies up to a metre over the floors on its west side in the one that climbs.
//!
//! Nothing here stops a body, so no way through the city is another than it was: whatever is lower
//! than 2.6 m lies within a hand of the wall (`tests.rs`).

#[cfg(test)]
mod tests;

use super::{
    Building, Chamber, CityMaterials, CityPlan, FacadeOpening, MeshData, OPENING_DEPTH,
    OpeningKind, ROOM_DEPTH, add_pane,
    foundations::{FLOORS, TERRACED, column},
    gator::Look,
    pack::{self, Batch, Front},
    stable_hash,
    tally::Stuff,
    terrain_trial::View,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{vec2, vec3},
    prelude::*,
};
use std::{collections::BTreeMap, sync::LazyLock};

/// The middle of the street. The fronts count from here.
const MIDDLE_X: f32 = -213.5;
/// The bits of the two cities in `Front::cities`.
const LEVEL: u32 = 1;
const TERRACES: u32 = 2;
/// The windows of a house above this are behind its front.
const UPSTAIRS_M: f32 = 3.2;
/// The sill and the shutters of a window reach this far beside it.
const BESIDE_M: f32 = 0.15;
/// The course of stone under the plaster ends this far inside what a gate or a stall covers of the
/// wall, so that their frames hide its ends.
const COURSE_IN_M: f32 = 0.25;
/// One mesh of each material for so much of the street.
const STRETCH_M: f32 = 60.0;
/// The picture of these tiles is lighter than that of the roofs of the city. Times this and the
/// colour of the roof behind, one goes on from the other.
const TILES: [f32; 3] = [0.361, 0.382, 0.343];
/// Its sign would hang in the joists of the front.
const SIGNLESS: &str = "omb_f0010";
/// Small things are gone where the haze has them.
const FAR_M: std::ops::Range<f32> = 190.0..220.0;

static PACK: &[u8] = include_bytes!("../../assets/places/the_cut.bin");
/// The fronts without their meshes: what one asks about while the houses are built.
static FRONTS: LazyLock<Vec<Front>> = LazyLock::new(|| {
    let mut fronts = pack::fronts(PACK);
    for front in &mut fronts {
        front.batches = Vec::new();
    }
    fronts
});

impl Front {
    /// Which way is out over the street: 1 for the west side, whose walls look east.
    fn way(&self) -> f32 {
        (MIDDLE_X - self.face).signum()
    }

    /// A place on the map from how far along the wall it is and how far out.
    fn place(&self, along: f32, out: f32) -> Vec2 {
        vec2(self.face, self.middle) + self.way() * vec2(out, along)
    }

    /// The other way round.
    fn along_and_out(&self, at: Vec2) -> [f32; 2] {
        let from = self.way() * (at - vec2(self.face, self.middle));
        [from.y, from.x]
    }
}

/// The pieces of one house.
fn of(id: &str) -> impl Iterator<Item = &'static Front> {
    FRONTS.iter().filter(move |front| front.house == id)
}

/// The city that is built. All these houses are lifted in the one that climbs.
fn city(trial: Option<&View>) -> u32 {
    match trial {
        Some(view) if view.town_lift(FRONTS[0].house) > 0.0 => TERRACES,
        _ => LEVEL,
    }
}

/// Has the house a front?
pub(super) fn fronted(id: &str) -> bool {
    of(id).next().is_some()
}

/// Is this the wall of a house with a front that the front hangs on?
pub(super) fn on_street(building: &Building, edge: usize) -> bool {
    let corner = |k: usize| building.polygon[(edge + k) % building.polygon.len()][0];
    of(&building.id)
        .next()
        .is_some_and(|front| corner(0) == front.face && corner(1) == front.face)
}

/// Does a window here look out over the street, from a house with a front?
pub(super) fn over_the_street(id: &str, at: Vec2) -> bool {
    (at.x - MIDDLE_X).abs() < 12.0 && fronted(id)
}

/// The houses with a front, in the order they stand in on each side of the street.
pub(super) fn rows() -> [Vec<&'static str>; 2] {
    [-1.0, 1.0].map(|way| {
        let mut row: Vec<_> = FRONTS.iter().filter(|front| front.way() == way).collect();
        row.sort_by(|a, b| b.middle.total_cmp(&a.middle));
        row.dedup_by_key(|front| front.house);
        row.into_iter().map(|front| front.house).collect()
    })
}

/// How many gables the front of a house has. From the street each of them looks like a house.
pub(super) fn gables(id: &str) -> usize {
    let whole = of(id).filter(|front| front.cities == LEVEL | TERRACES);
    whole.map(|front| front.tents.len()).sum()
}

/// Would the sign of the house hang in its front?
pub(super) fn hides_the_sign(building: &Building) -> bool {
    building.id == SIGNLESS
}

/// The wall of a house that its front hangs on: which it is, its first corner and the way along it.
fn wall(building: &Building) -> Option<(usize, Vec2, Vec2)> {
    let ring = &building.polygon;
    let edge = (0..ring.len()).find(|&edge| on_street(building, edge))?;
    let [corner, next] = [0, 1].map(|k| Vec2::from_array(ring[(edge + k) % ring.len()]));
    Some((edge, corner, (next - corner).normalize()))
}

/// What the course of stone under the plaster of a house does not cross: its openings, and the gates
/// and the stalls before its wall.
pub(super) fn stops(
    building: &Building,
    openings: &[Vec<FacadeOpening>],
    trial: Option<&View>,
) -> Vec<Vec<FacadeOpening>> {
    let mut stops = openings.to_vec();
    let Some((edge, corner, on)) = wall(building) else {
        return stops;
    };
    let city = city(trial);
    for front in of(&building.id).filter(|front| front.cities & city != 0) {
        for &[from, to, low, high] in &front.covered {
            stops[edge].push(FacadeOpening {
                along: (front.place((from + to) * 0.5, 0.0) - corner).dot(on),
                center_y: (low + high) * 0.5,
                width: to - from - 2.0 * COURSE_IN_M,
                height: high - low,
                hash: 0,
                kind: OpeningKind::Door,
            });
        }
    }
    stops
}

/// Take away the windows that nobody sees behind a front, a gate or a stall, and set those of the
/// wall under a high front, before anything is built from them.
pub(super) fn wall_up(
    building: &Building,
    openings: &mut [Vec<FacadeOpening>],
    trial: Option<&View>,
) {
    let Some((edge, corner, on)) = wall(building) else {
        return;
    };
    let city = city(trial);
    let row = &mut openings[edge];
    for front in of(&building.id).filter(|front| front.cities & city != 0) {
        row.retain(|opening| {
            let [along, _] = front.along_and_out(corner + on * opening.along);
            let half = opening.width * 0.5 + BESIDE_M;
            let hidden = front.covered.iter().any(|&[from, to, low, high]| {
                along + half > from
                    && along - half < to
                    && opening.max_y() + BESIDE_M > low
                    && opening.min_y() - BESIDE_M < high
            });
            let window = matches!(opening.kind, OpeningKind::Window { .. });
            !window || !(hidden || opening.max_y() > UPSTAIRS_M)
        });
    }
    for front in of(&building.id) {
        for (k, &[along, foot, width, height, out, _]) in front.panes.iter().enumerate() {
            if out == 0.0 {
                row.push(FacadeOpening {
                    along: (front.place(along, 0.0) - corner).dot(on),
                    center_y: foot + height * 0.5,
                    width,
                    height,
                    hash: stable_hash(&format!("front-{}-{k}", building.id)),
                    kind: OpeningKind::Window { shutters: false },
                });
            }
        }
    }
}

/// The glass of the windows in the front and the rooms behind it, over the floor of the house. The
/// frames are in the pack.
pub(super) fn glaze(windows: &mut MeshData, rooms: &mut MeshData, building: &Building) {
    for front in of(&building.id) {
        for (k, &[along, foot, width, height, out, room]) in front.panes.iter().enumerate() {
            if out == 0.0 {
                continue;
            }
            let opening = FacadeOpening {
                along,
                center_y: foot + height * 0.5,
                width,
                height,
                hash: stable_hash(&format!("front-{}-{k}", building.id)),
                kind: OpeningKind::Window { shutters: false },
            };
            let face = out + OPENING_DEPTH;
            add_pane(
                windows,
                rooms,
                front.place(along, face),
                front.way() * Vec2::Y,
                front.way() * Vec2::X,
                &opening,
                // The rooms of a pair do not go into each other. They end before the wall behind, and
                // over the boards that one sees from the bank.
                Chamber {
                    beside: 0.08,
                    below: 0.5,
                    depth: ROOM_DEPTH.min(OPENING_DEPTH + room),
                },
            );
        }
    }
}

/// The roof of a front or the deck of the bridge, as the rain meets it.
#[derive(Clone, Copy)]
pub(crate) struct Tent {
    min: Vec2,
    max: Vec2,
    /// Where its ridge is and how high, and how the roof falls from there.
    ridge: Vec2,
    slope: f32,
}

impl Tent {
    /// How high the rain ends on it at this place.
    pub(crate) fn over(&self, x: f32, z: f32) -> Option<f32> {
        let under =
            (self.min.x..=self.max.x).contains(&x) && (self.min.y..=self.max.y).contains(&z);
        under.then(|| self.ridge.y - self.slope * (z - self.ridge.x).abs())
    }
}

/// All of them, in the level city or in the one that climbs.
pub(crate) fn roofs(terraced: bool) -> Vec<Tent> {
    let city = if terraced { TERRACES } else { LEVEL };
    let lifts = terraced.then(|| column(TERRACED, "floor", FLOORS));
    let mut roofs = Vec::new();
    for front in FRONTS.iter().filter(|front| front.cities & city != 0) {
        let floor = lifts
            .as_ref()
            .map_or(0.0, |lifts| lifts[front.house] as f32);
        for &[from, to, ridge, near, far, high, slope] in &front.tents {
            let [a, b] = [front.place(from, near), front.place(to, far)];
            roofs.push(Tent {
                min: a.min(b),
                max: a.max(b),
                ridge: vec2(front.place(ridge, 0.0).y, high + floor),
                slope,
            });
        }
    }
    roofs
}

/// The meshes of the fronts, one of each material for each stretch of the street, with their corners
/// at the height of their houses. The stretch and the material, the mesh and its tangents.
fn meshes(
    plan: &CityPlan,
    trial: Option<&View>,
) -> Vec<(i32, &'static str, MeshData, Vec<[f32; 4]>)> {
    let city = city(trial);
    let mut stretches = BTreeMap::<_, (MeshData, Vec<[f32; 4]>)>::new();
    for front in pack::fronts(PACK) {
        if front.cities & city == 0 {
            continue;
        }
        let house = plan.buildings.iter().find(|house| house.id == front.house);
        let house = house.unwrap_or_else(|| panic!("no {}", front.house));
        let lift = trial.map_or(0.0, |view| view.town_lift(front.house));
        let stretch = (front.middle / STRETCH_M).floor() as i32;
        let from = middle_of(stretch);
        let look = Look::of(house);
        for Batch {
            name,
            mesh,
            tangents,
        } in front.batches
        {
            // The tiles go on from the roof of the house, and the stones are those of its foot.
            let dye = match name {
                "tile" => [0, 1, 2].map(|k| look.roof[k] * TILES[k]),
                "stone" => look.stone,
                _ => [1.0; 3],
            };
            let (all, ways) = stretches.entry((stretch, name)).or_default();
            let first = all.positions.len() as u32;
            let places = mesh.positions.iter();
            all.positions
                .extend(places.map(|&[x, y, z]| [x, y + lift, z - from]));
            all.normals.extend(mesh.normals);
            all.uvs.extend(mesh.uvs);
            all.colors.extend(mesh.colors.iter().map(|&[r, g, b, a]| {
                let [red, green, blue] = dye;
                [r * red, g * green, b * blue, a]
            }));
            all.indices.extend(mesh.indices.iter().map(|k| k + first));
            ways.extend(tangents);
        }
    }
    let one = |((stretch, name), (mesh, ways))| (stretch, name, mesh, ways);
    stretches.into_iter().map(one).collect()
}

fn middle_of(stretch: i32) -> f32 {
    (stretch as f32 + 0.5) * STRETCH_M
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &Stuff,
    plan: &CityPlan,
    trial: Option<&View>,
) {
    for (stretch, name, mesh, tangents) in meshes(plan, trial) {
        // Whether it throws a shadow, and whether it is seen from far away.
        let (material, title, shadow, far) = match name {
            "oak" => (&stuff.oak, "Front of the Cut: oak", true, true),
            "plaster" => (&city.plaster, "Front of the Cut: plaster", true, true),
            "tile" => (&stuff.tile, "Front of the Cut: tiles", true, true),
            "cloth" => (&city.canvas, "Front of the Cut: awnings", true, true),
            "sack" => (&stuff.sacking, "Front of the Cut: loads", true, false),
            "cut" => (&stuff.cut, "Front of the Cut: stones", false, true),
            "dark" => (&stuff.dark, "Front of the Cut: dark", false, true),
            "stone" => (&city.fieldstone, "Front of the Cut: rubble", false, true),
            "paint" => (&city.sign_paint, "Front of the Cut: signs", false, true),
            "clay" => (&stuff.clay, "Front of the Cut: jars", false, false),
            "rope" => (&city.linen, "Front of the Cut: ropes", false, false),
            "iron" => (&city.iron, "Front of the Cut: ironwork", false, false),
            other => panic!("no material for {other}"),
        };
        let mesh = mesh.into_mesh();
        let mut batch = commands.spawn((
            Name::new(title),
            Mesh3d(assets.add(mesh.with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(vec3(MIDDLE_X, 0.0, middle_of(stretch))),
        ));
        if !shadow {
            batch.insert(NotShadowCaster);
        }
        if !far {
            batch.insert(VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: FAR_M,
                use_aabb: true,
            });
        }
    }
}
