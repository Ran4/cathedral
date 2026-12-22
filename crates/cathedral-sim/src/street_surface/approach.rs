//! Opt-in comparison of one approach. Ordinary builds have no extra guides,
//! no matching pass and no gradient correction.
use super::build::{Bounds, Edges, Plan};
use super::geometry::*;
use super::{Approach, Boundary, EdgeKind, ErrorKind, Pad, SupportId, SurfaceError, Xz};

pub(super) enum Selection {
    Standard,
    /// Shared stations and a common raster. The heights are the ordinary ones
    /// unless the ground around each pad follows its nearest edge.
    Even {
        gentle: bool,
    },
    One(SupportId, u32, Approach),
    // Only the original comparison fixtures exercise simultaneous G2 blends.
    #[cfg(test)]
    OriginalG2,
}

impl Selection {
    pub(super) fn assign<'a>(
        self,
        plans: &mut [Plan<'a>],
        pads: &[Pad<'a>],
        edges: &Edges<'_>,
    ) -> Result<()> {
        let (support, id, mode) = match self {
            Self::Standard | Self::Even { .. } => return Ok(()),
            Self::One(support, id, mode) => (support, id, mode),
            #[cfg(test)]
            Self::OriginalG2 => {
                for plan in plans {
                    for &pad in &plan.pads {
                        plan.approaches.push(Landing::new(pad, Approach::G2));
                    }
                }
                return Ok(());
            }
        };
        // The ordinary validation has already rejected duplicate IDs and
        // unused pads. Never fall back to a similarly numbered patch or floor.
        let mut err = SurfaceError::new(ErrorKind::InvalidPad);
        err.support = Some(support);
        err.pad = Some(id);
        let &pad = pads
            .iter()
            .find(|p| p.support == support && p.id == id)
            .ok_or(err)?;
        if pad.blend_m == 0. {
            return Ok(());
        }
        let landing = Landing::new(pad, mode);
        for other in pads {
            if other.support != support || other.id == id {
                continue;
            }
            let reach = pad.blend_m + other.blend_m;
            if landing.bounds.meets(&Bounds::of(other.xz), reach)
                && (contains(pad.xz[0], other.xz)
                    || sides(other.xz).any(|(a, b)| landing.reaches(a, b, reach)))
            {
                return Err(err.at(other.xz[0]));
            }
        }
        for plan in plans {
            if !plan.pads.iter().any(|p| p.support == support && p.id == id) {
                continue;
            }
            for r in plan.references() {
                let edge = edges[&r.id];
                if edge.kind == EdgeKind::Seam {
                    continue;
                }
                // Follow the ring, even if the host stored the polyline
                // backwards. Report the same offending end in either case.
                let last = edge.xz.len() - 1;
                let at = |i| edge.xz[if r.reverse { last - i } else { i }];
                for i in 0..last {
                    let (p, q) = (at(i), at(i + 1));
                    if landing.reaches(p, q, pad.blend_m) && !landing.backing(edge, p, q) {
                        return Err(err.patch(&plan.patch).on(r.id).at(p));
                    }
                }
            }
            plan.approaches.push(landing);
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct Landing<'a> {
    pad: Pad<'a>,
    bounds: Bounds,
    convex: bool,
    mode: Approach,
}

impl<'a> Landing<'a> {
    fn new(pad: Pad<'a>, mode: Approach) -> Self {
        let mut left = false;
        let mut right = false;
        for (i, (a, b)) in sides(pad.xz).enumerate() {
            let turn = orient(a, b, pad.xz[(i + 2) % pad.xz.len()]);
            left |= turn > 0.;
            right |= turn < 0.;
        }
        Self {
            pad,
            bounds: Bounds::of(pad.xz),
            convex: !(left && right),
            mode,
        }
    }

    // Test the whole segment. A long opening can have both ends outside
    // the blend and still run through it.
    fn reaches(&self, a: Xz, b: Xz, radius: f64) -> bool {
        if !self.bounds.meets(&Bounds::of(&[a, b]), radius) {
            return false;
        }
        contains(a, self.pad.xz)
            || sides(self.pad.xz).any(|(u, v)| {
                touch(a, b, u, v)
                    || project(a, u, v).1 < radius
                    || project(b, u, v).1 < radius
                    || project(u, a, b).1 < radius
                    || project(v, a, b).1 < radius
            })
    }

    // Both ends of the core side must lie on the same straight wall run.
    // Checking just one projected corner would also admit a wall return
    // on that corner, and depend on the winding of the core.
    fn backing(&self, edge: Boundary<'_>, p: Xz, q: Xz) -> bool {
        matches!(edge.kind, EdgeKind::Wall | EdgeKind::Limit)
            && sides(self.pad.xz).any(|(a, b)| {
                let tol = 1e-10 * length(sub(b, a));
                let aligned = |v| orient(a, b, v).abs() <= tol;
                if !aligned(p) || !aligned(q) {
                    return false;
                }
                edge.xz.split(|&v| !aligned(v)).any(|run| {
                    run.contains(&p)
                        && run.contains(&q)
                        && [a, b]
                            .into_iter()
                            .all(|v| run.windows(2).any(|w| project(v, w[0], w[1]).1 <= 1e-10))
                })
            })
    }

    fn near(&self, p: Xz, margin: f64) -> bool {
        (0..2).all(|i| self.bounds.min[i] - margin <= p[i] && p[i] <= self.bounds.max[i] + margin)
    }

    pub(super) fn match_cut(&self, p: Xz, reach: f64) -> bool {
        self.near(p, reach)
            && (contains(p, self.pad.xz)
                || sides(self.pad.xz).any(|(a, b)| project(p, a, b).1 < self.pad.blend_m))
    }
}

/// None delegates this point to the ordinary blend. Only the historical
/// comparison fixtures can have more than one selected landing.
pub(super) fn height(approaches: &[Landing<'_>], p: Xz, height: f64, gradient: Xz) -> Option<f64> {
    let mut weight = 1.0;
    let mut sum = 0.0;
    let mut active = false;
    for landing in approaches {
        let pad = landing.pad;
        if !landing.near(p, pad.blend_m.max(1e-10)) {
            continue;
        }
        let mut distance = f64::INFINITY;
        let mut nearest = p;
        for (a, b) in sides(pad.xz) {
            let (t, r) = project(p, a, b);
            if r < distance {
                nearest = lerp(a, b, t);
                distance = r;
            }
        }
        if distance <= 1e-10 || contains(p, pad.xz) {
            return Some(pad.world_y);
        }
        if distance < pad.blend_m {
            let gap = height - pad.world_y;
            // A re-entrant corner has no unique nearest projection.
            let advance = if landing.convex {
                dot(gradient, sub(p, nearest)).clamp(gap.min(0.), gap.max(0.))
            } else {
                0.
            };
            // Scale the *bounded* advance only. The core, the gap, the
            // sampling position and the outer profile remain fixed.
            let t = distance / pad.blend_m;
            let advance = match landing.mode {
                Approach::G2 => advance,
                Approach::G2t => t * advance,
            };
            let w = (1.0 - t) / t.max(f64::EPSILON);
            sum += w * (advance - gap);
            weight += w;
            active = true;
        }
    }
    active.then(|| height + sum / weight)
}
