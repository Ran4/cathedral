use super::*;

fn aperture(shape: &mut Shape, y: f64, receiver: Receiver<Level>) {
    let roles = if receiver == Receiver::Support(GROUND) {
        Roles::TOP
    } else {
        Roles::SHEET
    };
    for r in [
        bounds(-1., 0.108, -1., 1.),
        bounds(0.116, 1., -1., 1.),
        bounds(0.108, 0.116, -1., 0.132),
        bounds(0.108, 0.116, 0.142, 1.),
    ] {
        shape.plate(r, y, receiver, STONE, roles);
    }
}

#[test]
fn no_centre_or_corner_probe_detects_the_interior_opening() {
    let area = bounds(-1., 1., -1., 1.);
    let mut scene = Shape::floor(area, 0.);
    aperture(&mut scene, 3., Receiver::Part(1));
    let fixed = [scene.mesh(40)];
    let mut lid = Shape::default();
    lid.plate(
        bounds(0.108, 0.116, 0.132, 0.142),
        3.,
        Receiver::Part(2),
        TIMBER,
        Roles::SHEET,
    );
    let absent = Shape::default();
    let slots = [Opening {
        envelope: area,
        initial: absent.mesh(41),
    }];
    let mut city = input(area, &fixed);
    city.openings = &slots;
    let mut index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    for p in [
        [0., 0.],
        [-0.35, -0.35],
        [0.35, -0.35],
        [-0.35, 0.35],
        [0.35, 0.35],
    ] {
        assert!(
            index
                .wet_surface(&frame, GROUND, p)
                .unwrap()
                .blocker
                .is_some()
        );
    }
    let mut scratch = WaitingScratch::default();
    let wait = body([0., 0.], GROUND, 0.);
    let before = index
        .waiting_cover(&frame, wait, DOWN, &mut scratch)
        .unwrap();
    let [x, y, z] = before.leak.unwrap();
    assert!(x > 0.108 && x < 0.116 && z > 0.132 && z < 0.142);
    assert_eq!(y, wait.top_y);
    assert_eq!(vertical(&index, &frame, [x, z]).material, ROAD);
    assert!(before.unsupported.is_none());
    let update = index.update(&frame, &[lid.mesh(41)]).unwrap();
    let frame = Frame::new(&city, update.generation);
    let after = index
        .waiting_cover(&frame, wait, DOWN, &mut scratch)
        .unwrap();
    assert!(after.leak.is_none());
    assert_eq!(vertical(&index, &frame, [x, z]).material, TIMBER);
    let bytes = scratch.buffer_bytes();
    assert_eq!(
        index
            .waiting_cover(&frame, wait, DOWN, &mut scratch)
            .unwrap(),
        after
    );
    assert_eq!(scratch.buffer_bytes(), bytes);
}

#[test]
fn a_dry_body_can_still_straddle_a_hole_in_its_support() {
    let area = bounds(-1., 1., -1., 1.);
    let mut scene = Shape::default();
    aperture(&mut scene, 0., Receiver::Support(GROUND));
    scene.plate(area, 3., Receiver::Part(1), TIMBER, Roles::SHEET);
    let fixed = [scene.mesh(32)];
    let mut city = input(area, &fixed);
    city.column = &|[x, z]| {
        if x > 0.108 && x < 0.116 && z > 0.132 && z < 0.142 {
            Column::Hole
        } else {
            Column::Required(GROUND)
        }
    };
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let wait = body([0., 0.], GROUND, 0.);
    let result = index
        .waiting_cover(&frame, wait, DOWN, &mut WaitingScratch::default())
        .unwrap();
    assert!(result.leak.is_none());
    let p = result.unsupported.unwrap();
    assert_eq!((city.column)(p), Column::Hole);
    assert_eq!(
        index.wet_surface(&frame, GROUND, p).unwrap_err().kind,
        Fault::MissingContact
    );
}

#[test]
fn edge_crossings_between_vertices_can_enclose_a_tiny_triangular_gap() {
    let area = bounds(-2., 2., -2., 2.);
    for c in [0.211, 0.202] {
        let mut scene = Shape::floor(area, 0.);
        scene.plate(
            bounds(-1., 0.13, -1., 1.),
            3.,
            Receiver::Part(1),
            STONE,
            Roles::SHEET,
        );
        scene.plate(
            bounds(-1., 1., -1., 0.074),
            4.,
            Receiver::Part(2),
            STONE,
            Roles::SHEET,
        );
        scene.quad(
            [
                [-1., 5., c + 1.],
                [-1., 5., 2.],
                [2., 5., 2.],
                [2., 5., c - 2.],
            ],
            Receiver::Part(3),
            STONE,
            Roles::SHEET,
        );
        let fixed = [scene.mesh(1)];
        let city = input(area, &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        let result = index
            .waiting_cover(
                &frame,
                body([0., 0.], GROUND, 0.),
                DOWN,
                &mut WaitingScratch::default(),
            )
            .unwrap();
        assert_eq!(result.leak.is_some(), c > 0.13 + 0.074);
        if let Some([x, _, z]) = result.leak {
            assert!(x > 0.13 && z > 0.074 && x + z < c);
            assert_eq!(vertical(&index, &frame, [x, z]).material, ROAD);
        }
    }
}

#[test]
fn side_rain_reaches_a_leg_through_a_slot_below_a_dry_top() {
    let area = bounds(-6., 6., -2., 2.);
    let mut s = Shape::floor(area, 0.);
    s.plate(
        bounds(-1., 1., -1., 1.),
        2.25,
        Receiver::Part(8),
        TIMBER,
        Roles::SHEET,
    );
    for (x, a, b) in [(-0.9, 0., 1.21), (-0.9, 1.23, 2.25), (0.9, 0., 2.25)] {
        s.quad(
            [[x, a, -1.], [x, a, 1.], [x, b, 1.], [x, b, -1.]],
            Receiver::Part(3),
            TIMBER,
            Roles::WALL,
        );
    }
    let fixed = [s.mesh(9)];
    let city = input(area, &fixed);
    let index = prepare(&city).unwrap();
    let frame = Frame::new(&city, 0);
    let mut scratch = WaitingScratch::default();
    let b = body([0., 0.], GROUND, 0.);
    for rain in [DOWN, [-3., -3., 0.]] {
        assert!(
            index
                .waiting_cover(&frame, b, rain, &mut scratch)
                .unwrap()
                .leak
                .is_none()
        );
    }
    let rain = [3., -3., 0.];
    let p = index
        .waiting_cover(&frame, b, rain, &mut scratch)
        .unwrap()
        .leak
        .unwrap();
    assert_eq!(p[0], -0.35);
    assert!(p[1] > 0.66 && p[1] < 0.68);
    assert!(
        index
            .trace(&frame, [p[0] - 3., p[1] + 3., p[2]], p, Ray::Rain)
            .unwrap()
            .is_none()
    );
    assert!(frame.take_cost().projected > 0);
}
