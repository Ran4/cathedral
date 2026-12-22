//! Same footfall order, duty, rest points and bone lengths as the drawn
//! horse. Keep a weight-bearing sole fixed in the world through a turn.
use super::{track::Run, *};
use std::f64::consts::PI;

const DUTY: f64 = 0.64;
const PHASE: [f64; 4] = [0.75, 0.25, 0., 0.5];

pub(super) fn lengths(i: usize) -> (f64, f64) {
    if i < 2 { (0.59, 0.46) } else { (0.608, 0.483) }
}

#[derive(Clone, Copy)]
struct Beat {
    phase: f64,
    sweep: f64,
    lift: f64,
    remaining: f64,
    planted: bool,
}

impl Beat {
    fn new(gait: Gait, i: usize, stride: f64) -> Self {
        let phase = (gait.phase + PHASE[i]).fract();
        let t = ((phase - DUTY) / (1. - DUTY)).max(0.);
        let smooth = t * t * (3. - 2. * t);
        let step = if phase < DUTY {
            phase - DUTY * 0.5
        } else {
            DUTY * (0.5 - smooth)
        };
        let lift = 0.148 * (PI * t).sin().powi(2) * gait.walk;
        Self {
            phase,
            sweep: stride * step * gait.walk,
            lift,
            remaining: 1. - smooth,
            planted: phase < DUTY || gait.walk == 0.,
        }
    }
}

impl<S: Copy + Eq, L: Copy + Eq, C: Contacts<S, L>> Run<'_, S, L, C> {
    pub fn leg(&mut self, i: usize, horse: Frame) -> Result<Leg<S>, TeamFault<S, L>> {
        let d = self.input.dimensions;
        let gait = self.input.gait;
        let x = side(i) * 0.209;
        let z = if i < 2 { -0.569 } else { 0.579 };
        let beat = Beat::new(gait, i, d.stride_m);
        let foot = |frame: Frame, sweep| frame.point(DVec3::new(x, 0., z + sweep));
        let nominal = foot(horse, beat.sweep);
        let mut at = xz(nominal);
        let mut heading = horse.forward();
        let mut drift = 0.;
        let previous = self.input.previous;
        if let Some(p) = previous {
            let last = p.legs[i];
            let old = Beat::new(p.gait, i, d.stride_m);
            let planted = last.joints[2];
            let same_beat = beat.phase >= old.phase && self.last.s_m - p.s_m < d.stride_m;
            let stopped = self.last.s_m == p.s_m;
            // Blend into the existing walk from a square stand. Once at
            // full stride do not drag the hoof round with the shoulders.
            if same_beat && beat.planted && last.planted {
                if stopped || (gait.walk == 1. && p.gait.walk == 1.) {
                    at = xz(planted.origin);
                    heading = planted.forward();
                }
                drift = xz(planted.origin).distance(at);
            } else if same_beat && !beat.planted && old.remaining > 0. {
                // Release the accumulated turn offset over the swing. A
                // stance-to-swing transition must not teleport a planted toe.
                let weight = beat.remaining / old.remaining;
                at += (xz(planted.origin) - xz(foot(p.horse, old.sweep))) * weight;
                let turn = planted.rotation * p.horse.rotation.conjugate();
                heading = DQuat::IDENTITY.slerp(turn, weight.clamp(0., 1.)) * heading;
            }
        }
        let reference = self.behind(d.horse_m + z + beat.sweep)?;
        let req = Request {
            part: Part::Hoof(i),
            anchor: reference,
            xz: at.to_array(),
            previous: previous.map(|p| p.legs[i].contact.anchor),
        };
        let (sole, contact) = self.sole(req, heading, beat.lift)?;
        let rise = 0.017 * (gait.phase * 2. * TAU).sin() * gait.walk;
        let top = horse.point(DVec3::new(
            x,
            1.185 + rise - 0.22 * beat.sweep * beat.sweep,
            z + 0.48 * beat.sweep,
        ));
        let fetlock = sole.point(DVec3::new(0., 0.164, 0.035));
        let fail = || TeamFault {
            xz: req.xz,
            support: Some(contact.anchor.support),
            triangle: Some(contact.limiting.triangle),
            expected_y: Some(top.y),
            actual_y: Some(fetlock.y),
            ..reference.fault(req.part, Reason::UnreachableFoot)
        };
        let (a, b) = lengths(i);
        let span = fetlock - top;
        let axis = span.try_normalize().ok_or_else(fail)?;
        let length = span.length().clamp((a - b).abs(), a + b);
        let shift = span.length() - length;
        // The upper mesh extends 167 mm above the joint. An attachment
        // shift larger than that can detach the limb. Return a fault,
        // never stretch the bones or slide a stance foot to disguise it.
        if shift.abs() > 0.167 {
            return Err(fail());
        }
        let top = top + axis * shift;
        let reach = (a * a - b * b + length * length) / (2. * length);
        let bend = (a * a - reach * reach).max(0.).sqrt();
        let fold = horse.right().cross(axis).try_normalize().ok_or_else(fail)?;
        let knee = top + axis * reach + fold * (fore(i) * bend);
        let bone = |from: DVec3, to: DVec3| {
            let local = horse.rotation.conjugate() * (to - from).normalize();
            Frame {
                origin: from,
                rotation: horse.rotation * DQuat::from_rotation_arc(DVec3::NEG_Y, local),
            }
        };
        Ok(Leg {
            joints: [bone(top, knee), bone(knee, fetlock), sole],
            contact,
            planted: beat.planted,
            lift_m: beat.lift,
            root_shift_m: shift.abs(),
            drift_m: drift,
        })
    }
}
