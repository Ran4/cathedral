use super::*;

const HOUSE: Bounds = Bounds {
    lo: [170., -458.],
    hi: [185., -452.],
};

// The three pairs are independent physical inputs. A and B use a rigid
// example datum at the stair foot and a street measured at the gallery.
// A flat pad under the treads keeps this cut independent of street design.
fn gallery(d: f64, street: f64) -> Shape {
    let mut scene = Shape::floor(bounds(170., 177.04, -458., -452.), d);
    scene.quad(
        [
            [177.04, d, -458.],
            [177.04, d, -452.],
            [178.5, street, -452.],
            [178.5, street, -458.],
        ],
        Receiver::Support(GROUND),
        ROAD,
        Roles::TOP,
    );
    scene.plate(
        bounds(178.5, 185., -458., -452.),
        street,
        Receiver::Support(GROUND),
        ROAD,
        Roles::TOP,
    );
    for i in 0..18 {
        let x = 172. + 0.28 * f64::from(i);
        scene.plate(
            bounds(x, x + 0.28, -454., -452.6),
            d + 0.175 * f64::from(i + 1),
            Receiver::Support(DECK),
            STONE,
            Roles::TOP,
        );
    }
    scene.plate(
        bounds(177.04, 184., -458., -452.6),
        d + 3.15,
        Receiver::Support(DECK),
        TIMBER,
        Roles::TOP,
    );
    scene.plate(
        bounds(177.04, 184., -454., -452.6),
        d + 3.,
        Receiver::Part(1),
        TIMBER,
        Roles::SOFFIT,
    );
    scene.plate(
        bounds(177.04, 184., -452.68, -452.6),
        d + 4.15,
        Receiver::Part(2),
        TIMBER,
        Roles::TOP,
    );
    scene.plate(
        bounds(177.95, 179.05, -454.15, -453.85),
        d + 5.35,
        Receiver::Part(3),
        STONE,
        Roles::SOFFIT,
    );
    scene.plate(
        bounds(172., 184., -458., -453.85),
        d + 6.,
        Receiver::Part(4),
        TIMBER,
        Roles::SOFFIT,
    );
    // Upper plane through the west half of the 0.20 m thick slate pitch.
    let ridge = d + 7.8560456257;
    let edge = ridge - 1.5;
    scene.quad(
        [
            [172., ridge, -458.],
            [172., edge, -453.75],
            [184., edge, -453.75],
            [184., ridge, -458.],
        ],
        Receiver::Part(5),
        SLATE,
        Roles::TOP,
    );
    scene
}

#[test]
fn same_xz_at_street_and_gallery_then_hall_and_back_n_a_b() {
    for (d, street, clearance) in [
        (0., 0., 1.198),
        (8.741766428, 8.647031021, 1.292735407),
        (11.972931311, 12.302314173, 0.868617138),
    ] {
        let scene = gallery(d, street);
        let fixed = [scene.mesh(1)];
        let city = input(HOUSE, &fixed);
        let index = prepare(&city).unwrap();
        let frame = Frame::new(&city, 0);
        let same = [178.5, -453.3];
        let high = d + 3.15;
        let outside = [178.5, -452.];
        assert_eq!(vertical(&index, &frame, outside).material, ROAD);
        let low = index.cover_at(&frame, eye(same, GROUND, street)).unwrap();
        close(
            low.underside.unwrap().point[1] - street - 1.802,
            clearance,
            2e-6,
        );
        assert_eq!(low.rain.unwrap().point[1], f32_y(high));
        assert_eq!(low.contact.unwrap().material, ROAD);
        assert_eq!(
            index.wet_surface(&frame, GROUND, same).unwrap().blocker,
            low.rain
        );
        let hidden = index
            .fall(&frame, sky(same, street + 1.9, street + 0.2))
            .unwrap();
        assert!(matches!(
            hidden,
            Fall::Occluded(Hit {
                receiver: Receiver::Support(DECK),
                ..
            })
        ));
        let mut scratch = WaitingScratch::default();
        for (start, level, ground, dry) in [
            (same, GROUND, street, true),
            (outside, GROUND, street, false),
            (same, DECK, high, false),
            ([178.5, -454.8], DECK, high, true),
            (same, GROUND, street, true),
        ] {
            // The outside sample is on the map limit. Move the body inside
            // the cut while keeping the receiver and its open sky.
            let p = if start == outside {
                [178.5, -452.36]
            } else {
                start
            };
            let waiting = index
                .waiting_cover(&frame, body(p, level, ground), DOWN, &mut scratch)
                .unwrap();
            assert_eq!(waiting.leak.is_none(), dry);
            assert!(waiting.unsupported.is_none());
        }
        for i in (0..18).chain((0..18).rev()) {
            let p = [172.14 + f64::from(i) * 0.28, -453.3];
            let tread = index.wet_surface(&frame, DECK, p).unwrap();
            assert_eq!(tread.surface.point[1], f32_y(d + 0.175 * f64::from(i + 1)));
            assert_eq!(tread.surface.material, STONE);
            assert!(tread.blocker.is_none());
        }
        let upper = index.cover_at(&frame, eye(same, DECK, high)).unwrap();
        assert!(upper.rain.is_none() && upper.underside.is_none());
        assert_eq!(upper.contact.unwrap().face, low.rain.unwrap().face);
        assert_eq!(
            vertical(&index, &frame, [178.5, -452.64]).point[1],
            f32_y(d + 4.15)
        );
        for (z, ceiling, top) in [(-454., 5.35, 6.444280920), (-454.8, 6., 6.726633861)] {
            let p = [178.5, z];
            let cover = index.cover_at(&frame, eye(p, DECK, high)).unwrap();
            assert_eq!(cover.underside.unwrap().point[1], f32_y(d + ceiling));
            let hit = vertical(&index, &frame, p);
            close(hit.point[1], d + top, 2e-6);
            assert_eq!(hit.material, SLATE);
        }
    }
}

fn leaf(open: bool) -> Shape {
    // dev_door_a, hinge (177.95,-454), 1.10 m jamb separation,
    // 0.03 m clearances and the incident side of the 0.06 m leaf.
    let mut s = Shape::default();
    let (a, b) = if open {
        ([177.98, -454.03], [177.98, -455.07])
    } else {
        ([177.98, -453.97], [179.02, -453.97])
    };
    s.quad(
        [
            [a[0], 3.18, a[1]],
            [b[0], 3.18, b[1]],
            [b[0], 5.32, b[1]],
            [a[0], 5.32, a[1]],
        ],
        Receiver::Part(81),
        TIMBER,
        Roles::WALL,
    );
    s
}

#[test]
fn rotating_a_real_leaf_changes_upwind_exposure_but_preserves_the_roof() {
    let house = gallery(0., 0.);
    let fixed = [house.mesh(1)];
    let shut = leaf(false);
    let open = leaf(true);
    let slots = [Opening {
        envelope: bounds(177.9, 179.1, -455.1, -453.9),
        initial: shut.mesh(81),
    }];
    let mut city = input(HOUSE, &fixed);
    city.openings = &slots;
    let mut index = prepare(&city).unwrap();
    let initial = index.stats();
    let p = [178.5, -454.8];
    let mut scratch = WaitingScratch::default();
    for generation in 0..=2 {
        let frame = Frame::new(&city, generation);
        let closed = generation != 1;
        for kind in [Ray::Light, Ray::Rain] {
            let through = index
                .trace(&frame, [178.5, 4.4, -453.5], [178.5, 4.2, -454.8], kind)
                .unwrap();
            let across = index
                .trace(&frame, [178.5, 4.4, -454.8], [177.8, 4.2, -454.8], kind)
                .unwrap();
            assert_eq!(through.map(|h| h.face.source), closed.then_some(81));
            assert_eq!(across.map(|h| h.face.source), (!closed).then_some(81));
        }
        let wait = body(p, DECK, 3.15);
        let vertical = index
            .waiting_cover(&frame, wait, DOWN, &mut scratch)
            .unwrap();
        assert!(vertical.leak.is_none());
        let wind = [0., -0.2, -1.25];
        let lateral = index
            .waiting_cover(&frame, wait, wind, &mut scratch)
            .unwrap();
        assert_eq!(lateral.leak.is_none(), closed);
        assert!(matches!(
            index.fall(&frame, sky(p, 5., 4.)).unwrap(),
            Fall::Occluded(Hit {
                material: SLATE,
                ..
            })
        ));
        if generation == 2 {
            break;
        }
        let changed = if closed { open.mesh(81) } else { shut.mesh(81) };
        let stats = index.update(&frame, &[changed]).unwrap();
        assert_eq!(
            (stats.changed, stats.triangles, stats.generation),
            (1, 2, generation + 1)
        );
        assert_eq!(index.stats(), initial);
        assert_eq!(
            index.cover_at(&frame, eye(p, DECK, 3.15)).unwrap_err().kind,
            Fault::StaleGeneration
        );
    }
}
