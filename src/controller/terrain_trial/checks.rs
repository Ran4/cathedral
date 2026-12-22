//! Cross-owner control cases. These never change the actor in an actual run.
use super::*;

fn door(profile: Profile, include_1043: bool) {
    let nav = city::navigation();
    let extra;
    let site = if include_1043 {
        extra = city::build(profile, &nav, true);
        &extra
    } else {
        super::site(profile, &nav)
    };
    let (world, bindings) = solids::prepare(site);
    let mut scratch = g::Scratch::default();
    let scene = g::Scene {
        street: &site.street,
        world: &world,
        active: &[],
        bindings: &bindings,
    };
    for n in [1032, 1046, 1043] {
        if n == 1043 && !include_1043 {
            continue;
        }
        let xz = at_node(&nav, n);
        let (at, _) = placement(&scene, xz, &mut scratch);
        let stand = contact(&scene, at, &mut scratch);
        let point = site.street.point_on(STREET, nav.node_xz(n)).unwrap();
        eprintln!(
            "M2_DOOR {profile:?} separate={include_1043} node={n} middle={} at={at:?} stand={stand:?}",
            point.world_y
        );
        if n == 1032 {
            let (ceiling, g::Source::Solid(g::Collider::Box(_), Some(id))) =
                stand.ceiling.expect("actual balcony")
            else {
                panic!("unexpected ceiling over 1032")
            };
            assert_eq!(id.0, city::BALCONY);
            assert_eq!(ceiling, site.balcony[0].y + site.balcony_lift);
            assert_eq!(stand.ground_y, site.balcony_lift);
            let forehead = at.y + (PLAYER_HALF_SIZE.y + COLLISION_SKIN);
            assert!((ceiling - forehead - 1.346).abs() < 0.000002);
            if profile == Profile::A {
                assert_eq!(site.balcony_lift, 1.640);
                // Keep the entire old box over the SAME raised patch. This
                // independent, deliberately bad binding must reject the pose.
                let mut bad = CollisionWorld::default();
                bad.add_box(site.balcony[0], site.balcony[1]);
                let mut stale = g::Bindings::new(&site.street, &bad, |_| false).unwrap();
                stale.classify(|_| g::Below::Solid);
                let key = g::Collider::Box(0);
                stale.bind(key, g::Owner { id, support: None }).unwrap();
                let wrong = g::Scene {
                    street: &site.street,
                    world: &bad,
                    active: &[],
                    bindings: &stale,
                };
                let fault = g::clearance(&wrong, at, &mut scratch).unwrap_err();
                assert_eq!(fault, g::Fault::Occupied(g::Source::Solid(key, Some(id))));
                let intrusion = forehead - site.balcony[0].y;
                assert!((intrusion - 0.294).abs() < 0.000002);
                eprintln!(
                    "M2_BALCONY at={at:?} ceiling={ceiling} old_intrusion={intrusion} clear={} stale={fault:?}",
                    ceiling - forehead
                );
            }
        }
        if n == 1043 {
            // Only local access. No through route is claimed here.
            let expected = match profile {
                Profile::Flat => 0.,
                Profile::A => 1.807512,
                Profile::B => 2.453370,
            };
            assert!((point.world_y - expected).abs() < 0.000002);
        }
    }
}

#[test]
fn doors_and_stale_balcony_n() {
    door(Profile::Flat, false)
}
#[test]
fn doors_and_stale_balcony_a() {
    door(Profile::A, false)
}
#[test]
fn doors_and_stale_balcony_b() {
    door(Profile::B, false)
}
#[test]
fn independent_seat_1043_n() {
    door(Profile::Flat, true)
}
#[test]
fn independent_seat_1043_a() {
    door(Profile::A, true)
}
#[test]
fn independent_seat_1043_b() {
    door(Profile::B, true)
}

#[test]
fn corner_1041_delivery_and_static_sweep_in_both_directions() {
    // An XZ reservation only. No NPC is moved and the stored graph stays intact.
    let nav = city::navigation();
    let [a, b] = [1040, 1041].map(|i| at_node(&nav, i));
    let bend = Vec2::new(a.x, b.y);
    let approach = at_node(&nav, 8353);
    let lower = coverage::reserve(a)[0];
    assert_eq!(lower, Vec2::new(-323.727020264, -98.977005005));
    assert_eq!(bend, Vec2::new(-323.375, -98.375));
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let site = site(profile, &nav);
        let (world, bindings) = solids::prepare(site);
        let scene = g::Scene {
            street: &site.street,
            world: &world,
            active: &[],
            bindings: &bindings,
        };
        let mut scratch = g::Scratch::default();
        for from in [a, b] {
            let to = if from == a { b } else { a };
            let gap = coverage::coverage(&site.street, from, to)
                .expect_err("old chord clips a real house");
            assert!(matches!(gap, coverage::Gap::Boundary { .. }));
            let way = if from == a {
                [a, bend, b, approach]
            } else {
                [approach, b, bend, a]
            };
            for segment in way.windows(2) {
                let (start, end) = (segment[0], segment[1]);
                coverage::survey(&site.street, start, end, coverage::reserve).unwrap();
                coverage::require(&site.street, start, end, 0);
                // Report physical placement separately from coverage of
                // the continuous swept footprint by the triangle patch.
                for j in 0..=32 {
                    placement(&scene, start.lerp(end, j as f32 / 32.), &mut scratch);
                }
            }
        }
        let house = &site
            .shells
            .iter()
            .find(|h| h.id == 0x2000_0000 + 82)
            .unwrap()
            .polygon;
        let edge = house[3].as_dvec2() - house[2].as_dvec2();
        let outward = bevy::math::DVec2::new(edge.y, -edge.x).normalize();
        let margin = outward.dot(b.as_dvec2() - house[2].as_dvec2())
            - 0.352 * (outward.x.abs() + outward.y.abs());
        assert!((margin - 0.011216).abs() < 0.000002);
        eprintln!(
            "M2_CORNER {profile:?} 1040={a:?} 1041={b:?} min={:?} zmin={} margin={margin} straight_rejected=true",
            lower, lower.y
        );
    }
}

#[test]
fn river_rejects_closed_28_and_covers_the_measured_west_approach() {
    let nav = city::navigation();
    for profile in [Profile::Flat, Profile::A, Profile::B] {
        let site = site(profile, &nav);
        let (world, bindings) = solids::prepare(site);
        let (b, t) = city::barrier(true, site.gate);
        let active = [SolidBox {
            min: t.translation - b.half_size,
            max: t.translation + b.half_size,
        }];
        let open = g::Scene {
            street: &site.street,
            world: &world,
            active: &[],
            bindings: &bindings,
        };
        let closed = g::Scene {
            active: &active,
            ..open
        };
        let mut scratch = g::Scratch::default();
        let (at, _) = placement(&open, at_node(&nav, 28), &mut scratch);
        let blocked = g::Fault::Occupied(g::Source::Solid(
            g::Collider::Active(0),
            Some(g::SolidId::try_from(site.gate.solid.0).unwrap()),
        ));
        assert_eq!(g::clearance(&closed, at, &mut scratch), Err(blocked));
        assert_eq!(
            g::locate(&closed, at, Some(STREET), &mut scratch).unwrap_err(),
            blocked
        );
        let west = Vec2::new(-354.132965088, -94.656677246);
        assert!(coverage::bounds(west)[0].x < -354.);
        placement(&open, west, &mut scratch);
        coverage::require(&site.street, west, at.xz(), 0);
        let limit = active[0].max.x + (PLAYER_HALF_SIZE.x + COLLISION_SKIN);
        assert_eq!(limit.to_bits(), 0xc3b05063);
        for n in [4523, 4524] {
            let p = at_node(&nav, n);
            placement(&closed, p, &mut scratch);
            let [lo, hi] = coverage::bounds(p);
            let radius = (site.gate.leaf_length() - 0.0125).hypot(0.23);
            let min_distance = site
                .gate
                .hinges()
                .iter()
                .map(|q| {
                    let hinge = Vec3::from_array(*q).xz().as_dvec2();
                    hinge.distance(hinge.clamp(lo.as_dvec2(), hi.as_dvec2()))
                })
                .fold(f64::INFINITY, f64::min);
            let margin = min_distance - radius;
            assert!(p.x > limit);
            if n == 4524 {
                assert!(margin > 0.84)
            } else {
                assert!(margin < 0.)
            }
            eprintln!(
                "M2_WATCH {profile:?} denied28={blocked:?} node={n} stop_margin={} radial_reserve={margin} old_west_x={}",
                p.x - limit,
                coverage::bounds(west)[0].x
            );
        }
    }
}
