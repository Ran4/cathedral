//! Those who sit at a table with a pot before them (`body/drinking.rs`).

use super::*;
use crate::{
    evening::{PlayerEvening, mug},
    smart_actors::{SmartActorSet, body::drinking},
};
use cathedral_sim::evening::drinks::{Drink, Pot, View};

/// Tobin on one seat after the other: the pot stands on the table, goes to his lips and back to where it
/// stood, and his arm goes after it.
#[test]
fn a_guest_drinks_from_the_pot_on_the_table() {
    let (mut app, camera, _) = models_at_work();
    app.init_resource::<PlayerEvening>()
        .configure_sets(PostUpdate, SmartActorSet::Present.before(TransformSystems::Propagate));
    let w = app.world_mut();
    let (mut meshes, mut materials, mut images) = default();
    let ware = mug::Ware::new(&mut meshes, &mut materials, &mut images);
    w.insert_resource(ware);
    drinking::install(&mut app);
    let w = app.world_mut();
    let mut people = w.query_filtered::<(Entity, &ActorId), With<ActorView>>();
    let guest = people.iter(w).find(|(_, id)| id.0 == "bt4hb").unwrap().0;
    show(&mut app, camera, guest, 3.0);
    let has = |app: &mut App, number, left, sips| {
        let pot = Pot { drink: Drink::Cider, left, at: Some(number), sips, toasts: 0 };
        let pots = vec![(sim::ActorId::from_raw("bt4hb"), pot)];
        app.world_mut().resource_mut::<PlayerEvening>().view.drinks = View { pots, ..default() };
    };
    // By the long table, in the corner, and at the dice table and the cask of the games room.
    let seats = [0, 4, 8, 12, 17, 23, 26, 31];
    for number in seats.into_iter().filter(|number| mug::on_the_table(*number).is_some()) {
        let spot = evening::seat(number);
        let w = app.world_mut();
        let feet = w.get::<BodyRig>(guest).unwrap().feet;
        let mut seat = Seat::guest(feet);
        seat.take(&spot);
        w.entity_mut(guest).insert(seat);
        let at = Transform::from_translation(spot.at.as_vec3())
            .with_rotation(Quat::from_rotation_y(spot.yaw() as f32));
        w.entity_mut(guest).insert(at);
        show(&mut app, camera, guest, 3.0);
        has(&mut app, number, 6, 0);
        frames(&mut app, 30);
        assert_eq!(app.world().get::<Seat>(guest).unwrap().progress, 1.0);
        let place = mug::on_the_table(number).unwrap();
        let pot = |app: &mut App| {
            let w = app.world_mut();
            let mut all = w.query::<(Entity, &Name)>();
            let pot = all.iter(w).find(|(_, name)| name.as_str() == "A pot of the Hungry Ox");
            *w.get::<GlobalTransform>(pot.unwrap().0).unwrap()
        };
        let off = pot(&mut app).translation().distance(place.translation);
        assert!(off < 0.002, "{number}: the pot is {off} m from its place");

        has(&mut app, number, 5, 1);
        let (mut nearest, mut reached) = (f32::MAX, f32::MAX);
        for _ in 0..120 {
            app.update();
            let there = pot(&mut app);
            let w = app.world();
            let rig = w.get::<BodyRig>(guest).unwrap();
            let lips = w.get::<GlobalTransform>(rig.head).unwrap();
            let lips = lips.transform_point(drinking::LIPS);
            let edge = Quat::from_rotation_y(0.25) * vec3(0.0, mug::HIGH, mug::MOUTH_M);
            nearest = nearest.min(there.transform_point(edge).distance(lips));
            let hand = w.get::<GlobalTransform>(rig.right_palm).unwrap();
            let grip = hand.transform_point(at_work::SHAFT).distance(there.transform_point(mug::GRIP));
            // Off the table it is in the hand.
            if there.translation().distance(place.translation) > 0.03 {
                assert!(grip < 0.03, "{number}: the hand is {grip} m from the handle");
            }
            reached = reached.min(grip);
        }
        assert!(nearest < 0.01 && reached < 0.02, "{number}: {nearest} {reached}");
        let off = pot(&mut app).translation().distance(place.translation);
        assert!(off < 0.002, "{number}: it was put down {off} m from its place");
        // Up, and on to the next.
        app.world_mut().resource_mut::<PlayerEvening>().view.drinks = View::default();
        app.world_mut().get_mut::<Seat>(guest).unwrap().at = None;
        frames(&mut app, 30);
        app.world_mut().entity_mut(guest).remove::<Seat>();
    }
}
