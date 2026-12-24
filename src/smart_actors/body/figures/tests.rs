use super::*;
use bevy::ecs::system::RunSystemOnce;
use heads::Detail::{Far, Mid, Near};

/// Everybody there is a body for: seven classes, two builds, grown, small and stout.
fn looks() -> impl Iterator<Item = AppearanceSnapshot> {
    let shapes = [Tailoring::Plain, Tailoring::Child, Tailoring::Stout];
    shapes.into_iter().flat_map(|shape| {
        LINEUP_CLASSES.into_iter().flat_map(move |outfit| {
            [Build::Female, Build::Male].map(|build| {
                let (face_age, stature_pct) = match shape {
                    Tailoring::Child => (FaceAge::Child, Some(75)),
                    Tailoring::Stout => (FaceAge::MiddleAged, None),
                    _ => (FaceAge::Adult, None),
                };
                (0..64)
                    .map(|palette_seed| AppearanceSnapshot {
                        outfit,
                        build,
                        face_age,
                        stature_pct,
                        palette_seed,
                        ..default()
                    })
                    .find(|look| Tailoring::of(look) == shape)
                    .unwrap()
            })
        })
    })
}

/// The cuts one of them can wear. No child works sitting or has a peg.
fn cuts(look: &AppearanceSnapshot) -> Vec<Tailoring> {
    match Tailoring::of(look) {
        Tailoring::Child => vec![Tailoring::Child],
        own => vec![own, Tailoring::Seated, Tailoring::Peg],
    }
}

fn near(look: &AppearanceSnapshot, tailoring: Tailoring) -> BodyForm {
    BodyForm {
        detail: Near,
        ..BodyForm::of(look, tailoring)
    }
}

/// The joints of a standing or walking figure, composed as the hierarchy does it.
fn stand(rest: &RestPose, pose: &PoseDeltas) -> [Affine3A; 14] {
    let at = |delta: &JointDelta, rest: &Transform| delta.over(rest).compute_affine();
    let pelvis = at(&pose.pelvis, &rest.pelvis);
    let torso = pelvis * at(&pose.torso, &rest.torso);
    let upper = [
        torso * at(&pose.left_upper_arm, &rest.left_upper_arm),
        torso * at(&pose.right_upper_arm, &rest.right_upper_arm),
    ];
    let thigh = [
        pelvis * at(&pose.left_thigh, &rest.left_thigh),
        pelvis * at(&pose.right_thigh, &rest.right_thigh),
    ];
    let shin = [
        thigh[0] * at(&pose.left_shin, &rest.left_shin),
        thigh[1] * at(&pose.right_shin, &rest.right_shin),
    ];
    let ankle = Affine3A::from_translation(Vec3::Y * ANKLE_Y);
    [
        pelvis,
        torso,
        upper[0],
        upper[1],
        upper[0] * at(&pose.left_forearm, &rest.left_forearm),
        upper[1] * at(&pose.right_forearm, &rest.right_forearm),
        thigh[0],
        thigh[1],
        shin[0],
        shin[1],
        shin[0] * ankle,
        shin[1] * ankle,
        pelvis,
        torso,
    ]
}

/// How far out from the middle of the figure the cloth stands, in the direction of a point.
fn cloth(points: &[Vec3], triangles: &[u16], p: Vec3) -> Option<f32> {
    let way = p.xz().normalize().extend(0.0).xzy();
    let from = Vec3::Y * p.y;
    triangles
        .chunks_exact(3)
        .filter_map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|k| points[usize::from(k)]);
            let (e1, e2) = (b - a, c - a);
            let h = way.cross(e2);
            let det = e1.dot(h);
            if det.abs() < 1e-9 {
                return None;
            }
            let s = from - a;
            let u = s.dot(h) / det;
            let q = s.cross(e1);
            let v = way.dot(q) / det;
            let t = e2.dot(q) / det;
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
        })
        .reduce(f32::max)
}

/// The triangles of the skirt or the tunic below the belt, without what hangs on it.
fn skirt(vertices: &[Vertex], triangles: &[u16]) -> Vec<u16> {
    triangles
        .chunks_exact(3)
        .filter(|t| {
            t.iter().all(|&k| {
                let v = vertices[usize::from(k)];
                v.piece() == Piece::Skirt && v.kind & 7 != PLAIN
            })
        })
        .flatten()
        .copied()
        .collect()
}

/// Soles on the ground, a collar under the chin, whole weights and cloth that faces outwards.
#[test]
fn every_body_stands_on_the_ground_with_its_collar_under_the_chin() {
    for look in looks() {
        // A child's head is large for its body, and its chin is small.
        let chin = TORSO_JOINT_Y
            + NECK_JOINT_Y
            + if look.stature() < 1.0 {
                let larger = head_scale(look.stature()) / look.stature();
                heads::landmarks(face_index(&look)).chin * larger
            } else {
                HEAD_CENTER_ABOVE_NECK - HEAD_HALF_HEIGHT
            };
        for tailoring in cuts(&look) {
            for detail in [Near, Mid, Far] {
                let form = BodyForm {
                    detail,
                    ..BodyForm::of(&look, tailoring)
                };
                let (vertices, triangles) = tailor(form);
                let sole = vertices.iter().map(|v| v.at.y).fold(f32::MAX, f32::min);
                assert!((sole - GROUND_Y).abs() < 0.002, "{form:?} stands at {sole}");
                let collar = vertices
                    .iter()
                    .filter(|v| v.piece() == Piece::Trunk && v.kind & 7 != 3)
                    .map(|v| v.at.y)
                    .fold(f32::MIN, f32::max);
                assert!((0.0..0.05).contains(&(chin - collar)), "{form:?}: {collar}");
                for v in &vertices {
                    assert!((v.weights.iter().sum::<f32>() - 1.0).abs() < 0.01, "{v:?}");
                    assert!(v.joints.iter().all(|&j| usize::from(j) < JOINTS.len()));
                    assert!((v.normal.length() - 1.0).abs() < 1e-4);
                }
                let mut inward = 0;
                for t in triangles.chunks_exact(3) {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|k| vertices[usize::from(k)]);
                    let face = (b.at - a.at).cross(c.at - a.at);
                    inward += usize::from(face.dot(a.normal + b.normal + c.normal) < 0.0);
                }
                assert!(inward * 40 < triangles.len() / 3, "{form:?}: {inward} turned in");
                let right_shoe = triangles
                    .iter()
                    .any(|&k| vertices[usize::from(k)].piece() == Piece::RightShin);
                assert_eq!(right_shoe, tailoring != Tailoring::Peg);
            }
        }
    }
}

/// The game draws only the outside of cloth and skin. Nothing faces inwards but the lining of a wide
/// sleeve and the back of an apron.
#[test]
fn no_part_of_a_body_or_a_hand_is_inside_out() {
    for look in looks() {
        let tailoring = Tailoring::of(&look);
        for detail in [Near, Mid, Far] {
            let form = BodyForm {
                detail,
                ..BodyForm::of(&look, tailoring)
            };
            let (vertices, triangles) = tailor(form);
            let at: Vec<_> = vertices.iter().map(|v| v.at).collect();
            let corners = triangles.iter().map(|&k| usize::from(k));
            let (mut linings, mut backs) = (0, 0);
            for part in inside_out::parts(at.len(), corners) {
                if !inside_out::faces_in(&at, &part) {
                    continue;
                }
                let first = vertices[part[0][0]];
                match first.piece() {
                    // The lining takes its colour from a single row of the picture.
                    Piece::LeftArm | Piece::RightArm
                        if part
                            .iter()
                            .flatten()
                            .all(|&k| (vertices[k].uv.y - first.uv.y).abs() < 1e-4) =>
                    {
                        linings += 1;
                    }
                    Piece::Skirt if first.kind & 7 == PLAIN => backs += 1,
                    piece => panic!("{form:?}: {piece:?} is inside out near {}", first.at),
                }
            }
            let wide = look.outfit == OutfitClass::Notable;
            let apron = tailoring != Tailoring::Child
                && match look.outfit {
                    OutfitClass::Craftsman => true,
                    OutfitClass::Merchant | OutfitClass::Laborer => look.build == Build::Female,
                    _ => false,
                };
            assert_eq!(linings, 2 * usize::from(wide), "{form:?}");
            assert_eq!(backs, usize::from(apron && detail != Far), "{form:?}");
        }
    }
    for side in [BodySide::Left, BodySide::Right] {
        for far in [false, true] {
            let (at, parts) = inside_out::parts_of(&hand_mesh(side, far));
            assert!(parts.iter().all(|part| !inside_out::faces_in(&at, part)));
        }
        for doing in [
            Doing::Scratching,
            Doing::Pinching,
            Doing::Blessing,
            Doing::Holding,
        ] {
            let (at, parts) = inside_out::parts_of(&busy_hand(doing, side));
            // A palm, four fingers and a thumb.
            assert_eq!(parts.len(), 6, "{doing:?}");
            assert!(parts.iter().all(|part| !inside_out::faces_in(&at, part)));
            // The finger that reaches furthest is one of the two next to the thumb, which is on
            // the outside, and it bends towards the palm.
            let tip = at.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
            let sign = if side == BodySide::Left { -1.0 } else { 1.0 };
            assert!(sign * tip.x > 0.005 && tip.z < -0.004, "{doing:?} {tip}");
        }
    }
}

#[test]
fn bodies_get_cheaper_with_distance_and_long_skirts_are_known() {
    for look in looks() {
        let count = |detail| {
            let form = BodyForm {
                detail,
                ..BodyForm::of(&look, Tailoring::of(&look))
            };
            tailor(form).1.len() / 3
        };
        let [fine, middling, coarse] = [Near, Mid, Far].map(count);
        assert!(
            fine < 8_000 && middling < 2_600 && coarse < 560,
            "{look:?}: {fine} {middling} {coarse}"
        );
        let hem = tailor(near(&look, Tailoring::of(&look)))
            .0
            .iter()
            .filter(|v| v.piece() == Piece::Skirt && v.kind & 7 != PLAIN)
            .map(|v| v.at.y)
            .fold(f32::MAX, f32::min);
        assert_eq!(is_long(&look), hem < -0.6, "{look:?}: {hem}");
    }
}

/// The sleeve ends round the wrist that the hand hangs on, however the arm is bent, or the joints
/// here and in clothes.py have come apart.
#[test]
fn sleeves_follow_the_arm_to_the_hand() {
    for look in looks() {
        let (vertices, _) = tailor(near(&look, Tailoring::of(&look)));
        let rest = rest_pose(&figure_scales(&look), 1.0);
        let mut pose = PoseDeltas::at_ease(&rest, 3);
        apply_offer(&mut pose, 1.0, 0.3, 0.1);
        let joints = stand(&rest, &pose);
        let points = skin(&vertices, joints);
        for (piece, forearm) in [(Piece::LeftArm, 4), (Piece::RightArm, 5)] {
            let local = joints[forearm].inverse();
            let end: Vec<_> = vertices
                .iter()
                .zip(&points)
                .filter(|(v, _)| v.piece() == piece)
                .map(|(_, &p)| local.transform_point3(p))
                .filter(|p| p.y < -0.20)
                .collect();
            assert!(end.len() >= 8);
            let middle = end.iter().sum::<Vec3>() / end.len() as f32;
            assert!(middle.xz().length() < 0.012, "{look:?} {piece:?}: {middle}");
            let reach = end.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!((reach - WRIST_Y).abs() < 0.03, "{look:?} {piece:?}: {reach}");
        }
    }
}

/// A thigh swings `THIGH_SWING_RAD` either way and the trailing shin kicks up behind. Whatever is
/// covered stays covered.
#[test]
fn the_legs_stay_inside_the_cloth_through_a_stride() {
    for look in looks() {
        let (vertices, triangles) = tailor(near(&look, Tailoring::of(&look)));
        let hem = skirt(&vertices, &triangles);
        let rest = rest_pose(&figure_scales(&look), 1.0);
        for step in 0..8 {
            let mut pose = PoseDeltas::default();
            let phase = step as f32 / 8.0;
            apply_locomotion(&mut pose, 1.0, phase, 0.0, Carriage::default(), 0.0, 0);
            if is_long(&look) {
                pose.shorten_stride();
            }
            let points = skin(&vertices, stand(&rest, &pose));
            let low = hem
                .iter()
                .map(|&k| points[usize::from(k)].y)
                .fold(f32::MAX, f32::min);
            for (v, &p) in vertices.iter().zip(&points).step_by(7) {
                let leg = matches!(
                    v.piece(),
                    Piece::LeftLeg | Piece::RightLeg | Piece::RightShin
                );
                if !leg || p.y < low + 0.045 {
                    continue;
                }
                if let Some(out) = cloth(&points, &hem, p) {
                    assert!(
                        out > p.xz().length() - 0.006,
                        "{look:?} at {phase}: {p} outside {out}"
                    );
                }
            }
        }
    }
}

/// Idle hands hang beside the skirts and not inside them.
#[test]
fn idle_hands_clear_the_skirts() {
    for look in looks() {
        let (vertices, triangles) = tailor(near(&look, Tailoring::of(&look)));
        let hem = skirt(&vertices, &triangles);
        let rest = rest_pose(&figure_scales(&look), 1.0);
        for seed in 0..6 {
            let joints = stand(&rest, &PoseDeltas::at_ease(&rest, seed));
            let points = skin(&vertices, joints);
            for (side, forearm) in [(BodySide::Left, 4), (BodySide::Right, 5)] {
                let hand = hand_mesh(side, false);
                let Some(VertexAttributeValues::Float32x3(skin)) =
                    hand.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("no hand")
                };
                for &p in skin.iter().step_by(5) {
                    let p = joints[forearm].transform_point3(Vec3::from(p) + Vec3::Y * WRIST_Y);
                    if let Some(out) = cloth(&points, &hem, p) {
                        assert!(p.xz().length() > out - 0.004, "{look:?}: {p} inside {out}");
                    }
                }
            }
        }
    }
}

/// Whoever works sitting has the cloth lying on the legs: nothing of it hangs from the belt.
#[test]
fn a_seated_dress_goes_with_the_legs() {
    for look in looks() {
        let (vertices, _) = tailor(near(&look, Tailoring::Seated));
        for v in vertices.iter().filter(|v| v.piece() == Piece::Skirt && v.at.y < -0.05) {
            let legs = [
                Joint::LeftThigh,
                Joint::RightThigh,
                Joint::LeftShin,
                Joint::RightShin,
            ]
            .map(|joint| v.share(joint));
            assert!((legs.iter().sum::<f32>() - 1.0).abs() < 1e-4, "{look:?}: {v:?}");
            assert!(v.at.z.abs() < 0.13, "{look:?}: {v:?}");
        }
    }
}

#[test]
fn a_tag_holds_the_coat_the_legs_and_the_skin_of_its_wearer() {
    assert!(FIRST_SKIN + FACE_COUNT <= COLOURS);
    let palette = Palette::default();
    let shown = |tag: &MeshTag, which: u32| palette.colours[(tag.0 >> (7 * which) & 127) as usize];
    let over = |r: f32, g: f32, b: f32| {
        let grey = Color::srgb_u8(NEUTRAL, NEUTRAL, NEUTRAL).to_linear().red;
        let c = Color::srgb(r, g, b).to_linear();
        Vec4::new(c.red / grey, c.green / grey, c.blue / grey, 1.0)
    };
    let mut coats = HashSet::new();
    for look in looks() {
        for seed in 0..200_u32 {
            let look = AppearanceSnapshot {
                palette_seed: seed.wrapping_mul(0x9E37_79B9),
                ..look.clone()
            };
            let class = class_index(look.outfit);
            let tag = dyes(&look);
            coats.insert((class, tag.0 & 127));
            let part = |[r, g, b]: Dye| over(r as f32 / 255., g as f32 / 255., b as f32 / 255.);
            let coat = part(COATS[class][tint_index(look.palette_seed)]);
            let legs = part(LEGS[class][hose_index(look.palette_seed)]);
            let [r, g, b] = FACE_SKIN_TONES[face_index(&look)].map(|v| v * SKIN_SHADE);
            for (which, expected) in [coat, legs, over(r, g, b)].into_iter().enumerate() {
                let found = shown(&tag, which as u32);
                assert!(found.distance(expected) < 1e-3, "{look:?} {which}: {found}");
            }
        }
    }
    assert_eq!(coats.len(), 7 * OUTFIT_TINT_BAND, "every dye is worn by somebody");
    let majors = ["sven", "conny", "ilse"].map(|name| {
        dyes(&AppearanceSnapshot {
            bespoke: Some(name.into()),
            ..default()
        })
        .0 & 127
    });
    assert_eq!(majors.map(|slot| slot as usize - FIRST_MAJOR), [0, 1, 2]);
}

#[test]
fn a_person_follows_the_camera_through_the_details() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .add_systems(Startup, setup_body_assets)
        .add_systems(Update, pick_detail);
    app.update();
    let world = app.world_mut();
    let people = world
        .run_system_once(|mut commands: Commands, assets: Res<BodyAssets>| {
            (0..20)
                .map(|k| {
                    let root = commands
                        .spawn((Transform::default(), Visibility::default()))
                        .id();
                    let id = ActorId(format!("person{k}"));
                    let look = AppearanceSnapshot::default();
                    let rig =
                        spawn_body(&mut commands, root, &assets, &id, &look, &crowd_fade());
                    commands.entity(root).insert(rig);
                    root
                })
                .collect::<Vec<_>>()
        })
        .unwrap();
    let camera = world.spawn((PlayerCamera, GlobalTransform::IDENTITY)).id();
    // One of them holds something small between two fingers.
    let busy = world.get::<BodyRig>(people[0]).unwrap().left_palm;
    let fingers = world.resource::<BodyAssets>().two_fingers_mesh.clone();
    world.get_mut::<Mesh3d>(busy).unwrap().0 = fingers.clone();
    for (metres, head, body) in [
        (2.0, Near, Near),
        (12.5, Mid, Near),
        (25.0, Mid, Mid),
        (38.0, Far, Mid),
        (70.0, Far, Far),
        (12.5, Mid, Near),
        (2.0, Near, Near),
    ] {
        *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() =
            GlobalTransform::from_xyz(0.0, 0.0, metres);
        for _ in 0..heads::SHARE {
            app.update();
        }
        let world = app.world();
        let assets = world.resource::<BodyAssets>();
        for &person in &people {
            let rig = world.get::<BodyRig>(person).unwrap();
            let mesh = |part| &world.get::<Mesh3d>(part).unwrap().0;
            let form = *world.get::<BodyForm>(rig.body).unwrap();
            assert_eq!(form.detail, body, "at {metres} m");
            assert_eq!(*mesh(rig.body), assets.figures.mesh(form));
            let form = *world.get::<heads::HeadForm>(rig.head).unwrap();
            assert_eq!(form.detail, head, "at {metres} m");
            assert_eq!(*mesh(rig.head), assets.heads.mesh(form));
            let hands = &assets.figures.hands[usize::from(body != Near)];
            assert_eq!(*mesh(rig.right_palm), hands[1], "at {metres} m");
            if rig.left_palm == busy {
                assert_eq!(*mesh(busy), fingers);
            } else {
                assert_eq!(*mesh(rig.left_palm), hands[0], "at {metres} m");
            }
        }
    }
}

/// People in ordinary clothes, one at each place.
fn stand(app: &mut App, look: &AppearanceSnapshot, places: &[Vec3]) -> Vec<Entity> {
    let (look, places) = (look.clone(), places.to_vec());
    app.world_mut()
        .run_system_once(move |mut commands: Commands, assets: Res<BodyAssets>| {
            places
                .iter()
                .enumerate()
                .map(|(k, at)| {
                    let at = Transform::from_translation(*at);
                    let root = commands
                        .spawn((at, GlobalTransform::from(at), Visibility::default()))
                        .id();
                    let id = ActorId(format!("person{k}"));
                    let rig = spawn_body(&mut commands, root, &assets, &id, &look, &crowd_fade());
                    commands.entity(root).insert(rig);
                    root
                })
                .collect()
        })
        .unwrap()
}

/// After a leap across the city everybody is due for a new shape. They do not all get it at once.
#[test]
fn a_few_take_a_new_shape_in_a_frame_and_the_nearest_go_first() {
    const PEOPLE: usize = 120;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .add_systems(Startup, setup_body_assets)
        .add_systems(Update, pick_detail);
    app.update();
    let places: Vec<_> = (0..PEOPLE)
        .map(|k| Vec3::new(0.0, 0.0, 0.1 * k as f32))
        .collect();
    let people = stand(&mut app, &AppearanceSnapshot::default(), &places);
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, GlobalTransform::from_xyz(0.0, 0.0, 500.0)))
        .id();
    let shapes = |app: &App| -> Vec<_> {
        let world = app.world();
        let form = |person: &Entity| {
            let rig = world.get::<BodyRig>(*person).unwrap();
            world.get::<BodyForm>(rig.body).unwrap().detail
        };
        people.iter().map(form).collect()
    };
    let settle = PEOPLE.div_ceil(AT_ONCE * heads::SHARE) * heads::SHARE;
    for _ in 0..settle {
        app.update();
    }
    let mut before = shapes(&app);
    assert!(before.iter().all(|detail| *detail == Far));
    *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() = GlobalTransform::IDENTITY;
    for frame in 1..=settle {
        app.update();
        let after = shapes(&app);
        let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
        assert!(changed <= AT_ONCE, "{changed} in frame {frame}");
        before = after;
        // By now everybody has had a turn, and the nearest were let in at theirs.
        if frame == heads::SHARE {
            assert!(before[..AT_ONCE].iter().all(|detail| *detail == Near));
            assert!(before.contains(&Far));
        }
    }
    assert!(before.iter().all(|detail| *detail == Near));
}

/// A body without its skin would be drawn on the joints of somebody else.
#[test]
fn a_skin_is_laid_by_out_of_sight_and_worn_in_the_frame_it_shows() {
    use bevy::camera::visibility::{NoFrustumCulling, VisibilityPlugin, VisibilityRangePlugin};

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::transform::TransformPlugin,
        VisibilityPlugin,
        VisibilityRangePlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .add_systems(Startup, setup_body_assets);
    install(&mut app);
    app.update();
    // Her linen lies on the shoulders, so it has a skin too.
    let look = AppearanceSnapshot {
        build: Build::Female,
        outfit: OutfitClass::Cleric,
        headgear: Headgear::Coif,
        ..default()
    };
    let person = stand(&mut app, &look, &[Vec3::ZERO])[0];
    let rig = app.world().get::<BodyRig>(person).unwrap();
    let parts = [rig.body, rig.headgear.unwrap()];
    let joints = |app: &App| {
        parts.map(|part| {
            let skin = app.world().get::<SkinnedMesh>(part);
            skin.map(|skin| skin.joints.clone())
        })
    };
    let worn = joints(&app);
    assert_eq!(worn.each_ref().map(|j| j.as_ref().unwrap().len()), [14, 2]);
    for part in parts {
        app.world_mut().entity_mut(part).insert(NoFrustumCulling);
    }
    let camera = app
        .world_mut()
        .spawn((PlayerCamera, Camera::default(), Transform::default()))
        .id();
    for (metres, shows, skinned) in [
        (5.0, true, true),
        (155.0, false, true),
        (200.0, false, false),
        (155.0, false, false),
        (100.0, true, true),
        (900.0, false, false),
        (2.0, true, true),
    ] {
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .z = metres;
        // One frame, as after a leap.
        app.update();
        for part in parts {
            let shown = app.world().get::<ViewVisibility>(part).unwrap().get();
            assert_eq!(shown, shows, "at {metres} m");
            assert_eq!(app.world().get::<LaidBy>(part).is_none(), skinned);
        }
        let expected = if skinned { worn.clone() } else { [None, None] };
        assert_eq!(joints(&app), expected, "at {metres} m");
    }
}
