//! River Gate on the ground of its city. The scheduled gate systems retain
//! control of the real hinges, bar and both barriers. Only their local anchor is
//! changed.
use super::*;
#[cfg(test)]
use crate::city::terrain_trial::GateState;
use crate::city::terrain_trial::View;

#[derive(Component)]
pub(super) struct RiverSocket;

pub(in crate::city) fn place(world: &mut World) {
    let gate = world.resource::<View>().river.gate;
    assert!(!world.resource::<GateRuntime>().initialized);
    let mut matched = [false; 2];
    for (leaf, mut tx) in world.query::<(&GateLeaf, &mut Transform)>().iter_mut(world) {
        if leaf.gate == GateKind::River {
            let end = usize::from(leaf.open_yaw < 0.);
            let hinge = Vec3::from_array(gate.hinges()[end]);
            assert_eq!(tx.translation, Vec3::new(hinge.x, 0., hinge.z));
            assert!(!matched[end]);
            matched[end] = true;
            tx.translation = hinge;
        }
    }
    assert_eq!(matched, [true, true]);
    let mut boxes = 0;
    for (marker, b, mut tx) in world
        .query::<(&GateBarrier, &DynamicBarrier, &mut Transform)>()
        .iter_mut(world)
    {
        if marker.0 == GateKind::River {
            assert_eq!(b.half_size.to_array(), gate.half_size());
            assert_eq!(
                tx.translation + Vec3::Y * gate.bottom_y,
                Vec3::from_array(gate.center())
            );
            tx.translation = Vec3::from_array(gate.center());
            boxes += 1;
        }
    }
    assert_eq!(boxes, 1);
    let mut sockets = 0;
    for mut tx in world
        .query_filtered::<&mut Transform, With<RiverSocket>>()
        .iter_mut(world)
    {
        tx.translation.y += gate.bottom_y;
        sockets += 1;
    }
    assert_eq!(sockets, 6);
    let bar = gate.bar.unwrap();
    let mut bars = world.query_filtered::<&mut Transform, With<RiverGateBar>>();
    let mut x = bars.single_mut(world).unwrap();
    assert_eq!(x.translation.x, bar.x);
    x.translation.y = bar.raised_y;
}

#[cfg(test)]
pub(in crate::city) fn read(world: &mut World, propagated: bool) -> GateState {
    let view = world.resource::<View>();
    let gate = view.river.gate;
    let closed = view.closed;
    let clock = *world.resource::<WorldClockState>();
    assert!(clock.present);
    // The picture host may choose another hour, never another position.
    assert_eq!(
        GatePosition::at_office(clock.office) == GatePosition::Closed,
        closed
    );
    let runtime = world.resource::<GateRuntime>();
    assert!(runtime.initialized);
    assert_eq!(runtime.position == GatePosition::Closed, closed);
    let openness = if closed { 0. } else { 1. };
    for motion in [
        &runtime.river_leaves,
        &runtime.river_bar,
        &runtime.stone_leaves,
    ] {
        assert!(motion.is_at(openness));
    }
    let mut gates = [None; 2];
    for (entity, marker, b, t, g) in world
        .query::<(
            Entity,
            &GateBarrier,
            &DynamicBarrier,
            &Transform,
            &GlobalTransform,
        )>()
        .iter(world)
    {
        assert_eq!(b.active, closed);
        if propagated {
            assert_eq!(g.translation(), t.translation);
        }
        let index = usize::from(marker.0 == GateKind::Stone);
        assert!(gates[index].replace(entity).is_none());
        if index == 0 {
            assert_eq!(b.half_size.to_array(), gate.half_size());
            assert_eq!(t.translation.to_array(), gate.center());
        }
    }
    let mut yaw = [None; 2];
    for (leaf, t, g) in world
        .query::<(&GateLeaf, &Transform, &GlobalTransform)>()
        .iter(world)
    {
        if leaf.gate != GateKind::River {
            continue;
        }
        let end = usize::from(leaf.open_yaw < 0.);
        assert_eq!(t.translation.to_array(), gate.hinges()[end]);
        assert_eq!(t.rotation, Quat::from_rotation_y(leaf.open_yaw * openness));
        if propagated {
            assert_eq!(t.translation, g.translation());
            assert!(g.rotation().dot(t.rotation).abs() > 1. - 4. * f32::EPSILON);
        }
        let sine = (t.rotation * Vec3::Z).x;
        assert!(yaw[end].replace(sine).is_none());
    }
    let mut bars = world.query_filtered::<(&Transform, &GlobalTransform), With<RiverGateBar>>();
    let (t, g) = bars.single(world).unwrap();
    let bar = gate.bar.unwrap();
    let bar_y = t.translation.y;
    assert_eq!(bar_y, if closed { bar.locked_y } else { bar.raised_y });
    if propagated {
        assert_eq!(t.translation, g.translation());
    }
    GateState {
        river: gates[0].unwrap(),
        stone: gates[1].unwrap(),
        blocked: closed,
        centre: gate.center(),
        bar_y,
        sine: yaw.map(Option::unwrap),
    }
}
