use super::*;
use crate::materials::rows_over;
use bevy::{ecs::system::RunSystemOnce, render::render_resource::BindlessResourceType};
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

/// The clothes of the whole town lie in one group, and the shader finds everybody's dyes there.
#[test]
fn all_clothes_lie_in_one_group() {
    assert_eq!(rows_over::<Dyed>(), [BindlessResourceType::DataBuffer]);
    let shader = include_str!("../../../../assets/shaders/clothes.wgsl");
    assert!(shader.contains(&format!("colours: array<vec4<f32>, {COLOURS}>")));
    for binding in [
        "@binding(100) var<uniform>",
        "@binding(110) var<storage>",
        "@binding(111) var<storage>",
    ] {
        assert_eq!(shader.matches(binding).count(), 1, "{binding}");
    }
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

/// All the ways somebody like this can be dressed, seen near by.
fn dressed(look: &AppearanceSnapshot, tailoring: Tailoring) -> impl Iterator<Item = BodyForm> + use<> {
    let form = near(look, tailoring);
    (0..tailoring.cuts()).map(move |cut| BodyForm { cut, ..form })
}

/// Everybody on their feet, in all the ways there are.
fn standing() -> impl Iterator<Item = (AppearanceSnapshot, BodyForm)> {
    looks().flat_map(|look| dressed(&look, Tailoring::of(&look)).map(move |form| (look.clone(), form)))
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
        torso * at(&pose.neck, &Transform::IDENTITY),
    ]
}

/// Skin and not cloth: an arm's, or the neck's in the collar.
fn is_bare(v: &Vertex) -> bool {
    matches!(v.kind & 7, 3 | 5)
}

/// How far out from the middle of the figure the cloth stands, in the direction of a point.
fn cloth(points: &[Vec3], triangles: &[u16], p: Vec3) -> Option<f32> {
    let way = p.xz().normalize().extend(0.0).xzy();
    let from = Vec3::Y * p.y;
    triangles
        .chunks_exact(3)
        .filter_map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|k| points[usize::from(k)]);
            // The way out is level, and meets only what reaches its height.
            if a.y.min(b.y).min(c.y) > p.y || a.y.max(b.y).max(c.y) < p.y {
                return None;
            }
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

/// The triangles of the skirt or the tunic below the belt, without what hangs on it and without the
/// roof of its lining, which comes together in the middle.
fn skirt(vertices: &[Vertex], triangles: &[u16]) -> Vec<u16> {
    triangles
        .chunks_exact(3)
        .filter(|t| {
            t.iter().all(|&k| {
                let v = vertices[usize::from(k)];
                let hangs = v.kind & 7 != PLAIN && v.at.xz().length() > 0.05;
                v.piece() == Piece::Skirt && hangs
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
        for standing in cuts(&look).into_iter().flat_map(|t| dressed(&look, t)) {
            let tailoring = standing.tailoring;
            for detail in [Near, Mid, Far] {
                let form = BodyForm { detail, ..standing };
                let (vertices, triangles) = tailor(form);
                let sole = vertices.iter().map(|v| v.at.y).fold(f32::MAX, f32::min);
                assert!((sole - GROUND_Y).abs() < 0.002, "{form:?} stands at {sole}");
                let collar = vertices
                    .iter()
                    .filter(|v| v.piece() == Piece::Trunk && !is_bare(v))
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

/// In how many pieces a mesh is, when corners at the same place are one.
fn skins(mesh: &Mesh) -> usize {
    let (at, parts) = inside_out::parts_of(mesh);
    let mut places = HashMap::new();
    let same: Vec<usize> = (0..at.len())
        .map(|k| *places.entry((at[k] * 1e5).round().as_ivec3()).or_insert(k))
        .collect();
    let corners = parts.iter().flatten().flatten().map(|&k| same[k]);
    inside_out::parts(at.len(), corners).len()
}

/// The game draws only the outside of cloth and skin. Nothing faces inwards but the lining of a wide
/// sleeve and the back of an apron.
#[test]
fn no_part_of_a_body_or_a_hand_is_inside_out() {
    for look in looks() {
        let tailoring = Tailoring::of(&look);
        for (form, detail) in dressed(&look, tailoring).flat_map(|f| [Near, Mid, Far].map(|d| (f, d))) {
            let form = BodyForm { detail, ..form };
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
            let cut = Cut::of(form);
            let wide = match look.outfit {
                OutfitClass::Notable => cut.wears(SLEEVES),
                OutfitClass::Cleric => cut.wears(OTHERS),
                _ => false,
            };
            let apron = tailoring != Tailoring::Child && cut.wears(APRON);
            assert_eq!(linings, 2 * usize::from(wide), "{form:?}");
            assert_eq!(backs, usize::from(apron && detail != Far), "{form:?}");
        }
    }
    for side in [BodySide::Left, BodySide::Right] {
        for far in [false, true] {
            let hand = hand_mesh(side, far);
            let (at, parts) = inside_out::parts_of(&hand);
            assert!(far || skins(&hand) == 1);
            assert!(parts.iter().all(|part| !inside_out::faces_in(&at, part)));
        }
        for doing in [
            Doing::Scratching,
            Doing::Pinching,
            Doing::Blessing,
            Doing::Holding,
            Doing::Gripping,
            Doing::Clasping,
        ] {
            let (at, parts) = inside_out::parts_of(&busy_hand(doing, side));
            // The fingers and the thumb grow out of the palm, in one skin.
            assert_eq!(skins(&busy_hand(doing, side)), 1, "{doing:?}");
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
    for (look, form) in standing() {
        let count = |detail| tailor(BodyForm { detail, ..form }).1.len() / 3;
        let [fine, middling, coarse] = [Near, Mid, Far].map(count);
        assert!(
            fine < 8_000 && middling < 2_600 && coarse < 560,
            "{form:?}: {fine} {middling} {coarse}"
        );
        let hem = tailor(form)
            .0
            .iter()
            .filter(|v| v.piece() == Piece::Skirt && v.kind & 7 != PLAIN)
            .map(|v| v.at.y)
            .fold(f32::MAX, f32::min);
        assert_eq!(is_long(&look), hem < -0.6, "{form:?}: {hem}");
        assert!(hem > GROUND_Y + 0.05, "{form:?}: {hem}");
    }
}

/// The sleeve ends round the wrist that the hand hangs on, however the arm is bent, or the joints
/// here and in clothes.py have come apart.
#[test]
fn sleeves_follow_the_arm_to_the_hand() {
    for (look, form) in standing() {
        let (vertices, _) = tailor(form);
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
            assert!(middle.xz().length() < 0.012, "{form:?} {piece:?}: {middle}");
            let reach = end.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!((reach - WRIST_Y).abs() < 0.03, "{form:?} {piece:?}: {reach}");
        }
    }
}

/// A thigh swings `THIGH_SWING_RAD` either way and the trailing shin kicks up behind. Whatever is
/// covered stays covered.
#[test]
fn the_legs_stay_inside_the_cloth_through_a_stride() {
    for (look, form) in standing() {
        let (vertices, triangles) = tailor(form);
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
                        "{form:?} at {phase}: {p} outside {out}"
                    );
                }
            }
        }
    }
}

/// Whoever holds out an arm has the cape lying still on the back. It is not drawn in through the coat
/// behind the armpit.
#[test]
fn a_cape_stays_on_the_back_when_an_arm_goes_forward() {
    let plain = |form: &BodyForm| form.tailoring == Tailoring::Plain;
    let mut seen = 0;
    for (look, form) in standing().filter(|(_, form)| plain(form)) {
        let cut = Cut::of(form);
        // With the colours changed about nothing tells the cape from the coat.
        if !cut.wears(CAPE) || cut.swapped != 0 {
            continue;
        }
        seen += 1;
        let (vertices, triangles) = tailor(form);
        let is = |k: u16, dye: u8| {
            let v = vertices[usize::from(k)];
            v.piece() == Piece::Trunk && v.kind & 7 == dye
        };
        let coat = triangles.chunks_exact(3).filter(|t| is(t[0], DYE_A));
        let coat: Vec<u16> = coat.flatten().copied().collect();
        let rest = rest_pose(&figure_scales(&look), 1.0);
        // How far inside the coat each corner of the cape is, and where.
        let sunk = |pose: &PoseDeltas| -> Vec<(Vec3, f32)> {
            let points = skin(&vertices, stand(&rest, pose));
            let cape = (0..vertices.len() as u16).filter(|&k| is(k, DYE_B));
            let cape = cape.map(|k| points[usize::from(k)]);
            cape.map(|p| {
                (
                    p,
                    cloth(&points, &coat, p).map_or(-1.0, |out| out - p.xz().length()),
                )
            })
            .collect()
        };
        let hanging = sunk(&PoseDeltas::at_ease(&rest, 3));
        let mut pose = PoseDeltas::at_ease(&rest, 3);
        apply_offer(&mut pose, 1.0, 0.3, 0.1);
        let further: f32 = hanging
            .iter()
            .zip(sunk(&pose))
            .filter(|((p, _), (_, now))| p.z > 0.02 && *now > 0.0)
            .map(|((_, before), (_, now))| (now - before.max(-0.003)).max(0.0))
            .sum();
        assert!(further < 0.15, "{form:?}: {further}");
    }
    assert!(seen > 10, "{seen}");
}

/// Whoever bows the head over a table, or looks up at somebody, keeps the end of the neck in the collar.
#[test]
fn the_neck_stays_in_the_collar_when_the_head_bends() {
    for (look, form) in standing() {
        let (vertices, triangles) = tailor(form);
        let coat = triangles.chunks_exact(3).filter(|t| {
            let v = vertices[usize::from(t[0])];
            v.piece() == Piece::Trunk && !is_bare(&v)
        });
        let coat: Vec<u16> = coat.flatten().copied().collect();
        let rest = rest_pose(&figure_scales(&look), look.stature());
        let edge = heads::edge_of_the_neck(face_index(&look));
        assert!(edge.len() > 8);
        for (pitch, yaw) in [
            (0.5, 0.0),
            (0.0, 0.0),
            (0.0, 0.8),
            (-0.35, 0.0),
            (-0.35, 0.8),
            (-0.6, 0.0),
            (-0.6, 0.8),
            (-0.85, 0.0),
        ] {
            let mut pose = PoseDeltas::at_ease(&rest, 3);
            pose.head.rotation = Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw);
            pose.bend_neck(&rest);
            let joints = stand(&rest, &pose);
            let points = skin(&vertices, joints);
            let head = joints[1] * pose.head.over(&rest.head).compute_affine();
            for &p in &edge {
                // A few millimetres over the hem of it nobody sees.
                let p = head.transform_point3(p) - Vec3::Y * 0.006;
                let out = cloth(&points, &coat, p).map(|out| out - p.xz().length());
                assert!(
                    out.is_some_and(|out| out > -0.003),
                    "{form:?} bent {pitch}, turned {yaw}: {out:?} at {p}"
                );
            }
        }
    }
}

/// Idle hands hang beside the skirts and not inside them.
#[test]
fn idle_hands_clear_the_skirts() {
    for (look, form) in standing() {
        let (vertices, triangles) = tailor(form);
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

/// No two cuts of a class fall in the same folds, but for the watch, who are meant to look alike. No
/// dress is let down to the ground by it.
#[test]
fn the_skirts_of_a_class_fall_differently() {
    const WAYS_ROUND: u16 = 48;
    for look in looks().filter(|look| Tailoring::of(look) == Tailoring::Plain) {
        let skirts: Vec<_> = dressed(&look, Tailoring::Plain)
            .map(|form| {
                let (vertices, triangles) = tailor(form);
                let hem = skirt(&vertices, &triangles);
                let points: Vec<Vec3> = vertices.iter().map(|v| v.at).collect();
                let low = |k: &u16| points[usize::from(*k)].y;
                let low = hem.iter().map(low).fold(f32::MAX, f32::min);
                assert!(low > -0.875, "{form:?} drags: {low}");
                (form, points, hem, low)
            })
            .collect();
        if look.outfit == OutfitClass::Watch {
            continue;
        }
        for (k, (form, points, hem, low)) in skirts.iter().enumerate() {
            for (other, its_points, its_hem, its_low) in &skirts[k + 1..] {
                let y = low.max(*its_low) + 0.05;
                let most = (0..WAYS_ROUND)
                    .filter_map(|turn| {
                        let turn = f32::from(turn) / f32::from(WAYS_ROUND) * TAU;
                        let p = vec3(turn.sin(), y, turn.cos());
                        Some((cloth(points, hem, p)? - cloth(its_points, its_hem, p)?).abs())
                    })
                    .fold(0.0, f32::max);
                assert!(most > 0.010, "{form:?} falls as {other:?}: {most} m");
            }
        }
    }
}

/// However somebody stands and whatever they do with their arms, the legs stay under the cloth and
/// the hands before it. The thumb of one of them is in the belt.
#[test]
fn nobody_stands_with_a_hand_or_a_leg_through_the_cloth() {
    let hands = |closed: bool, side: BodySide| -> Vec<Vec3> {
        let hand = if closed {
            busy_hand(Doing::Clasping, side)
        } else {
            hand_mesh(side, false)
        };
        inside_out::parts_of(&hand).0.into_iter().step_by(5).collect()
    };
    let hands = [false, true]
        .map(|closed| [BodySide::Left, BodySide::Right].map(|side| hands(closed, side)));
    for (look, form) in standing() {
        let (vertices, triangles) = tailor(form);
        let hem = skirt(&vertices, &triangles);
        let rest = rest_pose(&figure_scales(&look), 1.0);
        let ease = PoseDeltas::at_ease(&rest, 3);
        let ways = footing::every_way(&ease, &rest);
        let idle = ways.len();
        // Those at work have their hands at it, and no child is one of them.
        let works = match Tailoring::of(&look) {
            Tailoring::Child => Vec::new(),
            _ => at_work::every_stance(&ease, &rest),
        };
        let works = works.into_iter().map(|(_, pose)| pose);
        for (way, pose) in ways.into_iter().chain(works).enumerate() {
            let pose = &pose;
            // Seen from the middle of the hips, which are not over the root any more.
            let middle = pose.pelvis.translation.with_y(0.0);
            let points = skin(&vertices, stand(&rest, pose));
            let points: Vec<Vec3> = points.into_iter().map(|p| p - middle).collect();
            let low = hem
                .iter()
                .map(|&k| points[usize::from(k)].y)
                .fold(f32::MAX, f32::min);
            for (v, &p) in vertices.iter().zip(&points).step_by(5) {
                let leg = matches!(
                    v.piece(),
                    Piece::LeftLeg | Piece::RightLeg | Piece::RightShin
                );
                if leg
                    && p.y > low + 0.045
                    && let Some(out) = cloth(&points, &hem, p)
                {
                    let through = p.xz().length() - out;
                    assert!(through < 0.006, "{form:?} in way {way}: a leg is {through} m out");
                }
            }
            if way >= idle {
                continue;
            }
            for (posed, wrists, closed) in idle_arms::by_the_skirts(&look, pose) {
                let joints = stand(&rest, &posed);
                for k in 0..2 {
                    for &p in &hands[usize::from(closed[k])][k] {
                        let p = joints[4 + k].transform_point3(wrists[k] * p + Vec3::Y * WRIST_Y)
                            - middle;
                        if let Some(out) = cloth(&points, &hem, p) {
                            let within = out - p.xz().length();
                            assert!(within < 0.021, "{form:?} in way {way}: a hand is {within} m in");
                        }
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

/// The neck in the collar has the dye of the nape, and nothing else has. An older pack has the
/// skin's there.
#[test]
fn the_neck_in_the_collar_is_dyed_as_the_nape() {
    let shader = include_str!("../../../../assets/shaders/clothes.wgsl");
    assert!(shader.contains("which == 5u"));
    for (_, form) in standing() {
        for detail in [Near, Mid] {
            let form = BodyForm { detail, ..form };
            let (vertices, _) = tailor(form);
            assert!(vertices.iter().any(|v| v.kind & 7 == 5), "{form:?}: pack bodies.bin again");
            for v in &vertices {
                let trunk = v.piece() == Piece::Trunk;
                assert_ne!(v.kind & 7, if trunk { 3 } else { 5 }, "{form:?}: {v:?}");
            }
        }
    }
}

/// A sleeve on its own, over the edge of the map that the player holds, is of the cloth that they wear.
#[test]
fn a_sleeve_is_of_the_coat_of_its_other_colour_or_of_the_shirt() {
    let mut found = [0; 3];
    for look in looks() {
        let mut cuts = HashSet::new();
        for seed in 0..200_u32 {
            let look = AppearanceSnapshot {
                palette_seed: seed.wrapping_mul(0x9E37_79B9),
                ..look.clone()
            };
            if !cuts.insert(BodyForm::of(&look, Tailoring::of(&look)).cut) {
                continue;
            }
            let class = class_index(look.outfit);
            let cloths = [
                COATS[class][tint_index(look.palette_seed)],
                LEGS[class][hose_index(look.palette_seed)],
                LINEN[linen(&look) - FIRST_LINEN],
            ];
            let of = cloths.map(|[r, g, b]| Color::srgb_u8(r, g, b));
            let which = of.iter().position(|&cloth| cloth == sleeve(&look));
            found[which.unwrap_or_else(|| panic!("{look:?}: {:?}", sleeve(&look)))] += 1;
        }
    }
    assert!(found.iter().all(|&count| count > 0), "{found:?}");
}

#[test]
fn a_tag_holds_the_coat_the_legs_and_the_skin_of_its_wearer() {
    const { assert!(FIRST_NAPE + FACE_COUNT <= COLOURS && COLOURS <= 256) };
    let shader = include_str!("../../../../assets/shaders/clothes.wgsl");
    assert!(shader.contains(&format!("select(0u, {}u, nape)", FIRST_NAPE - FIRST_SKIN)));
    let palette = Palette::default();
    let shown = |tag: &MeshTag, which: u32| palette.colours[(tag.0 >> (8 * which) & 255) as usize];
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
            coats.insert((class, tag.0 & 255));
            let part = |[r, g, b]: Dye| over(r as f32 / 255., g as f32 / 255., b as f32 / 255.);
            let coat = part(COATS[class][tint_index(look.palette_seed)]);
            let legs = part(LEGS[class][hose_index(look.palette_seed)]);
            let linen = part(LINEN[linen(&look) - FIRST_LINEN]);
            let skin = undyed(bare_skin(face_index(&look))).to_linear();
            let skin = Vec4::new(skin.red, skin.green, skin.blue, 1.0);
            for (which, expected) in [coat, legs, skin, linen].into_iter().enumerate() {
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
        .0 & 255
    });
    assert_eq!(majors.map(|slot| slot as usize - FIRST_MAJOR), [0, 1, 2]);
}

/// Neighbours in one trade are not dressed alike, and nobody changes from one day to the next. All
/// the ways of a class are worn by somebody, and those with a dress of their own keep the first.
#[test]
fn everybody_has_a_way_of_dressing_for_good() {
    let meshes = CUTS + 1 + 1 + 2 * FEW;
    let mut garments = HashSet::new();
    for look in looks() {
        for tailoring in cuts(&look) {
            let mut worn = HashSet::new();
            for seed in 0..300_u32 {
                let look = AppearanceSnapshot {
                    palette_seed: seed.wrapping_mul(0x9E37_79B9),
                    ..look.clone()
                };
                let form = BodyForm::of(&look, tailoring);
                assert_eq!(form, BodyForm::of(&look.clone(), tailoring));
                worn.insert(form.cut);
            }
            assert_eq!(worn.len(), tailoring.cuts(), "{tailoring:?}");
            let bespoke = AppearanceSnapshot {
                bespoke: Some("ilse".into()),
                ..look.clone()
            };
            assert_eq!(BodyForm::of(&bespoke, tailoring).cut, 0);
            for form in dressed(&look, tailoring) {
                for detail in [Near, Mid, Far] {
                    garments.insert(BodyForm { detail, ..form }.garment());
                }
            }
        }
    }
    // Each has a mesh of its own, and there is none that nobody could wear.
    assert_eq!(garments.len(), meshes * BODIES);
    assert_eq!(garments.into_iter().max(), Some(meshes * BODIES - 1));
    // Every cut has one pair of sleeves and one thing round the waist.
    for (_, form) in standing() {
        let cut = Cut::of(form);
        assert!(cut.wears(ALWAYS) && cut.wears(SLEEVES) != cut.wears(OTHERS), "{form:?}");
        assert_eq!((6..9).filter(|&k| cut.wears(k)).count(), 1, "{form:?}");
        assert!(!(cut.wears(CAPE) && cut.wears(COLLAR)), "{form:?}");
        assert!((0.8..1.4).contains(&cut.length), "{form:?}");
    }
}

/// Linen, wool and felt come in several colours, all of them worn. A helmet is left as painted.
#[test]
fn hats_have_dyes_of_their_own() {
    let palette = Palette::default();
    for hat in heads::Hat::ALL {
        let (first, dyes): (usize, &[Dye]) = match hat {
            heads::Hat::Hood | heads::Hat::Rolled => (FIRST_WOOL, &WOOL[..]),
            heads::Hat::Brim => (FIRST_FELT, &FELT[..]),
            heads::Hat::Kettle | heads::Hat::Straw => (0, &[]),
            _ => (FIRST_LINEN, &LINEN[..]),
        };
        let worn: HashSet<u32> = (0..200_u32)
            .map(|seed| {
                let look = AppearanceSnapshot {
                    palette_seed: seed.wrapping_mul(0x9E37_79B9),
                    ..default()
                };
                assert_eq!(hat_dye(hat, &look), hat_dye(hat, &look.clone()));
                hat_dye(hat, &look).0
            })
            .collect();
        assert_eq!(worn.len(), dyes.len().max(1), "{hat:?}");
        for (k, &[r, g, b]) in dyes.iter().enumerate() {
            assert!(worn.contains(&((first + k) as u32)), "{hat:?} {k}");
            let grey = Color::srgb_u8(NEUTRAL, NEUTRAL, NEUTRAL).to_linear().red;
            let c = Color::srgb_u8(r, g, b).to_linear();
            let expected = Vec4::new(c.red / grey, c.green / grey, c.blue / grey, 1.0);
            assert!(palette.colours[first + k].distance(expected) < 1e-4, "{hat:?} {k}");
        }
    }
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
fn townspeople(app: &mut App, look: &AppearanceSnapshot, places: &[Vec3]) -> Vec<Entity> {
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
                .collect::<Vec<_>>()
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
    let people = townspeople(&mut app, &AppearanceSnapshot::default(), &places);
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

/// The wick-priest's stole is shaped to lie on a cape (`stole` in spare_shadow/cloth.rs), and Tobin's
/// long cuffs go over bare arms.
#[test]
fn renna_has_a_cape_and_tobin_rolled_sleeves() {
    for (id, outfit, build, needs) in [
        ("p004e", OutfitClass::Cleric, Build::Female, CAPE),
        (idle_arms::TOBIN, OutfitClass::Craftsman, Build::Male, SLEEVES),
    ] {
        let id = cathedral_sim::ActorId::from_raw(id);
        let look = AppearanceSnapshot {
            outfit,
            build,
            palette_seed: cathedral_sim::palette_seed_of(&id),
            ..default()
        };
        for tailoring in [Tailoring::Plain, Tailoring::Seated] {
            assert!(Cut::of(BodyForm::of(&look, tailoring)).wears(needs), "{id} {tailoring:?}");
        }
    }
}
