use super::coverage::{contact, cover, expected};
use super::*;

pub(super) fn hatch() -> Opening {
    Opening {
        platform: Platform::Arm(PAIR),
        boundary: 7000,
        bounds: Rect {
            min: [-410.50, -104.55],
            max: [-410.40, -104.45],
        },
    }
}

#[test]
fn the_river_is_neither_a_patch_nor_the_absence_of_a_patch() {
    let s = scene(Model::City, true);
    let water = s.quay.water;
    assert_eq!(
        water.bounds,
        Rect {
            min: [-483., -521.5],
            max: [-402.5, 455.]
        }
    );
    for p in water.bounds.corners() {
        assert_eq!(water.at(p), Some(0.025));
    }
    for p in [
        [-483.01, -100.],
        [-402.499, -100.],
        [-420., 455.01],
        [-420., -521.51],
        [f64::NAN, 0.],
    ] {
        assert!(water.at(p).is_none());
    }
    // Several distinct pieces of open water, including both sides of the
    // elbow.
    for p in [
        [-410.6, -101.5],
        [-410.6, -107.5],
        [-419.6, -290.75],
        [-442., -94.625],
        [-450., 425.],
        [-450., -510.],
    ] {
        assert_eq!(water.at(p), Some(0.025));
        for support in s.plan.landings().iter().map(|l| l.keys.wood).chain([LAND]) {
            assert!(
                s.surface.point_on(support, p).is_none(),
                "{p:?} {support:?}"
            );
        }
    }
    // The middle of the deck and the last 2 m in front of the shed.
    for deck in [[-419.6, -85.5], [-410.6, -85.5]] {
        assert_eq!(water.at(deck), Some(0.025));
        let y = s.surface.point_on(keys(PAIR).wood, deck).unwrap().world_y;
        close(y - water.world_y, 0.330);
        assert_eq!(y as f32, 0.355);
        assert!(s.surface.point_on(LAND, deck).is_none());
    }
    let back = [-383., -85.5];
    assert!(water.at(back).is_none() && s.surface.point_on(LAND, back).is_some());
}

#[test]
fn an_actual_hole_is_open_in_both_surfaces_and_in_the_side_volumes() {
    let hole = hatch();
    let s = Scene::new(Model::City, &[PAIR], &[hole]);
    let at = [-410.60, -104.5];
    let wet = [-410.45, -104.5];
    let wood = keys(PAIR).wood;
    assert_eq!(s.quay.water.at(wet), Some(0.025));
    assert!(s.surface.point_on(wood, wet).is_none());
    assert!(s.surface.point_on(LAND, wet).is_none());
    assert_eq!(
        s.surface.boundary(wood, hole.boundary).unwrap().kind,
        EdgeKind::Hole
    );
    assert!(
        s.sides
            .iter()
            .filter(|e| e.boundary == hole.boundary)
            .count()
            >= 4
    );
    let r = Rect {
        min: at.map(|v| v - R),
        max: at.map(|v| v + R),
    };
    for p in r.corners().into_iter().chain([at]) {
        assert!(s.surface.point_on(wood, p).is_some());
    }
    let missing = hole.bounds.rounded().area();
    let c = cover(&s.surface, &[wood], at, at, R);
    assert!((expected(at, at, R) - c.area - missing).abs() < 1e-10);
    for mesh in [&s.quay.batches.timber, &s.quay.batches.dark_wood] {
        for t in mesh
            .indices
            .chunks_exact(3)
            .take(s.quay.stats.top_triangles)
        {
            let hull = [0, 1, 2].map(|i| {
                let [x, _, z] = mesh.positions[t[i] as usize];
                [f64::from(x), f64::from(z)]
            });
            assert!(contact(wet, wet, 0., &hull).is_none());
        }
    }
    for solid in &s.quay.solids {
        let hull: Vec<_> = solid
            .footprint
            .outline()
            .map(|p| p.map(f64::from))
            .collect();
        assert!(contact(wet, wet, 0., &hull).is_none(), "{:?}", solid.part);
    }
    let old = scene(Model::City, false).quay.stats;
    close(old.wood_m2 - s.quay.stats.wood_m2, missing);
    close(s.quay.stats.rim_m - old.rim_m, 0.4);
    assert_eq!(s.quay.stats.solid_count, old.solid_count + 3);
}

#[test]
fn the_f32_foot_can_touch_land_and_wood_or_overhang_by_one_bit() {
    let s = scene(Model::City, false);
    let k = keys(PAIR);
    let half = 0.35_f32 + 0.002;
    let x = -402.5_f32;
    assert_eq!((x + half) - x, 0.35198975);
    for (bits, borne) in [(0xc2cdb438, false), (0xc2cdb439, true), (0xc2cdb43a, true)] {
        let z = f32::from_bits(bits);
        let edge = f64::from(z + half);
        assert!(s.surface.point_on(k.wood, [-408., f64::from(z)]).is_some());
        assert_eq!(s.surface.point_on(k.wood, [-408., edge]).is_some(), borne);
    }
    for (bits, lands) in [(0xc3c96d0d, true), (0xc3c96d0e, true), (0xc3c96d0f, false)] {
        let v = f32::from_bits(bits);
        let p = [f64::from(v + half), -104.5];
        assert_eq!(s.surface.point_on(LAND, p).is_some(), lands);
        assert!(s.surface.point_on(k.wood, [f64::from(v), p[1]]).is_some());
    }
    let mid = [f64::from(x), -104.5];
    let r = f64::from((x + half) - x);
    for support in [k.wood, k.land] {
        close(cover(&s.surface, &[support], mid, mid, r).area, 2. * r * r);
    }
}

fn first_slab(s: &Scene, platform: Platform) -> &Solid {
    s.quay
        .solids
        .iter()
        .find(|solid| matches!(solid.part,Part::Slab(p,_) if p==platform))
        .unwrap()
}

#[test]
fn a_clear_jump_is_allowed_but_a_short_one_meets_the_side_or_the_water() {
    let s = scene(Model::City, true);
    let ten = keys(Reach::NineTen).wood;
    let eleven = keys(Reach::Eleven).wood;
    let slab10 = first_slab(s, Platform::Deck(10));
    let slab11 = first_slab(s, Platform::Cross(Reach::Eleven));
    let (Footprint::Box(a), Footprint::Box(b)) = (&slab10.footprint, &slab11.footprint) else {
        panic!()
    };
    assert_eq!(a.min[1] - b.max[1], 3.5);
    assert!(
        !s.surface
            .links()
            .iter()
            .any(|l| l.from == ten && l.to == eleven || l.from == eleven && l.to == ten)
    );
    // Continuous, level-to-level witnesses for the ordinary jump. The
    // host still has to exercise its fixed steps, skin and air control.
    let g = 22_f64;
    let rise = 7_f64;
    let same = 2. * rise / g;
    let wet = (rise + (rise * rise + 2. * g * 0.330).sqrt()) / g;
    for (start, dir, dest, target) in [(-288.5, -1., eleven, slab11), (-293., 1., ten, slab10)] {
        let at = |d: f64| [-419.6, start + dir * d];
        let hull: Vec<_> = target
            .footprint
            .outline()
            .map(|p| p.map(f64::from))
            .collect();
        let d = contact(at(0.), at(6.), R, &hull).unwrap() * 6.;
        close(d, 3.648);
        let t = d / 5.5;
        let foot = f64::from(target.top_y) + rise * t - g * t * t / 2.;
        close(foot, 0.158671);
        assert!(foot > f64::from(target.bottom_y) && foot < f64::from(target.top_y));
        assert!(t < wet && d / 5. > wet);
        let miss = at(5. * wet);
        assert_eq!(s.quay.water.at(miss), Some(0.025));
        assert_eq!(
            cover(&s.surface, &[ten, eleven, LAND], miss, miss, R).area,
            0.
        );
        let toe = at(6. * same);
        let area = cover(&s.surface, &[dest], toe, toe, R).area;
        assert!(area > 0. && area < 4. * R * R);
        let full = at(8. * same);
        close(cover(&s.surface, &[dest], full, full, R).area, 4. * R * R);
        close(8. * same - d - 2. * R, 0.738909);
        for solid in &s.quay.solids {
            if solid.top_y <= target.top_y {
                continue;
            }
            let hull: Vec<_> = solid
                .footprint
                .outline()
                .map(|p| p.map(f64::from))
                .collect();
            assert!(
                contact(at(0.), full, R, &hull).is_none(),
                "{:?}",
                solid.part
            );
        }
    }
}

#[test]
fn a_missed_step_meets_the_slab_beams_and_piles_from_below() {
    let s = scene(Model::City, false);
    let slab = first_slab(s, Platform::Deck(5));
    let water = f64::from(s.quay.water.at([-415.6, -85.5]).unwrap());
    close(f64::from(slab.bottom_y), 0.005);
    close(water - f64::from(slab.bottom_y), 0.020);
    let touches = |xz: Xz, centre: f64| -> Vec<Part> {
        s.quay
            .solids
            .iter()
            .filter(|v| {
                if centre + HEIGHT / 2. <= v.bottom_y as f64
                    || centre - HEIGHT / 2. >= v.top_y as f64
                {
                    return false;
                }
                let hull: Vec<_> = v.footprint.outline().map(|p| p.map(f64::from)).collect();
                contact(xz, xz, R, &hull).is_some()
            })
            .map(|v| v.part)
            .collect()
    };
    let p = [-415.6, -85.5];
    assert!(touches(p, -0.900).is_empty());
    assert_eq!(touches(p, -0.894), [slab.part]);
    assert!(touches([-415.6, -82.92], -0.900).contains(&Part::Beam(Platform::Deck(5), 3)));
    assert!(touches([-427.15, -82.92], -1.3).contains(&Part::Pile(Platform::Deck(5), 3, 0)));
}

/// Before the wharves were ground, a level floor lay under the whole river,
/// so the 2 m slot in front of each shed could not be fallen into.
#[test]
fn every_deck_carries_the_body_to_the_wall_of_its_shed() {
    let s = scene(Model::City, true);
    for reach in Reach::ALL {
        let supports = [keys(reach).wood, LAND];
        for &n in reach.decks() {
            let Footprint::Box(shed) = &s.solid(Part::Shed(n)).footprint else {
                panic!()
            };
            let hull = shed.corners();
            for side in [-13., 0., 13.] {
                let from = [DECK_X, deck_z(n) + side];
                let to = [DECK_X + 12., from[1]];
                let d = 12. * contact(from, to, R, &hull).unwrap();
                close(d, 9.648);
                let wall = [DECK_X + d, from[1]];
                let c = cover(&s.surface, &supports, from, wall, R);
                assert!((c.area - expected(from, wall, R)).abs() < 1e-8, "{n} {c:?}");
                assert_eq!((c.lo as f32, c.hi as f32), (0.355, 0.355));
            }
            // Past the end of the deck the river is still open.
            let from = [-411.24, deck_z(n) + 13.9];
            let to = [-410.6, from[1]];
            assert!(contact(from, to, R, &hull).is_none());
            assert_eq!(cover(&s.surface, &supports, from, to, R).area, 0.);
            assert_eq!(s.quay.water.at(to), Some(0.025));
        }
    }
}
