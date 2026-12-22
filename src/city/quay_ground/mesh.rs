//! Material batches for the existing city tiler. No water mesh per reach,
//! new materials, offset paving, second walking top or extra shadow maps.

use bevy::prelude::{Vec2, Vec3};
use std::collections::{BTreeSet, btree_map::Entry};

use super::*;

#[derive(Default)]
pub(in crate::city) struct Batches {
    /// Top triangles are first, in StreetSurface order. The existing wood
    /// texture runs down V, so turn the planks along the arm at the elbow.
    pub timber: MeshData,
    pub dark_wood: MeshData,
    pub fieldstone: MeshData,
    pub terracotta: MeshData,
    pub iron: MeshData,
}

impl Batches {
    fn count(&self, stats: &mut Stats) {
        for mesh in [
            &self.timber,
            &self.dark_wood,
            &self.fieldstone,
            &self.terracotta,
            &self.iron,
        ] {
            stats.groups += usize::from(!mesh.is_empty());
            stats.vertices += mesh.positions.len();
            stats.indices += mesh.indices.len();
            let colour = mesh.colors.iter().any(|c| *c != [1.; 4]);
            stats.mesh_bytes +=
                (32 + 16 * usize::from(colour)) * mesh.positions.len() + 4 * mesh.indices.len();
            stats.buffer_bytes += (mesh.positions.capacity() + mesh.normals.capacity())
                * size_of::<[f32; 3]>()
                + (mesh.uvs.capacity() + mesh.uvs_b.capacity()) * size_of::<[f32; 2]>()
                + mesh.colors.capacity() * size_of::<[f32; 4]>()
                + mesh.indices.capacity() * size_of::<u32>();
        }
    }
}

fn boards(
    plan: &QuayPlan,
    surface: &StreetSurface,
    sides: &[Side],
    top: f32,
    out: &mut QuayFit,
) -> Result<(), QuayFault> {
    let mut plates = BTreeMap::new();
    let mut wood = BTreeSet::new();
    for p in &plan.plates {
        plates.insert((p.support, p.patch), (p, 0.));
        wood.insert(p.support);
    }
    let mut rim = BTreeSet::new();
    for s in sides {
        let worn = surface
            .edge(s.slot)
            .is_some_and(|e| e.kind != EdgeKind::Wall);
        if worn && wood.contains(&s.support) {
            let face = &surface.triangles()[s.slot.triangle as usize];
            let j = s.slot.edge as usize;
            rim.insert(face.corners[j]);
            rim.insert(face.corners[(j + 1) % 3]);
        }
    }

    let underside = (plan.water.deck_y() - THICKNESS) as f32;
    let mut indices = BTreeMap::new();
    let top_mesh = &mut out.batches.timber;
    let base_mesh = &mut out.batches.dark_wood;
    for face in surface.triangles() {
        let support = face.support;
        if !wood.contains(&support) {
            continue;
        }
        let patch = face.patch;
        let (p, area) = plates
            .get_mut(&(support, patch))
            .ok_or(QuayFault::UnexpectedPatch { support, patch })?;
        let arm = matches!(p.platform, Platform::Arm(_));
        let corners = face.corners.map(|i| surface.vertices()[i as usize]);
        let [a, b, c] = corners.map(|v| Vec3::from_array(v).as_dvec3());
        let delta = (b - a).cross(c - a).y * 0.5;
        if delta <= 0. {
            return Err(QuayFault::Footprint {
                support,
                patch,
                missing_m2: delta,
            });
        }
        *area += delta;
        let mut bottom = [0; 3];
        for (j, id) in face.corners.into_iter().enumerate() {
            let point = corners[j];
            if point[1] != top {
                return Err(QuayFault::Height {
                    support,
                    patch,
                    expected: top,
                    point,
                });
            }
            if !p.bounds.covers([point[0] as f64, point[2] as f64]) {
                return Err(QuayFault::UnexpectedPatch { support, patch });
            }
            let (upper, lower) = match indices.entry((id, arm)) {
                Entry::Occupied(e) => *e.get(),
                Entry::Vacant(e) => {
                    if top_mesh.positions.len() >= u32::MAX as usize {
                        return Err(QuayFault::Capacity);
                    }
                    let q = Vec3::from_array(point);
                    let uv = if arm {
                        Vec2::new(q.z, q.x)
                    } else {
                        Vec2::new(q.x, q.z)
                    };
                    // A rubbed edge reads from above without a raised kerb
                    // or another coplanar strip across the crossing.
                    let tint = if rim.contains(&id) { 1.24 } else { 1. };
                    let uv = uv / Vec2::new(3.2, 4.5);
                    let u = top_mesh.vertex_shaded(q, Vec3::Y, uv, tint);
                    let l = base_mesh.vertex(q.with_y(underside), Vec3::NEG_Y, uv);
                    *e.insert((u, l))
                }
            };
            top_mesh.indices.push(upper);
            bottom[2 - j] = lower;
        }
        base_mesh.indices.extend(bottom);
        out.stats.top_triangles += 1;
        out.stats.underside_triangles += 1;
    }
    for ((support, patch), (p, area)) in plates {
        let expected = p.bounds.area() - p.openings.iter().map(|h| h.bounds.area()).sum::<f64>();
        let missing_m2 = expected - area;
        if area <= 0. || missing_m2.abs() > expected * 1e-10 {
            return Err(QuayFault::Footprint {
                support,
                patch,
                missing_m2,
            });
        }
        out.stats.wood_m2 += area;
    }
    Ok(())
}

// In increasing XZ winding, the wall's exterior is Y cross (b-a).
// A foundation taper may have exactly one exposed triangle.
fn wall(mesh: &mut MeshData, a: Vec3, b: Vec3, top_a: f32, top_b: f32) {
    let c = a.with_y(top_a);
    let d = b.with_y(top_b);
    let direction = Vec3::new(b.x - a.x, 0., b.z - a.z).normalize();
    let uv = |q: Vec3| Vec2::new(q.dot(direction), q.y) / 2.4;
    if top_a > a.y && top_b > b.y {
        let v = [a, c, d, b];
        mesh.quad(v, Vec3::Y.cross(direction), v.map(uv));
    } else if top_a > a.y {
        let v = [a, c, b];
        mesh.triangle(v, v.map(uv), false);
    } else if top_b > b.y {
        let v = [a, d, b];
        mesh.triangle(v, v.map(uv), false);
    }
}

fn fascia(
    plan: &QuayPlan,
    surface: &StreetSurface,
    sides: &[Side],
    bases: &BTreeMap<u8, f32>,
    out: &mut QuayFit,
) {
    let underside = (plan.water.deck_y() - THICKNESS) as f32;
    let stone = &mut out.batches.fieldstone;
    for side in sides {
        let [a, b] = fit::ends(surface, side.slot).map(Vec3::from_array);
        let i = plan
            .lines
            .binary_search_by_key(&side.boundary, |l| l.id)
            .unwrap();
        let line = &plan.lines[i];
        match line.owner.unwrap() {
            // The shed covers this side of the deck.
            layout::Owner::Timber(_) if line.kind == EdgeKind::Wall => {}
            layout::Owner::Timber(_) => {
                // A dark water-stained face under the exposed end grain.
                // Keep the outside exactly on the delivered vertical plane.
                let lower = underside + 0.12;
                wall(
                    &mut out.batches.timber,
                    b.with_y(lower),
                    a.with_y(lower),
                    b.y,
                    a.y,
                );
                wall(
                    &mut out.batches.dark_wood,
                    b.with_y(underside),
                    a.with_y(underside),
                    lower,
                    lower,
                );
                out.stats.rim_m += a.as_dvec3().distance(b.as_dvec3());
            }
            layout::Owner::Fixed(Part::Bank(..)) => {
                wall(
                    stone,
                    b.with_y(plan.footing_y),
                    a.with_y(plan.footing_y),
                    b.y,
                    a.y,
                );
            }
            layout::Owner::Fixed(Part::Shed(n)) => {
                let base = bases[&n];
                wall(stone, a, b, base, base);
            }
            _ => unreachable!("no other assigned shorelines"),
        }
        out.stats.side_intervals += 1;
    }
}

fn point([x, z]: [f32; 2], y: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn prism(mesh: &mut MeshData, shape: &Footprint, lo: f32, hi: f32, lid: bool, base: bool) {
    let mut outline = shape.outline().map(|p| point(p, lo));
    let a = outline.next().unwrap();
    let mut b = outline.next().unwrap();
    wall(mesh, a, b, hi, hi);
    for c in outline {
        wall(mesh, b, c, hi, hi);
        let uv = |q: Vec3| Vec2::new(q.x, q.z) / 3.;
        if base {
            let v = [a, b, c];
            mesh.triangle(v, v.map(uv), false);
        }
        if lid {
            let v = [a, c, b].map(|q| q.with_y(hi));
            mesh.triangle(v, v.map(uv), false);
        }
        b = c;
    }
    wall(mesh, b, a, hi, hi);
}

fn shed(batches: &mut Batches, n: u8, s: &Solid, base: f32) {
    let [a, b, c, d] = match &s.footprint {
        Footprint::Box(r) => r
            .corners()
            .map(|xz| point(xz.map(|v| v as f32), s.bottom_y)),
        _ => unreachable!("shed rectangle"),
    };
    let stone = &mut batches.fieldstone;
    // The dry half is already fitted, interval by interval, in fascia.
    // Close only the three faces that project 7.1 m over the water.
    wall(stone, a, b.with_x(BANK_X as f32), base, base);
    wall(stone, c.with_x(BANK_X as f32), d, base, base);
    wall(stone, d, a, base, base);
    let floor = [a, b, c, d];
    stone.quad(floor, Vec3::NEG_Y, floor.map(|p| Vec2::new(p.x, p.z) / 2.4));
    let body = if n % 2 == 1 {
        stone
    } else {
        &mut batches.timber
    };
    prism(body, &s.footprint, base, base + 6., true, false);

    // Keep the diamond of the old resolution-four cone. Its low eave
    // crosses a shed gap without closing the walking volume below.
    let roof = &mut batches.terracotta;
    let pole = Vec3::new(SHED_X as f32, base + 7.3, deck_z(n) as f32);
    let ring = [[18.5, 0.], [0., 20.5], [-18.5, 0.], [0., -20.5]].map(|p| pole + point(p, -1.5));
    let apex = pole + Vec3::Y * 1.5;
    let centre = pole - Vec3::Y * 1.5;
    for i in 0..4 {
        let a = ring[i];
        let b = ring[(i + 1) % 4];
        roof.triangle(
            [a, apex, b],
            [Vec2::ZERO, Vec2::new(4., 6.), Vec2::new(8., 0.)],
            true,
        );
        let lower = [a, b, centre];
        roof.triangle(lower, lower.map(|p| Vec2::new(p.x, p.z) / 3.), false);
    }
}

pub(super) fn build(
    plan: &QuayPlan,
    surface: &StreetSurface,
    sides: &[Side],
    top: f32,
    bases: &BTreeMap<u8, f32>,
    out: &mut QuayFit,
) -> Result<(), QuayFault> {
    boards(plan, surface, sides, top, out)?;
    fascia(plan, surface, sides, bases, out);
    let b = &mut out.batches;
    for s in &out.solids {
        let (mesh, lid, base) = match s.part {
            Part::Slab(..) | Part::Bank(..) => continue,
            Part::Shed(n) => {
                shed(b, n, s, bases[&n]);
                continue;
            }
            Part::Beam(..) => (&mut b.dark_wood, false, true),
            Part::Pile(..) => (&mut b.dark_wood, false, true),
            Part::Post(..) => (&mut b.dark_wood, true, true),
            Part::Abutment(_) => (&mut b.fieldstone, false, true),
            Part::CraneBase(_) => (&mut b.fieldstone, true, true),
            Part::Mast(_) => (&mut b.timber, true, false),
            Part::Arm(_) => (&mut b.timber, true, true),
            Part::Chain(_) => (&mut b.iron, true, true),
        };
        prism(mesh, &s.footprint, s.bottom_y, s.top_y, lid, base);
    }
    b.count(&mut out.stats);
    Ok(())
}
