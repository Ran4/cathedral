//! The bake of `houses.tsv`, the places of the houses on the ground of the terraced city. It
//! measures the street that the game builds, by the rules of the tests beside it.

use super::{
    city_street::{Delivery, Lot, terraced, terraced_ground},
    delivered::{PLINTH_M, TALL, TALLEST_M, chains},
    table::{REGRADED_M, TRAVEL_M, terraced as table},
    whole_city::LOTS,
    *,
};
use std::collections::BTreeMap;
use street::StreetSurface;

/// Room that a new place leaves to its limits, so that the next small change breaks none.
const SPARE_M: f64 = 0.02;
/// A new landing stays this near the street before its door.
const NEAR_M: f64 = REGRADED_M - 0.005;

fn millimetres(y: f64) -> f64 {
    (y * 1000.).round() / 1000.
}

/// What the street asks of one house, as heights in the world.
#[derive(Clone, Copy, Debug)]
struct Needs {
    /// The lowest floor that keeps the ground off its walls and windows.
    least: f64,
    /// The highest floor on a base that is not too tall.
    most: f64,
    /// The street before its door, as it is without any landing.
    street: f64,
}

impl Needs {
    fn of(p: &FoundationPlan, s: &StreetSurface, street: f64) -> Self {
        let (mut over, mut foot) = (f64::NEG_INFINITY, f64::INFINITY);
        for (line, chain) in p.boundaries.iter().zip(chains(p, s)) {
            let Role::Wall { highest, .. } = line.role else {
                continue;
            };
            let station = |&i: &u32| {
                let v = s.vertices()[i as usize];
                let along = geometry::len(geometry::sub(geometry::xz(v), line.xz[0]));
                [line.start + along, f64::from(v[1])]
            };
            let mut stations: Vec<[f64; 2]> = chain.corners.iter().map(station).collect();
            stations.sort_by(|a, b| a[0].total_cmp(&b[0]));
            for &[_, y] in &stations {
                over = over.max(y - highest);
                foot = foot.min(y);
            }
            // The ground is straight between two corners, also below a window.
            for pair in stations.windows(2) {
                let [[from, a], [to, b]] = [pair[0], pair[1]];
                for low in &line.low {
                    let ends = [low.along[0].max(from), low.along[1].min(to)];
                    if ends[0] < ends[1] {
                        let y = ends.map(|at| a + (b - a) * (at - from) / (to - from));
                        over = over.max(y[0].max(y[1]) - low.highest);
                    }
                }
            }
        }
        // Those on the edge of a terrace may show a cellar storey.
        let tall = TALL.contains(&p.building.as_str());
        Self {
            least: p.datum_y + over,
            most: foot + if tall { TALLEST_M } else { PLINTH_M },
            street,
        }
    }

    /// Can the house stay where it is?
    fn allow(&self, place: Place) -> bool {
        self.least <= place.floor
            && place.floor <= self.most
            && place.landing.abs() <= TRAVEL_M + 1e-6
            && (place.landing_y() - self.street).abs() <= REGRADED_M
    }

    /// The level of its landing, from which the door reaches a floor that fits. One that is
    /// too far from the street goes back onto it, or as near as it must if it is `shared`.
    fn landing(&self, old: f64, shared: bool) -> f64 {
        let [low, high] = [self.street - NEAR_M, self.street + NEAR_M];
        let level = if shared || (low..=high).contains(&old) {
            old
        } else {
            self.street
        };
        let level = level
            .min(self.most - SPARE_M + TRAVEL_M)
            .max(self.least + SPARE_M - TRAVEL_M);
        millimetres(level.clamp(low, high))
    }

    /// The floor nearest to the old one that the walls, the base and the door allow.
    fn floor(&self, old: f64, landing: f64) -> Result<f64, String> {
        for spare in [SPARE_M, 0.001] {
            let low = (self.least + spare).max(landing - TRAVEL_M);
            let high = (self.most - spare).min(landing + TRAVEL_M);
            let low = (low * 1000. - 1e-6).ceil() / 1000.;
            let high = (high * 1000. + 1e-6).floor() / 1000.;
            if low <= high {
                return Ok(millimetres(old.clamp(low, high)));
            }
        }
        Err(format!(
            "asks for a floor from {:.3} to {:.3} m, and its door for one from {:.3} to {:.3}",
            self.least,
            self.most,
            landing - TRAVEL_M,
            landing + TRAVEL_M,
        ))
    }
}

/// The houses whose landings touch share one level. Each house gets the number of the first
/// in its group.
fn groups(outlines: &[Vec<Xz>]) -> Vec<usize> {
    let mut group: Vec<usize> = (0..outlines.len()).collect();
    for (i, a) in outlines.iter().enumerate() {
        for (j, b) in outlines.iter().enumerate().skip(i + 1) {
            let far = geometry::len(geometry::sub(a[0], b[0])) > 12.;
            if !far && group[i] != group[j] && geometry::touches(a, b) {
                let [to, from] = [group[i].min(group[j]), group[i].max(group[j])];
                group
                    .iter_mut()
                    .filter(|g| **g == from)
                    .for_each(|g| *g = to);
            }
        }
    }
    group
}

/// Make `houses.tsv` fit the ground. Run it when the ground, a wall or a stair has changed,
/// or a house:
///   cargo test bake_the_places_of_the_houses -- --ignored --nocapture
/// Every house that still fits keeps its row to the letter. With HOUSES_ANEW=1 it forgets
/// them and starts from the street. The houses without a street door and the gate towers
/// have a floor that was given by hand, and always keep it.
#[test]
#[ignore = "writes the table of the houses; run by hand when the ground changes"]
fn bake_the_places_of_the_houses() {
    let before = table();
    let terrain = Terrain::new(GroundProfile::City).unwrap();
    let lots: Vec<&Lot> = LOTS
        .iter()
        .filter(|lot| !lot.building.id.starts_with("gate_"))
        .collect();
    let id = |i: usize| lots[i].building.id.as_str();

    // The outline of a landing and the street before its door ask for no height.
    let (mut outlines, mut streets, mut banks) = (Vec::new(), Vec::new(), Vec::new());
    for lot in &lots {
        let p = lot.seated(Place::new(0., 0.), terrain);
        let mut p = p.unwrap_or_else(|e| panic!("{e}"));
        let pad = p.pads.swap_remove(0);
        let at = pad.door.unwrap().probe;
        let bank = terraced_ground().bank_y(at);
        streets.push(terrain.sample(at).unwrap()[0] + bank);
        banks.push(bank);
        outlines.push(pad.outline);
    }
    let group = groups(&outlines);
    let shared: Vec<bool> = group
        .iter()
        .map(|first| group.iter().filter(|other| *other == first).count() > 1)
        .collect();

    let mut places = before.clone();
    let anew = std::env::var_os("HOUSES_ANEW").is_some();
    for (i, &first) in group.iter().enumerate() {
        if anew || !places.contains_key(id(i)) {
            // On the bank of the Cut the floor lies as low as the street behind it.
            let rise = millimetres(banks[first]);
            let floor = millimetres(streets[first] - rise);
            places.insert(id(i).to_owned(), Place::new(floor, rise));
        }
    }

    // A landing that moves takes the street around it along, and that can reach the next house.
    let mut faults = Vec::new();
    let mut settled = false;
    for round in 1..=8 {
        let Delivery { plans, street, .. } = terraced(&CITY, &LOTS, &places, &[]);
        assert_eq!(plans.len(), lots.len());
        let needs: Vec<Needs> = plans
            .iter()
            .zip(&streets)
            .map(|(p, &before_the_door)| Needs::of(p, &street, before_the_door))
            .collect();
        let old: Vec<Place> = (0..lots.len()).map(|i| places[id(i)]).collect();
        let mut levels: Vec<f64> = old.iter().map(|place| place.landing_y()).collect();
        for (i, need) in needs.iter().enumerate() {
            if !need.allow(old[i]) {
                let new = need.landing(levels[i], shared[i]);
                let together = levels.iter_mut().zip(&group);
                let together = together.filter(|(_, first)| **first == group[i]);
                together.for_each(|(level, _)| *level = new);
            }
        }
        faults.clear();
        let (mut moved, mut blocked) = (0, false);
        for (i, need) in needs.iter().enumerate() {
            if need.allow(old[i]) && levels[i] == old[i].landing_y() {
                continue;
            }
            match need.floor(old[i].floor, levels[i]) {
                Ok(floor) => {
                    // Two landings that touch must be the same number to the last step, and
                    // a floor is rounded apart from its landing. The next millimetre will do.
                    let at = |step: f64| {
                        let floor = millimetres(floor + step / 1000.);
                        Place::new(floor, millimetres(levels[i] - floor))
                    };
                    let level = Place::new(levels[i], 0.).floor;
                    let same = |place: &Place| place.landing_y() == level && need.allow(*place);
                    let mut near = [0., 1., -1., 2., -2., 3., -3.].map(at).into_iter();
                    let place = near.find(|place| !shared[i] || same(place));
                    let place = place.unwrap_or_else(|| panic!("{} has no level", id(i)));
                    if place != old[i] {
                        moved += 1;
                        places.insert(id(i).to_owned(), place);
                    }
                }
                Err(e) => {
                    faults.push(format!("{} {e}", id(i)));
                    // Its landing would no longer meet the one that it touches.
                    blocked |= shared[i];
                }
            }
        }
        println!("HOUSES round {round} moved {moved} stuck {}", faults.len());
        settled = moved == 0;
        if settled || blocked {
            break;
        }
    }
    assert!(
        faults.is_empty(),
        "the ground has to change for {faults:#?}"
    );
    assert!(settled, "the houses still move after eight rounds");

    let rows = TERRACED.lines().skip(1);
    let rows: BTreeMap<&str, &str> = rows
        .map(|row| (row.split('\t').next().unwrap(), row))
        .collect();
    let mut text = String::from("house\tfloor\tlanding\n");
    let mut changed = 0;
    for house in CITY.buildings.iter().map(|b| b.id.as_str()) {
        let place = places.get(house);
        let place = place.unwrap_or_else(|| panic!("{house} has no street door: give its floor"));
        match rows.get(house) {
            Some(row) if before[house] == *place => text.push_str(row),
            _ => {
                changed += 1;
                let row = format!("{house}\t{:.3}\t{:.3}", place.floor, place.landing + 0.);
                println!("HOUSES {row} was {:?}", rows.get(house));
                text.push_str(&row);
            }
        }
        text.push('\n');
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/city/foundations/houses.tsv"
    );
    std::fs::write(path, text).expect("write the table of the houses");
    println!("HOUSES changed {changed} of {}", CITY.buildings.len());
}

#[test]
fn a_house_moves_only_as_far_as_its_ground_asks() {
    let street = 2.620;
    let place = |needs: &Needs, floor: f64, level: f64| {
        let level = needs.landing(level, false);
        let floor = needs.floor(floor, level)?;
        Ok::<_, String>(Place::new(floor, millimetres(level - floor)))
    };
    let fits = Needs {
        least: 2.803,
        most: 3.990,
        street,
    };
    let old = Place::new(2.877, -0.250);
    assert!(fits.allow(old));

    // The ground rises: the floor goes up, and the landing only where the door cannot follow.
    let higher = Needs {
        least: 2.930,
        ..fits
    };
    assert!(!higher.allow(old));
    let new = place(&higher, 2.877, 2.627).unwrap();
    assert_eq!(new, Place::new(2.950, -0.250));
    assert!(higher.allow(new));

    // Control: at Moorings the ground once asked for a floor that no landing could reach.
    let stuck = Needs {
        least: 2.970,
        ..fits
    };
    assert!(place(&stuck, 2.877, 2.627).is_err());

    // A base that is too tall takes the house down, but not one on the edge of a terrace.
    let deep = Needs {
        most: 2.800,
        least: 2.000,
        ..fits
    };
    assert_eq!(place(&deep, 2.877, 2.627), Ok(Place::new(2.780, -0.153)));
    let edge = Needs {
        most: 4.320,
        ..deep
    };
    assert!(edge.allow(old));
}

#[test]
fn landings_that_touch_find_a_level_that_suits_both() {
    let needs = |street: f64| Needs {
        least: street - 1.,
        most: street + 1.,
        street,
    };
    let [one, other] = [2.600, 2.720].map(needs);
    let level = other.landing(one.landing(2.500, true), true);
    assert_eq!(level, 2.625);
    assert_eq!(one.landing(level, true), level);
    // Alone it goes back to its own street.
    assert_eq!(other.landing(2.500, false), 2.720);
}

#[test]
fn landings_that_touch_are_one_group() {
    let square = |x: f64| vec![[x, 0.], [x + 1., 0.], [x + 1., 1.], [x, 1.]];
    let outlines = [square(0.), square(5.), square(1.), square(2.), square(3.5)];
    assert_eq!(groups(&outlines), [0, 1, 0, 0, 4]);
}
