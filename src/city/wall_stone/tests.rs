use super::*;
use crate::city::{coswald::tests::cities, gates::{postern::tests::WAYS, works::tests::pierced}, plan, wall_ground::Rect};
use std::{collections::BTreeSet, f32::consts::SQRT_2};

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

fn triangles(part: &Hall, afar: bool) -> impl Iterator<Item = [Vec3; 3]> {
    let own = part.batches.iter();
    let own = own.filter(move |batch| batch.name.starts_with('~') == afar);
    let place = Vec3::new(part.place.x, 0.0, part.place.y);
    own.flat_map(move |batch| {
        let mesh = &batch.mesh;
        let faces = mesh.indices.chunks_exact(3);
        faces.map(move |face| {
            [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]) + place)
        })
    })
}

fn ring(view: Option<&View>) -> Vec<Masonry> {
    let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
    let lift = |id: &str| view.map_or(0.0, |view| view.town_lift(id));
    stand::ring(&plan::load(), &ground, &lift).unwrap().masonry
}

/// The corners of the leaf in the Reed Postern, from its hinge, as it hangs when it is shut.
pub(in crate::city) fn leaf() -> Vec<Vec3> {
    let mut parts = parts(true).into_iter();
    let (_, leaf) = parts.find(|(of, _)| *of == Of::Leaf).expect("the leaf");
    [false, true].into_iter().flat_map(|afar| corners(&leaf, afar).collect::<Vec<_>>()).collect()
}

/// The tower at the Reed Postern, near or plain.
pub(in crate::city) fn postern(afar: bool) -> Vec<[Vec3; 3]> {
    let mut parts = parts(true).into_iter();
    let (_, tower) = parts.find(|(of, _)| *of == Of::Postern).expect("the tower");
    triangles(&tower, afar).collect()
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
            Of::Side(_) | Of::Postern | Of::Leaf => None,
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

/// At a gate one sees the end of the wall, and it is hollow.
#[test]
fn the_wall_is_shut_where_it_stops_at_a_gate() {
    let parts = parts(true);
    let masonry = ring(None);
    let place = |[x, z]: [f64; 2]| Vec2::new(x as f32, z as f32);
    let towers: Vec<_> = masonry
        .iter()
        .filter(|body| matches!(body.part, Part::Tower(_)))
        .map(|body| body.outline.map(place).iter().sum::<Vec2>() / 4.0)
        .collect();
    let mut seen = 0;
    for body in &masonry {
        let (Part::Curtain { edge, .. }, Form::Curtain { ends, .. }) = (body.part, body.form)
        else {
            continue;
        };
        let [a, b, c, d] = body.outline.map(place);
        for (stops, from, to, inward) in [(ends[0], a, d, b), (ends[1], b, c, a)] {
            // At the corners of the city it stops within a tower, that stands with a corner to every side.
            let middle = from.midpoint(to);
            let hidden = towers.iter().any(|tower| {
                let far = (middle - *tower).abs();
                far.x + far.y < 6.0 * SQRT_2 - 2.4
            });
            if !stops || hidden {
                continue;
            }
            seen += 1;
            let out = (from - inward).normalize();
            let (along, long) = (to - from).normalize_and_length();
            for afar in [false, true] {
                let own = parts.iter().filter(|(of, _)| *of == Of::Side(edge));
                let faces: Vec<_> = own
                    .flat_map(|(_, part)| triangles(part, afar))
                    .map(|face| face.map(|at| (Vec2::new(at.x, at.z) - from, at.y)))
                    .filter(|face| face.iter().all(|(at, _)| at.dot(out).abs() < 0.015))
                    .map(|face| face.map(|(at, y)| Vec2::new(at.dot(along), y)))
                    .collect();
                for y in [-0.9, 0.5, 3.1, 7.3, 13.8] {
                    for share in [0.03, 0.31, 0.52, 0.97] {
                        let at = Vec2::new(long * share, y);
                        assert!(
                            faces.iter().any(|face| covers(face, at)),
                            "side {edge}, afar: {afar}: a hole in the end at {middle}, {at}"
                        );
                    }
                }
            }
        }
    }
    assert!((6..=12).contains(&seen), "{seen}");
}

/// It is a house, and stands where the plan has it: on its floor, open where the city hangs its windows and where one
/// goes out to the river. From far off too, for one sees through it.
#[test]
fn the_tower_at_the_postern_has_the_stone_of_the_wall_and_the_windows_of_the_city() {
    assert!(carves(POSTERN) && !carves("gate_wool_1"));
    let city = plan::load();
    let house = city.buildings.iter().find(|house| house.id == POSTERN);
    let house = house.unwrap();
    let parts = parts(true);
    let (_, part) = parts.iter().find(|(of, _)| *of == Of::Postern).unwrap();
    for (which, view, _) in &cities() {
        let line = line(&city, view.as_ref());
        let floor = view.as_ref().map_or(0.0, |view| view.town_lift(POSTERN));
        assert_eq!(line.at(Of::Postern, part.place), floor);
        // Up to the point of the gable, or the old stone behind it shows there.
        let [ridge, afar] =
            [false, true].map(|afar| corners(part, afar).map(|at| at.y).fold(f32::MIN, f32::max));
        assert!(
            (ridge - 21.2).abs() < 0.03 && (afar - ridge).abs() < 0.03,
            "{ridge} {afar}"
        );
        for afar in [false, true] {
            let walls: Vec<_> = triangles(part, afar).collect();
            let name = format!("{which:?}, afar: {afar}");
            let seen = pierced(&walls, house, view.as_ref(), &name, &WAYS);
            assert!((45..=65).contains(&seen), "{seen}");
        }
    }
}

fn covers(&[a, b, c]: &[Vec2; 3], at: Vec2) -> bool {
    let sides = [(a, b), (b, c), (c, a)].map(|(p, q)| (q - p).perp_dot(at - p));
    sides.iter().all(|side| *side >= -1e-4) || sides.iter().all(|side| *side <= 1e-4)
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
    // The leaf hangs on its hinge, and has a test of its own in `gates/postern`.
    for (of, part) in parts(true).iter().filter(|(of, _)| *of != Of::Leaf) {
        // One walks on the flags of the passage and before it.
        let floor = if *of == Of::Postern { 0.06 } else { -0.3 };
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
                .filter(|at| at.y > floor && at.y < 2.2)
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
        let most = match of {
            Of::Side(_) => 400,
            // The way goes through the lowest of them, and its doors are cut out of the plain form too.
            Of::Tower(_) => 140,
            Of::Postern => 500,
            Of::Leaf => 10,
        };
        assert!(faces(part, true) <= most, "{}", part.house);
        assert!(faces(part, false) < 12_000, "{}", part.house);
        near += faces(part, false);
        plain += faces(part, true);
        // It goes into the ground also where that falls away, and is as high and as broad in both forms.
        // Under the postern the ground is level.
        let deep = match of {
            Of::Postern => -0.03,
            // It clears the flags, that are 4 cm thick, by a finger's breadth.
            Of::Leaf => 0.07,
            _ => -1.1,
        };
        assert!(fine[0].y < deep && simple[0].y < deep, "{}", part.house);
        for (a, b) in [(fine[0], simple[0]), (fine[1], simple[1])] {
            let apart = (a - b).abs();
            // From afar the roof in the corner goes on into the walls of its towers.
            assert!(apart.max_element() < 0.8, "{}: {apart}", part.house);
        }
    }
    println!("near={near} afar={plain}");
    assert!((150_000..=340_000).contains(&near), "{near}");
    assert!((4_000..=14_000).contains(&plain), "{plain}");
}

/// From far away most pieces are one mesh, with all their faces, and as light as they were.
#[test]
fn from_afar_the_stone_of_a_piece_is_one_mesh() {
    // The tint of each kind times its picture on average.
    let light = |batch: &Batch| {
        let tint = match batch.name {
            "~wall" => 0.248,
            "~cut" => 0.308,
            "~stone" => 0.0287,
            "~dark" => 0.070,
            _ => 0.0,
        };
        let green = batch.mesh.colors.iter().map(|colour| colour[1]);
        green.sum::<f32>() * tint
    };
    let [mut before, mut after] = [0; 2];
    for (_, mut part) in parts(true) {
        let counts = [false, true].map(|afar| faces(&part, afar));
        let lit: f32 = part.batches.iter().map(light).sum();
        before += part.batches.len();
        part.batches = in_one_stone(std::mem::take(&mut part.batches));
        after += part.batches.len();
        assert_eq!([false, true].map(|afar| faces(&part, afar)), counts);
        let now: f32 = part.batches.iter().map(light).sum();
        // The leaf is all oak and iron.
        assert!((now - lit).abs() <= 0.01 * lit, "{}: {lit} {now}", part.house);
        for batch in &part.batches {
            let gone = ["~cut", "~stone", "~dark"].contains(&batch.name);
            assert!(!gone, "{}: {}", part.house, batch.name);
            let mesh = &batch.mesh;
            let count = mesh.positions.len();
            let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
            assert!(others == [count; 3] && batch.tangents.len() == count);
            assert!(mesh.indices.iter().all(|k| (*k as usize) < count));
        }
    }
    println!("meshes={before} and {after}");
    assert!(after + 130 < before, "{before} {after}");
}
