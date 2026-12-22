//! The three flights in the whole city, in both profiles that have a hill. The
//! real body goes up and down them between the houses.
use super::*;
use crate::city::plan;
use crate::city::terrain_trial::{navigation, original_barrier};
use crate::controller::terrain_trial::{Walker, quay};
use bevy::math::Vec3;
use cathedral_sim::nav::ground_route::{Block, Delivery, Kind, Leg, Mask, Scene as Route};
use cathedral_sim::street_surface::LinkId;
use cathedral_sim::terrain::{Profile as Model, Terrain};
use std::sync::OnceLock;

const LAND: SupportId = SupportId(3);
const STEP: SupportId = SupportId(28);
const RAMPS: [SupportId; 7] = [
    SupportId(21),
    SupportId(22),
    SupportId(23),
    SupportId(24),
    SupportId(25),
    SupportId(26),
    SupportId(27),
];
const HILLS: [Model; 2] = [Model::A, Model::B];
/// Agreed limit for the slope of ground that can be walked.
const SLOPE: f64 = 0.16;
/// Half the body with its skin.
const BODY_M: f64 = 0.352;
/// The houses along the street: to the left of the way up, and to the right.
const HOUSES: [&[&str]; 2] = [
    &["omb_f0179", "omb_f0180", "omb_f0181", "omb_i0482"],
    &["omb_f0182", "omb_f0183", "omb_f0184", "omb_f0185"],
];
/// The street doors of omb_f0182, omb_f0180 and omb_f0184.
const STREET_DOORS: [Xz; 3] = [[7.38, 3.58], [22.31, -4.78], [30.10, 3.64]];
/// Those of omb_f0183, omb_f0185, omb_f0179, omb_f0181 and omb_i0482, on the
/// far sides of the houses.
const BACK_DOORS: [Xz; 5] = [
    [24.31, 10.58],
    [45.21, 10.37],
    [5.93, -10.50],
    [35.92, -20.89],
    [43.50, -15.28],
];

struct City {
    field: Terrain,
    ground: StreetGround,
    mesh: StreetSurface,
}

fn divided() -> StreetGround {
    let steps = Stairs::EastCut;
    StreetGround::with_steps(&plan::load(), LAND, RAMPS, &[], steps, STEP).unwrap()
}

/// Built once for each profile.
fn city(model: Model) -> &'static City {
    static A: OnceLock<City> = OnceLock::new();
    static B: OnceLock<City> = OnceLock::new();
    let cell = match model {
        Model::A => &A,
        Model::B => &B,
        Model::Flat => panic!("there is nothing to climb"),
    };
    cell.get_or_init(|| {
        let field = Terrain::new(model).unwrap();
        let ground = divided();
        let mesh = ground.build(|p| field.sample(p), &StreetInput::default());
        City {
            field,
            ground,
            mesh: mesh.unwrap_or_else(|e| panic!("{model:?} {e}")),
        }
    })
}

impl City {
    fn old(&self, p: Xz) -> f64 {
        self.field.sample(p).unwrap()[0]
    }

    fn street(&self, p: Xz) -> f64 {
        let level = |p: Xz| Some(self.field.sample(p)?[0]);
        self.ground.street_y(level, p).unwrap()
    }

    /// How far the street is moved at a place.
    fn change(&self, [s, side]: Xz) -> f64 {
        let p = STREET.at(s, side);
        self.street(p) - self.old(p)
    }

    /// One riser of a flight, on the axis.
    fn riser(&self, flight: &Flight) -> f64 {
        let y = |s: f64| self.street(STREET.at(s, 0.0));
        (y(flight.head()) - y(flight.foot())) / flight.steps as f64
    }
}

fn wall_of(id: &str) -> Vec<Xz> {
    static PLAN: OnceLock<plan::CityPlan> = OnceLock::new();
    let plan = PLAN.get_or_init(plan::load);
    outline(plan.buildings.iter().find(|b| b.id == id).unwrap())
}

/// From a place to the nearest wall of the houses on one side of the street.
fn to_wall(p: Xz, houses: &[&str]) -> f64 {
    let sides = houses.iter().flat_map(|id| {
        let xz = wall_of(id);
        (0..xz.len()).map(move |i| [xz[i], xz[(i + 1) % xz.len()]])
    });
    sides.map(|side| apart(p, side)).fold(f64::MAX, f64::min)
}

/// Nothing is left open between a flight and a house, and the holes for the
/// flights are the only change to the division of the city.
#[test]
fn the_flights_close_against_the_houses() {
    let without = StreetGround::new(&plan::load(), LAND, RAMPS, &[]).unwrap();
    assert!(without.flights().is_empty());
    let with = &city(Model::A).ground;
    assert_eq!(with.flights().len(), 3);
    let mut taken = 0.0;
    for (flight, ramp) in FLIGHTS.iter().zip(with.flights()) {
        assert_eq!(ramp.support(), STEP);
        let lines = ramp.lines();
        let corners = [&lines[0].xz, &lines[2].xz].map(|xz| [xz[0], xz[1]]);
        // From left to right at the foot, and back at the head.
        let [[a, b], [c, d]] = corners;
        for (p, s, houses) in [
            (a, flight.foot(), HOUSES[0]),
            (b, flight.foot(), HOUSES[1]),
            (c, flight.head(), HOUSES[1]),
            (d, flight.head(), HOUSES[0]),
        ] {
            assert!((STREET.local(p)[0] - s).abs() < 1e-3);
            let gap = to_wall(p, houses);
            assert!(gap < 1e-4, "{gap} between {p:?} and the wall");
        }
        let turn = |p: Xz, q: Xz| (p[0] - a[0]) * (q[1] - a[1]) - (p[1] - a[1]) * (q[0] - a[0]);
        taken += (turn(b, c) + turn(c, d)).abs() * 0.5;
        // The street has no wall along a flight.
        for wall in with.city().walls() {
            let line = with.city().line(wall.boundary).unwrap();
            for w in line.xz.windows(2) {
                let [s, side] =
                    STREET.local([(w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5]);
                let within = flight.foot() < s && s < flight.head();
                assert!(!(within && side.abs() < 6.0), "a wall at {s} {side}");
            }
        }
    }
    let area = |ground: &StreetGround| {
        let areas = ground.city().areas().iter();
        areas.map(|area| area.area_m2).sum::<f64>()
    };
    let less = area(&without) - area(with);
    assert!((less - taken).abs() < 1e-3, "{less} for {taken}");
    // Each flight has two open ends and parts the walls of two houses.
    let sides = with.city().cuts().len() - without.city().cuts().len();
    assert_eq!(sides, 6);
    let walls = with.city().walls().len() - without.city().walls().len();
    assert_eq!(walls, 6);
}

#[test]
fn the_street_is_the_old_one_at_every_door_and_behind_the_houses() {
    for model in HILLS {
        let c = city(model);
        // The whole landing before a door, with the ground it blends into.
        for [s, side] in STREET_DOORS {
            let into = -side.signum();
            for along in [-1.4, -0.7, 0.0, 0.7, 1.4] {
                for out in [0.02, 1.5, 3.0] {
                    let moved = c.change([s + along, side + into * out]);
                    assert!(moved.abs() < 1e-9, "{model:?} {moved} at {s} {side}");
                }
            }
        }
        for [s, side] in BACK_DOORS {
            for (along, out) in [(-1.5, 0.0), (0.0, -1.5), (0.0, 0.0), (0.0, 1.5), (1.5, 0.0)] {
                let moved = c.change([s + along, side + out]);
                assert!(moved.abs() < 1e-9, "{model:?} {moved} at {s} {side}");
            }
        }
        // The openings between the houses, from the lowest on either side.
        let openings: [Xz; 6] = [
            [11.62, 3.6],
            [24.925, 3.62],
            [35.23, 3.65],
            [15.28, -4.8],
            [29.65, -4.76],
            [42.26, -4.73],
        ];
        let moved = openings.map(|p| c.change(p));
        let wanted = match model {
            Model::A => [-0.152, -0.065, -0.224, -0.370, 0.0, 0.224],
            _ => [-0.145, -0.064, -0.230, -0.355, 0.0, 0.237],
        };
        for (moved, wanted) in moved.into_iter().zip(wanted) {
            assert!((moved - wanted).abs() < 0.003, "{model:?} {moved} {wanted}");
        }
        // Half of it is left halfway out, and none at the end.
        for (p, moved) in openings.into_iter().zip(moved) {
            let edge = if p[1] > 0.0 { OPEN[1] } else { OPEN[0] };
            let out = |share: f64| c.change([p[0], edge + p[1].signum() * FADE_M * share]);
            assert!((out(0.5) - moved * 0.5).abs() < 0.03, "{model:?} {p:?}");
            assert!(out(1.0).abs() < 1e-9, "{model:?} {p:?}");
        }
    }
    // A level city stays level.
    let field = Terrain::new(Model::Flat).unwrap();
    let level = |p: Xz| Some(field.sample(p)?[0]);
    for i in 0..500 {
        let p = STREET.at(f64::from(i) * 0.1, f64::from(i % 17) - 8.0);
        assert!((ground_y(level, p).unwrap() - level(p).unwrap()).abs() < 1e-9);
    }
}

#[test]
fn the_built_ground_is_even_and_only_that_of_the_street_has_moved() {
    for model in HILLS {
        let c = city(model);
        let mut steepest = 0.0_f64;
        let mut flights = [[f64::INFINITY, 0.0]; 3];
        let mut counts = [0; 2];
        for (id, t) in (0..).zip(c.mesh.triangles()) {
            let corners = t.corners.map(|i| c.mesh.vertices()[i as usize]);
            let plan = corners.map(|[x, _, z]| [f64::from(x), f64::from(z)]);
            let places = plan.map(|p| STREET.local(p));
            let near = places
                .iter()
                .all(|[s, side]| (-5.0..55.0).contains(s) && side.abs() < 20.0);
            if !near || ![LAND, STEP].contains(&t.support) {
                continue;
            }
            let middle = [0, 1].map(|k| plan.iter().map(|p| p[k]).sum::<f64>() / 3.0);
            let hit = c.mesh.hit_on(id, middle).unwrap();
            let slope = hit.gradient[0].hypot(hit.gradient[1]);
            if t.support == STEP {
                let s = STREET.local(middle)[0];
                let i = FLIGHTS.iter().position(|f| f.foot() < s && s < f.head());
                let [least, most] = &mut flights[i.unwrap()];
                (*least, *most) = (least.min(slope), most.max(slope));
                continue;
            }
            steepest = steepest.max(slope);
            for ([x, y, z], [s, side]) in corners.into_iter().zip(places) {
                let p = [x, z].map(f64::from);
                let moved = f64::from(y) - c.old(p);
                let beyond = (OPEN[0] - side).max(side - OPEN[1]);
                let own = FLIGHTS.iter().any(|f| f.reach[0] < s && s < f.reach[1]);
                if own && beyond < FADE_M {
                    let wanted = c.street(p) - c.old(p);
                    assert!((moved - wanted).abs() < 2e-5, "{model:?} at {s} {side}");
                    counts[1] += 1;
                } else {
                    assert!(moved.abs() < 2e-5, "{model:?} {moved} at {s} {side}");
                    counts[0] += 1;
                }
            }
        }
        let risers = FLIGHTS.each_ref().map(|flight| c.riser(flight));
        eprintln!(
            "T1B_EAST_CUT {model:?} risers={risers:.4?} slope around={steepest:.4} \
             support={flights:.4?} corners={counts:?}"
        );
        assert!(counts.iter().all(|&n| n > 100), "{counts:?}");
        assert!(steepest < SLOPE, "{steepest}");
        for (riser, [least, most]) in risers.into_iter().zip(flights) {
            // Steps like those of a house, and one even slope through them.
            assert!((0.12..0.17).contains(&riser), "{riser}");
            let even = riser / TREAD_M;
            assert!(least > even - 0.02 && most < even + 0.02);
        }

        // The gallery between two houses has more than two metres to spare.
        let mut highest = [f64::MIN; 2];
        for i in 0..=25 {
            for k in 0..=80 {
                let p = STREET.at(17.55 + 0.1 * f64::from(i), -4.6 + 0.1 * f64::from(k));
                highest = [highest[0].max(c.old(p)), highest[1].max(c.street(p))];
            }
        }
        let less = highest[1] - highest[0];
        assert!(less < 0.05, "{less} less below the gallery");
    }
}

/// Both ends of every flight have the very same corners as the street there,
/// also when the doors beside them have landings.
#[test]
fn the_links_join_equal_edges_beside_the_landings_of_the_doors() {
    for model in HILLS {
        let c = city(model);
        let landings = STREET_DOORS.map(|[s, side]| {
            let out = -side.signum();
            let [near, far] = [side + out * 0.1, side + out * 1.0];
            [
                [s - 0.7, near],
                [s + 0.7, near],
                [s + 0.7, far],
                [s - 0.7, far],
            ]
            .map(|[s, side]| STREET.at(s, side))
        });
        let pads: Vec<_> = (1..)
            .zip(&landings)
            .map(|(id, xz)| Pad {
                id,
                support: LAND,
                xz,
                world_y: c.street([0, 1].map(|k| (xz[0][k] + xz[2][k]) * 0.5)) + 0.03,
                blend_m: 3.0,
            })
            .collect();
        // Two of them would reach a flight, the lowest one is far from any.
        let blends = pads.iter().map(|pad| c.ground.blend_m(pad.xz, pad.blend_m));
        let blends: Vec<_> = blends.collect();
        assert_eq!(blends[0], 3.0);
        assert!(
            blends[1..].iter().all(|b| (2.5..3.0).contains(b)),
            "{blends:?}"
        );
        let input = StreetInput {
            pads: &pads,
            ..Default::default()
        };
        let mesh = c.ground.build(|p| c.field.sample(p), &input);
        let mesh = mesh.unwrap_or_else(|e| panic!("{model:?} {e}"));
        for pad in &pads {
            let middle = [0, 1].map(|k| (pad.xz[0][k] + pad.xz[2][k]) * 0.5);
            let y = mesh.point_on(LAND, middle).unwrap().world_y;
            assert!((y - pad.world_y).abs() < 1e-5, "{y} for {}", pad.world_y);
        }
        for i in (0..3).flat_map(|i| (0..4).map(move |k| 8 * i + k)) {
            let link = mesh.link(LinkId(STAIR_ID + i)).unwrap();
            assert!([link.from, link.to].contains(&STEP));
            let line = |support, id| {
                let chain = mesh.boundary(support, id).unwrap();
                let mut line: Vec<_> = chain
                    .corners
                    .iter()
                    .map(|&i| mesh.vertices()[i as usize].map(f32::to_bits))
                    .collect();
                line.sort_unstable();
                line
            };
            let from = line(link.from, link.from_edge.id);
            assert_eq!(from, line(link.to, link.to_edge.id));
            assert!(from.len() > 2, "only the ends, {from:?}");
        }
    }
}

#[test]
fn the_stones_lie_where_the_body_and_the_eye_expect_them() {
    for model in HILLS {
        let c = city(model);
        let stone = stair_stone(&|at| c.street(at.to_array().map(f64::from)) as f32);
        assert!(stone.solids.is_empty() && stone.walls.is_empty() && stone.copings.is_empty());

        let mut tops = [0; 3];
        let mut middle = 0.0_f64;
        let mut edge = [0.0_f64; 2];
        for face in stone.steps.positions.chunks_exact(4) {
            let points = [0, 1, 2, 3].map(|i| Vec3::from_array(face[i]));
            let normal = (points[1] - points[0]).cross(points[2] - points[0]);
            if normal.normalize().y < 0.9 {
                continue;
            }
            let places = points.map(|p| STREET.local([p.x, p.z].map(f64::from)));
            let y = points.iter().map(|p| f64::from(p.y)).sum::<f64>() / 4.0;
            let side = places.iter().map(|p| p[1]).sum::<f64>() / 4.0;
            let (lo, hi) = places.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
                (lo.min(p[0]), hi.max(p[0]))
            });
            let i = FLIGHTS
                .iter()
                .position(|f| f.foot() - 0.1 < lo && hi < f.head() + 0.11)
                .unwrap();
            tops[i] += 1;
            // The part that no other stone covers.
            let flight = &FLIGHTS[i];
            let first = flight.first_riser_m;
            let riser = first + TREAD_M * ((lo - first) / TREAD_M).round();
            let [from, to] = [
                riser.max(flight.foot()),
                (riser + TREAD_M).min(hi).min(flight.head()),
            ];
            let off = |s: f64| {
                let s = s.clamp(flight.foot() + 1e-3, flight.head() - 1e-3);
                let p = STREET.at(s, side.clamp(-4.6, 3.45));
                y - f64::from(PAVING_M) - c.mesh.point_on(STEP, p).unwrap().world_y
            };
            if to - from > TREAD_M - 0.01 {
                middle = middle.max(off((from + to) * 0.5).abs());
            }
            for off in [off(from), off(to)] {
                edge = [edge[0].min(off), edge[1].max(off)];
            }
        }
        let highest = FLIGHTS.each_ref().map(|flight| c.riser(flight));
        let highest = highest.into_iter().fold(0.0, f64::max);
        eprintln!("T1B_EAST_CUT_TREADS {model:?} tops={tops:?} middle={middle:.4} edge={edge:.4?}");
        // Seven stones and the dark one behind their joints, for each step and
        // for the slab before the first.
        assert_eq!(tops, FLIGHTS.map(|flight| (flight.steps + 1) * 8));
        assert!(middle < 0.025, "{middle}");
        let most = highest / 2.0 + 0.025;
        assert!(
            -most < edge[0] && edge[1] < most,
            "{edge:?} beside {highest}"
        );

        // From wall to wall, and nothing beyond the inside of a wall.
        for flight in &FLIGHTS {
            let mut reach = [f64::MAX, f64::MIN];
            for p in &stone.steps.positions {
                let [s, side] = STREET.local([p[0], p[2]].map(f64::from));
                if (flight.foot() - 0.1..flight.head() + 0.11).contains(&s) {
                    reach = [reach[0].min(side), reach[1].max(side)];
                }
            }
            assert!(INTO[0] < reach[0] && reach[1] < INTO[1], "{reach:?}");
            for s in [flight.foot(), flight.head()] {
                for (side, houses, out) in [(reach[0], HOUSES[0], -1.0), (reach[1], HOUSES[1], 1.0)]
                {
                    // Stepping inwards from the end of the stones meets the wall.
                    let deep = (0..200)
                        .map(|i| f64::from(i) * 0.001)
                        .find(|deep| to_wall(STREET.at(s, side - out * deep), houses) < 6e-4);
                    let deep = deep.unwrap_or_else(|| panic!("no wall inside {side} at {s}"));
                    assert!(deep > 0.005, "{deep} into the wall at {s}");
                }
            }
        }
    }
}

/// The houses along the street, or nothing at all beside it.
fn world(c: &'static City, houses: bool) -> quay::Ground {
    let mut bodies = Vec::new();
    if houses {
        for (id, house) in (0..).zip(HOUSES.concat()) {
            let outline = wall_of(house);
            bodies.push(quay::Body {
                id,
                outline: outline.iter().map(|p| p.map(|v| v as f32)).collect(),
                square: false,
                y: [5.0, 30.0],
                lid: None,
            });
        }
    }
    quay::Ground {
        street: &c.mesh,
        // Only a body that must stay on the ground is held to these.
        keys: quay::Keys {
            wood: STEP,
            land: LAND,
            ashore: LinkId(STAIR_ID),
            aboard: LinkId(STAIR_ID + 1),
        },
        open: Vec::new(),
        bodies,
        gate: 1_000,
        old_boxes: Vec::new(),
        old_prisms: Vec::new(),
    }
}

struct Trip {
    city: &'static City,
    body: Walker,
    now: quay::Place,
}

impl Trip {
    fn new(city: &'static City, [s, side]: Xz) -> Self {
        let xz = Vec2::from_array(STREET.at(s, side).map(|v| v as f32));
        let ground = world(city, true);
        let mut body = Walker::free(&ground, LAND, xz, original_barrier(false));
        let now = body.roam(0, 0.0, false);
        Self { city, body, now }
    }

    fn on(&self) -> Option<SupportId> {
        self.now.on.map(|(support, _)| support)
    }

    fn place(&self) -> Xz {
        STREET.local([self.now.at.x, self.now.at.z].map(f64::from))
    }

    /// One step towards a place. Yaw 0 faces -Z, and turns left.
    fn step(&mut self, [s, side]: Xz) {
        let [x, z] = STREET.at(s, side);
        let dx = x - f64::from(self.now.at.x);
        let dz = z - f64::from(self.now.at.z);
        self.now = self.body.roam(1, (-dx).atan2(-dz) as f32, false);
        let (support, _) = self
            .now
            .on
            .unwrap_or_else(|| panic!("in the air: {:?}", self.now));
        // The feet are on the highest ground under them, at most half a body
        // higher than its middle on the steps.
        let feet = f64::from(self.now.at.y) - 0.902;
        let middle = [self.now.at.x, self.now.at.z].map(f64::from);
        let mesh = &self.city.mesh;
        let hit = [support, LAND, STEP]
            .into_iter()
            .find_map(|id| mesh.point_on(id, middle));
        let over = feet - hit.unwrap().world_y;
        let most = 0.17 / TREAD_M * BODY_M * 1.2 + 0.01;
        assert!(
            (-1e-3..most).contains(&over),
            "{over} at {:?}",
            self.place()
        );
    }

    /// Walks to a place and returns what carried the body on the way.
    fn go(&mut self, goal: Xz) -> Vec<Option<SupportId>> {
        let mut carried = vec![self.on()];
        for _ in 0..900 {
            self.step(goal);
            if carried.last() != Some(&self.on()) {
                carried.push(self.on());
            }
            let [s, side] = self.place();
            if (s - goal[0]).hypot(side - goal[1]) < 0.12 {
                return carried;
            }
        }
        panic!("not at {goal:?}: {:?} {carried:?}", self.place());
    }
}

/// Up and down the whole street, in its middle and near the houses.
#[test]
fn a_body_walks_up_and_down_all_three_flights() {
    let over = [Some(LAND), Some(STEP), Some(LAND)];
    let stops = [13.5, 22.0, 30.0, 43.0];
    for model in HILLS {
        let c = city(model);
        let mut trip = Trip::new(c, [stops[0], 0.0]);
        for lane in [-3.6, 0.0, 2.6] {
            trip.go([stops[0], lane]);
            for (i, w) in stops.windows(2).enumerate() {
                let before = trip.now.at.y;
                assert_eq!(trip.go([w[1], lane]), over, "{model:?} up at {lane}");
                let climbed = f64::from(trip.now.at.y - before);
                let flight = &FLIGHTS[i];
                let steps = c.riser(flight) * flight.steps as f64;
                assert!(climbed > steps - 0.05, "{climbed} for {steps}");
            }
            for w in stops.windows(2).rev() {
                assert_eq!(trip.go([w[0], lane]), over, "{model:?} down at {lane}");
            }
        }
    }
}

/// Leaning on the houses all the way past a flight. The walls hold the body,
/// and the steps carry it right up to them.
#[test]
fn a_body_that_leans_on_a_house_is_carried_up_and_down_the_steps() {
    for model in HILLS {
        let c = city(model);
        let mut trip = Trip::new(c, [13.5, 0.0]);
        // Both houses have a wall all the way from the one to the other.
        let ways: [Xz; 3] = [[15.75, 21.5], [25.55, 28.6], [36.2, 41.1]];
        for (flight, [from, to]) in FLIGHTS.iter().zip(ways) {
            // Each way starts half a metre from the wall.
            for (houses, side) in HOUSES.into_iter().zip([-1.0, 1.0]) {
                let lane = if side < 0.0 { -3.9 } else { 2.9 };
                for [from, to] in [[from, to], [to, from]] {
                    let mut on_steps = 0;
                    let mut nearest = f64::MAX;
                    let way = (to - from).signum();
                    trip.go([from - way * 3.0, lane]);
                    for _ in 0..400 {
                        let [s, away] = trip.place();
                        if (to - s) * way < 0.0 {
                            break;
                        }
                        let lean = if (s - from) * way < 0.0 {
                            lane
                        } else {
                            away + side * 0.4
                        };
                        trip.step([s + way, lean]);
                        let p = [trip.now.at.x, trip.now.at.z].map(f64::from);
                        let gap = to_wall(p, houses);
                        nearest = nearest.min(gap);
                        // Over the last half body the head can carry it.
                        let s = trip.place()[0];
                        if flight.foot() < s && s < flight.head() - 0.45 {
                            on_steps += 1;
                            assert_eq!(trip.on(), Some(STEP), "{model:?} at {s}");
                        }
                    }
                    let [s, _] = trip.place();
                    let past = (to - s) * way < 0.0;
                    assert!(past, "{model:?} stuck at {s} on the way to {to}");
                    // On an oblique wall a corner of the body meets it first.
                    let touch = (BODY_M - 1e-3..BODY_M * 2.0_f64.sqrt() + 0.02).contains(&nearest);
                    assert!(touch, "{nearest} from the wall");
                    assert!(on_steps > 2, "{on_steps} ticks on the steps");
                }
            }
        }
    }
}

/// The lanes of the residents have a node on two of the flights today. The
/// street carries them over the links wherever they stand.
#[test]
fn residents_can_take_every_flight_over_its_links() {
    let nav = navigation();
    for model in HILLS {
        let c = city(model);
        let mask = |support: SupportId| match support {
            LAND => Some(Mask::Street),
            STEP => Some(Mask::Authored),
            _ => None,
        };
        let surface = Delivery {
            mesh: &c.mesh,
            mask: &mask,
            tread: &|_| None,
        };
        let scene: Route<'_> = Route {
            nav: &nav,
            surface: &surface,
            fixed: &[],
            active: &[],
        };
        for (i, flight) in (0..).zip(&FLIGHTS) {
            let [below, above] = [flight.foot() - 0.6, flight.head() + 0.6];
            let upon = (flight.foot() + flight.head()) * 0.5;
            let pose = |support, s: f64| scene.pose(support, STREET.at(s, 0.0)).unwrap();
            let (below, upon, above) = (pose(LAND, below), pose(STEP, upon), pose(LAND, above));
            let link = |k: u32| Kind::Link(LinkId(STAIR_ID + 8 * i + k));
            for (from, to, kind) in [
                (below, upon, link(0)),
                (upon, below, link(1)),
                (upon, above, link(2)),
                (above, upon, link(3)),
            ] {
                let report = scene.inspect(Leg { from, to, kind });
                let report = report.unwrap_or_else(|e| panic!("{model:?} {i} {kind:?}: {e:?}"));
                assert_eq!(report.pose, to);
            }
            // Nobody crosses without the link, or by the wrong one.
            let direct = Leg {
                from: below,
                to: above,
                kind: Kind::Street,
            };
            assert!(matches!(scene.check(direct), Err(Block::Boundary { .. })));
            let wrong = Leg {
                from: below,
                to: upon,
                kind: link(2),
            };
            assert!(scene.check(wrong).is_err());
        }
    }
}
