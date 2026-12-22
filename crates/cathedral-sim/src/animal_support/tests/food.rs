use super::*;

#[test]
fn notice_and_follow_limits_are_planar_on_both_bracken_profiles() {
    let base = nav().node_xz(3842);
    assert_eq!(base, [-58.875, 247.375]);
    assert!(!nav().is_walkable(-43.4, 248.5));
    for (y, rise6, rise12) in [
        (0., 0., 0.),
        (11.6688090068, 0.1195908627, 0.2137565987),
        (14.3066246266, -0.0682091254, -0.1211277001),
    ] {
        let dog = located(STREET, base, y, 0.91);
        for (dx, rise, fresh, visible) in [
            (6., rise6, true, true),
            (6.001, rise6, true, false),
            (6.001, rise6, false, true),
            (12., rise12, false, true),
            (12.001, rise12, false, false),
        ] {
            let at = [base[0] + dx, base[1]];
            let player = located(STREET, at, y + rise, 0.91);
            let r = relation(dog, player, Passage::Shared).unwrap();
            near(r.plan_m, dx, 1e-12);
            if rise != 0. {
                assert!(r.spatial_m > r.plan_m);
            }
            assert_eq!(r.dog_food(base, 30., fresh).unwrap().is_some(), visible);
        }
    }
}

#[test]
fn pip_watches_the_edge_without_adding_height_to_the_leash() {
    let base = [-221.2, -255.5];
    for (y, delta) in [(0., 0.), (2.8, 0.002215384864), (3.8, 0.006256579156)] {
        let actor = |dz, h| located(STREET, [base[0], base[1] + dz], y + h, 0.91);
        let at = actor(24., delta);
        let home = relation(actor(0., 0.), at, Passage::Shared).unwrap();
        assert_eq!(home.plan_m, 24.);
        if delta > 0. {
            assert!(home.spatial_m > 24.);
        }
        let dog = actor(19., 0.);
        let first = relation(dog, at, Passage::Shared)
            .unwrap()
            .dog_food(base, 24., true)
            .unwrap()
            .unwrap();
        assert!(first.can_step(false));
        assert_eq!(first.goal, [-221.2, -234.5]);
        for dz in [24.001, 25., 26.] {
            let outside = relation(dog, actor(dz, delta), Passage::Shared).unwrap();
            assert!(outside.dog_food(base, 24., true).unwrap().is_none());
            let watch = outside.dog_food(base, 24., false).unwrap().unwrap();
            assert!(watch.outside && !watch.can_step(true));
        }
        let wandered = relation(actor(24.001, delta), at, Passage::Shared).unwrap();
        assert!(wandered.dog_food(base, 24., false).unwrap().is_none());
    }
}

#[test]
fn passage_body_height_sit_and_separate_backing_segment() {
    let base = [-221.2, -255.5];
    let dog = located(STREET, base, 3.8, 0.91);
    let at = |dz, h| located(STREET, [-221.2, -255.5 + dz], 3.8, h);
    let food = |b, path| {
        relation(dog, b, path)
            .unwrap()
            .dog_food(base, 24., true)
            .unwrap()
    };
    let upstairs = located(ABOVE, base, 8.8, 0.91);
    assert!(food(upstairs, Passage::Shared).is_none());
    assert!(
        food(
            upstairs,
            Passage::Checked {
                from: ABOVE,
                to: STREET
            }
        )
        .is_none()
    );
    let mut body = at(-3., 0.91);
    for add in [-1., 1., -1.001, 1.001] {
        body.at.world_y = 3.8 + 0.91 + add;
        assert_eq!(food(body, Passage::Shared).is_some(), add.abs() <= 1.);
    }
    let sit = food(at(-3., 0.91), Passage::Shared).unwrap();
    assert_eq!(sit.gap_m, 0.);
    assert!(!sit.can_step(true));
    let crowded = food(at(-1.5, 0.91), Passage::Shared).unwrap();
    assert_eq!(crowded.goal, [-221.2, -254.]);
    assert!(!crowded.can_step(false));
    assert!(crowded.can_step(true));
    let behind = Vec3::new(-221.2, 0.91, -264.875);
    assert!(!nav().segment_walkable_exact(Vec3::new(-221.2, 0.91, -255.5), behind));
    let blocked = relation(dog, at(-9.375, 0.91), Passage::Closed).unwrap();
    assert!(blocked.dog_food(base, 24., false).unwrap().is_none());
}
