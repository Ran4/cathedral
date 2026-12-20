//! Bind the partition supplied by the host to the *actual* street edges.
//! There is no independent resampling of the lower edge of a stone face.

use std::collections::{BTreeMap, BTreeSet};

use cathedral_sim::street_surface::{BoundaryPart, EdgeKind};

use super::super::WALL_HEIGHT;
use super::{
    EdgeSlot, Form, Masonry, Part, SolidId, StreetSurface, SupportId, SurfaceView, WallFault,
    WallFit, WallPlan, Xz,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Face {
    pub part: Part,
    pub edge: u8,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Contact {
    /// An increasing interval on a T1B source segment. Its endpoints must
    /// be real chain corners. Interior refinements are consumed automatically.
    Street {
        support: SupportId,
        boundary: u32,
        segment: u32,
        interval: [f64; 2],
        reverse: bool,
    },
    /// Two solids interpenetrate. No street edge or foundation here. Keep
    /// the upper wall, which may stand proud above the adjacent building.
    Covered { by: SolidId },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Frontage {
    pub face: Face,
    pub solid: SolidId,
    /// Increasing fractions of this side of the masonry, independent of
    /// the winding and original segmentation of the neighbouring surface.
    pub along: [f64; 2],
    pub contact: Contact,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Panel {
    pub face: Face,
    pub solid: SolidId,
    pub support: SupportId,
    pub boundary: u32,
    pub source: BoundaryPart,
    pub slot: EdgeSlot,
    pub other: Option<EdgeSlot>,
    pub bottom: [[f32; 3]; 2],
    pub top: [[f32; 3]; 2],
}

/// Original stonework where a tower crosses the curtain, or another solid
/// conceals the foot. This has no ground contact, so never invent an EdgeSlot.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Inset {
    pub face: Face,
    pub solid: SolidId,
    pub by: SolidId,
    pub bottom: [[f32; 3]; 2],
    pub top: [[f32; 3]; 2],
}

impl Panel {
    pub fn triangle_count(&self) -> usize {
        (0..2)
            .filter(|&i| self.top[i][1] > self.bottom[i][1])
            .count()
    }

    /// Positive outline winding in XZ. A tapered joint may have just one
    /// triangle. A flush contact is counted but emits no degenerate geometry.
    pub fn triangles(&self) -> impl Iterator<Item = [[f32; 3]; 3]> {
        let [a, b] = self.bottom;
        let [c, d] = self.top;
        [
            (c[1] > a[1]).then_some([a, c, d]),
            (d[1] > b[1]).then_some([a, d, b]),
        ]
        .into_iter()
        .flatten()
    }
}

/// One solid per original box or prism, independent of surface refinement.
/// The stone walk keeps its old 0.26 m difference to the collision cap on N.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SolidFit {
    pub part: Part,
    pub solid: SolidId,
    pub footprint: [Xz; 4],
    pub bottom_y: f32,
    pub top_y: f32,
    /// Top of the rigid stonework below the original roof. Kept separate
    /// from the collision lid to match the endpoints of the panels exactly.
    /// A curtain has a sloping WalkCap instead.
    pub eave_y: Option<f32>,
    /// Rigid placement reference. A sloping curtain uses WalkCap instead.
    pub datum_y: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct WalkCap {
    pub solid: SolidId,
    pub ends: [bool; 2],
    pub bottom: [[f32; 3]; 4],
    pub top: [[f32; 3]; 4],
}

fn interval_ok([a, b]: [f64; 2]) -> bool {
    0.0 <= a && a < b && b <= 1.0
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    if t == 1.0 { b } else { a + (b - a) * t }
}

impl Masonry {
    /// The scalar shift is always local. Gatehouse facades already have
    /// their own wall above the seat, whereas the curtain and freestanding
    /// towers receive the complete vertical surface here.
    fn local_top(&self) -> f32 {
        match self.form {
            Form::Flank { .. } => 0.0,
            Form::Tower { shaft } => shaft,
            Form::Curtain { .. } => WALL_HEIGHT,
        }
    }

    fn inset(&self, row: &Frontage, by: SolidId, fit: &mut WallFit) -> Result<(), WallFault> {
        let face = row.face;
        if by == row.solid {
            return Err(WallFault::InvalidFace(face));
        }
        let a = usize::from(face.edge);
        let b = (a + 1) % 4;
        let bottom = row.along.map(|t| {
            [
                lerp(self.outline[a][0], self.outline[b][0], t) as f32,
                lerp(self.datum[a], self.datum[b], t) as f32,
                lerp(self.outline[a][1], self.outline[b][1], t) as f32,
            ]
        });
        if bottom[0][0] == bottom[1][0] && bottom[0][2] == bottom[1][2] {
            return Err(WallFault::InvalidFace(face));
        }
        // The existing cadastral renderer supplies the whole flank above
        // its seat, including doors, eaves and ledges.
        if !matches!(self.form, Form::Flank { .. }) {
            let top = bottom.map(|[x, y, z]| [x, y + self.local_top(), z]);
            fit.insets.push(Inset {
                face,
                solid: row.solid,
                by,
                bottom,
                top,
            });
        }
        fit.stats.covered_intervals += 1;
        Ok(())
    }

    fn finish(&self, bottom_y: f32, fit: &mut WallFit) {
        let datum_y = self.datum[0] as f32;
        let top_y = match self.form {
            Form::Tower { shaft } => datum_y + (shaft + 5.7),
            Form::Flank { ridge, .. } => datum_y + ridge,
            Form::Curtain { walk, ends } => {
                let layer = |offset: f32| {
                    std::array::from_fn(|i| {
                        let [x, z] = walk[i];
                        [
                            x as f32,
                            self.datum[i] as f32 + WALL_HEIGHT + offset,
                            z as f32,
                        ]
                    })
                };
                fit.caps.push(WalkCap {
                    solid: self.solid,
                    ends,
                    bottom: layer(0.0),
                    top: layer(0.24),
                });
                // The old AABB cannot have a tilted lid. Use the higher
                // endpoint, never a new solid for each triangulation detail.
                datum_y.max(self.datum[1] as f32) + WALL_HEIGHT + 0.5
            }
        };
        fit.solids.push(SolidFit {
            part: self.part,
            solid: self.solid,
            footprint: self.footprint,
            bottom_y,
            top_y,
            eave_y: match self.form {
                Form::Tower { shaft } => Some(datum_y + shaft),
                Form::Flank { eave, .. } => Some(datum_y + eave),
                Form::Curtain { .. } => None,
            },
            datum_y,
        });
    }
}

pub(super) fn fit(
    plan: &WallPlan,
    view: &SurfaceView<'_>,
    fit: &mut WallFit,
) -> Result<(), WallFault> {
    let mut groups = BTreeMap::<Face, Vec<&Frontage>>::new();
    for span in view.frontages {
        groups.entry(span.face).or_default().push(span);
    }
    let mut claims = BTreeSet::new();
    for body in &plan.masonry {
        let mut lowest = body.datum.into_iter().fold(f64::INFINITY, f64::min) as f32;
        for face in body.faces() {
            let Some(mut rows) = groups.remove(&face) else {
                return Err(WallFault::Partition { face, at: 0.0 });
            };
            rows.sort_by(|a, b| a.along[0].total_cmp(&b.along[0]));
            let mut cursor = 0.0;
            for row in rows {
                if row.solid != body.solid || !interval_ok(row.along) || row.along[0] != cursor {
                    return Err(WallFault::Partition { face, at: cursor });
                }
                cursor = row.along[1];
                match row.contact {
                    Contact::Covered { by } => {
                        body.inset(row, by, fit)?;
                    }
                    Contact::Street { .. } => {
                        let begin = fit.panels.len();
                        attach(view.surface, body, row, &mut claims, &mut fit.panels)?;
                        for panel in &fit.panels[begin..] {
                            for p in panel.bottom {
                                lowest = lowest.min(p[1]);
                            }
                        }
                    }
                }
            }
            if cursor != 1.0 {
                return Err(WallFault::Partition { face, at: cursor });
            }
        }
        body.finish(lowest, fit);
    }
    if let Some((&face, _)) = groups.first_key_value() {
        return Err(WallFault::InvalidFace(face));
    }
    fit.stats.contacts = fit.panels.len();
    Ok(())
}

fn attach(
    surface: &StreetSurface,
    body: &Masonry,
    row: &Frontage,
    claims: &mut BTreeSet<EdgeSlot>,
    panels: &mut Vec<Panel>,
) -> Result<(), WallFault> {
    let face = row.face;
    let Contact::Street {
        support,
        boundary,
        segment,
        interval,
        reverse,
    } = row.contact
    else {
        return Err(WallFault::InvalidFace(face));
    };
    let bad = WallFault::InvalidContact {
        face,
        boundary,
        support,
    };
    let chain = surface.boundary(support, boundary).ok_or(bad)?;
    if !interval_ok(interval) || !matches!(chain.kind, EdgeKind::Wall | EdgeKind::Hole) {
        return Err(bad);
    }
    let [start, end] = interval;
    let first = chain
        .parts
        .partition_point(|p| p.segment < segment || p.segment == segment && p.t1 <= start);
    let mut t = start;
    let mut i = first;
    while t < end {
        let &part = chain.parts.get(i).ok_or(bad)?;
        if part.segment != segment || part.t0 != t || part.t1 <= t || part.t1 > end {
            return Err(bad);
        }
        let slot = part.forward.or(part.reverse).ok_or(bad)?;
        let edge = surface.edge(slot).ok_or(bad)?;
        let tri = &surface.triangles()[slot.triangle as usize];
        if tri.support != support
            || edge.boundary != Some(boundary)
            || edge.kind != chain.kind
            || edge.link.is_some()
        {
            return Err(bad);
        }
        if !claims.insert(slot) {
            return Err(WallFault::ClaimedTwice(slot));
        }
        if let Some(other) = edge.other {
            let back = surface.edge(other).ok_or(bad)?;
            if back.other != Some(slot) || back.link.is_some() {
                return Err(bad);
            }
            if !claims.insert(other) {
                return Err(WallFault::ClaimedTwice(other));
            }
        }

        let mut bottom = [[0.0; 3]; 2];
        let mut top = bottom;
        for (k, u) in [t, part.t1].into_iter().enumerate() {
            let fraction = if reverse {
                (end - u) / (end - start)
            } else {
                (u - start) / (end - start)
            };
            let at = lerp(row.along[0], row.along[1], fraction);
            let a = usize::from(face.edge);
            let b = (a + 1) % 4;
            let expected: Xz =
                std::array::from_fn(|j| lerp(body.outline[a][j], body.outline[b][j], at));
            let id = *chain.corners.get(i + k).ok_or(bad)?;
            let corner =
                (usize::from(slot.edge) + if part.forward.is_some() { k } else { 1 - k }) % 3;
            if id != tri.corners[corner] {
                return Err(bad);
            }
            let point = surface.vertices()[id as usize];
            if [point[0], point[2]] != expected.map(|n| n as f32) {
                return Err(WallFault::Mismatch {
                    face,
                    slot,
                    expected,
                    actual: [point[0] as f64, point[2] as f64],
                });
            }
            let y = lerp(body.datum[a], body.datum[b], at) as f32 + body.local_top();
            if point[1] > y {
                return Err(WallFault::Buried {
                    face,
                    slot,
                    point,
                    top: y,
                });
            }
            let j = if reverse { 1 - k } else { k };
            bottom[j] = point;
            top[j] = [point[0], y, point[2]];
        }
        if bottom[0][0] == bottom[1][0] && bottom[0][2] == bottom[1][2] {
            return Err(bad);
        }
        panels.push(Panel {
            face,
            solid: body.solid,
            support,
            boundary,
            source: part,
            slot,
            other: edge.other,
            bottom,
            top,
        });
        t = part.t1;
        i += 1;
    }
    if reverse {
        let count = i - first;
        let begin = panels.len() - count;
        panels[begin..].reverse();
    }
    Ok(())
}
