use super::*;

const BELL: Bounds = Bounds {
    lo: [10.3, -171.],
    hi: [23.3, -163.],
};
// Include the three existing sweep heights 0.06, 0.28 and 0.55 and
// the wing tips beyond the centre line.
const HEN: Body<'static> = Body {
    scale: 1.,
    parts: &[
        Part {
            id: 1,
            min: [-0.09, 0.06, -0.27],
            max: [0.09, 0.55, 0.323],
        },
        Part {
            id: 2,
            min: [-0.46, 0.14, -0.12],
            max: [0.46, 0.35, 0.26],
        },
    ],
};

fn perch(kind: Kind, xz: Xz, y: f64) -> Site<u32> {
    Site::Fixed(fixture(29, kind, WorldPoint::new(xz, y)))
}

#[test]
fn bellstand_both_hops_use_the_platform_despite_blocked_street_cells() {
    let a = [10.9, -163.6];
    let b = [10.9, -166.6];
    let c = [13.9, -166.6];
    let deck = rectangle(BELL.lo, BELL.hi);
    for level in [0.8, 15.15, 17.90] {
        let mut scene = Yard::default();
        scene.volumes.push(solid(912, &deck, level - 0.8, level));
        scene.street_mask = true;
        for (start, end) in [(a, b), (b, c)] {
            assert!(!scene.mask_clear(STREET, start, end));
            let (from, to) = (
                perch(Kind::Platform, start, level),
                perch(Kind::Platform, end, level),
            );
            let curve = hen_arc(
                from.resolve(&scene).unwrap(),
                to.resolve(&scene).unwrap(),
                HenPath::Platform(BELL),
            )
            .unwrap();
            let input = Flight {
                ends: [End::Supported(from), End::Supported(to)],
                ..flight(curve, HEN)
            };
            let air = in_air(&input, &scene, &mut Scratch::default()).unwrap();
            assert_eq!(air.report.stats.point_queries, 0);
            near(curve.duration_s(), 0.88, 1e-12);
            near(air.sample.at.world_y, level + 0.85, 1e-12);
            near(air.report.closest.unwrap().gap_m, 0.06, 1e-12);
            assert_eq!(curve.sample(1.).unwrap().at, air.ends[1].unwrap().at);
        }
    }
}

#[test]
fn inset_uses_the_same_prop_and_its_own_edges() {
    let at = |owner, x| {
        Site::<u32>::Fixed(fixture(
            owner,
            Kind::Platform,
            WorldPoint::new([x, -166.6], 15.15),
        ))
        .resolve(&Readings(&[]))
        .unwrap()
    };
    let from = at(29, 13.9);
    let path = HenPath::Platform(BELL);
    let edge = BELL.lo[0] + 0.38;
    assert!(hen_arc(from, at(29, edge), path).is_ok());
    assert_eq!(
        hen_arc(from, at(29, edge - 0.001), path),
        Err(Problem::MissingSupport)
    );
    assert_eq!(hen_arc(from, at(30, 11.), path), Err(Problem::WrongAnchor));
    assert_eq!(
        hen_arc(from, hit(STREET, [10.9, -166.6], 14.35).into(), path),
        Err(Problem::WrongAnchor)
    );
}

#[test]
fn gaunt_lid_to_street_and_low_beam_over_the_middle() {
    let start = [-158.375, 13.625];
    let dest = [-158.375, 10.625];
    let beam = rectangle([-158.42, 12.12], [-158.33, 12.13]);
    for (lid, paving) in [
        (0.805, -0.035),
        (9.5947502058, 8.8032902932),
        (12.4399317367, 11.6511029267),
    ] {
        let mut scene = Yard::default();
        scene.patch(STREET, [-160., 9.], [-157., 14.], |_| paving);
        scene.street_mask = true;
        let a = perch(Kind::Lid, start, lid);
        let b = Site::Ground(mark(STREET, dest));
        let path = HenPath::Street {
            mask_clear: scene.mask_clear(STREET, start, dest),
            clear_of_props: true,
        };
        let from = a.resolve(&scene).unwrap();
        let to = b.resolve(&scene).unwrap();
        let curve = hen_arc(from, to, path).unwrap();
        let input = Flight {
            ends: [End::Supported(a), End::Supported(b)],
            ..flight(curve, HEN)
        };
        let mut scratch = Scratch::default();
        let answer = in_air(&input, &scene, &mut scratch).unwrap();
        assert_eq!(answer.report.stats.point_queries, 1);
        near(answer.sample.at.world_y, (lid + paving) * 0.5 + 0.85, 1e-6);
        near(curve.sample(1.).unwrap().at.world_y, paving, 1e-6);
        let y = answer.sample.at.world_y;
        scene.volumes.push(solid(91, &beam, y + 0.27, y + 0.31));
        let f = in_air(&input, &scene, &mut scratch).unwrap_err();
        assert!(matches!(f.problem, Problem::Blocked { solid: 91, .. }));
        assert!(f.fraction > 0.3 && f.fraction < 0.5);
        assert_eq!(
            hen_arc(
                from,
                to,
                HenPath::Street {
                    mask_clear: false,
                    clear_of_props: true
                }
            ),
            Err(Problem::Masked)
        );
        assert_eq!(
            hen_arc(
                from,
                to,
                HenPath::Street {
                    mask_clear: true,
                    clear_of_props: false
                }
            ),
            Err(Problem::Clutter)
        );
    }
}

#[test]
fn hen_eye_gate_uses_actual_feet_even_on_a_lid() {
    let feet = WorldPoint::new([-158.375, 13.625], 9.5947502058);
    let near = |d, h| {
        hen_near(
            feet,
            WorldPoint::new([-158.375, 13.625 + d], feet.world_y + h),
        )
        .unwrap()
    };
    assert!(near(1.7, 0.35));
    assert!(near(1.7, 2.199));
    assert!(!near(1.7, 2.2));
    assert!(!near(1.7, 0.349));
    assert!(!near(2., 1.));
}
