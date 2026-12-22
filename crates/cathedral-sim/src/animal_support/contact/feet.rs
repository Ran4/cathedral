use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Footing<S> {
    /// Local XZ on the same ground support as the body.
    Same(Xz),
    /// The other side of a checked crossing, e.g. a trailing paw.
    Across {
        local: Xz,
        transition: Transition<S>,
    },
    /// Keep a previously accepted stance while the root remains on its
    /// current support. Does not replay a consumed link or grant a new one.
    Retained,
    /// The actual contact point on this prop, already in world space.
    Fixed(Anchor),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lock<S> {
    key: SampleKey,
    id: u32,
    root: Source<S>,
    bearing: Bearing<S>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase<S> {
    Plant,
    Hold(Lock<S>),
    /// Preserve the vertical motion supplied by the existing gait.
    Swing {
        lift_local: f64,
    },
    /// A deliberately unloaded limb, including Bellstand's injured foot.
    Raised {
        lift_local: f64,
    },
}

/// The rig supplies the existing joint limits (including its own bend
/// allowance) and the animated hip or shoulder in local units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub origin: Xyz,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot<S> {
    pub id: u32,
    pub on: Footing<S>,
    pub phase: Phase<S>,
    /// Height at rest before swing and build scale.
    pub joint_y: f64,
    pub sole_y: f64,
    pub reach: Option<Reach>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReachCheck {
    pub id: u32,
    pub distance_local: f64,
    /// Negative if too close or too far. Reported in world metres.
    pub margin_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedFoot<S> {
    pub id: u32,
    pub bearing: Bearing<S>,
    pub joint: WorldPoint,
    pub local_joint: Xyz,
    pub local_normal: Xyz,
    pub sole: WorldPoint,
    pub lift_m: f64,
    /// None during swing or deliberate lift.
    pub lock: Option<Lock<S>>,
    pub reach: Option<ReachCheck>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deviation {
    pub gap_m: f64,
    /// Difference from the intended gap, including deliberate lift.
    pub error_m: f64,
    pub slide_m: f64,
}

fn same_source<S: Eq>(a: Source<S>, b: Source<S>) -> bool {
    match (a, b) {
        (Source::Surface { support: x, .. }, Source::Surface { support: y, .. }) => x == y,
        (Source::Fixed { key: x, kind: a }, Source::Fixed { key: y, kind: b }) => {
            (x.owner, x.part, a) == (y.owner, y.part, b)
        }
        _ => false,
    }
}

impl<S: Copy + Eq> PlacedFoot<S> {
    /// Compare the homologous, post-rig sole point with its own floor
    /// reading. At a slope a different XZ requires a different reading.
    pub fn measure(&self, actual: WorldPoint, floor: Bearing<S>) -> Result<Deviation, Problem> {
        if !actual.valid() || !floor.at.valid() || floor.at.xz != actual.xz {
            return Err(Problem::InvalidValue);
        }
        if !same_source(self.bearing.source, floor.source) {
            return Err(Problem::WrongSupport);
        }
        let [dx, dz] = sub(actual.xz, self.sole.xz);
        let gap_m = actual.world_y - floor.at.world_y;
        Ok(Deviation {
            gap_m,
            error_m: gap_m - (self.sole.world_y - self.bearing.at.world_y),
            slide_m: dx.hypot(dz),
        })
    }
}

impl<S: Copy + Eq> Pose<S> {
    fn site(&self, key: SampleKey, foot: Foot<S>) -> Result<Site<S>, Problem> {
        match (self.root.source, foot.on) {
            (root @ Source::Surface { .. }, Footing::Retained) => {
                if let Phase::Hold(old) = foot.phase
                    && same_source(root, old.root)
                    && let Source::Surface { support, .. } = old.bearing.source
                {
                    return Ok(Site::Ground(Mark {
                        support,
                        xz: old.bearing.at.xz,
                    }));
                }
                Err(Problem::InvalidContact)
            }
            (Source::Surface { support, .. }, Footing::Same(local)) => {
                let xz = self.world([local[0], 0., local[1]])?.xz;
                Ok(Site::Ground(Mark { support, xz }))
            }
            (
                Source::Surface { support, .. },
                Footing::Across {
                    local,
                    transition: t,
                },
            ) => {
                if t.key != key {
                    return Err(Problem::StaleSample);
                }
                let other = if support == t.from {
                    t.to
                } else if support == t.to {
                    t.from
                } else {
                    return Err(Problem::WrongSupport);
                };
                let xz = self.world([local[0], 0., local[1]])?.xz;
                Ok(Site::Ground(Mark { support: other, xz }))
            }
            (Source::Fixed { .. }, Footing::Fixed(a))
                if same_source(
                    self.root.source,
                    Source::Fixed {
                        key: a.key,
                        kind: a.kind,
                    },
                ) =>
            {
                Ok(Site::Fixed(a))
            }
            (Source::Fixed { .. }, _) | (_, Footing::Fixed(_)) => Err(Problem::WrongAnchor),
        }
    }

    pub(super) fn fit(
        &mut self,
        key: SampleKey,
        foot: Foot<S>,
        surface: &impl Surface<S>,
    ) -> Result<PlacedFoot<S>, Fault> {
        let site = self
            .site(key, foot)
            .map_err(|why| Fault::new(key, self.root.at.xz, why))?;
        let err = |why| Fault::new(key, site.xz(), why);
        let lift = match foot.phase {
            Phase::Plant | Phase::Hold(_) => 0.,
            Phase::Swing { lift_local } | Phase::Raised { lift_local } => lift_local,
        };
        if !valid([lift, foot.sole_y, foot.joint_y]) || lift < 0. {
            return Err(err(Problem::InvalidContact));
        }
        let bearing = if let Phase::Hold(old) = foot.phase {
            let prev = old.key;
            if old.id != foot.id
                || prev.model != key.model
                || prev.animal != key.animal
                || prev.load != key.load
                || prev.sequence > key.sequence
            {
                return Err(err(Problem::StaleSample));
            }
            match (site, old.bearing.source) {
                (Site::Ground(m), Source::Surface { support, .. }) if m.support == support => (),
                (Site::Fixed(a), Source::Fixed { key, kind })
                    if a.key == key
                        && a.kind == kind
                        && old.bearing.at == a.at
                        && old.bearing.normal == a.normal =>
                {
                    ()
                }
                _ => return Err(err(Problem::InvalidContact)),
            }
            old.bearing
        } else {
            site.read(surface, &mut self.stats).map_err(err)?
        };
        let raised =
            |y| WorldPoint::new(bearing.at.xz, bearing.at.world_y + (y + lift) * self.scale);
        let joint = raised(foot.joint_y);
        let sole = raised(foot.sole_y);
        if !joint.valid() || !sole.valid() {
            return Err(err(Problem::InvalidContact));
        }
        let local_joint = self.local(joint).map_err(err)?;
        let [x, y, z] = bearing.normal;
        let local_normal = [
            super::super::geometry::dot([x, z], self.axes.x),
            y,
            super::super::geometry::dot([x, z], self.axes.z),
        ];
        let reach = if let Some(r) = foot.reach {
            if !valid(r.origin) || !valid([r.min, r.max]) || r.min < 0. || r.max < r.min {
                return Err(err(Problem::InvalidContact));
            }
            let distance_local = (0..3)
                .map(|i| (local_joint[i] - r.origin[i]).powi(2))
                .sum::<f64>()
                .sqrt();
            let margin_m = (distance_local - r.min).min(r.max - distance_local) * self.scale;
            Some(ReachCheck {
                id: foot.id,
                distance_local,
                margin_m,
            })
        } else {
            None
        };
        let lock = matches!(foot.phase, Phase::Plant | Phase::Hold(_)).then_some(Lock {
            key,
            id: foot.id,
            root: self.root.source,
            bearing,
        });
        Ok(PlacedFoot {
            id: foot.id,
            bearing,
            joint,
            sole,
            local_joint,
            local_normal,
            reach,
            lock,
            lift_m: lift * self.scale,
        })
    }
}
