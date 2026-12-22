//! Observations only. An arrival near the end of one leg cannot satisfy
//! a missing passage on a different visit to the same point.
use super::*;

fn xz(v: Vec3) -> DVec2 {
    v.xz().as_dvec2()
}

fn crossing(s: &Sample, origin: DVec2, dir: DVec2) -> Option<(f64, f64, f64)> {
    let a = xz(s.previous) - origin;
    let b = xz(s.at) - origin;
    let sa = a.dot(dir);
    let sb = b.dot(dir);
    if sa < 0. && sb >= 0. {
        let q = -sa / (sb - sa);
        Some((sa, sb, a.lerp(b, q).dot(side(dir))))
    } else {
        None
    }
}

fn passage(samples: &[Sample], point: DVec2, t: DVec2) -> Option<(usize, f64, f64, f64)> {
    samples
        .iter()
        .find_map(|s| crossing(s, point, t).map(|(a, b, d)| (s.tick, a, b, d)))
}

// Independent of steering leg boundaries. In particular the return crossing
// of 31 can be on the initial steps of leg 10 instead of the end of leg 9.
pub(super) fn transverse(walk: &Walk, require_whole: bool) {
    let mut centres = Vec::new();
    let mut tails = Vec::new();
    let mut log = output(
        &format!("{}-planes", walk.name),
        "node plane direction tick_before tick_after z0 z1 x0 x1 hit",
    );
    for sample in &walk.samples {
        let a = sample.previous;
        let b = sample.at;
        if a.z == b.z {
            continue;
        }
        let sign = (b.z - a.z).signum();
        let hz = 0.35f32 + 0.002;
        for (node, z) in [(31, -87.625f32), (482, -63.125)] {
            for (name, offset) in [("front", hz), ("centre", 0.), ("tail", -hz)] {
                let za = a.z + sign * offset;
                let zb = b.z + sign * offset;
                if sign * (za - z) < 0. && sign * (zb - z) >= 0. {
                    let x = if name == "centre" { 0.75 } else { 0.75 + hz };
                    let along = (f64::from(z) - f64::from(za)) / (f64::from(zb) - f64::from(za));
                    let cross_x = f64::from(a.x) + along * (f64::from(b.x) - f64::from(a.x));
                    if (cross_x + 213.375).abs() > f64::from(x) {
                        continue;
                    }
                    let hit = sample.reading.is_some_and(|r| r.hit.is_some());
                    writeln!(
                        log,
                        "{node}\t{name}\t{sign}\t{}\t{}\t{za}\t{zb}\t{}\t{}\t{hit}",
                        sample.tick - 1,
                        sample.tick,
                        a.x,
                        b.x
                    )
                    .unwrap();
                    if name == "centre" {
                        centres.push((node, sign as i32, sample.tick));
                    }
                    if name == "tail" {
                        tails.push((node, sign as i32, sample.tick));
                    }
                }
            }
        }
    }
    log.flush().unwrap();
    let expected = [(31, 1), (482, 1), (482, -1), (31, -1)];
    let ordered = |p: &[(i32, i32, usize)]| {
        p.iter()
            .map(|&(node, dir, _)| (node, dir))
            .collect::<Vec<_>>()
    };
    eprintln!(
        "M2_TRANSVERSE {} centre={centres:?} tail={tails:?} whole_required={require_whole}",
        walk.name
    );
    assert_eq!(ordered(&centres), expected);
    if require_whole {
        assert_eq!(ordered(&tails), expected)
    }
}

fn nearest(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let line = b - a;
    p.distance(a + line * ((p - a).dot(line) / line.length_squared()).clamp(0., 1.))
}

pub(super) fn entire(nav: &NavData, route: &Route, walk: &Walk) {
    let trace = &walk.samples;
    assert_eq!(trace.len(), 11539);
    let mut log = output(
        &format!("{}-sections", walk.name),
        "order leg node kind first_tick last_tick s_before s_after D chord_or_stop_error side_out",
    );
    let mut start = 0;
    let mut order = 0;
    let mut passes = 0;
    let mut okay = true;
    for leg in &route.legs {
        let section = &trace[start..leg.end];
        let first = point(nav, leg.nodes[0]);
        let last = point(nav, *leg.nodes.last().unwrap());
        let tangent = (last - first).normalize();
        let mut max_error = 0f64;
        let mut min_d = f64::INFINITY;
        let mut max_d = f64::NEG_INFINITY;
        let mut chord = 0.;
        let mut distance = 0.;
        for s in section {
            let p = xz(s.at);
            let d = (p - first).dot(side(tangent));
            min_d = min_d.min(d);
            max_d = max_d.max(d);
            max_error = max_error.max(nearest(p, first, last));
            chord += p.distance(xz(s.previous));
            distance += s.at.as_dvec3().distance(s.previous.as_dvec3());
        }
        let stop = section.last().unwrap();
        let error = xz(stop.at) - last;
        let mut prior_tick = start;
        for (j, pair) in leg.nodes.windows(2).enumerate() {
            order += 1;
            let (a, b) = (point(nav, pair[0]), point(nav, pair[1]));
            let t = (b - a).normalize();
            let node = pair[1];
            let arrival = j + 2 == leg.nodes.len();
            let phase = if arrival { "arrival" } else { "passage" };
            if !arrival {
                if let Some((tick, s0, s1, d)) = passage(section, b, t) {
                    writeln!(
                        log,
                        "{order}\t{}\t{node}\t{phase}\t{}\t{tick}\t{s0}\t{s1}\t{d}\t-\t-",
                        leg.n,
                        tick - 1
                    )
                    .unwrap();
                    passes += 1;
                    okay &= tick > prior_tick && d.abs() <= 0.75;
                    prior_tick = tick;
                } else {
                    okay = false;
                    eprintln!("M2_MISS {} leg={} node={node}", walk.name, leg.n);
                    writeln!(
                        log,
                        "{order}\t{}\t{node}\tmissing\t-\t-\t-\t-\t-\t-\t-",
                        leg.n
                    )
                    .unwrap();
                }
            } else {
                let next = route
                    .legs
                    .get(leg.n)
                    .map(|next| {
                        let out = (point(nav, next.nodes[1]) - last).normalize();
                        error.dot(side(out)).to_string()
                    })
                    .unwrap_or_else(|| "-".into());
                let (s_before, at_goal) = ((xz(stop.previous) - last).dot(t), error.dot(t));
                writeln!(
                    log,
                    "{order}\t{}\t{node}\t{phase}\t{}\t{}\t{s_before}\t{at_goal}\t{}\t{}\t{next}",
                    leg.n,
                    leg.end - 1,
                    leg.end,
                    error.dot(side(t)),
                    error.length()
                )
                .unwrap();
            }
        }
        eprintln!(
            "M2_LEG {} leg={} w={}-{} end={} xz={chord:.9} xyz={distance:.9} d=[{min_d:.7},{max_d:.7}] max_finite={max_error:.7} at={:?} err={error:.9?} speed={}",
            walk.name,
            leg.n,
            leg.first_w,
            leg.last_w,
            leg.end,
            stop.at,
            stop.velocity.xz().length()
        );
        okay &= max_error <= 0.75 && error.length() <= 0.75;
        start = leg.end;
    }
    log.flush().unwrap();
    let last_31 = trace[6504].at;
    let skin_max = trace
        .iter()
        .map(|s| s.at.z + (0.35 + 0.002))
        .fold(f32::NEG_INFINITY, f32::max);
    eprintln!(
        "M2_CUT {} at6505={last_31:?} before_31_mm={} max_skin_z={skin_max} remaining={}",
        walk.name,
        1000. * (last_31.z + 87.625),
        -53.125 - skin_max
    );
    transverse(walk, false);
    assert_eq!((order, passes), (124, 108));
    assert!(okay, "missed route in {}", walk.name);
    assert!(skin_max < -53.125);
    assert!(
        !trace
            .iter()
            .any(|s| s.reading.is_some_and(|r| r.hit.is_some())),
        "unexpected contact on open walk"
    );
}

pub(super) fn retreat(nav: &NavData, walk: &mut Walk) {
    assert_eq!(walk.samples.len(), 853);
    let stop = walk.samples[324];
    let last = walk.samples[852];
    let nearest = walk
        .samples
        .iter()
        .map(|p| p.at.x)
        .min_by(f32::total_cmp)
        .unwrap();
    let impact = walk
        .samples
        .iter()
        .find_map(|s| s.reading?.hit.map(|hit| (s.tick, hit)));
    let stop_error = xz(last.at).distance(point(nav, 4523));
    eprintln!(
        "M2_RETREAT {} stop={:?} nearest={nearest} hit={impact:?} t853={:?} miss={stop_error}",
        walk.name, stop.at, last.at
    );
    // Keep the 853 rows unchanged. Extend on foot, in the same scene.
    // The additional heading comes from 4523 -> 4524, never a feedback
    // correction using the player's position.
    let d = point(nav, 4524) - point(nav, 4523);
    let yaw = (-d.x).atan2(-d.y).to_degrees();
    for i in 1..=12 {
        walk.step(
            Wish::new(0, -90. + (yaw + 90.) * f64::from(i) / 12., -4.),
            "-",
        );
    }
    for i in 1..=285 {
        walk.step(
            Wish::new(if i <= 45 { 1 } else { 0 }, yaw, -4.),
            if i == 285 { "4524" } else { "-" },
        );
    }
    walk.flush();
    let at = walk.player.position();
    let end_error = xz(at).distance(point(nav, 4524));
    let reserve = xz(at).x + 352.628021240;
    eprintln!(
        "M2_EXIT {} at={at:?} error={end_error} city_side={reserve}",
        walk.name
    );
    assert!(stop_error < 0.1 && end_error < 0.1 && reserve > 6.);
    assert_eq!(nearest.to_bits(), 0xc3b05063);
    assert_eq!(nearest, stop.at.x);
    if last.reading.is_some() {
        let (tick, (id, t, n)) = impact.expect("no active gate collision");
        assert!((181..=235).contains(&tick));
        assert_eq!(id, 0x4000_0011);
        assert!((0.0..=1.).contains(&t) && n.x > 0.);
    }
}
