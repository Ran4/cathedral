use super::*;
use cathedral_sim::NavData;
use std::sync::OnceLock;

pub(super) fn node(id: usize) -> Vec2 {
    static NAV: OnceLock<NavData> = OnceLock::new();
    let nav = NAV.get_or_init(|| {
        NavData::from_parts(
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/world/navigation.json"
            )),
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/world/navigation.bin"
            )),
        )
        .unwrap()
    });
    Vec2::from_array(nav.node_xz(id).map(|v| v as f32))
}

// A plain triangulation of the raw ground for the movement comparison.
// This intentionally says nothing about where the host will put street
// crowns, wall bases, the finished house pads or the final junctions. Where
// the terraced city has a wall the ground only has a steep bank here, and no
// walk below comes near one.
fn strip(land: Land) -> Fixture {
    let ring = rectangle([-356., -101.], [-211., -84.]);
    Fixture::new(tile(&ring, 1.25, land), CollisionWorld::default())
}

#[test]
fn both_cities_follow_the_real_28_29_30_31_line_and_return() {
    let [gate, knee, bend, cut] = [28, 29, 30, 31].map(node);
    near(
        gate.distance(knee) + knee.distance(bend) + bend.distance(cut),
        140.17668,
        0.00002,
    );
    for (name, land, rise) in [
        ("terraces", terraces as Land, 9.208),
        ("level", level as Land, 0.),
    ] {
        let f = strip(land);
        let scene = f.scene();
        let start = Pose::on(&scene, gate, ROAD);
        let mut pose = start;
        let mut scratch = Scratch::default();
        let mut max_candidates = 0;
        let mut ticks = 0;
        let mut peak = 0.;
        let mut lift: f32 = 0.;
        let elbow = (bend - knee).normalize();
        let right = vec2(-elbow.y, elbow.x);
        let side = knee + elbow * 8. + right;
        for (i, goal) in [
            knee,
            side,
            node(1032),
            side,
            bend,
            node(1046),
            bend,
            cut,
            bend,
            knee,
            gate,
        ]
        .into_iter()
        .enumerate()
        {
            let from = pose.at.xz();
            let speed = if i < 8 {
                controller::WALK_SPEED
            } else {
                controller::RUN_SPEED
            };
            let count = (from.distance(goal) / (speed * DT)).ceil() as usize;
            for step in 1..=count {
                let q = if step == count {
                    goal
                } else {
                    from.lerp(goal, step as f32 / count as f32)
                };
                let d = q - pose.at.xz();
                scratch.prepare(&scene, pose.at, centre(d, 0.));
                max_candidates = max_candidates.max(scratch.panels.len());
                let out = pose.walk(&scene, d, &mut scratch);
                ticks += 1;
                let actual = out.movement.position;
                let expected = footprint::oracle(&f.street, ROAD, q).unwrap();
                assert!(
                    out.hit.is_none()
                        && out.movement.contacts.ground
                        && actual.xz() == q
                        && (actual.y - expected).abs() <= 0.000003,
                    "{name} tick {ticks} leg {i} from {pose:?} wanted {q:?} {expected}, got {out:?}, skin {:?}..{:?}, eye {}",
                    actual - expansion(),
                    actual + expansion(),
                    actual.y + EYE_OFFSET
                );
                let centre_y = f
                    .street
                    .point_on(ROAD, q.as_dvec2().to_array())
                    .unwrap()
                    .world_y as f32;
                lift = lift.max(actual.y - expansion().y - centre_y);
                pose = Pose {
                    at: actual,
                    foot: out.footing.unwrap(),
                };
                assert_eq!(pose.foot.support, ROAD);
            }
            if goal == cut {
                peak = pose.at.y - start.at.y;
            }
            let rest = pose.walk(&scene, Vec2::ZERO, &mut scratch);
            assert_eq!(rest.movement.position, pose.at);
        }
        near(peak, rise, 0.02);
        assert_eq!(pose.at, start.at);
        assert!(ticks > 3000 && max_candidates < f.street.triangles().len() / 8);
        if rise == 0. {
            near(peak, 0., 0.000001);
            near(lift, 0., 0.000001);
        } else {
            assert!(lift > 0.02);
        }
        eprintln!(
            "{name} raw strip: ticks={ticks} rise={peak:.6} max_foot_minus_point={lift:.6} max_candidates={max_candidates}"
        );
    }
}

#[test]
fn an_oncoming_body_stops_a_head_on_walk_and_clears_a_side_step() {
    for land in [terraces as Land, level as Land] {
        let mut f = strip(land);
        f.bind(Collider::Active(0), 450, None);
        let tangent = (node(30) - node(29)).normalize();
        let right = vec2(-tangent.y, tangent.x);
        let middle = node(4538); // Cartway node, unrelated to Cut edge 4538.
        for sign in [1., -1.] {
            let centre = Pose::on(&f.scene(), middle, ROAD).at;
            let body = [SolidBox {
                min: centre - PLAYER_HALF_SIZE,
                max: centre + PLAYER_HALF_SIZE,
            }];
            let scene = Scene {
                active: &body,
                ..f.scene()
            };
            let p = Pose::on(&scene, middle - tangent * 1.5 * sign, ROAD);
            let stop = p.walk(&scene, tangent * 3. * sign, &mut Scratch::default());
            assert!(matches!(
                stop.hit,
                Some(Contact {
                    source: Source::Solid(Collider::Active(0), _),
                    ..
                })
            ));
            let offset = right * sign;
            let side = p.to(&scene, p.at.xz() + offset);
            let beyond = side.to(&scene, middle + tangent * 1.5 * sign + offset);
            assert_eq!(
                beyond
                    .to(&scene, middle + tangent * 1.5 * sign)
                    .foot
                    .support,
                ROAD
            );
        }
    }
}

#[test]
fn real_flat_world_same_knots_and_f0082_facade_detour_both_ways() {
    let scene = bellfoot::city().scene();
    let mut at = Pose::on(&scene, node(28), ROAD);
    for id in [29, 30, 31, 30, 29, 28] {
        at = at.to(&scene, node(id));
        near(at.at.y, expansion().y, 0.000001);
    }
    let door = node(1032);
    // How the streets led round the corner beside it in build 53.
    let [turn, a, b] =
        [[-320.25, -98.], [-322.875, -98.375], [-323.375, -98.625]].map(Vec2::from_array);
    let pivot = vec2(-323.375, -98.375);
    let corner = Pose::on(&scene, door, ROAD).to(&scene, turn).to(&scene, a);
    for (from, to) in [(corner, b), (Pose::on(&scene, b, ROAD), a)] {
        let d = to - from.at.xz();
        let old = legacy(&scene, from.at, centre(d, GRAVITY_STEP), true);
        let direct = from.walk(&scene, d, &mut Scratch::default());
        assert!(old.contacts.blocked_x || old.contacts.blocked_z);
        assert!(
            matches!(
                direct.hit,
                Some(Contact {
                    source: Source::Solid(Collider::Prism(_), _),
                    ..
                })
            ),
            "{from:?} to {to:?}: {direct:?}"
        );
        let clear = from.to(&scene, pivot).to(&scene, to);
        assert_eq!(clear.foot.support, ROAD);
    }
    corner.to(&scene, turn).to(&scene, door);
    Pose::on(&scene, node(1046), ROAD);
}

#[test]
fn closed_gate_anchors_are_not_standing_positions() {
    // Measured leaves from spawn_gate_mechanisms, placed once on a level pad.
    for (id, x, z, half_z, y) in [(28, -353.5, -94.5, 16.5, 0.8), (20, 346.5, 94.5, 12., 11.)] {
        let centre = vec3(x, y + 3.6, z);
        let h = vec3(0.52, 3.6, half_z);
        let active = [SolidBox {
            min: centre - h,
            max: centre + h,
        }];
        let q = node(id);
        near((q.x - x).abs(), 0.125, 0.000001);
        let ring = rectangle(
            [x as f64 - 4., z as f64 - 4.],
            [x as f64 + 4., z as f64 + 4.],
        );
        let mut f = Fixture::new(
            tile(&ring, 1., |_| [y as f64, 0., 0.]),
            CollisionWorld::default(),
        );
        f.bind(Collider::Active(0), id as u32, None);
        let closed = Scene {
            active: &active,
            ..f.scene()
        };
        assert!(matches!(
            bearing(&closed, q, ROAD, &mut Scratch::default()),
            Err(Fault::Occupied(Source::Solid(Collider::Active(0), _)))
        ));
        for side in [Vec2::X, Vec2::NEG_X] {
            let a = Pose::on(&closed, q + 2. * side, ROAD);
            let out = a.walk(&closed, -4. * side, &mut Scratch::default());
            assert!(out.movement.contacts.blocked_x);
            assert!((out.movement.position.x - x) * side.x > 0.87);
            let open = f.scene();
            a.to(&open, q).to(&open, q - 2. * side);
        }
    }
}
