//! The flank and the curtain have different edge parameters. Intersect
//! each pair once, retaining both parameters and one common XZ. No endpoint
//! welding or nearest-neighbour searches across a break in the stone.

use super::{Contact, Face, Frontage, Masonry, TowerChain, TowerFault, TowerSpan, Xz};
use bevy::math::DVec2;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Cut {
    t: f64,
    xz: Xz,
}

struct Segment {
    from: Xz,
    to: Xz,
    span: TowerSpan,
}

fn edge(body: &Masonry, i: u8) -> (DVec2, DVec2) {
    let a = usize::from(i);
    let p = DVec2::from_array(body.outline[a]);
    let q = DVec2::from_array(body.outline[(a + 1) % 4]);
    (p, q - p)
}

fn vertex(p: Xz) -> [f32; 2] {
    p.map(|x| x as f32)
}

fn check(body: &Masonry) -> Result<(), TowerFault> {
    for i in 0..4 {
        let (p, d) = edge(body, i);
        let (_, next) = edge(body, (i + 1) % 4);
        let face = Face {
            part: body.part,
            edge: i,
        };
        let at = p.to_array();
        if !p.is_finite() || d.perp_dot(next) <= 0. {
            return Err(TowerFault::Ambiguous { face, at });
        }
        if !vertex(at).into_iter().all(f32::is_finite) || vertex(at) == vertex((p + d).to_array()) {
            return Err(TowerFault::Precision { face, at });
        }
    }
    Ok(())
}

fn intersections(
    tower: &Masonry,
    arm: &[&Masonry],
) -> Result<BTreeMap<Face, Vec<Cut>>, TowerFault> {
    let mut cuts: BTreeMap<Face, Vec<Cut>> = BTreeMap::new();
    check(tower)?;
    for (index, &bay) in arm.iter().enumerate() {
        check(bay)?;
        for j in 0..4 {
            // A joint can change the hiding owner in the middle of a
            // tower face. Intersect it just once, from the preceding bay.
            if j == 3 && index > 0 {
                continue;
            }
            let wall = Face {
                part: bay.part,
                edge: j,
            };
            let (q, v) = edge(bay, j);
            for i in 0..4 {
                let face = Face {
                    part: tower.part,
                    edge: i,
                };
                let (p, u) = edge(tower, i);
                let det = u.perp_dot(v);
                let delta = q - p;
                if det == 0. {
                    if delta.perp_dot(u) == 0. {
                        let t0 = delta.dot(u);
                        let t1 = (delta + v).dot(u);
                        if t0.max(t1) >= 0. && t0.min(t1) <= u.length_squared() {
                            return Err(TowerFault::Ambiguous {
                                face,
                                at: q.to_array(),
                            });
                        }
                    }
                    continue;
                }
                let t = delta.perp_dot(v) / det;
                let s = delta.perp_dot(u) / det;
                if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&s) {
                    continue;
                }
                let xz = (p + u * t).to_array();
                if t == 0. || t == 1. || s == 0. || s == 1. {
                    return Err(TowerFault::Ambiguous { face, at: xz });
                }
                if vertex(xz) != vertex((q + v * s).to_array()) {
                    return Err(TowerFault::Precision { face: wall, at: xz });
                }
                cuts.entry(face).or_default().push(Cut { t, xz });
                cuts.entry(wall).or_default().push(Cut { t: s, xz });
            }
        }
    }
    Ok(cuts)
}

fn inside(other: &Masonry, point: DVec2) -> bool {
    (0..4).all(|i| {
        let (a, v) = edge(other, i);
        v.perp_dot(point - a) > 0.
    })
}

/// Walk the union in reverse masonry order, starting at the known open
/// cross section. A second successor, a cycle, an extra island or an end
/// at the wrong vertex cannot be repaired by sorting the points on X/Z.
fn order(
    tower: &Masonry,
    mut segments: Vec<Segment>,
    start: Xz,
    end: Xz,
) -> Result<TowerChain, TowerFault> {
    let mut xz = Vec::with_capacity(segments.len() + 1);
    let mut spans = Vec::with_capacity(segments.len());
    let mut at = start;
    xz.push(at);
    while !segments.is_empty() {
        let mut next = None;
        for (i, segment) in segments.iter().enumerate() {
            if vertex(segment.from) != vertex(at) {
                continue;
            }
            let face = segment.span.face;
            if segment.from != at {
                return Err(TowerFault::Precision { face, at });
            }
            if next.replace(i).is_some() || at == end {
                return Err(TowerFault::Ambiguous { face, at });
            }
        }
        let i = next.ok_or(TowerFault::Gap {
            face: segments[0].span.face,
            at,
        })?;
        let piece = segments.swap_remove(i);
        at = piece.to;
        if xz.iter().any(|&p| vertex(p) == vertex(at)) {
            return Err(TowerFault::Ambiguous {
                face: piece.span.face,
                at,
            });
        }
        xz.push(at);
        spans.push(piece.span);
    }
    if at != end || !spans.iter().any(|s| s.face.part == tower.part) {
        return Err(TowerFault::Detached(tower.part));
    }
    Ok(TowerChain {
        tower: tower.part,
        xz,
        spans,
    })
}

pub(super) fn trace(
    tower: &Masonry,
    arm: &[&Masonry],
    outer_edge: u8,
    covered: &mut Vec<Frontage>,
) -> Result<TowerChain, TowerFault> {
    let mut cuts = intersections(tower, arm)?;
    let mut segments = Vec::new();
    let flank = [tower];
    for body in arm.iter().copied().chain(flank) {
        let others: &[&Masonry] = if body.part == tower.part { arm } else { &flank };
        for face in body.faces() {
            let i = usize::from(face.edge);
            let mut list = cuts.remove(&face).unwrap_or_default();
            list.push(Cut {
                t: 0.,
                xz: body.outline[i],
            });
            list.push(Cut {
                t: 1.,
                xz: body.outline[(i + 1) % 4],
            });
            list.sort_by(|a, b| a.t.total_cmp(&b.t));
            for pair in list.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if a.t == b.t {
                    return Err(TowerFault::Ambiguous { face, at: a.xz });
                }
                if vertex(a.xz) == vertex(b.xz) {
                    return Err(TowerFault::Precision { face, at: a.xz });
                }
                let mid = (DVec2::from_array(a.xz) + DVec2::from_array(b.xz)) * 0.5;
                let mut owners = others.iter().filter(|m| inside(m, mid));
                let along = [a.t, b.t];
                let solid = body.solid;
                if let Some(owner) = owners.next() {
                    if owners.next().is_some() {
                        return Err(TowerFault::Ambiguous {
                            face,
                            at: mid.to_array(),
                        });
                    }
                    covered.push(Frontage {
                        face,
                        solid,
                        along,
                        contact: Contact::Covered { by: owner.solid },
                    });
                } else {
                    segments.push(Segment {
                        from: b.xz,
                        to: a.xz,
                        span: TowerSpan {
                            face,
                            solid,
                            along,
                            reverse: true,
                        },
                    });
                }
            }
        }
    }

    let outer = if outer_edge == 1 {
        arm.last()
    } else {
        arm.first()
    };
    let outer = outer.ok_or(TowerFault::Detached(tower.part))?;
    let i = usize::from(outer_edge);
    order(
        tower,
        segments,
        outer.outline[i],
        outer.outline[(i + 1) % 4],
    )
}
