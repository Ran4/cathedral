//! Separating axes for an upright box and a convex column. Horizontal
//! axes decide *when* the footprints overlap. All remaining axes have
//! unit Y component so their gaps can be compared directly in metres.

use super::*;

struct Pair<'a> {
    span: Span,
    solid: &'a Solid<'a>,
    part: Part,
}

impl Pair<'_> {
    fn project(&self, n: Xz, vertical: bool, out: &mut Vec<Scalar>) {
        // Work relative to a nearby corner. On a slope, projecting only
        // the centre or sampling the highest corner of either shape gives
        // the wrong answer for a narrow overhang.
        let origin = self.solid.footprint[0];
        let (mut lo, mut hi) = (0., 0.);
        for (i, axis) in [(0, self.span.axes.x), (2, self.span.axes.z)] {
            let k = dot(n, axis);
            let (a, b) = (k * self.part.min[i], k * self.part.max[i]);
            lo += a.min(b);
            hi += a.max(b);
        }
        let (mut bottom, mut top) = (f64::INFINITY, f64::NEG_INFINITY);
        if vertical {
            lo += self.part.min[1];
            hi += self.part.max[1];
        }
        for &v in self.solid.footprint {
            let p = dot(n, sub(v, origin));
            if vertical {
                top = top.max(p + self.solid.top.at(v));
                if let Lower::Underside(base) = self.solid.lower {
                    bottom = bottom.min(p + base.at(v));
                }
            } else {
                top = top.max(p);
                bottom = bottom.min(p);
            }
        }
        let root =
            |p: WorldPoint| dot(n, sub(p.xz, origin)) + if vertical { p.world_y } else { 0. };
        out.push(self.span.curve.project(|p| root(p) + lo - top));
        if !vertical || matches!(self.solid.lower, Lower::Underside(_)) {
            out.push(self.span.curve.project(|p| bottom - (root(p) + hi)));
        }
    }

    fn cap(&self, cap: Plane, out: &mut Vec<Scalar>) {
        if cap.gradient == [0., 0.] {
            return;
        }
        self.project(cap.gradient.map(|v| -v), true, out);
        // The extra separating axes are cross products of a sloping
        // perimeter edge and a horizontal box edge. In XZ each such
        // normal is parallel to the other box axis.
        for (a, b) in self.solid.edges() {
            let edge = sub(b, a);
            let dy = dot(edge, cap.gradient);
            if dy == 0. {
                continue;
            }
            for axis in [self.span.axes.x, self.span.axes.z] {
                let d = dot(edge, axis);
                if d != 0. {
                    self.project(axis.map(|v| -v * dy / d), true, out);
                }
            }
        }
    }
}

impl Work {
    pub(super) fn measure(
        &mut self,
        span: Span,
        solid: &Solid<'_>,
        part: Part,
    ) -> Result<Option<(Option<f64>, Clearance)>, Problem> {
        let pair = Pair { span, solid, part };
        let h = &mut self.horizontal;
        let v = &mut self.vertical;
        h.clear();
        v.clear();
        for n in [span.axes.x, span.axes.z] {
            pair.project(n, false, h);
        }
        for (a, b) in solid.edges() {
            pair.project(right(sub(b, a)), false, h);
        }
        if !h.iter().all(|p| p.valid()) {
            return Err(Problem::InvalidSolid(solid.id));
        }
        if h.iter().any(|p| p.nonnegative()) {
            return Ok(None);
        }

        pair.project([0., 0.], true, v);
        pair.cap(solid.top, v);
        if let Lower::Underside(base) = solid.lower
            && base.gradient != solid.top.gradient
        {
            pair.cap(base, v);
        }
        if !v.iter().all(|p| p.valid()) {
            return Err(Problem::InvalidSolid(solid.id));
        }

        // Between consecutive cuts all overlap signs are constant. The
        // largest vertical gap is one monotone polynomial there. A change
        // of limiting axis is as important as a stationary point.
        let cuts = &mut self.cuts;
        cuts.clear();
        cuts.extend([0., 1.]);
        for p in h.iter().chain(v.iter()) {
            p.roots(cuts);
        }
        for (i, &p) in v.iter().enumerate() {
            p.extrema(&mut |t| cuts.push(t));
            for &q in &v[..i] {
                p.diff(q).roots(cuts);
            }
        }
        cuts.sort_unstable_by(f64::total_cmp);
        cuts.dedup();
        let gap = |t| v.iter().map(|p| p.at(t)).fold(f64::NEG_INFINITY, f64::max);
        let mut closest = None;
        let mut first = None;
        for w in cuts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let mid = (a + b) * 0.5;
            if h.iter().any(|p| p.at(mid) >= 0.) {
                continue;
            }
            // Classify the open interval by its interior. An approximate
            // shared root can land a rounding step on either side.
            let mut inside = false;
            for t in [a, mid, b] {
                let at = span.curve.at(t);
                let mut gap_m = gap(t);
                // Only cancel arithmetic noise at exact vertical contact.
                if gap_m.abs() <= 128. * f64::EPSILON * at.world_y.abs().max(1.) {
                    gap_m = 0.;
                }
                best(
                    &mut closest,
                    Clearance {
                        leg: span.leg,
                        fraction: span.fraction(t),
                        at,
                        solid: solid.id,
                        part: part.id,
                        gap_m,
                    },
                );
                if t == mid {
                    inside = gap_m < 0.;
                }
            }
            if inside {
                first.get_or_insert(a);
                self.overlaps.push([a, b]);
            }
        }
        Ok(closest.map(|near| (first, near)))
    }
}
