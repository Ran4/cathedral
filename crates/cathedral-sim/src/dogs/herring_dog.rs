//! Pack movement uses the shipped streets and the dogs' own starting places.
//! The inventory tests need no movement, rounds or scheduled actors.

use super::*;
use crate::{StockSpec, WorldSeed, WorldTime, apply_action, build_world};
use serde_json::json;
use std::sync::OnceLock;

const DT: f64 = crate::MOVEMENT_TICK_SECONDS;

fn nav() -> &'static NavData {
    static NAV: OnceLock<NavData> = OnceLock::new();
    NAV.get_or_init(|| {
        NavData::from_parts(
            include_str!("../../../../assets/world/navigation.json"),
            include_bytes!("../../../../assets/world/navigation.bin"),
        )
        .unwrap()
        .with_rooms(crate::rooms::ROOMS_JSON)
        .unwrap()
    })
}

fn dog(name: &str) -> Dog {
    seed_pack(nav())
        .into_iter()
        .find(|d| d.name == name)
        .unwrap()
}

fn tick(dog: &mut Dog, at: Option<Vec3>) -> bool {
    step_with_carrier(std::slice::from_mut(dog), DT, nav(), at)
}

#[test]
fn only_the_carriers_own_kinds_count_until_the_last_portion_changes_hands() {
    let seed =
        WorldSeed::from_json_str(include_str!("../../tests/fixtures/demo_seed.json")).unwrap();
    let mut world = build_world(&seed, Default::default());
    let player = ActorId::from_raw("player");
    let other = ActorId::from_raw("sv3n1"); // Already carries a herring.
    let at = world.characters[&other].position_m() + Vec3::X;
    world.characters.get_mut(&player).unwrap().state.position_m = at;
    world.current_time = Some(WorldTime::at_office(5, Office::HighWick));
    let stock = |kind: &str| StockSpec {
        kind: kind.into(),
        metadata: Default::default(),
        quantity: 2,
    };
    let mut lookalike = stock("loaf");
    lookalike
        .metadata
        .insert("display".into(), "smoked eel".into());
    world.add_stock(&player, &lookalike, "lookalike").unwrap();
    assert_eq!(food_carrier(&world, &player), None);
    assert_eq!(food_carrier(&world, &other), None);
    for kind in ["herring", "smoked_eel", "pie", "meat"] {
        let mut line = stock(kind);
        if kind == "meat" {
            line.metadata.insert("cure".into(), "salted".into());
        }
        let item = world.add_stock(&player, &line, kind).unwrap();
        assert_eq!(food_carrier(&world, &player), Some(at), "{kind}");
        apply_action(&mut world, &player, "eat", &json!({"item_id": item})).unwrap();
        assert_eq!(world.items[&item].quantity, 1);
        apply_action(
            &mut world,
            &player,
            "offer_item",
            &json!({"item_id": item, "target": other}),
        )
        .unwrap();
        assert_eq!(food_carrier(&world, &player), Some(at), "still held");
        apply_action(
            &mut world,
            &other,
            "accept_offered_item",
            &json!({"item_id": item}),
        )
        .unwrap();
        assert_eq!(food_carrier(&world, &player), None, "handed over {kind}");
    }

    world.add_stock(&player, &stock("pie"), "supper").unwrap();
    for office in Office::ALL {
        world.current_time = Some(WorldTime::at_office(5, office));
        assert_eq!(
            food_carrier(&world, &player).is_some(),
            matches!(
                office,
                Office::Dayspring | Office::HighWick | Office::Waning
            )
        );
    }
    world.current_time = Some(WorldTime::at_office(5, Office::Dayspring));
    world.characters.get_mut(&player).unwrap().state.presence = crate::Presence::BeyondTheWalls;
    assert_eq!(food_carrier(&world, &player), None);
    let state = &mut world.characters.get_mut(&player).unwrap().state;
    state.presence = crate::Presence::InCity;
    state.position_m.y += 3.0;
    assert_eq!(food_carrier(&world, &player), None);
}

#[test]
fn only_pip_and_bracken_break_their_drift_and_only_inside_six_metres() {
    for mut d in seed_pack(nav()) {
        let market = matches!(d.name.as_str(), "Pip" | "Bracken");
        let mut normal = d.clone();
        let far = d.base + Vec3::X * 6.001;
        tick(&mut normal, None);
        tick(&mut d, Some(far));
        assert_eq!(d, normal);
        let near = d.base + Vec3::X * 6.0;
        tick(&mut normal, None);
        let changed = tick(&mut d, Some(near));
        if market {
            assert!(changed);
            assert_eq!(d.food, Some(FoodFocus::Notice));
            assert_eq!(d.position_m, d.base);
            for _ in 0..120 {
                tick(&mut d, Some(near));
            }
            assert_eq!(d.food, Some(FoodFocus::Sit));
            assert!((d.position_m.distance(near) - SIT_M).abs() < 0.01);
        } else {
            for _ in 0..400 {
                let beside = d.position_m;
                tick(&mut d, Some(beside));
                tick(&mut normal, None);
            }
            assert_eq!(d, normal, "{} kept the same ordinary drift", d.name);
        }
    }
}

#[test]
fn pip_trails_each_walk_sits_late_and_watches_without_crossing_the_leash() {
    let mut pip = dog("Pip");
    let base = pip.base;
    // Towards the warehouse. On the other sides of the square the fish tables are in the way.
    let out = Vec3::new(-15.4, 0.0, -7.2).normalize();
    let lane = |metres: f64| base + out * metres;
    assert!(nav().segment_walkable_exact(base, lane(16.0)));
    // A hair within what he notices, and within his circle.
    let mut gone = 5.9;
    let mut trot = false;
    for stop in [5.9, 10., 13.9] {
        // The real player walks at 8 m/s. Many of these pauses begin with
        // the dog more than six metres behind an already noticed carrier.
        while gone < stop {
            gone = f64::min(gone + 8.0 * DT, stop);
            tick(&mut pip, Some(lane(gone)));
            assert!(pip.food.is_some());
        }
        let at = lane(gone);
        assert!(pip.position_m.distance(at) > SIT_M + 1.0);
        let mut sat = false;
        for _ in 0..140 {
            let (from, yaw, phase) = (pip.position_m, pip.facing_yaw, pip.gait_phase);
            let changed = tick(&mut pip, Some(at));
            let step = from.distance(pip.position_m);
            assert!((step - pip.speed * DT).abs() < 1e-8);
            assert!((pip.gait_phase - phase - step * DOG_GAIT_CADENCE).abs() < 1e-8);
            assert!(yaw_delta(pip.facing_yaw, yaw).abs() <= DOG_TURN_RAD_S * DT + 1e-8);
            assert!(pip.position_m.distance(at) >= SIT_M - 1e-8);
            assert!(pip.position_m.distance(base) <= pip.leash_m);
            trot |= pip.speed == DOG_TROT_MPS;
            if pip.view().food == Some(FoodFocus::Sit) {
                assert!(changed, "publish even a stationary sit");
                sat = true;
                break;
            }
        }
        assert!(sat && trot);
        assert_eq!(pip.speed, 0.0);
        assert!((pip.position_m.distance(at) - SIT_M).abs() < 0.01);
        let (sin, cos) = pip.facing_yaw.sin_cos();
        assert!(Vec3::new(-sin, 0.0, -cos).dot(out) > 0.999);
        assert!(!tick(&mut pip, Some(at)), "quiet hold");
    }
    let planted = pip.position_m;
    let outside = lane(15.0);
    for _ in 0..30 {
        tick(&mut pip, Some(outside));
        assert_eq!(pip.food, Some(FoodFocus::WatchAtEdge));
        assert_eq!(pip.position_m, planted);
    }
    for _ in 0..100 {
        tick(&mut pip, Some(outside));
    }
    assert_eq!(pip.food, None);
    assert!(pip.epoch > 0, "back to ordinary drift decisions");
    assert_ne!(pip.position_m, planted);
}

#[test]
fn a_real_drift_is_interrupted_and_a_long_gap_breaks_the_stare() {
    let mut pip = dog("Pip");
    // A side where one walks out of his sight over open ground, and not out of his circle.
    let open_side = |pip: &Dog| {
        let ways = (0..16).map(|k| (f64::from(k) * std::f64::consts::TAU / 16.0).sin_cos());
        let mut ways = ways.map(|(x, z)| Vec3::new(x, 0.0, z));
        ways.find(|way| {
            let far = pip.position_m + *way * (LOSE_SIGHT_M + 0.01);
            far.distance(pip.base) < pip.leash_m
                && nav().segment_walkable_exact(pip.position_m, far)
        })
    };
    let mut side = None;
    for _ in 0..4000 {
        tick(&mut pip, None);
        side = open_side(&pip).filter(|_| pip.is_moving());
        if side.is_some() {
            break;
        }
    }
    let side = side.expect("he comes by an open side");
    assert!(!pip.path.is_empty());
    let here = pip.position_m;
    let at = here + side * SIT_M;
    for _ in 0..9 {
        tick(&mut pip, Some(at));
        assert_eq!(pip.food, Some(FoodFocus::Notice));
        assert_eq!(pip.position_m, here);
        assert!(pip.path.is_empty());
    }
    for _ in 0..6 {
        tick(&mut pip, Some(at));
        assert_eq!(pip.food, Some(FoodFocus::Follow));
    }
    for _ in 0..48 {
        tick(&mut pip, Some(at));
    }
    assert_eq!(pip.food, Some(FoodFocus::Sit));
    assert!(
        !tick(&mut pip, Some(at + side.cross(Vec3::Y) * 0.6)),
        "head only"
    );
    let far = here + side * (LOSE_SIGHT_M + 0.01);
    assert!(tick(&mut pip, Some(far)));
    assert_eq!(pip.food, None);
    assert_eq!(pip.position_m, here);
}

#[test]
fn a_crowded_dog_leaves_room_and_never_chases_through_the_market_stall() {
    let mut pip = dog("Pip");
    let at = pip.base - Vec3::Z * 1.5;
    for _ in 0..160 {
        tick(&mut pip, Some(at));
    }
    assert_eq!(pip.food, Some(FoodFocus::Sit));
    assert!((pip.position_m.distance(at) - SIT_M).abs() < 0.01);
    let behind = Vec3::new(at.x, WALK_Y, -264.875);
    assert!(nav().is_walkable(behind.x, behind.z));
    assert!(pip.position_m.distance(behind) < LOSE_SIGHT_M);
    assert!(!nav().segment_walkable_exact(pip.position_m, behind));
    let here = pip.position_m;
    assert!(tick(&mut pip, Some(behind)));
    assert_eq!(pip.food, None);
    assert_eq!(pip.position_m, here);
}

#[test]
fn losing_the_food_discards_the_pursuit_and_old_saves_have_no_interest() {
    let mut pip = dog("Pip");
    let old = serde_json::to_value(&pip).unwrap();
    assert!(old.get("food").is_none());
    assert_eq!(serde_json::from_value::<Dog>(old).unwrap(), pip);
    let at = pip.base + Vec3::X * 6.0;
    for _ in 0..36 {
        tick(&mut pip, Some(at));
    }
    assert!(pip.is_moving());
    let mut restored: Dog = serde_json::from_value(serde_json::to_value(&pip).unwrap()).unwrap();
    assert_eq!(restored, pip);
    let here = pip.position_m;
    assert!(tick(&mut restored, None));
    assert_eq!(restored.food, None);
    assert_eq!(restored.speed, 0.0);
    assert_eq!(restored.position_m, here);
    assert!(restored.path.is_empty());
    assert!(!tick(&mut restored, None));
}
