use super::*;
use crate::{
    city::{pack::Solid, plan, point_in_polygon, segment_distance_squared},
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use cathedral_sim::NavData;

/// The player is a square of this half breadth, so high, and steps up on so much.
const HALF: f32 = 0.352;
const TALL: f32 = 1.8;
const STEP: f32 = 0.22;

fn cities() -> [(&'static str, Option<View>); 2] {
    [("level", None), ("terraces", Some(View::terraces()))]
}

/// The walking nets of the two cities, in the same order.
const NETS: [(&str, &[u8]); 2] = [
    (
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    ),
    (
        include_str!("../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../assets/world/terraces/navigation.bin"),
    ),
];

fn warehouse() -> Building {
    let houses = plan::load().buildings;
    let mut houses = houses.into_iter();
    houses.find(|house| house.id == WAREHOUSE).unwrap()
}

/// The solids that stand on the square, on the map.
fn stands() -> Vec<Solid> {
    let mut solids = pack().solids;
    for [x, z] in solids.iter_mut().flat_map(|solid| &mut solid.ring) {
        *x += PLACE.x;
        *z += PLACE.y;
    }
    solids
}

/// The walls of the warehouse round its room.
fn walls() -> Vec<Solid> {
    let walls = told("shell").map(|line| {
        let (ring, [low, high]) = fronts::prism(&line);
        Solid { ring, low, high }
    });
    walls.collect()
}

/// How far a place is from an outline, and 0 in it.
fn from_ring(at: Vec2, ring: &[[f32; 2]]) -> f32 {
    if point_in_polygon(at, ring) {
        return 0.0;
    }
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let near = sides.map(|(&a, &b)| segment_distance_squared(at, a.into(), b.into()).sqrt());
    near.fold(f32::MAX, f32::min)
}

/// Does the player stand in this outline here?
fn touches(at: Vec2, ring: &[[f32; 2]]) -> bool {
    let corners = || ring.iter().copied().map(Vec2::from_array);
    let sides = corners().zip(corners().cycle().skip(1));
    let mut ways = sides.map(|(a, b)| (b - a).perp()).chain([Vec2::X, Vec2::Y]);
    ways.all(|way| {
        let reach = HALF * (way.x.abs() + way.y.abs());
        let along = corners().map(|corner| way.dot(corner - at));
        let (low, high) = along.fold((f32::MAX, f32::MIN), |(a, b), u| (a.min(u), b.max(u)));
        low < reach && high > -reach
    })
}

/// Goes from place to place, up every step on the way. Says how high it ends, or where it stops.
fn walk(way: impl Iterator<Item = Vec2>, solids: &[Solid]) -> Result<f32, Vec2> {
    let mut foot = 0.0_f32;
    for at in way {
        let here: Vec<_> = solids.iter().filter(|s| touches(at, &s.ring)).collect();
        let tops = here.iter().map(|solid| solid.high);
        foot = tops.filter(|top| *top <= foot + STEP).fold(0.0, f32::max);
        let stops = |s: &&Solid| s.low < foot + TALL && s.high > foot + STEP + 0.001;
        if here.iter().any(stops) {
            return Err(at);
        }
    }
    Ok(foot)
}

/// The corners of every triangle, by their number.
fn faces(batch: &Batch) -> impl Iterator<Item = [usize; 3]> + '_ {
    let faces = batch.mesh.indices.chunks_exact(3);
    faces.map(|face| [face[0], face[1], face[2]].map(|k| k as usize))
}

#[test]
fn the_pack_is_whole_and_every_face_looks_the_way_it_is_lit() {
    let Pack { batches, solids } = pack();
    assert!(solids.len() > 100, "{}", solids.len());
    let mut count = 0;
    for batch in &batches {
        let name = batch.name;
        let bare = name.strip_prefix(WARES).unwrap_or(name);
        let mut wrong = 0;
        for face in faces(batch) {
            let [a, b, c] = face.map(|k| Vec3::from_array(batch.mesh.positions[k]));
            let normal: Vec3 = face
                .map(|k| Vec3::from_array(batch.mesh.normals[k]))
                .iter()
                .sum();
            let way = (b - a).cross(c - a);
            assert!(way.is_finite() && a.length() < 60.0, "{name}: {a}");
            // The flames and the embers are seen from both sides.
            let turned = way.dot(normal) < 0.0 && way.length() > 1e-5;
            wrong += usize::from(turned && !["flame", "glow"].contains(&bare));
            count += 1;
        }
        assert_eq!(wrong, 0, "{name}: so many faces look away");
    }
    println!("GREEN {count} triangles, {} solids", solids.len());
    assert!((40_000..=60_000).contains(&count), "{count}");
}

/// The net of either city knows what stands here: it is closed there, every way goes round it, and
/// so does the way to a place where somebody stands. Those who sell on the square have room about
/// them.
#[test]
fn everybody_walks_round_what_stands_here() {
    /// Whoever walks keeps to the right, by up to this share of the room beside the way.
    const LANE: f64 = 0.7;
    /// The shoulder of a body. The net keeps the middle of each of its cells 0.35 m from what
    /// stands there, and a way over the corner of a cell comes nearer, here to 0.247 m.
    const SHOULDER: f32 = 0.24;
    /// By the ladder in the warehouse, and inside its gate.
    const ROOM: [Vec2; 2] = [vec2(-242.0, -260.5), vec2(-239.5, -261.7)];
    /// Herring, eels, wares and simples.
    const SELLERS: [Vec2; 4] = [
        vec2(-210.0, -254.0),
        vec2(-217.0, -257.0),
        vec2(-221.5, -251.5),
        vec2(-217.5, -245.5),
    ];
    let mut low = stands();
    low.retain(|solid| solid.low < WALK_BAND_HI && solid.high > 0.3);
    assert!(low.len() > 100, "{}", low.len());
    let free = |at: Vec2| {
        let from = low.iter().map(|solid| from_ring(at, &solid.ring));
        from.fold(f32::MAX, f32::min)
    };
    for at in SELLERS {
        assert!(free(at) > 1.0, "whoever sells at {at} has {}", free(at));
    }
    // Control: somebody in the middle of the fish hall.
    assert_eq!(free(PLACE + vec2(-13.0, 19.0)), 0.0);

    let xz = |p: [f64; 2]| vec2(p[0] as f32, p[1] as f32);
    let near = |p: Vec2| p.distance(PLACE) < 50.0;
    for ((name, _), (json, bits)) in cities().into_iter().zip(NETS) {
        let nav = NavData::from_parts(json, bits).unwrap();
        let clear = |a: Vec2, b: Vec2, room: f32, who: &str| {
            let steps = (a.distance(b) / 0.2).ceil().max(1.0) as usize;
            for at in (0..=steps).map(|k| a.lerp(b, k as f32 / steps as f32)) {
                let free = free(at);
                assert!(free >= room, "{name}: {who} at {at} has {free}, not {room}");
            }
        };
        let open = |at: Vec2| nav.is_walkable(at.x.into(), at.y.into());
        for solid in &low {
            let corners = solid.ring.iter().map(|&corner| Vec2::from(corner));
            let middle = corners.sum::<Vec2>() / solid.ring.len() as f32;
            assert!(!open(middle), "{name}: the net is open in {middle}");
        }
        assert!(ROOM.into_iter().all(open), "{name}: the warehouse is shut");
        let (mut ways, mut places) = (0, 0);
        for (node, edges) in nav.adjacency().iter().enumerate() {
            let from = xz(nav.node_xz(node));
            for edge in edges.iter().filter(|edge| edge.to > node) {
                let to = xz(nav.node_xz(edge.to));
                if near(from) || near(to) {
                    let lane = LANE * (edge.half_width_m - 0.35).max(0.0);
                    clear(from, to, lane as f32 + SHOULDER, "a walker");
                    ways += 1;
                }
            }
        }
        for patch in &nav.resident_places().patches {
            let spots: Vec<Vec2> = patch.spots.iter().map(|spot| xz(spot.xz)).collect();
            if !near(spots[0]) {
                continue;
            }
            for spot in &spots {
                clear(*spot, *spot, 0.4, &patch.id);
                clear(spots[0], *spot, SHOULDER, &patch.id);
                places += 1;
            }
            for path in [&patch.graph_path, &patch.home_path] {
                for pair in path.windows(2) {
                    clear(xz(pair[0]), xz(pair[1]), SHOULDER, &patch.id);
                }
            }
        }
        println!("GREEN {name} ways={ways} places={places}");
        assert!(ways > 20 && places > 10, "{name}: {ways} {places}");
    }
}

/// Those who work here wander about their place, some wait out the rain under the old awnings, and
/// four lamps stand round the middle of the square (`lamp_ring` in the round of the simulation).
#[test]
fn there_is_room_round_the_places_of_the_square() {
    let mut low = stands();
    low.retain(|solid| solid.low < WALK_BAND_HI && solid.high > 0.3);
    let free = |at: Vec2| {
        let from = low.iter().map(|solid| from_ring(at, &solid.ring));
        from.fold(f32::MAX, f32::min)
    };
    for ((name, _), (json, bits)) in cities().into_iter().zip(NETS) {
        let nav = NavData::from_parts(json, bits).unwrap();
        let at = |node: usize| {
            let [x, z] = nav.node_xz(node);
            vec2(x as f32, z as f32)
        };
        let place = nav.place("Maren's Green").expect("the square has a place");
        let room = free(at(place.node));
        assert!(room > 6.0, "{name}: {room}");
        for k in 0..4 {
            let turn = std::f32::consts::FRAC_PI_4 * (2 * k + 1) as f32;
            let lamp = at(607) + Vec2::from_angle(turn) * 11.0;
            assert!(
                free(lamp) > 0.3,
                "{name}: the lamp at {lamp}: {}",
                free(lamp)
            );
        }
    }
    // Under the awnings for the wares and the simples people stand up to two metres from here. Only
    // the posts of the new roof are among them.
    let broad = |solid: &&Solid| {
        let first = Vec2::from_array(solid.ring[0]);
        let mut others = solid.ring.iter().map(|&p| Vec2::from_array(p));
        others.any(|p| p.distance(first) > 0.3)
    };
    for at in [vec2(-221.375, -251.625), vec2(-217.375, -245.625)] {
        let near = low.iter().filter(broad);
        let near = near.map(|solid| from_ring(at, &solid.ring));
        let near = near.fold(f32::MAX, f32::min);
        assert!(near > 1.9, "{at}: {near}");
    }
}

/// The player walks up the steps into the fish hall, and through the gate into the warehouse.
#[test]
fn one_can_walk_into_the_hall_and_the_warehouse() {
    let mut solids = stands();
    let steps = (0..=70).map(|k| PLACE + vec2(-16.1, 11.0 + 0.1 * k as f32));
    assert_eq!(
        walk(steps, &solids),
        Ok(0.5),
        "the hall lies half a metre up"
    );
    // Control: beside the door there is the wall.
    let wall = (0..=70).map(|k| PLACE + vec2(-13.4, 11.0 + 0.1 * k as f32));
    assert!(walk(wall, &solids).is_err());

    solids.extend(walls());
    let house = warehouse();
    let [a, b] = [EDGE, EDGE + 1].map(|k| Vec2::from_array(house.polygon[k]));
    let along = (b - a).normalize();
    let into = -along.perp()
        * along
            .perp()
            .dot(a - Vec2::from_array(house.polygon[0]))
            .signum();
    let line = |u: f32| (0..=80).map(move |k| a + along * u + into * (0.1 * k as f32 - 3.0));
    assert_eq!(walk(line(middle()), &solids), Ok(0.0));
    assert!(
        walk(line(middle() - 4.0), &solids).is_err(),
        "through the wall"
    );
    // The frame of `carved.rs` is that of the wall.
    let place = own(a + along * 7.0 + into * 2.0);
    assert!(place.distance(vec2(7.0, 2.0)) < 0.01, "{place}");
    // The land does not come up through the floor of the room, nor lie far below it.
    let view = View::terraces();
    for (u, d) in [(-3.5, 1.0), (0.0, 0.2), (0.0, 4.0), (3.5, 8.0)] {
        let land = view.ground(a + along * (middle() + u) + into * d) - square(Some(&view));
        assert!((-0.05..0.045).contains(&land), "{u} {d}: {land}");
    }
}

/// The rest of the warehouse is as solid as it was, and the bake is told of the room.
#[test]
fn the_warehouse_is_open_only_where_its_room_is() {
    let house = warehouse();
    for (name, view) in cities() {
        let mut world = CollisionWorld::default();
        let solid = add_solids(&mut world, &house, [0.0, 9.45], view.as_ref());
        // In the city that climbs the room has a floor of its own.
        let count = walls().len() + 1 + usize::from(view.is_some());
        assert!(solid && world.len() == count, "{name}: {}", world.len());
        assert_eq!(rise(view.as_ref()) > 0.1, view.is_some(), "{name}");
    }
    // Whoever the city is, the walls fill the plan but for the two boxes.
    let around = walls();
    for k in 0..2_000 {
        let at = vec2(
            -258.0 + 21.0 * (k as f32 * 0.618_034).fract(),
            -286.4 + 29.6 * (k as f32 * 0.414_214).fract(),
        );
        if !point_in_polygon(at, &house.polygon) {
            continue;
        }
        let place = own(at);
        let open = |more: f32| {
            OPEN.into_iter().any(|[x0, z0, x1, z1]| {
                (x0 - more..=x1 + more).contains(&place.x)
                    && (z0 - more..=z1 + more).contains(&place.y)
            })
        };
        // Not where the two meet.
        if open(0.03) != open(-0.03) {
            continue;
        }
        let filled = around
            .iter()
            .any(|solid| solid.low < WALK_BAND_LO && point_in_polygon(at, &solid.ring));
        assert_eq!(filled, !open(0.0), "{at} {place}");
    }
    // Control: any other house is left alone.
    let mut other = house;
    other.id = "named_moorings_2".into();
    let mut world = CollisionWorld::default();
    assert!(!add_solids(&mut world, &other, [0.0, 9.0], None) && world.len() == 0);
}

/// Whatever is low and not flat on a wall stops a body.
#[test]
fn nothing_low_is_only_a_picture() {
    /// The leaves of the gate and their iron lie so close to the wall behind them.
    const FLAT_M: f32 = 0.2;
    let mut solids = stands();
    solids.extend(walls());
    let (mut found, mut loose) = (0, Vec::new());
    for batch in pack().batches {
        for p in batch.mesh.positions {
            if !(0.25..1.7).contains(&p[1]) {
                continue;
            }
            let at = PLACE + vec2(p[0], p[2]);
            let stops = |solid: &Solid| {
                (solid.low - 0.05..solid.high + 0.25).contains(&p[1])
                    && from_ring(at, &solid.ring) < FLAT_M
            };
            found += 1;
            if !solids.iter().any(stops) {
                loose.push((batch.name, p));
            }
        }
    }
    println!("GREEN {found} low corners, {} loose", loose.len());
    assert!(found > 10_000, "{found}");
    // The shaft of the wagon lies on the ground, and one steps over it.
    assert!(loose.len() < 60, "{}: {:?}", loose.len(), &loose[..8]);
}

#[test]
fn no_window_is_left_behind_the_gate_and_its_loft() {
    let house = warehouse();
    let window = |along: f32, center_y: f32| FacadeOpening {
        along,
        center_y,
        width: 0.9,
        height: 1.2,
        hash: 0,
        kind: OpeningKind::Window { shutters: false },
    };
    let row = || {
        vec![
            window(24.0, 1.6),
            window(20.0, 1.6),
            window(21.5, 7.8),
            window(10.0, 1.6),
        ]
    };
    for (name, view) in cities() {
        let mut openings = vec![row(), row(), row(), row()];
        wall_up(&house, &mut openings, view.as_ref());
        let left: Vec<f32> = openings[EDGE].iter().map(|opening| opening.along).collect();
        assert_eq!(left, [10.0], "{name}");
        assert_eq!(openings[0].len(), 4, "{name}: the other walls keep theirs");
        // But for those whose dark box would stand in the room.
        openings[EDGE + 1].extend([window(3.9, 1.8), window(7.7, 1.8), window(3.9, 8.2)]);
        wall_up(&house, &mut openings, view.as_ref());
        assert_eq!(openings[EDGE + 1].len(), 5, "{name}");
        let cut = cut(&house, &openings, view.as_ref()).unwrap();
        let gate = cut[EDGE].last().unwrap();
        assert!((gate.min_y() - rise(view.as_ref())).abs() < 0.001, "{name}");
        assert!(gate.max_y() > 4.2 && gate.width > 4.6, "{name}");
        // The beam over the ground floor ends on both sides of it.
        let frame = super::gate(&house, view.as_ref()).unwrap();
        let sides = frame.sides(3.1).expect("it is higher than that");
        assert!(sides[0] < 19.2 && sides[1] > 28.8, "{name}: {sides:?}");
        assert!(frame.sides(6.3).is_none(), "{name}");
    }
}

/// The rain ends on the roofs, and none of them is lower than what stands under it.
#[test]
fn the_rain_ends_on_the_roofs() {
    // In the hall, in a smoke shed, under the boards where wares are sold, and under the open sky.
    let dry = [
        vec2(-13.0, 17.0),
        vec2(-9.0, 29.0),
        vec2(-8.2, 3.0),
        vec2(-10.0, 12.0),
    ];
    for at in dry {
        let at = PLACE + at;
        let (high, material) = roof(at.x, at.y).expect("a roof");
        assert!(high > TALL && material != CoverMaterial::Open, "{at}");
    }
    // The last two are before the counter and behind the shortest of the lofts.
    let wet = [
        vec2(0.0, 0.0),
        vec2(-16.0, 7.6),
        vec2(-3.5, 9.5),
        vec2(-10.0, 11.0),
        vec2(-22.0, 22.5),
    ];
    for at in wet {
        let at = PLACE + at;
        assert!(roof(at.x, at.y).is_none(), "{at}");
    }
    // All the tiles of the new houses lie within them.
    let batches = pack().batches;
    let tiles = batches.iter().find(|batch| batch.name == "tile").unwrap();
    let [mut under, mut all] = [0, 0];
    for p in &tiles.mesh.positions {
        all += 1;
        under += usize::from(roof(PLACE.x + p[0], PLACE.y + p[2]).is_some());
    }
    println!("GREEN {under} of {all} corners of the tiles");
    assert!(under * 10 > all * 7, "{under} of {all}");
}

/// The racks in the place of those of the plan stand where they did.
#[test]
fn the_racks_of_the_plan_have_others_in_their_place() {
    let fixtures = plan::load().fixtures;
    let solids = stands();
    for id in RACKS {
        let rack = fixtures.iter().find(|fixture| fixture.id == id).unwrap();
        assert_eq!(rack.kind, "smoke_rack");
        let at = Vec2::from_array(rack.position);
        let near = solids.iter().map(|solid| from_ring(at, &solid.ring));
        assert!(near.fold(f32::MAX, f32::min) < 1.6, "{id}");
    }
}

/// The fires burn in the hall, and it smokes from every place that it should.
#[test]
fn it_burns_and_smokes() {
    assert_eq!(told("fire").count(), 2);
    assert_eq!([told("light").count(), told("lamp").count()], [3, 1]);
    for (name, view) in cities() {
        let smokes = smokes(view.as_ref());
        assert_eq!(smokes.len(), 16, "{name}");
        let level = square(view.as_ref());
        for smoke in &smokes {
            assert_eq!(smoke.seed % 4, 0);
            let over = smoke.top.y - level;
            assert!((0.8..18.0).contains(&over), "{name}: {}", smoke.top);
            assert!(
                smoke.top.xz().distance(PLACE) < 45.0,
                "{name}: {}",
                smoke.top
            );
        }
    }
}

/// The lanterns of the evening: each light burns in a glass, over everybody's heads and in no wall.
#[test]
fn every_lantern_of_the_evening_hangs_free_and_has_its_glass() {
    let batches = pack().batches;
    let glass = batches.iter().filter(|batch| batch.name == "lit");
    let glass: Vec<Vec3> = glass
        .flat_map(|batch| batch.mesh.positions.iter().map(|&p| p.into()))
        .collect();
    let solids = stands();
    let mut count = 0;
    for lamp in told("evening") {
        let [x, y, z, reach, strong] = lamp[..] else {
            panic!("a place, a reach and a strength: {lamp:?}");
        };
        let at = vec3(x - PLACE.x, y, z - PLACE.y);
        let near = glass.iter().map(|p| at.distance(*p));
        assert!(near.fold(f32::MAX, f32::min) < 0.2, "{at} has no glass");
        assert!((2.6..3.8).contains(&y), "{at}");
        assert!((4.0..=12.0).contains(&reach) && (0.5..=1.5).contains(&strong));
        let inside = |solid: &Solid| {
            (solid.low..solid.high).contains(&y) && from_ring(vec2(x, z), &solid.ring) < 0.1
        };
        assert!(!solids.iter().any(inside), "{at} is in a wall");
        count += 1;
    }
    assert_eq!(count, 3);
}
