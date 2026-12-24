//! The table of the terraced city against the ground that it was made for.

use super::*;
use bevy::math::Vec2;
use city::terrain_trial::View;
use std::collections::BTreeSet;

pub(super) fn terraced() -> BTreeMap<String, Place> {
    let floors = column(TERRACED, "floor", FLOORS);
    places(&floors, &column(TERRACED, "landing", LANDINGS))
}

/// The most that a door stands above or below its place in the wall.
pub(super) const TRAVEL_M: f64 = 0.25;
/// Level places, neighbours and the slope across it move a landing by less than this.
pub(super) const REGRADED_M: f64 = 0.10;

/// If the ground changes the houses have to follow, and the doors tell it here.
#[test]
fn every_landing_of_the_terraced_city_lies_on_its_ground() {
    let places = terraced();
    let ids: BTreeSet<&str> = CITY.buildings.iter().map(|b| b.id.as_str()).collect();
    assert!(places.keys().map(String::as_str).eq(ids));

    let street = terraced_ground();
    let terrain = Terrain::new(Profile::City).unwrap();
    let off = |aside: f64| {
        let far = |lot: &&Lot| {
            let [x, z] = lot.before(0., 0.3);
            let at = [x + aside, z];
            let y = terrain.sample(at).unwrap()[0] + street.bank_y(at);
            (places[&lot.building.id].landing_y() - y).abs() > REGRADED_M
        };
        LOTS.iter().filter(far).count()
    };
    assert_eq!(off(0.), 0);
    // Control: on the ground five metres to the side most of them do not.
    assert!(off(5.) > 750);
    for (id, place) in &places {
        assert!(place.landing.abs() <= TRAVEL_M + 1e-6, "{id} {place:?}");
    }
}

/// The floor of the shop at the Tallage was given by hand. Its street door and its goods door
/// have no landing, so the street has to come to them by itself.
#[test]
fn the_shop_at_the_tallage_is_level_with_the_street_at_both_its_doors() {
    let town = View::town(Profile::City, false);
    let floor = terraced()["named_copp_shop"].floor;
    let off = |[x, z]: Xz| {
        let at = Vec2::new(x as f32, z as f32);
        (f64::from(town.ground(at) + town.bank(at)) - floor).abs()
    };
    let goods = NAV.node_xz(NAV.door("named_copp_shop").unwrap().node);
    for door in [[-198.2, 35.], goods] {
        assert!(off(door) < 0.01, "{door:?} {}", off(door));
    }
    // Control: the court behind it lies higher.
    assert!(off([-180.55, 25.]) > 0.2);
}

#[test]
fn a_table_with_a_house_twice_or_without_a_floor_is_refused() {
    let refused =
        |text: &'static str| std::panic::catch_unwind(|| column(text, "floor", FLOORS)).is_err();
    assert!(!refused("house\tfloor\na\t1.5\nb\t32.0\n"));
    for wrong in [
        "house\tfloor\na\t1.5\na\t1.5\n",
        "house\tfloor\na\t\n",
        "house\tfloor\na\t32.5\n",
        "house\tfloor\na\n",
        "house\tA\na\t1.5\n",
    ] {
        assert!(refused(wrong), "{wrong}");
    }
}

/// Two landings can share a level though their houses do not. Read in f32 these two were
/// one step apart, and the street builder refuses that.
#[test]
fn two_landings_that_touch_get_the_very_same_level() {
    let floors = "house\tfloor\nomb_i0310\t13.328465\nomb_i0446\t13.388752\n";
    let landings = "house\tlanding\nomb_i0310\t0.000000\nomb_i0446\t-0.060287\n";
    let floors = column(floors, "floor", FLOORS);
    let places = places(&floors, &column(landings, "landing", LANDINGS));
    let [a, b] = ["omb_i0310", "omb_i0446"].map(|id| places[id].landing_y());
    assert_eq!(a, b);
}
