//! The whole city with the Cut, the level ground and the river side, in every
//! profile. Everything is listed before anything is judged.
use super::*;
use crate::city::{CUT_CENTRE_X, cut_margin_strips, plan};
use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use cathedral_sim::street_surface::{EdgeRef, SurfaceHit};
use cathedral_sim::terrain::{Profile as Model, Terrain};
use serde_json::Value;

const NAV: &str = include_str!("../../../assets/world/navigation.json");
const CELLS: &[u8] = include_bytes!("../../../assets/world/navigation.bin");
const LAND: SupportId = SupportId(3);
const RAMPS: [SupportId; 7] = [
    SupportId(21),
    SupportId(22),
    SupportId(23),
    SupportId(24),
    SupportId(25),
    SupportId(26),
    SupportId(27),
];
const RIVER_ID: u32 = city::FREE_ID;
/// The height of every wet edge and every landing in A and B, as delivered.
const SHORE_Y: u32 = 0x3eb5_c28f;
/// Level ground in River Gate, with the measures of its owner. The height is
/// the one for A and B.
const RIVER_GATE: Quad = [[-366., -136.], [-337., -136.], [-337., -53.], [-366., -53.]];
const RIVER_GATE_Y: f64 = 0.80;
/// Agreed limit for the slope of ground that can be walked.
const SLOPE: f64 = 0.16;

/// The river side as its owner has specified it: the strand to both sides
/// and the wharf between them, with six landings and eleven sheds.
fn river_side() -> Vec<(EdgeKind, [Xz; 2])> {
    const WATER: f64 = LIMITS[0][0];
    const BACK: f64 = -385.6_f32 as f64;
    let sheds: Vec<_> = (0..11)
        .map(|n| 66.5 - 38. * f64::from(n))
        .map(|z| [z - 13.5, z + 13.5])
        .collect();
    let landings = [-296.5, -258.5, -182.5, -106.5, -30.5, 45.5].map(|z| [z, z + 4.]);
    let mut stops = vec![
        -500., -472., -444., -416., -388.5, -360.5, -332.5, -290.75, -218.5, -142.5, -66.5, 9.5,
        85.5, 116., 146.5, 177., 207.5, 238., 268., 298.5, 329., 359.5, 390.,
    ];
    stops.extend(sheds.iter().chain(&landings).flatten());
    stops.sort_by(f64::total_cmp);
    let mut edges = Vec::new();
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        if sheds.contains(&[a, b]) {
            let ring = [[WATER, a], [BACK, a], [BACK, b], [WATER, b]];
            edges.extend(ring.windows(2).map(|w| (EdgeKind::Wall, [w[0], w[1]])));
        } else {
            let strand = b <= -332.5 || a >= 85.5;
            let kind = if strand || landings.contains(&[a, b]) {
                EdgeKind::Ramp
            } else {
                EdgeKind::Water
            };
            edges.push((kind, [[WATER, a], [WATER, b]]));
        }
    }
    edges
}

/// The cells of the walking raster, with the high bit first.
struct Cells {
    origin: Xz,
    step: f64,
    size: [usize; 2],
}

impl Cells {
    fn load() -> Self {
        let nav: Value = serde_json::from_str(NAV).unwrap();
        let grid = &nav["grid"];
        let number = |k: &str| grid[k].as_f64().unwrap();
        let count = |k: &str| grid[k].as_u64().unwrap() as usize;
        Self {
            origin: [number("x0"), number("z0")],
            step: number("cell_m"),
            size: [count("w"), count("h")],
        }
    }

    /// The centre of every open cell within a rectangle.
    fn open(&self, [lo, hi]: [Xz; 2]) -> Vec<Xz> {
        let span = |k: usize| {
            let at = |v: f64| (v - self.origin[k]) / self.step - 0.5;
            let end = (at(hi[k]).floor() + 1.).max(0.) as usize;
            at(lo[k]).ceil().max(0.) as usize..end.min(self.size[k])
        };
        let mut list = Vec::new();
        for row in span(1) {
            for column in span(0) {
                let i = row * self.size[0] + column;
                if (CELLS[i >> 3] >> (7 - (i & 7))) & 1 == 1 {
                    let at = |k: usize, n: usize| self.origin[k] + (n as f64 + 0.5) * self.step;
                    list.push([at(0, column), at(1, row)]);
                }
            }
        }
        list
    }
}

fn steep(hit: &SurfaceHit) -> f64 {
    hit.gradient[0].hypot(hit.gradient[1])
}

/// Places that were known and accepted before this ran: with B the regional
/// ground adds to the slope of the bank. The bank alone stays below 0.10.
fn known_bank(model: Model, [x, z]: Xz) -> bool {
    let places = [
        [[-204.0, -212.5], [-201.8, -200.5]],
        [[-225.2, -208.0], [-219.0, -187.0]],
        [[-225.2, -40.5], [-223.5, -38.5]],
    ];
    model == Model::B
        && places
            .iter()
            .any(|[lo, hi]| lo[0] <= x && x <= hi[0] && lo[1] <= z && z <= hi[1])
}

/// Two of the ramps climb the way the hill does. They are too steep with B:
/// the first, 0.161, and the sixth, 0.171. The sixth is four centimetres
/// longer than in the game, which is enough with A.
fn known_ramp(model: Model, i: usize) -> bool {
    match model {
        Model::Flat | Model::A | Model::City => false,
        Model::B => i == 0 || i == 5,
    }
}

struct Refusals {
    label: String,
    count: usize,
}

impl Refusals {
    fn add(&mut self, what: &str, id: u32, at: Xz, value: f64, limit: f64) {
        self.count += 1;
        eprintln!(
            "T1B_REFUSED {} {what} id={id} x={:.3} z={:.3} value={value} limit={limit}",
            self.label, at[0], at[1]
        );
    }
}

#[test]
fn the_cut_the_squares_and_the_river_side_are_one_ground() {
    let plan = plan::load();
    let river = river_side();
    assert_eq!(river.len(), 78);
    let number = |i: usize| RIVER_ID + i as u32;
    // Its owner stores the edge of a landing the other way round.
    let landing = |xz: &[Xz; 2]| xz[1][1] - xz[0][1] == 4.;
    let stored: Vec<_> = river
        .iter()
        .map(|(_, xz)| if landing(xz) { [xz[1], xz[0]] } else { *xz })
        .collect();
    let shore: Vec<_> = river
        .iter()
        .enumerate()
        .map(|(i, &(_, xz))| Shore {
            edge: EdgeRef {
                id: number(i),
                reverse: landing(&xz),
            },
            xz,
        })
        .collect();
    let edges: Vec<_> = river
        .iter()
        .zip(&stored)
        .enumerate()
        .map(|(i, (&(kind, _), xz))| Boundary {
            id: number(i),
            xz,
            kind,
        })
        .collect();
    let ground = StreetGround::new(&plan, LAND, RAMPS, &shore).unwrap();

    let mut refused = Refusals {
        label: "plan".into(),
        count: 0,
    };
    let lines = |kind| {
        let all = ground.city().lines().iter();
        all.filter(|line| line.kind == kind).count()
    };
    let feet = ground.margin().feet();
    let long = |[a, b]: &[Xz; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    eprintln!(
        "T1B_BANK feet={} length={:.3} ends={}",
        feet.len(),
        feet.iter().map(long).sum::<f64>(),
        ground.margin().ends().len(),
    );
    for (what, value, wanted) in [
        ("patches", ground.city().areas().len(), 190),
        ("seams", lines(EdgeKind::Seam), 945),
        ("outer_limits", lines(EdgeKind::Limit), 36),
        ("house_walls", ground.city().walls().len(), 4_436),
        ("kerb_and_ramp_sides", ground.city().cuts().len(), 182),
        ("ramps", ground.ramps().len(), 7),
    ] {
        eprintln!("T1B_COUNT {what}={value}");
        if value != wanted {
            refused.add(what, 0, [0.; 2], value as f64, wanted as f64);
        }
    }

    let cells = Cells::load();
    let around = |level: &Platform| {
        [
            level.lo.map(|v| v - level.reach_m),
            level.hi.map(|v| v + level.reach_m),
        ]
    };
    let mut open = cells.open([[-225.2, -422.], [-201.8, 325.5]]);
    for level in ground.levels() {
        open.extend(cells.open(around(level)));
    }
    open.extend(cells.open([[-371., -141.], [-300., -48.]]));

    let mut first: Option<StreetSurface> = None;
    for model in [Model::Flat, Model::A, Model::B] {
        refused.label = format!("{model:?}");
        let label = refused.label.clone();
        let field = Terrain::new(model).unwrap();
        let gate = Pad {
            id: RIVER_ID,
            support: LAND,
            xz: &RIVER_GATE,
            world_y: if model == Model::Flat {
                0.
            } else {
                RIVER_GATE_Y
            },
            blend_m: 5.,
        };
        let others = StreetInput {
            edges: &edges,
            pads: &[gate],
            ..Default::default()
        };
        let mesh = match ground.build(|p| field.sample(p), &others) {
            Ok(mesh) => mesh,
            Err(err) => {
                eprintln!("T1B_REFUSED {label} build {err}");
                refused.count += 1;
                continue;
            }
        };
        eprintln!("T1B_CITY {label} {:?}", mesh.stats());

        // The builder has shown that every seam has two sides and every
        // other edge one. An equal area then leaves no gap and no overlap.
        let mut area = [0.; 2];
        for t in mesh.triangles() {
            let [a, b, c] = t.corners.map(|i| {
                let [x, _, z] = mesh.vertices()[i as usize].map(f64::from);
                [x, z]
            });
            let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            area[usize::from(t.support != LAND)] += twice.abs() * 0.5;
        }
        eprintln!("T1B_AREA {label} land={:.4} ramps={:.4}", area[0], area[1]);
        for (value, wanted) in area.into_iter().zip([496_041.3903, 38.4450]) {
            if (value - wanted).abs() > 0.01 {
                refused.add("area", 0, [0.; 2], value, wanted);
            }
        }

        // Without the bank, each corner of the ground is on the street. The
        // sides of the ramps are the only lines with ground at two heights.
        let mut beside = 0;
        for t in mesh.triangles().iter().filter(|t| t.support == LAND) {
            for corner in t.corners {
                let [x, y, z] = mesh.vertices()[corner as usize].map(f64::from);
                if !(-225.2..=-201.8).contains(&x) {
                    continue;
                }
                beside += usize::from(ground.breaks.iter().any(|ring| {
                    let [lo, hi] = bounds(ring);
                    lo[0] < x && x < hi[0] && (z == lo[1] || z == hi[1])
                }));
                let street = ground.street_y(|p| Some(field.sample(p)?[0]), [x, z]);
                let above = y - street.unwrap() - ground.bank_y([x, z]);
                if above.abs() > 1e-4 {
                    refused.add("bank", corner, [x, z], above, 1e-4);
                }
            }
        }
        eprintln!("T1B_BESIDE {label} corners={beside}");
        if beside < 14 {
            refused.add("beside_ramps", 0, [0.; 2], beside as f64, 14.);
        }

        if let Some(first) = &first {
            let same = first.triangles() == mesh.triangles();
            if !same {
                refused.add("other_plan", 0, [0.; 2], 0., 0.);
            }
        }

        for (i, (kind, xz)) in river.iter().enumerate() {
            let chain = mesh.boundary(LAND, number(i));
            let Some(chain) = chain.filter(|chain| chain.parts.last().unwrap().segment == 0) else {
                refused.add("river_edge", number(i), xz[0], 0., 1.);
                continue;
            };
            for &corner in &chain.corners {
                let [x, y, z] = mesh.vertices()[corner as usize];
                let wet = *kind != EdgeKind::Wall && model != Model::Flat;
                if wet && y.to_bits() != SHORE_Y {
                    let at = [x, z].map(f64::from);
                    refused.add("shore_height", number(i), at, y.into(), 0.355);
                }
            }
        }

        let mut worst = [(0., [0.; 2]); 2];
        let mut known = 0;
        for &p in &open {
            let land = mesh.point_on(LAND, p).map(|hit| (None, hit));
            let ramp = || {
                let mut all = RAMPS.iter().enumerate();
                all.find_map(|(i, &s)| Some((Some(i), mesh.point_on(s, p)?)))
            };
            let Some((on, hit)) = land.or_else(ramp) else {
                refused.add("no_ground", 0, p, 0., 1.);
                continue;
            };
            let slope = steep(&hit);
            let worst = &mut worst[usize::from(on.is_some())];
            if slope > worst.0 {
                *worst = (slope, p);
            }
            if slope > SLOPE {
                let accepted = on.map_or_else(|| known_bank(model, p), |i| known_ramp(model, i));
                if accepted {
                    known += 1;
                } else {
                    refused.add("slope", hit.triangle, p, slope, SLOPE);
                }
            }
        }
        eprintln!(
            "T1B_SLOPE {label} cells={} land={worst:.4?} known_over={known}",
            open.len()
        );

        for (bank, z) in furniture(CutProp::WaterStair) {
            let z = f64::from(z) + 0.013;
            let mut last: Option<f64> = None;
            let mut crown = f64::NAN;
            for i in -50..=68 {
                let u = 0.05 * f64::from(i);
                let p = [f64::from(bank.kerb_x()) + f64::from(bank.outward()) * u, z];
                let Some(hit) = mesh.point_on(LAND, p) else {
                    refused.add("stair_without_ground", 0, p, 0., 1.);
                    continue;
                };
                // No step anywhere from the street to well behind the crown.
                let step = last.map_or(0., |y| (hit.world_y - y).abs());
                if step > SLOPE * 0.05 {
                    refused.add("stair_step", hit.triangle, p, step, SLOPE * 0.05);
                }
                last = Some(hit.world_y);
                if i == 23 {
                    crown = hit.world_y - field.sample(p).unwrap()[0];
                }
            }
            eprintln!("T1B_STAIR {label} z={z:.3} crown={crown:.4}");
            // A flat triangle cuts the top of the slope by up to 25 mm.
            if !(0.225..=0.2501).contains(&crown) {
                refused.add("stair_crown", 0, [0., z], crown, 0.25);
            }
        }

        for level in ground.levels() {
            let y = level.world_y(|p| Some(field.sample(p)?[0])).unwrap();
            for i in 0..=20 {
                for j in 0..=20 {
                    let p = [(0, i), (1, j)].map(|(k, n)| {
                        let t = f64::from(n) / 20.;
                        level.lo[k] + (level.hi[k] - level.lo[k]) * t
                    });
                    let hit = mesh.point_on(LAND, p).map_or(f64::NAN, |hit| hit.world_y);
                    let even = (hit - y).abs() < 1e-6;
                    if !even {
                        refused.add("uneven_level", 0, p, hit, y);
                    }
                }
            }
        }
        // A body on a cellar hatch stands on the bank under it. Its feet are a
        // little below the leaves, as they are in the flags, and not over them.
        let street = |p: Vec2| {
            let level = |p: Xz| Some(field.sample(p)?[0]);
            let p = p.to_array().map(f64::from);
            ground.street_y(level, p).unwrap() as f32
        };
        let stone = cut::cut_stone(&plan, &ground, &street);
        let leaves = stone.hatch_leaves.positions.chunks_exact(4);
        let normals = stone.hatch_leaves.normals.chunks_exact(4);
        let mut count = 0;
        let mut feet = [f64::MAX, f64::MIN];
        for (leaf, _) in leaves.zip(normals).filter(|(_, n)| n[0][1] > 0.9) {
            count += 1;
            let [a, b, _, d] = [0, 1, 2, 3].map(|i| Vec3::from_array(leaf[i]).as_dvec3());
            for i in 0..=20 {
                for k in 0..=20 {
                    let [u, v] = [i, k].map(|n| f64::from(n) / 20.);
                    let p = a + (b - a) * u + (d - a) * v;
                    let at = [p.x, p.z];
                    let foot = mesh.point_on(LAND, at).map_or(f64::NAN, |hit| hit.world_y);
                    let under = p.y - foot;
                    feet = [feet[0].min(under), feet[1].max(under)];
                    if !(-0.005..0.075).contains(&under) {
                        refused.add("foot_in_hatch", count, at, under, 0.075);
                    }
                }
            }
        }
        eprintln!("T1B_HATCH_FEET {label} leaves={count} under={feet:.4?}");
        if count != 14 {
            refused.add("hatch_leaves", 0, [0.; 2], f64::from(count), 14.);
        }
        eprintln!("T1B_REFUSED_TOTAL {label} {}", refused.count);
        first.get_or_insert(mesh);
    }
    assert_eq!(refused.count, 0, "refusals are listed above");
}

/// Everything drawn at these two is on level ground, and the ground at the
/// nearest door stays as it was.
#[test]
fn the_shambles_well_and_the_loft_tanks_stand_level() {
    let plan = plan::load();
    let ground = StreetGround::new(&plan, LAND, RAMPS, &[]).unwrap();
    // The apron, the trough and the drain. The tanks with lids and the casks.
    for (id, lo, hi) in [
        ("shambles_well", [-5.85, -3.5], [4.0, 3.5]),
        ("seven_lofts_tanks", [-4.6, -1.15], [4.6, 2.73]),
    ] {
        let fixture = plan.fixtures.iter().find(|f| f.id == id).unwrap();
        let at = fixture.position.map(f64::from);
        let holds = |level: &&Platform| {
            (0..2).all(|k| level.lo[k] <= at[k] + lo[k] && at[k] + hi[k] <= level.hi[k])
        };
        assert_eq!(ground.levels().iter().filter(holds).count(), 1, "{id}");
    }
    // The landing at the first loft.
    let landing = [
        [285.37, 281.47],
        [286.81, 281.35],
        [286.91, 282.44],
        [285.47, 282.57],
    ];
    for model in [Model::A, Model::B] {
        let field = Terrain::new(model).unwrap();
        let level = |p: Xz| Some(field.sample(p)?[0]);
        for p in landing {
            assert_eq!(ground.street_y(level, p), level(p), "{model:?} {p:?}");
        }
    }
}

/// The bank is part of the ground. Its height is there once.
#[test]
fn the_bank_and_the_drawn_margin_have_the_same_place() {
    let plan = plan::load();
    let ground = StreetGround::new(&plan, LAND, RAMPS, &[]).unwrap();
    let margin = ground.margin();
    let mut full = 0;
    for [x0, z0, x1, z1] in crate::city::cut_margin_strips(&plan) {
        let [x0, z0, x1, z1] = [x0, z0, x1, z1].map(f64::from);
        let n = (z1 - z0).ceil();
        for i in 0..=n as usize {
            let p = [(x0 + x1) * 0.5, z0 + (z1 - z0) * i as f64 / n];
            let rise = margin.rise(p);
            assert!((0. ..=0.25).contains(&rise));
            full += usize::from(rise == 0.25);
        }
    }
    assert!(full > 1_000, "{full} points at full height");
    // The cartway and the marked squares have none.
    for z in -420..325 {
        assert_eq!(margin.rise([-213.5, f64::from(z)]), 0.);
    }
    for (lo, hi) in crate::city::CUT_MARKED_REACHES {
        let z = f64::from(lo + hi) * 0.5;
        assert_eq!(margin.rise([-221., z]), 0.);
        assert_eq!(margin.rise([-205., z]), 0.);
    }
}

/// The bank goes right up to a ramp, also half a metre behind the kerb. One
/// centimetre in, the ramp is lower.
#[test]
fn the_bank_keeps_its_height_beside_a_ramp() {
    let plan = plan::load();
    let ground = StreetGround::new(&plan, LAND, RAMPS, &[]).unwrap();
    let mut sides = 0;
    for (bank, z) in furniture(CutProp::KerbBreak) {
        let x = f64::from(bank.kerb_x() + bank.outward() * 0.5);
        for side in [-1., 1.] {
            let at = |half: f32| [x, f64::from(z + side * half)];
            let (line, inside) = (at(CUT_KERB_BREAK_M * 0.5), at(1.49));
            let full = ground.margin().rise(line);
            assert_eq!(ground.bank_y(line), full, "{line:?}");
            let ramp = ground.bank_y(inside);
            assert!(ramp < full - 0.02, "{ramp} beside {full} at {inside:?}");
            sides += 1;
        }
    }
    assert_eq!(sides, 14);
}

/// The foundations by the Cut put their door posts on the walls. The posts
/// stand at the full height of the bank, also when rounded to the mesh.
#[test]
fn a_house_by_the_cut_takes_its_door_posts() {
    let plan = plan::load();
    let mut ground = StreetGround::new(&plan, LAND, RAMPS, &[]).unwrap();
    let mut doors: Vec<(u32, [Xz; 4])> = Vec::new();
    for wall in ground.city().walls() {
        let line = ground.city().line(wall.boundary).unwrap();
        let [a, b] = line.xz[..] else {
            panic!("wall {} has stations already", line.id);
        };
        let at = |t: f64| [0, 1].map(|k| a[k] + (b[k] - a[k]) * t);
        let posts = [at(0.4), at(0.6)];
        let long = (b[0] - a[0]).hypot(b[1] - a[1]) > 4.;
        if long && posts.iter().all(|&p| ground.margin().rise(p) == 0.25) {
            let [c, d] = posts.map(|p| p.map(|v| f64::from(v as f32)));
            doors.push((line.id, [a, c, d, b]));
        }
    }
    assert!(doors.len() > 50, "{} walls", doors.len());
    for (id, stations) in &doors {
        ground.refine_wall(*id, stations).unwrap();
        assert_eq!(ground.city().line(*id).unwrap().xz, stations);
        for &p in &stations[1..3] {
            assert!((ground.bank_y(p) - 0.25).abs() < 1e-5, "{p:?}");
        }
    }
    // Only a wall has a foundation, and its posts stand in order.
    let (id, [a, c, d, b]) = doors[0];
    assert!(ground.refine_wall(id, &[a, d, c, b]).is_err());
    let lines = ground.city().lines();
    let seam = lines.iter().find(|line| line.kind == EdgeKind::Seam);
    let seam = seam.unwrap().id;
    assert!(ground.refine_wall(seam, &[a, b]).is_err());
}

/// The stone against the street and the bank, in every profile.
#[test]
fn the_stone_of_the_cut_follows_the_street() {
    let plan = plan::load();
    let ground = StreetGround::new(&plan, LAND, RAMPS, &[]).unwrap();
    let lines = kerb_lines(&plan, &[]);
    assert_eq!(lines.len(), 30);
    let kerb = lines.iter().map(|run| run.z1 - run.z0).sum::<f32>();
    for (model, boxes) in [(Model::Flat, 30), (Model::A, 791), (Model::B, 1_303)] {
        let field = Terrain::new(model).unwrap();
        let level = |p: Xz| Some(field.sample(p)?[0]);
        let street = |p: Vec2| {
            let p = p.to_array().map(f64::from);
            ground.street_y(level, p).unwrap() as f32
        };
        let bank = |p: [f32; 3]| {
            let flat = [p[0], p[2]];
            street(Vec2::from_array(flat)) + ground.bank_y(flat.map(f64::from)) as f32
        };
        let stone = cut::cut_stone(&plan, &ground, &street);

        // The kerb keeps its height and its seat, whatever the bank does.
        for &[x, y, z] in &stone.kerbstones.positions {
            let line = if x < -213.5 { -218.5 } else { -208.5 };
            let above = y - street(Vec2::new(line, z));
            assert!((-0.421..0.38).contains(&above), "{above} at {x} {z}");
        }
        // Flags lie three centimetres over the bank, everywhere.
        let mut tops = 0;
        for &p in &stone.margin.positions {
            let above = p[1] - bank(p);
            if (above - 0.03).abs() < 1e-4 {
                tops += 1;
            } else {
                let below = p[1] - street(Vec2::new(p[0], p[2]));
                assert!((below + 0.06).abs() < 1e-4, "{above} at {p:?}");
            }
        }
        assert!(tops * 3 >= stone.margin.positions.len());

        // A box under the bank that nobody can step up from the street. The
        // controller steps up 0.22 m.
        let (posts, risers): (Vec<&[Vec3; 2]>, Vec<&[Vec3; 2]>) = stone
            .solids
            .iter()
            .partition(|[min, max]| max.y - min.y > 0.5);
        assert_eq!(posts.len(), 16);
        let count = risers.len() as i32;
        eprintln!("T1B_RISERS {model:?} boxes={count}");
        assert!((count - boxes).abs() <= boxes / 50, "{count} boxes");
        let long = risers.iter().map(|[min, max]| max.z - min.z).sum::<f32>();
        assert!((long - kerb).abs() < 0.05, "{long} of {kerb} m");
        for [min, max] in risers {
            for t in 0..=4 {
                let z = min.z + (max.z - min.z) * t as f32 / 4.;
                let above = max.y - street(Vec2::new((min.x + max.x) * 0.5, z));
                assert!((0.2245..0.2405).contains(&above), "{above} at {z}");
            }
        }

        // No tread is below the ground. In front the bank also falls to both
        // sides of the stair, so a corner of the landing stands the highest.
        let faces = stone.furniture.positions.chunks_exact(4);
        let normals = stone.furniture.normals.chunks_exact(4);
        let mut treads = 0;
        let mut frames = Vec::new();
        for (face, normal) in faces.zip(normals) {
            let wide = (face[0][2] - face[2][2]).abs() > 1.7;
            if !wide || normal[0][1] < 0.9 {
                continue;
            }
            // Two metres long. A landing is wider and a tread narrower.
            let z = (face[0][2] + face[2][2]) * 0.5;
            if furniture(CutProp::CellarHatch).any(|(_, at)| (at - z).abs() < 0.01) {
                frames.push([0, 1, 2, 3].map(|i| Vec3::from_array(face[i])));
                continue;
            }
            treads += 1;
            for &p in face {
                let above = p[1] - bank(p);
                assert!((-0.001..0.12).contains(&above), "{above} at {p:?}");
            }
        }
        // A landing, six treads and two slabs on each of five stairs.
        assert!(treads >= 45, "{treads} treads");

        // The frame of a cellar hatch is flat and lies among the flags, with
        // none of them in it. Every one of the seven has a place where the
        // flags would come up through it. No flag is steep. One that is rounded
        // into an opening in the kerb would be, and then one is missing here.
        let flags: Vec<[Vec3; 3]> = stone
            .margin
            .positions
            .chunks_exact(4)
            .zip(stone.margin.normals.chunks_exact(4))
            .filter(|(_, normal)| normal[0][1] > 0.9)
            .flat_map(|(face, _)| {
                let [a, b, c, d] = [0, 1, 2, 3].map(|i| Vec3::from_array(face[i]));
                [[a, b, c], [a, c, d]]
            })
            .collect();
        // Two triangles for every five faces of four corners.
        assert_eq!(flags.len() * 10, stone.margin.positions.len());
        // Height of a triangle at a place inside it.
        let over = |[a, b, c]: [Vec3; 3], p: Vec2| {
            let (u, v, w) = ((b - a).xz(), (c - a).xz(), p - a.xz());
            let whole = u.perp_dot(v);
            let (s, t) = (w.perp_dot(v) / whole, u.perp_dot(w) / whole);
            (s >= -1e-4 && t >= -1e-4 && s + t <= 1.0001)
                .then(|| a.y + (b.y - a.y) * s + (c.y - a.y) * t)
        };
        assert_eq!(frames.len(), 7);
        let mut rims = [f32::MAX, f32::MIN];
        let mut hidden = f32::MAX;
        let mut left_out = 0.0;
        let mut crack = 0.0_f32;
        for frame in frames {
            let [a, b, c, d] = frame;
            let normal = (b - a).cross(c - a).normalize();
            assert!(normal.dot(d - a).abs() < 1e-4, "not flat at {a:?}");
            let plane = |p: Vec2| a.y - normal.xz().dot(p - a.xz()) / normal.y;
            // Both leaves lie 5 mm over their frame all the way.
            let leaves = stone.hatch_leaves.positions.chunks_exact(4);
            let normals = stone.hatch_leaves.normals.chunks_exact(4);
            let mut count = 0;
            for (leaf, _) in leaves.zip(normals).filter(|(_, n)| n[0][1] > 0.9) {
                let leaf = [0, 1, 2, 3].map(|i| Vec3::from_array(leaf[i]));
                if leaf.iter().any(|p| p.distance(a) > 3.0) {
                    continue;
                }
                count += 1;
                for p in leaf {
                    let above = p.y - plane(p.xz());
                    assert!((above - 0.005).abs() < 1e-4, "{above} at {p}");
                }
            }
            assert_eq!(count, 2);
            let near = |t: &&[Vec3; 3]| t.iter().any(|p| p.xz().distance(a.xz()) < 4.0);
            let flags: Vec<_> = flags.iter().filter(near).collect();
            let flag = |p: Vec2| flags.iter().filter_map(|t| over(**t, p)).reduce(f32::max);
            let lo = frame.iter().map(|p| p.xz()).fold(Vec2::MAX, Vec2::min);
            let hi = frame.iter().map(|p| p.xz()).fold(Vec2::MIN, Vec2::max);
            let mut up = f32::MIN;
            for i in 0..=20 {
                for k in 0..=20 {
                    let share = Vec2::new(i as f32, k as f32) / 20.0;
                    let p = lo + (hi - lo) * (share * 0.998 + 0.001);
                    assert_eq!(flag(p), None, "a flag in the frame at {p}");
                    up = up.max(bank([p.x, 0.0, p.y]) + 0.03 - plane(p));
                }
            }
            hidden = hidden.min(up);
            // There are flags right up to the three sides without a house.
            let out = if lo.x < CUT_CENTRE_X {
                hi.x + 0.005
            } else {
                lo.x - 0.005
            };
            for i in 0..=40 {
                let p = lo.lerp(hi, i as f32 / 40.0);
                for p in [
                    Vec2::new(p.x, lo.y - 0.005),
                    Vec2::new(p.x, hi.y + 0.005),
                    Vec2::new(out, p.y),
                ] {
                    let beside = flag(p).unwrap_or_else(|| panic!("no flag at {p}"));
                    let rim = beside - plane(p);
                    rims = [rims[0].min(rim), rims[1].max(rim)];
                }
            }
            // Where a corner lies on the edge of another flag at the frame, the
            // two have the same height, or there is a crack between them.
            let beside = |p: &&Vec3| p.xz().cmpgt(lo - 0.01).all() && p.xz().cmplt(hi + 0.01).all();
            for p in flags.iter().copied().flatten().filter(beside) {
                for y in flags.iter().filter_map(|t| over(**t, p.xz())) {
                    crack = crack.max((y - p.y).abs());
                }
            }
            for [x0, z0, x1, z1] in cut_margin_strips(&plan) {
                let both = Vec2::new(x1, z1).min(hi) - Vec2::new(x0, z0).max(lo);
                let both = both.max(Vec2::ZERO).as_dvec2();
                left_out += both.x * both.y;
            }
        }
        eprintln!(
            "T1B_HATCHES {model:?} flags over the rim {rims:.4?}, in the frame {hidden:.4}, \
             cracks {crack:.5}"
        );
        assert!(rims[0] > -0.04 && rims[1] < 0.04, "{rims:?}");
        assert!(hidden > 0.01, "{hidden}");
        assert!(crack < 5e-4, "{crack}");
        // Nowhere else is a flag missing, and none lies on another. The least of
        // them is 0.016 m2, a hundred times what is lost by rounding.
        let strips = cut_margin_strips(&plan).into_iter();
        let strips = strips.map(|strip| {
            let [x0, z0, x1, z1] = strip.map(f64::from);
            (x1 - x0) * (z1 - z0)
        });
        let wanted = strips.sum::<f64>() - left_out;
        let paved = flags.iter().map(|[a, b, c]| {
            let (u, v) = ((*b - *a).xz().as_dvec2(), (*c - *a).xz().as_dvec2());
            u.perp_dot(v).abs() * 0.5
        });
        let paved = paved.sum::<f64>();
        assert!((paved - wanted).abs() < 0.01, "{paved} of {wanted} m2");

        // The pattern on an upright edge is as tall as the edge. The frames are
        // drawn twice as tall as they are made.
        let mut framed = 0;
        for mesh in [
            &stone.margin,
            &stone.kerbstones,
            &stone.markings,
            &stone.furniture,
            &stone.hatch_leaves,
            &stone.ironwork,
        ] {
            let uvs = mesh.uvs.chunks_exact(4);
            for (face, uvs) in mesh.positions.chunks_exact(4).zip(uvs) {
                for i in 0..4 {
                    let k = (i + 1) % 4;
                    let [a, b] = [i, k].map(|i| Vec3::from_array(face[i]));
                    if a.xz() != b.xz() {
                        continue;
                    }
                    let tall = (a.y - b.y).abs();
                    let pattern = (uvs[i][0] - uvs[k][0]).hypot(uvs[i][1] - uvs[k][1]) * 2.4;
                    assert!((pattern - tall).abs() < 1e-3, "{pattern} on {tall} at {a}");
                    let corner = |z: f32| ((a.z - z).abs() - 1.0).abs() < 1e-3;
                    if tall > 0.07 && furniture(CutProp::CellarHatch).any(|(_, z)| corner(z)) {
                        framed += usize::from(std::ptr::eq(mesh, &stone.furniture));
                    }
                }
            }
        }
        // Each of the four corners of a frame belongs to two sides.
        assert_eq!(framed, 7 * 4 * 2);
    }
}
