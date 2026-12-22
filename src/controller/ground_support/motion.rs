//! Keep the controller's velocity, time step, tether and camera outside this
//! module. Walking consumes XZ time. Losing contact consumes the remaining
//! displacement in free space. Only a physical top can end that fall.
use super::*;
use trace::End;

struct Step {
    at: Vec3,
    foot: Footing,
    source: Source,
}

struct Run {
    outcome: Outcome,
    /// The first low side met by a walk that has not left the ground. A body
    /// that leans on a wall meets the wall before it.
    step: Option<Step>,
}

pub(in crate::controller) fn solve(
    scene: &Scene<'_>,
    motion: Motion,
    scratch: &mut Scratch,
) -> Result<Outcome, Fault> {
    let Motion {
        mut at,
        delta,
        mut mode,
    } = motion;
    scene.validate(at, delta)?;
    scratch.stats = Stats::default();
    let mut recovery = CollisionContacts::default();
    scratch.prepare(scene, at, Vec3::ZERO);
    // A gate may have closed on the player since the previous tick. Retain
    // the controller's shortest-push recovery on that exceptional path only.
    let in_solid = scratch
        .stationary
        .iter()
        .any(|s| matches!(s.source, Source::Solid(..)) && s.contains(at.y));
    if in_solid {
        // A stored centre one bit below its own resting top has a proven
        // contact, provided every other obstacle is strictly clear.
        let valid = match mode {
            Mode::Walk(f) => probe::standing(scratch, Some(at.y), Some(f.support), Some(f.bearing))
                .is_ok_and(|s| s.is_some_and(|s| s.footing.bearing == f.bearing)),
            _ => false,
        };
        if !valid {
            volume::recover(scene, &mut at, &mut recovery, scratch);
        }
    }
    if let Mode::Walk(foot) = mode {
        let current = probe::standing(scratch, Some(at.y), Some(foot.support), Some(foot.bearing))?;
        match current {
            Some(s) if s.footing.bearing == foot.bearing || recovery.normal_count != 0 => {
                mode = Mode::Walk(Footing {
                    via: foot.via,
                    ..s.footing
                });
            }
            None if recovery.normal_count != 0 => mode = Mode::Fall(Some(foot.support)),
            _ => return Err(Fault::UnknownFooting(foot.bearing)),
        }
    } else if let Some(span) = scratch.stationary.iter().find(|s| s.contains(at.y)) {
        return Err(Fault::Occupied(span.source));
    }

    let Run {
        outcome: mut out,
        step,
    } = travel(scene, at, delta, mode, scratch)?;
    if let Some(step) = step
        && let Some(step) = step_up(scene, at, delta, step, &out, scratch)?
    {
        out = step;
    }
    merge(&mut out.movement.contacts, &recovery);
    out.movement.contacts.ground = out.footing.is_some();
    Ok(out)
}

fn merge(into: &mut CollisionContacts, other: &CollisionContacts) {
    for &n in &other.normals[..other.normal_count] {
        into.add(n);
    }
}

fn travel(
    scene: &Scene<'_>,
    at: Vec3,
    delta: Vec3,
    mode: Mode,
    scratch: &mut Scratch,
) -> Result<Run, Fault> {
    let mut position = at;
    let mut remaining = delta;
    let mut contacts = CollisionContacts::default();
    let mut footing = if let Mode::Walk(foot) = mode {
        Some(foot)
    } else {
        None
    };
    let mut last_support = match mode {
        Mode::Walk(f) => Some(f.support),
        Mode::Jump(s) => Some(s),
        Mode::Fall(s) => s,
        Mode::Fly => None,
    };
    let flying = matches!(mode, Mode::Fly);
    let mut first_hit = None;
    let mut grounded = footing.is_some();
    let mut step = None;
    let mut successor = None;
    let mut elapsed = 0.;
    let mut slides = 0;
    while slides < MAX_SLIDE_PLANES {
        if remaining.length_squared() <= SWEEP_EPSILON * SWEEP_EPSILON {
            break;
        }
        scratch.prepare(scene, position, remaining);
        let leg = if let Some(foot) = footing {
            trace::walk(scene, position, remaining, foot, scratch)
        } else {
            trace::air(scene, position, remaining, scratch)
        };
        position = leg.position;
        elapsed += (1. - elapsed) * leg.time;
        remaining *= 1. - leg.time;
        match leg.end {
            End::Complete(end) => {
                footing = end;
                successor = end.and_then(|foot| scratch.endpoint_successor(foot, position.y));
                break;
            }
            End::Release(old) => {
                last_support = Some(old.support);
                footing = None;
                grounded = false;
            }
            End::Block(contact, walking) => {
                let contact = scene.past_joint(position, contact);
                if grounded
                    && step.is_none()
                    && let Some((foot, _)) = walking
                    && contact.normal.y == 0.
                    && !matches!(contact.source, Source::Edge(_))
                    && step_height_ok(scene, scratch, position, contact)
                {
                    step = Some(Step {
                        at: position,
                        foot,
                        source: contact.source,
                    });
                }
                first_hit.get_or_insert(Contact {
                    time: elapsed,
                    ..contact
                });
                slides += 1;
                let n = contact.normal;
                if !flying && walking.is_none() && n.y > 0. {
                    // A true top hit, even on a different reachable layer.
                    // A previous support breaks ties only at the actual hit.
                    footing = land(scene, &mut position, contact, last_support, scratch)?;
                    if let Some(foot) = footing {
                        last_support = Some(foot.support);
                    }
                    remaining.y = 0.;
                    contacts.add(Vec3::Y);
                    continue;
                }

                let mut slide = n;
                if let Some((foot, slope)) = walking {
                    footing = Some(foot);
                    if n.y < 0. {
                        contacts.add(Vec3::NEG_Y);
                    }
                    // Restricted to dy = slope dot dXZ, the contact normal
                    // becomes nXZ + nY * slope. A low lintel therefore stops
                    // ascent without also stopping a free sideways slide.
                    let h = (n.xz().as_dvec2() + f64::from(n.y) * slope).normalize_or_zero();
                    slide = Vec3::new(h.x as f32, 0., h.y as f32);
                }
                constrain(scene, &mut position, contact, walking.is_some());
                if n.y == 0. && matches!(contact.source, Source::Solid(Collider::Prism(_), _)) {
                    footing = step_clear(scene, &mut position, footing, scratch);
                }
                if slide == Vec3::ZERO {
                    break;
                }
                let into = remaining.dot(slide);
                if into < 0. {
                    remaining -= slide * into;
                }
                if n.y == 0. && !solids::along_axis(n.xz()) {
                    remaining = glide(position, remaining, n);
                }
                contacts.add(slide);
            }
        }
    }

    if !flying {
        footing = step_clear(scene, &mut position, footing, scratch);
    }
    if let Some(foot) = footing {
        footing = settle(scene, &mut position, foot, successor, scratch)?;
        if let Some(foot) = footing {
            scratch.measure(scene, foot);
            contacts.add(Vec3::Y);
        }
    }
    contacts.ground = footing.is_some();
    let outcome = Outcome {
        movement: MovementResult { position, contacts },
        footing,
        hit: first_hit,
    };
    Ok(Run { outcome, step })
}

/// The end of a leg along an oblique side is rounded too. It must not point
/// back into the side, which would stop the body again before it has moved.
fn glide(at: Vec3, remaining: Vec3, n: Vec3) -> Vec3 {
    let end = at + remaining;
    if (end - at).dot(n) >= 0. {
        return remaining;
    }
    let x = trace::adjacent(end.x, f64::from(n.x));
    let z = trace::adjacent(end.z, f64::from(n.z));
    Vec3::new(x - at.x, remaining.y, z - at.z)
}

/// Leave an oblique side by a move of its own, swept like any other. It stops
/// at a neighbouring wall, and the height and the footing follow the street.
fn step_clear(
    scene: &Scene<'_>,
    at: &mut Vec3,
    footing: Option<Footing>,
    scratch: &mut Scratch,
) -> Option<Footing> {
    let Some(way) = scene.clearance_move(*at, &scratch.solids) else {
        return footing;
    };
    scratch.prepare(scene, *at, way);
    let leg = if let Some(foot) = footing {
        trace::walk(scene, *at, way, foot, scratch)
    } else {
        trace::air(scene, *at, way, scratch)
    };
    match leg.end {
        End::Complete(end) => {
            *at = leg.position;
            end
        }
        // Better against the wall than off the street.
        End::Release(_) => footing,
        End::Block(contact, walking) => {
            *at = leg.position;
            constrain(scene, at, contact, walking.is_some());
            walking.map(|(foot, _)| foot)
        }
    }
}

fn step_height_ok(scene: &Scene<'_>, scratch: &Scratch, at: Vec3, contact: Contact) -> bool {
    // Measure locally. A long downhill wish must not lend its initial
    // altitude to the step at the other end.
    let top = match contact.source {
        Source::Surface(_) => {
            let Some(band) = scratch.bands.iter().find(|b| b.source == contact.source) else {
                return false;
            };
            band.upper(f64::from(contact.time)) as f32
        }
        Source::Solid(key, _) if scene.bindings.caps.contains_key(&key) => {
            let Some(limits) = scene.cap_at(key, at.xz()) else {
                return false;
            };
            if !limits.on_cap || scene.solid_footing(key).is_none() {
                return false;
            }
            limits.hi
        }
        Source::Solid(key, _) => scene.solid(key).vertical().1,
        Source::Edge(_) => return false,
    };
    top <= at.y + STEP_UP_M
}

fn land(
    scene: &Scene<'_>,
    at: &mut Vec3,
    contact: Contact,
    last: Option<SupportId>,
    scratch: &Scratch,
) -> Result<Option<Footing>, Fault> {
    let foot = match contact.source {
        Source::Solid(key, _) if scene.bindings.caps.contains_key(&key) => {
            let Some(limits) = scene.cap_at(key, at.xz()) else {
                return Ok(None);
            };
            at.y = limits.hi;
            // Both the side extension and an unassigned walk stop a fall.
            // Neither creates permission to continue on the wall.
            if !limits.on_cap {
                return Ok(None);
            }
            let Some(foot) = scene.solid_footing(key) else {
                return Ok(None);
            };
            foot
        }
        Source::Solid(key, _) => {
            at.y = scene.solid(key).vertical().1;
            scene.solid_footing(key).ok_or(Fault::UnboundTop(key))?
        }
        Source::Surface(id) => {
            if let Some(band) = scratch.bands.iter().find(|b| b.source == contact.source) {
                at.y = band.upper(f64::from(contact.time)) as f32;
            }
            Footing {
                support: scene.street.triangles()[id as usize].support,
                bearing: Face::Triangle(id),
                via: None,
            }
        }
        Source::Edge(slot) => return Err(Fault::InvalidEdge(slot)),
    };
    let t = f64::from(contact.time);
    Ok(Some(
        scratch
            .pieces
            .iter()
            .find(|p| {
                Some(p.owner.support) == last
                    && p.time.lo < t
                    && t < p.time.hi
                    && p.line.at(t) as f32 == at.y
            })
            .map_or(foot, |p| p.owner),
    ))
}

fn constrain(scene: &Scene<'_>, at: &mut Vec3, contact: Contact, walking: bool) {
    let n = contact.normal;
    let outward = |p: &mut Vec3| {
        p.x = trace::adjacent(p.x, f64::from(n.x));
        p.z = trace::adjacent(p.z, f64::from(n.z));
    };
    match contact.source {
        Source::Solid(key, _) if scene.bindings.caps.contains_key(&key) => {
            if let Some(limits) = scene.cap_at(key, at.xz()) {
                if n.y != 0. && !walking {
                    at.y = if n.y > 0. { limits.hi } else { limits.lo };
                } else if n.y == 0. && limits.contains(at.y) {
                    outward(at);
                }
            }
        }
        Source::Solid(key, _) => {
            let solid = scene.solid(key);
            let (lo, hi) = solid.vertical();
            if n.y != 0. && !walking {
                at.y = if n.y > 0. { hi } else { lo };
            } else if at.y <= lo || at.y >= hi {
                return;
            } else if let solids::Solid::Box(s) = solid {
                for axis in [0, 2] {
                    if n[axis] != 0. {
                        let limit = if n[axis] > 0. {
                            s.max[axis] + expansion()[axis]
                        } else {
                            s.min[axis] - expansion()[axis]
                        };
                        if (at[axis] - limit) * n[axis] < 0. {
                            at[axis] = limit;
                        }
                    }
                }
            } else if let solids::Solid::Prism(s) = solid
                // An oblique side is left by a swept move, see step_clear.
                && solids::along_axis(n.xz())
                && let Some(push) = super::super::prism_penetration_push(*at, expansion(), s)
                && solids::along_axis(push.xz())
                && push.dot(n) > 0.
            {
                *at += push;
                if solid.interval(at.xz(), Vec2::ZERO).is_some() {
                    outward(at);
                }
            }
        }
        Source::Surface(id) => {
            if let Some(band) = scene.street_band(id, at.xz().as_dvec2(), DVec2::ZERO) {
                let lo = band.lower(0.) as f32;
                let hi = band.upper(0.) as f32;
                if n.y != 0. && !walking {
                    at.y = if n.y > 0. { hi } else { lo };
                } else if n.y == 0. && lo < at.y && at.y < hi {
                    outward(at);
                }
            }
        }
        _ => {}
    }
}

/// Re-read only the reached support at the final represented XZ. A tangent
/// last tread may have ceased to bear. Do not select any layer by absolute Y.
fn settle(
    scene: &Scene<'_>,
    at: &mut Vec3,
    old: Footing,
    successor: Option<SupportId>,
    scratch: &mut Scratch,
) -> Result<Option<Footing>, Fault> {
    scratch.prepare(scene, *at, Vec3::ZERO);
    let own = |p: &&geometry::Piece| p.owner.support == old.support;
    let pieces = scratch.pieces.iter().filter(own);
    if let Some(bearing) = pieces
        .clone()
        .filter(|p| p.owner.bearing == old.bearing)
        .map(|p| p.line.y)
        .max_by(f64::total_cmp)
    {
        // Where two triangles meet, the other one can be rounded higher.
        let near = bearing + f64::from(solids::ROUNDED_M);
        let heights = pieces.map(|p| p.line.y).filter(|y| *y <= near);
        at.y = heights.fold(bearing, f64::max) as f32;
    }
    let mut standing = probe::standing(scratch, Some(at.y), Some(old.support), Some(old.bearing))?;
    if standing.is_none()
        && let Some(support) = successor
    {
        standing = probe::standing(scratch, Some(at.y), Some(support), None)?;
    }
    let Some(s) = standing else { return Ok(None) };
    at.y = s.body_y;
    let via = old.via.filter(|id| {
        scratch
            .joins
            .iter()
            .any(|j| j.passage.id == *id && j.passage.to == s.footing.support)
    });
    Ok(Some(Footing { via, ..s.footing }))
}

/// Match the existing up/across/down trial. It can only replace a blocked
/// walk if the body actually clears the obstacle and lands farther along.
/// A physical neighbour without a directed step link is never a shortcut.
fn step_up(
    scene: &Scene<'_>,
    at: Vec3,
    delta: Vec3,
    step: Step,
    plain: &Outcome,
    scratch: &mut Scratch,
) -> Result<Option<Outcome>, Fault> {
    let horizontal = Vec3::new(delta.x, 0., delta.z);
    if horizontal.length_squared() <= SWEEP_EPSILON * SWEEP_EPSILON {
        return Ok(None);
    }
    let up = travel(scene, at, Vec3::Y * STEP_UP_M, Mode::Fly, scratch)?
        .outcome
        .movement
        .position;
    if up.y <= at.y || up.xz() != at.xz() {
        return Ok(None);
    }
    let across = travel(scene, up, horizontal, Mode::Fly, scratch)?.outcome;
    let over = across.movement.position;
    let progress = |p: Vec3| (p - at).xz().length();
    if over.y > up.y || progress(over) <= progress(plain.movement.position) + SWEEP_EPSILON {
        return Ok(None);
    }
    let drop = over.y - at.y - delta.y.min(0.);
    if drop <= 0. {
        return Ok(None);
    }
    let mut down = match travel(
        scene,
        over,
        Vec3::NEG_Y * drop,
        Mode::Fall(Some(step.foot.support)),
        scratch,
    ) {
        Ok(down) => down.outcome,
        // A hypothetical step cannot turn a wall into a walkable surface.
        Err(Fault::UnboundTop(_) | Fault::Occupied(_)) => return Ok(None),
        Err(e) => return Err(e),
    };
    let Some(mut end) = down.footing else {
        return Ok(None);
    };
    if down.movement.position.y > (at.y.min(step.at.y) + STEP_UP_M)
        || progress(down.movement.position) <= progress(plain.movement.position) + SWEEP_EPSILON
    {
        return Ok(None);
    }

    let start = step.foot.support;
    scratch.prepare(scene, at, over - at);
    if scratch.stops.iter().any(|s| s.blocks(start)) {
        return Ok(None);
    }
    if end.support != start {
        let Some(link) = scratch.joins.iter().find(|j| {
            j.forward
                && j.passage.from == start
                && j.passage.to == end.support
                && matches!(j.passage.kind, EdgeKind::Threshold | EdgeKind::Stair)
                && j.passage.touches(step.at.xz())
        }) else {
            return Ok(None);
        };
        if link.time.hi == 1. {
            end.via = Some(link.passage.id);
        }
    } else {
        let met = [Some(step.source), plain.hit.map(|hit| hit.source)];
        if met.into_iter().flatten().any(|source| {
            matches!(source, Source::Surface(i)
                if scene.street.triangles()[i as usize].support != start)
        }) {
            return Ok(None);
        }
    }
    let mut contacts = across.movement.contacts;
    merge(&mut contacts, &down.movement.contacts);
    down.movement.contacts = contacts;
    down.footing = Some(end);
    down.hit = across.hit;
    Ok(Some(down))
}
