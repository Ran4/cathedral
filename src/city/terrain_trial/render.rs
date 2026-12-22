//! Replace only the original flat ground layers inside the trial perimeter.
//! A vertical slice through the exterior may have several disjoint intervals.
//! The boundaries used below are the final f32 vertices from the walk mesh.
//! Material seams and the 14 holes for house interiors are deliberately absent.
use super::{Delivery, Site, View};
use crate::city::{self, CityMaterials, MeshData};
use bevy::prelude::*;
use cathedral_sim::street_surface::EdgeKind;

pub(super) type Point = [f64; 2];
type Line = [Point; 2];

fn at_x([[x, z], [u, v]]: Line, s: f64) -> f64 {
    if x == s {
        z
    } else if u == s {
        v
    } else {
        z + (s - x) * (v - z) / (u - x)
    }
}

struct Slice {
    left: f64,
    right: f64,
    spans: Vec<(Line, Line)>,
}

pub(super) struct Mask {
    slices: Vec<Slice>,
    area: f64,
    lo: Point,
    hi: Point,
}
impl Mask {
    pub(super) fn from_site(site: &Site) -> Self {
        let surface = &site.street;
        let mut lines = Vec::new();
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        let mut xs = Vec::new();
        for chain in surface.boundaries() {
            if !matches!(chain.kind, EdgeKind::Limit | EdgeKind::Hole) {
                continue;
            }
            for pair in chain.corners.windows(2) {
                let line = [pair[0], pair[1]].map(|i| {
                    let [x, _, z] = surface.vertices()[i as usize];
                    let p = [x as f64, z as f64];
                    for j in 0..2 {
                        lo[j] = lo[j].min(p[j]);
                        hi[j] = hi[j].max(p[j]);
                    }
                    xs.push(p[0]);
                    p
                });
                if line[0][0] != line[1][0] {
                    lines.push(line);
                }
            }
        }
        xs.sort_unstable_by(f64::total_cmp);
        xs.dedup();
        let mut slices = Vec::new();
        let mut area = 0.;
        for ends in xs.windows(2) {
            let (left, right) = (ends[0], ends[1]);
            let mid = (left + right) * 0.5;
            let mut active: Vec<_> = lines
                .iter()
                .copied()
                .filter(|[a, b]| (a[0] < mid) != (b[0] < mid))
                .collect();
            active.sort_by(|a, b| at_x(*a, mid).total_cmp(&at_x(*b, mid)));
            assert_eq!(active.len() % 2, 0, "open River exterior at {mid}");
            let spans = active
                .chunks_exact(2)
                .map(|p| {
                    let width = at_x(p[1], mid) - at_x(p[0], mid);
                    assert!(width > 0.);
                    area += (right - left) * width;
                    (p[0], p[1])
                })
                .collect();
            slices.push(Slice { left, right, spans });
        }
        assert!(!slices.is_empty() && area.is_finite());
        Self {
            slices,
            area,
            lo,
            hi,
        }
    }

    // Only the two flat meshes constructed by add_surface_quad and
    // add_road_ribbon enter here. Keep every untouched triangle verbatim.
    fn trim(&self, data: &mut MeshData, uv_span: f32) -> f64 {
        assert!(data.uvs_b.is_empty() && data.indices.len() % 3 == 0);
        let mut out = MeshData::default();
        let mut removed = 0.;
        for tri in data.indices.chunks_exact(3) {
            let pts =
                [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(data.positions[i as usize]));
            let y = pts[0].y;
            let p = pts.map(|v| [v.x as f64, v.z as f64]);
            let min = pts[0].min(pts[1]).min(pts[2]);
            let max = pts[0].max(pts[1]).max(pts[2]);
            if (max.x as f64) <= self.lo[0]
                || (min.x as f64) >= self.hi[0]
                || (max.z as f64) <= self.lo[1]
                || (min.z as f64) >= self.hi[1]
            {
                for &i in tri {
                    let i = i as usize;
                    out.indices.push(out.positions.len() as u32);
                    out.positions.push(data.positions[i]);
                    out.normals.push(data.normals[i]);
                    out.uvs.push(data.uvs[i]);
                    out.colors.push(data.colors[i]);
                }
                continue;
            }
            assert!(pts.iter().all(|v| v.y == y));
            assert!(tri.iter().all(|&i| data.colors[i as usize] == [1.; 4]));
            let start = out.indices.len();
            let mut remaining = p.to_vec();
            for s in &self.slices {
                if s.right <= min.x as f64 {
                    continue;
                }
                if s.left >= max.x as f64 || remaining.len() < 3 {
                    break;
                }
                let (outside, later) = split(remaining, |[x, _]| x - s.left);
                emit(&mut out, &outside, y, uv_span);
                let (mut band, rest) = split(later, |[x, _]| x - s.right);
                remaining = rest;
                for &(low, high) in &s.spans {
                    let (before, beyond) = split(band, |[x, z]| z - at_x(low, x));
                    emit(&mut out, &before, y, uv_span);
                    let (_, tail) = split(beyond, |[x, z]| z - at_x(high, x));
                    band = tail;
                }
                emit(&mut out, &band, y, uv_span);
            }
            emit(&mut out, &remaining, y, uv_span);
            removed += area(p)
                - out.indices[start..]
                    .chunks_exact(3)
                    .map(|t| {
                        area([t[0], t[1], t[2]].map(|i| {
                            let [x, _, z] = out.positions[i as usize];
                            [x as f64, z as f64]
                        }))
                    })
                    .sum::<f64>();
        }
        *data = out;
        removed
    }
}

// Split once and give both halves the identical intersection, including
// vertices exactly on the cut. Point and line remnants have no area.
pub(super) fn split(poly: Vec<Point>, distance: impl Fn(Point) -> f64) -> (Vec<Point>, Vec<Point>) {
    let Some(mut a) = poly.last().copied() else {
        return (vec![], vec![]);
    };
    let mut da = distance(a);
    let mut neg = Vec::new();
    let mut pos = Vec::new();
    for b in poly {
        let db = distance(b);
        if (da < 0. && db > 0.) || (da > 0. && db < 0.) {
            let t = da / (da - db);
            let cut = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
            neg.push(cut);
            pos.push(cut);
        }
        if db <= 0. {
            neg.push(b);
        }
        if db >= 0. {
            pos.push(b);
        }
        a = b;
        da = db;
    }
    (neg, pos)
}

fn area([a, b, c]: [Point; 3]) -> f64 {
    ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() * 0.5
}

pub(super) fn emit(out: &mut MeshData, p: &[Point], y: f32, uv_span: f32) {
    for i in 2..p.len() {
        let tri = [p[0], p[i - 1], p[i]].map(|[x, z]| Vec3::new(x as f32, y, z as f32));
        if (tri[1] - tri[0]).cross(tri[2] - tri[0]).y != 0. {
            out.triangle(tri, tri.map(|a| a.xz() / uv_span), true);
        }
    }
}

fn masonry(delivery: &Delivery) -> MeshData {
    let mut stone = MeshData::default();
    for house in delivery.houses() {
        for face in &house.fit.faces {
            assert_eq!(face.solid, house.solid);
            let along = Vec2::new(-face.outward[1] as f32, face.outward[0] as f32);
            for triangle in face.triangles() {
                let points = triangle.map(Vec3::from_array);
                stone.triangle(
                    points,
                    points.map(|v| Vec2::new(along.dot(v.xz()), v.y) / 2.),
                    false,
                );
            }
        }
    }
    stone
}

/// Just under the old soil.
const FOOT: f32 = -0.06;

/// Raised paving shows what the flat paving never had to: its open edges.
/// Close them down to the old ground, so the end of the trial reads as an end
/// and not as a floating sheet. Drawn only, and nothing on the flat control.
fn edges(site: &Site) -> MeshData {
    let mut stone = MeshData::default();
    if site.profile == cathedral_sim::terrain::Profile::Flat {
        return stone;
    }
    let mut close = |a: Vec3, b: Vec3| {
        if a.y.max(b.y) <= FOOT || a.xz() == b.xz() {
            return;
        }
        let along = (b.xz() - a.xz()).normalize();
        let [low_a, low_b] = [a, b].map(|v| Vec3::new(v.x, FOOT, v.z));
        for triangle in [[a, b, low_b], [a, low_b, low_a]] {
            stone.triangle(
                triangle,
                triangle.map(|v| Vec2::new(along.dot(v.xz()), v.y) / 2.),
                false,
            );
        }
    };
    for chain in site.street.boundaries() {
        if !matches!(chain.kind, EdgeKind::Limit | EdgeKind::Hole) {
            continue;
        }
        for pair in chain.corners.windows(2) {
            let [a, b] =
                [pair[0], pair[1]].map(|i| Vec3::from_array(site.street.vertices()[i as usize]));
            close(a, b);
        }
    }
    let [lo, hi] = site.plate;
    let y = plate_y(site);
    let ring = [
        Vec3::new(lo.x, y, lo.y),
        Vec3::new(hi.x, y, lo.y),
        Vec3::new(hi.x, y, hi.y),
        Vec3::new(lo.x, y, hi.y),
    ];
    for i in 0..4 {
        close(ring[i], ring[(i + 1) % 4]);
    }
    stone
}

/// The old soil's depth below the paving, under the raised gate as well.
fn plate_y(site: &Site) -> f32 {
    site.gate.bottom_y - 0.035
}

impl View {
    /// The gate, its towers and its fixtures share one raised plate, but only
    /// the lane through it is measured for walking. Draw the rest as soil.
    fn plate(&self) -> MeshData {
        let mut soil = MeshData::default();
        let site = self.site();
        if site.profile != cathedral_sim::terrain::Profile::Flat {
            let [lo, hi] = site.plate;
            city::add_surface_quad(&mut soil, lo.x, hi.x, lo.y, hi.y, plate_y(site), 9.);
            self.mask.trim(&mut soil, 9.);
        }
        soil
    }
    pub(in crate::city) fn trim_soil(&self, soil: &mut MeshData) {
        if self.is_town() {
            *soil = self.soil(soil.positions[0][1], 9.);
            return;
        }
        let cut = self.mask.trim(soil, 9.);
        eprintln!("M2_MASK ground={} old_removed={} m2", self.mask.area, cut);
    }
    pub(in crate::city) fn trim_roads(&self, cobbles: &mut MeshData, cut: &mut MeshData) {
        if self.is_town() {
            let span = city::FLOOR_TEXTURE_SPAN_METERS;
            super::land::part_roads(cobbles, cut, span);
            for paving in [cobbles, cut] {
                self.drape(paving, span);
            }
            return;
        }
        let stone = self.mask.trim(cobbles, city::FLOOR_TEXTURE_SPAN_METERS);
        let dry = self.mask.trim(cut, city::FLOOR_TEXTURE_SPAN_METERS);
        eprintln!("M2_MASK cobbles={stone} dry={dry} m2");
    }
    pub(in crate::city) fn spawn_ground(
        &self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &CityMaterials,
    ) {
        if self.is_town() {
            return;
        }
        let data = self.delivery;
        let mut drawn = 0;
        for (&kind, batch) in &data.top.groups {
            drawn += batch.indices.len() / 3;
            city::spawn_batch(
                commands,
                meshes,
                kind.handle(materials),
                batch.clone(),
                format!("River walking surface {kind:?}"),
            );
        }
        assert_eq!(drawn, data.site.street.triangles().len());
        let stone = masonry(data);
        eprintln!(
            "M2_VIEW_TOP {:?} triangles={drawn} stone={} houses={}",
            data.site.profile,
            stone.indices.len() / 3,
            data.houses().count()
        );
        city::spawn_batch(
            commands,
            meshes,
            &materials.fieldstone,
            stone,
            "River house foundations",
        );
        let (edges, plate) = (edges(&data.site), self.plate());
        eprintln!(
            "M2_VIEW_EDGE {:?} drawn_only edges={} plate={}",
            data.site.profile,
            edges.indices.len() / 3,
            plate.indices.len() / 3
        );
        // An empty batch is nothing to spawn on the flat control.
        if !plate.indices.is_empty() {
            for (material, batch, name) in [
                (&materials.fieldstone, edges, "River raised edges"),
                (&materials.ground, plate, "River Gate display plate"),
            ] {
                city::spawn_batch(commands, meshes, material, batch, name);
            }
        }
    }
}

#[test]
fn old_ground_is_removed_only_inside_the_display_perimeter() {
    use cathedral_sim::terrain::Profile;
    let plan = city::plan::load();
    let mut ground = MeshData::default();
    city::add_surface_quad(
        &mut ground,
        city::GROUND_MIN_X,
        city::GROUND_MAX_X,
        city::GROUND_MIN_Z,
        city::GROUND_MAX_Z,
        -0.035,
        9.,
    );
    let mut roads = MeshData::default();
    let mut cut = MeshData::default();
    for road in &plan.roads {
        let batch = if road.tier == "cut" {
            &mut cut
        } else {
            &mut roads
        };
        city::add_road_ribbon(batch, road, 0.024);
    }
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let view = View::new(profile, false);
        let mask = &view.mask;
        let mut soil = ground.clone();
        let mut stone = roads.clone();
        let mut dry = cut.clone();
        let soil_removed = mask.trim(&mut soil, 9.);
        let stone_removed = mask.trim(&mut stone, city::FLOOR_TEXTURE_SPAN_METERS);
        let dry_removed = mask.trim(&mut dry, city::FLOOR_TEXTURE_SPAN_METERS);
        let data = view.delivery;
        let sum: f64 = data
            .top
            .groups
            .values()
            .map(|m| {
                m.indices
                    .chunks_exact(3)
                    .map(|id| {
                        area([id[0], id[1], id[2]].map(|i| {
                            let [x, _, z] = m.positions[i as usize];
                            [x as f64, z as f64]
                        }))
                    })
                    .sum::<f64>()
            })
            .sum();
        let walls = masonry(data);
        eprintln!(
            "M2_MASK {profile:?} border={} top={sum} soil={soil_removed} cobbles={stone_removed} cut={dry_removed} walls={}",
            mask.area,
            walls.indices.len() / 3
        );
        // Independent source footprint areas, prior to T1B f32 stationing.
        let roundoff = (2.0_f64.powi(-15)) * 1300.;
        assert!((mask.area - 5727.165257).abs() < roundoff);
        assert!((sum - 4024.375809).abs() < roundoff);
        assert!((soil_removed - mask.area).abs() < roundoff);
        assert!((dry_removed - 495.330173).abs() < roundoff);
        assert!((stone_removed + dry_removed - 2438.349276).abs() < roundoff);
        assert_eq!(walls.indices.is_empty(), profile == Profile::Flat);
        // Every open edge is closed down to one foot, and the gate's plate
        // never lies over the measured paving.
        let (skirt, plate) = (edges(&data.site), view.plate());
        assert_eq!(skirt.indices.is_empty(), profile == Profile::Flat);
        assert_eq!(plate.indices.is_empty(), profile == Profile::Flat);
        let feet = skirt.positions.iter().filter(|v| v[1] == FOOT).count();
        assert_eq!(feet * 2, skirt.positions.len());
        let covering: f64 = plate
            .indices
            .chunks_exact(3)
            .map(|t| {
                let p = [t[0], t[1], t[2]].map(|i| {
                    let [x, _, z] = plate.positions[i as usize];
                    [f64::from(x), f64::from(z)]
                });
                let middle = [0, 1].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.);
                let hit = data.site.street.point_on(super::STREET, middle);
                hit.map_or(0., |_| area(p))
            })
            .sum();
        assert!(covering < roundoff, "plate over paving: {covering} m2");
        for mesh in [&soil, &stone, &dry] {
            assert_eq!(mesh.positions.len(), mesh.uvs.len());
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len())
            );
        }
    }
}
