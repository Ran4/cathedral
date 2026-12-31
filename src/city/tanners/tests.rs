use super::*;
use crate::{
    city::{
        building_verticals,
        coswald::tests::{BODY_M, away, beside, cities, meets},
        pack::Solid,
        plan, plan_facade_openings,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use cathedral_sim::NavData;

/// The heads of the tallest people.
const HEAD_M: f32 = 1.9;
/// They wander this far from their post, wherever the walking net is open.
const WANDER_M: f32 = 5.9;
/// The three tanners and Cobb Hawser.
const PLACES: [Vec2; 4] = [
    vec2(-295.29, -228.24),
    vec2(-296.76, -226.78),
    vec2(-294.9, -230.77),
    vec2(-299.88, -227.62),
];
/// The wall over the yard in the city that climbs, as in `terrain/walls.tsv`.
const TERRACE: [Vec2; 2] = [vec2(-303.0, -197.0), vec2(-304.0, -259.0)];

/// Every solid with its house, its plan in the city, and how high it is over the street there.
fn solids(trial: Option<&View>) -> Vec<(&'static str, Solid)> {
    let mut all = Vec::new();
    for house in pack::houses(false) {
        let stands = house.stands(trial.is_some());
        for solid in &house.form.solids {
            let ring = solid.ring.iter();
            let ring: Vec<[f32; 2]> = ring.map(|&[x, z]| [stands.x + x, stands.z + z]).collect();
            let middle = ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / ring.len() as f32;
            let up = trial.map_or(0.0, |view| stands.y + solid.rise - view.ground(middle));
            all.push((
                house.form.house,
                Solid {
                    ring,
                    low: solid.low + up,
                    high: solid.high + up,
                },
            ));
        }
    }
    all
}

/// From afar there is only the plain form, and it is a small part of the other.
#[test]
fn the_houses_are_whole_and_plain_from_afar() {
    let [mut near, mut afar, mut shadows, mut corners] = [0; 4];
    let houses = pack::houses(true);
    let mut names: Vec<_> = houses.iter().map(|house| house.form.house).collect();
    names.sort();
    let mut grouped = GROUPS.concat();
    grouped.sort();
    assert_eq!(names, grouped);
    for house in &houses {
        let mut forms = [0; 2];
        for Batch {
            name,
            mesh,
            tangents,
            rise,
        } in &house.form.batches
        {
            let count = mesh.positions.len();
            let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
            assert!(count > 0 && others == [count; 3], "{}", house.form.house);
            assert!([tangents.len(), rise.len()] == [count; 2]);
            for (normal, tangent) in mesh.normals.iter().zip(tangents) {
                let along = Vec4::from(*tangent);
                assert!(along.w.abs() == 1.0 && along.xyz().dot((*normal).into()).abs() < 0.05);
            }
            let turned = mesh.indices.chunks_exact(3).filter(|face| {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
                (b - a).cross(c - a).dot(normals.sum()) <= 0.0
            });
            let (turned, faces) = (turned.count(), mesh.indices.len() / 3);
            assert!(
                turned * 50 <= faces,
                "{} {name}: {turned}",
                house.form.house
            );
            let far = name.starts_with('~');
            forms[usize::from(far)] += faces;
            corners += count;
            if !far && ["core", "plaster", "rubble", "tile"].contains(name) {
                shadows += faces;
            }
        }
        assert!(forms[0] > 1_000 && forms[1] > 20, "{}", house.form.house);
        near += forms[0];
        afar += forms[1];
    }
    println!("TANNERS near={near} afar={afar} shadows={shadows} corners={corners}");
    assert!((40_000..=65_000).contains(&near), "{near} near by");
    assert!((1_500..=6_000).contains(&afar), "{afar} from afar");
    assert!(shadows < near / 4, "{shadows} in the shadow map");
}

/// The links of the street net round the lane, with how far from its middle a body walks on each
/// (`NavData::offset_route`), and its own half breadth.
fn ways(nav: &NavData) -> Vec<([Vec2; 2], f32)> {
    let at = |node: usize| {
        let [x, z] = nav.node_xz(node);
        vec2(x as f32, z as f32)
    };
    let mut ways = Vec::new();
    for (node, links) in nav.adjacency().iter().enumerate() {
        if at(node).distance(vec2(-285.0, -212.0)) > 60.0 {
            continue;
        }
        for link in links.iter().filter(|link| link.to > node) {
            let lane = 0.7 * (link.half_width_m as f32 - BODY_M).max(0.0);
            ways.push(([at(node), at(link.to)], lane + 0.25));
        }
    }
    ways
}

#[test]
fn everybody_walks_and_stands_where_they_did() {
    for (city, view, nav) in cities() {
        let mut standing = solids(view.as_ref());
        standing.retain(|(_, s)| s.low < HEAD_M && s.high > 0.0);
        assert!((50..120).contains(&standing.len()), "{}", standing.len());
        let ways = ways(&nav);
        assert!(ways.len() > 40, "{city:?}: {} ways", ways.len());
        let blocks = |ring: &[[f32; 2]]| {
            let mut found = ways.iter().filter(|(way, room)| beside(ring, *way) < *room);
            found.next().copied()
        };
        let near = |at: Vec2| {
            let far = standing.iter().map(|(_, s)| away(&s.ring, at));
            far.fold(f32::MAX, f32::min)
        };
        for (house, solid) in &standing {
            let found = blocks(&solid.ring);
            assert!(found.is_none(), "{city:?}: {house} in {found:?}");
        }
        for spot in nav.resident_places().patches.iter().flat_map(|p| &p.spots) {
            let at = vec2(spot.xz[0] as f32, spot.xz[1] as f32);
            assert!(near(at) > 0.4, "{city:?}: {} at {at}", near(at));
        }
        for at in PLACES {
            assert!(near(at) > 0.6, "{city:?}: {} at {at}", near(at));
        }
        // Nobody wanders into a wall or a vat: the net knows where they are. The bake draws each of
        // them on cells of a quarter of a metre, so here and there one comes nearer than a shoulder
        // is broad. Before the net knew them all of these spots were open.
        let post = nav.node_xz(nav.place("Tanners' Slip").unwrap().node);
        let post = vec2(post[0] as f32, post[1] as f32);
        let spots = (0..120 * 120).map(|k| uvec2(k % 120, k / 120).as_vec2() * 0.1 - 5.95);
        let spots = spots.filter(|by| by.length() < WANDER_M);
        let near: Vec<(Vec2, f32)> = spots
            .map(|by| (post + by, near(post + by)))
            .filter(|(_, off)| *off < BODY_M - 0.13)
            .collect();
        let open = |at: &Vec2| nav.is_walkable(at.x.into(), at.y.into());
        let bare: Vec<_> = near.iter().filter(|(at, _)| open(at)).collect();
        assert!(near.len() > 1_000, "{city:?}: {}", near.len());
        assert!(bare.len() * 50 < near.len(), "{city:?}: {}", bare.len());
        assert!(bare.iter().all(|(_, off)| *off > 0.0), "{city:?}: {bare:?}");
        // Control: a post in the lane between the workroom and the bay across it.
        let post = [[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]]
            .map(|[x, z]| [x - 262.6, z - 193.9]);
        assert!(blocks(&post).is_some(), "{city:?}");
    }
}

/// Nobody walks into a room that he does not come out of: from every place under the open roofs
/// where a body has room there is a way to the lane.
#[test]
fn a_body_finds_its_way_out_from_everywhere() {
    const STEP_M: f32 = 0.15;
    const SIZE: [usize; 2] = [420, 440];
    let at = |cell: usize| {
        let cell = vec2((cell / SIZE[1]) as f32, (cell % SIZE[1]) as f32);
        vec2(-314.0, -243.0) + cell * STEP_M
    };
    let shut = |all: &[Solid]| {
        let mut free = vec![true; SIZE[0] * SIZE[1]];
        for solid in all {
            if solid.high < WALK_BAND_LO || solid.low > WALK_BAND_HI {
                continue;
            }
            let corners = || solid.ring.iter().map(|&p| Vec2::from(p));
            let low = corners().fold(Vec2::MAX, Vec2::min) - BODY_M - at(0);
            let high = corners().fold(Vec2::MIN, Vec2::max) + BODY_M - at(0);
            let [low, high] = [low, high].map(|p| (p / STEP_M).max(Vec2::ZERO).as_uvec2());
            for i in low.x as usize..(high.x as usize + 2).min(SIZE[0]) {
                for j in low.y as usize..(high.y as usize + 2).min(SIZE[1]) {
                    let cell = i * SIZE[1] + j;
                    free[cell] &= !meets(&solid.ring, at(cell));
                }
            }
        }
        let lane = (vec2(-262.6, -193.9) - at(0)) / STEP_M;
        let start = lane.x as usize * SIZE[1] + lane.y as usize;
        assert!(free[start]);
        let mut reached = vec![false; free.len()];
        reached[start] = true;
        let mut next = vec![start];
        while let Some(cell) = next.pop() {
            let (i, j) = (cell / SIZE[1], cell % SIZE[1]);
            let beside = [
                (i > 0).then(|| cell - SIZE[1]),
                (i + 1 < SIZE[0]).then(|| cell + SIZE[1]),
                (j > 0).then(|| cell - 1),
                (j + 1 < SIZE[1]).then(|| cell + 1),
            ];
            for cell in beside.into_iter().flatten() {
                if free[cell] && !reached[cell] {
                    reached[cell] = true;
                    next.push(cell);
                }
            }
        }
        let (mut shut, mut under) = (Vec::new(), 0);
        for cell in (0..free.len()).filter(|&cell| free[cell]) {
            let spot = at(cell);
            let roofed = roof(spot.x, spot.y, false).is_some();
            if roofed && !reached[cell] {
                shut.push(spot);
            }
            under += usize::from(roofed && reached[cell]);
        }
        (shut, under)
    };
    let mut all: Vec<_> = solids(None).into_iter().map(|(_, solid)| solid).collect();
    let houses = plan::load().buildings.into_iter();
    all.extend(houses.map(|house| Solid {
        ring: house.polygon,
        low: 0.0,
        high: 6.0,
    }));
    let (closed, under) = shut(&all);
    println!("TANNERS shut={} under={under}", closed.len());
    let first = closed.first();
    assert!(closed.len() < 12, "{} shut, {first:?}", closed.len());
    assert!(under > 1_000, "{under} open places under roofs");
    // Control: boards before the whole of the shed.
    let shed = pack::houses(false).into_iter();
    let shed = shed
        .map(|h| h.form)
        .find(|form| form.house == "E2")
        .unwrap();
    let [along, out] = [vec2(0.141_686, 0.989_912), vec2(-0.989_912, 0.141_686)];
    let board = [[-0.3, 0.5], [9.7, 0.5], [9.7, 0.6], [-0.3, 0.6]];
    let sides = [
        board,
        [[-0.3, -4.6], [-0.2, -4.6], [-0.2, 0.6], [-0.3, 0.6]],
        [[9.6, -4.6], [9.7, -4.6], [9.7, 0.6], [9.6, 0.6]],
    ];
    all.extend(sides.map(|ring| {
        Solid {
            ring: ring
                .map(|[s, d]| (shed.place + along * s + out * d).to_array())
                .to_vec(),
            low: 0.0,
            high: 1.5,
        }
    }));
    assert!(shut(&all).0.len() > 200);
}

/// What stands on the ground has its foot in it in both cities, and hides the parapet of the wall
/// over the yard.
#[test]
fn the_houses_stand_on_the_ground_of_both_cities() {
    for (city, view, _) in cities() {
        let Some(view) = view else {
            let mut standing = solids(None);
            standing.retain(|(_, solid)| solid.low < 0.6);
            for (house, solid) in &standing {
                assert!(solid.low < 0.01, "{city:?}: {house} hangs {}", solid.low);
            }
            continue;
        };
        for house in pack::houses(false) {
            let stands = house.stands(true);
            for solid in house.form.solids.iter().filter(|s| s.low < 0.6) {
                for &[x, z] in &solid.ring {
                    let foot = stands.y + solid.rise + solid.low;
                    let over = foot - view.ground(vec2(stands.x + x, stands.z + z));
                    let house = house.form.house;
                    assert!(over < 0.12, "{city:?}: {house} hangs {over}");
                }
            }
        }
        let all = solids(Some(&view));
        let [a, b] = TERRACE;
        let along = (b - a).normalize();
        // Its face towards the street, and as much as its posts stand out.
        let hidden = |all: &[(&str, Solid)], far: f32| {
            let at = a + along * far + along.perp() * 0.31;
            let own = all.iter().filter(|(_, s)| away(&s.ring, at) < 0.001);
            own.filter(|(_, s)| s.low < 0.1 && s.high > 1.6).count() > 0
        };
        // From the first of the two houses to the end of the second.
        for step in 0..=175 {
            let far = 6.5 + step as f32 * 0.2;
            assert!(hidden(&all, far), "{city:?}: the parapet at {far}");
        }
        assert!(!hidden(&all, 4.0), "there is no house before the first");
    }
}

/// Whoever walks into something sees it, and what one sees at the height of a body stops one.
#[test]
fn nothing_low_is_only_a_picture() {
    const SKIN_M: f32 = 0.3;
    /// An open shutter stands so far out, over the hands of whoever goes by.
    const SHUTTER_M: f32 = 0.4;
    let mut all = solids(None);
    // Boards lean on the two houses that the city has there, and plaster falls off them.
    let houses = plan::load().buildings.into_iter();
    all.extend(houses.map(|house| {
        let solid = Solid {
            ring: house.polygon,
            low: 0.0,
            high: 6.0,
        };
        ("the city's", solid)
    }));
    let loose = |solids: &[(&str, Solid)]| {
        let mut loose = Vec::new();
        for house in pack::houses(true) {
            let stands = house.stands(false);
            for Batch { name, mesh, .. } in &house.form.batches {
                // Ropes, hooks and hides give way.
                if ["small", "wool"].contains(name) || name.starts_with('~') {
                    continue;
                }
                for &[x, y, z] in &mesh.positions {
                    let at = vec2(stands.x + x, stands.z + z);
                    let shutter = *name == "oak" && y > 1.15;
                    let out = if shutter { SHUTTER_M } else { SKIN_M };
                    let stopped = |solid: &Solid| {
                        solid.low < y + SKIN_M
                            && y < solid.high + SKIN_M
                            && away(&solid.ring, at) < out
                    };
                    if (0.4..HEAD_M).contains(&y) && !solids.iter().any(|(_, s)| stopped(s)) {
                        loose.push((house.form.house, *name, at, y));
                    }
                }
            }
        }
        loose
    };
    let found = loose(&all);
    let first = &found[..found.len().min(12)];
    assert!(found.is_empty(), "{} loose, as {first:?}", found.len());
    // Without the solids of the shed its posts are only a picture of some.
    let without = all.into_iter().filter(|(house, _)| *house != "E2");
    assert!(loose(&without.collect::<Vec<_>>()).len() > 50);
}

#[test]
fn every_light_has_its_lantern() {
    let mut count = 0;
    for house in pack::houses(true) {
        let glass = house
            .form
            .batches
            .iter()
            .filter(|batch| batch.name == "lit");
        let glass: Vec<Vec3> = glass
            .flat_map(|batch| batch.mesh.positions.iter().map(|&p| p.into()))
            .collect();
        for lamp in &house.form.lamps {
            let near = glass.iter().map(|p| lamp.at.distance(*p));
            let near = near.fold(f32::MAX, f32::min);
            assert!(near < 0.35, "{}: {near} off", house.form.house);
            assert!((4.0..=12.0).contains(&lamp.reach) && lamp.strong > 0.0);
            count += 1;
        }
    }
    assert_eq!(count, 7);
}

/// Their panes are drawn apart from those of the windows, and nothing is lost or drawn twice.
#[test]
fn the_lanterns_are_put_out_and_the_windows_are_not() {
    let faces = |batch: &Batch| batch.mesh.indices.len() / 3;
    let [mut windows, mut hung] = [0; 2];
    for house in pack::houses(true) {
        let lamps = &house.form.lamps;
        for glass in &house.form.batches {
            let hangs = |at: [f32; 3]| {
                let away = lamps.iter().map(|lamp| lamp.at.distance(at.into()));
                away.fold(f32::MAX, f32::min)
            };
            if glass.name == "~lit" {
                assert!(glass.mesh.positions.iter().all(|&at| hangs(at) > 1.0));
            }
            if glass.name != "lit" {
                continue;
            }
            let [window, lantern] = apart(glass, lamps);
            assert_eq!([window.name, lantern.name], ["lit", "lantern"]);
            assert_eq!(faces(&window) + faces(&lantern), faces(glass));
            for batch in [&window, &lantern] {
                let mesh = &batch.mesh;
                let rest = [
                    mesh.normals.len(),
                    mesh.uvs.len(),
                    mesh.colors.len(),
                    batch.tangents.len(),
                    batch.rise.len(),
                ];
                assert_eq!(rest, [mesh.positions.len(); 5]);
            }
            // No pane of a window is near the bound.
            assert!(window.mesh.positions.iter().all(|&at| hangs(at) > 1.0));
            windows += faces(&window);
            hung += faces(&lantern);
        }
    }
    // Six sides to each of the seven, and a few windows.
    assert_eq!(hung, 7 * 12);
    assert!(windows > 20, "{windows}");
}

/// The bays hang before two walls of the city. No window of these shows through, and the others of
/// the same houses stay.
#[test]
fn the_windows_behind_the_bays_are_walled_up() {
    let houses = plan::load().buildings;
    for (id, edge, [from, to]) in BEHIND {
        let house = houses.iter().find(|house| house.id == id).unwrap();
        let (base, eave) = building_verticals(house);
        let before = plan_facade_openings(house, None, base, eave);
        let mut after = plan_facade_openings(house, None, base, eave);
        wall_up(house, &mut after);
        let windows = |all: &[Vec<FacadeOpening>]| {
            let own = all[edge].iter();
            let own = own.filter(|o| matches!(o.kind, OpeningKind::Window { .. }));
            own.filter(|o| (from..to).contains(&o.along)).count()
        };
        assert!(windows(&before) > 0, "{id} has none there");
        assert_eq!(windows(&after), 0, "{id}");
        for other in (0..before.len()).filter(|&other| other != edge) {
            assert_eq!(before[other].len(), after[other].len(), "{id}");
        }
    }
}

#[test]
fn the_rain_ends_at_the_tiles() {
    let houses = pack::houses(false);
    for climbs in [false, true] {
        let corners = || tiles(climbs).into_iter().flatten().map(|at| at.xz());
        assert!(corners().count() > 300);
        assert!(corners().all(|at| OVER.inflate(-1.0).contains(at)));
        for house in &houses {
            let stands = house.stands(climbs);
            // The highest solid is the house itself, and its middle is under the roof.
            let high = |a: &f32, b: &f32| a.total_cmp(b);
            let top = house
                .form
                .solids
                .iter()
                .map(|s| s.high)
                .max_by(high)
                .unwrap();
            let body = house.form.solids.iter().find(|s| s.high == top).unwrap();
            let middle = body.ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>();
            let at = middle / body.ring.len() as f32 + stands.xz();
            let y = roof(at.x, at.y, climbs);
            let y = y.unwrap_or_else(|| panic!("{} has no roof", house.form.house));
            let over = y - stands.y;
            assert!((3.0..17.0).contains(&over), "{}: {over}", house.form.house);
        }
        // The lane is open to the sky, and so is all beyond.
        for [x, z] in [[-262.6, -193.9], [-295.5, -213.6], [0.0, 0.0]] {
            assert_eq!(roof(x, z, climbs), None, "{x} {z}");
        }
    }
}
