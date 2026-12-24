//! The horse in the shafts, and the shafts and the wheels themselves. All the measures are in
//! metres from the road, facing -Z. `scripts/animals` models the horse with its harness, and only
//! its joints move here (`gait.py` there does the same, to look at before the game has it).
use super::super::{
    animals::{BODY, EARS, HEAD, JAW, JOINTS, NECK, Pose, Rest, SWITCH, TAIL, leg, now_and_then},
    dogs::geometry::{Section as S, Surface},
};
use super::team::{RADIUS, STRIDE};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const LEATHER: Vec3 = Vec3::new(0.29, 0.22, 0.17);
const ASH: Vec3 = Vec3::new(0.46, 0.36, 0.25);
const IRON: Vec3 = Vec3::new(0.24, 0.22, 0.20);
pub(super) const HITCH: Vec3 = Vec3::new(0., 0.76, 1.34);

pub(super) struct Forms {
    pub shafts: Handle<Mesh>,
    pub wheel: Handle<Mesh>,
}

impl Forms {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            shafts: meshes.add(shafts().finish()),
            wheel: meshes.add(wheel().finish()),
        }
    }
}

fn rod(s: &mut Surface, a: Vec3, b: Vec3, width: f32, color: Vec3) {
    let dir = (b - a).normalize();
    let u = dir.any_orthonormal_vector();
    let end = |center| S {
        center,
        radii: Vec2::splat(width),
    };
    s.tube(&[end(a), end(b)], u, dir.cross(u), 8, 1, |_| color);
}

/// A closed, elliptical band. The two radii are in the plane of the band
/// and across it, so the same sweep makes a flat strap or an iron tyre.
fn band(s: &mut Surface, centre: Vec3, u: Vec3, v: Vec3, width: f32, depth: f32, color: Vec3) {
    ring::<32, 8>(s, centre, u, v, width, depth, color);
}

/// Such a band in as many pieces as it is worth, round it and round its section.
fn ring<const A: u32, const B: u32>(
    s: &mut Surface,
    centre: Vec3,
    u: Vec3,
    v: Vec3,
    width: f32,
    depth: f32,
    color: Vec3,
) {
    let axis = u.cross(v).normalize();
    let base = s.positions.len() as u32;
    for i in 0..A {
        let (y, x) = (TAU * i as f32 / A as f32).sin_cos();
        let outward = (u * (x / u.length_squared()) + v * (y / v.length_squared())).normalize();
        for j in 0..B {
            let (z, r) = (TAU * j as f32 / B as f32).sin_cos();
            let p = centre + u * x + v * y + outward * (r * width) + axis * (z * depth);
            s.vertex(p, outward * (r / width) + axis * (z / depth), color);
        }
    }
    for i in 0..A {
        for j in 0..B {
            let at = |i, j| base + (i % A) * B + j % B;
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            s.indices.extend([a, b, c, b, d, c]);
        }
    }
}

fn wheel() -> Surface {
    let mut s = Surface::default();
    let rim = RADIUS - 0.057;
    band(
        &mut s,
        Vec3::ZERO,
        Vec3::Y * rim,
        Vec3::Z * rim,
        0.041,
        0.05,
        ASH,
    );
    let tyre = RADIUS - 0.016;
    band(
        &mut s,
        Vec3::ZERO,
        Vec3::Y * tyre,
        Vec3::Z * tyre,
        0.016,
        0.05,
        IRON,
    );
    for spoke in 0..12 {
        let (y, z) = (spoke as f32 * TAU / 12.).sin_cos();
        let dir = Vec3::new(0., y, z);
        let timber = if spoke == 0 { ASH * 0.75 } else { ASH * 1.1 };
        rod(&mut s, dir * 0.055, dir * rim, 0.023, timber);
    }
    rod(&mut s, Vec3::NEG_X * 0.113, Vec3::X * 0.113, 0.096, ASH);
    rod(&mut s, Vec3::NEG_X * 0.132, Vec3::X * 0.132, 0.056, IRON);
    s
}

#[test]
fn road_cart_wheel_has_timber_from_hub_to_rim_and_a_matching_rolling_radius() {
    let mesh = wheel();
    let radius = mesh
        .positions
        .iter()
        .map(|p| p[1].hypot(p[2]))
        .fold(0., f32::max);
    assert!((radius - RADIUS).abs() < 0.0001);
    // Count directions with a triangle spanning the gap. A tyre and
    // hub alone can rotate correctly without any visible motion.
    let mut spokes = [false; 12];
    for face in mesh.indices.chunks_exact(3) {
        let points =
            [face[0], face[1], face[2]].map(|i| Vec3::from_array(mesh.positions[i as usize]));
        if points.iter().any(|p| p.length() < 0.12)
            && let Some(p) = points.iter().find(|p| p.length() > 0.42)
        {
            let sector = (p.y.atan2(p.z) * 12. / TAU).round() as i32;
            spokes[sector.rem_euclid(12) as usize] = true;
        }
    }
    assert!(spokes.into_iter().all(|present| present));
}

/// Iron links from one place to another, every other one on edge. It hangs a little.
fn chain(s: &mut Surface, a: Vec3, b: Vec3) {
    const LINK: f32 = 0.034;
    let links = ((b - a).length() / LINK).round().max(1.);
    let along = (b - a).normalize();
    let flat = along.cross(Vec3::Y).normalize_or(Vec3::X);
    for k in 0..links as usize {
        let t = (k as f32 + 0.5) / links;
        let centre = a.lerp(b, t) - Vec3::Y * 0.10 * (b - a).length() * 4. * t * (1. - t);
        let across = if k % 2 == 0 { flat } else { flat.cross(along) };
        ring::<8, 4>(s, centre, along * 0.021, across * 0.012, 0.005, 0.005, IRON);
    }
}

fn shafts() -> Surface {
    let mut s = Surface::default();
    let end = Vec3::X * 0.61;
    rod(&mut s, HITCH - end, HITCH + end, 0.056, ASH);
    for side in [-1., 1.] {
        let out = Vec3::new(side, 1., 1.);
        let rear = HITCH + side * end;
        let tip = Vec3::new(0.475, 1.13, -0.63) * out;
        let shaft = |z: f32| rear.lerp(tip, (rear.z - z) / (rear.z - tip.z));
        rod(&mut s, rear, tip, 0.043, ASH);
        rod(&mut s, tip, tip.lerp(rear, 0.065), 0.048, IRON);
        s.ellipsoid(tip, Vec3::splat(0.050), Quat::IDENTITY, 10, 6, |_| IRON);
        // What joins it to the harness: a chain from the collar that it pulls by, a loop from the
        // saddle that carries it, and a chain from the breeching that holds the wagon back.
        chain(&mut s, Vec3::new(0.334, 1.335, -0.670) * out, shaft(-0.54) + Vec3::Y * 0.045);
        let loop_ = shaft(-0.02);
        rod(&mut s, Vec3::new(0.352, 1.262, -0.02) * out, loop_ + Vec3::Y * 0.045, 0.012, LEATHER);
        chain(&mut s, Vec3::new(0.350, 1.085, 0.150) * out, shaft(-0.18) + Vec3::Y * 0.040);
        for z in [-0.54, -0.18, -0.02] {
            let along = (tip - rear).normalize();
            let up = along.cross(Vec3::X * 0.049);
            ring::<16, 4>(&mut s, shaft(z), Vec3::X * 0.049, up, 0.006, 0.024, LEATHER);
        }
    }
    s
}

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
    let load = if p < DUTY { (PI * p / DUTY).sin() * walk } else { 0. };
    let sinks = Vec3::new(0., -0.016, 0.008) * load;
    let pastern = fetlock_at_rest - sole;
    let fetlock = hoof + tip * pastern + sinks;
    // The hips go a little with the thigh.
    let top_now = top + Vec3::new(0., rise, if rear { 0.20 * sweep } else { 0. });
    let (thigh, shank, cannon) = (top.distance(mid), mid.distance(low), low.distance(fetlock_at_rest));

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
    [upper, lower, Transform::from_translation(hoof).with_rotation(tip), cannon]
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
