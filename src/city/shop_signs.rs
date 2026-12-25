//! Wordless trade signs. Iron and wood go into the existing street batches.
//! Both approaches to every door share one atlas and one lit paint material.

use bevy::prelude::*;

use super::{
    BUILDING_FLOOR_HEIGHT, Building, MeshData, add_awning_batten, add_oriented_box,
    building_verticals, cut_fronts, stable_hash,
};

const ATLAS: &str = "textures/ombreval_shop_signs.png";

pub(super) fn paint_material(asset_server: &AssetServer) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(asset_server.load(ATLAS)),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        ..default()
    }
}

/// In reading order on the painted sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    Ox,
    Shears,
    Candle,
    Flask,
    Tankard,
    Fish,
    Hammer,
    Scales,
    Bell,
    Wheat,
    Boot,
    Key,
}

/// Also used by awnings and balconies to leave room for the bracket.
pub(super) fn picture_for(building: &Building) -> Option<Picture> {
    use Picture::*;

    let usage = building.use_name.as_str();
    if !matches!(usage, "trade" | "workshop" | "tavern") || building_verticals(building).0 > 0.1 {
        return None;
    }
    if building.id == "named_hungry_ox" {
        return Some(Ox);
    }
    if cut_fronts::hides_the_sign(building) {
        return None;
    }
    // About one door in five. Salt the draw separately from the choice
    // of picture so that the sample doesn't force the same picture on a street.
    if !stable_hash(&format!("trade-sign:{}", building.id)).is_multiple_of(5) {
        return None;
    }
    let pick = stable_hash(&building.id) as usize;
    Some(match (usage, building.district.as_str()) {
        ("tavern", _) => Tankard,
        (_, "Cloth Ward") => Shears,
        (_, "Wick Ward") => Candle,
        (_, "Cinder Ward") => Flask,
        (_, "Reed Ward") => Fish,
        (_, "Bell Ward") => Bell,
        (_, "Weigh Ward") if building.id == "named_ferrant_house" => Flask,
        (_, "Weigh Ward") => Scales,
        ("workshop", _) => [Hammer, Key, Boot][pick % 3],
        _ => [Wheat, Scales, Bell, Boot][pick % 4],
    })
}

const ATLAS_SIZE: Vec2 = Vec2::new(1448.0, 1086.0);
const ARM_Y: f32 = 3.35;
const BOARD_TOP: f32 = BUILDING_FLOOR_HEIGHT - 0.01;
const HALF_DEPTH: f32 = 0.03;

impl Picture {
    fn uvs(self) -> [Vec2; 4] {
        // The middle row of the painted original is a little shorter.
        // Stay three texels inside the seams even on the outermost tiles.
        let rows = [0.0, 361.0, 703.0, ATLAS_SIZE.y];
        let row = self as usize / 4;
        let width = ATLAS_SIZE.x / 4.0;
        let left = (self as usize % 4) as f32 * width;
        let min = Vec2::new(left + 3.0, rows[row] + 3.0) / ATLAS_SIZE;
        let max = Vec2::new(left + width - 3.0, rows[row + 1] - 3.0) / ATLAS_SIZE;
        [Vec2::new(min.x, max.y), max, Vec2::new(max.x, min.y), min]
    }

    pub(super) fn hang(
        self,
        door: Vec2,
        outward: Vec2,
        iron: &mut MeshData,
        wood: &mut MeshData,
        paint: &mut MeshData,
    ) {
        // The tavern gets a broad board. Ordinary arms fit even the 1.3 m
        // lanes. Leave the first 40 cm clear of projecting upper storeys.
        let width = if self == Self::Ox { 1.0 } else { 0.72 };
        let half = Vec3::new(width * 0.5, 0.36, HALF_DEPTH);
        let middle = 0.40 + half.x;
        let reach = middle + half.x + 0.06;
        let out = Vec3::new(outward.x, 0.0, outward.y);
        let at = |distance: f32, y| Vec3::new(door.x, y, door.y) + out * distance;

        add_oriented_box(
            iron,
            at((reach - 0.04) * 0.5, ARM_Y),
            Vec3::new((reach + 0.04) * 0.5, 0.026, 0.026),
            outward,
        );
        add_awning_batten(iron, at(0.0, 2.92), at(0.38, ARM_Y), 0.017);
        for side in [-1.0, 1.0] {
            add_oriented_box(
                iron,
                at(middle + side * half.x * 0.68, (ARM_Y + BOARD_TOP) * 0.5),
                Vec3::new(0.018, (ARM_Y - BOARD_TOP) * 0.5, 0.014),
                outward,
            );
        }

        let center = at(middle, BOARD_TOP - half.y);
        add_oriented_box(wood, center, half, outward);
        // Reverse the reader's right as we cross the board. The ox faces
        // right from either approach, with a narrow rim of wood all round.
        for right in [out, -out] {
            let normal = right.cross(Vec3::Y);
            let face = center + normal * (HALF_DEPTH + 0.003);
            let w = right * (half.x - 0.025);
            let h = Vec3::Y * (half.y - 0.025);
            paint.quad(
                [face - w - h, face + w - h, face + w + h, face - w + h],
                normal,
                self.uvs(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::{build_street_props, create_materials, cut_margin_profile, door_edges, plan};

    #[test]
    fn the_ox_is_unique_and_the_wards_have_their_trades() {
        let plan = plan::load();
        let doors = door_edges();
        let mut counts = [0_usize; 12];
        for building in &plan.buildings {
            let Some(picture) = picture_for(building) else {
                continue;
            };
            assert!(doors.contains_key(&building.id), "{}", building.id);
            assert!(matches!(
                building.use_name.as_str(),
                "trade" | "workshop" | "tavern"
            ));
            assert_eq!(building_verticals(building).0, 0.0);
            counts[picture as usize] += 1;
        }
        assert!(counts.iter().all(|&count| count > 0), "{counts:?}");
        assert_eq!(counts[Picture::Ox as usize], 1);
        assert!(
            (70..=85).contains(&counts.iter().sum::<usize>()),
            "{counts:?}"
        );

        for (id, expected) in [
            ("named_hungry_ox", Picture::Ox),
            ("named_cloth_hall_2", Picture::Shears),
            ("omb_f0058", Picture::Candle),  // at the Wickmarket
            ("omb_f0144", Picture::Flask),   // Cinder Row workshop
            ("omb_i0541", Picture::Tankard), // a tavern even in the Wick Ward
        ] {
            let building = plan.buildings.iter().find(|b| b.id == id).unwrap();
            assert_eq!(picture_for(building), Some(expected), "{id}");
        }
    }

    /// Exercise the actual street-prop loop, including its independent clutter
    /// draw and conversion into tile-local coordinates. A triangle can land
    /// in a different tile from its other half, so count indexed corners.
    #[test]
    fn street_batches_put_two_faces_over_each_selected_door() {
        let plan = plan::load();
        let doors = door_edges();
        let cut = cut_margin_profile(&plan);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        let world = app.world_mut();
        let materials = create_materials(
            world.resource::<AssetServer>(),
            &mut Assets::default(),
            &mut Assets::default(),
        );
        let mut meshes = Assets::default();
        build_street_props(
            &mut world.commands(),
            &mut meshes,
            &materials,
            &plan,
            &doors,
        );
        world.flush();

        let mut corners = Vec::new();
        let mut batches = world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform)>();
        for (mesh, material, transform) in batches.iter(world) {
            if material.0 != materials.sign_paint {
                continue;
            }
            let mesh = meshes.get(&mesh.0).unwrap();
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            for index in mesh.indices().unwrap().iter() {
                let p = transform.transform_point(Vec3::from_array(positions[index]));
                assert!(p.y - cut.ground_lift(p.x, p.z) > 2.1, "low paint at {p:?}");
                corners.push(p.xz());
            }
        }

        let mut expected = 0;
        for b in plan.buildings.iter().filter(|b| picture_for(b).is_some()) {
            let edge = doors[&b.id];
            let a = Vec2::from_array(b.polygon[edge]);
            let end = Vec2::from_array(b.polygon[(edge + 1) % b.polygon.len()]);
            let door = (a + end) * 0.5;
            let along = (end - a).normalize();
            let out = -along.perp() * plan::signed_area(&b.polygon).signum();
            for side in [-1.0, 1.0] {
                let count = corners
                    .iter()
                    .filter(|&&p| {
                        let delta = p - door;
                        (0.4..1.4).contains(&delta.dot(out))
                            && (0.03..0.04).contains(&(side * delta.dot(along)))
                    })
                    .count();
                assert_eq!(count, 6, "{} approach {side}", b.id);
                expected += 6;
            }
        }
        assert_eq!(
            corners.len(),
            expected,
            "unexpected signs away from the doors"
        );
    }

    #[test]
    fn the_arm_reaches_past_the_board_and_both_pictures_are_right_way_up() {
        let (mut iron, mut wood, mut paint) = (
            MeshData::default(),
            MeshData::default(),
            MeshData::default(),
        );
        let outward = Vec2::new(0.6, -0.8);
        Picture::Ox.hang(Vec2::ZERO, outward, &mut iron, &mut wood, &mut paint);
        let extent = |mesh: &MeshData| {
            mesh.positions
                .iter()
                .map(|&v| Vec3::from_array(v).xz().dot(outward))
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), d| {
                    (lo.min(d), hi.max(d))
                })
        };
        let (root, tip) = extent(&iron);
        let (near, far) = extent(&wood);
        assert!(root <= 0.0 && near > 0.34 && far - near > 0.9 && tip > far);
        assert_eq!(paint.positions.len(), 8);
        assert_eq!(paint.uvs[..4], paint.uvs[4..]);
        let [front, back] = [0_usize, 4].map(|first| {
            let p = |i: usize| Vec3::from_array(paint.positions[first + i]);
            let uv = |i: usize| Vec2::from_array(paint.uvs[first + i]);
            let right = (p(1) - p(0)).normalize();
            let up = (p(3) - p(0)).normalize();
            let normal = Vec3::from_array(paint.normals[first]);
            assert!(right.cross(up).dot(normal) > 0.999);
            assert!(up.y > 0.999 && uv(3).y < uv(0).y && uv(1).x > uv(0).x);
            assert!(
                p(0).dot(normal) > HALF_DEPTH,
                "paint must clear the backing"
            );
            normal
        });
        assert!(front.dot(back) < -0.999);
    }

    #[test]
    fn atlas_decodes_and_each_picture_uses_its_own_inset_cell() {
        use Picture::*;
        use bevy::image::{CompressedImageFormats, ImageType};

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(ATLAS);
        let atlas = Image::from_buffer(
            &std::fs::read(path).unwrap(),
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            default(),
            default(),
        )
        .expect("decode the sign atlas (check Git LFS if missing)");
        assert_eq!(atlas.size_f32(), ATLAS_SIZE);
        let pictures = [
            [Ox, Shears, Candle, Flask],
            [Tankard, Fish, Hammer, Scales],
            [Bell, Wheat, Boot, Key],
        ];
        let rows = [0.0, 361.0, 703.0, 1086.0];
        for (row, pictures) in pictures.into_iter().enumerate() {
            for (col, picture) in pictures.into_iter().enumerate() {
                let [_, max, _, min] = picture.uvs().map(|uv| uv * ATLAS_SIZE);
                let x = col as f32 * 362.0;
                assert!(min.x > x && max.x < x + 362.0);
                assert!(min.y > rows[row] && max.y < rows[row + 1]);
                assert!((max - min).min_element() > 330.0);
            }
        }
    }
}
