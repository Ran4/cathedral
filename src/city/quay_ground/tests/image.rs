//! Compare the actual vertices which would enter the material batches.
//! A sight measurement here is a line segment, not a rendered frame.

use super::gate::{Leaves, flat};
use super::*;
use cathedral_sim::{Office, Vec3 as DVec3};
use std::collections::BTreeSet;

pub(super) fn dry_mesh(s: &Scene) -> dry::TerrainMesh {
    let material = dry::FinishMaterial::Ground;
    let mut patches: Vec<_> = s
        .plan
        .platforms()
        .map(|(_, support, patch)| dry::PatchFinish {
            support,
            patch,
            material,
            owner: dry::TopOwner::External,
        })
        .collect();
    patches.extend([1, 2].map(|patch| dry::PatchFinish {
        support: LAND,
        patch,
        material,
        owner: dry::TopOwner::Terrain,
    }));
    for (support, patch, material) in s.bed.iter().flat_map(Bed::finishes) {
        patches.push(dry::PatchFinish {
            support,
            patch,
            material,
            owner: dry::TopOwner::Terrain,
        });
    }
    let mut grants = BTreeMap::new();
    for side in &s.sides {
        assert!(
            grants
                .insert(side.slot, (dry::EdgeOwner::External, side.solid.0))
                .is_none()
        );
    }
    // The host draws the two towers.
    for id in TOWER_EDGES {
        for part in &s.surface.boundary(LAND, id).unwrap().parts {
            let slot = part.forward.or(part.reverse).unwrap();
            let owner = (dry::EdgeOwner::External, id.into());
            assert!(grants.insert(slot, owner).is_none());
        }
    }
    let reserved = grants.len();
    let mut edges = Vec::new();
    for boundary in s.surface.boundaries() {
        if boundary.kind == EdgeKind::Seam {
            continue;
        }
        for part in &boundary.parts {
            let slot = part.forward.or(part.reverse).unwrap();
            let e = s.surface.edge(slot).unwrap();
            if e.other.is_some_and(|other| other < slot) {
                continue;
            }
            let edge = if let Some((owner, id)) = grants.remove(&slot) {
                dry::EdgeFinish {
                    slot,
                    owner,
                    solid: Some(id),
                }
            } else {
                // The foot of the quay is drawn with the bank and the piles.
                assert!(
                    matches!(e.kind, EdgeKind::Ramp | EdgeKind::Limit) || boundary.support == BED
                );
                dry::EdgeFinish {
                    slot,
                    owner: dry::EdgeOwner::Open,
                    solid: None,
                }
            };
            edges.push(edge);
        }
    }
    assert!(grants.is_empty());
    let m = dry::build(
        &s.surface,
        &dry::FinishPlan {
            patches: &patches,
            edges: &edges,
        },
    )
    .unwrap();
    let earth = [LAND, BED];
    let wood = s.surface.triangles().iter();
    let wood = wood.filter(|t| !earth.contains(&t.support)).count();
    assert_eq!(m.stats.external_triangles, wood);
    assert_eq!(m.stats.side_triangles, 0);
    assert_eq!(m.stats.reserved_intervals, reserved);
    m
}

fn triangle(mesh: &MeshData, t: usize) -> [[f32; 3]; 3] {
    [0, 1, 2].map(|j| mesh.positions[mesh.indices[3 * t + j] as usize])
}

fn batches(q: &QuayFit) -> [&MeshData; 5] {
    let b = &q.batches;
    [
        &b.timber,
        &b.dark_wood,
        &b.fieldstone,
        &b.terracotta,
        &b.iron,
    ]
}

fn vector(p: [f32; 3]) -> DVec3 {
    DVec3::from_array(p.map(f64::from))
}

#[test]
fn same_street_corners_in_both_finishes_and_exposed_volumes() {
    for model in MODELS {
        for all in [false, true] {
            let s = scene(model, all);
            let d = dry_mesh(s);
            let dry = &d.groups[&dry::FinishMaterial::Ground];
            let q = &s.quay;
            let mut land = 0;
            let mut wood = 0;
            let mut wood_m2 = 0.;
            for face in s.surface.triangles() {
                let t = face.corners.map(|i| s.surface.vertices()[i as usize]);
                if face.support == LAND {
                    assert_eq!(triangle(dry, land), t);
                    assert!(t.iter().all(|v| v[0] >= -402.5));
                    land += 1;
                } else {
                    assert_eq!(triangle(&q.batches.timber, wood), t);
                    let mut soffit = t.map(|[x, _, z]| [x, 0.005, z]);
                    soffit.reverse();
                    assert_eq!(triangle(&q.batches.dark_wood, wood), soffit);
                    wood += 1;
                    let [a, b, c] = t.map(vector);
                    wood_m2 += (b - a).cross(c - a).y * 0.5;
                }
            }
            assert_eq!(land, d.stats.top_triangles);
            assert_eq!(q.solids.len(), if all { 553 } else { 100 });
            close(wood_m2, if all { 5958.40014648 } else { 1076.4000244 });
            // The open edge of the wood, without the sides that meet a shed.
            let rim = s.sides.iter().filter(|side| {
                let edge = s.surface.edge(side.slot).unwrap();
                side.support != LAND && edge.kind != EdgeKind::Wall
            });
            let rim_m: f64 = rim
                .map(|side| {
                    let [a, b] = fit::ends(&s.surface, side.slot).map(vector);
                    (b - a).length()
                })
                .sum();
            close(rim_m, if all { 935.200073 } else { 166.200012 });
            for mesh in batches(q) {
                assert!(!mesh.is_empty());
                assert_eq!(mesh.normals.len(), mesh.positions.len());
                assert_eq!(mesh.uvs.len(), mesh.positions.len());
                assert_eq!(mesh.colors.len(), mesh.positions.len());
                assert!(mesh.uvs.iter().flatten().all(|v| v.is_finite()));
                assert_eq!(mesh.indices.len() % 3, 0);
                for i in 0..mesh.indices.len() / 3 {
                    let [a, b, c] = triangle(mesh, i).map(vector);
                    let normal = (b - a).cross(c - a).normalize();
                    let n = vector(mesh.normals[mesh.indices[3 * i] as usize]);
                    assert!(
                        normal.dot(n) > 0.99999,
                        "{model:?} {i} {a:?} {b:?} {c:?} {n:?}"
                    );
                }
            }
            let solids: BTreeMap<_, _> = q.solids.iter().map(|v| (v.id, v)).collect();
            for side in &s.sides {
                let part = solids[&side.solid];
                let Footprint::Box(r) = &part.footprint else {
                    panic!()
                };
                for [x, y, z] in fit::ends(&s.surface, side.slot) {
                    let p = [f64::from(x), f64::from(z)];
                    assert!(r.covers(p));
                    assert!((0..2).any(|k| p[k] == r.min[k] || p[k] == r.max[k]));
                    if let Lid::Timber { support, patch } = part.lid {
                        assert_eq!(y, part.top_y);
                        assert_eq!(support, side.support);
                        assert_eq!(
                            patch,
                            s.surface.triangles()[side.slot.triangle as usize].patch
                        );
                    }
                }
            }
            println!(
                "T7A {model:?} all={all} wood_m2={wood_m2} rim_m={rim_m} street={:?}",
                s.surface.stats()
            );
        }
    }
}

fn strikes(mesh: &MeshData, origin: DVec3, end: DVec3) -> bool {
    let dir = end - origin;
    (0..mesh.indices.len() / 3).any(|i| {
        let [a, b, c] = triangle(mesh, i).map(vector);
        let x = b - a;
        let z = c - a;
        let p = dir.cross(z);
        let det = x.dot(p);
        if det.abs() < 1e-12 {
            return false;
        }
        let v = origin - a;
        let u = v.dot(p) / det;
        let q = v.cross(x);
        let w = dir.dot(q) / det;
        let t = z.dot(q) / det;
        u >= -1e-10 && w >= -1e-10 && u + w <= 1. + 1e-10 && t > 0. && t < 1.
    })
}

/// A host may draw its soil a little below the delivered ground. No slit may
/// open under a shed there.
#[test]
fn the_foot_of_every_shed_goes_on_below_the_ground_it_meets() {
    for model in MODELS {
        for all in [false, true] {
            let s = scene(model, all);
            let stone = &s.quay.batches.fieldstone;
            let foot = f64::from(s.plan.footing_y);
            let mut sheds = BTreeSet::new();
            for side in &s.sides {
                let solid = s.quay.solids.iter().find(|v| v.id == side.solid);
                let Part::Shed(n) = solid.unwrap().part else {
                    continue;
                };
                sheds.insert(n);
                let [a, b] = fit::ends(&s.surface, side.slot).map(vector);
                let at = a.lerp(b, 0.4);
                let reach = 0.02 / (b.x - a.x).hypot(b.z - a.z);
                let [x, z] = [b.x - a.x, b.z - a.z].map(|v| v * reach);
                // A short level line through the face, at right angles to it.
                let hit = |y| {
                    let from = DVec3::new(at.x - z, y, at.z + x);
                    strikes(stone, from, DVec3::new(at.x + z, y, at.z - x))
                };
                for below in [0.001, 0.035, 0.3] {
                    assert!(hit(at.y - below), "{model:?} {n} {below} m below {at:?}");
                }
                assert!(
                    hit(foot + 0.01) && !hit(foot - 0.01),
                    "{model:?} {n} {at:?}"
                );
            }
            assert_eq!(sheds.len(), if all { 11 } else { 2 });
        }
    }
}

fn blocked(a: DVec3, b: DVec3, hull: &[Xz], lo: f64, hi: f64) -> bool {
    let x = [a.x, a.z];
    let y = [b.x, b.z];
    let Some(t) = coverage::contact(x, y, 0., hull) else {
        return false;
    };
    let u = coverage::contact(y, x, 0., hull).unwrap();
    let y0 = a.lerp(b, t).y;
    let y1 = b.lerp(a, u).y;
    y0.min(y1) <= hi && y0.max(y1) >= lo
}

#[test]
fn views_up_and_back_discriminate_roof_wall_gate_and_open_water() {
    for model in MODELS {
        let s = scene(model, false);
        let d = dry_mesh(s);
        let dry = &d.groups[&dry::FinishMaterial::Ground];
        let eye = |support, p: Xz| {
            DVec3::new(
                p[0],
                s.surface.point_on(support, p).unwrap().world_y + 1.552,
                p[1],
            )
        };
        let boards = keys(PAIR).wood;
        let junction = eye(boards, [-419.6, -104.5]);
        let at28 = eye(LAND, nav().node_xz(28));
        let at29 = eye(LAND, nav().node_xz(29));
        let hit = |a, b| batches(&s.quay).iter().any(|m| strikes(m, a, b));
        let [open, shut] = [Office::HighWick, Office::Watch].map(|o| Leaves::at(s.gate, o));
        let hidden = |leaves: &Leaves, a, b| {
            leaves.boxes.iter().any(|&[min, max]| {
                let hull = flat([min, max]).corners();
                blocked(a, b, &hull, min.y.into(), max.y.into())
            })
        };
        for n in [5, 6] {
            let from = eye(boards, s.route(n)[0]);
            let body = s.solid(Part::Shed(n));
            assert!(blocked(
                from,
                at28,
                &footprints()[usize::from(n - 1)],
                f64::from(body.bottom_y),
                f64::from(body.top_y)
            ));
            assert!(hit(from, at28) && hit(at28, from));
        }
        let wet = DVec3::new(-455., s.quay.water.world_y, -110.);
        for (a, b) in [(junction, at29), (at29, junction), (at29, wet)] {
            assert!(!hit(a, b) && !strikes(dry, a, b));
            assert!(!hidden(&open, a, b));
            assert!(!s.stones.iter().any(|m| {
                let [low, high] = m.y.map(f64::from);
                blocked(a, b, &m.outline, low, high)
            }));
        }
        assert!(hidden(&shut, junction, at29));
        // 31 is outside this cut. Compare only occlusion by the delivered
        // quay from the independently sampled regional eye at that node.
        let [x, z] = nav().node_xz(31);
        let y = Terrain::new(model).unwrap().sample([x, z]).unwrap()[0] + 1.552;
        let at31 = DVec3::new(x, y, z);
        assert_eq!(hit(at31, wet), model == Model::Flat);
        let crossing = at31.lerp(wet, (-421.6_f32 as f64 - x) / (wet.x - x));
        let gap = if model == Model::Flat {
            -0.118922
        } else {
            1.262736
        };
        close(crossing.y - 0.355, gap);
    }
}
