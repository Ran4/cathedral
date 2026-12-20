//! Independent, labelled controls at the dry bottom and western boundary.
//! These cases never replace, concatenate or edit the owner's full drive.
use super::*;

const G482: Vec2 = Vec2::new(-213.25877380371, -62.398963928);
const END: f32 = -53.125;
fn leading(z: f32) -> f32 {
    z + (0.35f32 + 0.002)
}

fn straight(profile: Profile) {
    let nav = navigation();
    let mut walk = Walk::new(
        &nav,
        Some(profile),
        "through",
        Vec2::new(G482.x, -91.125),
        false,
    );
    for sign in [1, -1] {
        for i in 1..=682 {
            let w = if i <= 442 { sign } else { 0 };
            walk.step(Wish::new(w, 180., 0.), if i == 682 { "rest" } else { "-" });
        }
    }
    walk.flush();
    measures::transverse(&walk, true);
    let far = walk
        .samples
        .iter()
        .map(|s| leading(s.at.z))
        .max_by(f32::total_cmp)
        .unwrap();
    assert!(far > -61.125 && far < END);
    assert!(walk.samples.iter().all(|s| {
        let r = s.reading.unwrap();
        r.hit.is_none() && r.patch == 31
    }));
}

#[test]
fn both_planes_without_lateral_turn_n() {
    straight(Profile::Flat)
}
#[test]
fn both_planes_without_lateral_turn_a() {
    straight(Profile::A)
}
#[test]
fn both_planes_without_lateral_turn_b() {
    straight(Profile::B)
}

fn release(nav: &NavData, name: &str, start: Vec2, driven: usize, should_exit: bool) -> f32 {
    let mut walk = Walk::new(nav, Some(Profile::A), name, start, false);
    let mut breach = None;
    let mut far = leading(start.y);
    for i in 1..=driven + 240 {
        let w = Wish::new(if i <= driven { 1 } else { 0 }, 180., 0.);
        match walk.player.forecast(w.w, w.yaw, w.pitch) {
            Ok(edge) => assert!(edge <= END),
            Err(edge) => {
                // End of surveyed model. No collider, position clamp,
                // continued solve using a partial foot or synthetic return.
                assert!(edge > END && i > driven);
                breach = Some((i, i - driven, edge));
                break;
            }
        }
        let s = walk.step(w, if i == driven { "release" } else { "-" });
        if driven == 0 {
            assert_eq!(s.at.xz(), start);
            assert_eq!(s.velocity.xz(), Vec2::ZERO);
        } else if i == 36 {
            assert!(s.velocity.z > 7.999)
        }
        assert!(s.reading.unwrap().hit.is_none());
        far = far.max(leading(s.at.z));
    }
    walk.flush();
    eprintln!(
        "M2_BRAKE {name} far={far} left={} breach={breach:?}",
        END - far
    );
    assert_eq!(breach.is_some(), should_exit);
    if !should_exit {
        assert_eq!(walk.samples.last().unwrap().velocity.xz(), Vec2::ZERO)
    }
    far
}

#[test]
fn old_end_delayed_release_and_actual_last_supported_tick() {
    let nav = navigation();
    assert!(leading(G482.y) > -62.125);
    let g = release(&nav, "G482_static", G482, 0, false);
    assert_eq!(g, leading(G482.y));
    // 36 real acceleration steps put the player within a few millimetres
    // of 482 at 8 m/s. Record the actual point. No initial speed is set.
    let p = at_node(&nav, 482);
    let start = p - Vec2::Y * 2.;
    let far = release(&nav, "delay13", start, 36 + 13, false);
    assert!(far > p.y + 1. && far > p.y + 2. && far < END);
    release(&nav, "brake130", start, 36 + 130, false);
    release(&nav, "brake131", start, 36 + 131, true);
    release(&nav, "G482_125", G482, 125, false);
    release(&nav, "G482_126", G482, 126, true);
}

fn lateral(nav: &NavData, dir: f64, steps: usize, expect: Option<u32>) {
    let mut w = Walk::new(nav, Some(Profile::A), &format!("side{steps}"), G482, false);
    for i in 1..=steps + 240 {
        w.step(Wish::new(if i <= steps { 1 } else { 0 }, dir, 0.), "-");
    }
    w.flush();
    let first = w
        .samples
        .iter()
        .find_map(|s| s.reading?.hit.map(|hit| (s.tick, hit)));
    eprintln!("M2_SIDE dir={dir} held={steps} first={first:?}");
    assert_eq!(first.map(|(_, h)| (h.0 - 0x5000_0000) >> 12), expect);
    if let Some((tick, _)) = first {
        assert!(tick > steps)
    }
}

#[test]
fn both_physical_risers_have_a_free_and_a_blocked_approach() {
    let nav = navigation();
    lateral(&nav, -90., 55, None);
    lateral(&nav, -90., 56, Some(202));
    lateral(&nav, 90., 63, None);
    lateral(&nav, 90., 64, Some(179));
}

#[test]
fn holding_w_through_the_turn_meets_the_west_riser() {
    let nav = navigation();
    let table = input::route(&nav, false);
    let mut walk = Walk::new(&nav, Some(Profile::A), "side-turn-W", G482, false);
    for i in 5619..=5843 {
        let row = table.rows[i - 1];
        assert_eq!(row.w, 0);
        let s = walk.step(Wish { w: 1, ..row }, "-");
        if let Some((id, t, normal)) = s.reading.unwrap().hit {
            let far = walk
                .samples
                .iter()
                .map(|r| leading(r.at.z))
                .max_by(f32::total_cmp)
                .unwrap();
            walk.flush();
            eprintln!(
                "M2_HELD_TURN from_rest=true steering_tick={i} id={id} t={t} normal={normal:?} forward_slack={}",
                END - far
            );
            assert_eq!((id - 0x5000_0000) >> 12, 179);
            assert!(far < END && normal.x > 0.);
            return;
        }
    }
    panic!("missing real west collision");
}

#[test]
fn through_open_gate_from_other_side_and_back() {
    let nav = navigation();
    let mut walk = Walk::new(
        &nav,
        Some(Profile::A),
        "River_both",
        Vec2::new(-360., -94.625),
        false,
    );
    for w in [1, -1] {
        for tick in 1..=420 {
            let s = walk.step(Wish::new(if tick <= 180 { w } else { 0 }, -90., 0.), "-");
            assert!(s.reading.unwrap().hit.is_none());
        }
    }
    walk.flush();
    assert!(walk.samples[419].at.x > -349.);
    assert!(walk.player.position().xz().distance(walk.initial.xz()) < 0.01);
}
