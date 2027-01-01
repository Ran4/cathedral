//! Exact local routes. Separate from the street graph: no snapped endpoints,
//! unvalidated final stride, widening search, or fallback city journey.
use super::{HeapEntry, NavData, WALK_Y};
use crate::{Movement, math::Vec3, work};
use std::{cell::RefCell, collections::BinaryHeap};

#[derive(Debug, Clone, Copy)]
pub struct LocalPathBudget {
    pub max_distance_m: f64,
    pub max_expansions: usize,
}

impl LocalPathBudget {
    pub const CHANGE_SPOT: Self = Self {
        max_distance_m: 15.0,
        max_expansions: 4096,
    };
    pub const VISIT: Self = Self {
        max_distance_m: 30.0,
        max_expansions: 8192,
    };
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocalRoute {
    /// Includes the exact origin and destination, on WALK_Y.
    pub points: Vec<Vec3>,
    pub length_m: f64,
    pub expanded_cells: usize,
}

impl LocalRoute {
    pub fn into_movement(self, gait_phase: f64) -> Movement {
        Movement {
            path: self.points.into_iter().skip(1).collect(),
            speed: 0.0,
            gait_phase,
            patrol: None,
            choke_wait: 0.0,
            exact_local: true,
        }
    }
}

thread_local! {
    /// The sim is pumped from one thread, which needs one.
    static SHEET: RefCell<Sheet> = RefCell::default();
}

/// What [`NavData::local_route`] writes on: a search among the houses may look at sixty thousand
/// cells and reaches a few hundred of them, so nothing is wiped out between two searches. Each has
/// a number of its own instead, and what was written under a lower one counts as empty.
#[derive(Default)]
struct Sheet {
    /// The even number of this search.
    search: u32,
    /// The number of the last search that reached a cell, and one more when it was done with it.
    seen: Vec<u32>,
    costs: Vec<f64>,
    came: Vec<u32>,
    open: BinaryHeap<HeapEntry>,
}

impl Sheet {
    fn turn(&mut self, cells: usize) {
        if self.seen.len() < cells {
            self.seen.resize(cells, 0);
            self.costs.resize(cells, f64::INFINITY);
            self.came.resize(cells, 0);
        }
        if self.search >= u32::MAX - 3 {
            self.seen.fill(0);
            self.search = 0;
        }
        self.search += 2;
        self.open.clear();
    }

    fn cost(&self, cell: usize) -> f64 {
        if self.seen[cell] >= self.search {
            self.costs[cell]
        } else {
            f64::INFINITY
        }
    }

    fn is_closed(&self, cell: usize) -> bool {
        self.seen[cell] > self.search
    }

    fn close(&mut self, cell: usize) {
        self.seen[cell] = self.search + 1;
    }

    /// From the cell `came`, at so much of the way, where the `whole` of it is no shorter.
    fn reach(&mut self, cell: usize, cost: f64, came: usize, whole: f64) {
        self.seen[cell] = self.search;
        self.costs[cell] = cost;
        self.came[cell] = came as u32;
        self.open.push(HeapEntry { cost: whole, node: cell });
    }
}

/// So many of the street nodes nearest to a place are tried for a way out to the streets. From a
/// yard among houses the nearest of them can all lie in the streets behind. With sixteen there
/// was no way out of the yard in the level city where Jonet Ashe begins the day.
const NEAR_NODES: usize = 32;

/// The street node of the Lanthorn, in both cities. It lies outside, by the transept. Every
/// save holds it as the place of the prayers there, so it stays where it is.
pub(crate) const LANTHORN: Vec3 = Vec3::new(-44.375, WALK_Y, -6.625);
/// Everybody who stands in its nave leaves this much free on either side of the axis.
const AISLE_M: f64 = 1.0;
/// The gaps between the rows there: the one before the first row, the one behind the last,
/// and how far the next one lies from each.
const GAPS_Z: [f64; 2] = [34.6, 71.0];
const ROW_M: f64 = 1.4;
/// Nearer the altar only the runner is open, and four mothers stand across it on a Bellday.
/// Along here, at its edge, there is a way past them.
const EDGE_M: f64 = 3.3;
/// The leaves of the west doors begin here, and here is their sill.
const DOORS_Z: [f64; 2] = [72.0, 81.25];
/// So near the doors the street graph is a line as narrow as a body.
const NARROW_M: f64 = 6.0;

/// On the floor of the Lanthorn that people walk on: the runner from the west doors to the
/// middle bay, and the nave between its piers. Keep this in step with NAVE_FLOORS in
/// bake_navigation.py.
pub fn in_the_nave(x: f64, z: f64) -> bool {
    let floors = [(3.75, 29.0..=81.5), (11.5, 34.0..=71.5)];
    let mut floors = floors.iter();
    floors.any(|(half, along)| x.abs() <= *half && along.contains(&z))
}

impl NavData {
    /// The nave of the Lanthorn is a cul-de-sac behind the open west doors. It has no
    /// street vertices of its own. The nearest one in plan may be on the wrong
    /// side of a wall.
    pub(crate) fn nave_door(&self, point: Vec3) -> Option<usize> {
        in_the_nave(point.x, point.z)
            .then(|| self.place("The Great Rose and eye").map(|place| place.node))
            .flatten()
    }

    /// From a point in the nave to its aisle, by the gap behind the row it is in, or by the
    /// one it is in already. The other way round it ends with a step towards the altar, so
    /// whoever comes in faces that.
    fn nave_aisle(point: Vec3) -> Vec<Vec3> {
        let at = |x: f64, z: f64| Vec3::new(x, WALK_Y, z);
        let mut way = vec![at(point.x, point.z)];
        if point.x.abs() <= AISLE_M || point.z >= DOORS_Z[0] {
            return way;
        }
        let row = ((point.z - GAPS_Z[0]) / ROW_M - 0.25).ceil().max(0.0);
        let gap = (GAPS_Z[0] + row * ROW_M).min(GAPS_Z[1]);
        let mut side = point.x;
        if point.z < 34.0 {
            side = EDGE_M.copysign(point.x);
            way.push(at(side, point.z));
        }
        way.extend([at(side, gap), at(0.5_f64.copysign(point.x), gap)]);
        way
    }

    /// From a point in the nave to the sill of the west doors, and the street node
    /// beside it: along the aisle, and out over the whole width of the doors.
    pub(crate) fn nave_way(&self, point: Vec3) -> Option<(usize, LocalRoute)> {
        let node = self.nave_door(point)?;
        let at = |x: f64, z: f64| Vec3::new(x, WALK_Y, z);
        let mut way = Self::nave_aisle(point);
        if point.z < DOORS_Z[0] {
            way.push(at(point.x.clamp(-0.5, 0.5), DOORS_Z[0]));
        }
        way.push(at((point.x * 0.3).clamp(-3.0, 3.0), DOORS_Z[1]));
        Some((node, self.straight_through(way)?))
    }

    /// Joins the way `out` of the nave, which ends on the sill, with the walk along the
    /// `street` that goes on from its node. Whoever can goes straight on to where that is
    /// wide, and not in file through the line before it.
    pub(crate) fn out_to_the_street(&self, out: &mut Vec<Vec3>, street: Vec<Vec3>) {
        let doors = Vec3::new(0.0, WALK_Y, DOORS_Z[1]);
        let line = street.iter().take_while(|at| at.distance(doors) < NARROW_M);
        let line = line.count();
        let wide = street.get(line).zip(out.last());
        let open = wide.is_some_and(|(at, sill)| self.segment_walkable_exact(*sill, *at));
        out.extend(street.into_iter().skip(if open { line } else { 0 }));
    }

    /// The walk along `points`, if every stretch of it is open.
    fn straight_through(&self, mut points: Vec<Vec3>) -> Option<LocalRoute> {
        points.dedup();
        let mut stretches = points.windows(2);
        let open = stretches.all(|p| self.segment_walkable_exact(p[0], p[1]));
        open.then(|| LocalRoute {
            length_m: points.windows(2).map(|p| p[0].distance(p[1])).sum(),
            points,
            expanded_cells: 0,
        })
    }

    /// Imported street workers, including the verger, still start on the
    /// apron. Opening the nave must not move any of their starting places.
    pub(crate) fn street_start(&self, point: Vec3) -> bool {
        self.nave_door(point).is_none() && self.segment_walkable_exact(point, point)
    }

    /// Initial placement only, before a body is published. Imported authored
    /// coordinates can be in a wall or precisely on a conservative blocked
    /// boundary. Return the closest safe cell centre within a hard local bound;
    /// this is never an escape/teleport operation for a live mover.
    pub fn initial_surface_position(
        &self,
        position: Vec3,
        limit_m: f64,
        occupied: &[Vec3],
    ) -> Option<Vec3> {
        if !position.is_finite() || !limit_m.is_finite() || !(0.0..=40.0).contains(&limit_m) {
            return None;
        }
        if self.street_start(position) {
            return Some(position);
        }
        let g = self.grid;
        let col = ((position.x - g.x0) / g.cell_m).floor() as isize;
        let row = ((position.z - g.z0) / g.cell_m).floor() as isize;
        let cells = (limit_m / g.cell_m).ceil() as isize + 1;
        let mut best: Option<(f64, Vec3)> = None;
        for radius in 0..=cells {
            for r in row - radius..=row + radius {
                for c in col - radius..=col + radius {
                    if (r - row).abs() != radius && (c - col).abs() != radius {
                        continue;
                    }
                    let p = Vec3::new(
                        g.x0 + (c as f64 + 0.5) * g.cell_m,
                        WALK_Y,
                        g.z0 + (r as f64 + 0.5) * g.cell_m,
                    );
                    let distance = p.distance(Vec3::new(position.x, WALK_Y, position.z));
                    if distance > limit_m || best.is_some_and(|(d, _)| distance >= d) {
                        continue;
                    }
                    if self.nave_door(p).is_some()
                        || occupied.iter().any(|other| p.distance(*other) < 1.2)
                    {
                        continue;
                    }
                    // An extra 15cm in eight directions protects a standing
                    // initial body beyond the already agent-eroded bitset.
                    if (0..8).all(|i| {
                        let angle = i as f64 * std::f64::consts::TAU / 8.0;
                        let probe = p + Vec3::new(angle.cos() * 0.15, 0.0, angle.sin() * 0.15);
                        self.nave_door(probe).is_none() && self.segment_walkable_exact(p, probe)
                    }) {
                        best = Some((distance, p));
                    }
                }
            }
            if best.is_some_and(|(d, _)| radius as f64 * g.cell_m - g.cell_m > d) {
                break;
            }
        }
        best.map(|(_, p)| p)
    }

    /// Where a walk across the plane from `point` joins the street graph: the
    /// first of the [`NEAR_NODES`] street nodes nearest it, within 30 m, that a
    /// local route reaches, and that route. Street nodes only: a connector is
    /// a walk across the plane. The nave has a single, longer approach, which
    /// ends beside its node. Check every crossed cell without expanding the
    /// search budget.
    pub fn street_connector(&self, point: Vec3) -> Option<(usize, LocalRoute)> {
        if self.nave_door(point).is_some() {
            return self.nave_way(point);
        }
        let place = [point.x, point.y, point.z].map(f64::to_bits);
        if self.dead_ends.places().contains(&place) {
            return None;
        }
        // Most nodes are far off, and the root of the distance takes the longest.
        let near = |n: &usize| {
            let [x, z] = self.node_xz(*n);
            (x - point.x).abs() < 30.1 && (z - point.z).abs() < 30.1
        };
        let mut nearest: Vec<_> = (0..self.baked_node_count())
            .filter(near)
            .map(|n| (point.distance(self.node_point(n)), n))
            .filter(|(distance, _)| *distance <= 30.0)
            .collect();
        nearest.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let found = nearest.into_iter().take(NEAR_NODES).find_map(|(_, n)| {
            self.local_route(point, self.node_point(n), LocalPathBudget::VISIT)
                .map(|route| (n, route))
        });
        if found.is_none() {
            self.dead_ends.places().insert(place);
        }
        found
    }

    /// A necessary long journey with exact, bounded local connectors at each
    /// end. Only graph search is city-wide; failed connectors do not widen the
    /// local search. Optional resident walks never call this method.
    pub fn connected_route(&self, from: Vec3, to: Vec3, lane: f64) -> Option<LocalRoute> {
        let inside = [from, to].map(|end| self.nave_door(end).is_some());
        if inside == [true, true] && from.distance(to) > 1.5 {
            let [mut points, mut back] = [(from, to), (to, from)].map(|(end, other)| {
                let mut way = Self::nave_aisle(end);
                if end.z >= DOORS_Z[0] && other.z < DOORS_Z[0] {
                    way.push(Vec3::new(end.x.clamp(-0.5, 0.5), WALK_Y, DOORS_Z[0]));
                }
                way
            });
            // Along one and the same gap nobody goes by the aisle.
            if points.len() == 3 && back.len() == 3 && points[1].z == back[1].z {
                points.pop();
                back.pop();
            }
            points.extend(back.into_iter().rev());
            return self.straight_through(points);
        }
        // Between the street and the nave the only way is by the aisle.
        if inside[0] == inside[1]
            && let Some(local) = self.local_route(from, to, LocalPathBudget::VISIT)
        {
            return Some(local);
        }
        let (start, mut first) = self.street_connector(from)?;
        let (end, mut last) = self.street_connector(to)?;
        let route = self.route_nodes(start, end)?;
        let mut street = self.offset_route(&route, lane);
        let lane_start = *street.first()?;
        // The graph start may itself be shifted. This sideways connector is
        // checked independently, not assumed valid from the adjacent lane.
        if !self.segment_walkable_exact(self.node_point(start), lane_start) {
            return None;
        }
        if inside[1] {
            street.reverse();
            self.out_to_the_street(&mut last.points, street);
            last.points.reverse();
            street = last.points;
        } else {
            street.extend(last.points.into_iter().rev());
        }
        if inside[0] {
            self.out_to_the_street(&mut first.points, street);
        } else {
            first.points.extend(street);
        }
        first.points.dedup();
        if !first
            .points
            .windows(2)
            .all(|p| self.segment_walkable_exact(p[0], p[1]))
        {
            return None;
        }
        first.length_m = first.points.windows(2).map(|p| p[0].distance(p[1])).sum();
        first.expanded_cells += last.expanded_cells;
        Some(first)
    }

    /// Conservative supercover of the eroded surface. Check every grid crossing
    /// and each interval between crossings, including BOTH cells along a grid
    /// boundary and all FOUR cells at a corner. A brief corner clip cannot hide
    /// between samples. Local connectors, shared lanes and actual humanoid
    /// movement all use this same swept predicate.
    pub fn segment_walkable_exact(&self, a: Vec3, b: Vec3) -> bool {
        if !a.is_finite()
            || !b.is_finite()
            || !self.is_walkable(a.x, a.z)
            || !self.is_walkable(b.x, b.z)
        {
            return false;
        }
        let g = self.grid;
        let ax = (a.x - g.x0) / g.cell_m;
        let az = (a.z - g.z0) / g.cell_m;
        let bx = (b.x - g.x0) / g.cell_m;
        let bz = (b.z - g.z0) / g.cell_m;
        // Where it crosses the lines of one direction, from `a` to `b`.
        let crossings = |start: f64, end: f64| {
            let (low, high) = if (end - start).abs() < 1e-12 {
                (1, 0)
            } else {
                (start.min(end).ceil() as i64, start.max(end).floor() as i64)
            };
            (low..=high)
                .map(move |line| if end > start { line } else { low + high - line })
                .map(move |line| (line as f64 - start) / (end - start))
                .filter(|t| *t > 0.0 && *t < 1.0)
        };
        // The cells on both sides of a line that lies as near as this.
        let sides = |x: f64| {
            let below = x as isize;
            let over = x - below as f64;
            if over < 1e-8 {
                [below - 1, below]
            } else if 1.0 - over < 1e-8 {
                [below, below + 1]
            } else {
                [below; 2]
            }
        };
        let clear = |t: f64| {
            let cols = sides(ax + (bx - ax) * t);
            let rows = sides(az + (bz - az) * t);
            rows.into_iter().all(|r| {
                cols.into_iter().all(|c| {
                    r >= 0
                        && c >= 0
                        && (r as usize) < g.h
                        && (c as usize) < g.w
                        && self.cell_walkable(r as usize, c as usize)
                })
            })
        };
        let (mut xs, mut zs) = (crossings(ax, bx).peekable(), crossings(az, bz).peekable());
        let mut before = 0.0;
        if !clear(before) {
            return false;
        }
        loop {
            let nearest = match (xs.peek(), zs.peek()) {
                (Some(x), Some(z)) if x <= z => xs.next(),
                (Some(_), None) => xs.next(),
                _ => zs.next(),
            };
            let t = nearest.unwrap_or(1.0);
            if !clear(t) || !clear((before + t) * 0.5) {
                return false;
            }
            if nearest.is_none() {
                return true;
            }
            before = t;
        }
    }

    /// A bounded eight-neighbour A* on the quarter-metre surface. The route
    /// budget includes both exact endpoint connectors. Failure is ordinary;
    /// callers retain their current spot and back off before another attempt.
    pub fn local_route(&self, from: Vec3, to: Vec3, budget: LocalPathBudget) -> Option<LocalRoute> {
        let mut expanded = 0;
        let route = SHEET
            .with_borrow_mut(|sheet| self.search_surface(from, to, budget, sheet, &mut expanded));
        if expanded > 0 {
            work::count(|work| {
                work.walks += 1;
                work.walks_lost += u64::from(route.is_none());
                work.cells += expanded as u64;
            });
        }
        route
    }

    fn search_surface(
        &self,
        from: Vec3,
        to: Vec3,
        budget: LocalPathBudget,
        sheet: &mut Sheet,
        expanded: &mut usize,
    ) -> Option<LocalRoute> {
        let limit = budget.max_distance_m;
        // Public callers cannot accidentally request a city-sized grid search.
        if !limit.is_finite()
            || !(0.0..=30.0).contains(&limit)
            || budget.max_expansions == 0
            || budget.max_expansions > 8192
            || !from.is_finite()
            || !to.is_finite()
        {
            return None;
        }
        let from = Vec3::new(from.x, WALK_Y, from.z);
        let to = Vec3::new(to.x, WALK_Y, to.z);
        let direct = from.distance(to);
        if direct > limit {
            return None;
        }
        if self.segment_walkable_exact(from, to) {
            return Some(LocalRoute {
                points: vec![from, to],
                length_m: direct,
                expanded_cells: 0,
            });
        }
        let g = self.grid;
        let (sr, sc) = g.cell(from.x, from.z)?;
        let (tr, tc) = g.cell(to.x, to.z)?;
        let centre = |r, c| {
            let (x, z) = g.centre(r, c);
            Vec3::new(x, WALK_Y, z)
        };
        let start = centre(sr, sc);
        let target = centre(tr, tc);
        if !self.segment_walkable_exact(from, start) || !self.segment_walkable_exact(target, to) {
            return None;
        }
        let radius = (limit / g.cell_m).ceil() as usize + 1;
        let lo_r = sr.saturating_sub(radius);
        let lo_c = sc.saturating_sub(radius);
        let hi_r = (sr + radius).min(g.h - 1);
        let hi_c = (sc + radius).min(g.w - 1);
        if tr < lo_r || tr > hi_r || tc < lo_c || tc > hi_c {
            return None;
        }
        let w = hi_c - lo_c + 1;
        let cells = w.checked_mul(hi_r - lo_r + 1)?;
        if cells > 65536 {
            return None;
        }
        let index = |r, c| (r - lo_r) * w + c - lo_c;
        let cell = |i: usize| (i / w + lo_r, i % w + lo_c);
        let s = index(sr, sc);
        let goal = index(tr, tc);
        sheet.turn(cells);
        let first = from.distance(start);
        sheet.reach(s, first, s, first + start.distance(to));
        while let Some(HeapEntry { node, .. }) = sheet.open.pop() {
            if sheet.is_closed(node) {
                continue;
            }
            if *expanded == budget.max_expansions {
                return None;
            }
            *expanded += 1;
            sheet.close(node);
            let (r, c) = cell(node);
            if node == goal {
                let mut raw = vec![to, target];
                let mut cur = node;
                while cur != s {
                    cur = sheet.came[cur] as usize;
                    let (r, c) = cell(cur);
                    raw.push(centre(r, c));
                }
                raw.push(from);
                raw.reverse();
                raw.dedup();
                let mut points = vec![from];
                let mut anchor = 0;
                for next in 1..raw.len() {
                    if !self.segment_walkable_exact(raw[anchor], raw[next]) {
                        if next == anchor + 1 {
                            return None;
                        }
                        points.push(raw[next - 1]);
                        anchor = next - 1;
                    }
                }
                if points.last() != Some(&to) {
                    points.push(to);
                }
                let length_m = points.windows(2).map(|p| p[0].distance(p[1])).sum();
                return (length_m <= limit).then_some(LocalRoute {
                    points,
                    length_m,
                    expanded_cells: *expanded,
                });
            }
            for (dr, dc) in [
                (-1isize, 0isize),
                (0, -1),
                (0, 1),
                (1, 0),
                (-1, -1),
                (-1, 1),
                (1, -1),
                (1, 1),
            ] {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < lo_r as isize
                    || nr > hi_r as isize
                    || nc < lo_c as isize
                    || nc > hi_c as isize
                {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                let next = index(nr, nc);
                if sheet.is_closed(next) || !self.cell_walkable(nr, nc) {
                    continue;
                }
                if dr != 0 && dc != 0 && (!self.cell_walkable(r, nc) || !self.cell_walkable(nr, c))
                {
                    continue;
                }
                let p = centre(nr, nc);
                let cost = sheet.costs[node]
                    + g.cell_m
                        * if dr != 0 && dc != 0 {
                            std::f64::consts::SQRT_2
                        } else {
                            1.0
                        };
                if cost < sheet.cost(next) {
                    let whole = cost + p.distance(to);
                    if whole <= limit {
                        sheet.reach(next, cost, node, whole);
                    }
                }
            }
        }
        None
    }
}
