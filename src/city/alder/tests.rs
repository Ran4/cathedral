use super::*;
use crate::{
    city::{
        RoofKind, WallKind, building_tint, building_verticals, create_materials, plan,
        point_in_polygon, roof_kind, segment_distance_squared, terrain_trial::View,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use bevy::math::{vec2, vec3};
use cathedral_sim::NavData;
use std::collections::BTreeMap;

const NETS: [(&str, &str, &[u8]); 2] = [
    (
        "level",
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    ),
    (
        "terraces",
        include_str!("../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../assets/world/terraces/navigation.bin"),
    ),
];
/// Half as broad as the player, with a little to spare, and how high they step.
const BODY: f32 = 0.34;
const STEP: f32 = 0.22;
/// Whoever walks keeps to the right, by up to this share of the room beside the way.
const LANE: f64 = 0.7;

/// Runs in both cities, with the height of the street and the floors of the place.
fn in_both(check: impl Fn(&str, &dyn Fn(Vec2) -> f32, &Heights)) {
    check("level", &|_| 0., &Heights::new(|_| 0.));
    let view = View::terraces();
    let heights = Heights::new(|id| view.town_lift(id));
    check("terraces", &|at| view.ground(at), &heights);
}

fn raised(solids: Vec<Solid>, by: f32) -> impl Iterator<Item = Solid> {
    let up = move |(ring, y): Solid| (ring, y.map(|y| y + by));
    solids.into_iter().map(up)
}

/// All that stands on the ground, in the heights of the city.
fn standing(street: &dyn Fn(Vec2) -> f32, heights: &Heights) -> Vec<Solid> {
    let floor = heights.yard.first;
    let goods = solids::goods(heights.yard, &|at| street(at) - floor);
    raised(solids::stair(), heights.bridge)
        .chain(raised(goods, floor))
        .collect()
}

/// All that lies over the lanes.
fn hanging(heights: &Heights) -> Vec<Solid> {
    let yard = raised(solids::overhead(heights.yard), heights.yard.first);
    raised(solids::span(), heights.bridge).chain(yard).collect()
}

/// How far a place is from a solid, and 0 in it.
fn from_solid(p: Vec2, ring: &[[f32; 2]; 4]) -> f32 {
    if point_in_polygon(p, ring) {
        return 0.;
    }
    (0..4)
        .map(|i| segment_distance_squared(p, ring[i].into(), ring[(i + 1) % 4].into()).sqrt())
        .fold(f32::MAX, f32::min)
}

fn between(a: Vec2, b: Vec2) -> impl Iterator<Item = Vec2> {
    let n = (a.distance(b) / 0.2).ceil().max(1.) as usize;
    (0..=n).map(move |i| a.lerp(b, i as f32 / n as f32))
}

#[test]
fn every_face_is_sound_and_turned_the_way_it_is_lit() {
    in_both(|city, street, heights| {
        let floor = heights.yard.first;
        let mut all = 0;
        for mut works in carved(&|at| street(at) - floor, heights.yard) {
            for (k, part) in works.batches().into_iter().enumerate() {
                let mesh = &part.mesh;
                assert!(!mesh.is_empty(), "{city}: {k}");
                assert_eq!(mesh.positions.len(), mesh.colors.len());
                for value in mesh.positions.iter().chain(&mesh.normals).flatten() {
                    assert!(value.is_finite(), "{city}: {k}");
                }
                assert!(mesh.uvs.iter().flatten().all(|v| v.is_finite()), "{k}");
                assert!(
                    mesh.colors.iter().flatten().all(|v| (0.0..6.).contains(v)),
                    "{city}: {k}"
                );
                for t in mesh.indices.chunks_exact(3) {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
                    let at = |i: usize| Vec3::from_array(mesh.positions[i]);
                    let face = (at(b) - at(a)).cross(at(c) - at(a));
                    let lit = [a, b, c].map(|i| Vec3::from_array(mesh.normals[i]));
                    let turned = face.length() > 1e-6 && face.dot(lit[0] + lit[1] + lit[2]) <= 0.;
                    assert!(!turned, "{city}: {k} at {}", at(a));
                }
                all += mesh.indices.len() / 3;
            }
        }
        println!("ALDER {city} triangles={all}");
        assert!((100_000..160_000).contains(&all), "{city}: {all}");
    });
}

/// Whatever stops the player can be seen, and nothing is drawn anywhere else than here: the
/// yard and the bridge once had parts on the wrong side of a wall, or at twice the height.
#[test]
fn what_one_sees_is_what_stops_one() {
    in_both(|city, street, heights| {
        let floor = heights.yard.first;
        let works = carved(&|at| street(at) - floor, heights.yard);
        let lifts = [heights.bridge, floor];
        let mut drawn = Vec::new();
        for (mut works, lift) in works.into_iter().zip(lifts) {
            for part in works.batches() {
                let places = part.mesh.positions.iter();
                drawn.extend(places.map(|p| Vec3::from_array(*p) + Vec3::Y * lift));
            }
        }
        for p in &drawn {
            let bridge = (-254.6..-242.4).contains(&p.x) && (-257.4..-234.9).contains(&p.z);
            let yard = (-291.2..-257.).contains(&p.x) && (-310.3..-257.4).contains(&p.z);
            assert!(bridge || yard, "{city}: something is drawn at {p}");
            let over = p.y - street(p.xz());
            assert!(
                (-2.6..14.6).contains(&over),
                "{city}: {p} is {over} m over the street"
            );
        }
        for (ring, y) in standing(street, heights)
            .into_iter()
            .chain(hanging(heights))
        {
            let here = |p: &&Vec3| {
                y[0] - 0.2 < p.y && p.y < y[1] + 0.2 && from_solid(p.xz(), &ring) < 0.16
            };
            let seen = drawn.iter().filter(here).count();
            assert!(seen >= 4, "{city}: {seen} corners at {ring:?} {y:?}");
        }
    });
}

/// Nobody's way goes through the goods, the posts or the stair, in either city. Neither does
/// the way to a place where somebody stands.
#[test]
fn what_stands_here_is_in_nobodys_way() {
    let view = View::terraces();
    for (city, json, bits) in NETS {
        let climbs = city == "terraces";
        let street = |at: Vec2| if climbs { view.ground(at) } else { 0. };
        let heights = Heights::new(|id| if climbs { view.town_lift(id) } else { 0. });
        let solids = standing(&street, &heights);
        let low: Vec<&Solid> = solids
            .iter()
            .filter(|(ring, y)| {
                let foot = street(ring[0].into());
                y[0] < foot + WALK_BAND_HI && y[1] > foot + 0.05
            })
            .collect();
        assert!(low.len() > 40, "{city}: {}", low.len());
        let clear = |a: Vec2, b: Vec2, room: f32, who: &str| {
            let free = |p: Vec2| low.iter().all(|(ring, _)| from_solid(p, ring) >= room);
            for p in between(a, b) {
                assert!(free(p), "{city}: {who} meets something at {p}");
            }
        };
        let near = |p: Vec2| (-300.0..-225.).contains(&p.x) && (-330.0..-225.).contains(&p.y);
        let xz = |p: [f64; 2]| vec2(p[0] as f32, p[1] as f32);
        let nav = NavData::from_parts(json, bits).unwrap();
        let mut ways = 0;
        for (node, edges) in nav.adjacency().iter().enumerate() {
            let from = xz(nav.node_xz(node));
            for edge in edges.iter().filter(|edge| edge.to > node) {
                let to = xz(nav.node_xz(edge.to));
                if near(from) || near(to) {
                    let room = LANE * (edge.half_width_m - 0.35).max(0.) + 0.35;
                    clear(from, to, room as f32, "a walker");
                    ways += 1;
                }
            }
        }
        let mut places = 0;
        for patch in &nav.resident_places().patches {
            let spots: Vec<Vec2> = patch.spots.iter().map(|spot| xz(spot.xz)).collect();
            if !near(spots[0]) {
                continue;
            }
            for spot in &spots {
                clear(*spot, *spot, 0.4, &patch.id);
                clear(spots[0], *spot, 0.36, &patch.id);
                places += 1;
            }
            for path in [&patch.graph_path, &patch.home_path] {
                for pair in path.windows(2) {
                    clear(xz(pair[0]), xz(pair[1]), 0.36, &patch.id);
                }
            }
        }
        assert!(ways > 60 && places > 50, "{city}: {ways} {places}");
        // Where the salt-carter of the case has the cart.
        let cart = vec2(-274., -292.6);
        clear(cart, cart, 0.8, "the carter");
        // The counter-example: there is no way through the pier.
        let pier = yard::spot(5.6, 9.5);
        assert!(low.iter().any(|(ring, _)| from_solid(pier, ring) == 0.));
    }
}

/// Whoever walks upright, or drives a loaded cart, gets through under all of it.
#[test]
fn everything_else_is_over_peoples_heads() {
    in_both(|city, street, heights| {
        for (ring, y) in hanging(heights) {
            let [a, b, c, d] = ring.map(Vec2::from);
            for i in 0..=36 {
                let (s, t) = ((i % 6) as f32 / 5., (i / 6) as f32 / 6.);
                let p = a.lerp(b, s).lerp(d.lerp(c, s), t);
                let over = y[0] - street(p);
                assert!(over > 2.25, "{city}: {over} m over {p}");
            }
        }
    });
}

/// From the Green up the outside stair, over the landing and in to the wall of the warehouse.
#[test]
fn the_player_can_walk_up_on_to_the_bridge() {
    in_both(|city, street, heights| {
        let mut all = standing(street, heights);
        all.extend(hanging(heights));
        let middle = (bridge::STAIR_X[0] + bridge::STAIR_X[1]) / 2.;
        let on = |x: f32, s: f32| bridge::at(x, 0., s).xz();
        let way = [
            on(middle, bridge::STAIR[1] + 1.),
            on(middle, 13.4),
            on(0., 12.),
            on(0., 1.),
        ];
        let mut feet = street(way[0]);
        for pair in way.windows(2) {
            let n = (pair[0].distance(pair[1]) / 0.04) as usize;
            for i in 0..=n {
                let p = pair[0].lerp(pair[1], i as f32 / n as f32);
                let under = all.iter().filter(|(ring, _)| from_solid(p, ring) < 0.3);
                let tops = under.map(|(_, y)| y[1]).filter(|top| *top <= feet + STEP);
                feet = tops.fold(street(p), f32::max);
                for (ring, y) in &all {
                    let beside = y[1] <= feet + STEP || y[0] >= feet + 1.82;
                    let clear = beside || from_solid(p, ring) > BODY - 0.01;
                    assert!(
                        clear,
                        "{city}: {ring:?} {y:?} stops the player at {p}, {feet}"
                    );
                }
            }
        }
        let floor = heights.bridge + bridge::FLOOR;
        assert!(
            (feet - floor).abs() < 0.001,
            "{city}: {feet} is not {floor}"
        );
    });
}

/// People wait out the rain at most seven metres from the middle of the old house, before the
/// wall of the warehouse. The bridge or a sail is over each of them.
#[test]
fn the_sails_and_the_bridge_cover_those_who_wait_out_the_rain() {
    let mut span = Works::new();
    bridge::build(&mut span);
    let roofs: Vec<[Vec3; 3]> = [&span.cloth.mesh, &span.wood.mesh]
        .into_iter()
        .flat_map(|mesh| {
            let corner = |i: &u32| Vec3::from_array(mesh.positions[*i as usize]);
            mesh.indices
                .chunks_exact(3)
                .map(move |t| [corner(&t[0]), corner(&t[1]), corner(&t[2])])
        })
        .collect();
    let middle = vec2(-248.5, -257.6);
    let mut asked = 0;
    for i in 0..24 {
        for j in 0..14 {
            let p = vec2(-254. + 0.48 * i as f32, -256.2 + 0.41 * j as f32);
            if p.distance(middle) > 7. || p.y > -250.6 {
                continue;
            }
            asked += 1;
            let covered = roofs.iter().any(|piece| {
                let ring = piece.map(|p| [p.x, p.z]);
                point_in_polygon(p, &ring) && piece.iter().all(|p| p.y > 2.3)
            });
            assert!(covered, "the rain falls on {p}");
        }
    }
    assert!(asked > 200, "{asked}");
}

/// The windows behind the new walls are gone, and the doors and the others are left.
#[test]
fn no_window_is_left_behind_a_wall() {
    let city = plan::load();
    let doors = crate::city::door_edges();
    for (house, edge, along, y) in HIDDEN {
        let building = city.buildings.iter().find(|b| b.id == house).unwrap();
        let (base, eaves) = crate::city::building_verticals(building);
        let door = doors.get(house).copied();
        let mut openings = crate::city::plan_facade_openings(building, door, base, eaves);
        let count = |all: &[Vec<FacadeOpening>]| all.iter().map(Vec::len).sum::<usize>();
        let before = count(&openings);
        wall_up(building, &mut openings);
        let after = count(&openings);
        assert!(
            after < before && after + 8 > before,
            "{house}: {before} {after}"
        );
        let is_door = |o: &FacadeOpening| !matches!(o.kind, OpeningKind::Window { .. });
        assert_eq!(openings.iter().flatten().filter(|o| is_door(o)).count(), 1);
        for o in openings[edge].iter().filter(|o| !is_door(o)) {
            assert!(!behind(o, along, y), "{house}: a window at {}", o.along);
        }
    }
}

/// The triangles of a mesh.
fn faces(mesh: &MeshData) -> Vec<[Vec3; 3]> {
    let corner = |i: u32| Vec3::from_array(mesh.positions[i as usize]);
    let faces = mesh.indices.chunks_exact(3);
    faces.map(|t| [t[0], t[1], t[2]].map(corner)).collect()
}

/// The height of the topmost of these faces over a place.
fn top(faces: &[[Vec3; 3]], at: Vec2) -> Option<f32> {
    let over = faces.iter().filter_map(|&[a, b, c]| {
        let [ab, ac, ap] = [(b - a).xz(), (c - a).xz(), at - a.xz()];
        let area = ab.perp_dot(ac);
        if area.abs() < 1e-6 {
            return None;
        }
        let [v, w] = [ap.perp_dot(ac) / area, ab.perp_dot(ap) / area];
        let inside = v >= -1e-4 && w >= -1e-4 && v + w <= 1. + 1e-4;
        inside.then_some(a.y + (b.y - a.y) * v + (c.y - a.y) * w)
    });
    over.max_by(f32::total_cmp)
}

/// The pale shingles of before lay on a green roof and on a red one.
#[test]
fn the_lofts_have_the_tiles_of_their_warehouse() {
    let city = plan::load();
    let house = |id: &str| city.buildings.iter().find(|b| b.id == id).unwrap();
    let mut colours = Vec::new();
    for (id, lofts) in [(FOURTH, 2), (FIRST, 1), (SECOND, 0)] {
        let building = house(id);
        assert_eq!(roof_kind(building), RoofKind::Terracotta, "{id}");
        let tint = building_tint(building);
        let colour = roofs::brush(building, RoofKind::Terracotta, tint);
        let mut tiles = MeshData::default();
        tile_lofts(building, &mut tiles, colour);
        assert_eq!(tiles.is_empty(), lofts == 0, "{id}");
        // Each side of a roof is so many times lighter or darker, and no other colour.
        let shades = [1., 0.92, 0.6].map(|shade| colour.map(|c| c * shade));
        for own in &tiles.colors {
            let like = |shade: &[f32; 3]| (0..3).all(|k| (own[k] - shade[k]).abs() < 1e-5);
            assert!(shades.iter().any(like), "{id}: {own:?} is not {colour:?}");
        }
        for t in tiles.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(tiles.positions[i as usize]));
            let lit = t.iter().map(|&i| Vec3::from(tiles.normals[i as usize]));
            let turn = (b - a).cross(c - a).dot(lit.sum());
            assert!(turn > 0., "{id}: a tile looks in at {a}");
        }
        // The brush is that of the great roof beside it.
        let (_, eaves) = building_verticals(building);
        let raised = roofs::raise(building, &building.polygon, eaves).unwrap();
        let (mut walls, mut roofs, mut frames) =
            (BTreeMap::new(), BTreeMap::new(), MeshData::default());
        let batches = roofs::Batches {
            walls: &mut walls,
            roofs: &mut roofs,
            frames: &mut frames,
        };
        raised.draw(
            building,
            (RoofKind::Terracotta, WallKind::Plaster),
            tint,
            batches,
        );
        let great = roofs[&RoofKind::Terracotta].colors[0];
        for k in 0..3 {
            assert!((great[k] - colour[k]).abs() < 1e-5, "{id}: {great:?}");
        }
        colours.push(colour);
    }
    // Control: these two could not be taken for one another.
    let [green, red, _] = colours[..] else {
        panic!("three houses")
    };
    assert!(red[0] / red[1] > 1.5 * green[0] / green[1]);
}

/// The plate on the sides of the lofts once lay on top of the shingles.
#[test]
fn no_timber_of_a_loft_comes_up_through_its_tiles() {
    for (i, loft) in walls::LOFTS.iter().enumerate() {
        let mut works = Works::new();
        walls::gabled(&mut works, loft, walls::grain(i));
        assert!(works.roof.mesh.is_empty(), "{i}: shingles");
        let mut tiles = Carving::new(roofs::PICTURE_M);
        walls::tiled(&mut tiles, i, [1.; 3]);
        let [wood, lime, tiles] = [&works.wood.mesh, &works.lime.mesh, &tiles.mesh].map(faces);
        let wall = loft.wall();
        let above = |u: f32, d: f32| {
            let at = wall.at(u, 0., loft.reach + d).xz();
            let cover = top(&tiles, at).unwrap_or_else(|| panic!("{i} is open at {u}, {d}"));
            [&wood, &lime].map(|part| top(part, at).is_some_and(|y| y > cover))
        };
        let across = || (-20..=20).map(|k| k as f32 / 20. * (loft.half + 0.32));
        for d in (0..=28).map(|k| 0.34 - loft.reach * k as f32 / 28.) {
            for u in across() {
                assert_eq!(above(u, d), [false; 2], "{i}: at {u}, {d}");
            }
        }
        // Control: the board along the edge of the roof does stand up over it.
        assert!(across().filter(|&u| above(u, 0.42)[0]).count() > 20, "{i}");
    }
}

/// What is small fades far away, and the shader measures that from its zero.
#[test]
fn whoever_stands_at_either_end_sees_all_of_it() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let world = app.world_mut();
    let assets = world.resource::<AssetServer>().clone();
    let city = create_materials(&assets, &mut Assets::default(), &mut Assets::default());
    let masonry = coswald::Stuff::new(&assets, &mut Assets::default());
    spawn(
        &mut world.commands(),
        &mut Assets::default(),
        &assets,
        &mut Assets::default(),
        &city,
        &masonry,
        &|_| 0.,
        &|_| 0.,
    );
    world.flush();
    let (mut names, mut fading) = (Vec::new(), 0);
    let mut all = world.query::<(&Name, &Transform, Option<&VisibilityRange>)>();
    for (name, place, fade) in all.iter(world) {
        if let Some(fade) = fade {
            for eye in [vec3(-233.5, 1.65, -245.5), vec3(-273.7, 1.65, -326.)] {
                let far = place.translation.distance(eye);
                assert!(far < fade.end_margin.start, "{name} is gone at {far} m");
            }
            fading += 1;
        }
        names.push(name.as_str().to_owned());
    }
    assert_eq!((names.len(), fading), (10, 3));
    // It hangs over the lane, and nobody walks into it.
    let lantern = bridge::LANTERN[1] - works::CAGE;
    assert!(lantern > WALK_BAND_HI + WALK_BAND_LO + 1., "{lantern}");
}
