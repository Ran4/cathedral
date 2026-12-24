use super::*;

fn points(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(attribute) else {
        panic!("missing {attribute:?}")
    };
    values.iter().copied().map(Vec3::from).collect()
}

fn picture(mesh: &Mesh) -> Vec<Vec2> {
    let Some(VertexAttributeValues::Float32x2(values)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        panic!("no picture coordinates")
    };
    values.iter().copied().map(Vec2::from).collect()
}

fn block(portrait: usize, covered: bool, detail: Detail) -> Mesh {
    unpack(portrait * FORMS + usize::from(covered) * 3 + detail as usize)
}

/// Every head is a head: upright, facing -Z, of a human size, with its eyes where the hand at the
/// Needle covers them, a nose before the cheeks and hair behind.
#[test]
fn every_sitter_has_a_nose_a_chin_and_eyes_in_the_right_places() {
    for portrait in 0..FACE_COUNT {
        for covered in [false, true] {
            let mesh = block(portrait, covered, Detail::Near);
            let p = points(&mesh, Mesh::ATTRIBUTE_POSITION);
            let reach = |f: fn(&Vec3) -> f32| p.iter().map(f).fold(f32::MIN, f32::max);
            let nose = p.iter().min_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
            assert!(
                nose.x.abs() < 0.008 && (0.075..0.110).contains(&nose.y),
                "face_{portrait:02}: {nose:?}"
            );
            assert!((-0.122..-0.098).contains(&nose.z), "face_{portrait:02}: {nose:?}");
            // The cheeks stand well behind it, on both sides.
            for side in [-1.0, 1.0] {
                let cheek = p
                    .iter()
                    .filter(|v| (v.y - nose.y).abs() < 0.008 && (0.034..0.046).contains(&(side * v.x)))
                    .map(|v| v.z)
                    .fold(f32::MAX, f32::min);
                assert!(cheek > nose.z + 0.020, "face_{portrait:02}: {cheek}");
                // The painted pupil, 124 mm over the joint of the neck.
                let eye = Vec3::new(side * 0.0315, 0.124, -0.081);
                let near = p.iter().map(|v| v.distance(eye)).fold(f32::MAX, f32::min);
                assert!(near < 0.007, "face_{portrait:02}: {near}");
            }
            let marks = landmarks(portrait);
            assert!((0.215..0.250).contains(&marks.crown), "face_{portrait:02}: {marks:?}");
            assert!((0.090..0.142).contains(&marks.back), "face_{portrait:02}: {marks:?}");
            if !covered {
                assert!((reach(|v| v.y) - marks.crown).abs() < 0.004);
                assert!((reach(|v| v.z) - marks.back).abs() < 0.0002);
            }
            assert!(reach(|v| v.x) < 0.095 && reach(|v| -v.x) < 0.095);
        }
    }
}

/// The picture lies the right way round: its left half on the wearer's right, its top on the
/// crown, and every triangle turns its face outwards.
#[test]
fn the_portrait_is_upright_unmirrored_and_shaded_from_outside() {
    for portrait in 0..FACE_COUNT {
        for detail in [Detail::Near, Detail::Mid, Detail::Far] {
            let mesh = block(portrait, false, detail);
            let p = points(&mesh, Mesh::ATTRIBUTE_POSITION);
            let n = points(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let uv = picture(&mesh);
            // The unrolled skin fills the upper three quarters. Look at the front of it.
            for (p, uv) in p.iter().zip(&uv).filter(|(p, uv)| p.z < -0.03 && uv.y < 0.74) {
                if p.x.abs() > 0.01 {
                    assert_eq!(p.x > 0.0, uv.x < 0.5, "face_{portrait:02} is mirrored at {p:?}");
                }
                if p.y > 0.18 {
                    assert!(uv.y < 0.26, "face_{portrait:02} is upside down at {p:?}");
                }
            }
            assert!(n.iter().all(|n| (n.length() - 1.0).abs() < 1e-4));
            let Some(Indices::U16(corners)) = mesh.indices() else {
                panic!("no triangles")
            };
            let mut inward = 0;
            for t in corners.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(usize::from);
                let face = (p[b] - p[a]).cross(p[c] - p[a]);
                inward += usize::from(face.dot(n[a] + n[b] + n[c]) < 0.0 && face.length() > 1e-6);
            }
            // The corners of the mouth and of the lids fold back on themselves. Nothing else does.
            assert!(
                inward * 60 < corners.len() / 3,
                "face_{portrait:02} {detail:?}: {inward} of {} turned in",
                corners.len() / 3
            );
        }
    }
}

/// Under a hat everybody has the same skull, and all four hats cover it.
#[test]
fn four_hats_cover_every_covered_head() {
    let hats = [
        (Headgear::Hood, 0.070),
        (Headgear::Coif, 0.070),
        (Headgear::Brim, 0.072),
        (Headgear::KettleHelm, 0.072),
    ];
    for (gear, above) in hats {
        let mesh = hat(gear);
        let hat = points(&mesh, Mesh::ATTRIBUTE_POSITION);
        // The furthest of the hat in each of 24 directions round the skull, level by level.
        let bin = |v: &Vec3| (((v.x.atan2(v.z) / TAU + 0.5) * 24.0) as usize).min(23);
        let top = hat.iter().map(|v| v.y).fold(f32::MIN, f32::max);
        let mut round = vec![vec![]; 24];
        for h in &hat {
            round[bin(h)].push(*h);
        }
        for portrait in 0..FACE_COUNT {
            for detail in [Detail::Near, Detail::Mid, Detail::Far] {
                let head = block(portrait, true, detail);
                for v in points(&head, Mesh::ATTRIBUTE_POSITION) {
                    let v = v - Vec3::Y * HEAD_CENTER_ABOVE_NECK;
                    if v.y < above {
                        continue;
                    }
                    assert!(v.y < top, "face_{portrait:02} stands out of the {gear:?} at {v:?}");
                    let wide = round[bin(&v)]
                        .iter()
                        .filter(|h| (h.y - v.y).abs() < 0.030)
                        .map(|h| h.xz().length())
                        .fold(0.0, f32::max);
                    assert!(
                        v.xz().length() < wide + 0.004,
                        "face_{portrait:02} stands out of the {gear:?} at {v:?}, {wide}"
                    );
                }
            }
        }
    }
}

#[test]
fn details_get_cheaper_and_change_without_flicker() {
    for portrait in 0..FACE_COUNT {
        let count = |detail| block(portrait, false, detail).indices().unwrap().len() / 3;
        let [near, mid, far] = [Detail::Near, Detail::Mid, Detail::Far].map(count);
        assert!(near < 4500 && mid < 1200 && far < 450, "{near} {mid} {far}");
    }
    let mut detail = Detail::Far;
    let mut seen = vec![detail];
    // Up to the face and away again: four changes, and none for a sway on the line.
    for step in (0..=400).rev().chain(0..=400) {
        for sway in [-0.2, 0.0, 0.2] {
            let next = detail.at((step as f32 * 0.1 + sway).max(0.0));
            if next != detail {
                seen.push(next);
                detail = next;
            }
        }
    }
    use Detail::*;
    assert_eq!(seen, [Far, Mid, Near, Mid, Far]);
}

#[test]
fn a_head_follows_the_camera_through_its_details() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .add_systems(Startup, setup_body_assets)
        .add_systems(Update, pick_head_detail);
    app.update();
    let look = AppearanceSnapshot::default();
    let form = HeadForm::of(&look);
    let mesh = app.world().resource::<BodyAssets>().heads.mesh(form);
    let heads: Vec<_> = (0..20)
        .map(|_| {
            app.world_mut()
                .spawn((GlobalTransform::IDENTITY, form, Mesh3d(mesh.clone())))
                .id()
        })
        .collect();
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, GlobalTransform::IDENTITY))
        .id();
    for (metres, detail) in [(2.0, Detail::Near), (20.0, Detail::Mid), (60.0, Detail::Far)] {
        *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() =
            GlobalTransform::from_xyz(0.0, 0.0, metres);
        for _ in 0..SHARE {
            app.update();
        }
        let world = app.world();
        let expected = world.resource::<BodyAssets>().heads.mesh(HeadForm { detail, ..form });
        for &head in &heads {
            assert_eq!(world.get::<HeadForm>(head).unwrap().detail, detail);
            assert_eq!(world.get::<Mesh3d>(head).unwrap().0, expected);
        }
    }
}
