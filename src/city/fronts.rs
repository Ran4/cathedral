//! The fronts that houses carry out over their street: storeys of oak and plaster under gables of
//! their own, with awnings, gates, stalls and beams with loads, and what goes from house to house.
//!
//! [`STREETS`] has the streets. `scripts/tally/fronts.py` makes the form of each from its table in
//! `scripts/tally/streets.py`, and a new street is a new row in both. The house behind a front is
//! that of the plan, but its wall on the street has only the windows that are seen, and it has no
//! storeys of its own that step out. A front goes up and down with its house. What stands on the
//! ground is made for each city, since a street can slope or lie higher than the floors beside it
//! in the one that climbs.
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
    pack::{self, Batch, Front, Fronts},
    stable_hash,
    tally::Stuff,
    terrain_trial::View,
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{ivec2, vec2},
    prelude::*,
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};

/// A street whose houses carry fronts: what its meshes are called, and its file.
struct Street {
    name: &'static str,
    pack: &'static [u8],
}

const STREETS: [Street; 1] = [Street {
    name: "the Cut",
    pack: include_bytes!("../../assets/places/the_cut.bin"),
}];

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
/// The picture of these tiles is lighter than that of the roofs of the city. Times this and the
/// colour of the roof behind, one goes on from the other.
const TILES: [f32; 3] = [0.361, 0.382, 0.343];
/// Their signs would hang in the joists of the front.
const SIGNLESS: [&str; 1] = ["omb_f0010"];
/// The roofs are looked up in squares of this side.
const SQUARE_M: f32 = 8.0;
/// Small things are gone where the haze has them.
const FAR_M: std::ops::Range<f32> = 190.0..220.0;

/// What one asks about while the houses are built.
#[derive(Default)]
struct Known {
    /// The fronts without their meshes, by their houses.
    houses: HashMap<&'static str, Vec<Front>>,
    /// The houses on each side of each street, in the order they stand in there.
    rows: Vec<Vec<&'static str>>,
}

static KNOWN: LazyLock<Known> = LazyLock::new(|| {
    let mut known = Known::default();
    for street in &STREETS {
        let mut sides = [Vec::new(), Vec::new()];
        let mut first = None;
        for mut front in pack::fronts(street.pack, street.name).fronts {
            front.batches = Vec::new();
            let side = usize::from(first.get_or_insert(front.out).dot(front.out) < 0.0);
            if !sides[side].contains(&front.house) {
                sides[side].push(front.house);
            }
            known.houses.entry(front.house).or_default().push(front);
        }
        known.rows.extend(sides);
    }
    known
});

impl Front {
    /// Which way `along` goes, with the street before one: `out` a quarter of a turn on.
    fn on(&self) -> Vec2 {
        vec2(-self.out.y, self.out.x)
    }

    /// A place on the map from how far along the wall it is and how far out.
    fn place(&self, along: f32, out: f32) -> Vec2 {
        self.middle + self.on() * along + self.out * out
    }

    /// The other way round.
    fn along_and_out(&self, at: Vec2) -> [f32; 2] {
        let from = at - self.middle;
        [from.dot(self.on()), from.dot(self.out)]
    }
}

/// The pieces of one house.
fn of(id: &str) -> &'static [Front] {
    KNOWN.houses.get(id).map_or(&[], Vec::as_slice)
}

/// The city that is built. A house with a front is lifted in the one that climbs.
fn city(house: &str, trial: Option<&View>) -> u32 {
    match trial {
        Some(view) if view.town_lift(house) > 0.0 => TERRACES,
        _ => LEVEL,
    }
}

/// Has the house a front?
pub(super) fn fronted(id: &str) -> bool {
    !of(id).is_empty()
}

/// Is this the wall of a house with a front that the front hangs on?
pub(super) fn on_street(building: &Building, edge: usize) -> bool {
    of(&building.id)
        .first()
        .is_some_and(|front| front.edge == edge)
}

/// Does a window here look out over the street, from a house with a front?
pub(super) fn over_the_street(id: &str, at: Vec2) -> bool {
    of(id)
        .first()
        .is_some_and(|front| front.along_and_out(at)[1] > -0.3)
}

/// The houses with a front, in the order they stand in on each side of each street.
pub(super) fn rows() -> &'static [Vec<&'static str>] {
    &KNOWN.rows
}

/// How many gables the front of a house has. From the street each of them looks like a house.
pub(super) fn gables(id: &str) -> usize {
    let whole = of(id).iter();
    let whole = whole.filter(|front| front.cities == LEVEL | TERRACES);
    whole.map(|front| front.tents.len()).sum()
}

/// Would the sign of the house hang in its front?
pub(super) fn hides_the_sign(building: &Building) -> bool {
    SIGNLESS.contains(&building.id.as_str())
}

/// The wall of a house that its front hangs on: which it is, its first corner and the way along it.
fn wall(building: &Building) -> Option<(usize, Vec2, Vec2)> {
    let edge = of(&building.id).first()?.edge;
    let ring = &building.polygon;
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
    let city = city(&building.id, trial);
    let fronts = of(&building.id).iter();
    for front in fronts.filter(|front| front.cities & city != 0) {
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
    let fronts = of(&building.id);
    let Some((edge, corner, on)) = wall(building) else {
        return;
    };
    let city = city(&building.id, trial);
    let row = &mut openings[edge];
    for front in fronts.iter().filter(|front| front.cities & city != 0) {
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
    for front in fronts {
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
                front.on(),
                front.out,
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
struct Tent {
    /// The middle of the wall of its house, and which way is out.
    middle: Vec2,
    out: Vec2,
    /// From and to along the wall, and out from it.
    along: [f32; 2],
    away: [f32; 2],
    /// Where its ridge is and how high, and how the roof falls from there.
    ridge: [f32; 2],
    slope: f32,
}

impl Tent {
    /// How high the rain ends on it at this place.
    fn over(&self, at: Vec2) -> Option<f32> {
        let from = at - self.middle;
        let (along, away) = (from.dot(vec2(-self.out.y, self.out.x)), from.dot(self.out));
        let within = |[a, b]: [f32; 2], x: f32| (a..=b).contains(&x);
        (within(self.along, along) && within(self.away, away))
            .then(|| self.ridge[1] - self.slope * (along - self.ridge[0]).abs())
    }
}

/// The roofs of all the fronts, by the squares that they reach into.
#[derive(Clone)]
pub(crate) struct Roofs(HashMap<IVec2, Vec<Tent>>);

impl Roofs {
    /// Those of the level city, or of the one that climbs.
    pub(crate) fn new(terraced: bool) -> Self {
        let city = if terraced { TERRACES } else { LEVEL };
        let lifts = terraced.then(|| column(TERRACED, "floor", FLOORS));
        let mut squares = HashMap::<_, Vec<_>>::new();
        let fronts = KNOWN.houses.values().flatten();
        for front in fronts.filter(|front| front.cities & city != 0) {
            let floor = lifts
                .as_ref()
                .map_or(0.0, |lifts| lifts[front.house] as f32);
            for &[from, to, ridge, near, far, high, slope] in &front.tents {
                let tent = Tent {
                    middle: front.middle,
                    out: front.out,
                    along: [from, to],
                    away: [near, far],
                    ridge: [ridge, high + floor],
                    slope,
                };
                let corners = [(from, near), (from, far), (to, near), (to, far)]
                    .map(|(along, out)| front.place(along, out));
                let [min, max] = [
                    corners.into_iter().reduce(Vec2::min).unwrap(),
                    corners.into_iter().reduce(Vec2::max).unwrap(),
                ]
                .map(square);
                for x in min.x..=max.x {
                    for z in min.y..=max.y {
                        squares.entry(ivec2(x, z)).or_default().push(tent);
                    }
                }
            }
        }
        Self(squares)
    }

    /// How high the rain ends on them at this place.
    pub(crate) fn over(&self, x: f32, z: f32) -> Option<f32> {
        let at = vec2(x, z);
        let tents = self.0.get(&square(at))?;
        tents
            .iter()
            .filter_map(|tent| tent.over(at))
            .reduce(f32::max)
    }
}

fn square(at: Vec2) -> IVec2 {
    (at / SQUARE_M).floor().as_ivec2()
}

/// One mesh of a street: all of a material along a stretch of it.
struct Length {
    /// Where the mesh counts from on the map.
    middle: Vec2,
    material: &'static str,
    mesh: MeshData,
    tangents: Vec<[f32; 4]>,
}

/// The meshes of the fronts of a street, with their corners at the height of their houses.
fn lengths(street: &Street, plan: &CityPlan, trial: Option<&View>) -> Vec<Length> {
    let Fronts { middle, fronts, .. } = pack::fronts(street.pack, street.name);
    // Where each stretch has its middle, in both cities.
    let mut stretches = BTreeMap::<_, (Vec2, f32)>::new();
    for front in &fronts {
        let (sum, count) = stretches.entry(front.stretch).or_default();
        *sum += front.middle;
        *count += 1.0;
    }
    let mut lengths = BTreeMap::<_, Length>::new();
    for front in fronts {
        if front.cities & city(front.house, trial) == 0 {
            continue;
        }
        let house = plan.buildings.iter().find(|house| house.id == front.house);
        let look = Look::of(house.unwrap_or_else(|| panic!("no {}", front.house)));
        let lift = trial.map_or(0.0, |view| view.town_lift(front.house));
        let (sum, count) = stretches[&front.stretch];
        let from = sum / count;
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
            let length = lengths
                .entry((front.stretch, name))
                .or_insert_with(|| Length {
                    middle: from,
                    material: name,
                    mesh: MeshData::default(),
                    tangents: Vec::new(),
                });
            let (all, step) = (&mut length.mesh, middle - from);
            let first = all.positions.len() as u32;
            let places = mesh.positions.iter();
            all.positions
                .extend(places.map(|&[x, y, z]| [x + step.x, y + lift, z + step.y]));
            all.normals.extend(mesh.normals);
            all.uvs.extend(mesh.uvs);
            all.colors.extend(mesh.colors.iter().map(|&[r, g, b, a]| {
                let [red, green, blue] = dye;
                [r * red, g * green, b * blue, a]
            }));
            all.indices.extend(mesh.indices.iter().map(|k| k + first));
            length.tangents.extend(tangents);
        }
    }
    lengths.into_values().collect()
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &mut Assets<Mesh>,
    city: &CityMaterials,
    stuff: &Stuff,
    plan: &CityPlan,
    trial: Option<&View>,
) {
    for street in &STREETS {
        for length in lengths(street, plan, trial) {
            // Whether it throws a shadow, and whether it is seen from far away.
            let (material, title, shadow, far) = match length.material {
                "oak" => (&stuff.oak, "oak", true, true),
                "plaster" => (&city.plaster, "plaster", true, true),
                "tile" => (&stuff.tile, "tiles", true, true),
                "cloth" => (&city.canvas, "awnings", true, true),
                "sack" => (&stuff.sacking, "loads", true, false),
                "cut" => (&stuff.cut, "stones", false, true),
                "dark" => (&stuff.dark, "dark", false, true),
                "stone" => (&city.fieldstone, "rubble", false, true),
                "paint" => (&city.sign_paint, "signs", false, true),
                "clay" => (&stuff.clay, "jars", false, false),
                "rope" => (&city.linen, "ropes", false, false),
                "iron" => (&city.iron, "ironwork", false, false),
                other => panic!("no material for {other}"),
            };
            let mesh = length
                .mesh
                .into_mesh()
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, length.tangents);
            let mut batch = commands.spawn((
                Name::new(format!("Front of {}: {title}", street.name)),
                Mesh3d(assets.add(mesh)),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(length.middle.extend(0.0).xzy()),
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
}
