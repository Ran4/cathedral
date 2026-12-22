use super::*;

#[test]
fn p88_tread_under_drop_is_not_the_contact_bearing_the_body() {
    let area = bounds(32., 35., -173., -169.);
    let mut scene = Shape::floor(area, 0.);
    for i in 9..=11 {
        let start = -168.0_f32 - 0.32 * (i + 1) as f32;
        let end = -168.0_f32 - 0.32 * i as f32;
        let top = 4.2_f32 + 0.205 * (i + 1) as f32;
        scene.plate(
            bounds(32.15, 34.45, start.into(), end.into()),
            top.into(),
            Receiver::Support(DECK),
            TIMBER,
            Roles::TOP,
        );
    }
    let fixed = [scene.mesh(51)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let half = 0.35_f32 + 0.002;
    let nose = -168.0_f32 - 0.32 * 11.;
    let tangent = f32::from_bits(0xc32b2b02);
    assert_eq!(nose + half, tangent);
    for (bits, step, ground_y) in [
        (0xc32b2b01, 10, 6.455_f32),
        (0xc32b2b02, 10, 6.455),
        (0xc32b2b03, 11, 6.66),
    ] {
        let z = f32::from_bits(bits);
        // Original strict parallel comparison with the expanded nose.
        assert_eq!(z < (nose + half) - 1e-6, step == 11);
        let q = [33.25, f64::from(z)];
        let under = vertical(&index, &frame, q);
        assert_eq!(under.point[1], 6.25);
        let expanded = bounds(
            33.25 - f64::from(half),
            33.25 + f64::from(half),
            f64::from(z - half),
            f64::from(z + half),
        );
        let bearing = Bearing {
            support: DECK,
            face: BearingFace::SolidTop {
                source: 51,
                patch: 2 * (step - 8),
            },
            footprint: expanded,
            ground_y,
        };
        let eye = [q[0], f64::from(ground_y) + 1.552, q[1]];
        let cover = index.cover_on(&frame, eye, bearing).unwrap();
        let actual = cover.contact.unwrap();
        assert_eq!(actual.point[1], f64::from(ground_y));
        assert!(actual.point[2] < q[1] && expanded.lo[1] <= actual.point[2]);
        assert!(cover.rain.is_none());
        let probe = Probe {
            point: eye,
            contact: Some(Contact {
                support: DECK,
                point: actual.point,
            }),
        };
        assert_eq!(
            index
                .cover_at(&frame, probe)
                .unwrap()
                .contact
                .unwrap()
                .patch,
            actual.patch
        );
        if bits == 0xc32b2b02 {
            close(actual.point[1] - under.point[1], 0.205, 1e-6);
            let wrong = Bearing {
                ground_y: 6.25,
                ..bearing
            };
            assert_eq!(
                index.cover_on(&frame, eye, wrong).unwrap_err().kind,
                Fault::WrongContact
            );
            let tangent_only = Bearing {
                face: BearingFace::SolidTop {
                    source: 51,
                    patch: 6,
                },
                ground_y: 6.66,
                ..bearing
            };
            assert_eq!(
                index.cover_on(&frame, eye, tangent_only).unwrap_err().kind,
                Fault::MissingContact
            );
        }
    }
}

fn slit() -> Shape {
    let mut shape = Shape::floor(bounds(37., 42., -172., -168.), 0.);
    shape.plate(
        bounds(38.45, 38.72, -171., -169.),
        3.49,
        Receiver::Part(1),
        STONE,
        Roles::TOP,
    );
    shape.plate(
        bounds(38.95, 42.05, -170.24, -169.92),
        5.635,
        Receiver::Support(DECK),
        STONE,
        Roles::TOP,
    );
    shape.quad(
        [
            [38.95, 5.335, -170.24],
            [38.95, 5.335, -169.92],
            [38.95, 5.635, -169.92],
            [38.95, 5.635, -170.24],
        ],
        Receiver::Part(6),
        STONE,
        Roles::WALL,
    );
    shape
}

#[test]
fn wind_crosses_bellfoots_open_slit_and_can_hit_the_side_or_the_tread() {
    let shape = slit();
    let fixed = [shape.mesh(6)];
    let city = input(bounds(37., 42., -172., -168.), &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    assert_eq!(vertical(&index, &frame, [38.82, -170.]).material, ROAD);
    close(
        vertical(&index, &frame, [39.1, -170.]).point[1],
        5.635,
        1e-6,
    );
    let gust = |top: f64, dx: f64, dy: f64, dz: f64| {
        index
            .fall(
                &frame,
                Drop {
                    from: [38.82, top, -170.],
                    to: [38.82 + dx, top - dy, -170. + dz],
                    origin: Origin::Sky,
                },
            )
            .unwrap()
    };
    let storm = |top| gust(top, 0.359843184, 1.395, 0.104470602);
    let Fall::Hit(top) = storm(6.3) else { panic!() };
    assert_eq!(top.receiver, Receiver::Support(DECK));
    close(top.point[0], 38.991538149, 2e-6);
    close(top.point[1], 5.635, 1e-6);
    close(top.point[2], -169.950198602, 2e-6);
    let Fall::Hit(side) = storm(6.) else { panic!() };
    assert_eq!(side.receiver, Receiver::Part(6));
    close(side.point[0], 38.95, 2e-6);
    close(side.point[1], 5.496030472, 5e-6);
    assert_eq!(side.normal[1], 0.);
    assert_eq!(storm(5.6), Fall::Clear);
    assert_eq!(gust(6.3, -0.359843184, 1.395, -0.104470602), Fall::Clear);
    let Fall::Hit(thunder) = gust(6., 0.543861302, 1.445, 0.14716247) else {
        panic!()
    };
    close(thunder.point[0], 38.957376730, 2e-6);
    assert_eq!(thunder.receiver, Receiver::Support(DECK));
    // Same bypass with the direction reversed, without a new sky seed.
    let backwards = index
        .trace(
            &frame,
            [39.179843184, 4.605, -169.895529398],
            [38.82, 6., -170.],
            Ray::Rain,
        )
        .unwrap()
        .unwrap();
    close(backwards.t, 1. - side.t, 2e-12);
}

#[test]
fn bellfoot_has_two_layers_above_the_passage() {
    let area = bounds(35., 39., -169., -165.);
    let mut shape = Shape::floor(area, 0.);
    for (y, roles) in [
        (3.15, Roles::SOFFIT),
        (3.24, Roles::TOP),
        (3.95, Roles::SOFFIT),
    ] {
        shape.plate(area, y, Receiver::Part(44), TIMBER, roles);
    }
    shape.plate(area, 4.2, Receiver::Support(DECK), TIMBER, Roles::TOP);
    let fixed = [shape.mesh(2)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let p = [37.5, -167.];
    let below = index.cover_at(&frame, eye(p, GROUND, 0.)).unwrap();
    assert_eq!(below.underside.unwrap().point[1], f32_y(3.15));
    assert_eq!(below.rain.unwrap().point[1], f32_y(4.2));
    let between = index
        .cover_at(
            &frame,
            Probe {
                point: [37.5, 3.5, -167.],
                contact: None,
            },
        )
        .unwrap();
    assert_eq!(between.underside.unwrap().point[1], f32_y(3.95));
    let above = index.cover_at(&frame, eye(p, DECK, 4.2)).unwrap();
    assert!(above.underside.is_none() && above.rain.is_none());
}

#[test]
fn tallage_sloped_slate_and_private_upper_landing() {
    let area = bounds(-183., -178., 25., 34.);
    let mut shape = Shape::floor(area, 0.);
    let part = Receiver::Part(4);
    for (rise, role) in [(0., Roles::SOFFIT), (0.13075486, Roles::TOP)] {
        shape.quad(
            [
                [-181.30, 2.775 + rise, 26.16],
                [-181.30, 5.925 + rise, 31.2],
                [-179.35, 5.925 + rise, 31.2],
                [-179.35, 2.775 + rise, 26.16],
            ],
            part,
            SLATE,
            role,
        );
    }
    let landing = bounds(-181.30, -179.35, 31.2, 33.05);
    shape.plate(landing, 3.325, Receiver::Support(DECK), TIMBER, Roles::TOP);
    shape.plate(landing, 5.925, part, SLATE, Roles::SOFFIT);
    shape.plate(landing, 6.045, part, SLATE, Roles::TOP);
    let fixed = [shape.mesh(4)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let lower = index
        .cover_at(&frame, eye([-180.55, 28.4], GROUND, 0.))
        .unwrap();
    close(lower.underside.unwrap().point[1], 4.175, 2e-6);
    close(lower.rain.unwrap().point[1], 4.30575486, 2e-6);
    let upper = index
        .cover_at(&frame, eye([-180.55, 31.9], DECK, 3.325))
        .unwrap();
    close(upper.underside.unwrap().point[1], 5.925, 1e-6);
    close(upper.rain.unwrap().point[1], 6.045, 1e-6);
    // The old interval [-182,-180) extends too far west and ends early.
    assert_eq!(vertical(&index, &frame, [-181.5, 28.4]).material, ROAD);
    assert_eq!(vertical(&index, &frame, [-179.5, 28.4]).material, SLATE);
}
