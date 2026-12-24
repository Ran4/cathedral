use super::*;
use bevy::math::DVec3;

/// Independent oracle for individual poses: actually clip a 3D polygon at
/// all four sides. The production solve uses affine separating axes instead.
fn clipped(corners: [[f32; 3]; 3], q: DVec2) -> Option<(f64, f64)> {
    let mut polygon = corners.map(|a| Vec3::from_array(a).as_dvec3()).to_vec();
    let r = f64::from(expansion().x);
    for (axis, centre) in [(0, q.x), (2, q.y)] {
        for sign in [1., -1.] {
            let input = std::mem::take(&mut polygon);
            let mut a = *input.last()?;
            let s = |v: DVec3| r - sign * (v[axis] - centre);
            for b in input {
                if (s(a) > 0.) != (s(b) > 0.) {
                    polygon.push(a + (b - a) * (s(a) / (s(a) - s(b))));
                }
                if s(b) > 0. {
                    polygon.push(b);
                }
                a = b;
            }
        }
    }
    let a = *polygon.first()?;
    let area: f64 = polygon
        .windows(2)
        .map(|p| (p[0] - a).cross(p[1] - a).y)
        .sum();
    if area <= 0. {
        return None;
    }
    Some(
        polygon
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.y), hi.max(p.y))
            }),
    )
}

pub(super) fn oracle(street: &StreetSurface, support: SupportId, xz: Vec2) -> Option<f32> {
    let q = xz.as_dvec2();
    let r = DVec2::splat(f64::from(expansion().x));
    let mut top: Option<f64> = None;
    street.visit_bounds(support, (q - r).to_array(), (q + r).to_array(), |id| {
        let corners = street.triangles()[id as usize]
            .corners
            .map(|k| street.vertices()[k as usize]);
        if let Some((_, hi)) = clipped(corners, q) {
            top = Some(top.map_or(hi, |old| old.max(hi)));
        }
    });
    top.map(|y| (y + f64::from(expansion().y)) as f32)
}

#[test]
fn moving_face_extrema_match_clipped_polygons_including_edge_only_overlap() {
    let triangles = [
        [[-1., 2., -1.], [-1., 2.2, 1.], [1., 2.1, 0.]],
        [[-0.8, 9., -0.05], [0.8, 9.3, 0.06], [0.75, 9.2, -0.05]],
        [[-0.05, -5., 0.], [-0.05, -5.1, 0.09], [0.05, -5.05, 0.]],
        [[-0.62, 0.75, 0.1], [0.35, 0.68, 0.77], [0.9, 0.82, -0.47]],
    ];
    let e = f64::from(expansion().y);
    for xyz in triangles {
        let p = Panel::new(xyz);
        for (start, d) in [
            (DVec2::new(-1.5, 0.1), DVec2::new(3., -0.13)),
            (DVec2::new(0.7, 1.7), DVec2::new(-1.5, -3.3)),
            (DVec2::new(0., 0.1), DVec2::ZERO),
        ] {
            let band = p.band(0, start, d).unwrap();
            let mut pieces = vec![];
            let owner = Footing {
                support: ROAD,
                bearing: Face::Triangle(0),
                via: None,
            };
            band.emit(owner, &mut pieces);
            for k in 0..=127 {
                let t = f64::from(k) / 127.;
                let q = start + d * t;
                let expected = clipped(xyz, q);
                if let Some((lo, hi)) = expected {
                    assert!(band.time.lo <= t && t <= band.time.hi, "{xyz:?} {q:?}");
                    assert!((band.lower(t) - (lo - e)).abs() < 1e-10, "{q:?} {lo}");
                    assert!((band.upper(t) - (hi + e)).abs() < 1e-10, "{q:?} {hi}");
                    assert!(pieces.iter().any(|p| p.time.lo <= t
                        && t <= p.time.hi
                        && (p.line.at(t) - (hi + e)).abs() < 1e-10));
                } else {
                    assert!(t <= band.time.lo || t >= band.time.hi);
                }
            }
        }
    }
}

#[test]
fn height_point_footprint_eye_and_head_are_distinct() {
    let ring = rectangle([-8., -8.], [8., 8.]);
    let q = vec2(5., -2.);
    let f = Fixture::new(tile(&ring, 1., slope), CollisionWorld::default());
    let scene = f.scene();
    let sample = scene.street.point_on(ROAD, [5., -2.]).unwrap();
    let s = bearing(&scene, q, ROAD, &mut Scratch::default())
        .unwrap()
        .unwrap();
    near(sample.world_y as f32, 3.24, 0.000001);
    near(s.body_y, 4.16312, 0.000001);
    near(s.body_y + EYE_OFFSET, 4.81312, 0.000001);
    near(s.body_y + expansion().y, 5.06512, 0.000001);
    let mut world = CollisionWorld::default();
    world.add_box(vec3(4., 5.055, -3.), vec3(6., 5.3, -1.));
    let roof = Fixture::new(tile(&ring, 1., slope), world);
    assert!(sample.world_y as f32 + 2. * expansion().y < 5.055);
    assert!(matches!(
        bearing(&roof.scene(), q, ROAD, &mut Scratch::default()),
        Err(Fault::Occupied(Source::Solid(Collider::Box(0), _)))
    ));
}

#[test]
fn a_short_tick_hits_a_ceiling_on_an_interior_crest_that_all_corners_miss() {
    let ridge = |[x, z]: Xz| {
        [
            3. - (x.abs() + z.abs()) / 16.,
            -x.signum() / 16.,
            -z.signum() / 16.,
        ]
    };
    let ring = rectangle([-2., -2.], [2., 2.]);
    let mut world = CollisionWorld::default();
    world.add_box(vec3(-1., 4.803, -1.), vec3(1., 5., 1.));
    // Both crests are edges of the mesh with this spacing.
    let f = Fixture::new(tile(&ring, 2., ridge), world);
    let scene = f.scene();
    let a = vec2(0.375, 0.3125);
    let b = vec2(a.y, a.x);
    assert!((b - a).length() < controller::RUN_SPEED * DT);
    for q in [a, b] {
        let pose = Pose::on(&scene, q, ROAD);
        near(pose.at.y + expansion().y, 4.8025625, 0.000001);
    }
    let mid = (a + b) * 0.5;
    for offset in [
        Vec2::ZERO,
        Vec2::ONE,
        Vec2::NEG_ONE,
        vec2(1., -1.),
        vec2(-1., 1.),
    ] {
        let q = mid + offset * expansion().x;
        assert!(ridge(q.as_dvec2().to_array())[0] + 2. * f64::from(expansion().y) < 4.803);
    }
    assert!(matches!(
        bearing(&scene, mid, ROAD, &mut Scratch::default()),
        Err(Fault::Occupied(_))
    ));
    for (from, to) in [(a, b), (b, a)] {
        let start = Pose::on(&scene, from, ROAD);
        let out = start.walk(&scene, to - from, &mut Scratch::default());
        let hit = out.hit.unwrap();
        assert_eq!(hit.source, Source::Solid(Collider::Box(0), None));
        assert_eq!(hit.normal, Vec3::NEG_Y);
        near(hit.time, 0.112, 0.002);
        assert!(out.movement.contacts.ceiling && out.movement.contacts.ground);
        assert!(out.movement.position.y + expansion().y <= 4.803001);
        assert_ne!(out.movement.position.xz(), to);
    }
}

fn layers(y: f64, hole: bool) -> StreetSurface {
    let ring = rectangle([-4., -4.], [4., 4.]);
    let opening = [[-1., -1.], [-1., 1.], [1., 1.], [1., -1.], [-1., -1.]];
    let above = rectangle([-3., -3.], [3., 3.]);
    let holes: &[&[EdgeRef]] = &[&[EdgeRef::forward(2)]];
    let edges = [
        edge(1, &ring, EdgeKind::Limit),
        edge(3, &above, EdgeKind::Limit),
        edge(2, &opening, EdgeKind::Hole),
    ];
    StreetSurface::build(
        &StreetInput {
            patches: &[
                patch(1, ROAD, &[EdgeRef::forward(1)], 1.),
                Patch {
                    profile: Profile::Level { world_y: y + 4. },
                    holes: if hole { holes } else { &[] },
                    ..patch(2, DECK, &[EdgeRef::forward(3)], 0.8)
                },
            ],
            edges: if hole { &edges } else { &edges[..2] },
            ..Default::default()
        },
        |_| Some([y, 0., 0.]),
    )
    .unwrap()
}

#[test]
fn the_same_xz_can_have_two_high_or_two_low_floors_and_an_underside() {
    for base in [-12., 0., 0.079, 0.081, 0.11, 0.80, 5.3, 8.1, 16.4] {
        let f = Fixture::new(layers(base, false), CollisionWorld::default());
        let scene = f.scene();
        for support in [ROAD, DECK] {
            let start = Pose::on(&scene, vec2(-1., 0.2), support);
            let end = start.to(&scene, vec2(1., -0.2));
            assert_eq!(end.foot.support, support);
            assert_eq!(end.at.y, start.at.y);
        }
        let bottom = Pose::on(&scene, Vec2::ZERO, ROAD);
        let top = Pose::on(&scene, Vec2::ZERO, DECK);
        near(top.at.y - bottom.at.y, 4., 0.000002);
        let up = airborne(&scene, bottom.at, Vec3::Y * 6., Mode::Fly);
        assert!(up.movement.contacts.ceiling && up.footing.is_none());
        near(
            up.movement.position.y + expansion().y,
            base as f32 + 4.,
            0.000002,
        );
        let fall = airborne(
            &scene,
            top.at + Vec3::Y,
            Vec3::NEG_Y * 8.,
            Mode::Fall(Some(ROAD)),
        );
        assert_eq!(fall.footing.unwrap().support, DECK);
        assert_eq!(fall.movement.position, top.at);
        let fly = airborne(&scene, bottom.at + Vec3::Y, Vec3::NEG_Y * 2., Mode::Fly);
        assert!(!fly.movement.contacts.ground && fly.footing.is_none());
        assert_eq!(fly.movement.position, bottom.at);
    }
}

#[test]
fn last_corner_releases_over_a_hole_and_only_a_physical_hit_ends_the_fall() {
    let f = Fixture::new(layers(5., true), CollisionWorld::default());
    let scene = f.scene();
    let deck = Pose::on(&scene, vec2(-1.2, 0.), DECK);
    let rim = deck.to(&scene, vec2(-0.66, 0.));
    assert!(scene.street.point_on(DECK, [-0.66, 0.]).is_none());
    assert!(
        bearing(&scene, Vec2::ZERO, DECK, &mut Scratch::default())
            .unwrap()
            .is_none()
    );
    let out = rim.walk(&scene, vec2(0.10, 0.), &mut Scratch::default());
    assert!(out.footing.is_none() && !out.movement.contacts.ground);
    assert!(
        out.movement.position.y < rim.at.y && out.movement.position.y > rim.at.y + GRAVITY_STEP
    );
    let land = airborne(
        &scene,
        out.movement.position,
        Vec3::NEG_Y * 6.,
        Mode::Fall(Some(DECK)),
    );
    assert_eq!(land.footing.unwrap().support, ROAD);
    near(land.movement.position.y, 5. + expansion().y, 0.000001);
}
