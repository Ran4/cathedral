use super::*;
use std::sync::OnceLock;

// Keep the original suite independent. Use the actual Bellfoot solids and
// city ground, including all rails and pillars in the controller's world.
fn frozen() -> Scene<'static> {
    static CITY: OnceLock<Host> = OnceLock::new();
    CITY.get_or_init(|| {
        let mut h = Host::new(
            StreetSurface::default(),
            crate::city::built_collision_world(),
        );
        for i in 0..h.world.boxes.len() {
            let b = h.world.boxes[i];
            let support = if b.max.x - b.min.x > 700. && b.max.z - b.min.z > 700. {
                Some(ROAD)
            } else if (b.min.x == 32.15 && b.max.x == 42.05 && b.max.y == 4.2)
                || (b.min.x == 32.15 && b.max.x == 34.45 && b.max.z <= -168. && b.min.z >= -174.73)
            {
                Some(DECK)
            } else {
                None
            };
            h.bind(Collider::Box(i), i as u32, support);
        }
        h
    })
    .scene()
}

fn pose(x: u32, y: u32, z: u32) -> Vec3 {
    vec3(f32::from_bits(x), f32::from_bits(y), f32::from_bits(z))
}

#[test]
fn five_negative_residuals_are_contact_only_on_their_own_bearer() {
    let scene = frozen();
    let mut scratch = Scratch::default();
    for (name, at, support) in [
        ("50_NT22", pose(0x420c999a, 0x40a34394, 0xc326e666), DECK),
        ("51_M1BBB1", pose(0x42237b78, 0x40a34394, 0xc326fdde), DECK),
        ("50_NT31", pose(0x42050000, 0x40eb6c8a, 0xc32b2b02), DECK),
        ("52_Z208", pose(0x42160000, 0x3f66e977, 0xc3253332), ROAD),
        ("63_vagg_b1", pose(0x426e1198, 0x3f66e977, 0x42fecd09), ROAD),
    ] {
        let s = contact(&scene, at, support);
        assert_eq!(s.body_y, at.y.next_up(), "{name}");
        // No ground identity in flight. Two bits of penetration are not
        // contact even with the correct identity.
        assert!(
            matches!(clearance(&scene, at, &mut scratch), Err(Fault::Occupied(_))),
            "{name}"
        );
        let deep = centre(at.xz(), at.y.next_down());
        assert!(
            matches!(
                probe(&scene, deep, support, &mut scratch),
                Err(Fault::Occupied(_))
            ),
            "{name}"
        );
        let walk = go(&scene, at, Vec3::ZERO, Mode::Walk(s.footing));
        assert_eq!(walk.movement.position, centre(at.xz(), s.body_y), "{name}");
    }
}

#[test]
fn p88_next_bit_changes_nosing_while_the_lower_storey_stays_free() {
    let scene = frozen();
    let mut scratch = Scratch::default();
    let at = pose(0x42050000, 0x40eb6c8c, 0xc32b2b02);
    let s = contact(&scene, at, DECK);
    assert_eq!(s.body_y.to_bits(), 0x40eb6c8b);
    near(s.body_y - expansion().y - 6.25, 0.205, 0.000001);
    let above = centre(at.xz(), at.y.next_up());
    assert!(probe(&scene, above, DECK, &mut scratch).unwrap().is_none());
    for z in [at.z, at.z.next_up()] {
        let beside = contact(&scene, vec3(at.x, at.y, z), DECK);
        assert_eq!(beside.footing, s.footing);
    }
    let inside = vec3(at.x, at.y, at.z.next_down());
    assert!(matches!(
        probe(&scene, inside, DECK, &mut scratch),
        Err(Fault::Occupied(Source::Solid(..)))
    ));
    let raised = rest(&scene, inside.xz(), DECK);
    near(raised.body_y - expansion().y, 6.66, 0.000001);
    let low = rest(&scene, at.xz(), ROAD);
    assert_eq!(low.body_y, expansion().y);
    let ceiling = headroom(&scene, centre(at.xz(), low.body_y)).unwrap();
    near(ceiling + expansion().y, 5.745, 0.000002);
    assert!(probe(&scene, at, ROAD, &mut scratch).unwrap().is_none());
}

#[test]
fn bridge_sill_tangent_and_one_bit_inside_never_share_a_tolerance() {
    let scene = frozen();
    let mut scratch = Scratch::default();
    // 50_U16, 50_U17 and 51_P23_1. Also repeat at 51_M1BBA4's X.
    for x in [0x4204cccd, 0x42040f9c] {
        let edge = pose(x, 0x40a34395, 0xc3268083);
        contact(&scene, edge, DECK);
        clearance(&scene, edge, &mut scratch).unwrap();
        let inside = pose(x, 0x40a34395, 0xc3268082);
        assert_eq!(inside.z - edge.z, 1.0 / 65536.);
        for at in [inside, centre(inside.xz(), inside.y.next_down())] {
            assert!(matches!(
                probe(&scene, at, DECK, &mut scratch),
                Err(Fault::Occupied(Source::Solid(..)))
            ));
            assert!(matches!(
                clearance(&scene, at, &mut scratch),
                Err(Fault::Occupied(_))
            ));
        }
    }
}

#[test]
fn first_floor_whole_foot_and_open_air_bounds_determine_actual_fall() {
    // The centre ray misses both the upper landing and the narrow lintel.
    let h = Host::boxes(&[
        (vec3(-2., -1., -2.), vec3(2., 0., 2.), Some(ROAD)),
        (vec3(0.30, 3.8, -1.), vec3(1., 4., 1.), Some(DECK)),
        (vec3(-1., 8., -1.), vec3(-0.31, 8.2, 1.), None),
    ]);
    let scene = h.scene();
    let mut scratch = Scratch::default();
    let at = vec3(0., 6.55, 0.);
    let landing = rest(&scene, at.xz(), DECK);
    assert_eq!(landing.body_y, 4. + expansion().y);
    let out = go(&scene, at, -Vec3::Y * 9., Mode::Fall(Some(ROAD)));
    assert_eq!(out.footing, Some(landing.footing));
    assert_eq!(out.movement.position.y, landing.body_y);
    near(
        out.hit.unwrap().time,
        (at.y - landing.body_y) / 9.,
        0.000001,
    );
    let tangent = centre(at.xz(), 8. - expansion().y);
    assert_eq!(headroom(&scene, at), Some(tangent.y));
    clearance(&scene, tangent, &mut scratch).unwrap();
    assert!(matches!(
        clearance(&scene, centre(at.xz(), tangent.y.next_up()), &mut scratch),
        Err(Fault::Occupied(_))
    ));
    let floor = centre(at.xz(), rest(&scene, at.xz(), ROAD).body_y);
    assert_eq!(headroom(&scene, floor), Some(3.8 - expansion().y));
}

#[test]
fn a_fall_ends_on_the_first_top_whoever_owns_it() {
    for upper in [None, Some(ROAD), Some(DECK)] {
        let h = Host::boxes(&[
            (vec3(-4., -1., -4.), vec3(4., 0., 4.), Some(ROAD)),
            (vec3(-2., 3.8, -2.), vec3(2., 4., 2.), upper),
        ]);
        let motion = Motion {
            at: vec3(0., 5.8, 0.),
            delta: Vec3::NEG_Y * 4.,
            mode: Mode::Fall(Some(ROAD)),
        };
        let out = solve(&h.scene(), motion, &mut Scratch::default());
        if let Some(support) = upper {
            let out = out.unwrap();
            assert_eq!(out.footing.unwrap().support, support);
            assert_eq!(out.movement.position.y, 4. + expansion().y);
        } else {
            let fault = out.unwrap_err();
            assert_eq!(fault, Fault::UnboundTop(Collider::Box(1)));
        }
    }
}

#[test]
fn identified_contact_does_not_exempt_another_solid_at_the_same_level() {
    let h = Host::boxes(&[
        (vec3(-2., -1., -2.), vec3(0., 0., 2.), Some(ROAD)),
        (vec3(0., -1., -2.), vec3(2., 0., 2.), Some(DECK)),
    ]);
    let scene = h.scene();
    let rest = vec3(0., expansion().y, 0.);
    for support in [ROAD, DECK] {
        assert_eq!(contact(&scene, rest, support).body_y, rest.y);
    }
    let low = centre(rest.xz(), rest.y.next_down());
    assert!(matches!(
        probe(&scene, low, ROAD, &mut Scratch::default()),
        Err(Fault::Occupied(Source::Solid(Collider::Box(1), _)))
    ));
}

/// Two floors that only lie side by side are not one. It takes a link to go on.
#[test]
fn a_level_neighbour_of_another_support_stops_the_walk() {
    let h = Host::boxes(&[
        (vec3(-2., -1., -2.), vec3(0., 0., 2.), Some(ROAD)),
        (vec3(0., -1., -2.), vec3(2., 0., 2.), Some(DECK)),
    ]);
    let scene = h.scene();
    for (support, x, other) in [(ROAD, -1., 1), (DECK, 1., 0)] {
        let foot = rest(&scene, vec2(x, 0.), support).footing;
        let at = vec3(x, expansion().y, 0.);
        let out = go(&scene, at, vec3(-2. * x, -0.002, 0.), Mode::Walk(foot));
        assert_eq!(
            out.hit.unwrap().source,
            Source::Solid(Collider::Box(other), Some(SolidId(other as u32)))
        );
        assert_eq!(out.footing.unwrap().support, support);
        assert!(out.movement.position.x.abs() < expansion().x);
    }
}

#[test]
fn spawn_has_real_air_before_contact_even_when_both_y_values_are_low() {
    use crate::controller::{FIXED_HZ, GRAVITY, PLAYER_SPAWN};
    let mut at = PLAYER_SPAWN;
    let road = [vec3(-10., -1., at.z - 5.), vec3(10., 0., at.z + 5.)];
    let h = Host::boxes(&[(road[0], road[1], Some(ROAD))]);
    let scene = h.scene();
    let floor = rest(&scene, at.xz(), ROAD).body_y;
    assert_eq!(floor.to_bits(), 0x3f66e978);
    let mut scratch = Scratch::default();
    assert!(probe(&scene, at, ROAD, &mut scratch).unwrap().is_none());
    let dt = 1. / FIXED_HZ as f32;
    let mut vy = 0.;
    for tick in 1..=3 {
        vy -= GRAVITY * dt;
        let out = go(&scene, at, Vec3::Y * (vy * dt), Mode::Fall(Some(ROAD)));
        assert_eq!(out.footing.is_some(), tick == 3);
        at = out.movement.position;
    }
    assert_eq!(at.y, floor);
}

#[test]
fn door_read_never_recovers_the_pose_and_keeps_its_physical_identity() {
    let mut h = Host::boxes(&[(vec3(-2., -1., -2.), vec3(2., 0., 2.), Some(ROAD))]);
    h.bind(Collider::Active(0), 1002, None);
    let gate = [SolidBox {
        min: vec3(-0.1, 0., -1.),
        max: vec3(0.1, 4., 1.),
    }];
    let scene = Scene {
        active: &gate,
        ..h.scene()
    };
    let mut scratch = Scratch::default();
    let blocked = Source::Solid(Collider::Active(0), Some(SolidId(1002)));
    for y in [expansion().y, 2.4] {
        let at = vec3(0.125, y, 0.);
        assert_eq!(
            clearance(&scene, at, &mut scratch),
            Err(Fault::Occupied(blocked))
        );
        assert_eq!(
            probe(&scene, at, ROAD, &mut scratch).unwrap_err(),
            Fault::Occupied(blocked)
        );
        let out = go(&scene, at, Vec3::ZERO, Mode::Fly);
        assert!(out.movement.position.x > at.x);
        assert_eq!(
            clearance(&scene, at, &mut scratch),
            Err(Fault::Occupied(blocked))
        );
        clearance(&h.scene(), at, &mut scratch).unwrap();
    }
}

/// A gate that shuts on a walking body pushes it aside, and it stays on its feet.
#[test]
fn a_gate_that_shuts_on_a_walking_body_leaves_it_on_its_feet() {
    let mut h = Host::boxes(&[(vec3(-2., -1., -2.), vec3(2., 0., 2.), Some(ROAD))]);
    h.bind(Collider::Active(0), 1002, None);
    let gate = [SolidBox {
        min: vec3(-0.1, 0., -1.),
        max: vec3(0.1, 4., 1.),
    }];
    let foot = rest(&h.scene(), vec2(0.125, 0.), ROAD).footing;
    let shut = Scene {
        active: &gate,
        ..h.scene()
    };
    for (y, stands) in [(expansion().y, true), (2.4, false)] {
        let out = go(&shut, vec3(0.125, y, 0.), Vec3::ZERO, Mode::Walk(foot));
        let at = out.movement.position;
        near(at.x, 0.1 + expansion().x, 0.000002);
        assert_eq!(at.y, y);
        assert_eq!(out.footing.is_some(), stands);
        clearance(&shut, at, &mut Scratch::default()).unwrap();
    }
}
