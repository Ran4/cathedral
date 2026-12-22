//! Physical volume supplied by the host. A street triangle can be a sheet
//! over a real opening or the top of solid earth. A curtain replaces exactly
//! one static box, retaining its side footprint, base and obstacle identity.
use super::*;
use geometry::{Bounds, Line};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::controller) enum Below {
    Solid,
    /// The underside of this triangle is reachable. Thickness, beams etc.
    /// belong to actual solids in the same scene.
    Open,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::controller) struct Cap {
    pub collider: Collider,
    pub solid: SolidId,
    /// WalkCap order, XZ counterclockwise, each end at one height (0/3, 1/2).
    pub bottom: [[f32; 3]; 4],
    pub top: [[f32; 3]; 4],
}

pub(super) type Caps = std::collections::BTreeMap<Collider, Cap>;

impl Bindings {
    /// Classify the delivered triangle slots, including all overlying layers.
    /// An unclassified sheet retains its original collision behaviour but
    /// cannot certify free space below it for a saved pose.
    pub fn classify(&mut self, classify: impl FnMut(u32) -> Below) {
        self.below = (0..self.street.ramp.len() as u32).map(classify).collect();
    }

    /// Replace the complete cap table after binding owners. Rebuild the
    /// candidate index once, including overhangs. Failure leaves both intact.
    pub fn set_caps(&mut self, world: &CollisionWorld, caps: &[Cap]) -> Result<(), Fault> {
        if self.stamp.0[0] != (world.boxes.as_ptr() as usize, world.boxes.len())
            || self.stamp.0[1]
                != (
                    world.convex_prisms.as_ptr() as usize,
                    world.convex_prisms.len(),
                )
        {
            return Err(Fault::StaleWorld);
        }
        let mut next = Caps::new();
        let mut keys = std::collections::BTreeSet::new();
        for &cap in caps {
            let key = cap.collider;
            let Collider::Box(i) = key else {
                return Err(Fault::InvalidCap(key));
            };
            let body = world.boxes.get(i).ok_or(Fault::UnknownCollider(key))?;
            if self.owners.get(&key).map(|o| o.id) != Some(cap.solid) || !cap.valid(body) {
                return Err(Fault::InvalidCap(key));
            }
            if next.insert(key, cap).is_some() || !keys.insert(cap.solid.0) {
                return Err(Fault::DuplicateBinding(key));
            }
        }
        self.index = Self::static_index(world, &next);
        self.caps = next;
        Ok(())
    }
}

impl Cap {
    fn valid(&self, body: &SolidBox) -> bool {
        let base = self.bottom.map(Vec3::from_array);
        let lid = self.top.map(Vec3::from_array);
        let p = base.map(|v| v.xz().as_dvec2());
        for i in 0..4 {
            let a = p[(i + 1) % 4] - p[i];
            let b = p[(i + 2) % 4] - p[(i + 1) % 4];
            if !base[i].is_finite()
                || !lid[i].is_finite()
                || base[i].xz() != lid[i].xz()
                || base[i].y < body.min.y
                || base[i].y >= lid[i].y
                || a.perp_dot(b) <= 0.
            {
                return false;
            }
        }
        // The two stations of the fitted curtain must actually span this
        // obstacle. The walk itself can project past the sides of the box.
        [(0, 3), (1, 2)].into_iter().all(|(i, j)| {
            let mid = 0.5 * (p[i] + p[j]);
            base[i].y == base[j].y
                && lid[i].y == lid[j].y
                && mid.cmpge(body.min.xz().as_dvec2()).all()
                && mid.cmple(body.max.xz().as_dvec2()).all()
        })
    }

    pub(super) fn bounds(&self) -> Bounds {
        let [a, b, c, d] = self.top.map(|v| Vec3::from_array(v).xz().as_dvec2());
        let r = DVec2::splat(f64::from(expansion().x));
        Bounds {
            lo: a.min(b).min(c).min(d) - r,
            hi: a.max(b).max(c).max(d) + r,
        }
    }

    /// The same bands feed time of impact, footprint, clearance and recovery.
    /// Nothing extends the base of the wall into the overhanging stone.
    pub(super) fn visit(&self, body: &SolidBox, q: DVec2, d: DVec2, mut emit: impl FnMut(Band)) {
        let source = Source::Solid(self.collider, Some(self.solid));
        // Same diagonal as the walk mesh. Both limits are clipped over the
        // actual triangle, so the first underside can be on the other half.
        for indices in [[0, 2, 1], [0, 3, 2]] {
            let upper = Panel::new(indices.map(|i| self.top[i]));
            if let Some(top) = upper.clip(source, q, d) {
                let lower = Panel::new(indices.map(|i| self.bottom[i]));
                if let Some(bottom) = lower.clip(source, q, d) {
                    emit(top.with_underside(bottom));
                }
            }
        }

        // Preserve the box's original f32 horizontal and lower limits.
        let e = expansion();
        let lo = body.min - e;
        let hi = body.max + e;
        let mut time = Interval::FULL;
        if !time.axis(q.x, d.x, f64::from(lo.x), f64::from(hi.x), DVec2::X)
            || !time.axis(q.y, d.y, f64::from(lo.z), f64::from(hi.z), DVec2::Y)
        {
            return;
        }
        let [a, b, c, f] = self.bottom.map(|p| Vec3::from_array(p).as_dvec3());
        let u = (a.xz() + f.xz()) * 0.5;
        let axis = (b.xz() + c.xz()) * 0.5 - u;
        let offset = f64::from(e.y);
        let level = |y| Line {
            y: y + offset,
            ..Line::default()
        };
        // Projection on the wall axis is clamped at both end stations.
        // max(low,min(high,plane)) is a union of a flat and a clipped band.
        emit(Band::wall(source, time, lo.y, &[level(a.y.min(b.y))]));
        if a.y == b.y {
            return;
        }
        let gradient = axis * ((b.y - a.y) / axis.length_squared());
        let r = f64::from(e.x);
        let min = body.min.xz().as_dvec2();
        let max = body.max.xz().as_dvec2();
        let mut planes = [level(a.y.max(b.y)); 5];
        // Maximise the plane over (box ∩ moving square). Each extremum
        // comes from either the fixed or moving limit on each axis. Taking
        // the minimum of these four affine bounds works across a side hit.
        for (mask, line) in planes[..4].iter_mut().enumerate() {
            let mut p = q;
            let mut g = gradient;
            for k in 0..2 {
                if mask & (1 << k) == 0 {
                    p[k] += gradient[k].signum() * r;
                } else {
                    p[k] = if gradient[k] > 0. { max[k] } else { min[k] };
                    g[k] = 0.;
                }
            }
            *line = Line {
                y: a.y + gradient.dot(p - u) + offset,
                dy: g.dot(d),
                gradient: g,
            };
        }
        emit(Band::wall(source, time, lo.y, &planes));
    }
}

#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub lo: f32,
    pub hi: f32,
    pub on_cap: bool,
}

impl Limits {
    pub fn contains(self, y: f32) -> bool {
        self.lo < y && y < self.hi
    }
}

impl Scene<'_> {
    pub(super) fn street_band(&self, id: u32, q: DVec2, d: DVec2) -> Option<Band> {
        let face = &self.street.triangles()[id as usize];
        let panel = Panel::new(face.corners.map(|i| self.street.vertices()[i as usize]));
        let mut band = panel.band(id, q, d)?;
        if self.bindings.below.get(id as usize) == Some(&Below::Solid) {
            band.to_bedrock();
        }
        Some(band)
    }

    /// Limits at the *represented* contact point, including both halves of
    /// the cap. A side extension can obstruct without bearing the walk.
    pub(super) fn cap_at(&self, key: Collider, xz: Vec2) -> Option<Limits> {
        let cap = self.bindings.caps.get(&key)?;
        let solids::Solid::Box(body) = self.solid(key) else {
            return None;
        };
        let mut limits = Limits {
            lo: f32::INFINITY,
            hi: f32::NEG_INFINITY,
            on_cap: false,
        };
        cap.visit(body, xz.as_dvec2(), DVec2::ZERO, |band| {
            let hi = band.upper(0.) as f32;
            limits.lo = limits.lo.min(band.lower(0.) as f32);
            if hi > limits.hi || (hi == limits.hi && band.can_bear) {
                limits.hi = hi;
                limits.on_cap = band.can_bear;
            }
        });
        (limits.lo < limits.hi).then_some(limits)
    }
}

/// Gate recovery is movement, never a saved-pose query. Retain the original
/// path for unmodified worlds. With replaced lids we must not hand the old
/// boxes back to the controller, even when a different door caused the push.
pub(super) fn recover(
    scene: &Scene<'_>,
    at: &mut Vec3,
    contacts: &mut CollisionContacts,
    scratch: &mut Scratch,
) {
    if scene.bindings.caps.is_empty() {
        depenetrate(
            at,
            PLAYER_HALF_SIZE,
            &scene.world.boxes,
            scene.active,
            &scene.world.convex_prisms,
            contacts,
        );
        scratch.prepare(scene, *at, Vec3::ZERO);
        return;
    }
    let e = expansion();
    for _ in 0..super::super::MAX_DEPENETRATION_STEPS {
        let mut best: Option<Vec3> = None;
        let mut offer = |push: Vec3| {
            if best.is_none_or(|old| push.length_squared() < old.length_squared()) {
                best = Some(push);
            }
        };
        // Same six axis candidates and tie order as the controller. Requery
        // locally after each push, including when a gate enters another leaf.
        for &key in &scratch.solids {
            match scene.solid(key) {
                solids::Solid::Box(body) => {
                    let lo = body.min - e;
                    let hi = body.max + e;
                    if at.cmpgt(lo).all() && at.cmplt(hi).all() {
                        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                            offer(axis * (lo - *at));
                            offer(axis * (hi - *at));
                        }
                    }
                }
                solids::Solid::Prism(prism) => {
                    if let Some(push) = super::super::prism_penetration_push(*at, e, prism) {
                        offer(push);
                    }
                }
            }
        }
        let mut previous = None;
        for span in &scratch.stationary {
            let Source::Solid(key @ Collider::Box(i), _) = span.source else {
                continue;
            };
            if Some(key) == previous || !span.contains(at.y) {
                continue;
            }
            let Some(cap) = scene.bindings.caps.get(&key) else {
                continue;
            };
            previous = Some(key);
            let Some(limits) = scene.cap_at(key, at.xz()) else {
                continue;
            };
            let body = &scene.world.boxes[i];
            let bounds = cap.bounds().union(Bounds {
                lo: (body.min - e).xz().as_dvec2(),
                hi: (body.max + e).xz().as_dvec2(),
            });
            let q = at.xz().as_dvec2();
            for axis in 0..3 {
                if axis == 1 {
                    offer(Vec3::Y * (limits.lo - at.y));
                    offer(Vec3::Y * (limits.hi - at.y));
                    continue;
                }
                let k = axis / 2;
                for end in [bounds.lo[k], bounds.hi[k]] {
                    let mut d = DVec2::ZERO;
                    d[k] = end - q[k];
                    let mut exit = 0.0_f64;
                    cap.visit(body, q, d, |part| {
                        if let Some(t) = part.occupied_until(at.y) {
                            exit = exit.max(t);
                        }
                    });
                    if exit > 0. {
                        let mut push = Vec3::ZERO;
                        push[axis] = (d[k] * exit) as f32;
                        offer(push);
                    }
                }
            }
        }
        let Some(push) = best else { break };
        let n = push.normalize_or_zero();
        *at += push + n * SWEEP_EPSILON;
        contacts.add(n);
        scratch.prepare(scene, *at, Vec3::ZERO);
    }
}
