use super::*;
use std::sync::OnceLock;

pub(super) fn city() -> &'static Fixture {
    static CITY: OnceLock<Fixture> = OnceLock::new();
    CITY.get_or_init(|| {
        let mut f = Fixture::new(
            StreetSurface::default(),
            crate::city::built_collision_world(),
        );
        // The unmodified, city-wide ground slab and the connected Bellfoot
        // flight are distinct test supports, even where one covers the other.
        for i in 0..f.world.boxes.len() {
            let b = f.world.boxes[i];
            let support = if b.max.x - b.min.x > 700. && b.max.z - b.min.z > 700. {
                Some(ROAD)
            } else if b.min.x >= 32. && b.max.x <= 42.1 && b.min.z >= -176.5 && b.max.z <= -157.96 {
                Some(DECK)
            } else {
                None
            };
            f.bind(Collider::Box(i), i as u32, support);
        }
        let count = f.world.boxes.len();
        for i in 0..f.world.convex_prisms.len() {
            f.bind(Collider::Prism(i), (count + i) as u32, None);
        }
        f.bindings
            .connect(&[Passage {
                id: LinkId(44),
                from: ROAD,
                to: DECK,
                kind: EdgeKind::Stair,
                a: vec2(42.05, -157.97),
                b: vec2(38.95, -157.97),
            }])
            .unwrap();
        f
    })
}

fn tread(index: usize) -> f32 {
    4.2 + 0.205 * (index + 1) as f32
}

fn drop_to(scene: &Scene<'_>, q: Vec2, top: f32) -> Pose {
    let y = top + expansion().y;
    let at = centre(q, y + 0.065);
    let d = Vec3::NEG_Y * 0.15;
    let old = legacy(scene, at, d, false);
    let out = airborne(scene, at, d, Mode::Fall(Some(DECK)));
    assert!(
        old.contacts.ground && out.movement.contacts.ground,
        "{q:?} {old:?} {out:?}"
    );
    near(old.position.y, y, 0.000002);
    assert_eq!(out.movement.position, centre(q, y));
    let pose = Pose::at(scene, out.movement.position, DECK);
    assert_eq!(out.footing.unwrap().bearing, pose.foot.bearing);
    pose
}

#[test]
fn p87_p88_area_contact_is_one_tread_ahead_of_the_midpoint() {
    let scene = city().scene();
    let z = f32::from_bits(0xc32b2b02);
    let q = vec2(33.25, z);
    let centre_top = scene
        .world
        .boxes
        .iter()
        .filter(|s| {
            s.min.x < q.x && q.x < s.max.x && s.min.z < q.y && q.y < s.max.z && s.max.y < 7.
        })
        .map(|s| s.max.y)
        .max_by(f32::total_cmp)
        .unwrap();
    near(centre_top, 6.25, 0.000001);
    let saved = centre(q, 7.3570004);
    let s = probe(&scene, saved, None, &mut Scratch::default())
        .unwrap()
        .unwrap();
    near(s.ground_y - centre_top, 0.205, 0.000001);
    near(s.body_y + EYE_OFFSET, 8.007, 0.000002);
    assert_eq!(s.footing.support, DECK);
    assert_eq!(saved.y.to_bits(), s.body_y.to_bits() + 1);

    let p88 = drop_to(&scene, q, tread(10));
    assert_eq!(p88.foot, s.footing);
    drop_to(&scene, vec2(q.x, z.next_up()), tread(10));
    drop_to(&scene, vec2(q.x, z.next_down()), tread(11));
    let lower = probe(
        &scene,
        centre(q, expansion().y),
        Some(ROAD),
        &mut Scratch::default(),
    )
    .unwrap()
    .unwrap();
    near(lower.ceiling.unwrap().0, 5.745, 0.000002);
    let p87 = Pose::at(&scene, vec3(35.15, 5.1019998, -166.9), DECK);
    let under = p87.to(&scene, vec2(33.25, -166.9));
    near(under.at.y, 4.2 + expansion().y, 0.000001);
}

#[test]
fn timber_first_middle_and_last_nosings_distinguish_tangent_side_and_top() {
    let scene = city().scene();
    for i in [0, 11, 20] {
        let front = -168. - 0.32 * i as f32;
        let z = front + expansion().z;
        let low = if i == 0 { 4.2 } else { tread(i - 1) };
        let q = vec2(33.25, z);
        drop_to(&scene, vec2(q.x, z.next_up()), low);
        let approaching = drop_to(&scene, q, low);
        let inside = vec2(q.x, z.next_down());
        drop_to(&scene, inside, tread(i));
        assert!(matches!(
            probe(
                &scene,
                centre(inside, approaching.at.y),
                None,
                &mut Scratch::default()
            ),
            Err(Fault::Occupied(Source::Solid(..)))
        ));
        let side = airborne(&scene, approaching.at, Vec3::NEG_Z * 0.05, Mode::Fly);
        assert!(side.movement.contacts.blocked_z && side.footing.is_none());
        assert_eq!(side.movement.position.z, z);
        let d = vec3(0., GRAVITY_STEP, -0.05);
        let old = legacy(&scene, approaching.at, d, true);
        let next = approaching.to(&scene, q + d.xz());
        near(next.at.y, tread(i) + expansion().y, 0.000002);
        assert!(
            next.at.distance(old.position) < 0.000003,
            "i={i} {next:?} {old:?}"
        );
    }
}

fn jump(scene: &Scene<'_>, q: Vec2, ceiling: f32, first_tick: Option<usize>) {
    let mut at = Pose::on(scene, q, ROAD).at;
    let start = at;
    let s = probe(scene, at, Some(ROAD), &mut Scratch::default())
        .unwrap()
        .unwrap();
    near(s.ceiling.unwrap().0, ceiling, 0.000002);
    let mut player = controller::PlayerController {
        grounded: true,
        jump_buffer_remaining: controller::JUMP_BUFFER_SECONDS,
        ..Default::default()
    };
    let mut ceiling_tick = None;
    for tick in 1..=90 {
        controller::update_walking_velocity(&mut player, &Default::default(), DT);
        let mode = if tick == 1 {
            Mode::Jump(ROAD)
        } else {
            Mode::Fall(Some(ROAD))
        };
        let out = airborne(scene, at, player.velocity * DT, mode);
        let old = legacy(scene, at, player.velocity * DT, false);
        assert_eq!(
            out.movement.contacts.ceiling, old.contacts.ceiling,
            "{q:?} tick {tick}"
        );
        assert!(out.movement.position.distance(old.position) < 0.000003);
        at = out.movement.position;
        out.movement.contacts.clip_velocity(&mut player.velocity);
        if out.movement.contacts.ceiling {
            ceiling_tick.get_or_insert(tick);
            near(at.y + expansion().y, ceiling, 0.000002);
            assert!(out.footing.is_none());
        }
        if let Some(foot) = out.footing {
            assert_eq!(foot.support, ROAD);
            assert_eq!(at, start);
            assert_eq!(ceiling_tick, first_tick, "{q:?}");
            return;
        }
    }
    panic!("no return from {start:?}");
}

#[test]
fn arch_shoulders_rib_and_first_hanging_step_use_undersides() {
    let scene = city().scene();
    jump(&scene, vec2(36.8, -163.5), 2.93, None);
    jump(&scene, vec2(37.5, -163.5), 2.69, Some(22));
    jump(&scene, vec2(37.5, -167.), 2.88, Some(35));
    jump(&scene, vec2(40.5, -162.82), 1.92, Some(3));
    for (q, top) in [(vec2(37.5, -167.), 4.2), (vec2(40.5, -162.82), 2.56)] {
        let upper = Pose::at(&scene, centre(q, top + expansion().y), DECK);
        let lower = Pose::on(&scene, q, ROAD);
        near(upper.at.y - lower.at.y, top, 0.000002);
    }
    let below = Pose::on(&scene, vec2(37.5, -162.82), ROAD);
    let across = below
        .to(&scene, vec2(43., -162.82))
        .to(&scene, below.at.xz());
    assert_eq!(across.at, below.at);
}

#[test]
fn watch_rail_stops_the_whole_body() {
    let scene = city().scene();
    let start = Pose::at(&scene, vec3(33.2, 8.71 + expansion().y, -175.6), DECK);
    let out = start.walk(&scene, -Vec2::X, &mut Scratch::default());
    near(out.movement.position.x, 32.652, 0.00001);
    assert!(out.movement.contacts.blocked_x);
    assert_eq!(out.footing.unwrap().support, DECK);
}

#[test]
fn bellfoot_both_stone_lines_and_timber_return_keep_the_old_risers() {
    let scene = city().scene();
    for x in [40.5, 41.4] {
        let bottom = Pose::on(&scene, vec2(x, -155.2), ROAD);
        let (top, air) = walk_leg(&scene, bottom, vec2(x, -175.6), controller::WALK_SPEED);
        assert_eq!(air, 0);
        near(top.at.y, 8.71 + expansion().y, 0.000002);
        let (back, air) = walk_leg(&scene, top, bottom.at.xz(), controller::WALK_SPEED);
        assert!(air > 0);
        assert_eq!(back.at, bottom.at);
    }
    let deck = Pose::at(&scene, vec3(33.25, 4.2 + expansion().y, -166.9), DECK);
    let (watch, air) = walk_leg(&scene, deck, vec2(33.25, -175.6), controller::WALK_SPEED);
    assert_eq!(air, 0);
    near(watch.at.y, 8.71 + expansion().y, 0.000002);
    let (back, air) = walk_leg(&scene, watch, deck.at.xz(), controller::WALK_SPEED);
    assert!(air > 0);
    assert_eq!(back.at, deck.at);
}
