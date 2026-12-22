//! Pictures of the city in the light it was meant to have, off unless they are
//! asked for. Today nearly every house wall and half of every roof is wound
//! against its own normals. Their materials are two-sided, so the renderer takes
//! the street for the back of the wall and lights it from the other side, and
//! the shade in the corners goes wrong with it. The game is left as it is until
//! somebody has seen both.

use crate::{
    city::MeshData,
    terrain_trial::input::{self, Lit},
};
use bevy::prelude::*;

/// The walls of the houses and the stone feet that go on below them.
const WALLS: [&str; 5] = [
    "Limestone buildings",
    "Fieldstone buildings",
    "Plastered buildings",
    "Half-timbered buildings",
    "House footings",
];

/// The slopes above them, by what they are laid with.
const ROOFS: [&str; 3] = ["Clay-tiled roofs", "Slate roofs", "Thatch roofs"];

/// Winds every triangle the way its own normals point. Nothing is moved.
/// Returns the area that was turned and the whole area, in square metres.
fn turn(mesh: &mut MeshData) -> [f64; 2] {
    let mut area = [0.; 2];
    for triangle in mesh.indices.chunks_exact_mut(3) {
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(mesh.positions[triangle[k] as usize]));
        let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
        let facing = (b - a).cross(c - a);
        let size = f64::from(facing.length()) * 0.5;
        area[1] += size;
        if facing.dot(normal) < 0. {
            triangle.swap(1, 2);
            area[0] += size;
        }
    }
    area
}

/// One batch of the city on its way to the renderer.
pub(in crate::city) fn light(mut data: MeshData, name: &str) -> MeshData {
    let wanted = match input::lit() {
        None => false,
        Some(Lit::Walls) => WALLS.contains(&name),
        Some(Lit::Houses) => WALLS.contains(&name) || ROOFS.contains(&name),
        Some(Lit::All) => true,
    };
    if wanted {
        let [turned, all] = turn(&mut data);
        eprintln!("M2_LIGHT {name} turned={turned:.0} of {all:.0} m2");
    }
    data
}

#[test]
fn walls_and_roofs_can_be_wound_to_face_the_day() {
    use crate::city::{
        add_building_roof, add_extruded_walls, gate_fires::lit_edge, plan, point_in_polygon,
    };
    let corners = |mesh: &MeshData| {
        let all = mesh.indices.chunks_exact(3);
        all.map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from_array(mesh.positions[i as usize])))
            .collect::<Vec<_>>()
    };
    let mut sums = [[0.; 2]; 2];
    for house in &plan::load().buildings {
        let polygon = &house.polygon;
        let [mut walls, mut roof, mut gables] = [(); 3].map(|_| MeshData::default());
        add_extruded_walls(&mut walls, polygon, 0., 6., 0., &[], lit_edge(&house.id));
        add_building_roof(&mut roof, &mut gables, polygon, 6.);
        for (mesh, sum) in [&mut walls, &mut roof].into_iter().zip(&mut sums) {
            let today = (mesh.positions.clone(), mesh.normals.clone());
            let area = turn(mesh);
            // The Lanthorn and two others have a level cover and no slopes.
            if polygon.len() == 4 {
                *sum = [sum[0] + area[0], sum[1] + area[1]];
            }
            assert_eq!(turn(mesh)[0], 0., "{}", house.id);
            assert!(today == (mesh.positions.clone(), mesh.normals.clone()));
        }
        // The street is where the footprint is not, whatever the normals say.
        for [a, b, c] in corners(&walls) {
            let street = (a + b + c) / 3. + (b - a).cross(c - a).normalize() * 0.01;
            assert!(!point_in_polygon(street.xz(), polygon), "{}", house.id);
        }
        for [a, b, c] in corners(&roof) {
            assert!(
                (b - a).cross(c - a).y > 0.,
                "{} has a roof face down",
                house.id
            );
        }
        assert_eq!(turn(&mut gables)[0], 0., "{}", house.id);
    }
    // The counter-case is today's city: nearly every wall, and one slope of two.
    eprintln!("M2_LIGHT today walls and roofs {sums:.0?} m2");
    let [walls, roofs] = sums.map(|[turned, all]| turned / all);
    assert!(walls > 0.95 && walls < 1.);
    assert!((roofs - 0.5).abs() < 0.01);
}
