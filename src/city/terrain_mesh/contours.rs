//! Only footprints are exported. The old ribbon heights and individual
//! paving boxes would add a second, slightly displaced top to the scene.

use std::f32::consts::PI;

use bevy::prelude::Vec2;

use super::super::{
    CUT_BREAK_RAMP_RUN_M, CUT_FURNITURE, CUT_KERB_BREAK_M, CUT_KERB_WIDTH_M, CUT_MARGIN_LANE_M,
    CUT_MARKER_PITCH_M, CUT_STAIR_BATTER_M, CUT_STAIR_TREAD_M, CUT_STAIR_TREADS, CityPlan, CutBank,
    CutProp, Road, cut_kerb_plan, cut_margin_strips, cut_stair_half_head, cut_stair_seed,
};
use super::{FinishMaterial as Mat, FinishOutline, FinishSource as Source, MeshFault};

type Outlines<'a> = Vec<FinishOutline<'a>>;

pub(super) fn collect(plan: &CityPlan) -> Result<Outlines<'_>, MeshFault> {
    let mut list = Vec::new();
    if let Some(gradine) = plan.sites.iter().find(|s| s.id == "gradine") {
        if plan.sites.iter().any(|s| s.id == "tallage") {
            list.push(wagon());
        }
        // The real floor ends at Z 80. The named precinct runs well past
        // the floor, right up to Z 104. Keep x=1.55 on the paved approach.
        let z = gradine
            .polygon
            .iter()
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        list.push(rect(Source::Forecourt, Mat::Paving, [-3.5, 80., 3.5, z]));
    }
    for site in &plan.sites {
        if site.id == "lanthorn_precinct" {
            continue;
        }
        let material = match site.kind.as_str() {
            "square" | "monument" | "precinct" => Mat::Paving,
            _ => Mat::Yard,
        };
        list.push(FinishOutline {
            source: Source::Site(&site.id),
            material,
            xz: site.polygon.iter().map(|p| p.map(f64::from)).collect(),
        });
    }

    // Ordinary junctions enter the outer part of the Cut on cobbles.
    // Reinstate the narrower dry centre last, up to both inner kerb faces.
    for cut in [true, false] {
        for road in plan.roads.iter().filter(|r| (r.tier == "cut") == cut) {
            ribbon(&mut list, road)?;
        }
    }
    if let Some(road) = plan.roads.iter().find(|r| r.tier == "cut") {
        let half = CUT_KERB_WIDTH_M * 0.5;
        let z0 = road
            .points
            .iter()
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        let z1 = road
            .points
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        list.push(rect(
            Source::DryCentre,
            Mat::DryCut,
            [
                CutBank::West.kerb_x() + half,
                z0,
                CutBank::East.kerb_x() - half,
                z1,
            ],
        ));
        cut_details(&mut list, plan)?;
    }
    for outline in &list {
        validate(outline)?;
    }
    Ok(list)
}

/// Follow the Stone Gate wagon bend in reverse, from the Tallage towards
/// the church. Clip *one* strip against the existing streets and sites:
/// cutting five perpendicular ends at centreline intersections leaves small
/// triangles of bare earth at the oblique crossings.
fn wagon() -> FinishOutline<'static> {
    let (x, z) = (-183.0_f64, 98.5);
    let (dx, dz) = (66.0 - x, 105.0 - z);
    let end_x = 0.125;
    let end_z = z + dz * (end_x - x) / dx;
    let half = 2.0 / dx.hypot(dz);
    let (sx, sz) = (-dz * half, dx * half);
    FinishOutline {
        source: Source::Wagon,
        material: Mat::Cobbles,
        xz: vec![
            [x - sx, z - sz],
            [end_x - sx, end_z - sz],
            [end_x + sx, end_z + sz],
            [x + sx, z + sz],
        ],
    }
}

fn ribbon<'a>(list: &mut Outlines<'a>, road: &'a Road) -> Result<(), MeshFault> {
    let id = road.id.as_str();
    let radius = road.width_m * 0.5;
    if !radius.is_finite() || radius <= 0.0 || road.points.len() < 2 {
        return Err(MeshFault::InvalidOutline {
            source: road.id.clone(),
            point: 0,
        });
    }
    let material = if road.tier == "cut" {
        Mat::DryCut
    } else {
        Mat::Cobbles
    };
    // Match add_road_ribbon/add_disc_surface in f32 before widening. Each
    // ring closes to its first coordinate, including the twelfth sector.
    for (segment, pair) in road.points.windows(2).enumerate() {
        let a = Vec2::from_array(pair[0]);
        let b = Vec2::from_array(pair[1]);
        let dir = (b - a).normalize_or_zero();
        let side = Vec2::new(-dir.y, dir.x) * radius;
        list.push(FinishOutline {
            source: Source::Strip { road: id, segment },
            material,
            xz: [a - side, a + side, b + side, b - side]
                .map(|p| p.to_array().map(f64::from))
                .into(),
        });
    }
    for (point, &at) in road.points.iter().enumerate() {
        let centre = Vec2::from_array(at);
        let xz = (0..12)
            .map(|i| {
                let angle = i as f32 * 2.0 * PI / 12.0;
                (centre + Vec2::new(angle.cos(), angle.sin()) * radius)
                    .to_array()
                    .map(f64::from)
            })
            .collect();
        list.push(FinishOutline {
            source: Source::Cap { road: id, point },
            material,
            xz,
        });
    }
    Ok(())
}

fn rect(source: Source<'_>, material: Mat, corners: [f32; 4]) -> FinishOutline<'_> {
    let [a, z0, b, z1] = corners.map(f64::from);
    FinishOutline {
        source,
        material,
        xz: vec![[a, z0], [b, z0], [b, z1], [a, z1]],
    }
}

/// Eight lanes on each bank. Form the nine common coordinates by the
/// same direct f32 expression as the lane starts in cut_margin_strips.
/// Adding one width to a rounded start left six one-ULP cracks.
fn lane_edges(bank: CutBank) -> Vec<f32> {
    let lo = bank.kerb_x().min(bank.facade_x());
    let hi = bank.kerb_x().max(bank.facade_x());
    let count = ((hi - lo) / CUT_MARGIN_LANE_M).ceil().max(1.) as usize;
    let width = (hi - lo) / count as f32;
    (0..count)
        .map(|i| lo + width * i as f32)
        .chain([hi])
        .collect()
}

fn cut_details(list: &mut Outlines<'_>, plan: &CityPlan) -> Result<(), MeshFault> {
    // These functions decide gaps against LOCAL building bases. Adding H
    // before this decision would run the kerb through the Old Sluice.
    let banks = [CutBank::West, CutBank::East].map(lane_edges);
    for (strip, [x0, z0, _, z1]) in cut_margin_strips(plan).into_iter().enumerate() {
        let source = Source::Margin { strip };
        let lane = banks
            .iter()
            .flat_map(|xs| xs.windows(2))
            .find(|pair| pair[0] == x0)
            .ok_or_else(|| MeshFault::InvalidOutline {
                source: format!("{source:?}"),
                point: 0,
            })?;
        list.push(rect(source, Mat::CutMargin, [lane[0], z0, lane[1], z1]));
    }
    let half = CUT_KERB_WIDTH_M * 0.5;
    for (run, r) in cut_kerb_plan(plan).into_iter().enumerate() {
        let (a, b) = (r.x - half, r.x + half);
        if r.laid {
            // One material claim per uninterrupted run. Keep stone texture
            // and sounding tint without a new patch and entity per block.
            list.push(rect(
                Source::Kerb { run },
                Mat::Limestone,
                [a, r.z0, b, r.z1],
            ));
        } else {
            let mut z = (r.z0 / CUT_MARKER_PITCH_M).ceil() * CUT_MARKER_PITCH_M;
            let mut stone = 0;
            while z <= r.z1 - 0.9 {
                list.push(rect(
                    Source::Mark { run, stone },
                    Mat::Limestone,
                    [a, z, b, z + 0.9],
                ));
                stone += 1;
                z += CUT_MARKER_PITCH_M;
            }
        }
    }

    for (fixture, (kind, bank, z)) in CUT_FURNITURE.into_iter().enumerate() {
        let x = bank.kerb_x();
        let out = bank.outward();
        match kind {
            CutProp::KerbBreak => {
                // In both directions 0→1 goes from toe to head. The host
                // supplies Profile::Ramp and the two pairs of link ends.
                let h = CUT_KERB_BREAK_M * 0.5;
                let source = Source::Ramp { fixture };
                let target = x + out * CUT_BREAK_RAMP_RUN_M;
                let head = banks[usize::from(bank == CutBank::East)]
                    .iter()
                    .copied()
                    .find(|at| at.to_bits().abs_diff(target.to_bits()) <= 1)
                    .ok_or_else(|| MeshFault::InvalidOutline {
                        source: format!("{source:?}"),
                        point: 1,
                    })?;
                list.push(rect(
                    source,
                    Mat::Limestone,
                    [x - out * half, z - h, head, z + h],
                ));
            }
            CutProp::WaterStair => {
                let head = cut_stair_half_head(cut_stair_seed(bank, z));
                let mut far = x + out * 3.45;
                for part in 0..=CUT_STAIR_TREADS + 2 {
                    let near = x + out * (1.15 - CUT_STAIR_TREAD_M * part as f32);
                    let h = head
                        - CUT_STAIR_BATTER_M * part as f32
                        - 0.25 * part.saturating_sub(CUT_STAIR_TREADS + 1) as f32;
                    list.push(rect(
                        Source::Stair { fixture, part },
                        Mat::Limestone,
                        [near, z - h, far, z + h],
                    ));
                    far = near;
                }
            }
            CutProp::CellarHatch | CutProp::CellarVent | CutProp::Bollard => {}
        }
    }
    Ok(())
}

fn validate(outline: &FinishOutline<'_>) -> Result<(), MeshFault> {
    let bad = |point| MeshFault::InvalidOutline {
        source: format!("{:?}", outline.source),
        point,
    };
    if outline.xz.len() < 3 {
        return Err(bad(0));
    }
    let mut twice_area = 0.;
    let mut a = *outline.xz.last().unwrap();
    for (i, &b) in outline.xz.iter().enumerate() {
        let rounded = b.map(|x| x as f32);
        if !rounded.into_iter().all(f32::is_finite) || a.map(|x| x as f32) == rounded {
            return Err(bad(i));
        }
        twice_area += a[0] * b[1] - b[0] * a[1];
        a = b;
    }
    if twice_area == 0.0 || !twice_area.is_finite() {
        return Err(bad(0));
    }
    Ok(())
}
