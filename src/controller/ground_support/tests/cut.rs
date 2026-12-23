use super::*;
use cathedral_sim::street_surface::Margin;

// Authored openings: hand, centre Z. Links are local even where the saved
// travel graph has no route along a ramp.
const OPENINGS: [(bool, f64); 7] = [
    (true, 152.9),
    (true, 141.3),
    (true, -45.8),
    (true, -203.1),
    (false, 215.1),
    (false, 137.8),
    (false, -198.3),
];

/// What a ramp stands on. The terraced city has a wall where those on the west side are,
/// so only the others stand on its ground.
fn lands(west: bool) -> Vec<(&'static str, Land)> {
    let mut lands = vec![("level", level as Land), ("slope", slope as Land)];
    if !west {
        lands.push(("terraces", terraces as Land));
    }
    lands
}

fn ramp(west: bool, z: f64, land: Land, extra_east_strip: bool) -> Fixture {
    let (a, b, side) = if west {
        (-218.35, -220.175, -1.)
    } else if extra_east_strip {
        (-208.65, -205.9875030517578, 1.)
    } else {
        (-208.65, -206.825, 1.)
    };
    let toe = [[a, z - 1.5], [a, z + 1.5]];
    let lip = [[b, z - 1.5], [b, z + 1.5]];
    let road = [
        toe[1],
        [a - 1.5 * side, z + 1.5],
        [a - 1.5 * side, z - 1.5],
        toe[0],
    ];
    let bank = [
        lip[1],
        [a + 0.30 * side, z + 1.5],
        [a + 0.30 * side, z + 4.],
        [b + 1.6 * side, z + 4.],
        [b + 1.6 * side, z - 1.5],
        lip[0],
    ];
    let links = [
        (1, ROAD, 1, INCLINE, 3),
        (2, INCLINE, 3, ROAD, 1),
        (3, INCLINE, 5, DECK, 7),
        (4, DECK, 7, INCLINE, 5),
    ]
    .map(|(id, from, i, to, j)| Link {
        id: LinkId(id),
        from,
        to,
        from_edge: EdgeRef::forward(i),
        to_edge: EdgeRef::forward(j),
    });
    let f = EdgeRef::forward;
    let rise = f64::from(crate::city::CUT_STEP_M);
    // Raised by as much everywhere here. Its feet are far away.
    let margin = Margin::new(rise, 1., &[[[-300., z - 50.], [-150., z + 50.]]], &[]).unwrap();
    let mesh = StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(1, ROAD, &[f(1), f(2)], 0.7),
                Patch {
                    profile: Profile::Climb {
                        from: toe[0],
                        to: lip[0],
                        margin: &margin,
                    },
                    ..patch(2, INCLINE, &[f(3), f(4), EdgeRef::reversed(5), f(6)], 0.25)
                },
                Patch {
                    profile: Profile::Raised { margin: &margin },
                    ..patch(3, DECK, &[f(7), f(8)], 0.45)
                },
            ],
            edges: &[
                edge(1, &toe, EdgeKind::Ramp),
                edge(2, &road, EdgeKind::Limit),
                edge(3, &toe, EdgeKind::Ramp),
                edge(4, &[toe[1], lip[1]], EdgeKind::Drop),
                edge(5, &lip, EdgeKind::Ramp),
                edge(6, &[lip[0], toe[0]], EdgeKind::Drop),
                edge(7, &lip, EdgeKind::Ramp),
                edge(8, &bank, EdgeKind::Drop),
            ],
            links: &links,
            pads: &[],
        },
        |q| Some(land(q)),
    )
    .unwrap();
    Fixture::new(mesh, CollisionWorld::default())
}

#[test]
fn all_seven_local_ramps_have_real_two_way_footing() {
    for (west, z) in OPENINGS {
        for (name, land) in lands(west) {
            let f = ramp(west, z, land, false);
            let scene = f.scene();
            let (source, top) = if west {
                (-217.5, -220.8)
            } else {
                (-209.5, -206.2)
            };
            let start = Pose::on(&scene, vec2(source, z as f32 - 0.25), ROAD);
            let goal = vec2(top, z as f32 + 0.25);
            let middle = (start.at.xz() + goal) * 0.5;
            let climb = start.to(&scene, middle);
            assert_eq!(climb.foot.support, INCLINE);
            let up = climb.to(&scene, goal);
            assert_eq!(up.foot.support, DECK);
            let down = up.to(&scene, middle);
            assert_eq!(down.foot.support, INCLINE);
            assert_eq!(down.at, climb.at);
            let back = down.to(&scene, start.at.xz());
            assert_eq!(back.foot.support, ROAD);
            assert_eq!(back.at, start.at);
            let (up, air) = walk_leg(&scene, start, goal, controller::RUN_SPEED);
            assert_eq!(air, 0, "{name} {z}");
            let (returning, air) = walk_leg(&scene, up, start.at.xz(), controller::WALK_SPEED);
            assert_eq!(air, 0, "{name} {z}");
            assert_eq!(returning.at, start.at);
        }
    }
}

#[test]
fn cut_edge_4538_leaves_the_ramp_side_but_the_upper_turn_is_clear() {
    let [p, q, r] = [461, 462, 463].map(pilot::node);
    let a = vec2(-220.575, 153.975);
    let b = vec2(-220.575, 154.8125);
    for (name, land) in lands(true) {
        let f = ramp(true, 152.9, land, false);
        let scene = f.scene();
        let start = Pose::on(&scene, p, INCLINE);
        let next = start.to(&scene, q);
        assert_eq!(next.foot.support, INCLINE);
        let direct = next.walk(&scene, r - q, &mut Scratch::default());
        assert!(direct.movement.contacts.blocked_z, "{name} {direct:?}");
        assert_eq!(direct.footing.unwrap().support, INCLINE);
        near(direct.movement.position.z, 154.4 - expansion().z, 0.00002);
        let upper = next.to(&scene, a);
        assert_eq!(upper.foot.support, DECK);
        let end = upper.to(&scene, b).to(&scene, r);
        assert_eq!(end.foot.support, DECK);
        let back = end.to(&scene, b).to(&scene, a).to(&scene, q).to(&scene, p);
        assert_eq!(back.at, start.at);
        assert_eq!(back.foot.support, INCLINE);
    }
}

fn riser() -> Fixture {
    let real = &bellfoot::city().world;
    let stone = real
        .boxes
        .iter()
        .find(|s| {
            (s.min.x + 218.65).abs() < 0.00002
                && (s.max.x + 218.35).abs() < 0.00002
                && s.min.z < -60.
                && s.max.z > -60.
        })
        .expect("actual west Cut riser");
    near(stone.max.y, crate::city::CUT_STEP_M - 0.01, 0.000001);
    let mut world = CollisionWorld::default();
    world.add_box(stone.min, stone.max);
    let road = rectangle([f64::from(stone.max.x), -63.], [-212., -57.]);
    let high = rectangle([-225., -63.], [f64::from(stone.min.x), -57.]);
    let margin = Margin::new(0.25, 1., &[[[-300., -110.], [-150., -10.]]], &[]).unwrap();
    let mesh = StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(1, ROAD, &[EdgeRef::forward(1)], 0.75),
                Patch {
                    profile: Profile::Raised { margin: &margin },
                    ..patch(2, DECK, &[EdgeRef::forward(2)], 0.75)
                },
            ],
            edges: &[
                edge(1, &road, EdgeKind::Drop),
                edge(2, &high, EdgeKind::Drop),
            ],
            ..Default::default()
        },
        |_| Some([0.; 3]),
    )
    .unwrap();
    let mut f = Fixture::new(mesh, world);
    f.bind(Collider::Box(0), 100, Some(SupportId(50)));
    f
}

#[test]
fn cut_stone_blocks_automatic_steps_but_keeps_clear_jump_flight_and_fall() {
    let f = riser();
    let scene = f.scene();
    let start = Pose::on(&scene, vec2(-217.5, -60.), ROAD);
    let blocked = start.walk(&scene, vec2(-3., 0.), &mut Scratch::default());
    near(
        blocked.movement.position.x,
        -218.35 + expansion().x,
        0.00002,
    );
    assert_eq!(blocked.footing.unwrap().support, ROAD);
    assert_eq!(
        blocked.hit.unwrap().source,
        Source::Solid(Collider::Box(0), Some(SolidId(100)))
    );
    let low = airborne(&scene, start.at, Vec3::NEG_X * 3., Mode::Fly);
    assert_eq!(low.movement.position.x, blocked.movement.position.x);
    let high = airborne(&scene, start.at + Vec3::Y, Vec3::NEG_X * 3., Mode::Fly);
    assert_eq!(high.movement.position, start.at + Vec3::Y - Vec3::X * 3.);
    assert!(high.footing.is_none());
    let mut at = start.at;
    let mut vy = controller::JUMP_SPEED;
    let mut landed = None;
    for tick in 1..90 {
        vy -= GRAVITY * DT;
        let mode = if tick == 1 {
            Mode::Jump(ROAD)
        } else {
            Mode::Fall(Some(ROAD))
        };
        let out = airborne(&scene, at, vec3(-6., vy, 0.) * DT, mode);
        assert!(!out.movement.contacts.blocked_x);
        at = out.movement.position;
        if let Some(foot) = out.footing {
            landed = Some(Pose { at, foot });
            break;
        }
    }
    let top = landed.unwrap();
    assert_eq!(top.foot.support, DECK);
    near(top.at.y, 0.25 + expansion().y, 0.000001);
    let (back, air) = walk_leg(&scene, top, start.at.xz(), controller::WALK_SPEED);
    assert!(air > 0);
    assert_eq!(back.foot.support, ROAD);
    assert_eq!(back.at, start.at);
}

/// The third strip is a comparison proposal, never a change to the authored
/// openings. Measure the gradient of the final triangles actually carrying
/// the box. A flag must not consume speed, remove ground or block the trip.
#[test]
fn east_grade_flags_do_not_block_either_the_old_or_the_longer_proposed_ramp() {
    for z in [-198.3, 137.8, 215.1] {
        for (name, land) in lands(false) {
            let mut max = [0.; 2];
            for extra in [false, true] {
                let f = ramp(false, z, land, extra);
                let scene = f.scene();
                let mut scratch = Scratch::default();
                let mut flagged = false;
                for sideways in [-1.12, 0., 1.12] {
                    let before = Pose::on(&scene, vec2(-209.3, z as f32 + sideways), ROAD);
                    let d = vec2(if extra { 3.95 } else { 3.10 }, 0.);
                    let out = before.walk(&scene, d, &mut scratch);
                    assert_eq!(out.footing.unwrap().support, DECK);
                    assert_eq!(out.movement.position.xz(), before.at.xz() + d);
                    assert!(out.hit.is_none());
                    flagged |= scratch.stats.ramp_over_016;
                    let i = usize::from(extra);
                    max[i] = f64::max(max[i], scratch.stats.max_grade);
                    let up = Pose {
                        at: out.movement.position,
                        foot: out.footing.unwrap(),
                    };
                    assert_eq!(up.to(&scene, before.at.xz()).at, before.at);
                }
                assert_eq!(flagged, max[usize::from(extra)] > 0.16);
                if extra || name == "level" {
                    assert!(!flagged);
                }
                if !extra && name == "slope" {
                    assert!(flagged);
                }
            }
            assert!(max[1] < max[0], "{z} {name} {max:?}");
            eprintln!("Cut east z={z} {name} gradient norm, baseline and third strip {max:?}");
        }
    }
}
