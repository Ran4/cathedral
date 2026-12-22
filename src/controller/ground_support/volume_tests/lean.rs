//! A body that leans on a wall while it climbs the stair along it. It meets
//! the wall before the next riser, and must be let up all the same.
use super::*;

/// One tick at walking speed.
const STRIDE_M: f64 = 8. / 120.;
const FALL_M: f32 = -22. / (120. * 120.);
const PLACE: DVec2 = DVec2::new(3.3, 47.2);
const TREADS: usize = 6;
const TREAD_M: f64 = 0.36;
const RISE_M: f64 = 0.147;
const TOP_M: f64 = TREADS as f64 * TREAD_M;
/// The last ones are oblique, so the wall and the stair are prisms.
const TURNS: [f64; 6] = [0., 90., 180., 270., 25., -40.];
/// In towards the wall from straight up the stair.
const ANGLES: [f64; 5] = [5., 20., 45., 60., 75.];

struct Flight {
    along: DVec2,
    /// From the wall out over the stair.
    out: DVec2,
    prisms: bool,
}

impl Flight {
    fn all() -> impl Iterator<Item = (String, Self)> {
        TURNS.into_iter().flat_map(|turn| {
            [1., -1.].map(|side| {
                let along = DVec2::from_angle(turn.to_radians());
                let flight = Self {
                    along,
                    out: along.perp() * side,
                    prisms: turn % 90. != 0.,
                };
                (format!("turned {turn} side {side}"), flight)
            })
        })
    }

    fn at(&self, s: f64, q: f64) -> Vec2 {
        (PLACE + self.along * s + self.out * q).as_vec2()
    }

    /// The landing is `DECK`. The treads are `DECK` and `odd` by turns.
    fn build(&self, wall_first: bool, rise: f64, odd: SupportId) -> Host {
        let wall = ([-3., TOP_M + 4., -0.5, 0.], 5., None);
        let mut blocks = vec![([-3., 0., 0., 2.4], 0., Some(DECK))];
        for k in 0..TREADS {
            let from = k as f64 * TREAD_M;
            let to = if k + 1 == TREADS {
                TOP_M + 4.
            } else {
                from + TREAD_M
            };
            let support = if k % 2 == 0 { odd } else { DECK };
            blocks.push(([from, to, 0., 2.4], (k + 1) as f64 * rise, Some(support)));
        }
        blocks.insert(if wall_first { 0 } else { blocks.len() }, wall);

        let mut world = CollisionWorld::default();
        for &([s0, s1, q0, q1], top, _) in &blocks {
            let corners = [(s0, q0), (s1, q0), (s1, q1), (s0, q1)].map(|(s, q)| self.at(s, q));
            if self.prisms {
                world.add_convex_prism(&corners.map(|p| p.to_array()), -1., top as f32);
            } else {
                let lo = corners[0].min(corners[2]);
                let hi = corners[0].max(corners[2]);
                world.add_box(centre(lo, -1.), centre(hi, top as f32));
            }
        }
        let mut host = Host::new(StreetSurface::default(), world);
        for (i, &(_, _, support)) in blocks.iter().enumerate() {
            let key = if self.prisms {
                Collider::Prism(i)
            } else {
                Collider::Box(i)
            };
            host.bind(key, i as u32, support);
        }
        host
    }

    /// Walks from the landing with one heading. Gives the height of the ground
    /// in the end and the least distance to the wall.
    fn climb(&self, host: &Host, degrees: f64) -> Result<[f64; 2], String> {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let heading = (self.along * cos - self.out * sin) * STRIDE_M;
        let delta = centre(heading.as_vec2(), FALL_M);
        let reach = f64::from(expansion().x) * (self.out.x.abs() + self.out.y.abs());
        let scene = host.scene();
        let mut scratch = Scratch::default();
        let from = self.at(-1.2, reach + 0.05);
        let first = column(&scene, from, DECK, &mut scratch).unwrap().standing;
        let mut at = centre(from, first.body_y);
        let mut mode = Mode::Walk(first.footing);
        let mut gap = f64::MAX;
        for tick in 0..440 {
            let out = solve(&scene, Motion { at, delta, mode }, &mut scratch)
                .map_err(|fault| format!("tick {tick} at {at:?}: {fault:?}"))?;
            at = out.movement.position;
            mode = out.footing.map_or(Mode::Fall(Some(DECK)), Mode::Walk);
            let local = at.xz().as_dvec2() - PLACE;
            gap = gap.min(local.dot(self.out) - reach);
            if local.dot(self.along) > TOP_M + 0.6 {
                break;
            }
        }
        Ok([f64::from(at.y - expansion().y), gap])
    }
}

#[test]
fn a_body_that_leans_on_a_wall_climbs_the_stair_along_it() {
    let mut faults = Vec::new();
    let mut trips = 0;
    for (name, flight) in Flight::all() {
        for wall_first in [true, false] {
            let host = flight.build(wall_first, RISE_M, DECK);
            for degrees in ANGLES {
                trips += 1;
                let fault = match flight.climb(&host, degrees) {
                    Ok([_, gap]) if gap.abs() > 5e-5 => format!("{gap} from the wall"),
                    Ok([y, _]) if (y - TREADS as f64 * RISE_M).abs() > 0.002 => {
                        format!("stands at {y}")
                    }
                    Ok(_) => continue,
                    Err(fault) => fault,
                };
                faults.push(format!(
                    "{name} wall first {wall_first} at {degrees}: {fault}"
                ));
            }
        }
    }
    eprintln!("LEANING_STAIR trips={trips} faults={}", faults.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The wall must not lend the body a step that it is refused elsewhere: one
/// that is too high, or one to another support without a link.
#[test]
fn leaning_on_a_wall_opens_no_other_way_up() {
    for (name, flight) in Flight::all() {
        for wall_first in [true, false] {
            for (rise, odd) in [(0.26, DECK), (RISE_M, ROAD)] {
                let host = flight.build(wall_first, rise, odd);
                for degrees in ANGLES {
                    let [y, gap] = flight.climb(&host, degrees).unwrap();
                    let case = format!("{name} {wall_first} {rise} {odd:?} {degrees}");
                    assert!(y.abs() <= 0.002, "{case}: stands at {y}");
                    assert!(gap.abs() <= 5e-5, "{case}: {gap} from the wall");
                }
            }
        }
    }
}
