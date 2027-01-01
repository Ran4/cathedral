//! Overlap of two pose layers on the same rig. These are rendering tests.
//! The seated and limps checkpoints own actual routes, departure times and
//! saves. Here each worker independently receives a first step during a rise.

use super::*;
use crate::smart_actors::WorldClockState;
use cathedral_sim::{Office, WorldClock, gait::Limp};

// MovementInbox uses the sim's distance accumulator, before the rig
// converts it to the length of this particular worker's stride.
const PHASE_PER_METRE: f64 = 0.67;
const LAST_STEP: i32 = 36;

#[test]
fn crake_steps_off_the_stool_on_the_raised_tracing_floor() {
    rise(Work::Stone, Limp::Sweep, 0);
}

#[test]
fn quern_releases_the_extended_left_leg_into_the_first_dragging_step() {
    rise(Work::Oven, Limp::Drag, 1);
}

#[test]
fn hawser_takes_the_first_step_on_the_same_wooden_shin() {
    rise(Work::Oakum, Limp::Peg, 2);
}

#[test]
fn pike_leaves_the_badge_stall_with_his_hip_hitch_and_no_stick() {
    rise(Work::Badges, Limp::HipHitch, 3);
}

// Keep the normal day length and the real change of light. Tick zero is
// Lamplight on day 2. A few polls of delay exercise different hand-offs
// without requiring any two workers to leave together in the simulation.
fn clock(tick: i32) -> WorldClockState {
    let day = WorldClock::new(3600., Office::Dayspring, 2, 0.05);
    let bell = Office::Lamplight.start_fraction() - Office::Dayspring.start_fraction();
    let now = bell * day.seconds_per_day() + f64::from(tick) * sim::MOVEMENT_TICK_SECONDS;
    let at = day.at(now);
    WorldClockState {
        present: true,
        day: at.day,
        fraction: at.fraction,
        office: at.office,
        weekday: at.weekday,
        brightness: day.brightness(now),
        seconds_per_day: day.seconds_per_day(),
        scale: day.scale(),
    }
}

// The two contacts in world space. A peg ends at the shin, even while
// the seated pose turns the empty right ankle along with the left boot.
fn contacts(w: &World, root: Entity) -> [Vec3; 2] {
    let seat = w.get::<Seat>(root).unwrap();
    let rig = w.get::<BodyRig>(root).unwrap();
    let at = |e| w.get::<GlobalTransform>(e).unwrap();
    [0, 1].map(|i| {
        if seat.job == Some(Work::Oakum) && i == 1 {
            return at(rig.right_shin).transform_point(Vec3::Y * (ANKLE_Y - FOOT_HEIGHT));
        }
        let foot = at(seat.feet[i]);
        let toe = foot.transform_point(vec3(0., -FOOT_HEIGHT, -0.15));
        let heel = foot.transform_point(vec3(0., -FOOT_HEIGHT, 0.05));
        assert!(
            (toe.y - heel.y).abs() < 0.002,
            "{:?} foot {i} tilted",
            seat.job
        );
        foot.transform_point(Vec3::NEG_Y * FOOT_HEIGHT)
    })
}

fn rise(job: Work, gait: Limp, delay: i32) {
    let (mut app, camera, snapshot) = models_at_work();
    let person = snapshot
        .actors
        .iter()
        .find(|a| a.id.0 == job.who())
        .unwrap();
    assert_eq!(person.appearance.limp, Some(gait));
    let root = actor(&mut app, job);
    let start = Vec3::from(person.position_m);
    let forward = Quat::from_rotation_y(person.facing_yaw) * Vec3::NEG_Z;
    let close = start + Vec3::Z * 3.;
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation = close;
    // Include the production position interpolator. The existing stationary
    // fixture already reconciles hands, prepares the seat and writes the pose.
    app.add_systems(
        Update,
        actors::drive_npc_bodies
            .after(hands::reconcile_hand_props)
            .before(prepare),
    );
    for tick in -24..0 {
        app.insert_resource(clock(tick));
        app.update();
    }
    let w = app.world();
    assert_eq!(w.resource::<WorldClockState>().office, Office::Waning);
    let seat = w.get::<Seat>(root).unwrap();
    assert_eq!(seat.weight(), 1.);
    let kit = seat.kit.as_ref().unwrap();
    let (stool, lap, tool) = (kit.stool, kit.lap, kit.tool);
    for part in [stool, lap, tool] {
        assert_eq!(w.get::<Visibility>(part), Some(&Visibility::Inherited));
    }
    let base = w.get::<GlobalTransform>(stool).unwrap().translation();
    let feet = seat.feet;
    let shin = w.get::<BodyRig>(root).unwrap().right_shin;
    // Only Cobb's shin draws anything of its own.
    let original = w.get::<Mesh3d>(shin).map(|mesh| mesh.0.id());
    let mut meshes = app.world_mut().query::<(Entity, &Mesh3d)>();
    let mut metres = 0_f64;
    let mut overlap = false;
    let mut released = false;
    let mut last: Option<[Vec3; 2]> = None;
    let mut planted = [false; 2];
    for tick in 0..=LAST_STEP {
        let time = clock(tick);
        assert_eq!(time.office, Office::Lamplight);
        app.insert_resource(time);
        if tick == 0 {
            // Only supply follow_round's input to the renderer. Let prepare
            // own progress, furniture, release and both ankle transforms.
            let w = app.world_mut();
            for mut seat in w.query::<&mut Seat>().iter_mut(w) {
                seat.at = None;
            }
        }
        if tick == 2 || released {
            let eye = if released {
                close
            } else {
                start + Vec3::Z * 61.
            };
            app.world_mut()
                .get_mut::<Transform>(camera)
                .unwrap()
                .translation = eye;
        }
        // The root sweep presents the preceding sample at a fresh tick.
        // Feed flat sim coordinates even on Crake's raised stone floor.
        let expected = start + forward * metres as f32;
        if tick >= delay {
            let speed = gait.pace(metres * PHASE_PER_METRE);
            metres += speed * sim::MOVEMENT_TICK_SECONDS;
            app.world_mut().resource_mut::<MovementInbox>().0.insert(
                person.id.clone(),
                MotionSample {
                    position: start + forward * metres as f32,
                    facing_yaw: person.facing_yaw,
                    speed: speed as f32,
                    gait_phase: (metres * PHASE_PER_METRE) as f32,
                    seq: tick as u64 + 1,
                    ..default()
                },
            );
        }
        app.update();
        let w = app.world();
        let seat = w.get::<Seat>(root).unwrap();
        let state = w.get::<BodyPoseState>(root).unwrap();
        let position = |e| w.get::<GlobalTransform>(e).unwrap().translation();
        let shown = |e| w.get::<Visibility>(e) == Some(&Visibility::Inherited);
        let body = position(root);
        assert!(
            body.xz().distance(expected.xz()) < 0.001,
            "{job:?} root at {tick}"
        );
        assert!(
            (body.y + GROUND_Y - base.y).abs() < 0.001,
            "{job:?} floor at {tick}"
        );
        assert_eq!(seat.feet, feet);
        assert_eq!(state.limp.as_ref().map(|walk| walk.gait), Some(gait));
        assert!(!state.uses_stick() && !state.idle_arms.active());
        assert_eq!(shown(stool), seat.active());
        assert_eq!(shown(tool), shown(lap));
        if tick == 0 {
            assert!(shown(tool), "{job:?} lost the tool before lifting off");
        }
        if gait == Limp::Peg {
            let mut legs = meshes
                .iter(w)
                .filter_map(|(e, m)| (Some(m.0.id()) == original).then_some(e));
            assert_eq!(legs.next(), Some(shin), "lost the peg at {tick}");
            assert!(legs.next().is_none(), "second peg at {tick}");
            assert_eq!(w.get::<BodyRig>(root).unwrap().right_shin, shin);
            assert!(
                !figures::worn(w, root)
                    .iter()
                    .any(|w| w.0 == figures::Piece::RightShin)
            );
        }
        if seat.active() {
            assert!(!released, "{job:?} sat down again at {tick}");
            assert!(
                position(stool).distance(base) < 0.002,
                "{job:?} carried the stool"
            );
            // While the stool has weight the final ankle rotations belong
            // to the seated pose. A second gait write would turn the boot
            // sideways or roll it with the pelvis, even on the last frame.
            for foot in feet {
                let ankle = w.get::<Transform>(foot).unwrap().rotation;
                assert!(
                    (ankle * Vec3::X).distance(Vec3::X) < 0.001,
                    "{job:?} ankle at {tick}"
                );
            }
            if shown(tool) {
                let rig = w.get::<BodyRig>(root).unwrap();
                for (hand, grip) in [
                    (rig.left_hand, seat.stroke.left),
                    (rig.right_hand, seat.stroke.right),
                ] {
                    let actual = point(w, lap, hand, Vec3::Y * hands::PROP_IN_HAND_Y);
                    assert!(actual.distance(grip) < 0.003, "{job:?} lost grip at {tick}");
                }
            } else if seat.weight() >= 0.5 && body.xz().distance(start.xz()) > 0.02 {
                assert!(state.walk_blend > 0.);
                for sole in contacts(w, root) {
                    assert!(
                        (sole.y - base.y).abs() < 0.002,
                        "{job:?} lost support at {tick}"
                    );
                }
                overlap = true;
            }
            continue;
        }
        assert!(!shown(tool));
        if !released {
            assert!(overlap && tick <= 12, "{job:?} release at {tick}");
            // This frame must get its gait even when distant animation
            // normally skips alternate frames. A late ankle reset tips a toe.
            assert_eq!(state.tier, PoseTier::B);
            assert_eq!(state.last_eval, w.resource::<Time>().elapsed_secs_f64());
            assert_eq!(state.walk_blend, 1.);
            println!(
                "{} {gait:?} at tick {tick}, first free step {:.3} m from the seat",
                job.who(),
                body.xz().distance(start.xz())
            );
            released = true;
        } else if state.tier != PoseTier::A {
            last = None;
            continue;
        }
        let soles = contacts(w, root);
        let down = |p: Vec3| (p.y - base.y).abs() < 0.002;
        assert!(
            soles.into_iter().any(down),
            "{job:?} no support after release at {tick}"
        );
        if let Some(previous) = last {
            for (i, foot) in soles.into_iter().enumerate() {
                if down(previous[i]) && down(foot) && foot.distance(previous[i]) < 0.002 {
                    planted[i] = true;
                }
            }
        }
        last = Some(soles);
    }
    assert!(
        released && planted == [true, true],
        "{job:?} first contacts {planted:?}"
    );

    // At the next stop the workday is over. No second stool, no lingering
    // foot rotation and both arms available for the ordinary standing pose.
    let mut inbox = app.world_mut().resource_mut::<MovementInbox>();
    let sample = inbox.0.get_mut(&person.id).unwrap();
    sample.seq += 1;
    sample.speed = 0.;
    sample.gait_phase = 0.;
    for tick in LAST_STEP + 1..=LAST_STEP + 20 {
        app.insert_resource(clock(tick));
        app.update();
    }
    let w = app.world();
    let state = w.get::<BodyPoseState>(root).unwrap();
    assert_eq!(state.walk_blend, 0.);
    assert!(state.idle_arms.active());
    assert!(!w.get::<Seat>(root).unwrap().active());
    for foot in feet {
        assert_eq!(w.get::<Transform>(foot).unwrap().rotation, Quat::IDENTITY);
    }
}
