//! The one street ground of the city, for pictures of all of it. The delivered
//! surface is the soil, and today's paving is cut along its triangles.

use super::{
    BANK_X, View,
    heights::{Z, streets},
    render::{Point, emit, split},
    yards::yards,
};
use crate::city::{
    self, CUT_CENTRE_X, CUT_KERB_OFFSET_M, GROUND_MAX_X, GROUND_MAX_Z, GROUND_MIN_X, GROUND_MIN_Z,
    MeshData,
    foundations::{Place, ROAD, terraced_street},
    plan,
    street_ground::{StreetGround, hatches},
    wall_ground::stand::River,
};
use crate::start;
use bevy::{math::DVec3, prelude::*};
use cathedral_sim::{
    street_surface::{Pad, StreetSurface},
    terrain::Profile,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    panic, thread,
};

#[cfg(test)]
mod tests;

const YARD_ID: u32 = 0x4000_0000;
const YARD_BLEND_M: f64 = 5.;
const CELL_M: f64 = 4.;
const FILL_M: f32 = 2.;
/// The surface has a hole for every house. The soil in there lies this much
/// lower, clear of the landings outside. A level city has no landings, and its
/// walls end at zero, so there the soil goes on below them as it does today.
const UNDER_HOUSES_M: f32 = 1.;
/// Where the bank of the Cut rises, the paving gives up this much of its
/// height. It is then below the flags and below the treads of the water
/// stairs, which are level with the ground at their upper edge. The soil is
/// still lower.
const UNDER_STONE_M: f64 = 0.04;
/// At the edge of the paving its stone goes so far out and so far down, into the soil, so
/// that nobody sees in under it.
pub(in crate::city) const HEM_M: f64 = 0.1;
pub(in crate::city) const HEM_DEEP_M: f32 = 0.09;
/// The pattern goes this much faster out over that edge than over the plan. The edge is seen
/// nearly straight on and the paving inside it aslant, so its stones looked drawn out.
pub(in crate::city) const HEM_PATTERN: f32 = 2.;
/// In the level city the Cut lies so much over the streets that cross it.
const CUT_OVER_M: f32 = 0.002;

pub(super) type Outline = &'static [[f32; 2]];
/// Cobbles of the level city that lead nowhere between the terraces: Cinder Row beyond its
/// stair, Needle on the court of the Dawn Bearer and up to a rail, and West Approach where
/// it lay like a mat before the church.
pub(super) const NO_COBBLES: [Outline; 3] = [
    &[
        [-75.3, 184.0],
        [-73.9, 182.4],
        [-72.2, 182.2],
        [-69.6, 179.8],
        [-43.4, 203.9],
        [-47.7, 208.6],
    ],
    &[
        [-85.54, 193.9],
        [-84.66, 192.7],
        [-51.41, 216.9],
        [-52.29, 218.1],
    ],
    &[[-3.6, 153.4], [3.6, 153.4], [3.6, 157.0], [-3.6, 157.0]],
];
/// The court of the Seraph beyond the walls of her own terrace, to the north and to the south.
const NO_FLAGS: [Outline; 2] = [
    &[
        [52.0, 187.26],
        [66.49, 187.54],
        [69.44, 184.94],
        [71.01, 180.51],
        [74.0, 179.0],
        [79.0, 178.0],
        [90.0, 178.0],
        [90.0, 172.0],
        [52.0, 172.0],
    ],
    &[
        [78.3, 178.0],
        [78.3, 194.4],
        [76.9, 195.8],
        [67.1, 195.8],
        [65.7, 194.4],
        [65.7, 193.0],
        [64.4, 191.8],
        [55.51, 192.99],
        [52.0, 192.5],
        [52.0, 206.0],
        [90.0, 206.0],
        [90.0, 178.0],
    ],
];

pub(super) struct Land {
    surface: StreetSurface,
    /// The height of each vertex.
    top: Vec<f64>,
    /// The same without the raised bank of the Cut, whose flags are drawn by
    /// their own builder.
    street: Vec<f64>,
    metres: Metres,
}

/// The triangles of the street by the metre that they reach into. Everybody who walks asks
/// for the height under their feet twenty times a second, and the squares of the surface
/// itself have eighteen triangles each to look through, and up to 256.
struct Metres {
    /// Where the triangles of each metre begin in `ids`, and where the last ones end.
    first: Vec<u32>,
    ids: Vec<u32>,
}

impl Metres {
    const LOW: Point = [GROUND_MIN_X as f64, GROUND_MIN_Z as f64];
    const SIZE: [usize; 2] = [
        (GROUND_MAX_X - GROUND_MIN_X) as usize + 1,
        (GROUND_MAX_Z - GROUND_MIN_Z) as usize + 1,
    ];

    fn new(triangles: &[(u32, [Point; 3])]) -> Self {
        let reach = |corners: &[Point; 3]| {
            let [xs, zs] = [0, 1].map(|k| {
                let along = corners.map(|p| Self::place(p, k));
                along.into_iter().min().unwrap()..=along.into_iter().max().unwrap()
            });
            xs.flat_map(move |x| zs.clone().map(move |z| x * Self::SIZE[1] + z))
        };
        let mut first = vec![0; Self::SIZE[0] * Self::SIZE[1] + 1];
        for (_, corners) in triangles {
            reach(corners).for_each(|metre| first[metre + 1] += 1);
        }
        for metre in 1..first.len() {
            first[metre] += first[metre - 1];
        }
        // In the order of the surface, so that the first one found is the same there and here.
        let mut next = first.clone();
        let mut ids = vec![0; first[first.len() - 1] as usize];
        for (id, corners) in triangles {
            for metre in reach(corners) {
                ids[next[metre] as usize] = *id;
                next[metre] += 1;
            }
        }
        Self { first, ids }
    }

    /// The number of the metre along an axis. What lies outside is in the outermost one.
    fn place(p: Point, k: usize) -> usize {
        let last = (Self::SIZE[k] - 1) as f64;
        (p[k] - Self::LOW[k]).floor().clamp(0., last) as usize
    }

    fn at(&self, p: Point) -> &[u32] {
        let metre = Self::place(p, 0) * Self::SIZE[1] + Self::place(p, 1);
        &self.ids[self.first[metre] as usize..self.first[metre + 1] as usize]
    }
}

fn cells(points: &[Point]) -> Vec<[i32; 2]> {
    let range = |k: usize| {
        let all = points.iter().map(|p| (p[k] / CELL_M).floor() as i32);
        all.clone().min().unwrap()..=all.max().unwrap()
    };
    let zs = range(1);
    range(0)
        .flat_map(|x| zs.clone().map(move |z| [x, z]))
        .collect()
}

/// The corners of a triangle of the surface, on the plan.
fn corners(surface: &StreetSurface, id: u32) -> [Point; 3] {
    surface.triangles()[id as usize].corners.map(|i| {
        let [x, _, z] = surface.vertices()[i as usize];
        [x, z].map(f64::from)
    })
}

/// Twice the area of a triangle, with the sign of its turn.
fn turn([a, b, c]: [Point; 3]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
}

/// The height at a point of a triangle with these heights at its corners.
fn height([a, b, c]: [Point; 3], heights: [f64; 3], p: Point) -> f64 {
    let shares = [turn([p, b, c]), turn([a, p, c]), turn([a, b, p])];
    let sum: f64 = shares.iter().zip(heights).map(|(s, y)| s * y).sum();
    sum / turn([a, b, c])
}

impl Land {
    pub(super) fn new(profile: Profile, places: &BTreeMap<String, Place>, river: &River) -> Self {
        let yards = yards(profile, river, &|id| places[id].floor as f32);
        let numbered = (YARD_ID..).zip(&yards);
        let pads: Vec<_> = numbered
            .map(|(id, yard)| Pad {
                id,
                support: ROAD,
                xz: &yard.ring,
                world_y: yard.world_y,
                blend_m: YARD_BLEND_M,
            })
            .collect();
        start::done("ground: yards");
        let ground = match profile {
            Profile::City => terraced_street(places, &pads),
            #[cfg(test)]
            Profile::Flat => city::foundations::tests::delivered::level_street(&pads),
            #[cfg(not(test))]
            _ => panic!("{profile:?} is not in the game"),
        };
        start::done("ground: street");
        Self::of(ground, streets(profile))
    }

    fn of(surface: StreetSurface, ground: &StreetGround) -> Self {
        let top: Vec<f64> = surface.vertices().iter().map(|v| v[1].into()).collect();
        // Neither needs the other.
        let (street, metres) = thread::scope(|scope| {
            let metres = scope.spawn(|| {
                let faces = (0..).zip(surface.triangles());
                let faces = faces.filter(|(_, face)| face.support == ROAD);
                let faces = faces.map(|(id, _)| (id, corners(&surface, id)));
                Metres::new(&faces.collect::<Vec<_>>())
            });
            let street = surface.vertices().iter().zip(&top).map(|(v, y)| {
                let [x, _, z] = v.map(f64::from);
                y - ground.bank_y([x, z])
            });
            let street = street.collect();
            let metres = metres.join();
            let metres = metres.unwrap_or_else(|fault| panic::resume_unwind(fault));
            (street, metres)
        });
        Self {
            surface,
            top,
            street,
            metres,
        }
    }

    fn corners(&self, id: u32) -> [Point; 3] {
        corners(&self.surface, id)
    }

    fn street_corners(&self, id: u32) -> [f64; 3] {
        let face = &self.surface.triangles()[id as usize];
        face.corners.map(|i| self.street[i as usize])
    }

    fn covers(&self, at: Vec2) -> bool {
        let at = at.to_array().map(f64::from);
        self.surface.point_on(ROAD, at).is_some()
    }

    /// The street's height without the bank of the Cut. A point on a wall can
    /// be rounded into its house, so look right beside it too. There is no
    /// answer farther in.
    pub(super) fn street(&self, at: Vec2) -> Option<f32> {
        const BESIDE_M: f64 = 0.002;
        let [x, z] = at.to_array().map(f64::from);
        [[0., 0.], [1., 0.], [-1., 0.], [0., 1.], [0., -1.]]
            .into_iter()
            .find_map(|[i, j]| {
                let p = [x + i * BESIDE_M, z + j * BESIDE_M];
                let mut near = self.metres.at(p).iter().copied();
                let id = near.find(|&id| self.surface.hit_on(id, p).is_some())?;
                Some(height(self.corners(id), self.street_corners(id), p) as f32)
            })
    }

    /// Cut a level triangle by those of the ground, and give each piece the
    /// height of the ground. A piece can be empty or without area.
    fn cut(&self, paving: [Point; 3]) -> impl Iterator<Item = Vec<DVec3>> + '_ {
        let side = turn(paving).signum();
        // All in the squares that the stone reaches into, and not only what it touches: the
        // rounding can leave a piece just beyond the tip of a sliver.
        let square = |v: f64| (v / CELL_M).floor() * CELL_M;
        let along = |k: usize| paving.into_iter().map(move |p| p[k]);
        let lo = [0, 1].map(|k| square(along(k).fold(f64::INFINITY, f64::min)));
        let hi = [0, 1].map(|k| square(along(k).fold(f64::NEG_INFINITY, f64::max)) + CELL_M);
        let hi = hi.map(f64::next_down);
        let mut ids = Vec::new();
        self.surface.visit_bounds(ROAD, lo, hi, |id| ids.push(id));
        ids.sort_unstable();
        ids.into_iter().map(move |id| {
            let ground = self.corners(id);
            let mut piece = ground.to_vec();
            for k in 0..3 {
                let (a, b) = (paving[k], paving[(k + 1) % 3]);
                piece = split(piece, |p| -side * turn([a, b, p])).0;
            }
            let face = &self.surface.triangles()[id as usize];
            let heights = face.corners.map(|i| {
                let y = self.top[i as usize];
                let bank = y - self.street[i as usize];
                y - bank.clamp(0., UNDER_STONE_M)
            });
            piece
                .into_iter()
                .map(|p| DVec3::new(p[0], height(ground, heights, p), p[1]))
                .collect()
        })
    }
}

/// Lines across the soil that is not part of the surface.
fn lines(from: f32, to: f32) -> Vec<f32> {
    let last = ((to - from) / FILL_M).ceil() as u32;
    (0..=last)
        .map(|i| (from + i as f32 * FILL_M).min(to))
        .collect()
}

/// Take away from one level layer all that another covers. The two then share
/// their edges and never a surface, however the ground below them slopes.
/// Returns the removed area.
fn trim(under: &mut MeshData, over: &MeshData, uv_span: f32) -> f64 {
    let covers = triangles(over);
    let mut near: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
    for (i, cover) in covers.iter().enumerate() {
        for cell in cells(cover) {
            near.entry(cell).or_default().push(i);
        }
    }
    let mut out = MeshData::default();
    let mut removed = 0.;
    for (triangle, ids) in triangles(under)
        .into_iter()
        .zip(under.indices.chunks_exact(3))
    {
        let squares = cells(&triangle);
        let mut found: Vec<usize> = squares
            .iter()
            .filter_map(|cell| near.get(cell))
            .flatten()
            .copied()
            .collect();
        found.sort_unstable();
        found.dedup();
        let mut left = vec![triangle.to_vec()];
        for cover in found.into_iter().map(|i| covers[i]) {
            let side = turn(cover).signum();
            let mut next = Vec::new();
            for whole in left {
                let mut hidden = whole.clone();
                let mut beside = Vec::new();
                for k in 0..3 {
                    let (a, b) = (cover[k], cover[(k + 1) % 3]);
                    let (inside, outside) = split(hidden, |p| -side * turn([a, b, p]));
                    hidden = inside;
                    beside.push(outside);
                }
                let area: f64 = (2..hidden.len())
                    .map(|i| turn([hidden[0], hidden[i - 1], hidden[i]]).abs() * 0.5)
                    .sum();
                // A cover that only touches it must not divide it.
                if area < 1e-6 {
                    next.push(whole);
                } else {
                    removed += area;
                    next.extend(beside.into_iter().filter(|piece| piece.len() > 2));
                }
            }
            left = next;
        }
        let y = under.positions[ids[0] as usize][1];
        for piece in left {
            emit(&mut out, &piece, y, uv_span);
        }
    }
    *under = out;
    removed
}

/// Take these places out of a level layer. Returns the removed area.
fn leave_out(paving: &mut MeshData, places: &[Outline], uv_span: f32) -> f64 {
    let mut gone = MeshData::default();
    for place in places {
        city::add_polygon_surface(&mut gone, place, 0., uv_span);
    }
    trim(paving, &gone, uv_span)
}

/// The places of the cellar hatches on the banks of the Cut. The bank bends below their
/// flat boards, and its stone could come up through them.
fn frames(uv_span: f32) -> MeshData {
    let mut frames = MeshData::default();
    for [lo, hi] in hatches() {
        let ring = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
        let ring = ring.map(|p| p.to_array());
        city::add_polygon_surface(&mut frames, &ring, 0., uv_span);
    }
    frames
}

/// The streets that cross the Cut run on their cobbles as far as its kerbs, and
/// the dry bed goes on between them. It ends with the Cut itself, and a street
/// round its end is whole. The level city has the Cut over the streets, see
/// [`level_roads`].
///
/// Returns the stone of the banks where a kerb is laid, from there to the houses. The flags
/// cover it, but they end in steps beside a street that comes in aslant, and sand lay
/// between them and the cobbles.
pub(super) fn part_roads(cobbles: &mut MeshData, cut: &mut MeshData, uv_span: f32) -> MeshData {
    let half = f64::from(CUT_KERB_OFFSET_M - city::CUT_KERB_WIDTH_M * 0.5);
    let centre = f64::from(CUT_CENTRE_X);
    let city = plan::load();
    let road = city.roads.iter().find(|road| road.tier == "cut");
    let ends = road
        .expect("the Cut")
        .points
        .iter()
        .map(|p| f64::from(p[1]));
    let bounds = [
        [centre - half, centre + half],
        [
            ends.clone().fold(f64::INFINITY, f64::min),
            ends.fold(f64::NEG_INFINITY, f64::max),
        ],
    ];
    let mut bed = MeshData::default();
    for (triangle, ids) in triangles(cut).into_iter().zip(cut.indices.chunks_exact(3)) {
        let mut inside = triangle.to_vec();
        for (k, [low, high]) in bounds.into_iter().enumerate() {
            inside = split(inside, |p| low - p[k]).0;
            inside = split(inside, |p| p[k] - high).0;
        }
        emit(
            &mut bed,
            &inside,
            cut.positions[ids[0] as usize][1],
            uv_span,
        );
    }
    let street = trim(cobbles, &bed, uv_span);
    let mut banks = MeshData::default();
    let [west, east] = [centre - half, centre + half].map(|x| x as f32);
    for [x0, x1] in [
        [city::CUT_FACADE_WEST_X, west],
        [east, city::CUT_FACADE_EAST_X],
    ] {
        for (z0, z1) in city::CUT_LAID_REACHES {
            let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
            city::add_polygon_surface(&mut banks, &ring, cut.positions[0][1], uv_span);
        }
    }
    trim(&mut banks, cobbles, uv_span);
    let dry = trim(cut, cobbles, uv_span) + trim(cut, &banks, uv_span);
    trim(&mut banks, &frames(uv_span), uv_span);
    if cfg!(test) {
        eprintln!("M2_LAYERS cobbles={street:.1} cut={dry:.1} m2");
    }
    banks
}

/// The triangles of a level layer.
fn triangles(data: &MeshData) -> Vec<[Point; 3]> {
    data.indices
        .chunks_exact(3)
        .map(|t| {
            [t[0], t[1], t[2]].map(|i| {
                let [x, _, z] = data.positions[i as usize].map(f64::from);
                [x, z]
            })
        })
        .collect()
}

/// The same triangles without the rest.
fn plan_of(data: &MeshData) -> MeshData {
    MeshData {
        positions: data.positions.clone(),
        indices: data.indices.clone(),
        ..MeshData::default()
    }
}

/// The streets and the Cut of the level city, which has no view. At one height it would be
/// up to the rounding of each triangle which of them is seen where they cross.
pub(in crate::city) fn level_roads(cobbles: &mut MeshData, cut: &mut MeshData) {
    for point in &mut cut.positions {
        point[1] += CUT_OVER_M;
    }
    [cobbles, cut].into_iter().for_each(hem_level);
}

/// The edge of the stone all round a layer of the level city.
pub(in crate::city) fn hem_level(paving: &mut MeshData) {
    let level = plan_of(paving);
    let whole = |triangle: [Point; 3]| vec![triangle.map(|[x, z]| DVec3::new(x, 0., z)).to_vec()];
    hem(&level, paving, whole, |_, _| Vec3::Y);
}

/// The edge of the stone all round a level layer, for the same layer on the ground. `cut`
/// gives the pieces of a triangle on the ground, and `normal` is that of the ground.
fn hem(
    level: &MeshData,
    laid: &mut MeshData,
    cut: impl Fn([Point; 3]) -> Vec<Vec<DVec3>>,
    normal: impl Fn(f32, f32) -> Vec3,
) {
    let span = city::FLOOR_TEXTURE_SPAN_METERS;
    let first = laid.positions.len();
    let ends = |t: &[u32], k: usize| {
        let mut ends = [t[k], t[(k + 1) % 3]].map(|i| level.positions[i as usize]);
        ends.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[2].total_cmp(&b[2])));
        ends.map(|p| p.map(f32::to_bits))
    };
    // Each point comes with the place on the edge that it goes out from.
    let mut add = |edge: [Vec3; 3], points: [Vec3; 3]| {
        let face = (points[1] - points[0]).cross(points[2] - points[0]);
        if face.y != 0. {
            let uv = |i: usize| edge[i].xz().lerp(points[i].xz(), HEM_PATTERN) / span;
            laid.triangle(points, std::array::from_fn(uv), true);
        }
    };
    // What meets at each corner of the layer: the corner and the foot of an edge there.
    let mut corners: BTreeMap<[u32; 3], Vec<[Vec3; 2]>> = BTreeMap::new();
    // Where two triangles share a side the layer goes on.
    let mut uses = HashMap::new();
    for t in level.indices.chunks_exact(3) {
        for k in 0..3 {
            *uses.entry(ends(t, k)).or_insert(0) += 1;
        }
    }
    for (t, flat) in level.indices.chunks_exact(3).zip(triangles(level)) {
        let open: Vec<usize> = (0..3).filter(|&k| uses[&ends(t, k)] == 1).collect();
        if open.is_empty() || turn(flat) == 0. {
            continue;
        }
        let over = level.positions[t[0] as usize][1];
        let pieces = cut(flat);
        for k in open {
            let (a, b) = (flat[k], flat[(k + 1) % 3]);
            let [x, z] = [b[0] - a[0], b[1] - a[1]];
            let long = x.hypot(z);
            let far = HEM_M / long * turn(flat).signum();
            let out = DVec3::new(z * far, 0., -x * far);
            let on = |p: DVec3| turn([a, b, [p.x, p.z]]).abs() < 1e-6 * long;
            for piece in &pieces {
                let next = piece.iter().cycle().skip(1);
                for (&p, &q) in piece.iter().zip(next).filter(|(p, q)| on(**p) && on(**q)) {
                    let [head, foot] = [over, over - HEM_DEEP_M].map(|y| Vec3::Y * y);
                    let heads = [p, q].map(|p| p.as_vec3() + head);
                    let feet = [p, q].map(|p| (p + out).as_vec3() + foot);
                    add(
                        [heads[0], heads[1], heads[1]],
                        [heads[0], heads[1], feet[1]],
                    );
                    add([heads[0], heads[1], heads[0]], [heads[0], feet[1], feet[0]]);
                    for (at, end) in [(k, a), ((k + 1) % 3, b)] {
                        let corner = level.positions[t[at] as usize].map(f32::to_bits);
                        for (p, met) in [p, q].into_iter().zip(heads.into_iter().zip(feet)) {
                            if (p.x - end[0]).hypot(p.z - end[1]) < 1e-6 {
                                corners.entry(corner).or_default().push(met.into());
                            }
                        }
                    }
                }
            }
        }
    }
    // The edges of two sides leave a wedge open between them.
    for met in corners.values() {
        for (i, &[head, foot]) in met.iter().enumerate() {
            for &[_, other] in &met[i + 1..] {
                add([head; 3], [head, foot, other]);
            }
        }
    }
    let edge = laid.positions.iter().zip(&mut laid.normals).skip(first);
    for (point, upright) in edge {
        *upright = normal(point[0], point[2]).to_array();
    }
}

impl View {
    /// All that a body can stand on in the streets and squares: the soil, the
    /// level places and the ramps, each with the links between them.
    pub(crate) fn surface(&self) -> &'static StreetSurface {
        &self.land().surface
    }

    /// Squares and yards, which today's city draws at the same height. Which of
    /// them is seen where they overlap is then left to the rounding of each
    /// triangle. Here the yard keeps the ground they share.
    pub(in crate::city) fn lay_sites(&self, squares: &mut MeshData, yards: &mut MeshData) {
        let span = city::FLOOR_TEXTURE_SPAN_METERS;
        let removed = trim(squares, yards, span);
        if cfg!(test) {
            eprintln!("M2_LAYERS squares={removed:.1} m2");
        }
        thread::scope(|scope| {
            scope.spawn(|| self.lay(yards, &[]));
            self.lay(squares, &NO_FLAGS);
        });
    }

    /// Lay a level layer on the ground. In the terraced city it gives up these places.
    pub(super) fn lay(&self, paving: &mut MeshData, places: &[Outline]) {
        let span = city::FLOOR_TEXTURE_SPAN_METERS;
        if self.profile == Profile::City {
            leave_out(paving, places, span);
        }
        let level = plan_of(paving);
        self.drape(paving, span);
        let cut = |triangle| self.land().cut(triangle).collect::<Vec<_>>();
        hem(&level, paving, cut, |x, z| self.normal(x, z));
    }

    /// Upright on the regional ground. The small levels at the doors would
    /// only make its shading uneven.
    fn normal(&self, x: f32, z: f32) -> Vec3 {
        let [_, dx, dz] = self.terrain(Vec2::new(x, z));
        Vec3::new(-dx, 1., -dz).normalize()
    }

    /// Level triangles follow the ground and keep their own height above it.
    pub(in crate::city) fn drape(&self, data: &mut MeshData, uv_span: f32) {
        let land = self.land();
        assert!(data.uvs_b.is_empty() && data.colors.iter().all(|color| *color == [1.; 4]));
        let mut out = MeshData::default();
        for triangle in data.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]]
                .map(|i| Vec3::from_array(data.positions[i as usize]));
            let y = corners[0].y;
            assert!(corners.iter().all(|corner| corner.y == y));
            let flat = corners.map(|corner| [f64::from(corner.x), f64::from(corner.z)]);
            if turn(flat) == 0. {
                continue;
            }
            for piece in land.cut(flat) {
                for i in 2..piece.len() {
                    let points = [piece[0], piece[i - 1], piece[i]]
                        .map(|p| Vec3::new(p.x as f32, p.y as f32 + y, p.z as f32));
                    let normal = (points[1] - points[0]).cross(points[2] - points[0]);
                    if normal.y != 0. {
                        out.triangle(points, points.map(|p| p.xz() / uv_span), true);
                    }
                }
            }
        }
        for (point, normal) in out.positions.iter().zip(&mut out.normals) {
            *normal = self.normal(point[0], point[2]).to_array();
        }
        *data = out;
    }

    /// The lowest ground in a square of the soil. The points are no farther from
    /// each other than a terrace wall is thick.
    fn lowest(&self, from: Vec2, to: Vec2) -> f32 {
        let share = |i: u8| f32::from(i) / 4.;
        let points = (0..=4).flat_map(|i| (0..=4).map(move |j| Vec2::new(share(i), share(j))));
        points
            .map(|p| self.terrain(from + (to - from) * p)[0])
            .fold(f32::INFINITY, f32::min)
    }

    /// The soil of the whole plan, as far as the river's bank: the surface, the
    /// land beyond its two ends and what lies below the houses.
    pub(super) fn soil(&self, y: f32, uv_span: f32) -> MeshData {
        let land = self.land();
        let mut soil = MeshData::default();
        let mut put = |x: f32, height: f32, z: f32| {
            let at = Vec3::new(x, height, z);
            soil.vertex(at, self.normal(x, z), at.xz() / uv_span)
        };
        // The stone slope of the shore begins at the bare height of the bank.
        for (&[x, _, z], &height) in land.surface.vertices().iter().zip(&land.top) {
            let height = height as f32;
            put(x, if x == BANK_X { height } else { height + y }, z);
        }
        let mut faces: Vec<u32> = land
            .surface
            .triangles()
            .iter()
            .flat_map(|face| face.corners)
            .collect();

        let city = plan::load();
        let church = city.buildings.iter().find(|b| b.id == "named_lanthorn");
        let church = &church.expect("the Lanthorn").polygon;
        let level = self.profile == Profile::Flat;
        let terraced = self.profile == Profile::City;
        // The land outside the plan has its points on the same lines.
        let mut xs = lines(GROUND_MIN_X, GROUND_MAX_X);
        xs.retain(|&x| x > BANK_X);
        xs.insert(0, BANK_X);
        let ends = Z.map(|z| z as f32);
        let mut zs = lines(GROUND_MIN_Z, GROUND_MAX_Z);
        zs.extend(ends);
        zs.sort_by(f32::total_cmp);
        zs.dedup();
        // A house can reach into a square with no more than a corner, between
        // the points that are asked below. The walls of a level city end at its
        // ground, so without soil there the sky shines through at their foot.
        let square = |x: f32, z: f32| {
            [(&xs, x), (&zs, z)].map(|(lines, at)| lines.partition_point(|&line| line <= at))
        };
        let houses = city.buildings.iter().filter(|_| level);
        let at_houses: HashSet<[usize; 2]> = houses
            .flat_map(|house| &house.polygon)
            .map(|&[x, z]| square(x, z))
            .collect();
        for x in xs.windows(2) {
            for z in zs.windows(2) {
                let corners = [[x[0], z[0]], [x[0], z[1]], [x[1], z[1]], [x[1], z[0]]];
                let corners = corners.map(Vec2::from_array);
                let middle = (corners[0] + corners[2]) * 0.5;
                let beyond = z[1] <= ends[0] || z[0] >= ends[1];
                // Under the seam where the two meet.
                let rim = z[0] == ends[0] || z[1] == ends[1] || x[1] == GROUND_MAX_X;
                let house = at_houses.contains(&square(middle.x, middle.y));
                let whole = || corners.iter().chain([&middle]).all(|&p| land.covers(p));
                if !beyond && !rim && !house && whole() {
                    continue;
                }
                let below_church = city::point_in_polygon(middle, church);
                let drop = if beyond || level || below_church {
                    y
                } else {
                    y - UNDER_HOUSES_M
                };
                // Where a terrace wall goes through the square, soil that sloped
                // from the upper ground to the lower would come out in front of
                // the wall. So the square is level, below all the ground in it.
                let bottom = if beyond || !terraced {
                    None
                } else if below_church {
                    Some(self.church())
                } else {
                    Some(self.lowest(corners[0], corners[2]))
                };
                let [a, b, c, d] = corners.map(|p| {
                    let height = bottom.unwrap_or_else(|| self.terrain(p)[0]);
                    let shore = beyond && p.x == BANK_X;
                    put(p.x, if shore { height } else { height + drop }, p.y)
                });
                faces.extend([a, b, c, a, c, d]);
            }
        }
        soil.indices = faces;
        soil
    }
}
