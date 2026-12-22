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
        let c = contact(&scene, at, None);
        assert_eq!(c.standing.footing.support, support, "{name}");
        assert_eq!(c.standing.body_y, at.y.next_up(), "{name}");
        assert_eq!(c.contact_min, at.y, "{name}");
        assert_eq!(
            probe(&scene, at, Some(support), &mut scratch)
                .unwrap()
                .unwrap()
                .footing,
            c.standing.footing
        );
        // No ground identity in flight. Two bits of penetration are not
        // contact even with the correct identity.
        assert!(
            matches!(clearance(&scene, at, &mut scratch), Err(Fault::Occupied(_))),
            "{name}"
        );
        let deep = centre(at.xz(), at.y.next_down());
        assert!(
            matches!(
                locate(&scene, deep, Some(support), &mut scratch),
                Err(Fault::Occupied(_))
            ),
            "{name}"
        );
        let walk = go(&scene, at, Vec3::ZERO, Mode::Walk(c.standing.footing));
        assert_eq!(
            walk.movement.position,
            centre(at.xz(), c.standing.body_y),
            "{name}"
        );
    }
}

#[test]
fn p88_next_bit_changes_nosing_while_the_lower_storey_stays_free() {
    let scene = frozen();
    let mut scratch = Scratch::default();
    let at = pose(0x42050000, 0x40eb6c8c, 0xc32b2b02);
    let s = contact(&scene, at, None);
    assert_eq!(s.contact_max, at.y);
    assert_eq!(s.standing.body_y.to_bits(), 0x40eb6c8b);
    near(s.standing.ground_y - 6.25, 0.205, 0.000001);
    let air = locate(
        &scene,
        centre(at.xz(), at.y.next_up()),
        Some(DECK),
        &mut scratch,
    )
    .unwrap();
    assert!(
        matches!(air,Location::Air{fall_m,..} if fall_m == f64::from(at.y.next_up())-f64::from(s.standing.body_y))
    );
    for z in [at.z, at.z.next_up()] {
        assert_eq!(
            contact(&scene, vec3(at.x, at.y, z), None).standing.footing,
            s.standing.footing
        );
    }
    let inside = vec3(at.x, at.y, at.z.next_down());
    assert!(matches!(
        locate(&scene, inside, Some(DECK), &mut scratch),
        Err(Fault::Occupied(Source::Solid(..)))
    ));
    let raised = column(&scene, inside.xz(), DECK, &mut scratch).unwrap();
    near(raised.standing.ground_y, 6.66, 0.000001);
    let low = column(&scene, at.xz(), ROAD, &mut scratch).unwrap();
    assert_eq!(low.standing.body_y, expansion().y);
    near(low.standing.ceiling.unwrap().0, 5.745, 0.000002);
    assert!(matches!(
        locate(&scene, at, Some(ROAD), &mut scratch),
        Err(Fault::WrongSupport {
            expected: ROAD,
            found: DECK
        })
    ));
}

#[test]
fn bridge_sill_tangent_and_one_bit_inside_never_share_a_tolerance() {
    let scene = frozen();
    let mut scratch = Scratch::default();
    // 50_U16, 50_U17 and 51_P23_1. Also repeat at 51_M1BBA4's X.
    for x in [0x4204cccd, 0x42040f9c] {
        let edge = pose(x, 0x40a34395, 0xc3268083);
        assert_eq!(contact(&scene, edge, None).standing.footing.support, DECK);
        clearance(&scene, edge, &mut scratch).unwrap();
        let inside = pose(x, 0x40a34395, 0xc3268082);
        assert_eq!(inside.z - edge.z, 1.0 / 65536.);
        for at in [inside, centre(inside.xz(), inside.y.next_down())] {
            assert!(matches!(
                locate(&scene, at, Some(DECK), &mut scratch),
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
fn source_xyz_precedes_mapped_rest_and_the_projected_pose_is_checked_again() {
    let old = frozen();
    let mut scratch = Scratch::default();
    let saved = pose(0x42050000, 0x40eb6c8c, 0xc32b2b02);
    let src = contact(&old, saved, None).standing;
    let Face::SolidTop(id) = src.footing.bearing else {
        panic!("missing timber tread")
    };
    let tread = old.world.boxes[id.0 as usize];
    for (lift, bits) in [
        (0., 0x40eb6c8c),
        (14.35, 0x41ada7f0),
        (17.10, 0x41c3a7f0),
        (-12., 0xc0949374),
    ] {
        let d = Vec3::Y * lift;
        let h = Host::boxes(&[(tread.min + d, tread.max + d, Some(DECK))]);
        let target = h.scene();
        // Map is called with source XYZ. Feeding old Y into a target
        // contact test would lose the correct level on every lifted model.
        if lift != 0. {
            assert!(
                probe(&target, saved, Some(DECK), &mut scratch)
                    .unwrap()
                    .is_none()
            );
        }
        let dst = column(&target, saved.xz(), src.footing.support, &mut scratch).unwrap();
        let y =
            (f64::from(dst.standing.body_y) + (f64::from(saved.y) - f64::from(src.body_y))) as f32;
        assert_eq!(y.to_bits(), bits);
        let at = centre(saved.xz(), y);
        assert_eq!(
            contact(&target, at, Some(DECK)).standing.footing,
            dst.standing.footing
        );
        let active = [SolidBox {
            min: at - Vec3::splat(0.1),
            max: at + Vec3::splat(0.1),
        }];
        let shut = Scene {
            active: &active,
            ..h.scene()
        };
        assert!(matches!(
            locate(&shut, at, Some(DECK), &mut scratch),
            Err(Fault::Occupied(Source::Solid(Collider::Active(0), _)))
        ));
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
    let Location::Air { column: c, fall_m } = locate(&scene, at, None, &mut scratch).unwrap()
    else {
        panic!()
    };
    assert_eq!(c.standing.footing.support, DECK);
    assert_eq!(c.standing.body_y, 4. + expansion().y);
    assert_eq!(c.below, Some(8. - expansion().y));
    assert_eq!(fall_m, f64::from(at.y) - f64::from(4. + expansion().y));
    assert!(matches!(
        locate(&scene, at, Some(ROAD), &mut scratch),
        Err(Fault::WrongSupport {
            expected: ROAD,
            found: DECK
        })
    ));
    let out = go(&scene, at, -Vec3::Y * 9., Mode::Fall(Some(ROAD)));
    assert_eq!(out.footing, Some(c.standing.footing));
    assert_eq!(out.movement.position.y, c.standing.body_y);
    near(out.hit.unwrap().time, (fall_m / 9.) as f32, 0.000001);
    let tangent = centre(at.xz(), c.below.unwrap());
    clearance(&scene, tangent, &mut scratch).unwrap();
    assert!(matches!(
        locate(&scene, tangent, None, &mut scratch),
        Err(Fault::BlockedInterval(_))
    ));
    assert!(matches!(
        clearance(&scene, centre(at.xz(), tangent.y.next_up()), &mut scratch),
        Err(Fault::Occupied(_))
    ));
    let lo = column(&scene, at.xz(), ROAD, &mut scratch).unwrap();
    assert_eq!(lo.below, Some(3.8 - expansion().y));
    assert!(matches!(locate(&scene,vec3(0.,2.2,0.),None,&mut scratch),
        Ok(Location::Air{column,..}) if column.standing.footing.support == ROAD));
}

#[test]
fn a_named_floor_cannot_bypass_an_unbound_obstacle_or_merge_disjoint_layers() {
    for upper in [None, Some(ROAD), Some(DECK)] {
        let h = Host::boxes(&[
            (vec3(-4., -1., -4.), vec3(4., 0., 4.), Some(ROAD)),
            (vec3(-2., 3.8, -2.), vec3(2., 4., 2.), upper),
        ]);
        let scene = h.scene();
        let mut scratch = Scratch::default();
        let above = vec3(0., 5.8, 0.);
        match upper {
            None => assert!(matches!(
                locate(&scene, above, Some(ROAD), &mut scratch),
                Err(Fault::UnboundTop(Collider::Box(1)))
            )),
            Some(ROAD) => assert!(matches!(
                column(&scene, Vec2::ZERO, ROAD, &mut scratch),
                Err(Fault::Ambiguous(ROAD, ROAD))
            )),
            Some(_) => assert!(matches!(
                locate(&scene, above, Some(ROAD), &mut scratch),
                Err(Fault::WrongSupport { .. })
            )),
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
    let mut scratch = Scratch::default();
    let rest = vec3(0., expansion().y, 0.);
    assert!(matches!(
        locate(&scene, rest, None, &mut scratch),
        Err(Fault::Ambiguous(..))
    ));
    let c = contact(&scene, rest, Some(ROAD));
    assert_eq!(c.contact_min, rest.y);
    assert!(matches!(
        locate(
            &scene,
            centre(rest.xz(), rest.y.next_down()),
            Some(ROAD),
            &mut scratch
        ),
        Err(Fault::Occupied(Source::Solid(Collider::Box(1), _)))
    ));
}

#[test]
fn spawn_has_real_air_before_contact_even_when_both_y_values_are_low() {
    use crate::controller::{FIXED_HZ, GRAVITY, PLAYER_SPAWN};
    let h = Host::boxes(&[(vec3(-10., -1., 90.), vec3(10., 0., 100.), Some(ROAD))]);
    let scene = h.scene();
    let mut scratch = Scratch::default();
    let mut at = PLAYER_SPAWN;
    let Location::Air { column: c, fall_m } = locate(&scene, at, None, &mut scratch).unwrap()
    else {
        panic!()
    };
    assert_eq!(c.standing.body_y.to_bits(), 0x3f66e978);
    assert_eq!(fall_m, f64::from(0.91_f32) - f64::from(expansion().y));
    assert!(probe(&scene, at, None, &mut scratch).unwrap().is_none());
    let dt = 1. / FIXED_HZ as f32;
    let mut vy = 0.;
    for tick in 1..=3 {
        vy -= GRAVITY * dt;
        let out = go(&scene, at, Vec3::Y * (vy * dt), Mode::Fall(Some(ROAD)));
        assert_eq!(out.footing.is_some(), tick == 3);
        at = out.movement.position;
    }
    assert_eq!(at.y, c.standing.body_y);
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
        assert!(
            matches!(locate(&scene,at,None,&mut scratch),Err(Fault::Occupied(src)) if src == blocked)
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
