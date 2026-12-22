use super::*;

fn bread() -> Shape {
    let mut scene = Shape::floor(bounds(-25., -5., 240., 260.), 0.012);
    let at = |i: i32, j: i32| {
        let u = f64::from(i) / 8. - 1.;
        let v = f64::from(j) / 3. - 1.;
        [
            -14. + 3.2 * u,
            2.64 + 0.27 * u * u + 0.10 * v * v,
            250. + 2.4 * v,
        ]
    };
    for i in 0..16 {
        for j in 0..6 {
            scene.quad(
                [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)],
                Receiver::Part(16),
                CANVAS,
                Roles::SHEET,
            );
        }
    }
    scene
}

#[test]
fn bread_cloth_f32_edge_and_real_panel_chord() {
    let s = bread();
    let fixed = [s.mesh(44)];
    let city = input(bounds(-25., -5., 240., 260.), &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let edge = 247.6_f32;
    for (z, material) in [
        (edge.next_down(), ROAD),
        (edge, CANVAS),
        (edge.next_up(), CANVAS),
    ] {
        assert_eq!(
            vertical(&index, &frame, [-14., f64::from(z)]).material,
            material
        );
    }
    // Previous smooth sheet is 2.643832465 m. A real triangle interpolates
    // between tied panel corners and is about 3.832 mm higher here.
    let hit = vertical(&index, &frame, [-13.8, 250.4]);
    close(hit.point[1], 2.64766493056, 1e-6);
    let mut scratch = WaitingScratch::default();
    for (z, dry) in [
        (247.6, false),
        (247.94, false),
        (247.96, true),
        (250., true),
    ] {
        let waiting = index
            .waiting_cover(&frame, body([-14., z], GROUND, 0.012), DOWN, &mut scratch)
            .unwrap();
        assert_eq!(waiting.leak.is_none(), dry);
    }
}

#[test]
fn low_sun_uses_the_light_direction_independently_of_rain() {
    let s = bread();
    let fixed = [s.mesh(44)];
    let city = input(bounds(-25., -5., 240., 260.), &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    // 17:00, latitude 48°, declination 23.44°, actual light at 500 m
    // aimed toward (0,0,40). Only the bread sheet is included in this cut.
    let sunlight = |x: f64| {
        index
            .trace(
                &frame,
                [x, 0.042, 250.],
                [x - 1.949839385 * 6., 6.042, 250. - 0.373382656 * 6.],
                Ray::Light,
            )
            .unwrap()
    };
    assert_eq!(vertical(&index, &frame, [-10.5, 250.]).material, ROAD);
    let shadow = sunlight(-10.5).unwrap();
    assert_eq!(shadow.material, CANVAS);
    close(shadow.point[0], -15.766772087, 4e-6);
    close(shadow.point[1], 2.743131245, 2e-6);
    close(shadow.point[2], 248.991444441, 3e-6);
    assert_eq!(vertical(&index, &frame, [-16., 250.]).material, CANVAS);
    assert!(sunlight(-16.).is_none());
}

#[test]
fn glass_and_a_light_only_screen_have_independent_roles() {
    let area = bounds(-3., 3., -3., 3.);
    let mut s = Shape::floor(area, 0.);
    s.plate(
        area,
        3.,
        Receiver::Part(1),
        10,
        Roles {
            light: false,
            ..Roles::SHEET
        },
    );
    s.plate(
        area,
        4.,
        Receiver::Part(2),
        11,
        Roles {
            light: true,
            ..Default::default()
        },
    );
    let fixed = [s.mesh(22)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let p = [0., 0.];
    let actual = index.cover_at(&frame, eye(p, GROUND, 0.)).unwrap();
    assert_eq!(actual.underside.unwrap().material, 10);
    assert_eq!(actual.rain.unwrap().material, 10);
    for (kind, y) in [(Ray::Rain, 3.), (Ray::Light, 4.)] {
        let ray = index
            .trace(&frame, [0., 1., 0.], [0.2, 5., -0.1], kind)
            .unwrap()
            .unwrap();
        close(ray.point[1], y, 1e-12);
    }
}
