use super::*;

fn low(xz: Xz, y: f64) -> Skim {
    Skim {
        xz,
        velocity: [2., 0.],
        low: Height {
            y: y + 1.5,
            rise: 0.,
        },
        high: Height {
            y: y + 20.,
            rise: 0.,
        },
        weight: 1.,
    }
}

#[test]
fn three_courts_preserve_relative_height_and_climb_during_descent() {
    // At the highest measured point on the respective outer low ellipse.
    // Sky, lane centre, and the local reference are three distinct samples.
    for (xz, sky, centre, local, miss) in [
        (
            [-121.7839829672, 162.8786980219],
            32.0306495521,
            11.9145539045,
            12.1622828812,
            1.2522710233,
        ),
        (
            [130.3213502768, 191.0864666648],
            33.8420093333,
            13.5929732256,
            13.7411047793,
            1.3518684463,
        ),
        (
            [33.2417387181, -204.1490973088],
            34.2249875624,
            14.3475540047,
            14.35,
            1.4975540047,
        ),
        (
            [-121.7236981847, 169.5377844768],
            35.2591598429,
            15.1737386347,
            15.3503062171,
            1.3234324175,
        ),
        (
            [125.4707413525, 192.0745348839],
            34.3946351111,
            14.3718194893,
            14.4395108896,
            1.4323085998,
        ),
        (
            [33.513317771, -204.8015697885],
            36.7542590088,
            17.0934945946,
            17.1,
            1.4934945946,
        ),
    ] {
        let v = [1.6, -1.2];
        let reference = Plane {
            origin: WorldPoint::new(xz, local),
            gradient: [0.04, -0.02],
        };
        let lane = Height {
            y: 1.5,
            rise: -0.12,
        }
        .above(reference, xz, v)
        .unwrap();
        near(lane.rise, -0.032, 1e-12);
        near(centre + 1.5 - local, miss, 1e-9);
        for weight in [0., 0.5, 1.] {
            let input = Skim {
                xz,
                velocity: v,
                low: lane,
                high: Height { y: sky, rise: 0.1 },
                weight,
            };
            let p = swallow(input, &[]).unwrap();
            near(
                p.at.world_y,
                sky * (1. - weight) + (local + 1.5) * weight,
                1e-12,
            );
            near(p.velocity[1], 0.1 * (1. - weight) - 0.032 * weight, 1e-12);
            assert_eq!(p.at.xz, xz);
        }
    }
}

#[test]
fn highest_actual_head_sets_a_smooth_pass_without_second_lift() {
    for y in [0., 11.9145539045, 15.1737386347] {
        let lane = [-125.4, 166.4];
        let eye = swallow_eye(located(STREET, lane, y, 1.68))
            .unwrap()
            .unwrap();
        near(eye.world_y, y + 1.9, 1e-12);
        assert!(swallow_eye(located(STREET, lane, y, 3.)).unwrap().is_none());
        let target = WorldPoint::new(lane, y + 2.10);
        let head = swallow_actor(located(STREET, lane, y, 0.91), target, lane)
            .unwrap()
            .unwrap();
        assert_eq!(head, target);
        assert!(
            swallow_actor(located(STREET, lane, y, 2.), target, lane)
                .unwrap()
                .is_none()
        );
        let overhead = swallow(low(lane, y), &[eye, head]).unwrap();
        near(overhead.at.world_y, y + 2.53, 1e-12);
        near(overhead.velocity[1], 0., 1e-12);
        let at = |dx| swallow(low([lane[0] + dx, lane[1]], y), &[head, eye]).unwrap();
        let entering = at(-1.3);
        let leaving = at(1.3);
        near(entering.at.world_y, leaving.at.world_y, 1e-12);
        assert!(entering.velocity[1] > 0. && leaving.velocity[1] < 0.);
        near(
            entering.velocity[1],
            (at(-1.3 + 2e-5).at.world_y - at(-1.3 - 2e-5).at.world_y) / 2e-5,
            1e-7,
        );
        near(at(3.).at.world_y, y + 1.5, 1e-12);
        let high = swallow(
            Skim {
                weight: 0.,
                ..low(lane, y)
            },
            &[head],
        )
        .unwrap();
        near(high.at.world_y, y + 20., 1e-12);
    }
}

#[test]
fn wing_sound_uses_a_single_prepared_bird_and_full_ear_distance() {
    for y in [0., 11.9145539045, 15.1737386347] {
        let bird = located(STREET, [0., 0.], y, 1.5);
        let passing = |x, z| by_ear(bird, [1., 0., 0.], WorldPoint::new([x, z], y + 1.5)).unwrap();
        assert!(passing(0.55, 0.));
        assert!(passing(1.849, 0.));
        assert!(!passing(1.85, 0.));
        assert!(!passing(1., 2.4));
        let high = located(STREET, [0., 0.], y, 2.7);
        assert!(!by_ear(high, [1., 0., 0.], WorldPoint::new([1., 0.], y + 2.7)).unwrap());
        let other = WorldPoint::new([3., 1.], y + 3.);
        let call = sound_origin(&[bird.at, other], 0.).unwrap();
        near(call.world_y, y + 2.25, 1e-12);
        assert_eq!(call.xz, [1.5, 0.5]);
        assert_ne!(call, bird.at);
    }
}
