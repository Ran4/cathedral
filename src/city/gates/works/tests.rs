use super::*;
use crate::city::{
    Building, FacadeOpening, building_verticals,
    coswald::tests::cities,
    door_edges,
    footings::Foot,
    gates::{
        LEAF_HEIGHT, MEETING_GAP, RIVER_BAR_LOCKED_Y, RIVER_BAR_RAISED_Y, RIVER_BAR_X, RIVER_MAX_Z,
        RIVER_MIN_Z, STONE_MAX_Z, STONE_MIN_Z, spawn_gate_mechanisms,
    },
    plan, plan_facade_openings,
    wall_ground::{Form, Masonry, Rect, stand},
};
use std::f32::consts::FRAC_PI_2;

/// What the tests know of a gate.
struct Rules {
    key: &'static str,
    /// Half the passage.
    half: f32,
    /// Whether it has leaves, and how high the spikes on them go.
    shuts: bool,
    spikes: Option<f32>,
    /// How far down its grate comes.
    grate: Option<f32>,
}

const RULES: [Rules; 4] = [
    Rules {
        key: "river",
        half: (RIVER_MAX_Z - RIVER_MIN_Z) * 0.5,
        shuts: true,
        spikes: None,
        grate: None,
    },
    Rules {
        key: "stone",
        half: (STONE_MAX_Z - STONE_MIN_Z) * 0.5,
        shuts: true,
        spikes: Some(7.76),
        grate: None,
    },
    Rules {
        key: "wool",
        half: 7.0,
        shuts: false,
        spikes: None,
        grate: Some(7.0),
    },
    Rules {
        key: "harne",
        half: 7.0,
        shuts: false,
        spikes: None,
        grate: Some(7.6),
    },
];

/// The wicket of the Stone Gate is the only door that the city does not hang: where it is along the third side
/// of this tower, and half its width.
const WICKET: (&str, usize, f32, f32) = ("gate_stone_1", 2, 7.25, 0.56);

fn part(key: &str, what: &str) -> Hall {
    let own = parts(true)
        .into_iter()
        .find(|(site, own, _)| site.key == key && *own == what);
    own.unwrap_or_else(|| panic!("no {key} {what}")).2
}

fn triangles(batch: &Batch) -> impl Iterator<Item = [Vec3; 3]> {
    let mesh = &batch.mesh;
    let faces = mesh.indices.chunks_exact(3);
    faces.map(|face| [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize])))
}

fn bounds(batches: &[Batch], which: impl Fn(&str) -> bool) -> [Vec3; 2] {
    let own = batches.iter().filter(|batch| which(batch.name));
    let corners = own.flat_map(|batch| batch.mesh.positions.iter());
    corners.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[low, high], &at| {
        [low.min(at.into()), high.max(at.into())]
    })
}

/// Whoever stands at one gate has the others in their plain form.
#[test]
fn a_gate_has_few_faces_and_hardly_any_from_afar() {
    for site in &SITES {
        let [mut near, mut afar] = [0, 0];
        for (_, _, part) in parts(true)
            .into_iter()
            .filter(|(own, _, _)| own.key == site.key)
        {
            assert_eq!(part.solids.len() + part.lamps.len(), 0, "{}", part.house);
            for batch in &part.batches {
                let count = batch.mesh.indices.len() / 3;
                if batch.name.starts_with('~') {
                    afar += count;
                } else {
                    near += count;
                }
            }
        }
        println!("{} near={near} afar={afar}", site.title);
        assert!((8_000..=30_000).contains(&near), "{}: {near}", site.title);
        assert!((300..=2_000).contains(&afar), "{}: {afar}", site.title);
    }
}

/// The mechanism is measured by its old planks (`wall_ground/tests/mechanisms.rs`), so what is seen of it has to
/// be just as large.
#[test]
fn the_leaves_and_the_bar_are_as_large_as_what_the_clock_moves() {
    for rules in RULES.iter().filter(|rules| rules.shuts) {
        for (what, side) in [("south", 1.0), ("north", -1.0)] {
            let name = format!("{} {what}", rules.key);
            let leaf = part(rules.key, what);
            for afar in [false, true] {
                let [low, high] = bounds(&leaf.batches, |name| {
                    let own = !name.ends_with("iron") && !name.ends_with("lath");
                    name.starts_with('~') == afar && own
                });
                let [from, to] = if side > 0.0 {
                    [low.z, high.z]
                } else {
                    [-high.z, -low.z]
                };
                assert!(from.abs() < 0.02, "{name} begins at {from}");
                let long = rules.half - MEETING_GAP * 0.5;
                assert!((to - long).abs() < 0.02, "{name} is {to} long");
                assert!(low.y >= 0.0 && low.y < 0.15, "{name} hangs at {}", low.y);
                assert!((high.y - LEAF_HEIGHT).abs() < 0.03, "{name}: {}", high.y);
                // The planks were 23 cm to each side, and the irons behind them went out to 44.
                assert!(low.x > -0.24 && low.x < -0.15, "{name}: {}", low.x);
                assert!(high.x < 0.443 && high.x > 0.15, "{name}: {}", high.x);
            }
            let [low, high] = bounds(&leaf.batches, |name| name == "iron");
            assert!(low.x > -0.27 && low.y >= 0.0, "{name}: {low}");
            let top = rules.spikes.unwrap_or(LEAF_HEIGHT);
            assert!(high.y < top, "{name}: {}", high.y);
        }
    }
    let bar = part("river", "bar");
    let half = RULES[0].half + 0.9;
    for wood in ["oak", "~oak"] {
        let [low, high] = bounds(&bar.batches, |name| name == wood);
        let half = Vec3::new(0.31, 0.24, half);
        assert!((high - half).abs().max_element() < 0.02, "{wood}: {high}");
        assert!((low + half).abs().max_element() < 0.02, "{wood}: {low}");
    }
    // Its chains go up into the vault also when it is down.
    let [low, high] = bounds(&bar.batches, |name| name == "iron");
    assert!(low.y > -0.3 && low.x.min(-high.x) > -0.35, "{low} {high}");
    let [locked, raised] = [RIVER_BAR_LOCKED_Y, RIVER_BAR_RAISED_Y].map(|y| y + high.y);
    // And when it is up they end under the slates, which are 18 m high over it.
    assert!(locked > 10.8 && raised < 17.5, "{locked} {raised}");
}

/// One sees no sky between the leaves when they are shut, and the lath that covers the gap never strikes the other
/// leaf as both of them swing.
#[test]
fn a_lath_covers_the_gap_and_goes_clear_of_the_other_leaf() {
    // How near a point of the one leaf comes to the outside of the other, as far along and as far out as this.
    // They swing alike, so the other is what one would see in a mirror that stands between them.
    let nearest = |half: f32, along: f32, out: f32| {
        let long = half - MEETING_GAP * 0.5;
        let steps = (0..=900).map(|step| FRAC_PI_2 * step as f32 / 900.0);
        let apart = steps.filter_map(|yaw| {
            let (sin, cos) = yaw.sin_cos();
            let at = Vec2::new(along * sin - out * cos, along * cos + out * sin);
            let seen = Vec2::new(at.x, 2.0 * half - at.y);
            let there = seen.x * sin + seen.y * cos;
            (there < long).then_some(-(seen.x * cos - seen.y * sin) - 0.23)
        });
        apart.fold(f32::MAX, f32::min)
    };
    for rules in RULES.iter().filter(|rules| rules.shuts) {
        let long = rules.half - MEETING_GAP * 0.5;
        let named = |what: &str, name: &str| {
            let leaf = part(rules.key, what);
            leaf.batches.iter().any(|batch| batch.name == name)
        };
        for name in ["lath", "~lath"] {
            assert!(!named("south", name) && named("north", name), "{name}");
            let [low, high] = bounds(&part(rules.key, "north").batches, |own| own == name);
            // This one goes the other way along the wall.
            let [from, to] = [-high.z, -low.z];
            assert!(
                from < long - 0.04 && to > long + MEETING_GAP + 0.04,
                "{from} {to}"
            );
            assert!(low.y < 0.15 && high.y > LEAF_HEIGHT - 0.03, "{low} {high}");
            assert!(low.x > -0.33, "{}: {low}", rules.key);
        }
        // Its inner side is 25 mm out from the wood. If it lay on it, it would strike.
        let edge = long + MEETING_GAP + 0.05;
        assert!(nearest(rules.half, edge, 0.255) > 0.005, "{}", rules.key);
        assert!(nearest(rules.half, edge, 0.23) < 0.0, "{}", rules.key);
    }
}

/// Whether any of these faces comes into a box. It is asked of points a hand apart.
fn meets(faces: &[[Vec3; 3]], within: impl Fn(Vec3) -> bool) -> Option<Vec3> {
    faces.iter().find_map(|&[a, b, c]| {
        let long = a.distance(b).max(b.distance(c)).max(c.distance(a));
        let steps = (long / 0.1).ceil().max(1.0) as usize;
        (0..=steps).find_map(|i| {
            (0..=steps - i).find_map(|j| {
                let [u, v] = [i, j].map(|k| k as f32 / steps as f32);
                let at = a + (b - a) * u + (c - a) * v;
                within(at).then_some(at)
            })
        })
    })
}

/// The masonry of a gate that is drawn near by, but for what lies in the ground and what is only in the walls of
/// the towers.
fn in_the_passage(rules: &Rules) -> Vec<[Vec3; 3]> {
    let stone = part(rules.key, "stone");
    let near = stone.batches.iter();
    let near = near.filter(|batch| !batch.name.starts_with('~'));
    near.flat_map(triangles)
        .filter(|face| {
            let [low, high] = [f32::min, f32::max].map(|end| {
                let far = face.iter().map(|at| at.z);
                far.reduce(end).unwrap()
            });
            let half = rules.half - 0.02;
            face.iter().any(|at| at.y > 0.05) && low < half && high > -half
        })
        .collect()
}

/// Where something first strikes on the leaves as they swing: what is this high up, this far out of their
/// middle, and at least so far from the walls. When they stand open they are half in the wall of the towers, as
/// ever.
fn struck(
    faces: &[[Vec3; 3]],
    half: f32,
    [low, high]: [f32; 2],
    [from, to]: [f32; 2],
    aside: f32,
) -> Option<(usize, Vec3)> {
    (0..=24).find_map(|step| {
        let yaw = FRAC_PI_2 * step as f32 / 24.0;
        let own = [1.0, -1.0].map(|side| (side, Quat::from_rotation_y(-side * yaw)));
        meets(faces, |at| {
            if at.z.abs() > half - aside || !(low..high).contains(&at.y) {
                return false;
            }
            own.iter().any(|&(side, back)| {
                let own = back * (at + Vec3::Z * side * half);
                (0.3..half - MEETING_GAP * 0.5).contains(&(own.z * side))
                    && (from..to).contains(&own.x)
            })
        })
        .map(|at| (step, at))
    })
}

/// The leaves swing free of the arches from one stop to the other, and the bar goes up and down between
/// them.
#[test]
fn nothing_is_in_the_way_of_the_leaves_and_the_bar() {
    for rules in RULES.iter().filter(|rules| rules.shuts) {
        let (key, half) = (rules.key, rules.half);
        let faces = in_the_passage(rules);
        let wood = [-0.24, 0.24];
        let top = LEAF_HEIGHT + 0.2;
        assert_eq!(struck(&faces, half, [0.06, top], wood, 0.3), None, "{key}");
        // Control: leaves two metres higher would meet the arch.
        let higher = [0.06, top + 1.8];
        assert!(struck(&faces, half, higher, wood, 0.3).is_some(), "{key}");
        if let Some(tip) = rules.spikes {
            let out = [-0.17, -0.09];
            let spikes = |tip: f32| struck(&faces, half, [LEAF_HEIGHT, tip], out, 0.0);
            assert_eq!(spikes(tip), None, "{key}");
            // Control: longer ones would meet the stones that the arch comes down on.
            assert!(spikes(tip + 0.4).is_some(), "{key}");
        }
        if key != "river" {
            continue;
        }
        let across = RIVER_BAR_X - part(key, "stone").place.x;
        let bar = |high: f32| {
            meets(&faces, |at| {
                (at.x - across).abs() < 0.32
                    && at.z.abs() < half - 0.02
                    && (RIVER_BAR_LOCKED_Y - 0.25..high).contains(&at.y)
            })
        };
        assert_eq!(bar(RIVER_BAR_RAISED_Y + 0.25), None);
        // Control: half a metre higher it is in the vault.
        assert!(bar(RIVER_BAR_RAISED_Y + 0.75).is_some());
    }
}

/// People walk along the walls and carts go through the middle, and nothing here stops them. So nothing is in
/// their way.
#[test]
fn nobody_walks_into_what_a_gate_has_on_its_walls() {
    for rules in &RULES {
        let faces = in_the_passage(rules);
        let stone = part(rules.key, "stone");
        // From the ground up to a head, and from there to the top of a load.
        for (from, to, out) in [(0.05, 1.81, 0.19), (1.81, 2.55, 0.30)] {
            let far = meets(&faces, |at| {
                (from..to).contains(&at.y) && at.z.abs() < rules.half - out && at.x.abs() < 12.0
            });
            assert_eq!(far, None, "{} {from}", stone.house);
        }
    }
}

/// The flags in the ground are of the stone of the squares, that the rain makes dark. The cut stones stay as light
/// as they are.
#[test]
fn what_lies_in_the_ground_is_of_a_stone_that_gets_wet() {
    let flat = |face: &[Vec3; 3]| {
        let up = (face[1] - face[0]).cross(face[2] - face[0]).normalize();
        up.y > 0.95 && face.iter().all(|at| at.y < 0.05)
    };
    for site in &SITES {
        let stone = part(site.key, "stone");
        for batch in stone.batches.iter().filter(|b| !b.name.starts_with('~')) {
            let floor: Vec<_> = triangles(batch).filter(flat).collect();
            if batch.name == "paving" {
                assert!(floor.len() > 50, "{}: {}", site.title, floor.len());
                // The cobbles of the street that goes in through the gate lie at 0.024.
                let low = floor.iter().flatten().map(|at| at.y).fold(1.0, f32::min);
                assert!(low > 0.025, "{}: a flag under the street", site.title);
            } else {
                assert!(floor.is_empty(), "{}: {}", site.title, batch.name);
            }
        }
    }
}

/// Behind the towers of the Wool Gate the wall of the city goes past. The stone of the gate lies round its two ends,
/// and nobody can get so near that they would stand in it.
#[test]
fn the_wall_past_the_wool_gate_has_the_stone_of_the_gate_outside_its_own() {
    let site = SITES.iter().find(|site| site.key == "wool").unwrap();
    let stone = part("wool", "stone");
    let middle = Vec3::new(stone.place.x, 0.0, stone.place.y);
    let near = stone.batches.iter().filter(|b| b.name == "wall");
    let faces: Vec<_> = near
        .flat_map(triangles)
        .filter(|face| face.iter().all(|at| at.x > 15.0))
        .collect();
    assert!(faces.len() > 500, "{}", faces.len());
    let city = plan::load();
    for (which, view, _) in &cities() {
        let lift = view.as_ref().map_or(0.0, |v| v.town_lift(&site.tower()));
        let ground = |at: Vec2| view.as_ref().map_or(0.0, |view| view.ground(at));
        let lifts = |id: &str| view.as_ref().map_or(0.0, |view| view.town_lift(id));
        let ring = stand::ring(&city, &ground, &lifts).unwrap();
        let own = |body: &&Masonry| {
            let [x, z] = body.outline[0];
            let at = Vec3::new(x as f32, 0.0, z as f32) - middle;
            let tower = matches!(body.form, Form::Flank { .. });
            !tower && (site.turned().inverse() * at).length() < 60.0
        };
        let bodies: Vec<_> = ring.masonry.iter().filter(own).collect();
        assert!(bodies.len() > 6, "{which:?}: {}", bodies.len());
        let points = |x: f32, z: f32, grow: f64| {
            let at = Rect {
                min: [f64::from(x) - grow, f64::from(z) - grow],
                max: [f64::from(x) + grow, f64::from(z) + grow],
            };
            // How far it is from what stops a body, and from the nearest old stone.
            let least = |far: &dyn Fn(&Masonry) -> f64| {
                bodies.iter().map(|body| far(body)).fold(f64::MAX, f64::min)
            };
            let old = |body: &Masonry| {
                let bare = Masonry {
                    footprint: body.outline,
                    ..*body
                };
                bare.margin(at).unwrap()
            };
            (least(&|body| body.margin(at).unwrap()), least(&old))
        };
        for face in &faces {
            for at in face {
                let world = site.turned() * *at + middle;
                let (solid, stone) = points(world.x, world.z, 0.001);
                assert!(solid < 0.04, "{which:?}: {world} is where one can walk");
                // The side of the tower runs into the wall.
                let hidden = at.z > 15.9 && at.x < 19.2;
                assert!(hidden || stone > 0.02, "{which:?}: {world} is in the wall");
            }
        }
        // As far as it goes, the wall is as high over the gate in both cities.
        for body in &bodies {
            let far = |end: usize| {
                let [x, z] = body.outline[end];
                (Vec3::new(x as f32, 0.0, z as f32) - middle).dot(site.turned() * Vec3::Z)
            };
            for end in [0, 1] {
                if matches!(body.form, Form::Curtain { .. }) && far(end).abs() < 24.6 {
                    let y = body.datum[end] as f32;
                    assert!((y - lift).abs() < 0.002, "{which:?}: {y} {lift}");
                }
            }
        }
    }
}

/// The Wool Gate and the Harne Gate stand open day and night: that is a rule of the city, and their grates only
/// hang there.
#[test]
fn the_grates_are_up_and_stop_nobody() {
    for rules in &RULES {
        let faces = in_the_passage(rules);
        // Nothing but the arch is lower than this in the middle of the passage, over the ground.
        let hangs = |low: f32, high: f32| {
            meets(&faces, |at| {
                at.x.abs() < 3.0 && at.z.abs() < 4.0 && (low..high).contains(&at.y)
            })
        };
        assert_eq!(
            hangs(0.05, rules.grate.unwrap_or(6.0)),
            None,
            "{}",
            rules.key
        );
        let Some(low) = rules.grate else { continue };
        // And the points are right over that.
        assert!(hangs(low, low + 0.5).is_some(), "{}", rules.key);
    }
}

/// The smoke of the watch comes out of the stack that is drawn, in both cities.
#[test]
fn the_smoke_comes_out_of_the_hut_on_the_wall() {
    let cities = cities();
    for (city, view, _) in &cities {
        let anchors = chimneys(view.as_ref());
        assert_eq!(anchors.len(), 1, "{city:?}");
        let stone = part("harne", "stone");
        let site = SITES.iter().find(|site| site.key == "harne").unwrap();
        let foot = view
            .as_ref()
            .map_or(0.0, |view| view.town_lift(&site.tower()));
        let middle = Vec3::new(stone.place.x, foot, stone.place.y);
        let top = site.turned().inverse() * (anchors[0].top - middle);
        // Between the four sides of the stack, and as high as the highest of its stones.
        let near = stone.batches.iter().filter(|batch| batch.name == "cut");
        let corners = near.flat_map(triangles).flatten();
        let stack: Vec<Vec3> = corners.filter(|at| at.distance(top) < 0.8).collect();
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let beside = stack.iter().any(|at| (*at - top).dot(way) > 0.25);
            assert!(beside, "{city:?}: no stone at {way} of {top}");
        }
        let high = stack.iter().map(|at| at.y).fold(f32::MIN, f32::max);
        assert!((high - top.y).abs() < 0.05, "{city:?}: {high} {top}");
        assert_eq!(anchors[0].seed % 4, 0);
    }
}

/// Whether one of these faces of a wall covers this point of it.
fn covered(faces: &[[Vec2; 3]], at: Vec2) -> bool {
    faces.iter().any(|face| {
        let [a, b, c] = face.map(|corner| corner - at);
        let [u, v, w] = [a.perp_dot(b), b.perp_dot(c), c.perp_dot(a)];
        (u >= 0.0 && v >= 0.0 && w >= 0.0) || (u <= 0.0 && v <= 0.0 && w <= 0.0)
    })
}

/// The windows and the doors of a house as the city hangs them.
fn openings(house: &Building, view: Option<&View>) -> Vec<Vec<FacadeOpening>> {
    let (base, eave) = building_verticals(house);
    let door = door_edges().get(&house.id).copied();
    let mut openings = plan_facade_openings(house, door, base, eave);
    let ground = |at: Vec2| view.map_or(0.0, |view| view.ground(at));
    let lift = view.map_or(0.0, |view| view.town_lift(&house.id));
    let landing = view.and_then(|view| view.town_landing(&house.id));
    Foot::new(house, lift, &ground).fit(&mut openings, landing, |_| 0.0);
    openings
}

/// The city hangs its windows and doors in holes that `scripts/gates` left by the same rule, and
/// everywhere else there is stone.
/// The panes hang behind the wall, and one sees them from four hundred metres off, so the plain form has the holes too.
#[test]
fn the_towers_have_a_hole_for_every_window_and_no_other() {
    let plan = plan::load();
    let cities = cities();
    for (site, afar) in SITES.iter().flat_map(|site| [(site, false), (site, true)]) {
        let stone = part(site.key, "stone");
        let middle = Vec3::new(stone.place.x, 0.0, stone.place.y);
        // As they stand in the plan. An old wall has boulders in it.
        let walls = stone.batches.iter();
        let walls = walls.filter(|batch| match batch.name.strip_prefix('~') {
            Some(name) => afar && matches!(name, "wall" | "stone"),
            None => !afar && matches!(batch.name, "wall" | "stone"),
        });
        let walls: Vec<_> = walls
            .flat_map(triangles)
            .map(|face| face.map(|at| site.turned() * at + middle))
            .collect();
        let whose = format!("gate_{}_", site.key);
        for (city, view, _) in &cities {
            let towers = plan.buildings.iter();
            let towers = towers.filter(|house| house.id.starts_with(&whose));
            let mut seen = 0;
            for tower in towers {
                assert!(carves(&tower.id));
                let ring: Vec<Vec2> = tower.polygon.iter().map(|&at| Vec2::from(at)).collect();
                let inside = ring.iter().sum::<Vec2>() / ring.len() as f32;
                for (edge, row) in openings(tower, view.as_ref()).iter().enumerate() {
                    let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]];
                    let (along, long) = (b - a).normalize_and_length();
                    let out = (a - inside).reject_from_normalized(along).normalize();
                    // Those in the plane of this side, as they lie along it and up.
                    let own = walls
                        .iter()
                        .filter(|face| face.iter().all(|at| (at.xz() - a).dot(out).abs() < 0.015));
                    let own: Vec<_> = own
                        .map(|face| face.map(|at| Vec2::new((at.xz() - a).dot(along), at.y)))
                        .collect();
                    let at = |u: f32, y: f32| covered(&own, Vec2::new(u, y));
                    let name = format!("{city:?} {} side {edge}, afar: {afar}", tower.id);
                    for hole in row {
                        let [u, y] = [hole.along, hole.center_y];
                        let [w, h] = [hole.width, hole.height].map(|size| size * 0.5 - 0.03);
                        for (x, up) in [(0.0, 0.0), (w, h), (-w, h), (w, -h), (-w, -h)] {
                            assert!(
                                !at(u + x, y + up),
                                "{name}: stone in the window at {u}, {y}"
                            );
                        }
                        seen += 1;
                    }
                    let (whose, side, middle, half) = WICKET;
                    let wicket = tower.id == whose && edge == side;
                    let through = afar || !at(middle, 1.0);
                    assert!(!wicket || through, "the wicket is walled up");
                    // The slits at the top are the only other holes.
                    for i in 1..(long * 2.0) as usize {
                        for j in 1..30 {
                            let [u, y] = [i, j].map(|k| k as f32 * 0.5 - 0.13);
                            let open = row.iter().any(|hole| {
                                (hole.along - u).abs() < hole.width * 0.5 + 0.02
                                    && (hole.center_y - y).abs() < hole.height * 0.5 + 0.02
                            });
                            let open =
                                open || wicket && (u - middle).abs() < half + 0.02 && y < 2.12;
                            assert!(open || at(u, y), "{name}: no wall at {u}, {y}");
                        }
                    }
                }
            }
            // One or two doors, and up to sixteen windows on each of eight sides.
            println!("{city:?}: {seen} windows and doors at the {}", site.title);
            assert!((70..=130).contains(&seen), "{}: {seen}", site.title);
        }
    }
}

/// The clock turns the same hinges and lifts the same bar. Only what hangs on them is other.
#[test]
fn what_is_seen_hangs_on_what_the_clock_moves() {
    let mut app = App::new();
    app.add_systems(Startup, |mut commands: Commands| {
        let (mesh, finish) = (Handle::default(), Handle::default());
        spawn_gate_mechanisms(&mut commands, &mesh, &mesh, &finish, &finish, &finish);
        let sites = SITES.iter().filter(|site| site.leaves.is_some());
        let leaves = sites.flat_map(|site| [(site, "south"), (site, "north")]);
        let pieces = leaves.chain([(&SITES[0], "bar")]);
        let pieces: Vec<_> = pieces
            .map(|(site, what)| Piece {
                site,
                what,
                name: site.named(what, "oak", false),
                mesh: Handle::default(),
                material: Handle::default(),
                range: VisibilityRange::abrupt(0.0, NEAR_M),
                shadow: true,
            })
            .collect();
        commands.queue(move |world: &mut World| dress(world, pieces));
    });
    app.update();
    let world = app.world_mut();
    let mut hinges = world.query::<(&GateLeaf, &Transform, &Children)>();
    let mut seen = 0;
    for (leaf, hinge, wood) in hinges.iter(world) {
        let site = SITES.iter().find(|site| site.leaves == Some(leaf.gate));
        let site = site.unwrap();
        let what = if leaf.open_yaw > 0.0 {
            "south"
        } else {
            "north"
        };
        assert_eq!(wood.len(), 1);
        let name = world.get::<Name>(wood[0]).unwrap();
        assert_eq!(name.as_str(), site.named(what, "oak", false));
        // As it is shut it goes from its hinge over the passage, and it opens towards the city.
        let pose = world.get::<Transform>(wood[0]).unwrap().rotation;
        let along = pose
            * if what == "south" {
                Vec3::Z
            } else {
                Vec3::NEG_Z
            };
        let [from, to] = match leaf.gate {
            GateKind::River => [RIVER_MIN_Z, RIVER_MAX_Z],
            GateKind::Stone => [STONE_MIN_Z, STONE_MAX_Z],
        };
        let toe = hinge.translation.z + along.z * (to - from) * 0.5;
        assert!((toe - (from + to) * 0.5).abs() < 1e-3, "{name}: {toe}");
        let open = Quat::from_rotation_y(leaf.open_yaw) * along;
        assert!(open.dot(pose * Vec3::X) > 0.999, "{name} opens {open}");
        seen += 1;
    }
    assert_eq!(seen, 4);
    let mut bars =
        world.query_filtered::<(&Transform, &Children, Has<Mesh3d>), With<RiverGateBar>>();
    let (bar, wood, drawn) = bars.single(world).unwrap();
    assert!(!drawn && wood.len() == 1);
    let own = world.get::<Transform>(wood[0]).unwrap();
    let size = bar.scale * own.scale;
    assert!((size - Vec3::ONE).abs().max_element() < 1e-5, "{size}");
    let mut sockets = world.query_filtered::<&Visibility, With<RiverSocket>>();
    assert!(sockets.iter(world).all(|seen| *seen == Visibility::Hidden));
}
