//! Corners narrower than a right angle, where a move off one wall leads into
//! the other. At least one of the two walls is not parallel to an axis. Last
//! come stones with a side that is almost, but not quite, parallel to one.
use super::*;

/// One tick at walking speed.
const STRIDE_M: f64 = 8. / 120.;
const FALL_M: f32 = -22. / (120. * 120.);
const PLACES: [DVec2; 3] = [
    DVec2::new(3.3, 47.2),
    DVec2::new(-150.1, 135.8),
    DVec2::new(246.5, -147.5),
];
const ANGLES: [f64; 5] = [15., 30., 45., 60., 75.];
/// Away from the way straight into the corner.
const HEADINGS: [f64; 4] = [-60., -20., 20., 60.];
const GRADE: DVec2 = DVec2::new(0.04, -0.02);
/// f32 can round a body this deep into an oblique side.
const DEEP_M: f64 = 5e-5;

/// Even ground around a place.
fn street(place: DVec2, y: f64, grade: DVec2) -> StreetSurface {
    let (lo, hi) = ((place - 12.).floor(), (place + 12.).ceil());
    let ring = [
        [lo.x, lo.y],
        [hi.x, lo.y],
        [hi.x, hi.y],
        [lo.x, hi.y],
        [lo.x, lo.y],
    ];
    paved(&ring, place, y, grade)
}

/// Even ground inside a ring, with the height `y` at a place.
fn paved(ring: &[[f64; 2]], place: DVec2, y: f64, grade: DVec2) -> StreetSurface {
    StreetSurface::build(
        &StreetInput {
            patches: &[Patch {
                id: 1,
                support: ROAD,
                outer: &[EdgeRef::forward(1)],
                holes: &[],
                profile: Profile::Ground,
                spacing_m: 1.,
            }],
            edges: &[Boundary {
                id: 1,
                xz: ring,
                kind: EdgeKind::Limit,
            }],
            ..Default::default()
        },
        |[x, z]| {
            let h = y + grade.dot(DVec2::new(x, z) - place);
            Some([h, grade.x, grade.y])
        },
    )
    .unwrap()
}

fn stand(street: StreetSurface, world: CollisionWorld) -> Host {
    let mut host = Host::new(street, world);
    host.bindings.classify(|_| Below::Solid);
    let boxes = (0..host.world.boxes.len()).map(Collider::Box);
    let prisms = (0..host.world.convex_prisms.len()).map(Collider::Prism);
    let keys = boxes.chain(prisms).collect::<Vec<_>>();
    for (id, key) in keys.into_iter().enumerate() {
        host.bind(key, id as u32, None);
    }
    host
}

fn turned(v: DVec2, degrees: f64) -> DVec2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    DVec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

/// Two walls whose sides pass through one place and face a corner between
/// them. The first can be a box, the second is always oblique.
struct Corner {
    place: DVec2,
    out: [DVec2; 2],
    degrees: f64,
}

impl Corner {
    fn all() -> Vec<Self> {
        let mut all = Vec::new();
        for place in PLACES {
            for first in [DVec2::X, DVec2::NEG_Y, turned(DVec2::X, 25.)] {
                for degrees in ANGLES {
                    for side in [1., -1.] {
                        all.push(Self {
                            place,
                            out: [first, turned(first, (180. - degrees) * side)],
                            degrees,
                        });
                    }
                }
            }
        }
        all
    }

    fn walls(&self) -> CollisionWorld {
        let mut world = CollisionWorld::default();
        for n in self.out {
            let along = n.perp();
            let corners = [(-12., 0.), (12., 0.), (12., 0.4), (-12., 0.4)]
                .map(|(s, q): (f64, f64)| (self.place + along * s - n * q).as_vec2());
            if n.x == 0. || n.y == 0. {
                let lo = corners[0].min(corners[2]);
                let hi = corners[0].max(corners[2]);
                world.add_box(vec3(lo.x, -4., lo.y), vec3(hi.x, 5., hi.y));
            } else {
                world.add_convex_prism(&corners.map(|p| p.to_array()), -4., 5.);
            }
        }
        assert_eq!(world.boxes.len() + world.convex_prisms.len(), 2);
        world
    }

    /// The ground between the walls alone, eight metres out along each.
    fn street(&self, grade: DVec2) -> StreetSurface {
        let middle = self.out[0] + self.out[1];
        let [mut a, mut b] = self.out.map(|n| {
            let along = n.perp();
            self.place + along * along.dot(middle).signum() * 8.
        });
        if (a - self.place).perp_dot(b - self.place) < 0. {
            (a, b) = (b, a);
        }
        let ring = [self.place, a, b, self.place].map(|p| p.to_array());
        paved(&ring, self.place, 0., grade)
    }

    /// How far a centre is from the two expanded sides.
    fn gaps(&self, at: Vec3) -> [f64; 2] {
        self.out
            .map(|n| n.dot(at.xz().as_dvec2() - self.place) - reach(n))
    }

    /// A tenth of a metre from both sides, and the way straight in.
    fn start(&self) -> (Vec2, DVec2) {
        let [a, b] = self.out;
        let apex = (b.perp() * -reach(a) + a.perp() * reach(b)) / a.perp_dot(b);
        let middle = (a + b).normalize();
        let far = 0.1 / (self.degrees * 0.5).to_radians().sin();
        ((self.place + apex + middle * far).as_vec2(), -middle)
    }

    /// Half a second with one heading. Returns the nearest the body came to
    /// a side, or what went wrong.
    fn walk(&self, host: &Host, grade: DVec2, heading: f64, airborne: bool) -> Result<f64, String> {
        let scene = host.scene();
        let mut scratch = Scratch::default();
        let (from, inward) = self.start();
        let way = turned(inward, heading) * STRIDE_M;
        let first = column(&scene, from, ROAD, &mut scratch).unwrap().standing;
        let mut at = centre(from, first.body_y);
        let mut mode = Mode::Walk(first.footing);
        let mut delta = centre(way.as_vec2(), FALL_M);
        if airborne {
            at.y += 1.;
            delta.y = 0.;
            mode = Mode::Fall(None);
        }
        let mut nearest = f64::MAX;
        for tick in 0..60 {
            let out = solve(&scene, Motion { at, delta, mode }, &mut scratch)
                .map_err(|fault| format!("tick {tick} at {at:?}: {fault:?}"))?;
            at = out.movement.position;
            if !airborne {
                let foot = out
                    .footing
                    .ok_or_else(|| format!("tick {tick} at {at:?}: off the street"))?;
                let ground =
                    f64::from(first.body_y) + grade.dot(at.xz().as_dvec2() - from.as_dvec2());
                if (f64::from(at.y) - ground).abs() > 1e-4 {
                    return Err(format!("tick {tick} at {at:?}: not at {ground}"));
                }
                mode = Mode::Walk(foot);
            } else if out.footing.is_some() {
                return Err(format!("tick {tick} at {at:?}: landed"));
            }
            nearest = self.gaps(at).into_iter().fold(nearest, f64::min);
        }
        Ok(nearest)
    }

    /// What went wrong on a walk that should meet a side and stay out of both.
    fn fault(&self, host: &Host, grade: DVec2, heading: f64, airborne: bool) -> Option<String> {
        let fault = match self.walk(host, grade, heading, airborne) {
            Ok(near) if near < -DEEP_M => format!("{near} from a side"),
            Ok(near) if near > 0.001 => format!("never nearer than {near}"),
            Ok(_) => return None,
            Err(fault) => fault,
        };
        let Self {
            place,
            out,
            degrees,
        } = self;
        Some(format!(
            "{degrees} degrees at {place}, sides {out:?}, grade {grade}, heading {heading}, airborne {airborne}: {fault}"
        ))
    }

    /// A quarter of a second straight in, then as long out along one side
    /// while leaning on it. Returns how much of that way it got, and how far
    /// from that side it is in the end.
    fn leave(&self, host: &Host, side: usize, lean: f64, airborne: bool) -> [f64; 2] {
        const TICKS: u32 = 30;
        let scene = host.scene();
        let mut scratch = Scratch::default();
        let (from, inward) = self.start();
        let n = self.out[side];
        let along = -n.perp() * n.perp().dot(inward).signum();
        let (sin, cos) = lean.to_radians().sin_cos();
        let first = column(&scene, from, ROAD, &mut scratch).unwrap().standing;
        let mut at = centre(from, first.body_y);
        let mut mode = Mode::Walk(first.footing);
        let mut fall = FALL_M;
        if airborne {
            at.y += 1.;
            fall = 0.;
            mode = Mode::Fall(None);
        }
        let mut turn = at;
        for way in [inward, along * cos - n * sin] {
            turn = at;
            let delta = centre((way * STRIDE_M).as_vec2(), fall);
            for _ in 0..TICKS {
                let out = go(&scene, at, delta, mode);
                at = out.movement.position;
                if !airborne {
                    mode = Mode::Walk(out.footing.unwrap());
                }
            }
        }
        let share = along.dot((at - turn).xz().as_dvec2()) / (f64::from(TICKS) * STRIDE_M * cos);
        [share, self.gaps(at)[side]]
    }
}

/// From the side to the centre of a body that touches it.
fn reach(n: DVec2) -> f64 {
    f64::from(expansion().x) * (n.x.abs() + n.y.abs())
}

#[test]
fn a_body_stays_out_of_both_walls_of_a_narrow_corner() {
    let mut faults = Vec::new();
    let mut trips = 0;
    for corner in Corner::all() {
        let host = stand(street(corner.place, 0., GRADE), corner.walls());
        for heading in HEADINGS {
            for airborne in [false, true] {
                trips += 1;
                faults.extend(corner.fault(&host, GRADE, heading, airborne));
            }
        }
    }
    eprintln!("NARROW_CORNER trips={trips} faults={}", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The ground of the city is cut out along its walls. On a slope the bearing
/// changes where a body comes up against such an edge, which is where it meets
/// the wall. A step can then begin with a piece so short that f32 drops all of
/// its way into one wall, but not its way into the other.
#[test]
fn a_body_stays_out_of_a_narrow_corner_where_the_street_ends_at_the_walls() {
    let mut faults = Vec::new();
    let mut trips = 0;
    for grade in [GRADE, DVec2::new(-0.1, 0.05)] {
        for corner in Corner::all() {
            let host = stand(corner.street(grade), corner.walls());
            for heading in HEADINGS {
                trips += 1;
                faults.extend(corner.fault(&host, grade, heading, false));
            }
        }
    }
    eprintln!("CORNER_STREET trips={trips} faults={}", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A side that is touched must not hold a body that only leans on it. The body
/// is still at that side when it stops.
#[test]
fn a_body_pressed_into_a_corner_walks_out_along_either_side() {
    let mut faults = Vec::new();
    for corner in Corner::all() {
        let host = stand(street(corner.place, 0., GRADE), corner.walls());
        for side in [0, 1] {
            for lean in [5., 20., 40.] {
                for airborne in [false, true] {
                    let [share, off] = corner.leave(&host, side, lean, airborne);
                    if (share - 1.).abs() > 0.01 || !(-DEEP_M..0.001).contains(&off) {
                        let Corner {
                            place,
                            out,
                            degrees,
                        } = &corner;
                        faults.push(format!(
                            "{degrees} degrees at {place}, sides {out:?}, along {side} leaning {lean}, airborne {airborne}: {share} of the way, {off} from the side"
                        ));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Without the walls every walk into a corner goes far past one side of it or
/// both, and every walk out goes past the side it leans on. So it is the walls
/// that keep the bodies above where they are.
#[test]
fn the_same_walks_leave_the_corner_without_the_walls() {
    for corner in Corner::all() {
        let open = stand(street(corner.place, 0., GRADE), CollisionWorld::default());
        for heading in HEADINGS {
            for airborne in [false, true] {
                let near = corner.walk(&open, GRADE, heading, airborne).unwrap();
                assert!(
                    near < -1.,
                    "{} {heading} {airborne}: {near}",
                    corner.degrees
                );
            }
        }
        for side in [0, 1] {
            for lean in [5., 20., 40.] {
                for airborne in [false, true] {
                    let [_, off] = corner.leave(&open, side, lean, airborne);
                    assert!(
                        off < -0.3,
                        "{} along {side} {lean} {airborne}: {off}",
                        corner.degrees
                    );
                }
            }
        }
    }
}

/// How deep a centre is inside a footprint grown by the body.
fn inside(footprint: &[[f32; 2]; 4], at: Vec3) -> f64 {
    let points = footprint.map(|p| Vec2::from_array(p).as_dvec2());
    let middle = points.iter().sum::<DVec2>() / 4.;
    let e = f64::from(expansion().x);
    let at = at.xz().as_dvec2();
    let square = [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y].map(|n| {
        let far = points.iter().map(|p| n.dot(*p)).fold(f64::MIN, f64::max);
        far + e - n.dot(at)
    });
    let sides = [0, 1, 2, 3].map(|i| {
        let (a, b) = (points[i], points[(i + 1) % 4]);
        let n = (b - a).perp().normalize();
        let n = if n.dot(middle - a) > 0. { -n } else { n };
        n.dot(a) + reach(n) - n.dot(at)
    });
    square.into_iter().chain(sides).fold(f64::MAX, f64::min)
}

/// Single ticks that ended inside a wall or under the street while a body was
/// moved off an oblique side without a sweep.
#[test]
fn no_wall_and_no_ground_is_overlooked_in_the_step_off_a_side() {
    let flat = DVec2::ZERO;
    let cases: [(&str, [f32; 2], [f32; 2], f64, DVec2, &[[[f32; 2]; 4]]); 3] = [
        (
            "corner",
            [-150.113_708_496_093_75, 135.783_370_971_679_7],
            [0.050_318_878, -0.043_731_622],
            0.,
            flat,
            &[
                [
                    [-150.42717, 135.43137],
                    [-156.54654, 128.63208],
                    [-149.99249, 122.73343],
                    [-143.87312, 129.53273],
                ],
                [
                    [-141.4744, 146.3564],
                    [-150.25914, 136.59557],
                    [-143.21904, 130.25949],
                    [-134.4343, 140.02031],
                ],
            ],
        ),
        (
            "wedge",
            [60.687_091_827_392_58, -308.774_963_378_906_25],
            [0.019_656_789, 0.063_702_866],
            0.,
            flat,
            &[
                [
                    [59.95335, -324.65393],
                    [97.86079, -327.30466],
                    [99.04665, -310.34607],
                    [61.13921, -307.69534],
                ],
                [
                    [47.3105, -296.69995],
                    [43.45769, -309.11456],
                    [58.64932, -313.82922],
                    [62.50214, -301.41458],
                ],
            ],
        ),
        (
            "ground",
            [-13.589_167_594_909_668, 222.351_989_746_093_75],
            [0.066_241_994, -0.007_512_806],
            2.477_087_74 - 0.067_044 * 0.410_832_405 - 0.011_456 * 0.351_989_746,
            DVec2::new(-0.067_044, -0.011_456),
            &[[
                [-18.548517, 212.47592],
                [-9.281411, 227.90707],
                [-9.581462, 228.08727],
                [-18.848568, 212.65611],
            ]],
        ),
    ];
    for (name, from, step, y, grade, walls) in cases {
        let from = Vec2::from_array(from);
        let mut world = CollisionWorld::default();
        for wall in walls {
            world.add_convex_prism(wall, -2., 9.);
        }
        assert_eq!(world.convex_prisms.len(), walls.len());
        let host = stand(street(from.as_dvec2(), y, grade), world);
        let scene = host.scene();
        let mut scratch = Scratch::default();
        let first = column(&scene, from, ROAD, &mut scratch).unwrap().standing;
        let delta = centre(Vec2::from_array(step), FALL_M);
        let start = centre(from, first.body_y);
        let out = go(&scene, start, delta, Mode::Walk(first.footing));
        let at = out.movement.position;
        for wall in walls {
            let deep = inside(wall, at);
            assert!(deep < DEEP_M, "{name}: {deep} inside a wall at {at:?}");
        }
        assert_eq!(out.footing.map(|f| f.support), Some(ROAD), "{name}");
        let ground = column(&scene, at.xz(), ROAD, &mut scratch).unwrap();
        near(at.y, ground.standing.body_y, 1e-5);
        // Freed by the same tick, it can take another.
        let foot = Mode::Walk(out.footing.unwrap());
        go(&scene, at, delta, foot);
    }
}

/// Two stones with eight sides that stand in the city. One side of each is a
/// few steps of f32 from parallel to an axis.
const STONES: [[[f32; 2]; 8]; 2] = [
    [
        [89.489296, 35.616886],
        [88.61688, 36.489292],
        [87.38312, 36.489292],
        [86.510704, 35.616886],
        [86.510704, 34.383114],
        [87.38312, 33.510704],
        [88.61688, 33.510708],
        [89.489296, 34.383114],
    ],
    [
        [173.29712, 120.537285],
        [172.5373, 121.29713],
        [171.4627, 121.29713],
        [170.70288, 120.537285],
        [170.70288, 119.462715],
        [171.4627, 118.70287],
        [172.5373, 118.70287],
        [173.29713, 119.462715],
    ],
];

/// Walks along a side, from near one end until the body is past the other, and
/// leans on it all the way. Returns how deep in the side it came. From when it
/// touched the side, also how far off it was and the least part of its way
/// along that it got in one tick.
fn pass(host: &Host, [from, to]: [DVec2; 2], n: DVec2, lean: f64) -> [f64; 3] {
    let scene = host.scene();
    let (long, way) = (from.distance(to), (to - from).normalize());
    let (sin, cos) = lean.to_radians().sin_cos();
    let start = (from.lerp(to, 0.1) + n * (reach(n) + 0.03)).as_vec2();
    let first = column(&scene, start, ROAD, &mut Scratch::default()).unwrap();
    let mut at = centre(start, first.standing.body_y);
    let mut foot = first.standing.footing;
    let delta = centre(((way * cos - n * sin) * STRIDE_M).as_vec2(), FALL_M);
    let (mut deep, mut off, mut least) = (0_f64, None::<f64>, f64::MAX);
    for _ in 0..200 {
        let out = go(&scene, at, delta, Mode::Walk(foot));
        let step = way.dot((out.movement.position - at).xz().as_dvec2());
        at = out.movement.position;
        foot = out.footing.unwrap();
        let place = at.xz().as_dvec2() - from;
        if way.dot(place) >= long {
            return [deep, off.unwrap_or(f64::MAX), least];
        }
        let gap = n.dot(place) - reach(n);
        deep = deep.max(-gap);
        if let Some(old) = off {
            off = Some(old.max(gap));
            least = least.min(step / (STRIDE_M * cos));
        } else if gap < 1e-4 {
            off = Some(gap);
        }
    }
    [deep, off.unwrap_or(f64::MAX), 0.]
}

/// A side like that is neither straight nor oblique. A body goes along every
/// side of the stones without being held, thrown off or let in.
#[test]
fn a_body_slides_along_a_side_that_is_a_hair_off_an_axis() {
    let mut hairs = 0;
    let mut trips = 0;
    let mut faults = Vec::new();
    for ring in STONES {
        let points = ring.map(|p| Vec2::from_array(p).as_dvec2());
        let middle = points.iter().sum::<DVec2>() / 8.;
        let mut world = CollisionWorld::default();
        world.add_convex_prism(&ring, -4., 5.);
        assert_eq!(world.convex_prisms.len(), 1);
        let host = stand(street(middle, 0., GRADE), world);
        let open = stand(street(middle, 0., GRADE), CollisionWorld::default());
        for i in 0..8 {
            let (a, b) = (points[i], points[(i + 1) % 8]);
            let n = (b - a).perp().normalize();
            let n = if n.dot(middle - a) > 0. { -n } else { n };
            let hair = n.x.abs().min(n.y.abs());
            hairs += usize::from(hair > 0. && hair < 1e-3);
            for ends in [[a, b], [b, a]] {
                for lean in [10., 30., 60., 80.] {
                    trips += 1;
                    let [deep, off, least] = pass(&host, ends, n, lean);
                    if deep > DEEP_M || off > 0.001 || least < 0.98 {
                        faults.push(format!(
                            "{ends:?} leaning {lean}: {deep} deep, {off} off, {least} of the way"
                        ));
                    }
                    // Without the stone the same walk goes into its place.
                    let [deep, ..] = pass(&open, ends, n, lean);
                    assert!(deep > 0.1, "{ends:?} leaning {lean}: {deep}");
                }
            }
        }
    }
    eprintln!("HAIR_SIDES trips={trips} faults={}", faults.len());
    assert_eq!(hairs, 2);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
