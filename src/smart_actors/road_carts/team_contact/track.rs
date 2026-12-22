//! Horizontal history and a single rigid transform per chassis.
use super::*;

pub(super) struct Run<'a, S, L, C> {
    pub input: &'a TeamInput<'a, S, L>,
    pub source: &'a C,
    pub scratch: &'a mut Scratch,
    pub last: Knot<S, L>,
}

impl<S: Copy, L: Copy> Knot<S, L> {
    pub(super) fn fault(self, part: Part, reason: Reason) -> TeamFault<S, L> {
        TeamFault {
            reason,
            part,
            s_m: self.s_m,
            xz: self.xz,
            support: Some(self.support),
            link: self.incoming,
            triangle: None,
            edge: None,
            expected_y: None,
            actual_y: None,
        }
    }
}

pub(super) fn four<T, E>(mut f: impl FnMut(usize) -> Result<T, E>) -> Result<[T; 4], E> {
    Ok([f(0)?, f(1)?, f(2)?, f(3)?])
}

fn validate<S: Copy + Eq, L: Copy + Eq>(
    input: &TeamInput<'_, S, L>,
) -> Result<Knot<S, L>, TeamFault<S, L>> {
    let Some(&last) = input.trail.last() else {
        return Err(TeamFault {
            reason: Reason::ShortTrail,
            part: Part::Trail,
            s_m: 0.,
            xz: [f64::NAN; 2],
            support: None,
            link: None,
            triangle: None,
            edge: None,
            expected_y: None,
            actual_y: None,
        });
    };
    let d = input.dimensions;
    if ![
        d.wagon_m,
        d.horse_m,
        d.half_base_m,
        d.half_track_m,
        d.horse_half_m,
        d.stride_m,
    ]
    .into_iter()
    .all(|v| v.is_finite() && v > 0.)
        || !d.radius_m.is_finite()
        || d.radius_m <= 0.016
        || d.wagon_m <= d.half_base_m
        || d.horse_m <= d.horse_half_m
        || !input.dt_s.is_finite()
        || input.dt_s < 0.
        || !input.gait.clock_s.is_finite()
        || !(0. ..=1.).contains(&input.gait.walk)
        || !(0. ..1.).contains(&input.gait.phase)
        || !input.initial_roll.into_iter().all(f64::is_finite)
    {
        return Err(last.fault(Part::Trail, Reason::InvalidInput));
    }

    let mut before: Option<Knot<S, L>> = None;
    for &k in input.trail {
        if !DVec2::from(k.xz).is_finite() || !k.s_m.is_finite() {
            return Err(k.fault(Part::Trail, Reason::InvalidTrail));
        }
        if let Some(a) = before {
            let ds = k.s_m - a.s_m;
            let len = DVec2::from(k.xz).distance(a.xz.into());
            if !len.is_finite()
                || len == 0.
                || ds <= 0.
                || (len - ds).abs() > 1e-8 * len.max(1.)
                || (k.support != a.support) != k.incoming.is_some()
            {
                return Err(k.fault(Part::Trail, Reason::InvalidTrail));
            }
        }
        before = Some(k);
    }

    let mismatch = last.fault(Part::Trail, Reason::HistoryMismatch);
    match (input.origin, input.previous) {
        (Origin::Follow, None) | (Origin::Entry, Some(_)) => return Err(mismatch),
        (_, Some(p)) => {
            let step = DVec2::from(last.xz).distance(p.leader_xz.into());
            let ds = last.s_m - p.s_m;
            if p.dimensions != d
                || ds < 0.
                || step > ds + 1e-7
                || (ds == 0. && (step != 0. || p.support != last.support))
                || (ds > 0. && (input.origin == Origin::Restored || input.dt_s == 0.))
                || (input.origin == Origin::Restored
                    && (p.gait != input.gait || volumes::load(p.bed, input.load) != p.load_bounds))
            {
                return Err(mismatch);
            }
        }
        _ => {}
    }
    Ok(last)
}

impl<S: Copy + Eq, L: Copy + Eq, C: Contacts<S, L>> Run<'_, S, L, C> {
    pub fn behind(&self, distance: f64) -> Result<Knot<S, L>, TeamFault<S, L>> {
        let s = self.last.s_m - distance;
        let trail = self.input.trail;
        let end = trail.partition_point(|k| k.s_m <= s);
        if end == 0 {
            let mut fault = trail[0].fault(Part::Trail, Reason::ShortTrail);
            fault.s_m = s;
            return Err(fault);
        }
        let a = trail[end - 1];
        if s == a.s_m || end == trail.len() {
            return Ok(a);
        }
        let b = trail[end];
        let t = (s - a.s_m) / (b.s_m - a.s_m);
        Ok(Knot {
            s_m: s,
            xz: DVec2::from(a.xz).lerp(b.xz.into(), t).to_array(),
            support: a.support,
            incoming: None,
        })
    }

    /// Keep the host's midpoint and yaw, even where an axle cuts a corner.
    /// The four sampled heights are projected onto the constant, fore and
    /// lateral modes. The omitted diagonal mode remains a signed residual
    /// at each corner, rather than twisting a straight axle.
    fn fit(&mut self, horse: bool) -> Result<Frame, TeamFault<S, L>> {
        let d = self.input.dimensions;
        let (distance, reach, half, width, part) = if horse {
            (d.horse_m, d.horse_half_m, 0.574, 0.209, Part::Horse)
        } else {
            (
                d.wagon_m,
                d.half_base_m,
                d.half_base_m,
                d.half_track_m,
                Part::Bed,
            )
        };
        let a = self.behind(distance - reach)?;
        let b = self.behind(distance + reach)?;
        let front = DVec2::from(a.xz);
        let back = DVec2::from(b.xz);
        let center = (front + back) * 0.5;
        let chord = front - back;
        if chord.length() <= 32. * f64::EPSILON * (1. + front.length() + back.length()) {
            return Err(a.fault(part, Reason::FoldedTrail));
        }
        let Some(t) = chord.try_normalize() else {
            return Err(a.fault(part, Reason::FoldedTrail));
        };
        let f0 = xyz(t, 0.);
        let r0 = xyz(t.perp(), 0.);
        let mut f = f0;
        let mut r = r0;
        let mut height = 0.;
        let mut converged = false;
        // The small projection change in XZ must be measured on the real
        // triangles too. No pitch-only fallback on a discontinuity.
        for _ in 0..8 {
            self.scratch.stats.fit_rounds += 1;
            let h = four(|i| {
                let along = fore(i) * half - if horse { 0.005 } else { 0. };
                let p = center + xz(f) * along + xz(r) * (side(i) * width);
                let anchor = self.behind(distance - along)?;
                let previous = self
                    .input
                    .previous
                    .filter(|_| !horse)
                    .map(|prev| prev.wheels[i].contact.anchor);
                let query = Request {
                    part: if horse { part } else { Part::Tyre(i) },
                    anchor,
                    xz: p.to_array(),
                    previous,
                };
                self.sample(query).map(|point| point.hit.xyz[1])
            })?;
            let fy = ((h[0] - h[2]) + (h[1] - h[3])) / (4. * half);
            let ry = ((h[1] - h[0]) + (h[3] - h[2])) / (4. * width);
            let tilt = fy * fy + ry * ry;
            if !tilt.is_finite() || tilt >= 1. {
                return Err(a.fault(part, Reason::UnsupportedTilt));
            }
            // Orthogonal unit axes with exactly the original forward XZ
            // bearing. The transverse axis can have a longitudinal component.
            let flat = (1. - fy * fy).sqrt();
            let skew = -fy * ry / flat;
            let next_f = f0 * flat + DVec3::Y * fy;
            let next_r =
                r0 * (1. - ry * ry - skew * skew).max(0.).sqrt() + f0 * skew + DVec3::Y * ry;
            height = h.into_iter().sum::<f64>() * 0.25 + if horse { 0.005 * fy } else { 0. };
            let change = (f - next_f).length() * half + (r - next_r).length() * width;
            f = next_f;
            r = next_r;
            if change < 1e-8 {
                converged = true;
                break;
            }
        }
        if !converged || !height.is_finite() {
            return Err(a.fault(part, Reason::UnsupportedTilt));
        }
        Ok(Frame {
            origin: xyz(center, height),
            rotation: DQuat::from_mat3(&DMat3::from_cols(r, r.cross(f), -f)).normalize(),
        })
    }

    fn wheels(&mut self, bed: Frame) -> Result<([Wheel<S>; 4], [f64; 2]), TeamFault<S, L>> {
        let d = self.input.dimensions;
        let previous = self.input.previous;
        let bottom = std::array::from_fn::<_, 4, _>(|i| {
            bed.point(DVec3::new(
                side(i) * d.half_track_m,
                0.,
                -fore(i) * d.half_base_m,
            ))
        });
        let hubs = bottom.map(|p| p + bed.up() * d.radius_m);
        let mut roll = self.input.initial_roll;
        let mut along = [0.; 4];
        let mut lateral = [0.; 4];
        let mut slip = [0.; 4];
        if let Some(p) = previous {
            roll = p.roll;
            if self.last.s_m != p.s_m {
                let Some(direction) = (bed.forward() + p.bed.forward()).try_normalize() else {
                    return Err(self.last.fault(Part::Bed, Reason::FoldedTrail));
                };
                let right = (bed.right() + p.bed.right()).normalize_or_zero();
                for i in 0..4 {
                    let delta = hubs[i] - p.wheels[i].hub;
                    along[i] = delta.dot(direction);
                    lateral[i] = delta.dot(right);
                }
                // Existing two angles. The average is exactly the projection
                // of the middle of the two hubs used by the original rig.
                for i in 0..2 {
                    let travel = (along[i] + along[i + 2]) * 0.5;
                    roll[i] = (roll[i] - travel / d.radius_m) % TAU;
                    slip[i] = along[i] - travel;
                    slip[i + 2] = along[i + 2] - travel;
                }
            }
        }
        let wheels = four(|i| -> Result<Wheel<S>, TeamFault<S, L>> {
            let query = Request {
                part: Part::Tyre(i),
                anchor: self.behind(d.wagon_m - fore(i) * d.half_base_m)?,
                xz: xz(bottom[i]).to_array(),
                previous: previous.map(|p| p.wheels[i].contact.anchor),
            };
            let contact = self.tyre(query, bed, hubs[i], roll[i % 2])?;
            Ok(Wheel {
                hub: hubs[i],
                contact,
                residual_m: bottom[i].y - contact.anchor.xyz[1],
                rolled_m: along[i],
                sideways_m: lateral[i],
                slip_m: slip[i],
            })
        })?;
        Ok((wheels, roll))
    }
}

pub(super) fn solve<S: Copy + Eq, L: Copy + Eq>(
    input: &TeamInput<'_, S, L>,
    source: &impl Contacts<S, L>,
    scratch: &mut Scratch,
) -> Result<TeamPose<S>, TeamFault<S, L>> {
    let last = validate(input)?;
    let mut run = Run {
        input,
        source,
        scratch,
        last,
    };
    let bed = run.fit(false)?;
    let horse = run.fit(true)?;
    if let Some(p) = input.previous
        && p.s_m == last.s_m
        && (p.bed.origin.distance(bed.origin) > 1e-7
            || p.horse.origin.distance(horse.origin) > 1e-7
            || p.bed.rotation.dot(bed.rotation).abs() < 1. - 1e-12
            || p.horse.rotation.dot(horse.rotation).abs() < 1. - 1e-12)
    {
        return Err(last.fault(Part::Trail, Reason::HistoryMismatch));
    }
    let (wheels, roll) = run.wheels(bed)?;
    let axles = std::array::from_fn(|i| Axis {
        left: wheels[2 * i].hub,
        right: wheels[2 * i + 1].hub,
    });
    let legs = four(|i| run.leg(i, horse))?;
    let pin = bed.point(DVec3::new(0., 0.68, -1.34));
    let tree = horse.point(DVec3::new(0., 0.76, 1.34));
    let rotation = look(tree - pin, bed.up())
        .ok_or_else(|| last.fault(Part::Drawbar, Reason::DegenerateHitch))?;
    let bar = Frame {
        origin: (tree + pin) * 0.5,
        rotation,
    };
    let shafts = [-1., 1.].map(|s| {
        [
            tree + horse.right() * (s * 0.61),
            horse.point(DVec3::new(s * 0.475, 1.13, -0.63)),
        ]
    });
    let rear_corners = [-1., 1.].map(|x| bed.point(DVec3::new(x, 0.79, 1.55)));
    Ok(TeamPose {
        origin: input.origin,
        leader_xz: last.xz,
        s_m: last.s_m,
        support: last.support,
        bed,
        horse,
        axles,
        wheels,
        roll,
        legs,
        pin,
        tree,
        shafts,
        bar,
        rear_corners,
        load_bounds: volumes::load(bed, input.load),
        gait: input.gait,
        metrics: run.scratch.stats,
        dimensions: input.dimensions,
    })
}

pub(super) fn look(direction: DVec3, up: DVec3) -> Option<DQuat> {
    let forward = direction.try_normalize()?;
    let right = forward.cross(up).try_normalize()?;
    Some(DQuat::from_mat3(&DMat3::from_cols(right, right.cross(forward), -forward)).normalize())
}
