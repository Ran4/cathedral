use super::*;
use crate::{
    city::{pack::Solid, segment_distance_squared},
    controller::WALK_BAND_HI,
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

/// The solids on the map, as high as the game has them.
fn stands(view: Option<&View>) -> Vec<Solid> {
    let level = ground(view);
    let mut solids = pack(view.is_some()).solids;
    for solid in &mut solids {
        for [x, z] in &mut solid.ring {
            *x += PLACE.x;
            *z += PLACE.y;
        }
        solid.low += level;
        solid.high += level;
    }
    solids
}

fn street(view: Option<&View>, at: Vec2) -> f32 {
    view.map_or(0.0, |view| view.ground(at))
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

/// Goes from place to place, up every step on the way. Says how high over the street it ends, or
/// where it stops.
fn walk(places: &[Vec2], solids: &[Solid], view: Option<&View>) -> Result<f32, Vec2> {
    let mut foot = street(view, places[0]);
    let mut last = places[0];
    for pair in places.windows(2) {
        let steps = (pair[0].distance(pair[1]) / 0.1).ceil() as usize;
        for k in 0..=steps {
            let at = pair[0].lerp(pair[1], k as f32 / steps as f32);
            let here: Vec<_> = solids.iter().filter(|s| touches(at, &s.ring)).collect();
            let tops = here.iter().map(|solid| solid.high);
            let tops = tops.filter(|top| *top <= foot + STEP);
            foot = tops.fold(street(view, at), f32::max);
            let stops = |s: &&Solid| s.low < foot + TALL && s.high > foot + STEP + 0.001;
            if here.iter().any(stops) {
                return Err(at);
            }
            last = at;
        }
    }
    Ok(foot - street(view, last))
}

#[test]
fn the_packs_are_whole_and_alike() {
    let [level, climbs] = [false, true].map(pack);
    assert_eq!(level.solids.len(), climbs.solids.len());
    let mut count = 0;
    for (batch, other) in level.batches.iter().zip(&climbs.batches) {
        // The same form stands on both grounds, corner for corner.
        assert_eq!(batch.name, other.name);
        assert_eq!(batch.mesh.indices, other.mesh.indices, "{}", batch.name);
        for Batch { name, mesh, .. } in [batch, other] {
            let corners = mesh.positions.len();
            assert!(corners > 0 && mesh.normals.len() == corners, "{name}");
            let mut turned = 0;
            for face in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
                assert!(a.is_finite() && a.length() < 60.0, "{name}: {a}");
                let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
                let normal = normals.sum::<Vec3>().normalize_or_zero();
                let way = (b - a).cross(c - a);
                turned += usize::from(way.length() > 1e-5 && way.normalize().dot(normal) < -0.1);
            }
            let triangles = mesh.indices.len() / 3;
            assert!(turned * 500 <= triangles, "{name}: {turned} look away");
        }
        count += batch.mesh.indices.len() / 3;
    }
    println!("WEST {count} triangles, {} solids", level.solids.len());
    // With the fronts about it there may be 60 000.
    assert!((25_000..=38_500).contains(&count), "{count}");
}

/// The player steps into the ruin where its wall is worn down and goes from room to room, and walks
/// up the blocks into the bridge.
#[test]
fn one_can_walk_into_the_ruin_and_up_into_the_bridge() {
    let ruin = [
        vec2(182.6, 309.6),
        vec2(181.87, 307.6),
        vec2(180.83, 304.78),
        vec2(179.15, 303.2),
        vec2(178.55, 301.45),
        vec2(176.7, 302.1),
    ];
    let bridge = [vec2(194.84, 295.15), vec2(202.2, 286.59)];
    // Controls: over the wall beside the gap, and up on the bridge from its side.
    let wall = [
        vec2(184.3, 309.0),
        vec2(183.54, 306.98),
        vec2(182.5, 304.17),
    ];
    let side = [vec2(195.0, 286.0), vec2(199.4, 289.84)];
    for (name, view) in cities() {
        let view = view.as_ref();
        let solids = stands(view);
        let room = walk(&ruin, &solids, view);
        assert!(room.is_ok_and(|high| high < 0.1), "{name}: {room:?}");
        let floor = walk(&bridge, &solids, view);
        let up = |high: f32| (0.7..1.3).contains(&high);
        assert!(floor.is_ok_and(up), "{name}: {floor:?}");
        assert!(walk(&wall, &solids, view).is_err(), "{name}");
        assert!(walk(&side, &solids, view).is_err(), "{name}");
    }
}

/// Whatever is low and hard stops a body. What grows does not.
#[test]
fn nothing_low_is_only_a_picture() {
    for (name, view) in cities() {
        let view = view.as_ref();
        let (solids, level) = (stands(view), ground(view));
        let (mut found, mut loose) = (0, Vec::new());
        for batch in pack(view.is_some()).batches {
            let bare = batch.name.strip_prefix(SMALL).unwrap_or(batch.name);
            if ["leaf", "rope", "dark", "glow"].contains(&bare) {
                continue;
            }
            for p in batch.mesh.positions {
                let p = on_the_map(&p, level);
                if !(0.3..1.7).contains(&(p.y - street(view, p.xz()))) {
                    continue;
                }
                let stops = |solid: &Solid| {
                    (solid.low - 0.05..solid.high + 0.3).contains(&p.y)
                        && from_ring(p.xz(), &solid.ring) < 0.25
                };
                found += 1;
                if !solids.iter().any(stops) {
                    loose.push((batch.name, p));
                }
            }
        }
        println!("WEST {name} {found} low corners, {} loose", loose.len());
        assert!(found > 10_000, "{name}: {found}");
        // A spade stands in a bed behind the fences, and some withies are a little higher than theirs.
        let some = &loose[..loose.len().min(8)];
        assert!(loose.len() < 150, "{name}: {}: {some:?}", loose.len());
    }
}

/// The net of either city knows what stands here: it is closed there, and every way goes round it.
/// Nothing stands before a door, and those who live here have their places left.
#[test]
fn everybody_walks_round_what_stands_here() {
    /// The shoulder of a body. The net keeps the middle of each of its cells 0.35 m from what
    /// stands there, and a way over the corner of a cell comes nearer.
    const SHOULDER: f32 = 0.24;
    let xz = |p: [f64; 2]| vec2(p[0] as f32, p[1] as f32);
    for ((name, view), (json, bits)) in cities().into_iter().zip(NETS) {
        let view = view.as_ref();
        let mut low = stands(view);
        low.retain(|solid| {
            let corners = solid.ring.iter().map(|&corner| Vec2::from(corner));
            let street = street(view, corners.sum::<Vec2>() / solid.ring.len() as f32);
            solid.low < street + WALK_BAND_HI && solid.high > street + 0.3
        });
        assert!(low.len() > 50, "{name}: {}", low.len());
        let free = |at: Vec2| {
            let from = low.iter().map(|solid| from_ring(at, &solid.ring));
            from.fold(f32::MAX, f32::min)
        };
        let near = |at: Vec2| at.distance(PLACE) < REACH_M;
        let nav = NavData::from_parts(json, bits).unwrap();
        let (mut ways, mut doors, mut places) = (0, 0, 0);
        for (node, edges) in nav.adjacency().iter().enumerate() {
            let from = xz(nav.node_xz(node));
            for edge in edges.iter().filter(|edge| edge.to > node) {
                let to = xz(nav.node_xz(edge.to));
                if !near(from) && !near(to) {
                    continue;
                }
                let steps = (from.distance(to) / 0.2).ceil().max(1.0) as usize;
                for at in (0..=steps).map(|k| from.lerp(to, k as f32 / steps as f32)) {
                    assert!(
                        free(at) >= SHOULDER,
                        "{name}: a walker at {at}: {}",
                        free(at)
                    );
                }
                ways += 1;
            }
        }
        for door in nav.doors() {
            let at = xz(nav.node_xz(door.node));
            if near(at) {
                assert!(free(at) > 0.5, "{name}: the door of {}", door.building);
                doors += 1;
            }
        }
        for patch in &nav.resident_places().patches {
            for spot in patch.spots.iter().map(|spot| xz(spot.xz)) {
                if near(spot) {
                    assert!(free(spot) >= 0.35, "{name}: {} at {spot}", patch.id);
                    places += 1;
                }
            }
        }
        println!("WEST {name} ways={ways} doors={doors} places={places}");
        assert!(ways > 20 && doors > 5, "{name}: {ways} {doors}");
        // Control: the hearth.
        assert_eq!(free(vec2(178.23, 303.88)), 0.0, "{name}");
    }
}

/// It is dry on the bridge, at her table and by the ropes, and wet between them.
#[test]
fn the_rain_ends_on_the_roofs() {
    let dry = [
        (vec2(197.5, 292.0), CoverMaterial::Tile),
        (vec2(176.1, 304.5), CoverMaterial::Timber),
        (vec2(183.3, 313.7), CoverMaterial::Timber),
    ];
    for (at, on) in dry {
        let (high, material) = roof(at.x, at.y).expect("a roof");
        assert!(high > TALL && material == on, "{at}: {high} {material:?}");
    }
    // The half of the bridge without tiles, the other room, the crossing, and somewhere else.
    for at in [
        vec2(201.5, 287.3),
        vec2(182.0, 303.5),
        vec2(192.0, 304.5),
        vec2(0.0, 0.0),
    ] {
        assert!(roof(at.x, at.y).is_none(), "{at}");
    }
}

/// Both of them smoke in the evening, and the light on the smoke goes when the smoke does.
#[test]
fn it_smokes_in_the_evening_and_not_at_night() {
    for (name, view) in cities() {
        let view = view.as_ref();
        let smokes = smokes(view);
        assert_eq!(smokes.len(), 2, "{name}");
        for smoke in &smokes {
            assert!(smoke.seed % 4 == 0 && smoke.early && !smoke.cold);
            let heat = |hour: f64| smoke::hearth_heat(hour / 24.0, smoke.seed, smoke.early);
            assert_eq!([12.0, 20.0, 23.0].map(heat), [1.0, 1.0, 0.0], "{name}");
        }
        let over = smokes
            .iter()
            .map(|smoke| smoke.top.y - street(view, smoke.top.xz()));
        let over: Vec<f32> = over.collect();
        assert!((9.0..10.0).contains(&over[0]), "{name}: {over:?}");
        assert!((1.0..2.0).contains(&over[1]), "{name}: {over:?}");
        let climbs = view.is_some();
        let counts = ["fire", "light", "evening", "chimney"].map(|word| told(word, climbs).count());
        assert_eq!(counts, [1; 4], "{name}");
        // The light is down in the flue.
        let glow = told("evening", climbs).next().unwrap();
        let glow = on_the_map(&glow, ground(view));
        assert!(glow.y < smokes[0].top.y - 0.4, "{name}: {glow}");
        assert!(glow.xz().distance(smokes[0].top.xz()) < 0.4, "{name}");
    }
}
