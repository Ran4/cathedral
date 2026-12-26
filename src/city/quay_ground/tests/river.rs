use super::coverage::{carried, contact, cover, distance, expected, length, obstacle, obstruction};
use super::gate::Leaves;
use super::*;
use cathedral_sim::Office;

#[test]
fn from_05_and_06_through_river_to_29_and_back() {
    assert_eq!(nav().node_xz(28), [-353.375, -94.625]);
    assert_eq!(nav().node_xz(29), [-335.875, -93.625]);
    for model in MODELS {
        let s = scene(model, false);
        let terrain = Terrain::new(model).unwrap();
        let hill = |p| terrain.sample(p).unwrap()[0];
        let h = s.gate.bottom_y;
        // An even 0.8 is so near that only the terrain itself can tell.
        let [x, _, z] = s.gate.center().map(f64::from);
        assert_eq!(h, hill([x, z]) as f32);
        close(h.into(), if model == Model::Flat { 0. } else { 0.799961 });
        let dry_y = |p| s.surface.point_on(LAND, p).unwrap().world_y;
        let seam = s.surface.boundary(LAND, 2).unwrap();
        assert_eq!(seam.kind, EdgeKind::Seam);
        assert!(seam.parts.len() > 1);
        for &id in &seam.corners {
            let [x, y, z] = s.surface.vertices()[id as usize];
            assert_eq!([x, y], [-366., h]);
            assert!((-96.625..=-92.625).contains(&z));
        }
        for joint in &seam.parts {
            let a = joint.forward.unwrap();
            let b = joint.reverse.unwrap();
            for (here, there) in [(a, b), (b, a)] {
                let edge = s.surface.edge(here).unwrap();
                assert_eq!((edge.other, edge.link), (Some(there), None));
                assert!(!s.sides.iter().any(|side| side.slot == here));
            }
        }
        // Include the full one-metre drift in Z from 28 towards 29, not just
        // the centre of the first gate leg. The bar hangs over the way.
        let open = Leaves::at(s.gate, Office::HighWick);
        assert!(!open.barred);
        let [a, b] = [-366., -335.875].map(|x| [x, -94.125]);
        let wide = R + 0.5;
        let way = Rect {
            min: a.map(|v| v - wide),
            max: b.map(|v| v + wide),
        };
        let head = f64::from(h) + HEIGHT;
        assert!(!open.meets(way, [h.into(), head + 5.77]));
        assert!(open.meets(way, [h.into(), head + 5.78]));
        for stone in s.stones.iter().filter(|m| m.name != STORE) {
            assert!(contact(a, b, wide, &stone.outline).is_none());
        }
        // Clear of the turning leaves at both ends. An open one reaches as far as any.
        let reach = open.boxes.iter().map(|b| f64::from(b[1].x));
        assert!(reach.fold(f64::MIN, f64::max) + 0.01 < b[0] - R);
        for (n, z, first) in [(5, -85.5, 9.739155), (6, -123.5, 10.525202)] {
            let mut path = s.route(n);
            assert_eq!(
                path,
                [
                    [-419.6_f32 as f64, z],
                    [-419.6_f32 as f64, -104.5],
                    [-402.5, -104.5],
                    [-385.6_f32 as f64, -104.5],
                    [-366., -94.625],
                    [-353.375, -94.625],
                    [-335.875, -93.625]
                ]
            );
            close(length(&path), 105.100663);
            let t = contact(path[0], path[5], R, &footprints()[usize::from(n - 1)]).unwrap();
            close(t * distance(path[0], path[5]), first);
            let k = s.landing(n).keys;
            assert_eq!(
                s.surface.point_on(k.wood, path[0]).unwrap().world_y as f32,
                0.355
            );
            close(dry_y(path[2]), 0.355);
            assert_eq!(dry_y(path[4]) as f32, h);
            assert_eq!(dry_y(path[5]) as f32, h);
            if model == Model::Flat {
                assert_eq!(dry_y(path[3]), 0.);
                assert_eq!(dry_y(path[6]), 0.);
                close(dry_y([-402.25, -104.5]), 0.355);
                close(dry_y([-396.25, -104.5]), 0.1775);
            } else {
                close(hill([-400., -104.5]), 0.355);
                close(hill([-390., -104.5]), 0.372941);
                close(hill(path[3]), 0.423302);
                close(dry_y(path[3]), 0.424530);
                close(dry_y(path[6]), 0.804575);
                assert!(dry_y(path[6]) < hill(path[6]));
            }
            carried(s, k.wood, &path);
            path.reverse();
            carried(s, k.wood, &path);
        }
        assert!(!nav().is_walkable(-419.6, -85.5));
        assert!(!nav().is_walkable(-402.5, -104.5));
        assert!(!nav().is_walkable(-355.51, -94.625));
        assert!(nav().is_walkable(-355.49, -94.625));
        let y29 = dry_y(nav().node_xz(29));
        println!(
            "T7A {model:?} bank={:.7} shed={:.7} gate={:.7} 29={y29:.7}",
            dry_y([-402.5, -104.5]),
            dry_y([-385.6, -104.5]),
            h
        );
    }
}

#[test]
fn a_shut_gate_uses_the_outside_turn_never_node_28() {
    for model in MODELS {
        let s = scene(model, false);
        let h = f64::from(s.gate.bottom_y);
        let [shut, open] = [Office::Watch, Office::HighWick].map(|o| Leaves::at(s.gate, o));
        assert!(shut.barred && !open.barred);
        let [x, dx] = [s.gate.center()[0], s.gate.half_size()[0]].map(f64::from);
        let outer = x - dx;
        close(outer - R + 366., 11.628);
        // The leaves turn away from the street and stay behind the barrier.
        for leaves in [&shut, &open] {
            assert!(leaves.boxes.iter().all(|b| f64::from(b[0].x) > outer));
        }
        assert!(-357.375 + R < outer);
        let [x, z] = nav().node_xz(28);
        assert!(x > outer);
        let body = Rect {
            min: [x - R, z - R],
            max: [x + R, z + R],
        };
        assert!(shut.meets(body, [h, h + HEIGHT]));
        // Room to turn between x -366 and -365, a metre to each side.
        let [a, b] = [-95.125, -94.125].map(|z| [-365.5, z]);
        let floor = cover(&s.surface, &[LAND], a, b, R + 0.5);
        assert!((floor.area - expected(a, b, R + 0.5)).abs() < 1e-8);
        close(floor.hi, h);
        assert!(floor.hi - floor.lo < 0.005);
        for n in [5, 6] {
            let mut path = approach(s.landing(n), n);
            let wood = s.landing(n).keys.wood;
            let turn = *path.last().unwrap();
            let corner = path[path.len() - 2];
            carried(s, wood, &path);
            // The complete semicircle and its square body fit in that room.
            // Check both offset entry legs and the later straight retreat.
            for dz in [-1., 1.] {
                carried(s, wood, &[corner, [turn[0], turn[1] + dz]]);
            }
            path.push([-357.375, -94.625]);
            path.reverse();
            carried(s, wood, &path);
        }
    }
}

/// A complete barrier from one boundary of the clipped district to the
/// other. Checking only x = -353.5 misses the offset in the old curtain.
#[test]
fn no_closed_gate_bypass_across_the_forecourt() {
    let s = scene(Model::City, false);
    let b = s.gate;
    let x = f64::from(b.x);
    let dx = f64::from(b.half_size()[0]);
    let barrier = Rect {
        min: [x - dx, f64::from(b.z[0])],
        max: [x + dx, f64::from(b.z[1])],
    };
    assert_eq!(b.z, [-111., -78.]);
    // By its first corner.
    let rect = |x: f64, z: f64| {
        let mut here = footprints()
            .iter()
            .filter(|p| distance(p[0], [x, z]) < 0.01);
        let p = here.next().unwrap();
        assert!(here.next().is_none(), "two begin at {x} {z}");
        let r = Rect {
            min: p[0],
            max: p[2],
        };
        assert_eq!(r.corners().as_slice(), p.as_slice());
        r
    };
    let chain = [
        rect(-352.741, -146.583),
        rect(-365.5, -136.),
        barrier,
        rect(-365.5, -78.),
        rect(-357.265, -54.710),
    ];
    assert!(chain[0].min[1] < -140. && chain[4].max[1] > -49.);
    for pair in chain.windows(2) {
        for k in 0..2 {
            assert!(
                pair[0].min[k] < pair[1].max[k] + 2. * R
                    && pair[1].min[k] < pair[0].max[k] + 2. * R
            );
        }
    }
    for i in [1, 3] {
        let tower = chain[i];
        let own = |m: &&Stone| m.outline.iter().all(|p| tower.corners().contains(p));
        assert!(TOWERS.contains(&s.stones.iter().find(own).unwrap().name));
        assert!(s.surface.point_on(LAND, [x, tower.min[1] + 1.]).is_none());
    }
    assert!(barrier.covers(nav().node_xz(28)));
}

#[test]
fn both_end_wharves_then_every_deck_edge_have_a_return_without_a_jump() {
    for model in MODELS {
        let s = scene(model, true);
        for n in [1, 11, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
            let wood = s.landing(n).keys.wood;
            let mut path = s.route(n);
            match n {
                1 => close(length(&path), 255.479360),
                11 => close(length(&path), 296.099263),
                _ => {}
            }
            carried(s, wood, &path);
            // Return from 29 and from the outside of a shut gate.
            path.reverse();
            carried(s, wood, &path);
            assert_eq!(path[2], [-366., -94.625]);
            let [x, z] = *path.last().unwrap();
            let rim = [
                [x, z],
                [x - 7., z],
                [x - 7., z - 12.5],
                [x + 7., z - 12.5],
                [x + 7., z + 12.5],
                [x - 7., z + 12.5],
                [x - 7., z],
                [x, z],
            ];
            carried(s, wood, &rim);
            let mut reverse = rim;
            reverse.reverse();
            carried(s, wood, &reverse);
        }
    }
}

/// The level model falls from the wharf to 0 within the leg behind each
/// landing. The buried abutment lies under the high end of that leg. The same
/// box must block again once it comes up through the ground beneath the foot,
/// or stands 5 mm proud of the ground at the low end.
#[test]
fn an_abutment_is_judged_where_the_body_passes_and_a_raised_one_still_blocks() {
    for model in MODELS {
        let s = scene(model, true);
        for landing in s.plan.landings() {
            let LandingKeys { reach, wood, .. } = landing.keys;
            let supports = [wood, LAND];
            let path = approach(landing, reach.decks()[0]);
            let real = s.solid(Part::Abutment(reach));
            let Footprint::Box(own) = &real.footprint else {
                panic!()
            };
            let hull = own.corners();
            close(f64::from(real.top_y), 0.005);
            let [ashore, inland] = [[path[1], path[2]], [path[2], path[3]]];
            let lowest = cover(&s.surface, &supports, inland[0], inland[1], R).lo;
            assert_eq!(lowest < f64::from(real.top_y), model == Model::Flat);
            for [a, b] in [ashore, inland] {
                for leg in [[a, b], [b, a]] {
                    assert!(contact(leg[0], leg[1], R, &hull).is_some());
                    // The ground under the foot is 0.3416 to 0.355 on that
                    // slope, elsewhere at least 0.352. The head is at 2.159.
                    let slope = model == Model::Flat && a == path[2];
                    for (y, wanted) in [
                        ([real.bottom_y, real.top_y], false),
                        ([real.bottom_y, 0.34], false),
                        ([real.bottom_y, 0.345], slope),
                        ([real.bottom_y, 0.356], true),
                        ([2.158, 3.], true),
                        ([2.16, 3.], false),
                    ] {
                        let hit = obstruction(&s.surface, &supports, leg, &hull, y);
                        assert_eq!(hit.is_some(), wanted, "{reach:?} {y:?}: {leg:?} {hit:?}");
                    }
                }
            }
            let foot = Rect {
                min: [-388.3, own.min[1]],
                max: [-388., own.max[1]],
            }
            .corners();
            let y = [real.bottom_y, real.top_y];
            for leg in [inland, [inland[1], inland[0]]] {
                let hit = obstruction(&s.surface, &supports, leg, &foot, y);
                assert_eq!(hit.is_some(), model == Model::Flat, "{reach:?} {hit:?}");
            }
        }
    }

    // The walk itself must notice too, not just the measurement above.
    let mut s = Scene::new(Model::Flat, &[PAIR]);
    let supports = [keys(PAIR).wood, LAND];
    let path = s.route(5);
    let legs = [[path[1], path[2]], [path[2], path[3]], [path[3], path[2]]];
    for leg in legs {
        assert_eq!(obstacle(&s, &supports, leg), None);
    }
    let raised = Part::Abutment(PAIR);
    for item in &mut s.quay.solids {
        if item.part == raised {
            item.top_y = 0.356;
        }
    }
    for leg in legs {
        let found = obstacle(&s, &supports, leg).unwrap();
        assert!(found.starts_with("Abutment(FiveSix)"), "{found}");
    }
}

#[test]
fn two_dry_patches_can_meet_at_a_corner_behind_a_shed() {
    for model in MODELS {
        let p = make(&[PAIR]);
        let surface = street(&p, &Gate::new(model), model, Edit::TwoForecourts).unwrap();
        let sides = p.sides(&surface).unwrap();
        let view = SurfaceView {
            surface: &surface,
            sides: &sides,
        };
        let q = fit(&p, &view).unwrap();
        assert_eq!(q.solids.len(), scene(model, false).quay.solids.len());
        for (n, patches) in [(5, [1, 4, 4]), (6, [1, 1, 1])] {
            for (i, patch) in (0..).zip(patches) {
                let id = border(Border::Shed(n, i));
                let own: Vec<_> = sides.iter().filter(|s| s.boundary == id).collect();
                assert!(!own.is_empty());
                for side in own {
                    let face = &surface.triangles()[side.slot.triangle as usize];
                    assert_eq!((face.support, face.patch), (LAND, patch), "{n} {i}");
                    assert_eq!(Some(side.solid), solid(Part::Shed(n)));
                }
            }
        }
    }
}

#[test]
fn all_six_cuts_use_the_same_finished_endpoints_in_both_directions() {
    for model in MODELS {
        let s = scene(model, true);
        let mesh = &s.surface;
        assert_eq!(mesh.links().len(), 12);
        let zs = [-294.5, -256.5, -180.5, -104.5, -28.5, 47.5];
        assert_eq!(s.plan.landings().len(), zs.len());
        for (landing, z) in s.plan.landings().iter().zip(zs) {
            assert_eq!(landing.cut, [[-402.5, z - 2.], [-402.5, z + 2.]]);
            let k = landing.keys;
            let water = mesh.boundary(k.wood, k.wood_edge).unwrap();
            let land = mesh.boundary(k.land, k.land_edge).unwrap();
            assert!(water.parts.len() >= 3);
            assert_eq!(water.corners.len(), land.corners.len());
            for (&a, &b) in water.corners.iter().zip(land.corners.iter().rev()) {
                let v = mesh.vertices()[a as usize];
                assert_eq!(
                    v.map(f32::to_bits),
                    mesh.vertices()[b as usize].map(f32::to_bits)
                );
                assert_eq!(v[0], -402.5);
                assert_eq!(v[1].to_bits(), 0x3eb5c28f);
            }
            for (a, b) in water.parts.iter().zip(land.parts.iter().rev()) {
                let src = a.reverse.unwrap();
                let dst = b.reverse.unwrap();
                for (slot, link, mate) in [(src, k.ashore, dst), (dst, k.aboard, src)] {
                    let edge = mesh.edge(slot).unwrap();
                    assert_eq!((edge.link, edge.other), (Some(link), Some(mate)));
                }
                assert!(!s.sides.iter().any(|side| [src, dst].contains(&side.slot)));
            }
        }
    }
}
