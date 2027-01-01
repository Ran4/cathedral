//! One pass over the whole ring. Every fault is listed with its place, its
//! measure and its limits, and only then does the test fail.

use super::{Rect, mechanisms::Works, *};
use crate::{
    city::{self, WindowGlassMaterial, gates::GateLeaf},
    controller::CollisionWorld,
};
use bevy::prelude::*;
use cathedral_sim::Office;
use std::fmt::Debug;

/// The slope the footing solver counts as too steep for a street.
const GRADE: f64 = 0.12;
/// Steeper than 0.24 m over 2.08 m, the box of the bay above shows through the
/// walk and stops the body.
const CROWN: f64 = 0.115;

#[derive(Default)]
struct Audit {
    faults: Vec<String>,
    /// Lowest and highest measure of each kind, with their places.
    range: BTreeMap<&'static str, [(f64, String); 2]>,
}

impl Audit {
    fn check(&mut self, what: &'static str, at: impl Debug, value: f64, limits: [f64; 2]) {
        if !(limits[0]..=limits[1]).contains(&value) {
            let fault = format!("{what} at {at:?}: {value:.4}, limits {limits:?}");
            self.faults.push(fault);
        }
        let [low, high] = self
            .range
            .entry(what)
            .or_insert_with(|| [f64::INFINITY, f64::NEG_INFINITY].map(|v| (v, String::new())));
        if value < low.0 {
            *low = (value, format!("{at:?}"));
        }
        if value > high.0 {
            *high = (value, format!("{at:?}"));
        }
    }

    fn found(&self, what: &str) -> usize {
        self.faults.iter().filter(|f| f.starts_with(what)).count()
    }
}

fn metres([x, z]: Xz, [u, v]: Xz) -> f64 {
    (u - x).hypot(v - z)
}

fn between(a: [f32; 3], b: [f32; 3], step: f64) -> impl Iterator<Item = [f64; 3]> {
    let [a, b] = [a, b].map(|p| p.map(f64::from));
    let count = (metres([a[0], a[2]], [b[0], b[2]]) / step).ceil().max(1.) as usize;
    (0..=count).map(move |i| {
        let t = i as f64 / count as f64;
        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
    })
}

fn audit(plan: &WallPlan, fit: &WallFit, ground: &dyn Fn(Vec2) -> f32) -> Audit {
    let mut out = Audit::default();
    let land = |x: f64, z: f64| f64::from(ground(Vec2::new(x as f32, z as f32)));
    out.check("walks", "ring", fit.caps.len() as f64, [354.; 2]);
    out.check("solids", "ring", fit.solids.len() as f64, [382.; 2]);
    out.check("faces", "ring", fit.skirts.len() as f64, [824.; 2]);
    out.check("gates", "ring", fit.gates.len() as f64, [5.; 2]);

    // The stone reaches into the ground along every face, and the curtain
    // keeps its height above the land on either side.
    for wall in &fit.skirts {
        let [a, b] = wall.bottom;
        for ([x, y, z], [_, top, _]) in
            between(a, b, 0.25).zip(between(wall.top[0], wall.top[1], 0.25))
        {
            let at = (wall.face, x, z);
            out.check("foot", at, land(x, z) - y, [0.25, 3.]);
            if matches!(wall.face.part, Part::Curtain { .. }) {
                out.check("wall height", at, top - land(x, z), [13.5, 14.5]);
            }
        }
    }
    for solid in &fit.solids {
        if matches!(solid.part, Part::Store(_)) {
            continue;
        }
        for i in 0..4 {
            let [a, b] = [i, (i + 1) % 4].map(|i| {
                let [x, z] = solid.footprint[i];
                [x as f32, solid.bottom_y, z as f32]
            });
            for [x, y, z] in between(a, b, 0.25) {
                out.check("solid foot", (solid.part, x, z), land(x, z) - y, [0.25, 3.]);
            }
        }
    }

    // One continuous crown from gate to gate, in both directions.
    let bays: Vec<_> = fit
        .solids
        .iter()
        .filter(|s| matches!(s.part, Part::Curtain { .. }))
        .zip(&fit.caps)
        .collect();
    let slope = |cap: &WalkCap| {
        let [a, b] = [cap.top[0], cap.top[1]].map(|p| p.map(f64::from));
        (b[1] - a[1]) / metres([a[0], a[2]], [b[0], b[2]])
    };
    for &(solid, cap) in &bays {
        let at = (solid.part, cap.top[0]);
        out.check(
            "walk key",
            at,
            cap.solid.0 as f64,
            [solid.solid.0 as f64; 2],
        );
        out.check("crown slope", at, slope(cap), [-CROWN, CROWN]);
        out.check(
            "walk thickness",
            at,
            f64::from(cap.top[0][1] - cap.bottom[0][1]),
            [0.2399, 0.2401],
        );
    }
    for pair in bays.windows(2) {
        let [(a, left), (b, right)] = [pair[0], pair[1]];
        let run = |part| match part {
            Part::Curtain { edge, run, .. } => Some((edge, run)),
            _ => None,
        };
        if run(a.part) != run(b.part) {
            continue;
        }
        let gap = [(1, 0), (2, 3)]
            .into_iter()
            .flat_map(|(i, j)| (0..3).map(move |k| (i, j, k)))
            .map(|(i, j, k)| f64::from((left.top[i][k] - right.top[j][k]).abs()))
            .fold(0., f64::max);
        let at = (a.part, left.top[1]);
        out.check("crown joint", at, gap, [0.; 2]);
        let bend = (slope(right) - slope(left)).abs();
        out.check("crown bend", at, bend, [0., 0.03]);
    }
    for tower in fit
        .solids
        .iter()
        .filter(|s| matches!(s.part, Part::Tower(_)))
    {
        let r = Rect::bounds(&tower.footprint);
        let center = [0, 1].map(|k| (r.min[k] + r.max[k]) * 0.5);
        let walk = fit
            .caps
            .iter()
            .flat_map(|cap| cap.top)
            .filter(|p| metres(center, [p[0], p[2]].map(f64::from)) < 14.)
            .map(|p| p[1])
            .fold(f32::NAN, f32::max);
        let eave = tower.eave_y.unwrap_or(f32::NAN);
        out.check(
            "tower over walk",
            (tower.part, center),
            f64::from(eave - walk),
            [3., 9.5],
        );
        let shaft = fit
            .skirts
            .iter()
            .filter(|wall| wall.face.part == tower.part);
        for [_, y, _] in shaft.flat_map(|wall| wall.top) {
            let at = (tower.part, center);
            out.check("shaft to its lid", at, f64::from(y - eave), [0.; 2]);
        }
    }

    for (gate, seat) in fit.gates.iter().zip(&plan.gates) {
        let id = gate.gate;
        let datum = f64::from(gate.datum_y);
        out.check("gate order", id, (id == seat.gate).into(), [1.; 2]);
        let area = Rect::bounds(&seat.seat.ring_xz);
        // The street has a hole for each of its towers, and in there no ground is level.
        let own = |body: &&Masonry| matches!(body.part, Part::Flank(gate, _) if gate == id);
        let towers: Vec<_> = plan.masonry.iter().filter(own).collect();
        let in_a_tower = |x: f64, z: f64| {
            let point = square([x, z], 0.01);
            towers.iter().any(|body| body.margin(point).unwrap() <= 0.)
        };
        let level = |out: &mut Audit, what, area: Rect, limits| {
            let [nx, nz] = [0, 1].map(|k| ((area.max[k] - area.min[k]) * 2.).ceil() as usize);
            for i in 0..=nx {
                for j in 0..=nz {
                    let x = area.min[0] + (area.max[0] - area.min[0]) * i as f64 / nx as f64;
                    let z = area.min[1] + (area.max[1] - area.min[1]) * j as f64 / nz as f64;
                    if !in_a_tower(x, z) {
                        out.check(what, (id, x, z), land(x, z) - datum, limits);
                    }
                }
            }
        };
        level(&mut out, "gate seat", area, [-0.01, 0.01]);
        let (Some(lane), Some(opening), Some(store)) = (seat.lane, gate.opening, gate.store) else {
            out.check("no road in the postern", id, (id == Gate::Reed).into(), [1.; 2]);
            continue;
        };
        for p in lane.corners() {
            let clear = f64::from(store.bottom_y) - land(p[0], p[1]);
            out.check("vault", (id, p), clear, [8.45, 8.55]);
        }
        let deep = id.depth_axis();
        let side = 1 - deep;
        let margin = (lane.min[side] - opening.strip.min[side])
            .min(opening.strip.max[side] - lane.max[side]);
        // Stone Gate left 0.233 m beside the wagon and its companion while the end
        // of the curtain stood in it. Now Wool and Harne are the narrowest.
        out.check("cart in the throat", id, margin, [5., 20.]);
        // The way in and the way out, four metres at a time. Beyond the River
        // Gate the wharves begin at X -402.5.
        let line = (lane.min[side] + lane.max[side]) * 0.5;
        for way in [-1., 1.] {
            let point = |d: f64| {
                let mut p = [line; 2];
                p[deep] = id.center()[deep] + way * d;
                p
            };
            for d in 0..77 {
                let [p, q] = [f64::from(d), f64::from(d + 4)].map(point);
                if q[0] < -402.5 {
                    break;
                }
                let rise = (land(q[0], q[1]) - land(p[0], p[1])) / 4.;
                out.check("approach", (id, p), rise, [-GRADE, GRADE]);
            }
        }
        let Some(gear) = gate.barrier else { continue };
        level(
            &mut out,
            "ground under the leaves",
            gear.floor(),
            [-0.05, 0.01],
        );
        let hinge = f64::from(gear.bottom_y) - datum;
        out.check("leaf on its seat", id, hinge, [0.; 2]);
        for [x, y, z] in gear.hinges().map(|p| p.map(f64::from)) {
            out.check("threshold", (id, x, z), y - land(x, z), [-0.01, 0.01]);
        }
        let [mut open, mut shut] = [Office::Dayspring, Office::Kindling].map(Works::at);
        for load in [wagon(line), timber(line)] {
            out.check("open gate", (id, load), open.clear(gear, load), [0.1, 20.]);
        }
        let holds = shut.clear(gear, foot(line)) < 0. && shut.barred(gear) && !open.barred(gear);
        out.check("shut gate", id, holds.into(), [1.; 2]);
    }
    out
}

type Ground = Box<dyn Fn(Vec2) -> f32>;

/// The ring where it stands in the game, and its ground. In the terraced city that is
/// the street, with a level yard at every gate.
fn in_its_city(model: Model) -> (WallPlan, WallFit, Ground) {
    if model != Model::City {
        let field = Terrain::new(model).unwrap();
        let (plan, fit) = stand::on(model);
        return (plan, fit, Box::new(move |p| stand::land(&field, p)));
    }
    let view = city::terrain_trial::View::town(model, false);
    let plan = stand::ring(city(), &|p| view.ground(p), &|id| view.town_lift(id)).unwrap();
    let fit = stand::raise(&plan, &|p| view.ground(p));
    (plan, fit, Box::new(move |p| view.ground(p)))
}

#[test]
fn the_whole_ring_stands_and_every_fault_is_listed() {
    let mut faults = Vec::new();
    for model in PROFILES {
        let (plan, fit, ground) = in_its_city(model);
        let mut result = audit(&plan, &fit, &ground);
        let [mut stone, mut walk] = [(); 2].map(|()| city::MeshData::default());
        fit.append_mesh(&mut stone, &mut walk);
        // Each of the 24 towers has a stone lid of two triangles.
        let ends = |cap: &WalkCap| cap.ends.iter().filter(|&&end| end).count();
        // Where one can go up, `wall_walk` lays the flags.
        let drawn = |cap: &&WalkCap| !matches!(cap.part, Part::Curtain { edge, run, .. } if city::wall_walk::goes_on(edge, run));
        let walks: usize = fit.caps.iter().filter(drawn).map(|cap| 8 + 2 * ends(cap)).sum();
        for (what, mesh, triangles) in [
            ("drawn stone", &stone, 2 * fit.skirts.len() + 48),
            ("drawn walk", &walk, walks),
        ] {
            let drawn = mesh.indices.len() as f64 / 3.;
            result.check(what, "ring", drawn, [triangles as f64; 2]);
        }
        // The lids come last.
        let first = stone.positions.len() - 24 * 6;
        let corners = stone.positions[first..].iter().zip(&stone.normals[first..]);
        let towers = fit.solids.iter();
        let towers = towers.filter(|solid| matches!(solid.part, Part::Tower(_)));
        for (tower, (at, normal)) in towers.flat_map(|tower| [tower; 6]).zip(corners) {
            let over = f64::from(at[1] - tower.eave_y.unwrap());
            result.check("lid on its shaft", tower.part, over, [0.; 2]);
            result.check("lid looks up", tower.part, (normal[1] > 0.).into(), [1.; 2]);
        }
        for (what, [low, high]) in &result.range {
            eprintln!(
                "WALL_RING {model:?} {what}: {:.4} at {} .. {:.4} at {}",
                low.0, low.1, high.0, high.1
            );
        }
        faults.extend(result.faults.iter().map(|f| format!("{model:?} {f}")));
    }
    let shown = faults.iter().take(400).cloned().collect::<Vec<_>>();
    assert!(
        faults.is_empty(),
        "{} faults\n{}",
        faults.len(),
        shown.join("\n")
    );
}

#[test]
fn one_misplaced_stone_is_found_under_its_own_name() {
    let (plan, _, ground) = in_its_city(Model::City);
    let stone = Gate::Stone as usize;
    let spoil: [(&str, &dyn Fn(&mut WallFit)); 8] = [
        ("foot", &|f| f.skirts[0].bottom[0][1] += 0.5),
        ("solid foot", &|f| {
            f.solids.last_mut().unwrap().bottom_y += 0.5
        }),
        ("crown joint", &|f| f.caps[1].top[1][1] += 0.05),
        ("crown slope", &|f| f.caps[1].top[1][1] += 2.),
        ("tower over walk", &|f| {
            let last = f.solids.last_mut().unwrap();
            *last.eave_y.as_mut().unwrap() -= 6.;
        }),
        ("vault", &|f| {
            f.gates[stone].store.as_mut().unwrap().bottom_y -= 0.25;
        }),
        ("threshold", &|f| {
            f.gates[stone].barrier.as_mut().unwrap().bottom_y = 0.;
        }),
        ("faces", &|f| f.skirts.truncate(823)),
    ];
    for (what, change) in spoil {
        let mut fit = stand::raise(&plan, &ground);
        assert_eq!(audit(&plan, &fit, &ground).found(what), 0, "{what}");
        change(&mut fit);
        assert!(audit(&plan, &fit, &ground).found(what) > 0, "{what}");
    }
    // The old level wall on the new land.
    let (level, old) = stand::on(Model::Flat);
    let wrong = audit(&level, &old, &ground);
    for what in ["foot", "wall height", "gate seat", "vault", "threshold"] {
        assert!(wrong.found(what) > 0, "{what}");
    }
    // A hollow of two centimetres in the yard of a gate, between its towers.
    let [x, z] = Gate::Stone.center();
    let middle = Vec2::new(x as f32, z as f32);
    let hollow = |p: Vec2| ground(p) - if p.distance(middle) < 1. { 0.02 } else { 0. };
    let fit = stand::raise(&plan, &ground);
    assert_eq!(audit(&plan, &fit, &ground).found("gate seat"), 0);
    assert!(audit(&plan, &fit, &hollow).found("gate seat") > 0);
    // The land itself, one step in front of a gate.
    let ledge = |p: Vec2| ground(p) + if p.x > 330. { 0. } else { 0.6 };
    let fit = stand::raise(&plan, &ledge);
    assert!(audit(&plan, &fit, &ledge).found("approach") > 0);
}

#[test]
fn a_gate_with_two_different_towers_is_refused() {
    let lift = |id: &str| if id == "gate_harne_2" { 8.1 } else { 8. };
    assert_eq!(
        stand::ring(city(), &|_| 8., &lift).unwrap_err(),
        WallFault::InvalidGate(Gate::Harne)
    );
}

/// The town asks for River Gate before it has a ring. In another place there its
/// leaves would hang beside their own towers.
#[test]
fn river_gate_alone_stands_where_the_ring_has_it() {
    for model in PROFILES {
        let river = stand::river(city(), &Terrain::new(model).unwrap());
        let (plan, _) = stand::on(model);
        let ring = plan.gates.iter().find(|g| g.gate == Gate::River).unwrap();
        let (alone, there) = (river.gate, ring.barrier.unwrap());
        let level = if model == Model::Flat { 0. } else { 0.799961 };
        close(alone.bottom_y.into(), level);
        assert_eq!(alone.hinges(), there.hinges());
        assert_eq!(alone.center(), there.center());
        assert_eq!(alone.half_size(), there.half_size());
        let heights = |b: Barrier| b.bar.map(|bar| [bar.x, bar.locked_y, bar.raised_y]);
        assert_eq!(heights(alone), heights(there));

        // Both towers and all of the swing are on the level ground.
        let [lo, hi] = river.plate;
        let level = |[x, z]: Xz| {
            let at = Vec2::new(x as f32, z as f32);
            at.cmpge(lo).all() && at.cmple(hi).all()
        };
        let river_tower = |m: &&Masonry| matches!(m.part, Part::Flank(Gate::River, _));
        let towers: Vec<_> = plan.masonry.iter().filter(river_tower).collect();
        assert_eq!(towers.len(), 2);
        assert!(towers.iter().all(|m| m.outline.into_iter().all(level)));
        assert!(alone.floor().corners().into_iter().all(level));
    }
}

#[derive(Resource)]
struct Land(Model);

fn erect(
    mut commands: Commands,
    server: Res<AssetServer>,
    land: Res<Land>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut glass: ResMut<Assets<WindowGlassMaterial>>,
    mut collision: ResMut<CollisionWorld>,
) {
    let shapes = city::create_meshes(&mut meshes);
    let surfaces = city::create_materials(&server, &mut materials, &mut glass);
    let field = Terrain::new(land.0).unwrap();
    let ground = |p: Vec2| stand::land(&field, p);
    let lift = |id: &str| {
        let gate = Gate::ALL.into_iter().find(|g| g.tower_ids().contains(&id));
        let [x, z] = gate.unwrap().center();
        ground(Vec2::new(x as f32, z as f32))
    };
    stand::build(
        &mut commands,
        &mut meshes,
        &shapes,
        &surfaces,
        super::city(),
        &mut collision,
        &ground,
        &lift,
    );
}

fn erected(model: Model) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WindowGlassMaterial>()
        .init_resource::<CollisionWorld>()
        .insert_resource(Land(model))
        .add_systems(Startup, erect);
    app.update();
    app
}

#[test]
fn on_level_ground_each_solid_is_an_old_one_with_a_deeper_foot() {
    let mut app = erected(Model::Flat);
    let new = app.world().resource::<CollisionWorld>().solids();
    assert_eq!(new.len(), 382);
    let mut old = city::built_collision_world().solids();
    for (outline, bottom, top) in new {
        let old_bottom = if bottom > 0. {
            bottom
        } else {
            assert_eq!(bottom, -stand::FOOT_M);
            0.
        };
        let count = old.len();
        old.retain(|(o, b, t)| *o != outline || *b != old_bottom || *t != top);
        assert_eq!(old.len() + 1, count, "{outline:?} {bottom} {top}");
    }
    let world = app.world_mut();
    // The stores of the four gates are drawn by `gates::works`, and those of the wall towers here.
    assert_eq!(names_with(world, "Gate upper store"), 0);
    assert_eq!(names_with(world, " roof"), 24);
}

fn names_with(world: &mut World, end: &str) -> usize {
    let mut names = world.query::<&Name>();
    names
        .iter(world)
        .filter(|name| name.as_str().ends_with(end))
        .count()
}

#[test]
fn only_the_leaves_at_stone_gate_are_seated_by_this_host() {
    for (model, height) in [(Model::Flat, 0.), (Model::City, 11.000206)] {
        let mut app = erected(model);
        let world = app.world_mut();
        let mut leaves = world.query_filtered::<&Transform, With<GateLeaf>>();
        let mut seen = [0; 2];
        for pose in leaves.iter(world) {
            let stone = pose.translation.x > 0.;
            close(pose.translation.y.into(), if stone { height } else { 0. });
            seen[usize::from(stone)] += 1;
        }
        assert_eq!(seen, [2, 2]);
    }
}
