use super::super::geometry::sub;
use super::*;

const START: Xz = [-51.6119527156558, 255.49036265275885];
const LAST: Xz = [-45.6922692726836, 226.14066898938006];

// The v8 gang_fore queue records points. A number here retrieves XZ
// from the public bake. In particular 689 is not a v8 node assignment.
const POINTS: [usize; 73] = [
    3843, 9899, 3310, 3311, 9161, 9160, 2375, 689, 2376, 690, 691, 8004, 692, 693, 8005, 694, 695,
    8006, 696, 697, 8007, 698, 699, 8008, 700, 701, 702, 8009, 703, 704, 8010, 705, 706, 8011, 707,
    708, 709, 710, 711, 8012, 712, 8013, 713, 714, 715, 716, 717, 7876, 543, 544, 545, 546, 6748,
    6747, 6746, 308, 6731, 6730, 6729, 6728, 6727, 6726, 6725, 6724, 6723, 6722, 6721, 6720, 6719,
    6718, 6717, 6716, 307,
];

// Neutral Bracken at build scale 1. Torso stations relative to BODY_Y
// 0.40, nose at -0.27 - 0.3405, tail tip at 0.34 + 0.312. The displayed
// rig supplies the envelope for its actual phase. Test legs separately.
pub(super) const DOG: Body<'static> = Body {
    scale: 1.,
    parts: &[
        Part {
            id: 1,
            min: [-0.119, 0.257, -0.470],
            max: [0.119, 0.615, 0.365],
        },
        Part {
            id: 2,
            min: [-0.10, 0.46, -0.6105],
            max: [0.10, 0.80, -0.27],
        },
        Part {
            id: 3,
            min: [-0.04, 0.25, 0.34],
            max: [0.04, 0.48, 0.652],
        },
        Part {
            id: 4,
            min: [0.050, 0.001, -0.31],
            max: [0.126, 0.445, -0.16],
        },
        Part {
            id: 5,
            min: [-0.126, 0.001, -0.31],
            max: [-0.050, 0.445, -0.16],
        },
        Part {
            id: 6,
            min: [0.05, 0.001, 0.15],
            max: [0.13, 0.455, 0.37],
        },
        Part {
            id: 7,
            min: [-0.13, 0.001, 0.15],
            max: [-0.05, 0.455, 0.37],
        },
    ],
};

fn queue() -> Vec<Leg<'static, u32, u32>> {
    let mut from = START;
    POINTS
        .map(|i| nav().node_xz(i))
        .into_iter()
        .chain([LAST])
        .enumerate()
        .map(|(i, to)| {
            let forward = sub(to, from);
            from = to;
            Leg {
                forward,
                ..leg(i, to)
            }
        })
        .collect()
}

fn streets<'a>() -> Yard<'a> {
    let mut y = Yard::default();
    y.street_mask = true;
    y.patch(STREET, [-270., -280.], [-30., 270.], |_| 0.);
    y
}

#[test]
fn all_74_legs_keep_mask_detour_phase_and_free_final_target() {
    let legs = queue();
    let t = track(START, &legs);
    let mut scratch = Scratch::default();
    // N and two independent section fixtures built from raw A/B readings
    // on leg 73. The other streets here test the real XZ and mask, not
    // a claim about their final elevations.
    for (n, z, y0, ym, y1, miss) in [
        (93., 228.557669558, 0., 0., 0., 0.),
        (
            93.,
            228.557669558,
            12.023630136,
            12.082878576,
            12.169682908,
            0.012240548,
        ),
        (
            92.,
            228.582587090,
            14.302002049,
            14.373542531,
            14.479770235,
            0.014536745,
        ),
    ] {
        let mut world = Yard::default();
        world.street_mask = true;
        let sections = [
            (180., y1),
            (LAST[1], y1),
            (z, ym),
            (230.875, y0),
            (270., y0),
        ];
        for w in sections.windows(2) {
            let ((a, h), (b, k)) = (w[0], w[1]);
            world.patch(
                STREET,
                [-120., a],
                [-30., b],
                |[_, z]| if z == a { h } else { k },
            );
        }
        let checked = sweep(t, &DOG, &world, &mut scratch).unwrap();
        assert_eq!(checked.report.stats.masks, 74);
        assert_eq!(checked.report.stats.bounds_queries, 74);
        assert_eq!(checked.report.stats.links, 0);
        assert!(checked.report.stats.solid_queries >= 74);
        assert_eq!(checked.report.stats.scratch_bytes, scratch.buffer_bytes());
        assert_eq!(checked.start.at.xz, START);
        assert_eq!(checked.end.at.xz, LAST);
        near(checked.plan_m, 169.5240338981, 1e-8);
        near(
            checked.plan_m * crate::dogs::DOG_GAIT_CADENCE,
            169.5240338981 * 1.15,
            1e-8,
        );
        let sample = |index, fraction| {
            on_path(
                &checked,
                PathSample {
                    key: KEY,
                    index,
                    fraction,
                    side: Side::After,
                },
                &world,
            )
            .unwrap()
            .hit
            .at
        };
        for l in &legs {
            assert_eq!(sample(l.index, 1.).xz, l.to.xz);
        }
        let base = nav().node_xz(3842);
        let [dx, dz] = sub(sample(55, 1.).xz, base);
        near(dx.hypot(dz), 63.1115084592, 1e-8);
        let t = n / 190.;
        let mid = sample(73, t);
        near(mid.xz[1], z, 1e-8);
        near(mid.world_y, ym, 2e-6);
        near(
            (1. - t) * sample(73, 0.).world_y + t * sample(73, 1.).world_y - mid.world_y,
            miss,
            2e-6,
        );
        assert!((0..nav().node_count()).all(|i| nav().node_xz(i) != LAST));
    }
}

#[test]
fn removing_3310_hits_8495443_on_the_original_mask() {
    let scene = streets();
    let from = nav().node_xz(9899);
    let legs = [leg(2, nav().node_xz(3310)), leg(3, nav().node_xz(3311))];
    let mut scratch = Scratch::default();
    sweep(track(from, &legs), &DOG, &scene, &mut scratch).unwrap();
    let jump = [leg(2, nav().node_xz(3311))];
    let f = sweep(track(from, &jump), &DOG, &scene, &mut scratch).unwrap_err();
    assert_eq!((f.key, f.leg, f.problem), (KEY, Some(2), Problem::Masked));
    near(f.fraction, 11. / 18., 2e-8);
    near(f.xz[0], -67.7222222222, 1e-7);
    near(f.xz[1], 250.25, 1e-7);
    // Strictly inside the first clipped cell, not a boundary tie.
    let [x, z] = super::super::geometry::mix(from, jump[0].to.xz, 0.614);
    assert!(!nav().is_walkable(x, z));
    assert_eq!(
        ((z + 480.5) * 4.).floor() as usize * 2907 + ((x + 365.) * 4.).floor() as usize,
        8_495_443
    );
}

#[test]
fn coincident_registry_entries_are_one_goal_even_first_in_the_queue() {
    let mid = nav().node_xz(689);
    assert_eq!(mid, nav().node_xz(9159));
    assert_eq!(mid, [-71.875, 238.875]);
    let adjacent = |i: usize, j| nav().adjacency()[i].iter().any(|e| e.to == j);
    assert!(adjacent(9159, 2375) && adjacent(9159, 2376));
    assert!(adjacent(689, 690) && adjacent(689, 8003));
    assert!(!adjacent(689, 2375) && !adjacent(689, 2376));
    let legs = queue();
    assert_eq!(legs[7].to.xz, mid);
    let mut scratch = Scratch::default();
    let scene = streets();
    // Reproduce both consumed-predecessor cases from two different
    // positions on the actual incoming leg. No node is required at start.
    for u in [0.25, 0.875] {
        let body = super::super::geometry::mix(nav().node_xz(2375), mid, u);
        let rest = [leg(0, mid), leg(1, nav().node_xz(2376))];
        let checked = sweep(track(body, &rest), &DOG, &scene, &mut scratch).unwrap();
        let p = on_path(
            &checked,
            PathSample {
                key: KEY,
                index: 0,
                fraction: 0.,
                side: Side::After,
            },
            &scene,
        )
        .unwrap();
        assert_eq!(p.hit.at.xz, body);
        near(checked.plan_m, (1. - u) * 0.5_f64.hypot(0.25) + 0.25, 1e-12);
        assert_eq!(checked.report.stats.masks, 2);
    }
}

#[test]
fn a_new_barrier_only_on_the_last_free_leg_is_not_lost() {
    let barrier = rectangle([-45.8, 226.9], [-45.4, 227.]);
    let mut world = streets();
    world.volumes.push(solid(941, &barrier, 0.15, 0.72));
    let legs = queue();
    let mut scratch = Scratch::default();
    let f = sweep(track(START, &legs), &DOG, &world, &mut scratch).unwrap_err();
    assert_eq!(f.leg, Some(73));
    assert!(matches!(f.problem, Problem::Blocked { solid: 941, .. }));
    assert!(f.fraction > 0.6 && f.fraction < 1.);
    let only = sweep(
        track(legs[72].to.xz, &legs[73..]),
        &DOG,
        &world,
        &mut scratch,
    )
    .unwrap_err();
    assert_eq!(only.leg, Some(73));
    near(only.fraction, f.fraction, 1e-12);
}

#[test]
fn pip_keeps_both_legs_and_a_scaled_dog_still_walks_at_s_plus_walk_y() {
    let legs = [
        leg(0, nav().node_xz(7)),
        leg(1, [-217.67331939258716, -254.96716214262878]),
    ];
    let from = [-215.83148801274396, -238.84015292928495];
    let mut world = streets();
    for face in &mut world.faces {
        for v in &mut face.vertices {
            v[1] = 2.8;
        }
    }
    let body = Body { scale: 0.72, ..DOG };
    let checked = sweep(track(from, &legs), &body, &world, &mut Scratch::default()).unwrap();
    near(checked.plan_m, 19.9223095562, 1e-8);
    let input = PoseInput {
        scale: body.scale,
        ..pose(Site::Ground(legs[1].to), &[])
    };
    let placed = place(&input, &world, &mut []).unwrap();
    near(placed.dog_position().world_y, 2.8 + 0.91, 1e-6);
    near(
        placed.world([0., 0.4, 0.]).unwrap().world_y,
        2.8 + 0.288,
        1e-6,
    );
}
