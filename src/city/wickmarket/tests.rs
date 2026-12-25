use super::*;
use crate::{
    city::{
        carved::Footprints,
        coswald::tests::{BODY_M, away, beside, cities, meets},
        pack::Solid,
        plan,
    },
    controller::{WALK_BAND_HI, WALK_BAND_LO},
    ground::City,
};
use cathedral_sim::{
    Dog, NavData, Office, WorldClock,
    dogs::{seed_pack, step_dogs},
};
use std::collections::{BTreeSet, VecDeque};

/// The heads of the tallest people.
const HEAD_M: f32 = 1.9;
/// The way of the Lantern Road cart over the square, as in `round/cart_road.rs`, and what its
/// team wants on either side.
const CART: [&[[f32; 2]]; 2] = [
    &[[25.0, 249.5], [2.0, 282.5], [-1.0, 290.0], [-9.5, 293.5]],
    &[
        [32.5, 243.25],
        [30.25, 247.0],
        [18.0, 256.75],
        [11.5, 261.75],
        [-12.25, 272.5],
        [-16.5, 277.75],
        [-17.5, 298.75],
    ],
];
const CART_M: f32 = 1.7;
/// Where somebody has a place of their own: the counters and the ends of the bread line, the
/// other sellers, Osanne Vell, the keeper of the cistern, the three pitches of Idonea Pell, the
/// marks of the children's game, and the two spots that the puppets are watched from.
const PLACES: [[f32; 2]; 15] = [
    [-14.625, 249.875],
    [-13.125, 249.875],
    [-13.125, 248.375],
    [-13.125, 251.375],
    [-20.875, 246.875],
    [-17.375, 254.875],
    [-23.875, 252.875],
    [12.625, 242.625],
    [8.125, 260.625],
    [6.125, 236.375],
    [20.125, 240.125],
    [4.375, 248.625],
    [-20.375, 245.125],
    [-19.5, 271.25],
    [-13.35, 272.6],
];
/// The booth of the puppets (`puppet_booth.rs`).
const BOOTH: Rect = area([-22.9, 270.25], [-22.0, 272.25]);
/// Whoever works on the square wanders this far from the middle of it.
const WANDER_M: f32 = 5.9;

impl Square {
    /// Every mesh, or only what is drawn close by.
    fn meshes(&self, simple: bool) -> impl Iterator<Item = &Batch> {
        let forms = if simple { 2 } else { 1 };
        let groups = self.groups.iter();
        let wares = groups.flat_map(move |group| group.forms[..forms].iter().flatten());
        self.batches.iter().chain(wares)
    }
}

/// The solids over a level square, with their plans in the city.
fn solids(trial: Option<&View>) -> Vec<Solid> {
    let mut solids = pack().solids;
    for solid in &mut solids {
        let count = solid.ring.len() as f32;
        let middle = solid.ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / count;
        let by = moved(trial, middle.x, solid.low, middle.y);
        for [x, z] in &mut solid.ring {
            (*x, *z) = (PLACE.x + *x + by.x, PLACE.y + *z + by.z);
        }
    }
    solids
}

fn meets_a_body(solid: &Solid) -> bool {
    solid.high >= WALK_BAND_LO && solid.low <= WALK_BAND_HI
}

/// What stops somebody who walks over the square at this place.
pub(in crate::city) fn stands_at(x: f32, z: f32) -> bool {
    thread_local! {
        static STANDING: Vec<Solid> = solids(None).into_iter().filter(meets_a_body).collect();
    }
    STANDING.with(|all| all.iter().any(|s| away(&s.ring, vec2(x, z)) < 0.001))
}

/// The solids of the level city without those that came after the bake. Every one of them must
/// be there, once. When the streets are baked anew the file has them, and nothing is taken.
pub(in crate::city) fn before_the_work(mut built: Footprints, baked: &Footprints) -> Footprints {
    for solid in solids(None).into_iter().filter(meets_a_body) {
        if baked.contains(&solid.ring) {
            continue;
        }
        let at = built.iter().position(|ring| *ring == solid.ring);
        built.remove(at.unwrap_or_else(|| panic!("{:?} stops nobody", solid.ring)));
    }
    built
}

/// The stalls and the cistern, which are solids of the plan: along the axes, round the turned
/// box, as `add_rotated_box_collider` has them. Nothing stops a body over their counters.
fn plots(trial: Option<&View>) -> Vec<Solid> {
    let mut fixtures = plan::load().fixtures;
    if let Some(view) = trial {
        view.arrange(&mut fixtures);
    }
    let mut boxes: Vec<(Vec2, Vec2, f32)> = fixtures
        .iter()
        .filter(|f| f.id.starts_with("wick_fixture_"))
        .map(|f| (f.position.into(), f.size.into(), f.angle_deg))
        .collect();
    boxes.push((vec2(12.6, 245.0), vec2(5.2, 3.0), -8.0));
    boxes.push((vec2(8.0, 258.0), vec2(5.0, 4.0), 0.0));
    let boxes = boxes.into_iter().map(|(at, size, turn)| {
        let (sin, cos) = turn.to_radians().sin_cos();
        let half = vec2(
            cos.abs() * size.x + sin.abs() * size.y,
            sin.abs() * size.x + cos.abs() * size.y,
        );
        let [a, b] = [at - half * 0.5, at + half * 0.5];
        Solid {
            ring: vec![[a.x, a.y], [b.x, a.y], [b.x, b.y], [a.x, b.y]],
            low: 0.0,
            high: 1.35,
        }
    });
    boxes.collect()
}

/// The links of the street net by the square, with how far from its middle a body walks on each
/// (`NavData::offset_route`), and its own half breadth.
fn ways(nav: &NavData) -> Vec<([Vec2; 2], f32)> {
    let at = |node: usize| {
        let [x, z] = nav.node_xz(node);
        vec2(x as f32, z as f32)
    };
    let mut ways = Vec::new();
    for (node, links) in nav.adjacency().iter().enumerate() {
        if at(node).distance(PLACE) > 60.0 {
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
fn the_pack_is_whole_and_every_face_looks_the_way_it_is_lit() {
    let pack = pack();
    let names: BTreeSet<_> = pack.batches.iter().map(|batch| batch.name).collect();
    let wanted = [
        "cloth", "field", "iron", "lit", "oak", "pane", "plaster", "rope", "rubble", "spill",
        "stone", "tile",
    ];
    assert!(names.into_iter().eq(wanted));
    for Batch {
        name,
        mesh,
        tangents,
    } in pack.meshes(true)
    {
        let count = mesh.positions.len();
        let others = [mesh.normals.len(), mesh.uvs.len(), mesh.colors.len()];
        assert!(count > 0 && others == [count; 3] && tangents.len() == count);
        let numbers = mesh.positions.iter().flatten();
        let mut numbers = numbers.chain(mesh.uvs.iter().flatten());
        assert!(numbers.all(|v| v.is_finite()), "{name}");
        for (normal, tangent) in mesh.normals.iter().zip(tangents) {
            let along = Vec4::from(*tangent);
            assert!(along.w.abs() == 1.0 && along.xyz().dot((*normal).into()).abs() < 0.05);
        }
        let turned = mesh.indices.chunks_exact(3).filter(|face| {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize]));
            let normals = face.iter().map(|&k| Vec3::from(mesh.normals[k as usize]));
            (b - a).cross(c - a).dot(normals.sum()) <= 0.0
        });
        let turned = turned.count();
        assert!(
            turned * 100 <= mesh.indices.len() / 3,
            "{name}: {turned} turned"
        );
    }
}

/// The place may cost a fifth of a millisecond. Most of that goes by the corners.
#[test]
fn only_the_wares_close_by_are_drawn_as_they_are() {
    let pack = pack();
    let sum = |batches: &mut dyn Iterator<Item = &Batch>| {
        batches.fold([0, 0], |[faces, corners], batch| {
            let mesh = &batch.mesh;
            [
                faces + mesh.indices.len() / 3,
                corners + mesh.positions.len(),
            ]
        })
    };
    let all = sum(&mut pack.meshes(false));
    assert!((80_000..215_000).contains(&all[0]), "{all:?}");
    // It was 438 602 when no two faces shared a corner.
    assert!(all[1] < 300_000, "{all:?}");
    let form = |form: usize| {
        let groups = pack.groups.iter();
        sum(&mut groups.flat_map(|group| &group.forms[form]))
    };
    let [fine, simple] = [form(0), form(1)];
    assert!(simple[0] * 5 < fine[0] * 2, "{simple:?} of {fine:?}");
    assert!(simple[1] * 2 < fine[1], "{simple:?} of {fine:?}");

    for group in &pack.groups {
        let mut boxes = group.forms.iter().map(|batches| {
            let corners = batches.iter().flat_map(|batch| &batch.mesh.positions);
            let corners = corners.map(|&corner| Vec3::from(corner));
            corners.fold([Vec3::MAX, Vec3::MIN], |[low, high], corner| {
                // From the distance where the forms change all of it is far enough off.
                let off = corner.distance(group.middle);
                assert!(off < group.reach + 0.1, "{corner} of {}", group.middle);
                [low.min(corner), high.max(corner)]
            })
        });
        let [fine, simple] = [boxes.next().unwrap(), boxes.next().unwrap()];
        let off = (fine[0] - simple[0]).abs().max((fine[1] - simple[1]).abs());
        assert!(off.max_element() < 0.1, "{off} at {}", group.middle);
        for batch in &group.forms[1] {
            let mut fine = group.forms[0].iter();
            assert!(fine.any(|fine| fine.name == batch.name), "{}", batch.name);
        }
    }

    // Where the frames are measured, in the middle and under the gate.
    for eye in [
        vec3(0.1, 1.65, 13.5),
        vec3(0.1, 1.65, -0.1),
        vec3(-0.2, 1.65, 34.0),
    ] {
        let close = |group: &&Group| group.middle.distance(eye) < NEAR_M + group.reach;
        let close = pack.groups.iter().filter(close).count();
        println!(
            "WICKMARKET {close} groups of {} close by",
            pack.groups.len()
        );
        assert!(close * 2 < pack.groups.len(), "{close} from {eye}");
    }
}

#[test]
fn everybody_walks_and_stands_where_they_did() {
    for (n, (city, view, nav)) in cities().into_iter().enumerate() {
        let mut standing = solids(view.as_ref());
        standing.retain(|s| s.low < HEAD_M);
        assert!(standing.len() > 50);
        let ways = ways(&nav);
        assert!(ways.len() > 80, "{city:?}: {} ways", ways.len());
        let blocks = |ring: &[[f32; 2]]| {
            let mut found = ways.iter().filter(|(way, room)| beside(ring, *way) < *room);
            found.next().copied()
        };
        let near = |at: Vec2| {
            let far = |s: &Solid| away(&s.ring, at);
            standing.iter().map(far).fold(f32::MAX, f32::min)
        };
        for solid in &standing {
            let found = blocks(&solid.ring);
            assert!(found.is_none(), "{city:?}: {:?} in {found:?}", solid.ring);
            for bend in CART[n].windows(2) {
                let room = beside(&solid.ring, [bend[0].into(), bend[1].into()]);
                assert!(room > CART_M, "{city:?}: {:?} by the cart", solid.ring);
            }
        }
        // Control: a post in the street from the Wool Gate.
        let post = [
            [-18.6, 280.0],
            [-18.2, 280.0],
            [-18.2, 280.4],
            [-18.6, 280.4],
        ];
        assert!(blocks(&post).is_some(), "{city:?}");

        let middle = nav.node_xz(nav.place("The Wickmarket").unwrap().node);
        let middle = vec2(middle[0] as f32, middle[1] as f32);
        assert!(near(middle) > WANDER_M + 0.4, "{city:?}: {}", near(middle));
        for place in PLACES {
            assert!(near(place.into()) > 0.45, "{city:?}: {place:?}");
        }
        for spot in nav.resident_places().patches.iter().flat_map(|p| &p.spots) {
            let at = vec2(spot.xz[0] as f32, spot.xz[1] as f32);
            assert!(near(at) > 0.3, "{city:?}: {at}");
        }
        // All of the booth is seen from both spots.
        for eye in [vec2(-19.5, 271.25), vec2(-13.35, 272.6)] {
            for corner in [
                BOOTH.min,
                BOOTH.max,
                vec2(BOOTH.min.x, BOOTH.max.y),
                vec2(BOOTH.max.x, BOOTH.min.y),
            ] {
                let hidden = standing
                    .iter()
                    .any(|s| beside(&s.ring, [eye, corner]) < 0.05);
                assert!(!hidden, "{city:?}: the puppets from {eye}");
            }
        }
    }
}

/// The places on the square where a body has room, and which of them can be walked to from the
/// middle of it.
fn pockets(all: &[Solid]) -> (Vec<Vec2>, usize) {
    const STEP_M: f32 = 0.1;
    const SIZE: [usize; 2] = [600, 640];
    let at = |i: usize, j: usize| vec2(-44.0, 224.0) + vec2(i as f32, j as f32) * STEP_M;
    let mut free = vec![true; SIZE[0] * SIZE[1]];
    for solid in all.iter().filter(|s| meets_a_body(s)) {
        let corners = || solid.ring.iter().map(|&p| Vec2::from(p));
        let low = corners().fold(Vec2::MAX, Vec2::min) - BODY_M - at(0, 0);
        let high = corners().fold(Vec2::MIN, Vec2::max) + BODY_M - at(0, 0);
        let [low, high] = [low, high].map(|p| (p / STEP_M).max(Vec2::ZERO).as_uvec2());
        for i in low.x as usize..(high.x as usize + 2).min(SIZE[0]) {
            for j in low.y as usize..(high.y as usize + 2).min(SIZE[1]) {
                free[i * SIZE[1] + j] &= !meets(&solid.ring, at(i, j));
            }
        }
    }
    let start = 266 * SIZE[1] + 244;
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

/// One can walk in under the houses and into the workshops, and always out again.
#[test]
fn a_body_finds_its_way_out_from_everywhere() {
    for (city, view, _) in cities() {
        let mut all = solids(view.as_ref());
        all.extend(plots(view.as_ref()));
        // The closed walls of the two houses by the gate.
        let houses = plan::load().buildings.into_iter();
        all.extend(
            houses
                .filter(|house| ["omb_f0057", "omb_f0058"].contains(&house.id.as_str()))
                .map(|house| Solid {
                    ring: house.polygon,
                    low: 0.0,
                    high: 6.0,
                }),
        );
        let (shut, under) = pockets(&all);
        // A cell or two between corners is no room.
        assert!(
            shut.len() < 12,
            "{city:?}: {} shut in, as {:?}",
            shut.len(),
            shut.first()
        );
        assert!(under > 8_000, "{city:?}: {under} open places under roofs");
        // Control: a board across the mouth of the first workshop.
        all.push(Solid {
            ring: vec![
                [-28.7, 246.0],
                [-28.6, 246.0],
                [-28.6, 250.0],
                [-28.7, 250.0],
            ],
            low: 0.0,
            high: 1.5,
        });
        assert!(pockets(&all).0.len() > 60, "{city:?}");
    }
}

/// Whatever is drawn where a body would go has a solid, or is thinner than a hand.
#[test]
fn nothing_low_is_only_a_picture() {
    const SKIN_M: f32 = 0.2;
    let pack = pack();
    let mut all = solids(None);
    // Over the counters of the stalls nothing has stopped anybody before, either.
    all.extend(plots(None).into_iter().map(|plot| Solid {
        high: HEAD_M,
        ..plot
    }));
    let loose = |solids: &[Solid]| {
        let mut loose = Vec::new();
        for Batch { name, mesh, .. } in pack.meshes(true) {
            if ["rope", "glow", "wax", "iron"].contains(name) {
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
    let found = loose(&all);
    assert!(
        found.is_empty(),
        "{} loose, as {:?}",
        found.len(),
        &found[..found.len().min(12)]
    );
    // Without its solid the bench under the gate would be only a picture of one.
    all.retain(|solid| away(&solid.ring, vec2(-21.42, 276.15)) > 0.0);
    assert!(loose(&all).len() > 50);
}

/// In the city that climbs one stall and the bench stand elsewhere, and everything that a body
/// can reach has the ground under it.
#[test]
fn all_of_it_stands_on_the_ground_of_both_cities() {
    let pack = pack();
    for (city, view, _) in cities() {
        let trial = view.as_ref();
        let level = trial.map_or(0.0, |view| view.ground(PLACE));
        for solid in pack.solids.iter().filter(|s| s.low < 0.3) {
            let count = solid.ring.len() as f32;
            let middle = solid.ring.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / count;
            let by = moved(trial, middle.x, solid.low, middle.y);
            let at = PLACE + middle + by.xz();
            let ground = trial.map_or(0.0, |view| view.ground(at)) - level;
            // How far the street is over the foot of it. Stones and posts go a little into it,
            // and the piers of the gate down past the terrace wall.
            let over = ground - (solid.low + by.y);
            let deepest = match solid.low {
                low if low < -1.0 => 2.6,
                low if low < -0.1 => 0.6,
                _ => 0.12,
            };
            assert!((-0.06..deepest).contains(&over), "{city:?}: {over} at {at}");
        }
        // Whatever is moved is moved whole, and a group by its middle.
        for group in &pack.groups {
            let by = |[x, y, z]: [f32; 3]| moved(trial, x, y, z);
            let whole = by(group.middle.to_array());
            let batches = group.forms.iter().flatten();
            let mut corners = batches.flat_map(|batch| &batch.mesh.positions);
            let torn = corners.find(|corner| by(**corner) != whole);
            assert!(torn.is_none(), "{city:?}: {torn:?} of {}", group.middle);
        }
        for Batch { name, mesh, .. } in &pack.batches {
            let by = |k: u32| {
                let [x, y, z] = mesh.positions[k as usize];
                moved(trial, x, y, z)
            };
            let torn = mesh.indices.chunks_exact(3).find(|face| {
                let by = [by(face[0]), by(face[1]), by(face[2])];
                by[0] != by[1] || by[0] != by[2]
            });
            assert!(torn.is_none(), "{city:?}: {name} is torn at {torn:?}");
        }
        let Some(view) = trial else {
            continue;
        };
        let mut fixtures = plan::load().fixtures;
        let stall = |fixtures: &[plan::Fixture]| {
            let stall = fixtures.iter().find(|f| f.id == "wick_fixture_07");
            Vec2::from(stall.unwrap().position)
        };
        let before = stall(&fixtures);
        view.arrange(&mut fixtures);
        let by = moved(trial, before.x - PLACE.x, 1.0, before.y - PLACE.y);
        assert!((stall(&fixtures) - before).distance(by.xz()) < 0.01, "{by}");
    }
}

/// The great stair up to the church is seen from the square, and the whole of the rose from the
/// middle of it. In the city that climbs it is seen from under the gate as well, over the
/// bridge. The church of the level city stands too low for that.
#[test]
fn the_square_still_looks_up_to_the_lanthorn() {
    for (city, view, _) in cities() {
        let trial = view.as_ref();
        let level = trial.map_or(0.0, |view| view.ground(PLACE));
        let ground = |at: Vec2| trial.map_or(0.0, |view| view.ground(at)) - level;
        let all = solids(trial);
        let hides = |eye: Vec3, to: Vec3| {
            let steps = 4_000;
            (0..steps).any(|k| {
                let p = eye.lerp(to, k as f32 / steps as f32);
                p.z > 222.0
                    && all
                        .iter()
                        .any(|s| (s.low..s.high).contains(&p.y) && away(&s.ring, p.xz()) < 0.001)
            })
        };
        let church = match city {
            City::Level => 0.0,
            City::Terraces => trial.unwrap().church() - level,
        };
        let rose = |a: f32| vec3(6.97 * a.cos(), 32.5 + church + 6.97 * a.sin(), 77.98);
        let eye = |x: f32, z: f32| vec3(x, ground(vec2(x, z)) + 1.56, z);
        let middle = eye(-17.4, 248.4);
        let mut eyes = vec![middle];
        if city == City::Terraces {
            eyes.push(eye(-17.3, 280.0));
        }
        for from in eyes {
            for k in 0..12 {
                let to = rose(k as f32 * std::f32::consts::TAU / 12.0);
                assert!(!hides(from, to), "{city:?}: the rose from {from}");
            }
        }
        for from in [middle, eye(-17.3, 262.0)] {
            for x in [-10.5, -8.7, -7.0] {
                let head = vec2(x, 208.0);
                let to = head.extend(ground(head) + 0.9).xzy();
                assert!(!hides(from, to), "{city:?}: the stair from {from}");
            }
        }
        // Control: the pound-house does hide what is behind it.
        assert!(hides(eye(-17.3, 262.0), vec3(8.0, 12.0, 205.0)));
    }
}

/// A dog goes wherever the street net is open, and it was baked when the square was empty.
#[test]
fn the_dog_of_the_square_goes_through_nothing() {
    for (city, view, nav) in cities() {
        let standing: Vec<_> = solids(view.as_ref())
            .into_iter()
            .filter(|s| s.low < 1.0)
            .collect();
        // The way of some hundred strolls.
        let through = |dog: Dog| {
            let mut dog = [dog];
            (0..80_000).any(|_| {
                step_dogs(&mut dog, 0.25, &nav);
                let at = dog[0].position_m;
                let at = vec2(at.x as f32, at.z as f32);
                dog[0].is_moving() && standing.iter().any(|s| away(&s.ring, at) == 0.0)
            })
        };
        let mut pack = seed_pack(&nav).into_iter();
        let mut dog = pack.find(|dog| dog.id.as_str() == "dog_wick").unwrap();
        assert!(!through(dog.clone()), "{city:?}");
        // Control: the leash it had before.
        dog.leash_m = 30.0;
        assert!(through(dog), "{city:?}");
    }
}

#[test]
fn the_rain_ends_on_the_roofs() {
    let pack = pack();
    let tiles = pack.batches.iter().filter(|batch| batch.name == "tile");
    let inside = |at: Vec3| roof(at.x, at.z).is_some_and(|top| (-7.6..1.5).contains(&(at.y - top)));
    let corners = tiles.flat_map(|batch| &batch.mesh.positions);
    let at = corners.map(|&p| Vec3::from(p) + vec3(PLACE.x, 0.0, PLACE.y));
    // The booths and the edges of the great roofs are smaller than what is told of the rain.
    let (dry, all) = at.filter(|at| at.y > 5.0).fold((0, 0), |(dry, all), at| {
        (dry + usize::from(inside(at)), all + 1)
    });
    assert!(dry * 100 > all * 88, "{dry} of {all}");
    // Rain falls between them, and in the middle of the square.
    for open in [
        vec2(-17.5, 241.5),
        vec2(-17.5, 262.0),
        vec2(5.0, 268.0),
        vec2(-26.0, 266.5),
    ] {
        assert!(roof(open.x, open.y).is_none(), "{open}");
    }
    for dry in [
        vec2(-17.0, 281.0),
        vec2(-8.5, 237.0),
        vec2(-30.0, 240.5),
        vec2(-29.5, 252.0),
    ] {
        assert!(roof(dry.x, dry.y).is_some_and(|top| top > 3.0), "{dry}");
    }
}

/// The lanterns that give light hang where the light comes from, and the fires have embers.
#[test]
fn every_light_has_its_flame() {
    let pack = pack();
    let kettles = flues().filter(|(_, size)| *size < 1.0).count();
    assert!(kettles >= 5 && flues().count() - kettles >= 5);
    let lights: Vec<_> = lights().collect();
    let corners = |name: &str| -> Vec<Vec3> {
        let batches = pack.meshes(false).filter(|batch| batch.name == name);
        let corners = batches.flat_map(|batch| &batch.mesh.positions);
        corners.map(|&corner| Vec3::from(corner)).collect()
    };
    let (glass, embers) = (corners("lit"), corners("glow"));
    let fires = lights.iter().filter(|light| light.fire).count();
    assert!(fires >= 3 && lights.len() - fires >= 8);
    assert!(lights.len() <= 16, "{} lights", lights.len());
    for light in &lights {
        let (flames, reach) = if light.fire {
            (&embers, 1.2)
        } else {
            (&glass, 0.35)
        };
        let near = flames.iter().map(|&p| light.at.distance(p));
        let near = near.fold(f32::MAX, f32::min);
        assert!(
            near < reach,
            "no flame at {}, the nearest is {near} off",
            light.at
        );
        assert!((4.0..=12.0).contains(&light.reach));
    }
}

#[test]
fn the_windows_are_lit_in_the_evening_and_dark_by_day() {
    let clock = WorldClock::new(86_400.0, Office::HighWick, 2, 0.05);
    let at = |hour: f64| {
        let now = (hour - 12.0) * 3_600.0;
        flame(Some(&WorldClockState {
            present: true,
            fraction: clock.at(now).fraction,
            brightness: clock.brightness(now),
            ..default()
        }))
    };
    for hour in [12.0, 16.0, 33.0] {
        assert_eq!(at(hour), 0.0, "{hour}");
    }
    for hour in [20.8, 22.0, 27.0] {
        assert_eq!(at(hour), 1.0, "{hour}");
    }
    assert_eq!(flame(None), 0.0);
}
