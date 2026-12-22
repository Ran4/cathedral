//! Read back the selected support over a whole rectangle. A line through the
//! centre will miss a hole under one wheel or a rise under one opening leaf.

use super::{
    EdgeSlot, FitStats, Gate, GateFit, GatePlan, Rect, StreetSurface, SupportId, WallFault,
};
use cathedral_sim::street_surface::LinkId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Floor {
    pub min_y: f64,
    pub max_y: f64,
    pub candidates: usize,
    pub triangles: usize,
}

impl GateFit {
    /// For an additional approach, wait or retreat on this same support.
    /// This reports the range on grades without re-levelling them.
    pub fn floor(&self, surface: &StreetSurface, area: Rect) -> Result<Floor, WallFault> {
        cover(surface, self.gate, self.support, area, None)
    }
}

/// A flush handoff, e.g. a separate deck to the riverbank. Check each way
/// independently. Neither a partner edge nor the inward test grants return.
pub(crate) fn handoff(
    surface: &StreetSurface,
    slot: EdgeSlot,
) -> Result<(LinkId, EdgeSlot), WallFault> {
    let bad = WallFault::NoHandoff(slot);
    let edge = surface.edge(slot).ok_or(bad)?;
    let other = edge.other.ok_or(bad)?;
    let back = surface.edge(other).ok_or(bad)?;
    let link = surface.link(edge.link.ok_or(bad)?).ok_or(bad)?;
    let from = &surface.triangles()[slot.triangle as usize];
    let to = &surface.triangles()[other.triangle as usize];
    if back.other != Some(slot)
        || from.support != link.from
        || to.support != link.to
        || edge.boundary != Some(link.from_edge.id)
        || back.boundary != Some(link.to_edge.id)
    {
        return Err(bad);
    }
    for i in 0..2 {
        let a = from.corners[(slot.edge as usize + i) % 3];
        let b = to.corners[(other.edge as usize + 1 - i) % 3];
        if surface.vertices()[a as usize] != surface.vertices()[b as usize] {
            return Err(bad);
        }
    }
    Ok((link.id, other))
}

pub(super) fn check_gate(
    gate: &GatePlan,
    surface: &StreetSurface,
    stats: &mut FitStats,
) -> Result<(), WallFault> {
    for area in [gate.lane, gate.leaf_floor(), gate.tip_floor]
        .into_iter()
        .flatten()
    {
        let floor = cover(
            surface,
            gate.gate,
            gate.seat.support,
            area,
            Some(gate.seat.world_y as f32),
        )?;
        stats.tested_triangles += floor.triangles;
        stats.candidates += floor.candidates;
    }
    Ok(())
}

type Point = [f64; 3];

/// Clip a triangle carrying its own affine height. Reuse the two buffers for
/// every candidate. Horizontal area below is measured in local coordinates.
fn clip(points: &mut Vec<Point>, scratch: &mut Vec<Point>, area: Rect) {
    for axis in [0, 2] {
        for (limit, sign) in [(area.min[axis / 2], 1.0), (area.max[axis / 2], -1.0)] {
            scratch.clear();
            let Some(mut a) = points.last().copied() else {
                return;
            };
            let mut u = (a[axis] - limit) * sign;
            for &b in points.iter() {
                let v = (b[axis] - limit) * sign;
                if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) {
                    let t = u / (u - v);
                    let mut cut = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
                    cut[axis] = limit;
                    scratch.push(cut);
                }
                if v >= 0.0 {
                    scratch.push(b);
                }
                a = b;
                u = v;
            }
            std::mem::swap(points, scratch);
        }
    }
}

fn area_m2(points: &[Point]) -> f64 {
    let Some(&[x, _, z]) = points.first() else {
        return 0.0;
    };
    points[1..]
        .windows(2)
        .map(|p| (p[0][0] - x) * (p[1][2] - z) - (p[1][0] - x) * (p[0][2] - z))
        .sum::<f64>()
        .abs()
        * 0.5
}

fn cover(
    surface: &StreetSurface,
    gate: Gate,
    support: SupportId,
    area: Rect,
    fixed: Option<f32>,
) -> Result<Floor, WallFault> {
    if !area.valid() {
        return Err(WallFault::InvalidGate(gate));
    }
    let mut floor = Floor {
        min_y: f64::INFINITY,
        max_y: f64::NEG_INFINITY,
        candidates: 0,
        triangles: 0,
    };
    let mut points = Vec::with_capacity(8);
    let mut scratch = Vec::with_capacity(8);
    let mut sum = 0.0;
    let mut correction = 0.0;

    // StreetSurface guarantees disjoint patches on a support. Summing their
    // clipped areas detects an interior void, even with four good corners.
    let mut fault = None;
    surface.visit_bounds(support, area.min, area.max, |index| {
        if fault.is_some() {
            return;
        }
        floor.candidates += 1;
        let tri = &surface.triangles()[index as usize];
        let p = tri
            .corners
            .map(|i| surface.vertices()[i as usize].map(f64::from));
        if (0..2).any(|axis| {
            p.iter().all(|v| v[2 * axis] <= area.min[axis])
                || p.iter().all(|v| v[2 * axis] >= area.max[axis])
        }) {
            return;
        }
        points.clear();
        points.extend(p);
        clip(&mut points, &mut scratch, area);
        let clipped = area_m2(&points);
        if clipped == 0.0 {
            return;
        }
        floor.triangles += 1;
        let y = clipped - correction;
        let next = sum + y;
        correction = (next - sum) - y;
        sum = next;
        for &[x, y, z] in &points {
            if let Some(expected) = fixed
                && y as f32 != expected
            {
                fault = Some(WallFault::UnevenFloor {
                    gate,
                    support,
                    triangle: index,
                    xz: [x, z],
                    expected,
                    actual: y,
                });
                return;
            }
            floor.min_y = floor.min_y.min(y);
            floor.max_y = floor.max_y.max(y);
        }
    });
    if let Some(error) = fault {
        return Err(error);
    }
    let expected = (area.max[0] - area.min[0]) * (area.max[1] - area.min[1]);
    let missing_m2 = expected - sum;
    if floor.triangles == 0 || missing_m2.abs() > expected * 1.0e-10 {
        return Err(WallFault::MissingFloor {
            gate,
            support,
            area,
            missing_m2,
        });
    }
    Ok(floor)
}
