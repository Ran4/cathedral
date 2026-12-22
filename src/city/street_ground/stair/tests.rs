//! The steps in the whole city, in both profiles that have a hill. The real
//! body and the walk of the residents go up and down them.
use super::*;
use crate::city::plan;
use crate::city::terrain_trial::{navigation, original_barrier};
use crate::controller::terrain_trial::{Walker, quay};
use cathedral_sim::nav::ground_route::{Block, Delivery, Kind, Leg, Mask, Scene as Route, Solid};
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
/// Agreed limit for the slope of ground that can be walked. The steps are no
/// such ground.
const SLOPE: f64 = 0.16;
/// Half the body with its skin, and how high it can step.
const BODY_M: f64 = 0.352;
const STEP_UP_M: f32 = 0.22;

struct City {
    field: Terrain,
    ground: StreetGround,
    mesh: StreetSurface,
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
        let ground = StreetGround::with_stair(&plan::load(), LAND, RAMPS, &[], STEP).unwrap();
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

    fn street(&self, at: Vec2) -> f32 {
        let level = |p: Xz| Some(self.field.sample(p)?[0]);
        let p = at.to_array().map(f64::from);
        self.ground.street_y(level, p).unwrap() as f32
    }

    fn stone(&self) -> StairStone {
        stair_stone(&|at| self.street(at))
    }

    /// One riser.
    fn riser(&self) -> f64 {
        (self.old(at(HEAD_M, 0.0)) - self.old(at(YARD_M, 0.0))) / STEPS as f64
    }
}

/// The steps stand on the axis of the street, inside its width, and the holes
/// for them are the only change to the division of the city.
#[test]
fn the_steps_and_their_walls_fill_the_street() {
    let plan = plan::load();
    let street = plan.roads.iter().find(|road| road.id == "west_approach");
    let street = street.unwrap();
    assert!((f64::from(street.width_m) - 2.0 * (HALF_M + WALL_M)).abs() < 1e-6);
    let corner = |p: Xz| p.map(|v| v as f32);
    let own = [corner(FROM), corner(TO)];
    assert!(street.points.windows(2).any(|w| w == own));
    let [end, side] = local(TO);
    assert!(END_M < end && side.abs() < 1e-9);
    for (s, side) in [(26.0, 0.0), (31.5, -2.0), (40.0, 3.0)] {
        let [a, b] = local(at(s, side));
        assert!((a - s).abs() < 1e-9 && (b - side).abs() < 1e-9);
    }

    let without = StreetGround::new(&plan, LAND, RAMPS, &[]).unwrap();
    assert!(without.stair().is_none());
    let with = &city(Model::A).ground;
    assert_eq!(with.stair().unwrap().support(), STEP);
    let area = |ground: &StreetGround| {
        let areas = ground.city().areas().iter();
        areas.map(|area| area.area_m2).sum::<f64>()
    };
    let walls = 2.0 * WALL_M * (END_M - YARD_M);
    let flight = 2.0 * HALF_M * (HEAD_M - FOOT_M);
    let taken = area(&without) - area(with);
    assert!((taken - walls - flight).abs() < 1e-3, "{taken}");
    // Four sides of each wall, of which the inner has a part before the
    // flight and one after it, and the two ends of the flight.
    let sides = with.city().cuts().len() - without.city().cuts().len();
    assert_eq!(sides, 12);
    assert_eq!(with.city().walls().len(), without.city().walls().len());
    assert_eq!(with.city().areas().len(), without.city().areas().len());
}

#[test]
fn the_ground_is_level_before_the_steps_and_the_old_one_beyond_them() {
    for model in HILLS {
        let c = city(model);
        let yard = c.old(at(YARD_M, 0.0)) as f32;
        let mut worst = [0.0_f64; 2];
        let mut flight = [f64::INFINITY, 0.0];
        let mut area = 0.0;
        let mut counts = [0; 2];
        for (id, t) in (0..).zip(c.mesh.triangles()) {
            let corners = t.corners.map(|i| c.mesh.vertices()[i as usize]);
            let plan = corners.map(|[x, _, z]| [f64::from(x), f64::from(z)]);
            let places = plan.map(local);
            let near = places
                .iter()
                .all(|[s, side]| (15.0..50.0).contains(s) && side.abs() < 9.0);
            if t.support != STEP && !(t.support == LAND && near) {
                continue;
            }
            let middle = [0, 1].map(|k| plan.iter().map(|p| p[k]).sum::<f64>() / 3.0);
            let hit = c.mesh.hit_on(id, middle).unwrap();
            let slope = hit.gradient[0].hypot(hit.gradient[1]);
            if t.support == STEP {
                let [a, b, d] = plan;
                let twice = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]);
                area += twice.abs() * 0.5;
                flight = [flight[0].min(slope), flight[1].max(slope)];
                continue;
            }
            // The ground between the walls, as far as the first step.
            let own = |[s, side]: Xz| side.abs() < HALF_M + 0.1 && s > YARD_M && s < HEAD_M - 0.01;
            let kind = usize::from(places.into_iter().any(own));
            worst[kind] = worst[kind].max(slope);
            for ([x, y, z], [s, side]) in corners.into_iter().zip(places) {
                if !own([s, side]) {
                    // Not a millimetre of the city around has moved.
                    let old = c.old([x, z].map(f64::from)) as f32;
                    assert!(
                        (y - old).abs() < 2e-5,
                        "{model:?} {y} not {old} at {s} {side}"
                    );
                    counts[0] += 1;
                } else if s >= YARD_M + LEVEL_M {
                    assert!((y - yard).abs() < 2e-5, "{model:?} {y} at {s} {side}");
                    counts[1] += 1;
                }
            }
        }
        eprintln!(
            "T1B_STEPS {model:?} riser={:.4} slope around={:.4} between the walls={:.4} \
             support={flight:.4?} corners={counts:?}",
            c.riser(),
            worst[0],
            worst[1],
        );
        assert!(counts.iter().all(|&n| n > 20), "{counts:?}");
        assert!(worst.iter().all(|&slope| slope < SLOPE), "{worst:?}");
        // Steps like those of a house, and one even slope through them.
        assert!((0.12..0.17).contains(&c.riser()));
        let even = c.riser() / TREAD_M;
        assert!(flight[0] > even - 0.02 && flight[1] < even + 0.02);
        assert!(
            (area - 2.0 * HALF_M * (HEAD_M - FOOT_M)).abs() < 1e-3,
            "{area}"
        );
    }
}

/// Both ends of the steps have the very same corners as the street there.
#[test]
fn the_links_of_the_steps_join_equal_edges() {
    for model in HILLS {
        let mesh = &city(model).mesh;
        for i in 0..4 {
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
        let stone = c.stone();
        let half = c.riser() / 2.0;

        // The top of every step against what carries a body there.
        let mut tops = 0;
        let mut worst = [0.0_f64; 2];
        for face in stone.steps.positions.chunks_exact(4) {
            let points = [0, 1, 2, 3].map(|i| Vec3::from_array(face[i]));
            let normal = (points[1] - points[0]).cross(points[2] - points[0]);
            if normal.normalize().y < 0.9 {
                continue;
            }
            tops += 1;
            let places = points.map(|p| local([p.x, p.z].map(f64::from)));
            let y = points.iter().map(|p| f64::from(p.y)).sum::<f64>() / 4.0;
            let side = places.iter().map(|p| p[1]).sum::<f64>() / 4.0;
            let (lo, hi) = places.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
                (lo.min(p[0]), hi.max(p[0]))
            });
            // The part that no other stone covers.
            let riser = FIRST_RISER_M + TREAD_M * ((lo - FIRST_RISER_M) / TREAD_M).round();
            let [from, to] = [riser.max(FOOT_M), (riser + TREAD_M).min(hi).min(HEAD_M)];
            for (kind, s) in [(0, (from + to) * 0.5), (1, from), (1, to)] {
                let whole = to - from > TREAD_M - 0.01;
                if kind == 0 && !whole {
                    continue;
                }
                let s = s.clamp(FOOT_M + 1e-3, HEAD_M - 1e-3);
                let carried = c.mesh.point_on(STEP, at(s, side.clamp(-3.1, 3.1))).unwrap();
                let off = (y - f64::from(PAVING_M) - carried.world_y).abs();
                worst[kind] = worst[kind].max(off);
            }
        }
        eprintln!(
            "T1B_TREADS {model:?} tops={tops} middle={:.4} edge={:.4}",
            worst[0], worst[1]
        );
        assert_eq!(tops, (STEPS + 1) * 6);
        assert!(worst[0] < 0.025, "{worst:?}");
        assert!(worst[1] < half + 0.025, "{worst:?} beside {half}");

        // The crown cannot be stepped on from any side, and nothing reaches
        // into the street outside the walls.
        assert_eq!(stone.solids.len(), 40);
        for (outline, [bottom, top]) in &stone.solids {
            for p in outline {
                let [s, side] = local(p.map(f64::from));
                let wall = side.signum();
                assert!(side.abs() > HALF_M - 1e-4 && side.abs() < HALF_M + WALL_M + 1e-4);
                for beside in [wall * (HALF_M - 0.01), wall * (HALF_M + WALL_M + 0.01)] {
                    let [x, z] = at(s, beside).map(|v| v as f32);
                    let below = c.street(Vec2::new(x, z));
                    assert!(top - below > STEP_UP_M + 0.05, "{} at {s}", top - below);
                    assert!(below - bottom > 0.2, "{} at {s}", below - bottom);
                }
            }
        }
        let all = [&stone.steps, &stone.copings, &stone.walls];
        for p in all.iter().flat_map(|mesh| &mesh.positions) {
            let [s, side] = local([p[0], p[2]].map(f64::from));
            assert!(side.abs() < HALF_M + WALL_M + LIP_M + 1e-4);
            assert!((YARD_M - LIP_M - 1e-4..END_M + LIP_M + 1e-4).contains(&s));
        }
        // Every face looks out of its stone. The walls look to both sides.
        for mesh in all {
            for normal in &mesh.normals {
                assert!((Vec3::from_array(*normal).length() - 1.0).abs() < 1e-4);
            }
        }
        for (face, normal) in stone
            .walls
            .positions
            .chunks_exact(4)
            .zip(stone.walls.normals.chunks_exact(4))
        {
            let [a, b, d] = [0, 1, 2].map(|i| Vec3::from_array(face[i]));
            let turn = (b - a).cross(d - a).normalize();
            assert!(turn.dot(Vec3::from_array(normal[0])) > 0.999);
            let [_, side] = local([a.x, a.z].map(f64::from));
            let [ux, uz] = along();
            let out = f64::from(turn.x) * -uz + f64::from(turn.z) * ux;
            assert_eq!(out * side > 0.0, side.abs() > HALF_M + 0.1);
        }
    }
}

/// Two stones beside each other, or at most two steps apart, must not have the
/// same part of the pattern at the same place on their fronts. The street is
/// level here, so only the parts that were chosen for the stones count.
#[test]
fn stones_near_each_other_show_different_parts_of_the_pattern() {
    // The width of the pattern, and what a tenth of a metre is of it.
    const WIDE_M: f32 = 2.4;
    const APART: f32 = 0.1 / WIDE_M;
    let level = |_: Vec2| 0.0_f32;
    let flights = [
        (stair_stone(&level), 45),
        (east_cut::stair_stone(&level), 112),
    ];
    for (stone, count) in flights {
        let mesh = &stone.steps;
        // Of every front its sides, its place along the street, and the pattern
        // at its upper edge without what comes from the place across the street.
        let mut fronts: Vec<([f32; 2], f32, Vec2)> = Vec::new();
        let faces = mesh
            .positions
            .chunks_exact(24)
            .zip(mesh.uvs.chunks_exact(24));
        for (stone, uvs) in faces {
            // The fifth face of a stone is its front.
            let [a, b, upper] = [16, 17, 18].map(|i| Vec3::from_array(stone[i]));
            let across = (b - a).normalize();
            let sides = [a, b].map(|p| p.dot(across));
            // The dark stone behind the joints is as wide as the whole flight.
            if sides[1] - sides[0] > 2.0 {
                continue;
            }
            let part = Vec2::from_array(uvs[18]) - Vec2::X * upper.dot(across) / WIDE_M;
            fronts.push((sides, a.dot(across.cross(Vec3::Y)), part));
        }
        assert_eq!(fronts.len(), count);
        let mut least = [f32::MAX; 2];
        for (i, (one, s, part)) in fronts.iter().enumerate() {
            for (other, t, of_other) in &fronts[i + 1..] {
                let steps = ((s - t).abs() / TREAD_M as f32).round() as usize;
                let shared = one[1].min(other[1]) - one[0].max(other[0]);
                if steps > 2 || shared < -0.02 {
                    continue;
                }
                let off = *part - *of_other;
                let off = (off - off.round()).length();
                let kind = usize::from(steps > 0);
                least[kind] = least[kind].min(off);
            }
        }
        eprintln!(
            "T1B_PATTERN stones={count} beside={:.3} above={:.3}",
            least[0], least[1]
        );
        assert!(least.iter().all(|&off| off > APART), "{least:?}");
    }
}

/// The walls as the city would have them, or none.
fn world(c: &'static City, walls: bool) -> quay::Ground {
    let mut bodies = Vec::new();
    if walls {
        for (id, (outline, y)) in (0..).zip(c.stone().solids) {
            bodies.push(quay::Body {
                id,
                outline: outline.to_vec(),
                square: false,
                y,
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
    fn new(city: &'static City, walls: bool, [s, side]: Xz) -> Self {
        let xz = Vec2::from_array(at(s, side).map(|v| v as f32));
        let ground = world(city, walls);
        let mut body = Walker::free(&ground, LAND, xz, original_barrier(false));
        let now = body.roam(0, 0.0, false);
        let trip = Self { city, body, now };
        assert_eq!(trip.on(), Some(LAND));
        trip
    }

    fn on(&self) -> Option<SupportId> {
        self.now.on.map(|(support, _)| support)
    }

    fn place(&self) -> Xz {
        local([self.now.at.x, self.now.at.z].map(f64::from))
    }

    /// One step towards a place. Yaw 0 faces -Z, and turns left.
    fn step(&mut self, [s, side]: Xz) {
        let [x, z] = at(s, side);
        let dx = x - f64::from(self.now.at.x);
        let dz = z - f64::from(self.now.at.z);
        self.now = self.body.roam(1, (-dx).atan2(-dz) as f32, false);
    }

    /// Lets the body come to rest. It rolls on for almost a metre.
    fn wait(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.now = self.body.roam(0, 0.0, false);
            assert!(self.on().is_some(), "{:?}", self.now);
        }
    }

    /// Straight across the street, to the right or to the left.
    fn press(&mut self, side: f64, ticks: usize) {
        let [ux, uz] = along();
        let yaw = (uz * side).atan2(-ux * side) as f32;
        for _ in 0..ticks {
            self.now = self.body.roam(1, yaw, false);
        }
    }

    /// Walks to a place and returns what carried the body on the way.
    fn go(&mut self, goal: Xz) -> Vec<Option<SupportId>> {
        let mut carried = vec![self.on()];
        for _ in 0..600 {
            self.step(goal);
            if carried.last() != Some(&self.on()) {
                carried.push(self.on());
            }
            self.rest();
            let [s, side] = self.place();
            if (s - goal[0]).hypot(side - goal[1]) < 0.12 {
                return carried;
            }
        }
        panic!("not at {goal:?}: {:?} {carried:?}", self.now);
    }

    /// The feet are on the highest ground under them, which is that of the
    /// middle on the level and at most half a body higher on the steps.
    fn rest(&self) {
        let Some((support, _)) = self.now.on else {
            return;
        };
        let feet = f64::from(self.now.at.y) - 0.902;
        let middle = [self.now.at.x, self.now.at.z].map(f64::from);
        let mesh = &self.city.mesh;
        let hit = [support, LAND, STEP]
            .into_iter()
            .find_map(|id| mesh.point_on(id, middle));
        let over = feet - hit.unwrap().world_y;
        let most = self.city.riser() / TREAD_M * BODY_M * 1.2 + 0.01;
        assert!(
            (-1e-3..most).contains(&over),
            "{over} at {:?}",
            self.place()
        );
    }
}

/// The body of the player over the whole width.
#[test]
fn a_body_walks_up_and_down_the_steps() {
    let over = [Some(LAND), Some(STEP), Some(LAND)];
    // Far enough up the yard for the whole body to be on level ground.
    let (low, high) = (32.0, 42.5);
    for model in HILLS {
        let c = city(model);
        let mut trip = Trip::new(c, true, [low, -2.3]);
        let yard = trip.now.at.y;
        for (up, down) in [(-2.3, -1.3), (0.0, 1.3), (2.3, 0.0)] {
            trip.go([low, up]);
            assert_eq!(trip.go([high, up]), over, "{model:?} up at {up}");
            let climbed = f64::from(trip.now.at.y - yard);
            assert!(climbed > c.riser() * STEPS as f64, "{climbed}");
            trip.go([high, down]);
            assert_eq!(trip.go([low, down]), over, "{model:?} down at {down}");
            assert!((trip.now.at.y - yard).abs() < 1e-3);
        }
        // Up again, to the two streets at the next corner and around the walls.
        for goal in [
            [high, 0.0],
            [45.6, 3.3],
            [43.6, 0.0],
            [41.9, -4.3],
            [38.7, -6.0],
        ] {
            trip.go(goal);
            assert_eq!(trip.on(), Some(LAND));
        }
    }
}

/// From inside and outside, along the whole wall and beside the steps. Without
/// the walls the body gets farther, so it is the walls that hold.
///
/// The body stands still first and then walks straight at the wall. Sliding
/// along a wall is tried beside the steps of `east_cut`.
#[test]
fn the_walls_stop_a_body_on_both_sides() {
    let faces = [HALF_M - BODY_M, HALF_M + WALL_M + BODY_M];
    for model in HILLS {
        let c = city(model);
        let lanes: [(f64, &[f64]); 3] = [(0.0, &[-1.0, 1.0]), (-5.5, &[-1.0]), (5.5, &[1.0])];
        for (lane, sides) in lanes {
            let within = lane == 0.0;
            let mut trip = Trip::new(c, true, [29.0, lane]);
            let (mut highest, mut on_steps) = (0.0_f64, false);
            for goal in [29.0, 33.5, 36.9, 38.7] {
                for &side in sides {
                    trip.go([goal, lane]);
                    trip.wait(240);
                    let out = if within { side } else { -side };
                    trip.press(out, 90);
                    assert!(trip.on().is_some(), "{:?}", trip.now);
                    let [s, away] = trip.place();
                    let away = away * side;
                    // On an oblique wall the corners of the body meet it first.
                    let gap = (away - faces[usize::from(!within)]).abs();
                    assert!(gap < 0.1, "{model:?} {gap} from the face at {s}");
                    assert!((away < HALF_M) == within, "{away} at {s}");
                    highest = highest.max(s);
                    on_steps |= trip.on() == Some(STEP);
                    trip.wait(10);
                    trip.press(-out, 40);
                }
            }
            // As far up as the steps, and never past the end of the walls.
            assert!((38.0..END_M - 0.5).contains(&highest), "{highest}");
            assert_eq!(on_steps, within);
        }
        let mut trip = Trip::new(c, false, [36.0, 0.0]);
        let mut farthest = 0.0_f64;
        for _ in 0..90 {
            trip.press(1.0, 1);
            farthest = farthest.max(trip.place()[1]);
        }
        assert!(farthest > faces[0] + 0.2, "{farthest} without a wall");
    }
}

/// The nodes of the street from the stalls to the corner above the steps.
const WAY: [usize; 6] = [15, 4287, 4288, 4289, 4290, 16];
/// The last node before the flight, and the one on it.
const BEFORE: usize = 4289;
const UPON: usize = 4290;

#[test]
fn residents_take_the_steps_over_their_links_at_the_nodes_they_have() {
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
        let solid = |id: u32, outline: &[Xz], [bottom, top]: [f32; 2]| {
            Solid::prism(id, outline, bottom.into(), top.into()).unwrap()
        };
        let stone = c.stone();
        let fixed: Vec<_> = (0..)
            .zip(&stone.solids)
            .map(|(id, (outline, y))| solid(id, &outline.map(|p| p.map(f64::from)), *y))
            .collect();
        let scene: Route<'_> = Route {
            nav: &nav,
            surface: &surface,
            fixed: &fixed,
            active: &[],
        };
        let pose = |node: usize| {
            let support = if node == UPON { STEP } else { LAND };
            scene.pose(support, nav.node_xz(node)).unwrap()
        };
        let link = |i: u32| Kind::Link(LinkId(STAIR_ID + i));
        let kind = |a: usize, b: usize| match (a, b) {
            (BEFORE, UPON) => link(0),
            (UPON, BEFORE) => link(1),
            (UPON, _) => link(2),
            (_, UPON) => link(3),
            _ => Kind::Street,
        };
        let leg = |a: usize, b: usize| Leg {
            from: pose(a),
            to: pose(b),
            kind: kind(a, b),
        };
        let changes = |a: usize, b: usize| {
            let report = scene.inspect(leg(a, b));
            let report = report.unwrap_or_else(|e| panic!("{model:?} {a} to {b}: {e:?}"));
            assert_eq!(report.pose, pose(b));
            let support = |id: u32| c.mesh.triangles()[id as usize].support;
            let crossed = report.crossings.iter();
            crossed
                .filter(|x| support(x.from.triangle) != support(x.to.triangle))
                .count()
        };
        // Neighbours in the map today, in both directions.
        let mut crossed = [0; 2];
        for w in WAY.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!(nav.adjacency()[a].iter().any(|edge| edge.to == b));
            crossed[0] += changes(a, b);
            crossed[1] += changes(b, a);
        }
        assert_eq!(crossed, [2, 2]);
        // The roads that leave the corner, one of them beside the wall.
        for (a, b) in [
            (16, 4295),
            (16, 4291),
            (16, 4292),
            (4292, 4293),
            (4293, 4294),
        ] {
            assert_eq!(changes(a, b) + changes(b, a), 0);
        }

        // Feet on the slope, against the tread that is drawn there.
        let foot = pose(UPON).at;
        let [s, side] = local([foot.x, foot.z]);
        let step = ((s - FIRST_RISER_M) / TREAD_M).floor() as usize + 1;
        let street = |at: Vec2| c.street(at);
        let tread = f64::from(Heights(&street).tread(step, side) - PAVING_M);
        let off = foot.y - 0.91 - tread;
        eprintln!("T1B_NODE {model:?} s={s:.3} step={step} off={off:.4}");
        assert!(off.abs() <= c.riser() / 2.0 + 1e-3, "{off}");

        // Nobody crosses without the link, or by the wrong one.
        let direct = Leg {
            from: pose(BEFORE),
            to: pose(16),
            kind: Kind::Street,
        };
        assert!(matches!(scene.check(direct), Err(Block::Boundary { .. })));
        let wrong = Leg {
            kind: link(2),
            ..leg(BEFORE, UPON)
        };
        assert!(scene.check(wrong).is_err());
        // A wall as far as the corner would shut the road beside it. That is
        // why the steps end before it.
        let longer = ring([END_M, 43.0], [-HALF_M, -HALF_M - WALL_M]);
        let mut shut = fixed.clone();
        shut.push(solid(500, &longer, [0.0, 30.0]));
        let shut: Route<'_> = Route {
            fixed: &shut,
            ..scene
        };
        assert!(matches!(
            shut.check(leg(4292, 4293)),
            Err(Block::Obstacle { solid: 500, .. })
        ));
    }
}
