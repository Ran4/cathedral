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
            assert!(
                (-0.122..-0.098).contains(&nose.z),
                "face_{portrait:02}: {nose:?}"
            );
            // The cheeks stand well behind it, on both sides.
            for side in [-1.0, 1.0] {
                let cheek = p
                    .iter()
                    .filter(|v| {
                        (v.y - nose.y).abs() < 0.008 && (0.034..0.046).contains(&(side * v.x))
                    })
                    .map(|v| v.z)
                    .fold(f32::MAX, f32::min);
                assert!(cheek > nose.z + 0.020, "face_{portrait:02}: {cheek}");
                // The painted pupil, 124 mm over the joint of the neck.
                let eye = Vec3::new(side * 0.0315, 0.124, -0.081);
                let near = p.iter().map(|v| v.distance(eye)).fold(f32::MAX, f32::min);
                assert!(near < 0.007, "face_{portrait:02}: {near}");
            }
            let marks = landmarks(portrait);
            assert!(
                (0.215..0.250).contains(&marks.crown),
                "face_{portrait:02}: {marks:?}"
            );
            assert!(
                (0.090..0.142).contains(&marks.back),
                "face_{portrait:02}: {marks:?}"
            );
            if !covered {
                assert!((reach(|v| v.y) - marks.crown).abs() < 0.004);
                assert!((reach(|v| v.z) - marks.back).abs() < 0.0002);
            }
            assert!(reach(|v| v.x) < 0.095 && reach(|v| -v.x) < 0.095);
        }
    }
}

/// The game draws only the front of a triangle. Nothing faces inwards but the edges of the lids,
/// which look at the eye, the backs of the two ends at the nape, the inside of the wrapped linen,
/// and the underside of the helmet's brim, a sheet of its own once the helmet is simplified.
#[test]
fn no_part_of_a_head_or_a_hat_is_inside_out() {
    let turned = |mesh: &Mesh| {
        let (at, parts) = inside_out::parts_of(mesh);
        // The eyeballs are all but flat, and the lids' edges lie round them.
        let by_an_eye = |k: &usize| {
            let aside = at[*k].xy().abs() - Vec2::new(0.0315, 0.124);
            aside.length() < 0.03 && at[*k].z < 0.0
        };
        parts
            .iter()
            .filter(|part| !part.iter().flatten().all(by_an_eye) && inside_out::faces_in(&at, part))
            .count()
    };
    for portrait in 0..FACE_COUNT {
        for covered in [false, true] {
            for detail in [Detail::Near, Detail::Mid, Detail::Far] {
                let found = turned(&block(portrait, covered, detail));
                assert_eq!(found, 0, "face_{portrait:02} {covered} {detail:?}");
            }
        }
    }
    for (hat, near, far) in [
        (Hat::Hood, 0, 0),
        (Hat::Coif, 0, 0),
        (Hat::Brim, 0, 0),
        (Hat::Kettle, 0, 1),
        (Hat::Knotted, 2, 2),
        (Hat::Wrapped, 1, 0),
        (Hat::Straw, 0, 0),
        (Hat::Rolled, 1, 1),
        (Hat::Veil, 0, 0),
    ] {
        assert_eq!(turned(&hat_mesh(hat, false)), near, "{hat:?}");
        assert_eq!(turned(&hat_mesh(hat, true)), far, "{hat:?} further off");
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
            for (p, uv) in p
                .iter()
                .zip(&uv)
                .filter(|(p, uv)| p.z < -0.03 && uv.y < 0.74)
            {
                if p.x.abs() > 0.01 {
                    assert_eq!(
                        p.x > 0.0,
                        uv.x < 0.5,
                        "face_{portrait:02} is mirrored at {p:?}"
                    );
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

/// Under a hat everybody has the same skull, and all hats cover it, near and far.
#[test]
fn the_hats_cover_every_covered_head() {
    for hat in Hat::ALL {
        let on_top = matches!(hat, Hat::Brim | Hat::Kettle | Hat::Straw | Hat::Rolled);
        let above = if on_top { 0.072 } else { 0.070 };
        for far in [false, true] {
            let mesh = hat_mesh(hat, far);
            let mut cloth = points(&mesh, Mesh::ATTRIBUTE_POSITION);
            if far {
                // Its corners lie far apart. Look at the cloth between them as well.
                let Some(Indices::U16(corners)) = mesh.indices() else {
                    panic!("no triangles")
                };
                for t in corners.chunks_exact(3) {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|k| cloth[usize::from(k)]);
                    for (i, j) in (0..=4).flat_map(|i| (0..=4 - i).map(move |j| (i, j))) {
                        cloth.push(a + (b - a) * i as f32 / 4.0 + (c - a) * j as f32 / 4.0);
                    }
                }
            }
            // The furthest of the hat in each of 24 directions round the skull, level by level.
            let bin = |v: &Vec3| (((v.x.atan2(v.z) / TAU + 0.5) * 24.0) as usize).min(23);
            let top = cloth.iter().map(|v| v.y).fold(f32::MIN, f32::max);
            let mut round = vec![vec![]; 24];
            for h in &cloth {
                round[bin(h)].push(*h);
            }
            let details: &[Detail] = if far {
                &[Detail::Mid, Detail::Far]
            } else {
                &[Detail::Near, Detail::Mid, Detail::Far]
            };
            for (portrait, detail) in
                (0..FACE_COUNT).flat_map(|p| details.iter().map(move |d| (p, *d)))
            {
                let head = block(portrait, true, detail);
                for v in points(&head, Mesh::ATTRIBUTE_POSITION) {
                    let v = v - Vec3::Y * HEAD_CENTER_ABOVE_NECK;
                    if v.y < above {
                        continue;
                    }
                    assert!(
                        v.y < top,
                        "face_{portrait:02} stands out of the {hat:?} at {v:?}"
                    );
                    let wide = round[bin(&v)]
                        .iter()
                        .filter(|h| (h.y - v.y).abs() < 0.030)
                        .map(|h| h.xz().length())
                        .fold(0.0, f32::max);
                    assert!(
                        v.xz().length() < wide + 0.004,
                        "face_{portrait:02} stands out of the {hat:?} at {v:?}, {wide}"
                    );
                }
            }
        }
    }
}

/// The linen drawn under the chin goes with the head above the jaw and with the chest below the
/// throat, and lies outside the clothes of everybody who wears it.
#[test]
fn a_wrapped_linen_stays_on_the_shoulders_when_the_head_turns() {
    for far in [false, true] {
        let shares: Vec<_> = points(&hat_mesh(Hat::Wrapped, far), Mesh::ATTRIBUTE_POSITION)
            .into_iter()
            .zip(on_shoulders(Hat::Wrapped, far))
            .collect();
        assert!(
            shares
                .iter()
                .filter(|(p, _)| p.y > -0.080)
                .all(|(_, s)| *s == 0.0)
        );
        assert!(
            shares
                .iter()
                .filter(|(p, _)| p.y < -0.180)
                .all(|(_, s)| *s > 0.98)
        );
        assert!(
            shares.iter().any(|(p, _)| p.y < -0.40),
            "no end down the back"
        );
    }
    for hat in Hat::ALL {
        let skinned = hat_mesh(hat, false).contains_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
        assert_eq!(skinned, hat == Hat::Wrapped);
    }
}

/// Closed lids cover the eyes and nothing else moves; a falling jaw takes the chin along and leaves
/// everything over the lips where it is.
#[test]
fn a_face_can_blink_and_speak() {
    for portrait in 0..FACE_COUNT {
        for covered in [false, true] {
            let k = portrait * FORMS + usize::from(covered) * 3;
            let rest = points(&unpack(k), Mesh::ATTRIBUTE_POSITION);
            let moves = expressions(k);
            assert_eq!(moves.len(), 2 * rest.len());
            let (lids, jaw) = moves.split_at(rest.len());
            for side in [-1.0, 1.0] {
                let eye = Vec2::new(side * 0.0315, 0.124);
                let falls = rest
                    .iter()
                    .zip(lids)
                    .filter(|(p, _)| p.xy().distance(eye) < 0.02)
                    .map(|(_, m)| -m.position.y)
                    .fold(0.0, f32::max);
                assert!(
                    (0.004..0.016).contains(&falls),
                    "face_{portrait:02}: {falls}"
                );
            }
            for (p, m) in rest.iter().zip(lids) {
                let near = (p.x.abs() - 0.0315).abs() < 0.032 && (p.y - 0.124).abs() < 0.03;
                assert!(
                    near || m.position == Vec3::ZERO,
                    "face_{portrait:02}: {p} by {m:?}"
                );
            }
            let chin = landmarks(portrait).chin;
            let drop = rest
                .iter()
                .zip(jaw)
                .filter(|(p, _)| (p.y - chin).abs() < 0.012 && p.z < -0.05 && p.x.abs() < 0.015)
                .map(|(_, m)| -m.position.y)
                .fold(0.0, f32::max);
            assert!((0.007..0.022).contains(&drop), "face_{portrait:02}: {drop}");
            for (p, m) in rest.iter().zip(jaw) {
                assert!(
                    p.y < 0.102 || m.position.length() < 0.0015,
                    "face_{portrait:02}: {p}"
                );
            }
        }
    }
}

/// Who wears what: men caps and hats, the sisters veils, and girls never the long linen. Of each kind
/// people have what they like best, and keep it.
#[test]
fn everybody_has_a_hat_of_their_own() {
    use Hat::*;
    let wear = |build, outfit, headgear, stature_pct: Option<u8>| -> Vec<Hat> {
        let mut worn = Vec::new();
        for seed in 0..64_u32 {
            let look = AppearanceSnapshot {
                build,
                outfit,
                stature_pct,
                headgear,
                palette_seed: seed.wrapping_mul(0x9E37_79B1),
                ..Default::default()
            };
            let hat = Hat::of(&look).unwrap();
            assert_eq!(Hat::of(&look.clone()), Some(hat));
            assert!(hat != Veil || !figures::covers_shoulders(&look));
            worn.push(hat);
        }
        // No choice is only somebody's.
        for hat in &worn {
            assert!(
                worn.iter().filter(|other| *other == hat).count() >= 10,
                "{hat:?}"
            );
        }
        Hat::ALL
            .into_iter()
            .filter(|hat| worn.contains(hat))
            .collect()
    };
    let (man, woman) = (Build::Male, Build::Female);
    let (linen, brim) = (Headgear::Coif, Headgear::Brim);
    assert_eq!(wear(man, OutfitClass::Merchant, linen, None), [Coif]);
    assert_eq!(wear(man, OutfitClass::Laborer, linen, None), [Coif, Straw]);
    assert_eq!(wear(woman, OutfitClass::Cleric, linen, None), [Wrapped]);
    assert_eq!(wear(woman, OutfitClass::Cleric, linen, Some(70)), [Knotted]);
    assert_eq!(
        wear(woman, OutfitClass::Laborer, linen, None),
        [Knotted, Wrapped, Veil]
    );
    assert_eq!(wear(man, OutfitClass::Notable, brim, None), [Brim, Rolled]);
    assert_eq!(
        wear(woman, OutfitClass::Merchant, brim, None),
        [Brim, Wrapped, Veil]
    );
    assert_eq!(
        wear(woman, OutfitClass::Merchant, brim, Some(70)),
        [Brim, Knotted]
    );
    assert_eq!(wear(man, OutfitClass::Craftsman, brim, None), [Brim, Straw]);
    assert_eq!(
        wear(man, OutfitClass::Watch, Headgear::KettleHelm, None),
        [Kettle]
    );
    assert_eq!(wear(woman, OutfitClass::Poor, Headgear::Hood, None), [Hood]);
}

/// A helmet shines as iron does. Nothing else that is worn on a head has any metal in it.
#[test]
fn only_the_helmet_is_iron() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<figures::ClothesMaterial>()
        .add_systems(Startup, setup_body_assets);
    app.update();
    let assets = app.world().resource::<BodyAssets>();
    let materials = app.world().resource::<Assets<figures::ClothesMaterial>>();
    for hat in Hat::ALL {
        let base = &materials
            .get(&assets.figures.hat_material(hat))
            .unwrap()
            .base;
        let iron = hat == Hat::Kettle;
        assert_eq!(base.metallic > 0.2, iron, "{hat:?}");
        assert_eq!(base.perceptual_roughness < 0.7, iron, "{hat:?}");
    }
}

#[test]
fn details_get_cheaper_and_change_without_flicker() {
    for portrait in 0..FACE_COUNT {
        let count = |detail| block(portrait, false, detail).indices().unwrap().len() / 3;
        let [near, mid, far] = [Detail::Near, Detail::Mid, Detail::Far].map(count);
        // Half of the finest is hair: some three hundred locks, or a plait.
        assert!(near < 8600 && mid < 1700 && far < 450, "{near} {mid} {far}");
    }
    let mut detail = Detail::Far;
    let mut seen = vec![detail];
    // Up to the face and away again: four changes, and none for a sway on the line.
    for step in (0..=400).rev().chain(0..=400) {
        for sway in [-0.2, 0.0, 0.2] {
            let next = detail.at((step as f32 * 0.1 + sway).max(0.0), NEAR_M, MID_M);
            if next != detail {
                seen.push(next);
                detail = next;
            }
        }
    }
    use Detail::*;
    assert_eq!(seen, [Far, Mid, Near, Mid, Far]);
}
