//! The Bellfoot watch walk and the gallery on the workshop side of the Gradine.
//!
//! The plan below is in world metres. Treads, landings, reserved air and rain
//! all read the same sections. A deck does not raise the street underneath it.

mod bellfoot;
mod joinery;
mod layout;
mod rails;
#[cfg(test)]
mod tests;

use crate::weather::CoverMaterial;
pub(super) use bellfoot::bellfoot;
use bevy::prelude::*;
use layout::{BELL, GRADINE, PORCH, Run, Strip};
pub(super) use rails::turn_lantern;

const WORKSHOP: &str = "omb_i0499";
const SHOP: &str = "omb_i0027";
const TOWER: &str = "named_bellstand_tower";

/// Distance along the cadastral edge, before extending either end for a jetty.
pub(super) fn reserved_edge(id: &str, edge: usize) -> Option<(f32, f32)> {
    match (id, edge) {
        (WORKSHOP, 1) => Some((0., 9.124_014)),
        (SHOP, 1) => Some((1.70, 9.576_083)),
        (TOWER, 2) => Some((13.70, 22.)),
        _ => None,
    }
}

/// A convex candidate (e.g. one cheek of a gable, or a shutter's swing).
/// Each tread reserves its own closed interval. A bounding box round the
/// whole stair would forbid passing underneath and miss the actual pitch.
pub(super) fn intersects_clearance(xz: &[[f32; 2]], lo_y: f32, hi_y: f32) -> bool {
    if xz.is_empty() || hi_y < 0. || lo_y > 11.06 {
        return false;
    }
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for p in xz {
        let v = Vec2::from_array(*p);
        min = min.min(v);
        max = max.max(v);
    }

    let touches = |plan: Strip, lo: f32, hi: f32| {
        if hi_y < lo - 0.00001 || lo_y > hi + 0.00001 {
            return false;
        }
        // The controller sweeps an axis-aligned box, even on a diagonal.
        // Leave the last quarter metre at the tower to the panel and sill.
        const SKINNED_HALF: f32 = 0.352;
        let edge = if plan.z0 < 0. {
            -176.25
        } else {
            f32::NEG_INFINITY
        };
        let near = Vec2::new(
            plan.x0 - SKINNED_HALF,
            (plan.z0 + plan.skew.min(0.) - SKINNED_HALF).max(edge),
        );
        let far = Vec2::new(
            plan.x1 + SKINNED_HALF,
            plan.z1 + plan.skew.max(0.) + SKINNED_HALF,
        );
        if max.cmplt(near).any() || min.cmpgt(far).any() {
            return false;
        }

        // Separating axes of the two polygons and of the box dilation.
        // Keep the bevel of the slant span. Its envelope alone would push
        // the adjacent roof back even in the open triangular corners.
        let mut footprint = plan.corners();
        if plan.z0 < edge + SKINNED_HALF {
            footprint[0].y = edge + SKINNED_HALF;
            footprint[1].y = edge + SKINNED_HALF;
        }
        let separates = |axis: Vec2| {
            let mut a = f32::INFINITY;
            let mut b = f32::NEG_INFINITY;
            for p in xz {
                let v = axis.dot(Vec2::from_array(*p));
                a = a.min(v);
                b = b.max(v);
            }
            let projections = footprint.map(|v| axis.dot(v));
            let pad = (axis.x.abs() + axis.y.abs()) * SKINNED_HALF;
            projections.iter().all(|v| *v > b + pad) || projections.iter().all(|v| *v < a - pad)
        };
        if plan.skew != 0. && separates((footprint[1] - footprint[0]).perp()) {
            return false;
        }
        !xz.iter()
            .zip(xz.iter().cycle().skip(1))
            .any(|(&a, &b)| separates((Vec2::from_array(b) - Vec2::from_array(a)).perp()))
    };
    let floors = |decks: &[layout::Floor], flights: &[Run]| {
        decks
            .iter()
            .copied()
            .chain(flights.iter().flat_map(|run| run.treads()))
            .any(|floor| touches(floor.plan, floor.y, floor.y + 2.35))
    };

    (min.x <= -4.
        && max.x >= -48.
        && min.y <= 178.
        && max.y >= 144.
        && (floors(&GRADINE, &Run::GRADINE)
            || touches(Strip::rect(-34., -28., 145., 177.), 0., 3.70)
            || touches(Strip::rect(-47., -5., 159., 161.), 0., 2.40)))
        || (min.x <= 43.
            && max.x >= 30.
            && min.y <= -157.
            && max.y >= -177.
            && (floors(&BELL, &Run::BELL)
                || touches(Strip::rect(31., 34., -175., -158.), 0., 3.20)
                || touches(Strip::rect(35.15, 39.95, -176., -163.5), 0., 2.20)))
}

/// The three opaque slabs and the timber steps of the outside return.
/// Keep the well, the rail openings and the air under each step clear.
pub(super) fn bellfoot_deck_between(eye: Vec3, target: Vec3) -> bool {
    if !eye.is_finite() || !target.is_finite() {
        return false;
    }
    let lo = eye.min(target);
    let hi = eye.max(target);
    if hi.y <= BELL[0].bottom || lo.y >= layout::WATCH {
        return false;
    }
    if BELL.iter().any(|floor| floor.occludes(eye, target)) {
        return true;
    }

    // Exclude the other flights and rays grazing the outside faces. A
    // diagonal can overlap both axis ranges yet pass clear of the corner,
    // so clip the segment to this flight before visiting individual steps.
    let run = Run::Outside;
    let plan = run.bounds();
    if hi.x <= plan.x0 || lo.x >= plan.x1 || hi.z <= plan.z0 || lo.z >= plan.z1 {
        return false;
    }
    let span = layout::Floor {
        plan,
        y: run.tread(run.count() - 1).y,
        ..run.tread(0)
    };
    if !span.occludes(eye, target) {
        return false;
    }

    // The soffits rise towards -Z. Only an actual tread can hide a name.
    run.treads()
        .take_while(|step| step.bottom < hi.y && step.plan.z1 >= lo.z)
        .any(|step| step.plan.z0 <= hi.z && step.occludes(eye, target))
}

/// Roof and floor impacts, including the part of the old porch that the city
/// still draws. An unroofed gap is open sky. The host combines this with other
/// roof hits and tests the listener at their own height.
pub(super) fn rain_surface(x: f32, z: f32) -> Option<(f32, CoverMaterial)> {
    let (decks, runs): (&[layout::Floor], &[Run]) =
        if (32.15..=42.05).contains(&x) && (-176.50..=-157.95).contains(&z) {
            (&BELL, &Run::BELL)
        } else if (-44.0..=-10.0).contains(&x) && (154.13..=163.59).contains(&z) {
            (&GRADINE, &Run::GRADINE)
        } else {
            return None;
        };
    let mut hit: Option<(f32, CoverMaterial)> = None;
    let mut record = |floor: layout::Floor| {
        if floor.plan.contains(x, z) && hit.is_none_or(|(y, _)| floor.y > y) {
            hit = Some((floor.y, floor.material));
        }
    };
    for &deck in decks {
        record(deck);
    }
    if x > 0. {
        for surface in PORCH {
            record(surface);
        }
    }
    for &run in runs {
        if run.bounds().contains(x, z) {
            // At a shared nosing take the higher of the two treads.
            if let Some(tread) = run.treads().rev().find(|f| f.plan.contains(x, z)) {
                record(tread);
            }
        }
    }
    hit
}
