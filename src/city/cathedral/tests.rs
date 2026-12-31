use super::*;
use crate::controller::CollisionWorld;
use bevy::{
    math::Affine3A,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
};
use cathedral_sim::NavData;

fn batches(works: &Works) -> [(&'static str, &crate::city::MeshData); 8] {
    [
        ("masonry", &works.stone.mesh),
        ("carving", &works.fine.mesh),
        ("blind arches", &works.thin.mesh),
        ("webs", &works.webs.mesh),
        ("glass", &works.glass.mesh),
        ("roofs", &works.lead.mesh),
        ("doors and louvres", &works.wood.mesh),
        ("soot", &works.soot.mesh),
    ]
}

/// The first thing a look meets: which batch, and how far off.
fn look(works: &Works, eye: Vec3, aim: Vec3) -> Option<(&'static str, f32)> {
    meet(&batches(works), eye, aim - eye)
}

fn meet(
    meshes: &[(&'static str, &crate::city::MeshData)],
    eye: Vec3,
    way: Vec3,
) -> Option<(&'static str, f32)> {
    let ray = Ray3d::new(eye, Dir3::new(way).unwrap());
    meshes
        .iter()
        .filter_map(|&(name, mesh)| {
            let hit = ray_mesh_intersection(
                ray,
                &Affine3A::IDENTITY,
                &mesh.positions,
                None,
                Some(&mesh.indices),
                None,
                Backfaces::Include,
            )?;
            Some((name, hit.distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Finite, coloured, and lit from the side it faces.
fn sound(name: &str, mesh: &crate::city::MeshData) {
    assert_eq!(mesh.positions.len(), mesh.colors.len());
    for ((p, n), c) in mesh.positions.iter().zip(&mesh.normals).zip(&mesh.colors) {
        assert!(
            p.iter().chain(n).chain(c).all(|v| v.is_finite()),
            "{name}: {p:?}"
        );
    }
    for t in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.positions[i as usize]));
        let turn = (b - a).cross(c - a);
        if turn.length() < 1e-4 {
            continue;
        }
        let normals: Vec3 = t
            .iter()
            .map(|&i| Vec3::from(mesh.normals[i as usize]))
            .sum();
        assert!(turn.dot(normals) > 0., "{name}: inside out at {a}");
    }
}

/// From where it is seen so, the church that is cut for far away looks as the other does: what one
/// meets first is as far off, but for what is smaller than a pixel.
#[test]
fn cut_for_far_away_it_is_the_same_church_in_half_as_many_corners() {
    let (near, far) = (carved(), carved_for_afar());
    let count = |works: &Works| {
        let batches = [&works.stone, &works.fine, &works.thin];
        batches
            .map(|batch| batch.mesh.triangles())
            .iter()
            .sum::<u32>()
    };
    let (fine, coarse) = (count(&near), count(&far));
    assert!(coarse * 2 < fine, "{coarse} of {fine}");
    for ((name, near), (_, far)) in batches(&near).into_iter().zip(batches(&far)) {
        sound(name, far);
        if near.positions.is_empty() {
            continue;
        }
        let ends = |mesh: &crate::city::MeshData| {
            let mut places = mesh.positions.iter().map(|p| Vec3::from_array(*p));
            let first = places.next().unwrap();
            places.fold([first; 2], |[low, high], p| [low.min(p), high.max(p)])
        };
        for (near, far) in ends(near).into_iter().zip(ends(far)) {
            assert!(near.distance(far) < 0.35, "{name}: {near} and {far}");
        }
    }
    let mut same = 0;
    let mut met = 0;
    for from in 0..12 {
        let (sin, cos) = (std::f32::consts::TAU * from as f32 / 12.).sin_cos();
        let eye = vec3(sin * CHANGE_M, 5. + 12. * (from % 4) as f32, cos * CHANGE_M);
        let across = vec3(cos, 0., -sin);
        for i in 0..14 {
            let wide = 6.3 * i as f32 - 41.;
            let aim = across * wide + Vec3::Y * (6. + (i * 5 % 14) as f32 * 3.7);
            let [near, far] = [&near, &far].map(|works| look(works, eye, aim));
            met += usize::from(near.is_some());
            same += usize::from(match (near, far) {
                (Some((_, near)), Some((_, far))) => (near - far).abs() < 0.3,
                (None, None) => true,
                _ => false,
            });
        }
    }
    assert!(met > 100, "{met}");
    assert!(same >= 164, "only {same} of 168");
}

/// The orders of the main door are narrower than the saints in them. What does not fit has to
/// end in the wall beside the outermost, not come out through its face.
#[test]
fn the_saints_of_the_main_door_do_not_come_through_the_wall_beside_it() {
    let works = carved();
    let edge = DOOR.half + ORDERS as f32 * ORDER.x;
    let mut within = 0;
    for &[x, y, z] in &works.fine.mesh.positions {
        if (edge..edge + 0.8).contains(&x.abs()) && (2.15..4.6).contains(&y) && z > 80.6 {
            assert!(z < PORCH - 0.02, "through the wall at {x} {y} {z}");
            within += 1;
        }
    }
    assert!(within > 50, "{within}");
}

/// How far out from the axis the church may stand at the height of people: the old faces
/// of its walls and a hand's breadth or two more.
fn reach(z: f32) -> f32 {
    if (-40.4..-5.6).contains(&z) {
        68.7
    } else {
        45.4
    }
}

#[test]
fn sound_stone_within_the_budget_and_clear_of_the_walkers() {
    let works = carved();
    let mut triangles = 0;
    for (name, mesh) in batches(&works) {
        triangles += mesh.indices.len() / 3;
        println!("{name}: {} triangles", mesh.indices.len() / 3);
        sound(name, mesh);
        for p in &mesh.positions {
            // Nothing but the flags reaches into the walking net below a man's height.
            let [x, y, z] = *p;
            assert!(
                y > 2.5 || y < 0.02 || (z <= west_front::OUT + 0.07 && x.abs() <= reach(z)),
                "{name} stands in the way at {p:?}"
            );
        }
    }
    println!("in all: {triangles} triangles");
    assert!((100_000..540_000).contains(&triangles), "{triangles}");
}

/// Cells of the walking net before the front and in the door, both cities.
fn cells() -> Vec<Vec3> {
    let level = NavData::from_parts(
        include_str!("../../../assets/world/navigation.json"),
        include_bytes!("../../../assets/world/navigation.bin"),
    );
    let terraces = NavData::from_parts(
        include_str!("../../../assets/world/terraces/navigation.json"),
        include_bytes!("../../../assets/world/terraces/navigation.bin"),
    );
    let mut cells = Vec::new();
    for nav in [level.unwrap(), terraces.unwrap()] {
        let grid = nav.grid();
        let (r0, c0) = grid.cell(-47., 75.).unwrap();
        let (r1, c1) = grid.cell(47., 85.).unwrap();
        for (r, c) in (r0..r1).flat_map(|r| (c0..c1).map(move |c| (r, c))) {
            let (x, z) = grid.centre(r, c);
            // Along the aisle walls the net takes the church to be a metre narrower than its
            // walls, and always did.
            let beside_aisle = z < 81.4 && x.abs() > 43.;
            if nav.is_walkable(x, z) && !beside_aisle {
                cells.push(vec3(x as f32, 1., z as f32));
            }
        }
    }
    cells
}

#[test]
fn the_front_leaves_the_walking_net_open() {
    let blocked = |shift: f32| {
        let mut world = CollisionWorld::default();
        for [low, high] in west_solids() {
            world.add_box(low + Vec3::Z * shift, high + Vec3::Z * shift);
        }
        let cells = cells();
        assert!(cells.len() > 5_000);
        cells
            .into_iter()
            .filter(|&p| world.contains_point(p))
            .count()
    };
    assert_eq!(blocked(0.), 0);
    // Half a metre further out the front would stand in the way.
    assert!(blocked(0.5) > 150);
}

#[test]
fn the_whole_rose_is_seen_from_the_gradine_and_the_door_is_deep() {
    let works = carved();
    let (middle, radius, d) = rose::GREAT_ROSE;
    let (mut glass, mut stone, mut hidden) = (0, 0, 0);
    for i in 0..400 {
        let way = Vec2::from_angle(i as f32 * 2.399_963);
        let aim = (middle + way * radius * 0.985 * (i as f32 / 400.).sqrt()).extend(d);
        for eye in [
            vec3(0., 1.6, 140.),
            vec3(-20., 1.6, 125.),
            vec3(14., 1.6, 156.),
        ] {
            // How far before the glass the look is stopped, if it is.
            let near = look(&works, eye, aim).map_or(0., |(_, hit)| eye.distance(aim) - hit);
            match near {
                near if near > 0.9 => hidden += 1,
                near if near > 0.01 => stone += 1,
                _ => glass += 1,
            }
        }
    }
    println!("rose: glass {glass}, stone {stone}, hidden {hidden}");
    assert!(
        hidden < 40,
        "{hidden} of 1200 behind the gable or the frame"
    );
    // The stone frames the glass. It does not cover it.
    assert!(glass > stone && stone > 200, "glass {glass}, stone {stone}");

    // Straight in through the middle door there is nothing before the apse. Beside it the jamb steps back.
    let through = look(&works, vec3(0., 1.6, 100.), vec3(0., 1.6, 60.));
    assert!(through.is_none_or(|(_, far)| far > 200.), "{through:?}");
    let depth = |x: f32, y: f32| {
        let (_, distance) = look(&works, vec3(x, y, 100.), vec3(x, y, 60.)).unwrap();
        100. - distance
    };
    assert!(depth(8.1, 1.2) - depth(5.6, 1.2) > 1.6);
    // The side doors are shut and stand well in from the front.
    for x in [-19.5, 19.5] {
        assert!((78.9..79.3).contains(&depth(x, 1.5)), "{}", depth(x, 1.5));
    }
}

/// Looks from the floor and from the height of the gallery, spread over the whole sphere,
/// that meet neither stone nor glass nor floor.
fn escapes(room: &inside::Room, without_vaults: bool) -> Vec<(Vec3, Vec3)> {
    const LOOKS: usize = 48;
    let works = &room.works;
    let mut shell = vec![&works.stone.mesh, &works.glass.mesh, &room.floor.mesh];
    if !without_vaults {
        shell.extend([&works.fine.mesh, &works.webs.mesh]);
    }
    let mut lost = Vec::new();
    for eye in [
        vec3(0., 1.65, 40.),
        vec3(22., 1.65, 48.),
        vec3(-36., 1.65, -50.),
        vec3(50., 1.65, -23.),
        vec3(0., 30., -23.),
        vec3(18.4, 1.65, -86.),
    ] {
        for i in 0..LOOKS {
            let y = 1. - 2. * (i as f32 + 0.5) / LOOKS as f32;
            let (sin, cos) = (i as f32 * 2.399_963).sin_cos();
            let way = vec3((1. - y * y).sqrt() * cos, y, (1. - y * y).sqrt() * sin);
            let ray = Ray3d::new(eye, Dir3::new(way).unwrap());
            let met = shell.iter().any(|mesh| {
                ray_mesh_intersection(
                    ray,
                    &Affine3A::IDENTITY,
                    &mesh.positions,
                    None,
                    Some(&mesh.indices),
                    None,
                    Backfaces::Include,
                )
                .is_some()
            });
            if !met {
                lost.push((eye, way));
            }
        }
    }
    lost
}

#[test]
fn the_room_within_is_closed_and_leaves_the_procession_its_way() {
    let room = inside::cut();
    let mut triangles = room.floor.mesh.indices.len() / 3;
    for (name, mesh) in batches(&room.works) {
        println!("within, {name}: {} triangles", mesh.indices.len() / 3);
        triangles += mesh.indices.len() / 3;
        sound(name, mesh);
        // The way of the procession, from the porch to the middle of the nave.
        for &[x, y, z] in &mesh.positions {
            let way = x.abs() < 4.4 && (29.0..81.5).contains(&z);
            // On Bellday the congregation stands between the piers. The leaves of the great
            // door begin at 71.6.
            let nave = x.abs() < 11.5 && (35.0..71.0).contains(&z);
            let stands = (way || nave) && (0.05..2.5).contains(&y);
            assert!(!stands, "{name} stands in the way at {x} {y} {z}");
        }
    }
    sound("floor", &room.floor.mesh);
    println!("within, in all: {triangles} triangles");
    assert!((300_000..450_000).contains(&triangles), "{triangles}");

    // The only ways out are the west door and the round windows, whose glass is no part of
    // these meshes.
    let lost = escapes(&room, false);
    for &(eye, way) in &lost {
        let door = way.z > 0.;
        let arm = way.x.abs() > 0.9;
        assert!(door || arm, "from {eye} the look escapes along {way}");
    }
    assert!(lost.len() < 12, "{lost:?}");
    // Without its vaults the church would be open to the sky.
    assert!(escapes(&room, true).len() > 60);

    // The columns that stand free in the aisles and round the altar are solid, and nobody's
    // net reaches them.
    let mut world = CollisionWorld::default();
    for [low, high] in inside::solids() {
        world.add_box(low, high);
    }
    assert!(world.contains_point(vec3(28.7, 1., 56.)));
    assert!(world.contains_point(vec3(-30., 1., -82.5)));
    assert_eq!(
        cells().iter().filter(|&&p| world.contains_point(p)).count(),
        0
    );
}

/// From the floor and from under the vaults: looks that meet something of the outside of the
/// church before the room. Through the west door and the round windows they may.
fn intruders(
    room: &inside::Room,
    without: &[(&'static str, &crate::city::MeshData)],
) -> Vec<(&'static str, Vec3)> {
    const LOOKS: usize = 40;
    let mut within = batches(&room.works).to_vec();
    within.push(("floor", &room.floor.mesh));
    let mut found = Vec::new();
    for eye in [
        vec3(0., 1.65, -23.),
        vec3(0., 30., 12.),
        vec3(0., 30., -44.),
        vec3(30., 30., -23.),
        vec3(-30., 30., -23.),
        vec3(0., 50., -14.),
        vec3(22., 1.65, 62.),
    ] {
        for i in 0..LOOKS {
            // Up, for that is where the roofs are.
            let y = 1. - (i as f32 + 0.5) / LOOKS as f32;
            let (sin, cos) = (i as f32 * 2.399_963).sin_cos();
            let way = vec3((1. - y * y).sqrt() * cos, y, (1. - y * y).sqrt() * sin);
            let Some((name, far)) = meet(without, eye, way) else {
                continue;
            };
            let at = eye + way * far;
            let round_window = at.x.abs() > 66. || at.z > 77.;
            let own = meet(&within, eye, way);
            if !round_window && own.is_none_or(|(_, near)| far < near) {
                found.push((name, at));
            }
        }
    }
    found
}

#[test]
fn nothing_of_the_outside_stands_in_the_room_and_the_dome_is_open_to_the_floor() {
    let room = inside::cut();
    let works = carved();
    let without = batches(&works);
    let mut all = batches(&room.works).to_vec();
    all.push(("floor", &room.floor.mesh));
    all.extend(without);
    // Straight up from the crossing, and from twelve places round its middle, there is
    // nothing before the dome or the wall of its drum.
    let middle = vec3(0., 1.65, -23.);
    let mut places = vec![middle];
    places.extend((0..12).map(|i| {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.);
        middle + vec3(way.x, 0., way.y) * if i % 2 == 0 { 6. } else { 11.5 }
    }));
    for eye in places {
        let (name, far) = meet(&all, eye, Vec3::Y).unwrap();
        assert!(far > 60., "{name} hangs {far} m over {eye}");
    }
    let found = intruders(&room, &without);
    assert!(found.is_empty(), "{found:?}");
    // The slab that once closed the crossing would be seen at once.
    let mut slab = Carving::new(LIMESTONE_M);
    let flat = carve::Wall::new(vec3(0., 0., -23.), Vec3::Z);
    carve::shelf(&mut slab, &flat, [-24., 24.], 41., [-24., 24.], 1.);
    assert!(intruders(&room, &[("slab", &slab.mesh)]).len() > 10);
}

#[test]
fn from_the_town_the_room_is_seen_behind_the_veil_in_the_west_door_alone() {
    const LOOKS: usize = 40;
    let room = inside::cut();
    let works = carved();
    let without = batches(&works);
    let mut within = batches(&room.works).to_vec();
    within.push(("floor", &room.floor.mesh));
    let [low, high] = inside::VEIL;
    // Where the looks that meet the room first go through the plane of the veil.
    let mut seen = Vec::new();
    for eye in [
        vec3(0., 1.6, 110.),
        vec3(-20., 26., 330.),
        vec3(13., 1.6, 84.),
        vec3(-5., 14., 90.),
    ] {
        // Over the door and the stone round it, and up into the points of its two heads.
        let spread = (0..LOOKS).map(|i| {
            let x = (i as f32 * 0.618_034).fract() * 15. - 7.5;
            (x, (i as f32 + 0.5) / LOOKS as f32 * 9.6)
        });
        let points = [(-2.75, 7.6), (-2.75, 7.9), (2.75, 7.6), (2.75, 7.9)];
        for (x, y) in spread.chain(points) {
            let at = vec3(x, y, low.z);
            let Some((name, far)) = meet(&within, eye, at - eye) else {
                continue;
            };
            if meet(&without, eye, at - eye).is_none_or(|(_, near)| far < near) {
                assert!(far > eye.distance(at), "{name} before the veil at {at}");
                seen.push(at);
            }
        }
    }
    let beside = |edge: f32| seen.iter().filter(|p| p.x.abs() > high.x - edge).count();
    let over = |edge: f32| seen.iter().filter(|p| p.y > high.y - edge).count();
    assert!(seen.len() > 40, "{}", seen.len());
    assert_eq!((beside(0.), over(0.)), (0, 0), "{seen:?}");
    // A veil a metre narrower or lower would leave a brown rim in the fog.
    assert!(
        beside(1.) > 4 && over(1.) > 2,
        "{} {}",
        beside(1.),
        over(1.)
    );
}

#[test]
fn every_window_within_lies_behind_one_without() {
    let room = inside::cut();
    let works = carved();
    let glass = &room.works.glass.mesh;
    let mut seen = 0;
    for t in glass.indices.chunks_exact(3).step_by(37) {
        let corners = [t[0], t[1], t[2]].map(|i| Vec3::from(glass.positions[i as usize]));
        let at = corners.iter().sum::<Vec3>() / 3.;
        if at.y > 45. {
            // The dome within is smaller than the one without and has windows of its own.
            continue;
        }
        let out = -Vec3::from(glass.normals[t[0] as usize]);
        let met = look(&works, at, at + out);
        assert!(
            met.is_some_and(|(name, far)| name == "glass" && far < 0.35),
            "behind the glass at {at} lies {met:?}"
        );
        seen += 1;
    }
    assert!(seen > 60, "{seen}");
}

#[test]
fn candles_shine_out_after_dark_until_the_last_stroke() {
    let bright = |c: LinearRgba| c.red + c.green + c.blue;
    let [noon, dusk, night] = [1., 0.4, 0.].map(|day| window_glow(day, 1.));
    assert_eq!(noon, NOON);
    assert!(bright(noon) > bright(dusk) && bright(dusk) > bright(night));
    // By night it is the warm light of a flame, and it goes out with the last of them.
    assert!(night.red > night.green && night.green > night.blue && night.blue > 0.);
    let sinking: Vec<f32> = (0..=7)
        .map(|dark| bright(window_glow(0., 1. - dark as f32 / 7.)))
        .collect();
    assert!(sinking.windows(2).all(|pair| pair[1] < pair[0]));
    assert!(sinking[7] < 1e-6);
}
