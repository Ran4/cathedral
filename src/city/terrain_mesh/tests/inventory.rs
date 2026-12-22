use std::collections::BTreeSet;

use super::*;
use crate::city::{
    CUT_FURNITURE, CutProp, add_road_ribbon, building_verticals, cut_margin_profile, plan,
};
use FinishSource as Source;

fn contains(outline: &FinishOutline<'_>, [x, z]: Xz) -> bool {
    let mut inside = false;
    let mut p = *outline.xz.last().unwrap();
    for &q in &outline.xz {
        if (p[1] > z) != (q[1] > z) && x < p[0] + (z - p[1]) * (q[0] - p[0]) / (q[1] - p[1]) {
            inside = !inside;
        }
        p = q;
    }
    inside
}

fn winner<'a>(list: &[FinishOutline<'a>], p: Xz) -> Option<Source<'a>> {
    list.iter().rev().find(|f| contains(f, p)).map(|f| f.source)
}

#[test]
fn the_whole_plan_reuses_the_original_ribbons_discs_and_site_materials() {
    let city = plan::load();
    let list = outlines(&city).unwrap();
    assert_eq!(list, outlines(&city).unwrap());
    assert_eq!(
        list.iter().map(|f| f.source).collect::<BTreeSet<_>>().len(),
        list.len()
    );
    let mut inventory = (0, 0, 0, 0);
    for f in &list {
        assert_ne!(f.xz.first(), f.xz.last());
        match f.source {
            Source::Strip { .. } => inventory.0 += 1,
            Source::Cap { .. } => inventory.1 += 1,
            Source::Site("lanthorn_precinct") => panic!("the church draws its own floor"),
            Source::Site(_) if f.material == Mat::Paving => inventory.2 += 1,
            Source::Site(_) if f.material == Mat::Yard => inventory.3 += 1,
            _ => {}
        }
    }
    assert_eq!(inventory, (166, 215, 8, 14));
    for road in &city.roads {
        let mut old = MeshData::default();
        add_road_ribbon(&mut old, road, 0.024);
        let id = road.id.as_str();
        let count = road.points.len() - 1;
        for segment in 0..count {
            let item = list
                .iter()
                .find(|f| f.source == (Source::Strip { road: id, segment }))
                .unwrap();
            assert_eq!(
                item.material,
                if id == "cut" {
                    Mat::DryCut
                } else {
                    Mat::Cobbles
                }
            );
            for (i, p) in item.xz.iter().enumerate() {
                let [x, y, z] = old.positions[segment * 4 + i];
                assert_eq!(*p, [f64::from(x), f64::from(z)]);
                assert_eq!(y, 0.024);
            }
        }
        for point in 0..road.points.len() {
            let item = list
                .iter()
                .find(|f| f.source == (Source::Cap { road: id, point }))
                .unwrap();
            assert_eq!(item.xz.len(), 12);
            for (i, &p) in item.xz.iter().enumerate() {
                let start = 4 * count + point * 36 + i * 3;
                // The old fan swaps the radial vertices to wind upwards.
                assert!(
                    old.positions[start + 1..start + 3]
                        .iter()
                        .any(|&[x, y, z]| { [f64::from(x), f64::from(z)] == p && y > 0.024 })
                );
            }
        }
    }
    // Real crossings contain more than one raw claim. The rendering pass
    // must see the host's disjoint resolution of these claims.
    for p in [
        [-335.875, -93.625],
        [-290.375, -91.125],
        [-213.375, -87.625],
    ] {
        assert!(list.iter().filter(|f| contains(f, p)).count() >= 2);
    }
    assert_eq!(winner(&list, [-213.375, -87.625]), Some(Source::DryCentre));
    assert_eq!(winner(&list, [-218.34, -87.5]), Some(Source::DryCentre));
    assert!(matches!(
        winner(&list, [-218.36, -87.5]),
        Some(Source::Strip {
            road: "river_cartway",
            ..
        })
    ));
    assert!(winner(&list, [-419.6, -85.5]).is_none());
}

#[test]
fn wagon_strip_reaches_all_five_gaps_but_yields_to_existing_crossings_and_the_forecourt() {
    let city = plan::load();
    let list = outlines(&city).unwrap();
    let wagon = list.iter().find(|f| f.source == Source::Wagon).unwrap();
    let [a, b, c, d] = <[Xz; 4]>::try_from(wagon.xz.as_slice()).unwrap();
    for (p, q) in [(a, d), (b, c)] {
        close((q[0] - p[0]).hypot(q[1] - p[1]), 4., 1e-12);
    }
    let at = |x: f64| [x, 98.5 + (x + 183.) * 6.5 / 249.];
    // Uncovered centreline limits measured independently from the cadastral
    // plan. Probe the transition 10 mm on either side of every crossing.
    let gaps = [
        (-174.563904, -170.066784),
        (-168.419043, -133.917909),
        (-129.873579, -119.096400),
        (-75.422979, -66.414343),
        (-59.503783, 0.125),
    ];
    let mut length = 0.;
    for (start, end) in gaps {
        length += (end - start) * 1_f64.hypot(6.5 / 249.);
        assert_ne!(winner(&list, at(start - 0.01)), Some(Source::Wagon));
        assert_eq!(winner(&list, at(start + 0.01)), Some(Source::Wagon));
        assert_eq!(winner(&list, at((start + end) * 0.5)), Some(Source::Wagon));
        if end < 0. {
            assert_eq!(winner(&list, at(end - 0.01)), Some(Source::Wagon));
            assert_ne!(winner(&list, at(end + 0.01)), Some(Source::Wagon));
        }
    }
    close(length, 118.453, 0.0005);
    assert_eq!(winner(&list, at(-181.)), Some(Source::Site("tallage")));
    for (x, id) in [
        (-169., "needle"),
        (-132., "weigh_north_lane"),
        (-100., "tallage_to_gradine"),
        (-63., "cinder_row"),
    ] {
        assert!(matches!(winner(&list,at(x)),Some(Source::Strip { road,.. }) if road == id));
    }
    assert_eq!(winner(&list, at(-3.51)), Some(Source::Wagon));
    assert_eq!(winner(&list, at(-3.49)), Some(Source::Forecourt));
    for x in [0.125, 1.55] {
        assert_eq!(winner(&list, [x, 80.001]), Some(Source::Forecourt));
        assert_eq!(winner(&list, [x, 104.999]), Some(Source::Forecourt));
        assert_eq!(winner(&list, [x, 105.001]), Some(Source::Site("gradine")));
        assert_eq!(winner(&list, [x, 79.999]), None);
    }
    close(at(0.125)[1] - 80., 23.280371486, 1e-8);
}

#[test]
fn cut_keeps_local_sluice_and_bridge_gaps_and_all_real_stair_and_ramp_ends() {
    let city = plan::load();
    let list = outlines(&city).unwrap();
    let local = |id| building_verticals(city.buildings.iter().find(|b| b.id == id).unwrap());
    assert_eq!(local("named_old_sluice"), (0., 12.5));
    assert_eq!(local("named_tally_bridge").0, 4.25);
    assert_eq!(local("named_chain_bridge").0, 4.25);
    let margin = cut_margin_profile(&city);
    let mut ramps = 0;
    let mut stairs = 0;
    let mut nearest = f64::INFINITY;
    for f in &list {
        match f.source {
            Source::Kerb { .. } => {
                nearest = nearest.min(f.xz[0][1]);
                assert!(f.xz[0][1] > -406.);
            }
            Source::Ramp { fixture } => {
                ramps += 1;
                let (kind, bank, z) = CUT_FURNITURE[fixture];
                assert_eq!(kind, CutProp::KerbBreak);
                let toe = f.xz[0][0] as f32;
                let lip = f.xz[1][0] as f32;
                close(f64::from((lip - toe) * bank.outward()), 1.825, 2e-5);
                close(
                    f64::from(margin.ground_lift((toe + lip) * 0.5, z)),
                    0.125,
                    5e-6,
                );
                assert_eq!(
                    winner(&list, [f64::from((toe + lip) * 0.5), f64::from(z)]),
                    Some(f.source)
                );
            }
            Source::Stair { fixture, part } => {
                stairs += 1;
                let (kind, _, z) = CUT_FURNITURE[fixture];
                assert_eq!(kind, CutProp::WaterStair);
                let x = (f.xz[0][0] + f.xz[1][0]) * 0.5;
                assert_eq!(winner(&list, [x, f64::from(z)]), Some(f.source));
                if part == 0 {
                    close(f64::from(margin.ground_lift(x as f32, z)), 0.4, 1e-6);
                }
            }
            _ => {}
        }
    }
    close(nearest, -405.4, 0.0001);
    assert_eq!((ramps, stairs), (7, 45));
    assert_eq!(winner(&list, [-213.375, 73.625]), Some(Source::DryCentre));
}

#[test]
fn all_flag_lanes_and_ramp_heads_share_one_f32_boundary_per_join() {
    let city = plan::load();
    let list = outlines(&city).unwrap();
    let mut lanes: Vec<_> = list
        .iter()
        .filter_map(|f| matches!(f.source, Source::Margin { .. }).then(|| (f.xz[0][0], f.xz[1][0])))
        .collect();
    lanes.sort_by(|a, b| a.0.total_cmp(&b.0));
    lanes.dedup();
    assert_eq!(lanes.len(), 16);
    for bank in lanes.chunks_exact(8) {
        for pair in bank.windows(2) {
            assert_eq!(pair[0].1, pair[1].0);
        }
    }
    for ramp in list
        .iter()
        .filter(|f| matches!(f.source, Source::Ramp { .. }))
    {
        let head = ramp.xz[1][0];
        assert!(lanes.iter().any(|&(x, _)| x == head));
        assert!(lanes.iter().any(|&(_, x)| x == head));
    }
}

#[test]
fn malformed_sources_are_localised_before_the_host_overlay() {
    let mut city = plan::load();
    let road = city
        .roads
        .iter_mut()
        .find(|r| r.id == "river_cartway")
        .unwrap();
    road.points[1] = road.points[0];
    assert!(matches!(outlines(&city),
        Err(MeshFault::InvalidOutline { source,.. }) if source.contains("river_cartway")));
    let mut city = plan::load();
    city.roads[0].width_m = f32::NAN;
    assert!(matches!(
        outlines(&city),
        Err(MeshFault::InvalidOutline { .. })
    ));
}
