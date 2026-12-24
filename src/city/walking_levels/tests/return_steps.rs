//! Bellfoot's outer flight, including the unobstructed view up from the street.
use super::super::joinery::{Builder, block};
use super::*;
use crate::city::MeshData;

fn oak(draw: impl FnOnce(&mut Builder<'_>)) -> (CollisionWorld, MeshData) {
    let mut world = CollisionWorld::default();
    let mut wood = MeshData::default();
    let mut b = Builder {
        stone: &mut MeshData::default(),
        wood: &mut wood,
        iron: &mut MeshData::default(),
        world: &mut world,
        oak: [1.; 3],
    };
    draw(&mut b);
    b.reset();
    (world, wood)
}

fn faces(mesh: &MeshData) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    mesh.indices
        .chunks_exact(3)
        .map(move |t| [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize])))
}

#[test]
fn all_21_steps_keep_their_order_rain_edges_and_budget() {
    let (world, wood) = oak(|b| b.steps(Run::Outside));
    let solids = world.solids();
    assert_eq!(solids.len(), 21);
    assert_eq!(mesh_cost(std::slice::from_ref(&wood)), 21 * 40);
    assert_eq!(wood.positions.len(), 21 * 74);
    for (i, solid) in solids.iter().enumerate() {
        let n = i as f32;
        let p = Strip::rect(32.15, 34.45, -168. - 0.32 * (n + 1.), -168. - 0.32 * n);
        let y = 4.20 + 0.205 * (n + 1.);
        assert_eq!(*solid, (p.corners().to_vec(), y - 0.30, y));
        for x in [p.x0 + 0.001, 33.2, p.x1 - 0.001] {
            for z in [p.z0 + 0.001, p.z1 - 0.001] {
                assert_eq!(rain_surface(x, z), Some((y, CoverMaterial::Timber)));
            }
        }
    }
    let (world, layers) = bell_geometry();
    assert_eq!(mesh_cost(&layers), 10_746);
    let porch = crate::city::bell_square::tests::porch().len();
    assert_eq!(world.solids().len() - porch, 246);
}

#[test]
fn the_original_end_cuts_soffits_and_bevels_survive_at_both_landings() {
    let (_, wood) = oak(|b| b.steps(Run::Outside));
    let actual: Vec<_> = faces(&wood).collect();
    for t in Run::Outside.treads() {
        let bed = t.y - 0.085;
        let mut old = MeshData::default();
        block(&mut old, t.plan, t.bottom, bed, 0.005);
        block(&mut old, t.plan, bed, t.y, 0.012);
        let mut kept = 0;
        for tri in faces(&old) {
            let [a, b, c] = tri;
            let up = (b - a).cross(c - a).y > 0.;
            // Only the two upward flats and the back of the 85 mm plank
            // may differ. Even the narrow underside around the joint stays.
            if up && (tri.iter().all(|v| v.y == bed) || tri.iter().all(|v| v.y == t.y)) {
                continue;
            }
            if tri
                .iter()
                .all(|v| v.z == t.plan.z0 && v.y >= bed && v.y <= t.y - 0.012)
            {
                continue;
            }
            assert!(actual.contains(&tri), "lost face {tri:?}");
            kept += 1;
        }
        assert_eq!(kept, 34);
        let mut area = 0.;
        let mut count = 0;
        for &[a, b, c] in actual.iter().filter(|tri| tri.iter().all(|v| v.y == t.y)) {
            assert!([a, b, c].iter().all(|v| t.plan.contains(v.x, v.z)));
            area += (b - a).cross(c - a).y * 0.5;
            count += 1;
        }
        assert_eq!(count, 6);
        nearly(area, (2.30 - 0.024) * (0.32 - 0.024));
    }
}

#[test]
fn an_exposed_back_is_closed_even_for_a_millimetre_of_daylight() {
    for i in [0, 10, 20] {
        let mut t = Run::Outside.tread(i);
        let back = |t: layout::Floor| {
            let (_, wood) = oak(|b| bellfoot::return_tread(b, t, i, 0.));
            faces(&wood)
                .filter(|tri| tri.iter().all(|v| v.z == t.plan.z0 && v.y >= t.y - 0.085))
                .count()
        };
        assert_eq!(back(t), 0);
        t.y -= 0.009;
        assert_eq!(back(t), 0);
        t.y -= 0.002;
        assert_eq!(back(t), 2);
        t = Run::Outside.tread(i);
        t.plan.z0 += 0.001;
        assert_eq!(back(t), 2);
        t = Run::Outside.tread(i);
        t.plan.x0 -= 0.001;
        assert_eq!(back(t), 2);
    }
}

/// Sample a particular side of the assembly. At the shared seams a triangle
/// facing the other way cannot stand in for the missing face of a neighbour.
fn surface_tint(mesh: &MeshData, point: Vec3, normal: Vec3) -> f32 {
    for tri in mesh.indices.chunks_exact(3) {
        let ids = [tri[0], tri[1], tri[2]].map(|i| i as usize);
        let [a, b, c] = ids.map(|i| Vec3::from_array(mesh.positions[i]));
        if [a, b, c].iter().any(|&v| (v - point).dot(normal) != 0.) {
            continue;
        }
        let u = b - a;
        let v = c - a;
        let d = point - a;
        let area = u.cross(v).dot(normal);
        if area <= 0. {
            continue;
        }
        let s = d.cross(v).dot(normal) / area;
        let t = u.cross(d).dot(normal) / area;
        if s >= -0.0001 && t >= -0.0001 && s + t <= 1.0001 {
            let [a, b, c] = ids.map(|i| mesh.colors[i][1]);
            return a + s * (b - a) + t * (c - a);
        }
    }
    panic!("no face at {point:?} towards {normal:?}");
}

#[test]
fn each_omitted_back_meets_an_actual_riser_or_the_watch_landing() {
    let (_, [stone, wood, _]) = bell_geometry();
    for (i, t) in Run::Outside.treads().enumerate() {
        let backing = if i == 20 { &stone } else { &wood };
        for x in [t.plan.x0, 33.25, t.plan.x1] {
            for y in [t.y - 0.085, t.y - 0.012] {
                let point = vec3(x, y, t.plan.z0);
                assert!(surface_tint(backing, point, Vec3::Z) > 0.);
            }
        }
    }
}

#[test]
fn p87_turns_onto_one_full_rise_with_a_darker_joint_under_the_first_plank() {
    let (_, [_, wood, _]) = bell_geometry();
    let p = Run::Outside.tread(0);
    nearly(rendered_top(&wood, 33.2, p.plan.z1 + 0.016), MID);
    nearly(rendered_top(&wood, 33.2, p.plan.z1 - 0.016), MID + 0.205);
    let front = |i: usize, depth: f32| {
        let t = Run::Outside.tread(i);
        surface_tint(&wood, vec3(33.2, t.y - depth, t.plan.z1), Vec3::Z)
    };
    assert!(front(0, 0.055) > 2. * front(0, 0.10));
    assert!(front(0, 0.055) > 1.20 * front(1, 0.055));
}

#[test]
fn p23_bb3_and_p88_see_worn_wood_before_the_next_edge() {
    let (_, wood) = oak(|b| b.steps(Run::Outside));
    let tint = |point| surface_tint(&wood, point, Vec3::Y);
    for (i, t) in Run::Outside.treads().enumerate() {
        for eye in [
            vec3(33.20, 10.262, -175.60),
            vec3(33.014, 10.262, -175.998),
            vec3(33.25, 8.007, -171.168),
        ] {
            let at = |depth: f32| vec3(eye.x, t.y, t.plan.z1 - depth);
            let toe = at(0.039);
            if toe.z <= eye.z {
                continue;
            }
            let mut above = Run::Outside.treads().skip(i + 1);
            assert!(!above.any(|s| s.occludes(eye, toe)));
            let worn = tint(toe);
            let edge = tint(at(0.014));
            let heel = tint(at(0.245));
            assert!((1.18..1.80).contains(&(worn / edge)), "step {i} at {toe:?}");
            assert!(worn > 1.15 * heel);
            for x in [32.20, 34.40] {
                assert!(worn > 1.10 * tint(toe.with_x(x)));
            }
        }
    }
}
