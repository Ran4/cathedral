//! The light in the chamber that one rents. Whoever lives there has a candle on the wall, and sets
//! down others where they like, so here the light of the evening is not as it was baked.
//!
//! What was baked is the light of the candle on the wall, with the colour of every surface in it.
//! Another flame gives a corner of the mesh so much more or less than that one as it is nearer or
//! farther, straight before it or at a slant, and behind the table or not.

use super::{CHAMBER, CORNER, Candles, FLOOR, own, told};
use crate::{city::MeshData, smart_actors::ROOMS};
use bevy::prelude::*;
use cathedral_sim::rooms::Surface;

/// What the whitewash and the boards throw back on everything in the room, beside the light that a
/// flame throws straight on a wall a metre away.
const THROWN_BACK: f32 = 0.06;
/// A flame has a breadth, and the corners of the mesh lie some way apart.
const BREADTH: f32 = 0.12;
/// Nothing gets more than so many times the light that it was baked with.
const MOST: f32 = 24.0;
/// A thing lies on what is drawn so far from the flat that the rules know.
const UNEVEN: f32 = 0.13;

/// The chamber as it is drawn.
#[derive(Resource)]
pub(crate) struct Chamber {
    /// How high the floor of the house is over that in `rooms.json`.
    pub(crate) lift: f32,
    /// What one can lay something on: the triangles that look up.
    tops: Vec<[Vec3; 3]>,
    pub(super) evening: Vec<Evening>,
}

/// A mesh that has the light of the candles in its corners.
pub(super) struct Evening {
    mesh: Handle<Mesh>,
    corners: Vec<Corner>,
    colours: Vec<[f32; 4]>,
}

/// A corner of such a mesh, in the house: where it is, which way it looks, and what it has from the
/// candle on the wall.
struct Corner {
    at: Vec3,
    out: Vec3,
    baked: f32,
}

fn corners(at: impl Iterator<Item = (Vec3, Vec3)>) -> Vec<Corner> {
    let (boxes, wall) = (in_the_way(), in_the_house(on_the_wall()));
    let corner = |(at, out): (Vec3, Vec3)| {
        let turned = own(CORNER + out.xz());
        let (at, out) = (in_the_house(at), vec3(turned.x, out.y, turned.y));
        let baked = given(wall, at, out, &boxes);
        Corner { at, out, baked }
    };
    at.map(corner).collect()
}

impl Evening {
    pub(super) fn of(mesh: &MeshData, handle: Handle<Mesh>) -> Self {
        Self {
            mesh: handle,
            corners: corners(
                mesh.positions
                    .iter()
                    .zip(&mesh.normals)
                    .map(|(at, out)| (level(*at), Vec3::from(*out))),
            ),
            colours: mesh.colors.clone(),
        }
    }
}

/// From the file, which counts from the corner of the house, to the map.
fn level([x, y, z]: [f32; 3]) -> Vec3 {
    vec3(x + CORNER.x, y, z + CORNER.y)
}

impl Chamber {
    pub(crate) fn new(lift: f32) -> Self {
        Self {
            lift,
            tops: Vec::new(),
            evening: Vec::new(),
        }
    }

    pub(super) fn lay_on(&mut self, mesh: &MeshData) {
        for corner in mesh.indices.chunks_exact(3) {
            let corner = [0, 1, 2].map(|k| level(mesh.positions[corner[k] as usize]));
            // A corner that two faces share has the normal of one of them, so ask the face.
            let out = (corner[1] - corner[0]).cross(corner[2] - corner[0]);
            if out.normalize_or_zero().y > 0.3 {
                self.tops.push(corner);
            }
        }
    }

    /// How high the thing that is drawn there is, near `about`: a blanket is not as flat as the
    /// rules have it.
    pub(crate) fn top(&self, plan: Vec2, about: f32) -> Option<f32> {
        let over = self.tops.iter().filter_map(|[a, b, c]| {
            let [ab, ac, ap] = [b.xz() - a.xz(), c.xz() - a.xz(), plan - a.xz()];
            let whole = ab.perp_dot(ac);
            if whole.abs() < 1e-9 {
                return None;
            }
            let (s, t) = (ap.perp_dot(ac) / whole, ab.perp_dot(ap) / whole);
            let inside = s >= -1e-3 && t >= -1e-3 && s + t <= 1.001;
            inside.then(|| a.y + (b.y - a.y) * s + (c.y - a.y) * t)
        });
        over.filter(|y| (y - about).abs() < UNEVEN)
            .max_by(f32::total_cmp)
    }
}

/// Where the flame of the candle on the wall is, over the floor of the house on the map.
pub(crate) fn on_the_wall() -> Vec3 {
    let candle = told("candle").find(|row| row[0] as usize == CHAMBER);
    let candle = candle.expect("the chamber has a candle on its wall");
    level([candle[1], candle[2], candle[3]])
}

/// What stands between a flame and a corner, as boxes along the front, up and into the house.
fn in_the_way() -> Vec<[Vec3; 2]> {
    let solid = |flat: &&Surface| flat.id.starts_with("ox_") && flat.id != "ox_floor";
    let flats = ROOMS.surfaces.iter().filter(solid);
    flats
        .map(|flat| {
            let (mut low, mut high) = (flat.min.as_vec3(), flat.max.as_vec3());
            if flat.id == "ox_table" {
                // One sees under it, between the legs.
                low.y = high.y - 0.05;
            }
            // What lies on it has light.
            high.y -= 0.02;
            [low, high]
        })
        .collect()
}

fn in_the_house(at: Vec3) -> Vec3 {
    let plan = own(at.xz());
    vec3(plan.x, at.y, plan.y)
}

fn hidden(from: Vec3, to: Vec3, boxes: &[[Vec3; 2]]) -> bool {
    boxes.iter().any(|[low, high]| {
        let way = to - from;
        let (mut enter, mut leave) = (0.0_f32, 0.97_f32);
        for k in 0..3 {
            if way[k].abs() < 1e-5 {
                if !(low[k]..=high[k]).contains(&from[k]) {
                    return false;
                }
                continue;
            }
            let (a, b) = ((low[k] - from[k]) / way[k], (high[k] - from[k]) / way[k]);
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
        }
        enter < leave
    })
}

/// What a flame at `from` gives a surface at `to` that looks `out`. All in the house.
fn given(from: Vec3, to: Vec3, out: Vec3, boxes: &[[Vec3; 2]]) -> f32 {
    let way = from - to;
    let straight = way.normalize_or_zero().dot(out).max(0.0);
    let straight = if straight > 0.0 && !hidden(from, to, boxes) {
        straight / (way.length_squared() + BREADTH)
    } else {
        0.0
    };
    straight + THROWN_BACK
}

/// How many times the baked light each corner gets, with the candle on the wall as strong as
/// `lodger` and these others.
fn times(corners: &[Corner], lodger: f32, others: &[(Vec3, f32)]) -> Vec<f32> {
    let boxes = in_the_way();
    let others: Vec<_> = others
        .iter()
        .map(|(at, by)| (in_the_house(*at), *by))
        .collect();
    let corner = |corner: &Corner| {
        let other = |(from, by): &(Vec3, f32)| {
            by * given(*from, corner.at, corner.out, &boxes) / corner.baked
        };
        (lodger + others.iter().map(other).sum::<f32>()).min(MOST)
    };
    corners.iter().map(corner).collect()
}

/// Give every corner the light of what burns now. It costs a few milliseconds, when a candle is lit
/// or put out, or the player walks about there with their lantern.
pub(super) fn relight(
    candles: Res<Candles>,
    chamber: Option<Res<Chamber>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut last: Local<Option<(f32, Vec<(Vec3, f32)>)>>,
) {
    let (Some(chamber), Some(mut meshes)) = (chamber, meshes) else {
        return;
    };
    let others = candles.set_down.iter().chain(&candles.lantern);
    let now = (candles.lodger, others.copied().collect::<Vec<_>>());
    if last.as_ref() == Some(&now) {
        return;
    }
    // In the dark nothing of this is drawn, and with the candle on the wall alone it is as baked.
    let (lodger, others) = now.clone();
    *last = Some(now);
    if lodger == 0.0 && others.is_empty() {
        return;
    }
    for part in &chamber.evening {
        let Some(mut mesh) = meshes.get_mut(&part.mesh) else {
            continue;
        };
        let times = times(&part.corners, lodger, &others);
        let light = part.colours.iter().zip(times);
        let colours: Vec<[f32; 4]> = light
            .map(|([r, g, b, a], by)| [r * by, g * by, b * by, *a])
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
}

/// Whether somebody is in the chamber, over the floor of the house on the map.
pub(crate) fn is_within(at: Vec3) -> bool {
    at.y > FLOOR - 0.3 && super::zone(at) == Some(CHAMBER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{
        hungry_ox::loft::{LOFT, MAGIC},
        pack,
    };
    use bevy::math::vec2;

    fn drawn() -> Chamber {
        let mut chamber = Chamber::new(0.0);
        for batch in pack::read(LOFT, MAGIC, "hungry_ox_loft.bin").batches {
            if batch.name.starts_with("4 ") {
                chamber.lay_on(&batch.mesh);
            }
        }
        chamber
    }

    /// The rules know of no mesh, and what one sets down must neither hang in the air nor sink.
    #[test]
    fn what_one_sets_down_lies_on_what_is_drawn() {
        let chamber = drawn();
        let flats: Vec<_> = ROOMS
            .surfaces
            .iter()
            .filter(|flat| flat.id.starts_with("ox_"))
            .collect();
        assert_eq!(flats.len(), 7);
        for flat in flats {
            let (low, high) = (flat.min.as_vec3(), flat.max.as_vec3());
            let frame = flat.frame.expect("the Ox stands askew");
            let off = if flat.id == "ox_bed" { 0.10 } else { 0.03 };
            let mut tried = 0;
            for (i, j) in (0..=8).flat_map(|i| (0..=8).map(move |j| (i, j))) {
                let share = |k: i32| 0.04 + 0.92 * k as f32 / 8.0;
                let u = low.x + (high.x - low.x) * share(i);
                let v = low.z + (high.z - low.z) * share(j);
                let at = frame.place(vec3(u, high.y, v).as_dvec3());
                if !flat.holds(at, 0.05) {
                    continue;
                }
                tried += 1;
                let plan = at.as_vec3().xz();
                let top = chamber.top(plan, high.y);
                let top = top.unwrap_or_else(|| panic!("nothing under {} at {u}, {v}", flat.id));
                assert!((top - high.y).abs() < off, "{} at {u}, {v}: {top}", flat.id);
            }
            assert!(tried > 20, "{}: {tried}", flat.id);
        }
    }

    /// A candle on the table lights the table and the wall by it, and not what is under the table.
    #[test]
    fn a_candle_on_the_table_lights_what_is_round_it() {
        let at = |u: f32, y: f32, v: f32| {
            let plan = CORNER + super::super::ALONG * u + super::super::INTO * v;
            vec3(plan.x, y, plan.y)
        };
        let flame = at(19.1, 4.64 + 0.22, 24.2);
        let up = Vec3::Y;
        let places = [
            at(19.0, 4.64, 24.0),
            at(17.6, 3.9, 24.2),
            at(19.1, 3.9, 24.2),
            at(15.2, 3.9, 21.5),
        ];
        let corners = corners(places.map(|at| (at, up)).into_iter());
        let alone = times(&corners, 1.0, &[]);
        assert_eq!(alone, [1.0; 4], "the one on the wall is as it was baked");
        let other = times(&corners, 0.0, &[(flame, 1.0)]);
        assert!(other[0] > 3.0, "on the table: {other:?}");
        assert!(other[0] > other[1] && other[1] > other[2], "{other:?}");
        // There it has what the walls throw back, as it has of the one on the wall.
        assert!(other[2] < 1.1, "under it: {other:?}");
        let both = times(&corners, 1.0, &[(flame, 1.0)]);
        for (both, other) in both.iter().zip(&other) {
            assert!((both - other - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn the_candle_on_the_wall_is_by_the_window() {
        let wall = on_the_wall();
        assert!(is_within(wall - Vec3::Y));
        let plan = own(wall.xz());
        assert!(plan.distance(vec2(19.45, 25.15)) < 0.02, "{plan}");
    }
}
