use super::*;

#[test]
fn the_land_keeps_its_edge_and_the_river_its_level() {
    let head = "hus\tA\tB\tkalla\nnamed_lanthorn\t16.4\t19.4\tprov\n";
    let field = Terrain::new(Profile::A).unwrap();
    let town = Heights::read(Profile::A, head);
    let ground = |x: f64, z: f64| sample(town.field, Vec2::new(x as f32, z as f32));
    assert_eq!(town.lift(LANTHORN), 16.4);
    // The church stands on its own level ground, and the mill beyond the wall
    // on that of the nearest limit.
    assert!((ground(0., 0.)[0] - 16.4).abs() < 0.001);
    let edge = field.sample([-33., Z[1]]).unwrap().map(|v| v as f32);
    assert!(edge[0] > 8.);
    assert_eq!(ground(-33., Z[1]), edge);
    assert_eq!(ground(-33., 432.), [edge[0], edge[1], 0.]);
    assert!(ground(X[0], -94.)[0] > 0.);
    assert_eq!(ground(-402.6, -94.), [0.; 3]);
    let flat = Heights::read(Profile::Flat, head);
    assert_eq!(flat.lift(LANTHORN), 0.);
    assert_eq!(sample(flat.field, Vec2::new(100., 100.)), [0.; 3]);
}

#[test]
#[should_panic(expected = "named_missing has no lift")]
fn a_house_without_a_lift_is_never_left_behind_in_silence() {
    Heights::read(Profile::A, "hus\tA\tB\tkalla\n").lift("named_missing");
}

/// The terraces go up to the church at 30 m, and floors near it a little over.
#[test]
fn a_house_can_stand_on_the_highest_terrace() {
    let head = "hus\tA\tB\tkalla\nnamed_lanthorn\t30.0\t31.25\tprov\n";
    for (profile, wanted) in [(Profile::A, 30.), (Profile::B, 31.25)] {
        assert_eq!(Heights::read(profile, head).lift(LANTHORN), wanted);
    }
}

#[test]
#[should_panic(expected = "named_lanthorn\t32.5")]
fn a_lift_above_the_whole_city_is_refused() {
    let head = "hus\tA\tB\tkalla\nnamed_lanthorn\t32.5\t30.0\tprov\n";
    Heights::read(Profile::A, head);
}

#[test]
fn every_building_has_one_lift_and_the_level_city_has_none() {
    for profile in [Profile::Flat, Profile::A, Profile::B, Profile::City] {
        let town = View::town(profile, false);
        let church = town.church();
        assert_eq!(
            church,
            match profile {
                Profile::Flat => 0.,
                Profile::A => 16.4,
                Profile::B => 19.4,
                Profile::City => 30.,
            }
        );
        assert_eq!(town.town_lift("gate_river_1"), town.river.gate.bottom_y);
        assert!((town.ground(Vec2::ZERO) - church).abs() < 0.001);
        let lifts = plan::load()
            .buildings
            .into_iter()
            .map(|b| town.town_lift(&b.id));
        let [low, high] = lifts.fold([f32::INFINITY, f32::NEG_INFINITY], |[low, high], y| {
            [low.min(y), high.max(y)]
        });
        if profile == Profile::Flat {
            assert_eq!([low, high], [0., 0.]);
        } else {
            assert!(low >= 0. && high > 0., "{low} {high}");
        }
    }
}

#[test]
fn the_flags_of_the_cut_rise_from_the_street_and_slope_to_its_openings() {
    let town = View::town(Profile::A, false);
    let mut heights = [0; 3];
    for z in -420..325 {
        let at = Vec2::new(-221., z as f32);
        let bank = town.bank(at);
        heights[match bank {
            0. => 0,
            CUT_STEP_M => 2,
            _ => 1,
        }] += 1;
        assert!((0. ..=CUT_STEP_M).contains(&bank), "{bank} at {at}");
        assert!((town.flags(at) - town.ground(at) - bank + CUT_STEP_M).abs() < 0.00001);
        assert_eq!(town.bank(Vec2::new(-213.5, at.y)), 0.);
    }
    // Squares, slopes and full height.
    assert!(heights.iter().all(|count| *count > 20), "{heights:?}");
}

/// The tables place the houses, and the surface has the landings of the same tables.
/// The yards of the gates belong to the city wall, and the shop at the Tallage to its
/// square.
#[test]
fn the_tables_and_the_one_ground_agree_at_every_street_door() {
    let city = plan::load();
    let edges = city::door_edges();
    for profile in [Profile::A, Profile::B, Profile::City] {
        let town = View::town(profile, false);
        let (mut doors, mut wrong) = (0, Vec::new());
        for building in &city.buildings {
            let id = building.id.as_str();
            let Some(&edge) = edges.get(id) else { continue };
            if id.starts_with("gate_") || id == "named_copp_shop" {
                continue;
            }
            let wanted = town.town_lift(id) + town.town_landing(id).unwrap();
            let (base, eave) = city::building_verticals(building);
            let openings = city::plan_facade_openings(building, Some(edge), base, eave);
            let ring = &building.polygon;
            let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]].map(Vec2::from_array);
            let along = (b - a).normalize();
            let outward = -along.perp() * plan::signed_area(ring).signum();
            for door in &openings[edge] {
                if door.kind == city::OpeningKind::Door {
                    let step = a + along * door.along + outward * 0.3;
                    let y = town.ground(step) + town.bank(step);
                    if (y - wanted).abs() > 0.001 {
                        wrong.push(format!("{id} step {y} not {wanted}"));
                    }
                    doors += 1;
                }
            }
        }
        eprintln!("M2_DOORS {profile:?} doors={doors} wrong={}", wrong.len());
        assert!(doors > 1_000, "{doors}");
        assert!(wrong.is_empty(), "{profile:?} {wrong:#?}");
    }
}

/// Beside the Cut the street, the kerb and the bank, on the stairs their treads, and
/// nothing where nobody can stand.
#[test]
fn a_foot_has_an_answer_wherever_it_can_stand() {
    use cathedral_sim::terrain::{shoulders, stairs, walls};
    let town = View::town(Profile::City, false);
    let at = |p: [f64; 2]| Vec2::from_array(p.map(|v| v as f32));
    let near = |found: Option<f32>, wanted: f32, what: &str| {
        let found = found.unwrap_or_else(|| panic!("nothing to stand on: {what}"));
        assert!((found - wanted).abs() < 0.01, "{what}: {found} {wanted}");
    };

    let mut steps = 0;
    for (number, stair) in stairs().iter().enumerate() {
        for share in [0.03, 0.41, 0.77, 0.96] {
            let [left, right] = stair.reach(share);
            let p = stair.place(stair.length() * share, (left + right) * 0.5);
            // A foot this near a riser can be a hair to the other side of it in f32.
            if (stair.tread(p) - stair.tread([p[0] + 1e-4, p[1] + 1e-4])).abs() < 0.01 {
                near(
                    town.height(at(p)),
                    stair.tread(p) as f32,
                    &format!("stair {number}"),
                );
                steps += 1;
            }
        }
    }
    assert!(steps > 3 * stairs().len(), "{steps}");
    for (number, row) in shoulders().iter().enumerate() {
        let middle = row.outline.iter().map(|&p| at(p)).sum::<Vec2>() * 0.25;
        let top = row.height(middle.to_array().map(f64::from)) as f32;
        near(town.height(middle), top, &format!("row {number}"));
    }
    // The street in the narrow joint between a high flight and its landing is 3 m lower.
    for flight in stairs().windows(2).filter(|pair| pair[1].steps == 0) {
        let joint = at(flight[0].head).midpoint(at(flight[1].foot));
        let top = flight[1].at(0.0, 0.0) as f32;
        near(town.height(joint), top, &format!("a joint at {joint}"));
    }

    let street = Vec2::new(-212., 200.);
    near(town.height(street), town.ground(street), "the cartway");
    let kerb = Vec2::new(-208.5, 200.);
    near(
        town.height(kerb),
        town.terrain(kerb)[0] + CUT_STEP_M,
        "a kerbstone",
    );
    let bank = Vec2::new(-204.5, 200.);
    near(
        town.height(bank),
        town.ground(bank) + CUT_STEP_M,
        "the bank",
    );
    near(town.height(Vec2::new(3., -20.)), 30., "the church");

    // In the middle of the longest walls, in a house and in the river.
    let mut parts: Vec<_> = walls().iter().flat_map(|wall| wall.windows(2)).collect();
    let long = |part: &[[f64; 2]]| at(part[0]).distance(at(part[1]));
    parts.sort_by(|a, b| long(b).total_cmp(&long(a)));
    for part in &parts[..40] {
        let middle = at(part[0]).midpoint(at(part[1]));
        assert_eq!(town.height(middle), None, "a wall at {middle}");
    }
    let house = plan::load()
        .buildings
        .into_iter()
        .find(|b| b.id == "omb_f0137");
    let middle = city::polygon_center(&house.unwrap().polygon);
    assert_eq!(town.height(middle), None, "a house at {middle}");
    assert_eq!(town.height(Vec2::new(-410., 0.)), None, "the river");
}

/// Whoever has no view stands as high as the view says, but on the stairs and the stones
/// beside them.
#[test]
fn the_feet_are_at_the_height_of_the_view() {
    use cathedral_sim::terrain::stone;
    let town = View::town(Profile::City, false);
    let (feet, church) = (town.feet(), town.church());
    // The whole city, and along the stone of the kerb of the Cut, which is narrow.
    let city = (-133..112).flat_map(|x| (-160..115).map(move |z| [x, z].map(|v| v as f32 * 3.)));
    let kerb = (-440..320).map(|z| [-208.5, z as f32]);
    let (mut nave, mut stones) = (0, 0);
    for at in city.chain(kerb).map(Vec2::from_array) {
        let p = at.to_array().map(f64::from);
        if stone(p).is_some() {
            continue;
        }
        let Some(height) = town.height(at) else {
            continue;
        };
        assert_eq!(feet(at), height, "{at}");
        if town.land().street(at).is_none() {
            let inside = in_the_church(at);
            assert!(!inside || height == church, "{at} {height} {church}");
            nave += usize::from(inside);
            stones += usize::from(!inside);
        }
    }
    assert!(nave > 500 && stones > 100, "{nave} {stones}");
}
