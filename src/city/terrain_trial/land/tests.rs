use super::*;
use crate::city::street_ground::Stairs;
use cathedral_sim::{
    street_surface::StreetInput,
    terrain::{Terrain, walls},
};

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
    for road in &city.roads {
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
        for road in &city.roads {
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
    for road in &city.roads {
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

    trim(&mut squares, &yards, span);
    part_roads(&mut cobbles, &mut cut, span);
    let after = [shared(&squares, &yards), shared(&cobbles, &cut)];
    eprintln!("M2_LAYERS points before={before:?} after={after:?}");
    assert_eq!(after, [0; 2]);
    // Every paved place is still paved.
    let left = |a: &MeshData, b: &MeshData| &within(a, -0.001) | &within(b, -0.001);
    assert_eq!(sites.difference(&left(&squares, &yards)).count(), 0);
    assert_eq!(roads.difference(&left(&cobbles, &cut)).count(), 0);

    // Below the River Cartway, round the end of the Cut and on Maren's Green.
    let paved = |layer: &MeshData, at: Point| {
        within(layer, 0.).contains(&at.map(|v| (v / STEP_M).round() as i32))
    };
    assert!(paved(&cobbles, [-221., -87.5]) && !paved(&cut, [-221., -87.5]));
    assert!(paved(&cut, [-213.5, -87.5]) && !paved(&cobbles, [-213.5, -87.5]));
    assert!(paved(&cobbles, [-213.5, 327.]) && !paved(&cut, [-213.5, 327.]));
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

/// The trial steps are drawn where the soil has been left out. What is filled
/// in below houses and walls must not come through them or the level yard.
#[test]
fn the_soil_stays_below_the_trial_steps() {
    // The street, a rectangle round its steps, and more than half a riser. So
    // far can the slope that stands for the steps lie above their stone.
    soil_below_steps(Stairs::WestApproach, [[-17., 206.], [-4., 225.]], 0.08);
}

/// The same for three flights in one street, each with a number of its own.
#[test]
fn the_soil_stays_below_every_flight_up_to_the_bell() {
    soil_below_steps(Stairs::EastCut, [[-138., -154.], [-110., -138.]], 0.09);
}

fn soil_below_steps(which: Stairs, reach: [[f32; 2]; 2], tread_m: f32) {
    const STEPS: SupportId = SupportId(28);
    const SOIL_M: f32 = -0.035;
    const GRID_M: f32 = 0.25;
    let [lo, hi] = reach.map(Vec2::from_array);
    let counts = ((hi - lo) / GRID_M).as_uvec2();
    let ramps = std::array::from_fn(|i| SupportId(900 + i as u32));
    let ground = StreetGround::with_steps(&plan::load(), ROAD, ramps, &[], which, STEPS).unwrap();
    for profile in [Profile::A, Profile::B] {
        let field = Terrain::new(profile).unwrap();
        let surface = ground.build(|p| field.sample(p), &StreetInput::default());
        let land = Land::of(surface.unwrap(), &ground);
        let land: &'static Land = Box::leak(Box::new(land));
        assert_eq!(land.steps, Some(STEPS));
        let town = View::town(profile, false).on(land);
        let soil = town.soil(SOIL_M, 9.);
        let highest = highest(&soil);
        let (mut stone, mut street) = (0, 0);
        let mut flights = HashSet::new();
        for i in 0..counts.x {
            for j in 0..counts.y {
                let at = lo + Vec2::new(i as f32 + 0.37, j as f32 + 0.41) * GRID_M;
                let Some(y) = land.street(at) else { continue };
                let over = highest(at) - y;
                if land.covers(at) {
                    street += 1;
                    assert!((over - SOIL_M).abs() < 0.001, "{profile:?} {over} at {at}");
                } else {
                    stone += 1;
                    assert!(over < -tread_m, "{which:?} {profile:?} {over} at {at}");
                    let hit = land.surface.point_on(STEPS, at.to_array().map(f64::from));
                    let face = hit.map(|hit| hit.triangle as usize);
                    flights.extend(face.map(|id| land.surface.triangles()[id].patch));
                }
            }
        }
        eprintln!("M2_STEPS {which:?} {profile:?} stone={stone} street={street}");
        assert!(stone > 200 && street > 1_000, "{stone} {street}");
        assert_eq!(flights.len(), ground.flights().len());
    }
}
