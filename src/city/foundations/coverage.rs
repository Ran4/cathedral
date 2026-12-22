//! Area and free-height checks on final triangles. Corner probes alone miss
//! a hole, a tented vertex, or the low end of a skewed overhang.

use super::{geometry::*, *};

pub(super) fn triangle(view: &SurfaceView<'_>, id: u32) -> Option<[Vertex; 3]> {
    let [a, b, c] = view.triangles.get(id as usize)?.corners;
    let v = [
        *view.vertices.get(a as usize)?,
        *view.vertices.get(b as usize)?,
        *view.vertices.get(c as usize)?,
    ];
    // An upward XYZ normal has negative signed area in XZ.
    (v.iter().flatten().all(|n| n.is_finite()) && area(&v.map(xz)) < 0.).then_some(v)
}

struct Region<'a> {
    support: SupportId,
    access: Option<AccessId>,
    solid: Option<SolidId>,
    outline: &'a [Xz],
    constraint: Constraint,
}

#[derive(Clone, Copy)]
enum Constraint {
    Level(f64),
    Clearance { highest: f64, underside: f64 },
}

impl Region<'_> {
    // A long diagonal sampled in f64 and rounded point by point is no
    // longer straight in f32. For the area ledger only, count a point in
    // the exact rounding bin of a pad edge on that edge. Keep its actual
    // height and require it to match. Never move a delivered vertex.
    fn account(&self, v: Vertex, outline: &[Xz]) -> Result<Xz, [f64; 2]> {
        let p = xz(v);
        let Constraint::Level(y) = self.constraint else {
            return Ok(p);
        };
        for ((a, b), (s, t)) in edges(self.outline).zip(edges(outline)) {
            if on_edge(p, a, b) {
                if v[1] != y as f32 {
                    return Err([y, v[1] as f64]);
                }
                let d = sub(t, s);
                return Ok(lerp(s, t, (dot(sub(p, s), d) / dot(d, d)).clamp(0., 1.)));
            }
        }
        Ok(p)
    }

    fn check(
        &self,
        plan: &FoundationPlan,
        view: &SurfaceView<'_>,
        fit: &mut FoundationFit,
    ) -> Result<(), FoundationError> {
        let error = |fault| FoundationError {
            access: self.access,
            support: Some(self.support),
            solid: self.solid,
            ..FoundationError::new(&plan.building, fault)
        };
        let outline: Vec<_> = self.outline.iter().copied().map(delivered).collect();
        let wanted = area(&outline).abs();
        let mut covered = 0.;
        let mut pieces: Vec<Vec<Xz>> = Vec::new();
        // This is an area error bound in local f64 clipping, never a step
        // height tolerance or a change to the controller's contact epsilon.
        let roundoff = 1e-10 * wanted;
        let count = view.nearby.map_or(view.triangles.len(), |ids| ids.len());
        for i in 0..count {
            let id = view.nearby.map_or(i as u32, |ids| ids[i]);
            let invalid = || FoundationError {
                triangle: Some(id),
                ..error(Fault::InvalidTriangle)
            };
            let face = view.triangles.get(id as usize).ok_or_else(invalid)?;
            if face.support != self.support {
                continue;
            }
            fit.checked_triangles += 1;
            let v = triangle(view, id).ok_or_else(invalid)?;
            let mut projected = v.map(xz);
            for (p, vertex) in projected.iter_mut().zip(v) {
                *p = self
                    .account(vertex, &outline)
                    .map_err(|comparison| FoundationError {
                        triangle: Some(id),
                        comparison: Some(comparison),
                        ..error(Fault::NotLevel).at(xz(vertex))
                    })?;
            }
            if area(&projected) >= 0. {
                return Err(invalid());
            }
            if !overlaps(&outline, &projected) {
                continue;
            }
            let piece = clip(&projected, &outline);
            let size = area(&piece).abs();
            if size == 0. || (size <= roundoff && size < area(&projected).abs() * 1e-8) {
                continue;
            }
            // A duplicate must not compensate for an equally large hole.
            if pieces
                .iter()
                .any(|prev| overlaps(prev, &piece) && area(&clip(prev, &piece)).abs() > roundoff)
            {
                return Err(FoundationError {
                    triangle: Some(id),
                    ..error(Fault::Overlap).at(piece[0])
                });
            }
            for &p in &piece {
                let ground = height(v, projected, p);
                let here = |fault| FoundationError {
                    triangle: Some(id),
                    ..error(fault).at(p)
                };
                match self.constraint {
                    Constraint::Level(y) => {
                        if ground as f32 != y as f32 {
                            return Err(here(Fault::NotLevel).values(y, ground));
                        }
                    }
                    Constraint::Clearance { highest, underside } => {
                        let gap = underside - ground;
                        if ground as f32 > highest as f32 {
                            return Err(here(Fault::Obstructed).values(underside - highest, gap));
                        }
                        fit.min_clearance = Some(fit.min_clearance.map_or(gap, |m| m.min(gap)));
                    }
                }
            }
            covered += size;
            pieces.push(piece);
        }
        if pieces.is_empty() || (covered - wanted).abs() > roundoff {
            return Err(error(Fault::Uncovered)
                .at(outline[0])
                .values(wanted, covered));
        }
        Ok(())
    }
}

pub(super) fn check(
    plan: &FoundationPlan,
    view: &SurfaceView<'_>,
    fit: &mut FoundationFit,
) -> Result<(), FoundationError> {
    for pad in &plan.pads {
        Region {
            support: pad.support,
            access: Some(pad.id),
            solid: None,
            outline: &pad.outline,
            constraint: Constraint::Level(pad.world_y),
        }
        .check(plan, view, fit)?;
    }
    for obstacle in view.obstacles {
        if obstacle.world_y[0] >= obstacle.world_y[1]
            || !obstacle.world_y.into_iter().all(finite)
            || !valid(obstacle.outline, true)
        {
            return Err(FoundationError {
                solid: Some(obstacle.solid),
                ..FoundationError::new(&plan.building, Fault::InvalidHouse)
            });
        }
    }
    for space in &plan.reserved {
        let [lo, hi] = space.world_y;
        if space.kind == SpaceKind::Overhead {
            Region {
                support: space.support,
                access: space.access,
                solid: space.solid,
                outline: &space.outline,
                constraint: Constraint::Clearance {
                    highest: lo,
                    underside: hi,
                },
            }
            .check(plan, view, fit)?;
            continue;
        }
        for block in view.obstacles {
            if space.solid == Some(block.solid)
                || block.world_y[1] as f32 <= lo as f32
                || block.world_y[0] as f32 >= hi as f32
                || !overlaps(&space.outline, block.outline)
            {
                continue;
            }
            let overlap = clip(&space.outline, block.outline);
            if area(&overlap).abs() > 0. {
                return Err(FoundationError {
                    access: space.access,
                    support: Some(space.support),
                    solid: Some(block.solid),
                    ..FoundationError::new(&plan.building, Fault::Obstructed)
                        .at(overlap[0])
                        .values(hi, block.world_y[0])
                });
            }
        }
    }
    Ok(())
}
