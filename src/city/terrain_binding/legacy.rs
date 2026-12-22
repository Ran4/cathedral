//! Old city, before choosing a new ground. This deliberately distinguishes
//! an exact cell test, the swept square in the old exported band and actual
//! FixedUpdate with the complete static world. Gates are open, no crowd.
use super::{Xz, cut, plan, streets};
use crate::{
    city::{CutMarginProfile, built_collision_world, cut_margin_profile},
    controller::{
        ControllerInput, ControllerPlugin, PhysicalPosition, PlayerController, WALK_BAND_HI,
        WALK_BAND_LO,
    },
    smart_actors::custody::PlayerCustodyState,
};
use bevy::{
    math::{DVec2, Vec3Swizzles},
    prelude::*,
};
use cathedral_sim::NavData;
use std::time::Duration;

const HALF: f64 = 0.352;

struct Footprint {
    lo: DVec2,
    hi: DVec2,
    axes: Vec<(DVec2, f64, f64)>,
}

impl Footprint {
    fn new(vertices: &[Vec2]) -> Self {
        let v: Vec<_> = vertices.iter().map(|p| p.as_dvec2()).collect();
        let lo = v.iter().copied().reduce(DVec2::min).unwrap();
        let hi = v.iter().copied().reduce(DVec2::max).unwrap();
        let mut axes = vec![(DVec2::X, lo.x, hi.x), (DVec2::Y, lo.y, hi.y)];
        for i in 0..v.len() {
            let d = v[(i + 1) % v.len()] - v[i];
            if d.x == 0. || d.y == 0. {
                continue;
            }
            let n = DVec2::new(-d.y, d.x).normalize();
            let min = v.iter().map(|p| n.dot(*p)).fold(f64::INFINITY, f64::min);
            let max = v
                .iter()
                .map(|p| n.dot(*p))
                .fold(f64::NEG_INFINITY, f64::max);
            axes.push((n, min, max));
        }
        Self { lo, hi, axes }
    }

    /// Intersect the interval of strict overlap on every separating axis
    /// of the polygon and the axis-aligned player box. Return metres along
    /// the original leg. A tangency by itself has no length.
    fn section(&self, a: DVec2, b: DVec2, half: f64) -> Option<(f64, f64)> {
        let r = DVec2::splat(half);
        if (a.max(b) + r).cmple(self.lo).any() || (a.min(b) - r).cmpge(self.hi).any() {
            return None;
        }
        let (mut first, mut last) = (0.0_f64, 1.0_f64);
        for &(axis, min, max) in &self.axes {
            let width = r.dot(axis.abs());
            let x = a.dot(axis);
            let dx = (b - a).dot(axis);
            let lo = min - width;
            let hi = max + width;
            if dx == 0. {
                if x <= lo || x >= hi {
                    return None;
                }
                continue;
            }
            let t0 = (lo - x) / dx;
            let t1 = (hi - x) / dx;
            first = first.max(t0.min(t1));
            last = last.min(t0.max(t1));
            if first >= last {
                return None;
            }
        }
        let length = a.distance(b);
        Some((first * length, last * length))
    }
}

fn old_graph(nav: &NavData, footprints: &[Footprint]) {
    let point = |i| DVec2::from_array(nav.node_xz(i));
    let (mut count, mut hits, mut through) = (0, 0, 0);
    for (i, edges) in nav.adjacency().iter().enumerate() {
        for edge in edges.iter().filter(|e| i < e.to) {
            let j = edge.to;
            assert!(
                nav.segment_walkable_exact(nav.node_point(i), nav.node_point(j)),
                "old cell on {i} to {j}"
            );
            let (a, b) = (point(i), point(j));
            let (mut contact, mut clear_ends) = (false, true);
            for f in footprints {
                if let Some((start, end)) = f.section(a, b, HALF) {
                    contact = true;
                    clear_ends &= start > 0. && end < a.distance(b);
                }
            }
            count += 1;
            hits += usize::from(contact);
            through += usize::from(contact && clear_ends);
        }
    }
    eprintln!("M2_OLD_GRAPH edges={count} contacts={hits} clear_ends={through}");
    assert_eq!((count, hits, through), (10215, 1271, 575));

    // Independent station pairs on three different kinds of obstruction.
    for (i, j, idx, enter, exit) in [
        (1, 2, 123, 1.821845950, 1.964247468),
        (1040, 1041, 854, 0.246980969, 0.530759051),
        (462, 463, 169, 0.184757562, 0.361678776),
    ] {
        let (s, t) = footprints[idx].section(point(i), point(j), HALF).unwrap();
        assert!(
            (s - enter).abs() < 1e-6 && (t - exit).abs() < 1e-6,
            "{idx} {s} {t}"
        );
        eprintln!("M2_SECTION {i} to {j} footprint={idx} interval={s:.8}..{t:.8}");
    }
}

// One uninterrupted controller per round trip. No manipulation of body,
// clock rate, gate geometry, contacts, floor, or velocity during the walk.
fn walk(app: &mut App, label: &str, path: &[Xz]) {
    let v = |p: Xz| Vec2::new(p[0] as f32, p[1] as f32);
    let floor = |app: &App, p: Vec2| {
        let h = app
            .world()
            .resource::<CutMarginProfile>()
            .ground_lift(p.x, p.y);
        if h > 0. { 0.91 + h } else { 0.902 }
    };
    let p = v(path[0]);
    let start = Vec3::new(p.x, floor(app, p), p.y);
    let id = app
        .world_mut()
        .spawn((
            PlayerController::default(),
            PhysicalPosition {
                current: start,
                previous: start,
            },
        ))
        .id();
    let mut before = start;
    let mut total = 0.;
    let mut ticks = 0;
    for &xz in path.iter().chain(path.iter().rev().skip(1)) {
        let target = v(xz);
        let mut arrived = false;
        for _ in 0..2000 {
            let pos = app.world().get::<PhysicalPosition>(id).unwrap().current;
            let player = app.world().get::<PlayerController>(id).unwrap();
            assert!(pos.is_finite() && !player.flying);
            total += pos.xz().distance(before.xz());
            before = pos;
            let delta = target - pos.xz();
            let speed = player.horizontal_speed();
            if delta.length() < 0.008 && speed < 0.015 && player.is_grounded() {
                let ground = floor(app, pos.xz());
                assert!(
                    (pos.y - ground).abs() < 0.006,
                    "{label} {pos:?} expected {ground}"
                );
                eprintln!(
                    "M2_WALK {label} tick={ticks} body={pos:?} target={target:?} length={total:.6}"
                );
                arrived = true;
                break;
            }
            let request = if delta.length() <= speed / 8. + 0.002 {
                Vec2::ZERO
            } else {
                delta.normalize_or_zero() * (delta.length() * 1.5).min(1.)
            };
            let local = Quat::from_rotation_y(-player.yaw()) * Vec3::new(request.x, 0., request.y);
            let world = app.world_mut();
            world.resource_mut::<ControllerInput>().movement = Vec2::new(local.x, -local.z);
            world.run_schedule(FixedUpdate);
            ticks += 1;
        }
        assert!(
            arrived,
            "{label} failed to reach {target:?} from {before:?}"
        );
    }
    app.world_mut().despawn(id);
}

#[test]
fn old_cells_swept_boxes_and_fixed_walks_are_different_evidence() {
    let nav = streets();
    let w = built_collision_world();
    let polygons = w.solid_footprints_in_band(WALK_BAND_LO, WALK_BAND_HI);
    let export: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/world/collision_footprints.json"
    ))
    .unwrap();
    let expected: Vec<Vec<[f32; 2]>> =
        serde_json::from_value(export["footprints"].clone()).unwrap();
    assert_eq!((polygons.len(), expected.len()), (1848, 1848));
    for (i, (a, b)) in polygons.iter().zip(&expected).enumerate() {
        assert!(
            a.iter().map(|p| p.to_array()).eq(b.iter().copied()),
            "footprint {i} drifted"
        );
    }
    let footprint: Vec<_> = polygons.iter().map(|v| Footprint::new(v)).collect();
    old_graph(&nav, &footprint);

    let mut app = App::new();
    app.insert_resource(w)
        .insert_resource(cut_margin_profile(&plan::load()))
        .init_resource::<PlayerCustodyState>()
        .add_plugins(ControllerPlugin);
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_secs_f64(1. / 120.));
    let road = [28, 29, 30, 31].map(|i| nav.node_xz(i));
    let corner = [nav.node_xz(1041), [-323.375, -98.375], nav.node_xz(1040)];
    let ramp = [
        nav.node_xz(462),
        cut::BEND[0],
        cut::BEND[1],
        nav.node_xz(463),
    ];
    for (name, path) in [
        ("gate", &road[..]),
        ("corner", &corner[..]),
        ("cut", &ramp[..]),
    ] {
        for segment in path.windows(2) {
            let [a, b] = [segment[0], segment[1]].map(DVec2::from_array);
            let to_grid = |p: DVec2| cathedral_sim::Vec3::new(p.x, cathedral_sim::WALK_Y, p.y);
            assert!(nav.segment_walkable_exact(to_grid(a), to_grid(b)));
            assert!(nav.segment_walkable_exact(to_grid(b), to_grid(a)));
            for (i, f) in footprint.iter().enumerate() {
                assert!(
                    f.section(a, b, HALF).is_none(),
                    "{name} hits old footprint {i}"
                );
            }
        }
        walk(&mut app, name, path);
    }
}
