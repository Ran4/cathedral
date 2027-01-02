//! What a pot does between the table and the mouth, and that the hand goes with it.

use std::time::Duration;

use bevy::{mesh::VertexAttributeValues, time::TimeUpdateStrategy};
use cathedral_sim::evening::{
    EveningView,
    drinks::{self, Drink, Pot},
};

use super::*;
use crate::{
    controller::EYE_OFFSET,
    ground::{City, Ground},
};

const FRAME: f32 = 1.0 / 60.0;
/// The camera of the game sees so far up and down, and nothing that is nearer than this.
const HALF_VIEW: f32 = 35.0;
const NEAR_M: f32 = 0.05;

fn pot(left: u8, at: Option<Number>, sips: u32, toasts: u32) -> Pot {
    Pot { drink: Drink::Ale, left, at, sips, toasts }
}

fn corners(mesh: &Mesh) -> Vec<Vec3> {
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => at.iter().map(|at| Vec3::from(*at)).collect(),
        _ => panic!("a mesh without corners"),
    }
}

/// All the poses between the table or the hand and the mouth, and out to somebody.
fn on_the_way(mut each: impl FnMut(&Pull)) {
    for toast in [false, true] {
        let mut pull = Pull::default();
        pull.step(&pot(6, None, 0, 0), FRAME);
        for _ in 0..400 {
            pull.step(&pot(5, None, 1, u32::from(toast)), FRAME);
            each(&pull);
        }
        assert!(!pull.is_on(), "{pull:?}");
    }
}

#[test]
fn a_hand_takes_the_pot_drinks_and_puts_it_down() {
    let mut most = [0.0_f32; 4];
    let mut order = Vec::new();
    let mut last = 6.0;
    on_the_way(|pull| {
        for (most, now) in most.iter_mut().zip([pull.grasp, pull.up, pull.tip, pull.out]) {
            *most = most.max(now);
        }
        // Nothing goes up that nobody has in the hand, and nothing is poured out on the way.
        assert!(pull.up.max(pull.out) <= 0.0 || pull.grasp >= 1.0, "{pull:?}");
        assert!(pull.tip <= 0.0 || pull.up > 0.35, "{pull:?}");
        if pull.out >= 1.0 && order.last() != Some(&"out") {
            order.push("out");
        }
        if pull.up >= 1.0 && order.last() != Some(&"up") {
            order.push("up");
        }
        if pull.tip < 1.0 && pull.up > 0.0 && pull.full > 5.0 {
            assert!(pull.full > 5.9, "it sinks before it is drunk from: {pull:?}");
        }
        last = pull.full;
    });
    assert_eq!(most, [1.0; 4]);
    assert_eq!(order, ["up", "out", "up"]);
    assert_eq!(last, 5.0);
}

#[test]
fn what_was_drunk_before_one_came_is_not_drunk_again() {
    let mut pull = Pull::default();
    for _ in 0..30 {
        pull.step(&pot(2, None, 4, 1), FRAME);
        assert!(!pull.is_on());
    }
    assert_eq!(pull.full, 2.0);
    // A new one is full at once, and a city from before has fewer pulls behind it.
    pull.step(&pot(6, None, 0, 0), FRAME);
    assert_eq!((pull.full, pull.is_on()), (6.0, false));
    // Two in one picture are two pulls, and more than two are no more than that.
    pull.step(&pot(1, None, 5, 0), FRAME);
    let mut pulls = 0;
    let mut tipped = false;
    for _ in 0..900 {
        pull.step(&pot(1, None, 5, 0), FRAME);
        pulls += u32::from(pull.tip >= 1.0 && !tipped);
        tipped = pull.tip >= 1.0;
    }
    assert!(!pull.is_on() && pulls == 1, "{pulls}");
    assert_eq!(pull.full, 1.0);
}

#[test]
fn every_seat_at_a_table_has_a_place_for_a_pot() {
    let mut at_a_table = 0;
    for (k, (number, foot)) in ON_THE_TABLE.iter().enumerate() {
        let spot = seats::seat(*number);
        let sits = spot.seat.expect("one sits there").at.as_vec3();
        let foot = Vec3::from(*foot);
        let off = (foot - sits).with_y(0.0);
        assert!(off.length() > 0.25 && off.length() < 0.75, "{number}: {off}");
        let way = Quat::from_rotation_y(spot.yaw() as f32) * Vec3::NEG_Z;
        assert!(off.normalize().dot(way) > 0.5, "{number} has it behind them");
        for (other, there) in &ON_THE_TABLE[k + 1..] {
            let apart = (foot - Vec3::from(*there)).with_y(0.0).length();
            assert!(apart > 0.14, "{number} and {other}: {apart}");
        }
        let place = on_the_table(*number).unwrap();
        let handle = place.rotation * Vec3::X;
        let right = Quat::from_rotation_y(spot.yaw() as f32) * Vec3::X;
        assert!(handle.dot(right) > 0.8, "{number}: {handle}");
        at_a_table += 1;
    }
    assert_eq!(at_a_table, 32);
}

/// It lies level in a pot that leans, and neither comes out through the wall nor stands over the rim.
#[test]
fn a_drink_stays_in_its_pot() {
    for full in [0.1, 1.0, 2.5, 4.0, 5.0, 6.0] {
        for share in [0.0, 0.3, 0.6, 1.0] {
            let lean = Quat::from_rotation_x(shape::tipped(full) * share);
            let top = shape::lies(full, lean.inverse() * Vec3::Y);
            let normal = lean * top.rotation * Vec3::Y;
            let steep = (lean * Vec3::Y).y;
            if steep > 0.3 {
                assert!(normal.y > 0.995, "{full} at {share}: {normal}");
            }
            for k in 0..32 {
                let (sin, cos) = (k as f32 * std::f32::consts::TAU / 32.0).sin_cos();
                let edge = top.transform_point(Vec3::new(sin, 0.0, cos));
                assert!(edge.y < HIGH + 0.012, "{full} at {share}: {edge} is over the rim");
                let out = edge.with_y(0.0).length() - shape::within(edge.y.clamp(0.013, 0.1299));
                // The wall is 3 to 6 mm thick.
                let over = edge.y > HIGH - 0.006;
                assert!(out < 0.0035 || over, "{full} at {share}: {edge} is {out} through the wall");
            }
        }
    }
}

/// The hand goes with the handle from the moment it has it, and the pot is where one sees it.
#[test]
fn the_hand_keeps_the_handle_and_the_pot_is_in_sight() {
    let hand_mesh = corners(&hands::mirrored(lantern::rig::hand_mesh()));
    let stands = Transform::from_xyz(0.16, -0.42, -0.52).with_rotation(Quat::from_rotation_y(-ASIDE));
    for (table, held) in [(None, 1.0), (Some(stands), 0.0)] {
        on_the_way(|pull| {
            for pitch in [-0.9_f32, -0.3, 0.0, 0.4] {
                let posed = posed(pull, table, held, pitch, pull.full, Vec3::ZERO);
                let at_all = table.is_none() || pull.grasp > 0.0;
                assert_eq!(posed.arm.is_some(), at_all);
                let Some([hand, sleeve]) = posed.arm else {
                    return;
                };
                if table.is_none() || pull.grasp >= 1.0 {
                    // Fingers on both sides of the bar, and none of them in it.
                    let into = posed.pot.to_matrix().inverse() * hand.to_matrix();
                    let mut round = [0; 4];
                    for corner in &hand_mesh {
                        let p = into.transform_point3(*corner) - GRIP;
                        if p.y.abs() < 0.035 && p.xz().length() < 0.035 {
                            round[usize::from(p.x > 0.0) * 2 + usize::from(p.z > 0.0)] += 1;
                        }
                    }
                    assert!(round.iter().filter(|n| **n > 0).count() >= 3, "{round:?}");
                }
                assert!(sleeve.translation.distance(hand.translation) < 1e-4);
                // Nothing of the pot is nearer than the camera sees, but at the lips.
                let rim = posed.pot.transform_point(Vec3::Y * HIGH);
                let ahead = -(Quat::from_rotation_x(-pitch) * rim).z * posed.near;
                assert!(ahead > NEAR_M * if pull.up > 0.5 { 0.9 } else { 2.0 }, "{pull:?} at {pitch}: {ahead}");
                if pull.up >= 1.0 {
                    let lips = Quat::from_rotation_x(pitch) * Vec3::new(0.0, -0.088, -0.066);
                    let edge = posed.pot.rotation * Quat::from_rotation_y(0.30) * Vec3::new(0.0, HIGH, MOUTH_M);
                    assert!((posed.pot.translation + edge).distance(lips) < 0.002);
                }
                if table.is_none() && !pull.is_on() && pitch.abs() < 0.5 {
                    let seen = Quat::from_rotation_x(-pitch) * posed.pot.transform_point(Vec3::Y * 0.12);
                    let low = (seen.y / -seen.z).atan().to_degrees();
                    assert!(low.abs() < HALF_VIEW, "{pitch}: {low}");
                }
            }
        });
    }
}

/// Nothing jumps from one frame to the next.
#[test]
fn a_pot_goes_its_way_without_a_jump() {
    let stands = Transform::from_xyz(0.16, -0.42, -0.52).with_rotation(Quat::from_rotation_y(-ASIDE));
    for (table, held) in [(None, 1.0), (Some(stands), 0.0)] {
        let mut last: Option<Posed> = None;
        on_the_way(|pull| {
            let now = posed(pull, table, held, -0.2, pull.full, Vec3::ZERO);
            if let Some(last) = last.replace(now).filter(|_| pull.is_on()) {
                let step = now.pot.translation.distance(last.pot.translation);
                let turn = now.pot.rotation.angle_between(last.pot.rotation);
                assert!(step < 0.03 && turn < 0.12, "{pull:?}: {step} m and {turn}");
                assert!((now.near - last.near).abs() < 0.05);
            }
        });
    }
}

// ------------------------------------------------------------------------------ in the game

fn taproom(city: City) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)))
        .insert_resource(Ground::of(city))
        .init_resource::<PlayerEvening>()
        .init_resource::<MapState>()
        .init_resource::<AllRound>();
    build(&mut app);
    let spot = seats::seat(0);
    let mut at = spot.at.as_vec3();
    at.y = app.world().resource::<Ground>().over(at).y;
    let body = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(spot.yaw() as f32));
    let body = app.world_mut().spawn((PlayerController::default(), body)).id();
    app.world_mut().spawn((PlayerCamera, Transform::from_xyz(0.0, EYE_OFFSET, 0.0), ChildOf(body)));
    app.update();
    app
}

fn has(app: &mut App, mug: Option<Pot>) {
    let view = EveningView { drinks: drinks::View { mug, ..default() }, ..default() };
    app.world_mut().resource_mut::<PlayerEvening>().take(view);
}

/// The pot, what is in it, the hand and the sleeve, as far as they are to be seen.
fn seen(app: &App) -> [Option<GlobalTransform>; 4] {
    let mine = app.world().resource::<Mine>();
    [mine.pot, mine.drink, mine.hand, mine.sleeve].map(|part| {
        let hidden = app.world().get::<Visibility>(part) == Some(&Visibility::Hidden);
        (!hidden).then(|| *app.world().get::<GlobalTransform>(part).unwrap())
    })
}

fn run(app: &mut App, seconds: f32) {
    for _ in 0..(seconds / FRAME).round() as usize {
        app.update();
    }
}

#[test]
fn the_pot_stands_on_the_table_and_is_drunk_from_with_the_right_hand() {
    for city in [City::Level, City::Terraces] {
        let mut app = taproom(city);
        assert!(seen(&app).iter().all(Option::is_none));
        has(&mut app, Some(pot(6, Some(0), 0, 0)));
        run(&mut app, 0.5);
        let table = on_the_table(0).unwrap();
        let on = app.world().resource::<Ground>().over(table.translation);
        let [Some(stands), Some(_), None, None] = seen(&app) else {
            panic!("{city:?}: {:?}", seen(&app));
        };
        assert!(stands.translation().distance(on) < 1e-3, "{city:?}: {}", stands.translation());
        assert!((stands.to_scale_rotation_translation().0 - Vec3::ONE).length() < 1e-3);

        has(&mut app, Some(pot(5, Some(0), 1, 0)));
        run(&mut app, 1.6);
        assert!(seen(&app).iter().all(Option::is_some), "{city:?}");
        run(&mut app, 4.0);
        let [Some(again), Some(_), None, None] = seen(&app) else {
            panic!("{city:?}: {:?}", seen(&app));
        };
        assert!(again.translation().distance(on) < 1e-3);

        // Up from the table one has it in the hand, and the map wants that hand.
        has(&mut app, Some(pot(5, None, 1, 0)));
        run(&mut app, 1.0);
        assert!(seen(&app).iter().all(Option::is_some));
        app.world_mut().resource_mut::<MapState>().open = true;
        run(&mut app, 1.0);
        assert!(seen(&app).iter().all(Option::is_none));
        app.world_mut().resource_mut::<MapState>().open = false;
        run(&mut app, 1.0);
        assert!(seen(&app).iter().all(Option::is_some));
        // An empty one has nothing in it, and one that was taken away is gone.
        has(&mut app, Some(pot(0, None, 1, 0)));
        run(&mut app, 6.0);
        assert!(matches!(seen(&app), [Some(_), None, Some(_), Some(_)]));
        has(&mut app, None);
        run(&mut app, 0.1);
        assert!(seen(&app).iter().all(Option::is_none));
    }
}

/// All the evening has 15 meshes for what is drunk, and more than eight never sit with the player.
#[test]
fn the_pots_are_few_and_small() {
    let app = taproom(City::Level);
    let ware = app.world().resource::<Ware>();
    let meshes = app.world().resource::<Assets<Mesh>>();
    let size = |mesh: &Handle<Mesh>| meshes.get(mesh).unwrap().indices().unwrap().len() / 3;
    assert!(size(&ware.pot) < 2_800, "{}", size(&ware.pot));
    for drink in Drink::ALL {
        for full in [0.0, 1.0, 3.0, 6.0] {
            assert!(size(ware.with(drink, full)) < 3_200);
        }
        let of = |full| ware.with(drink, full).id();
        assert!(of(0.0) == ware.pot.id() && of(6.0) != of(3.0) && of(3.0) != of(1.0));
    }
    assert!(size(ware.board(9)) < 30_000, "{}", size(ware.board(9)));
    // Nobody makes them a twin with another light.
    let glaze = app.world().resource::<Assets<StandardMaterial>>().get(&ware.glaze).unwrap();
    assert!(glaze.emissive != LinearRgba::BLACK && glaze.emissive_texture.is_some());
    let mine = app.world().resource::<Mine>();
    let mine = [mine.pot, mine.drink, mine.hand, mine.sleeve];
    // The player has one of the places themselves.
    let most = seats::PLACES.iter().map(|place| place.end - place.first - 1).max().unwrap();
    assert!(mine.len() + most.max(drinks::AT_A_TABLE) + 1 <= 15, "{most} at one table");
    assert!(most < shape::ON_A_BOARD);
}
