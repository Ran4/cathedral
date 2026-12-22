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
