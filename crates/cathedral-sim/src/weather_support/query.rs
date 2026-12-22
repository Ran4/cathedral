use super::geometry::{Facet, Sample, finite, same_height, xz};
use super::{
    Bearing, BearingFace, Bounds, Column, Contact, Cover, CoverFault, CoverIndex, Drop, Fall,
    Fault, Frame, Hit, Origin, Point, Probe, Ray, Receiver, Wet, Xz,
};

#[derive(Clone, Copy)]
enum Order {
    Highest,
    Lowest,
    First,
    SingleLevel,
}

struct Stack<S> {
    column: Column<S>,
    point: Point,
    support: Option<S>,
    origin: Origin,
    base: Option<Sample<S>>,
    bearing: Option<Sample<S>>,
    rain: Option<Sample<S>>,
    ceiling: Option<Sample<S>>,
    eave: bool,
}

impl<S> Stack<S> {
    fn new(column: Column<S>, point: Point, support: Option<S>, origin: Origin) -> Self {
        Self {
            column,
            point,
            support,
            origin,
            base: None,
            bearing: None,
            rain: None,
            ceiling: None,
            eave: false,
        }
    }
}

impl<S: Copy + Eq> CoverIndex<S> {
    /// Resolve shared edges independently of group or triangle visit order.
    /// Two owners claiming the same *interior* are an input error. A labelled
    /// bearing level cannot have two heights at one XZ either.
    fn keep(
        &self,
        slot: &mut Option<Sample<S>>,
        next: Sample<S>,
        order: Order,
    ) -> Result<(), CoverFault<S>> {
        let Some(old) = *slot else {
            *slot = Some(next);
            return Ok(());
        };
        let key = |s: Sample<S>| match order {
            Order::First => s.hit.t,
            Order::Highest => -s.hit.point[1],
            Order::Lowest | Order::SingleLevel => s.hit.point[1],
        };
        let a = key(old);
        let b = key(next);
        let tie = same_height(a, b);
        let conflict = if tie {
            old.hit.face != next.hit.face && !old.boundary && !next.boundary
        } else {
            matches!(order, Order::SingleLevel)
        };
        if conflict {
            let mut err = self
                .fault(Fault::ConflictingFaces)
                .face(old.hit.face)
                .at(xz(next.hit.point));
            err.other = Some(next.hit.face);
            if let Receiver::Support(s) = next.hit.receiver {
                err = err.on(s);
            }
            return Err(err);
        }
        let take = if tie {
            next.hit.face < old.hit.face
        } else {
            b < a
        };
        if take {
            *slot = Some(next);
        }
        Ok(())
    }

    fn domain(&self, frame: &Frame<'_, S>, p: Xz) -> Column<S> {
        if frame.input.bounds.contains(p) {
            (frame.input.column)(p)
        } else {
            Column::Outside
        }
    }

    fn missing(&self, frame: &Frame<'_, S>, support: S, p: Xz, kind: Fault) -> CoverFault<S> {
        let kind = if frame.input.supports.contains(&support) {
            kind
        } else {
            Fault::UnknownSupport
        };
        self.fault(kind).on(support).at(p)
    }

    fn add_sample(
        &self,
        stack: &mut Stack<S>,
        face: Facet<S>,
        street_y: Option<f64>,
    ) -> Result<(), CoverFault<S>> {
        let p = xz(stack.point);
        let invalid = || self.fault(Fault::InvalidIndex).at(p).face(face.id);
        if let Origin::Eave { source, edge } = stack.origin
            && face.id.source == source
            && face.tri.roles.rain
            && face.on_eave(stack.point, edge)
        {
            stack.eave = true;
        }
        let Some(mut sample) = face.vertical(p) else {
            return if street_y.is_some() {
                Err(invalid())
            } else {
                Ok(())
            };
        };
        if let Some(y) = street_y {
            if !y.is_finite() || !same_height(y, sample.hit.point[1]) {
                return Err(invalid());
            }
            sample.hit.point[1] = y;
        }
        let hit = sample.hit;
        let base = match stack.column {
            Column::Required(s) => hit.receiver == Receiver::Support(s),
            Column::Water(id) => hit.receiver == Receiver::Water(id),
            Column::Hole | Column::Outside => false,
        };
        if base {
            self.keep(&mut stack.base, sample, Order::SingleLevel)?;
        }
        if let Some(s) = stack.support
            && hit.receiver == Receiver::Support(s)
        {
            self.keep(&mut stack.bearing, sample, Order::SingleLevel)?;
        }
        if hit.roles.rain {
            self.keep(&mut stack.rain, sample, Order::Highest)?;
        }
        if hit.roles.underside && hit.point[1] > stack.point[1] {
            self.keep(&mut stack.ceiling, sample, Order::Lowest)?;
        }
        Ok(())
    }

    fn validate_stack(&self, frame: &Frame<'_, S>, stack: &Stack<S>) -> Result<(), CoverFault<S>> {
        let p = xz(stack.point);
        if stack.base.is_none() {
            match stack.column {
                Column::Required(s) => return Err(self.missing(frame, s, p, Fault::MissingBase)),
                Column::Water(_) => return Err(self.fault(Fault::MissingBase).at(p)),
                Column::Hole | Column::Outside => {}
            }
        }
        if let Some(s) = stack.support
            && stack.bearing.is_none()
        {
            return Err(self.missing(frame, s, p, Fault::MissingContact));
        }
        Ok(())
    }

    fn scan(
        &self,
        frame: &Frame<'_, S>,
        p: Xz,
        level: f64,
        support: Option<S>,
        origin: Origin,
    ) -> Result<Stack<S>, CoverFault<S>> {
        if !finite(p) {
            return Err(self.fault(Fault::InvalidPoint).at(p));
        }
        frame.count(|c| c.columns += 1);
        let mut stack = Stack::new(self.domain(frame, p), [p[0], level, p[1]], support, origin);
        if stack.column != Column::Outside {
            self.visit(
                frame,
                Bounds::point(p),
                origin == Origin::Sky,
                |face, street_y| self.add_sample(&mut stack, face, street_y),
            )?;
        }
        self.validate_stack(frame, &stack)?;
        Ok(stack)
    }

    /// The named contact, measured on the finished surface. A nearby deck
    /// or the highest roof is never substituted for a missing support.
    pub fn wet_surface(
        &self,
        frame: &Frame<'_, S>,
        support: S,
        p: Xz,
    ) -> Result<Wet<S>, CoverFault<S>> {
        self.check(frame)?;
        let stack = self.scan(frame, p, f64::INFINITY, Some(support), Origin::Sky)?;
        let surface = stack
            .bearing
            .ok_or_else(|| self.missing(frame, support, p, Fault::MissingContact))?
            .hit;
        let blocker = stack.rain.map(|s| s.hit).filter(|rain| {
            rain.point[1] > surface.point[1] && !same_height(rain.point[1], surface.point[1])
        });
        Ok(Wet { surface, blocker })
    }

    fn confirm(
        &self,
        contact: Contact<S>,
        sample: Hit<S>,
        probe: Point,
    ) -> Result<Hit<S>, CoverFault<S>> {
        let y = sample.point[1];
        // Permit the host to report the same contact after a round trip
        // through f32. No skin, step allowance or nearest-floor heuristic.
        let actual = contact.point[1];
        if (!same_height(actual, y) && actual != f64::from(y as f32)) || probe[1] < actual {
            return Err(self
                .fault(Fault::WrongContact)
                .at(xz(contact.point))
                .on(contact.support)
                .face(sample.face));
        }
        Ok(sample)
    }

    /// Nearest physical underside and outer rain surface above an eye or
    /// listener. The host owns the listener threshold, acoustics and rooms.
    pub fn cover_at(
        &self,
        frame: &Frame<'_, S>,
        probe: Probe<S>,
    ) -> Result<Cover<S>, CoverFault<S>> {
        self.check(frame)?;
        let p = xz(probe.point);
        if !finite(probe.point) {
            return Err(self.fault(Fault::InvalidPoint).at(p));
        }
        let local = probe.contact.filter(|foot| xz(foot.point) == p);
        let y = probe.point[1];
        let stack = self.scan(frame, p, y, local.map(|foot| foot.support), Origin::Sky)?;
        let contact = if let Some(foot) = probe.contact {
            if !finite(foot.point) {
                return Err(self
                    .fault(Fault::InvalidPoint)
                    .at(xz(foot.point))
                    .on(foot.support));
            }
            let hit = if let Some(sample) = stack.bearing {
                sample.hit
            } else {
                self.wet_surface(frame, foot.support, xz(foot.point))?
                    .surface
            };
            Some(self.confirm(foot, hit, probe.point)?)
        } else {
            None
        };
        Ok(Cover {
            column: stack.column,
            contact,
            underside: stack.ceiling.map(|s| s.hit),
            rain: stack.rain.map(|s| s.hit).filter(|h| h.point[1] > y),
        })
    }

    /// Like cover_at for an already proven area contact. Restrict the
    /// reconstruction to the named bearing face and check its actual height.
    /// Never pick another tread or infer a floor from the listener's Y.
    pub fn cover_on(
        &self,
        frame: &Frame<'_, S>,
        point: Point,
        bearing: Bearing<S>,
    ) -> Result<Cover<S>, CoverFault<S>> {
        let mut cover = self.cover_at(
            frame,
            Probe {
                point,
                contact: None,
            },
        )?;
        let rect = bearing.footprint;
        let error = |kind| self.fault(kind).on(bearing.support).at(xz(point));
        if !rect.valid() || !rect.contains(xz(point)) || (0..2).any(|i| rect.lo[i] == rect.hi[i]) {
            return Err(error(Fault::BadBounds));
        }
        if !bearing.ground_y.is_finite() || point[1] < f64::from(bearing.ground_y) {
            return Err(error(Fault::WrongContact));
        }
        let mut witness: Option<Hit<S>> = None;
        self.visit(frame, rect, false, |face, _| {
            let solid = match bearing.face {
                BearingFace::Triangle(id) if id == face.id => false,
                BearingFace::SolidTop { source, patch }
                    if source == face.id.source && patch == face.tri.patch =>
                {
                    true
                }
                _ => return Ok(()),
            };
            if face.tri.receiver != Receiver::Support(bearing.support) {
                return Err(error(Fault::WrongContact).face(face.id));
            }
            if let Some(hit) = face.bearing(rect, solid) {
                if hit.point[1] as f32 != bearing.ground_y
                    && !same_height(hit.point[1], f64::from(bearing.ground_y))
                {
                    return Err(error(Fault::WrongContact).face(face.id).at(xz(hit.point)));
                }
                if witness.is_none_or(|old| hit.face < old.face) {
                    witness = Some(hit);
                }
            }
            Ok(())
        })?;
        let hit = witness.ok_or_else(|| {
            let err = self.missing(frame, bearing.support, xz(point), Fault::MissingContact);
            match bearing.face {
                BearingFace::Triangle(id) => err.face(id),
                BearingFace::SolidTop { source, .. } => err.source(source),
            }
        })?;
        if self.domain(frame, xz(hit.point)) == Column::Outside {
            return Err(error(Fault::MissingContact)
                .face(hit.face)
                .at(xz(hit.point)));
        }
        cover.contact = Some(hit);
        Ok(cover)
    }

    /// The first surface on a finite directed segment, with no sky test.
    /// Useful for slanting precipitation entering an opening and for a ray
    /// from a known receiver toward an existing light. Endpoints included.
    pub fn trace(
        &self,
        frame: &Frame<'_, S>,
        from: Point,
        to: Point,
        ray: Ray,
    ) -> Result<Option<Hit<S>>, CoverFault<S>> {
        self.check(frame)?;
        if !finite(from) || !finite(to) || from == to {
            return Err(self.fault(Fault::InvalidSegment).at(xz(from)));
        }
        self.segment(frame, from, to, ray, None)
    }

    fn segment(
        &self,
        frame: &Frame<'_, S>,
        from: Point,
        to: Point,
        ray: Ray,
        emitter: Option<u32>,
    ) -> Result<Option<Hit<S>>, CoverFault<S>> {
        frame.count(|c| c.segments += 1);
        let bounds = frame.input.bounds;
        let a = xz(from);
        let d = [to[0] - from[0], to[2] - from[2]];
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for i in 0..2 {
            if d[i] == 0. {
                if a[i] < bounds.lo[i] || a[i] > bounds.hi[i] {
                    return Ok(None);
                }
            } else {
                let t0 = (bounds.lo[i] - a[i]) / d[i];
                let t1 = (bounds.hi[i] - a[i]) / d[i];
                lo = lo.max(t0.min(t1));
                hi = hi.min(t0.max(t1));
            }
        }
        if lo > hi {
            return Ok(None);
        }
        // A long low-sun ray must not search its whole diagonal rectangle.
        // Narrow windows bound each street query. Keep the original segment
        // for the intersection and parameter, including at a window seam.
        let span = (hi - lo) * d[0].abs().max(d[1].abs());
        let windows = ((span / 4.).ceil() as usize).max(1);
        let point = |t: f64| {
            if t == 1. {
                xz(to)
            } else {
                [a[0] + t * d[0], a[1] + t * d[1]]
            }
        };
        let mut start = lo;
        for i in 1..=windows {
            let end = if i == windows {
                hi
            } else {
                lo + (hi - lo) * i as f64 / windows as f64
            };
            let mut area = Bounds::point(point(start));
            area.add(point(end));
            let mut first = None;
            self.visit(frame, area, false, |face: Facet<S>, _| {
                let blocks = match ray {
                    Ray::Rain => face.tri.roles.rain,
                    Ray::Light => face.tri.roles.light,
                };
                if !blocks {
                    return Ok(());
                }
                let Some(sample) = face.segment(from, to) else {
                    return Ok(());
                };
                let t = sample.hit.t;
                if t < start || t > end || (Some(face.id.source) == emitter && same_height(t, 0.)) {
                    return Ok(());
                }
                let p = xz(sample.hit.point);
                if self.domain(frame, p) != Column::Outside {
                    self.keep(&mut first, sample, Order::First)?;
                }
                Ok(())
            })?;
            if let Some(sample) = first {
                return Ok(Some(sample.hit));
            }
            start = end;
        }
        Ok(None)
    }

    // The usual wind-displaced streak is well below one bin in length.
    // Share a single candidate traversal between the seed, the oblique ray
    // and the required base at its far end. No per-drop visited set.
    fn short_streak(&self, frame: &Frame<'_, S>, drop: Drop) -> Result<Fall<S>, CoverFault<S>> {
        let Drop { from, to, origin } = drop;
        let mut start = Stack::new(self.domain(frame, xz(from)), from, None, origin);
        if start.column == Column::Outside {
            return Ok(Fall::Outside);
        }
        let mut end = Stack::new(self.domain(frame, xz(to)), to, None, Origin::Sky);
        let mut bounds = Bounds::point(xz(from));
        bounds.add(xz(to));
        let mut first = None;
        frame.count(|c| {
            c.columns += 2;
            c.segments += 1;
        });
        self.visit(frame, bounds, false, |face, _| {
            let b = face.bounds();
            if b.contains(xz(from)) {
                self.add_sample(&mut start, face, None)?;
            }
            let required = match end.column {
                Column::Required(s) => face.tri.receiver == Receiver::Support(s),
                Column::Water(id) => face.tri.receiver == Receiver::Water(id),
                Column::Hole | Column::Outside => false,
            };
            if required && b.contains(xz(to)) {
                self.add_sample(&mut end, face, None)?;
            }
            if face.tri.roles.rain
                && !face.points.iter().all(|p| p[1] < to[1])
                && !face.points.iter().all(|p| p[1] > from[1])
                && let Some(sample) = face.segment(from, to)
                && self.domain(frame, xz(sample.hit.point)) != Column::Outside
            {
                self.keep(&mut first, sample, Order::First)?;
            }
            Ok(())
        })?;
        self.validate_stack(frame, &start)?;
        if let Some(hit) = start.rain.map(|s| s.hit)
            && hit.point[1] > from[1]
        {
            return Ok(Fall::Occluded(hit));
        }
        if let Some(sample) = first {
            return Ok(Fall::Hit(sample.hit));
        }
        self.validate_stack(frame, &end)?;
        Ok(Self::miss(end.column))
    }

    fn miss(column: Column<S>) -> Fall<S> {
        match column {
            Column::Outside => Fall::Outside,
            Column::Hole => Fall::Hole,
            Column::Required(_) | Column::Water(_) => Fall::Clear,
        }
    }

    /// A downward, possibly wind-displaced streak. Occluded means its top
    /// was seeded below an opaque face. A free interval over an intentional
    /// gap and an interval leaving coverage have distinct results.
    pub fn fall(&self, frame: &Frame<'_, S>, drop: Drop) -> Result<Fall<S>, CoverFault<S>> {
        self.check(frame)?;
        let Drop { from, to, origin } = drop;
        if !finite(from) || !finite(to) || from[1] <= to[1] {
            return Err(self.fault(Fault::InvalidSegment).at(xz(from)));
        }
        let vertical = xz(from) == xz(to);
        if origin == Origin::Sky
            && !vertical
            && (from[0] - to[0]).abs().max((from[2] - to[2]).abs()) <= 4.
        {
            return self.short_streak(frame, drop);
        }
        let start = self.scan(frame, xz(from), from[1], None, origin)?;
        if start.column == Column::Outside {
            return Ok(Fall::Outside);
        }
        let emitter = match origin {
            Origin::Sky => {
                if let Some(mut hit) = start.rain.map(|s| s.hit) {
                    let y = hit.point[1];
                    if y > from[1] {
                        return Ok(Fall::Occluded(hit));
                    }
                    if vertical && y >= to[1] {
                        hit.t = (from[1] - y) / (from[1] - to[1]);
                        return Ok(Fall::Hit(hit));
                    }
                }
                if vertical {
                    return Ok(Self::miss(start.column));
                }
                None
            }
            Origin::Eave { source, .. } => {
                if !start.eave {
                    return Err(self.fault(Fault::InvalidEave).source(source).at(xz(from)));
                }
                Some(source)
            }
        };
        if let Some(hit) = self.segment(frame, from, to, Ray::Rain, emitter)? {
            return Ok(Fall::Hit(hit));
        }
        let end = if vertical {
            start.column
        } else {
            self.scan(frame, xz(to), to[1], None, Origin::Sky)?.column
        };
        Ok(Self::miss(end))
    }
}
