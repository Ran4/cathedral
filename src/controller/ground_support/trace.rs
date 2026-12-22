//! Partition a straight horizontal leg where the supporting feature can
//! change. A wall slide starts a new leg with a new footprint query.
use super::*;
use geometry::{Bounds, Closed, Exit, Line, edge_interval};

#[derive(Clone, Copy)]
pub(super) struct Join {
    pub passage: Passage,
    pub time: Interval,
    pub forward: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Stop {
    edge: Closed,
    time: f64,
    normal: Vec3,
}

impl Stop {
    pub fn blocks(self, support: SupportId) -> bool {
        self.edge.from == support
    }
}

pub(super) fn same_height(a: f64, b: f64) -> bool {
    // Arithmetic tolerance when continuing adjacent affine pieces. Saved
    // poses have their own directed contact limits in probe.
    let scale = (a.abs().max(b.abs()) as f32).max(1.);
    (a - b).abs() <= 2. * f64::from(scale.next_up() - scale)
}

impl Scratch {
    fn add_exit(&mut self, exit: Exit, q: DVec2, d: DVec2) {
        let (a, b) = match exit {
            Exit::Open(p) => (p.a, p.b),
            Exit::Shut(c) => (c.a, c.b),
        };
        let Some(time) = edge_interval(a, b, q, d) else {
            return;
        };
        let outward = (b.as_dvec2() - a.as_dvec2()).perp().normalize();
        let direction = outward.dot(d);
        match exit {
            Exit::Open(passage) => {
                self.joins.push(Join {
                    passage,
                    time,
                    forward: direction > 0.,
                });
            }
            Exit::Shut(edge) if direction > 0. => {
                let n = if time.inward_hit == DVec2::ZERO {
                    -outward
                } else {
                    time.inward_hit
                };
                self.stops.push(Stop {
                    edge,
                    time: time.lo,
                    normal: Vec3::new(n.x as f32, 0., n.y as f32),
                });
            }
            _ => {}
        }
    }

    pub fn prepare(&mut self, scene: &Scene<'_>, at: Vec3, delta: Vec3) {
        self.bands.clear();
        self.pieces.clear();
        self.joins.clear();
        self.stops.clear();
        let q = at.xz().as_dvec2();
        let d = (at + delta).xz().as_dvec2() - q;
        let bounds = Bounds::sweep(q, d);
        // T1B's triangle index is per support. Ask once per local layer,
        // including *other* layers for overhead decks and free flight.
        let map = &scene.bindings.street;
        map.index.query(bounds, &mut self.slots);
        self.panels.clear();
        let mut previous = None;
        for &slot in &self.slots {
            let support = map.patches[slot as usize];
            if previous != Some(support) {
                scene.street.visit_bounds(
                    support,
                    bounds.lo.to_array(),
                    bounds.hi.to_array(),
                    |id| self.panels.push(id),
                );
                previous = Some(support);
            }
        }
        self.panels.sort_unstable();
        for i in 0..self.panels.len() {
            let id = self.panels[i];
            let face = &scene.street.triangles()[id as usize];
            if let Some(band) = scene.street_band(id, q, d) {
                band.emit(face.support, &mut self.pieces);
                self.bands.push(band);
            }
            if let Some(exits) = scene.bindings.street.exits.get(&id) {
                for &exit in exits {
                    self.add_exit(exit, q, d);
                }
            }
        }
        scene.bindings.passage_index.query(bounds, &mut self.slots);
        for i in 0..self.slots.len() {
            self.add_exit(
                Exit::Open(scene.bindings.passages[self.slots[i] as usize]),
                q,
                d,
            );
        }
        scene.collect_solids(at, delta, self);
        for &key in &self.solids {
            let Some(owner) = scene.solid_footing(key) else {
                continue;
            };
            let solid = scene.solid(key);
            if let Some(time) = solid.interval(at.xz(), d.as_vec2()) {
                let line = Line {
                    y: f64::from(solid.vertical().1),
                    ..Line::default()
                };
                self.pieces.push(Piece { time, line, owner });
            }
        }
        self.stats.candidate_triangles += self.panels.len();
        self.stats.face_pieces += self.pieces.len();
        self.stationary.clear();
        if delta == Vec3::ZERO {
            self.collect_spans(scene, at.xz());
        }
    }

    pub fn partitions(&mut self) {
        let events = &mut self.events;
        events.clear();
        events.extend([0., 1.]);
        for join in &self.joins {
            events.extend([join.time.lo, join.time.hi]);
        }
        for stop in &self.stops {
            events.push(stop.time);
        }
        // Sorted intervals bound the pair work to local overlaps, even for
        // a long tether correction across many consecutive street patches.
        self.pieces.sort_unstable_by(|a, b| {
            a.time
                .lo
                .total_cmp(&b.time.lo)
                .then_with(|| rank(a.owner).cmp(&rank(b.owner)))
        });
        for (i, p) in self.pieces.iter().enumerate() {
            events.extend([p.time.lo, p.time.hi]);
            for other in &self.pieces[i + 1..] {
                if other.time.lo >= p.time.hi {
                    break;
                }
                let rate = p.line.dy - other.line.dy;
                if rate != 0. {
                    let t = (other.line.y - p.line.y) / rate;
                    if t > other.time.lo && t < p.time.hi.min(other.time.hi) {
                        events.push(t);
                    }
                }
            }
        }
        events.sort_unstable_by(f64::total_cmp);
        events.dedup_by(|a, b| *a == *b);
    }

    fn passage(&self, from: SupportId, to: SupportId, t: f64) -> Option<LinkId> {
        self.joins
            .iter()
            .filter(|j| {
                j.forward
                    && j.passage.from == from
                    && j.passage.to == to
                    && j.time.lo <= t
                    && t <= j.time.hi
            })
            .map(|j| j.passage.id)
            .min_by_key(|id| id.0)
    }

    fn continuing(&self, previous: Footing, p: Piece, t: f64) -> Option<Footing> {
        let mut next = p.owner;
        if previous.support == p.owner.support {
            next.via = previous.via.filter(|&id| {
                self.joins
                    .iter()
                    .any(|j| j.passage.id == id && j.time.lo <= t && t < j.time.hi)
            });
        } else {
            next.via = Some(self.passage(previous.support, p.owner.support, t)?);
        }
        Some(next)
    }

    /// The last infinitesimal interval can still bear on the old side
    /// while the stored endpoint is *exactly* tangent to its rear edge.
    /// Retain the permitted partner before the stationary query loses the
    /// direction of travel.
    pub fn endpoint_successor(&self, old: Footing, y: f32) -> Option<SupportId> {
        if self.joins.is_empty() {
            return None;
        }
        self.pieces.iter().find_map(|p| {
            let support = p.owner.support;
            (support != old.support
                && p.time.hi == 1.
                && same_height(p.line.at(1.), f64::from(y))
                && self.passage(old.support, support, 1.).is_some())
            .then_some(support)
        })
    }

    /// Take the highest right-hand continuation of the current bearing.
    /// Discontinuities (including a step of just 0.1 m) need a separate sweep.
    fn continuation(&self, previous: Footing, a: f64, b: f64, y: f64) -> Option<Piece> {
        let mut winner: Option<Piece> = None;
        for &p in &self.pieces {
            if p.time.lo > a || p.time.hi < b {
                continue;
            }
            let start = p.line.at(a);
            if !same_height(start, y) {
                continue;
            }
            let Some(owner) = self.continuing(previous, p, a) else {
                continue;
            };
            let prefer = |f: Footing| {
                (
                    f.support != previous.support,
                    f.bearing != previous.bearing,
                    rank(f),
                )
            };
            if winner.is_none_or(|old| {
                let diff = p.line.at(b) - old.line.at(b);
                diff > 1e-10 || (diff.abs() <= 1e-10 && prefer(owner) < prefer(old.owner))
            }) {
                winner = Some(Piece { owner, ..p });
            }
        }
        winner
    }

    pub fn measure(&mut self, scene: &Scene<'_>, owner: Footing) {
        if let Face::Triangle(id) = owner.bearing
            && let Some(band) = self.bands.iter().find(|b| b.source == Source::Surface(id))
        {
            let grade = band.grade;
            let ramp = scene.bindings.street.ramp[id as usize];
            self.stats.max_grade = self.stats.max_grade.max(grade);
            self.stats.ramp_over_016 |= ramp && grade > 0.16;
            self.stats.street_over_012 |= !ramp && grade > 0.12;
        }
    }

    /// An adjacent, coplanar solid is not a free change of support.
    /// A lower level remains a real fall. A higher one is hit by the sweep.
    fn unlinked(
        &self,
        scene: &Scene<'_>,
        previous: Footing,
        t: f64,
        y: f64,
        d: DVec2,
    ) -> Option<Contact> {
        let p = self.pieces.iter().find(|p| {
            p.time.lo <= t
                && p.time.hi > t
                && previous.support != p.owner.support
                && same_height(p.line.at(t), y)
                && self.passage(previous.support, p.owner.support, t).is_none()
        })?;
        let source = match p.owner.bearing {
            Face::Triangle(i) => Source::Surface(i),
            Face::SolidTop(id) => {
                let key = self
                    .solids
                    .iter()
                    .copied()
                    .find(|&k| scene.owner(k).is_some_and(|o| o.id == id))
                    .or_else(|| {
                        self.bands.iter().find_map(|band| match band.source {
                            Source::Solid(key, Some(solid)) if solid == id => Some(key),
                            _ => None,
                        })
                    })?;
                scene.source(key)
            }
        };
        let n = if p.time.inward_hit == DVec2::ZERO {
            -d.normalize_or_zero()
        } else {
            p.time.inward_hit
        };
        Some(Contact {
            source,
            normal: Vec3::new(n.x as f32, 0., n.y as f32),
            time: t as f32,
        })
    }
}

fn rank(f: Footing) -> (u32, u8, u32) {
    match f.bearing {
        Face::Triangle(i) => (f.support.0, 0, i),
        Face::SolidTop(id) => (f.support.0, 1, id.0),
    }
}

/// Exact first contact against the street and existing colliders on one
/// affine interval. Collider times are relative to this piece.
fn first_hit(
    scene: &Scene<'_>,
    scratch: &mut Scratch,
    interval: (f64, f64),
    from: Vec3,
    to: Vec3,
    heights: (f64, f64),
    walking: Option<DVec2>,
) -> Option<Contact> {
    let (a, b) = interval;
    let (y0, y1) = heights;
    let way = walking.map_or((to - from).xz(), |d| d.as_vec2());
    let walking = walking.is_some();
    let mut first = scene.sweep_solids(from, to - from, way, scratch);
    if walking && first.is_some_and(|c| c.normal.y > 0. && c.time >= 1.) {
        first = None;
    }
    for band in &scratch.bands {
        if matches!(band.source, Source::Solid(..)) {
            scratch.stats.solid_sweeps += 1;
        }
        if let Some(hit) = band.hit(a, b, y0, y1) {
            // Merely reaching the next upward facet at this partition is
            // resolved by the next bearing. It cannot consume a slide plane.
            if walking && hit.normal.y > 0. && hit.time >= 1. {
                continue;
            }
            if first.is_none_or(|old| hit.time < old.time - SWEEP_EPSILON) {
                first = Some(hit);
            }
        }
    }
    first
}

pub(super) enum End {
    Complete(Option<Footing>),
    Release(Footing),
    /// The bearing plane at a hit determines the legal horizontal slide.
    Block(Contact, Option<(Footing, DVec2)>),
}

pub(super) struct Leg {
    pub position: Vec3,
    pub time: f32,
    pub end: End,
}

pub(super) fn air(scene: &Scene<'_>, at: Vec3, delta: Vec3, scratch: &mut Scratch) -> Leg {
    let to = at + delta;
    let heights = (f64::from(at.y), f64::from(to.y));
    if let Some(hit) = first_hit(scene, scratch, (0., 1.), at, to, heights, None) {
        Leg {
            position: at + (to - at) * hit.time,
            time: hit.time,
            end: End::Block(hit, None),
        }
    } else {
        Leg {
            position: to,
            time: 1.,
            end: End::Complete(None),
        }
    }
}

pub(super) fn walk(
    scene: &Scene<'_>,
    at: Vec3,
    delta: Vec3,
    start: Footing,
    scratch: &mut Scratch,
) -> Leg {
    scratch.partitions();
    let q = at.xz().as_dvec2();
    let d = (at + delta).xz().as_dvec2() - q;
    let position = |t: f64, y: f64| {
        let p = (q + t * d).as_vec2();
        Vec3::new(p.x, y as f32, p.y)
    };
    let mut last = start;
    // A previous slide may have rounded XZ to the neighbouring representable
    // point. Start on its actual bearing, not the pre-rounding interpolation.
    let mut y = scratch
        .pieces
        .iter()
        .filter(|p| {
            p.time.lo == 0. && p.owner.support == start.support && p.owner.bearing == start.bearing
        })
        .map(|p| p.line.y)
        .max_by(f64::total_cmp)
        .unwrap_or(f64::from(at.y));
    for k in 1..scratch.events.len() {
        let a = scratch.events[k - 1];
        let b = scratch.events[k];
        scratch.stats.travel_intervals += 1;
        if let Some(stop) = scratch
            .stops
            .iter()
            .find(|s| s.edge.from == last.support && s.time == a)
        {
            let hit = Contact {
                time: a as f32,
                normal: stop.normal,
                source: Source::Edge(stop.edge.slot),
            };
            return Leg {
                position: position(a, y),
                time: hit.time,
                end: End::Block(hit, Some((last, DVec2::ZERO))),
            };
        }
        let Some(p) = scratch.continuation(last, a, b, y) else {
            if let Some(hit) = scratch.unlinked(scene, last, a, y, d) {
                let mut here = position(a, y);
                // Keep positive contact on the old side. An unsupported
                // endpoint could otherwise acquire the forbidden layer as
                // an immediate t=0 fall at the next tick.
                if here.x != at.x {
                    here.x = adjacent(here.x, -d.x);
                }
                if here.z != at.z {
                    here.z = adjacent(here.z, -d.y);
                }
                return Leg {
                    position: here,
                    time: hit.time,
                    end: End::Block(hit, Some((last, DVec2::ZERO))),
                };
            }
            // A rounded exit must not land back on the very lip just left.
            let mut off = position(a, y);
            let xz = q + d * a;
            off.x = round_towards(xz.x, d.x);
            off.z = round_towards(xz.y, d.y);
            return Leg {
                position: off,
                time: a as f32,
                end: End::Release(last),
            };
        };
        scratch.measure(scene, p.owner);
        let y0 = p.line.at(a);
        let y1 = p.line.at(b);
        let from = position(a, y0);
        let to = position(b, y1);
        if let Some(mut contact) = first_hit(scene, scratch, (a, b), from, to, (y0, y1), Some(d)) {
            let t = a + (b - a) * f64::from(contact.time);
            let stop = position(t, p.line.at(t));
            contact.time = t as f32;
            return Leg {
                position: stop,
                time: contact.time,
                end: End::Block(contact, Some((p.owner, p.line.gradient))),
            };
        }
        last = p.owner;
        y = y1;
    }
    Leg {
        position: position(1., y),
        time: 1.,
        end: End::Complete(Some(last)),
    }
}

pub(super) fn adjacent(x: f32, direction: f64) -> f32 {
    if direction > 0. {
        x.next_up()
    } else if direction < 0. {
        x.next_down()
    } else {
        x
    }
}

fn round_towards(x: f64, direction: f64) -> f32 {
    let y = x as f32;
    if direction > 0. && f64::from(y) < x {
        y.next_up()
    } else if direction < 0. && f64::from(y) > x {
        y.next_down()
    } else {
        y
    }
}
