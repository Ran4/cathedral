//! Borrow the real colliders. Use the same f32 Minkowski expansion and the
//! parent's narrow phase, including its legacy parallel-axis convention.
//! A stationary support/occupancy query uses strictly positive overlap, as
//! depenetration does. Neither turns a tangent nosing into another floor.

use super::*;
use geometry::{Bounds, Index};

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

    pub(super) fn sweep_solids(
        &self,
        at: Vec3,
        delta: Vec3,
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
            .filter(|h| h.normal.y == 0. || solid.interval(at.xz(), delta.xz()).is_some())
            .or_else(|| solid.cap_hit(at, delta));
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
}

impl Solid<'_> {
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
                    let offset = p.offset + p.normal.x.abs() * e.x + p.normal.y.abs() * e.z;
                    if !t.clip(
                        f64::from(offset - p.normal.dot(at)),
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
