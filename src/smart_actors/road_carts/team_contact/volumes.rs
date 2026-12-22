//! The cart meshes use their existing local dimensions. Curved and articulated
//! details have named conservative boxes, distinct from actual cuboids.
//! There is no built-in reserve load, waiting place or port mechanism here.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Extent {
    Cuboid,
    Bound,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope {
    pub part: Part,
    pub frame: Frame,
    pub half: DVec3,
    pub extent: Extent,
}

impl Envelope {
    fn local(parent: Frame, part: Part, center: Xyz, half: Xyz, extent: Extent) -> Self {
        Self {
            part,
            frame: Frame {
                origin: parent.point(center.into()),
                rotation: parent.rotation,
            },
            half: half.into(),
            extent,
        }
    }

    /// Convert one ordered rectangular XZ footprint and its absolute Y limits.
    /// Both windings are valid. Keep corner order stable as the hinge turns.
    pub fn upright(
        part: Part,
        footprint: [Xz; 4],
        y: [f64; 2],
        extent: Extent,
    ) -> Result<Self, SweepFault> {
        let [a, b, c, d] = footprint.map(DVec2::from);
        let x = b - a;
        let z = d - a;
        if !x.is_finite()
            || !z.is_finite()
            || !c.is_finite()
            || y[0] >= y[1]
            || z.length() == 0.
            || x.length() == 0.
            || x.dot(z).abs() > 1e-7 * x.length() * z.length()
            || (c - d - x).length() > 1e-7
        {
            return Err(SweepFault::InvalidBox);
        }
        let right = xyz(x.normalize(), 0.);
        let rot = DMat3::from_cols(right, DVec3::Y, right.cross(DVec3::Y));
        let result = Self {
            part,
            frame: Frame {
                origin: xyz((a + c) * 0.5, (y[0] + y[1]) * 0.5),
                rotation: DQuat::from_mat3(&rot).normalize(),
            },
            half: DVec3::new(x.length(), y[1] - y[0], z.length()) * 0.5,
            extent,
        };
        result.validate()?;
        Ok(result)
    }

    pub fn corners(self) -> [DVec3; 8] {
        std::array::from_fn(|i| {
            self.frame
                .point(self.half * DVec3::new(side(i), side(i / 2), side(i / 4)))
        })
    }

    /// World AABB for querying nearby obstacles, including rolled upper corners.
    pub fn bounds(self) -> [DVec3; 2] {
        let r = self.frame.right().abs() * self.half.x
            + self.frame.up().abs() * self.half.y
            + self.frame.forward().abs() * self.half.z;
        [self.frame.origin - r, self.frame.origin + r]
    }

    pub(super) fn validate(self) -> Result<(), SweepFault> {
        if self.frame.origin.is_finite()
            && self.frame.rotation.is_finite()
            && (self.frame.rotation.length_squared() - 1.).abs() < 1e-8
            && self.half.is_finite()
            && self.half.min_element() > 0.
        {
            Ok(())
        } else {
            Err(SweepFault::InvalidBox)
        }
    }
}

pub(super) fn load(bed: Frame, kinds: &[CartLoadKind]) -> [Option<Envelope>; 4] {
    use CartLoadKind::*;
    let mut out = [None; 4];
    for &kind in kinds {
        match kind {
            GrainSacks => {
                for (i, x) in [-0.38, 0.38].into_iter().enumerate() {
                    out[i] = Some(Envelope::local(
                        bed,
                        Part::Load(kind, i),
                        [x, 1.21, 0.43],
                        [0.3612, 0.441, 0.3234],
                        Extent::Bound,
                    ));
                }
            }
            WoolBales => {
                out[2] = Some(Envelope::local(
                    bed,
                    Part::Load(kind, 0),
                    [0.45, 1.03, -0.5],
                    [0.36, 0.24, 0.275],
                    Extent::Cuboid,
                ))
            }
            ClothBolts => {
                out[3] = Some(Envelope::local(
                    bed,
                    Part::Load(kind, 0),
                    [-0.43, 1.01, -0.5],
                    [0.45, 0.22, 0.22],
                    Extent::Bound,
                ))
            }
        }
    }
    out
}

fn segment(part: Part, a: DVec3, b: DVec3, up: DVec3, r: f64) -> Envelope {
    // All endpoints are fixed distinct anchors in the horse frame.
    let rotation = track::look(b - a, up).expect("shaft has a horizontal component");
    Envelope {
        part,
        frame: Frame {
            origin: (a + b) * 0.5,
            rotation,
        },
        half: DVec3::new(r, r, a.distance(b) * 0.5 + r),
        extent: Extent::Bound,
    }
}

impl<S> TeamPose<S> {
    /// Stable order across frames, independent of cargo. Keep the parent
    /// pivot as well as the centre to retain the arc of an outside corner.
    fn parts(&self, mut emit: impl FnMut(Envelope, DVec3)) {
        use Extent::*;
        use Part::*;
        let b = self.bed;
        let h = self.horse;
        let d = self.dimensions;
        emit(
            Envelope::local(b, Bed, [0., 0.68, 0.], [1., 0.11, 1.55], Cuboid),
            b.origin,
        );
        for i in 0..2 {
            emit(
                Envelope::local(
                    b,
                    Rail(i),
                    [side(i) * 1.02, 1.02, 0.],
                    [0.06, 0.31, 1.50],
                    Cuboid,
                ),
                b.origin,
            );
            emit(
                Envelope::local(
                    b,
                    Axle(i),
                    [0., d.radius_m, side(i) * d.half_base_m],
                    [d.half_track_m, 0.06, 0.06],
                    Cuboid,
                ),
                b.origin,
            );
            let [a, z] = self.shafts[i];
            emit(segment(Shaft(i), a, z, h.up(), 0.053), h.origin);
            // Leather cheek strap and the short belly tie.
            emit(
                Envelope::local(
                    h,
                    Trace(i),
                    [side(i) * 0.44, 1.15, -0.29],
                    [0.18, 0.205, 0.50],
                    Bound,
                ),
                h.origin,
            );
        }
        for i in 0..4 {
            let at = [
                side(i) * d.half_track_m,
                d.radius_m,
                -fore(i) * d.half_base_m,
            ];
            emit(
                Envelope::local(b, Tyre(i), at, [0.05, d.radius_m, d.radius_m], Bound),
                b.origin,
            );
            emit(
                Envelope::local(b, Hub(i), at, [0.132, 0.096, 0.096], Bound),
                b.origin,
            );
            let [upper, lower, hoof] = self.legs[i].joints;
            let (a, c) = horse::lengths(i);
            emit(
                Envelope::local(
                    upper,
                    Upper(i),
                    [0., (0.123 - a) * 0.5, 0.],
                    [0.18, (a + 0.211) * 0.5, 0.30],
                    Bound,
                ),
                upper.origin,
            );
            emit(
                Envelope::local(
                    lower,
                    Lower(i),
                    [0., (-0.006 - c) * 0.5, 0.],
                    [0.08, (c + 0.102) * 0.5, 0.085],
                    Bound,
                ),
                lower.origin,
            );
            emit(
                Envelope::local(hoof, Hoof(i), [0., 0.11, 0.005], [0.10, 0.11, 0.14], Bound),
                hoof.origin,
            );
        }
        emit(
            Envelope {
                part: Drawbar,
                frame: self.bar,
                half: DVec3::new(0.07, 0.06, self.pin.distance(self.tree) * 0.5),
                extent: Cuboid,
            },
            self.bar.origin,
        );
        emit(
            Envelope::local(h, Tree, [0., 0.76, 1.34], [0.61, 0.056, 0.056], Bound),
            h.origin,
        );

        let gait = self.gait;
        let beat = gait.phase * TAU;
        let idle = 1. - gait.walk;
        let rise = 0.017 * (beat * 2.).sin() * gait.walk;
        let nod = -0.046 * gait.walk * (1. + (beat * 2.).cos())
            - idle * (0.13 + 0.032 * (gait.clock_s * 1.35).sin());
        let swish = 0.114 * beat.sin() * gait.walk + 0.12 * (gait.clock_s * 1.21).sin() * idle;
        emit(
            Envelope::local(h, Horse, [0., 1.4 + rise, -0.12], [0.46, 0.76, 1.16], Bound),
            h.origin,
        );
        let poll = Frame {
            origin: h.point(DVec3::new(0., 1.86 + rise, -1.02)),
            rotation: h.rotation * DQuat::from_rotation_x(nod),
        };
        emit(
            Envelope::local(poll, Head, [0., -0.155, -0.20], [0.24, 0.475, 0.39], Bound),
            poll.origin,
        );
        let dock = Frame {
            origin: h.point(DVec3::new(0., 1.46 + rise, 0.86)),
            rotation: h.rotation * DQuat::from_rotation_z(swish),
        };
        emit(
            Envelope::local(dock, Tail, [0., -0.59, 0.12], [0.12, 0.61, 0.23], Bound),
            dock.origin,
        );
    }

    /// Present geometry only. People and independent reserve loads come
    /// from the host, never from the manifest or these wheel dimensions.
    pub fn visit_volumes(&self, mut emit: impl FnMut(Envelope)) {
        self.parts(|e, _| emit(e));
        for &piece in self.load_bounds.iter().flatten() {
            emit(piece);
        }
    }

    /// Visit every matched component once. At a load transition take the
    /// union of both loads over the step and mark uncertain presence as
    /// conservative. Split the call at the event for a sharper answer.
    pub fn visit_motion(&self, previous: &Self, mut emit: impl FnMut(Motion)) {
        const RIG_PARTS: usize = 1 + 2 * 4 + 4 * 5 + 5;
        let mut old = [None; RIG_PARTS];
        let mut next = 0;
        previous.parts(|e, p| {
            old[next] = Some((e, p));
            next += 1;
        });
        next = 0;
        self.parts(|e, p| {
            let (a, pivot) = old[next].expect("fixed rig order");
            debug_assert_eq!(a.part, e.part);
            emit(Motion::between(a, e).about([pivot, p]));
            next += 1;
        });
        for i in 0..4 {
            let carry = |mut e: Envelope, from: Frame, to: Frame| {
                let local = e.frame.relative_to(from);
                e.frame.origin = to.point(local.origin);
                e.frame.rotation = to.rotation * local.rotation;
                e.extent = Extent::Bound;
                e
            };
            let (a, b) = match (previous.load_bounds[i], self.load_bounds[i]) {
                (Some(a), Some(b)) => (a, b),
                (Some(a), None) => (a, carry(a, previous.bed, self.bed)),
                (None, Some(b)) => (carry(b, self.bed, previous.bed), b),
                (None, None) => continue,
            };
            emit(Motion::between(a, b).about([previous.bed.origin, self.bed.origin]));
        }
    }
}
