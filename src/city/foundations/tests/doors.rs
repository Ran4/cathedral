//! One house at a time: its walls, its street door and the landing outside it.

use super::{geometry::*, *};
use bevy::math::Vec2;
use city::{
    OpeningKind,
    home_doors::{Builder, tests::threshold},
};

/// The same house with a street along every wall and nobody across the lane.
fn alone(lot: &Lot<'static>) -> Lot<'static> {
    let whole = |edge: usize| vec![(edge as u32, lot.wall(edge))];
    Lot {
        walls: (0..lot.walls.len()).map(whole).collect(),
        facing: Vec::new(),
        ..lot.clone()
    }
}

/// How far out the landing goes, and the middle of the stop.
fn ahead(lot: &Lot, landing: &Landing) -> [f64; 2] {
    let from = |p: Xz| dot(lot.out(), sub(p, lot.before(0., 0.)));
    [from(landing.outline[2]), from(lot.stop)]
}

/// Can whoever stands at the stop stand on the landing with both feet?
fn carries(lot: &Lot, landing: &Landing) -> bool {
    let person = body(lot.stop);
    let on_it = area(&clip(&landing.outline, &person)).abs();
    (on_it - area(&person).abs()).abs() < 1e-9
}

/// The bridges and the malt house stand over the street, the shop at the Tallage on the rooms
/// under it. The Lanthorn and the towers of the Wool Gate have no street door.
#[test]
fn every_house_with_a_door_in_its_wall_has_a_lot() {
    let mut without: Vec<&str> = CITY.buildings.iter().map(|b| b.id.as_str()).collect();
    without.retain(|id| LOTS.iter().all(|lot| lot.building.id != *id));
    without.sort_unstable();
    let expected = [
        "gate_wool_1",
        "gate_wool_2",
        "named_chain_bridge",
        "named_copp_shop",
        "named_eel_bridge",
        "named_lanthorn",
        "named_malt_house",
        "named_tally_bridge",
    ];
    assert_eq!(without, expected);
    assert_eq!((LOTS.len(), HOUSES.len()), (1_100, 1_093));
}

#[test]
fn the_walls_go_from_corner_to_corner_and_have_the_stations_of_the_door() {
    let places = table::terraced();
    let mut turned = Vec::new();
    for lot in LOTS.iter().map(alone) {
        let id = lot.building.id.as_str();
        let ring = &lot.building.polygon;
        let place = places[id];
        let seat = lot.seat(place).unwrap();
        assert_eq!(seat.landing.world_y, place.floor + place.landing, "{id}");
        assert_eq!(seat.walls.len(), ring.len(), "{id}");
        for (edge, line) in seat.walls.iter().enumerate() {
            let [a, b] = [edge, (edge + 1) % ring.len()].map(|i| ring[i].map(f64::from));
            assert_eq!(line.boundary, edge as u32, "{id}");
            assert_eq!([line.xz[0], line.xz[line.xz.len() - 1]], [a, b], "{id}");
            if edge != lot.door.edge {
                assert_eq!(line.xz.len(), 2, "{id}");
                continue;
            }
            // From the middle out: the jambs, the stone and the landing, which can be as
            // wide as the stone.
            let inner = &line.xz[1..line.xz.len() - 1];
            assert!(matches!(inner.len(), 4 | 6), "{id} {}", inner.len());
            let across = |p: Xz| len(sub(p, lot.before(0., 0.)));
            let (left, right) = inner.split_at(inner.len() / 2);
            let half: Vec<f64> = right.iter().map(|&p| across(p)).collect();
            for (p, &half) in left.iter().rev().zip(&half) {
                close(across(*p), half, 1e-9);
            }
            close(half[0], 0.675, 1e-6);
            close(half[1], 0.725, 1e-6);
            assert_eq!(seat.landing.outline[0], inner[0], "{id}");
            assert_eq!(seat.landing.outline[1], inner[inner.len() - 1], "{id}");
        }

        // The landing is in the street, with the whole stone and all of whoever stands there.
        let inside = |ahead: f64| {
            let p = lot.before(0., ahead).map(|v| v as f32);
            city::point_in_polygon(Vec2::from_array(p), ring)
        };
        assert!(inside(-0.2) && !inside(0.2), "{id}");
        assert!(ahead(&lot, &seat.landing)[0] >= 0.38, "{id}");
        assert!(carries(&lot, &seat.landing), "{id}");
        if city::plan::signed_area(ring) < 0. {
            turned.push(id.to_owned());
        }
    }
    // One of them is drawn the other way round.
    assert_eq!(turned, ["named_saint_marens"]);
}

/// A door that swings stands in the middle of its landing, and looks out over it.
#[test]
fn every_moving_leaf_stands_on_its_landing() {
    let margin = city::cut_margin_profile(&CITY);
    let mut homes = Builder::new(Some(&NAV));
    let places = table::terraced();
    let (mut leaves, mut raised) = (0, 0);
    for lot in LOTS.iter() {
        let building = lot.building;
        let (base, eave) = city::building_verticals(building);
        let mut cuts = city::plan_facade_openings(building, Some(lot.door.edge), base, eave);
        homes.mark(building, &mut cuts, &margin);
        let mut wall = cuts[lot.door.edge].iter();
        if !wall.any(|cut| cut.kind == OpeningKind::HomeDoor) {
            continue;
        }
        let leaf = threshold(NAV.door(&building.id).unwrap().node);
        let landing = lot.landing(places[&building.id]).unwrap();
        let middle = lerp(landing.outline[0], landing.outline[1], 0.5);
        close(middle[0], leaf.sill.x.into(), 1e-4);
        close(middle[1], leaf.sill.z.into(), 1e-4);
        let out = lot.out();
        close(out[0], leaf.out.x.into(), 3e-7);
        close(out[1], leaf.out.z.into(), 3e-7);
        leaves += 1;
        // In the level city some of them stand on the raised paving of the Cut.
        raised += usize::from(leaf.sill.y - 0.095 > 0.1);
    }
    assert_eq!((leaves, raised), (988, 18));
}

#[test]
fn a_landing_ends_at_the_house_across_the_lane_but_keeps_its_stone_and_stop() {
    let place = table::terraced()["omb_f0082"];
    let house = alone(lot("omb_f0082"));
    let whole = house.landing(place).unwrap();
    let [far, stop] = ahead(&house, &whole);
    assert!(stop > 0.6 && far > stop + 0.3, "{far} {stop}");
    // A house this far from the wall, and as wide as the street.
    let across = |z: f64| {
        let corners = [[-3., z], [3., z], [3., z + 3.], [-3., z + 3.]];
        corners.map(|[x, z]| house.before(x, z)).to_vec()
    };
    let with = |ring: Vec<Xz>| {
        let facing = vec![ring];
        let house = Lot {
            facing,
            ..house.clone()
        };
        house.landing(place)
    };

    let near = (stop + far) * 0.5;
    let cut = with(across(near)).unwrap();
    assert_eq!(cut.outline[..2], whole.outline[..2]);
    assert_eq!((cut.outline.len(), cut.world_y), (4, whole.world_y));
    for &p in &cut.outline[2..] {
        close(dot(house.out(), sub(p, house.before(0., 0.))), near, 1e-9);
    }
    let mut turned = across(near);
    turned.reverse();
    let turned = with(turned).unwrap();
    assert_eq!(turned.outline.len(), 4);
    for (&p, &q) in turned.outline.iter().zip(&cut.outline) {
        close(len(sub(p, q)), 0., 1e-9);
    }
    // A second look finds nothing more to take.
    let twice = Lot {
        facing: vec![across(near); 2],
        ..house.clone()
    };
    assert_eq!(twice.landing(place).unwrap(), cut);

    // A slanting wall takes only a corner, 0.3 m along both sides.
    let half = len(sub(whole.outline[1], whole.outline[0])) * 0.5;
    let slanting = [
        [half - 1.3, far + 1.],
        [half + 0.7, far - 1.],
        [half + 2.7, far + 1.],
        [half + 0.7, far + 3.],
    ];
    let cut = with(slanting.map(|[x, z]| house.before(x, z)).to_vec()).unwrap();
    assert_eq!(
        (cut.outline.len(), &cut.outline[..2]),
        (5, &whole.outline[..2])
    );
    let lost = area(&whole.outline).abs() - area(&cut.outline).abs();
    close(lost, 0.045, 1e-9);

    // Touching it or standing farther away changes nothing.
    for z in [far, far + 0.3] {
        assert_eq!(with(across(z)).unwrap(), whole);
    }
    // Control: a house over the stop leaves no landing to stand on.
    assert_eq!(with(across(stop - 0.1)), Err(Fault::Obstructed));
}

/// No stop is so far aside today, but the bake of the navigation may put one there.
#[test]
fn a_landing_widens_for_a_stop_beside_the_door() {
    let mut house = alone(lot("omb_f0082"));
    let place = table::terraced()["omb_f0082"];
    let narrow = house.landing(place).unwrap();
    house.stop = house.before(0.45, 0.8);
    assert!(!carries(&house, &narrow));
    let seat = house.seat(place).unwrap();
    assert!(carries(&house, &seat.landing));
    // Two corners, two jambs, the two ends of the stone and those of the landing.
    assert_eq!(seat.walls[house.door.edge].xz.len(), 8);
}

#[test]
fn a_landing_that_the_door_or_the_wall_has_no_room_for_is_refused() {
    let house = alone(lot("omb_f0082"));
    let floor = table::terraced()["omb_f0082"].floor;
    let landing = |rise: f64| house.landing(Place::new(floor, rise)).map(|l| l.world_y);
    // The leaf follows the landing down as far as this, and no step farther.
    assert_eq!(landing(-0.25), Ok(floor - 0.25));
    assert_eq!(landing(-0.250_002), Err(Fault::DoorTravel));
    assert_eq!(landing(0.25), Ok(floor + 0.25));

    let place = Place::new(floor, 0.);
    let mut at_the_corner = house.clone();
    at_the_corner.door.along = 0.5;
    at_the_corner.stop = at_the_corner.before(0., 0.8);
    assert_eq!(at_the_corner.landing(place), Err(Fault::NoRoom));
    let mut in_the_wall = house.clone();
    in_the_wall.stop = house.before(0., 0.3);
    assert_eq!(in_the_wall.landing(place), Err(Fault::NoRoom));
}

/// Another house or a terrace wall can cover part of a wall, but never of the doorway.
#[test]
fn a_partly_hidden_wall_keeps_its_stations_and_never_hides_its_door() {
    let house = alone(lot("omb_f0082"));
    let place = table::terraced()["omb_f0082"];
    let whole = house.seat(place).unwrap();
    let front = house.door.edge;
    let side = (front + 1) % house.walls.len();
    let with = |edge: usize, stretches: Vec<Stretch>| {
        let mut house = house.clone();
        house.walls[edge] = stretches;
        house.seat(place)
    };
    let part = |edge: usize, from: f64, to: f64| {
        let [a, b] = house.wall(edge);
        [lerp(a, b, from), lerp(a, b, to)]
    };

    // The middle of the wall beside it is in another house.
    let shown = [(70, part(side, 0., 0.25)), (71, part(side, 0.75, 1.))];
    let seat = with(side, shown.to_vec()).unwrap();
    let parts: Vec<_> = seat.walls.iter().filter(|w| w.boundary >= 70).collect();
    assert_eq!(parts.len(), 2);
    for (line, (id, ends)) in parts.into_iter().zip(shown) {
        assert_eq!((line.boundary, &line.xz[..]), (id, &ends[..]));
    }
    assert_eq!(seat.walls.len(), whole.walls.len() + 1);
    let seat = with(side, Vec::new()).unwrap();
    assert_eq!(seat.walls.len(), whole.walls.len() - 1);

    // The wall of the door can lose its ends.
    let seat = with(front, vec![(70, part(front, 0.05, 0.95))]).unwrap();
    let line = seat.walls.iter().find(|w| w.boundary == 70).unwrap();
    let stations = &whole.walls[front].xz;
    let inner = 1..stations.len() - 1;
    assert_eq!(line.xz[inner.clone()], stations[inner]);

    let [from, to] = [whole.landing.outline[0], whole.landing.outline[1]];
    let [a, b] = house.wall(front);
    for hidden in [
        vec![],
        vec![(70, [a, from]), (71, [to, b])],
        vec![
            (70, [a, lerp(from, to, 0.5)]),
            (71, [lerp(from, to, 0.6), b]),
        ],
        vec![(70, [a, lerp(from, to, 0.99)])],
    ] {
        assert_eq!(with(front, hidden), Err(Fault::HiddenDoor));
    }
    assert_eq!(with(front, vec![(front as u32, [a, b])]).unwrap(), whole);
}

/// The rooms at the Tallage have doors of their own, upstairs too. The leaf and what stops a
/// body stand in the same place, over the floor of the room.
#[test]
fn the_doors_at_the_tallage_stand_on_the_floors_of_their_rooms() {
    let mut count = 0;
    for ((leaf, closed), (barrier, _, pose)) in city::dev_house::door_leaves() {
        let door = &leaf.door;
        if !door.id.starts_with("tallage_") {
            continue;
        }
        count += 1;
        assert_eq!(barrier.0, door.id);
        assert_eq!(closed.translation, pose.translation, "{}", door.id);
        close(f64::from(pose.translation.y) - door.floor_y, 1.1, 2e-6);
    }
    assert_eq!(count, 3);
}
