use super::*;
use crate::city::{self, building_verticals, jetty_bands, plan};
use layout::{GALLERY, MID, WATCH};

fn nearly(a: f32, b: f32) {
    assert!((a - b).abs() < 0.0001, "{a} ≠ {b}");
}

fn nav() -> cathedral_sim::NavData {
    cathedral_sim::NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    )
    .expect("committed street map")
}

#[test]
fn the_three_reservations_follow_the_parcels_and_leave_the_actual_doors_free() {
    let plan = plan::load();
    let nav = nav();
    let mut found = 0;
    for house in &plan.buildings {
        for (i, p) in house.polygon.iter().enumerate() {
            let Some((s0, s1)) = reserved_edge(&house.id, i) else {
                continue;
            };
            let edge = Vec2::from_array(house.polygon[(i + 1) % house.polygon.len()])
                - Vec2::from_array(*p);
            nearly(edge.length(), s1);
            let door = nav.door(&house.id).expect("a street door");
            assert_ne!(door.edge, i);
            let (wall, start, street, node) = match house.id.as_str() {
                WORKSHOP => (1, 0., 3, 3820),
                SHOP => (1, 1.70, 2, 2566),
                TOWER => (2, 13.70, 0, 656),
                _ => panic!("unexpected reservation on {}", house.id),
            };
            assert_eq!((i, s0, door.edge, door.node), (wall, start, street, node));
            found += 1;
        }
    }
    assert_eq!(found, 3);
    assert_eq!(reserved_edge(SHOP, 0), None);
    assert_eq!(reserved_edge(SHOP, 10), None);
}

#[test]
fn the_low_shop_eave_clears_the_gallery_laterally_even_at_the_bridge_corner() {
    let plan = plan::load();
    let shop = plan.buildings.iter().find(|h| h.id == SHOP).unwrap();
    let (base, eave) = building_verticals(shop);
    let bands = jetty_bands(shop, base, eave).expect("jettied shop");
    let last = bands.last().unwrap();
    nearly(last.bottom, 6.30);
    nearly(last.offset, 0.68);
    let a = Vec2::from_array(shop.polygon[1]);
    let along = (Vec2::from_array(shop.polygon[2]) - a).normalize();
    let outward = -along.perp();
    let at = |s: f32, d: f32| (a + along * s + outward * d).to_array();
    let mut roof = city::MeshData::default();
    city::add_building_roof(
        &mut roof,
        &mut city::MeshData::default(),
        &last.polygon,
        eave,
    );
    let low = roof
        .positions
        .iter()
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    assert!((6.31..6.33).contains(&low));
    let out = last.offset + city::EAVES_OVERHANG;
    let d = GRADINE[3]
        .plan
        .corners()
        .map(|p| (p - a).dot(outward))
        .into_iter()
        .fold(f32::INFINITY, f32::min);
    assert!((0.58..0.60).contains(&(d - out)));
    let eaves = |depth| [at(-1., 0.), at(10.6, 0.), at(10.6, depth), at(-1., depth)];
    assert!(!intersects_clearance(&eaves(out), low, 10.));
    assert!(intersects_clearance(&eaves(out + 0.25), low, 10.));
    assert!(!intersects_clearance(&eaves(out + 0.25), 6.50, 10.));
    // Keep the existing yard landing around the adjacent corner, too.
    let origin = Vec2::from_array(shop.polygon[0]);
    let dir = (a - origin).normalize();
    let yard = |s: f32, d: f32| (origin + dir * s - dir.perp() * d).to_array();
    assert!(!intersects_clearance(
        &[
            yard(4.58, 0.13),
            yard(6.42, 0.13),
            yard(6.42, 1.57),
            yard(4.58, 1.57)
        ],
        3.095,
        3.205
    ));
}

#[test]
fn clearance_follows_the_rake_the_skew_and_the_body_through_a_turn() {
    let check = |x, z, y| {
        let p = Strip::rect(x - 0.01, x + 0.01, z - 0.01, z + 0.01);
        intersects_clearance(&p.corners().map(|q| q.to_array()), y, y)
    };
    assert!(check(40.50, -163.50, 3.85)); // former obstruction
    assert!(check(41.40, -175.86, 11.06));
    assert!(!check(41.40, -175.86, 11.07));
    assert!(!check(41.90, -176.40, 9.)); // window return
    assert!(check(33.20, -171.00, 2.95)); // underneath the outer flight
    assert!(!check(33.20, -171.00, 4.0));
    assert!(check(33.20, -171.00, 7.0));
    assert!(!check(33.20, -171.00, 10.)); // high above the same tread
    assert!(check(-19.60, 157.70, 5.90));
    assert!(check(-31., 161., 6.49));
    assert!(!check(-31., 161., 6.51));
    assert!(!check(-26., 163.10, 5.));
    assert!(!check(-36., 159., 5.));
    assert!(check(-10. + 0.34, 155.50, 1.40)); // shoulder
    assert!(!check(-10. + 0.40, 155.50, 1.40));
    // Crossing edges, no vertex in the other polygon. Both windings.
    let mut cross = [[-53., 160.], [-1., 160.], [-1., 160.1], [-53., 160.1]];
    assert!(intersects_clearance(&cross, 5., 6.));
    cross.reverse();
    assert!(intersects_clearance(&cross, 5., 6.));
    assert!(!intersects_clearance(&[], 0., 9.));
}

#[test]
fn the_rain_finds_each_deck_the_old_boards_the_light_slot_and_the_open_square() {
    use CoverMaterial::{Stone, Timber};
    for (x, z, top, kind) in [
        (37.5, -170., 3.24, Timber),
        (37.5, -167., MID, Timber),
        (37.5, -175.8, WATCH, Stone),
        (41.4, -175.86, WATCH, Stone),
        (40.5, -163.50, 2.765, Stone),
        (37.5, -163.5, 4.50, Stone),
        (-41., 159.5, 3.06, Timber),
        (-31., 161., GALLERY, Timber),
        (-18., 155., GALLERY, Stone),
    ] {
        let (height, material) = rain_surface(x, z).expect("under a real surface");
        nearly(height, top);
        assert_eq!(material, kind);
    }
    for (x, z) in [
        (28.8, -170.),
        (38.82, -170.),
        (41.87, -176.40),
        (33., -164.),
        (-36., 159.),
        (-31., 159.),
        (-31., 165.),
        (-7.5, 155.50),
        (f32::NAN, 0.),
    ] {
        assert_eq!(rain_surface(x, z), None, "{x} / {z}");
    }
    for run in Run::BELL.into_iter().chain(Run::GRADINE) {
        for tread in run.treads() {
            let p = tread.plan.corners();
            let centre = (p[0] + p[2]) * 0.5;
            let (height, material) = rain_surface(centre.x, centre.y).unwrap();
            nearly(height, tread.y);
            assert_eq!(material, tread.material);
        }
    }
}
