use super::*;
use crate::{
    city::{
        create_materials, plan, point_in_polygon, segment_distance_squared, terrain_trial::View,
    },
    controller::WALK_BAND_HI,
    ground::Ground,
};
use cathedral_sim::NavData;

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
/// Half as broad as the player, with a little to spare.
const BODY: f32 = 0.36;

/// Runs in both cities, with the height of the street over the floor of the church and that
/// of the floor of the charnel house.
fn in_both(check: impl Fn(&str, &dyn Fn(Vec2) -> f32, f32)) {
    check("level", &|_| 0., 0.);
    let view = View::terraces();
    let floor = view.town_lift(CHURCH);
    let base = view.town_lift(CHARNEL) - floor;
    check("terraces", &|at| view.ground(at) - floor, base);
}

fn batches(b: &Batches) -> [(&'static str, &MeshData); 13] {
    [
        ("wall", &b.wall.mesh),
        ("stone", &b.stone.mesh),
        ("blocks", &b.blocks.mesh),
        ("path", &b.path.mesh),
        ("rubble", &b.rubble.mesh),
        ("lime", &b.lime.mesh),
        ("wood", &b.wood.mesh),
        ("tile", &b.tile.mesh),
        ("slate", &b.slate.mesh),
        ("iron", &b.iron.mesh),
        ("glass", &b.glass.mesh),
        ("turf", &b.turf.mesh),
        ("plain", &b.plain.mesh),
    ]
}

fn corners(mesh: &MeshData) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    mesh.indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize])))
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

#[test]
fn the_bell_hangs_where_she_is_heard() {
    assert_eq!(Vec2::from(church::TURRET), SMALLVOICE_TOWER.xz());
    let radii = bell::SHELL.iter().map(|ring| ring[0]);
    assert!(radii.fold(0., f32::max) < church::TURRET_HALF - 0.6);
    in_both(|city, street, _| {
        let y = bell_height(street);
        let [floor, roof] = church::CHAMBER;
        assert!(floor + 0.4 < y - 0.62, "{city}: {y}");
        assert!(y + bell::AXLE + 0.2 < roof, "{city}: {y}");
    });
    let view = View::terraces();
    let floor = view.town_lift(CHURCH);
    let seen = floor + bell_height(&|at| view.ground(at) - floor);
    let heard = Ground::on(view.feet()).over(SMALLVOICE_TOWER).y;
    assert!(
        (seen - heard).abs() < 0.05,
        "seen at {seen}, heard from {heard}"
    );
}

#[test]
fn she_swings_once_to_a_stroke() {
    let strokes: Vec<f64> = (0..5).map(|i| 10. + 3. * f64::from(i)).collect();
    assert_eq!(bell::swing(&[], 9.), 0.);
    assert_eq!(bell::swing(&strokes, 9.), 0.);
    assert!(bell::swing(&strokes, 10.).abs() < 1e-5);
    for at in &strokes[1..] {
        assert!(bell::swing(&strokes, *at) > 0.99);
        if *at > 14. {
            assert!(bell::swing(&strokes, at - 1.5) < -0.99);
        }
    }
    // She never jumps, and comes to rest.
    let mut last = 0.;
    for i in 0..4_000 {
        let now = bell::swing(&strokes, 9. + 0.01 * f64::from(i));
        assert!((now - last).abs() < 0.04, "{i}: {last} {now}");
        last = now;
    }
    assert_eq!(last, 0.);
}

#[test]
fn every_face_is_sound_and_turned_the_way_it_is_lit() {
    in_both(|city, street, base| {
        let b = carved(street, base);
        let mut all = 0;
        for (name, mesh) in batches(&b) {
            assert!(!mesh.is_empty(), "{city}: {name}");
            assert_eq!(mesh.positions.len(), mesh.colors.len());
            for value in mesh.positions.iter().chain(&mesh.normals).flatten() {
                assert!(value.is_finite(), "{city}: {name}");
            }
            assert!(mesh.uvs.iter().flatten().all(|v| v.is_finite()), "{name}");
            assert!(
                mesh.colors.iter().flatten().all(|v| (0.0..6.).contains(v)),
                "{city}: {name}"
            );
            for t in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
                let at = |i: usize| Vec3::from_array(mesh.positions[i]);
                let face = (at(b) - at(a)).cross(at(c) - at(a));
                let lit = [a, b, c].map(|i| Vec3::from_array(mesh.normals[i]));
                let turned = face.length() > 1e-6 && face.dot(lit[0] + lit[1] + lit[2]) <= 0.;
                assert!(!turned, "{city}: {name} at {}", at(a));
            }
            all += mesh.indices.len() / 3;
        }
        println!("MAREN {city} triangles={all}");
        assert!((150_000..260_000).contains(&all), "{city}: {all}");
    });
}

/// People go in by the doors 731 and 670, and their first steps are in the dark behind.
#[test]
fn nothing_is_in_the_way_behind_the_two_doors() {
    let doors = [
        (vec2(-175.5, -267.6), Vec3::X, 0.),
        (vec2(-177.5, -248.6), Vec3::NEG_X, 1.),
    ];
    in_both(|city, street, base| {
        let b = carved(street, base);
        for (door, way, own) in doors {
            let from = vec3(door.x, own * base, door.y);
            for (name, mesh) in batches(&b) {
                for piece in corners(mesh) {
                    let low = piece[0].min(piece[1]).min(piece[2]) - from;
                    let high = piece[0].max(piece[1]).max(piece[2]) - from;
                    let near = if way.x > 0. { low.x } else { -high.x };
                    let far = if way.x > 0. { high.x } else { -low.x };
                    let within = far > 0.05
                        && near < 1.75
                        && low.z < 0.62
                        && high.z > -0.62
                        && low.y < 2.4
                        && high.y > 0.1;
                    assert!(!within, "{city}: {name} stands behind the door at {door}");
                }
            }
        }
    });
}

/// The gable to the Green and the side of the charnel house lie on the old walls, for the
/// leaves of the doors hang in those.
#[test]
fn the_two_doors_hang_in_walls() {
    let plan = plan::load();
    let house = |id: &str| plan.buildings.iter().find(|b| b.id == id).unwrap();
    let on_wall = |id: &str, p: Vec2| {
        let ring = &house(id).polygon;
        (0..ring.len()).any(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            segment_distance_squared(p, a.into(), b.into()) < 1e-6
        })
    };
    let south = church::halls()[1].front;
    let door = south.at(church::GREEN_DOOR, 0., 0.).xz();
    assert!(door.distance(vec2(-175.5, -267.6)) < 0.001, "{door}");
    assert!(on_wall(CHURCH, door));
    let north = charnel::hall(0.).flank(1.);
    assert!(on_wall(CHARNEL, north.at(4., 0., 0.).xz()));
}

/// The church and its yard take the place of one solid block, within its walls.
#[test]
fn the_yard_is_walled_in_and_the_player_can_reach_the_door() {
    let plan = plan::load();
    let house = plan.buildings.iter().find(|b| b.id == CHURCH).unwrap();
    let ring = &house.polygon;
    in_both(|city, street, base| {
        let low = low_solids(street);
        for (solid, y) in &low {
            assert!(y[0] < y[1], "{city}: {solid:?} {y:?}");
            for corner in solid {
                let edge = |i: usize| {
                    let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                    segment_distance_squared((*corner).into(), a.into(), b.into())
                };
                let on = (0..ring.len()).any(|i| edge(i) < 4e-6);
                assert!(
                    on || point_in_polygon((*corner).into(), ring),
                    "{city}: {corner:?} is out of the old walls"
                );
            }
        }
        for (solid, y) in high_solids(street, base) {
            let ground = solid.map(|p| street(p.into())).into_iter();
            let over = y[0] - ground.fold(f32::MIN, f32::max);
            assert!(over > WALK_BAND_HI + 0.4, "{city}: {solid:?} {y:?}");
        }
        // From the Green through the gate, and on to the door in the south arm.
        let all: Vec<Solid> = low.into_iter().chain(street_solids(street)).collect();
        let door = Vec2::from(church::SOUTH_DOOR) - Vec2::Y * 0.45;
        let bend = vec2(door.x, yard::GATE[1]);
        let way = [vec2(-181., yard::GATE[1]), bend, door];
        for pair in way.windows(2) {
            for i in 0..=100 {
                let p = pair[0].lerp(pair[1], i as f32 / 100.);
                let foot = street(p);
                for (solid, y) in &all {
                    let beside = y[1] < foot + 0.05 || y[0] > foot + WALK_BAND_HI;
                    assert!(
                        beside || from_solid(p, solid) > BODY,
                        "{city}: {solid:?} stops the player at {p}"
                    );
                }
            }
        }
        // The counter-example: over the graves there is no way.
        let p = vec2(-175.2, -277.);
        assert!(all.iter().any(|(solid, _)| from_solid(p, solid) < BODY));
    });
}

/// What stands before the old walls stands where nobody walks, in either city. The outer post of
/// the porch is beyond the places where people wait out the rain.
#[test]
fn the_posts_are_in_nobodys_way() {
    let solids = street_solids(&|_| 0.);
    assert_eq!(solids.len(), 5);
    let porch = church::porch_front();
    let [u, d] = church::PORCH_POSTS[1];
    let outer = porch.at(u, 0., d).xz();
    for (city, json, bits) in NETS {
        let nav = NavData::from_parts(json, bits).unwrap();
        let grid = nav.grid();
        // Control: a post in the lane before the gate.
        let lane = upright([-179., -272., -178.5, -271.5], [0., 2.5]);
        let (mut cells, mut caught) = (0, 0);
        for row in 0..grid.h {
            for col in 0..grid.w {
                let (x, z) = grid.centre(row, col);
                let p = vec2(x as f32, z as f32);
                let near = (-200.0..-100.).contains(&p.x) && (-305.0..-230.).contains(&p.y);
                if !near || !nav.is_walkable(x, z) {
                    continue;
                }
                cells += 1;
                for (ring, _) in &solids {
                    assert!(from_solid(p, ring) > 0., "{city}: {p} in {ring:?}");
                }
                caught += usize::from(from_solid(p, &lane.0) == 0.);
            }
        }
        assert!(cells > 20_000, "{city}: {cells}");
        assert!(caught > 0, "{city}: the test sees nothing");
    }
    // They spread at most 3.5 m from the middle of the shelter.
    let shelter = vec2(-118., -257.1);
    assert!(shelter.distance(outer) > 3.5 + 1.);
}

/// Whoever waits out the rain at the north door has the roof over them.
#[test]
fn the_porch_covers_those_who_wait_out_the_rain() {
    in_both(|city, street, base| {
        let b = carved(street, base);
        let roof: Vec<[Vec3; 3]> = corners(&b.slate.mesh).collect();
        for place in [
            vec2(-117.875, -257.125),
            vec2(-117.9, -254.),
            vec2(-115.375, -253.625),
            vec2(-113.375, -253.625),
            vec2(-115.375, -251.625),
            vec2(-113.375, -251.625),
            vec2(-114.6, -257.1),
        ] {
            let foot = street(place);
            let covered = roof.iter().any(|piece| {
                let ring = piece.map(|p| [p.x, p.z]);
                point_in_polygon(place, &ring) && piece.iter().all(|p| p.y > foot + 2.)
            });
            assert!(covered, "{city}: the rain falls on {place}");
        }
    });
}

/// The streets of the city that climbs end at the old line of the walls, and the soil under
/// the houses lies deeper. A wall a hand behind that line would have a ditch at its foot.
#[test]
fn no_wall_stands_behind_the_edge_of_the_street() {
    let lines = [
        church::halls()[0].front.at(0., 0., 0.).z + 236.6,
        church::halls()[1].front.at(0., 0., 0.).x + 175.5,
        church::halls()[1].flank(1.).at(0., 0., 0.).z + 254.6,
        church::halls()[2].front.at(0., 0., 0.).x + 106.5,
        church::halls()[2].flank(-1.).at(0., 0., 0.).z + 257.6,
        church::halls()[3].front.at(0., 0., 0.).z + 298.6,
        charnel::hall(0.).front.at(0., 0., 0.).z + 239.6,
        charnel::hall(0.).flank(1.).at(0., 0., 0.).x + 177.5,
        charnel::face().at(0., 0., 0.).x + 189.5,
    ];
    for (i, off) in lines.into_iter().enumerate() {
        assert!(off.abs() < 0.002, "wall {i} is {off} m off the line");
    }
    // The grass comes in from the street without a step.
    in_both(|city, street, base| {
        let b = carved(street, base);
        let gate = yard::GATE[1];
        for p in b.turf.mesh.positions.iter().map(|p| Vec3::from_array(*p)) {
            let at_gate = (p.x + 175.5).abs() < 0.01 && (p.z - gate).abs() < 1.9;
            let over = p.y - street(p.xz());
            assert!(!at_gate || over < 0.01, "{city}: {p} floats {over} m");
        }
    });
}

/// No grave stands on another, on the way to the door or against a wall.
#[test]
fn every_grave_has_its_place() {
    let graves = yard::graves();
    assert!(graves.len() > 60, "{}", graves.len());
    for (i, grave) in graves.iter().enumerate() {
        let p = vec2(grave[0], grave[1]);
        let inside =
            |[x0, z0, x1, z1]: &[f32; 4]| (*x0..*x1).contains(&p.x) && (*z0..*z1).contains(&p.y);
        assert!(GARTHS.iter().any(inside), "{p} is not in the yard");
        assert!(!church::BLOCKS.iter().any(inside), "{p} is in the church");
        for other in &graves[..i] {
            let far = p.distance(vec2(other[0], other[1]));
            assert!(far > 1., "{p} stands {far} from the next");
        }
    }
}

/// A slab that looks up at the sky has only half its light (`dull`), and at night it looked like one
/// more open grave. The path is lifted out of the dark, and so are they.
#[test]
fn the_stones_that_lie_in_the_grass_are_lifted_with_the_path() {
    let lying = |grave: &[f32; 6]| (grave[5] > yard::CROSS).then(|| vec2(grave[0], grave[1]));
    let lying: Vec<Vec2> = yard::graves().iter().filter_map(lying).collect();
    assert!(!lying.is_empty());
    in_both(|city, street, base| {
        let b = carved(street, base);
        let over = |mesh: &MeshData, at: Vec2| {
            let level = |[a, b, c]: &[Vec3; 3]| (b - a).cross(c - a).normalize_or_zero().y > 0.9;
            let holds = |t: [Vec3; 3]| point_in_polygon(at, &t.map(|p| [p.x, p.z]));
            corners(mesh).filter(level).any(holds)
        };
        for &at in &lying {
            // Off the line between the two halves of its upper side.
            let at = at + vec2(0.07, 0.03);
            assert!(over(&b.path.mesh, at), "{city}: {at} is not of the path");
            assert!(!over(&b.stone.mesh, at), "{city}: {at} is of the walls");
        }
    });
}

/// The grass and the fence fade far away, and the shader measures that from their zero.
#[test]
fn whoever_stands_at_the_gate_sees_all_of_it() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let world = app.world_mut();
    let assets = world.resource::<AssetServer>().clone();
    let city = create_materials(&assets, &mut Assets::default(), &mut Assets::default());
    spawn(
        &mut world.commands(),
        &mut Assets::default(),
        &assets,
        &mut Assets::default(),
        &city,
        &mut CollisionWorld::default(),
        &|_| 0.,
        &|_| 0.,
    );
    world.flush();
    let eye = vec3(-190., 1.65, -271.75);
    let (mut names, mut fading) = (Vec::new(), 0);
    let mut all = world.query::<(&Name, &Transform, Option<&VisibilityRange>)>();
    for (name, place, fade) in all.iter(world) {
        if let Some(fade) = fade {
            let far = place.translation.distance(eye);
            assert!(far < fade.end_margin.start, "{name} is gone at {far} m");
            fading += 1;
        }
        names.push(name.as_str().to_owned());
    }
    assert_eq!(fading, 2);
    for part in ["walls", "blocks", "tiles", "turf", "ironwork", "grass"] {
        assert!(names.contains(&format!("Saint Maren's {part}")), "{part}");
    }
    // Or the grass by the wall would be black at noon again.
    for (batch, _) in LIFTED {
        assert!(names.iter().any(|name| name == batch), "{batch}");
    }
    assert!(names.contains(&"Maren Smallvoice".to_owned()));
}

/// Where the gravedigger and the sexton are to stand ("Vem som går in i rummen" in
/// `features/implemented/gangvagarna_bakas_om.md`), and where they come from.
const AT_THE_GRAVE: [Vec2; 2] = [vec2(-150.125, -286.625), vec2(-151.875, -287.375)];
const FROM: Vec2 = vec2(-154.875, -285.125);

/// The open grave is a hole in the grass and in the soil of the level city, clear of the other graves
/// and of the church, and there is room beside it and on the way there.
#[test]
fn those_who_dig_have_room_beside_an_open_grave() {
    let [x0, z0, x1, z1] = grave::PIT;
    let heart = vec2((x0 + x1) / 2., (z0 + z1) / 2.);
    let over = |mesh: &MeshData| {
        let above = corners(mesh).filter_map(|corners| {
            let ring = corners.map(|p| p.xz().to_array());
            let top = corners.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            point_in_polygon(heart + vec2(0.07, 0.05), &ring).then_some(top)
        });
        above.fold(f32::MIN, f32::max)
    };
    in_both(|city, street, base| {
        let solids = dug_solids(street);
        for (ring, y) in &solids {
            assert!(y[0] < y[1]);
            for p in AT_THE_GRAVE {
                let room = from_solid(p, ring);
                assert!(room > 0.45, "{city}: {room} m at {p}");
                for k in 0..=20 {
                    let way = from_solid(FROM.lerp(p, k as f32 / 20.), ring);
                    assert!(way > 0.4, "{city}: {way} m on the way to {p}");
                }
            }
            for [x, z, _, _, _, shape] in yard::graves() {
                let near = from_solid(vec2(x, z), ring);
                assert!(near > 0.6, "{city}: a stone of kind {shape} at {x} {z}");
            }
            for p in ring.map(Vec2::from) {
                let [from_x, from_z, to_x, to_z] = GARTHS[1];
                assert!(p.x > from_x && p.x < to_x && p.y > from_z && p.y < to_z);
            }
        }
        let b = carved(street, base);
        let floor = over(&b.turf.mesh) - street(heart);
        assert!((-0.86..-0.6).contains(&floor), "{city}: {floor}");
    });
    // The soil of the level city is as large as it was, but for the grave.
    let area = |[x0, x1, z0, z1]: [f32; 4]| f64::from(x1 - x0) * f64::from(z1 - z0);
    let sheet = [-400., 300., -500., 390.];
    let left: f64 = round_the_grave(sheet).map(area).sum();
    let gone = area(sheet) - left;
    assert!((gone - area([x0, x1, z0, z1])).abs() < 0.05, "{gone}");
    assert!(
        !round_the_grave(sheet)
            .any(|[a, c, e, g]| { (a..c).contains(&heart.x) && (e..g).contains(&heart.y) })
    );
}
