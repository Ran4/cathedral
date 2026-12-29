use super::*;
use crate::city::{coswald::tests::cities, plan, wall_ground::Rect};
use std::collections::BTreeSet;

fn faces(part: &Hall, afar: bool) -> usize {
    let own = part.batches.iter();
    let own = own.filter(|batch| batch.name.starts_with('~') == afar);
    own.map(|batch| batch.mesh.indices.len() / 3).sum()
}

/// Where the corners of its near or its plain form are in the plan, and how high over the line of the wall.
fn corners(part: &Hall, afar: bool) -> impl Iterator<Item = Vec3> {
    let own = part.batches.iter();
    let own = own.filter(move |batch| batch.name.starts_with('~') == afar);
    let place = Vec3::new(part.place.x, 0.0, part.place.y);
    own.flat_map(|batch| &batch.mesh.positions)
        .map(move |&at| Vec3::from(at) + place)
}

fn ring(view: Option<&View>) -> Vec<Masonry> {
    let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
    let lift = |id: &str| view.map_or(0.0, |view| view.town_lift(id));
    stand::ring(&plan::load(), &ground, &lift).unwrap().masonry
}

/// The old boxes are not drawn any more, so a bay without its stone would be a hole in the wall.
#[test]
fn every_bay_and_every_tower_has_its_stone() {
    let parts = parts(true);
    for (which, view, _) in &cities() {
        let masonry = ring(view.as_ref());
        let line = Line::of(&masonry);
        assert_eq!(line.bays.len(), 7, "{which:?}");
        assert_eq!(line.bays.values().map(Vec::len).sum::<usize>(), 354);
        for (&side, bays) in &line.bays {
            let [(from, _), _] = bays[0];
            let way = (bays[bays.len() - 1][1].0 - from).normalize();
            for afar in [false, true] {
                let own = parts.iter().filter(|(of, _)| *of == Of::Side(side));
                let reach: Vec<_> = own
                    .map(|(_, part)| {
                        let along = corners(part, afar)
                            .filter(|at| at.y > 12.0 && at.y < 14.0)
                            .map(|at| (Vec2::new(at.x, at.z) - from).dot(way));
                        along.fold([f32::MAX, f32::MIN], |[a, b], u| [a.min(u), b.max(u)])
                    })
                    .collect();
                for [(a, _), (b, _)] in bays {
                    let [a, b] = [a, b].map(|end| (*end - from).dot(way));
                    // A piece ends where a bay does.
                    let whole = reach.iter().any(|[u, v]| *u < a + 0.02 && *v > b - 0.02);
                    assert!(whole, "{which:?}: side {side} is open from {a} to {b}");
                }
            }
        }
        let towers = parts.iter().filter_map(|(of, _)| match of {
            Of::Tower(number) => Some(*number),
            Of::Side(_) => None,
        });
        let own: BTreeSet<_> = towers.collect();
        assert!(own.iter().eq(line.towers.keys()), "{which:?}: {own:?}");
        for body in &masonry {
            let Part::Tower(number) = body.part else {
                continue;
            };
            let (_, part) = parts
                .iter()
                .find(|(of, _)| *of == Of::Tower(number))
                .unwrap();
            let [x, z] = [0, 1].map(|k| body.outline.iter().map(|at| at[k]).sum::<f64>() / 4.0);
            let middle = Vec2::new(x as f32, z as f32);
            assert!(part.place.distance(middle) < 0.01, "tower {number}");
        }
    }
}

/// It goes with the ends of the bays, for the walk and what stops a body do.
#[test]
fn the_stone_is_as_high_as_the_walk_on_it() {
    let level = Line::default();
    assert_eq!(level.at(Of::Side(0), Vec2::new(340.0, 150.0)), 0.0);
    assert_eq!(level.at(Of::Tower(1), Vec2::ZERO), 0.0);
    for (which, view, _) in &cities() {
        let line = line(&plan::load(), view.as_ref());
        assert_eq!(line.bays.is_empty(), view.is_none());
        let mut steepest: f32 = 0.0;
        for (&side, bays) in &line.bays {
            for [(a, low), (b, high)] in bays {
                for (at, y) in [
                    (*a, *low),
                    (*b, *high),
                    (a.midpoint(*b), low.midpoint(*high)),
                ] {
                    let found = line.at(Of::Side(side), at);
                    assert!((found - y).abs() < 0.002, "{which:?}: {found} not {y}");
                }
                steepest = steepest.max((high - low).abs() / a.distance(*b));
            }
        }
        assert!(steepest < 0.08, "{which:?}: {steepest}");
    }
}

/// Nothing below the head of a grown person stands out of what stops a body, or one would walk into it.
#[test]
fn nobody_walks_into_the_stone() {
    let masonry = ring(None);
    let mut asked = 0;
    for (_, part) in &parts(true) {
        let near: Vec<_> = masonry
            .iter()
            .filter(|body| {
                let far =
                    |at: &[f64; 2]| Vec2::new(at[0] as f32, at[1] as f32).distance(part.place);
                body.outline.iter().any(|at| far(at) < 60.0)
            })
            .collect();
        for afar in [false, true] {
            // One point for every five centimetres is enough.
            let low: BTreeSet<_> = corners(part, afar)
                .filter(|at| at.y > -0.3 && at.y < 2.2)
                .map(|at| [at.x, at.z].map(|v| (v * 20.0).round() as i32))
                .collect();
            asked += low.len();
            for at in low {
                let [x, z] = at.map(|v| f64::from(v) / 20.0);
                let spot = Rect {
                    min: [x - 0.001, z - 0.001],
                    max: [x + 0.001, z + 0.001],
                };
                let margins = near.iter().map(|body| body.margin(spot).unwrap());
                let least = margins.fold(f64::MAX, f64::min);
                assert!(least < 0.08, "{} at {x} {z}: {least}", part.house);
            }
        }
    }
    assert!(asked > 10_000, "{asked}");
}

/// Whoever stands at one end of the city has most of the wall in its plain form, and does not see it change.
#[test]
fn from_afar_it_is_the_same_wall_in_few_faces() {
    let [mut near, mut plain] = [0, 0];
    for (of, part) in &parts(true) {
        assert_eq!(part.solids.len() + part.lamps.len(), 0, "{}", part.house);
        let [fine, simple] = [false, true].map(|afar| {
            assert!(faces(part, afar) > 0, "{}", part.house);
            corners(part, afar).fold([Vec3::MAX, Vec3::MIN], |[low, high], at| {
                [low.min(at), high.max(at)]
            })
        });
        let most = if matches!(of, Of::Side(_)) { 400 } else { 80 };
        assert!(faces(part, true) <= most, "{}", part.house);
        assert!(faces(part, false) < 12_000, "{}", part.house);
        near += faces(part, false);
        plain += faces(part, true);
        // It goes into the ground also where that falls away, and is as high and as broad in both forms.
        assert!(fine[0].y < -1.1 && simple[0].y < -1.1, "{}", part.house);
        for (a, b) in [(fine[0], simple[0]), (fine[1], simple[1])] {
            let apart = (a - b).abs();
            assert!(apart.max_element() < 0.7, "{}: {apart}", part.house);
        }
    }
    println!("near={near} afar={plain}");
    assert!((150_000..=340_000).contains(&near), "{near}");
    assert!((4_000..=12_000).contains(&plain), "{plain}");
}
