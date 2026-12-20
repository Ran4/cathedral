//! Walk through the actual triangle fan at each exit. Merely touching
//! another triangle at one vertex, or sharing XZ with it, grants no access.

use super::geometry::{Face, Interval, ROUNDING_M, mix};
use super::{Block, Crossing, DVec2, Edge, Kind, Leg, Mask, Pose, Report, Scene, body, xz};

struct Visit<S, L> {
    face: Face<S, L>,
    via: Option<(usize, Crossing)>,
}

impl<S: Copy + Eq, L: Copy + Eq> Scene<'_, S, L> {
    /// Same decision as check, with the physical measurements and the
    /// ordered seams traversed by the centre. Fractions use the entire leg.
    pub fn inspect(&self, leg: Leg<S, L>) -> Result<Report<S>, Block> {
        if !leg.from.at.is_finite() || !leg.to.at.is_finite() {
            return Err(Block::NonFinite);
        }
        let a = xz(leg.from.at);
        let b = xz(leg.to.at);
        let changes = leg.from.support != leg.to.support;
        if changes != matches!(leg.kind, Kind::Link(_)) || (changes && a == b) {
            return Err(Block::WrongLayer);
        }
        let (origin, mut face) = self.pick(leg.from.support, a)?;
        let expected = body(a, origin.world_y);
        if (expected.y - leg.from.at.y).abs() > ROUNDING_M {
            return Err(Block::StaleOrigin {
                expected,
                actual: leg.from.at,
            });
        }
        let (end, dest) = self.pick(leg.to.support, b)?;
        let mut report = Report {
            pose: Pose {
                at: body(b, end.world_y),
                support: leg.to.support,
            },
            foot_y: end.world_y,
            bearing_y: end.world_y,
            peak_bearing_y: origin.world_y.max(end.world_y),
            max_rise_m: 0.0,
            overhead: None,
            crossings: Vec::new(),
        };

        let mut t = 0.0;
        loop {
            let at = mix(a, b, t);
            let coverage = face.interval(at, b).ok_or(Block::BadTriangle(face.id))?;
            if coverage.lo > 0.0 {
                return Err(Block::BadTriangle(face.id));
            }
            let until = if coverage.hi == 1.0 {
                1.0
            } else {
                t + (1.0 - t) * coverage.hi
            };
            let next = mix(a, b, until);
            let from = body(at, face.height(at));
            let to = body(next, face.height(next));
            let piece = Interval { lo: t, hi: until };
            let volume = self.measure(&face, at, next, piece, &mut report);
            if face.mask == Mask::Street && !self.nav.segment_walkable_exact(from, to) {
                // The exact supercover above decides. Only on failure,
                // localise the first blocked prefix for diagnostics.
                let mut lo = 0.;
                let mut hi = 1.;
                if self.nav.segment_walkable_exact(from, from) {
                    for _ in 0..40 {
                        let mid = 0.5 * (lo + hi);
                        if self.nav.segment_walkable_exact(from, from.lerp(to, mid)) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                } else {
                    hi = 0.;
                }
                let fraction = piece.at(hi);
                match volume {
                    Err(Block::Obstacle { fraction: t, .. }) if t >= fraction => (),
                    Err(reason) => return Err(reason),
                    Ok(()) => (),
                }
                return Err(Block::Masked {
                    fraction,
                    at: from.lerp(to, hi),
                    triangle: face.id,
                });
            }
            volume?;
            if until == 1.0 && face.id == dest.id {
                return Ok(report);
            }
            // A convex face can cover only one interval of a straight leg.
            // At a vertex, advance through all zero-length faces together.
            let previous = face.id;
            face = self.exit(face, &leg, until, dest.id, &mut report.crossings)?;
            if face.id == previous || (until <= t && t != 0.0 && t != 1.0) {
                return Err(Block::BadTriangle(previous));
            }
            t = until;
        }
    }

    fn exit(
        &self,
        start: Face<S, L>,
        leg: &Leg<S, L>,
        fraction: f64,
        destination: u32,
        crossings: &mut Vec<Crossing>,
    ) -> Result<Face<S, L>, Block> {
        let a = xz(leg.from.at);
        let b = xz(leg.to.at);
        let p = mix(a, b, fraction);
        let mut fan = vec![Visit {
            face: start,
            via: None,
        }];
        let mut cursor = 0;
        let mut stop = None;
        while cursor < fan.len() {
            let face = fan[cursor].face;
            for i in 0..3 {
                if face.side(i, p).abs() > ROUNDING_M {
                    continue;
                }
                let slot = face.slot(i);
                let outward = face.side(i, b) < face.side(i, a)
                    && (face.side(i, a) > ROUNDING_M || face.side(i, b) < -ROUNDING_M);
                if outward || stop.is_none() {
                    stop = Some(slot);
                }
                let other = match face.edges[i] {
                    Edge::Seam(s) => s,
                    Edge::Portal {
                        other,
                        outgoing: Some(id),
                    }
                    | Edge::Step {
                        other,
                        outgoing: Some(id),
                        ..
                    } if outward
                        && face.support == leg.from.support
                        && leg.kind == Kind::Link(id) =>
                    {
                        other
                    }
                    _ => continue,
                };
                if fan.iter().any(|v| v.face.id == other.triangle) {
                    continue;
                }
                let Some(next) = self.mate(&face, i)? else {
                    continue;
                };
                if next.support != face.support && next.support != leg.to.support {
                    continue;
                }
                if !next.contains(p) {
                    return Err(Block::BadEdge(slot));
                }
                let crossing = Crossing {
                    fraction,
                    from: slot,
                    to: other,
                };
                let forward = if fraction == 1.0 {
                    next.id == destination
                } else {
                    next.interval(p, b)
                        .is_some_and(|range| range.lo == 0.0 && range.hi > 0.0)
                };
                if forward {
                    let before = crossings.len();
                    crossings.push(crossing);
                    let mut k = cursor;
                    while let Some((parent, step)) = fan[k].via {
                        crossings.push(step);
                        k = parent;
                    }
                    crossings[before..].reverse();
                    return Ok(next);
                }
                fan.push(Visit {
                    face: next,
                    via: Some((cursor, crossing)),
                });
            }
            cursor += 1;
        }
        Err(Block::Boundary {
            at: body(p, start.height(p)),
            edge: stop.ok_or(Block::BadTriangle(start.id))?,
        })
    }
}
