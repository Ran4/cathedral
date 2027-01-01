//! How the horse in the shafts moves. All the measures are in metres from the road, facing -Z.
//! `scripts/animals` models it with its harness (`gait.py` there does the same as this, to look at
//! before the game has it).
use super::super::animals::{
    BODY, EARS, HEAD, JAW, JOINTS, NECK, Pose, Rest, SWITCH, TAIL, leg, now_and_then,
};
use super::team::STRIDE;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Where the bar from the wagon ends, between the shafts.
pub(super) const HITCH: Vec3 = Vec3::new(0., 0.76, 1.34);

/// The horse in the frame of the shafts, this far through a stride.
pub(super) fn pose(rest: &Rest, phase: f32, walk: f32, clock: f32) -> [Transform; JOINTS] {
    let mut pose = Pose::at_rest(rest);
    let beat = phase * TAU;
    let idle = 1.0 - walk;
    let rise = 0.014 * (beat * 2.).sin() * walk;
    pose.joints[BODY].translation.y += rise;

    // It nods at every step of a fore leg. At a stand it lets the head sink, and chews.
    let nod = 0.050 * (beat * 2. + 0.6).cos() * walk;
    let sunk = idle * (0.15 + 0.035 * (clock * 0.47).sin());
    let chew = idle * (0.5 + 0.5 * (clock * 5.7).sin());
    pose.turn(NECK, BODY, Quat::from_rotation_x(nod - sunk));
    pose.turn(HEAD, NECK, Quat::from_rotation_x(0.35 * sunk - 0.55 * nod));
    pose.turn(JAW, HEAD, Quat::from_rotation_x(-chew * 0.05));
    for (side, ear) in EARS.into_iter().enumerate() {
        let out = [-1., 1.][side];
        let listens = now_and_then(clock * [0.13, 0.17][side] + 0.4 * side as f32, 0.22);
        pose.turn(ear, HEAD, Quat::from_rotation_y(-out * 0.9 * listens));
    }
    // Flies: a swish now and then, the end of the tail after the root.
    let swish = |clock: f32| now_and_then(clock * 0.19, 0.45) * (clock * 4.2).sin();
    let sway = 0.07 * beat.sin() * walk + 0.20 * swish(clock) * idle;
    let after = 0.10 * (beat - 0.9).sin() * walk + 0.32 * swish(clock - 0.25) * idle;
    pose.turn(TAIL, BODY, Quat::from_rotation_z(sway));
    pose.turn(SWITCH, TAIL, Quat::from_rotation_z(after));

    for which in 0..4 {
        for (part, at) in step(rest, which, phase, walk, rise).into_iter().enumerate() {
            pose.joints[leg(which, part)] = at;
        }
    }
    pose.joints
}

/// Where the joint between two bones of these lengths goes. A knee folds forwards, a hock back.
fn bend(top: Vec3, foot: Vec3, a: f32, b: f32, back: bool) -> Vec3 {
    let span = foot - top;
    let long = span.length().min((a + b) * 0.9995);
    let axis = span.normalize();
    let along = (a * a - b * b + long * long) / (2. * long);
    let out = (a * a - along * along).max(0.).sqrt();
    top + axis * along + Vec3::X.cross(axis) * (if back { -out } else { out })
}

/// One leg: the upper part, the lower, the hoof and the cannon.
///
/// Four beats, left hind → left fore → right hind → right fore. While bearing weight the hoof
/// travels back one metre per metre the horse travels forward, and the rest of the leg follows from
/// there. Only the return arc comes off the pavement.
fn step(rest: &Rest, which: usize, phase: f32, walk: f32, rise: f32) -> [Transform; 4] {
    const DUTY: f32 = 0.64;
    let rear = which >= 2;
    let [top, mid, sole, low] = std::array::from_fn(|part| rest.joints[leg(which, part)]);
    let fetlock_at_rest = rest.fetlocks[usize::from(rear)].with_x(sole.x);
    let p = (phase + [0.75, 0.25, 0., 0.5][which]).fract();
    let t = ((p - DUTY) / (1. - DUTY)).max(0.);
    let stride = if p < DUTY {
        p - DUTY * 0.5
    } else {
        DUTY * (0.5 - t * t * (3. - 2. * t))
    };
    let sweep = STRIDE * stride * walk;
    let up = (PI * t).sin().powi(2) * walk;
    // The foot tips over its toe as it leaves the ground, and reaches out flat for the next step.
    let rolls = (PI * (t / 0.70).min(1.)).sin().powi(2);
    let reaches = (PI * ((t - 0.70) / 0.30).max(0.)).sin();
    let over = walk * (1.05 * rolls - 0.14 * reaches);
    let tip = Quat::from_rotation_x(-over);
    // A hind foot reaches further in under the belly than it is left behind.
    let ground = sole + Vec3::Z * (sweep - if rear { 0.16 * walk } else { 0. });
    // It rolls over the toe, which stays on the street until all of it is off.
    let high = up * if rear { 0.115 } else { 0.135 };
    let hoof = ground + Vec3::Y * high.max(0.115 * over.max(0.).sin());
    // Under the load the fetlock sinks a little.
    let load = if p < DUTY {
        (PI * p / DUTY).sin() * walk
    } else {
        0.
    };
    let sinks = Vec3::new(0., -0.016, 0.008) * load;
    let pastern = fetlock_at_rest - sole;
    let fetlock = hoof + tip * pastern + sinks;
    // The hips go a little with the thigh.
    let top_now = top + Vec3::new(0., rise, if rear { 0.20 * sweep } else { 0. });
    let (thigh, shank, cannon) = (
        top.distance(mid),
        mid.distance(low),
        low.distance(fetlock_at_rest),
    );

    let bones = if rear {
        // The thigh swings about the hip by a part of what the foot goes, and the stifle folds as
        // the foot is lifted. The hock does the rest.
        let swing = Quat::from_rotation_x(0.30 * up - 0.85 * sweep);
        let mut stifle = top_now + swing * (mid - top);
        let reach = (shank + cannon) * 0.992;
        if stifle.distance(fetlock) > reach {
            // The foot is further off than the leg is long from there, so the thigh follows it.
            stifle = bend(top_now, fetlock, thigh, reach, false);
        }
        let hock = bend(stifle, fetlock, shank, cannon, true);
        [(top_now, stifle), (stifle, hock), (hock, fetlock)]
    } else {
        // The elbow lies as it does at rest on the line from the foot to the top of the blade, and
        // the blade glides on the ribs.
        let flat = ground + pastern + sinks;
        let line = Quat::from_rotation_x(turn(top - fetlock_at_rest, top_now - flat));
        let elbow = flat + line * (mid - fetlock_at_rest) + Vec3::Y * 0.020 * up;
        let knee = bend(elbow, fetlock, shank, cannon, false);
        let blade = elbow - (elbow - top_now).normalize() * thigh;
        [(blade, elbow), (elbow, knee), (knee, fetlock)]
    };
    let at_rest = [(top, mid), (mid, low), (low, fetlock_at_rest)];
    let [upper, lower, cannon] = std::array::from_fn(|k| {
        let ((from, to), (from_rest, to_rest)) = (bones[k], at_rest[k]);
        Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_x(turn(to_rest - from_rest, to - from)))
    });
    [
        upper,
        lower,
        Transform::from_translation(hoof).with_rotation(tip),
        cannon,
    ]
}

/// How far about X one direction has to turn to become another.
fn turn(from: Vec3, to: Vec3) -> f32 {
    (from.y * to.z - from.z * to.y).atan2(from.y * to.y + from.z * to.z)
}

#[cfg(test)]
mod tests {
    use super::super::super::animals::{Animal, Kind};
    use super::*;

    /// A hind leg that does not reach its foot throws the thigh back all at once.
    #[test]
    fn the_legs_swing_evenly_through_a_stride() {
        const STEPS: i32 = 200;
        let horse = Animal::new(
            Kind::Horse,
            &mut default(),
            &mut default(),
            &mut default(),
            None,
        );
        let at = |i: i32| pose(&horse.rest, i as f32 / STEPS as f32, 1.0, 0.0);
        for i in 0..STEPS {
            let (before, now) = (at(i), at(i + 1));
            for (which, part) in (0..4).flat_map(|which| [0, 1, 3].map(|part| (which, part))) {
                let joint = leg(which, part);
                let turned = before[joint].rotation.angle_between(now[joint].rotation);
                // Degrees for each hundredth of a stride.
                let pace = turned.to_degrees() * STEPS as f32 / 100.0;
                assert!(pace < 8.0, "leg {which} part {part} turns {pace} at {i}");
            }
        }
    }
}
