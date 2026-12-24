use super::*;
use crate::{
    city::{
        bell_square, carved::Footprints, create_materials, pack::Solid, plan, point_in_polygon,
        reactive_materials, segment_distance_squared,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
    ground::City,
    smart_actors::WorldClockState,
    weather::{WeatherPlugin, WeatherSettings},
};
use bevy::{image::ImageLoaderSettings, time::TimeUpdateStrategy};
use cathedral_sim::{
    Dog, NavData,
    dogs::{seed_pack, step_dogs},
};
use std::{
    collections::{BTreeSet, VecDeque},
    time::Duration,
};

/// Half the breadth of whoever plays, and how high a step they take.
pub(in crate::city) const BODY_M: f32 = 0.35;
const STEP_UP_M: f32 = 0.22;
/// Whoever works here wanders this far from the middle of the yard (`round.rs`: 0.1 m less than
/// `ROUND_ARRIVE_RADIUS_M`).
const WANDER_M: f32 = 5.9;
/// The heads of the tallest people.
const HEAD_M: f32 = 1.9;

pub(in crate::city) fn cities() -> [(City, Option<View>, NavData); 2] {
    let level = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    );
    [
        (City::Level, None, level.unwrap()),
        (
            City::Terraces,
            Some(View::terraces()),
            NavData::terraced().unwrap(),
        ),
    ]
}

/// The solids over the level yard, with their plans in the city.
fn solids() -> Vec<Solid> {
    let mut solids = pack().solids;
    for solid in &mut solids {
        for [x, z] in &mut solid.ring {
            (*x, *z) = (PLACE.x + *x, PLACE.y + *z);
        }
    }
    solids
}

fn meets_a_body(solid: &Solid) -> bool {
    solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI
}

/// What stops somebody who walks over the yard at this place.
pub(in crate::city) fn stands_at(x: f32, z: f32) -> bool {
    thread_local! {
        static STANDING: Vec<Solid> = solids().into_iter().filter(meets_a_body).collect();
    }
    STANDING.with(|all| all.iter().any(|s| away(&s.ring, vec2(x, z)) < 0.001))
}

/// The solids of the level city without those that came after the bake. Every one of them must
/// be there, once. When the streets are baked anew the file has them, and nothing is taken.
pub(in crate::city) fn before_the_work(mut built: Footprints, baked: &Footprints) -> Footprints {
    for solid in solids().into_iter().filter(meets_a_body) {
        if baked.contains(&solid.ring) {
            continue;
        }
        let at = built.iter().position(|ring| *ring == solid.ring);
        built.remove(at.unwrap_or_else(|| panic!("{:?} stops nobody", solid.ring)));
    }
    built
}

/// How far a place is from a convex plan.
pub(in crate::city) fn away(ring: &[[f32; 2]], at: Vec2) -> f32 {
    if point_in_polygon(at, ring) {
        return 0.0;
    }
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let near = sides.map(|(&a, &b)| segment_distance_squared(at, a.into(), b.into()));
    near.fold(f32::MAX, f32::min).sqrt()
}

/// How near a way comes to a plan.
pub(in crate::city) fn beside(ring: &[[f32; 2]], [a, b]: [Vec2; 2]) -> f32 {
    let steps = (a.distance(b) / 0.05).ceil().max(1.0) as usize;
    let places = (0..=steps).map(|k| a.lerp(b, k as f32 / steps as f32));
    places.map(|at| away(ring, at)).fold(f32::MAX, f32::min)
}

#[test]
fn the_pack_is_whole_and_every_face_looks_the_way_it_is_lit() {
    let pack = pack();
    let names: Vec<_> = pack.batches.iter().map(|batch| batch.name).collect();
    let wanted = [
        "oak", "stone", "fine", "tile", "rope", "iron", "glow", "cloth", "lime", "mud", "earth",
    ];
    assert_eq!(names, wanted);
    let (mut faces, mut shadows) = (0, 0);
    for Batch {
        name,
        mesh,
        tangents,
    } in &pack.batches
    {
        let count = mesh.positions.len();
        let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
        assert!(count > 0 && others == [count; 3] && tangents.len() == count);
        let places = mesh.positions.iter().flatten();
        assert!(
            places
                .chain(mesh.uvs.iter().flatten())
                .all(|v| v.is_finite())
        );
        for (normal, tangent) in mesh.normals.iter().zip(tangents) {
            let along = Vec4::from(*tangent);
            assert!(along.w.abs() == 1.0 && along.xyz().dot((*normal).into()).abs() < 0.05);
        }
        let mut turned = 0;
        for face in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
            turned += usize::from((b - a).cross(c - a).dot(normals.sum()) <= 0.0);
        }
        // Where a carved edge is steepest the light rolls over it a little.
        let share = match *name {
            "fine" | "lime" => 100,
            _ => 1_000,
        };
        assert!(
            turned * share <= mesh.indices.len() / 3,
            "{name}: {turned} turned"
        );
        faces += mesh.indices.len() / 3;
        if ["oak", "stone", "tile"].contains(name) {
            shadows += mesh.indices.len() / 3;
        }
    }
    // The place may cost a fifth of a millisecond.
    println!("COSWALD triangles={faces} shadows={shadows}");
    assert!((60_000..160_000).contains(&faces), "{faces} triangles");
    assert!(shadows < 105_000, "{shadows} in the shadow map");
}

#[test]
fn a_relief_is_read_as_numbers() {
    let mut settings = ImageLoaderSettings::default();
    assert!(settings.is_srgb, "nobody has to say it any more");
    numbers(&mut settings);
    assert!(!settings.is_srgb);
}

/// By night there is only the light of the shade to mirror, and with as much as by day the
/// puddles shone blue.
#[test]
fn the_puddles_mirror_the_day_and_not_the_night() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ClearColor>()
        .init_resource::<GlobalAmbientLight>()
        .add_plugins(WeatherPlugin::new(WeatherSettings {
            volumetric_fog: false,
            quality: "low".into(),
            ..default()
        }));
    let world = app.world_mut();
    let mud = world.resource_scope(|world, mut materials: Mut<Assets<StandardMaterial>>| {
        let server = world.resource::<AssetServer>();
        let city = create_materials(server, &mut materials, &mut Assets::default());
        let stuff = Stuff::new(server, &mut materials);
        let bridge = crate::city::tally::Stuff::new(server, &mut materials);
        let bells = bell_square::Stuff::new(server, &mut materials, &stuff);
        let chandlery = crate::city::wickmarket::Stuff::new(server, &mut materials);
        let reactive = reactive_materials(&city, &stuff, &bridge, &bells, &chandlery, &materials);
        world.insert_resource(reactive);
        stuff.mud
    });
    let mut at = |hour: f64, brightness: f64| {
        app.insert_resource(WorldClockState {
            present: true,
            fraction: hour / 24.0,
            brightness,
            ..default()
        });
        app.update();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        materials.get(&mud).unwrap().reflectance
    };
    let day = at(12.0, 1.0);
    assert!((0.15..0.25).contains(&day), "{day}");
    let night = at(22.0, 0.05);
    assert!(night < 0.12, "{night}");
    assert_eq!(at(12.0, 1.0), day);
}

/// What a puddle mirrors is the light of the shade, and that knows of no roof: those under the loft
/// looked like snow.
#[test]
fn no_water_stands_under_the_roof() {
    // How far in from the edge of the roof the mud still laps over the earthen floor.
    const LAP_M: f32 = 1.6;
    let pack = pack();
    let of = |wanted: &str| {
        let found = pack.batches.iter().find(|batch| batch.name == wanted);
        &found.unwrap().mesh
    };
    let deep = |[x, _, z]: [f32; 3]| {
        let at = vec2(x, z);
        let at = [at.dot(GABLE), at.dot(SIDE)];
        let side = |k: usize| (at[k] - ROOF[k][0]).min(ROOF[k][1] - at[k]);
        side(0).min(side(1))
    };
    let mud = of("mud");
    let corners = || mud.positions.iter().zip(&mud.colors);
    let wet = corners().filter(|(at, colour)| deep(**at) > LAP_M && colour[3] > 0.0);
    assert_eq!(wet.count(), 0);
    // Out in the yard it lies thick, and up to the drip of the eaves.
    assert!(corners().filter(|(_, colour)| colour[3] > 0.9).count() > 500);
    // The floor is whole, and covers all that the mud leaves.
    let floor = &of("earth").positions;
    let edges = floor.iter().map(|&at| deep(at));
    assert!(edges.clone().all(|deep| deep > -0.02));
    assert!(edges.filter(|deep| deep.abs() < 0.02).count() > 80);
}

/// The links of the street net near the yard, each with how much of its breadth has to be open.
/// People walk beside a link as far out as its half width. One way ends at nothing: it is only
/// there for whoever stands off the net in the west of the yard to find. It goes in at the gable
/// of the workshop and out at the far side, and a body has to have room on it.
fn ways(nav: &NavData) -> Vec<([Vec2; 2], f32)> {
    let links = nav.adjacency();
    let at = |node: usize| {
        let [x, z] = nav.node_xz(node);
        vec2(x as f32, z as f32)
    };
    let near = |node: usize| at(node).distance(vec2(214.0, 115.0)) < 60.0;
    let mut blind = BTreeSet::new();
    for end in (0..links.len()).filter(|&node| links[node].len() == 1 && near(node)) {
        let mut chain = vec![end];
        let mut next = Some(links[end][0].to);
        while let Some(node) = next {
            let last = *chain.last().unwrap();
            chain.push(node);
            let on = links[node].iter().find(|edge| edge.to != last);
            next = on.filter(|_| links[node].len() == 2).map(|edge| edge.to);
        }
        let pairs = || chain.windows(2).map(|pair| [pair[0], pair[1]]);
        let under = |[a, b]: [usize; 2]| {
            (0..=8).any(|k| {
                let p = at(a).lerp(at(b), k as f32 / 8.0);
                roof(p.x, p.y).is_some()
            })
        };
        if pairs().any(under) {
            blind.extend(pairs().flat_map(|[a, b]| [[a, b], [b, a]]));
        }
    }
    let mut ways = Vec::new();
    for node in (0..links.len()).filter(|&node| near(node)) {
        for edge in links[node].iter().filter(|edge| edge.to > node) {
            let room = match blind.contains(&[node, edge.to]) {
                true => BODY_M + 0.2,
                false => edge.half_width_m as f32,
            };
            ways.push(([at(node), at(edge.to)], room));
        }
    }
    ways
}

#[test]
fn everybody_walks_where_they_did() {
    let standing: Vec<_> = solids().into_iter().filter(|s| s.low < HEAD_M).collect();
    assert!(standing.len() > 60);
    for (city, _, nav) in cities() {
        let ways = ways(&nav);
        assert!(ways.len() > 60, "{city:?}: {} ways", ways.len());
        let blocks = |ring: &[[f32; 2]]| {
            let mut found = ways.iter().filter(|(way, room)| beside(ring, *way) < *room);
            found.next().copied()
        };
        for solid in &standing {
            let found = blocks(&solid.ring);
            assert!(found.is_none(), "{city:?}: {:?} in {found:?}", solid.ring);
        }
        // Control: a post in the lane beside the slab, and one in the way through the house.
        let post = |x: f32, z: f32| {
            [[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]].map(|[a, b]| [x + a, z + b])
        };
        assert!(blocks(&post(227.0, 104.0)).is_some());
        if city == City::Terraces {
            assert!(blocks(&post(202.0, 114.7)).is_some());
        }

        // The middle of the yard, where most of them work, and the places of the crowd.
        let post = nav.node_xz(nav.place("Coswald's Yard").unwrap().node);
        let post = vec2(post[0] as f32, post[1] as f32);
        for solid in &standing {
            assert!(away(&solid.ring, post) > WANDER_M + 0.3, "{:?}", solid.ring);
        }
        let mut spots = 0;
        for spot in nav.resident_places().patches.iter().flat_map(|p| &p.spots) {
            let at = vec2(spot.xz[0] as f32, spot.xz[1] as f32);
            spots += 1;
            assert!(standing.iter().all(|s| away(&s.ring, at) > 1.0), "{at}");
        }
        assert!(spots > 500);
        // Ewart Crake sits by the capital of the week, and comes from the street before it.
        let seat = vec2(239.625, 115.5);
        for from in [vec2(233.8, 103.9), vec2(237.125, 102.375)] {
            assert!(
                standing
                    .iter()
                    .all(|s| beside(&s.ring, [from, seat]) > BODY_M + 0.2)
            );
        }
    }
}

/// A dog goes wherever the street net is open, and it was baked when the yard was empty.
#[test]
fn the_dog_of_the_yard_goes_through_nothing() {
    let standing: Vec<_> = solids().into_iter().filter(|s| s.low < 1.0).collect();
    for (city, _, nav) in cities() {
        let through = |dog: Dog, steps: usize| {
            let mut dog = [dog];
            (0..steps).any(|_| {
                step_dogs(&mut dog, 0.25, &nav);
                let at = dog[0].position_m;
                let at = vec2(at.x as f32, at.z as f32);
                dog[0].is_moving() && standing.iter().any(|s| away(&s.ring, at) == 0.0)
            })
        };
        let mut pack = seed_pack(&nav).into_iter();
        let mut dog = pack.find(|dog| dog.id.as_str() == "dog_coswald").unwrap();
        // Some hundred strolls.
        assert!(!through(dog.clone(), 80_000), "{city:?}");
        // Control: the leash it had before.
        dog.leash_m = 32.0;
        assert!(through(dog, 400_000), "{city:?}");
    }
}

/// Buyers have room round the stalls, and the treadwheel turns clear.
#[test]
fn the_stalls_and_the_treadwheel_keep_their_room() {
    let plan = plan::load();
    // What lies on a heap is no nearer than the heap.
    let standing: Vec<_> = solids().into_iter().filter(|s| s.low < 1.0).collect();
    let mut stalls = 0;
    for fixture in plan
        .fixtures
        .iter()
        .filter(|f| f.id.starts_with("coswald_"))
    {
        let room = match fixture.kind.as_str() {
            "stall" => 0.9,
            "crane" => 3.0,
            _ => continue,
        };
        stalls += 1;
        let turn = Mat2::from_angle(-fixture.angle_deg.to_radians());
        let half = Vec2::from(fixture.size) * 0.5;
        for solid in &standing {
            let far = solid.ring.iter().all(|&corner| {
                let at = turn.transpose() * (Vec2::from(corner) - Vec2::from(fixture.position));
                (at.abs() - half).max_element() > room
            });
            assert!(far, "{:?} by {}", solid.ring, fixture.id);
        }
    }
    assert_eq!(stalls, 5);
}

/// Does a body at a place meet a convex solid? It does unless some side keeps them apart.
pub(in crate::city) fn meets(ring: &[[f32; 2]], at: Vec2) -> bool {
    let corners = || ring.iter().map(|&p| Vec2::from(p));
    let sides = corners().zip(corners().cycle().skip(1));
    let across = sides.map(|(a, b)| (b - a).perp().normalize());
    across.chain([Vec2::X, Vec2::Y]).all(|way| {
        let reach = BODY_M * (way.x.abs() + way.y.abs());
        let along = corners().map(|p| p.dot(way));
        let (low, high) = along.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let middle = at.dot(way);
        middle + reach > low + 1e-4 && middle - reach < high - 1e-4
    })
}

/// The places in and round the work where a body has room, and which of them can be walked to
/// from the middle of the yard.
fn pockets(all: &[Solid]) -> (Vec<Vec2>, usize) {
    const STEP_M: f32 = 0.1;
    const SIZE: [usize; 2] = [660, 680];
    let at = |i: usize, j: usize| vec2(178.0, 76.0) + vec2(i as f32, j as f32) * STEP_M;
    let mut free = vec![true; SIZE[0] * SIZE[1]];
    for solid in all {
        if solid.high < WALK_BAND_LO + STEP_UP_M || solid.low > WALK_BAND_HI {
            continue;
        }
        let corners = || solid.ring.iter().map(|&p| Vec2::from(p));
        let low = corners().fold(Vec2::MAX, Vec2::min) - BODY_M - at(0, 0);
        let high = corners().fold(Vec2::MIN, Vec2::max) + BODY_M - at(0, 0);
        let [low, high] = [low, high].map(|p| (p / STEP_M).max(Vec2::ZERO).as_uvec2());
        for i in low.x as usize..=(high.x as usize + 1).min(SIZE[0] - 1) {
            for j in low.y as usize..=(high.y as usize + 1).min(SIZE[1] - 1) {
                free[i * SIZE[1] + j] &= !meets(&solid.ring, at(i, j));
            }
        }
    }
    let start = 410 * SIZE[1] + 360;
    assert!(free[start]);
    let mut reached = vec![false; free.len()];
    reached[start] = true;
    let mut next = VecDeque::from([start]);
    while let Some(cell) = next.pop_front() {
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
                next.push_back(cell);
            }
        }
    }
    let shut = (0..free.len()).filter(|&cell| free[cell] && !reached[cell]);
    let shut = shut
        .map(|cell| at(cell / SIZE[1], cell % SIZE[1]))
        .collect();
    let under = (0..free.len()).filter(|&cell| {
        let p = at(cell / SIZE[1], cell % SIZE[1]);
        reached[cell] && roof(p.x, p.y).is_some()
    });
    (shut, under.count())
}

/// The stalls and the heaps of stone, which are solids of the city: along the axes, round the
/// turned box, as `add_rotated_box_collider` has them.
fn heaps() -> Vec<Solid> {
    let fixtures = plan::load().fixtures.into_iter();
    let heaps = fixtures.filter(|f| ["stall", "stone_stack"].contains(&f.kind.as_str()));
    heaps
        .map(|heap| {
            let (sin, cos) = heap.angle_deg.to_radians().sin_cos();
            let [w, d] = heap.size;
            let half = vec2(cos.abs() * w + sin.abs() * d, sin.abs() * w + cos.abs() * d) * 0.5;
            let [a, b] = [-half, half].map(|p| p + Vec2::from(heap.position));
            Solid {
                ring: vec![[a.x, a.y], [b.x, a.y], [b.x, b.y], [a.x, b.y]],
                low: 0.0,
                high: 1.3,
            }
        })
        .collect()
}

/// One can walk in under the loft and between the stones, and always out again.
#[test]
fn a_body_finds_its_way_out_from_everywhere() {
    let mut all = solids();
    all.extend(heaps());
    let (shut, under) = pockets(&all);
    // A cell or two between corners is no room.
    assert!(
        shut.len() < 12,
        "{} shut in, as {:?}",
        shut.len(),
        shut.first()
    );
    assert!(under > 4_000, "{under} open places under the roof");
    // Control: a ring of boards round the middle of the ground floor.
    let boards = |x0: f32, z0: f32, x1: f32, z1: f32| Solid {
        ring: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
        low: 0.0,
        high: 1.5,
    };
    all.extend([
        boards(196.0, 112.0, 206.0, 112.1),
        boards(196.0, 121.0, 206.0, 121.1),
        boards(196.0, 112.0, 196.1, 121.0),
        boards(205.9, 112.0, 206.0, 121.0),
    ]);
    assert!(pockets(&all).0.len() > 100);
}

/// Whatever is drawn where a body would go has a solid, or is thinner than a hand.
#[test]
fn nothing_low_is_only_a_picture() {
    const SKIN_M: f32 = 0.16;
    let pack = pack();
    let loose = |solids: &[Solid]| {
        let mut loose = Vec::new();
        for Batch { name, mesh, .. } in &pack.batches {
            if ["rope", "mud", "earth", "glow"].contains(name) {
                continue;
            }
            for &corner in &mesh.positions {
                let at = Vec3::from(corner) + vec3(PLACE.x, 0.0, PLACE.y);
                let stopped = |solid: &Solid| {
                    solid.low < at.y + SKIN_M
                        && at.y < solid.high + SKIN_M
                        && away(&solid.ring, at.xz()) < SKIN_M
                };
                if (0.4..HEAD_M).contains(&at.y) && !solids.iter().any(stopped) {
                    loose.push((*name, at));
                }
            }
        }
        loose
    };
    let mut all = solids();
    all.extend(heaps());
    let found = loose(&all);
    assert!(
        found.is_empty(),
        "{} loose, as {:?}",
        found.len(),
        &found[..found.len().min(12)]
    );
    // Without its solid the bench would be only a picture of one.
    all.retain(|solid| away(&solid.ring, vec2(235.6, 112.4)) > 0.0);
    assert!(loose(&all).len() > 100);
}

#[test]
fn the_work_stands_on_level_ground_in_both_cities() {
    for (city, view, _) in cities() {
        let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
        let level = ground(PLACE);
        for solid in solids().iter().filter(|s| s.low < 0.3) {
            for &corner in &solid.ring {
                let rise = ground(corner.into()) - level;
                // Only the scaffold in the west has the bank against its poles. They go deeper.
                let most = if corner[0] < 190.0 { 0.45 } else { 0.06 };
                assert!(
                    (-0.06..most).contains(&rise),
                    "{city:?}: {rise} at {corner:?}"
                );
            }
        }
    }
}

#[test]
fn the_rain_ends_on_the_tiles() {
    let pack = pack();
    let tiles = pack.batches.iter().find(|batch| batch.name == "tile");
    let mut covered = 0;
    for &corner in &tiles.unwrap().mesh.positions {
        let at = Vec3::from(corner) + vec3(PLACE.x, 0.0, PLACE.y);
        // Under them are only those of the hood over the hatch.
        if let Some(top) = roof(at.x, at.z).filter(|top| at.y > top - 1.0) {
            covered += 1;
            assert!(
                (at.y - top).abs() < 0.3,
                "tiles at {at} and the rain at {top}"
            );
        }
    }
    assert!(covered > 10_000, "{covered}");
    // Before the gable, and over the stage beside it, it rains.
    assert!(roof(212.6, 107.0).is_none() && roof(195.4, 108.0).is_none());
    // In the middle of the ground floor and of the loft nobody gets wet.
    assert!(roof(200.6, 119.4).is_some_and(|top| top > 7.0));
}

/// The lanterns that give light hang where the light comes from.
#[test]
fn every_light_has_its_lantern() {
    let pack = pack();
    let glow = pack.batches.iter().find(|batch| batch.name == "glow");
    let glass = &glow.unwrap().mesh.positions;
    for lamp in LAMPS {
        let plan = GABLE * lamp.x + SIDE * lamp.z;
        let at = vec3(plan.x, lamp.y, plan.y);
        let near = glass.iter().map(|&p| at.distance(p.into()));
        let near = near.fold(f32::MAX, f32::min);
        assert!(
            near < 0.35,
            "no lantern at {lamp}, the nearest is {near} off"
        );
    }
}
