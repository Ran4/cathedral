//! Bellday, 07:00. Follow the city's own routes to the Lanthorn with the
//! case, stalls, needs and all nine well keepers present. No actor edits.
use super::*;
use cathedral_sim::{WALK_SPEED_MPS, WALK_Y, gait::Limp};

fn opening() -> EngineConfig {
    let mut config = config_with_case(Office::Dayspring);
    config.clock = WorldClock::new(3600., Office::Dayspring, 7, 0.05);
    config.weather.seed = 7553;
    config.weather.mode = WeatherMode::Forced(WeatherKind::Clear);
    config
}

#[test]
fn street_speed_distance_and_stride_agree_before_and_after_an_old_save() {
    let mut city = City::build(opening(), &assets().seed, Vec3::new(0., WALK_Y, 95.));
    let round = city.engine.round();
    assert_eq!(
        (city.engine.world().characters.len(), round.enrolled()),
        (520, 514)
    );
    assert_eq!(round.sources()[0].name, "Ford Well");
    assert_eq!(
        round
            .sources()
            .iter()
            .map(|s| s.keeper.as_ref().unwrap().as_str())
            .collect::<Vec<_>>(),
        [
            "p002k", "p0085", "p008a", "p006n", "p002b", "p006f", "p002c", "p0035", "p0066"
        ]
    );

    // Include another carpenter, Ansel Pell, on the ordinary clock.
    let people = [
        ("c6pkl", Some(Limp::Roll)),
        ("p002d", Some(Limp::StraightRight)),
        ("eatan", Some(Limp::Stick)),
        ("p002e", None),
    ];
    let mut last = people.map(|(id, _)| (city.position_of(id), 0.0_f64));
    let mut counts = [0; 4];
    let mut extremes = [(f64::MAX, 0.0_f64); 4];
    for tick in 0..300 {
        if tick == 160 {
            // Older checkpoints have neither visual age nor gait. Use
            // the stored lore and preserve the distance already walked.
            let mut saved = serde_json::to_value(city.engine.checkpoint(city.now)).unwrap();
            let mut removed = 0;
            for person in saved["state"]["world"]["characters"]
                .as_object_mut()
                .unwrap()
                .values_mut()
            {
                let look = person["sheet"]["appearance"].as_object_mut().unwrap();
                removed += usize::from(look.remove("limp").is_some());
                look.remove("face_age");
            }
            assert_eq!(removed, 11);
            let restored = City::restore_under(
                serde_json::from_value(saved).unwrap(),
                city.spatial_seq,
                opening(),
            )
            .unwrap();
            let player = ActorId::from_raw(PLAYER);
            assert_eq!(
                restored.engine.world().public_snapshot(&player),
                city.engine.world().public_snapshot(&player)
            );
            city = restored;
        }
        for msg in city.step(Vec::new()) {
            let EngineMessage::Movement { moved } = msg else {
                continue;
            };
            for sample in moved {
                let Some(i) = people
                    .iter()
                    .position(|(id, _)| *id == sample.actor_id.as_str())
                else {
                    continue;
                };
                let (name, gait) = people[i];
                let (point, phase) = last[i];
                let next = f64::from(sample.gait_phase);
                last[i] = (sample.position_m, next);
                if next <= phase {
                    continue; // a turn in place or a fresh route
                }
                let delta = sample.position_m - point;
                let distance = delta.x.hypot(delta.z);
                let speed = f64::from(sample.speed);
                assert!((distance - speed * STEP).abs() < 1e-5, "{name} at {tick}");
                assert!(
                    (next - phase - 0.67 * distance).abs() < 1e-5,
                    "{name} at {tick}"
                );
                let pace = gait.map_or(WALK_SPEED_MPS, |walk| walk.pace(phase));
                assert!(speed <= pace + 1e-4);
                if speed < pace - 1e-4 {
                    continue; // snapped to a short final waypoint
                }
                if let Some(walk) = gait {
                    let travelled =
                        (walk.cycles(next) - walk.cycles(phase)) * f64::from(walk.stride_m());
                    assert!((travelled - distance).abs() < 1e-5);
                }
                counts[i] += 1;
                let (lo, hi) = &mut extremes[i];
                *lo = (*lo).min(speed);
                *hi = (*hi).max(speed);
            }
        }
    }
    for (i, (name, gait)) in people.into_iter().enumerate() {
        let (lo, hi) = extremes[i];
        assert!(counts[i] >= 40, "{name}: only {} full steps", counts[i]);
        if gait.is_some() {
            assert!(
                lo > 0.6 && hi - lo > 0.10 && hi < WALK_SPEED_MPS,
                "{name} {lo}..{hi}"
            );
        } else {
            assert_eq!(
                (lo as f32, hi as f32),
                (WALK_SPEED_MPS as f32, WALK_SPEED_MPS as f32)
            );
        }
    }
}
