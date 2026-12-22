//! An actual piece of the city, with independent choices of regional profile,
//! subdivision and door treatment. The soil under houses is retained for
//! measuring foundations. It confers no right to walk through their walls.

use super::*;
use cathedral_sim::street_surface::{EdgeRef, Pad, Patch, Profile as Finish, Station};

const ROW: std::ops::RangeInclusive<usize> = 82..=92;
const DOORS: [(&str, usize); 3] = [
    ("omb_f0082", 1032),
    ("omb_f0085", 1043),
    ("omb_f0087", 1046),
];

fn road<'a>(plan: &'a CityPlan, name: &str) -> &'a plan::Road {
    plan.roads
        .iter()
        .find(|r| r.id == name)
        .expect("named road")
}

// T1B's trial footprint, rebuilt from the house's actual f32 corners. The
// width and apron depth are hypotheses, not a second house opening rule.
// Replace this trial with the owner's Access and Pad when fitting foundations.
fn apron(plan: &CityPlan, nav: &NavData, key: &str, node: usize, width: f64) -> [Xz; 4] {
    let door = nav.door(key).unwrap();
    assert_eq!((door.node, door.edge), (node, 2));
    let house = plan.buildings.iter().find(|b| b.id == key).unwrap();
    let a = house.polygon[door.edge].map(f64::from);
    let b = house.polygon[(door.edge + 1) % house.polygon.len()].map(f64::from);
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    let tx = (b[0] - a[0]) / len;
    let tz = (b[1] - a[1]) / len;
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let [x, z] = nav.node_xz(node);
    let out = ((x - mid[0]) * tz - (z - mid[1]) * tx).signum();
    let point = |s: f64, depth: f64| {
        [
            mid[0] + s * tx + out * depth * tz,
            mid[1] + s * tz - out * depth * tx,
        ]
    };
    let w = width * 0.5;
    [point(-w, 0.), point(w, 0.), point(w, 1.25), point(-w, 1.25)]
}

fn build(
    plan: &CityPlan,
    nav: &NavData,
    profile: Profile,
    spacing: f64,
    trial: Option<f64>,
) -> StreetSurface {
    let cart = road(plan, "river_cartway");
    let [gate, bend, end]: [Xz; 3] = std::array::from_fn(|i| cart.points[i].map(f64::from));
    assert_eq!(cart.points.len(), 3);
    let wall = road(plan, "south_inner_wall");
    let crossing = wall
        .points
        .windows(2)
        .find(|p| p[0][0] == p[1][0] && f64::from(p[0][1]) < gate[1] && f64::from(p[1][1]) > end[1])
        .unwrap();
    let x = f64::from(crossing[0][0]);
    let radius = f64::from(wall.width_m) * 0.5;
    let (l, r) = (x - radius, x + radius);
    let half = f64::from(cart.width_m) * 0.5;
    let slope = |p: Xz| (p[1] - bend[1]) / (p[0] - bend[0]);
    let offset = |x: f64, side: f64| {
        let m = slope(if x < bend[0] { gate } else { end });
        [x, bend[1] + m * (x - bend[0]) + side * half * m.hypot(1.)]
    };
    let low = |x| offset(x, -1.);
    let high = |x| offset(x, 1.);
    let inner = |bank: super::super::CutBank| {
        f64::from(bank.kerb_x() - bank.outward() * super::super::CUT_KERB_WIDTH_M * 0.5)
    };
    let west = inner(super::super::CutBank::West);
    let east = inner(super::super::CutBank::East);
    // Include the standing box at both ends of each old route. Split both
    // junctions; the dry channel and its stone never overlap the cartway.
    let start = gate[0] - 0.5;
    let far = -246.; // survey ends beyond the last corner of f0092
    let entrance = [low(start), low(l)];
    let side_a = [low(l), low(r)];
    let houses_a = [low(r), low(bend[0]), low(far)];
    let to_cut = [low(far), low(west)];
    let mouth = [low(west), high(west)];
    let from_cut = [high(west), high(far)];
    let houses_b = [high(far), high(bend[0]), high(r)];
    let side_b = [high(r), high(l)];
    let arch = [high(l), high(start), low(start)];
    let arm = |from: Xz, to: Xz, z| [from, [from[0], z], [to[0], z], to];
    let along_e = arm(low(l), low(r), nav.node_xz(444)[1] - 0.5);
    let along_w = arm(high(r), high(l), nav.node_xz(445)[1] + 0.5);
    // The survey sides taper away from both adjacent road edges. They
    // contain the whole first row, its back doors and the nearby street.
    let ground_a = [low(r), [r + 2., -114.], [far - 2., -114.], low(far)];
    let ground_b = [high(far), [far - 2., -69.], [r + 2., -69.], high(r)];
    let limit_z = nav.node_xz(482)[1] + 1.;
    let channel = [
        low(west),
        [west, -100.],
        [east, -100.],
        [east, limit_z],
        [west, limit_z],
        high(west),
    ];
    use EdgeKind::{Limit, Seam};
    // A weight at a vertex is not a clipping plane. Give the inner 4 m
    // cart strip a shared edge of its own before adding the pads.
    let stop = |x| offset(x, -2.0 / half);
    let reserve = [
        low(r),
        stop(r + 2.),
        stop(bend[0]),
        stop(far - 2.),
        low(far),
    ];
    let edges = [
        boundary(1, &entrance[..], Limit),
        boundary(2, &side_a, Seam),
        boundary(3, &houses_a, Seam),
        boundary(4, &to_cut, Limit),
        boundary(5, &mouth, Seam),
        boundary(6, &from_cut, Limit),
        boundary(7, &houses_b, Seam),
        boundary(8, &side_b, Seam),
        boundary(9, &arch, Limit),
        boundary(10, &along_e, Limit),
        boundary(11, &along_w, Limit),
        boundary(12, &ground_a, Limit),
        boundary(13, &ground_b, Limit),
        boundary(14, &channel, Limit),
        boundary(15, &reserve, Seam),
    ];
    let street = [1, 2, 15, 4, 5, 6, 7, 8, 9].map(EdgeRef::forward);
    let join = |seam, edge| [EdgeRef::reversed(seam), EdgeRef::forward(edge)];
    let neighbours = [
        join(2, 10),
        join(8, 11),
        join(3, 12),
        join(7, 13),
        join(5, 14),
        join(15, 3),
    ];
    let centre = [gate, bend, end].map(|xz| Station {
        xz,
        half_width_m: half,
        crown_m: 0.,
    });
    let base = Patch {
        id: 28,
        support: STREET,
        outer: &street,
        holes: &[],
        profile: Finish::Street { centre: &centre },
        spacing_m: spacing,
    };
    let mut patches = vec![base];
    for (refs, id) in neighbours.iter().zip([444, 445, 82, 84, 31, 15]) {
        patches.push(Patch {
            id,
            outer: refs,
            profile: Finish::Ground,
            ..base
        });
    }
    let field = terrain(profile);
    let footprints = DOORS.map(|(key, node)| apron(plan, nav, key, node, trial.unwrap_or(1.45)));
    let entries: [_; DOORS.len()] = std::array::from_fn(|i| {
        let node = DOORS[i].1;
        // The F030 trial reads H 30 cm out from the door centre. It does
        // not assert that a whole level building can be fitted at this Y.
        let [a, b, _, d] = footprints[i];
        let probe = std::array::from_fn(|k| (a[k] + b[k]) * 0.5 + (d[k] - a[k]) * 0.30 / 1.25);
        Pad {
            id: node as u32,
            support: STREET,
            xz: &footprints[i],
            world_y: field.sample(probe).unwrap()[0],
            blend_m: 2.,
        }
    });
    let input = StreetInput {
        patches: &patches,
        edges: &edges,
        pads: if trial.is_some() { &entries } else { &[] },
        links: &[],
    };
    surface(
        &format!("cartway spacing={spacing} trial_width={trial:?}"),
        profile,
        &input,
    )
}

// This catches an unshared edge even if neighbouring strips look continuous.
// An outgoing link must not be needed to walk a seam on the same support.
fn check_seams(mesh: &StreetSurface, field: &Terrain) {
    for id in [2, 3, 5, 7, 8, 15] {
        let chain = mesh.boundary(STREET, id).expect("common boundary");
        assert_eq!(chain.kind, EdgeKind::Seam);
        assert!(chain.corners.len() > 2);
        assert_eq!(chain.parts.len() + 1, chain.corners.len());
        for p in &chain.parts {
            let a = p.forward.unwrap();
            let b = p.reverse.unwrap();
            for (here, opposite) in [(a, b), (b, a)] {
                let edge = mesh.edge(here).unwrap();
                assert_eq!((edge.other, edge.link), (Some(opposite), None));
                let face = mesh.triangles()[here.triangle as usize];
                let other = mesh.triangles()[opposite.triangle as usize];
                assert_eq!(
                    face.corners[here.edge as usize],
                    other.corners[(opposite.edge as usize + 1) % 3]
                );
                assert_ne!(face.patch, other.patch);
            }
        }
    }
    // A real seam protects all triangles on the cart side from pad blending.
    // Sample at the delivered f32 vertices, allowing for their XZ rounding.
    let mut count = 0;
    for face in mesh.triangles().iter().filter(|f| f.patch == 28) {
        for corner in face.corners {
            let [x, y, z] = mesh.vertices()[corner as usize].map(f64::from);
            let h = field.sample([x, z]).unwrap()[0];
            assert!(
                (h - y).abs() < 5e-6,
                "apron reached cart strip {x} {z}: {y} vs {h}"
            );
            count += 1;
        }
    }
    assert!(count > 0);
}

#[derive(Default, Debug)]
struct Survey {
    samples: usize,
    max_error_m: f64,
    max_grade: f64,
    max_crossfall: f64,
    max_corner_rise_m: f64,
}

fn survey(mesh: &StreetSurface, field: &Terrain, points: &[cathedral_sim::Vec3]) -> Survey {
    let mut audit = Survey::default();
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|p| [p.x, p.z]);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        assert!(length > 0.);
        let tx = (b[0] - a[0]) / length;
        let tz = (b[1] - a[1]) / length;
        visit_segment(a, b, 0.125, |p| {
            let hit = mesh
                .point_on(STREET, p)
                .unwrap_or_else(|| panic!("gap at {p:?}"));
            let raw = field.sample(p).unwrap()[0];
            let [dx, dz] = hit.gradient;
            // Right of travel is (-tz,tx) when looking in direction (tx,tz).
            audit.samples += 1;
            audit.max_error_m = audit.max_error_m.max((hit.world_y - raw).abs());
            audit.max_grade = audit.max_grade.max((tx * dx + tz * dz).abs());
            audit.max_crossfall = audit.max_crossfall.max((-tz * dx + tx * dz).abs());
            // Coverage at the four corners is a diagnostic only. The actual
            // bearing solution has to consider the whole box and active solids.
            for x in [-0.352, 0.352] {
                for z in [-0.352, 0.352] {
                    let rise = at(mesh, STREET, [p[0] + x, p[1] + z]) - hit.world_y;
                    audit.max_corner_rise_m = audit.max_corner_rise_m.max(rise);
                }
            }
        });
    }
    assert!(audit.samples > 0 && audit.max_grade.is_finite() && audit.max_crossfall.is_finite());
    audit
}

// Split the probe at all actual edge crossings. A 12.5 cm sampling
// interval can miss the slope on a thin last triangle next to a pad.
fn measure_leg(mesh: &StreetSurface, nav: &NavData, i: usize, j: usize) {
    use bevy::math::DVec2;
    let [a, b] = [i, j].map(|n| DVec2::from_array(nav.node_xz(n)));
    let d = b - a;
    let tangent = d.normalize();
    let mut breaks = vec![0., 1.];
    mesh.visit_bounds(STREET, a.min(b).to_array(), a.max(b).to_array(), |tri| {
        let p = mesh.triangles()[tri as usize].corners.map(|id| {
            let [x, _, z] = mesh.vertices()[id as usize].map(f64::from);
            DVec2::new(x, z)
        });
        for k in 0..3 {
            let side = p[(k + 1) % 3] - p[k];
            let det = d.perp_dot(side);
            if det == 0. {
                continue;
            }
            let diff = p[k] - a;
            let u = diff.perp_dot(side) / det;
            let v = diff.perp_dot(d) / det;
            if (0.0..1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                breaks.push(u);
            }
        }
    });
    breaks.sort_by(f64::total_cmp);
    breaks.dedup_by(|x, y| (*x - *y).abs() < 1e-12);
    let mut grade = 0.0_f64;
    let mut cross = 0.0_f64;
    let mut station = 0.;
    let mut change = 0.;
    for span in breaks.windows(2) {
        let s = (span[0] + span[1]) * 0.5;
        let p = (a + s * d).to_array();
        let g = DVec2::from_array(mesh.point_on(STREET, p).unwrap().gradient);
        let slope = tangent.dot(g);
        if slope.abs() > grade.abs() {
            grade = slope;
            station = s * d.length();
        }
        let right = tangent.perp_dot(g);
        if right.abs() > cross.abs() {
            cross = right;
        }
        change += slope * (span[1] - span[0]) * d.length();
    }
    let dh = at(mesh, STREET, b.to_array()) - at(mesh, STREET, a.to_array());
    assert!(
        (change - dh).abs() < 1e-6,
        "{i} to {j}: integrated {change} vs {dh}"
    );
    eprintln!(
        "M2_DOOR {i} to {j} spans={} delta_m={dh:.7} signed_peak={grade:.7} midpoint_m={station:.7} right_peak={cross:.7}",
        breaks.len() - 1
    );
}

fn check_house_row(mesh: &StreetSurface, plan: &CityPlan, nav: &NavData, locked: bool) {
    for id in ROW {
        let key = format!("omb_f{id:04}");
        let house = plan.buildings.iter().find(|h| h.id == key).unwrap();
        let door = nav.door(&key).unwrap();
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for i in 0..house.polygon.len() {
            let a = house.polygon[i].map(f64::from);
            let b = house.polygon[(i + 1) % house.polygon.len()].map(f64::from);
            visit_segment(a, b, 0.125, |point| {
                let y = at(mesh, STREET, point);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            });
        }
        let [x, z] = nav.node_xz(door.node);
        let y = at(mesh, STREET, [x, z]);
        eprintln!(
            "M2_ROW {key} node={} edge={} y={y:.6} low={min_y:.6} high={max_y:.6}",
            door.node, door.edge
        );
        if locked && DOORS.iter().any(|d| d.0 == key) {
            for dx in [-0.352, 0., 0.352] {
                for dz in [-0.352, 0., 0.352] {
                    let q = at(mesh, STREET, [x + dx, z + dz]);
                    assert!((q - y).abs() < 1e-6, "unlevel trial pad at {key} {dx} {dz}");
                }
            }
        }
    }
}

#[test]
fn real_profiles_on_baked_routes_frontages_and_corners() {
    let nav = streets();
    let plan = plan::load();
    let gate = route(&nav, &[28, 29, 4538, 30, 31], 37, 140.176682112624);
    let tam = route(&nav, &[482, 31, 30, 29, 4576, 445], 60, 230.648133969666);
    let wall = route(&nav, &[444, 29, 445], 37, 144.);
    let front = route(&nav, &[29, 1032], 5, 18.683214391533);
    let calm = route(&nav, &[30, 1046], 4, 12.816005617976);
    let corner = route(&nav, &[1032, 8353, 1041, 1040], 3, 5.862317853274);
    let back = route(&nav, &[8359, 1043, 1045], 2, 6.423796623478);
    let out = nav.offset_route(&tam, 0.4);
    let home = nav.offset_route(&nav.route_nodes(445, 482).unwrap(), 0.4);
    let index = tam.nodes.iter().position(|&i| i == 4576).unwrap();
    assert_eq!(out.len(), tam.points.len());
    assert_eq!(home.len(), tam.points.len());
    assert!((out[index].x + 337.335).abs() < 1e-6);
    let moved = [out[index].x, out[index].z];
    for profile in PROFILES {
        let field = terrain(profile);
        let raw = |p| field.sample(p).unwrap()[0];
        let lane_delta = raw(moved) - raw(nav.node_xz(4576));
        let (rise, expected) = match profile {
            Profile::Flat => (0., 0.),
            Profile::A => (4.5, -0.042683171),
            Profile::B => (7.3, -0.083879993),
        };
        assert!((lane_delta - expected).abs() < 1e-6);
        for (spacing, width) in [(2., None), (1., None), (1., Some(1.45)), (1., Some(1.60))] {
            let mesh = build(&plan, &nav, profile, spacing, width);
            check_seams(&mesh, &field);
            check_house_row(&mesh, &plan, &nav, width.is_some());
            let elevation = |i| at(&mesh, STREET, nav.node_xz(i));
            assert!((elevation(31) - elevation(28) - rise).abs() < 1e-3);
            let actual = at(&mesh, STREET, moved) - elevation(4576);
            for (i, j) in [(1032, 8353), (1043, 8359), (1043, 1045), (1046, 4602)] {
                measure_leg(&mesh, &nav, i, j);
            }
            eprintln!("M2_OFFSET {profile:?} 4576 lane=0.4 H={lane_delta:.7} triangle={actual:.7}");
            assert!((actual - lane_delta).abs() < 0.005);
            for (name, points) in [
                ("gate", &gate.points),
                ("wall", &wall.points),
                ("tam", &tam.points),
                ("out", &out),
                ("home", &home),
                ("front", &front.points),
                ("corner", &corner.points),
                ("calm", &calm.points),
                ("back", &back.points),
            ] {
                let result = survey(&mesh, &field, points);
                eprintln!("M2_SURVEY {name} {result:?}");
                if profile == Profile::Flat {
                    assert_eq!(result.max_error_m, 0.);
                }
            }
        }
    }
}
