//! A ramp that fills a cut in the ground, linked to it at both ends.
use super::city::{CityGround, Line};
use super::geometry::*;
use super::{
    EdgeKind, EdgeRef, ErrorKind, Link, LinkId, Margin, Patch, Profile, SupportId, SurfaceError,
};

/// The patch, the edges and the four links of one ramp.
///
/// Side 0 of the cut is the foot of the ramp and side 2 its head. Both are
/// open ends of kind Ramp. The two sides between them are drops.
#[derive(Clone, Debug, PartialEq)]
pub struct CutRamp {
    support: SupportId,
    patch: u32,
    lines: [Line; 4],
    outer: [EdgeRef; 4],
    links: [Link; 4],
}

impl CutRamp {
    /// The patch gets the number `first`. The edges and the links get four
    /// numbers each from there.
    pub fn new(
        ground: &CityGround,
        cut: u32,
        support: SupportId,
        first: u32,
    ) -> std::result::Result<Self, SurfaceError> {
        let mut err = SurfaceError::new(ErrorKind::InvalidLink);
        err.support = Some(support);
        err.patch = Some(first);
        let end = |wall: u32| {
            let mut found = ground
                .cuts()
                .iter()
                .filter(|side| (side.house, side.wall) == (cut, wall));
            let (Some(side), None) = (found.next(), found.next()) else {
                return Err(err);
            };
            let line = ground.line(side.boundary).ok_or(err)?;
            match line.xz[..] {
                [a, b] if line.kind == EdgeKind::Ramp => Ok((line.id, [a, b])),
                _ => Err(err.on(line.id)),
            }
        };
        let (foot, [a, b]) = end(0)?;
        let (head, [c, d]) = end(2)?;
        let id = |k: usize| first + k as u32;
        let mut k = 0;
        let lines = [
            (EdgeKind::Ramp, [a, b]),
            (EdgeKind::Drop, [b, c]),
            (EdgeKind::Ramp, [c, d]),
            (EdgeKind::Drop, [d, a]),
        ]
        .map(|(kind, xz)| {
            k += 1;
            Line {
                id: id(k - 1),
                kind,
                xz: xz.to_vec(),
            }
        });
        let outer = if orient(a, b, c) > 0.0 {
            [0, 1, 2, 3].map(|k| EdgeRef::forward(id(k)))
        } else {
            [3, 2, 1, 0].map(|k| EdgeRef::reversed(id(k)))
        };
        let own = |edge: u32| (support, EdgeRef::forward(edge));
        let street = |edge: u32| (ground.support(), EdgeRef::forward(edge));
        let mut k = 0;
        let links = [
            (street(foot), own(id(0))),
            (own(id(0)), street(foot)),
            (own(id(2)), street(head)),
            (street(head), own(id(2))),
        ]
        .map(|((from, from_edge), (to, to_edge))| {
            k += 1;
            Link {
                id: LinkId(id(k - 1)),
                from,
                from_edge,
                to,
                to_edge,
            }
        });
        Ok(Self {
            support,
            patch: first,
            lines,
            outer,
            links,
        })
    }

    pub fn support(&self) -> SupportId {
        self.support
    }

    pub fn lines(&self) -> &[Line; 4] {
        &self.lines
    }

    pub fn links(&self) -> &[Link; 4] {
        &self.links
    }

    /// Straight up from the street to the margin the ramp is cut into.
    pub fn patch<'a>(&'a self, margin: &'a Margin, spacing_m: f64) -> Patch<'a> {
        Patch {
            profile: Profile::Climb {
                from: self.lines[3].xz[1],
                to: self.lines[3].xz[0],
                margin,
            },
            ..self.ground_patch(spacing_m)
        }
    }

    /// The same patch when the ground that is given has the slope already.
    pub fn ground_patch(&self, spacing_m: f64) -> Patch<'_> {
        Patch {
            id: self.patch,
            support: self.support,
            outer: &self.outer,
            holes: &[],
            profile: Profile::Ground,
            spacing_m,
        }
    }
}
