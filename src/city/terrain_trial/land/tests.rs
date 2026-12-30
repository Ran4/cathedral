use super::*;
use cathedral_sim::terrain::walls;
use std::{f64::consts::PI, time::Instant};

mod sums;

/// The finer table finds the very triangle that the surface does, or none where it has none.
#[test]
fn the_street_is_found_by_the_metre_as_by_the_surface() {
    let town = View::town(Profile::City, false);
    let land = town.land();
    let steps = |lo: f32, hi: f32| (0..((hi - lo + 20.) / 1.7) as i32).map(move |i| (i, lo - 10.));
    let xs = steps(GROUND_MIN_X, GROUND_MAX_X);
    let points = xs.flat_map(|(i, x)| {
        let zs = steps(GROUND_MIN_Z, GROUND_MAX_Z);
        zs.map(move |(j, z)| [x + i as f32 * 1.7, z + j as f32 * 1.7].map(f64::from))
    });
    let points: Vec<Point> = points.collect();

    let start = Instant::now();
    let was = points
        .iter()
        .map(|&p| Some(land.surface.point_on(ROAD, p)?.triangle));
    let was: Vec<Option<u32>> = was.collect();
    let (was_took, start) = (start.elapsed(), Instant::now());
    let now = points.iter().map(|&p| {
        let mut near = land.metres.at(p).iter().copied();
        near.find(|&id| land.surface.hit_on(id, p).is_some())
    });
    let now: Vec<Option<u32>> = now.collect();
    let now_took = start.elapsed();

    let found = was.iter().flatten().count();
    let most = land.metres.first.windows(2).map(|w| w[1] - w[0]).max();
    println!(
        "M2_METRES points={} found={found} was={was_took:?} now={now_took:?} ids={} most={most:?}",
        points.len(),
        land.metres.ids.len()
    );
    assert!(found > 50_000 && found < points.len(), "{found}");
    assert_eq!(was, now);
}

#[test]
fn draped_paving_keeps_its_plan_and_lies_on_the_one_ground() {
    let area = |data: &MeshData| {
        let corner = |i: u32| {
            let [x, _, z] = data.positions[i as usize].map(f64::from);
            [x, z]
        };
        let all = data.indices.chunks_exact(3);
        all.map(|t| turn([corner(t[0]), corner(t[1]), corner(t[2])]).abs() * 0.5)
            .sum::<f64>()
    };
    let city = plan::load();
    let mut roads = MeshData::default();
    for road in &city::paving::laid(&city.roads) {
        city::add_road_ribbon(&mut roads, road, 0.024);
    }
    let mut plans = Vec::new();
    for profile in [Profile::Flat, Profile::City] {
        let town = View::town(profile, false);
        let land = town.land();
        let mut laid = roads.clone();
        town.drape(&mut laid, 4.);

        // The paving rises with the bank of the Cut, below its stone. In front
        // of a water stair that is in the cartway itself.
        let (mut worst, mut proud, mut rising) = (0_f32, f32::MIN, 0.);
        for triangle in laid.indices.chunks_exact(3) {
            let corners = [triangle[0], triangle[1], triangle[2]]
                .map(|i| Vec3::from_array(laid.positions[i as usize]));
            let middle = (corners[0] + corners[1] + corners[2]) / 3.;
            let over = middle.y - 0.024 - town.ground(middle.xz());
            let away = (middle.x - CUT_CENTRE_X).abs();
            if away < 12. && (0.001..=city::CUT_STEP_M).contains(&over) {
                let bank = town.bank(middle.xz());
                let clear = if bank < 0.06 { 0. } else { 0.03 };
                proud = proud.max(over - bank + clear);
                if away < CUT_KERB_OFFSET_M {
                    rising += turn(corners.map(|p| [p.x, p.z].map(f64::from))).abs() * 0.5;
                }
            } else {
                worst = worst.max(over.abs());
            }
        }

        // Without its bank a level city is level, beside the ramps too.
        if profile == Profile::Flat {
            // What is not on the surface itself lies below the houses or
            // outside the walls. The ground of a monument may be sunk.
            let soil = town.soil(-0.035, 9.).positions;
            let hidden = &soil[land.surface.vertices().len()..];
            let lowest = hidden.iter().map(|p| p[1]).fold(0., f32::min);
            assert!(!hidden.is_empty());
            assert!(lowest > -0.036, "light comes in below the walls: {lowest}");
            let level = |p: Point| {
                let at = Vec2::new(p[0] as f32, p[1] as f32);
                Some(f64::from(town.terrain(at)[0]))
            };
            for (id, face) in (0..).zip(land.surface.triangles()) {
                if face.support != ROAD {
                    continue;
                }
                for (p, y) in land.corners(id).into_iter().zip(land.street_corners(id)) {
                    let wanted = streets(profile).street_y(level, p).unwrap();
                    assert!((y - wanted).abs() < 0.001, "{y} not {wanted} at {p:?}");
                }
            }
        }

        // Everything that is paved today and not below a house or a kerbstone.
        let (mut paved, mut missing) = (0, Vec::new());
        for road in &city::paving::laid(&city.roads) {
            for pair in road.points.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(Vec2::from_array);
                let at = a.lerp(b, 0.37);
                if !land.covers(at) {
                    continue;
                }
                paved += 1;
                let covered = laid.indices.chunks_exact(3).any(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| {
                        let [x, _, z] = laid.positions[i as usize].map(f64::from);
                        [x, z]
                    });
                    let p = at.to_array().map(f64::from);
                    let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
                    let edge = 0.0001;
                    sides.iter().all(|s| *s > -edge) || sides.iter().all(|s| *s < edge)
                });
                if !covered {
                    missing.push(at);
                }
            }
        }

        let soil = town.soil(-0.035, 9.);
        let highest = soil.positions.iter().map(|p| p[1]).fold(0., f32::max);
        eprintln!(
            "M2_DRAPE {profile:?} triangles={} area={:.3} of {:.3} worst={worst} proud={proud} rising={rising:.2} points={paved} soil={} top={highest}",
            laid.indices.len() / 3,
            area(&laid),
            area(&roads),
            soil.indices.len() / 3
        );
        assert!(missing.is_empty() && paved > 100, "{paved} {missing:?}");
        assert!(worst < 0.001, "{worst}");
        assert!(proud < 0., "{proud} m too close to the stone of the Cut");
        assert!(rising > 1. && rising < 150., "{rising} m2");
        // Only short banks beside the walls and the stairs are steeper than that.
        let upright = soil.normals.iter().filter(|n| n[1] > 0.98).count();
        assert!(upright * 10 > soil.normals.len() * 9, "{upright}");
        assert!(soil.normals.iter().all(|n| n[1] > 0.));
        plans.push(area(&laid));
    }
    // The heights do not change the plan. What is gone is under the walls and the stairs.
    let left = plans[1] / plans[0];
    assert!((0.95..0.99).contains(&left), "{plans:?}");
}

/// Is there stone at a place of the plan? Right on the joint of two triangles there is, but
/// not beyond their corners.
fn paved(layer: &MeshData, p: Point) -> bool {
    const EDGE: f64 = 0.0001;
    triangles(layer).into_iter().any(|[a, b, c]| {
        let near = (0..2).all(|k| {
            let [low, high] = [a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k])];
            low - EDGE < p[k] && p[k] < high + EDGE
        });
        let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
        near && (sides.iter().all(|s| *s > -EDGE) || sides.iter().all(|s| *s < EDGE))
    })
}

/// Nobody sees in under the edge of the paving, and no street or court of the level city
/// goes on where a terrace wall has cut it off.
#[test]
fn the_edge_of_the_paving_goes_down_into_the_soil() {
    let town = View::town(Profile::City, false);
    let city = plan::load();
    let [mut cobbles, mut cut, mut flags, mut yards] = std::array::from_fn(|_| MeshData::default());
    for road in &city::paving::laid(&city.roads) {
        let layer = match road.tier.as_str() {
            "cut" => &mut cut,
            _ => &mut cobbles,
        };
        city::add_road_ribbon(layer, road, 0.024);
    }
    let court = city.sites.iter().find(|site| site.id == "seraph_court");
    city::add_polygon_surface(&mut flags, &court.unwrap().polygon, 0.012, 4.);
    // Where Cinder Row, Needle, West Approach and the court of the Seraph go on, and where
    // they did.
    let streets = [
        ("Cinder Row", [-83.8, 171.4], [-55., 197.6]),
        ("Needle", [-96.87, 181.66], [-70., 204.3]),
        ("West Approach", [-3.9, 190.], [0.7, 155.2]),
    ];
    let court = ("the court of the Seraph", [70.5, 191.5], [70., 200.]);
    let places = |cobbles: &MeshData, flags: &MeshData| {
        let streets = streets.map(|place| (place, cobbles)).into_iter();
        let all = streets.chain([(court, flags)]);
        all.map(|((name, stays, goes), layer)| (name, paved(layer, stays), paved(layer, goes)))
            .collect::<Vec<_>>()
    };
    let before = places(&cobbles, &flags);
    assert!(before.iter().all(|(_, _, goes)| *goes), "{before:?}");
    town.trim_roads(&mut cobbles, &mut cut);
    town.lay_sites(&mut flags, &mut yards);
    let after = places(&cobbles, &flags);
    eprintln!("M2_PAVED (place, still there, still where it led nowhere): {after:?}");
    assert!(
        after.iter().all(|(_, stays, goes)| *stays && !goes),
        "{after:?}"
    );

    let soil = town.soil(-0.035, 9.);
    let soil = highest(&soil);
    let (mut feet, mut proud) = (0, 0);
    for p in cobbles.positions.iter().copied().map(Vec3::from_array) {
        // On the bank of the Cut the cobbles themselves lie nearer to the soil.
        let over = p.y - soil(p.xz());
        if over < 0.05 && (p.x - CUT_CENTRE_X).abs() > 14. {
            feet += 1;
            proud += usize::from(over > 0.);
        }
    }
    eprintln!(
        "M2_HEM triangles={} feet={feet} proud={proud}",
        cobbles.indices.len() / 3
    );
    // Only where the ground falls by a third right there.
    assert!(feet > 5_000 && proud * 50 < feet, "{proud} of {feet}");
}

/// The same in the level city, which has no view.
#[test]
fn the_edge_of_the_level_paving_goes_down_into_the_soil() {
    const SOIL_M: f32 = -0.035;
    let feet = |data: &MeshData| {
        let feet = data.positions.iter().filter(|p| p[1] < SOIL_M);
        feet.copied().collect::<Vec<_>>()
    };
    let mut court = MeshData::default();
    let ring = [[0., 0.], [4., 0.], [4., 3.], [0., 3.]];
    city::add_polygon_surface(&mut court, &ring, 0.012, 4.);
    hem_level(&mut court);
    // Two triangles, two more along each of the four sides, a hand out from it, and one in
    // every corner between them.
    assert_eq!(court.indices.len(), 3 * (2 + 4 * 2 + 4));
    let out = |x: f32, z: f32| (x - x.clamp(0., 4.)).abs().max((z - z.clamp(0., 3.)).abs());
    let around = feet(&court);
    assert_eq!(around.len(), 4 * 3 + 4 * 2);
    assert!(
        around
            .iter()
            .all(|&[x, _, z]| (out(x, z) - 0.1).abs() < 1e-5)
    );
    // The pattern goes twice as fast over that edge as over the court.
    for (&[x, y, z], &uv) in court.positions.iter().zip(&court.uvs) {
        if y < SOIL_M {
            let at = Vec2::new(x, z);
            let edge = at.clamp(Vec2::ZERO, Vec2::new(4., 3.));
            let pattern = Vec2::from_array(uv) * city::FLOOR_TEXTURE_SPAN_METERS;
            assert!(pattern.distance(edge + (at - edge) * 2.) < 1e-4, "{at}");
        }
    }

    // All round the end of a street, which has twelve corners, there is no crack.
    let mut end = MeshData::default();
    let (middle, radius) = (Vec2::new(10., 20.), 3.);
    city::add_disc_surface(&mut end, middle, radius, 0.024, 12);
    let bare = |end: &MeshData| {
        let ways = (0..360).map(|i| f64::from(i).to_radians());
        let places = ways.map(|way| {
            // So far out a side of twelve is, and a little farther.
            let from_middle = way.rem_euclid(PI / 6.) - PI / 12.;
            let side = f64::from(radius) * (PI / 12.).cos() / from_middle.cos();
            let far = side + 0.05;
            [
                f64::from(middle.x) + way.cos() * far,
                f64::from(middle.y) + way.sin() * far,
            ]
        });
        places.filter(|&p| !paved(end, p)).count()
    };
    assert_eq!(bare(&end), 360);
    hem_level(&mut end);
    assert_eq!(bare(&end), 0);

    let mut cobbles = MeshData::default();
    let streets = city::paving::laid(&plan::load().roads);
    for road in streets.iter().filter(|road| road.tier != "cut") {
        city::add_road_ribbon(&mut cobbles, road, 0.024);
    }
    let level = cobbles.indices.len();
    assert!(feet(&cobbles).is_empty());
    hem_level(&mut cobbles);
    let added = (cobbles.indices.len() - level) / 3;
    eprintln!("M2_LEVEL_HEM triangles={} added={added}", level / 3);
    assert!(added > 2_000, "{added}");
    // Three feet for the two triangles of a side, and two for that of a corner.
    assert!(feet(&cobbles).len() > added, "{added}");
}

/// Whoever comes from the Gradine walks on stone up to the west doors, in both cities.
#[test]
fn the_paving_goes_on_to_the_front_of_the_church() {
    let city = plan::load();
    let square = city.sites.iter().find(|site| site.id == "gradine").unwrap();
    let covers = |[x0, x1, z0, z1]: [f32; 4], [x, z]: [f32; 2]| {
        (x0..x1).contains(&x) && (z0..z1).contains(&z)
    };
    // The doorstep of the church lies there. Its stone is part of the west front.
    const STEP: [f32; 4] = [-43.0, 43.0, 81.0, 84.6];
    let mut bare = 0;
    for i in 0..200 {
        for k in 0..60 {
            let at = [-49.75 + 0.5 * i as f32, 81.1 + 0.5 * k as f32];
            let stones = city::paving::FORECOURT.into_iter();
            let stones = stones.filter(|&rect| covers(rect, at));
            let stones =
                stones.count() + usize::from(city::point_in_polygon(at.into(), &square.polygon));
            // Two at one height would tear each other apart in the picture.
            assert!(stones < 2, "{stones} at {at:?}");
            bare += usize::from(stones == 0 && !covers(STEP, at) && at[1] < 105.0);
            let built = city
                .buildings
                .iter()
                .find(|house| stones == 1 && city::point_in_polygon(at.into(), &house.polygon));
            assert!(
                built.is_none(),
                "{:?} at {at:?}",
                built.map(|house| &house.id)
            );
        }
    }
    assert_eq!(bare, 0);
}

/// The walls of the level city end at its ground, so there must be soil below
/// every corner of a house. On a hill they go deeper into the ground, and there
/// the soil may still pass a corner by. This finds the places where it does.
#[test]
fn the_level_city_has_soil_below_every_corner_of_a_house() {
    const INSIDE_M: f32 = 0.05;
    let city = plan::load();
    let [level, hill] = [Profile::Flat, Profile::City].map(|profile| {
        let mut near: HashMap<[i32; 2], Vec<[Point; 3]>> = HashMap::new();
        for triangle in triangles(&View::town(profile, false).soil(-0.035, 9.)) {
            for cell in cells(&triangle) {
                near.entry(cell).or_default().push(triangle);
            }
        }
        let on_soil = |p: Point| {
            let here = near.get(&p.map(|v| (v / CELL_M).floor() as i32));
            here.into_iter().flatten().any(|&[a, b, c]| {
                let area = turn([a, b, c]);
                let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
                area != 0. && sides.iter().all(|side| side * area >= 0.)
            })
        };
        let (mut asked, mut bare) = (0, Vec::new());
        for house in &city.buildings {
            let corners = &house.polygon;
            for (i, &corner) in corners.iter().enumerate() {
                let corner = Vec2::from_array(corner);
                let [before, after] = [i + corners.len() - 1, i + 1]
                    .map(|k| Vec2::from_array(corners[k % corners.len()]) - corner);
                let inward = before.normalize_or_zero() + after.normalize_or_zero();
                let at = corner + inward.normalize_or_zero() * INSIDE_M;
                // The other way is out where the wall turns back.
                if city::point_in_polygon(at, corners) {
                    asked += 1;
                    if !on_soil(at.to_array().map(f64::from)) {
                        bare.push((house.id.as_str(), at));
                    }
                }
            }
        }
        eprintln!("M2_CORNERS {profile:?} asked={asked} bare={}", bare.len());
        assert!(asked > 4_000, "{asked}");
        bare
    });
    assert!(level.is_empty(), "the sky shines in below {level:?}");
    assert!(hill.len() > 200, "{}", hill.len());
}

/// Two stones at one height tear each other apart in the picture, and which of
/// them wins can change with every build.
#[test]
fn two_pavings_never_share_their_ground() {
    const STEP_M: f64 = 0.5;
    /// The points of a grid that lie in a layer, this far inside its triangles.
    fn within(layer: &MeshData, margin: f64) -> HashSet<[i32; 2]> {
        let mut found = HashSet::new();
        for triangle in triangles(layer) {
            let area = turn(triangle);
            if area == 0. {
                continue;
            }
            let ends = |k: usize| {
                let all = triangle.map(|p| p[k] / STEP_M);
                let low = all.into_iter().fold(f64::INFINITY, f64::min);
                let high = all.into_iter().fold(f64::NEG_INFINITY, f64::max);
                low.floor() as i32..=high.ceil() as i32
            };
            for i in ends(0) {
                for j in ends(1) {
                    let p = [i, j].map(|n| (f64::from(n) + 0.137) * STEP_M);
                    let inside = (0..3).all(|k| {
                        let (a, b) = (triangle[k], triangle[(k + 1) % 3]);
                        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
                        turn([a, b, p]) * area.signum() > margin * length
                    });
                    if inside {
                        found.insert([i, j]);
                    }
                }
            }
        }
        found
    }

    let city = plan::load();
    let span = city::FLOOR_TEXTURE_SPAN_METERS;
    let (mut squares, mut yards) = (MeshData::default(), MeshData::default());
    let (mut cobbles, mut cut) = (MeshData::default(), MeshData::default());
    for site in city.sites.iter().filter(|s| s.id != "lanthorn_precinct") {
        let layer = match site.kind.as_str() {
            "square" | "monument" | "precinct" => &mut squares,
            _ => &mut yards,
        };
        city::add_polygon_surface(layer, &site.polygon, 0.012, span);
    }
    for road in &city::paving::laid(&city.roads) {
        let layer = if road.tier == "cut" {
            &mut cut
        } else {
            &mut cobbles
        };
        city::add_road_ribbon(layer, road, 0.024);
    }
    let shared =
        |a: &MeshData, b: &MeshData| within(a, 0.001).intersection(&within(b, 0.001)).count();
    // The same question finds the fault in the layers as they are today.
    let before = [shared(&squares, &yards), shared(&cobbles, &cut)];
    assert!(before[0] > 4_000 && before[1] > 2_500, "{before:?}");
    let sites = &within(&squares, 0.001) | &within(&yards, 0.001);
    let roads = &within(&cobbles, 0.001) | &within(&cut, 0.001);
    // The level city keeps them as they are, but one lies over the other. A drop of water
    // lies four millimetres over both.
    let [mut streets, mut sand] = [&cobbles, &cut].map(MeshData::clone);
    level_roads(&mut streets, &mut sand);
    let [low, high] = [&streets, &sand].map(|layer| {
        let heights = layer.positions.iter().map(|p| p[1]);
        heights.fold(f32::MIN, f32::max)
    });
    assert!((0.001..0.003).contains(&(high - low)), "{low} {high}");
    // The sand beside a laid kerb, where the flags are.
    let beside = |cut: &MeshData| {
        let points = within(cut, 0.001).into_iter();
        let points = points.map(|p| p.map(|n| (f64::from(n) + 0.137) * STEP_M));
        let beside = points.filter(|[x, z]| {
            let mut laid = city::CUT_LAID_REACHES.into_iter();
            (x - f64::from(CUT_CENTRE_X)).abs() > f64::from(CUT_KERB_OFFSET_M)
                && laid.any(|(from, to)| (f64::from(from)..f64::from(to)).contains(z))
        });
        beside.count()
    };
    let sandy = beside(&cut);

    trim(&mut squares, &yards, span);
    let banks = part_roads(&mut cobbles, &mut cut, span);
    let after = [
        shared(&squares, &yards),
        shared(&cobbles, &cut),
        shared(&cobbles, &banks),
        shared(&cut, &banks),
    ];
    let sandy = [sandy, beside(&cut)];
    eprintln!("M2_LAYERS points before={before:?} after={after:?} sand beside a kerb={sandy:?}");
    assert_eq!(after, [0; 4]);
    assert!(sandy[0] > 20_000 && sandy[1] == 0, "{sandy:?}");
    let boards = frames(span);
    assert_eq!(shared(&banks, &boards) + shared(&cut, &boards), 0);
    // Every paved place is still paved, or has a cellar hatch.
    let left = |a: &MeshData, b: &MeshData| &within(a, -0.001) | &within(b, -0.001);
    assert_eq!(sites.difference(&left(&squares, &yards)).count(), 0);
    let streets = &left(&cobbles, &cut) | &left(&banks, &boards);
    assert_eq!(roads.difference(&streets).count(), 0);

    // Below the River Cartway, round the end of the Cut and on Maren's Green.
    let paved = |layer: &MeshData, at: Point| {
        within(layer, 0.).contains(&at.map(|v| (v / STEP_M).round() as i32))
    };
    assert!(paved(&cobbles, [-221., -87.5]) && !paved(&cut, [-221., -87.5]));
    assert!(paved(&cut, [-213.5, -87.5]) && !paved(&cobbles, [-213.5, -87.5]));
    assert!(paved(&cobbles, [-213.5, 327.]) && !paved(&cut, [-213.5, 327.]));
    assert!(paved(&banks, [-220., -92.5]) && !paved(&cut, [-220., -92.5]));
    assert!(paved(&cut, [-206., -240.]) && !paved(&banks, [-206., -240.]));
    assert!(paved(&yards, [-186., -243.5]) && !paved(&squares, [-186., -243.5]));
}

/// The height of the soil at a point of the plan, where it can lie in layers.
fn highest(soil: &MeshData) -> impl Fn(Vec2) -> f32 {
    let mut near: HashMap<[i32; 2], Vec<[Vec3; 3]>> = HashMap::new();
    for t in soil.indices.chunks_exact(3) {
        let corners = [t[0], t[1], t[2]].map(|i| Vec3::from_array(soil.positions[i as usize]));
        for cell in cells(&corners.map(|p| [p.x, p.z].map(f64::from))) {
            near.entry(cell).or_default().push(corners);
        }
    }
    move |at| {
        let p = at.to_array().map(f64::from);
        let here = near.get(&p.map(|v| (v / CELL_M).floor() as i32));
        let tops = here.into_iter().flatten().filter_map(|t| {
            let plan = t.map(|p| [p.x, p.z].map(f64::from));
            let [a, b, c] = plan;
            let area = turn(plan);
            let sides = [turn([a, b, p]), turn([b, c, p]), turn([c, a, p])];
            let within = area != 0. && sides.iter().all(|side| side * area >= 0.);
            within.then(|| height(plan, t.map(|p| f64::from(p.y)), p) as f32)
        });
        tops.fold(f32::MIN, f32::max)
    }
}

/// Two metres of soil can reach from the upper street of a terrace wall to the
/// lower. If it slopes between them, a bank of earth lies in front of the wall.
#[test]
fn no_soil_comes_out_in_front_of_a_terrace_wall() {
    const SOIL_M: f32 = -0.035;
    let town = View::town(Profile::City, false);
    let land = town.land();
    let soil = town.soil(SOIL_M, 9.);
    let highest = highest(&soil);
    let (mut asked, mut whole, mut proud) = (0, Vec::new(), Vec::new());
    for way in walls().iter().flat_map(|wall| wall.windows(2)) {
        let [from, to] = [way[0], way[1]].map(|p| Vec2::from_array(p.map(|v| v as f32)));
        let along = (to - from).normalize();
        // The lower ground is on the left.
        let out = Vec2::new(along.y, -along.x);
        let steps = ((to - from).length() * 2.) as usize;
        for step in 1..steps {
            let foot = from + along * step as f32 * 0.5;
            if land.covers(foot) {
                whole.push(foot);
            }
            for away in [0.3, 0.6, 1., 1.5, 2., 2.7] {
                let at = foot + out * away;
                let street = land.surface.point_on(ROAD, at.to_array().map(f64::from));
                let Some(street) = street else { continue };
                asked += 1;
                let over = highest(at) - street.world_y as f32;
                if over > SOIL_M + 0.001 {
                    proud.push((at, over));
                }
            }
        }
    }
    proud.sort_by(|a, b| b.1.total_cmp(&a.1));
    eprintln!(
        "M2_FRONTS asked={asked} whole={} proud={}",
        whole.len(),
        proud.len()
    );
    assert!(asked > 30_000, "{asked}");
    assert!(
        whole.is_empty(),
        "the ground goes on through a wall: {whole:?}"
    );
    proud.truncate(20);
    assert!(
        proud.is_empty(),
        "the highest soil before a wall: {proud:?}"
    );

    // The church has one floor, and the ground below it is not as level.
    let (church, mut inside) = (town.church(), 0);
    let plan = plan::load();
    let house = plan.buildings.iter().find(|b| b.id == "named_lanthorn");
    let ring = &house.expect("the Lanthorn").polygon;
    for x in -140..140 {
        for z in -220..170 {
            let at = Vec2::new(x as f32, z as f32) * 0.5 + 0.1;
            if city::point_in_polygon(at, ring) && !land.covers(at) {
                inside += 1;
                let top = highest(at);
                assert!(
                    top < church,
                    "soil at {top} on the floor of the church, {at}"
                );
            }
        }
    }
    assert!(inside > 10_000, "{inside}");
}
