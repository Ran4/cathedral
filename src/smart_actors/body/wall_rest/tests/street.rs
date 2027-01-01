use super::*;
use sim::EngineMessage;

#[test]
fn count_occupied_streets_including_rejected_walls_not_the_empty_slots() {
    let mirror = yard(OPENING.clone());
    let chosen = selected(&mirror);
    let mut reversed = OPENING.clone();
    reversed.actors.reverse();
    let again = selected(&yard(reversed));
    assert!(chosen.iter().map(|x| &x.0).eq(again.iter().map(|x| &x.0)));
    let mut lanes = [[0usize; 3]; 4];
    for actor in mirror.actors() {
        let Some(r) = &actor.resident else { continue };
        if r.phase != ResidentPhase::Lingering || r.sheltered {
            continue;
        }
        let spot = &STREET.0.0[r.spot.as_ref().unwrap()];
        let counts = &mut lanes[spot.lane];
        counts[0] += 1;
        counts[1] += usize::from(spot.wall.is_some());
        if chosen.iter().any(|(id, _)| id == &actor.id) {
            assert!(spot.wall.is_some());
            counts[2] += 1;
        }
    }
    eprintln!("Waning, 1,000 extra. Lingering, clear and leaning by street {lanes:?}");
    for [total, clear, leaning] in lanes {
        assert_eq!(leaning, ((total + 1) / 3).min(clear));
    }
    let population = lanes.iter().map(|l| l[0]).sum::<usize>();
    assert!(
        population > 12 && (chosen.len() * 3).abs_diff(population) <= 4,
        "{lanes:?}"
    );
}

fn released(w: &World, e: Entity) {
    let rig = w.get::<BodyRig>(e).unwrap();
    assert!(w.get::<Idler>(e).unwrap().pose().is_none());
    assert_eq!(w.get::<ActorTarget>(e).unwrap().center, Vec3::ZERO);
    assert_eq!(*w.get::<Transform>(rig.skirt).unwrap(), Transform::IDENTITY);
    // The neck goes with the head again, and no longer with the wall.
    let rest = &w.get::<BodyPoseState>(e).unwrap().rest;
    let head = w.get::<Transform>(rig.head).unwrap();
    let mut own = PoseDeltas::default();
    own.head.rotation = head.rotation;
    own.bend_neck(rest);
    assert!(
        head.translation
            .abs_diff_eq(own.head.over(&rest.head).translation, 1e-5)
    );
    let neck = w.get::<Transform>(rig.neck).unwrap();
    assert!(neck.translation.abs_diff_eq(own.neck.translation, 1e-5));
    assert!(neck.rotation.abs_diff_eq(own.neck.rotation, 1e-5));
    assert!(neck.scale.abs_diff_eq(Vec3::ONE, 1e-5));
    for foot in rig.feet {
        assert_eq!(w.get::<Transform>(foot).unwrap().rotation, Quat::IDENTITY);
    }
}

#[test]
fn a_turn_a_wave_an_offer_a_load_a_new_world_and_distance_hand_back_the_joints() {
    let mut opening = OPENING.clone();
    let (id, place) = selected(&yard(opening.clone())).remove(0);
    // Same settled position after arriving across the lane, facing along
    // it. Only this renderer test varies the bearing and the hand signals.
    let actor = opening.actors.iter_mut().find(|a| a.id == id).unwrap();
    actor.facing_yaw += FRAC_PI_2;
    let bearing = Quat::from_rotation_y(actor.facing_yaw);
    let mut app = stage(yard(opening));
    let e = root(&mut app, &id);
    let at = camera(&mut app, place, 3.5, 0.);
    advance(&mut app, 33);
    contact(app.world(), e);
    let w = app.world();
    assert_eq!(w.get::<Transform>(e).unwrap().rotation, bearing);
    let rig = w.get::<BodyRig>(e).unwrap();
    let out = w.get::<GlobalTransform>(rig.pelvis).unwrap().forward().xz();
    assert!(out.dot(place.wall.out) > 0.999);
    let now = w.resource::<Time>().elapsed_secs_f64();
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .start_gesture(OneShotGesture::Wave, None, now);
    app.update();
    assert!(
        !app.world()
            .get::<BodyPoseState>(e)
            .unwrap()
            .idle_arms
            .active()
    );
    advance(&mut app, 15);
    released(app.world(), e);
    advance(&mut app, 70);
    assert_eq!(phase(&app, e), 1.);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .set_hand_activity(Some(CarryGrip::Palm), Some(at));
    advance(&mut app, 18);
    let state = app.world().get::<BodyPoseState>(e).unwrap();
    assert!(!state.idle_arms.active() && state.carry_blend == 1. && state.offer_blend == 1.);
    released(app.world(), e);
    app.world_mut()
        .get_mut::<BodyPoseState>(e)
        .unwrap()
        .set_hand_activity(None, None);
    advance(&mut app, 38);
    assert_eq!(phase(&app, e), 1.);
    app.world_mut().write_message(WorldLoaded);
    app.update();
    released(app.world(), e);
    let w = app.world();
    let rig = w.get::<BodyRig>(e).unwrap();
    for hand in [rig.left_palm, rig.right_palm] {
        assert!(
            w.get::<Transform>(hand)
                .unwrap()
                .rotation
                .abs_diff_eq(Quat::IDENTITY, 1e-5)
        );
    }
    advance(&mut app, 32);
    assert_eq!(phase(&app, e), 1.);
    camera(&mut app, place, 50., 0.);
    advance(&mut app, 2);
    released(app.world(), e);
    camera(&mut app, place, 3.5, 0.);
    advance(&mut app, 32);
    contact(app.world(), e);
    for (office, expected) in [
        (Office::Snuffing, 0.),
        (Office::HighWick, 1.),
        (Office::Dayspring, 0.),
        (Office::Lamplight, 1.),
    ] {
        app.world_mut().resource_mut::<WorldClockState>().office = office;
        advance(&mut app, 32);
        assert_eq!(phase(&app, e), expected);
    }
    let mut resting = app
        .world()
        .resource::<WorldMirror>()
        .actor(&id)
        .unwrap()
        .resident
        .clone()
        .unwrap();
    resting.phase = ResidentPhase::Resting;
    app.world_mut()
        .resource_mut::<WorldMirror>()
        .update_resident(&id, resting);
    advance(&mut app, 16);
    released(app.world(), e);
}

// Project only the live hot-channel data that the cropped view consumes.
// In particular, never turn a route or a phase into a fictional footstep.
fn receive(app: &mut App, events: &BridgeInbox, handle: &BridgeHandle) {
    while let Some(event) = events.try_recv() {
        let message = match event {
            BridgeEvent::Message(message) => *message,
            BridgeEvent::Disconnected(reason) => panic!("{reason}"),
            _ => continue,
        };
        let w = app.world_mut();
        match message {
            EngineMessage::Clock {
                day,
                day_fraction,
                office,
                weekday,
                brightness,
                scale,
                seconds_per_day,
            } => {
                *w.resource_mut::<WorldClockState>() = WorldClockState {
                    present: true,
                    day,
                    fraction: day_fraction,
                    office,
                    weekday,
                    brightness,
                    scale,
                    seconds_per_day,
                };
            }
            EngineMessage::ResidentStates { residents } => {
                for (id, status) in residents {
                    w.resource_mut::<WorldMirror>()
                        .update_resident(&model::actor_id_from_sim(&id), status);
                }
            }
            EngineMessage::Movement { moved } => {
                for m in moved {
                    let id = model::actor_id_from_sim(&m.actor_id);
                    if w.resource::<WorldMirror>().actor(&id).is_none() {
                        continue;
                    }
                    let mut inbox = w.resource_mut::<MovementInbox>();
                    let sample = inbox.0.entry(id).or_default();
                    *sample = model::MotionSample {
                        position: model::vec3_from_sim(m.position_m),
                        facing_yaw: m.facing_yaw as f32,
                        gait_phase: m.gait_phase,
                        speed: m.speed,
                        swaddle_lift: m.swaddle_lift,
                        seq: sample.seq + 1,
                    };
                }
            }
            EngineMessage::Speech {
                event_id,
                speaker_id,
                target_id,
                text,
                ..
            } => {
                handle
                    .try_send(BridgeCommand::SpeechPresented {
                        speech_event_id: event_id.0,
                    })
                    .unwrap();
                let now = w.resource::<Time>().elapsed_secs_f64();
                w.resource_mut::<ReflexState>().note_speech(
                    model::actor_id_from_sim(&speaker_id),
                    target_id.as_ref().map(model::actor_id_from_sim),
                    &text,
                    now,
                );
            }
            _ => {}
        }
    }
}

// Pick an ordinary, unobstructed conversation distance for the live test
// and the private drive. Keep the camera on the raised foot's side for
// the profile. A plan contains only camera coordinates and public ids.
fn views(engine: &LocalEngine, group: &[(ActorId, Place)]) -> (ActorId, Place) {
    let town = engine.world().unwrap();
    let nav = engine.navigation().unwrap();
    let mut best = None;
    for (id, place) in group {
        let who = sim::ActorId::from_raw(&id.0);
        let person = &town.characters[&who];
        let status = person.state.resident.as_ref().unwrap();
        let wall = place.wall;
        let aim = wall.point + wall.out * 0.20;
        let side = if hash01(fnv1a(id.0.as_bytes()), 51) < 0.5 {
            1.
        } else {
            -1.
        };
        let view = |distance: f32, across: f32| {
            let eye = wall.point + wall.out * distance + wall.out.perp() * across;
            let at = sim::Vec3::new(eye.x as f64, 0.91, eye.y as f64);
            let delta = aim - eye;
            let look = vec3(delta.x, -0.56, delta.y);
            let clear = nav.segment_walkable_exact(person.position_m(), at)
                && STREET
                    .1
                    .nearest_ray_hit(vec3(eye.x, 1.56, eye.y), look, look.length())
                    .is_none()
                && !town.characters.iter().any(|(other, c)| {
                    if *other == who || !town.is_present(other) {
                        return false;
                    }
                    let p = model::vec3_from_sim(c.position_m()).xz() - eye;
                    let t = p.dot(delta) / delta.length_squared();
                    t > 0. && p.distance(delta * t.min(1.)) < 0.67
                });
            let tp = [
                eye.x,
                0.91,
                eye.y,
                (-delta.x).atan2(-delta.y).to_degrees(),
                (-0.56_f32).atan2(delta.length()).to_degrees(),
            ];
            (clear, tp)
        };
        let (clear, front) = view(3.35, 0.);
        if !clear {
            continue;
        }
        let approach = |d, s| {
            let first = view(d, s);
            if first.0 {
                first
            } else {
                view(d * 0.8, s * 0.8)
            }
        };
        let (a, near) = approach(3., -side * 2.0);
        let (b, far) = approach(3.2, side * 2.4);
        let (c, profile) = approach(1.05, side * 2.65);
        // Look along the busier approach. Count neighbours only when
        // they would fit the field of view and have a clear sight line.
        let (d, neighbours, lane) = [(4.6, 6.5), (4.6, -6.5), (6.2, 9.), (6.2, -9.)]
            .into_iter()
            .map(|(d, s)| {
                let (clear, tp) = view(d, s);
                let eye = vec2(tp[0], tp[2]);
                let axis = (aim - eye).normalize();
                let count = town
                    .characters
                    .values()
                    .filter(|other| {
                        if other.id() == &who
                            || !other.state.resident.as_ref().is_some_and(|r| {
                                r.phase == ResidentPhase::Lingering && !r.sheltered
                            })
                        {
                            return false;
                        }
                        let v = model::vec3_from_sim(other.position_m()).xz() - eye;
                        let ray = vec3(v.x, -0.5, v.y);
                        (2.5..20.).contains(&v.length())
                            && axis.dot(v.normalize()) > 0.80
                            && STREET
                                .1
                                .nearest_ray_hit(vec3(eye.x, 1.56, eye.y), ray, ray.length())
                                .is_none()
                    })
                    .count();
                (clear, count, tp)
            })
            .max_by_key(|&(clear, count, _)| (clear, count))
            .unwrap();
        let score = (
            a && b && c && d,
            status.dwell_remaining_seconds > 60.,
            c,
            a && b,
            d,
            wall.plaster,
            neighbours,
            status.dwell_remaining_seconds as i32,
        );
        if best.as_ref().is_none_or(|(s, _, _, _)| score > *s) {
            let plan = serde_json::json!({
                "actor": id, "spot": status.spot, "front": front, "profile": profile,
                "lane": lane, "near": near, "far": far, "dwell": status.dwell_remaining_seconds,
            });
            best = Some((score, id.clone(), *place, plan));
        }
    }
    let (score, id, place, plan) = best.expect("no clear approach to a leaning resident");
    eprintln!("Camera candidate {score:?} {plan}");
    if let Some(base) = std::env::var_os("CATHEDRAL_6_EVIDENCE_DIR") {
        let dir = PathBuf::from(base);
        assert!(dir.starts_with("/tmp") && dir.parent().is_some_and(|p| p.starts_with("/tmp")));
        assert_eq!(dir.canonicalize().unwrap(), dir);
        assert!(dir.read_dir().unwrap().next().is_none());
        serde_json::to_writer(
            std::fs::File::create_new(dir.join("views.json")).unwrap(),
            &plan,
        )
        .unwrap();
        println!("WALL_6_PLAN={}", dir.join("views.json").display());
    }
    (id, place)
}

#[test]
fn ordinary_typed_address_releases_only_the_listener_without_moving_the_simulation() {
    let (handle, events, _guard, engine) = start(1_000);
    let before = snapshot(&engine);
    let mirror = yard(before.clone());
    let group = selected(&mirror);
    let (id, place) = views(&engine, &group);
    let who = sim::ActorId::from_raw(&id.0);
    let spot = mirror
        .actor(&id)
        .unwrap()
        .resident
        .as_ref()
        .unwrap()
        .spot
        .clone()
        .unwrap();
    let mut app = stage(mirror);
    app.insert_non_send(engine);
    let e = root(&mut app, &id);
    let at = camera(&mut app, place, 3.35, 0.);
    let position_m = Position::try_from_vec3(at).unwrap();
    let original = *app.world().get::<Transform>(e).unwrap();
    let mut steps = vec![];
    for _ in 0..34 {
        app.update();
        let w = app.world();
        assert_eq!(*w.get::<Transform>(e).unwrap(), original);
        let pelvis = w.get::<BodyRig>(e).unwrap().pelvis;
        let pos = w.get::<GlobalTransform>(pelvis).unwrap().translation();
        steps.push(pos.xz().distance(place.at));
    }
    // On the first frame the ordinary idle can still have its weight
    // on either foot. The root stays exactly on the reservation above.
    assert!(steps[0] < SHIFT_PELVIS_X_M + 0.001 && *steps.last().unwrap() > 0.85);
    assert!(steps.windows(2).all(|s| (s[1] - s[0]).abs() < 0.14));
    contact(app.world(), e);
    let w = app.world();
    let engine = w.non_send::<LocalEngine>();
    assert!(still_at(engine, &id, &spot));
    assert_eq!(snapshot(engine), before);
    assert!(w.resource::<MovementInbox>().0.is_empty());
    let hit = w.resource::<ActorFocus>().actor.as_ref().unwrap();
    assert_eq!(hit.actor_id, id);
    assert!((hit.body_distance_m - original.translation.distance(at)).abs() < 0.001);
    // Keep the eye on this visible body. Moving just the origin of
    // the range test beyond each limit must still drop that action.
    for (range, in_talk) in [(4.05, true), (20.05, false)] {
        let w = app.world_mut();
        w.query_filtered::<&mut Transform, With<PlayerController>>()
            .single_mut(w)
            .unwrap()
            .translation = original.translation + Vec3::X * range;
        app.update();
        let focus = app.world().resource::<ActorFocus>();
        assert!(focus.item.as_ref().is_none_or(|hit| hit.actor_id != id));
        assert_eq!(
            focus.actor.as_ref().is_some_and(|hit| hit.actor_id == id),
            in_talk
        );
    }
    camera(&mut app, place, 3.35, 0.);
    app.update();
    let neighbours: Vec<_> = group
        .iter()
        .filter(|(other, _)| *other != id)
        .filter_map(|(other, _)| {
            let entity = root(&mut app, other);
            (phase(&app, entity) == 1.).then_some(entity)
        })
        .collect();
    handle
        .try_send(BridgeCommand::SpatialUpdate {
            position_m,
            spatial_seq: 1,
            facing_yaw: place.wall.out.x.atan2(place.wall.out.y),
        })
        .unwrap();
    // Send ordinary attention samples and an untargeted line, as Enter does.
    for tick in 1..=42 {
        if tick <= 20 {
            let focus = &app.world().resource::<ActorFocus>().actor;
            handle
                .try_send(BridgeCommand::PlayerAttention {
                    actor_id: focus.as_ref().map(|h| h.actor_id.clone()),
                })
                .unwrap();
        }
        if tick == 21 {
            handle
                .try_send(BridgeCommand::PlayerSay {
                    request_id: "wall-rest-6".into(),
                    text: "Good afternoon.".into(),
                    position_m,
                    spatial_seq: 2,
                })
                .unwrap();
        }
        app.world_mut()
            .non_send_mut::<LocalEngine>()
            .pump(tick as f64 / 20.);
        receive(&mut app, &events, &handle);
        app.update();
        if tick == 20 {
            assert_eq!(phase(&app, e), 1.);
        }
        if tick == 27 {
            assert!((0.05..0.95).contains(&phase(&app, e)));
        }
    }
    let w = app.world();
    let engine = w.non_send::<LocalEngine>();
    let listener = &engine.world().unwrap().characters[&who];
    assert_eq!(
        listener.state.resident.as_ref().unwrap().phase,
        ResidentPhase::Interrupted
    );
    assert_eq!(
        model::vec3_from_sim(listener.position_m()),
        original.translation
    );
    assert_eq!(
        engine.round().unwrap().resident_reservations().owner(&spot),
        Some(&who)
    );
    assert_eq!(
        w.get::<Transform>(e).unwrap().translation,
        original.translation
    );
    released(w, e);
    assert!(neighbours.iter().all(|&other| phase(&app, other) == 1.));
}

#[test]
fn a_real_local_departure_pushes_off_turns_and_completes_the_reserved_walk() {
    let (handle, events, _guard, mut engine) = start(1_000);
    let original = yard(snapshot(&engine));
    let group = selected(&original);
    // Keep the entire opening world. Find the first admitted local move
    // among these idlers, retaining its first hot packet for the renderer.
    let (now, id, place, destination) = (1..=900)
        .find_map(|tick| {
            let now = tick as f64 / 5.;
            engine.pump(now);
            for (id, place) in &group {
                let who = sim::ActorId::from_raw(&id.0);
                let walker = &engine.world().unwrap().characters[&who];
                let r = walker.state.resident.as_ref().unwrap();
                if r.phase == ResidentPhase::MovingLocally && walker.is_walking() {
                    assert!(r.optional_walk);
                    return Some((now, id.clone(), *place, r.destination_spot.clone().unwrap()));
                }
            }
            while let Some(event) = events.try_recv() {
                if let BridgeEvent::Disconnected(reason) = event {
                    panic!("{reason}");
                }
            }
            None
        })
        .expect("no resident changed places during the first dwell");
    let who = sim::ActorId::from_raw(&id.0);
    let mut app = stage(original);
    let e = root(&mut app, &id);
    camera(&mut app, place, 3.35, 0.);
    advance(&mut app, 34);
    assert_eq!(phase(&app, e), 1.);
    let hip = app.world().get::<BodyRig>(e).unwrap().pelvis;
    let mut old = app
        .world()
        .get::<GlobalTransform>(hip)
        .unwrap()
        .translation();
    app.insert_non_send(engine);
    let (mut transition, mut stride, mut arrived) = (false, false, false);
    for frame in 0..=300 {
        if frame > 0 {
            app.world_mut()
                .non_send_mut::<LocalEngine>()
                .pump(now + frame as f64 / 20.);
        }
        receive(&mut app, &events, &handle);
        app.update();
        let w = app.world();
        let engine = w.non_send::<LocalEngine>();
        let walker = &engine.world().unwrap().characters[&who];
        let actual = model::vec3_from_sim(walker.position_m());
        let status = walker.state.resident.as_ref().unwrap();
        let p = w.get::<GlobalTransform>(hip).unwrap().translation();
        assert!(
            p.distance(old) < 0.35,
            "{id:?} frame {frame}: {old:?} to {p:?}"
        );
        old = p;
        transition |= (0.05..0.95).contains(&phase(&app, e));
        if walker.speed() >= SETTLED_SPEED_MPS && frame > 14 {
            released(w, e);
            let sample = w.resource::<MovementInbox>().0[&id];
            assert!(sample.position.distance(actual) < 0.01);
            assert!(w.get::<Transform>(e).unwrap().translation.distance(actual) < 0.24);
            stride |= w.get::<BodyPoseState>(e).unwrap().walk_blend > 0.5;
        }
        if status.phase == ResidentPhase::Lingering && status.spot.as_ref() == Some(&destination) {
            assert_eq!(
                engine
                    .round()
                    .unwrap()
                    .resident_reservations()
                    .owner(&destination),
                Some(&who)
            );
            assert!(actual.xz().distance(place.at) > 0.8);
            assert!(
                engine
                    .navigation()
                    .unwrap()
                    .resident_places()
                    .spot(&destination)
                    .unwrap()
                    .contains(walker.position_m())
            );
            eprintln!("{id:?} walked at {now:.2}s to {destination} in {frame} frames");
            arrived = true;
            break;
        }
    }
    assert!(transition && stride && arrived);
}
