//! The whole city in one run. Everything is counted and listed before
//! anything is judged, so one run shows every refusal with its place.
use super::super::cdt::Net;
use super::super::city::{self, CityGround, House};
use super::super::geometry::{Key, contains, lerp, orient, project, sides, sub};
use super::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

const PLAN: &str = include_str!("../../../../../lore/places/ombreval_buildings.json");
const NAV: &str = include_str!("../../../../../assets/world/navigation.json");
const CELLS: &[u8] = include_bytes!("../../../../../assets/world/navigation.bin");
const LIMITS: [Xz; 2] = [[-402.5, -500.], [385., 390.]];
/// Ground and street continue below these four.
const PASSABLE: [&str; 4] = [
    "named_malt_house",
    "named_chain_bridge",
    "named_tally_bridge",
    "named_eel_bridge",
];
/// The church floor belongs to its own support.
const CHURCH: &str = "named_lanthorn";
/// The two floors of the church that people walk on, as `bake_navigation.py` draws them: the
/// runner from the west doors, a cell longer than it says there, and the nave between its piers.
const NAVE: [[Xz; 2]; 2] = [[[-3.75, 28.75], [3.75, 81.5]], [[-11.5, 34.], [11.5, 71.5]]];
/// The houses with rooms or yards that people walk into, and how many cells are open within the
/// plan of each. What one stands on there belongs to the house.
const ROOMS: [(&str, usize); 13] = [
    ("named_bellstand_tower", 267),
    ("named_hungry_ox", 1086),
    ("named_saint_marens", 8074),
    ("named_moorings_3", 533),
    ("named_cloth_hall_1", 1312),
    ("named_cloth_hall_2", 873),
    ("named_cloth_hall_3", 476),
    ("named_cloth_hall_4", 809),
    ("named_cloth_hall_5", 413),
    ("named_cloth_hall_6", 798),
    ("omb_f0143", 64),
    ("omb_f0144", 51),
    ("omb_f0145", 83),
];
/// Review figure for streets, in metres per metre. It forbids no walking.
const REVIEW: f64 = 0.12;
/// Largest accepted distance from the regional ground, at the centre of a face.
const SAG: f64 = 0.02;

/// One refusal: what, on which patch or link, where, and value against limit.
#[derive(Debug)]
struct Refusal {
    what: &'static str,
    id: u32,
    at: Xz,
    value: f64,
    limit: f64,
}

fn list(label: &str, refusals: &[Refusal]) {
    for r in refusals {
        eprintln!(
            "T1B_REFUSED {label} {} id={} x={:.3} z={:.3} value={} limit={}",
            r.what, r.id, r.at[0], r.at[1], r.value, r.limit
        );
    }
    eprintln!("T1B_REFUSED_TOTAL {label} {}", refusals.len());
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn point_of(v: &Value) -> Xz {
    [number(&v[0]), number(&v[1])]
}

struct Building {
    id: u32,
    name: String,
    xz: Vec<Xz>,
}

/// Every footprint in the f32 coordinates of the game's plan.
fn buildings() -> Vec<Building> {
    let plan: Value = serde_json::from_str(PLAN).unwrap();
    plan["buildings"]
        .as_array()
        .unwrap()
        .iter()
        .zip(1..)
        .map(|(b, id)| Building {
            id,
            name: b["id"].as_str().unwrap().to_owned(),
            xz: b["polygon"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| point_of(p).map(|v| f64::from(v as f32)))
                .collect(),
        })
        .collect()
}

fn solid(all: &[Building]) -> Vec<House<'_>> {
    all.iter()
        .filter(|b| !PASSABLE.contains(&b.name.as_str()))
        .map(|b| House {
            id: b.id,
            xz: &b.xz,
        })
        .collect()
}

struct Walk {
    origin: Xz,
    step: f64,
    width: usize,
    height: usize,
    cells: Vec<u8>,
    nodes: Vec<Xz>,
    links: Vec<[usize; 2]>,
}

impl Walk {
    /// Every cell of the small ground, all of them open.
    fn small() -> Self {
        let [width, height] = [0, 1].map(|k| (4. * (SMALL[1][k] - SMALL[0][k])) as usize);
        Self {
            origin: SMALL[0],
            step: 0.25,
            width,
            height,
            cells: vec![255; width * height / 8],
            nodes: Vec::new(),
            links: Vec::new(),
        }
    }

    fn load() -> Self {
        Self::read(NAV, CELLS)
    }

    fn read(nav: &str, cells: &[u8]) -> Self {
        let nav: Value = serde_json::from_str(nav).unwrap();
        let grid = &nav["grid"];
        let count = |v: &Value| v.as_u64().unwrap() as usize;
        let rows = |k: &str| nav[k].as_array().unwrap().iter();
        Self {
            origin: [number(&grid["x0"]), number(&grid["z0"])],
            step: number(&grid["cell_m"]),
            width: count(&grid["w"]),
            height: count(&grid["h"]),
            cells: cells.to_vec(),
            nodes: rows("nodes").map(point_of).collect(),
            links: rows("edges")
                .map(|e| [count(&e[0]), count(&e[1])])
                .collect(),
        }
    }

    fn open(&self, i: usize) -> bool {
        (self.cells[i >> 3] >> (7 - (i & 7))) & 1 == 1
    }

    fn centre(&self, i: usize) -> Xz {
        let [x, z] = [i % self.width, i / self.width].map(|k| (k as f64 + 0.5) * self.step);
        [self.origin[0] + x, self.origin[1] + z]
    }

    /// Cells whose centre is in a closed triangle, and if it is strictly inside.
    fn visit(&self, [a, b, c]: [Xz; 3], mut visit: impl FnMut(usize, bool)) {
        let turn = if orient(a, b, c) < 0. { -1. } else { 1. };
        let span = |k: usize, n: usize| {
            let lo = a[k].min(b[k]).min(c[k]) - self.origin[k];
            let hi = a[k].max(b[k]).max(c[k]) - self.origin[k];
            let first = (lo / self.step - 0.5).ceil().max(0.) as usize;
            let end = ((hi / self.step - 0.5).floor() + 1.).max(0.) as usize;
            first..end.min(n)
        };
        for row in span(1, self.height) {
            for column in span(0, self.width) {
                let i = row * self.width + column;
                let p = self.centre(i);
                // Both users of an edge evaluate the same determinant.
                let side = |u: Xz, v: Xz| {
                    if u < v {
                        orient(u, v, p)
                    } else {
                        -orient(v, u, p)
                    }
                };
                let least = [(a, b), (b, c), (c, a)]
                    .map(|(u, v)| side(u, v) * turn)
                    .into_iter()
                    .fold(f64::INFINITY, f64::min);
                if least >= 0. {
                    visit(i, least > 0.);
                }
            }
        }
    }
}

fn plan_of(mesh: &StreetSurface, t: &Triangle) -> [Xz; 3] {
    t.corners.map(|i| {
        let [x, _, z] = mesh.vertices()[i as usize];
        [f64::from(x), f64::from(z)]
    })
}

fn middle([a, b, c]: [Xz; 3]) -> Xz {
    [0, 1].map(|k| (a[k] + b[k] + c[k]) / 3.)
}

/// Every walkable cell needs one top. No cell at all may have two.
/// Return the number of walkable cells left to the church floor, and to that of each room.
fn cover(
    walk: &Walk,
    faces: impl Iterator<Item = (u32, [Xz; 3])>,
    church: &[Xz],
    rooms: &[&[Xz]],
    refused: &mut Vec<Refusal>,
) -> (usize, Vec<usize>) {
    let mut seen = vec![0_u8; walk.width * walk.height];
    for (patch, face) in faces {
        walk.visit(face, |i, strict| {
            if strict && seen[i] & 2 != 0 {
                refused.push(Refusal {
                    what: "double_top",
                    id: patch,
                    at: walk.centre(i),
                    value: 2.,
                    limit: 1.,
                });
            }
            seen[i] |= if strict { 3 } else { 1 };
        });
    }
    let mut inner = 0;
    let mut within = vec![0; rooms.len()];
    for (i, _) in seen.iter().enumerate().filter(|&(_, &s)| s == 0) {
        if !walk.open(i) {
            continue;
        }
        let at = walk.centre(i);
        if contains(at, church) {
            inner += 1;
        } else if let Some(room) = rooms.iter().position(|room| contains(at, room)) {
            within[room] += 1;
        } else {
            refused.push(Refusal {
                what: "no_ground",
                id: 0,
                at,
                value: 0.,
                limit: 1.,
            });
        }
    }
    (inner, within)
}

/// A cell on a floor of the church is open if the four beside it are on one too.
fn in_the_nave([x, z]: Xz) -> bool {
    let floor = |x: f64, z: f64| {
        NAVE.iter()
            .any(|[lo, hi]| lo[0] < x && x < hi[0] && lo[1] < z && z < hi[1])
    };
    let beside: [Xz; 5] = [[0., 0.], [-0.25, 0.], [0.25, 0.], [0., -0.25], [0., 0.25]];
    beside.iter().all(|[u, v]| floor(x + u, z + v))
}

/// In the church the whole nave is open and nothing else. A number of cells does not tell
/// where they are, so every cell that is not as it should be is listed.
fn church_floor(walk: &Walk, church: &[Xz], refused: &mut Vec<Refusal>) {
    for i in 0..walk.width * walk.height {
        let at = walk.centre(i);
        let (open, nave) = (walk.open(i), in_the_nave(at));
        if open != nave && contains(at, church) {
            refused.push(Refusal {
                what: "church_floor",
                id: 0,
                at,
                value: f64::from(open),
                limit: f64::from(nave),
            });
        }
    }
}

/// A single edge must lie on the outer limit, or on the wall it is named for.
/// Every other edge must have its partner on the very same corners.
fn joints(
    mesh: &StreetSurface,
    ground: &CityGround,
    houses: &[House<'_>],
    limits: [Xz; 2],
    refused: &mut Vec<Refusal>,
) -> BTreeMap<&'static str, usize> {
    let sides_of: BTreeMap<u32, [Xz; 2]> = ground
        .walls()
        .iter()
        .map(|w| {
            let ring = houses.iter().find(|h| h.id == w.house).unwrap().xz;
            let k = w.wall as usize;
            (w.boundary, [ring[k], ring[(k + 1) % ring.len()]])
        })
        .collect();
    let mut counts = BTreeMap::new();
    for (i, t) in mesh.triangles().iter().enumerate() {
        let p = plan_of(mesh, t);
        for (k, e) in t.edges.iter().enumerate() {
            let slot = EdgeSlot {
                triangle: i as u32,
                edge: k as u8,
            };
            let (a, b) = (p[k], p[(k + 1) % 3]);
            let mid = lerp(a, b, 0.5);
            let (name, sound) = match (e.kind, e.other) {
                (EdgeKind::Interior | EdgeKind::Seam, Some(o)) => {
                    let mate = &mesh.triangles()[o.triangle as usize];
                    let j = o.edge as usize;
                    let same = mate.corners[j] == t.corners[(k + 1) % 3]
                        && mate.corners[(j + 1) % 3] == t.corners[k]
                        && mate.edges[j].other == Some(slot)
                        && mate.edges[j].kind == e.kind
                        && (e.kind == EdgeKind::Seam) == (mate.patch != t.patch);
                    let name = if e.kind == EdgeKind::Seam {
                        "seam"
                    } else {
                        "interior"
                    };
                    (name, same)
                }
                (EdgeKind::Limit, None) => {
                    let on = (0..2).any(|k| a[k] == b[k] && limits.iter().any(|l| l[k] == a[k]));
                    ("limit", on)
                }
                (EdgeKind::Wall, None) => {
                    let wall = e.boundary.and_then(|id| sides_of.get(&id));
                    (
                        "wall",
                        wall.is_some_and(|&[u, v]| project(mid, u, v).1 < 1e-4),
                    )
                }
                _ => ("loose", false),
            };
            *counts.entry(name).or_insert(0) += 1;
            if !sound {
                refused.push(Refusal {
                    what: "edge_without_partner",
                    id: t.patch,
                    at: mid,
                    value: 1.,
                    limit: 2.,
                });
            }
        }
    }
    counts
}

/// Take out whatever the builder refuses and go on with the rest.
fn build_all(
    ground: &CityGround,
    sample: impl Fn(Xz) -> Option<[f64; 3]>,
    refused: &mut Vec<Refusal>,
) -> StreetSurface {
    let mut out = BTreeSet::new();
    loop {
        let result = paved(ground, &[], |all| {
            let mut patches = all.patches.to_vec();
            patches.retain(|p| !out.contains(&p.id));
            let mut owners: BTreeMap<u32, usize> = BTreeMap::new();
            for p in &patches {
                for r in p.outer.iter().chain(p.holes.iter().copied().flatten()) {
                    *owners.entry(r.id).or_default() += 1;
                }
            }
            let mut edges = all.edges.to_vec();
            edges.retain(|e| owners.contains_key(&e.id));
            for e in &mut edges {
                if e.kind == EdgeKind::Seam && owners[&e.id] == 1 {
                    e.kind = EdgeKind::Limit;
                }
            }
            let input = StreetInput {
                patches: &patches,
                edges: &edges,
                ..Default::default()
            };
            StreetSurface::build(&input, &sample)
        });
        let err = match result {
            Ok(mesh) => return mesh,
            Err(err) => err,
        };
        let owner = err.patch.or_else(|| {
            let area = ground.areas().iter().find(|a| {
                let refs = a.outer.iter().chain(a.holes.iter().flatten());
                !out.contains(&a.id) && refs.into_iter().any(|r| Some(r.id) == err.boundary)
            });
            area.map(|a| a.id)
        });
        let id = owner.unwrap_or_else(|| panic!("no patch to take out for {err}"));
        eprintln!("T1B_BUILDER patch={id} {err}");
        refused.push(Refusal {
            what: "builder",
            id,
            at: err.xz.unwrap_or([f64::NAN; 2]),
            value: 0.,
            limit: 1.,
        });
        assert!(out.insert(id), "patch {id} was already taken out: {err}");
    }
}

#[test]
fn whole_city_divides_between_whole_houses_in_any_order() {
    let all = buildings();
    let mut houses = solid(&all);
    assert_eq!((all.len(), houses.len()), (1_108, 1_104));
    let start = Instant::now();
    let ground = divide(LIMITS, &houses);
    let took = start.elapsed();
    let count = |kind| ground.lines().iter().filter(|l| l.kind == kind).count();
    let area: f64 = ground.areas().iter().map(|a| a.area_m2).sum();
    let holes: usize = ground.areas().iter().map(|a| a.holes.len()).sum();
    eprintln!(
        "T1B_DIVISION patches={} seams={} limits={} walls={} holes={holes} area={area:.4} took={took:?}",
        ground.areas().len(),
        count(EdgeKind::Seam),
        count(EdgeKind::Limit),
        count(EdgeKind::Wall),
    );
    assert!((area - 501_398.2089).abs() < 0.01, "{area}");
    assert!((150..=250).contains(&ground.areas().len()));

    // Every visible wall in one piece, on one patch. The chapel and the
    // anchorhold overlap: one side is hidden and one shows on both sides.
    let sides_total: usize = houses.iter().map(|h| h.xz.len()).sum();
    let named: BTreeSet<_> = ground.walls().iter().map(|w| (w.house, w.wall)).collect();
    assert_eq!(ground.walls().len(), count(EdgeKind::Wall));
    assert_eq!(
        (sides_total, named.len(), ground.walls().len()),
        (4_436, 4_435, 4_436)
    );
    for w in ground.walls() {
        let ring = houses.iter().find(|h| h.id == w.house).unwrap().xz;
        let k = w.wall as usize;
        let along = sub(ring[(k + 1) % ring.len()], ring[k]);
        let line = &ground.line(w.boundary).unwrap().xz;
        let run = sub(line[line.len() - 1], line[0]);
        assert!(along[0] * run[0] + along[1] * run[1] > 0.);
    }
    let mut uses: BTreeMap<u32, Vec<bool>> = BTreeMap::new();
    for a in ground.areas() {
        for r in a.outer.iter().chain(a.holes.iter().flatten()) {
            uses.entry(r.id).or_default().push(r.reverse);
        }
    }
    for l in ground.lines() {
        match (l.kind, uses[&l.id].as_slice()) {
            (EdgeKind::Seam, [a, b]) => assert_ne!(a, b),
            (EdgeKind::Limit | EdgeKind::Wall, [_]) => (),
            (kind, seen) => panic!("{} {kind:?} used {seen:?}", l.id),
        }
    }
    houses.reverse();
    let again = divide(LIMITS, &houses);
    assert!(ground == again, "the order of the houses shows");
}

/// Slopes for review, one line per patch with the worst place in it.
fn review(
    label: &str,
    mesh: &StreetSurface,
    walked: &BTreeSet<u32>,
    worst: &mut f64,
) -> Vec<(u32, f64)> {
    let mut places: BTreeMap<u32, (usize, f64, f64, Xz)> = BTreeMap::new();
    let mut found = Vec::new();
    for &i in walked {
        let t = &mesh.triangles()[i as usize];
        let p = plan_of(mesh, t);
        let at = middle(p);
        let [gx, gz] = mesh.hit_on(i, at).unwrap().gradient;
        let grade = gx.hypot(gz);
        *worst = worst.max(grade);
        if grade > REVIEW {
            found.push((i, grade));
            let place = places.entry(t.patch).or_insert((0, 0., 0., at));
            place.0 += 1;
            place.1 += orient(p[0], p[1], p[2]).abs() * 0.5;
            if grade > place.2 {
                (place.2, place.3) = (grade, at);
            }
        }
    }
    for (patch, (n, area, grade, [x, z])) in places {
        eprintln!(
            "T1B_REVIEW {label} grade patch={patch} faces={n} area={area:.1} worst={grade:.4} x={x:.3} z={z:.3} figure={REVIEW}"
        );
    }
    found
}

/// A plane that rises along X and along Z.
struct Hill([f64; 2]);

impl Hill {
    fn sample(&self, [x, z]: Xz) -> Option<[f64; 3]> {
        let [a, b] = self.0;
        Some([a * x + b * z, a, b])
    }
}

#[test]
fn whole_city_has_one_continuous_top_on_level_ground_and_on_a_hill() {
    let all = buildings();
    let houses = solid(&all);
    let church = &all.iter().find(|b| b.name == CHURCH).unwrap().xz;
    let rooms = ROOMS.map(|(name, _)| all.iter().find(|b| b.name == name).unwrap().xz.as_slice());
    let walk = Walk::load();
    let ground = divide(LIMITS, &houses);
    let mut total = Vec::new();
    let mut plan: Option<StreetSurface> = None;
    let mut walked = BTreeSet::new();
    for rises in [[0.0; 2], [0.05, -0.03]] {
        let label = format!("{rises:?}");
        let field = Hill(rises);
        let mut refused = Vec::new();
        let start = Instant::now();
        let mesh = build_all(&ground, |p| field.sample(p), &mut refused);
        let took = start.elapsed();
        eprintln!("T1B_CITY {label} took={took:?} {:?}", mesh.stats());

        // The division into triangles must not depend on the heights. One
        // check in plan then serves both.
        if let Some(first) = &plan {
            let same = first.triangles() == mesh.triangles()
                && first
                    .vertices()
                    .iter()
                    .zip(mesh.vertices())
                    .all(|(a, b)| (a[0], a[2]) == (b[0], b[2]));
            if !same {
                refused.push(Refusal {
                    what: "other_plan",
                    id: 0,
                    at: [0.; 2],
                    value: mesh.triangles().len() as f64,
                    limit: first.triangles().len() as f64,
                });
            }
        } else {
            let counts = joints(&mesh, &ground, &houses, LIMITS, &mut refused);
            let faces = mesh
                .triangles()
                .iter()
                .map(|t| (t.patch, plan_of(&mesh, t)));
            let (inner, within) = cover(&walk, faces, church, &rooms, &mut refused);
            church_floor(&walk, church, &mut refused);
            for (i, t) in mesh.triangles().iter().enumerate() {
                let mut any = false;
                walk.visit(plan_of(&mesh, t), |cell, _| any |= walk.open(cell));
                if any {
                    walked.insert(i as u32);
                }
            }
            let area: f64 = mesh
                .triangles()
                .iter()
                .map(|t| {
                    let [a, b, c] = plan_of(&mesh, t);
                    orient(a, b, c).abs() * 0.5
                })
                .sum();
            eprintln!(
                "T1B_PLAN edges={counts:?} church_cells={inner} walked_faces={} area={area:.4}",
                walked.len()
            );
            eprintln!("T1B_ROOMS {within:?}");
            for ((name, wanted), found) in ROOMS.into_iter().zip(within) {
                if found != wanted {
                    let house = all.iter().find(|b| b.name == name).unwrap();
                    refused.push(Refusal {
                        what: "room_cells",
                        id: house.id,
                        at: house.xz[0],
                        value: found as f64,
                        limit: wanted as f64,
                    });
                }
            }
            // With no cell covered twice and no loose edge, an equal sum
            // leaves room for neither a gap nor an overlap anywhere.
            if (area - 501_398.2085).abs() > 0.01 {
                refused.push(Refusal {
                    what: "area",
                    id: 0,
                    at: [0.; 2],
                    value: area,
                    limit: 501_398.2085,
                });
            }
            // 5,824 of the runner and 9,180 of the nave on both sides of it.
            if inner != 15_004 {
                refused.push(Refusal {
                    what: "church_cells",
                    id: 0,
                    at: church[0],
                    value: inner as f64,
                    limit: 15_004.,
                });
            }
        }

        let mut sag = (0., [0.; 2]);
        for (i, t) in mesh.triangles().iter().enumerate() {
            let at = middle(plan_of(&mesh, t));
            let y = mesh.hit_on(i as u32, at).unwrap().world_y;
            let gap = (y - field.sample(at).unwrap()[0]).abs();
            if gap > sag.0 {
                sag = (gap, at);
            }
            if gap > SAG {
                refused.push(Refusal {
                    what: "off_the_ground",
                    id: t.patch,
                    at,
                    value: gap,
                    limit: SAG,
                });
            }
        }

        // Along and across every link of the graph, at most 0.25 m apart.
        let mut along = (0., 0);
        let mut across = (0., 0);
        for (id, &[a, b]) in walk.links.iter().enumerate() {
            let (a, b) = (walk.nodes[a], walk.nodes[b]);
            let run = sub(b, a);
            let far = run[0].hypot(run[1]);
            let n = (far / 0.25).ceil().max(1.);
            for i in 0..=n as usize {
                let at = lerp(a, b, i as f64 / n);
                let Some(hit) = mesh.point_on(STREET, at) else {
                    if rooms.iter().any(|room| contains(at, room)) {
                        continue;
                    }
                    refused.push(Refusal {
                        what: "link_without_ground",
                        id: id as u32,
                        at,
                        value: 0.,
                        limit: 1.,
                    });
                    continue;
                };
                if far == 0. {
                    continue;
                }
                let [gx, gz] = hit.gradient;
                let [tx, tz] = run.map(|v| v / far);
                for (worst, grade) in [
                    (&mut along, (gx * tx + gz * tz).abs()),
                    (&mut across, (gz * tx - gx * tz).abs()),
                ] {
                    if grade > worst.0 {
                        *worst = (grade, id);
                    }
                }
            }
        }
        let mut grade = 0.;
        let over = review(&label, &mesh, &walked, &mut grade);
        eprintln!(
            "T1B_SLOPE {label} worst={grade:.5} over={} along={:.5} link={} across={:.5} link={} sag={:.5} x={:.3} z={:.3}",
            over.len(),
            along.0,
            along.1,
            across.0,
            across.1,
            sag.0,
            sag.1[0],
            sag.1[1],
        );
        for &(i, value) in &over {
            let t = &mesh.triangles()[i as usize];
            refused.push(Refusal {
                what: "unexpected_grade",
                id: t.patch,
                at: middle(plan_of(&mesh, t)),
                value,
                limit: REVIEW,
            });
        }
        list(&label, &refused);
        total.append(&mut refused);
        if plan.is_none() {
            plan = Some(mesh);
        }
    }
    assert!(total.is_empty(), "{} refusals, listed above", total.len());
}

#[test]
fn the_church_is_open_in_its_nave_and_nowhere_else_in_both_cities() {
    let all = buildings();
    let church = &all.iter().find(|b| b.name == CHURCH).unwrap().xz;
    let terraces = Walk::read(
        include_str!("../../../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../../../assets/world/terraces/navigation.bin"),
    );
    // Open before the altar, in the transept, beside the runner, by a pier and along the
    // wall of an aisle, and shut in a corner and in the middle of the nave.
    let wrong: [Xz; 7] = [
        [0.125, -50.125],
        [-60.125, -20.125],
        [3.625, 30.125],
        [-11.125, 34.375],
        [0.125, 50.125],
        [11.375, 50.125],
        [43.875, 60.125],
    ];
    for mut walk in [Walk::load(), terraces] {
        let mut refused = Vec::new();
        church_floor(&walk, church, &mut refused);
        list("church", &refused);
        assert!(refused.is_empty(), "{} refusals", refused.len());

        for at in wrong {
            let [column, row] = [0, 1].map(|k| ((at[k] - walk.origin[k]) / walk.step) as usize);
            let i = row * walk.width + column;
            walk.cells[i >> 3] ^= 128 >> (i & 7);
        }
        church_floor(&walk, church, &mut refused);
        let found: Vec<_> = refused.iter().map(|r| r.at).collect();
        assert_eq!(found, wrong);
    }
}

const SMALL: [Xz; 2] = [[-80., -40.], [80., 40.]];

fn small(houses: &[House<'_>]) -> CityGround {
    divide(SMALL, houses)
}

/// Give the second owner of a seam a line of its own.
fn torn(ground: &CityGround, seam: u32, own: &[Xz]) -> Result<StreetSurface, SurfaceError> {
    paved(ground, &[], |all| {
        let owner = all
            .patches
            .iter()
            .rposition(|p| p.outer.iter().any(|r| r.id == seam))
            .unwrap();
        let refs: Vec<_> = all.patches[owner]
            .outer
            .iter()
            .map(|r| EdgeRef {
                id: if r.id == seam { 1 } else { r.id },
                ..*r
            })
            .collect();
        let mut patches = all.patches.to_vec();
        patches[owner].outer = &refs;
        let mut edges = all.edges.to_vec();
        for e in &mut edges {
            if e.id == seam {
                e.kind = EdgeKind::Limit;
            }
        }
        edges.push(border(1, own, EdgeKind::Limit));
        StreetSurface::build(
            &StreetInput {
                patches: &patches,
                edges: &edges,
                ..Default::default()
            },
            slope,
        )
    })
}

#[test]
fn a_torn_seam_never_passes_as_continuous_ground() {
    let ground = small(&[]);
    assert!(ground.areas().len() > 1);
    let seam = ground
        .lines()
        .iter()
        .find(|l| l.kind == EdgeKind::Seam && l.xz.len() == 2)
        .unwrap();
    let whole = paved(&ground, &[], |all| {
        StreetSurface::build(all, slope).unwrap()
    });
    certify(&whole);
    let mut refused = Vec::new();
    joints(&whole, &ground, &[], SMALL, &mut refused);
    assert!(refused.is_empty(), "{refused:?}");

    assert_eq!(
        torn(&ground, seam.id, &seam.xz).unwrap_err().kind,
        ErrorKind::UnsharedEdge
    );
    // One millimetre either way: an overlap is refused by the builder, and
    // the gap that it cannot see must be listed by the check.
    let (a, b) = (seam.xz[0], seam.xz[1]);
    let run = sub(b, a);
    let mid = lerp(a, b, 0.5);
    let mut overlaps = 0;
    let mut gaps = 0;
    for shift in [-0.001, 0.001] {
        let far = run[0].hypot(run[1]);
        let mut own = seam.xz.clone();
        own.insert(
            1,
            [mid[0] - run[1] / far * shift, mid[1] + run[0] / far * shift],
        );
        match torn(&ground, seam.id, &own) {
            Err(e) => {
                assert_eq!(e.kind, ErrorKind::Overlap);
                overlaps += 1;
            }
            Ok(mesh) => {
                let mut refused = Vec::new();
                joints(&mesh, &ground, &[], SMALL, &mut refused);
                assert!(refused.iter().any(|r| project(r.at, a, b).1 < 0.01));
                gaps += 1;
            }
        }
    }
    assert_eq!((overlaps, gaps), (1, 1));
}

#[test]
fn a_missing_patch_and_a_second_top_are_listed_where_they_are() {
    let ground = small(&[]);
    let mesh = paved(&ground, &[], |all| {
        StreetSurface::build(all, slope).unwrap()
    });
    let walk = Walk::small();
    let taken = ground.areas()[0].id;
    let mesh = &mesh;
    let faces = || {
        mesh.triangles()
            .iter()
            .map(move |t| (t.patch, plan_of(mesh, t)))
    };
    let inside = |r: &Refusal| {
        let hit = mesh.point_on(STREET, r.at);
        hit.map(|h| mesh.triangles()[h.triangle as usize].patch)
    };
    let mut before = Vec::new();
    cover(&walk, faces(), &[], &[], &mut before);
    assert!(before.is_empty(), "{before:?}");

    let mut refused = Vec::new();
    cover(
        &walk,
        faces().filter(|f| f.0 != taken),
        &[],
        &[],
        &mut refused,
    );
    let found: Vec<_> = refused.iter().filter_map(inside).collect();
    assert!(!found.is_empty() && found.iter().all(|&p| p == taken));

    let mut refused = Vec::new();
    let twice = faces().chain(faces().filter(|f| f.0 == taken));
    cover(&walk, twice, &[], &[], &mut refused);
    let doubles: Vec<_> = refused.iter().filter(|r| r.what == "double_top").collect();
    assert!(!doubles.is_empty() && doubles.iter().all(|r| r.id == taken));
}

#[test]
fn a_step_between_two_patches_is_refused() {
    let ground = small(&[]);
    let raised = Margin::new(0.25, 1., &[[[-200.; 2], [200.; 2]]], &[]).unwrap();
    let err = paved(&ground, &[], |all| {
        let mut patches = all.patches.to_vec();
        patches[0].profile = Profile::Raised { margin: &raised };
        StreetSurface::build(
            &StreetInput {
                patches: &patches,
                ..*all
            },
            slope,
        )
    })
    .unwrap_err();
    assert_eq!(err.kind, ErrorKind::ConflictingHeight);
}

#[test]
fn door_plates_keep_their_level_across_walls_and_seams() {
    let house = [[-6., -5.], [7., -4.], [6., 6.], [-7., 5.]];
    let houses = [House { id: 9, xz: &house }];
    let ground = small(&houses);
    // On the slanting wall from corner 0, in plain f64: not exactly on it.
    let along = sub(house[1], house[0]);
    let far = along[0].hypot(along[1]);
    let t = along.map(|v| v / far);
    let at = |s: f64, out: f64| {
        [
            house[0][0] + t[0] * s + t[1] * out,
            house[0][1] + t[1] * s - t[0] * out,
        ]
    };
    let door = [at(4., 0.), at(5.45, 0.), at(5.45, 1.2), at(4., 1.2)];
    // And one in the open, over the longest seam.
    let seam = ground
        .lines()
        .iter()
        .filter(|l| l.kind == EdgeKind::Seam)
        .max_by(|a, b| {
            let run = |l: &city::Line| sub(l.xz[1], l.xz[0]).map(|v| v * v).iter().sum::<f64>();
            run(a).total_cmp(&run(b))
        })
        .unwrap();
    let [x, z] = lerp(seam.xz[0], seam.xz[1], 0.5);
    let open = [
        [x - 0.7, z - 0.6],
        [x + 0.7, z - 0.6],
        [x + 0.7, z + 0.6],
        [x - 0.7, z + 0.6],
    ];
    let pad = |id, xz, world_y| Pad {
        id,
        support: STREET,
        xz,
        world_y,
        blend_m: 2.,
    };
    let level = |p| slope(p).unwrap()[0] + 0.05;
    let pads = [
        pad(1, &door[..], level(door[0])),
        pad(2, &open[..], level([x, z])),
    ];
    let mesh = paved(&ground, &pads, |all| {
        StreetSurface::build(all, slope).unwrap()
    });
    certify(&mesh);
    let mut refused = Vec::new();
    joints(&mesh, &ground, &houses, SMALL, &mut refused);
    assert!(refused.is_empty(), "{refused:?}");
    for p in &pads {
        for (a, b) in sides(p.xz) {
            for q in [a, b, lerp(a, b, 0.5)] {
                let q = lerp(q, middle([p.xz[0], p.xz[1], p.xz[2]]), 1e-3);
                assert_eq!(point(&mesh, q).world_y, f64::from(p.world_y as f32));
            }
        }
        // Each corner of the plate is a corner of the street.
        for &q in p.xz {
            let [x, z] = q.map(|v| v as f32);
            let found = mesh.vertices().iter().find(|v| (v[0], v[2]) == (x, z));
            assert_eq!(found.unwrap()[1], p.world_y as f32);
        }
    }
    // The wall carries the two door stations.
    let wall = ground.walls().iter().find(|w| w.wall == 0).unwrap();
    let chain = mesh.boundary(STREET, wall.boundary).unwrap();
    for q in &door[..2] {
        let key = Key::of(*q);
        assert!(chain.corners.iter().any(|&i| {
            let [x, _, z] = mesh.vertices()[i as usize].map(f64::from);
            Key::of([x, z]) == key
        }));
    }
}

#[test]
fn a_wall_takes_the_stations_of_its_foundation() {
    let house = [[-6., -5.], [7., -4.], [6., 6.], [-7., 5.]];
    let mut ground = small(&[House { id: 9, xz: &house }]);
    let id = ground.walls()[0].boundary;
    let [a, b] = [house[0], house[1]];
    let good = [a, lerp(a, b, 0.3), lerp(a, b, 0.7), b];
    ground.refine_wall(id, &good).unwrap();
    let mesh = paved(&ground, &[], |all| {
        StreetSurface::build(all, slope).unwrap()
    });
    certify(&mesh);
    let parts = &mesh.boundary(STREET, id).unwrap().parts;
    assert_eq!(parts.last().unwrap().segment, 2);
    for bad in [
        &[a, lerp(a, b, 0.7), lerp(a, b, 0.3), b][..],
        &[a, [0., -4.6], b],
        &[a, lerp(a, b, 0.5)],
        &[],
    ] {
        assert_eq!(
            ground.refine_wall(id, bad).unwrap_err().kind,
            ErrorKind::InvalidBoundary
        );
    }
    assert_eq!(ground.line(id).unwrap().xz, good);
}

#[test]
fn net_keeps_exact_lines_among_aligned_points() {
    // A full raster: every circle test ties and most points are in line.
    let mut net = Net::new([0., 0.], [12., 12.]);
    let mut ids = BTreeMap::new();
    for z in 0..=12 {
        for x in 0..=12 {
            let p = [f64::from(x), f64::from(z)];
            ids.insert((x, z), net.insert(p).unwrap());
            assert_eq!(net.insert(p).unwrap(), ids[&(x, z)]);
        }
    }
    let path = net.constrain(ids[&(0, 0)], ids[&(12, 6)]).unwrap();
    let on_line: Vec<_> = (0..=6).map(|k| ids[&(2 * k, k)]).collect();
    assert_eq!(path, on_line);
    // This one passes no corner on the way, and crosses the first.
    assert!(net.constrain(ids[&(0, 5)], ids[&(11, 0)]).is_err());
    assert_eq!(
        net.constrain(ids[&(0, 7)], ids[&(11, 12)]).unwrap(),
        [ids[&(0, 7)], ids[&(11, 12)]]
    );
    let mut area = 0.;
    for (t, face) in net.faces.iter().enumerate() {
        let [a, b, c] = face.map(|i| net.plan[i as usize]);
        assert!(orient(a, b, c) > 0.);
        area += orient(a, b, c) * 0.5;
        for k in 0..3 {
            let m = net.mates[t][k] as usize;
            if let Some(mate) = net.faces.get(m) {
                let j =
                    (0..3).find(|&j| net.mates[m][j] as usize == t && mate[j] == face[(k + 1) % 3]);
                let j = j.expect("a mate names the same edge");
                assert_eq!(mate[(j + 1) % 3], face[k]);
                assert_eq!(net.fixed[m][j], net.fixed[t][k]);
            }
        }
    }
    let [lo, hi] = [net.plan[0], net.plan[2]];
    assert_eq!(area, (hi[0] - lo[0]) * (hi[1] - lo[1]));
}
