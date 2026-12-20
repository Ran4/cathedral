//! Pilot subdivision. Each intersection is computed once from the same
//! f32 outlines that supply the old paving. A material boundary is not a
//! climb, and a stair which cuts into the east side is not ground.
use super::*;
use crate::city::terrain_mesh::{self as tm, FinishMaterial as Mat, FinishSource as Source};
use cathedral_sim::street_surface::{
    Boundary, EdgeKind, EdgeRef, Pad, Patch, Profile as Course, Station, StreetInput,
};
use std::collections::{BTreeMap, BTreeSet};

type Line = [Xz; 2];

fn at_x([[x0, z0], [x1, z1]]: Line, x: f64) -> Xz {
    [x, z0 + (x - x0) * (z1 - z0) / (x1 - x0)]
}

fn at_z([[x0, z0], [x1, z1]]: Line, z: f64) -> Xz {
    [x0 + (z - z0) * (x1 - x0) / (z1 - z0), z]
}

fn cross([a, b]: Line, [c, d]: Line) -> Xz {
    use bevy::math::DVec2;
    let [a, b, c, d] = [a, b, c, d].map(DVec2::from_array);
    let den = (b - a).perp_dot(d - c);
    let t = (c - a).perp_dot(d - c) / den;
    let s = (c - a).perp_dot(b - a) / den;
    assert!((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s));
    (a + t * (b - a)).to_array()
}

struct Region {
    patch: u32,
    material: Mat,
    outline: Vec<Xz>,
}

fn regions(plan: &CityPlan, nav: &NavData, gate: &w::GatePlan) -> Vec<Region> {
    let source = tm::outlines(plan).unwrap();
    let get = |key| {
        source
            .iter()
            .find(|f| f.source == key)
            .unwrap()
            .xz
            .as_slice()
    };
    let cart = "river_cartway";
    let crossroad = "south_inner_wall";
    let a = get(Source::Strip {
        road: cart,
        segment: 0,
    });
    let b = get(Source::Strip {
        road: cart,
        segment: 1,
    });
    let cap = get(Source::Cap {
        road: cart,
        point: 0,
    });
    let corner = get(Source::Cap {
        road: cart,
        point: 1,
    });
    let side = get(Source::Strip {
        road: crossroad,
        segment: 2,
    });
    let approach = get(Source::Strip {
        road: crossroad,
        segment: 1,
    });
    let end_a = get(Source::Cap {
        road: crossroad,
        point: 2,
    });
    let end_b = get(Source::Cap {
        road: crossroad,
        point: 3,
    });
    let dry = get(Source::DryCentre);
    let (left, right) = (side[1][0], side[0][0]);
    let (west, east) = (dry[0][0], dry[1][0]);
    let start = -354.;
    let far = -246.;
    let axle = plan.roads.iter().find(|r| r.id == cart).unwrap();
    let [entry, bend, near] = std::array::from_fn(|i| axle.points[i].map(f64::from));
    let offset = |x: f64, width: f64| {
        let q = if x < bend[0] { entry } else { near };
        let m = (q[1] - bend[1]) / (q[0] - bend[0]);
        [x, bend[1] + m * (x - bend[0]) + width * m.hypot(1.)]
    };
    let lo = [a[0], a[3]];
    let hi = [a[1], a[2]];
    let lo_b = [b[0], b[3]];
    let hi_b = [b[1], b[2]];
    let near_lo = at_x(lo, left);
    let join_lo = at_x(lo, right);
    let join_hi = at_x(hi, right);
    let near_hi = at_x(hi, left);
    let far_lo = at_x(lo_b, far);
    let far_hi = at_x(hi_b, far);
    let toe = at_x(lo_b, west);
    let head = at_x(hi_b, west);
    let arc_b = cross([b[0], b[1]], [corner[3], corner[4]]);
    let arc_a = cross([corner[3], corner[4]], [a[2], a[3]]);
    let key = at_x([cap[8], cap[9]], start);
    let back = at_x([cap[3], cap[4]], start);
    let small = cross([a[0], a[1]], [cap[9], cap[10]]);
    let big = cross([a[0], a[1]], [cap[3], cap[4]]);
    let p = offset(right + 2., -2.);
    let q = offset(bend[0], -2.);
    let r = offset(far - 2., -2.);
    let [outside_a, outside_b] = gate.approaches().unwrap().outside;
    let front = [start, outside_a[1]];
    let rear = [start, outside_b[1]];
    let lead = at_z([cap[6], cap[7]], front[1]);
    let tail = at_z([cap[5], cap[6]], rear[1]);
    assert_eq!(lead, cap[7]);
    let half = f64::from(axle.width_m) * 0.5;
    let za = nav.node_xz(444)[1] - 0.5;
    let zb = nav.node_xz(445)[1] + 0.5;
    let foot = at_z([approach[1], approach[2]], za);
    let hip = cross([approach[2], approach[3]], [end_a[6], end_a[7]]);
    let high = at_z([end_b[5], end_b[6]], zb);
    let mut list = Vec::new();
    let mut add = |patch, material, outline| {
        list.push(Region {
            patch,
            material,
            outline,
        })
    };
    // 48 square metres west of the old control, including the actual
    // twelve-sided cap clipped to the four-metre lane. No tower extension.
    add(
        2803,
        Mat::Ground,
        vec![outside_a, lead, cap[6], tail, outside_b],
    );
    add(2804, Mat::Cobbles, vec![lead, front, rear, tail, cap[6]]);
    add(
        2801,
        Mat::Ground,
        vec![offset(start, -half), a[0], small, cap[9], key],
    );
    add(2802, Mat::Ground, vec![a[1], at_x(hi, start), back, big]);
    add(
        28,
        Mat::Cobbles,
        vec![
            a[0], near_lo, join_lo, p, q, r, far_lo, toe, head, far_hi, b[1], arc_b, arc_a, a[2],
            join_hi, near_hi, a[1], big, back, rear, front, key, cap[9], small,
        ],
    );
    let turn = cross(lo, lo_b);
    add(15, Mat::Cobbles, vec![far_lo, r, q, p, join_lo, turn]);
    add(
        82,
        Mat::Ground,
        vec![
            far_lo,
            turn,
            join_lo,
            [right + 2., -114.],
            [far - 2., -114.],
        ],
    );
    add(
        84,
        Mat::Ground,
        vec![
            join_hi,
            a[2],
            arc_a,
            arc_b,
            b[1],
            far_hi,
            [far - 2., -69.],
            [right + 2., -69.],
        ],
    );
    add(
        4441,
        Mat::Ground,
        vec![[left, za], foot, approach[2], hip, end_a[6]],
    );
    add(
        444,
        Mat::Cobbles,
        vec![
            join_lo,
            near_lo,
            end_a[6],
            hip,
            approach[2],
            foot,
            [right, za],
        ],
    );
    add(4451, Mat::Ground, vec![end_b[6], high, [left, zb]]);
    add(
        445,
        Mat::Cobbles,
        vec![near_hi, join_hi, [right, zb], high, end_b[6]],
    );
    // Cut furniture 24 is retained by its own builder. Exclude steps 4–8
    // and all three intersecting cheek courses from the level street.
    let stair = |part| get(Source::Stair { fixture: 24, part });
    let mut cut = vec![[west, -100.], [stair(8)[0][0], -100.]];
    for part in (4..=8).rev() {
        let tread = stair(part);
        let mut z = tread[3][1];
        if part <= 6 {
            let half_head = super::super::cut_stair_half_head(super::super::cut_stair_seed(
                super::super::CutBank::East,
                -100.,
            ));
            let half_z = half_head - super::super::CUT_STAIR_BATTER_M * part as f32;
            z = f64::from((-100_f32 + (half_z + 0.17)) + 0.17);
            if part == 6 {
                cut.push(tread[3]);
            }
        }
        cut.extend([[tread[3][0], z], [tread[2][0].min(east), z]]);
    }
    // Same DryCentre piece through both station cuts and ten metres
    // beyond the turnaround. Only the two far corners change, so the
    // old limit at station + 1 m leaves neither a seam nor a collider.
    let station = nav.node_xz(482);
    assert_eq!(station, [-213.375, -63.125]);
    let limit = station[1] + 10.;
    assert_eq!((limit as f32).to_bits(), 0xc2548000);
    assert_eq!([west, east], [-218.35000610351562, -208.64999389648438]);
    assert!(dry.iter().any(|p| p[1] >= limit) && dry.iter().any(|p| p[1] <= -100.));
    cut.extend([[east, limit], [west, limit], head, toe]);
    add(31, Mat::DryCut, cut);
    list
}

// Directed split points are shared before triangulation. No position
// tolerance: a second f64 source narrowing to the same f32 is a conflict.
fn bits(p: Xz) -> [u32; 2] {
    p.map(|x| (x as f32).to_bits())
}

struct Segment {
    ends: Line,
    kind: EdgeKind,
}

// Preserve the owner's independent f32 references. The port entrance splits
// the former western closing edge. The eight eastern stair/cheek interiors
// are deliberately outside the delivered street, their borders are not.
#[test]
fn shared_material_edges_from_actual_stone_earth_and_dry_cut() {
    let city = plan::load();
    let nav = navigation();
    let wall = portal(&city, &Terrain::new(Profile::Flat).unwrap(), &nav);
    let list = regions(&city, &nav, &wall.gates[0]);
    let mut directed = BTreeSet::new();
    let mut points = BTreeSet::new();
    let axis = bits([-218.35000610351562, -87.72045482288708]);
    for patch in list {
        for (i, &p) in patch.outline.iter().enumerate() {
            let q = patch.outline[(i + 1) % patch.outline.len()];
            let (a, b) = (bits(p), bits(q));
            points.insert(a);
            if a[0] == axis[0]
                && b[0] == axis[0]
                && (p[1] + 87.72045482288708) * (q[1] + 87.72045482288708) < 0.
            {
                points.insert(axis);
                assert!(directed.insert((a, axis)));
                assert!(directed.insert((axis, b)));
            } else {
                assert!(directed.insert((a, b)));
            }
        }
    }
    let mut wanted = BTreeSet::new();
    let mut count = 0;
    for (name, extension) in [("kedjor.tsv", false), ("fogar.tsv", true)] {
        let data = crate::terrain_trial::input::data(name);
        let mut lines = data.lines();
        let fields: Vec<_> = lines.next().unwrap().split('\t').collect();
        let index = |k: &str| fields.iter().position(|&s| s == k).unwrap();
        for row in lines {
            let v: Vec<_> = row.split('\t').collect();
            let id: usize = v[0].parse().unwrap();
            if id > 64 || (61..=63).contains(&id) != extension {
                continue;
            }
            let read = |field: &str| v[index(field)].parse::<f64>().unwrap();
            let a = bits([read("xa"), read("za")]);
            let b = bits([read("xb"), read("zb")]);
            wanted.extend([a, b]);
            if id == 26 {
                let lead = bits([-354., -92.625]);
                let rear = bits([-354., -96.625]);
                for key in [(a, lead), (lead, rear), (rear, b)] {
                    assert!(directed.contains(&key), "port {key:?}")
                }
            } else {
                assert!(
                    directed.contains(&(a, b)),
                    "missing directed edge {name} {row}"
                );
                if !extension && v[index("V")] != "-" && !(50..=60).contains(&id) {
                    assert!(directed.contains(&(b, a)), "missing partner {name} {row}");
                }
            }
            count += 1;
        }
    }
    assert_eq!(count, 65);
    assert!(wanted.is_subset(&points));
    eprintln!(
        "M2_SEAMS retained={count} distinct={} portal_plus={} no_double_line=true",
        wanted.len(),
        points.len() - wanted.len()
    );
}

// Preserve original ids at the perimeter and find the two edges by owner,
// direction and endpoints. Each new line is one limit with five segments.
const EXTENSIONS: [(u32, [Xz; 6]); 2] = [
    (
        82,
        [
            [-332., -114.],
            [-276.625, -114.],
            [-276.625, -124.25],
            [-265., -124.25],
            [-265., -114.],
            [-248., -114.],
        ],
    ),
    (
        84,
        [
            [-248., -69.],
            [-284., -69.],
            [-284., -55.5],
            [-304., -55.5],
            [-304., -69.],
            [-332., -69.],
        ],
    ),
];

fn extensions(rows: &[Region], outlines: &[Vec<EdgeRef>], lines: &[Segment]) -> [usize; 2] {
    assert_eq!(rows.len(), outlines.len());
    let slots = EXTENSIONS.map(|(owner, chain)| {
        let mut found = None;
        for (row, refs) in rows.iter().zip(outlines) {
            if row.patch != owner {
                continue;
            }
            assert_eq!(row.material, Mat::Ground);
            for edge in refs {
                let index = edge.id as usize - 1;
                let line = &lines[index];
                if line.ends == [chain[0], chain[5]] {
                    assert!(!edge.reverse && line.kind == EdgeKind::Limit);
                    assert!(found.replace(index).is_none());
                }
            }
        }
        found.expect("missing directed exterior")
    });
    assert_ne!(slots[0], slots[1]);
    slots
}

#[test]
fn the_display_exterior_replaces_two_whole_edges_and_preserves_material_pairs() {
    let nav = navigation();
    let result = super::display(Profile::Flat, &nav);
    let s = &result.site.street;
    for ((patch, path), old_id) in EXTENSIONS.into_iter().zip([39, 42]) {
        let c = s.boundary(STREET, old_id).unwrap();
        assert_eq!(c.kind, EdgeKind::Limit);
        let mut seen = BTreeSet::new();
        for (i, p) in c.parts.iter().enumerate() {
            let slot = p.forward.xor(p.reverse).expect("one-sided limit");
            assert_eq!(s.triangles()[slot.triangle as usize].patch, patch);
            assert!(s.edge(slot).unwrap().link.is_none());
            let j = p.segment as usize;
            for k in 0..=1 {
                let [x, _, z] = s.vertices()[c.corners[i + k] as usize];
                let pos = [f64::from(x), f64::from(z)];
                let (a, b) = (path[j], path[j + 1]);
                for d in 0..2 {
                    assert!((a[d].min(b[d])..=a[d].max(b[d])).contains(&pos[d]));
                }
                if k == 0 && seen.insert(j) {
                    assert_eq!(pos, a);
                }
                if k == 1
                    && c.parts
                        .get(i + 1)
                        .is_none_or(|next| next.segment != p.segment)
                {
                    assert_eq!(pos, b);
                }
            }
        }
        assert_eq!(seen, BTreeSet::from([0, 1, 2, 3, 4]));
    }
    let interior = s.boundary(STREET, 30).unwrap();
    assert_eq!(interior.kind, EdgeKind::Seam);
    for p in &interior.parts {
        let ab = p.forward.unwrap();
        let ba = p.reverse.unwrap();
        assert_eq!(
            BTreeSet::from([
                s.triangles()[ab.triangle as usize].patch,
                s.triangles()[ba.triangle as usize].patch
            ]),
            BTreeSet::from([28, 84])
        );
        assert_eq!(s.edge(ab).unwrap().other, Some(ba));
        assert_eq!(s.edge(ba).unwrap().other, Some(ab));
    }
    let cut = s.boundary(STREET, 25).unwrap();
    assert_eq!(cut.kind, EdgeKind::Seam);
    assert_eq!(
        cut.corners
            .iter()
            .filter(|&&id| {
                let [x, _, z] = s.vertices()[id as usize];
                [x.to_bits(), z.to_bits()] == bits([-218.35000610351562, -87.72045482288708])
            })
            .count(),
        1
    );
}

pub(super) fn assemble(
    plan: &CityPlan,
    nav: &NavData,
    profile: Profile,
    houses: &[f::FoundationPlan],
    scope: Scope,
    gate: &w::GatePlan,
) -> (StreetSurface, tm::TerrainMesh) {
    let regions = regions(plan, nav, gate);
    let mut keys: BTreeMap<_, usize> = BTreeMap::new();
    let mut points = BTreeMap::new();
    let mut lines: Vec<Segment> = Vec::new();
    let mut outlines = Vec::new();
    let mut materials = Vec::new();
    let mut patch_ids = BTreeSet::new();
    for region in &regions {
        let ring = &region.outline;
        let mut refs = Vec::new();
        assert!(patch_ids.insert(region.patch));
        for (i, &a) in ring.iter().enumerate() {
            if let Some(old) = points.insert(bits(a), a) {
                assert_eq!(old, a);
            }
            let b = ring[(i + 1) % ring.len()];
            let (j, k) = (bits(a), bits(b));
            assert_ne!(j, k);
            let name = (j.min(k), j.max(k));
            let (id, reverse) = if let Some(&id) = keys.get(&name) {
                let prev: &mut Segment = &mut lines[id];
                assert_eq!(prev.ends, [b, a]);
                assert_eq!(prev.kind, EdgeKind::Limit);
                prev.kind = EdgeKind::Seam;
                (id, true)
            } else {
                let id = lines.len();
                keys.insert(name, id);
                let stair = region.patch == 31 && (1..=11).contains(&i);
                lines.push(Segment {
                    ends: [a, b],
                    kind: if stair {
                        EdgeKind::Hole
                    } else {
                        EdgeKind::Limit
                    },
                });
                (id, false)
            };
            refs.push(EdgeRef {
                id: u32::try_from(id + 1).unwrap(),
                reverse,
            });
        }
        outlines.push(refs);
        materials.push(tm::PatchFinish {
            support: STREET,
            patch: region.patch,
            owner: tm::TopOwner::Terrain,
            material: region.material,
        });
    }
    // One shared station at the cart axis on the west bank. The midpoint
    // of the strip differs by 1.74 nm, but both narrow to one f32 value.
    // Deliver both sides in one boundary chain, in opposite order.
    let cart = plan.roads.iter().find(|r| r.id == "river_cartway").unwrap();
    let axis = at_x(
        [cart.points[1], cart.points[2]].map(|p| p.map(f64::from)),
        -218.35000610351562,
    );
    let at_bank: Vec<_> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            let [a, b] = l.ends;
            l.kind == EdgeKind::Seam
                && a[0] == axis[0]
                && b[0] == axis[0]
                && a[1].min(b[1]) < axis[1]
                && a[1].max(b[1]) > axis[1]
        })
        .collect();
    assert_eq!(at_bank.len(), 1);
    let (bank_slot, bank) = at_bank[0];
    let chain = [bank.ends[0], axis, bank.ends[1]];
    assert_eq!(bits(axis), bits([-218.35000610351562, -87.72045482288708]));
    assert!(points.insert(bits(axis), axis).is_none());
    let [bottom, top] = extensions(&regions, &outlines, &lines);
    let visual = scope == Scope::Display;
    let mut edges: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| Boundary {
            id: (i + 1) as u32,
            xz: if i == bank_slot {
                &chain[..]
            } else if visual && i == bottom {
                &EXTENSIONS[0].1[..]
            } else if visual && i == top {
                &EXTENSIONS[1].1[..]
            } else {
                &l.ends[..]
            },
            kind: l.kind,
        })
        .collect();
    let mut openings = Vec::new();
    let mut walls = BTreeMap::new();
    let mut pads = vec![gate.seat.pad()];
    for h in houses {
        let mut ring = Vec::new();
        for line in &h.boundaries {
            assert_eq!(line.key.support, STREET);
            assert!(walls.insert(line.key.id, line.solid).is_none());
            edges.push(Boundary {
                id: line.key.id,
                xz: &line.xz,
                kind: EdgeKind::Wall,
            });
            ring.push(EdgeRef::forward(line.key.id));
        }
        let patch = row::plot(&h.building).patch;
        openings.push((patch, ring));
        for p in &h.pads {
            pads.push(Pad {
                id: p.id,
                support: p.support,
                xz: &p.outline,
                world_y: p.world_y,
                blend_m: p.blend_m,
            });
        }
    }
    if visual {
        assert_eq!(walls.len(), 4 * row::BLOCK.len());
        assert_eq!(pads.len(), 3);
        for id in [82, 84] {
            assert_eq!(openings.iter().filter(|(k, _)| *k == id).count(), 7);
        }
    }
    let holes: Vec<Vec<_>> = regions
        .iter()
        .map(|r| {
            openings
                .iter()
                .filter(|(k, _)| *k == r.patch)
                .map(|(_, refs)| refs.as_slice())
                .collect()
        })
        .collect();
    // Same stations on each bank of the stone/earth seam. Preserve the
    // initial control's zero crown independently of the selected material.
    let centre: Vec<_> = cart
        .points
        .iter()
        .map(|p| Station {
            xz: p.map(f64::from),
            half_width_m: f64::from(cart.width_m) * 0.5,
            crown_m: 0.,
        })
        .collect();
    let patches: Vec<_> = regions
        .iter()
        .zip(&outlines)
        .zip(&holes)
        .map(|((r, outer), holes)| Patch {
            id: r.patch,
            support: STREET,
            outer,
            holes,
            profile: match r.patch {
                28 | 15 | 82 | 84 => Course::Street { centre: &centre },
                _ => Course::Ground,
            },
            spacing_m: 1.,
        })
        .collect();
    let input = StreetInput {
        patches: &patches,
        edges: &edges,
        pads: &pads,
        links: &[],
    };
    let street = terrain_binding::surface(
        if visual { "river-display" } else { "river-03" },
        profile,
        &input,
    );
    let bank = street.boundary(STREET, (bank_slot + 1) as u32).unwrap();
    assert!(bank.parts.iter().any(|e| e.segment == 0));
    assert!(bank.parts.iter().any(|e| e.segment == 1));
    assert_eq!(
        bank.corners
            .iter()
            .filter(|&&i| {
                let [x, _, z] = street.vertices()[i as usize];
                [x.to_bits(), z.to_bits()] == bits(axis)
            })
            .count(),
        1
    );
    let mut sides = Vec::new();
    let mut shared_parts = 0;
    for chain in street.boundaries() {
        for part in &chain.parts {
            if chain.kind == EdgeKind::Seam {
                shared_parts += 1;
                let (i, j) = (part.forward.unwrap(), part.reverse.unwrap());
                assert_eq!(street.edge(i).unwrap().other, Some(j));
                assert_eq!(street.edge(j).unwrap().other, Some(i));
            } else {
                let slot = part.forward.xor(part.reverse).unwrap();
                let (owner, solid) = match chain.kind {
                    EdgeKind::Wall => (tm::EdgeOwner::House, Some(walls[&chain.id])),
                    EdgeKind::Hole => (tm::EdgeOwner::External, None),
                    EdgeKind::Limit => (tm::EdgeOwner::Open, None),
                    _ => panic!("unexpected exposed slot {slot:?}"),
                };
                sides.push(tm::EdgeFinish { slot, owner, solid });
            }
        }
    }
    if visual {
        eprintln!(
            "M2_DISPLAY_SURFACE {profile:?} corners={} triangles={} seam_parts={shared_parts}",
            street.vertices().len(),
            street.triangles().len()
        );
    }
    let elapsed = std::time::Instant::now();
    let visible = tm::build(
        &street,
        &tm::FinishPlan {
            patches: &materials,
            edges: &sides,
        },
    )
    .unwrap();
    assert_eq!(visible.stats.top_triangles, street.triangles().len());
    assert_eq!(visible.groups.len(), 3);
    for m in [Mat::Ground, Mat::Cobbles, Mat::DryCut] {
        assert!(visible.groups.contains_key(&m));
    }
    eprintln!(
        "M2_TOP {profile:?} corners={} boundaries={} us={} {:?}",
        points.len(),
        lines.len(),
        elapsed.elapsed().as_micros(),
        visible.stats
    );
    // Material at the actual endpoints and through the turn.
    for (node, m) in [
        (1032, Mat::Ground),
        (1046, Mat::Ground),
        (31, Mat::DryCut),
        (482, Mat::DryCut),
        (29, Mat::Cobbles),
    ] {
        let h = street.point_on(STREET, nav.node_xz(node)).unwrap();
        let k = street.triangles()[h.triangle as usize].patch;
        assert_eq!(materials.iter().find(|p| p.patch == k).unwrap().material, m);
    }
    measure_route(nav, &street, &materials);
    (street, visible)
}

// Intersect the actual paired triangle edges with each directed graph
// segment. The finish is determined by the delivered patch, not by whether
// a height was computed with Street or Ground.
fn measure_route(nav: &NavData, street: &StreetSurface, finishes: &[tm::PatchFinish]) {
    use bevy::math::DVec2;
    let mut route = vec![28];
    for next in [29, 1032, 29, 30, 1046, 30, 31, 482] {
        let start = *route.last().unwrap();
        let r = nav.route_nodes(start, next).unwrap();
        assert_eq!(r.nodes.first(), Some(&start));
        assert_eq!(r.nodes.last(), Some(&next));
        route.extend_from_slice(&r.nodes[1..]);
    }
    assert_eq!(route.len(), 63);
    let at = |i| {
        let [x, _, z] = street.vertices()[i as usize];
        DVec2::new(f64::from(x), f64::from(z))
    };
    let mut seams = Vec::new();
    for (i, t) in street.triangles().iter().enumerate() {
        for (k, e) in t.edges.iter().enumerate() {
            if let Some(other) = e.other
                && other.triangle as usize > i
                && street.triangles()[other.triangle as usize].patch != t.patch
            {
                seams.push([at(t.corners[k]), at(t.corners[(k + 1) % 3])]);
            }
        }
    }
    let mut measurements = Vec::new();
    for direction in ["out", "back"] {
        let mut totals = [0_f64; 3];
        let mut pieces = 0;
        for pair in route.windows(2) {
            let from = DVec2::from_array(nav.node_xz(pair[0]));
            let d = DVec2::from_array(nav.node_xz(pair[1])) - from;
            let mut cuts = vec![0., 1.];
            for &[a, b] in &seams {
                let edge = b - a;
                let det = d.perp_dot(edge);
                if det == 0. {
                    continue;
                }
                let s = (a - from).perp_dot(edge) / det;
                let u = (a - from).perp_dot(d) / det;
                if s > 0. && s < 1. && (0.0..=1.0).contains(&u) {
                    cuts.push(s);
                }
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup();
            for part in cuts.windows(2) {
                let pos = from + d * ((part[0] + part[1]) * 0.5);
                let h = street
                    .point_on(STREET, pos.to_array())
                    .unwrap_or_else(|| panic!("no finish {pair:?} {pos:?}"));
                let k = street.triangles()[h.triangle as usize].patch;
                let m = finishes
                    .iter()
                    .find(|f| f.patch == k && f.support == STREET)
                    .unwrap()
                    .material;
                let idx = match m {
                    Mat::Cobbles => 0,
                    Mat::Ground => 1,
                    Mat::DryCut => 2,
                    _ => panic!("other finish {pair:?}"),
                };
                totals[idx] += d.length() * (part[1] - part[0]);
                pieces += 1;
            }
        }
        let sum: f64 = totals.iter().sum();
        eprintln!(
            "M2_FINISH {direction} edges=62 pieces={pieces} cobbles_earth_dry={totals:?} total={sum:.9}"
        );
        assert!((sum - 227.675122).abs() < 0.000001);
        for (found, reference) in totals.iter().zip([187.091849, 11.103130, 29.480143]) {
            // Reports use decimal stationing. Sum errors from one f32
            // narrowing per boundary coordinate, not a geometric weld.
            assert!(
                (*found - reference).abs() < 0.0002,
                "station length {found} vs {reference}"
            );
        }
        measurements.push(totals);
        route.reverse();
    }
    for i in 0..3 {
        assert!((measurements[0][i] - measurements[1][i]).abs() < 1e-9);
    }
}
