use super::geometry::*;
use super::{
    Boundary, Crew, EdgeKind, EdgeRef, ErrorKind, Link, Pad, Patch, Profile, StreetInput,
    StreetSurface, SupportId, SurfaceError, Xz, fill, sweep, topology,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Edges<'a> = BTreeMap<u32, Boundary<'a>>;

/// How the patches are divided into triangles.
#[derive(Clone, Copy)]
pub(super) enum Division {
    /// Each patch by itself, in slabs along its longer axis.
    Swept,
    /// All of them on one raster of the world.
    Even { gentle: bool },
}

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub min: Xz,
    pub max: Xz,
}

impl Bounds {
    pub fn of(points: &[Xz]) -> Self {
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for p in points {
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        Self { min, max }
    }
    pub fn meets(&self, other: &Self, margin: f64) -> bool {
        (0..2).all(|k| self.min[k] - margin <= other.max[k] && self.max[k] + margin >= other.min[k])
    }
}

pub(super) struct Plan<'a> {
    pub patch: Patch<'a>,
    pub rings: Vec<Vec<Xz>>,
    pub pads: Vec<Pad<'a>>,
    /// The walls that a blend here could meet.
    pub walls: Vec<[Xz; 4]>,
    pub bounds: Bounds,
    /// A corner this close to a pad has the level of the pad.
    pub snap: f64,
    /// Blend from the difference at the nearest edge of a pad.
    pub gentle: bool,
}

impl Plan<'_> {
    pub fn error(&self, kind: ErrorKind) -> SurfaceError {
        SurfaceError::new(kind).patch(&self.patch)
    }

    pub fn references(&self) -> impl Iterator<Item = EdgeRef> + '_ {
        self.patch
            .outer
            .iter()
            .chain(self.patch.holes.iter().flat_map(|hole| hole.iter()))
            .copied()
    }

    pub fn interior(&self, q: Xz) -> bool {
        !self
            .rings
            .iter()
            .any(|ring| sides(ring).any(|(a, b)| project(q, a, b).1 <= 1e-10))
            && contains(q, &self.rings[0])
            && !self.rings[1..].iter().any(|ring| contains(q, ring))
    }

    /// The caller reuses the terrain sample at `p` for all incident patches.
    /// Only a gentle blend asks for more, at the edges of the pads.
    pub fn height(
        &self,
        p: Xz,
        base: Option<[f64; 3]>,
        sample: &impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<f64> {
        let height = self.shape(p, base)?;
        if self.gentle {
            return self.gentle_height(p, height, sample);
        }
        let mut weight = 0.0_f64;
        let mut sum = 0.0;
        for pad in &self.pads {
            let distance = sides(pad.xz)
                .map(|(a, b)| project(p, a, b).1)
                .fold(f64::INFINITY, f64::min);
            // Only compensate for roundoff in the constructed line intersection.
            // There is no contact tolerance in the runtime triangle query.
            if distance <= self.snap || contains(p, pad.xz) {
                return Ok(pad.world_y);
            }
            if distance < pad.blend_m {
                let w = 1.0 - distance / pad.blend_m;
                sum += w * (pad.world_y - height);
                weight += w;
            }
        }
        Ok(height + sum / weight.max(1.0))
    }

    /// Move the ground by the step at the nearest edge of each pad, fading over
    /// its blend. Between two pads the nearer one counts the more, and at
    /// either edge it counts alone.
    fn gentle_height(
        &self,
        p: Xz,
        height: f64,
        sample: &impl Fn(Xz) -> Option<[f64; 3]>,
    ) -> Result<f64> {
        let mut weight = 0.0_f64;
        let mut sum = 0.0;
        for pad in &self.pads {
            let mut distance = f64::INFINITY;
            let mut edge = p;
            for (a, b) in sides(pad.xz) {
                let (t, away) = project(p, a, b);
                if away < distance {
                    (distance, edge) = (away, lerp(a, b, t));
                }
            }
            if distance <= self.snap || contains(p, pad.xz) {
                return Ok(pad.world_y);
            }
            let shut = || self.walls.iter().any(|wall| goes_through(wall, p, edge));
            if distance < pad.blend_m && !shut() {
                let share = 1.0 - distance / pad.blend_m;
                let step = pad.world_y - self.shape(edge, sample(edge))?;
                sum += share * share / distance * step;
                weight += share / distance;
            }
        }
        if weight > 0.0 {
            Ok(height + sum / weight)
        } else {
            Ok(height)
        }
    }

    /// Height of the patch itself, before any pad.
    fn shape(&self, p: Xz, base: Option<[f64; 3]>) -> Result<f64> {
        Ok(match self.patch.profile {
            Profile::Level { world_y } => world_y,
            profile => {
                let [ground, ..] =
                    base.ok_or_else(|| self.error(ErrorKind::MissingHeight).at(p))?;
                let mut rise = 0.0;
                if let Profile::Offset { rise_m } = profile {
                    rise = rise_m;
                } else if let Profile::Ramp {
                    from,
                    to,
                    from_m,
                    to_m,
                } = profile
                {
                    let (t, _) = project(p, from, to);
                    rise = mix(from_m, to_m, t);
                } else if let Profile::Raised { margin } = profile {
                    rise = margin.rise(p);
                } else if let Profile::Climb { from, to, margin } = profile {
                    let (t, _) = project(p, from, to);
                    let head = [0, 1].map(|k| p[k] + (to[k] - from[k]) * (1.0 - t));
                    rise = mix(0.0, margin.rise(head), t);
                } else if let Profile::Street { centre } = profile {
                    let mut best = f64::INFINITY;
                    for pair in centre.windows(2) {
                        let (a, b) = (pair[0], pair[1]);
                        let (t, d) = project(p, a.xz, b.xz);
                        if d < best {
                            best = d;
                            let width = mix(a.half_width_m, b.half_width_m, t);
                            rise = mix(a.crown_m, b.crown_m, t) * (1.0 - d / width).max(0.0);
                        }
                    }
                }
                ground + rise
            }
        })
    }
}

fn valid_point(p: Xz, err: SurfaceError) -> Result<()> {
    if !finite(p) || p.iter().any(|&v| !rounded(v).is_finite()) {
        return Err(SurfaceError {
            kind: ErrorKind::NonFinite,
            ..err.at(p)
        });
    }
    Ok(())
}

fn ring(refs: &[EdgeRef], edges: &Edges<'_>, ctx: SurfaceError) -> Result<Vec<Xz>> {
    let mut points = Vec::new();
    for r in refs {
        let edge = edges.get(&r.id).ok_or(SurfaceError {
            kind: ErrorKind::UnknownBoundary,
            ..ctx.on(r.id)
        })?;
        let p = edge.xz;
        let start = if r.reverse { p[p.len() - 1] } else { p[0] };
        if let Some(&last) = points.last() {
            if last != start {
                return Err(SurfaceError {
                    kind: ErrorKind::OpenRing,
                    ..ctx.on(r.id).at(start)
                });
            }
            points.pop();
        }
        if r.reverse {
            points.extend(p.iter().rev().copied());
        } else {
            points.extend_from_slice(p);
        }
    }
    if points.len() < 4 || points.first() != points.last() {
        return Err(SurfaceError {
            kind: ErrorKind::OpenRing,
            ..ctx
        });
    }
    points.pop();
    if !simple(&points) {
        return Err(ctx.at(points[0]));
    }
    let delivered: Vec<_> = points.iter().map(|&q| Key::of(q).xz()).collect();
    if !simple(&delivered) {
        return Err(SurfaceError {
            kind: ErrorKind::PrecisionLoss,
            ..ctx.at(points[0])
        });
    }
    Ok(points)
}

fn rings_touch(a: &[Xz], b: &[Xz]) -> bool {
    sides(a).any(|(p, q)| sides(b).any(|(u, v)| touch(p, q, u, v)))
}

fn validate_holes(rings: &[Vec<Xz>], ctx: SurfaceError) -> Result<()> {
    for (i, hole) in rings.iter().enumerate().skip(1) {
        if !contains(hole[0], &rings[0])
            || rings_touch(&rings[0], hole)
            || rings[1..i].iter().any(|other| {
                rings_touch(other, hole) || contains(hole[0], other) || contains(other[0], hole)
            })
        {
            return Err(SurfaceError {
                kind: ErrorKind::InvalidHole,
                ..ctx.at(hole[0])
            });
        }
    }
    Ok(())
}

fn validate_profile(p: Patch<'_>) -> Result<()> {
    let err = SurfaceError::new(ErrorKind::InvalidProfile).patch(&p);
    if !p.spacing_m.is_finite() || p.spacing_m <= 0.0 {
        return Err(SurfaceError {
            kind: ErrorKind::InvalidSpacing,
            ..err
        });
    }
    match p.profile {
        Profile::Ground | Profile::Raised { .. } => (),
        Profile::Climb { from, to, .. } => {
            valid_point(from, err)?;
            valid_point(to, err)?;
            if Key::of(from) == Key::of(to) {
                return Err(err.at(from));
            }
        }
        Profile::Offset { rise_m } => {
            if !rounded(rise_m).is_finite() {
                return Err(SurfaceError {
                    kind: ErrorKind::NonFinite,
                    ..err
                });
            }
        }
        Profile::Ramp {
            from,
            to,
            from_m,
            to_m,
        } => {
            valid_point(from, err)?;
            valid_point(to, err)?;
            if !rounded(from_m).is_finite() || !rounded(to_m).is_finite() {
                return Err(SurfaceError {
                    kind: ErrorKind::NonFinite,
                    ..err
                });
            }
            if Key::of(from) == Key::of(to) {
                return Err(err.at(from));
            }
        }
        Profile::Level { world_y } => {
            if !rounded(world_y).is_finite() {
                return Err(SurfaceError {
                    kind: ErrorKind::NonFinite,
                    ..err
                });
            }
        }
        Profile::Street { centre } => {
            if centre.len() < 2 {
                return Err(err);
            }
            for (i, a) in centre.iter().enumerate() {
                valid_point(a.xz, err)?;
                if !a.crown_m.is_finite() || !a.half_width_m.is_finite() || a.half_width_m <= 0.0 {
                    return Err(err.at(a.xz));
                }
                if i > 0 && Key::of(centre[i - 1].xz) == Key::of(a.xz) {
                    return Err(err.at(a.xz));
                }
            }
        }
    }
    Ok(())
}

// Different supports may overlap in plan. For one support, each contact either
// names the same full edge or consists of isolated common endpoints.
fn check_pair(a: &Plan<'_>, b: &Plan<'_>, edges: &Edges<'_>) -> Result<()> {
    if a.patch.support != b.patch.support || !a.bounds.meets(&b.bounds, 0.0) {
        return Ok(());
    }
    for ea in a.references() {
        for eb in b.references() {
            if ea.id == eb.id {
                continue;
            }
            for x in edges[&ea.id].xz.windows(2) {
                let (u, v) = (x[0], x[1]);
                for y in edges[&eb.id].xz.windows(2) {
                    let (p, q) = (y[0], y[1]);
                    if proper_cross(u, v, p, q) {
                        return Err(a.error(ErrorKind::Overlap).on(ea.id).at(u));
                    }
                    if (u == p && v == q)
                        || (u == q && v == p)
                        || [(u, v, p), (u, v, q), (p, q, u), (p, q, v)]
                            .into_iter()
                            .any(|(l, r, w)| w != l && w != r && on_side(l, r, w))
                    {
                        return Err(a.error(ErrorKind::UnsharedEdge).on(ea.id).at(u));
                    }
                }
            }
        }
    }
    for (p, q) in [(a, b), (b, a)] {
        for (l, r) in sides(&p.rings[0]) {
            for v in [l, lerp(l, r, 0.5)] {
                if q.interior(v) {
                    return Err(p.error(ErrorKind::Overlap).at(v));
                }
            }
        }
    }
    Ok(())
}

fn validate_links(
    links: &[Link],
    edges: &Edges<'_>,
    owners: &BTreeMap<u32, (SupportId, bool, usize)>,
) -> Result<()> {
    let mut partners = BTreeMap::new();
    let mut outbound = BTreeSet::new();
    for (i, link) in links.iter().enumerate() {
        let mut err = SurfaceError::new(ErrorKind::InvalidLink).on(link.from_edge.id);
        err.link = Some(link.id);
        err.support = Some(link.from);
        if i > 0 && link.id == links[i - 1].id {
            return Err(SurfaceError {
                kind: ErrorKind::DuplicateId,
                ..err
            });
        }
        let a = link.from_edge;
        let b = link.to_edge;
        if link.from == link.to || !outbound.insert(a.id) {
            return Err(err);
        }
        for (r, other, support) in [(a, b, link.from), (b, a, link.to)] {
            if !matches!(owners.get(&r.id), Some((s,_,1)) if *s==support)
                || !matches!(
                    edges[&r.id].kind,
                    EdgeKind::Ramp | EdgeKind::Stair | EdgeKind::Threshold
                )
                || partners
                    .insert(r.id, other.id)
                    .is_some_and(|id| id != other.id)
            {
                return Err(err.on(r.id));
            }
        }
        let (p, q) = (edges[&a.id].xz, edges[&b.id].xz);
        if p.len() != q.len() {
            return Err(err);
        }
        for (j, &pt) in p.iter().enumerate() {
            let k = if a.reverse != b.reverse {
                q.len() - 1 - j
            } else {
                j
            };
            if pt != q[k] {
                return Err(err.at(pt));
            }
        }
    }
    Ok(())
}

pub(super) fn build(
    input: &StreetInput<'_>,
    height: impl Fn(Xz) -> Option<[f64; 3]>,
    division: Division,
    walls: &[[Xz; 4]],
    crew: &impl Crew,
) -> Result<StreetSurface> {
    let even = matches!(division, Division::Even { .. });
    let gentle = matches!(division, Division::Even { gentle: true });
    let mut edges = Edges::new();
    for &edge in input.edges {
        let err = SurfaceError::new(ErrorKind::InvalidBoundary).on(edge.id);
        if edges.insert(edge.id, edge).is_some() {
            return Err(SurfaceError {
                kind: ErrorKind::DuplicateId,
                ..err
            });
        }
        if edge.xz.len() < 2 || edge.kind == EdgeKind::Interior {
            return Err(err);
        }
        for (i, &pt) in edge.xz.iter().enumerate() {
            valid_point(pt, err)?;
            if i > 0 && Key::of(pt) == Key::of(edge.xz[i - 1]) {
                return Err(SurfaceError {
                    kind: ErrorKind::PrecisionLoss,
                    ..err.at(pt)
                });
            }
        }
    }

    let mut patches = input.patches.to_vec();
    patches.sort_by_key(|p| p.id);
    let mut pads = input.pads.to_vec();
    pads.sort_by_key(|p| p.id);
    for (i, pad) in pads.iter().enumerate() {
        let mut err = SurfaceError::new(ErrorKind::InvalidPad);
        err.support = Some(pad.support);
        err.pad = Some(pad.id);
        if i > 0 && pads[i - 1].id == pad.id {
            return Err(SurfaceError {
                kind: ErrorKind::DuplicateId,
                ..err
            });
        }
        for &p in pad.xz {
            valid_point(p, err)?;
        }
        if !rounded(pad.world_y).is_finite()
            || !pad.blend_m.is_finite()
            || pad.blend_m < 0.0
            || !simple(pad.xz)
            || !simple(&pad.xz.iter().map(|&q| Key::of(q).xz()).collect::<Vec<_>>())
        {
            return Err(err);
        }
        for prev in &pads[..i] {
            if prev.support == pad.support
                && prev.world_y != pad.world_y
                && Bounds::of(pad.xz).meets(&Bounds::of(prev.xz), 0.0)
                && (rings_touch(pad.xz, prev.xz)
                    || contains(pad.xz[0], prev.xz)
                    || contains(prev.xz[0], pad.xz))
            {
                return Err(SurfaceError {
                    kind: ErrorKind::ConflictingHeight,
                    ..err.at(pad.xz[0])
                });
            }
        }
    }

    let mut plans = Vec::new();
    let mut owners = BTreeMap::new();
    let mut used_pads = BTreeSet::new();
    for (i, &patch) in patches.iter().enumerate() {
        if i > 0 && patch.id == patches[i - 1].id {
            return Err(SurfaceError::new(ErrorKind::DuplicateId).patch(&patch));
        }
        validate_profile(patch)?;
        let ctx = SurfaceError::new(ErrorKind::InvalidRing).patch(&patch);
        let mut rings = vec![ring(patch.outer, &edges, ctx)?];
        for hole in patch.holes {
            rings.push(ring(hole, &edges, ctx)?);
        }
        validate_holes(&rings, ctx)?;
        let bounds = Bounds::of(&rings[0]);
        let mut plan = Plan {
            patch,
            rings,
            pads: Vec::new(),
            walls: Vec::new(),
            bounds,
            snap: if even { fill::NEAR } else { 1e-10 },
            gentle,
        };
        for &pad in &pads {
            if pad.support == patch.support && bounds.meets(&Bounds::of(pad.xz), pad.blend_m) {
                plan.pads.push(pad);
                if bounds.meets(&Bounds::of(pad.xz), 0.0)
                    && (pad.xz.iter().any(|&p| plan.interior(p))
                        || contains(plan.rings[0][0], pad.xz)
                        || plan.rings.iter().any(|r| rings_touch(pad.xz, r)))
                {
                    used_pads.insert(pad.id);
                }
            }
        }
        let near = |wall: &&[Xz; 4]| {
            let (wall, mut pads) = (Bounds::of(*wall), plan.pads.iter());
            pads.any(|pad| Bounds::of(pad.xz).meets(&wall, pad.blend_m))
        };
        plan.walls = walls.iter().filter(near).copied().collect();
        let mut seen = BTreeSet::new();
        for r in plan.references() {
            let owner = owners
                .entry(r.id)
                .or_insert((patch.support, r.reverse, 0usize));
            if !seen.insert(r.id)
                || owner.2 > 0
                    && (owner.2 != 1
                        || owner.0 != patch.support
                        || owner.1 == r.reverse
                        || edges[&r.id].kind != EdgeKind::Seam)
            {
                return Err(plan.error(ErrorKind::UnsharedEdge).on(r.id));
            }
            owner.2 += 1;
        }
        plans.push(plan);
    }
    // Each patch against those before it. The first fault in that order counts.
    let pairs = crew.each(plans.len(), |i| {
        let mut before = plans[..i].iter();
        before.try_for_each(|other| check_pair(&plans[i], other, &edges))
    });
    pairs.into_iter().collect::<Result<()>>()?;
    for pad in &pads {
        if !used_pads.contains(&pad.id) {
            let mut err = SurfaceError::new(ErrorKind::InvalidPad).at(pad.xz[0]);
            err.pad = Some(pad.id);
            err.support = Some(pad.support);
            return Err(err);
        }
    }
    for edge in edges.values() {
        let required = if edge.kind == EdgeKind::Seam { 2 } else { 1 };
        if owners.get(&edge.id).map(|p| p.2) != Some(required) {
            return Err(SurfaceError::new(ErrorKind::UnsharedEdge).on(edge.id));
        }
    }
    let mut links = input.links.to_vec();
    links.sort_by_key(|l| l.id);
    validate_links(&links, &edges, &owners)?;
    let drafts = if even {
        fill::generate(&plans, &edges, crew)?
    } else {
        plans
            .iter()
            .map(|plan| sweep::generate(plan, &edges))
            .collect::<Result<Vec<_>>>()?
    };
    topology::assemble(&plans, drafts, &edges, links, height)
}
