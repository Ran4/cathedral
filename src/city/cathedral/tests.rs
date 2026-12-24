use super::*;
use crate::controller::CollisionWorld;
use bevy::{
    math::Affine3A,
    picking::mesh_picking::ray_cast::{Backfaces, ray_mesh_intersection},
};
use cathedral_sim::NavData;

fn batches(works: &Works) -> [(&'static str, &crate::city::MeshData); 6] {
    [
        ("masonry", &works.stone.mesh),
        ("carving", &works.fine.mesh),
        ("glass", &works.glass.mesh),
        ("roofs", &works.lead.mesh),
        ("doors and louvres", &works.wood.mesh),
        ("soot", &works.soot.mesh),
    ]
}

/// The first thing a look meets: which batch, and how far off.
fn look(works: &Works, eye: Vec3, aim: Vec3) -> Option<(&'static str, f32)> {
    let ray = Ray3d::new(eye, Dir3::new(aim - eye).unwrap());
    batches(works)
        .into_iter()
        .filter_map(|(name, mesh)| {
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
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        for ((p, n), c) in mesh.positions.iter().zip(&mesh.normals).zip(&mesh.colors) {
            assert!(
                p.iter().chain(n).chain(c).all(|v| v.is_finite()),
                "{name}: {p:?}"
            );
            // Nothing but the flags reaches into the walking net below a man's height.
            let [x, y, z] = *p;
            assert!(
                y > 2.5 || y < 0.02 || (z <= west_front::OUT + 0.07 && x.abs() <= reach(z)),
                "{name} stands in the way at {p:?}"
            );
        }
        // Lit from the side it faces.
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
