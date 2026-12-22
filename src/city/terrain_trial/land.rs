//! The one street ground of the city, for pictures of all of it. The delivered
//! surface is the soil, and today's paving is cut along its triangles.

use super::{
    BANK_X, View,
    heights::{Z, streets},
    hill::Hill,
    render::{Point, emit, split},
    yards::yards,
};
use crate::city::{
    self, CUT_CENTRE_X, CUT_KERB_OFFSET_M, GROUND_MAX_X, GROUND_MAX_Z, GROUND_MIN_X, GROUND_MIN_Z,
    MeshData,
    foundations::{
        Place,
        tests::{ROAD, delivered::picture_ground},
    },
    plan,
    street_ground::{STAIR_ID, Stairs, StreetGround},
    wall_ground::stand::River,
};
use bevy::{math::DVec3, prelude::*};
use cathedral_sim::{
    street_surface::{Pad, StreetInput, StreetSurface, SupportId},
    terrain::{Profile, Terrain, walls},
};
use std::collections::{BTreeMap, HashMap, HashSet};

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

pub(super) struct Land {
    surface: StreetSurface,
    /// The slope that stands for the trial steps, if the town has them.
    steps: Option<SupportId>,
    /// The height of each vertex. It is the surface's own, unless the town has
    /// been raised for a picture.
    top: Vec<f64>,
    /// The same without the raised bank of the Cut, whose flags are drawn by
    /// their own builder.
    street: Vec<f64>,
    /// The triangles of the ground by the square they reach into.
    cells: HashMap<[i32; 2], Vec<u32>>,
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

/// The trial steps can be several flights on one support. Each of them has eight
/// numbers of its own, and there is room for eight flights.
fn on_steps(patch: u32) -> bool {
    (STAIR_ID..STAIR_ID + 64).contains(&patch)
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
        let ground = picture_ground(profile, places, &pads);
        let land = Self::of(ground, streets(profile));
        let faces = land.surface.triangles().iter();
        let flights: HashSet<u32> = faces.map(|t| t.patch).filter(|&id| on_steps(id)).collect();
        assert_eq!(
            flights.len(),
            streets(profile).flights().len(),
            "the ground and the stone disagree about the steps"
        );
        land
    }

    fn of(surface: StreetSurface, ground: &StreetGround) -> Self {
        let steps = surface.triangles().iter().find(|t| on_steps(t.patch));
        let steps = steps.map(|t| t.support);
        let top: Vec<f64> = surface.vertices().iter().map(|v| v[1].into()).collect();
        let street = surface.vertices().iter().zip(&top).map(|(v, y)| {
            let [x, _, z] = v.map(f64::from);
            y - ground.bank_y([x, z])
        });
        let street = street.collect();
        let mut land = Self {
            surface,
            steps,
            top,
            street,
            cells: HashMap::new(),
        };
        for (id, face) in (0..).zip(land.surface.triangles()) {
            if face.support == ROAD {
                for cell in cells(&land.corners(id)) {
                    land.cells.entry(cell).or_default().push(id);
                }
            }
        }
        land
    }

    /// The same ground on a steeper hill.
    pub(super) fn raised(mut self, hill: &Hill) -> Self {
        let heights = self.top.iter_mut().zip(&mut self.street);
        for (v, (top, street)) in self.surface.vertices().iter().zip(heights) {
            let rise = f64::from(hill.at([v[0], v[2]].map(f64::from))[0]);
            *top += rise;
            *street += rise;
        }
        self
    }

    fn corners(&self, id: u32) -> [Point; 3] {
        self.surface.triangles()[id as usize].corners.map(|i| {
            let [x, _, z] = self.surface.vertices()[i as usize];
            [x, z].map(f64::from)
        })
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
                let on = |support| self.surface.point_on(support, p);
                let id = on(ROAD).or_else(|| on(self.steps?))?.triangle;
                Some(height(self.corners(id), self.street_corners(id), p) as f32)
            })
    }

    /// Cut a level triangle by those of the ground, and give each piece the
    /// height of the ground. A piece can be empty or without area.
    fn cut(&self, paving: [Point; 3]) -> impl Iterator<Item = Vec<DVec3>> + '_ {
        let side = turn(paving).signum();
        let squares = cells(&paving);
        let mut ids: Vec<u32> = squares
            .iter()
            .filter_map(|cell| self.cells.get(cell))
            .flatten()
            .copied()
            .collect();
        ids.sort_unstable();
        ids.dedup();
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

/// The streets that cross the Cut run on their cobbles as far as its kerbs, and
/// the dry bed goes on between them. It ends with the Cut itself, and a street
/// round its end is whole. Today's city draws both ribbons through each other at
/// one height.
pub(super) fn part_roads(cobbles: &mut MeshData, cut: &mut MeshData, uv_span: f32) {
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
    let dry = trim(cut, cobbles, uv_span);
    eprintln!("M2_LAYERS cobbles={street:.1} cut={dry:.1} m2");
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

impl View {
    /// Squares and yards, which today's city draws at the same height. Which of
    /// them is seen where they overlap is then left to the rounding of each
    /// triangle. Here the yard keeps the ground they share.
    pub(in crate::city) fn lay_sites(&self, squares: &mut MeshData, yards: &mut MeshData) {
        let span = city::FLOOR_TEXTURE_SPAN_METERS;
        let removed = trim(squares, yards, span);
        eprintln!("M2_LAYERS squares={removed:.1} m2");
        for paving in [squares, yards] {
            self.drape(paving, span);
        }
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
    /// land beyond its two ends and what lies below the houses. The trial steps
    /// are stone, and have their own builder.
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
            .filter(|face| !on_steps(face.patch))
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

#[test]
fn draped_paving_keeps_its_plan_and_lies_on_the_one_ground() {
    let area = |data: &MeshData| {
        let corner = |i: u32| {
            let [x, _, z] = data.positions[i as usize].map(f64::from);
            [x, z]
        };
        let all = data.indices.chunks_exact(3);
        all.map(|t| turn([corner(t[0]), corner(t[1]), corner(t[2])]).abs() * 0.5)
            .sum::<f64>()
    };
    let city = plan::load();
    let mut roads = MeshData::default();
    for road in &city.roads {
        city::add_road_ribbon(&mut roads, road, 0.024);
    }
    let mut plans = Vec::new();
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let town = View::town(profile, false);
        let land = town.land();
        let mut laid = roads.clone();
        town.drape(&mut laid, 4.);

        // The paving rises with the bank of the Cut, below its stone. In front
        // of a water stair that is in the cartway itself.
        let (mut worst, mut proud, mut rising) = (0_f32, f32::MIN, 0.);
        for triangle in laid.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]]
                .map(|i| Vec3::from_array(laid.positions[i as usize]));
            let middle = (corners[0] + corners[1] + corners[2]) / 3.;
            let over = middle.y - 0.024 - town.ground(middle.xz());
            let away = (middle.x - CUT_CENTRE_X).abs();
            if away < 12. && (0.001..=city::CUT_STEP_M).contains(&over) {
                let bank = town.bank(middle.xz());
                let clear = if bank < 0.06 { 0. } else { 0.03 };
                proud = proud.max(over - bank + clear);
                if away < CUT_KERB_OFFSET_M {
                    rising += turn(corners.map(|p| [p.x, p.z].map(f64::from))).abs() * 0.5;
                }
            } else {
                worst = worst.max(over.abs());
            }
        }

        // Without its bank a level city is level, beside the ramps too.
        if profile == Profile::Flat {
            // What is not on the surface itself lies below the houses or
            // outside the walls. The ground of a monument may be sunk.
            let soil = town.soil(-0.035, 9.).positions;
            let hidden = &soil[land.surface.vertices().len()..];
            let lowest = hidden.iter().map(|p| p[1]).fold(0., f32::min);
            assert!(!hidden.is_empty());
            assert!(lowest > -0.036, "light comes in below the walls: {lowest}");
            let level = |p: Point| {
                let at = Vec2::new(p[0] as f32, p[1] as f32);
                Some(f64::from(town.terrain(at)[0]))
            };
            for (id, face) in (0..).zip(land.surface.triangles()) {
                if face.support != ROAD {
                    continue;
                }
                for (p, y) in land.corners(id).into_iter().zip(land.street_corners(id)) {
                    let wanted = streets(profile).street_y(level, p).unwrap();
                    assert!((y - wanted).abs() < 0.001, "{y} not {wanted} at {p:?}");
                }
            }
        }

        // Everything that is paved today and not below a house or a kerbstone.
        let (mut paved, mut missing) = (0, Vec::new());
        for road in &city.roads {
            for pair in road.points.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(Vec2::from_array);
                let at = a.lerp(b, 0.37);
                if !land.covers(at) {
                    continue;
                }
                paved += 1;
                let covered = laid.indices.chunks_exact(3).any(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| {
                        let [x, _, z] = laid.positions[i as usize].map(f64::from);
                        [x, z]
                    });
                    let p = at.to_array().map(f64::from);
                    let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
                    let edge = 0.0001;
                    sides.iter().all(|s| *s > -edge) || sides.iter().all(|s| *s < edge)
                });
                if !covered {
                    missing.push(at);
                }
            }
        }

        let soil = town.soil(-0.035, 9.);
        let highest = soil.positions.iter().map(|p| p[1]).fold(0., f32::max);
        eprintln!(
            "M2_DRAPE {profile:?} triangles={} area={:.3} of {:.3} worst={worst} proud={proud} rising={rising:.2} points={paved} soil={} top={highest}",
            laid.indices.len() / 3,
            area(&laid),
            area(&roads),
            soil.indices.len() / 3
        );
        assert!(missing.is_empty() && paved > 100, "{paved} {missing:?}");
        assert!(worst < 0.001, "{worst}");
        assert!(proud < 0., "{proud} m too close to the stone of the Cut");
        assert!(rising > 1. && rising < 150., "{rising} m2");
        assert!(soil.normals.iter().all(|n| n[1] > 0.98));
        plans.push(area(&laid));
    }
    // The heights do not change the plan.
    assert!(plans.iter().all(|a| (a - plans[0]).abs() < 1.), "{plans:?}");
}

/// The walls of the level city end at its ground, so there must be soil below
/// every corner of a house. On a hill they go deeper into the ground, and there
/// the soil may still pass a corner by. This finds the places where it does.
#[test]
fn the_level_city_has_soil_below_every_corner_of_a_house() {
    const INSIDE_M: f32 = 0.05;
    let city = plan::load();
    let [level, hill] = [Profile::Flat, Profile::A].map(|profile| {
        let mut near: HashMap<[i32; 2], Vec<[Point; 3]>> = HashMap::new();
        for triangle in triangles(&View::town(profile, false).soil(-0.035, 9.)) {
            for cell in cells(&triangle) {
                near.entry(cell).or_default().push(triangle);
            }
        }
        let on_soil = |p: Point| {
            let here = near.get(&p.map(|v| (v / CELL_M).floor() as i32));
            here.into_iter().flatten().any(|&[a, b, c]| {
                let area = turn([a, b, c]);
                let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
                area != 0. && sides.iter().all(|side| side * area >= 0.)
            })
        };
        let (mut asked, mut bare) = (0, Vec::new());
        for house in &city.buildings {
            let corners = &house.polygon;
            for (i, &corner) in corners.iter().enumerate() {
                let corner = Vec2::from_array(corner);
                let [before, after] = [i + corners.len() - 1, i + 1]
                    .map(|k| Vec2::from_array(corners[k % corners.len()]) - corner);
                let inward = before.normalize_or_zero() + after.normalize_or_zero();
                let at = corner + inward.normalize_or_zero() * INSIDE_M;
                // The other way is out where the wall turns back.
                if city::point_in_polygon(at, corners) {
                    asked += 1;
                    if !on_soil(at.to_array().map(f64::from)) {
                        bare.push((house.id.as_str(), at));
                    }
                }
            }
        }
        eprintln!("M2_CORNERS {profile:?} asked={asked} bare={}", bare.len());
        assert!(asked > 4_000, "{asked}");
        bare
    });
    assert!(level.is_empty(), "the sky shines in below {level:?}");
    assert!(hill.len() > 200, "{}", hill.len());
}

/// Two stones at one height tear each other apart in the picture, and which of
/// them wins can change with every build.
#[test]
fn two_pavings_never_share_their_ground() {
    const STEP_M: f64 = 0.5;
    /// The points of a grid that lie in a layer, this far inside its triangles.
    fn within(layer: &MeshData, margin: f64) -> HashSet<[i32; 2]> {
        let mut found = HashSet::new();
        for triangle in triangles(layer) {
            let area = turn(triangle);
            if area == 0. {
                continue;
            }
            let ends = |k: usize| {
                let all = triangle.map(|p| p[k] / STEP_M);
                let low = all.into_iter().fold(f64::INFINITY, f64::min);
                let high = all.into_iter().fold(f64::NEG_INFINITY, f64::max);
                low.floor() as i32..=high.ceil() as i32
            };
            for i in ends(0) {
                for j in ends(1) {
                    let p = [i, j].map(|n| (f64::from(n) + 0.137) * STEP_M);
                    let inside = (0..3).all(|k| {
                        let (a, b) = (triangle[k], triangle[(k + 1) % 3]);
                        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
                        turn([a, b, p]) * area.signum() > margin * length
                    });
                    if inside {
                        found.insert([i, j]);
                    }
                }
            }
        }
        found
    }

    let city = plan::load();
    let span = city::FLOOR_TEXTURE_SPAN_METERS;
    let (mut squares, mut yards) = (MeshData::default(), MeshData::default());
    let (mut cobbles, mut cut) = (MeshData::default(), MeshData::default());
    for site in city.sites.iter().filter(|s| s.id != "lanthorn_precinct") {
        let layer = match site.kind.as_str() {
            "square" | "monument" | "precinct" => &mut squares,
            _ => &mut yards,
        };
        city::add_polygon_surface(layer, &site.polygon, 0.012, span);
    }
    for road in &city.roads {
        let layer = if road.tier == "cut" {
            &mut cut
        } else {
            &mut cobbles
        };
        city::add_road_ribbon(layer, road, 0.024);
    }
    let shared =
        |a: &MeshData, b: &MeshData| within(a, 0.001).intersection(&within(b, 0.001)).count();
    // The same question finds the fault in the layers as they are today.
    let before = [shared(&squares, &yards), shared(&cobbles, &cut)];
    assert!(before[0] > 4_000 && before[1] > 2_500, "{before:?}");
    let sites = &within(&squares, 0.001) | &within(&yards, 0.001);
    let roads = &within(&cobbles, 0.001) | &within(&cut, 0.001);

    trim(&mut squares, &yards, span);
    part_roads(&mut cobbles, &mut cut, span);
    let after = [shared(&squares, &yards), shared(&cobbles, &cut)];
    eprintln!("M2_LAYERS points before={before:?} after={after:?}");
    assert_eq!(after, [0; 2]);
    // Every paved place is still paved.
    let left = |a: &MeshData, b: &MeshData| &within(a, -0.001) | &within(b, -0.001);
    assert_eq!(sites.difference(&left(&squares, &yards)).count(), 0);
    assert_eq!(roads.difference(&left(&cobbles, &cut)).count(), 0);

    // Below the River Cartway, round the end of the Cut and on Maren's Green.
    let paved = |layer: &MeshData, at: Point| {
        within(layer, 0.).contains(&at.map(|v| (v / STEP_M).round() as i32))
    };
    assert!(paved(&cobbles, [-221., -87.5]) && !paved(&cut, [-221., -87.5]));
    assert!(paved(&cut, [-213.5, -87.5]) && !paved(&cobbles, [-213.5, -87.5]));
    assert!(paved(&cobbles, [-213.5, 327.]) && !paved(&cut, [-213.5, 327.]));
    assert!(paved(&yards, [-186., -243.5]) && !paved(&squares, [-186., -243.5]));
}

/// The height of the soil at a point of the plan, where it can lie in layers.
fn highest(soil: &MeshData) -> impl Fn(Vec2) -> f32 {
    let mut near: HashMap<[i32; 2], Vec<[Vec3; 3]>> = HashMap::new();
    for t in soil.indices.chunks_exact(3) {
        let corners = [t[0], t[1], t[2]].map(|i| Vec3::from_array(soil.positions[i as usize]));
        for cell in cells(&corners.map(|p| [p.x, p.z].map(f64::from))) {
            near.entry(cell).or_default().push(corners);
        }
    }
    move |at| {
        let p = at.to_array().map(f64::from);
        let here = near.get(&p.map(|v| (v / CELL_M).floor() as i32));
        let tops = here.into_iter().flatten().filter_map(|t| {
            let plan = t.map(|p| [p.x, p.z].map(f64::from));
            let [a, b, c] = plan;
            let area = turn(plan);
            let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
            let within = area != 0. && sides.iter().all(|side| side * area >= 0.);
            within.then(|| height(plan, t.map(|p| f64::from(p.y)), p) as f32)
        });
        tops.fold(f32::MIN, f32::max)
    }
}

/// Two metres of soil can reach from the upper street of a terrace wall to the
/// lower. If it slopes between them, a bank of earth lies in front of the wall.
#[test]
fn no_soil_comes_out_in_front_of_a_terrace_wall() {
    const SOIL_M: f32 = -0.035;
    let town = View::town(Profile::City, false);
    let land = town.land();
    let soil = town.soil(SOIL_M, 9.);
    let highest = highest(&soil);
    let (mut asked, mut whole, mut proud) = (0, Vec::new(), Vec::new());
    for way in walls().iter().flat_map(|wall| wall.windows(2)) {
        let [from, to] = [way[0], way[1]].map(|p| Vec2::from_array(p.map(|v| v as f32)));
        let along = (to - from).normalize();
        // The lower ground is on the left.
        let out = Vec2::new(along.y, -along.x);
        let steps = ((to - from).length() * 2.) as usize;
        for step in 1..steps {
            let foot = from + along * step as f32 * 0.5;
            if land.covers(foot) {
                whole.push(foot);
            }
            for away in [0.3, 0.6, 1., 1.5, 2., 2.7] {
                let at = foot + out * away;
                let street = land.surface.point_on(ROAD, at.to_array().map(f64::from));
                let Some(street) = street else { continue };
                asked += 1;
                let over = highest(at) - street.world_y as f32;
                if over > SOIL_M + 0.001 {
                    proud.push((at, over));
                }
            }
        }
    }
    proud.sort_by(|a, b| b.1.total_cmp(&a.1));
    eprintln!(
        "M2_FRONTS asked={asked} whole={} proud={}",
        whole.len(),
        proud.len()
    );
    assert!(asked > 30_000, "{asked}");
    assert!(
        whole.is_empty(),
        "the ground goes on through a wall: {whole:?}"
    );
    proud.truncate(20);
    assert!(
        proud.is_empty(),
        "the highest soil before a wall: {proud:?}"
    );

    // The church has one floor, and the ground below it is not as level.
    let (church, mut inside) = (town.church(), 0);
    let plan = plan::load();
    let house = plan.buildings.iter().find(|b| b.id == "named_lanthorn");
    let ring = &house.expect("the Lanthorn").polygon;
    for x in -140..140 {
        for z in -220..170 {
            let at = Vec2::new(x as f32, z as f32) * 0.5 + 0.1;
            if city::point_in_polygon(at, ring) && !land.covers(at) {
                inside += 1;
                let top = highest(at);
                assert!(
                    top < church,
                    "soil at {top} on the floor of the church, {at}"
                );
            }
        }
    }
    assert!(inside > 10_000, "{inside}");
}

/// The trial steps are drawn where the soil has been left out. What is filled
/// in below houses and walls must not come through them or the level yard.
#[test]
fn the_soil_stays_below_the_trial_steps() {
    // The street, a rectangle round its steps, and more than half a riser. So
    // far can the slope that stands for the steps lie above their stone.
    soil_below_steps(Stairs::WestApproach, [[-17., 206.], [-4., 225.]], 0.08);
}

/// The same for three flights in one street, each with a number of its own.
#[test]
fn the_soil_stays_below_every_flight_up_to_the_bell() {
    soil_below_steps(Stairs::EastCut, [[-138., -154.], [-110., -138.]], 0.09);
}

fn soil_below_steps(which: Stairs, reach: [[f32; 2]; 2], tread_m: f32) {
    const STEPS: SupportId = SupportId(28);
    const SOIL_M: f32 = -0.035;
    const GRID_M: f32 = 0.25;
    let [lo, hi] = reach.map(Vec2::from_array);
    let counts = ((hi - lo) / GRID_M).as_uvec2();
    let ramps = std::array::from_fn(|i| SupportId(900 + i as u32));
    let ground = StreetGround::with_steps(&plan::load(), ROAD, ramps, &[], which, STEPS).unwrap();
    for profile in [Profile::A, Profile::B] {
        let field = Terrain::new(profile).unwrap();
        let surface = ground.build(|p| field.sample(p), &StreetInput::default());
        let land = Land::of(surface.unwrap(), &ground);
        let land: &'static Land = Box::leak(Box::new(land));
        assert_eq!(land.steps, Some(STEPS));
        let town = View::town(profile, false).on(land);
        let soil = town.soil(SOIL_M, 9.);
        let highest = highest(&soil);
        let (mut stone, mut street) = (0, 0);
        let mut flights = HashSet::new();
        for i in 0..counts.x {
            for j in 0..counts.y {
                let at = lo + Vec2::new(i as f32 + 0.37, j as f32 + 0.41) * GRID_M;
                let Some(y) = land.street(at) else { continue };
                let over = highest(at) - y;
                if land.covers(at) {
                    street += 1;
                    assert!((over - SOIL_M).abs() < 0.001, "{profile:?} {over} at {at}");
                } else {
                    stone += 1;
                    assert!(over < -tread_m, "{which:?} {profile:?} {over} at {at}");
                    let hit = land.surface.point_on(STEPS, at.to_array().map(f64::from));
                    let face = hit.map(|hit| hit.triangle as usize);
                    flights.extend(face.map(|id| land.surface.triangles()[id].patch));
                }
            }
        }
        eprintln!("M2_STEPS {which:?} {profile:?} stone={stone} street={street}");
        assert!(stone > 200 && street > 1_000, "{stone} {street}");
        assert_eq!(flights.len(), ground.flights().len());
    }
}
