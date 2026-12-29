use super::*;
use crate::{
    city::{wall_rest::tests::STREET, water::drips::Pails},
    smart_actors::model::MotionSample,
};

fn released(app: &App, e: Entity) {
    ordinary(app, e);
    let w = app.world();
    let rig = w.get::<BodyRig>(e).unwrap();
    for palm in [rig.left_palm, rig.right_palm] {
        assert_eq!(w.get::<Transform>(palm).unwrap().rotation, Quat::IDENTITY);
    }
}

#[test]
fn market_transfer_keeps_both_forearms_in_the_stock() {
    use crate::city::pillory::{DEPTH, SEAM, WRIST};
    use sim::custody::pillory::{FEET, occupied};
    let (_handle, events, _guard, mut engine) = opening("high_wick", 0);
    for tick in 1..=5 {
        engine.pump(tick as f64 / 5.);
        while events.try_recv().is_some() {}
    }
    assert!(occupied(engine.world().unwrap()));
    assert!(!idle(&engine, &ActorId(AUBIN.into())));
    let mut app = stage(engine, |a| a.id.0 == AUBIN, AUBIN);
    advance(&mut app, 45);
    let e = root(&mut app, AUBIN);
    let start = begin(&mut app, e, 2);
    for age in [0.2, 1.3, 2.4, 3.8, 4.1] {
        seek(&mut app, start + age);
        released(&app, e);
        let w = app.world();
        assert_eq!(w.resource::<pillory::Duty>().day, Some(2));
        assert!(w.get::<pillory::Kit>(e).is_some());
        let rig = w.get::<BodyRig>(e).unwrap();
        for (fore, side) in [(rig.left_forearm, -1.), (rig.right_forearm, 1.)] {
            let at = w
                .get::<GlobalTransform>(fore)
                .unwrap()
                .transform_point(Vec3::NEG_Y * 0.195);
            let goal = vec3(FEET.x as f32 + DEPTH, SEAM, FEET.z as f32 + side * WRIST);
            assert!(at.distance(goal) < 0.002, "{at:?} {goal:?}");
        }
    }
}

#[test]
fn leaning_resident_keeps_folded_arms() {
    let (_handle, _events, _guard, engine) = opening("waning", 1000);
    let street = |a: &ActorSnapshot| {
        a.resident
            .as_ref()
            .and_then(|r| r.spot.as_ref())
            .is_some_and(|s| STREET.0.0.contains_key(s))
    };
    let cast = snapshot(&engine);
    let mut views = cast.actors.iter().filter(|a| street(a));
    let first = views.next().unwrap();
    let mut app = stage(engine, street, &first.id.0);
    app.insert_resource(STREET.0.clone());
    wall_rest::install(&mut app);
    let e = loop {
        advance(&mut app, 62);
        let w = app.world_mut();
        let mut people = w.query::<(Entity, &wall_rest::Idler)>();
        if let Some((e, _)) = people
            .iter(w)
            .find(|(_, i)| i.pose().is_some_and(|p| p.fold() > 0.99))
        {
            break e;
        }
        let next = views
            .next()
            .expect("a real occupied wall on the Waning streets");
        camera(&mut app, Vec3::from(next.position_m) - Vec3::Z * 2.);
    };
    let start = begin(&mut app, e, 4);
    for age in [0.12, 1.6, 2.3, 3.8] {
        seek(&mut app, start + age);
        assert!(!state(&app, e).itch.active());
        let w = app.world();
        assert!(w.get::<wall_rest::Idler>(e).unwrap().pose().unwrap().fold() > 0.99);
        assert!(state(&app, e).idle_arms.active());
        let rig = w.get::<BodyRig>(e).unwrap();
        // Both hands stay closed on the folded arms.
        let closed = &w.resource::<BodyAssets>().closed_hands;
        for (palm, closed) in [rig.left_palm, rig.right_palm].into_iter().zip(closed) {
            assert_eq!(w.get::<Mesh3d>(palm).unwrap().0, *closed);
        }
        for (hand, side) in [(rig.left_palm, -1.), (rig.right_palm, 1.)] {
            let wrist = point(w, rig.torso, hand, Vec3::ZERO);
            assert!(wrist.x * side < 0. && wrist.z < -0.07, "{wrist:?}");
        }
    }
}

#[test]
fn catch_firewood_and_incoming_handle_keep_their_grips() {
    let (_handle, _events, _guard, engine) = opening("dayspring", 0);
    let mut app = stage(
        engine,
        |a| matches!(a.id.0.as_str(), "p00a3" | "p0036" | AUBIN),
        AUBIN,
    );
    advance(&mut app, 45);
    let aubin = root(&mut app, AUBIN);
    let start = begin(&mut app, aubin, 2);
    seek(&mut app, start + 3.82);
    let rig = app.world().get::<BodyRig>(aubin).unwrap();
    assert!(nails(app.world(), rig) < 0.002);
    // Present the ordinary arriving handle signal during the pinch.
    // No water assignment or movement is sent to the simulation.
    app.insert_resource(Pails([sim::ActorId::from_raw(AUBIN)].into_iter().collect()));
    app.update();
    released(&app, aubin);
    assert!(app.world().get::<hands::DrawnPail>(aubin).is_some());
    assert_eq!(state(&app, aubin).carry_grip, CarryGrip::Handle);
    for (who, key, grip) in [
        ("p00a3", "catch_half", CarryGrip::Palm),
        ("p0036", "firewood", CarryGrip::Shoulder),
    ] {
        let e = root(&mut app, who);
        let at = app.world().get::<Transform>(e).unwrap().translation;
        camera(&mut app, at - Vec3::Z * 2.);
        // The watchman has a 120 s period, the wood carrier just 30 s.
        // Take the next crossing with room for begin's lead-in on this
        // shared clock. A later cycle number can be earlier in time.
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        let habit = &state(&app, e).itch;
        let cycle = ((now + 0.1) / habit.period() + f64::from(habit.phase)).floor() as u32 + 1;
        let start = begin(&mut app, e, cycle);
        assert!(start > now + 0.08);
        released(&app, e);
        let carrier = state(&app, e);
        assert!(
            carrier
                .itch
                .sample(start + 0.02, 0.10, carrier.seed)
                .is_some()
        );
        seek(&mut app, start + 1.6);
        released(&app, e);
        let w = app.world_mut();
        let mut props = w.query::<(&hands::HeldProp, &ChildOf)>();
        let (held, parent) = props.iter(w).find(|(p, _)| p.actor.0 == who).unwrap();
        assert_eq!(held.visual_key, key);
        let rig = w.get::<BodyRig>(e).unwrap();
        assert_eq!(
            parent.parent(),
            if grip == CarryGrip::Shoulder {
                rig.torso
            } else {
                rig.left_hand
            }
        );
        let state = w.get::<BodyPoseState>(e).unwrap();
        assert!(state.carry_target && state.carry_grip == grip);
        let (upper, fore) = carry_arm(grip);
        for (joint, expected) in [
            (
                rig.left_upper_arm,
                state.rest.left_upper_arm.rotation * upper,
            ),
            (rig.left_forearm, state.rest.left_forearm.rotation * fore),
        ] {
            assert!(
                w.get::<Transform>(joint)
                    .unwrap()
                    .rotation
                    .abs_diff_eq(expected, 0.00001)
            );
        }
    }
}

#[test]
fn wave_beckon_speech_walking_and_distance_cancel_the_reach() {
    let (_handle, _events, _guard, engine) = opening("dayspring", 0);
    let mut app = stage(engine, |a| [AUBIN, SIBLE].contains(&a.id.0.as_str()), AUBIN);
    advance(&mut app, 45);
    let e = root(&mut app, AUBIN);
    let id = ActorId(AUBIN.into());
    for (cycle, kind) in [(2, OneShotGesture::Wave), (3, OneShotGesture::Beckon)] {
        let start = begin(&mut app, e, cycle);
        seek(&mut app, start + 1.2);
        assert!(state(&app, e).itch.active());
        app.world_mut()
            .get_mut::<BodyPoseState>(e)
            .unwrap()
            .start_gesture(kind, None, start + 1.2);
        app.update();
        released(&app, e);
        seek(&mut app, start + 1.95);
        let w = app.world();
        let rig = w.get::<BodyRig>(e).unwrap();
        let mut gesture = PoseDeltas::default();
        apply_one_shot(&mut gesture, kind, 0.5, 1., 0.);
        let expected =
            state(&app, e).rest.right_upper_arm.rotation * gesture.right_upper_arm.rotation;
        assert!(
            w.get::<Transform>(rig.right_upper_arm)
                .unwrap()
                .rotation
                .abs_diff_eq(expected, 0.0001)
        );
        seek(&mut app, start + 3.8);
        ordinary(&app, e);
    }
    for (cycle, speaker, listener) in [
        (4, id.clone(), None),
        (5, ActorId(SIBLE.into()), Some(id.clone())),
    ] {
        let start = begin(&mut app, e, cycle);
        seek(&mut app, start + 1.5);
        assert!(state(&app, e).itch.active());
        app.world_mut().resource_mut::<ReflexState>().note_speech(
            speaker,
            listener,
            "Over here.",
            start + 1.5,
        );
        app.update();
        released(&app, e);
        assert!(if cycle == 4 {
            state(&app, e).talk_blend > 0.
        } else {
            state(&app, e).gaze_blend > 0.
        });
        seek(&mut app, start + 8.);
        advance(&mut app, 20);
    }
    let start = begin(&mut app, e, 6);
    seek(&mut app, start + 1.4);
    assert!(state(&app, e).itch.active());
    app.world_mut().resource_mut::<MovementInbox>().0.insert(
        id,
        MotionSample {
            speed: 1.6,
            seq: 1,
            ..default()
        },
    );
    app.update();
    released(&app, e);
    assert!(state(&app, e).walk_blend > 0.);
    app.world_mut().resource_mut::<MovementInbox>().0.clear();
    advance(&mut app, 24);

    let start = begin(&mut app, e, 7);
    seek(&mut app, start + 3.82);
    let w = app.world();
    assert!(nails(w, w.get::<BodyRig>(e).unwrap()) < 0.002);
    let at = w.get::<Transform>(e).unwrap().translation;
    camera(&mut app, at + Vec3::X * 55.);
    assert_eq!(state(&app, e).tier, PoseTier::B);
    released(&app, e);
    camera(&mut app, at - Vec3::Z * 2.);
    assert_eq!(state(&app, e).tier, PoseTier::A);
    ordinary(&app, e);
}
