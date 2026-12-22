//! Detached v8 investigation. A caller supplies each proposed history,
//! initial phase and roll, and a sequence of actual further XZ samples.
//! There is no reconstruction from yaw, choice among candidates, loader,
//! route mutation, or return path from an observation to an accepted pose.
use super::*;

/// A full local inventory for one interval. The host is responsible for
/// coverage, stable ids and any appearance/disappearance substeps. Pass
/// unknown coverage as false, even if the known part includes obstacles.
pub struct Scene<'a> {
    pub complete: bool,
    pub obstacles: &'a [Obstacle],
    /// Leader and actual companions, including their separate adjustments.
    pub people: &'a [Obstacle],
}

pub struct Step<'a, S, L> {
    pub elapsed_s: f64,
    pub trail: &'a [Knot<S, L>],
    pub gait: Gait,
    pub load: &'a [CartLoadKind],
    pub scene: Scene<'a>,
    /// Maximum unmodelled travel of a point between the two displayed
    /// poses. Use zero only for the specified interpolated motion.
    pub deviation_m: f64,
}

pub struct Candidate<'a, S, L> {
    pub dimensions: Dimensions,
    pub initial_roll: [f64; 2],
    /// First station with external evidence, e.g. the saved leader. None
    /// means no verified suffix. No portion is silently promoted.
    pub known_from_m: Option<f64>,
    pub steps: &'a [Step<'a, S, L>],
}

/// Only the geometric suffix needed by the two frames. Neither distance
/// proves recovered phases, previous footholds, identity or authorisation.
#[derive(Clone, Copy, Debug)]
pub struct MissingHistory {
    pub known_from_m: Option<f64>,
    pub initial_horse_m: f64,
    pub initial_bed_m: f64,
    pub remaining_horse_m: f64,
    pub remaining_bed_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Observation {
    pub elapsed_s: f64,
    pub leader_xz: Xz,
    pub hubs: [DVec3; 4],
    pub soles: [DVec3; 4],
    pub rear_corners: [DVec3; 2],
    pub wheel_gaps_m: [f64; 4],
    pub hoof_gaps_m: [f64; 4],
    pub roll: [f64; 2],
    pub root_shift_m: [f64; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub step: usize,
    pub elapsed_s: f64,
    pub encounter: Encounter,
}

#[derive(Debug)]
pub struct Report<S, L> {
    /// Always present. A free candidate cannot establish missing history.
    pub missing: MissingHistory,
    pub poses: usize,
    pub pairs: usize,
    pub comparisons: usize,
    pub contact_fault: Option<TeamFault<S, L>>,
    pub sweep_fault: Option<SweepFault>,
    pub first_incomplete: Option<usize>,
    pub worst: Option<Witness>,
}

impl<S, L> Report<S, L> {
    /// Preserve a known possible obstacle even after an unrelated fault.
    /// No complete clearance answer for missing coverage or a broken trace.
    pub fn clearance(&self) -> Option<Clearance> {
        let c = self
            .worst
            .map_or(Clearance::Clear, |w| w.encounter.clearance);
        if c == Clearance::Clear && (self.poses == 0 || self.first_incomplete.is_some()) {
            None
        } else {
            Some(c)
        }
    }

    fn check(&mut self, step: usize, start: f64, dt: f64, part: Motion, target: Obstacle) {
        self.pairs += 1;
        match sweep(part, target) {
            Ok(encounter) => {
                self.comparisons += encounter.samples;
                if self.worst.is_none_or(|old| {
                    let before = old.encounter;
                    encounter.clearance > before.clearance
                        || (encounter.clearance == before.clearance
                            && encounter.gap_m < before.gap_m)
                }) {
                    self.worst = Some(Witness {
                        step,
                        elapsed_s: start + dt * encounter.at,
                        encounter,
                    });
                }
            }
            Err(fault) => {
                self.first_incomplete.get_or_insert(step);
                self.sweep_fault.get_or_insert(fault);
            }
        }
    }
}

// A cold first frame is one instant. Do not invent a sweep from a
// different world or bring yesterday's phase into today's gate.
fn at_step(mut o: Obstacle, step: usize) -> Obstacle {
    if step == 0 {
        o.motion = Motion::fixed(o.motion.to);
    }
    o
}

// A visible carter may already be in the path of a leaf even when no
// valid team pose is available. Preserve that independent witness with
// the person's own part id. It cannot establish the cart's position.
fn people<S, L>(report: &mut Report<S, L>, step: usize, start: f64, dt: f64, scene: &Scene<'_>) {
    if !scene.complete {
        report.first_incomplete.get_or_insert(step);
    }
    for (i, &person) in scene.people.iter().enumerate() {
        for &target in scene.obstacles.iter().chain(&scene.people[..i]) {
            report.check(
                step,
                start,
                dt,
                at_step(person, step).motion,
                at_step(target, step),
            );
        }
    }
}

fn scene<S, L>(
    report: &mut Report<S, L>,
    step: usize,
    start: f64,
    frame: &Step<'_, S, L>,
    previous: Option<&TeamPose<S>>,
    now: &TeamPose<S>,
) {
    let dt = frame.elapsed_s - start;
    let scene = &frame.scene;
    let mut visit = |mut motion: Motion| {
        if previous.is_some() {
            motion.deviation_m += frame.deviation_m;
        }
        for &target in scene.obstacles.iter().chain(scene.people) {
            report.check(step, start, dt, motion, at_step(target, step));
        }
    };
    if let Some(old) = previous {
        now.visit_motion(old, visit);
    } else {
        now.visit_volumes(|e| visit(Motion::fixed(e)));
    }
}

/// A candidate is a single explicit history extended with the *same*
/// evidence for each comparison. Retain the previous tail while extending
/// it. A changed past, missing span or bad clock invalidates this trial.
pub fn inspect<S: Copy + Eq, L: Copy + Eq>(
    candidate: &Candidate<'_, S, L>,
    contacts: &impl Contacts<S, L>,
    scratch: &mut Scratch,
    mut observe: impl FnMut(Observation),
) -> Report<S, L> {
    let d = candidate.dimensions;
    let need = |s: Option<f64>| {
        let known = match (candidate.known_from_m, s) {
            (Some(start), Some(end)) if start.is_finite() => (end - start).max(0.),
            _ => 0.,
        };
        [
            (d.horse_m + d.horse_half_m - known).max(0.),
            (d.wagon_m + d.half_base_m - known).max(0.),
        ]
    };
    let [horse, bed] = need(
        candidate
            .steps
            .first()
            .and_then(|f| f.trail.last())
            .map(|k| k.s_m),
    );
    let mut report = Report {
        missing: MissingHistory {
            known_from_m: candidate.known_from_m,
            initial_horse_m: horse,
            initial_bed_m: bed,
            remaining_horse_m: horse,
            remaining_bed_m: bed,
        },
        poses: 0,
        pairs: 0,
        comparisons: 0,
        contact_fault: None,
        sweep_fault: None,
        first_incomplete: None,
        worst: None,
    };
    let mut previous = None;
    let mut start = 0.;
    for (i, frame) in candidate.steps.iter().enumerate() {
        if i == 0 {
            start = frame.elapsed_s;
        }
        let dt = frame.elapsed_s - start;
        if !frame.elapsed_s.is_finite()
            || (i > 0 && dt <= 0.)
            || !frame.deviation_m.is_finite()
            || frame.deviation_m < 0.
            || candidate.known_from_m.is_some_and(|s| !s.is_finite())
        {
            report.first_incomplete.get_or_insert(i);
            report.sweep_fault = Some(SweepFault::InvalidMotion);
            break;
        }
        people(&mut report, i, start, dt, &frame.scene);
        let input = TeamInput {
            trail: frame.trail,
            origin: if i == 0 {
                Origin::Restored
            } else {
                Origin::Follow
            },
            previous: previous.as_ref(),
            initial_roll: candidate.initial_roll,
            gait: frame.gait,
            dimensions: d,
            dt_s: dt,
            load: frame.load,
        };
        let now = match pose(&input, contacts, scratch) {
            Ok(p) => p,
            Err(fault) => {
                report.first_incomplete.get_or_insert(i);
                report.contact_fault = Some(fault);
                break;
            }
        };
        if i > 0 && !continues(candidate.steps[i - 1].trail, frame.trail) {
            report.first_incomplete.get_or_insert(i);
            report.contact_fault = frame
                .trail
                .last()
                .map(|k| k.fault(Part::Trail, Reason::HistoryMismatch));
            break;
        }
        scene(&mut report, i, start, frame, previous.as_ref(), &now);
        observe(Observation {
            elapsed_s: frame.elapsed_s,
            leader_xz: now.leader_xz,
            hubs: now.wheels.map(|w| w.hub),
            soles: now.legs.map(|l| l.joints[2].origin),
            rear_corners: now.rear_corners,
            wheel_gaps_m: now.wheels.map(|w| w.contact.gap_m),
            hoof_gaps_m: now.legs.map(|l| l.contact.gap_m),
            roll: now.roll,
            root_shift_m: now.legs.map(|l| l.root_shift_m),
        });
        report.poses += 1;
        let [horse, bed] = need(Some(now.s_m));
        report.missing.remaining_horse_m = horse;
        report.missing.remaining_bed_m = bed;
        start = frame.elapsed_s;
        previous = Some(now);
    }
    report
}

fn continues<S: Eq, L: Eq>(before: &[Knot<S, L>], now: &[Knot<S, L>]) -> bool {
    let Some(first) = now.first() else {
        return false;
    };
    let tail = &before[before.partition_point(|k| k.s_m < first.s_m)..];
    !tail.is_empty()
        && tail.len() <= now.len()
        && tail.iter().zip(now).all(|(a, b)| {
            a.s_m == b.s_m && a.xz == b.xz && a.support == b.support && a.incoming == b.incoming
        })
}
