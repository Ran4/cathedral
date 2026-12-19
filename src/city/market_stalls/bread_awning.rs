//! Averil's counter has its own pitch, separate from the twelve fixture
//! stalls. The dry strip on the east is where a visitor can join the group.

use super::*;

// wickmarket_bread_awning in the social shelter map. The cover grid is
// coarser than the gap between this and the provisions pitch.
pub(crate) const CENTRE: Vec2 = Vec2::new(-14., 250.);
const HALF: Vec2 = Vec2::new(3.2, 2.4);
const RAISE: f32 = 0.32;

pub(crate) fn height(x: f32, z: f32) -> Option<f32> {
    let p = Vec2::new(x, z);
    if p.cmplt(CENTRE - HALF).any() || p.cmpgt(CENTRE + HALF).any() {
        return None;
    }
    let uv = (p - CENTRE) / HALF;
    Some(RAISE + sheet_height(uv.x, uv.y))
}

pub(super) fn cloth_pose() -> Transform {
    Transform::from_xyz(CENTRE.x, RAISE, CENTRE.y).with_scale(Vec3::new(
        HALF.x / CLOTH_HALF.x,
        1.,
        HALF.y / CLOTH_HALF.y,
    ))
}

fn poles() -> MeshData {
    let mut wood = MeshData::default();
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let top = vec3(x * (HALF.x - 0.05), EAVE + RAISE, z * (HALF.y - 0.05));
            wood.set_brush([2.5, 2.1, 1.8]);
            spar(&mut wood, top.with_y(0.), top + Vec3::Y * 0.09, 0.08);
            // A pair of bindings just below the hem and a broad foot.
            wood.set_brush([1.2, 1.0, 0.85]);
            block(&mut wood, top.with_y(0.10), vec3(0.115, 0.20, 0.115));
            for drop in [0.20, 0.26] {
                block(&mut wood, top - Vec3::Y * drop, vec3(0.10, 0.036, 0.10));
            }
        }
    }
    wood
}

pub(in crate::city) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &CityMaterials,
) {
    // Same two-sided patched hemp and hem as the market. The name puts
    // it in the existing sky and shadow sight tests. No solid stall box.
    spawn_mesh_named(
        commands,
        &meshes.add(canopy([1.16, 1.03, 0.78]).into_mesh()),
        &materials.canvas,
        cloth_pose(),
        "Stall awning",
    );
    spawn_mesh_named(
        commands,
        &meshes.add(poles().into_mesh()),
        &materials.timber,
        Transform::from_xyz(CENTRE.x, 0., CENTRE.y),
        "Bread awning poles",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::{CoverMaterial, PrecipitationOcclusionMap};
    use cathedral_sim as sim;

    #[test]
    fn the_rendered_sheet_stops_rain_right_out_to_the_dry_walk_in_strip() {
        let map = PrecipitationOcclusionMap::default();
        let places =
            sim::ShelterMap::from_json_str(include_str!("../../../assets/world/shelters.json"))
                .unwrap();
        let bread = places
            .shelters()
            .iter()
            .find(|s| s.id == "wickmarket_bread_awning")
            .unwrap();
        assert_eq!(bread.capacity, 5);
        let mut lowest = f32::INFINITY;
        for v in canopy([1.; 3]).positions {
            let p = cloth_pose().transform_point(v.into());
            lowest = lowest.min(p.y);
            let roof = map.sample(p.x, p.z);
            assert_eq!(roof.material, CoverMaterial::Canvas);
            // The edging hangs down from (and casts no rain above) the sheet.
            assert!((-0.001..0.196).contains(&(roof.impact_y - p.y)));
            assert!(!map.is_sheltered(p.with_y(roof.impact_y + 0.1)));
        }
        assert!(lowest > 2.45);
        for x in [-17.19, -14., -11.9, -11.21, -10.81, -10.79] {
            for z in [247.59, 247.61, 249.875, 251.6, 252.39, 252.41] {
                let p = vec3(x, 1.56, z);
                let social = bread.contains(p.as_dvec3());
                assert_eq!(height(x, z).is_some(), social, "{p}");
                // A separate canvas immediately west covers the provisions stall.
                if x > -16. || z >= 250. {
                    assert_eq!(map.is_sheltered(p), social, "{p}");
                }
            }
        }
        assert!(!map.is_sheltered(vec3(-17.21, 1.56, 251.5)));
    }

    #[test]
    fn corner_posts_leave_the_counter_the_queue_and_both_exits_open() {
        let posts = poles().positions;
        let clear = |p: Vec2| {
            assert!(
                posts
                    .iter()
                    .all(|v| (Vec3::from_array(*v).xz() + CENTRE - p).abs().max_element() > 0.4),
                "{p}"
            );
        };
        let pitch = vec2(-13.875, 249.875);
        clear(pitch - Vec2::X * 0.75);
        let front = pitch + Vec2::X * 0.75;
        for i in 0..=12 {
            let step = i as f32 * 0.5;
            clear(front + Vec2::X * step);
            clear(front + vec2(step, -0.38));
            clear(front + Vec2::Y * (step * 0.5 - 1.5));
        }
        // The board sits across the pitch at fifty degrees. All four
        // corners of its planks must be dry and free of the posts.
        for x in [-0.67, 0.67] {
            for z in [-0.31, 0.31] {
                let p = pitch
                    + vec2(-0.6, 1.7)
                    + (Quat::from_rotation_y(50_f32.to_radians()) * vec3(x, 0., z)).xz();
                clear(p);
                assert!(height(p.x, p.y).is_some());
            }
        }
    }
}
