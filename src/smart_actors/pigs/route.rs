//! Petronel alone walks the street graph. The tail of the file comes
//! off first, so none of the other pigs has to close a gap or overtake.
use cathedral_sim::{NavData, Vec3 as Point, WALK_Y, nav::LocalPathBudget};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

pub(super) const COUNT: usize = 9;
pub(super) const STRIDE: f32 = 0.84;
// The chord between adjacent bodies contracts at the River Gate turn.
// Leave space there for the snout of one and the rump of the next.
pub(super) const GAP: f64 = 1.70;
const TROT: f64 = 2.85;

/// The name is a door key in the street graph. Give the pigs room to
/// turn and face the leaf without running along the wall through the
/// stacks of firewood. Two of the doors are round the back of the house.
/// The last point, the doorstep itself, always comes from navigation.
pub(super) struct House {
    pub building: &'static str,
    approach: &'static [(f64, f64)],
}

pub(super) const HOUSES: [House; COUNT] = [
    House {
        building: "omb_f0082",
        approach: &[(-317.72, -95.90)],
    }, // Corin Skell
    House {
        building: "omb_f0085",
        approach: &[(-313.74, -72.08)],
    }, // Corin Kern
    House {
        building: "omb_i0520",
        approach: &[(-339.85, 29.4), (-339.88, 35.10)],
    }, // Renn Crake
    House {
        building: "omb_f0363",
        approach: &[(-279.45, 47.5), (-279.12, 53.61)],
    }, // Bertran Hobbe
    House {
        building: "omb_f0442",
        approach: &[(-251.72, 18.51)],
    }, // Corin Copp
    House {
        building: "omb_f0006",
        approach: &[(-231.625, 2.0)],
    }, // Rohese Sedge
    House {
        building: "omb_f0443",
        approach: &[(-183.80, 2.16)],
    }, // Aubin Wren
    House {
        building: "omb_i0383",
        approach: &[(-108.17, 13.85)],
    }, // Ansel Vell
    House {
        building: "omb_i0480",
        approach: &[(-116.30, 33.04)],
    }, // Sibbe Rud
];

fn street(&(x, z): &(f64, f64)) -> Point {
    Point::new(x, WALK_Y, z)
}

/// Whose a pig is, as a number in `HOUSES`, and the place that it turns off by. In the
/// terraced city also its way from there, as far as the doorstep.
struct Turning {
    home: usize,
    mouth: Point,
    way: Vec<Point>,
}

/// The terraced city has another way to the well, and the alleys above are too far
/// from it or behind a wall. There a pig turns off where the streets take it home the
/// shortest way, and the pigs walk in that order. The one behind Petronel must have
/// left before she stops.
fn turnings(nav: &NavData, gate: Point, well: Point) -> Option<[Turning; COUNT]> {
    let route = nav.route_between(gate, well)?;
    let last = route.length_m - GAP * (COUNT + 1) as f64;
    let mut hers = HashMap::new();
    let mut walked = 0.;
    for (i, &node) in route.nodes.iter().enumerate() {
        if i > 0 {
            walked += route.points[i - 1].distance(route.points[i]);
        }
        hers.insert(node, walked);
    }
    let mut file = Vec::with_capacity(COUNT);
    for (home, house) in HOUSES.iter().enumerate() {
        let way = way_off(nav, nav.door(house.building)?.node, &hers, last)?;
        let (&mouth, way) = way.split_first()?;
        let turning = Turning {
            home,
            mouth: nav.node_point(mouth),
            way: way.iter().map(|&node| nav.node_point(node)).collect(),
        };
        file.push((hers[&mouth], turning));
    }
    file.sort_by(|a, b| a.0.total_cmp(&b.0));
    let file: Vec<Turning> = file.into_iter().map(|(_, turning)| turning).collect();
    file.try_into().ok()
}

/// The shortest way to a door from a street of Petronel's, from the node where it
/// leaves her. It never follows her: a trotting pig would run into her. `hers` tells how
/// far she has come at each node.
fn way_off(
    nav: &NavData,
    door: usize,
    hers: &HashMap<usize, f64>,
    last: f64,
) -> Option<Vec<usize>> {
    let streets = nav.baked_node_count();
    let mut far = vec![f64::INFINITY; streets];
    let mut next = vec![door; streets];
    // No distance is negative, so its bits sort as it does.
    let mut open = BinaryHeap::from([Reverse((0_f64.to_bits(), door))]);
    far[door] = 0.;
    while let Some(Reverse((bits, node))) = open.pop() {
        let length = f64::from_bits(bits);
        if length > far[node] {
            continue;
        }
        if let Some(&walked) = hers.get(&node) {
            if walked > last {
                continue;
            }
            let mut way = vec![node];
            let mut at = node;
            while at != door {
                at = next[at];
                way.push(at);
            }
            return Some(way);
        }
        for edge in &nav.adjacency()[node] {
            let length = length + edge.cost;
            if edge.to < streets && length < far[edge.to] {
                far[edge.to] = length;
                next[edge.to] = node;
                open.push(Reverse((length.to_bits(), edge.to)));
            }
        }
    }
    None
}

impl Turning {
    /// Leave at the closest pass of the actual file to the alley mouth.
    /// No elapsed-time cue, no straight-line fallback through a house.
    fn turn(&self, nav: &NavData, from: Point, at: Point) -> Option<VecDeque<Point>> {
        // A mouth on Petronel's own way is passed close by. Her first step aside at
        // the gate also leads away from it, and is no pass.
        let near = if self.way.is_empty() { 30.0 } else { 8.0 };
        if at == from
            || at.distance_squared(self.mouth) < from.distance_squared(self.mouth)
            || at.distance_squared(self.mouth) > near * near
        {
            return None;
        }
        if !self.way.is_empty() {
            let leg = nav.local_route(at, self.mouth, LocalPathBudget::VISIT)?;
            let way = leg
                .points
                .into_iter()
                .skip(1)
                .chain(self.way.iter().copied());
            let mut path: VecDeque<Point> = way.collect();
            // No step back to a corner that is passed already.
            while path.len() > 1 && nav.segment_walkable_exact(at, path[1]) {
                path.pop_front();
            }
            return Some(path);
        }
        let house = &HOUSES[self.home];
        let door = nav.node_point(nav.door(house.building)?.node);
        let mut path = VecDeque::new();
        let mut length = 0.;
        let mut p = at;
        for q in house.approach.iter().map(street).chain([door]) {
            let leg = nav.local_route(p, q, LocalPathBudget::VISIT)?;
            length += leg.length_m;
            if length > LocalPathBudget::VISIT.max_distance_m {
                return None;
            }
            path.extend(leg.points.into_iter().skip(1));
            p = q;
        }
        Some(path)
    }
}

/// Like the road team, remember metres actually walked, including stops
/// and lane changes. Never seed the trail by projecting back through the
/// curtain wall. The last pig only emerges once there is room for it.
struct Trail(VecDeque<(f64, Point)>);

impl Trail {
    fn record(&mut self, nav: &NavData, next: Point) -> Option<()> {
        let &(distance, last) = self.0.back()?;
        let step = next.distance(last);
        if step == 0. {
            return Some(());
        }
        if step > 2. {
            return None;
        }
        if nav.segment_walkable_exact(last, next) {
            // Merge tiny movements on straights. Keep the actual corner
            // even when the paving across it would be walkable.
            if self.0.len() > 1 {
                let (s, p) = self.0[self.0.len() - 2];
                if distance - s < 0.05
                    && distance - s + step - p.distance(next) < 0.001
                    && nav.segment_walkable_exact(p, next)
                {
                    self.0.pop_back();
                }
            }
            self.0.push_back((distance + step, next));
        } else {
            // A slow frame can straddle two ticks either side of a corner.
            // Wait out an interpolated pose inside the blocked cell and
            // connect the next safe footprint to the last good one.
            if !nav.segment_walkable_exact(next, next) {
                return Some(());
            }
            let route = nav.local_route(
                last,
                next,
                LocalPathBudget {
                    max_distance_m: 2.,
                    max_expansions: 256,
                },
            )?;
            let mut s = distance;
            for step in route.points.windows(2) {
                s += step[0].distance(step[1]);
                self.0.push_back((s, step[1]));
            }
        }
        let oldest = self.0.back()?.0 - GAP * COUNT as f64 - 1.;
        while self.0.len() > 2 && self.0[1].0 < oldest {
            self.0.pop_front();
        }
        Some(())
    }

    fn at(&self, distance: f64) -> Point {
        let i = self.0.partition_point(|(s, _)| *s < distance);
        if i == 0 {
            return self.0[0].1;
        }
        let (s, a) = self.0[i - 1];
        let Some(&(t, b)) = self.0.get(i) else {
            return a;
        };
        a.lerp(b, (distance - s) / (t - s))
    }
}

#[derive(Debug)]
pub(super) enum Way {
    AtGate,
    InFile,
    Trotting(VecDeque<Point>),
    Home(f32),
}

pub(super) struct Pig {
    pub way: Way,
    pub at: Point,
    pub forward: Point,
    pub phase: f32,
    pub walk: f32,
    pub size: f32,
    still: f32,
}

impl Pig {
    pub fn pitch(&self) -> f32 {
        0.94 / self.size
    }

    fn new(index: usize, gate: Point) -> Self {
        Self {
            way: Way::AtGate,
            at: gate,
            forward: Point::X,
            phase: (index as f32 * 0.39).fract(),
            walk: 0.,
            size: [1., 0.89, 0.96, 0.92, 0.98, 0.86, 0.94, 0.9, 0.99][index],
            still: 0.,
        }
    }

    fn stride(&mut self, previous: Point, dt: f32) {
        let step = self.at.distance(previous) as f32;
        if step > 0. {
            self.phase = (self.phase + step / (self.size * STRIDE)).fract();
            self.walk = (self.walk + step * 6.).min(1.);
            self.still = 0.;
        } else {
            self.still += dt;
            if self.still > 0.075 {
                self.walk = (self.walk - dt * 7.).max(0.);
            }
        }
    }
}

pub(super) struct Drive {
    pub pigs: [Pig; COUNT],
    turnings: [Turning; COUNT],
    trail: Trail,
    pub next: usize,
}

impl Drive {
    pub fn new(gate: Point) -> Self {
        Self {
            pigs: std::array::from_fn(|i| Pig::new(i, gate)),
            turnings: std::array::from_fn(|home| Turning {
                home,
                mouth: street(&HOUSES[home].approach[0]),
                way: Vec::new(),
            }),
            trail: Trail(VecDeque::from([(0., gate)])),
            next: 0,
        }
    }

    /// This evening's file, from the gate to the well.
    pub fn towards(nav: &NavData, gate: Point, well: Point) -> Option<Self> {
        let mut drive = Self::new(gate);
        if nav.is_terraced() {
            drive.turnings = turnings(nav, gate, well)?;
        }
        Some(drive)
    }

    /// The building that a pig lives in.
    pub fn home(&self, pig: usize) -> &'static str {
        HOUSES[self.turnings[pig].home].building
    }

    /// Reject a discontinuity instead of sweeping the file across it.
    pub fn advance(&mut self, nav: &NavData, leader: Point, dt: f32) -> Option<()> {
        if self.next < COUNT {
            self.trail.record(nav, leader)?;
        }
        let travelled = self.trail.0.back()?.0;
        for (i, pig) in self.pigs.iter_mut().enumerate() {
            let old = pig.at;
            match &mut pig.way {
                Way::AtGate | Way::InFile => {
                    let s = travelled - GAP * (COUNT - i) as f64;
                    if s < 0. {
                        continue;
                    }
                    pig.way = Way::InFile;
                    let to = self.trail.at(s);
                    // The centre stays on the polyline. Looking across the
                    // shoulders smooths the heading without cutting the corner.
                    pig.at = if nav.segment_walkable_exact(old, to) {
                        to
                    } else {
                        // A frame crossed a bend. Take the bend first.
                        self.trail
                            .0
                            .iter()
                            .rev()
                            .find(|(t, p)| {
                                *t < s && *t >= s - 2. && nav.segment_walkable_exact(old, *p)
                            })?
                            .1
                    };
                    let heading = self.trail.at(s + 0.36) - self.trail.at(s - 0.36);
                    pig.forward = heading.normalize_or(pig.forward);
                    if i == self.next
                        && let Some(path) = self.turnings[i].turn(nav, old, pig.at)
                    {
                        pig.way = Way::Trotting(path);
                        self.next += 1;
                    }
                }
                Way::Trotting(path) => {
                    // Finish each leg on its own frame, even on a slow host.
                    let to = *path.front()?;
                    let delta = to - old;
                    let step = TROT * f64::from(dt);
                    let dir = delta.normalize_or(pig.forward);
                    pig.forward = pig.forward.lerp(dir, (step * 4.).min(1.)).normalize_or(dir);
                    if delta.length() <= step {
                        pig.at = to;
                        path.pop_front();
                        if path.is_empty() {
                            pig.forward = dir;
                            pig.way = Way::Home(0.);
                        }
                    } else {
                        pig.at = old + dir * step;
                    }
                }
                Way::Home(age) => *age += dt,
            }
            pig.stride(old, dt);
        }
        Some(())
    }
}
