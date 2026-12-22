//! Borrow the real colliders. Use the same f32 Minkowski expansion and the
//! parent's narrow phase, including its legacy parallel-axis convention.
//! A stationary support/occupancy query uses strictly positive overlap, as
//! depenetration does. Neither turns a tangent nosing into another floor.

use super::*;
use geometry::{Bounds, Index};

/// How deep f32 can round a body into an oblique side, with a wide margin.
/// Anything deeper is a real overlap.
pub(super) const ROUNDED_M: f32 = 1.0e-4;

/// The same for a body at a joint of an oblique wall, where the next stone is
/// rounded too.
const JOINT_M: f32 = 2. * ROUNDED_M;

/// f32 holds a body exactly against a side along an axis.
pub(super) fn along_axis(n: Vec2) -> bool {
    n.x == 0. || n.y == 0.
}

/// How far inside an expanded side a centre is.
fn depth(side: &super::super::PrismPlane, at: Vec2) -> f32 {
    let e = expansion();
    let n = side.normal;
    side.offset + n.x.abs() * e.x + n.y.abs() * e.z - n.dot(at)
}

impl Bindings {
    /// Rebuild together with the immutable world. Index the controller's
    /// expanded f32 bounds so that a broad-phase reject never erases one ULP.
    pub fn new(
        street: &StreetSurface,
        world: &CollisionWorld,
        is_ramp: impl Fn(u32) -> bool,
    ) -> Result<Self, Fault> {
        let caps = volume::Caps::new();
        Ok(Self {
            stamp: Stamp::new(street, world),
            street: Street::new(street, is_ramp)?,
            index: Self::static_index(world, &caps),
            owners: Default::default(),
            below: Vec::new(),
            caps,
            passages: Vec::new(),
            passage_index: Index::default(),
        })
    }

    pub(super) fn static_index(world: &CollisionWorld, caps: &volume::Caps) -> Index {
        let half = expansion();
        let boxes = world.boxes.iter().enumerate().map(|(i, s)| {
            let body = Bounds {
                lo: (s.min - half).xz().as_dvec2(),
                hi: (s.max + half).xz().as_dvec2(),
            };
            caps.get(&Collider::Box(i))
                .map_or(body, |cap| body.union(cap.bounds()))
        });
        let prisms = world.convex_prisms.iter().map(|s| {
            let p = &s.planes;
            Bounds {
                lo: Vec2::new(-p[1].offset - half.x, -p[3].offset - half.z).as_dvec2(),
                hi: Vec2::new(p[0].offset + half.x, p[2].offset + half.z).as_dvec2(),
            }
        });
        Index::build(boxes.chain(prisms))
    }
}

#[derive(Clone, Copy)]
pub(super) enum Solid<'a> {
    Box(&'a SolidBox),
    Prism(&'a SolidConvexPrism),
}

impl Scene<'_> {
    pub(super) fn validate(&self, at: Vec3, delta: Vec3) -> Result<(), Fault> {
        if !at.is_finite() || !delta.is_finite() || !(at + delta).is_finite() {
            return Err(Fault::NonFinite);
        }
        if self.bindings.stamp != Stamp::new(self.street, self.world) {
            return Err(Fault::StaleWorld);
        }
        Ok(())
    }

    pub(super) fn source(&self, key: Collider) -> Source {
        Source::Solid(key, self.owner(key).map(|owner| owner.id))
    }

    pub(super) fn solid(&self, key: Collider) -> Solid<'_> {
        match key {
            Collider::Box(i) => Solid::Box(&self.world.boxes[i]),
            Collider::Active(i) => Solid::Box(&self.active[i]),
            Collider::Prism(i) => Solid::Prism(&self.world.convex_prisms[i]),
        }
    }

    pub(super) fn owner(&self, key: Collider) -> Option<Owner> {
        self.bindings.owners.get(&key).copied()
    }

    pub(super) fn solid_footing(&self, key: Collider) -> Option<Footing> {
        let owner = self.owner(key)?;
        Some(Footing {
            support: owner.support?,
            bearing: Face::SolidTop(owner.id),
            via: None,
        })
    }

    pub(super) fn collect_solids(&self, at: Vec3, delta: Vec3, scratch: &mut Scratch) {
        let out = &mut scratch.solids;
        out.clear();
        let start = at.xz();
        let end = (at + delta).xz();
        let lo = start.min(end);
        let hi = start.max(end);
        let half = expansion();
        // Preserve the parent's tie order: static, dynamic, rotated.
        self.bindings.index.query(
            Bounds {
                lo: lo.as_dvec2(),
                hi: hi.as_dvec2(),
            },
            &mut scratch.slots,
        );
        let count = self.world.boxes.len();
        let split = scratch.slots.partition_point(|&i| (i as usize) < count);
        for &i in &scratch.slots[..split] {
            let key = Collider::Box(i as usize);
            if let Some(cap) = self.bindings.caps.get(&key) {
                // This collider now exists only as the union of clipped
                // volumes. Never also send its old lid to a box sweep.
                let q = start.as_dvec2();
                let d = end.as_dvec2() - q;
                let owner = self.solid_footing(key);
                cap.visit(&self.world.boxes[i as usize], q, d, |band| {
                    if let Some(foot) = owner {
                        band.emit(foot.support, &mut scratch.pieces);
                    }
                    scratch.bands.push(band);
                });
            } else {
                out.push(key);
            }
        }
        for (i, solid) in self.active.iter().enumerate() {
            if (solid.min - half).xz().cmple(hi).all() && (solid.max + half).xz().cmpge(lo).all() {
                out.push(Collider::Active(i));
            }
        }
        out.extend(
            scratch.slots[split..]
                .iter()
                .map(|&i| Collider::Prism(i as usize - count)),
        );
    }

    /// `way` is the whole leg that `delta` is a piece of.
    pub(super) fn sweep_solids(
        &self,
        at: Vec3,
        delta: Vec3,
        way: Vec2,
        scratch: &mut Scratch,
    ) -> Option<Contact> {
        let mut first: Option<Contact> = None;
        let e = expansion();
        for &key in &scratch.solids {
            scratch.stats.solid_sweeps += 1;
            let solid = self.solid(key);
            let hit = match solid {
                Solid::Box(s) => sweep_point_box(at, delta, s.min - e, s.max + e),
                Solid::Prism(s) => sweep_point_prism(at, delta, e, s),
            }
            .filter(|h| {
                if h.normal.y != 0. {
                    return solid.interval(at.xz(), delta.xz()).is_some();
                }
                // The ends of a piece are rounded, so it can point into an
                // oblique side that the leg itself follows or leaves.
                let n = h.normal.xz();
                along_axis(n) || n.dot(way) < 0.
            })
            .or_else(|| solid.cap_hit(at, delta))
            .or_else(|| solid.pressed(at, way));
            if let Some(hit) = hit
                && first.is_none_or(|old| hit.time < old.time - SWEEP_EPSILON)
            {
                first = Some(Contact {
                    time: hit.time.clamp(0., 1.),
                    normal: hit.normal,
                    source: self.source(key),
                });
            }
        }
        first
    }

    /// The move that takes a body off the oblique side it touches, a few f32
    /// steps long. Left on the side it can be rounded into the wall, and the
    /// end of the next stone in line can catch it. Another wall can stand in
    /// the way, so this is to be swept and never just added.
    pub(super) fn clearance_move(&self, at: Vec3, solids: &[Collider]) -> Option<Vec3> {
        let step = |v: f32| v.abs().next_up() - v.abs();
        let mut deepest: Option<(f32, Vec3)> = None;
        for &key in solids {
            let Some((n, inside)) = self.solid(key).oblique_side(at) else {
                continue;
            };
            let room = SWEEP_EPSILON + n.x.abs() * step(at.x) + n.y.abs() * step(at.z);
            if inside > -room && inside <= JOINT_M && deepest.is_none_or(|(old, _)| inside > old) {
                let way = Vec3::new(n.x, 0., n.y) * (inside + 2. * room);
                deepest = Some((inside, way));
            }
        }
        deepest.map(|(_, way)| way)
    }

    /// The stones of an oblique wall do not meet exactly in f32. The corner of
    /// one can stand out from the side of the stone before it. A body that
    /// follows the wall then meets the end of that stone, which faces along an
    /// axis and would turn it away from the wall. It meets the oblique side.
    pub(super) fn past_joint(&self, at: Vec3, mut contact: Contact) -> Contact {
        let n = contact.normal;
        if n.y == 0.
            && along_axis(n.xz())
            && let Source::Solid(key @ Collider::Prism(_), _) = contact.source
            && let Some(side) = self.solid(key).joint_side(at.xz(), n.xz())
        {
            contact.normal = Vec3::new(side.x, 0., side.y);
        }
        contact
    }
}

impl Solid<'_> {
    /// The oblique side of a prism that a body beside it is nearest to, and
    /// how far inside that side it is. Nothing for a body that is clear of the
    /// prism by a side along an axis, by more than f32 can have rounded it.
    fn oblique_side(self, at: Vec3) -> Option<(Vec2, f32)> {
        let Solid::Prism(s) = self else { return None };
        let (lo, hi) = self.vertical();
        if at.y <= lo || at.y >= hi {
            return None;
        }
        let mut nearest: Option<(Vec2, f32)> = None;
        for p in &s.planes {
            let inside = depth(p, at.xz());
            if along_axis(p.normal) {
                if inside <= -ROUNDED_M {
                    return None;
                }
            } else if nearest.is_none_or(|(_, old)| inside < old) {
                nearest = Some((p.normal, inside));
            }
        }
        nearest
    }

    /// The oblique side of a prism that a body is on, if it is one that turns
    /// towards `end`.
    fn joint_side(self, at: Vec2, end: Vec2) -> Option<Vec2> {
        let Solid::Prism(s) = self else { return None };
        s.planes
            .iter()
            .filter(|p| !along_axis(p.normal) && p.normal.dot(end) > 0.)
            .map(|p| (p.normal, depth(p, at).abs()))
            .filter(|(_, off)| *off <= JOINT_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(n, _)| n)
    }

    /// An overlap no deeper than f32 can have rounded the body into an oblique
    /// side. In a corner another wall can keep it there.
    pub(super) fn only_rounded(self, at: Vec2) -> bool {
        let Solid::Prism(s) = self else { return false };
        s.planes
            .iter()
            .any(|p| !along_axis(p.normal) && depth(p, at) <= ROUNDED_M)
    }

    /// Every side with how far inside it a centre is.
    fn sides(self, at: Vec2, mut see: impl FnMut(Vec2, f32)) {
        match self {
            Solid::Box(s) => {
                let (lo, hi) = (s.min - expansion(), s.max + expansion());
                see(Vec2::X, hi.x - at.x);
                see(Vec2::NEG_X, at.x - lo.x);
                see(Vec2::Y, hi.z - at.y);
                see(Vec2::NEG_Y, at.y - lo.z);
            }
            Solid::Prism(s) => {
                for p in &s.planes {
                    see(p.normal, depth(p, at));
                }
            }
        }
    }

    /// A sweep finds no side to enter when it starts inside, nor when it starts
    /// on a side and the piece of the leg is so short that f32 drops its way
    /// in. A body that rests on a side, or was only rounded into it by a slide
    /// or between two triangles of the street, meets that side at once.
    fn pressed(self, at: Vec3, way: Vec2) -> Option<super::super::SweepHit> {
        let (lo, hi) = self.vertical();
        // A body on the top can be stored a little too low.
        if at.y <= lo || at.y >= hi - ROUNDED_M {
            return None;
        }
        let mut within = true;
        let mut nearest: Option<(Vec2, f32)> = None;
        self.sides(at.xz(), |n, inside| {
            let into = n.dot(way) < 0.;
            within &= inside > 0. || inside == 0. && into;
            let met = inside <= ROUNDED_M && into;
            if met && nearest.is_none_or(|(_, old)| inside < old) {
                nearest = Some((n, inside));
            }
        });
        let (n, _) = nearest.filter(|_| within)?;
        Some(super::super::SweepHit {
            time: 0.,
            normal: Vec3::new(n.x, 0., n.y),
        })
    }

    /// At Tallage Z=0x41ce3959 the legacy parallel test misses the first
    /// nosing. Keep that test unchanged. A real crossing of a horizontal
    /// cap still needs positive overlap at the actual f32 contact point.
    fn cap_hit(self, at: Vec3, delta: Vec3) -> Option<super::super::SweepHit> {
        if delta.y == 0. {
            return None;
        }
        let (lo, hi) = self.vertical();
        let (height, normal) = if delta.y > 0. {
            (lo, Vec3::NEG_Y)
        } else {
            (hi, Vec3::Y)
        };
        let time = (height - at.y) / delta.y;
        if !(0. ..=1.).contains(&time) {
            return None;
        }
        self.interval((at + delta * time).xz(), Vec2::ZERO)?;
        Some(super::super::SweepHit { time, normal })
    }

    pub fn caps(self) -> (f32, f32) {
        match self {
            Solid::Box(s) => (s.min.y, s.max.y),
            Solid::Prism(s) => (s.min_y, s.max_y),
        }
    }

    pub fn vertical(self) -> (f32, f32) {
        let e = expansion().y;
        let (lo, hi) = self.caps();
        (lo - e, hi + e)
    }

    /// The order of operations here matters at a one-ULP boundary. Expand
    /// the *solid* first, without reconstructing the player's centre.
    pub fn interval(self, at: Vec2, delta: Vec2) -> Option<Interval> {
        let mut t = Interval::FULL;
        let e = expansion();
        match self {
            Solid::Box(s) => {
                let lo = (s.min - e).xz().as_dvec2();
                let hi = (s.max + e).xz().as_dvec2();
                let q = at.as_dvec2();
                let d = delta.as_dvec2();
                if !t.axis(q.x, d.x, lo.x, hi.x, DVec2::X)
                    || !t.axis(q.y, d.y, lo.y, hi.y, DVec2::Y)
                {
                    return None;
                }
            }
            Solid::Prism(s) => {
                for p in &s.planes {
                    if !t.clip(
                        f64::from(depth(p, at)),
                        -f64::from(p.normal.dot(delta)),
                        p.normal.as_dvec2(),
                    ) {
                        return None;
                    }
                }
            }
        }
        Some(t)
    }
}
