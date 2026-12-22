//! The river beyond both ends of the plan. Nothing here is walked on, so the
//! drawn triangles themselves are measured.
use super::*;
use crate::city::MeshData;
use crate::city::quay_ground::outland::{COURSES, build, is_river_country};
use bevy::math::{Vec2, Vec3};
use std::collections::BTreeMap;

fn faces(mesh: &MeshData) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    mesh.indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize])))
}

/// Twice the plan area, with the sign of an upward face.
fn plan_area([a, b, c]: [Vec3; 3]) -> f64 {
    let [u, v] = [b - a, c - a].map(|v| v.as_dvec3());
    u.z * v.x - u.x * v.z
}

#[test]
fn the_river_goes_on_from_its_bed_and_fills_its_country_once() {
    let [earth, _] = build();
    let mut area = 0.;
    let mut steepest = 0_f64;
    for face in faces(&earth) {
        let twice = plan_area(face);
        if twice == 0. {
            continue; // The lips stand upright.
        }
        assert!(twice > 0., "{face:?}");
        area += twice / 2.;
        let centre = (face[0] + face[1] + face[2]) / 3.;
        let below = Vec2::new(centre.x, centre.z);
        assert!(is_river_country(below), "{centre}");
        let n = (face[1] - face[0]).cross(face[2] - face[0]).as_dvec3();
        steepest = steepest.max(n.x.hypot(n.z) / n.y);
        for p in face {
            let z = f64::from(p.z);
            if COURSES.iter().any(|c| c.end == z) && f64::from(p.x) >= bed::FIELD.min[0] {
                assert_eq!(p.y, bed::height([f64::from(p.x), z])[0] as f32, "{p}");
            }
        }
    }
    eprintln!("T7A outland area={area} steepest={steepest}");
    // Two ends, 10,000 m along the river and 10,094.5 m from the bank.
    assert!((area - 2. * 10_000. * 10_094.5).abs() < 5., "{area}");
    assert!(steepest < 0.16, "{steepest}");
}

#[test]
fn the_water_beyond_keeps_its_level_between_two_higher_banks() {
    let [earth, water] = build();
    let key = |p: Vec3| [p.x, p.z].map(f32::to_bits);
    let banks: BTreeMap<_, _> = faces(&earth)
        .flatten()
        .filter(|p| p.y > 0.3)
        .map(|p| (key(p), p.y))
        .collect();
    assert!(!water.is_empty());
    for face in faces(&water) {
        assert!(plan_area(face) > 0.);
        for p in face {
            assert_eq!(p.y, WaterRef::SERLE.world_y as f32);
            assert!(banks.contains_key(&key(p)), "{p}");
        }
    }
}

/// A look straight along the river meets land while it is still clear.
#[test]
fn a_bend_closes_the_view_before_the_haze() {
    let breadth = BANK_X - WaterRef::SERLE.bounds.min[0];
    for course in &COURSES {
        assert_eq!(course.bend(0.), [0., 0.]);
        let [aside, _] = course.bend(300.);
        assert!(aside > breadth, "{} {aside}", course.end);
    }
}

#[test]
fn the_land_leaves_out_only_the_country_of_the_river() {
    for (x, z, river) in [
        (-450., 460., true),
        (-450., -530., true),
        (-10_400., 10_400., true),
        (-450., 450., false), // The bed inside the plan.
        (-450., -520., false),
        (-402.5, 460., false),
        (-390., 460., false),
        (-600., 100., false),
        (-450., 10_500., false),
        (-10_500., 460., false),
    ] {
        assert_eq!(is_river_country(Vec2::new(x, z)), river, "{x} {z}");
    }
}
