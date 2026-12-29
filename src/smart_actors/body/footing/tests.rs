use super::super::idle_arms::tests::{frames, point, present, root, scene};
use super::*;
use crate::smart_actors::model::MotionSample;

fn sole(rest: &RestPose, pose: &PoseDeltas, feet: [Quat; 2], k: usize, along: f32) -> Vec3 {
    let mut hips = pose.pelvis;
    hips.translation *= rest.pelvis.scale.y;
    let (thigh, shin) = if k == 0 {
        (
            pose.left_thigh.over(&rest.left_thigh),
            pose.left_shin.over(&rest.left_shin),
        )
    } else {
        (
            pose.right_thigh.over(&rest.right_thigh),
            pose.right_shin.over(&rest.right_shin),
        )
    };
    let shin =
        hips.over(&rest.pelvis).compute_affine() * thigh.compute_affine() * shin.compute_affine();
    shin.transform_point3(Vec3::Y * ANKLE_Y + feet[k] * vec3(0.0, -FOOT_HEIGHT, along))
}

/// The hips sway and the chest breathes over feet that do not move, and both of these lie flat on
/// the ground, on whoever it is.
#[test]
fn the_feet_stand_flat_on_the_ground_and_stay_there_while_the_hips_sway() {
    for build in [Build::Female, Build::Male] {
        for stature in [0.68, 1.0] {
            let rest = rest_pose(&build_scales(build), stature);
            for (n, way) in WAYS.iter().enumerate() {
                let mut stood = [None; 2];
                for second in 0..40 {
                    let mut pose = PoseDeltas::at_ease(&rest, 3);
                    apply_idle(&mut pose, 1.0, f64::from(second), 3, Carriage::default());
                    let feet = way.lay([0.0; 2], &mut pose, &rest, 1.0);
                    for (k, stood) in stood.iter_mut().enumerate() {
                        let [toe, heel] = [-0.10, 0.03].map(|z| sole(&rest, &pose, feet, k, z));
                        for end in [toe, heel] {
                            assert!((end.y - GROUND_Y).abs() < 0.003, "way {n}, foot {k}: {end}");
                        }
                        let was = *stood.get_or_insert(heel);
                        assert!(
                            heel.distance(was) < 0.004,
                            "way {n}, foot {k}: {heel} from {was}"
                        );
                        // The knee is in front of the line from the hip to the ankle.
                        let shin = if k == 0 {
                            pose.left_shin
                        } else {
                            pose.right_shin
                        };
                        assert!(
                            (shin.rotation * Vec3::NEG_Y).z > -1e-4,
                            "way {n}: a knee bends back"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn one_foot_is_lifted_at_a_time() {
    for from in WAYS.into_iter().chain([way(BY_ITSELF)]) {
        for to in WAYS {
            for step in 0..=40 {
                let (way, lifts) = from.towards(to, step as f32 / 40.0);
                assert!(lifts[0] == 0.0 || lifts[1] == 0.0, "{lifts:?}");
                for (k, lift) in lifts.into_iter().enumerate() {
                    let on_the_way = way.feet[k] != from.feet[k] && way.feet[k] != to.feet[k];
                    assert!(!on_the_way || lift > 0.0, "a foot slides");
                }
            }
            assert_eq!(from.towards(to, 1.0).0, to);
        }
    }
}

#[test]
fn everybody_has_two_ways_and_whoever_holds_something_stands_straight() {
    let mut first = [0; WAYS.len()];
    for seed in (0..520).map(|n| fnv1a(format!("p{n:04x}").as_bytes())) {
        let footing = Footing::new(seed);
        assert_ne!(footing.own[0], footing.own[1]);
        first[footing.own[0]] += 1;
        for now in [0.0, 50.0, 100.0] {
            assert!(footing.own.contains(&footing.wanted(false, now)));
            assert_eq!(WAYS[footing.wanted(true, now)].leans, 0.0);
        }
    }
    assert!(first.iter().all(|&n| (60..150).contains(&n)), "{first:?}");
}

#[test]
fn they_make_themselves_comfortable_after_a_while_and_are_quick_to_leave() {
    let mut footing = Footing {
        settles: SETTLE_S[0],
        ..Footing::new(7)
    };
    let mut step = |stands: bool| {
        footing.step(stands, false, false, true, 1.0, 0.05);
        footing.weight
    };
    assert!((0..22).all(|_| step(true) == 0.0));
    assert!((0..20).map(|_| step(true)).last() == Some(1.0));
    assert!((0..6).map(|_| step(false)).last() == Some(0.0));
    // Whoever comes into sight far off stands there already, and does not shift about.
    assert!(footing.step(true, false, true, false, 1.0, 0.05));
    assert_eq!((footing.weight, footing.changed), (1.0, 1.0));
    assert!(!footing.step(true, false, false, false, 1.0, 0.05));
    assert!(footing.leave() && !footing.leave());
}

/// In the running puppets: they stand in their own way, and a walk has its feet back.
#[test]
fn a_way_of_standing_gives_the_feet_back_to_a_walk() {
    const WHO: &str = "p003m";
    let mut app = present(&scene(&[WHO]));
    let e = root(&mut app, WHO);
    let turned = |app: &App| {
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        rig.feet
            .map(|foot| w.get::<Transform>(foot).unwrap().rotation)
    };
    {
        let mut state = app.world_mut().get_mut::<BodyPoseState>(e).unwrap();
        assert!(state.limp.is_none());
        state.footing = Footing {
            own: [2; 2],
            settles: SETTLE_S[0],
            ..Footing::new(1)
        };
    }
    frames(&mut app, 60);
    let state = app.world().get::<BodyPoseState>(e).unwrap();
    assert_eq!((state.footing.weight, state.footing.way), (1.0, 2));
    assert_eq!(state.footing.changed, 1.0);
    assert!(turned(&app)[1].angle_between(Quat::IDENTITY) > 0.2);
    let w = app.world();
    let rig = w.get::<BodyRig>(e).unwrap();
    let [left, right] = rig
        .feet
        .map(|foot| point(w, e, foot, Vec3::NEG_Y * FOOT_HEIGHT));
    assert!(left.z < right.z - 0.10, "{left} {right}");
    assert!((left.y - GROUND_Y).abs().max((right.y - GROUND_Y).abs()) < 0.003);
    for seq in 1..=8 {
        app.world_mut().resource_mut::<MovementInbox>().0.insert(
            ActorId(WHO.into()),
            MotionSample {
                speed: 1.2,
                gait_phase: seq as f32 * 0.05,
                seq,
                ..default()
            },
        );
        app.update();
    }
    assert_eq!(turned(&app), [Quat::IDENTITY; 2]);
}
