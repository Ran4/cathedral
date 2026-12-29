use super::*;
use crate::city::{
    Building, FacadeOpening, building_verticals,
    coswald::tests::cities,
    door_edges,
    footings::Foot,
    gates::{
        LEAF_HEIGHT, MEETING_GAP, RIVER_BAR_LOCKED_Y, RIVER_BAR_RAISED_Y, RIVER_BAR_X, RIVER_MAX_Z,
        RIVER_MIN_Z, spawn_gate_mechanisms,
    },
    plan, plan_facade_openings,
};
use std::f32::consts::FRAC_PI_2;

/// The middle of the passage in the plan, and half its width.
const MIDDLE: Vec2 = Vec2::new(-353.5, -94.5);
const HALF_M: f32 = (RIVER_MAX_Z - RIVER_MIN_Z) * 0.5;
const LONG_M: f32 = HALF_M - MEETING_GAP * 0.5;

fn part(name: &str) -> Hall {
    let own = parts().into_iter().find(|part| part.house == name);
    own.unwrap_or_else(|| panic!("no {name}"))
}

/// The faces of a part that is drawn near by, but for these materials.
fn faces(part: &Hall, without: &[&str]) -> Vec<[Vec3; 3]> {
    let near = part.batches.iter();
    let near = near.filter(|batch| !batch.name.starts_with('~') && !without.contains(&batch.name));
    near.flat_map(|batch| {
        let mesh = &batch.mesh;
        mesh.indices
            .chunks_exact(3)
            .map(|face| [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize])))
    })
    .collect()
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
    let [mut near, mut afar] = [0, 0];
    for part in parts() {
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
    println!("RIVER GATE near={near} afar={afar}");
    assert!((15_000..=30_000).contains(&near), "{near}");
    assert!((300..=2_000).contains(&afar), "{afar}");
}

/// The mechanism is measured by its old planks (`wall_ground/tests/mechanisms.rs`), so what is seen of it has to
/// be just as large.
#[test]
fn the_leaves_and_the_bar_are_as_large_as_what_the_clock_moves() {
    for (name, side) in [("river south", 1.0), ("river north", -1.0)] {
        let leaf = part(name);
        for afar in [false, true] {
            let [low, high] = bounds(&leaf.batches, |name| name.starts_with('~') == afar);
            let [from, to] = if side > 0.0 {
                [low.z, high.z]
            } else {
                [-high.z, -low.z]
            };
            assert!(from.abs() < 0.02, "{name} begins at {from}");
            assert!((to - LONG_M).abs() < 0.02, "{name} is {to} long");
            assert!(low.y >= 0.0 && low.y < 0.15, "{name} hangs at {}", low.y);
            assert!((high.y - LEAF_HEIGHT).abs() < 0.03, "{name}: {}", high.y);
            // The planks were 23 cm to each side, and the irons behind them went out to 44.
            assert!(low.x > -0.27 && low.x < -0.15, "{name}: {}", low.x);
            assert!(high.x < 0.443 && high.x > 0.15, "{name}: {}", high.x);
        }
    }
    let bar = part("river bar");
    for wood in ["oak", "~oak"] {
        let [low, high] = bounds(&bar.batches, |name| name == wood);
        let half = Vec3::new(0.31, 0.24, HALF_M + 0.9);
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

/// The leaves swing free of the arches from one stop to the other, and the bar goes up and down between
/// them.
#[test]
fn nothing_is_in_the_way_of_the_leaves_and_the_bar() {
    let stone = part("river stone");
    // The sill lies in the ground, and the wheels run on the tracks.
    let faces = faces(&stone, &[]);
    // Where they stand open they are half in the wall of the towers, as ever.
    let beside_walls = |at: Vec3| at.z.abs() < HALF_M - 0.3;
    let faces: Vec<_> = faces
        .into_iter()
        .filter(|face| {
            let [low, high] = [f32::min, f32::max].map(|end| {
                let far = face.iter().map(|at| at.z);
                far.reduce(end).unwrap()
            });
            face.iter().any(|at| at.y > 0.05) && low < HALF_M - 0.02 && high > 0.02 - HALF_M
        })
        .collect();
    let struck = |tall: f32| {
        (0..=24).find_map(|step| {
            let yaw = FRAC_PI_2 * step as f32 / 24.0;
            meets(&faces, |at| {
                if !beside_walls(at) || !(0.06..tall).contains(&at.y) {
                    return false;
                }
                [1.0, -1.0].into_iter().any(|side| {
                    let hinge = Vec3::new(0.0, 0.0, -side * HALF_M);
                    let own = Quat::from_rotation_y(-side * yaw) * (at - hinge);
                    let along = own.z * side;
                    (0.3..LONG_M).contains(&along) && own.x.abs() < 0.24
                })
            })
            .map(|at| (step, at))
        })
    };
    assert_eq!(struck(LEAF_HEIGHT + 0.2), None);
    // Control: leaves two metres higher would meet the stones that the arch towards the city comes
    // down on.
    assert!(struck(LEAF_HEIGHT + 2.0).is_some());

    let across = RIVER_BAR_X - MIDDLE.x;
    let bar = |high: f32| {
        meets(&faces, |at| {
            (at.x - across).abs() < 0.32
                && at.z.abs() < HALF_M - 0.02
                && (RIVER_BAR_LOCKED_Y - 0.25..high).contains(&at.y)
        })
    };
    assert_eq!(bar(RIVER_BAR_RAISED_Y + 0.25), None);
    // Control: half a metre higher it is in the vault.
    assert!(bar(RIVER_BAR_RAISED_Y + 0.75).is_some());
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
#[test]
fn the_towers_have_a_hole_for_every_window_and_no_other() {
    let stone = part("river stone");
    let walls: Vec<_> = stone
        .batches
        .iter()
        .filter(|batch| batch.name == "wall")
        .flat_map(|batch| {
            let mesh = &batch.mesh;
            let faces = mesh.indices.chunks_exact(3);
            faces.map(|face| [0, 1, 2].map(|k| Vec3::from(mesh.positions[face[k] as usize])))
        })
        .collect();
    let plan = plan::load();
    for (city, view, _) in cities() {
        let towers = plan.buildings.iter().filter(|house| carves(&house.id));
        let mut seen = 0;
        for tower in towers {
            let ring: Vec<Vec2> = tower.polygon.iter().map(|&at| Vec2::from(at)).collect();
            let inside = ring.iter().sum::<Vec2>() / ring.len() as f32;
            for (edge, row) in openings(tower, view.as_ref()).iter().enumerate() {
                let [a, b] = [ring[edge], ring[(edge + 1) % ring.len()]];
                let (along, long) = (b - a).normalize_and_length();
                let out = (a - inside).reject_from_normalized(along).normalize();
                // Those in the plane of this side, as they lie along it and up.
                let from = a - MIDDLE;
                let own = walls.iter().filter(|face| {
                    face.iter()
                        .all(|at| (at.xz() - from).dot(out).abs() < 0.015)
                });
                let own: Vec<_> = own
                    .map(|face| face.map(|at| Vec2::new((at.xz() - from).dot(along), at.y)))
                    .collect();
                let at = |u: f32, y: f32| covered(&own, Vec2::new(u, y));
                let name = format!("{city:?} {} side {edge}", tower.id);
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
                // The slits at the top are the only other holes.
                for i in 1..(long * 2.0) as usize {
                    for j in 1..30 {
                        let [u, y] = [i, j].map(|k| k as f32 * 0.5 - 0.13);
                        let open = row.iter().any(|hole| {
                            (hole.along - u).abs() < hole.width * 0.5 + 0.02
                                && (hole.center_y - y).abs() < hole.height * 0.5 + 0.02
                        });
                        assert!(open || at(u, y), "{name}: no wall at {u}, {y}");
                    }
                }
            }
        }
        // Two doors, and up to sixteen windows on each of eight sides.
        println!("{city:?}: {seen} windows and doors in the towers of the River Gate");
        assert!((70..=130).contains(&seen), "{seen}");
    }
}

/// The clock turns the same hinges and lifts the same bar. Only what hangs on them is other.
#[test]
fn what_is_seen_hangs_on_what_the_clock_moves() {
    let mut app = App::new();
    app.add_systems(Startup, |mut commands: Commands| {
        let (mesh, finish) = (Handle::default(), Handle::default());
        spawn_gate_mechanisms(&mut commands, &mesh, &mesh, &finish, &finish, &finish);
        let pieces = ["river south", "river north", "river bar"].map(|part| Piece {
            part,
            name: titled(part, "oak", false),
            mesh: Handle::default(),
            material: Handle::default(),
            range: VisibilityRange::abrupt(0.0, NEAR_M),
            shadow: true,
        });
        commands.queue(move |world: &mut World| dress(world, pieces.into()));
    });
    app.update();
    let world = app.world_mut();
    let mut hinges = world.query::<(&GateLeaf, &Transform, &Children)>();
    for (leaf, hinge, wood) in hinges.iter(world) {
        let names = wood.iter().map(|piece| world.get::<Name>(piece).unwrap());
        let names: Vec<&str> = names.map(Name::as_str).collect();
        if leaf.gate == GateKind::Stone {
            assert!(names.len() == 20 && hinge.translation.x == 346.5);
            continue;
        }
        // The leaf that opens towards higher Z hangs in the south.
        let south = hinge.translation.z == RIVER_MIN_Z;
        let whose = if south { "south" } else { "north" };
        assert_eq!(names, [format!("River Gate {whose} leaf oak")]);
        assert_eq!(leaf.open_yaw > 0.0, south);
    }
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
