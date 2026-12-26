use super::*;
use crate::{
    city::{
        carved::Footprints,
        coswald::tests::{BODY_M, away, beside, cities, meets},
        plan, point_in_polygon,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
};
use cathedral_sim::{NavData, ShelterMap};
use std::collections::VecDeque;

/// The heads of the tallest people, and how high a step they take.
const HEAD_M: f32 = 1.9;
const STEP_UP_M: f32 = 0.22;
/// Whoever works in the court wanders this far from the street node where they have their post
/// (`round.rs`: 0.1 m less than `ROUND_ARRIVE_RADIUS_M`).
const WANDER_M: f32 = 5.9;
/// The way of the Lantern Road cart past the malt-house, as in `round/cart_road.rs`: through the
/// court in the level city, and by Fabric Way in the other. What its team wants on either side, and
/// how high its load is.
const CART: [&[[f32; 2]]; 2] = [
    &[
        [189.0, 95.75],
        [174.5, 110.25],
        [171.0, 111.75],
        [103.0, 111.0],
        [74.0, 99.5],
    ],
    &[[177.25, 80.5], [166.0, 76.5], [124.0, 71.5], [90.75, 67.5]],
];
const CART_M: f32 = 1.7;
const LOAD_M: f32 = 3.3;
/// What somebody carries on the head or the shoulder.
const BURDEN_M: f32 = 2.4;
/// The corner about which the loft is turned, which way its front goes from there, and how long it
/// is.
const LOFT: [Vec2; 2] = [vec2(121.2, 125.4), vec2(0.970_296, 0.241_922)];
const LOFT_M: f32 = 10.0;
/// How high its gallery is, and the landing of the stair.
const DECK_M: f32 = 4.0;

/// Whatever is wrong is told at once, for the next build is half an hour away.
#[derive(Default)]
struct Faults(Vec<String>);

impl Faults {
    fn ask(&mut self, holds: bool, what: impl FnOnce() -> String) {
        if !holds {
            self.0.push(what());
        }
    }

    fn none(self) {
        let all = self.0.iter().take(40);
        let all = all.fold(String::new(), |all, what| all + "\n  " + what);
        assert!(self.0.is_empty(), "{} faults:{all}", self.0.len());
    }
}

fn middle(ring: &[[f32; 2]]) -> Vec2 {
    ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / ring.len() as f32
}

fn boxed([x0, z0]: [f32; 2], [x1, z1]: [f32; 2], low: f32, high: f32) -> Solid {
    Solid {
        ring: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
        low,
        high,
    }
}

fn street(view: Option<&View>, at: Vec2) -> f32 {
    view.map_or(0.0, |view| view.ground(at))
}

/// From how far over the street a solid goes, and to how far, each where it is least good for who
/// walks there.
fn over_the_street(solid: &Solid, view: Option<&View>) -> [f32; 2] {
    let places = solid.ring.iter().map(|&p| Vec2::from(p));
    let (least, most) = places
        .chain([middle(&solid.ring)])
        .map(|at| street(view, at))
        .fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
    [solid.low - most, solid.high - least]
}

/// What somebody on the street walks into, if it is higher than this.
fn standing(view: Option<&View>, from: f32) -> Vec<Solid> {
    let mut solids = built(view).solids;
    solids.retain(|solid| {
        let [low, high] = over_the_street(solid, view);
        low < HEAD_M && high > from
    });
    solids
}

fn meets_a_body(solid: &Solid) -> bool {
    solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI
}

/// What stops somebody who walks over the court or through the passage at this place.
pub(in crate::city) fn stands_at(x: f32, z: f32) -> bool {
    thread_local! {
        static STANDING: Vec<Solid> = built(None).solids.into_iter().filter(meets_a_body).collect();
    }
    STANDING.with(|all| all.iter().any(|s| away(&s.ring, vec2(x, z)) < 0.001))
}

/// The solids of the level city without those that came after the bake. Every one of them must be
/// there, once. When the streets are baked anew the file has them, and nothing is taken.
pub(in crate::city) fn before_the_work(mut built: Footprints, baked: &Footprints) -> Footprints {
    let mut faults = Faults::default();
    for solid in super::built(None).solids.into_iter().filter(meets_a_body) {
        if baked.contains(&solid.ring) {
            continue;
        }
        match built.iter().position(|ring| *ring == solid.ring) {
            Some(at) => drop(built.remove(at)),
            None => faults.ask(false, || format!("{:?} stops nobody", solid.ring)),
        }
    }
    faults.none();
    built
}

/// The links of the street net by the court, with how far from its middle a body walks on each
/// (`NavData::offset_route`), and its own half breadth.
fn ways(nav: &NavData) -> Vec<([Vec2; 2], f32)> {
    let at = |node: usize| {
        let [x, z] = nav.node_xz(node);
        vec2(x as f32, z as f32)
    };
    let near = |node: usize| at(node).distance(vec2(134.0, 112.0)) < 70.0;
    let mut ways = Vec::new();
    for (node, links) in nav.adjacency().iter().enumerate() {
        for link in links.iter().filter(|link| link.to > node) {
            if near(node) || near(link.to) {
                let lane = 0.7 * (link.half_width_m as f32 - BODY_M).max(0.0);
                ways.push(([at(node), at(link.to)], lane + 0.25));
            }
        }
    }
    ways
}

/// Do these ranges, one after the other, make up all from 0 to `count`?
fn makes_up(ranges: &[Range<usize>], count: usize) -> bool {
    let next = |at: Option<usize>, range: &Range<usize>| (at? == range.start).then_some(range.end);
    ranges.iter().fold(Some(0), next) == Some(count)
}

/// Every corner and every solid goes up with one part, and no face is torn between two of them.
#[test]
fn the_pack_is_whole_and_every_face_looks_the_way_it_is_lit() {
    const ALWAYS: [&str; 9] = [
        "core", "rubble", "lime", "tile", "glass", "lit", "glow", "flags", "dry",
    ];
    let mut faults = Faults::default();
    let pack = pack::read(PACK, MAGIC, "skinners.bin");
    let parts = parts();
    faults.ask(parts.len() > 30, || format!("only {} parts", parts.len()));
    let solids: Vec<_> = parts.iter().map(|part| part.solids.clone()).collect();
    faults.ask(makes_up(&solids, pack.solids.len()), || {
        "a solid is in no part, or in two".into()
    });
    let (mut all, mut always, mut shadows, mut corners, mut top) = (0, 0, 0, 0, 0.0_f32);
    for (n, batch) in pack.batches.iter().enumerate() {
        let Batch {
            name,
            mesh,
            tangents,
        } = batch;
        let count = mesh.positions.len();
        let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
        faults.ask(
            count > 0 && others == [count; 3] && tangents.len() == count,
            || {
                format!(
                    "{name}: {count} corners, but {others:?}, {}",
                    tangents.len()
                )
            },
        );
        let places = mesh.positions.iter().flatten();
        let mut numbers = places.chain(mesh.uvs.iter().flatten());
        faults.ask(numbers.all(|v| v.is_finite()), || {
            format!("{name} is not all of numbers")
        });
        let leans = mesh
            .normals
            .iter()
            .zip(tangents)
            .filter(|(normal, tangent)| {
                let along = Vec4::from(**tangent);
                along.w.abs() != 1.0 || along.xyz().dot((**normal).into()).abs() > 0.05
            });
        let leans = leans.count();
        faults.ask(leans == 0, || format!("{name}: {leans} tangents lean"));

        let faces = mesh.indices.len() / 3;
        let turned = mesh.indices.chunks_exact(3).filter(|face| {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
            (b - a).cross(c - a).dot(normals.sum()) <= 0.0
        });
        let turned = turned.count();
        faults.ask(turned * 100 <= faces, || {
            format!("{name}: {turned} of {faces} turned")
        });

        let mut own: Vec<_> = parts.iter().map(|part| part.corners[n].clone()).collect();
        own.retain(|corners| !corners.is_empty());
        faults.ask(makes_up(&own, count), || {
            format!("{name}: a corner is in no part, or in two")
        });
        let part = |k: u32| own.partition_point(|corners| corners.end <= k as usize);
        let torn = mesh.indices.chunks_exact(3).filter(|face| {
            let [a, b, c] = [part(face[0]), part(face[1]), part(face[2])];
            a != b || a != c
        });
        let torn = torn.count();
        faults.ask(torn == 0, || {
            format!("{name}: {torn} faces between two parts")
        });

        all += faces;
        corners += count;
        if ALWAYS.contains(name) {
            always += faces;
        }
        if ALWAYS[..4].contains(name) {
            shadows += faces;
        }
        let high = mesh.positions.iter().map(|corner| corner[1]);
        top = high.fold(top, f32::max);
    }
    // Control: a part less.
    assert!(!makes_up(&solids[1..], pack.solids.len()));
    // The place may cost a fifth of a millisecond.
    println!(
        "SKINNERS triangles={all} corners={corners} always={always} shadows={shadows} top={top}"
    );
    faults.ask((45_000..64_000).contains(&all), || {
        format!("{all} triangles")
    });
    faults.ask(always < 24_000, || format!("{always} seen from afar"));
    faults.ask(shadows < 14_500, || format!("{shadows} in the shadow map"));
    // The old houses round the court have their ridges at 15 m and more.
    faults.ask(top < 14.0, || format!("the houses are {top} m high"));
    faults.none();
}

#[test]
fn everybody_walks_and_stands_where_they_did() {
    let mut faults = Faults::default();
    for (n, (city, view, nav)) in cities().into_iter().enumerate() {
        let view = view.as_ref();
        let all = built(view).solids;
        let low = standing(view, 0.05);
        assert!(low.len() > 60, "{city:?}: {}", low.len());
        let ways = ways(&nav);
        assert!(ways.len() > 120, "{city:?}: {} ways", ways.len());
        let blocks = |ring: &[[f32; 2]]| {
            let mut found = ways.iter().filter(|(way, room)| beside(ring, *way) < *room);
            found.next().copied()
        };
        let on_the_cart = |ring: &[[f32; 2]]| {
            let mut bends = CART[n].windows(2);
            bends.any(|bend| beside(ring, [bend[0].into(), bend[1].into()]) < CART_M)
        };
        for solid in &low {
            let found = blocks(&solid.ring);
            faults.ask(found.is_none(), || {
                format!("{city:?}: {:?} in {found:?}", solid.ring)
            });
            faults.ask(!on_the_cart(&solid.ring), || {
                format!("{city:?}: {:?} by the cart", solid.ring)
            });
        }
        // Whatever hangs over them leaves room for a load.
        for solid in &all {
            let [over, _] = over_the_street(solid, view);
            if over < HEAD_M {
                continue;
            }
            faults.ask(over > BURDEN_M || blocks(&solid.ring).is_none(), || {
                format!("{city:?}: {:?} only {over} m over a way", solid.ring)
            });
            faults.ask(over > LOAD_M || !on_the_cart(&solid.ring), || {
                format!("{city:?}: {:?} only {over} m over the cart", solid.ring)
            });
        }
        // Control: a post on the way that goes nearest to the middle of the court.
        let far = |(way, _): &&([Vec2; 2], f32)| way[0].midpoint(way[1]).distance(COURT);
        let nearest = ways.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        let at = nearest.map(|([a, b], _)| a.midpoint(*b)).unwrap();
        let post = boxed((at - 0.1).to_array(), (at + 0.1).to_array(), 0.0, 2.0);
        assert!(blocks(&post.ring).is_some(), "{city:?}");

        let near = |at: Vec2| {
            let far = |solid: &Solid| away(&solid.ring, at);
            low.iter().map(far).fold(f32::MAX, f32::min)
        };
        let post = nav.node_xz(nav.place("Skinners' Court").unwrap().node);
        let post = vec2(post[0] as f32, post[1] as f32);
        faults.ask(near(post) > WANDER_M + 0.4, || {
            format!("{city:?}: {} m from the post of the skinners", near(post))
        });
        let places = nav.resident_places();
        let spots = places.patches.iter().flat_map(|patch| &patch.spots);
        let shelters = places.shelter_spots.iter().map(|shelter| &shelter.spot);
        for spot in spots.chain(shelters) {
            let at = vec2(spot.xz[0] as f32, spot.xz[1] as f32);
            faults.ask(near(at) > 0.6, || {
                format!("{city:?}: {} m from {} at {at}", near(at), spot.id)
            });
        }
        // Out of the rain they go in under the malt-house from the street behind it.
        let shelters = include_str!("../../../assets/world/shelters.json");
        let shelters = ShelterMap::from_json_str(shelters).unwrap();
        let mut roofs = shelters.shelters().iter();
        let malt = roofs.find(|roof| roof.id == "malt_passage").unwrap();
        let door = nav.node_xz(malt.route_node);
        let door = vec2(door[0] as f32, door[1] as f32);
        assert!(door.x > 157.0, "{city:?}: they come from {door}");
        let under = places.shelter_spots.iter();
        let under: Vec<_> = under.filter(|s| s.shelter == "malt_passage").collect();
        assert!(under.len() > 10, "{city:?}: {} places", under.len());
        for shelter in under {
            let [x, z] = shelter.spot.xz;
            let at = vec2(x as f32, z as f32);
            let stopped = low
                .iter()
                .find(|solid| beside(&solid.ring, [door, at]) < BODY_M);
            faults.ask(stopped.is_none(), || {
                format!("{city:?}: {:?} before {at}", stopped.unwrap().ring)
            });
        }
    }
    faults.none();
}

/// The part of the city that the place is in, as cells of this size.
const CELL_M: f32 = 0.15;
const CELLS: [usize; 2] = [500, 400];

fn cell(k: usize) -> Vec2 {
    vec2(96.0, 81.0) + vec2((k / CELLS[1]) as f32, (k % CELLS[1]) as f32) * CELL_M
}

/// Where a body has room between these solids and the old houses, and where of that somebody comes
/// from the post of the skinners.
fn room(solids: &[Solid], houses: &[Vec<[f32; 2]>]) -> [Vec<bool>; 2] {
    let mut free = vec![true; CELLS[0] * CELLS[1]];
    let mut leave_out = |ring: &[[f32; 2]], within: &dyn Fn(Vec2) -> bool| {
        let corners = || ring.iter().map(|&p| Vec2::from(p));
        let low = corners().fold(Vec2::MAX, Vec2::min) - BODY_M - cell(0);
        let high = corners().fold(Vec2::MIN, Vec2::max) + BODY_M - cell(0);
        let [low, high] = [low, high].map(|p| (p / CELL_M).max(Vec2::ZERO).as_uvec2());
        for i in low.x as usize..(high.x as usize + 2).min(CELLS[0]) {
            for j in low.y as usize..(high.y as usize + 2).min(CELLS[1]) {
                let k = i * CELLS[1] + j;
                free[k] = free[k] && !within(cell(k));
            }
        }
    };
    for solid in solids {
        leave_out(&solid.ring, &|at| meets(&solid.ring, at));
    }
    for house in houses {
        leave_out(house, &|at| away(house, at) < BODY_M);
    }
    let start = ((vec2(108.1, 122.1) - cell(0)) / CELL_M).as_uvec2();
    let start = start.x as usize * CELLS[1] + start.y as usize;
    assert!(free[start]);
    let mut reached = vec![false; free.len()];
    reached[start] = true;
    let mut next = VecDeque::from([start]);
    while let Some(k) = next.pop_front() {
        let (i, j) = (k / CELLS[1], k % CELLS[1]);
        let beside = [
            (i > 0).then(|| k - CELLS[1]),
            (i + 1 < CELLS[0]).then(|| k + CELLS[1]),
            (j > 0).then(|| k - 1),
            (j + 1 < CELLS[1]).then(|| k + 1),
        ];
        for k in beside.into_iter().flatten() {
            if free[k] && !reached[k] {
                reached[k] = true;
                next.push_back(k);
            }
        }
    }
    [free, reached]
}

/// One can walk in under the loft and round the benches, and always out again.
#[test]
fn a_body_finds_its_way_out_from_everywhere() {
    let mut faults = Faults::default();
    let area = Rect::from_corners(cell(0), cell(CELLS[0] * CELLS[1] - 1));
    let houses = plan::load().buildings.into_iter();
    let houses = houses.filter(|house| house.id != MALT_HOUSE);
    let houses: Vec<_> = houses
        .map(|house| house.polygon)
        .filter(|ring| ring.iter().any(|&p| area.contains(p.into())))
        .collect();
    assert!(houses.len() >= 8, "{} houses", houses.len());
    let [_, before] = room(&[], &houses);
    for (city, view, _) in cities() {
        let shut_in = |solids: &[Solid]| {
            let [free, reached] = room(solids, &houses);
            let shut = (0..free.len()).filter(|&k| before[k] && free[k] && !reached[k]);
            let shut: Vec<_> = shut.map(cell).collect();
            let under = (0..free.len()).filter(|&k| {
                let at = cell(k);
                reached[k] && roof(at.x, at.y).is_some()
            });
            (shut, under.count())
        };
        let mut all = standing(view.as_ref(), STEP_UP_M);
        let (shut, under) = shut_in(&all);
        // A cell or two between corners is no room.
        faults.ask(shut.len() < 12, || {
            format!("{city:?}: {} shut in, as {:?}", shut.len(), &shut[..12])
        });
        faults.ask(under > 1_000, || {
            format!("{city:?}: {under} open places under the roofs")
        });
        // Control: boards before the posts of the loft.
        let [corner, along] = LOFT;
        let ring = [(0.0, 0.05), (LOFT_M, 0.05), (LOFT_M, 0.0), (0.0, 0.0)];
        let ring = ring.map(|(u, out)| (corner + along * u - along.perp() * out).to_array());
        all.push(Solid {
            ring: ring.to_vec(),
            low: 0.0,
            high: 40.0,
        });
        assert!(shut_in(&all).0.len() > 300, "{city:?}");
    }
    faults.none();
}

/// Whatever is drawn where a body would go has a solid, or is thinner than a hand. The hides on the
/// pegs in the way in are soft, and hang a foot from the wall.
#[test]
fn nothing_low_is_only_a_picture() {
    const SKIN_M: f32 = 0.25;
    const HIDE_M: f32 = 0.45;
    let Built {
        batches,
        mut solids,
        ..
    } = built(None);
    let houses: Vec<_> = plan::load()
        .buildings
        .into_iter()
        .filter(|house| house.id != MALT_HOUSE)
        .map(|house| house.polygon)
        .filter(|ring| middle(ring).distance(PLACE) < 90.0)
        .collect();
    let loose = |solids: &[Solid]| {
        let mut loose = Vec::new();
        for Batch { name, mesh, .. } in &batches {
            if ["rope", "glow", "lit", "ember", "iron", "flags", "dry"].contains(name) {
                continue;
            }
            let skin = if *name == "paper" { HIDE_M } else { SKIN_M };
            for &[x, y, z] in &mesh.positions {
                let at = PLACE + vec2(x, z);
                let stopped = |solid: &Solid| {
                    solid.low < y + skin && y < solid.high + skin && away(&solid.ring, at) < skin
                };
                if (0.4..HEAD_M).contains(&y)
                    && !solids.iter().any(stopped)
                    && !houses.iter().any(|house| point_in_polygon(at, house))
                {
                    loose.push(format!("{name} at {at}, {y} m up"));
                }
            }
        }
        loose
    };
    // Control: without its solid a hide in its frame would be only a picture of one.
    let found = loose(&solids);
    let frames = solids.iter().filter(|solid| solid.high == 2.3).count();
    assert!(frames >= 4, "{frames} frames");
    solids.retain(|solid| solid.high != 2.3);
    assert!(loose(&solids).len() > found.len() + 100);
    Faults(found).none();
}

/// In the city that climbs the court falls almost two metres. Nothing hangs over it, and the flags
/// lie on it.
#[test]
fn all_of_it_stands_on_the_ground_of_both_cities() {
    let mut faults = Faults::default();
    for (city, view, _) in cities() {
        let view = view.as_ref();
        let Built {
            batches,
            solids,
            parts,
            ..
        } = built(view);
        let told = pack::read(PACK, MAGIC, "skinners.bin").solids;
        let hangs = |solid: &Solid, up: f32| {
            let gaps = solid.ring.iter().map(|&at| street(view, at.into()));
            solid.low + up - gaps.fold(f32::MAX, f32::min)
        };
        let feet: Vec<_> = told
            .iter()
            .zip(&solids)
            .filter(|(s, _)| s.low <= 0.0)
            .collect();
        assert!(feet.len() > 60, "{city:?}: {} feet", feet.len());
        for (_, solid) in &feet {
            let gap = hangs(solid, 0.0);
            faults.ask(gap < 0.02, || {
                format!("{city:?}: {:?} hangs {gap} m over the street", solid.ring)
            });
        }
        // Control: with their feet cut off by three metres.
        assert!(feet.iter().all(|(_, solid)| hangs(solid, 3.0) > 0.1));

        let mut flags = 0;
        for (n, batch) in batches.iter().enumerate() {
            if !["flags", "dry"].contains(&batch.name) {
                continue;
            }
            for part in &parts {
                faults.ask(
                    part.stands == Stands::Street || part.corners[n].is_empty(),
                    || format!("flags go up with {:?}", part.stands),
                );
            }
            for face in batch.mesh.indices.chunks_exact(3) {
                if batch.mesh.normals[face[0] as usize][1] < 0.9 {
                    continue;
                }
                flags += 1;
                let [a, b, c] = [0, 1, 2].map(|k| {
                    let corner = Vec3::from(batch.mesh.positions[face[k] as usize]);
                    corner + vec3(PLACE.x, 0.0, PLACE.y)
                });
                for at in [
                    a.midpoint(b),
                    b.midpoint(c),
                    c.midpoint(a),
                    (a + b + c) / 3.0,
                ] {
                    // The ground of the yards is drawn 12 mm over the street that one walks on.
                    let over = at.y - street(view, at.xz());
                    faults.ask((0.014..0.11).contains(&over), || {
                        format!("{city:?}: a flag at {at} is {over} m over the street")
                    });
                }
            }
        }
        assert!(flags > 3_000, "{city:?}: {flags}");
    }
    faults.none();
}

/// How high whoever plays comes on the way from the court up the stair, along the covered way and
/// out on the gallery of the loft. An error tells where it ends.
fn climb(solids: &[Solid], view: Option<&View>) -> Result<f32, String> {
    let gallery = |u: f32| LOFT[0] + LOFT[1] * u + LOFT[1].perp() * 0.6;
    let way = [
        vec2(130.4, 115.5),
        vec2(122.6, 115.5),
        vec2(121.87, 115.9),
        vec2(121.87, 124.3),
        gallery(0.88),
        gallery(8.0),
    ];
    let mut feet = street(view, way[0]);
    for pair in way.windows(2) {
        let steps = (pair[0].distance(pair[1]) / 0.05).ceil() as usize;
        for k in 0..=steps {
            let at = pair[0].lerp(pair[1], k as f32 / steps as f32);
            let under = |solid: &&Solid| solid.low < feet + 1.8 && meets(&solid.ring, at);
            let tops = solids.iter().filter(under).map(|solid| solid.high);
            let top = tops.fold(street(view, at), f32::max);
            if !(feet - 0.3..=feet + STEP_UP_M).contains(&top) {
                return Err(format!("from {feet} to {top} at {at}"));
            }
            feet = top;
        }
    }
    Ok(feet)
}

#[test]
fn one_can_go_up_the_stair_to_the_loft() {
    let mut faults = Faults::default();
    for (city, view, _) in cities() {
        let view = view.as_ref();
        let mut solids = built(view).solids;
        let up = climb(&solids, view);
        let deck = street(view, COURT) + DECK_M;
        faults.ask(
            up.as_ref().is_ok_and(|feet| (feet - deck).abs() < 0.01),
            || format!("{city:?}: {up:?}, and the gallery is at {deck}"),
        );
        // Control: without one of its steps.
        let step = |solid: &Solid| {
            solid.high < deck - 0.1 && point_in_polygon(vec2(125.98, 115.5), &solid.ring)
        };
        let count = solids.len();
        solids.retain(|solid| !step(solid));
        assert_eq!(solids.len() + 1, count, "{city:?}");
        assert!(climb(&solids, view).is_err(), "{city:?}");
    }
    faults.none();
}

#[test]
fn the_rain_ends_on_the_roofs() {
    let mut faults = Faults::default();
    let batches = built(None).batches;
    let tiles = batches.iter().find(|batch| batch.name == "tile").unwrap();
    let (mut dry, mut hidden, mut far) = (0, 0, Vec::new());
    for face in tiles.mesh.indices.chunks_exact(3) {
        // The edges of the tiles look out and not up.
        if tiles.mesh.normals[face[0] as usize][1] < 0.3 {
            continue;
        }
        let corners = face.iter();
        let corners = corners.map(|&k| Vec3::from(tiles.mesh.positions[k as usize]));
        let at = corners.sum::<Vec3>() / 3.0 + vec3(PLACE.x, 0.0, PLACE.y);
        match roof(at.x, at.z) {
            Some(top) if (at.y - top).abs() < 0.45 => dry += 1,
            // It goes in under a higher roof, as the loft does at the tall house.
            Some(top) if at.y < top => hidden += 1,
            top => far.push(format!("tiles at {at}, and the rain ends at {top:?}")),
        }
    }
    println!("SKINNERS rain: {dry} right, {} wrong", far.len());
    // More than this, or a roof that is told too high would only hide its tiles.
    assert!(dry > 400, "{dry} tiles");
    faults.ask(hidden < 80, || format!("{hidden} tiles under another roof"));
    faults.ask(far.len() * 50 < dry, || {
        format!("{} wrong: {:?}", far.len(), &far[..far.len().min(8)])
    });
    let under = [
        ("the loft", vec2(127.0, 128.4)),
        ("the tall house", vec2(118.0, 126.0)),
        ("the tower", vec2(120.5, 106.0)),
        ("the covered way", vec2(119.9, 112.0)),
    ];
    for (name, at) in under {
        let top = roof(at.x, at.y);
        faults.ask(top.is_some_and(|top| top > 6.0), || {
            format!("{name}: {top:?}")
        });
    }
    // It rains between them, on the landing of the stair and in the street behind.
    for open in [
        vec2(126.0, 118.0),
        vec2(112.0, 118.0),
        vec2(131.0, 121.0),
        vec2(122.9, 115.0),
        vec2(125.0, 134.0),
    ] {
        let top = roof(open.x, open.y);
        faults.ask(top.is_none(), || format!("{open} is dry: {top:?}"));
    }
    faults.none();
}

/// The lanterns that give light hang where the light comes from, and the kiln has embers.
#[test]
fn every_light_has_its_flame() {
    let mut faults = Faults::default();
    for (city, view, _) in cities() {
        let Built { batches, lamps, .. } = built(view.as_ref());
        let corners = |name: &str| -> Vec<Vec3> {
            let batch = batches.iter().find(|batch| batch.name == name).unwrap();
            let corners = batch.mesh.positions.iter();
            let corners = corners.map(|&corner| Vec3::from(corner));
            corners.map(|at| at + vec3(PLACE.x, 0.0, PLACE.y)).collect()
        };
        let (glass, embers) = (corners("glow"), corners("ember"));
        assert_eq!(lamps.len(), 7, "{city:?}");
        for lamp in &lamps {
            let near = |flames: &[Vec3]| {
                let far = flames.iter().map(|at| at.distance(lamp.at));
                far.fold(f32::MAX, f32::min)
            };
            faults.ask(near(&glass) < 0.45 || near(&embers) < 1.2, || {
                format!("{city:?}: no flame at {}", lamp.at)
            });
            faults.ask((4.0..=14.0).contains(&lamp.reach), || {
                format!("{city:?}: the light at {} reaches {}", lamp.at, lamp.reach)
            });
        }
        let fires = lamps
            .iter()
            .filter(|lamp| lamp.lumens > 1_000_000.0)
            .count();
        assert_eq!(fires, 1, "{city:?}: the kiln");
    }
    faults.none();
}
