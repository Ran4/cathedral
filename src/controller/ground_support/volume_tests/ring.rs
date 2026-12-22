//! The real body along the whole wall walk, both ways, on the delivered caps.
//! Towers, gate towers and upper stores stand across the walk, as they always
//! have. Every open stretch between two of them is walked from end to end.
use super::*;
use crate::city::wall_ground::{Form, Part, Rect, WallFit, WallPlan, stand};
use cathedral_sim::terrain::Profile as Land;

const STRIDE: f32 = 0.2;
/// The body, its skin and a finger's width beside a tower.
const BESIDE: f64 = 0.38;

fn host(plan: &WallPlan, fit: &WallFit) -> Host {
    let mut world = CollisionWorld::default();
    let mut owners = Vec::new();
    let mut caps = Vec::new();
    for solid in &fit.solids {
        let id = SolidId::try_from(solid.solid.0).unwrap();
        let p = solid.footprint.map(|v| v.map(|n| n as f32));
        let key = if matches!(solid.part, Part::Tower(_)) {
            world.add_convex_prism(&p, solid.bottom_y, solid.top_y);
            Collider::Prism(world.convex_prisms.len() - 1)
        } else {
            world.add_box(
                vec3(p[0][0], solid.bottom_y, p[0][1]),
                vec3(p[2][0], solid.top_y, p[2][1]),
            );
            Collider::Box(world.boxes.len() - 1)
        };
        let walk = fit.caps.iter().find(|cap| cap.solid == solid.solid);
        if let Some(cap) = walk {
            caps.push(Cap {
                collider: key,
                solid: id,
                bottom: cap.bottom,
                top: cap.top,
            });
        }
        owners.push((key, id.0, walk.map(|_| WALL)));
    }
    for body in &plan.masonry {
        if let Form::Flank { ridge, .. } = body.form {
            let y = body.datum[0] as f32;
            let p = body.footprint.map(|v| v.map(|n| n as f32));
            world.add_convex_prism(&p, y, y + ridge);
            let id = SolidId::try_from(body.solid.0).unwrap().0;
            owners.push((Collider::Prism(world.convex_prisms.len() - 1), id, None));
        }
    }
    assert_eq!((world.boxes.len(), world.convex_prisms.len()), (362, 33));
    let mut host = Host::new(StreetSurface::default(), world);
    for (key, id, support) in owners {
        host.bind(key, id, support);
    }
    host.bindings.set_caps(&host.world, &caps).unwrap();
    host
}

/// Points along the middle of the walk with the height of the stone, one list
/// for each stretch that no tower or store closes.
fn stretches(plan: &WallPlan, fit: &WallFit) -> Vec<(String, Vec<(Vec2, f32)>)> {
    let closed = |q: Vec2| {
        let [x, z] = q.as_dvec2().to_array();
        let body = Rect {
            min: [x - BESIDE, z - BESIDE],
            max: [x + BESIDE, z + BESIDE],
        };
        let tower = plan
            .masonry
            .iter()
            .any(|m| !matches!(m.form, Form::Curtain { .. }) && m.margin(body).unwrap() < 0.);
        let store = fit.solids.iter().any(|s| {
            matches!(s.part, Part::Store(_))
                && (0..2)
                    .all(|k| s.footprint[0][k] < body.max[k] && body.min[k] < s.footprint[2][k])
        });
        tower || store
    };
    let mut out: Vec<(String, Vec<(Vec2, f32)>)> = Vec::new();
    let mut open = false;
    let walls = fit
        .solids
        .iter()
        .filter(|s| matches!(s.part, Part::Curtain { .. }));
    for (solid, cap) in walls.zip(&fit.caps) {
        let mid = |i: usize, j: usize| {
            let [a, b] = [cap.top[i], cap.top[j]].map(Vec3::from_array);
            (a + b) * 0.5
        };
        let (a, b) = (mid(0, 3), mid(1, 2));
        let count = (a.xz().distance(b.xz()) / STRIDE).ceil() as usize;
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            // The last step at the open end of a wall has nothing beyond it.
            let brink = [(cap.ends[0], a), (cap.ends[1], b)]
                .into_iter()
                .any(|(end, q)| end && q.xz().distance(p.xz()) < 0.6);
            if brink || closed(p.xz()) {
                open = false;
                continue;
            }
            if !open {
                out.push((format!("{:?}", solid.part), Vec::new()));
                open = true;
            }
            let path = &mut out.last_mut().unwrap().1;
            if path.last().is_none_or(|(q, _)| q.distance(p.xz()) > 0.001) {
                path.push((p.xz(), p.y));
            }
        }
    }
    out.retain(|(_, path)| path.len() > 5);
    out
}

/// Every step must end where it was meant to, on the walk's own support and
/// on the stone the player sees. Returns the metres walked.
fn walk(host: &Host, path: &[(Vec2, f32)], faults: &mut Vec<String>) -> f32 {
    let scene = host.scene();
    let mut scratch = Scratch::default();
    let start = path[0].0;
    let first = match column(&scene, start, WALL, &mut scratch) {
        Ok(column) => column.standing,
        Err(fault) => {
            faults.push(format!("no footing at {start:?}: {fault:?}"));
            return 0.;
        }
    };
    let mut at = centre(start, first.body_y);
    let mut foot = first.footing;
    let mut metres = 0.;
    for &(to, stone) in &path[1..] {
        let motion = Motion {
            at,
            delta: vec3(to.x - at.x, -0.003, to.y - at.z),
            mode: Mode::Walk(foot),
        };
        let out = match solve(&scene, motion, &mut scratch) {
            Ok(out) => out,
            Err(fault) => {
                faults.push(format!("{fault:?} at {at:?}"));
                return metres;
            }
        };
        let p = out.movement.position;
        // The square foot rests on its highest edge.
        let rise = p.y - expansion().y - stone;
        let miss = p.xz().distance(to);
        let next = out.footing.filter(|f| f.support == WALL);
        if miss > 0.002 || !(-0.002..=0.06).contains(&rise) || out.hit.is_some() || next.is_none() {
            faults.push(format!(
                "to {to:?}: miss {miss:.3} (0.002), over the stone {rise:.3} (-0.002..0.06), {:?}, {next:?}",
                out.hit.map(|hit| hit.source)
            ));
            return metres;
        }
        metres += at.xz().distance(p.xz());
        at = p;
        foot = next.unwrap();
    }
    metres
}

#[test]
fn the_whole_wall_walk_is_walked_both_ways() {
    let mut faults = Vec::new();
    for profile in [Land::Flat, Land::A, Land::B] {
        let (plan, fit) = stand::on(profile);
        let host = host(&plan, &fit);
        let parts = stretches(&plan, &fit);
        let mut walked = [0.; 2];
        for (name, mut path) in parts.iter().cloned() {
            for total in &mut walked {
                let begin = faults.len();
                *total += walk(&host, &path, &mut faults);
                for fault in &mut faults[begin..] {
                    *fault = format!("{profile:?} {name}: {fault}");
                }
                path.reverse();
            }
        }
        eprintln!(
            "WALL_WALK {profile:?} stretches={} metres={walked:?}",
            parts.len()
        );
        assert_eq!(parts.len(), 30, "{profile:?}");
        for total in walked {
            if total < 2200. {
                faults.push(format!("{profile:?}: only {total:.0} m of 2231 walked"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "{} faults\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// One bay set 0.3 m too high. Its box reaches past the joint and stops the
/// body there. If the walk above could pass here as well, it would prove nothing.
#[test]
fn one_bay_out_of_line_stops_the_same_walk_from_both_sides() {
    let (plan, mut fit) = stand::on(Land::A);
    let steepest = Part::Curtain {
        edge: 3,
        run: 1,
        bay: 7,
    };
    let solid = fit.solids.iter_mut().find(|s| s.part == steepest).unwrap();
    solid.top_y += 0.3;
    let id = solid.solid;
    let cap = fit.caps.iter_mut().find(|c| c.solid == id).unwrap();
    for corner in cap.top.iter_mut().chain(&mut cap.bottom) {
        corner[1] += 0.3;
    }
    let host = host(&plan, &fit);
    let mut faults = Vec::new();
    let mut stopped = 0;
    for (_, mut path) in stretches(&plan, &fit) {
        let begin = faults.len();
        walk(&host, &path, &mut faults);
        path.reverse();
        walk(&host, &path, &mut faults);
        stopped += usize::from(faults.len() == begin + 2);
    }
    assert_eq!((stopped, faults.len()), (1, 2), "{faults:#?}");
    let raised = format!("SolidId({})", id.0);
    assert!(faults.iter().all(|f| f.contains(&raised)), "{faults:#?}");
}
